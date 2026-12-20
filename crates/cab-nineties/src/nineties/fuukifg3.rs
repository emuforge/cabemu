//! Fuuki's FG-3 board: Asura Blade and Asura Buster, on a 68EC020.
//!
//! A port of MAME 0.289's `src/mame/fuuki/fuukifg3.cpp` (BSD-3-Clause, Paul Priest, David Haywood, Luca
//! Elia).

use cab_gaelco::gaelco::common::{Dips, FrameClock, byte_lane, byte_of};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68020::{Bus, Cpu, Model as CpuModel};
use forge_state::{StateIo, Stateful};

use super::fuuki_sound::Sound;
use super::fuuki_video::{Graphics, LEVEL_1_LINE, LINES, Model, SIZE, Video};
use super::kit::swapped;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "fuukifg3";

/// The 68EC020's clock in Hz.
const CLOCK: u64 = 20_000_000;

/// The board behind the 68EC020's bus.
struct Board {
    rom: Vec<u8>,
    ram: Vec<u8>,
    /// RAM beside the video's that the games leave empty.
    spare: Vec<u8>,
    video: Video,
    sound: Sound,
    clock: u64,
    /// Interrupts held until they are taken, a bit a level.
    irqs: u8,
    system: u16,
    sticks: u16,
    switches: [u16; 2],
}

impl Board {
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        match addr >> 12 {
            0x500..=0x507 => self.video.vram[(addr & 0x7FFF) as usize >> 1],
            0x508..=0x517 => {
                let place = (addr - 0x50_8000) as usize;
                u16::from_be_bytes([self.spare[place], self.spare[place + 1]])
            }
            0x600 | 0x601 => self.video.sprites[(addr & 0x1FFF) as usize >> 1],
            0x700..=0x703 => self.video.read_palette((addr & 0x3FFF) as usize >> 1),
            0x800 => self.system,
            0x810 => self.sticks,
            0x880 => self.switches[0],
            0x890 => self.switches[1],
            0x8C0..=0x8EF => self.video.read_reg(addr - 0x8C_0000),
            0x903 if addr >= 0x90_3FE0 => {
                self.sound.run_to(at, self.clock);
                u16::from(*self.sound.shared((addr & 0x1F) as usize >> 1))
            }
            _ => 0,
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match addr >> 12 {
            0x500..=0x507 => put(&mut self.video.vram[(addr & 0x7FFF) as usize >> 1], val, mask),
            0x508..=0x517 => {
                let place = (addr - 0x50_8000) as usize;
                for (i, (v, m)) in val.to_be_bytes().into_iter().zip(mask.to_be_bytes()).enumerate()
                {
                    if m != 0 {
                        self.spare[place + i] = v;
                    }
                }
            }
            0x600 | 0x601 => {
                put(&mut self.video.sprites[(addr & 0x1FFF) as usize >> 1], val, mask);
            }
            0x700..=0x703 => {
                self.video.write_palette((addr & 0x3FFF) as usize >> 1, val, mask);
            }
            0x8C0..=0x8EF => self.video.write_reg(addr - 0x8C_0000, val, mask),
            0x903 if addr >= 0x90_3FE0 && mask & 0xFF != 0 => {
                self.sound.run_to(at, self.clock);
                *self.sound.shared((addr & 0x1F) as usize >> 1) = val as u8;
            }
            0xA00 if addr & 0xFFC == 0 => {
                let shift = if addr & 2 == 0 { 16 } else { 0 };
                let (val, mask) = (u32::from(val) << shift, u32::from(mask) << shift);
                self.video.bank = self.video.bank & !mask | val & mask;
            }
            _ => {}
        }
    }

    /// Plain memory at `addr`: ROM, or work RAM.
    #[inline(always)]
    fn memory<const N: usize>(&self, addr: u32) -> Option<&[u8; N]> {
        let a = addr as usize;
        if addr < 0x20_0000 {
            return self.rom.get(a..)?.first_chunk();
        }
        let a = a.wrapping_sub(0x40_0000);
        if a < 0x2_0000 { self.ram.get(a..)?.first_chunk() } else { None }
    }
}

#[inline(always)]
fn put(word: &mut u16, val: u16, mask: u16) {
    *word = *word & !mask | val & mask;
}

impl Bus for Board {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32, at: u64) -> u8 {
        match self.memory::<1>(addr) {
            Some(b) => b[0],
            None => byte_of(self.read_word(addr & !1, at), addr),
        }
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        match self.memory::<2>(addr) {
            Some(b) => u16::from_be_bytes(*b),
            None if addr & 1 == 0 => self.read_word(addr, at),
            None => {
                let high = self.read_word(addr - 1, at) << 8;
                high | self.read_word(addr + 1, at) >> 8
            }
        }
    }

    #[inline(always)]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        match self.memory::<4>(addr) {
            Some(b) => u32::from_be_bytes(*b),
            None => {
                u32::from(self.read_u16(addr, at)) << 16
                    | u32::from(self.read_u16(addr.wrapping_add(2) & 0xFF_FFFF, at))
            }
        }
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
        match self.ram.get_mut((addr as usize).wrapping_sub(0x40_0000)) {
            Some(b) => *b = val,
            None => {
                let (val, mask) = byte_lane(addr, val);
                self.write_word(addr & !1, val, mask, at);
            }
        }
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let place = (addr as usize).wrapping_sub(0x40_0000);
        if place < 0x1_FFFF {
            self.ram[place..place + 2].copy_from_slice(&val.to_be_bytes());
        } else if addr & 1 == 0 {
            self.write_word(addr, val, 0xFFFF, at);
        } else {
            self.write_word(addr - 1, val >> 8, 0x00FF, at);
            self.write_word(addr + 1, val << 8, 0xFF00, at);
        }
    }

    #[inline(always)]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let place = (addr as usize).wrapping_sub(0x40_0000);
        if place < 0x1_FFFD {
            self.ram[place..place + 4].copy_from_slice(&val.to_be_bytes());
        } else {
            self.write_u16(addr, (val >> 16) as u16, at);
            self.write_u16(addr.wrapping_add(2) & 0xFF_FFFF, val as u16, at);
        }
    }

    #[inline(always)]
    fn ipl(&mut self, _at: u64) -> u8 {
        7 - self.irqs.leading_zeros().min(7) as u8
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irqs == 0 { u64::MAX } else { at }
    }

    fn acknowledge_irq(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs &= !(1 << level);
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        addr < 0x20_0000 || addr.wrapping_sub(0x40_0000) < 0x2_0000
    }

    #[inline(always)]
    fn write_is_plain(&self, addr: u32) -> bool {
        addr.wrapping_sub(0x40_0000) < 0x2_0000
    }
}

/// The board.
struct Fg3Driver {
    desc: &'static RomSetDesc,
    cpu: Cpu,
    board: Board,
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
}

/// The settings switches: blood red, demo sounds and music, one coin slot for both players; then
/// the difficulty, the damage and three rounds. The coin prices stay at one coin.
const DIPS: Dips =
    Dips { idle: [0x3F, 0xFF], free: [0, 0], difficulty: (1, 0x0E, [0x0C, 0x0E, 0x02, 0x06]) };

impl Fg3Driver {
    fn raise(&mut self, level: u8) {
        self.board.irqs |= 1 << level;
        self.cpu.invalidate_irq_cache();
    }
}

impl ArcadeDriver for Fg3Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Fuuki FG-3 (MC68EC020 @ 20 MHz + Z80 + YMF278B)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        (self.board.system, self.board.sticks) = controls(input, usize::from(self.desc.buttons));
        // A frame starts at vertical blank, as the picture's last line has ended.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let first = start.unwrap_or(0);
        if start.is_some() {
            self.board.video.blank();
            self.raise(3);
        }
        // A line's interrupt comes as its picture ends, at 320 of its 512 pixels.
        let at = |line: u32, pixel: u64| {
            first + (end - first) * (u64::from(line) * 512 + pixel) / (u64::from(LINES) * 512)
        };
        for n in 0..LINES {
            let line = (n + SIZE.1 as u32) % LINES;
            if line == LEVEL_1_LINE {
                self.raise(1);
            }
            super::kit::run_020("maincpu", &mut self.cpu, &mut self.board, at(n, 320));
            if line == self.board.video.raster_line() {
                if render_video && line < SIZE.1 as u32 {
                    self.board.video.draw_to(line as usize);
                }
                self.raise(5);
            }
            super::kit::run_020("maincpu", &mut self.cpu, &mut self.board, at(n + 1, 0));
        }

        self.mixer.begin_frame(self.clock.out_samples());
        self.board.sound.run_to(end, self.board.clock);
        self.board.sound.mix(&mut self.mixer);
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.board.video.finish(self.fb.rgba_mut());
        } else {
            self.board.video.skip();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.spare.fill(0);
        b.video.reset();
        b.sound.reset();
        b.irqs = 0;
        self.cpu.reset(b);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SIZE.0 as u32, height: SIZE.1 as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
        let [a, b] = DIPS.apply(config);
        // The bank with the coin prices is free play when it is all on.
        let coins = if config.free_play { 0 } else { 0xFF00 };
        self.board.switches = [0xFF00 | u16::from(a), coins | u16::from(b)];
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FGF3", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            io.bytes(&mut b.ram);
            io.bytes(&mut b.spare);
            b.video.state(io);
            b.sound.state(io);
            b.irqs.state(io);
            self.clock.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram)
    }
}

/// The system and stick words of either board's fighting or platform games.
fn controls(input: &FrameInput, buttons: usize) -> (u16, u16) {
    const KEYS: [u16; 8] = [
        ArcadePad::UP,
        ArcadePad::DOWN,
        ArcadePad::LEFT,
        ArcadePad::RIGHT,
        ArcadePad::BTN1,
        ArcadePad::BTN2,
        ArcadePad::BTN3,
        ArcadePad::BTN4,
    ];
    let stick = |pad: ArcadePad| {
        KEYS.iter()
            .take(4 + buttons)
            .enumerate()
            .fold(0xFFu16, |held, (bit, &key)| if pad.has(key) { held & !(1 << bit) } else { held })
    };
    let [p1, p2] = [input.pads[0], input.pads[1]];
    let system = [
        (0x001, p1.has(ArcadePad::COIN)),
        (0x002, p2.has(ArcadePad::COIN)),
        (0x010, p1.has(ArcadePad::START)),
        (0x020, p2.has(ArcadePad::START)),
        (0x100, p1.has(ArcadePad::SERVICE)),
    ];
    let system = system.iter().fold(0xFFFF, |w, &(bit, on)| if on { w & !bit } else { w });
    (system, stick(p1) | stick(p2) << 8)
}

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let region = |name: &str| rom_set.require_region(name);
    let mut rom = region("maincpu")?.to_vec();
    rom.resize(0x20_0000, 0);
    let layers = [swapped(region("tiles_l0")?), swapped(region("tiles_l1")?)];
    let graphics = Graphics::new(
        Model::Fg3,
        [&layers[0], &layers[1], region("tiles_bg")?],
        region("fuukispr")?.to_vec(),
    );
    let mut driver = Fg3Driver {
        desc: rom_set.desc,
        cpu: Cpu::new(CpuModel::Mc68ec020),
        board: Board {
            rom,
            ram: vec![0; 0x2_0000],
            spare: vec![0; 0x1_0000],
            video: Video::new(Model::Fg3, graphics),
            sound: Sound::fg3(region("soundcpu")?, region("ymf")?),
            clock: CLOCK,
            irqs: 0,
            system: 0xFFFF,
            sticks: 0xFFFF,
            switches: [0xFFFF; 2],
        },
        clock: FrameClock::new(CLOCK, 6_000),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
