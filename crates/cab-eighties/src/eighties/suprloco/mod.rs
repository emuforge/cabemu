//! Sega's Super Locomotive.
//!
//! Port of MAME 0.289's `src/mame/sega/suprloco.cpp` by Zsolt Vasvari (BSD-3-Clause). An encrypted
//! Z80 runs the game, and another plays two SN76489As. The picture is a layer of tiles whose lines
//! move apart, some of them in front of the objects, which are lists of dots with an end mark.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use cab_sega16::sega16::crypt315::decode_sega_z80;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{ALL, Clip, Layout, Picture, Sheet, Tile, rgb, rgb332, steps};
use super::common::roms::fixed;
use super::common::sound::Sn;
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "suprloco",
    family_name: "Sega Super Locomotive",
    create: create::<Loco>,
};

/// Both Z80s' clock.
const CLOCK: u64 = 4_000_000;
const VIEW: Clip = Clip { x0: 8, x1: 248, y0: 0, y1: 224 };

struct Sound {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x800]>,
    chips: [Sn; 2],
    command: u8,
    /// The command was not read yet.
    waits: bool,
    lines: Lines,
    /// Interrupts so far, 240 a second.
    beats: u64,
}

impl Map for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x1FFF => self.rom[usize::from(address)],
            0x8000..=0x87FF => self.ram[usize::from(address & 0x7FF)],
            0xE000 => {
                self.waits = false;
                self.command
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x87FF => self.ram[usize::from(address & 0x7FF)] = value,
            0xA000..=0xA003 => self.chips[0].write(value, at),
            0xC000..=0xC003 => self.chips[1].write(value, at / 2),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

struct Main {
    opcodes: Box<[u8; 0xC000]>,
    rom: Box<[u8; 0xC000]>,
    ram: Box<[u8; 0x800]>,
    objects: Box<[u8; 0x200]>,
    /// The tiles, and in its last line where each line is.
    map: Box<[u8; 0x800]>,
    ports: [u8; 5],
    /// The 8255: ports A to C as they were written, and its mode.
    ppi: [u8; 4],
    nmi_line: bool,
    sound_cpu: Side,
    sound: Sound,
    lines: Lines,
}

impl Main {
    fn sound_to(&mut self, at: u64) {
        loop {
            let beat = Grid::hz(240).at(CLOCK, self.sound.beats + 1, 0, 1);
            self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), beat.min(at));
            if beat > at {
                return;
            }
            self.sound.beats += 1;
            self.sound.lines.once = true;
        }
    }

    /// Port C: its highest pin says whether the sound Z80 has read port A, in the modes with a
    /// handshake.
    fn port_c(&self) -> u8 {
        if self.ppi[3] & 0x60 != 0 {
            self.ppi[2] & 0x7F | u8::from(!self.sound.waits) << 7
        } else {
            self.ppi[2]
        }
    }

    /// That pin, when low, is the sound Z80's NMI.
    fn see_nmi(&mut self) {
        let line = self.port_c() & 0x80 == 0;
        self.sound.lines.nmi |= line && !self.nmi_line;
        self.nmi_line = line;
    }

    fn ppi_write(&mut self, register: usize, value: u8, at: u64) {
        self.sound_to(at);
        self.see_nmi();
        match register {
            0 => {
                self.sound.command = value;
                self.sound.waits = true;
                self.ppi[0] = value;
            }
            3 if value & 0x80 == 0 => {
                let bit = 1 << (value >> 1 & 7);
                self.ppi[2] = self.ppi[2] & !bit | if value & 1 != 0 { bit } else { 0 };
            }
            3 => {
                self.ppi = [0, 0, 0, value];
                self.sound.waits = false;
            }
            r => self.ppi[r] = value,
        }
        self.see_nmi();
    }
}

impl Map for Main {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0..=0xBFFF => self.opcodes[usize::from(address)],
            _ => self.read(address, at),
        }
    }

    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0xBFFF => self.rom[a],
            0xC000..=0xC1FF => self.objects[a & 0x1FF],
            0xC800 => self.ports[0],
            0xD000 => self.ports[1],
            0xD800 => self.ports[2],
            0xE000 | 0xE001 => self.ports[3 + (a & 1)],
            0xE802 => {
                self.sound_to(at);
                self.see_nmi();
                self.port_c()
            }
            0xE800..=0xE803 => self.ppi[a & 3],
            0xF000..=0xF7FF => self.map[a & 0x7FF],
            0xF800.. => self.ram[a & 0x7FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xC1FF => self.objects[a & 0x1FF] = value,
            0xE800..=0xE803 => self.ppi_write(a & 3, value, at),
            0xF000..=0xF7FF => self.map[a & 0x7FF] = value,
            0xF800.. => self.ram[a & 0x7FF] = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Loco {
    cpu: Cpu,
    main: Main,
    now: u64,
    tiles: Sheet,
    sprites: Box<[u8; 0x8000]>,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Loco {
    fn layer(&mut self, front: bool) {
        let map = &self.main.map;
        let scroll: [i32; 32] = std::array::from_fn(|i| i32::from(map[0x7E0 + i]) - 8);
        self.picture.map(VIEW, &self.tiles, (32, 32), &scroll, &[0], |col, row| {
            let i = (row * 32 + col) * 2;
            let flags = map[i + 1];
            Tile {
                code: usize::from(map[i]) | usize::from(flags & 3) << 8,
                pen: u16::from(flags >> 2 & 7) * 16,
                clear: if (flags & 0x20 != 0) == front { 0 } else { ALL },
                ..Tile::default()
            }
        });
    }

    fn objects(&mut self) {
        let m = &self.main;
        let bank = if m.ppi[1] & 0x20 != 0 { 0x200 } else { 0x100 };
        for o in m.objects.as_chunks::<16>().0 {
            let [top, bottom, x, colour, skip_low, skip_high, low, high, ..] = *o;
            if x == 0xFF {
                continue;
            }
            let pen = bank + u16::from(colour & 3) * 16;
            let skip = u16::from_le_bytes([skip_low, skip_high]);
            let mut from = u16::from_le_bytes([low, high]);
            for row in 0..usize::from(bottom.saturating_sub(top)) {
                from = from.wrapping_add(skip);
                // The highest bit of the place turns the line round.
                let turned = from & 0x8000 != 0;
                let y = usize::from(top) + 1 + row;
                // A dot of 15 is the end.
                let mut x = usize::from(x);
                for step in 0..128_u16 {
                    let at = if turned { from.wrapping_sub(step) } else { from.wrapping_add(step) };
                    let byte = self.sprites[usize::from(at & 0x7FFF)];
                    let (a, b) = (byte >> 4, byte & 15);
                    let (a, b) = if turned { (b, a) } else { (a, b) };
                    if a == 15 {
                        break;
                    }
                    for dot in [a, b] {
                        if !matches!(dot, 0 | 15) && (8..248).contains(&x) && y < 224 {
                            self.picture.pens[y * 256 + x] = pen + u16::from(dot);
                        }
                        x += 1;
                    }
                    if b == 15 {
                        break;
                    }
                }
            }
        }
    }
}

impl Board for Loco {
    const PORTS: &'static [&'static str] = &["SYSTEM", "P1", "P2", "DSW1", "DSW2"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let rom = region(set, "maincpu")?;
        let (code, data) = decode_sega_z80("sega_315_5015", &rom[..0x8000], 0x8000, 0, 0);
        let whole = |first: &[u8]| fixed(&[first, &rom[0x8000..]].concat());
        let proms = roms::SUPRLOCO_PROMS.place(region(set, "proms")?);
        // Eight tiles have a table that makes 16 colours of their eight.
        let plane = 0x2000 * 8;
        let layout = Layout {
            planes: &[0, plane, 2 * plane],
            x: &steps::<8>(0, 1),
            y: &steps::<8>(0, 8),
            step: 64,
        };
        let tiles = Sheet::decode(region(set, "chars")?, 1024, &layout);
        let dots = (0..1024)
            .flat_map(|t| tiles.tile(t).iter().map(move |&d| (t, d)))
            .map(|(t, d)| proms[0x200 + (t >> 3) * 8 + usize::from(d)] & 15)
            .collect();
        let mut colours: Vec<_> = proms[..512].iter().map(|&v| rgb332(v)).collect();
        for i in 256..512 {
            let [r, g, b, _] = colours[i];
            colours.push(rgb(r, g, if i & 15 == 9 { 0xFF } else { b }));
        }
        colours.resize(1024, [0, 0, 0, 0xFF]);
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                opcodes: whole(&code),
                rom: whole(&data),
                ram: Box::new([0; 0x800]),
                objects: Box::new([0; 0x200]),
                map: Box::new([0; 0x800]),
                ports: [0xFF; 5],
                ppi: [0, 0, 0xFF, 0x9B],
                nmi_line: false,
                sound_cpu: Side::default(),
                sound: Sound {
                    rom: fixed(region(set, "audiocpu")?),
                    ram: Box::new([0; 0x800]),
                    chips: [Sn::new(CLOCK), Sn::new(CLOCK / 2)],
                    command: 0,
                    waits: false,
                    lines: Lines::default(),
                    beats: 0,
                },
                lines: Lines::default(),
            },
            now: 0,
            tiles: Sheet::from_dots(dots, 8, 8),
            sprites: fixed(region(set, "sprites")?),
            colours,
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::hz(60)
    }

    fn summary(&self) -> &'static str {
        "Sega Super Locomotive (2x Z80 at 4 MHz, 2x SN76489A)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        m.lines = Lines::default();
        m.ppi = [0, 0, 0xFF, 0x9B];
        m.nmi_line = false;
        m.sound_cpu.cpu.reset();
        m.sound.waits = false;
        m.sound.lines = Lines::default();
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.main.ports = std::array::from_fn(|i| io.ports[i] as u8);
        self.main.lines.once |= io.vblank();
        self.now = self.grid().at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.sound_to(self.now);
        self.main.see_nmi();
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.layer(false);
        self.objects();
        self.layer(true);
        self.picture.show(VIEW, &self.colours, self.main.ppi[1] & 0x80 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        for (c, at) in self.main.sound.chips.iter_mut().zip([self.now, self.now / 2]) {
            c.run_to(at);
            c.mix(mixer, 1.0);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LOCO", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            m.ram.state(io);
            m.objects.state(io);
            m.map.state(io);
            m.ppi.state(io);
            m.nmi_line.state(io);
            m.sound_cpu.state(io);
            let s = &mut m.sound;
            s.ram.state(io);
            for c in &mut s.chips {
                c.state(io);
            }
            s.command.state(io);
            s.waits.state(io);
            s.lines.state(io);
            s.beats.state(io);
            m.lines.state(io);
        });
    }
}
