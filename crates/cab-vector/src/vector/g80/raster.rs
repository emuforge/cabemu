//! Sega's G80 system with the raster boards: the processor and the security chips of the vector
//! games, characters in RAM, a background board for some games, and each game's own sound boards.
//!
//! Ported from MAME 0.289's `src/mame/sega/segag80r.cpp`, `segag80r_v.cpp` and `segag80r_a.cpp`
//! (`BSD-3-Clause`, Aaron Giles); Sindbad Mystery's code is unscrambled as `sega_315_5028_device` in
//! `src/devices/machine/segacrpt_device.cpp` does (`BSD-3-Clause`, Nicola Salmoria, David Haywood).

use cab_board::{
    ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame, trace,
};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_sn76489::{Kind as SnKind, Psg as Sn};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::cues::{self, Cues};
use super::effects::Effects;
use super::monster;
use super::security::Chip;
use super::speech::{self, Speech};
use super::usb::{self, Usb};
use super::{CLOCK, OPCODE_WAITS, WAITS};
use crate::circuit::RATE;
use crate::vector::pad::{bit, held, left, right, ways};

/// The driver id of the board.
pub const DRIVER_ID: &str = "sega_g80r";

/// Processor cycles of a line and a frame, which starts as the vertical blank does.
const LINE: u64 = 246;
const FRAME: u64 = LINE * 262;
const WIDE: usize = 256;
const HIGH: usize = 224;
/// Lines of the vertical blank.
const BLANK: u64 = 262 - HIGH as u64;
/// How long the 555 that a vertical blank starts holds its output, with 56 k and 1 nF.
const HELD: u64 = 238;
/// The clock of Sindbad Mystery's second processor, and its cycles between two interrupts.
const SECOND: u64 = 4_000_000;
const TICKS: u64 = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    AstroBlaster,
    Sega005,
    SpaceOdyssey,
    MonsterBash,
    PigNewton,
    Sindbad,
}

/// 005's melody board: a counter walks through a ROM, whose notes divide a clock by a PROM.
struct Melody {
    notes: Vec<u8>,
    dividers: Vec<u8>,
    port: u8,
    address: u16,
    note: u8,
    count: u8,
    wave: u8,
    /// When the 555 next moves the counter on, while the ROM lets it run.
    step_at: Option<u64>,
    at: u64,
    out: Vec<i16>,
}

/// Clocks of the melody's counters a second: a guess of MAME's. And those between two steps of the
/// 555, with 15 k, 4.7 k and 1.5 uF.
const MELODY: u64 = 100_000;
const STEP: u64 = 2_542;

impl Melody {
    fn look(&mut self) {
        let was = std::mem::replace(&mut self.note, self.notes[usize::from(self.address)]);
        if (was ^ self.note) & 0x20 != 0 {
            self.step_at = (self.note & 0x20 != 0).then_some(self.at + STEP);
        }
    }

    fn step(&mut self) {
        self.address = self.address & 0x780 | (self.address + 1) & 0x7F;
    }

    fn run_to(&mut self, at: u64) {
        let due = (u128::from(at) * u128::from(MELODY) / u128::from(CLOCK)) as u64;
        while self.at < due {
            self.at += 1;
            if self.step_at.is_some_and(|s| s <= self.at) {
                self.step_at = Some(self.at + STEP);
                if self.port & 0x30 == 0x20 {
                    self.step();
                    self.look();
                }
            }
            if self.port & 0x10 == 0 {
                self.count = self.count.wrapping_add(1);
                if self.count == 0 {
                    self.count = self.dividers[usize::from(self.note & 0x1F)];
                    if self.count != 0xFF {
                        self.wave ^= 1;
                    }
                }
            }
            self.out.push(i16::from(self.wave) * 8_191);
        }
    }

    fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        let rose = value & !self.port;
        self.port = value;
        self.address = u16::from(value & 15) << 7 | self.address & 0x7F;
        if value & 0x10 != 0 {
            self.address &= 0x780;
            self.wave = 0;
        }
        if rose & 0x40 != 0 && value & 0x30 == 0 {
            self.step();
        }
        self.look();
    }
}

/// Sindbad Mystery's second processor, with two SN76496s.
struct Second {
    rom: Vec<u8>,
    ram: Box<[u8; 0x800]>,
    latch: u8,
    /// A command waits, which holds /NMI low.
    waits: bool,
    nmi: bool,
    irq: bool,
    irqs: u64,
    chips: [Sn; 2],
}

impl Second {
    fn tick_at(&self) -> u64 {
        (self.irqs + 1) * SECOND / TICKS - 1
    }
}

impl Bus for Second {
    fn read(&mut self, a: u16, _at: u64) -> u8 {
        match a {
            0..=0x1FFF => self.rom[usize::from(a)],
            0x8000..=0x9FFF => self.ram[usize::from(a & 0x7FF)],
            0xE000.. => {
                self.waits = false;
                self.latch
            }
            _ => 0,
        }
    }

    fn write(&mut self, a: u16, value: u8, at: u64) {
        match a {
            0x8000..=0x9FFF => self.ram[usize::from(a & 0x7FF)] = value,
            // Their data lines are the other way around.
            0xA000..=0xBFFF => _ = self.chips[0].write(value.reverse_bits(), at),
            0xC000..=0xDFFF => _ = self.chips[1].write(value.reverse_bits(), at / 2),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        while at >= self.tick_at() {
            self.irqs += 1;
            self.irq = true;
        }
        self.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq { at } else { self.tick_at() }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { u64::MAX }
    }
}

/// The boards that make a game's sound.
enum Sound {
    Astro(Box<Effects>, Box<Speech>),
    Sega005(Melody, Cues),
    Odyssey(Cues),
    Monster(Box<monster::Board>),
    Universal(Box<Usb>),
    Second(Box<Cpu>, Box<Second>),
}

/// The background boards' registers.
#[derive(Clone, Copy, Debug, Default)]
struct Back {
    control: u8,
    bank: u8,
    on: bool,
    x: u16,
    y: u16,
    colour: u8,
    /// Space Odyssey: a thing on the ground was hit.
    hit: bool,
}

/// What the processor is connected to.
struct Hw {
    game: Game,
    rom: Box<[u8; 0xC000]>,
    opcodes: Option<Box<[u8; 0x8000]>>,
    ram: Box<[u8; 0x800]>,
    /// The names of the characters on the screen and their shapes.
    vram: Box<[u8; 0x2000]>,
    palette: [u8; 0x80],
    chip: Chip,
    quick: bool,
    /// Compared with MAME, on a game whose background board shares the picture's RAM.
    bare: bool,
    /// Cycles that the processor is stopped for.
    held: u64,
    store: Option<u16>,
    ports: [u8; 4],
    port_fc: u8,
    control: u8,
    flip: bool,
    /// When the last vertical blank started.
    blanked: u64,
    irq: bool,
    nmi: bool,
    /// An 8255's three ports.
    latches: [u8; 3],
    back: Back,
    shapes: Vec<u8>,
    map: Vec<u8>,
    /// The picture as numbers of colours, and the lines of it that are drawn.
    lines: Vec<u8>,
    drawn: usize,
    sound: Sound,
}

impl Hw {
    fn on(at: u64, hz: u64) -> u64 {
        (u128::from(at) * u128::from(hz) / u128::from(CLOCK)) as u64
    }

    fn port(&self, offset: u16) -> u8 {
        let offset = offset & 3;
        let mut out = 0;
        for (i, port) in self.ports.iter().enumerate() {
            let pair = (port >> offset & 1) << 1 | (port >> (offset + 4) & 1);
            out |= pair << (6 - 2 * i);
        }
        out
    }

    fn write_video(&mut self, a: u16, value: u8) {
        let a = usize::from(a & 0x1FFF);
        // The palette lies over the upper half; the background's, over a part of it.
        let back = match self.game {
            Game::MonsterBash if self.control & 0x40 != 0 => a & 0x1FC0 == 0x1040,
            Game::PigNewton if self.control & 2 != 0 => a & 0x1FC0 == 0x1040,
            Game::Sindbad if self.control & 2 != 0 => a & 0x1FC0 == 0x1000,
            _ => false,
        };
        if back {
            self.palette[a & 0x3F | 0x40] = value;
            // Monster Bash's board does not keep the write from the others.
            if self.game != Game::MonsterBash {
                return;
            }
        }
        if a & 0x1000 != 0 && self.control & 2 != 0 {
            self.palette[a & 0x3F] = value;
        } else {
            self.vram[a] = value;
        }
    }

    /// Draws the lines that the beam has passed at `at`.
    fn draw_to(&mut self, at: u64) {
        let line = (at.saturating_sub(self.blanked) / LINE).saturating_sub(BLANK);
        self.draw((line as usize).min(HIGH));
    }

    fn draw(&mut self, until: usize) {
        while self.drawn < until {
            let y = self.drawn;
            self.drawn += 1;
            let (flip, mirror) = if self.flip { (0xFF, 7) } else { (0, 0) };
            let row = if self.flip { HIGH - 1 - y } else { y };
            let mut front = [0u8; WIDE];
            for (x, eight) in front.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                let tile = self.vram[row / 8 * 32 + (x ^ flip >> 3)];
                let at = 0x800 + usize::from(tile) * 8 + row % 8;
                let (low, high) = (self.vram[at], self.vram[at + 0x1000]);
                for (i, pixel) in eight.iter_mut().enumerate() {
                    let i = i ^ mirror;
                    let two = (low << i & 0x80) >> 7 | (high << i & 0x80) >> 6;
                    *pixel = (tile >> 4) << 2 | two;
                }
            }
            match self.game {
                Game::AstroBlaster | Game::Sega005 => {}
                Game::SpaceOdyssey => self.ground(y, &mut front),
                _ => {
                    let mut behind = [0u8; WIDE];
                    if self.back.on {
                        self.scenery(y, &mut behind);
                    }
                    for (f, b) in front.iter_mut().zip(behind) {
                        if *f & 3 == 0 {
                            *f = b;
                        }
                    }
                }
            }
            self.lines[y * WIDE..][..WIDE].copy_from_slice(&front);
        }
    }

    /// A line of Space Odyssey's background: 4 screens side by side or one above another, in 64
    /// colours of its own, seen where the characters are black.
    fn ground(&mut self, y: usize, front: &mut [u8; WIDE]) {
        let b = &mut self.back;
        let down = b.control & 2 != 0;
        let turn = if b.control & 1 != 0 { 0xFF } else { 0 };
        let aside = if down { 0x10 } else { 0 };
        // The board's line counter starts as the vertical sync does, 22 lines before the picture.
        let y = (y + usize::from(b.y) + 22) ^ turn;
        let (wide, high) = if down { (0xFF, 0x3FF) } else { (0x3FF, 0xFF) };
        let y = y & high;
        for (x, f) in front.iter_mut().enumerate() {
            let x = (((x + usize::from(b.x)) ^ turn) + aside) & wide;
            let cell = y / 8 % 32 * 32 + x / 8 % 32 + (y / 256 + x / 256) * 1024;
            let tile = self.map[cell + 0x1000 * usize::from(b.control >> 6)];
            let at = usize::from(tile) * 8 + y % 8 + 0x800 * usize::from(b.control >> 2 & 1);
            let shape = (0..6).fold(0, |v, plane| {
                v | (self.shapes[plane * 0x1000 + at] >> (7 - x % 8) & 1) << plane
            });
            let seen = self.palette[usize::from(*f)];
            b.hit |= shape != 0 && seen != 0 && *f >> 2 == 1;
            if seen == 0 && b.on {
                *f = shape | b.colour | 0x40;
            }
        }
    }

    /// A line of the other games' background.
    fn scenery(&self, y: usize, out: &mut [u8; WIDE]) {
        let b = &self.back;
        let turned = self.control & 8 != 0;
        let newton = self.game == Game::PigNewton;
        let wide = if self.game == Game::MonsterBash { 32 } else { 128 };
        let high = self.map.len() / wide * 8;
        let y = match (newton, turned) {
            (true, _) => (y + usize::from(b.y)) ^ if turned { 0x3FF } else { 0 },
            (false, true) => usize::from(b.y) + (((y ^ 0xFF) + 0xE0) & 0xFF),
            (false, false) => usize::from(b.y) + y,
        } % high;
        // The two ROMs of shapes are banked apart on the older boards.
        let (low, high_bank) = if self.game == Game::Sindbad {
            (usize::from(b.bank) * 0x800, 0x2000 + usize::from(b.bank) * 0x800)
        } else {
            (usize::from(b.bank & 3) * 0x800, 0x2000 + usize::from(b.bank >> 2) * 0x800)
        };
        for (x, o) in out.iter_mut().enumerate() {
            let x = match (newton, turned) {
                (true, _) => (x + usize::from(b.x)) ^ if turned { 0x3FF } else { 0 },
                (false, true) => usize::from(b.x) + (x ^ 0xFF),
                (false, false) => usize::from(b.x) + x,
            } % (wide * 8);
            let tile = self.map[y / 8 * wide + x / 8];
            let at = usize::from(tile) * 8 + y % 8;
            let one = |from: usize| self.shapes[from + at] >> (7 - x % 8) & 1;
            *o = 0x40 | (tile >> 4) << 2 | one(low) | one(high_bank) << 1;
        }
    }

    /// Writes one of Space Odyssey's background registers.
    fn ground_w(&mut self, port: u8, value: u8, at: u64) {
        let b = &mut self.back;
        match port & 7 {
            0 => b.control = value,
            1 => (b.x, b.y) = (0, 0),
            2 => {
                let axis = if b.control & 2 == 0 { &mut b.x } else { &mut b.y };
                let by = if b.control & 1 == 0 { 1 } else { 0xFFFF };
                *axis = axis.wrapping_add(by);
            }
            3 => {
                self.draw_to(at);
                self.back.hit = false;
            }
            4 => b.on = value & 1 == 0,
            5 => b.colour = value & 0x3F,
            p => {
                if let Sound::Odyssey(c) = &mut self.sound {
                    c.write(usize::from(p & 1), value, at);
                }
            }
        }
    }

    /// Writes one of the other background boards' registers.
    fn scenery_w(&mut self, port: u8, value: u8) {
        let b = &mut self.back;
        match (self.game, port) {
            (Game::MonsterBash, 0xBC) => {
                b.bank = value & 15;
                b.y = u16::from(value) << 4 & 0x700;
                b.on = value & 0x80 != 0;
            }
            (Game::PigNewton, 0xB8) => b.x = b.x & 0x300 | u16::from(value),
            (Game::PigNewton, 0xB9) => {
                b.x = b.x & 0xFF | u16::from(value) << 8 & 0x300;
                b.on = value & 0x80 != 0;
            }
            (Game::PigNewton, 0xBA) => b.y = b.y & 0x300 | u16::from(value),
            (Game::PigNewton, 0xBB) => b.y = b.y & 0xFF | u16::from(value) << 8 & 0x300,
            (Game::PigNewton, 0xBC) => b.bank = value & 9 | value >> 2 & 2 | value << 2 & 4,
            (Game::Sindbad, 0x40) => self.irq = false,
            (Game::Sindbad, 0x41) => {
                b.on = value & 0x80 != 0;
                b.x = u16::from(value) << 6 & 0x300;
                b.y = u16::from(value) << 4 & 0x700;
                b.bank = value & 3;
            }
            _ => {}
        }
    }

    /// Writes the 8255 between the processor and a sound board.
    fn parallel(&mut self, port: u8, value: u8, at: u64) {
        match port & 3 {
            3 if value & 0x80 != 0 => {
                // A new mode clears the outputs.
                for p in 0..3 {
                    self.latches[usize::from(p)] = 0;
                    if self.game != Game::Sindbad {
                        self.latched(p, at);
                    }
                }
            }
            3 => {
                let bit = 1 << (value >> 1 & 7);
                let c = &mut self.latches[2];
                *c = *c & !bit | if value & 1 != 0 { bit } else { 0 };
                self.latched(2, at);
            }
            p => {
                self.latches[usize::from(p)] = value;
                self.latched(p, at);
            }
        }
    }

    fn latched(&mut self, port: u8, at: u64) {
        let value = self.latches[usize::from(port)];
        match (&mut self.sound, port) {
            (Sound::Sega005(_, c), 0) => c.write(0, value, at),
            (Sound::Sega005(m, _), 1) => m.write(value, at),
            (Sound::Monster(m), 0) => m.note(value, at),
            (Sound::Monster(m), 1) => m.effects(value, at),
            (Sound::Monster(m), 2) => m.command(value, at),
            (Sound::Second(cpu, s), 0) => {
                let to = Self::on(at, SECOND);
                trace::run_z80_as("audiocpu", cpu, &mut **s, to);
                s.latch = value;
                s.nmi |= !s.waits;
                s.waits = true;
            }
            _ => {}
        }
    }

    fn parallel_r(&mut self, port: u8, at: u64) -> u8 {
        match (&mut self.sound, port & 3) {
            (Sound::Monster(m), 2) => u8::from(m.ready(at)) << 4 | self.latches[2] & 15,
            (Sound::Second(..), 1) => self.port_fc,
            (Sound::Second(cpu, s), 2) => {
                let to = Self::on(at, SECOND);
                trace::run_z80_as("audiocpu", cpu, &mut **s, to);
                bit(0x80, !s.waits) | self.latches[2] & 0x7F
            }
            (_, 3) => 0xFF,
            (_, p) => self.latches[usize::from(p)],
        }
    }
}

impl Bus for Hw {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if let Some(op) = self.opcodes.as_ref().and_then(|o| o.get(usize::from(address))) {
            return *op;
        }
        let op = self.read(address, at);
        self.store = (op == 0x32).then_some(address);
        op
    }

    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if let Some(v) = self.rom.get(usize::from(address)) {
            return *v;
        }
        match address {
            0xC800..=0xCFFF => self.ram[usize::from(address & 0x7FF)],
            0xE000.. => self.vram[usize::from(address & 0x1FFF)],
            0xD000..=0xDFFF => {
                if let Sound::Universal(u) = &self.sound {
                    self.quick = true;
                    return u.read(address);
                }
                0
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let address = match self.store.take() {
            Some(pc) => address & 0xFF00 | u16::from(self.chip.low(pc, address as u8)),
            None => address,
        };
        match address {
            0xC800..=0xCFFF => self.ram[usize::from(address & 0x7FF)] = value,
            0xE000.. => {
                // MAME puts no waits on these where a background board shares them, by how it adds
                // them all; the board does.
                self.quick = self.bare;
                self.write_video(address, value);
            }
            0xD000..=0xDFFF => {
                if let Sound::Universal(u) = &mut self.sound {
                    self.quick = true;
                    u.write(address, value);
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let video = if self.game == Game::Sindbad { 0x43 } else { 0xBF };
        match (port as u8, self.game) {
            (p, _) if p == video => {
                0xF8 | bit(1, at < self.blanked + HELD && self.blanked != 0)
                    | bit(2, self.flip)
                    | self.control & 4
            }
            (0x3F, Game::PigNewton) => {
                // MAME stops the processor here, as on the vector boards.
                self.held = if trace::comparing() { 200 } else { 0 };
                match &mut self.sound {
                    Sound::Universal(u) => u.status(Self::on(at, usb::CLOCK)),
                    _ => 0,
                }
            }
            (0x08..=0x0F, Game::SpaceOdyssey) => {
                self.draw_to(at);
                0xFE | u8::from(self.back.hit)
            }
            (p @ 0x0C..=0x0F, Game::Sega005 | Game::MonsterBash)
            | (p @ 0x80..=0x83, Game::Sindbad) => self.parallel_r(p, at),
            (p @ 0xF8..=0xFB, _) => self.port(u16::from(p)),
            (0xFC, Game::Sindbad) => 0,
            (0xFC, _) => self.port_fc,
            (0xBE, _) => 0xFF,
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match (port as u8, self.game) {
            (0x43, Game::Sindbad) => self.control = value,
            (0xBF, g) if g != Game::Sindbad => self.control = value,
            (p @ 0x08..=0x0F, Game::SpaceOdyssey) => self.ground_w(p, value, at),
            (p @ 0x0C..=0x0F, Game::Sega005 | Game::MonsterBash)
            | (p @ 0x80..=0x83, Game::Sindbad) => self.parallel(p, value, at),
            (p @ (0xB8..=0xBD | 0x40 | 0x41), _) => self.scenery_w(p, value),
            (p @ 0x38..=0x3F, _) => match (&mut self.sound, p) {
                (Sound::Astro(_, s), 0x38) => s.command(value, Self::on(at, speech::CLOCK)),
                (Sound::Astro(_, s), 0x3B) => s.control(value),
                (Sound::Astro(e, _), 0x3E | 0x3F) => e.write(usize::from(p & 1), value, at),
                (Sound::Universal(u), 0x3F) => u.command(value, Self::on(at, usb::CLOCK)),
                _ => {}
            },
            _ => {}
        }
        0
    }

    #[inline(always)]
    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        // A vertical blank sets it between two runs only.
        if self.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        // Sindbad Mystery's stays until a port is written.
        self.irq &= self.game == Game::Sindbad;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi { at } else { u64::MAX }
    }

    fn bus_request(&mut self, _at: u64) -> u64 {
        std::mem::take(&mut self.held)
    }

    #[inline(always)]
    fn refresh(&mut self, _at: u64) -> u32 {
        // The scrambled processor's opcodes do not come over the same way in MAME.
        if self.opcodes.is_some() { WAITS } else { OPCODE_WAITS }
    }

    #[inline(always)]
    fn memory_waits(&mut self) -> u32 {
        if std::mem::take(&mut self.quick) { 0 } else { WAITS }
    }

    fn has_waits(&self) -> bool {
        true
    }
}

/// The ways that Sindbad Mystery's 315-5028 turns the bits 3, 5 and 7 of an opcode and of data, by
/// the address lines 0, 4, 8 and 12.
fn unscrambled(rom: &[u8]) -> (Vec<u8>, Vec<u8>) {
    const A: [[u8; 4]; 2] = [[0x28, 0xA8, 0x08, 0x88], [0x88, 0x80, 0x08, 0x00]];
    const B: [[u8; 4]; 2] = [[0xA8, 0xA0, 0x88, 0x80], [0x00, 0x20, 0x80, 0xA0]];
    const C: [[u8; 4]; 2] = [[0xA8, 0x88, 0xA0, 0x80], [0xA0, 0x20, 0xA8, 0x28]];
    const WAYS: [[[u8; 4]; 2]; 16] = [A, B, B, A, C, A, B, B, A, A, B, B, A, C, A, A];
    let turn = |(at, byte): (usize, &u8), which: usize| {
        let row = at & 1 | at >> 3 & 2 | at >> 6 & 4 | at >> 9 & 8;
        let column = usize::from(byte >> 3 & 1 | byte >> 4 & 2);
        let (column, xor) = if byte & 0x80 != 0 { (3 - column, 0xA8) } else { (column, 0) };
        byte & !0xA8 | WAYS[row][which][column] ^ xor
    };
    let all = |which: usize| rom.iter().enumerate().map(|b| turn(b, which)).collect();
    (all(0), all(1))
}

/// The light of `bits` through resistors to a line with 220 ohms to ground, as a share.
fn light(bits: u8, ohms: &[f64]) -> f64 {
    let all: f64 = ohms.iter().map(|r| 1.0 / r).sum::<f64>() + 1.0 / 220.0;
    ohms.iter().enumerate().filter(|(i, _)| bits >> i & 1 != 0).map(|(_, r)| 1.0 / r).sum::<f64>()
        / all
}

/// The colours of the palette's 256 values, and Space Odyssey's 64 of its background.
fn colours() -> ([[u8; 4]; 256], [[u8; 4]; 64]) {
    const RED: [f64; 3] = [4_700.0, 2_400.0, 1_200.0];
    const BLUE: [f64; 2] = [2_000.0, 1_000.0];
    const GROUND: [f64; 2] = [1_800.0, 1_200.0];
    let most = light(3, &BLUE).max(light(7, &RED));
    let byte = |v: f64, most: f64| (v / most * 255.0 + 0.5) as u8;
    let palette = std::array::from_fn(|v| {
        let v = v as u8;
        let (r, g, b) = (light(v & 7, &RED), light(v >> 3 & 7, &RED), light(v >> 6, &BLUE));
        [byte(r, most), byte(g, most), byte(b, most), 0xFF]
    });
    let ground = std::array::from_fn(|v| {
        let one = |shift: u32| byte(light(v as u8 >> shift & 3, &GROUND), light(3, &GROUND));
        [one(4), one(2), one(0), 0xFF]
    });
    (palette, ground)
}

/// The board.
pub struct G80Raster {
    set: &'static RomSetDesc,
    cpu: Cpu,
    hw: Hw,
    colours: ([[u8; 4]; 256], [[u8; 4]; 64]),
    rgba: Vec<u8>,
    mixer: AudioMixer,
    mono: Vec<i16>,
    service: bool,
    /// Frames that each player's coin has been held.
    coined: [u8; 2],
    /// Frames that each start button still counts as pressed.
    started: [u8; 2],
}

impl G80Raster {
    /// Builds the board of `roms`' game.
    ///
    /// # Errors
    /// When a ROM region is missing.
    pub fn new(roms: &LoadedRomSet) -> Result<Self, String> {
        let game = match roms.desc.canonical_parent() {
            "005" => Game::Sega005,
            "spaceod" => Game::SpaceOdyssey,
            "monsterb" => Game::MonsterBash,
            "pignewt" => Game::PigNewton,
            "sindbadm" => Game::Sindbad,
            _ => Game::AstroBlaster,
        };
        let full = |name: &str, size: usize| {
            let mut v = roms.require_region(name)?.to_vec();
            v.resize(size, 0);
            Ok::<_, String>(v)
        };
        let mut rom = Box::new([0; 0xC000]);
        rom.copy_from_slice(&full("maincpu", 0xC000)?);
        let mut opcodes = None;
        if game == Game::Sindbad {
            let (codes, data) = unscrambled(&rom[..0x8000]);
            rom[..0x8000].copy_from_slice(&data);
            let mut all = Box::new([0; 0x8000]);
            all.copy_from_slice(&codes);
            opcodes = Some(all);
        }
        let sound = match game {
            Game::AstroBlaster => Sound::Astro(
                Box::new(Effects::new(include_str!("../../netlists/astrob.net"), 1.0)),
                Box::new(Speech::new(
                    roms.require_region("speech:cpu")?,
                    roms.require_region("speech:data")?,
                )),
            ),
            Game::Sega005 => Sound::Sega005(
                Melody {
                    notes: full("005", 0x800)?,
                    dividers: full("proms", 0x20)?,
                    port: 0,
                    address: 0,
                    note: 0,
                    count: 0,
                    wave: 0,
                    step_at: None,
                    at: 0,
                    out: Vec::new(),
                },
                Cues::new(cues::SEGA_005, CLOCK),
            ),
            Game::SpaceOdyssey => Sound::Odyssey(Cues::new(cues::ODYSSEY, CLOCK)),
            Game::MonsterBash => Sound::Monster(Box::new(monster::Board::new(
                roms.require_region("soundbrd:audiocpu")?,
                roms.require_region("soundbrd:upd7751")?,
                roms.require_region("prom")?,
                CLOCK,
            ))),
            Game::PigNewton => Sound::Universal(Box::new(Usb::new())),
            Game::Sindbad => Sound::Second(
                Box::new(cab_board::z80::power_on()),
                Box::new(Second {
                    rom: full("audiocpu", 0x2000)?,
                    ram: Box::new([0; 0x800]),
                    latch: 0,
                    waits: false,
                    nmi: false,
                    irq: false,
                    irqs: 0,
                    chips: [(); 2].map(|()| Sn::new(SnKind::Ti)),
                }),
            ),
        };
        let (shapes, map) = match game {
            Game::AstroBlaster | Game::Sega005 => (Vec::new(), Vec::new()),
            Game::SpaceOdyssey => (full("gfx1", 0x6000)?, full("gfx2", 0x4000)?),
            Game::MonsterBash => (full("gfx1", 0x4000)?, full("gfx2", 0x2000)?),
            Game::PigNewton => (full("gfx1", 0x4000)?, full("gfx2", 0x4000)?),
            Game::Sindbad => (full("gfx1", 0x4000)?, full("gfx2", 0x8000)?),
        };
        Ok(Self {
            set: roms.desc,
            cpu: cab_board::z80::power_on(),
            hw: Hw {
                game,
                rom,
                opcodes,
                ram: Box::new([0; 0x800]),
                vram: Box::new([0; 0x2000]),
                palette: [0; 0x80],
                chip: match game {
                    Game::AstroBlaster => Chip::S62,
                    Game::Sega005 => Chip::S70,
                    Game::SpaceOdyssey | Game::PigNewton => Chip::S63,
                    Game::MonsterBash => Chip::S82,
                    Game::Sindbad => Chip::Open,
                },
                quick: false,
                bare: false,
                held: 0,
                store: None,
                ports: [0xFF; 4],
                port_fc: 0,
                control: 0,
                flip: false,
                blanked: 0,
                irq: false,
                nmi: false,
                latches: [0; 3],
                back: Back { on: game == Game::SpaceOdyssey, ..Back::default() },
                shapes,
                map,
                lines: vec![0; WIDE * HIGH],
                drawn: 0,
                sound,
            },
            colours: colours(),
            rgba: vec![0; WIDE * HIGH * 4],
            mixer: AudioMixer::new(RATE),
            mono: Vec::new(),
            service: false,
            coined: [0; 2],
            started: [0; 2],
        })
    }

    fn set_inputs(&mut self, input: &FrameInput) {
        let hw = &mut self.hw;
        // Two players take turns: the second player's pad plays too.
        let any = |b: u16| held(input, 0, b) || held(input, 1, b);
        let way = |i: usize, b: u16| {
            any(b) || (0..2).any(|p| ways(input.axes[p][0], input.axes[p][1])[i])
        };
        let (up, down) = (way(0, ArcadePad::UP), way(1, ArcadePad::DOWN));
        let aside = (left(input, 0) || left(input, 1), right(input, 0) || right(input, 1));
        let (one, two) = (any(ArcadePad::BTN1), any(ArcadePad::BTN2));
        // A coin is a pulse of three frames.
        for (p, held) in self.coined.iter_mut().enumerate() {
            let coin = input.pads[p].has(ArcadePad::COIN);
            *held = if coin { held.saturating_add(1) } else { 0 };
        }
        let coin = self.coined.map(|c| (1..=3).contains(&c));
        let mut d7d6 = bit(0x01, coin[0]) | bit(0x10, coin[1]);
        // 005 and Space Odyssey look at the start buttons only every 16th and 64th frame: a short press
        // is held for them.
        let full = match hw.game {
            _ if trace::comparing() => 1,
            Game::Sega005 => 17,
            Game::SpaceOdyssey => 65,
            _ => 1,
        };
        for (p, left) in self.started.iter_mut().enumerate() {
            let start = input.pads[p].has(ArcadePad::START);
            *left = if start { full } else { left.saturating_sub(1) };
        }
        let start = self.started.map(|s| s > 0);
        let mut d5d4 = bit(0x02, start[0]) | bit(0x20, start[1]);
        hw.port_fc = 0;
        let d3d2 = match hw.game {
            Game::AstroBlaster => {
                d5d4 |= bit(0x04, aside.0) | bit(0x08, one) | bit(0x40, aside.1) | bit(0x80, two);
                0xF5
            }
            Game::SpaceOdyssey => {
                d5d4 |= bit(0x04, two) | bit(0x08, one) | bit(0x10, up);
                hw.port_fc = bit(0x01, aside.1) | bit(0x02, aside.0) | bit(0x04, down);
                0xE4
            }
            game => {
                d7d6 |= bit(0x40, up);
                d5d4 |= bit(0x04, aside.0) | bit(0x08, one) | bit(0x40, aside.1) | bit(0x80, down);
                match game {
                    Game::MonsterBash => 0xD4,
                    Game::PigNewton => 0xF2,
                    Game::Sindbad => {
                        hw.port_fc = 0xFF;
                        0xFC
                    }
                    _ => 0xFC,
                }
            }
        };
        let coins = if hw.game == Game::Sindbad { 0xFF } else { 0x33 };
        let over = |given: u8, own: u8| if given == 0 { own } else { given };
        hw.ports = [!d7d6, !d5d4, over(input.dip_a, d3d2), over(input.dip_b, coins)];
        hw.nmi |= input.service_active && !self.service;
        self.service = input.service_active;
    }
}

/// Registry constructor for [`G80Raster`].
///
/// # Errors
/// When a ROM region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(G80Raster::new(roms)?))
}

impl ArcadeDriver for G80Raster {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.set
    }

    fn hardware_summary(&self) -> String {
        let sound = match self.hw.game {
            Game::AstroBlaster => "discrete sound and SP0250 speech",
            Game::Sega005 => "a melody board and discrete sound",
            Game::SpaceOdyssey => "discrete sound",
            Game::MonsterBash => "TMS3617, uPD7751 and discrete sound",
            Game::PigNewton => "Universal Sound Board",
            Game::Sindbad => "a Z80 with two SN76496",
        };
        format!("Sega G80 raster: Z80 at 3.867 MHz, {sound}")
    }

    fn reset(&mut self) {
        let hw = &mut self.hw;
        self.cpu = cab_board::z80::power_on();
        hw.ram.fill(0);
        hw.vram.fill(0);
        hw.palette.fill(0);
        (hw.store, hw.control, hw.flip, hw.blanked) = (None, 0, false, 0);
        (hw.irq, hw.nmi, hw.latches, hw.drawn) = (false, false, [0; 3], 0);
        hw.back = Back { on: hw.game == Game::SpaceOdyssey, ..Back::default() };
        match &mut hw.sound {
            Sound::Astro(e, s) => {
                e.reset();
                s.reset();
            }
            Sound::Sega005(m, c) => {
                (m.port, m.address, m.note, m.count, m.wave) = (0, 0, 0, 0, 0);
                (m.step_at, m.at) = (None, 0);
                c.reset();
            }
            Sound::Odyssey(c) => c.reset(),
            Sound::Monster(m) => m.reset(),
            Sound::Universal(u) => **u = Usb::new(),
            Sound::Second(cpu, s) => {
                **cpu = cab_board::z80::power_on();
                s.ram.fill(0);
                (s.latch, s.waits, s.nmi, s.irq, s.irqs) = (0, false, false, false, 0);
                s.chips = [(); 2].map(|()| Sn::new(SnKind::Ti));
            }
        }
        self.mixer.reset();
        self.rgba.fill(0);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.set_inputs(input);
        let (_, end) = cab_board::frame::bounds(self.cpu.cycles(), FRAME);
        let hw = &mut self.hw;
        match &mut hw.sound {
            Sound::Astro(e, s) => {
                e.begin_frame();
                s.begin_frame();
            }
            Sound::Sega005(m, c) => {
                m.out.clear();
                c.begin_frame();
            }
            Sound::Odyssey(c) => c.begin_frame(),
            Sound::Monster(m) => m.begin_frame(),
            Sound::Universal(u) => u.begin_frame(),
            Sound::Second(_, s) => s.chips.iter_mut().for_each(Sn::clear),
        }
        hw.bare = trace::comparing()
            && matches!(hw.game, Game::MonsterBash | Game::PigNewton | Game::Sindbad);
        trace::run_z80(&mut self.cpu, hw, end);
        // The lines of Space Odyssey's background find hits, seen or not.
        if render_video || hw.game == Game::SpaceOdyssey {
            hw.draw(HIGH);
        }
        hw.drawn = 0;
        // The vertical blank.
        hw.blanked = end;
        hw.flip = hw.control & 1 != 0;
        hw.irq |= hw.control & 4 != 0 || hw.game == Game::Sindbad;
        self.mixer.begin_frame((u64::from(RATE) * FRAME / CLOCK) as usize);
        let mixer = &mut self.mixer;
        match &mut hw.sound {
            Sound::Astro(e, s) => {
                s.run_to(Hw::on(end, speech::CLOCK));
                e.run_to(end);
                let gain = |on: bool| if on { 256 } else { 0 };
                let (own, other) = (gain(s.speech_on()), gain(s.other_on()));
                mixer.mix_resampled_mono(s.samples(), own);
                mixer.mix_resampled_mono(e.samples(), other);
            }
            Sound::Sega005(m, c) => {
                m.run_to(end);
                c.run_to(end);
                mixer.mix_resampled_mono(&m.out, 256);
                mixer.mix_resampled_mono(c.samples(), 256);
            }
            Sound::Odyssey(c) => {
                c.run_to(end);
                mixer.mix_resampled_mono(c.samples(), 256);
            }
            Sound::Monster(m) => m.mix(end, mixer),
            Sound::Universal(u) => {
                u.run_to(Hw::on(end, usb::CLOCK));
                mixer.mix_resampled_mono(u.samples(), 256);
            }
            Sound::Second(cpu, s) => {
                let to = Hw::on(end, SECOND);
                trace::run_z80_as("audiocpu", cpu, &mut **s, to);
                for (i, chip) in s.chips.iter_mut().enumerate() {
                    chip.run_to(to >> i);
                    self.mono.clear();
                    self.mono.extend(chip.samples().iter().step_by(2));
                    mixer.mix_resampled_mono(&self.mono, 256);
                }
            }
        }
        if render_audio {
            mixer.finish_frame(false);
        }
        if render_video {
            let ground = hw.game == Game::SpaceOdyssey;
            let colours: [[u8; 4]; 128] = std::array::from_fn(|i| {
                if ground && i >= 0x40 {
                    self.colours.1[i - 0x40]
                } else {
                    self.colours.0[usize::from(hw.palette[i])]
                }
            });
            for (p, l) in self.rgba.as_chunks_mut::<4>().0.iter_mut().zip(&hw.lines) {
                *p = colours[usize::from(l & 0x7F)];
            }
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDE as u32, height: HIGH as u32, rgba: &self.rgba }
    }

    fn audio_sample_rate(&self) -> u32 {
        RATE
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.ram[..])
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.hw.game {
            Game::AstroBlaster => {
                vec![("Left stick, D-pad", "move"), ("A", "fire"), ("B", "warp")]
            }
            Game::Sega005 => vec![("Left stick, D-pad", "move"), ("A", "shoot, use")],
            Game::SpaceOdyssey => {
                vec![("Left stick, D-pad", "fly"), ("A", "fire"), ("B", "bomb, warp")]
            }
            Game::MonsterBash => vec![("Left stick, D-pad", "move, climb"), ("A", "zap")],
            Game::PigNewton => vec![("Left stick, D-pad", "move"), ("A", "act")],
            Game::Sindbad => vec![("Left stick, D-pad", "move"), ("A", "drop a stone")],
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SG8R", 1, |io, _| {
            let hw = &mut self.hw;
            self.cpu.state(io);
            hw.ram.state(io);
            hw.vram.state(io);
            hw.palette.state(io);
            let mut store = hw.store.map_or(0x1_0000, u32::from);
            store.state(io);
            hw.store = u16::try_from(store).ok();
            hw.ports.state(io);
            hw.port_fc.state(io);
            hw.control.state(io);
            hw.flip.state(io);
            hw.blanked.state(io);
            hw.irq.state(io);
            hw.nmi.state(io);
            hw.latches.state(io);
            let b = &mut hw.back;
            b.control.state(io);
            b.bank.state(io);
            b.on.state(io);
            b.x.state(io);
            b.y.state(io);
            b.colour.state(io);
            b.hit.state(io);
            match &mut hw.sound {
                Sound::Astro(e, s) => {
                    e.state(io);
                    s.state(io);
                }
                Sound::Sega005(m, c) => {
                    m.port.state(io);
                    m.address.state(io);
                    m.note.state(io);
                    m.count.state(io);
                    m.wave.state(io);
                    let mut at = m.step_at.unwrap_or(u64::MAX);
                    at.state(io);
                    m.step_at = (at != u64::MAX).then_some(at);
                    m.at.state(io);
                    m.address &= 0x7FF;
                    c.state(io);
                }
                Sound::Odyssey(c) => c.state(io),
                Sound::Monster(m) => m.state(io),
                Sound::Universal(u) => u.state(io),
                Sound::Second(cpu, s) => {
                    cpu.state(io);
                    s.ram.state(io);
                    s.latch.state(io);
                    s.waits.state(io);
                    s.nmi.state(io);
                    s.irq.state(io);
                    s.irqs.state(io);
                    s.chips.iter_mut().for_each(|c| c.state(io));
                }
            }
            self.rgba.state(io);
            self.mixer.state(io);
            self.service.state(io);
            self.coined.state(io);
            self.started.state(io);
            if io.loading() {
                self.rgba.resize(WIDE * HIGH * 4, 0);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_has_its_own_code_wherever_it_lies() {
        for at in [0usize, 0x1111, 0x0101, 0x1000] {
            let mut seen = [[false; 256]; 2];
            for byte in 0..=255u8 {
                let mut rom = vec![0; 0x2000];
                rom[at] = byte;
                let (codes, data) = unscrambled(&rom);
                seen[0][usize::from(codes[at])] = true;
                seen[1][usize::from(data[at])] = true;
            }
            assert!(seen.iter().flatten().all(|s| *s), "{at:X}");
        }
    }

    #[test]
    fn the_brightest_blue_is_full_and_red_a_little_less() {
        let (palette, ground) = colours();
        assert_eq!(palette[0], [0, 0, 0, 255]);
        assert_eq!(palette[255][2], 255);
        assert!(palette[255][0] > 245 && palette[255][0] < 255);
        assert_eq!(ground[63], [255, 255, 255, 255]);
    }
}
