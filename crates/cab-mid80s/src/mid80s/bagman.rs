//! Valadon Automation's board: Bagman, Super Bagman, Pickin', Botanic and Squash. A Z80 at 3 MHz,
//! one or two AY-3-8910s, one tile layer and eight sprites; the Bagman boards add a PAL that
//! steers the guards and a TMS5110A whose speech a state machine starts. From `valadon/bagman.cpp`
//! and `bagman_v.cpp` (MAME 0.289, BSD-3-Clause, Nicola Salmoria), and the PAL's equations from
//! `bagman_m.cpp` (GPL-2.0-or-later, Jarek Burczynski).

use cab_board::ControlHint;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_state::{StateIo, Stateful};
use forge_tms5220::{CLOCKS_PER_SAMPLE, Tms5110, Vsm};
use forge_z80::{Bus, Cpu};

use super::shared::colors::{level, weights};
use super::shared::dial::{Dial, Gear};
use super::shared::gfx::{Bitmap, Clip, Draw, Gfx, Layout, Skip, draw_map, steps};
use super::shared::inputs::{Dip, Dips, Inputs, PORTS};
use super::shared::machine::{Board, Frame, Machine};
use super::shared::roms::{name_in, take};
use super::shared::sound::Ay;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, DriverConfig, FrameInput};

/// The board's identifier.
pub const DRIVER_ID: &str = "valadon_bagman";
/// The CPU's clock: 18.432 MHz / 6.
const CLOCK: u64 = 3_072_000;
/// The speech chip's oscillator.
const TMS: u64 = 640_000;
/// Pixels a second (18.432 MHz / 3) over those of a frame.
pub const RATE: (u64, u64) = (6_144_000, 384 * 264);

/// The board's registry entry.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Valadon Automation Bagman", create };

/// The board's sets.
pub static SETS: &[&RomSetDesc] = &[
    &super::bagman_roms::BAGMAN,
    &super::bagman_roms::SBAGMAN,
    &super::bagman_roms::PICKIN,
    &super::bagman_roms::BOTANIC,
    &super::bagman_roms::SQUAITSA,
];

const PORT_TABLE: &str = include_str!("bagman_ports.tsv");
const TAGS: [&str; 3] = ["P1", "P2", "DSW"];

/// The PAL16R6's product terms: the register, and the columns of its array that must be high.
/// Column 4n is input n, 4n + 1 its inverse, 4n + 2 output n and 4n + 3 its inverse.
const TERMS: [(u8, u32); 23] = [
    (0, 0x0448_4840),
    (1, 0x0000_0044),
    (2, 0x0000_0444),
    (2, 0x0000_0884),
    (3, 0x0000_4444),
    (3, 0x0000_8084),
    (3, 0x0000_8804),
    (4, 0x0004_4444),
    (4, 0x0008_0084),
    (4, 0x0008_0804),
    (4, 0x0008_8004),
    (5, 0x0044_4444),
    (5, 0x0080_0084),
    (5, 0x0080_0804),
    (5, 0x0080_8004),
    (5, 0x0088_0004),
    (6, 0x0444_4444),
    (6, 0x0800_0084),
    (6, 0x0800_0804),
    (6, 0x0800_8004),
    (6, 0x0808_0004),
    (6, 0x0880_0004),
    (7, 0x1000_0000),
];

/// The PAL's array.
struct Pal {
    columns: u32,
}

forge_state::state_struct!(Pal { columns });

impl Pal {
    /// With every input high.
    fn new() -> Self {
        let mut pal = Self { columns: 0x1111_1111 };
        pal.clock();
        pal
    }

    fn input(&mut self, n: u16, high: bool) {
        let n = n * 4;
        self.columns = self.columns & !(3 << n) | if high { 1 } else { 2 } << n;
    }

    /// The registers take their next values, which the CPU reads.
    fn clock(&mut self) -> u8 {
        let mut high = 0xFFu8;
        for (register, term) in TERMS {
            if self.columns & term == term {
                high &= !(1 << register);
            }
        }
        self.columns = (0..8).fold(self.columns & 0x3333_3333, |c, n| {
            c | if high >> n & 1 != 0 { 4 } else { 8 } << (n * 4)
        });
        // Register 1 is bit 5, and register 6 is bit 0.
        (1..7).fold(0, |v, n| v | (high >> n & 1) << (6 - n))
    }
}

/// The two speech ROMs and what selects a bit in them: each bit of a ROM is a phrase.
struct Phrases {
    rom: Vec<u8>,
    /// The latch at $A800.
    latch: [bool; 8],
    at: u16,
}

impl Vsm for Phrases {
    fn bit(&mut self) -> bool {
        // The counter steps on the pulse's first edge, before the chip takes the bit: a phrase's
        // first bit is never read.
        self.at = (self.at + 1) & 0xFFF;
        let at = usize::from(self.at);
        // Either ROM is on with a 0; with both on, MAME found that the first one speaks.
        let base = match (self.latch[4], self.latch[5]) {
            (false, _) => 0,
            (_, false) => 0x1000,
            _ => return true,
        };
        let [a, b, c, ..] = self.latch.map(u8::from);
        self.rom[base + at] >> (7 - (a << 2 | b << 1 | c)) & 1 != 0
    }
}

/// The speech chip and the state machine that starts it.
struct Speech {
    tms: Tms5110,
    phrases: Phrases,
    /// What the state machine does at each of its 16 steps.
    program: Vec<u8>,
    /// Oscillator clocks since power on.
    at: u64,
    stream: Stream,
    out: Vec<i16>,
}

impl Speech {
    fn run_to(&mut self, at: u64) {
        let out = &mut self.out;
        self.tms.run(at.saturating_sub(self.at) as u32, &mut self.phrases, |v| out.push(v));
        self.at = self.at.max(at);
    }

    /// The state machine's program from its start: it resets the chip, then tells it to speak.
    fn start(&mut self) {
        for step in 0..32 {
            let v = self.program[step];
            if v & 0x40 != 0 {
                self.phrases.at = 0;
            }
            // CTL2 and CTL8 hang on one line; the other two are low.
            self.tms.set_ctl(if v & 4 != 0 { 10 } else { 0 });
            self.tms.set_pdc(v & 2 != 0, &mut self.phrases);
            if v & 0x80 != 0 {
                break;
            }
            self.run_to(self.at + 2);
        }
    }

    fn write(&mut self, n: usize, high: bool, at: u64) {
        self.run_to(at);
        let was = std::mem::replace(&mut self.phrases.latch[n], high);
        if n == 3 && high && !was {
            self.start();
        }
    }

    fn finish(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.run_to(at);
        self.stream.push(self.out.drain(..));
        mixer.mix_stream(&mut self.stream, 65_536);
    }

    fn reset(&mut self) {
        self.tms = Tms5110::new();
        (self.phrases.latch, self.phrases.at, self.at) = ([false; 8], 0, 0);
        self.stream.reset();
    }

    fn state(&mut self, io: &mut StateIo) {
        self.tms.state(io);
        self.phrases.latch.state(io);
        self.phrases.at.state(io);
        self.at.state(io);
        self.stream.state(io);
    }
}

/// Squash's dial: each read gives the way it went since the last one, with a rest between.
#[derive(Clone, Copy, Default)]
struct Turn {
    dial: Dial,
    seen: u8,
    moved: bool,
}

forge_state::state_struct!(Turn { dial, seen, moved });

impl Turn {
    fn read(&mut self) -> u8 {
        let now = self.dial.count();
        let way = now.wrapping_sub(self.seen) as i8;
        self.seen = now;
        self.moved = !self.moved && way != 0;
        match (self.moved, way > 0) {
            (false, _) => 0,
            (_, true) => 0x20,
            (_, false) => 0x40,
        }
    }
}

struct Ram {
    work: Box<[u8; 0x800]>,
    tiles: Box<[u8; 0x400]>,
    /// The tiles' colours; the sprites hide in the first row.
    colors: Box<[u8; 0x400]>,
    latch: [bool; 8],
    video: bool,
    irq: bool,
    /// The interrupt was on when VBLANK began.
    armed: bool,
    pal: Pal,
    turns: [Turn; 2],
}

forge_state::state_struct!(Ram { work, tiles, colors, latch, video, irq, armed, pal, turns });

impl Ram {
    fn new() -> Self {
        Self {
            work: Box::new([0; 0x800]),
            tiles: Box::new([0; 0x400]),
            colors: Box::new([0; 0x400]),
            latch: [false; 8],
            video: true,
            irq: false,
            armed: false,
            pal: Pal::new(),
            turns: [Turn::default(); 2],
        }
    }
}

/// What differs between the boards and their revisions.
#[derive(Clone, Copy)]
struct Kind {
    /// Pickin' and later have another memory map and two AY-3-8910s.
    two_ays: bool,
    /// Where a byte must have this value for a game to start or go well: not found out why.
    fixed: Option<(u16, u8)>,
    /// The board can blank the picture.
    blanks: bool,
    dial: bool,
    ay_clock: u64,
}

struct Lines<'a> {
    rom: &'a [u8],
    ram: &'a mut Ram,
    ay: &'a mut [Ay],
    speech: Option<&'a mut Speech>,
    kind: Kind,
    ports: &'a [u8; PORTS],
    frame: Frame,
    /// The frame's last cycle.
    vblank: u64,
}

impl Lines<'_> {
    /// Whether AY-3-8910 `n` is selected.
    fn selected(&self, n: usize) -> bool {
        !self.kind.two_ays || !self.ram.latch[5 + n]
    }

    fn port(&mut self, n: usize) -> u8 {
        let v = self.ports[n];
        if self.kind.dial { v & 0x9F | self.ram.turns[n].read() } else { v }
    }
}

impl Bus for Lines<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.kind.two_ays {
            return match address {
                0x0000..=0x5FFF => self.rom[a],
                0x7000..=0x77FF => self.ram.work[a & 0x7FF],
                0x8800..=0x8BFF => self.ram.tiles[a & 0x3FF],
                0x9800..=0x9BFF => self.ram.colors[a & 0x3FF],
                0xA800 => self.ports[2],
                _ => 0,
            };
        }
        match address {
            0x0000..=0x5FFF => self.rom[a],
            0x6000..=0x67FF => self.ram.work[a & 0x7FF],
            0x9000..=0x93FF => self.ram.tiles[a & 0x3FF],
            0x9800..=0x9BFF => self.ram.colors[a & 0x3FF],
            _ if let Some((at, v)) = self.kind.fixed
                && at == address =>
            {
                v
            }
            0xA000 => self.ram.pal.clock(),
            0xB000 => self.ports[2],
            0xC000..=0xFFFF => self.rom[a],
            _ => 0,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x6000..=0x67FF if !self.kind.two_ays => self.ram.work[a & 0x7FF] = value,
            0x7000..=0x77FF if self.kind.two_ays => self.ram.work[a & 0x7FF] = value,
            0x9000..=0x93FF if !self.kind.two_ays => self.ram.tiles[a & 0x3FF] = value,
            0x8800..=0x8BFF if self.kind.two_ays => self.ram.tiles[a & 0x3FF] = value,
            0x9800..=0x9BFF => self.ram.colors[a & 0x3FF] = value,
            0xA000..=0xA007 => {
                let on = value & 1 != 0;
                self.ram.latch[a & 7] = on;
                match a & 7 {
                    0 => {
                        self.ram.irq &= on;
                        self.ram.armed &= on;
                        self.ram.armed |= on && at <= self.vblank;
                    }
                    3 if self.kind.blanks => self.ram.video = on,
                    _ => {}
                }
            }
            0xA800..=0xA807 if !self.kind.two_ays => {
                // The PAL's inputs are address lines; that this latch stands for them is MAME's
                // finding, and the guards walk as on the board with it.
                self.ram.pal.input(address & 7, value & 1 != 0);
                if let Some(speech) = &mut self.speech {
                    speech.write(a & 7, value & 1 != 0, self.frame.on_chip(at, CLOCK, TMS));
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if port & 0xFF != 0x0C {
            return 0;
        }
        let mut v = 0xFF;
        for n in 0..self.ay.len() {
            if self.selected(n) {
                v &= match (self.ay[n].latch & 15, n) {
                    (14, 0) => self.port(0),
                    (15, 0) => self.port(1),
                    (14 | 15, _) => 0xFF,
                    _ => self.ay[n].read(),
                };
            }
        }
        v
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let at = self.frame.on_chip(at, CLOCK, self.kind.ay_clock);
        for n in 0..self.ay.len() {
            if self.selected(n) {
                match port & 0xFF {
                    0x08 => self.ay[n].latch = value,
                    0x09 => self.ay[n].write(value, at),
                    _ => {}
                }
            }
        }
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.ram.irq
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ram.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

struct Bagman {
    kind: Kind,
    rom: Vec<u8>,
    /// The first set of characters, and the second one where the board has it.
    tiles: Vec<Gfx>,
    sprites: Gfx,
    palette: Vec<[u8; 4]>,
    cpu: Cpu,
    ram: Ram,
    ay: Vec<Ay>,
    speech: Option<Speech>,
}

impl Bagman {
    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let name = name_in(set, SETS);
        let shortname = set.desc.shortname;
        let two_ays = matches!(name, "pickin" | "botanic" | "squaitsa") && shortname != "botanic2";
        let kind = Kind {
            two_ays,
            fixed: match shortname {
                "bagmans3" => Some((0xED01, 0x01)),
                "botanic2" => Some((0xA000, 0x0B)),
                _ => None,
            },
            blanks: two_ays || name == "sbagman",
            dial: name == "squaitsa",
            ay_clock: if two_ays { 1_500_000 } else { CLOCK / 2 },
        };
        let (x, y) = (steps(0, 8, 1), steps(0, 8, 8));
        let l = Layout { w: 8, h: 8, count: 512, planes: &[0, 0x8000], x: &x, y: &y, step: 64 };
        let first = take(set, "gfx1")?;
        let mut tiles = vec![Gfx::decode(&first, &l)];
        if let Some(second) = set.region("gfx2") {
            tiles.push(Gfx::decode(second, &l));
        }
        let (x, y) = ([x, steps(64, 8, 1)].concat(), [y, steps(128, 8, 8)].concat());
        let l = Layout { w: 16, h: 16, count: 128, planes: &[0, 0x8000], x: &x, y: &y, step: 256 };
        let speech = match (set.region("5110ctrl"), set.region("tmsprom")) {
            (Some(program), Some(rom)) => Some(Speech {
                tms: Tms5110::new(),
                phrases: Phrases { rom: rom.to_vec(), latch: [false; 8], at: 0 },
                program: program.to_vec(),
                at: 0,
                stream: Stream::new(TMS / u64::from(CLOCKS_PER_SAMPLE), DEFAULT_SAMPLE_RATE),
                out: Vec::with_capacity(256),
            }),
            _ => None,
        };
        let mut rom = take(set, "maincpu")?;
        if name == "sbagman" && shortname != "sbagmani" {
            // The address lines of the ROMs at $C000 cross in two places.
            for (a, b) in [(0xCE00, 0xFE00), (0xD400, 0xE400)] {
                let (low, high) = rom.split_at_mut(b);
                low[a..a + 0x200].swap_with_slice(&mut high[..0x200]);
            }
        }
        Ok(Self {
            kind,
            rom,
            tiles,
            sprites: Gfx::decode(&first, &l),
            palette: palette(&take(set, "proms")?),
            cpu: crate::z80::power_on(),
            ram: Ram::new(),
            ay: ays(kind),
            speech,
        })
    }
}

fn ays(kind: Kind) -> Vec<Ay> {
    (0..1 + usize::from(kind.two_ays)).map(|_| Ay::new(kind.ay_clock, 0.4)).collect()
}

/// Red and green through 1,000, 470 and 220 ohms, blue through 470 and 220, each with 470 ohms to
/// ground, which leaves blue's full level a little lower.
fn palette(prom: &[u8]) -> Vec<[u8; 4]> {
    let (rg, b) = (weights([1000.0, 470.0, 220.0], 470.0), weights([470.0, 220.0], 470.0));
    let full = |r: &[f64]| {
        let g: f64 = r.iter().map(|r| 1.0 / r).sum();
        g / (g + 1.0 / 470.0)
    };
    let b = b.map(|w| w * full(&[470.0, 220.0]) / full(&[1000.0, 470.0, 220.0]));
    prom.iter()
        .map(|&v| [level(&rg, v & 7), level(&rg, v >> 3 & 7), level(&b, v >> 6), 0xFF])
        .collect()
}

impl Board for Bagman {
    fn summary(&self) -> String {
        let more = match (self.kind.two_ays, &self.speech) {
            (true, _) => "2x AY-3-8910",
            (_, Some(_)) => "AY-3-8910, TMS5110A",
            _ => "AY-3-8910",
        };
        format!("Valadon: Z80 at 3 MHz, {more}")
    }

    fn run(&mut self, frame: Frame, ports: &[u8; PORTS], pads: &FrameInput) {
        if self.kind.dial {
            for (player, turn) in self.ram.turns.iter_mut().enumerate() {
                turn.dial.turn(pads, player, pads.axes[player][2], GEAR);
            }
        }
        self.ram.irq |= frame.index > 0 && self.ram.armed;
        self.ram.armed = self.ram.latch[0];
        let (_, end) = frame.cycles(CLOCK);
        let mut bus = Lines {
            rom: &self.rom,
            ram: &mut self.ram,
            ay: &mut self.ay,
            speech: self.speech.as_mut(),
            kind: self.kind,
            ports,
            frame,
            vblank: end,
        };
        crate::trace::run_z80(&mut self.cpu, &mut bus, end);
    }

    fn mix(&mut self, frame: Frame, mixer: &mut AudioMixer) {
        for ay in &mut self.ay {
            ay.finish(frame.chip_end(self.kind.ay_clock), mixer);
        }
        if let Some(speech) = &mut self.speech {
            speech.finish(frame.chip_end(TMS), mixer);
        }
    }

    fn draw(&mut self, bitmap: &mut Bitmap) {
        if !self.ram.video {
            bitmap.fill(0);
            return;
        }
        let clip = bitmap.clip;
        // One set at a time, as each is its own ROM pair.
        let ram = &self.ram;
        for (set, gfx) in self.tiles.iter().enumerate() {
            let both = self.tiles.len() > 1;
            draw_map(bitmap, gfx, clip, (32, 32), (0, 0), |col, row| {
                let i = row * 32 + col;
                let attr = ram.colors[i];
                if both && usize::from(attr >> 4 & 1) != set {
                    return None;
                }
                Some(Draw {
                    code: usize::from(ram.tiles[i]) | usize::from(attr & 0x20) << 3,
                    base: u16::from(attr & 15) << 2,
                    flip_x: false,
                    flip_y: false,
                    x: 0,
                    y: 0,
                    skip: Skip::Nothing,
                })
            });
        }
        let turned = i32::from(self.upside_down());
        for &[code, attr, y, x] in ram.colors[..32].as_chunks::<4>().0.iter().rev() {
            if y == 0 || x == 0 {
                continue;
            }
            bitmap.draw(
                &self.sprites,
                clip,
                Draw {
                    code: usize::from(code & 0x3F) | usize::from(attr & 0x20) << 1,
                    base: u16::from(attr & 15) << 2,
                    flip_x: code & 0x40 != 0,
                    flip_y: code & 0x80 != 0,
                    // Upside down, sprites are a pixel off the other way.
                    x: i32::from(x) - turned,
                    y: 240 - i32::from(y),
                    skip: Skip::Pen(0),
                },
            );
        }
    }

    fn palette(&self) -> &[[u8; 4]] {
        &self.palette
    }

    fn upside_down(&self) -> bool {
        self.ram.latch[1]
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.ram = Ram::new();
        self.ay = ays(self.kind);
        if let Some(speech) = &mut self.speech {
            speech.reset();
        }
    }

    fn set_speed(&mut self, frame: Frame) {
        self.cpu.set_cycles(frame.part(CLOCK, 0, 1));
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        for ay in &mut self.ay {
            ay.state(io);
        }
        if let Some(speech) = &mut self.speech {
            speech.state(io);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.ram.work[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        if !self.kind.dial {
            return Vec::new();
        }
        vec![
            ("Left stick, D-pad", "move"),
            ("Right stick, mouse", "turn the dial"),
            ("A", "button 1"),
            ("Select", "coin"),
            ("Start", "start"),
        ]
    }
}

/// Squash only sees which way its dial goes, so a step every other frame is a fast turn.
const GEAR: Gear = Gear { stick: 320, pad: 0, mouse: 16_384.0 };

fn create(set: &LoadedRomSet, config: &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String> {
    let name = name_in(set, SETS);
    let dips = Dips {
        banks: [Some(2), None],
        free_play: (name == "pickin").then_some((Dip { port: 2, mask: 8 }, 0)),
        difficulty: matches!(name, "bagman" | "sbagman" | "squaitsa")
            .then_some((Dip { port: 2, mask: 0x18 }, [0x18, 0x18, 0x10, 0x08, 0x00])),
    };
    let inputs = Inputs::new(PORT_TABLE, name, &TAGS, dips).four_way(name.ends_with("bagman"));
    let bitmap = Bitmap::new(256, 256, Clip { x0: 0, x1: 255, y0: 16, y1: 239 });
    Ok(Box::new(Machine::new(set.desc, Bagman::new(set)?, inputs, config, RATE, bitmap, *b"BAGM")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pal_answers_the_same_way_after_the_same_inputs() {
        let (mut a, mut b) = (Pal::new(), Pal::new());
        for p in [&mut a, &mut b] {
            p.input(0, false);
        }
        assert_eq!(a.clock(), b.clock());
        assert_eq!(a.columns, b.columns);
    }

    #[test]
    fn the_dial_rests_between_two_turns() {
        let mut t = Turn::default();
        assert_eq!(t.read(), 0);
        let input = FrameInput::default();
        let gear = Gear { stick: 256, pad: 0, mouse: 0.0 };
        t.dial.turn(&input, 0, 32_767, gear);
        assert_eq!((t.read(), t.read()), (0x20, 0));
        t.dial.turn(&input, 0, -32_767, gear);
        assert_eq!(t.read(), 0x40);
    }
}
