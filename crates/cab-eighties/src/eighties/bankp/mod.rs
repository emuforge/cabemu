//! Sanritsu's Bank Panic and Combat Hawk, sold by Sega.
//!
//! Port of MAME 0.289's `src/mame/sanritsu/bankp.cpp` by Nicola Salmoria (BSD-3-Clause). One Z80,
//! three SN76489As and two layers of tiles, either of which can be in front.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb332_wide, steps};
use super::common::roms::fixed;
use super::common::sound::Sn;
use super::common::{Board, Frame, Grid, Lines, Map, On, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "bankp",
    family_name: "Sanritsu Bank Panic",
    create: create::<BankPanic>,
};

/// 15.46848 MHz over 6.
const CLOCK: u64 = 2_578_080;
const VIEW: Clip = Clip { x0: 24, x1: 248, y0: 16, y1: 240 };

struct Main {
    rom: Box<[u8; 0xE000]>,
    ram: Box<[u8; 0x1000]>,
    /// The front layer's tiles and colours, then the back one's.
    maps: Box<[u8; 0x1000]>,
    scroll: u8,
    control: u8,
    ports: [u8; 4],
    chips: [Sn; 3],
    lines: Lines,
}

impl Map for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0xDFFF => self.rom[a],
            0xE000..=0xEFFF => self.ram[a & 0xFFF],
            0xF000.. => self.maps[a & 0xFFF],
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0xE000..=0xEFFF => self.ram[a & 0xFFF] = value,
            0xF000.. => self.maps[a & 0xFFF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port as u8 {
            p @ 0..=2 => self.ports[usize::from(p)],
            4 => self.ports[3],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        match port as u8 {
            p @ 0..=2 => self.chips[usize::from(p)].write(value, at),
            5 => self.scroll = value,
            7 => self.control = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct BankPanic {
    cpu: Cpu,
    main: Main,
    now: u64,
    sheets: [Sheet; 2],
    colours: Vec<[u8; 4]>,
    /// The transparent dots of the front layer's 32 colours and of the back one's 16.
    clear: [[u32; 32]; 2],
    picture: Picture,
}

impl BankPanic {
    fn layer(&mut self, back: bool, opaque: bool) {
        let m = &self.main;
        let (tiles, colours) = m.maps[if back { 0x800 } else { 0 }..].split_at(0x400);
        let high = usize::from(m.control >> 3 & 1);
        let scroll = if back { 0 } else { i32::from(m.scroll) };
        let clear = &self.clear[usize::from(back)];
        let sheet = &self.sheets[usize::from(back)];
        self.picture.map(VIEW, sheet, (32, 32), &[scroll], &[0], |col, row| {
            let (tile, flags) = (tiles[row * 32 + col], colours[row * 32 + col]);
            let (bank, flip, colour) = if back {
                (flags & 7, flags & 8 != 0, usize::from(flags >> 4))
            } else {
                (flags & 3, flags & 4 != 0, usize::from(flags >> 3))
            };
            let pen = if back { 256 + (high << 4 | colour) * 8 } else { (high << 5 | colour) * 4 };
            Tile {
                code: usize::from(tile) | usize::from(bank) << 8,
                pen: pen as u16,
                clear: if opaque { 0 } else { clear[colour] },
                fx: flip,
                ..Tile::default()
            }
        });
    }
}

impl Board for BankPanic {
    const PORTS: &'static [&'static str] = &["IN0", "IN1", "IN2", "DSW1"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let front = Layout {
            planes: &[0, 4],
            x: &[67, 66, 65, 64, 3, 2, 1, 0],
            y: &steps::<8>(0, 8),
            step: 128,
        };
        let plane = 0x4000 * 8;
        let back = Layout {
            planes: &[0, plane, 2 * plane],
            x: &[7, 6, 5, 4, 3, 2, 1, 0],
            y: &steps::<8>(0, 8),
            step: 64,
        };
        let proms = region(set, "proms")?;
        // The upper half of each layer's colours takes the upper 16 of the 32.
        let table = |i: usize| proms[0x20 + (i & 0x17F)] & 15 | (i >> 3 & 0x10) as u8;
        let mask = |from: usize, dots: usize| {
            (0..dots).fold(0, |m, d| m | u32::from(table(from + d) == 0) << d)
        };
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x1000]),
                maps: Box::new([0; 0x1000]),
                scroll: 0,
                control: 0,
                ports: [0xFF; 4],
                chips: std::array::from_fn(|_| Sn::new(CLOCK)),
                lines: Lines::default(),
            },
            now: 0,
            sheets: [
                Sheet::decode(region(set, "fgtiles")?, 1024, &front),
                Sheet::decode(region(set, "bgtiles")?, 2048, &back),
            ],
            colours: (0..512).map(|i| rgb332_wide(proms[usize::from(table(i))])).collect(),
            clear: [
                std::array::from_fn(|c| mask(c * 4, 4)),
                std::array::from_fn(|c| mask(256 + (c & 15) * 8, 8)),
            ],
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(2 * CLOCK, 330 * 256)
    }

    fn summary(&self) -> &'static str {
        "Sanritsu Bank Panic (Z80 at 2.578 MHz, 3x SN76489A)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.lines = Lines::default();
        self.main.control = 0;
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let m = &mut self.main;
        m.ports = std::array::from_fn(|i| io.ports[i] as u8);
        m.lines.nmi |= io.vblank() && m.control & 0x10 != 0;
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let control = self.main.control;
        if control & 4 == 0 {
            return rgba.as_chunks_mut::<4>().0.fill([0, 0, 0, 0xFF]);
        }
        let back_first = control & 2 == 0;
        self.layer(back_first, true);
        self.layer(!back_first, false);
        self.picture.show(VIEW, &self.colours, control & 0x20 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        for c in &mut self.main.chips {
            c.run_to(self.now);
            c.mix(mixer, 1.0);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BNKP", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.maps.state(io);
            m.scroll.state(io);
            m.control.state(io);
            for c in &mut m.chips {
                c.state(io);
            }
            m.lines.state(io);
        });
    }
}
