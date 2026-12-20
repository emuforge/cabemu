//! Tecfri's Sauro and Tricky Doc.
//!
//! Port of MAME 0.289's `src/mame/tecfri/sauro.cpp` by Zsolt Vasvari (BSD-3-Clause). A Z80 at 5 MHz,
//! one or two layers of tiles, objects and a YM3812, which a second Z80 plays on Sauro. Sauro's
//! SP0256 speaks in silence here: only its requests for the next sound are there.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb444_proms, steps};
use super::common::roms::fixed;
use super::common::sound::Opl;
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, convert, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "sauro", family_name: "Tecfri Sauro", create: create::<Sauro> };

const CLOCK: u64 = 5_000_000;
/// Sauro's sound Z80 and YM3812, and Tricky Doc's YM3812.
const SOUND_CLOCK: u64 = 4_000_000;
const DOC_CLOCK: u64 = 2_500_000;
const VIEW: Clip = Clip { x0: 8, x1: 248, y0: 16, y1: 240 };
/// How long a sound of the SP0256 takes, about the middle of its 64.
const SPOKEN: u64 = SOUND_CLOCK / 10;

struct Sound {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    latch: u8,
    ym: Opl,
    /// When the SP0256 asks for the next sound, if it has one.
    asks: Option<u64>,
    /// Interrupts so far, 480 a second.
    beats: u64,
    lines: Lines,
}

impl Map for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x7FFF => self.rom[usize::from(address)],
            0x8000..=0x87FF => self.ram[usize::from(address & 0x7FF)],
            0xE000 => std::mem::take(&mut self.latch),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x87FF => self.ram[usize::from(address & 0x7FF)] = value,
            0xA000 => self.asks = Some(at + SPOKEN),
            0xC000 | 0xC001 => self.ym.write(address as u8 & 1, value, at),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

struct Main {
    /// Tricky Doc, whose ports are in its memory and which has no second Z80.
    doc: bool,
    rom: Box<[u8; 0xE000]>,
    /// Battery-backed.
    ram: Box<[u8; 0x800]>,
    objects: Box<[u8; 0x400]>,
    /// The back layer's tiles and colours, then Sauro's front one's.
    maps: Box<[u8; 0x1000]>,
    scroll: [u8; 2],
    /// Eight outputs: the picture's turn, the interrupt's gate and the bank of colours.
    latch: u8,
    irq_open: bool,
    ports: [u8; 4],
    sound_cpu: Side,
    sound: Sound,
    lines: Lines,
}

impl Main {
    fn sound_to(&mut self, at: u64) {
        let at = convert(at, CLOCK, SOUND_CLOCK);
        loop {
            let beat = Grid::hz(480).at(SOUND_CLOCK, self.sound.beats + 1, 0, 1);
            let next = beat.min(self.sound.asks.unwrap_or(u64::MAX)).min(at);
            self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), next);
            if self.sound.asks.is_some_and(|t| t <= next) {
                self.sound.asks = None;
                self.sound.lines.nmi = true;
            } else if beat <= next {
                self.sound.beats += 1;
                self.sound.lines.once = true;
            } else {
                return;
            }
        }
    }

    fn set_latch(&mut self, bit: u16, on: bool) {
        let mask = 1 << bit;
        if bit == 4 && (self.latch & mask != 0) != on {
            self.irq_open = !on;
            self.lines.held &= on;
        }
        self.latch = if on { self.latch | mask } else { self.latch & !mask };
    }

    fn doc_write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xF820 | 0xF821 => {
                let t = convert(at, CLOCK, DOC_CLOCK);
                self.sound.ym.write(address as u8 & 1, value, t);
            }
            0xF830 => self.scroll[0] = value,
            0xF838..=0xF83F => self.set_latch(address & 7, value & 1 != 0),
            _ => {}
        }
    }
}

impl Map for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0xDFFF => self.rom[a],
            0xE000..=0xE7FF => self.ram[a & 0x7FF],
            0xE800..=0xEFFF => self.objects[a & 0x3FF],
            0xF800.. if self.doc => match address {
                0xF800 | 0xF808 | 0xF810 | 0xF818 => self.ports[a >> 3 & 3],
                _ => 0,
            },
            0xF000.. => self.maps[a & 0xFFF],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xE000..=0xE7FF => self.ram[a & 0x7FF] = value,
            0xE800..=0xEFFF => self.objects[a & 0x3FF] = value,
            0xF800.. if self.doc => self.doc_write(address, value, at),
            0xF000.. => self.maps[a & 0xFFF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port as u8 {
            p @ (0 | 0x20 | 0x40 | 0x60) if !self.doc => self.ports[usize::from(p >> 5)],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        match port as u8 {
            _ if self.doc => {}
            0x80 => {
                self.sound_to(at);
                self.sound.latch = value | 0x80;
            }
            p @ (0xA0 | 0xA1) => self.scroll[usize::from(p & 1)] = value,
            0xC0..=0xCF => self.set_latch(port >> 1 & 7, port & 1 != 0),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Sauro {
    cpu: Cpu,
    main: Main,
    now: u64,
    tiles: Vec<Sheet>,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Sauro {
    fn bank(&self) -> u16 {
        if self.main.doc { 0 } else { u16::from(self.main.latch >> 5 & 3) << 8 }
    }

    /// A layer, kept column by column.
    fn layer(&mut self, n: usize, scroll: u8) {
        let bank = self.bank();
        let (tiles, colours) = self.main.maps[n * 0x800..].split_at(0x400);
        let scroll = [i32::from(scroll)];
        self.picture.map(VIEW, &self.tiles[n], (32, 32), &scroll, &[0], |col, row| {
            let flags = colours[col * 32 + row];
            Tile {
                code: usize::from(tiles[col * 32 + row]) | usize::from(flags & 7) << 8,
                pen: bank + u16::from(flags >> 4) * 16,
                clear: n as u32,
                fx: flags & 8 != 0,
                ..Tile::default()
            }
        });
    }

    fn objects(&mut self) {
        let bank = self.bank();
        let doc = self.main.doc;
        for o in self.main.objects[3..0x3FF].as_chunks::<4>().0 {
            let [y, code, x, flags] = *o;
            if y == 0xF8 && !doc {
                continue;
            }
            let (high, edge, mut x) = if doc {
                (flags & 1, flags & 2 != 0, i32::from(x) - 2)
            } else {
                (flags & 3, flags & 8 != 0, i32::from(x))
            };
            // A flag tells the left edge from the right one.
            if edge && x > 0xC0 {
                x -= 0x100;
            } else if !edge && x < 0x40 {
                continue;
            }
            let t = Tile {
                code: usize::from(code) | usize::from(high) << 8,
                pen: bank + u16::from(flags >> 4) * 16,
                clear: 1,
                fx: flags & 4 != 0,
                fy: doc && flags & 8 != 0,
                mark: 0,
            };
            self.picture.tile(VIEW, &self.sprites, t, x, 236 - i32::from(y));
        }
    }
}

impl Board for Sauro {
    const PORTS: &'static [&'static str] = &["DSW1", "DSW2", "P1", "P2"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let doc = set.desc.shortname == "trckydoc";
        let planes = [0, 1, 2, 3];
        let tile =
            Layout { planes: &planes, x: &steps::<8>(0, 4), y: &steps::<8>(0, 32), step: 256 };
        let names: &[&str] = if doc { &["bgtiles"] } else { &["bgtiles", "fgtiles"] };
        let tiles = names
            .iter()
            .map(|n| Ok(Sheet::decode(region(set, n)?, 2048, &tile)))
            .collect::<Result<_, String>>()?;
        let sprites = region(set, "sprites")?;
        let quarter = sprites.len() as u32 * 2;
        let sprite = Layout {
            planes: &planes,
            x: &std::array::from_fn::<u32, 16, _>(|i| (i as u32 ^ 1) * 4),
            y: &std::array::from_fn::<u32, 16, _>(|i| {
                (3 - (i as u32 & 3)) * quarter + (i as u32 >> 2) * 64
            }),
            step: 256,
        };
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                doc,
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0xFF; 0x800]),
                objects: Box::new([0; 0x400]),
                maps: Box::new([0; 0x1000]),
                scroll: [0; 2],
                latch: 0,
                irq_open: true,
                ports: [0xFF; 4],
                sound_cpu: Side::default(),
                sound: Sound {
                    rom: fixed(if doc { &[] } else { region(set, "audiocpu")? }),
                    ram: Box::new([0; 0x800]),
                    latch: 0,
                    ym: Opl::ym3812(if doc { DOC_CLOCK } else { SOUND_CLOCK }),
                    asks: Some(1),
                    beats: 0,
                    lines: Lines::default(),
                },
                lines: Lines::default(),
            },
            now: 0,
            tiles,
            sprites: Sheet::decode(sprites, sprites.len() / 128, &sprite),
            colours: rgb444_proms(region(set, "proms")?, 1024),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid { num: 5572, den: 100 }
    }

    fn summary(&self) -> &'static str {
        if self.main.doc {
            "Tecfri Tricky Doc (Z80 at 5 MHz, YM3812)"
        } else {
            "Tecfri Sauro (Z80 at 5 MHz, Z80 at 4 MHz, YM3812, SP0256)"
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        m.lines = Lines::default();
        (m.latch, m.irq_open) = (0, true);
        m.sound_cpu.cpu.reset();
        m.sound.ym.chip.reset();
        m.sound.lines = Lines::default();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let m = &mut self.main;
        m.ports = std::array::from_fn(|i| io.ports[i] as u8);
        m.lines.held |= io.vblank() && m.irq_open;
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        if !self.main.doc {
            self.main.sound_to(self.now);
        }
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.layer(0, self.main.scroll[0]);
        if !self.main.doc {
            // The front layer's scroll goes the wrong way in each pair of dots.
            const FINE: [u8; 8] = [2, 1, 4, 3, 6, 5, 0, 7];
            let scroll = self.main.scroll[1];
            self.layer(1, scroll & 0xF8 | FINE[usize::from(scroll & 7)]);
        }
        self.objects();
        let turned = self.main.latch & if self.main.doc { 2 } else { 1 } != 0;
        self.picture.show(VIEW, &self.colours, turned, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        let clock = if self.main.doc { DOC_CLOCK } else { SOUND_CLOCK };
        let ym = &mut self.main.sound.ym;
        ym.run_to(convert(self.now, CLOCK, clock));
        ym.mix(mixer, 1.0);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn saved(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.ram[..])
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SAUR", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.objects.state(io);
            m.maps.state(io);
            m.scroll.state(io);
            m.latch.state(io);
            m.irq_open.state(io);
            m.sound_cpu.state(io);
            let s = &mut m.sound;
            s.ram.state(io);
            s.latch.state(io);
            s.ym.state(io);
            s.asks.state(io);
            s.beats.state(io);
            s.lines.state(io);
            m.lines.state(io);
        });
    }
}
