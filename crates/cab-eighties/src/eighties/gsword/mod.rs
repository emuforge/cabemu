//! Allumer's Great Swordsman, sold by Taito.
//!
//! Port of MAME 0.289's `src/mame/taito/gsword.cpp`, `gsword.h` and `gsword_v.cpp` by Steve
//! Ellenoff, Jarek Parchanski and Vas Crabb (BSD-3-Clause). A Z80 runs the game, a second one the music and
//! the controls, and a third the speech; two wired UPI-41s carry bytes between the first two.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_mcs48::Model;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb};
use super::common::roms::fixed;
use super::common::sound::{Psg, Speech};
use super::common::upi::{CYCLES, Pair, Pins, Upi};
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, convert, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "gsword",
    family_name: "Taito Great Swordsman",
    create: create::<Swordsman>,
};

const CLOCK: u64 = 3_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// The second Z80's NMI comes 240 times a second.
const BEAT: u64 = CLOCK / 240;

/// The third Z80 and what it reaches.
struct Talk {
    rom: Box<[u8; 0x8000]>,
    latch: u8,
    speech: Speech,
    lines: Lines,
}

impl Map for Talk {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x7FFF => self.rom[usize::from(address)],
            0xA000 => self.latch,
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if address == 0x8000 {
            self.speech.write(value, at);
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The second Z80 and what it reaches.
struct Sound {
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x400]>,
    psgs: [Psg; 2],
    /// Bit 6 of the second PSG's register 7: whether its port A is an output.
    port_out: bool,
    port: u8,
    nmi_on: bool,
    /// A protection check is under way, and a counter in RAM reads otherwise.
    checked: bool,
    beat: u64,
    pair: Pair,
    /// The chip with the controls.
    controls: Upi,
    pins: Pins,
    talk_cpu: Side,
    talk: Talk,
}

impl Sound {
    /// The second PSG's port A.
    fn set_port(&mut self) {
        let v = if self.port_out { self.port } else { 0xFF };
        self.checked = v & 0x80 == 0;
        match v {
            0xFF | 2 => self.nmi_on = false,
            0x0D | 0x0F | 0xFE => self.nmi_on = true,
            _ => {}
        }
    }

    fn chip(&mut self, port: u8, at: u64) -> &mut Upi {
        let at = convert(at, CLOCK, CYCLES);
        if port & 0x40 != 0 {
            return self.pair.at(1, at);
        }
        self.controls.run(self.pins, at);
        &mut self.controls
    }
}

impl Bus for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x3FFF => self.rom[usize::from(address)],
            0x4005 if self.checked => 0,
            0x4004 if self.checked => self.ram[4] & 0x7F,
            0x4000..=0x43FF => self.ram[usize::from(address & 0x3FF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x4000..=0x43FF => self.ram[usize::from(address & 0x3FF)] = value,
            0x6000 => {
                self.talk_cpu.run("audiocpu", &mut On(&mut self.talk), at);
                self.talk.latch = value;
                self.talk.lines.nmi = true;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port as u8 {
            p @ (0 | 1 | 0x40 | 0x41) => self.chip(p, at).read(p & 1 != 0),
            0x60 => self.psgs[0].latched().wrapping_add(1),
            0x61 => self.psgs[0].read(),
            0x80 => self.psgs[1].latched().wrapping_add(1),
            0x81 => self.psgs[1].read(),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port as u8 {
            p @ (0 | 1 | 0x40 | 0x41) => self.chip(p, at).write(p & 1 != 0, value),
            0x60 => self.psgs[0].address(value),
            0x61 => self.psgs[0].write(value, at / 2),
            0x80 => self.psgs[1].address(value),
            0x81 => {
                self.psgs[1].write(value, at / 2);
                match self.psgs[1].latched() {
                    7 if self.port_out != (value & 0x40 != 0) => {
                        self.port_out = !self.port_out;
                        self.set_port();
                    }
                    14 => {
                        self.port = value;
                        if self.port_out {
                            self.set_port();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn nmi(&mut self, at: u64) -> bool {
        let due = at >= self.beat;
        if due {
            self.beat += BEAT;
        }
        due && self.nmi_on
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        self.beat
    }
}

struct Shared {
    rom: Box<[u8; 0x9000]>,
    ram: Box<[u8; 0x1000]>,
    /// `$A000..$A800`, the objects among it.
    objects: Box<[u8; 0x800]>,
    attributes: [u8; 0x80],
    map: Box<[u8; 0x800]>,
    bank: u8,
    control: u8,
    scroll: u8,
    sub: Side,
    sound: Sound,
    lines: Lines,
}

impl Shared {
    /// The first Z80's chip, after the instruction that is under way at `at`.
    fn chip(&mut self, at: u64) -> &mut Upi {
        self.sub.run("sub", &mut self.sound, at);
        self.sound.pair.at(0, convert(at, CLOCK, CYCLES) + 1)
    }
}

impl Map for Shared {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x8FFF => self.rom[a],
            0x9000..=0x9FFF => self.ram[a & 0xFFF],
            0xA000..=0xA7FF => self.objects[a & 0x7FF],
            0xB000..=0xB7FF => self.map[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0x9000..=0x9FFF => self.ram[a & 0xFFF] = value,
            0xA000..=0xA7FF => self.objects[a & 0x7FF] = value,
            0xA980 => self.bank = value,
            0xAA80 => self.control = value,
            0xAB00 => self.scroll = value,
            0xAB80..=0xABFF => self.attributes[a & 0x7F] = value,
            0xB000..=0xB7FF => self.map[a & 0x7FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port as u8 {
            p @ (0x7E | 0x7F) => self.chip(at).read(p & 1 != 0),
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        if let p @ (0x7E | 0x7F) = port as u8 {
            self.chip(at).write(p & 1 != 0, value);
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Swordsman {
    cpu: Cpu,
    shared: Shared,
    now: u64,
    chars: Sheet,
    sprites: [Sheet; 2],
    colours: Vec<[u8; 4]>,
    /// The transparent dots of each sprite colour.
    clear: [u32; 64],
    picture: Picture,
}

impl Board for Swordsman {
    const PORTS: &'static [&'static str] =
        &["IN0", "IN1", "COINS", "DSW0", "DSW1", "DSW2", "MCU1.P1"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        // Dots in eights, then those in squares of 16, 32 and so on, as the chips count them.
        let x: [u32; 32] = std::array::from_fn(|i| {
            let i = i as u32;
            (i & 3) + (i >> 2 & 1) * 64 + (i >> 3 & 1) * 128 + (i >> 4) * 512
        });
        let y: [u32; 32] = std::array::from_fn(|i| {
            let i = i as u32;
            (i & 7) * 8 + (i >> 3 & 1) * 256 + (i >> 4) * 1024
        });
        let tiles = |name: &str, n: usize| {
            let rom = region(set, name)?;
            let step = (n * n * 2) as u32;
            let layout = Layout { planes: &[0, 4], x: &x[..n], y: &y[..n], step };
            Ok::<_, String>(Sheet::decode(rom, rom.len() * 4 / (n * n), &layout))
        };
        let proms = region(set, "proms")?;
        // Resistors of 1,000, 470 and 220 ohms.
        let level = |bits: [u8; 3]| bits[0] * 0x21 + bits[1] * 0x47 + bits[2] * 0x97;
        let colour = |n: usize| {
            let [a, b] = [proms[n + 0x100], proms[n]];
            let bit = |v: u8, n: u8| v >> n & 1;
            rgb(
                level([bit(a, 0), bit(a, 1), bit(a, 2)]),
                level([bit(a, 3), bit(b, 0), bit(b, 1)]),
                level([0, bit(b, 2), bit(b, 3)]),
            )
        };
        let table = |n: usize| usize::from((proms[n + 0x200] << 4).reverse_bits()) | 0x80;
        let colours = (0..256).map(colour).chain((0..256).map(|n| colour(table(n)))).collect();
        let clear = std::array::from_fn(|c| {
            (0..4).fold(0, |m, d| m | u32::from(table(c * 4 + d) == 0x8F) << d)
        });
        let chip =
            |name: &'static str| Ok::<_, String>(Upi::new(Model::I8741, region(set, name)?, name));
        Ok(Self {
            cpu: crate::z80::power_on(),
            shared: Shared {
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x1000]),
                objects: Box::new([0; 0x800]),
                attributes: [0; 0x80],
                map: Box::new([0; 0x800]),
                bank: 0,
                control: 0,
                scroll: 0,
                sub: Side::default(),
                sound: Sound {
                    rom: fixed(region(set, "sub")?),
                    ram: Box::new([0; 0x400]),
                    psgs: std::array::from_fn(|_| Psg::ay(CLOCK / 2)),
                    port_out: false,
                    port: 0,
                    nmi_on: false,
                    checked: false,
                    beat: BEAT,
                    pair: Pair::new([chip("mcu1")?, chip("mcu2")?]),
                    controls: chip("mcu3")?,
                    pins: (0xFF, 0xFF, true, true),
                    talk_cpu: Side::default(),
                    talk: Talk {
                        rom: fixed(region(set, "audiocpu")?),
                        latch: 0,
                        speech: Speech::new(CLOCK),
                        lines: Lines::default(),
                    },
                },
                lines: Lines::default(),
            },
            now: 0,
            chars: tiles("gfx1", 8)?,
            sprites: [tiles("gfx2", 16)?, tiles("gfx3", 32)?],
            colours,
            clear,
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taito Great Swordsman (3x Z80 at 3 MHz, 3x 8041, 2x AY-3-8910, MSM5205)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let s = &mut self.shared;
        s.lines = Lines::default();
        s.sub.cpu.reset();
        s.sound.talk_cpu.cpu.reset();
        s.sound.nmi_on = false;
        s.sound.checked = false;
        for p in &mut s.sound.psgs {
            p.reset(self.now / 2);
        }
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let p: [u8; 7] = std::array::from_fn(|i| io.ports[i] as u8);
        let s = &mut self.shared;
        s.sound.pins = (p[0], p[1], p[2] & 1 != 0, p[2] & 2 != 0);
        s.sound.pair.ports = [[p[6], p[5]], [p[3] & 0xFC | 2, p[4]]];
        s.lines.once |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.shared), self.now);
        let s = &mut self.shared;
        s.sub.run("sub", &mut s.sound, self.now);
        let s = &mut s.sound;
        s.talk_cpu.run("audiocpu", &mut On(&mut s.talk), self.now);
        let t = convert(self.now, CLOCK, CYCLES);
        s.pair.run(t);
        s.controls.run(s.pins, t);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let s = &self.shared;
        let turned = s.control & 0x10 != 0;
        let high = usize::from(s.bank & 3) << 8;
        let colours = u16::from(s.control >> 5 & 3) * 64;
        let scroll = i32::from(s.scroll);
        self.picture.map(VIEW, &self.chars, (32, 64), &[0], &[scroll], |col, row| {
            let code = usize::from(s.map[row * 32 + col]) | high;
            Tile {
                code,
                pen: (code >> 6) as u16 * 4 + colours,
                fx: turned,
                fy: turned,
                ..Tile::default()
            }
        });
        for i in (0..0x80).step_by(2) {
            let [y, x] = [s.objects[0x780 + i], s.objects[0x781 + i]].map(i32::from);
            if y == 0xF1 {
                continue;
            }
            let [tile, colour] = [s.objects[0x380 + i], s.objects[0x381 + i] & 0x3F];
            let big = usize::from(tile >> 7);
            let t = Tile {
                code: usize::from(tile & 0x7F),
                pen: 256 + u16::from(colour) * 4,
                clear: self.clear[usize::from(colour)],
                fx: (s.attributes[i] & 2 != 0) != turned,
                fy: (s.attributes[i] & 1 != 0) != turned,
                mark: 0,
            };
            let (x, y) = ((x - 56) & 0xFF, 241 - y - 16 * big as i32);
            self.picture.tile(VIEW, &self.sprites[big], t, x, y);
        }
        self.picture.show(VIEW, &self.colours, false, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        let s = &mut self.shared.sound;
        for p in &mut s.psgs {
            p.run_to(self.now / 2);
            p.mix(mixer, 0.3);
        }
        s.talk.speech.level.run_to(self.now);
        s.talk.speech.mix(mixer, 0.6);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.shared.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GSWD", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let s = &mut self.shared;
            s.ram.state(io);
            s.objects.state(io);
            s.attributes.state(io);
            s.map.state(io);
            s.bank.state(io);
            s.control.state(io);
            s.scroll.state(io);
            s.sub.state(io);
            s.lines.state(io);
            let s = &mut s.sound;
            s.ram.state(io);
            for p in &mut s.psgs {
                p.state(io);
            }
            s.port_out.state(io);
            s.port.state(io);
            s.nmi_on.state(io);
            s.checked.state(io);
            s.beat.state(io);
            s.pair.state(io);
            s.controls.state(io);
            s.talk_cpu.state(io);
            s.talk.latch.state(io);
            s.talk.speech.state(io);
            s.talk.lines.state(io);
        });
    }
}
