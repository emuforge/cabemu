//! Gaelco's 68000 boards of 1994 to 1999 with its custom chip GAE1 or CG-1V, which makes both
//! the pictures and the sound: REF.940411 (Alligator Hunt, Maniac Square), REF.950510 and
//! REF.950906 (World Rally 2, Touch & Go), REF.960419 (Snow Board Championship) and REF.980921
//! (Bang!).
//!
//! A port of MAME 0.289's `src/mame/gaelco/gaelco2.cpp` and `gaelco2_m.cpp` (BSD-3-Clause,
//! Manuel Abadia, David Haywood).
//!
//! Most of the boards have a DS5002FP that shares the upper half of the work RAM and does a part
//! of the game's work; Gaelco also sold some games in a version without it. Two of the boards
//! drive two monitors, for two cabinets side by side. A DIP switch tells the game how many
//! there are, and the picture here is one monitor's or both side by side to match.

use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_board::gun;
use cab_board::m68k::{self, Irqs};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_eeprom::microwire::Eeprom93c66;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    Dips, FrameClock, Layout, Tiles, byte_lane, byte_of, merge, rom_words, wheel_position,
};
use super::gae1::{Gae1, REGS};
use super::gae1_video::{Gae1Video, Memory, Monitor, colour};
use super::mcu::{Mcu, McuSpec, WorkRam, run_together};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "gaelco2";

/// Words of video RAM and of work RAM.
const RAM_WORDS: usize = 0x8000;

/// Microseconds the EEPROM takes to store a word, MAME's figure; the data sheet's is at most 6000.
const EEPROM_US: u64 = 1_750;

/// How a board's controls, latches and interrupts are wired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Alligator Hunt and Maniac Square.
    Standard,
    /// Touch & Go: four players, one or two monitors.
    TouchGo,
    /// World Rally 2: two wheels or joysticks, one or two monitors.
    Wrally2,
    /// Snow Board Championship and the Maniac Square made for its board: settings in an EEPROM.
    SnowBoard,
    /// Bang!: two light guns, settings in an EEPROM.
    Bang,
}

/// A mask ROM whose even and odd bytes are two planes: first byte, bytes, places of the even
/// and the odd ones.
type Split = (usize, usize, usize, usize);

const SPLIT_ALLIGATOR: &[Split] = &[
    (0x000_0000, 0x40_0000, 0x000_0000, 0x040_0000),
    (0x040_0000, 0x40_0000, 0x020_0000, 0x060_0000),
    (0x080_0000, 0x40_0000, 0x080_0000, 0x0C0_0000),
    (0x0C0_0000, 0x40_0000, 0x0A0_0000, 0x0E0_0000),
];
const SPLIT_TOUCHGO: &[Split] = &[
    (0x000_0000, 0x40_0000, 0x000_0000, 0x040_0000),
    (0x040_0000, 0x20_0000, 0x020_0000, 0x060_0000),
    (0x080_0000, 0x40_0000, 0x080_0000, 0x0C0_0000),
];
const SPLIT_SNOWBOARD: &[Split] = &[
    (0x000_0000, 0x40_0000, 0x000_0000, 0x040_0000),
    (0x040_0000, 0x40_0000, 0x020_0000, 0x060_0000),
    (0x080_0000, 0x40_0000, 0x080_0000, 0x0C0_0000),
];
const SPLIT_WRALLY2: &[Split] = &[
    (0x000_0000, 0x40_0000, 0x000_0000, 0x020_0000),
    (0x040_0000, 0x20_0000, 0x040_0000, 0x060_0000),
];

/// What sets a game's board apart.
#[derive(Clone, Copy, Debug)]
struct Spec {
    kind: Kind,
    clock: u64,
    /// Width of one monitor's picture.
    width: usize,
    /// Bytes from one sound ROM bank to the next.
    bank: usize,
    /// Sound ROM banks.
    banks: usize,
    dips: Dips,
    split: &'static [Split],
    /// The DS5002FP's memory control register, on a board that has one.
    mcon: Option<u8>,
}

/// The board of set `name`.
fn spec_for(name: &str) -> Option<Spec> {
    let standard = Spec {
        kind: Kind::Standard,
        clock: 12_000_000,
        width: 320,
        bank: 0x40_0000,
        banks: 4,
        dips: Dips {
            idle: [0xFF, 0xFF],
            free: [0xFF, 0],
            difficulty: (1, 0x03, [0x02, 0x03, 0x01, 0x00]),
        },
        split: SPLIT_ALLIGATOR,
        mcon: None,
    };
    let maniac = Spec { bank: 0x8_0000, banks: 2, split: &[], ..standard };
    let touchgo = Spec {
        kind: Kind::TouchGo,
        clock: 16_000_000,
        width: 480,
        banks: 2,
        // One monitor for four players; the factory's setting is two.
        dips: Dips {
            idle: [0xEF, 0xFF],
            free: [0, 0xFF],
            difficulty: (0, 0x03, [0x02, 0x03, 0x01, 0x00]),
        },
        split: SPLIT_TOUCHGO,
        ..standard
    };
    let snowboard = Spec {
        kind: Kind::SnowBoard,
        clock: 15_000_000,
        width: 384,
        banks: 2,
        split: &[],
        ..standard
    };
    let wrally2 = Spec {
        kind: Kind::Wrally2,
        clock: 13_000_000,
        width: 384,
        bank: 0x20_0000,
        banks: 2,
        dips: Dips {
            idle: [0xDD, 0xFF],
            free: [0, 0x01],
            difficulty: (0, 0xC0, [0x40, 0xC0, 0x80, 0x00]),
        },
        split: &[],
        mcon: Some(0x69),
    };
    Some(match name {
        "aligator" => Spec { mcon: Some(0x19), ..standard },
        "aligatorun" => standard,
        "maniacsq" => maniac,
        "maniacsqa" => Spec { mcon: Some(0x19), ..maniac },
        "maniacsqs" => Spec { kind: Kind::SnowBoard, ..maniac },
        "touchgo" => Spec { mcon: Some(0x19), ..touchgo },
        "touchgoun" => touchgo,
        "snowboar" => snowboard,
        "snowboara" => Spec { split: SPLIT_SNOWBOARD, ..snowboard },
        "bang" => Spec { kind: Kind::Bang, width: 320, bank: 0x20_0000, banks: 4, ..snowboard },
        "wrally2" => wrally2,
        "wrally2a" => Spec { split: SPLIT_WRALLY2, ..wrally2 },
        _ => return None,
    })
}

/// The answer of Snow Board Championship's protection to the last 32 bits written to it.
fn protection(x: u32) -> u16 {
    let low = ((x & 0x0000_0010) << 1)
        | ((x & 0x0000_0800) << 3)
        | ((x & 0x4000_0000) >> 27)
        | ((x & 0x0000_0005) << 6)
        | ((x & 0x0000_0008) << 8)
        | (x & 0x0080_0040).rotate_left(9)
        | ((x & 0x0400_0000) >> 16)
        | ((x & 0x0000_8000) >> 14)
        | ((x & 0x0000_2000) >> 11)
        | ((x & 0x0002_0000) >> 10)
        | ((x & 0x0010_0000) >> 8)
        | ((x & 0x0004_4000) >> 5)
        | ((x & 0x0000_0020) >> 1);
    let high = (x & 0x0000_1400)
        | ((x & 0x1000_0000) >> 26)
        | ((x & 0x0200_0000) >> 24)
        | ((x & 0x0800_0000) >> 21)
        | ((x & 0x0000_0002) << 12)
        | ((x & 0x0100_0000) >> 19)
        | ((x & 0x2000_0000) >> 18)
        | ((x & 0x8000_0000) >> 16)
        | ((x & 0x0020_0000) >> 13)
        | ((x & 0x0001_0000) >> 12)
        | ((x & 0x0008_0000) >> 10)
        | ((x & 0x0000_0200) >> 9)
        | ((x & 0x0040_0000) >> 8)
        | ((x & 0x0000_0080) >> 4)
        | ((x & 0x0000_0100) >> 1);
    let y = (low as u16 ^ 0x0010).wrapping_sub(high as u16 ^ 0x0024) ^ 0x5496;
    let out = (y & 0xC840)
        | ((y & 0x0080) << 2)
        | ((y & 0x0004) << 3)
        | ((y & 0x0008) << 5)
        | ((y & 0x0010) << 8)
        | ((y & 0x0002) << 9)
        | ((y & 0x0001) << 13)
        | ((y & 0x0200) >> 9)
        | ((y & 0x1400) >> 8)
        | ((y & 0x0100) >> 7)
        | ((y & 0x2000) >> 6)
        | ((y & 0x0020) >> 2);
    out.swap_bytes()
}

/// The board behind the 68000's bus.
struct Board {
    spec: Spec,
    rom: Vec<u16>,
    ram: Vec<u16>,
    vram: Vec<u16>,
    /// Video RAM as it was at the last vertical blank.
    shown: Vec<u16>,
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,
    /// RAM behind the palette that some boards have.
    extra: Vec<u16>,
    vregs: [u16; 3],
    irqs: Irqs,
    /// The eight outputs of the 74LS259.
    latch: u8,
    sound: Gae1,
    samples: Vec<u8>,
    clock: u64,
    eeprom: Eeprom93c66,
    /// The cycle at which the EEPROM has stored its last word.
    stored_at: u64,
    /// The last 32 bits written to the protection.
    written: u32,
    /// The words at `300000` to `300006`.
    ports: [u16; 4],
    /// Both wheels' positions, shifted out a bit at a time.
    wheels: [u8; 2],
    adc: [u8; 2],
    /// Each gun's x and y.
    guns: [[u16; 2]; 2],
    /// Bang! asked for its guns' interrupts since the last vertical blank.
    gun_irq: bool,
}

impl Board {
    /// Sets the latch's output `bit`.
    fn set_latch(&mut self, bit: u32, on: bool, at: u64) {
        let was = self.latch;
        self.latch = if on { was | (1 << bit) } else { was & !(1 << bit) };
        let fell = was & !self.latch;
        match self.spec.kind {
            Kind::SnowBoard | Kind::Bang => {
                let level = |n: u32| self.latch >> n & 1 != 0;
                let (di, clk, cs) = (level(4), level(5), level(6));
                self.eeprom.wire(cs, clk, di);
                if self.eeprom.take_programmed() {
                    self.stored_at = at + self.clock * EEPROM_US / 1_000_000;
                }
            }
            Kind::Wrally2 => {
                if fell & 0x20 != 0 {
                    self.adc = self.adc.map(|v| v << 1);
                }
                if fell & 0x40 != 0 {
                    self.adc = self.wheels;
                }
            }
            _ => {}
        }
    }

    #[cold]
    fn read_io(&mut self, addr: u32, at: u64) -> u16 {
        match (self.spec.kind, addr) {
            (_, 0x20_2890..=0x20_28FE) => {
                self.sound.run_to(at, self.clock, &self.samples);
                self.sound.read((addr as usize - 0x20_2890) >> 1)
            }
            (_, 0x21_8004..=0x21_8008) => self.vregs[(addr as usize - 0x21_8004) >> 1],
            (Kind::SnowBoard | Kind::Bang, 0x30_0000) => self.ports[0],
            (Kind::SnowBoard | Kind::Bang, 0x30_0010) => self.ports[1],
            (Kind::SnowBoard | Kind::Bang, 0x30_0020) => {
                let ready = self.eeprom.output() && at >= self.stored_at;
                self.ports[2] & !0x40 | if ready { 0x40 } else { 0 }
            }
            (Kind::SnowBoard, 0x31_0000..=0x31_FFFE) => protection(self.written),
            (Kind::Bang, 0x31_0000..=0x31_0006) => {
                let i = (addr as usize & 6) >> 1;
                self.guns[i & 1][i >> 1]
            }
            (Kind::Standard, 0x30_0000 | 0x30_0002) => self.ports[(addr as usize & 2) >> 1],
            (Kind::Standard, 0x32_0000) => self.ports[2],
            (Kind::TouchGo, 0x30_0000..=0x30_0006) => self.ports[(addr as usize & 6) >> 1],
            (Kind::Wrally2, 0x30_0000..=0x30_0006) => {
                let i = (addr as usize & 6) >> 1;
                // The wheels' converters answer on one line each.
                let bit = match i {
                    0 => u16::from(self.adc[0] >> 7) << 6,
                    2 => u16::from(self.adc[1] >> 7) << 6,
                    _ => return self.ports[i],
                };
                self.ports[i] & !0x40 | bit
            }
            _ => 0,
        }
    }

    #[cold]
    fn write_io(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match (self.spec.kind, addr) {
            (_, 0x20_2890..=0x20_28FE) => {
                self.sound.run_to(at, self.clock, &self.samples);
                self.sound.write((addr as usize - 0x20_2890) >> 1, val, mask);
            }
            (_, 0x21_8004..=0x21_8008) => {
                merge(&mut self.vregs[(addr as usize - 0x21_8004) >> 1], val, mask);
            }
            (Kind::SnowBoard | Kind::Bang, 0x30_0000..=0x30_000E) if mask & 0xFF != 0 => {
                self.set_latch(addr >> 1 & 7, val & 1 != 0, at);
            }
            (Kind::SnowBoard, 0x31_0000..=0x31_FFFE) => {
                self.written = (self.written << 16) | u32::from(val);
            }
            (Kind::Bang, 0x31_0000) => self.gun_irq = true,
            (Kind::TouchGo, _) if addr & 0xFF_FFC6 == 0x50_0000 => {
                self.set_latch(addr >> 3 & 7, val & 1 != 0, at);
            }
            (Kind::Wrally2, _) if addr & 0xFF_FFC6 == 0x40_0000 => {
                self.set_latch(addr >> 3 & 7, val & 1 != 0, at);
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        let word = addr as usize >> 1;
        match addr >> 16 {
            0x00..=0x0F => self.rom[word & (self.rom.len() - 1)],
            0xFE => self.ram[word & (RAM_WORDS - 1)],
            0x20 if !(0x20_2890..0x20_2900).contains(&addr) => self.vram[word & (RAM_WORDS - 1)],
            0x21 if addr < 0x21_2000 => self.palette_ram[word & 0xFFF],
            0x21 if addr < 0x21_4000 => self.extra[word & 0xFFF],
            _ => self.read_io(addr, at),
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        let word = addr as usize >> 1;
        match addr >> 16 {
            0xFE => merge(&mut self.ram[word & (RAM_WORDS - 1)], val, mask),
            0x20 if !(0x20_2890..0x20_2900).contains(&addr) => {
                merge(&mut self.vram[word & (RAM_WORDS - 1)], val, mask);
            }
            0x21 if addr < 0x21_2000 => {
                let w = &mut self.palette_ram[word & 0xFFF];
                merge(w, val, mask);
                self.palette[word & 0xFFF] = colour(*w);
            }
            0x21 if addr < 0x21_4000 => merge(&mut self.extra[word & 0xFFF], val, mask),
            _ => self.write_io(addr, val, mask, at),
        }
    }
}

impl M68kBus for Board {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        byte_of(self.read(addr, at), addr)
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.read(addr, at)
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
        matches!(addr >> 16 & 0xFF, 0x00..=0x0F | 0xFE)
    }
}

impl WorkRam for Board {
    fn work_ram(&mut self) -> &mut [u16] {
        &mut self.ram
    }
}

/// A board of this family and its processors.
struct Gaelco2Driver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: Board,
    mcu: Option<Mcu>,
    video: Gae1Video,
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
    switches: [u8; 2],
    levers: [LowHigh; 2],
}

/// `pad`'s stick, three buttons and start as the boards wire them.
fn stick(pad: ArcadePad) -> u16 {
    [
        ArcadePad::UP,
        ArcadePad::DOWN,
        ArcadePad::RIGHT,
        ArcadePad::LEFT,
        ArcadePad::BTN1,
        ArcadePad::BTN2,
        ArcadePad::BTN3,
        ArcadePad::START,
    ]
    .iter()
    .enumerate()
    .fold(0, |held, (bit, &button)| held | (u16::from(pad.has(button)) << bit))
}

impl Gaelco2Driver {
    /// How many monitors the switches say there are.
    fn monitors(&self) -> usize {
        match self.board.spec.kind {
            Kind::TouchGo if self.switches[0] & 0x30 == 0 => 2,
            Kind::Wrally2 if self.switches[0] & 0x20 != 0 => 2,
            _ => 1,
        }
    }

    /// The boards' input words for this frame.
    fn read_controls(&mut self, input: &FrameInput) {
        let held = |on: bool, bits: u16| if on { bits } else { 0 };
        let pads = input.pads;
        let test = input.service_active || pads[0].has(ArcadePad::TEST);
        let service = pads[0].has(ArcadePad::SERVICE);
        let coin = |player: usize, bit: u16| held(pads[player].has(ArcadePad::COIN), bit);
        let [sw1, sw2] = self.switches.map(|sw| u16::from(sw) << 8);
        let with = |switches: u16, pad: usize| switches | (0xFF & !stick(pads[pad]));
        self.board.ports = match self.board.spec.kind {
            Kind::Standard => [
                with(sw1, 0),
                with(sw2 & !held(test, 0x8000), 1),
                !(coin(0, 1) | coin(1, 2) | held(service, 0x20)),
                0,
            ],
            Kind::TouchGo => [
                with(sw1 & !held(test, 0x8000), 0),
                with(sw2, 1),
                with(
                    0xFF00 & !(coin(0, 0x100) | coin(1, 0x200) | coin(2, 0x400) | coin(3, 0x800)),
                    2,
                ),
                with(0xFF00 & !held(service, 0x100), 3),
            ],
            Kind::Wrally2 => {
                let mut words = [0u16; 2];
                for (player, word) in words.iter_mut().enumerate() {
                    let drive = Drive::read(input, player);
                    self.levers[player].step(drive);
                    self.board.wheels[player] = wheel_position(drive);
                    let pad = pads[player];
                    let low = held(pad.has(ArcadePad::UP), 0x01)
                        | held(pad.has(ArcadePad::DOWN), 0x02)
                        | held(drive.right_on(), 0x04)
                        | held(drive.left_on(), 0x08)
                        | held(drive.gas_on(), 0x10)
                        | held(pad.has(ArcadePad::START), 0x80);
                    *word = 0xDF & !low | held(self.levers[player].high(), 0x20);
                }
                [
                    (sw1 & !held(test, 0x100)) | words[0],
                    sw2 | 0xFF,
                    (0xFF00 & !(coin(0, 0x100) | coin(1, 0x400))) | words[1],
                    !held(service, 0x100),
                ]
            }
            Kind::SnowBoard | Kind::Bang => {
                let common = coin(0, 1)
                    | coin(1, 2)
                    | held(test, 4)
                    | held(service, 8)
                    | held(pads[0].has(ArcadePad::START), 0x10)
                    | held(pads[1].has(ArcadePad::START), 0x20);
                if self.board.spec.kind == Kind::Bang {
                    let guns = [input.guns[0], input.guns[1]];
                    // The counters start one column and two lines before the picture's corner.
                    self.board.guns =
                        guns.map(|g| [g.pixel_x(320) as u16 + 1, (g.pixel_y(240) as u16) + 2]);
                    [held(!guns[0].fire, 0x80), held(!guns[1].fire, 0x80), 0xFF & !common, 0]
                } else {
                    [!(stick(pads[0]) & 0x7F), !(stick(pads[1]) & 0x7F), 0xFF & !common, 0]
                }
            }
        };
    }
}

impl ArcadeDriver for Gaelco2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mcu = if self.mcu.is_some() { " + DS5002FP" } else { "" };
        format!("Gaelco GAE1 (MC68000 @ {} MHz{mcu})", self.board.spec.clock / 1_000_000)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, _render_audio: bool) {
        self.read_controls(input);
        // A frame starts at vertical blank (`cab_board::frame`): the sprites are latched and
        // most boards interrupt.
        let (start, end) = self.clock.bounds(self.cpu.cycles());
        if let Some(start) = start {
            self.board.shown.copy_from_slice(&self.board.vram);
            let level = if self.board.spec.kind == Kind::Bang { 2 } else { 6 };
            self.board.irqs.raise_on(&mut self.cpu, level, FrameClock::irq_at(start));
        }
        if self.board.spec.kind == Kind::Bang {
            // Every 64 of the 512 lines, the guns' interrupt until the next vertical blank, once
            // the game has asked for it.
            self.board.gun_irq = false;
            let begin = start.unwrap_or(0);
            for part in 1..8 {
                let at = begin + (end - begin) * part / 8;
                run_together(&mut self.cpu, &mut self.board, &mut self.mcu, at);
                if self.board.gun_irq {
                    self.board.irqs.raise_on(&mut self.cpu, 4, FrameClock::irq_at(at));
                }
            }
        }
        run_together(&mut self.cpu, &mut self.board, &mut self.mcu, end);

        if let Some(mcu) = &mut self.mcu {
            mcu.keep_scratch();
        }

        let monitors = self.monitors();
        let b = &mut self.board;
        b.sound.run_to(end, b.clock, &b.samples);
        self.mixer.begin_frame(self.clock.out_samples());
        let crossed = matches!(b.spec.kind, Kind::TouchGo | Kind::Wrally2);
        b.sound.mix(&mut self.mixer, crossed);
        let _ = self.mixer.finish_frame(false);

        if render_video {
            let memory = Memory {
                vram: &b.vram,
                sprites: &b.shown,
                vregs: [b.vregs[0], b.vregs[1]],
                palette: &b.palette,
            };
            let width = b.spec.width;
            let dual = matches!(b.spec.kind, Kind::TouchGo | Kind::Wrally2);
            for n in 0..monitors {
                let monitor = if dual { Monitor::One(n) } else { Monitor::Only };
                let rgba = self.fb.rgba_mut();
                self.video.render(&memory, monitor, rgba, width * monitors, width * n);
            }
        }
    }

    fn reset(&mut self) {
        let at = self.cpu.cycles();
        let b = &mut self.board;
        for words in [&mut b.ram, &mut b.vram, &mut b.shown, &mut b.palette_ram, &mut b.extra] {
            words.fill(0);
        }
        b.palette.fill([0, 0, 0, 0xFF]);
        b.vregs = [0; 3];
        b.irqs = Irqs::default();
        (b.latch, b.written, b.gun_irq, b.stored_at) = (0, 0, false, 0);
        b.adc = [0; 2];
        b.sound.reset(at, b.clock);
        let mut eeprom = Eeprom93c66::new_x16();
        eeprom.load(b.eeprom.data());
        b.eeprom = eeprom;
        if let Some(mcu) = &mut self.mcu {
            mcu.reset(at);
        }
        self.levers = Default::default();
        m68k::reset(&mut self.cpu, b);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let width = (self.board.spec.width * self.monitors()) as u32;
        VideoFrame { width, height: 240, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
        let switches = self.board.spec.dips.apply(config);
        if switches != self.switches {
            self.switches = switches;
            let width = self.board.spec.width * self.monitors();
            self.fb = Framebuffer::new(width as u32, 240);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GAE1", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            for words in [&mut b.ram, &mut b.vram, &mut b.shown, &mut b.palette_ram, &mut b.extra] {
                let size = words.len();
                words.state(io);
                if io.loading() && words.len() != size {
                    words.resize(size, 0);
                    io.fail("a Gaelco board's RAM has another size");
                    return;
                }
            }
            b.vregs.state(io);
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.latch.state(io);
            b.sound.state(io);
            b.eeprom.state(io);
            b.stored_at.state(io);
            b.written.state(io);
            b.adc.state(io);
            b.gun_irq.state(io);
            for lever in &mut self.levers {
                lever.state(io);
            }
            if let Some(mcu) = &mut self.mcu {
                mcu.state(io);
            }
            self.clock.state(io);
            if io.loading() {
                for (to, &w) in b.palette.iter_mut().zip(&b.palette_ram) {
                    *to = colour(w);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if let Some(mcu) = &self.mcu {
            return Some(mcu.kept());
        }
        matches!(self.board.spec.kind, Kind::SnowBoard | Kind::Bang)
            .then(|| self.board.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        match &mut self.mcu {
            Some(mcu) => mcu.load_kept(data, self.cpu.cycles()),
            None => _ = self.board.eeprom.load(data),
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }

    fn light_guns(&self) -> usize {
        if self.board.spec.kind == Kind::Bang { 2 } else { 0 }
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.board.spec.kind {
            // The first cabinet's switch: wheel and gear lever, or joystick.
            Kind::Wrally2 if self.switches[0] & 0x08 == 0 => {
                drive::hints(Shifter::LowHigh, false, &[])
            }
            Kind::Wrally2 => drive::hints(Shifter::None, false, &[]),
            Kind::Bang => gun::hints(false, false),
            _ => Vec::new(),
        }
    }
}

/// Creates the board of `rom_set`.
///
/// # Errors
/// When a ROM region is missing or the set has no board here.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = rom_set.desc;
    let spec = spec_for(desc.shortname)
        .or_else(|| spec_for(desc.parent?))
        .ok_or_else(|| format!("no Gaelco board for '{}'", desc.shortname))?;
    let mut gfx = rom_set.region("gfx").unwrap_or(&[]).to_vec();
    if !spec.split.is_empty() {
        let masked = rom_set.require_region("gfx_temp")?;
        if gfx.is_empty() {
            // Alligator Hunt's tiles have four planes; the fifth is empty.
            gfx.resize(masked.len() / 4 * 5, 0);
        }
        for &(from, bytes, even, odd) in spec.split {
            for (i, pair) in masked[from..from + bytes].as_chunks::<2>().0.iter().enumerate() {
                gfx[even + i] = pair[0];
                gfx[odd + i] = pair[1];
            }
        }
    }
    let fifth = gfx.len() / 5 * 8;
    let planes = [fifth * 4, fifth * 3, fifth * 2, fifth, 0];
    let layout = Layout { planes: &planes, halves: [0, 128], row: 8, stride: 256 };
    let tiles = Tiles::new(&gfx, gfx.len() / 5 / 32, &layout);
    // The sound banks lie in the first planes.
    let mut samples = gfx;
    samples.truncate(spec.bank * spec.banks);

    let mcu = match spec.mcon {
        Some(mcon) => Some(Mcu::new(
            McuSpec { mcon, mask: 0x7FFF, from: 0x8000, shared: 0x4000 },
            rom_set.require_region("gaelco_ds5002fp:sram")?,
            rom_set.region("gaelco_ds5002fp:mcu:internal").unwrap_or(&[]),
        )),
        None => None,
    };
    let mut banks = [0; 4];
    for (n, at) in banks.iter_mut().enumerate().take(spec.banks) {
        *at = n * spec.bank;
    }
    let mut driver = Gaelco2Driver {
        desc,
        cpu: M68kCpu::new(),
        board: Board {
            spec,
            rom: rom_words(rom_set.require_region("maincpu")?),
            ram: vec![0; RAM_WORDS],
            vram: vec![0; RAM_WORDS],
            shown: vec![0; RAM_WORDS],
            palette_ram: vec![0; 0x1000],
            palette: vec![[0, 0, 0, 0xFF]; 0x1000],
            extra: vec![0; 0x1000],
            vregs: [0; 3],
            irqs: Irqs::default(),
            latch: 0,
            sound: Gae1::new(banks),
            samples,
            clock: spec.clock,
            eeprom: Eeprom93c66::new_x16(),
            stored_at: 0,
            written: 0,
            ports: [0xFFFF; 4],
            wheels: [0x80; 2],
            adc: [0; 2],
            guns: [[0; 2]; 2],
            gun_irq: false,
        },
        mcu,
        video: Gae1Video::new(tiles, spec.width),
        clock: FrameClock::new(spec.clock, 5_910),
        fb: Framebuffer::new(spec.width as u32, 240),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        switches: [0; 2],
        levers: Default::default(),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}

const _: () = assert!(REGS * 2 == 0x70);
