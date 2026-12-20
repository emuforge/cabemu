//! Taito's Jolly Jogger.
//!
//! Port of MAME 0.289's `src/mame/taito/jollyjgr.cpp` by Pierpaolo Prazzoli (BSD-3-Clause). One Z80
//! and an AY-3-8910. The picture has Galaxian's layer of columns and its objects, and dots of eight
//! colours over them.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb, rgb332, steps};
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::{Board, Frame, Grid, Lines, Map, On, convert, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "jollyjgr",
    family_name: "Taito Jolly Jogger",
    create: create::<Jogger>,
};

const CLOCK: u64 = 3_000_000;
const PSG_CLOCK: u64 = 1_789_772;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// The first pen of the dots' eight colours.
const DOTS: u16 = 32;

struct Main {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    map: Box<[u8; 0x400]>,
    /// Each column's place and colour, then the objects, then spare RAM.
    columns: Box<[u8; 0x400]>,
    dots: Box<[u8; 0x6000]>,
    control: u8,
    nmi_line: bool,
    ports: [u8; 4],
    psg: Psg,
    lines: Lines,
}

impl Map for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0x87FF => self.ram[a & 0x7FF],
            0x8FF8..=0x8FFA => self.ports[a & 3],
            0x8FFF => self.ports[3],
            0x9000..=0x93FF => self.map[a & 0x3FF],
            0x9800..=0x9BFF => self.columns[a & 0x3FF],
            0xA000.. => self.dots[a - 0xA000],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x8000..=0x87FF => self.ram[a & 0x7FF] = value,
            0x8FF8 => self.psg.address(value),
            0x8FFA => self.psg.write(value, convert(at, CLOCK, PSG_CLOCK)),
            0x8FFC => {
                self.control = value;
                self.nmi_line &= value & 0x80 != 0;
            }
            0x9000..=0x93FF => self.map[a & 0x3FF] = value,
            0x9800..=0x9BFF => self.columns[a & 0x3FF] = value,
            0xA000.. => self.dots[a - 0xA000] = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Jogger {
    cpu: Cpu,
    main: Main,
    now: u64,
    chars: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Jogger {
    /// The dots, from the last byte of each of three planes to the first.
    fn dots(&mut self) {
        let m = &self.main;
        if m.control & 0x40 != 0 {
            return;
        }
        let (one, rest) = m.dots.split_at(0x2000);
        let (two, three) = rest.split_at(0x2000);
        let lines = self.picture.pens.as_chunks_mut::<8>().0.iter_mut().rev();
        for (line, ((a, b), c)) in lines.zip(one.iter().zip(two).zip(three)) {
            if a | b | c == 0 {
                continue;
            }
            for (bit, pen) in line.iter_mut().rev().enumerate() {
                let dot = a >> bit & 1 | (b >> bit & 1) << 1 | (c >> bit & 1) << 2;
                if dot != 0 {
                    *pen = DOTS + u16::from(dot);
                }
            }
        }
    }
}

impl Board for Jogger {
    const PORTS: &'static [&'static str] = &["DSW1", "INPUTS", "SYSTEM", "DSW2"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let sheet = |name: &str, n: usize| {
            let rom = region(set, name)?;
            let half = rom.len() as u32 * 4;
            let x: [u32; 16] = std::array::from_fn(|i| i as u32 + (i as u32 >> 3) * 56);
            let y: [u32; 16] = steps::<16>(0, 8).map(|v| v + (v >> 6) * 64);
            let step = (n * n) as u32;
            let layout = Layout { planes: &[0, half], x: &x[..n], y: &y[..n], step };
            Ok::<_, String>(Sheet::decode(rom, half as usize / (n * n), &layout))
        };
        let proms = region(set, "proms")?;
        let mut colours: Vec<_> = proms[..32]
            .iter()
            .map(|&v| {
                let [r, g, _, _] = rgb332(v);
                rgb(r, g, (v >> 6 & 1) * 0x52 + (v >> 7) * 0xAD)
            })
            .collect();
        colours.extend((0..32).map(|i| {
            let part = |bit: u8| if i >> bit & 1 != 0 { 0xFF } else { 0 };
            rgb(part(0), part(1), part(2))
        }));
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x800]),
                map: Box::new([0; 0x400]),
                columns: Box::new([0; 0x400]),
                dots: Box::new([0; 0x6000]),
                control: 0,
                nmi_line: false,
                ports: [0xFF; 4],
                psg: Psg::ay(PSG_CLOCK),
                lines: Lines::default(),
            },
            now: 0,
            chars: sheet("gfx1", 8)?,
            sprites: sheet("gfx2", 16)?,
            colours,
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(2 * CLOCK, 384 * 264)
    }

    fn summary(&self) -> &'static str {
        "Taito Jolly Jogger (Z80 at 3 MHz, AY-3-8910)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        m.lines = Lines::default();
        (m.control, m.nmi_line) = (0, false);
        m.psg.reset(convert(self.now, CLOCK, PSG_CLOCK));
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let m = &mut self.main;
        m.ports = std::array::from_fn(|i| io.ports[i] as u8);
        if io.vblank() {
            let line = m.control & 0x80 != 0;
            m.lines.nmi |= line && !m.nmi_line;
            m.nmi_line = line;
        }
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(DOTS);
        // Which of the two layers is in front.
        let under = self.main.control & 4 != 0;
        if under {
            self.dots();
        }
        let m = &self.main;
        let down: [i32; 32] = std::array::from_fn(|i| i32::from(m.columns[i * 2]));
        // The set has no ROM for the second bank of tiles.
        let blank = m.control & 0x20 != 0;
        self.picture.map(VIEW, &self.chars, (32, 32), &[0], &down, |col, row| Tile {
            code: usize::from(m.map[row * 32 + col]),
            pen: u16::from(m.columns[col * 2 + 1] & 7) * 4,
            clear: if blank { super::common::gfx::ALL } else { 1 },
            ..Tile::default()
        });
        if !under {
            self.dots();
        }
        let m = &self.main;
        for (i, o) in m.columns[0x40..0x80].as_chunks::<4>().0.iter().enumerate() {
            let [y, code, colour, x] = *o;
            let t = Tile {
                code: usize::from(code & 0x3F),
                pen: u16::from(colour & 7) * 4,
                clear: 1,
                fx: code & 0x40 != 0,
                fy: code & 0x80 != 0,
                mark: 0,
            };
            // The first three are a line lower, as on Galaxian.
            let y = 240 - i32::from(y) + i32::from(i < 3);
            self.picture.tile(VIEW, &self.sprites, t, i32::from(x) + 1, y);
        }
        self.picture.show(VIEW, &self.colours, m.control & 3 == 3, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.main.psg.run_to(convert(self.now, CLOCK, PSG_CLOCK));
        self.main.psg.mix(mixer, 0.5);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"JOLJ", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.map.state(io);
            m.columns.state(io);
            m.dots.state(io);
            m.control.state(io);
            m.nmi_line.state(io);
            m.psg.state(io);
            m.lines.state(io);
        });
    }
}
