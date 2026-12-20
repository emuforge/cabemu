//! Taito's Exzisus.
//!
//! Port of MAME 0.289's `src/mame/taito/exzisus.cpp` by Yochizo (BSD-3-Clause). Three Z80s at 6 MHz
//! share RAM in pairs, and a fourth plays a YM2151. The picture is two layers of columns of tiles,
//! as Bubble Bobble's one is.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb444_proms, steps};
use super::common::pc060ha::Pc060ha;
use super::common::roms::fixed;
use super::common::sound::Opm;
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, convert, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "exzisus", family_name: "Taito Exzisus", create: create::<Exzisus> };

const CLOCK: u64 = 6_000_000;
const SOUND_CLOCK: u64 = 4_000_000;
/// The three Z80s' turns in a frame: about a hundred cycles, as they hand each other flags right at
/// the vertical blank.
const TURNS: u64 = 1024;

struct Sound {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x1000]>,
    ym: Opm,
    link: Pc060ha,
    nmi_before: bool,
    nmi_fell: bool,
}

impl Sound {
    /// Notes a change of the NMI's level.
    fn see_nmi(&mut self) {
        let now = self.link.nmi();
        self.nmi_fell |= now && !self.nmi_before;
        self.nmi_before = now;
    }
}

impl Bus for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0x8FFF => self.ram[a & 0xFFF],
            0x9000..=0x9001 => self.ym.status(at),
            0xA001 => {
                let v = self.link.sound_read();
                self.see_nmi();
                v
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x8FFF => self.ram[usize::from(address & 0xFFF)] = value,
            0x9000..=0x9001 => self.ym.write(address as u8 & 1, value, at),
            0xA000 => self.link.sound_port(value),
            0xA001 => {
                self.link.sound_write(value);
                self.see_nmi();
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.ym.irq(at)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.ym.chip.irq() { at } else { self.ym.next() }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi_fell { at } else { u64::MAX }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi_fell)
    }
}

struct Shared {
    /// The objects and the tiles' numbers of each layer, `$C000..$E000`.
    layers: [Box<[u8; 0x2000]>; 2],
    /// Between the first Z80 and the second, and between the first and the third.
    ab: Box<[u8; 0x800]>,
    ac: Box<[u8; 0x1000]>,
    /// The second's and the third's own.
    own: [Box<[u8; 0x1000]>; 2],
    banks: [usize; 2],
    flipped: bool,
    restart_c: bool,
    ports: [u8; 5],
    sound_cpu: Side,
    sound: Sound,
}

impl Shared {
    fn sound_to(&mut self, at: u64) {
        self.sound_cpu.run("audiocpu", &mut self.sound, convert(at, CLOCK, SOUND_CLOCK));
    }
}

/// One of the three Z80s' view: 0, 1 or 2.
struct View<'a> {
    which: usize,
    rom: &'a [u8],
    shared: &'a mut Shared,
    lines: &'a mut Lines,
}

impl Map for View<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        let s = &mut *self.shared;
        match (address, self.which) {
            (0..=0x7FFF, _) => self.rom[a],
            (0x8000..=0x9FFF, 2) => s.layers[1][a & 0x1FFF],
            (0xA000..=0xAFFF, 2) => s.ac[a & 0xFFF],
            (0xB000..=0xBFFF, 2) => s.own[1][a & 0xFFF],
            (_, 2) => 0,
            (0x8000..=0xBFFF, w) => {
                self.rom.get(s.banks[w] * 0x4000 + (a & 0x3FFF)).copied().unwrap_or(0)
            }
            (0xC000..=0xDFFF, w) => s.layers[1 - w][a & 0x1FFF],
            (0xE000..=0xEFFF, 0) => s.ac[a & 0xFFF],
            (0xE000..=0xEFFF, _) => s.own[0][a & 0xFFF],
            (0xF800.., _) => s.ab[a & 0x7FF],
            (0xF001, 1) => {
                s.sound_to(at);
                s.sound.link.main_read()
            }
            (0xF400..=0xF402, 1) => s.ports[a & 3],
            (0xF404..=0xF405, 1) => s.ports[3 + (a & 1)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        let s = &mut *self.shared;
        match (address, self.which) {
            (0x8000..=0x9FFF, 2) => s.layers[1][a & 0x1FFF] = value,
            (0xA000..=0xAFFF, 2) => s.ac[a & 0xFFF] = value,
            (0xB000..=0xBFFF, 2) => s.own[1][a & 0xFFF] = value,
            (_, 2) => {}
            (0xC000..=0xDFFF, w) => s.layers[1 - w][a & 0x1FFF] = value,
            (0xE000..=0xEFFF, 0) => s.ac[a & 0xFFF] = value,
            (0xE000..=0xEFFF, _) => s.own[0][a & 0xFFF] = value,
            (0xF800.., _) => s.ab[a & 0x7FF] = value,
            (0xF400, w) => {
                s.banks[w] = usize::from(value & 15);
                s.flipped = value & 0x40 != 0;
            }
            (0xF404, 0) => s.restart_c = true,
            (0xF000, 1) => {
                s.sound_to(at);
                s.sound.link.main_port(value);
            }
            (0xF001, 1) => {
                s.sound_to(at);
                s.sound.link.main_write(value);
                s.sound.see_nmi();
                if s.sound.link.reset != s.sound_cpu.held() {
                    s.sound_cpu.hold(s.sound.link.reset);
                }
            }
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        self.lines
    }
}

/// The board.
pub struct Exzisus {
    cpu: Cpu,
    others: [Side; 2],
    roms: [Vec<u8>; 3],
    lines: [Lines; 3],
    shared: Shared,
    now: u64,
    tiles: [Sheet; 2],
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Board for Exzisus {
    const PORTS: &'static [&'static str] = &["P1", "P2", "SYSTEM", "DSWA", "DSWB"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let half = 0x4_0000 * 8;
        let layout = Layout {
            planes: &[half, half + 4, 0, 4],
            x: &[3, 2, 1, 0, 11, 10, 9, 8],
            y: &steps::<8>(0, 16),
            step: 128,
        };
        let tiles = |name: &str| {
            let rom: Vec<u8> = region(set, name)?.iter().map(|b| !b).collect();
            Ok::<_, String>(Sheet::decode(&rom, 0x4000, &layout))
        };
        Ok(Self {
            cpu: crate::z80::power_on(),
            others: [Side::default(); 2],
            roms: [
                region(set, "cpua")?.to_vec(),
                region(set, "cpub")?.to_vec(),
                region(set, "cpuc")?.to_vec(),
            ],
            lines: [Lines::default(); 3],
            shared: Shared {
                layers: std::array::from_fn(|_| Box::new([0; 0x2000])),
                ab: Box::new([0; 0x800]),
                ac: Box::new([0; 0x1000]),
                own: std::array::from_fn(|_| Box::new([0; 0x1000])),
                banks: [0; 2],
                flipped: false,
                restart_c: false,
                ports: [0xFF; 5],
                sound_cpu: Side::default(),
                sound: Sound {
                    rom: fixed(region(set, "audiocpu")?),
                    ram: Box::new([0; 0x1000]),
                    ym: Opm::new(SOUND_CLOCK),
                    link: Pc060ha::default(),
                    nmi_before: false,
                    nmi_fell: false,
                },
            },
            now: 0,
            tiles: [tiles("bg0")?, tiles("bg1")?],
            colours: rgb444_proms(region(set, "proms")?, 1024),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taito Exzisus (3x Z80 at 6 MHz, Z80 at 4 MHz, YM2151)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        for s in &mut self.others {
            s.cpu.reset();
        }
        self.lines = [Lines::default(); 3];
        self.shared.banks = [0; 2];
        self.shared.sound_cpu.cpu.reset();
        self.shared.sound.ym.chip.reset();
        self.shared.sound.link = Pc060ha::default();
        self.shared.sound.nmi_before = false;
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.shared.ports = std::array::from_fn(|i| io.ports[i] as u8);
        for l in &mut self.lines {
            l.once |= io.vblank();
        }
        for turn in 0..TURNS {
            self.now = self.grid().at(CLOCK, io.index, turn + 1, TURNS);
            for (which, (rom, lines)) in self.roms.iter().zip(&mut self.lines).enumerate() {
                let mut view = View { which, rom, shared: &mut self.shared, lines };
                let mut bus = On(&mut view);
                match which {
                    0 => io.run_as("cpua", &mut self.cpu, &mut bus, self.now),
                    1 => self.others[0].run("cpub", &mut bus, self.now),
                    _ => self.others[1].run("cpuc", &mut bus, self.now),
                }
            }
            if std::mem::take(&mut self.shared.restart_c) {
                self.others[1].cpu.reset();
            }
        }
        self.shared.sound_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(1023);
        let clip = Clip::new(0, 256, 16, 240);
        for (n, ram) in self.shared.layers.iter().enumerate() {
            let (objects, map) = ram.split_at(0x600);
            let mut x = 0;
            for o in objects.as_chunks::<4>().0 {
                if *o == [0; 4] {
                    continue;
                }
                let [oy, number, ox, attributes] = *o;
                let column = number & 0x80 != 0;
                if column && number & 0x40 != 0 {
                    x += 16;
                } else {
                    x = usize::from(ox);
                }
                let (at, height) = if column {
                    (usize::from(number & 0x3F) * 128 + 0x400, 32)
                } else {
                    (usize::from(number & 0x7F) * 8, 2)
                };
                let y = 512 - height * 8 - usize::from(oy);
                for half in 0..2 {
                    for row in 0..height {
                        let i = at + (half * height + row) * 2;
                        let [low, high] = [0, 1].map(|k| map.get(i + k).copied().unwrap_or(0));
                        let t = Tile {
                            code: usize::from(high & 0x3F) << 8 | usize::from(low),
                            pen: n as u16 * 256 + u16::from(high >> 6 | attributes & 15) * 16,
                            clear: 1 << 15,
                            ..Tile::default()
                        };
                        let (x, y) = ((x + half * 8) & 0xFF, (y + row * 8) & 0xFF);
                        self.picture.tile(clip, &self.tiles[n], t, x as i32, y as i32);
                    }
                }
            }
        }
        self.picture.show(clip, &self.colours, self.shared.flipped, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.shared.sound.ym.run_to(convert(self.now, CLOCK, SOUND_CLOCK));
        self.shared.sound.ym.mix_mono(mixer, 0.5);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.shared.ab[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EXZI", 1, |io, _| {
            self.cpu.state(io);
            for s in &mut self.others {
                s.state(io);
            }
            for l in &mut self.lines {
                l.state(io);
            }
            self.now.state(io);
            let s = &mut self.shared;
            for r in &mut s.layers {
                r.state(io);
            }
            s.ab.state(io);
            s.ac.state(io);
            for r in &mut s.own {
                r.state(io);
            }
            for b in &mut s.banks {
                let mut v = *b as u8;
                v.state(io);
                *b = usize::from(v & 15);
            }
            s.flipped.state(io);
            s.sound_cpu.state(io);
            s.sound.ram.state(io);
            s.sound.ym.state(io);
            s.sound.link.state(io);
            s.sound.nmi_before.state(io);
            s.sound.nmi_fell.state(io);
        });
    }
}
