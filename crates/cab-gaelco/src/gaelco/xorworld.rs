//! Gaelco's first 68000 board of 1990 (Xor World): one layer of 8x8 tiles, 32 sprites, colours
//! from PROMs, a SAA1099 for the sound and a 93C46 for the settings.
//!
//! A port of MAME 0.289's `src/mame/gaelco/xorworld.cpp` (BSD-3-Clause, Manuel Abadia).
//!
//! The game looks for something on its board that is not known. When it does not find it, it puts
//! wrong characters on the screen from level 5 on. MAME clears the marks that the check leaves
//! in the routine that looks at them, and so does this board.

use cab_board::m68k::{self, Irqs};
use cab_cps1::cps1::eeprom::Eeprom93c46;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_saa1099::{CLOCKS_PER_SAMPLE, Saa1099};
use forge_state::{StateIo, Stateful};

use super::common::{Dips, FrameClock, byte_lane, byte_of, merge, rom_words};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "gaelco_xorworld";

/// The 68000's clock in Hz.
const CLOCK: u64 = 10_000_000;
/// The sound chip's, a guess of MAME's.
const SAA_CLOCK: u64 = 8_000_000;
/// The sound chip's level in 1/256, which makes the game as loud as in MAME.
const SAA_GAIN: i32 = 486;
/// Interrupts of level 6 in a frame, another: the timer is not known.
const TIMER: u64 = 3;
/// Size of the picture.
const SIZE: (usize, usize) = (256, 224);

/// The one bank of switches; bit 4 is the EEPROM's output.
const DIPS: Dips =
    Dips { idle: [0xC7, 0], free: [0, 0], difficulty: (0, 0x60, [0x40, 0x60, 0x20, 0x00]) };

/// The board behind the 68000's bus.
struct Board {
    rom: Vec<u16>,
    /// The 16 KiB at `FFC000`: tiles, sprites, the two acknowledge words and work RAM.
    ram: Vec<u16>,
    irqs: Irqs,
    saa: Saa1099,
    /// Samples made since power on.
    made: u64,
    buf: Vec<i16>,
    /// Each side's mean level, in 1/4096.
    means: [i32; 2],
    eeprom: Eeprom93c46,
    /// The eight outputs of the 74LS259.
    latch: u8,
    clock: u64,
    switches: u8,
    sticks: [u16; 2],
}

impl Board {
    fn run_sound(&mut self, at: u64) {
        let due = at * SAA_CLOCK / (self.clock * u64::from(CLOCKS_PER_SAMPLE));
        while self.made < due {
            self.made += 1;
            // The chip's output never goes below 0 V; a capacitor takes the mean away.
            let (left, right) = self.saa.step();
            for (mean, out) in self.means.iter_mut().zip([left, right]) {
                let out = i32::from(out) << 12;
                *mean += (out - *mean) >> 11;
                self.buf.push(((out - *mean) >> 12) as i16);
            }
        }
    }

    fn read(&mut self, addr: u32) -> u16 {
        let addr = addr & 0xFF_FFFE;
        let word = addr as usize >> 1;
        match addr {
            0..0x2_0000 => self.rom[word & 0xFFFF],
            0x20_0000 => self.sticks[0],
            0x40_0000 => self.sticks[1],
            0x60_0000 => u16::from(self.switches & !0x10) | u16::from(self.eeprom.output()) << 4,
            0xFF_C000.. => self.ram[word & 0x1FFF],
            _ => 0,
        }
    }

    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        match addr {
            0xFF_C880 => self.irqs.clear(2),
            0xFF_C882 => self.irqs.clear(6),
            0xFF_C000.. => merge(&mut self.ram[addr as usize >> 1 & 0x1FFF], val, mask),
            0x80_0000 | 0x80_0002 if mask & 0xFF != 0 => {
                self.run_sound(at);
                if addr & 2 == 0 {
                    self.saa.write_data(val as u8);
                } else {
                    self.saa.write_address(val as u8);
                }
            }
            0xA0_0000..=0xA0_000E if mask & 0xFF != 0 => {
                let bit = 1 << (addr >> 1 & 7);
                self.latch = if val & 1 != 0 { self.latch | bit } else { self.latch & !bit };
                let on = |n: u32| self.latch >> n & 1 != 0;
                self.eeprom.wire(on(4), on(5), on(6));
            }
            _ => {}
        }
    }
}

impl M68kBus for Board {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        byte_of(self.read(addr), addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let (val, mask) = byte_lane(addr, val);
        self.write(addr, val, mask, at);
    }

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

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        addr & 0xFF_FFFC == 0xFF_C880
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr & 0xFF_FFFF, 0..0x2_0000 | 0xFF_C000..)
    }
}

/// The board.
struct XorWorldDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: Board,
    /// The tiles' 8 pens of each row, 8 rows a tile.
    tiles: Vec<[u8; 8]>,
    palette: [[u8; 4]; 256],
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl XorWorldDriver {
    fn render(&mut self) {
        let mut pens = [0u8; SIZE.0 * SIZE.1];
        let ram = &self.board.ram;
        for (y, line) in pens.as_chunks_mut::<{ SIZE.0 }>().0.iter_mut().enumerate() {
            let y = y + 16;
            let row = &ram[(y >> 3) * 32..][..32];
            for (span, &w) in line.as_chunks_mut::<8>().0.iter_mut().zip(row) {
                let colour = (w >> 8) as u8 & 0xF0;
                let tile = &self.tiles[usize::from(w & 0x0FFF) * 8 + (y & 7)];
                for (to, pen) in span.iter_mut().zip(tile) {
                    *to = colour | pen;
                }
            }
        }
        for s in ram[0x400..0x440].as_chunks::<2>().0 {
            let left = usize::from(s[0] & 0xFF);
            let top = 240 - i32::from(s[0] >> 8) - 16;
            let colour = (s[1] >> 8) as u8 & 0xF0;
            // A sprite is four tiles: down the left half, then down the right one.
            let first = usize::from(s[1] & 0x0FFC) * 8;
            for py in (-top).max(0)..16.min(SIZE.1 as i32 - top) {
                let line = &mut pens[(top + py) as usize * SIZE.0..][..SIZE.0];
                for half in 0..2 {
                    let row = &self.tiles[first + half * 16 + py as usize];
                    let line = line.get_mut(left + half * 8..).unwrap_or(&mut []);
                    for (to, &pen) in line.iter_mut().zip(row) {
                        if pen != 0 {
                            *to = colour | pen;
                        }
                    }
                }
            }
        }
        for (to, &pen) in self.fb.rgba_mut().as_chunks_mut::<4>().0.iter_mut().zip(&pens) {
            *to = self.palette[usize::from(pen)];
        }
    }
}

impl ArcadeDriver for XorWorldDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Gaelco Xor World (MC68000 @ 10 MHz + SAA1099)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let held = |on: bool, bits: u16| if on { bits } else { 0 };
        let stick = |pad: ArcadePad| {
            [
                ArcadePad::UP,
                ArcadePad::DOWN,
                ArcadePad::RIGHT,
                ArcadePad::LEFT,
                ArcadePad::BTN1,
                ArcadePad::BTN2,
            ]
            .iter()
            .enumerate()
            .fold(0u16, |held, (bit, &button)| held | (u16::from(pad.has(button)) << bit))
        };
        let coins = held(p1.has(ArcadePad::COIN), 0x40) | held(p2.has(ArcadePad::COIN), 0x80);
        let starts = held(p1.has(ArcadePad::START), 0x40) | held(p2.has(ArcadePad::START), 0x80);
        self.board.sticks = [0xFF & !(stick(p1) | coins), 0xFF00 & !((stick(p2) | starts) << 8)];
        let test = input.service_active || p1.has(ArcadePad::TEST);
        let switches = self.board.switches;
        if test {
            self.board.switches &= !0x80;
        }

        let (start, end) = self.clock.bounds(self.cpu.cycles());
        let begin = start.unwrap_or(0);
        for part in 0..TIMER {
            let at = begin + (end - begin) * part / TIMER;
            crate::trace::run_m68k(&mut self.cpu, &mut self.board, at, |_| true);
            if part == 0 && start.is_some() {
                self.board.irqs.raise_on(&mut self.cpu, 2, FrameClock::irq_at(at));
            }
            if at > 0 {
                self.board.irqs.raise_on(&mut self.cpu, 6, FrameClock::irq_at(at));
            }
        }
        crate::trace::run_m68k(&mut self.cpu, &mut self.board, end, |_| true);
        self.board.switches = switches;

        self.board.run_sound(end);
        self.mixer.begin_frame(self.clock.out_samples());
        self.mixer.mix_resampled_stereo(&self.board.buf, SAA_GAIN);
        self.board.buf.clear();
        let _ = self.mixer.finish_frame(false);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        let b = &mut self.board;
        b.ram.fill(0);
        b.irqs = Irqs::default();
        b.saa = Saa1099::new();
        b.buf.clear();
        b.means = [0; 2];
        b.latch = 0;
        b.eeprom.reset_bus();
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
        self.board.switches = DIPS.apply(config)[0];
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GXOR", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            if io.loading() && b.ram.len() != 0x2000 {
                b.ram.resize(0x2000, 0);
                io.fail("Xor World's RAM has another size");
                return;
            }
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.saa.state(io);
            b.made.state(io);
            b.means.state(io);
            b.eeprom.state(io);
            b.latch.state(io);
            self.clock.state(io);
            if io.loading() {
                b.buf.clear();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.board.eeprom.load(data);
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }
}

/// The routine that looks at the marks of the board's check, at 1390, as MAME has it: it clears
/// them. The last word keeps the program's checksum.
const CHECK: [u16; 17] = [
    0x4239, 0x00FF, 0xE196, 0x4239, 0x00FF, 0xE197, 0x4239, 0x00FF, 0xE0BC, 0x41F9, 0x00FF, 0xCFCE,
    0x3E3C, 0x000F, 0x4218, 0x51CF, 0xFFFC,
];

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut rom = rom_words(rom_set.require_region("maincpu")?);
    rom.resize(0x1_0000, 0);
    rom[0x1390 / 2..][..17].copy_from_slice(&CHECK);
    rom[0x1390 / 2 + 17] = 0x4E75;
    rom[0x1390 / 2 + 18] = 0x31FF;

    let gfx = rom_set.require_region("gfx")?;
    let (low, high) = gfx.split_at(gfx.len() / 2);
    let tiles = low
        .as_chunks::<2>()
        .0
        .iter()
        .zip(high.as_chunks::<2>().0)
        .map(|(low, high)| {
            std::array::from_fn(|x| {
                let (low, high, x) = (low[x / 4], high[x / 4], x % 4);
                (high >> (7 - x) & 1) << 3
                    | (high >> (3 - x) & 1) << 2
                    | (low >> (7 - x) & 1) << 1
                    | (low >> (3 - x) & 1)
            })
        })
        .collect();

    let proms = rom_set.require_region("proms")?;
    // Each gun has 220, 470, 1000 and 2200 ohm on its four bits.
    let level =
        |v: u8| [0x0E, 0x1E, 0x44, 0x8F].iter().enumerate().map(|(n, w)| (v >> n & 1) * w).sum();
    let palette = std::array::from_fn(|i| {
        [level(proms[i]), level(proms[0x100 + i]), level(proms[0x200 + i]), 0xFF]
    });

    let mut driver = XorWorldDriver {
        desc: rom_set.desc,
        cpu: M68kCpu::new(),
        board: Board {
            rom,
            ram: vec![0; 0x2000],
            irqs: Irqs::default(),
            saa: Saa1099::new(),
            made: 0,
            buf: Vec::with_capacity(2_200),
            means: [0; 2],
            eeprom: Eeprom93c46::new(true),
            latch: 0,
            clock: CLOCK,
            switches: DIPS.idle[0],
            sticks: [0xFF, 0xFF00],
        },
        tiles,
        palette,
        clock: FrameClock::new(CLOCK, 6_000),
        fb: Framebuffer::new(SIZE.0 as u32, SIZE.1 as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
