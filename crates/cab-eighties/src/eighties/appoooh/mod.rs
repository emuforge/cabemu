//! Sanritsu's Appoooh and Robo Wres 2001, sold by Sega.
//!
//! Port of MAME 0.289's `src/mame/sanritsu/appoooh.cpp` by Tatsuyuki Satoh (BSD-3-Clause). One Z80
//! (encrypted in the second), three SN76489As and an MSM5205 that plays from a ROM of its own. The
//! picture has two layers of tiles and two sets of eight objects.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use cab_sega16::sega16::crypt315::decode_sega_z80;
use forge_msm5205::Msm5205;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb332_wide, steps};
use super::common::roms::fixed;
use super::common::sound::{Level, Sn};
use super::common::{Board, Frame, Grid, Lines, Map, On, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "appoooh",
    family_name: "Sanritsu Appoooh",
    create: create::<Appoooh>,
};

const CLOCK: u64 = 3_072_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// The Z80's cycles for a sample of speech: 384 kHz over 64.
const SAMPLE: u64 = 512;

/// The speech.
struct Speech {
    rom: Box<[u8; 0x1_0000]>,
    chip: Msm5205,
    level: Level,
    playing: bool,
    /// The next nibble's place.
    at: u32,
    done: u64,
}

impl Speech {
    fn run_to(&mut self, at: u64) {
        while self.done + SAMPLE <= at {
            self.done += SAMPLE;
            self.chip.step_vck();
            self.level.set(i32::from(self.chip.output()), self.done);
            if !self.playing {
                continue;
            }
            let byte = self.rom[(self.at / 2) as usize];
            if byte == 0x70 {
                self.playing = false;
                self.chip.set_reset(true);
                self.level.set(0, self.done);
            } else {
                self.chip.write_data(if self.at & 1 == 0 { byte >> 4 } else { byte & 15 });
                self.at = (self.at + 1) & 0x1_FFFF;
            }
        }
        self.level.run_to(at);
    }
}

struct Main {
    opcodes: Box<[u8; 0x1_4000]>,
    rom: Box<[u8; 0x1_4000]>,
    ram: Box<[u8; 0x1000]>,
    /// Each layer's tiles and colours. The first line of each is not seen, and has the objects.
    maps: Box<[u8; 0x1000]>,
    scroll: u8,
    control: u8,
    bank: usize,
    ports: [u8; 4],
    chips: [Sn; 3],
    speech: Speech,
    lines: Lines,
}

impl Main {
    #[inline(always)]
    fn memory(&self, rom: &[u8; 0x1_4000], address: u16) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x9FFF => rom[a],
            0xA000..=0xDFFF => rom[a + self.bank],
            0xE000..=0xEFFF => self.ram[a & 0xFFF],
            0xF000.. => self.maps[a & 0xFFF],
        }
    }
}

impl Map for Main {
    #[inline(always)]
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        self.memory(&self.opcodes, address)
    }

    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.memory(&self.rom, address)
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
            p @ (0 | 1) => self.ports[usize::from(p)],
            3 => self.ports[2],
            4 => self.ports[3],
            _ => 0,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) {
        match port as u8 {
            p @ 0..=2 => self.chips[usize::from(p)].write(value, at),
            3 => {
                self.speech.run_to(at);
                self.speech.at = u32::from(value) << 9;
                self.speech.playing = true;
                self.speech.chip.set_reset(false);
            }
            4 => {
                self.control = value;
                self.bank = usize::from(value >> 6 & 1) * 0x6000;
            }
            5 => self.scroll = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Appoooh {
    cpu: Cpu,
    main: Main,
    now: u64,
    chars: [Sheet; 2],
    sprites: [Sheet; 2],
    /// The first object's tile.
    first: usize,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Appoooh {
    fn layer(&mut self, n: usize) {
        let (tiles, colours) = self.main.maps[n * 0x800..].split_at(0x400);
        self.picture.map(VIEW, &self.chars[n], (32, 32), &[0], &[0], |col, row| {
            let flags = colours[row * 32 + col];
            Tile {
                code: usize::from(tiles[row * 32 + col]) | usize::from(flags >> 5) << 8,
                pen: n as u16 * 256 + u16::from(flags & 15) * 8,
                clear: u32::from(n == 0),
                fx: flags & 0x10 != 0,
                ..Tile::default()
            }
        });
    }

    fn objects(&mut self, n: usize) {
        for o in self.main.maps[n * 0x800..][..0x20].as_chunks::<4>().0.iter().rev() {
            let [y, low, high, x] = *o;
            let t = Tile {
                code: self.first + (usize::from(high >> 5) << 6 | usize::from(low >> 2)),
                pen: n as u16 * 256 + u16::from(high & 15) * 8,
                clear: 1,
                fx: low & 1 != 0,
                ..Tile::default()
            };
            let x = i32::from(x) - if x >= 248 { 256 } else { 0 };
            self.picture.tile(VIEW, &self.sprites[n], t, x, 240 - i32::from(y));
        }
    }
}

impl Board for Appoooh {
    const PORTS: &'static [&'static str] = &["P1", "P2", "DSW1", "BUTTON3"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let robo = set.desc.shortname == "robowres";
        let mut rom = region(set, "maincpu")?.to_vec();
        let mut opcodes = rom.clone();
        if robo {
            rom = roms::ROBOWRES_MAINCPU.place(&rom);
            rom.copy_within(0x1_6000..0x1_A000, 0x1_0000);
            let (code, data) = decode_sega_z80("sega_315_5179", &rom[..0x8000], 0x8000, 0, 0);
            rom[..0x8000].copy_from_slice(&data);
            opcodes = rom.clone();
            opcodes[..0x8000].copy_from_slice(&code);
        }
        let sheet = |name: &str, n: usize| {
            let rom = region(set, name)?;
            let plane = rom.len() as u32 / 3 * 8;
            let x: [u32; 16] = std::array::from_fn(|i| (i as u32 ^ 7) + (i as u32 >> 3) * 56);
            let y: [u32; 16] = steps::<16>(0, 8).map(|v| v + (v >> 6) * 64);
            let planes = [2 * plane, plane, 0];
            let step = (n * n) as u32;
            let layout = Layout { planes: &planes, x: &x[..n], y: &y[..n], step };
            Ok::<_, String>(Sheet::decode(rom, plane as usize / (n * n), &layout))
        };
        let proms = region(set, "proms")?;
        let colours = (0..512)
            .map(|i| {
                let upper = if i >= 256 && !robo { 0x10 } else { 0 };
                rgb332_wide(proms[usize::from(proms[0x20 + i] & 15) | upper])
            })
            .collect();
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                opcodes: fixed(&opcodes),
                rom: fixed(&rom),
                ram: Box::new([0; 0x1000]),
                maps: Box::new([0; 0x1000]),
                scroll: 0,
                control: 0,
                bank: 0,
                ports: [0xFF; 4],
                chips: std::array::from_fn(|_| Sn::new(CLOCK)),
                speech: Speech {
                    rom: fixed(region(set, "adpcm")?),
                    chip: Msm5205::new(),
                    level: Level::new(CLOCK, 64),
                    playing: false,
                    at: 0,
                    done: 0,
                },
                lines: Lines::default(),
            },
            now: 0,
            chars: [sheet("gfx1", 8)?, sheet("gfx2", 8)?],
            sprites: [sheet("gfx1", 16)?, sheet("gfx2", 16)?],
            first: if robo { 0x200 } else { 0 },
            colours,
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Sanritsu Appoooh (Z80 at 3.072 MHz, 3x SN76489A, MSM5205)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        m.lines = Lines::default();
        (m.control, m.bank) = (0, 0);
        m.speech.playing = false;
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let m = &mut self.main;
        m.ports = std::array::from_fn(|i| io.ports[i] as u8);
        m.lines.nmi |= io.vblank() && m.control & 1 != 0;
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.speech.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let priority = self.main.control >> 4 & 3;
        self.layer(1);
        if priority == 0 {
            self.layer(0);
        }
        for n in if priority == 1 { [0, 1] } else { [1, 0] } {
            self.objects(n);
        }
        if priority != 0 {
            self.layer(0);
        }
        self.picture.show(VIEW, &self.colours, self.main.control & 2 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        for c in &mut self.main.chips {
            c.run_to(self.now);
            c.mix(mixer, 0.3);
        }
        self.main.speech.level.mix(mixer, 0.25);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"APPO", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.maps.state(io);
            m.scroll.state(io);
            m.control.state(io);
            m.bank = usize::from(m.control >> 6 & 1) * 0x6000;
            for c in &mut m.chips {
                c.state(io);
            }
            m.speech.chip.state(io);
            m.speech.level.state(io);
            m.speech.playing.state(io);
            m.speech.at.state(io);
            m.speech.at &= 0x1_FFFF;
            m.speech.done.state(io);
            m.lines.state(io);
        });
    }
}
