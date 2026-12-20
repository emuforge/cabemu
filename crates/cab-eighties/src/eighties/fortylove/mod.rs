//! Taito's Forty-Love and Field Day.
//!
//! Port of MAME 0.289's `src/mame/taito/40love.cpp`, `40love.h` and `40love_v.cpp` by Jarek
//! Burczynski (GPL-2.0+). A Z80 at 4 MHz runs the game with a 68705 beside it, and the sound is The
//! FairyLand Story's. The picture is one of two layers of dots, a layer of tiles whose lines move
//! apart, and objects.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Picture, Sheet, Tile, rgb444_proms, taito_sheets};
use super::common::mcu::Taito68705;
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::taito_sound::{self, Levels, TaitoSound};
use super::common::{Board, Frame, Grid, Lines, Map, On, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "40love",
    family_name: "Taito Forty-Love",
    create: create::<FortyLove>,
};

const CLOCK: u64 = 4_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// The pens of the dots' four colours.
const DOTS: [u16; 4] = [0, 0x1E3, 0x16C, 0x1EC];

struct Main {
    /// Turned round on Field Day, whose program has its RAM and its bank of ROM the other way round.
    turn: u16,
    rom: Box<[u8; 0x1_4000]>,
    ram: Box<[u8; 0x800]>,
    map: Box<[u8; 0x800]>,
    /// The picture's registers, the objects and each line of tiles' colour and place.
    video: [u8; 0x100],
    /// The two layers of dots.
    dots: [Box<[u8; 0x4000]>; 2],
    /// Which layer of dots is shown and which other things are.
    select: u8,
    bank: usize,
    /// An MB14241, which shifts what is drawn into the dots.
    shifter: u16,
    shift: u8,
    ports: [u8; 6],
    mcu: Taito68705,
    sound: TaitoSound,
    lines: Lines,
}

impl Main {
    /// Which layer of dots the program reaches.
    fn layer(&self) -> usize {
        usize::from(self.select >> 2 & 1)
    }

    fn register(&mut self, n: u16, at: u64) -> u8 {
        match n {
            0 => self.mcu.read(at),
            1 => {
                let (to_mcu, to_main) = self.mcu.flags(at);
                u8::from(!to_mcu) | u8::from(to_main) << 1
            }
            3 => (self.shifter >> self.shift) as u8,
            4 => self.sound.read(at),
            5 => self.sound.flags(at) & 2 | 0xFD,
            8..=13 => self.ports[usize::from(n) - 8],
            _ => 0,
        }
    }
}

impl Map for Main {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let address = if address >> 14 == 2 { address ^ self.turn } else { address };
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.rom[a],
            0x8000..=0x87FF => self.ram[a & 0x7FF],
            0x8800..=0x880F => self.register(address & 15, at),
            0x9000..=0x97FF => self.map[a & 0x7FF],
            0x9800..=0x98FF => self.video[a & 0xFF],
            0xA000..=0xBFFF => self.rom[0x1_0000 + self.bank + (a & 0x1FFF)],
            0xC000.. => self.dots[self.layer()][a & 0x3FFF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let address = if address >> 14 == 2 { address ^ self.turn } else { address };
        let a = usize::from(address);
        match address {
            0x8000..=0x87FF => self.ram[a & 0x7FF] = value,
            0x8800 => self.mcu.write(value, at),
            0x8801 => self.shift = !value & 7,
            0x8802 => self.bank = usize::from(value & 1) * 0x2000,
            0x8803 => self.shifter = self.shifter >> 8 | u16::from(value) << 7,
            0x8804 => self.sound.write(value, at),
            0x880C => self.select = value,
            0x9000..=0x97FF => self.map[a & 0x7FF] = value,
            0x9800..=0x98FF => self.video[a & 0xFF] = value,
            0xC000.. => {
                let layer = self.layer();
                self.dots[layer][a & 0x3FFF] = value;
            }
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct FortyLove {
    cpu: Cpu,
    main: Main,
    now: u64,
    frames: u64,
    chars: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Board for FortyLove {
    const PORTS: &'static [&'static str] = &["DSW3", "P1", "SYSTEM", "P2", "DSW1", "DSW2"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let sound = TaitoSound::new(
            taito_sound::Map::Fairyland,
            region(set, "audiocpu")?,
            vec![Psg::ym2149(2_000_000)],
            1e-6,
            // 120 times a second.
            (100_000, 3),
            CLOCK,
            Levels { psg: 0.1, tones: 1.0, dac: 0.2 },
        );
        let [chars, _] = taito_sheets(region(set, "gfx2")?, false);
        let [_, sprites] = taito_sheets(region(set, "gfx1")?, false);
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                turn: if set.desc.shortname == "40love" { 0 } else { 0x2000 },
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x800]),
                map: Box::new([0; 0x800]),
                video: [0; 0x100],
                dots: std::array::from_fn(|_| Box::new([0; 0x4000])),
                select: 0,
                bank: 0,
                shifter: 0,
                shift: 0,
                ports: [0xFF; 6],
                mcu: Taito68705::new(region(set, "bmcu:mcu")?, 3_072_000, CLOCK),
                sound,
                lines: Lines::default(),
            },
            now: 0,
            frames: 0,
            chars,
            sprites,
            colours: rgb444_proms(region(set, "proms")?, 1024),
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taito Forty-Love (2x Z80 at 4 MHz, MC68705P5, YM2149, MSM5232, DAC)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.main.lines = Lines::default();
        self.main.select &= !8;
        self.main.mcu.reset();
        self.main.sound.reset();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.frames = io.index;
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        self.main.lines.once |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.mcu.run_to(self.now);
        self.main.sound.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let m = &self.main;
        if m.select & 0x20 != 0 {
            return rgba.as_chunks_mut::<4>().0.fill([0, 0, 0, 0xFF]);
        }
        let bank = u16::from(m.select >> 3 & 1) << 9;
        // The layer that the program does not draw into, upside down and from right to left.
        let (first, second) = m.dots[m.layer() ^ 1].split_at(0x2000);
        for (line, (a, b)) in
            self.picture.pens.as_chunks_mut::<8>().0.iter_mut().rev().zip(first.iter().zip(second))
        {
            for (bit, pen) in line.iter_mut().rev().enumerate() {
                *pen = DOTS[usize::from(b >> bit & 1 | (a >> bit & 1) << 1)] | bank;
            }
        }
        let rows = &m.video[0x80..0xC0];
        let scroll: [i32; 32] = std::array::from_fn(|i| {
            (i32::from(rows[i * 2] & 0x80) << 1 | i32::from(rows[i * 2 + 1])) - 0x50 + 128
        });
        let down = i32::from(m.video[1]) - 1;
        self.picture.map(VIEW, &self.chars, (64, 32), &scroll, &[down], |col, row| {
            let flags = rows[row * 2];
            let mut code = usize::from(m.map[row * 64 + col]);
            if flags & 0x20 != 0 && code >= 0xC0 {
                code = code & 0x3F | usize::from(flags & 0x18) << 3 | 0x100;
            }
            Tile {
                code: code | usize::from(flags & 0x40) << 3,
                pen: (u16::from(flags & 7) * 16) | bank,
                clear: 1,
                ..Tile::default()
            }
        });
        // Field Day has half as many objects in the second part.
        let second = if m.turn == 0 { 0xC0 } else { 0xE0 };
        let objects = m.video[0x40..0x80].iter().chain(&m.video[second..]);
        let objects: Vec<u8> = objects.copied().collect();
        for (i, o) in objects.as_chunks::<4>().0.iter().enumerate() {
            let [y, code, flags, x] = *o;
            // Some flash in any colour.
            let colour = if flags & 0xE0 != 0 {
                (self.frames * 7 + i as u64 * 3) as u16 & 15
            } else {
                u16::from(flags & 7) + 8
            };
            let t = Tile {
                code: usize::from(code & 0x3F) | usize::from(flags & 0x18) << 3,
                pen: colour * 16,
                clear: 1,
                fx: code & 0x40 != 0,
                fy: code & 0x80 != 0,
                mark: 0,
            };
            self.picture.tile(VIEW, &self.sprites, t, i32::from(x), 241 - i32::from(y));
        }
        self.picture.show(VIEW, &self.colours, m.select & 1 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer, self.now);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"40LV", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            self.frames.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.map.state(io);
            m.video.state(io);
            for d in &mut m.dots {
                d.state(io);
            }
            m.select.state(io);
            let mut upper = m.bank != 0;
            upper.state(io);
            m.bank = usize::from(upper) * 0x2000;
            m.shifter.state(io);
            m.shift.state(io);
            m.shift &= 7;
            m.mcu.state(io);
            m.sound.state(io);
            m.lines.state(io);
        });
    }
}
