//! Taito's Metal Soldier Isaac II.
//!
//! Port of MAME 0.289's `src/mame/taito/msisaac.cpp` by Jarek Burczynski (GPL-2.0+). A Z80 at 4 MHz
//! runs the game and another plays. Nobody has read the program of the 68705 between the controls and
//! the game, so its answers are MAME's guesses.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb444};
use super::common::roms::fixed;
use super::common::sound::Psg;
use super::common::taito_sound::{self, Levels, TaitoSound};
use super::common::{Board, Frame, Grid, Lines, Map, On, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "msisaac", family_name: "Taito Isaac II", create: create::<Isaac> };

const CLOCK: u64 = 4_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 8, y1: 248 };

struct Main {
    rom: Box<[u8; 0xE000]>,
    ram: Box<[u8; 0x800]>,
    palette: Box<[u8; 0x800]>,
    objects: [u8; 0x80],
    /// The front layer, the middle one and the back one.
    maps: [Box<[u8; 0x400]>; 3],
    /// Across and down for each.
    scroll: [u8; 6],
    bank: u8,
    ports: [u8; 5],
    /// What the 68705 was asked last, and the way the player went last.
    asked: u8,
    way: u8,
    sound: TaitoSound,
    lines: Lines,
}

impl Main {
    /// The 68705's answer.
    fn answer(&mut self) -> u8 {
        match self.asked {
            0x5F => 0x5F + 0x6B,
            0x40..=0x42 => 0,
            2 => {
                // Right, left, down and up, low when held, to one of eight ways from down round to the
                // left; none keeps the last.
                const WAYS: [u8; 16] = [8, 2, 6, 8, 0, 1, 7, 0, 4, 3, 5, 4, 8, 2, 6, 8];
                match WAYS[usize::from(self.ports[4] >> 2 & 15)] {
                    8 => {}
                    way => self.way = way,
                }
                self.way
            }
            7 => 0x45,
            other => other,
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
            0xE800..=0xEFFF => self.palette[a & 0x7FF],
            0xF080..=0xF084 => self.ports[a & 7],
            0xF0E0 => self.answer(),
            0xF0E1 => 3,
            0xF100..=0xF17F => self.objects[a & 0x7F],
            0xF400..=0xF7FF => self.maps[0][a & 0x3FF],
            0xF800..=0xFBFF => self.maps[1][a & 0x3FF],
            0xFC00.. => self.maps[2][a & 0x3FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xE000..=0xE7FF => self.ram[a & 0x7FF] = value,
            0xE800..=0xEFFF => self.palette[a & 0x7FF] = value,
            0xF000 => self.bank = value,
            0xF060 => self.sound.write(value, at),
            0xF0C0..=0xF0C5 => self.scroll[a & 7] = value,
            0xF0E0 => self.asked = value,
            0xF100..=0xF17F => self.objects[a & 0x7F] = value,
            0xF400..=0xF7FF => self.maps[0][a & 0x3FF] = value,
            0xF800..=0xFBFF => self.maps[1][a & 0x3FF] = value,
            0xFC00.. => self.maps[2][a & 0x3FF] = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Isaac {
    cpu: Cpu,
    main: Main,
    now: u64,
    chars: [Sheet; 2],
    sprites: [Sheet; 2],
    picture: Picture,
}

impl Isaac {
    fn layer(&mut self, n: usize, sheet: usize, code: usize, pen: u16, dx: i32) {
        let m = &self.main;
        let (x, y) = (i32::from(m.scroll[n * 2]) + dx, i32::from(m.scroll[n * 2 + 1]));
        self.picture.map(VIEW, &self.chars[sheet], (32, 32), &[x], &[y], |col, row| Tile {
            code: usize::from(m.maps[n][row * 32 + col]) | code,
            pen,
            clear: u32::from(n != 2),
            ..Tile::default()
        });
    }
}

impl Board for Isaac {
    const PORTS: &'static [&'static str] = &["DSW1", "DSW2", "DSW3", "IN0", "IN1"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let x: [u32; 16] = std::array::from_fn(|i| i as u32 ^ 7).map(|i| (i & 7) + (i >> 3) * 64);
        let y: [u32; 16] = std::array::from_fn(|i| (i as u32 & 7) * 8 + (i as u32 >> 3) * 128);
        let sheet = |name: &str, n: usize| {
            let rom = region(set, name)?;
            let plane = rom.len() as u32 * 2;
            let layout = Layout {
                planes: &[0, plane, 2 * plane, 3 * plane],
                x: &x[..n],
                y: &y[..n],
                step: (n * n) as u32,
            };
            Ok::<_, String>(Sheet::decode(rom, plane as usize / (n * n), &layout))
        };
        let sound = TaitoSound::new(
            taito_sound::Map::Isaac,
            region(set, "audiocpu")?,
            vec![Psg::ay(2_000_000), Psg::ay(2_000_000)],
            1e-6,
            // 60 times a second.
            (200_000, 3),
            CLOCK,
            Levels { psg: 0.15, tones: 1.0, dac: 0.0 },
        );
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                rom: fixed(region(set, "maincpu")?),
                ram: Box::new([0; 0x800]),
                palette: Box::new([0; 0x800]),
                objects: [0; 0x80],
                maps: std::array::from_fn(|_| Box::new([0; 0x400])),
                scroll: [0; 6],
                bank: 0,
                ports: [0xFF; 5],
                asked: 0,
                way: 0,
                sound,
                lines: Lines::default(),
            },
            now: 0,
            chars: [sheet("gfx1", 8)?, sheet("gfx2", 8)?],
            sprites: [sheet("gfx1", 16)?, sheet("gfx2", 16)?],
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Taito Metal Soldier Isaac II (2x Z80 at 4 MHz, 2x AY-3-8910, MSM5232)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        m.lines = Lines::default();
        (m.bank, m.asked, m.way) = (0, 0, 0);
        m.sound.reset();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        self.main.lines.once |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.sound.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.layer(2, 1, 0x100, 0x300, 11);
        self.layer(1, usize::from(self.main.bank >> 3 & 1), 0, 0x200, 13);
        for o in self.main.objects.as_chunks::<4>().0.iter().rev() {
            let [x, y, flags, code] = *o;
            let t = Tile {
                code: usize::from(code),
                pen: u16::from(flags >> 4) * 16,
                clear: 1,
                fx: flags & 1 != 0,
                fy: flags & 2 != 0,
                mark: 0,
            };
            let sheet = &self.sprites[usize::from(flags >> 2 & 1)];
            let (x, y) = (i32::from(x), 239 - i32::from(y));
            if flags & 8 == 0 {
                self.picture.tile(VIEW, sheet, t, x, y);
                continue;
            }
            // The next tile is above it, or below when upside down.
            let next = Tile { code: t.code + 1, ..t };
            let (above, below) = if t.fy { (t, next) } else { (next, t) };
            self.picture.tile(VIEW, sheet, above, x, y - 16);
            self.picture.tile(VIEW, sheet, below, x, y);
        }
        self.layer(0, 0, 0, 0x100, 9);
        let p = &self.main.palette;
        let colours: [[u8; 4]; 1024] =
            std::array::from_fn(|i| rgb444(p[i * 2 + 1] & 15, p[i * 2] >> 4, p[i * 2] & 15));
        self.picture.show(VIEW, &colours, false, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer, self.now);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ISAC", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.palette.state(io);
            m.objects.state(io);
            for r in &mut m.maps {
                r.state(io);
            }
            m.scroll.state(io);
            m.bank.state(io);
            m.asked.state(io);
            m.way.state(io);
            m.sound.state(io);
            m.lines.state(io);
        });
    }
}
