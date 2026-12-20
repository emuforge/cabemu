//! Gaelco's 68000 boards of 1991 to 1995 with its first video hardware: REF.901112 (Big
//! Karnak), REF.922804 (Squash, Thunder Hoop, Biomechanical Toy, Maniac Square, Last KM),
//! REF.930217 (World Rally), REF.931021 (Glass), REF.940411 (TH Strikes Back) and REF.940531
//! (Target Hits).
//!
//! A port of MAME 0.289's `src/mame/gaelco/gaelco.cpp`, `wrally.cpp`, `glass.cpp`,
//! `thoop2.cpp` and `targeth.cpp` (BSD-3-Clause, Manuel Abadia, Mike Coates, Nicola Salmoria,
//! Miguel Angel Horna, David Haywood, Peter Ferrie).
//!
//! The boards share one memory map with small differences: ROM at 0, both layers' tile words
//! from `100000`, scroll registers at `108000`, colours at `200000`, sprites at `440000`, the
//! controls, switches, latches and sound at `700000` and the work RAM at the top. From World
//! Rally on, a DS5002FP shares that RAM and does a part of the game's work.

use cab_board::drive::{self, Drive, LowHigh, Shifter};
use cab_board::gun;
use cab_board::m68k::{self, Irqs};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    BankedOki, Dips, FrameClock, Layout, OKI_GAIN, Tiles, byte_lane, byte_of, merge, rom_words,
    wheel_position,
};
use super::crypt::VramCrypt;
use super::karnak_sound::KarnakSound;
use super::mcu::{Mcu, McuSpec, WorkRam, run_together};
use super::type1_video::{Mixing, TileFormat, Type1Video, VideoMemory, VideoSpec, colour};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// The driver's name.
pub const DRIVER_ID: &str = "gaelco_type1";

/// What the controls, latches and interrupts of a board are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Big Karnak: a 6809 makes the sound.
    Karnak,
    /// Squash, Thunder Hoop, Maniac Square and Biomechanical Toy.
    Standard,
    /// Last KM: a pedal and two gear buttons.
    LastKm,
    /// World Rally.
    Wrally,
    /// Glass.
    Glass,
    /// TH Strikes Back.
    Thoop2,
    /// Target Hits: two light guns.
    Targeth,
}

/// What sets a game's board apart.
#[derive(Clone, Copy, Debug)]
struct Spec {
    kind: Kind,
    clock: u64,
    refresh_x100: u64,
    /// First address and words of the work RAM.
    ram: (u32, usize),
    palette_words: usize,
    video: VideoSpec,
    crypt: Option<(u16, u16)>,
    dips: Dips,
    mcu: Option<McuSpec>,
}

const fn type1(front: u16, karnak: bool) -> VideoSpec {
    VideoSpec {
        tiles: TileFormat::Type1,
        mixing: Mixing::Priorities { front, karnak },
        columns: 32,
        left: 0,
        top: 16,
        offsets: [(4, 0), (0, 0)],
        size: (320, 240),
    }
}

/// The board of set `name`.
fn spec_for(name: &str) -> Option<Spec> {
    let standard = Spec {
        kind: Kind::Standard,
        clock: 12_000_000,
        refresh_x100: 5_742,
        ram: (0xFF_0000, 0x8000),
        palette_words: 0x400,
        video: VideoSpec { mixing: Mixing::Maniacsq, ..type1(0x38, false) },
        crypt: None,
        dips: Dips {
            idle: [0xFF, 0xFB],
            free: [0xFF, 0],
            difficulty: (1, 0xC0, [0x40, 0xC0, 0x80, 0x00]),
        },
        mcu: None,
    };
    Some(match name {
        "bigkarnk" => Spec {
            kind: Kind::Karnak,
            refresh_x100: 5_874,
            ram: (0xFF_8000, 0x4000),
            video: type1(0x38, true),
            dips: Dips {
                idle: [0xFF, 0xCE],
                free: [0xFF, 0],
                difficulty: (1, 0x07, [0x07, 0x06, 0x03, 0x00]),
            },
            ..standard
        },
        "biomtoy" => standard,
        "maniacsp" => Spec { dips: Dips { idle: [0xFF, 0xF5], ..standard.dips }, ..standard },
        "lastkm" => Spec {
            kind: Kind::LastKm,
            dips: Dips { idle: [0xFF, 0xFF], free: [0xF0, 0], difficulty: (1, 0, [0; 4]) },
            ..standard
        },
        "squash" => Spec {
            clock: 10_000_000,
            video: type1(0x3C, false),
            crypt: Some((0x0F, 0x4228)),
            dips: Dips {
                idle: [0xFF, 0xDF],
                free: [0x80, 0],
                difficulty: (1, 0x03, [0x02, 0x03, 0x01, 0x00]),
            },
            ..standard
        },
        "thoop" => Spec {
            video: type1(0x38, false),
            crypt: Some((0x0E, 0x4228)),
            dips: Dips {
                idle: [0xFF, 0xCF],
                free: [0x80, 0],
                difficulty: (1, 0x03, [0x03, 0x02, 0x01, 0x00]),
            },
            ..standard
        },
        "wrally" => Spec {
            kind: Kind::Wrally,
            refresh_x100: 6_000,
            ram: (0xFE_C000, 0x2000),
            palette_words: 0x2000,
            video: VideoSpec {
                tiles: TileFormat::Wrally,
                mixing: Mixing::Wrally,
                columns: 64,
                left: 8,
                size: (368, 232),
                ..type1(0, false)
            },
            crypt: Some((0x1F, 0x522A)),
            dips: Dips { idle: [0xDF, 0xFF], free: [0, 0x80], difficulty: (0, 0x03, NORMAL_HIGH) },
            mcu: Some(McuSpec { mcon: 0x88, mask: 0x3FFF, from: 0, shared: 0 }),
            ..standard
        },
        "glass" => Spec {
            kind: Kind::Glass,
            ram: (0xFE_C000, 0x2000),
            video: VideoSpec {
                tiles: TileFormat::Glass,
                mixing: Mixing::Glass,
                size: (368, 240),
                ..type1(0, false)
            },
            dips: Dips { idle: [0xFF, 0xFF], free: [0x80, 0], difficulty: (1, 0x03, NORMAL_HIGH) },
            mcu: Some(McuSpec { mcon: 0x29, mask: 0x3FFF, from: 0, shared: 0 }),
            ..standard
        },
        "thoop2" => Spec {
            kind: Kind::Thoop2,
            refresh_x100: 5_924,
            ram: (0xFE_0000, 0x8000),
            video: VideoSpec { tiles: TileFormat::Thoop2, ..type1(0x38, true) },
            dips: Dips { idle: [0xFF, 0xFF], free: [0x80, 0], difficulty: (1, 0x03, NORMAL_HIGH) },
            mcu: Some(McuSpec { mcon: 0x79, mask: 0x7FFF, from: 0x8000, shared: 0x4000 }),
            ..standard
        },
        "targeth" => Spec {
            kind: Kind::Targeth,
            refresh_x100: 6_000,
            ram: (0xFE_0000, 0x8000),
            video: VideoSpec {
                tiles: TileFormat::Targeth,
                mixing: Mixing::Targeth,
                columns: 64,
                left: 24,
                size: (336, 232),
                ..type1(0, false)
            },
            dips: Dips {
                idle: [0xFF, 0xFF],
                free: [0x80, 0],
                difficulty: (1, 0x03, [0x01, 0x03, 0x02, 0x00]),
            },
            mcu: Some(McuSpec { mcon: 0x49, mask: 0x7FFF, from: 0x8000, shared: 0x4000 }),
            ..standard
        },
        _ => return None,
    })
}

/// The difficulty switches that most of the boards have: easy, normal, hard, hardest.
const NORMAL_HIGH: [u8; 4] = [0x02, 0x03, 0x01, 0x00];

/// The board behind the 68000's bus.
struct Board {
    spec: Spec,
    rom: Vec<u16>,
    ram: Vec<u16>,
    vram: Vec<u16>,
    vregs: [u16; 4],
    palette_ram: Vec<u16>,
    palette: Vec<[u8; 4]>,
    sprites: Vec<u16>,
    crypt: Option<VramCrypt>,
    irqs: Irqs,
    /// The eight outputs of the 74LS259.
    latch: u8,
    oki: BankedOki,
    karnak: Option<KarnakSound>,
    /// The 68000's clock, for the sound chips.
    clock: u64,
    /// The words at `700000` to `700008`.
    ports: [u16; 5],
    switches: [u8; 2],
    /// World Rally's two wheels, and their converter's registers.
    wheels: [u8; 2],
    adc: [u8; 2],
    /// Target Hits's guns: x and y of each.
    guns: [u16; 4],
    blitter: Blitter,
}

/// Glass's blitter: five bits written one after another choose a picture.
#[derive(Default)]
struct Blitter {
    command: u8,
    bits: u8,
    /// The pictures' ROM.
    rom: Vec<u8>,
    /// The picture shown, 320x200 pens (empty: none).
    shown: Vec<u8>,
}

impl Blitter {
    fn write(&mut self, bit: u8) {
        self.command = (self.command << 1 | bit & 1) & 0x1F;
        self.bits += 1;
        if self.bits == 5 {
            self.bits = 0;
            self.show();
        }
    }

    /// Takes the picture that the command names.
    fn show(&mut self) {
        self.shown.clear();
        if self.command & 0x18 != 0 {
            let first = usize::from(self.command & 0x0F) * 0x1_0000 + 0x140;
            let picture = self.rom.get(first..first + 320 * 200).unwrap_or(&[]);
            self.shown.extend_from_slice(picture);
        }
    }
}

impl Board {
    /// A board of 1993 on, with a DS5002FP or a place for one.
    const fn mcu_board(&self) -> bool {
        matches!(self.spec.kind, Kind::Wrally | Kind::Glass | Kind::Thoop2 | Kind::Targeth)
    }

    /// The 68000's read of `700000` and up, where the boards differ.
    #[cold]
    fn read_io(&mut self, addr: u32, at: u64) -> u16 {
        match addr & 0xFF_FFFE {
            a @ 0x10_8000..=0x10_8006 if self.spec.kind == Kind::Targeth => {
                self.guns[(a as usize & 7) >> 1]
            }
            0x70_0008 if self.spec.kind == Kind::Wrally => {
                let bit = |n: usize| u16::from(self.adc[n] >> 7) << (2 + n);
                self.ports[4] & !0x0C | bit(0) | bit(1)
            }
            0x70_000A if self.spec.kind == Kind::Targeth => self.ports[4] << 8,
            0x70_0000..=0x70_0008 => self.ports[(addr as usize & 0xF) >> 1],
            0x70_000E if self.karnak.is_none() => {
                self.oki.run_to(at, self.clock);
                u16::from(self.oki.read())
            }
            _ => 0,
        }
    }

    /// The 68000's write to a register.
    #[cold]
    fn write_io(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        match addr & 0xFF_FFFE {
            a @ 0x10_8000..=0x10_8006 => merge(&mut self.vregs[(a as usize & 7) >> 1], val, mask),
            0x10_8008 if self.spec.kind == Kind::Glass => self.irqs.clear(6),
            0x10_800C if !self.mcu_board() => self.irqs.clear(6),
            0x70_0008 if self.spec.kind == Kind::Glass => self.blitter.write(val as u8),
            0x70_000C if mask & 0xFF != 0 => {
                self.oki.run_to(at, self.clock);
                self.oki.set_bank(val as u8 & 0x0F);
            }
            0x70_000E if mask & 0xFF != 0 => match &mut self.karnak {
                Some(sound) => {
                    sound.run_to(at, self.clock);
                    sound.send(val as u8);
                }
                None => {
                    self.oki.run_to(at, self.clock);
                    self.oki.write(val as u8);
                }
            },
            a if a & 0xFF_FF8F == 0x70_000A && mask & 0xFF != 0 => {
                let bit = 1 << ((a >> 4) & 7);
                let was = self.latch;
                self.latch = if val & 1 != 0 { was | bit } else { was & !bit };
                // World Rally reads its wheels a bit at a time.
                let fell = was & !self.latch;
                if fell & 0x40 != 0 {
                    self.adc = self.wheels;
                }
                if fell & 0x80 != 0 {
                    self.adc = self.adc.map(|v| v << 1);
                }
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn read(&mut self, addr: u32, at: u64) -> u16 {
        let addr = addr & 0xFF_FFFE;
        if addr < 0x10_0000 {
            return self.rom.get(addr as usize >> 1).copied().unwrap_or(0);
        }
        let in_ram = addr.wrapping_sub(self.spec.ram.0) as usize >> 1;
        if let Some(&w) = self.ram.get(in_ram) {
            return w;
        }
        match addr >> 16 {
            0x10 if addr < 0x10_4000 => self.vram[(addr as usize & 0x3FFF) >> 1],
            0x20 => self.palette_ram.get((addr as usize & 0xFFFF) >> 1).copied().unwrap_or(0),
            0x44 if addr < 0x44_1000 => self.sprites[(addr as usize & 0xFFF) >> 1],
            _ => self.read_io(addr, at),
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u32, val: u16, mask: u16, at: u64) {
        let addr = addr & 0xFF_FFFE;
        let in_ram = addr.wrapping_sub(self.spec.ram.0) as usize >> 1;
        if let Some(w) = self.ram.get_mut(in_ram) {
            merge(w, val, mask);
            return;
        }
        match addr >> 16 {
            0x10 if addr < 0x10_4000 => {
                let offset = (addr as usize & 0x3FFF) >> 1;
                let val = match &mut self.crypt {
                    Some(crypt) => crypt.write(offset as u32, val, at),
                    None => val,
                };
                merge(&mut self.vram[offset], val, mask);
            }
            0x20 => {
                let i = (addr as usize & 0xFFFF) >> 1;
                if let Some(w) = self.palette_ram.get_mut(i) {
                    merge(w, val, mask);
                    self.palette[i] = colour(self.spec.video.tiles, *w);
                }
            }
            0x44 if addr < 0x44_1000 => {
                merge(&mut self.sprites[(addr as usize & 0xFFF) >> 1], val, mask);
            }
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

    // The video RAM's encryption sees which word comes first.
    #[inline(always)]
    fn write_long_low_first(&mut self, addr: u32, val: u32, at: u64) {
        self.write(addr.wrapping_add(2), val as u16, 0xFFFF, at);
        self.write(addr, (val >> 16) as u16, 0xFFFF, at);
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
        // The older boards hold the interrupt until the game writes its register.
        if self.mcu_board() && self.spec.kind != Kind::Glass {
            self.irqs.clear(level);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        addr & 0xFF_FFF8 == 0x10_8008
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let addr = addr & 0xFF_FFFF;
        addr < 0x10_0000 || addr.wrapping_sub(self.spec.ram.0) < self.spec.ram.1 as u32 * 2
    }
}

impl WorkRam for Board {
    fn work_ram(&mut self) -> &mut [u16] {
        &mut self.ram
    }
}

/// A board of this family and its processors.
struct Type1Driver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: Board,
    mcu: Option<Mcu>,
    video: Type1Video,
    clock: FrameClock,
    fb: Framebuffer,
    mixer: AudioMixer,
    levers: [LowHigh; 2],
}

/// `pad`'s stick and buttons as the boards wire them: up, down, right, left, button 2, 1.
fn stick(pad: ArcadePad) -> u16 {
    [
        ArcadePad::UP,
        ArcadePad::DOWN,
        ArcadePad::RIGHT,
        ArcadePad::LEFT,
        ArcadePad::BTN2,
        ArcadePad::BTN1,
    ]
    .iter()
    .enumerate()
    .fold(0, |held, (bit, &button)| held | (u16::from(pad.has(button)) << bit))
}

impl Type1Driver {
    /// The boards' input words for this frame.
    fn read_controls(&mut self, input: &FrameInput) {
        let [p1, p2] = [input.pads[0], input.pads[1]];
        let held = |on: bool, bits: u16| if on { bits } else { 0 };
        let test = input.service_active || p1.has(ArcadePad::TEST);
        let service = held(p1.has(ArcadePad::SERVICE), 1);
        let coins = held(p1.has(ArcadePad::COIN), 0x40) | held(p2.has(ArcadePad::COIN), 0x80);
        let starts = held(p1.has(ArcadePad::START), 0x40) | held(p2.has(ArcadePad::START), 0x80);
        let [sw1, sw2] = self.board.switches.map(u16::from);
        self.board.ports = match self.board.spec.kind {
            Kind::Karnak => [
                sw1,
                sw2 & !held(test, 0x80),
                0xFF & !(stick(p1) | coins),
                0xFF & !(stick(p2) | starts),
                0xFF & !service,
            ],
            Kind::Standard => {
                // Maniac Square and Biomechanical Toy have the test switch at the other end.
                let first = matches!(self.board.spec.video.mixing, Mixing::Maniacsq);
                [
                    sw2 & !held(test, if first { 0x01 } else { 0x80 }),
                    sw1,
                    0xFF & !(stick(p1) | coins),
                    0xFF & !(stick(p2) | starts),
                    0,
                ]
            }
            Kind::LastKm => {
                let pedal = p1.has(ArcadePad::BTN1)
                    || p1.has(ArcadePad::BTN3)
                    || input.drive.pedal(input.triggers[0][1]) >= cab_board::drive::PEDAL_DOWN;
                // Either gear button starts a race, so Start is one too.
                let up = [ArcadePad::BTN6, ArcadePad::BTN2, ArcadePad::START];
                let gears =
                    held(up.iter().any(|&b| p1.has(b)), 0x10) | held(p1.has(ArcadePad::BTN5), 0x20);
                [sw2 & !held(test, 0x01), sw1, 0xFF & !(held(pedal, 0x02) | gears | coins), 0xFF, 0]
            }
            Kind::Wrally => self.wrally_controls(input, sw1, sw2, test),
            Kind::Glass => [
                sw2 & !held(test, 0x80),
                sw1,
                0xFF & !(stick(p1) | coins),
                !(stick(p2)
                    | starts
                    | held(p1.has(ArcadePad::BTN3), 0x100)
                    | held(p2.has(ArcadePad::BTN3), 0x200)),
                0,
            ],
            Kind::Thoop2 => [
                sw2 & !held(test, 0x80),
                sw1,
                0xFF & !(stick(p1) | coins),
                0xFF & !(stick(p2) | starts),
                0xFF & !(service
                    | held(p1.has(ArcadePad::BTN3), 4)
                    | held(p2.has(ArcadePad::BTN3), 8)),
            ],
            Kind::Targeth => {
                let [g1, g2] = [input.guns[0], input.guns[1]];
                let (w, h) = self.board.spec.video.size;
                let at = |g: gun::GunInput| {
                    [g.pixel_x(w as u32) as u16 + 45, g.pixel_y(h as u32) as u16 + 14]
                };
                let ([x1, y1], [x2, y2]) = (at(g1), at(g2));
                self.board.guns = [x1, y1, x2, y2];
                let buttons = held(g1.fire, 0x10) | held(g2.fire, 0x20);
                [
                    sw2 & !held(test, 0x80),
                    sw1,
                    0,
                    0xFF & !(coins >> 6 | buttons | starts),
                    0xFF & !(service | held(g1.second, 4) | held(g2.second, 8)),
                ]
            }
        };
    }

    /// Whether World Rally's switches say that it has wheels, not joysticks.
    fn has_wheels(&self) -> bool {
        self.board.switches[0] & 0x18 != 0x18
    }

    /// World Rally's input words: two joysticks, or two wheels with a gear lever that is low
    /// when its line is, as the switches say. With joysticks the lever's lines rest.
    fn wrally_controls(&mut self, input: &FrameInput, sw1: u16, sw2: u16, test: bool) -> [u16; 5] {
        let held = |on: bool, bits: u16| if on { bits } else { 0 };
        let mut sticks = 0u16;
        let wheels = self.has_wheels();
        for player in 0..2 {
            let drive = Drive::read(input, player);
            self.levers[player].step(drive);
            self.board.wheels[player] = wheel_position(drive);
            let pad = input.pads[player];
            let low = held(pad.has(ArcadePad::UP), 0x01)
                | held(pad.has(ArcadePad::DOWN), 0x02)
                | held(drive.right_on(), 0x04)
                | held(drive.left_on(), 0x08)
                | held(if wheels { !self.levers[player].high() } else { player == 0 }, 0x10)
                | held(drive.gas_on(), 0x20);
            sticks |= low << (player * 8);
        }
        let [p1, p2] = [input.pads[0], input.pads[1]];
        sticks |= held(p1.has(ArcadePad::COIN), 0x0040)
            | held(p2.has(ArcadePad::COIN), 0x0080)
            | held(p1.has(ArcadePad::START), 0x4000)
            | held(p2.has(ArcadePad::START), 0x8000);
        [
            (sw2 << 8 | sw1) & !held(test, 0x80),
            !sticks,
            u16::from(self.board.wheels[0]) << 8 | 0xFF,
            0,
            !held(p1.has(ArcadePad::SERVICE), 1),
        ]
    }

    /// The 68000's cycle count.
    fn now(&self) -> u64 {
        self.cpu.cycles()
    }
}

impl ArcadeDriver for Type1Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let spec = &self.board.spec;
        let mcu = if self.mcu.is_some() { " + DS5002FP" } else { "" };
        let sound =
            if self.board.karnak.is_some() { "MC6809E + YM3812 + MSM6295" } else { "MSM6295" };
        format!("Gaelco (MC68000 @ {} MHz{mcu} + {sound})", spec.clock / 1_000_000)
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.read_controls(input);
        // A frame starts at vertical blank, with its interrupt (`cab_board::frame`).
        let (start, end) = self.clock.bounds(self.now());
        if let Some(start) = start {
            let level = if self.board.spec.kind == Kind::Targeth { 2 } else { 6 };
            self.board.irqs.raise_on(&mut self.cpu, level, FrameClock::irq_at(start));
        }
        if self.board.spec.kind == Kind::Targeth {
            // The guns' interrupts at lines 128 and 160 of 256; the frame starts at line 248.
            let begin = start.unwrap_or(0);
            for (line, level) in [(136, 4), (168, 6)] {
                let at = begin + (end - begin) * line / 256;
                run_together(&mut self.cpu, &mut self.board, &mut self.mcu, at);
                self.board.irqs.raise_on(&mut self.cpu, level, FrameClock::irq_at(at));
            }
        }
        run_together(&mut self.cpu, &mut self.board, &mut self.mcu, end);

        if let Some(mcu) = &mut self.mcu {
            mcu.keep_scratch();
        }

        let clock = self.board.clock;
        self.mixer.begin_frame(self.clock.out_samples());
        match &mut self.board.karnak {
            Some(sound) => {
                sound.run_to(end, clock);
                sound.mix(&mut self.mixer);
            }
            None => {
                self.board.oki.run_to(end, clock);
                self.board.oki.mix(&mut self.mixer, OKI_GAIN);
            }
        }
        let _ = (render_audio, self.mixer.finish_frame(false));

        if render_video {
            let memory = VideoMemory {
                vram: &self.board.vram,
                vregs: self.board.vregs,
                sprites: &self.board.sprites,
                palette: &self.board.palette,
                blitter: &self.board.blitter.shown,
            };
            self.video.render(&memory, self.fb.rgba_mut());
        }
    }

    fn reset(&mut self) {
        let at = self.now();
        let clock = self.board.clock;
        let b = &mut self.board;
        for words in [&mut b.ram, &mut b.vram, &mut b.palette_ram, &mut b.sprites] {
            words.fill(0);
        }
        b.vregs = [0; 4];
        b.palette.fill([0, 0, 0, 0xFF]);
        if let Some(crypt) = &mut b.crypt {
            crypt.reset();
        }
        b.irqs = Irqs::default();
        b.latch = 0;
        b.adc = [0; 2];
        (b.blitter.command, b.blitter.bits) = (0, 0);
        b.blitter.shown.clear();
        self.levers = Default::default();
        b.oki.reset(at, clock);
        if let Some(sound) = &mut b.karnak {
            sound.reset(at * 2_000_000 / clock);
        }
        if let Some(mcu) = &mut self.mcu {
            mcu.reset(at);
        }
        m68k::reset(&mut self.cpu, b);
        self.clock.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let (w, h) = self.board.spec.video.size;
        VideoFrame { width: w as u32, height: h as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.clock.set_speed(config.cpu_speed_percent);
        self.board.clock = self.clock.now();
        self.board.switches = self.board.spec.dips.apply(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GTY1", 1, |io, _| {
            self.cpu.state(io);
            let b = &mut self.board;
            b.ram.state(io);
            b.vram.state(io);
            b.vregs.state(io);
            b.palette_ram.state(io);
            b.sprites.state(io);
            if let Some(crypt) = &mut b.crypt {
                crypt.state(io);
            }
            b.irqs.held.state(io);
            b.irqs.at.state(io);
            b.latch.state(io);
            b.adc.state(io);
            b.blitter.command.state(io);
            b.blitter.bits.state(io);
            b.blitter.shown.state(io);
            for lever in &mut self.levers {
                lever.state(io);
            }
            b.oki.state(io);
            if let Some(sound) = &mut b.karnak {
                sound.state(io);
            }
            if let Some(mcu) = &mut self.mcu {
                mcu.state(io);
            }
            self.clock.state(io);
            if io.loading() {
                let words = [
                    (b.ram.len(), b.spec.ram.1),
                    (b.vram.len(), 0x2000),
                    (b.palette_ram.len(), b.spec.palette_words),
                    (b.sprites.len(), 0x800),
                ];
                if words.iter().any(|(have, want)| have != want) {
                    io.fail("a Gaelco board's RAM has another size");
                    return;
                }
                for (to, &w) in b.palette.iter_mut().zip(&b.palette_ram) {
                    *to = colour(b.spec.video.tiles, w);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.mcu.as_ref().map(Mcu::kept)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if let Some(mcu) = &mut self.mcu {
            mcu.load_kept(data, self.cpu.cycles());
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.ram)
    }

    fn light_guns(&self) -> usize {
        if self.board.spec.kind == Kind::Targeth { 2 } else { 0 }
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.board.spec.kind {
            Kind::LastKm => {
                vec![("A or R2, again and again", "pedal"), ("R1", "gear up"), ("L1", "gear down")]
            }
            Kind::Wrally if self.has_wheels() => drive::hints(Shifter::LowHigh, false, &[]),
            Kind::Wrally => drive::hints(Shifter::None, false, &[]),
            Kind::Targeth => gun::hints(false, false),
            _ => Vec::new(),
        }
    }
}

/// Puts the quarters of each 1 MiB of tiles where the chips see them on the boards with 4 MiB:
/// the ROM files have the second and the third the other way round.
fn unscramble_quarters(gfx: &mut [u8]) {
    for rom in gfx.as_chunks_mut::<0x10_0000>().0 {
        let (low, high) = rom.split_at_mut(0x8_0000);
        low[0x4_0000..].swap_with_slice(&mut high[..0x4_0000]);
    }
}

/// Decodes a board's tiles.
fn decode_tiles(format: TileFormat, gfx: &[u8]) -> Tiles {
    let quarter = gfx.len() * 2;
    match format {
        TileFormat::Type1 | TileFormat::Targeth => {
            let planes = [0, quarter, quarter * 2, quarter * 3];
            let reversed = [quarter * 3, quarter * 2, quarter, 0];
            let planes = if format == TileFormat::Type1 { planes } else { reversed };
            let layout = Layout { planes: &planes, halves: [0, 128], row: 8, stride: 256 };
            Tiles::new(gfx, quarter / 256, &layout)
        }
        TileFormat::Thoop2 | TileFormat::Glass | TileFormat::Wrally => {
            let half = quarter * 2;
            let low = [8, 0, half + 8, half];
            let high = [half + 8, half, 8, 0];
            let planes = if format == TileFormat::Thoop2 { low } else { high };
            let layout = Layout { planes: &planes, halves: [0, 256], row: 16, stride: 512 };
            Tiles::new(gfx, half / 512, &layout)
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
    let mut gfx = rom_set.require_region("gfx")?.to_vec();
    if spec.kind == Kind::Standard && gfx.len() == 0x40_0000 {
        unscramble_quarters(&mut gfx);
    }
    let samples = rom_set.require_region("oki")?;
    let karnak = match spec.kind {
        Kind::Karnak => Some(KarnakSound::new(rom_set.require_region("audiocpu")?, samples)),
        _ => None,
    };
    let mcu = match spec.mcu {
        Some(wiring) => Some(Mcu::new(
            wiring,
            rom_set.require_region("gaelco_ds5002fp:sram")?,
            rom_set.region("gaelco_ds5002fp:mcu:internal").unwrap_or(&[]),
        )),
        None => None,
    };
    let (w, h) = spec.video.size;
    let mut driver = Type1Driver {
        desc,
        cpu: M68kCpu::new(),
        board: Board {
            spec,
            rom: rom_words(rom_set.require_region("maincpu")?),
            ram: vec![0; spec.ram.1],
            vram: vec![0; 0x2000],
            vregs: [0; 4],
            palette_ram: vec![0; spec.palette_words],
            palette: vec![[0, 0, 0, 0xFF]; spec.palette_words],
            sprites: vec![0; 0x800],
            crypt: spec.crypt.map(|(key1, key2)| VramCrypt::new(key1, key2)),
            irqs: Irqs::default(),
            latch: 0,
            oki: BankedOki::new(samples, 0x1_0000),
            karnak,
            clock: spec.clock,
            ports: [0xFFFF; 5],
            switches: spec.dips.idle,
            wheels: [0x80; 2],
            adc: [0; 2],
            guns: [0; 4],
            blitter: Blitter {
                rom: rom_set.region("bmap").unwrap_or(&[]).to_vec(),
                ..Blitter::default()
            },
        },
        mcu,
        video: Type1Video::new(spec.video, decode_tiles(spec.video.tiles, &gfx)),
        clock: FrameClock::new(spec.clock, spec.refresh_x100),
        fb: Framebuffer::new(w as u32, h as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        levers: Default::default(),
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
