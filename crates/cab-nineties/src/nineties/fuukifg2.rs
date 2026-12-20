//! Fuuki's FG-2 board: Susume! Mile Smile and Gyakuten!! Puzzle Bancho, on a 68000.
//!
//! A port of MAME 0.289's `src/mame/fuuki/fuukifg2.cpp` (BSD-3-Clause, Luca Elia, Paul
//! Priest).

use cab_board::m68k::{self, Irqs};
use cab_gaelco::gaelco::common::{Dips, FrameClock, byte_lane, byte_of, merge, rom_words};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use super::fuuki_sound::Sound;
use super::fuuki_video::{Graphics, LEVEL_1_LINE, LINES, Model, SIZE, Video, controls};
use super::kit::swapped;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "fuukifg2";

/// The 68000's clock in Hz.
const CLOCK: u64 = 16_000_000;

/// What sets a game apart: its switches, the bits of its coin switches (two and the service coin),
/// and the language that the first bank's bits 5..4 choose.
struct Game {
    dips: Dips,
    slots: [u16; 3],
}

const MILE_SMILE: Game = Game {
    // English, where the factory chose Japanese.
    dips: Dips {
        idle: [0xEF, 0xFF],
        free: [0, 0x1C],
        difficulty: (0, 0x0C, [0x00, 0x0C, 0x08, 0x04]),
    },
    slots: [0x001, 0x100, 0x002],
};

const BANCHO: Game = Game {
    dips: Dips {
        idle: [0xFF, 0xFF],
        free: [0, 0x1C],
        difficulty: (0, 0x1C, [0x10, 0x1C, 0x18, 0x04]),
    },
    slots: [0x001, 0x002, 0x100],
};

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    ram: Vec<u16>,
    video: Video,
    sound: Sound,
    clock: u64,
    irqs: Irqs,
    system: u16,
    sticks: u16,
    switches: u16,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, addr: u32) -> u16 {
        let addr = addr & 0xFF_FFFE;
        if addr < 0x10_0000 {
            return self.rom[addr as usize >> 1];
        }
        match self.ram.get((addr as usize).wrapping_sub(0x40_0000) >> 1) {
            Some(&w) => w,
            None => self.read_parts(addr),
        }
    }

    #[inline(never)]
    fn read_parts(&mut self, addr: u32) -> u16 {
        match addr >> 12 {
            0x500..=0x507 => self.video.vram[(addr & 0x7FFF) as usize >> 1],
            0x600 | 0x601 | 0x608 | 0x609 => self.video.sprites[(addr & 0x1FFF) as usize >> 1],
            0x700..=0x703 => self.video.read_palette((addr & 0x3FFF) as usize >> 1),
            0x800 => self.system,
            0x810 => self.sticks,
            0x880 => self.switches,
            0x8C0..=0x8EF => self.video.read_reg(addr - 0x8C_0000),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        match self.ram.get_mut((addr as usize).wrapping_sub(0x40_0000) >> 1) {
            Some(w) => merge(w, val, mask),
            None => self.write_parts(addr, val, mask, at),
        }
    }

    #[inline(never)]
    fn write_parts(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match addr >> 12 {
            0x500..=0x507 => merge(&mut self.video.vram[(addr & 0x7FFF) as usize >> 1], val, mask),
            0x600 | 0x601 | 0x608 | 0x609 => {
                merge(&mut self.video.sprites[(addr & 0x1FFF) as usize >> 1], val, mask);
            }
            0x700..=0x703 => {
                self.video.write_palette((addr & 0x3FFF) as usize >> 1, val, mask);
            }
            0x8A0 if addr == 0x8A_0000 && mask & 0xFF != 0 => {
                self.sound.run_to(at, self.clock);
                self.sound.send(val as u8);
            }
            0x8C0..=0x8EF => self.video.write_reg(addr - 0x8C_0000, val, mask),
            _ => {}
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        byte_of(self.read(addr), addr)
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read(addr)
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let (val, mask) = byte_lane(addr, val);
        self.write(addr, val, mask, at);
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write(addr, val, 0xFFFF, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.irqs.clear(level);
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0xFF_FFFF;
        addr < 0x10_0000 || addr.wrapping_sub(0x40_0000) < 0x1_0000
    }
}

/// The board.
struct Fg2Driver {
    desc: &'static RomSetDesc,
    game: &'static Game,
    cpu: Cpu,
    board: Board,
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl ArcadeDriver for Fg2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Fuuki FG-2 (MC68000 @ 16 MHz + Z80 + YM2203 + YM3812 + MSM6295)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        let buttons = usize::from(self.desc.buttons);
        (self.board.system, self.board.sticks) = controls(input, buttons, self.game.slots);
        let test = input.service_active || input.pads[0].has(ArcadePad::TEST);
        let switches = self.board.switches;
        if test {
            self.board.switches &= !1;
        }
        // A frame starts at vertical blank, as the picture's last line has ended.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let first = start.unwrap_or(0);
        if start.is_some() {
            self.board.irqs.raise_on(&mut self.cpu, 3, FrameClock::irq_at(first));
        }
        // A line's interrupt comes as it ends, and the layers change from the line after the next on.
        let at = |line: u32| first + (end - first) * u64::from(line) / u64::from(LINES);
        for n in 0..LINES {
            let line = (n + SIZE.1 as u32) % LINES;
            if line == LEVEL_1_LINE {
                self.board.irqs.raise_on(&mut self.cpu, 1, FrameClock::irq_at(at(n)));
            }
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, at(n + 1), |_| true);
            if line == self.board.video.raster_line() {
                if render_video && line < SIZE.1 as u32 {
                    self.board.video.draw_to(line as usize + 1);
                }
                self.board.irqs.raise_on(&mut self.cpu, 5, FrameClock::irq_at(at(n + 1)));
            }
        }
        self.board.switches = switches;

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
        b.video.reset();
        b.sound.reset();
        b.irqs = Irqs::default();
        m68k::reset(&mut self.cpu, b);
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
        let [a, b] = self.game.dips.apply(config);
        self.board.switches = u16::from_be_bytes([b, a]);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FGF2", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            if !super::kit::rams(io, &mut [&mut b.ram]) {
                return;
            }
            b.video.state(io);
            b.sound.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            self.clock.state(io);
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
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
    let game = if rom_set.desc.canonical_parent() == "pbancho" { &BANCHO } else { &MILE_SMILE };
    let mut rom = rom_words(region("maincpu")?);
    rom.resize(0x8_0000, 0);
    let deep = swapped(region("tiles_l1")?);
    let graphics = Graphics::new(
        Model::Fg2,
        [region("tiles_l0")?, &deep, region("tiles_l2")?],
        region("fuukispr")?.to_vec(),
    );
    let mut driver = Fg2Driver {
        desc: rom_set.desc,
        game,
        cpu: Cpu::new(),
        board: Board {
            rom,
            ram: vec![0; 0x8000],
            video: Video::new(Model::Fg2, graphics),
            sound: Sound::fg2(region("audiocpu")?, region("oki")?),
            clock: CLOCK,
            irqs: Irqs::default(),
            system: 0xFFFF,
            sticks: 0xFFFF,
            switches: 0xFFFF,
        },
        clock: FrameClock::new(CLOCK, 6_000),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
