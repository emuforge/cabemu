//! Taiyo System's Dynamic Ski, sold by Nichibutsu.
//!
//! Port of MAME 0.289's `src/mame/misc/shangkid.cpp`, `shangkid.h` and `shangkid_v.cpp` by Phil
//! Stroffolino (BSD-3-Clause). One Z80 and an AY-3-8910. The picture is a map of tiles whose first
//! and last two lines stand at its sides, and objects.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Picture, Sheet, Tile, packed_sheet, rgb555};
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::{Board, Frame, Grid, Lines, Map, On, convert, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "dynamski",
    family_name: "Taiyo Dynamic Ski",
    create: create::<Ski>,
};

const CLOCK: u64 = 3_000_000;
const PSG_CLOCK: u64 = 2_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 288, y0: 16, y1: 240 };

struct Main {
    rom: Box<[u8; 0x8000]>,
    ram: Box<[u8; 0x800]>,
    /// The tiles, their colours, and the objects' tiles and colours.
    map: Box<[u8; 0xC00]>,
    /// The objects' places and banks.
    objects: Box<[u8; 0xC00]>,
    irq_open: bool,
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
            0xC000..=0xCBFF => self.map[a & 0xFFF],
            0xD000..=0xDBFF => self.objects[a & 0xFFF],
            0xE800..=0xE803 => self.ports[a & 3],
            0xF000..=0xF7FF => self.ram[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xCBFF => self.map[a & 0xFFF] = value,
            0xD000..=0xDBFF => self.objects[a & 0xFFF] = value,
            0xE000 => {
                self.irq_open = value & 1 != 0;
                self.lines.held &= self.irq_open;
            }
            0xF000..=0xF7FF => self.ram[a & 0x7FF] = value,
            _ => {}
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        match port as u8 {
            0 => self.psg.write(value, convert(at, CLOCK, PSG_CLOCK)),
            1 => self.psg.address(value),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Ski {
    cpu: Cpu,
    main: Main,
    now: u64,
    tiles: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Ski {
    /// All tiles, or those in front.
    fn layer(&mut self, front: bool) {
        for i in 0..0x400 {
            let flags = self.main.map[i + 0x400];
            if front && flags & 0x80 == 0 {
                continue;
            }
            let (col, row) = (i as i32 % 32 * 8, i as i32 / 32 * 8);
            let (x, y) = match row {
                0..16 => (row + 272, col),
                240.. => (row - 240, col),
                _ => (col + 16, row),
            };
            let t = Tile {
                code: usize::from(self.main.map[i]) | usize::from(flags >> 5 & 3) << 8,
                pen: u16::from(flags & 15) * 4,
                clear: if front { 1 << 3 } else { 0 },
                ..Tile::default()
            };
            self.picture.tile(VIEW, &self.tiles, t, x, y);
        }
    }

    fn objects(&mut self) {
        let m = &self.main;
        for i in (0..0x80).step_by(2).rev() {
            let [y, x] = [m.objects[0x380 + i], m.objects[0x381 + i]].map(i32::from);
            let [bank, far] = [m.objects[0xB80 + i], m.objects[0xB81 + i]];
            let [tile, colour] = [m.map[0xB80 + i], m.map[0xB81 + i]];
            let t = Tile {
                code: usize::from(bank) * 0x40 + usize::from(tile & 0x3F),
                pen: 0x40 + u16::from(colour & 15) * 4,
                clear: 1 << 3,
                fx: tile & 0x80 != 0,
                fy: tile & 0x40 != 0,
                mark: 0,
            };
            let x = x - 40 + i32::from(far & 1) * 256;
            self.picture.tile(VIEW, &self.sprites, t, x, 240 - y);
        }
    }
}

impl Board for Ski {
    const PORTS: &'static [&'static str] = &["SYSTEM", "P1", "P2", "DSW"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let proms = region(set, "proms")?;
        let colours = (0..0x80)
            .map(|i| {
                let i = if i < 0x40 { proms[0x40 + i] & 15 } else { proms[0x100 + i] & 15 | 0x10 };
                let v = u16::from_le_bytes([proms[usize::from(i)], proms[usize::from(i) | 0x20]]);
                let five = |n: u16| (v >> n & 0x1F) as u8;
                rgb555(five(1), five(6), five(11))
            })
            .collect();
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x800]),
                map: Box::new([0; 0xC00]),
                objects: Box::new([0; 0xC00]),
                irq_open: false,
                ports: [0xFF; 4],
                psg: Psg::ay(PSG_CLOCK),
                lines: Lines::default(),
            },
            now: 0,
            tiles: packed_sheet(region(set, "tiles")?, &[0, 4], false, 1024, 0xFF),
            sprites: packed_sheet(region(set, "sprites")?, &[0, 4], true, 0x180, 0xFF),
            colours,
            picture: Picture::new(288, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taiyo Dynamic Ski (Z80 at 3 MHz, AY-3-8910)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.lines = Lines::default();
        self.main.irq_open = false;
        self.main.psg.reset(convert(self.now, CLOCK, PSG_CLOCK));
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let m = &mut self.main;
        m.ports = std::array::from_fn(|i| io.ports[i] as u8);
        m.lines.held |= io.vblank() && m.irq_open;
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.layer(false);
        self.objects();
        self.layer(true);
        self.picture.show(VIEW, &self.colours, false, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.main.psg.run_to(convert(self.now, CLOCK, PSG_CLOCK));
        self.main.psg.mix(mixer, 0.1);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DSKI", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.map.state(io);
            m.objects.state(io);
            m.irq_open.state(io);
            m.psg.state(io);
            m.lines.state(io);
        });
    }
}
