//! Taito's KiKi KaiKai board: KiKi KaiKai, Kick and Run.
//!
//! Port of MAME 0.289's `src/mame/taito/kikikai.cpp` by Ernesto Corvi (BSD-3-Clause). Two Z80s at
//! 6 MHz share the picture's RAM, one for the game and one for a YM2203, and a 6801U4 has the coins and
//! controls. Kick and Run has a third Z80 at 4 MHz for players 3 and 4. The picture is made of
//! columns of tiles only, as Bubble Bobble's is.

mod mcu;
mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
use mcu::Mcu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb444_proms, steps};
use super::common::roms::fixed;
use super::common::sound::Opn;
use super::common::{Board, Frame, Grid, Side, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "kikikai",
    family_name: "Taito KiKi KaiKai / Kick and Run",
    create: create::<KikiKai>,
};

/// The clock of the two large Z80s and of the dots.
const CLOCK: u64 = 6_000_000;
/// The third Z80's.
const SUB_CLOCK: u64 = 4_000_000;
const LINES: u64 = 264;
/// The vertical blank's lines, the frame's first.
const BLANK: u64 = 40;
/// The pen of the backdrop, black.
const BLACK: u16 = 256;

/// What the main Z80 reaches.
struct Main {
    rom: Box<[u8; 0x28000]>,
    /// `$C000..$E800` is shared with the sound Z80.
    ram: Box<[u8; 0x2800]>,
    /// `$E800..$E900`, shared with the 6801.
    shared: Box<[u8; 0x100]>,
    work: Box<[u8; 0x700]>,
    /// `$F800`, shared with the third Z80.
    link: Box<[u8; 0x800]>,
    bank: usize,
    high_tiles: bool,
    irq: bool,
    system: u8,
    mcu: Mcu,
    sound_reset: bool,
}

impl Bus for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0xBFFF => self.rom[0x8000 + self.bank * 0x4000 + (a & 0x3FFF)],
            0xC000..=0xE7FF => self.ram[a - 0xC000],
            0xE800..=0xE8FF => {
                self.mcu.run_to(&mut self.shared, at);
                self.shared[a & 0xFF]
            }
            0xE900..=0xEFFF => self.work[a - 0xE900],
            0xF010 => self.system,
            0xF800.. => self.link[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xE7FF => self.ram[a - 0xC000] = value,
            0xE800..=0xE8FF => {
                self.mcu.run_to(&mut self.shared, at);
                self.shared[a & 0xFF] = value;
            }
            0xE900..=0xEFFF => self.work[a - 0xE900] = value,
            0xF000 => {
                self.bank = usize::from(value & 7);
                self.high_tiles = value & 0x20 != 0;
            }
            0xF008 => {
                self.mcu.run_to(&mut self.shared, at);
                self.mcu.hold(value & 2 == 0);
                self.sound_reset = value & 4 == 0;
            }
            0xF800.. => self.link[a & 0x7FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, at: u64) -> u8 {
        self.irq = false;
        self.mcu.run_to(&mut self.shared, at);
        self.shared[0]
    }
}

/// What is the sound Z80's own.
struct Sound {
    rom: Box<[u8; 0x8000]>,
    work: Box<[u8; 0x1800]>,
    ym: Opn,
    irq: bool,
}

struct SoundBus<'a> {
    own: &'a mut Sound,
    ram: &'a mut [u8; 0x2800],
}

impl Bus for SoundBus<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.own.rom[a],
            0x8000..=0xA7FF => self.ram[a - 0x8000],
            0xA800..=0xBFFF => self.own.work[a - 0xA800],
            0xC000..=0xC001 => self.own.ym.read(a as u8 & 1, at / 2),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x8000..=0xA7FF => self.ram[a - 0x8000] = value,
            0xA800..=0xBFFF => self.own.work[a - 0xA800] = value,
            0xC000..=0xC001 => self.own.ym.write(a as u8 & 1, value, at / 2),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.own.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.own.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.own.irq = false;
        0xFF
    }
}

/// Kick and Run's third Z80, with the controls of players 3 and 4.
struct Sub {
    side: Side,
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x800]>,
    ports: [u8; 4],
    irq: bool,
}

struct SubBus<'a> {
    rom: &'a [u8; 0x4000],
    ram: &'a mut [u8; 0x800],
    link: &'a mut [u8; 0x800],
    ports: [u8; 4],
    irq: &'a mut bool,
}

impl Bus for SubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x3FFF => self.rom[a],
            0x4000..=0x47FF => self.ram[a & 0x7FF],
            0x8000..=0x87FF => self.link[a & 0x7FF],
            0xC000..=0xC003 => self.ports[a & 3],
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0x4000..=0x47FF => self.ram[a & 0x7FF] = value,
            0x8000..=0x87FF => self.link[a & 0x7FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq = false;
        0xFF
    }
}

/// The board.
pub struct KikiKai {
    cpu: Cpu,
    main: Main,
    sound_cpu: Side,
    sound: Sound,
    sub: Option<Sub>,
    tiles: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl KikiKai {
    fn column(&mut self, at: usize, height: usize, x: usize, y: usize, kick: Option<u8>) {
        let clip = Clip::new(0, 256, 16, 240);
        for half in 0..2 {
            for row in 0..height {
                let at = at + half * 0x40 + row * 2;
                let (low, high) = (usize::from(self.main.ram[at]), self.main.ram[at + 1]);
                let h = usize::from(high);
                let (code, colour, fx) = match kick {
                    Some(attributes) => (
                        low | (h & 7) << 8
                            | (h & 0x80) << 4
                            | usize::from(self.main.high_tiles) << 12,
                        (high & 0x38) >> 3 | (attributes & 2) << 2,
                        high & 0x40 != 0,
                    ),
                    None => (low | (h & 0x1F) << 8, high >> 5, false),
                };
                let t = Tile {
                    code,
                    pen: u16::from(colour) * 16,
                    clear: 1 << 15,
                    fx,
                    ..Tile::default()
                };
                let (x, y) = ((x + half * 8) & 0xFF, (y + row * 8) & 0xFF);
                self.picture.tile(clip, &self.tiles, t, x as i32, y as i32);
            }
        }
    }

    /// Where an object's tiles are, and how many rows it has.
    fn object(number: u8, column_mask: u8) -> (usize, usize) {
        let n = usize::from(number);
        if number & 0x80 == 0 {
            ((n & 0x1F) * 0x80 + ((n & 0x60) >> 1) + 12, 2)
        } else {
            (usize::from(number & column_mask) * 0x80, 32)
        }
    }

    fn draw_kikikai(&mut self) {
        self.picture.fill(BLACK);
        let mut x = 0;
        for offs in (0x1500..0x1800).step_by(4) {
            let [oy, n, ox, attributes] = std::array::from_fn(|i| self.main.ram[offs + i]);
            if [oy, n, ox, attributes] == [0; 4] || n & 0x80 == 0 && (oy == 0 || ox == 0) {
                continue;
            }
            x = if n & 0xC0 == 0xC0 { x + 16 } else { usize::from(ox) };
            let (at, height) = Self::object(n, 0x3F);
            let y = 512 - height * 8 - usize::from(oy);
            self.column(at, height, x, y, None);
        }
    }

    fn draw_kicknrun(&mut self) {
        self.picture.fill(255);
        let mut x = 0;
        for offs in (0x1500..0x19C0).step_by(4) {
            let [oy, n, ox, attributes] = std::array::from_fn(|i| self.main.ram[offs + i]);
            if (0x1800..0x1980).contains(&offs) || [oy, n, ox, attributes] == [0; 4] {
                continue;
            }
            x = if n & 0xC0 == 0xC0 { x + 16 } else { usize::from(ox) };
            let (at, height) = Self::object(n, 0x3F);
            let y = 512 - height * 8 - usize::from(oy);
            self.column(at, height, x, y, Some(attributes));
        }
    }
}

impl Board for KikiKai {
    const PORTS: &'static [&'static str] =
        &["IN0", "IN1", "IN2", "IN3", "DSW0", "DSW1", "IN4", "IN5", "IN6", "IN7"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let kick = set.desc.canonical_parent() == "kicknrun";
        let parts = if kick { &roms::KICKNRUN_MAINCPU } else { &roms::KIKIKAI_MAINCPU };
        let gfx = region(set, "gfx1")?;
        let gfx = if kick { roms::KICKNRUN_GFX1.place(gfx) } else { gfx.to_vec() };
        let gfx: Vec<u8> = gfx.iter().map(|b| !b).collect();
        let x = [3, 2, 1, 0, 11, 10, 9, 8];
        let layout = Layout {
            planes: &[0x10_0000, 0x10_0004, 0, 4],
            x: &x,
            y: &steps::<8>(0, 16),
            step: 128,
        };
        let mut colours = rgb444_proms(region(set, "proms")?, 256);
        colours.resize(512, [0, 0, 0, 0xFF]);
        let sub = if kick {
            Some(Sub {
                side: Side::default(),
                rom: fixed(region(set, "sub")?),
                ram: Box::new([0; 0x800]),
                ports: [0xFF; 4],
                irq: false,
            })
        } else {
            None
        };
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(&parts.place(region(set, "maincpu")?)),
                ram: Box::new([0; 0x2800]),
                shared: Box::new([0; 0x100]),
                work: Box::new([0; 0x700]),
                link: Box::new([0; 0x800]),
                bank: 0,
                high_tiles: false,
                irq: false,
                system: 0xFF,
                mcu: Mcu::new(region(set, "mcu")?),
                sound_reset: false,
            },
            sound_cpu: Side::default(),
            sound: Sound {
                rom: fixed(region(set, "audiocpu")?),
                work: Box::new([0; 0x1800]),
                ym: Opn::new(CLOCK / 2),
                irq: false,
            },
            sub,
            tiles: Sheet::decode(&gfx, 0x2000, &layout),
            colours,
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(CLOCK, 384 * LINES)
    }

    fn summary(&self) -> &'static str {
        if self.sub.is_some() {
            "Taito Kick and Run (2x Z80 at 6 MHz, Z80 at 4 MHz, MC6801U4, YM2203)"
        } else {
            "Taito KiKi KaiKai (2x Z80 at 6 MHz, MC6801U4, YM2203)"
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.sound_cpu.cpu.reset();
        self.main.irq = false;
        self.main.bank = 0;
        self.main.high_tiles = false;
        self.main.mcu.hold(true);
        self.main.mcu.hold(false);
        self.main.sound_reset = false;
        self.sound.irq = false;
        self.sound.ym.chip.reset();
        if let Some(s) = &mut self.sub {
            s.side.cpu.reset();
        }
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let p: [u8; 10] = std::array::from_fn(|i| io.ports[i] as u8);
        self.main.mcu.inputs = [p[0], p[1], p[2]];
        self.main.system = p[3];
        self.sound.ym.chip.set_port_a(p[4]);
        self.sound.ym.chip.set_port_b(p[5]);
        if io.vblank() {
            self.main.irq = true;
            self.sound.irq = true;
        }
        if let Some(s) = &mut self.sub {
            s.ports = [p[6], p[7], p[8], p[9]];
            s.irq |= io.vblank();
            // The switch of one board for four players lets the third Z80 run.
            if io.index == 0 {
                s.side.hold(p[5] & 0x80 != 0);
            }
        }
        for line in 0..LINES {
            if line == 0 || line == BLANK {
                self.main.mcu.set_irq(line == 0 && io.vblank());
            }
            // The dots' clock is the processors': a line ends on a whole cycle.
            let until = self.grid().at(CLOCK, io.index, line + 1, LINES) + 1;
            // The sound Z80 does sums for the game in the RAM they share: each runs to where the
            // other is, an instruction at a time.
            while self.cpu.cycles() < until {
                let other = self.sound_cpu.cpu.cycles();
                io.run(&mut self.cpu, &mut self.main, until.min(other + 1));
                if self.main.sound_reset != self.sound_cpu.held() {
                    self.sound_cpu.hold(self.main.sound_reset);
                }
                let mut bus = SoundBus { own: &mut self.sound, ram: &mut self.main.ram };
                self.sound_cpu.run("audiocpu", &mut bus, (until - 1).min(self.cpu.cycles()));
            }
            self.main.mcu.run_to(&mut self.main.shared, until - 1);
            if let Some(s) = &mut self.sub {
                let mut bus = SubBus {
                    rom: &s.rom,
                    ram: &mut s.ram,
                    link: &mut self.main.link,
                    ports: s.ports,
                    irq: &mut s.irq,
                };
                s.side.run("sub", &mut bus, until * SUB_CLOCK / CLOCK);
            }
        }
        self.sound.ym.run_to(self.grid().at(CLOCK, io.index + 1, 0, 1) / 2);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        if self.sub.is_some() {
            self.draw_kicknrun();
        } else {
            self.draw_kikikai();
        }
        self.picture.show(Clip::new(0, 256, 16, 240), &self.colours, false, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.sound.ym.mix(mixer, 1.0, 0.3);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KIKI", 1, |io, _| {
            self.cpu.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.shared.state(io);
            m.work.state(io);
            m.link.state(io);
            let mut bank = m.bank as u8;
            bank.state(io);
            m.bank = usize::from(bank & 7);
            m.high_tiles.state(io);
            m.irq.state(io);
            m.mcu.state(io);
            m.sound_reset.state(io);
            self.sound_cpu.state(io);
            self.sound.work.state(io);
            self.sound.ym.state(io);
            self.sound.irq.state(io);
            if let Some(s) = &mut self.sub {
                s.side.state(io);
                s.ram.state(io);
                s.irq.state(io);
            }
        });
    }
}
