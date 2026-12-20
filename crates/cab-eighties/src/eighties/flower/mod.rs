//! Clarue's Flower.
//!
//! Port of MAME 0.289's `src/mame/misc/flower.cpp`, `flower_a.cpp` and `flower_a.h` by Angelo Salese
//! (BSD-3-Clause). Two Z80s share everything, and a third one plays eight voices of samples. The
//! picture has two layers of large tiles, objects in eight sizes each way and a layer of text.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, Stream};
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Picture, Sheet, Tile, packed_sheet, rgb444_proms};
use super::common::roms::fixed;
use super::common::sound;
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, create, region};
use super::retofinv::wide_map;
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "flower", family_name: "Clarue Flower", create: create::<Flower> };

/// The three Z80s' clock.
const CLOCK: u64 = 4_608_000;
const VIEW: Clip = Clip { x0: 0, x1: 288, y0: 16, y1: 240 };
/// The turns of the two main Z80s in a frame, of about an instruction or two.
const TURNS: u64 = 4096;
/// The third Z80's interrupt comes 90 times a second.
const BEAT: u64 = CLOCK / 90;
/// Its cycles for a sample of 48 kHz.
const SAMPLE: u64 = 96;

/// One of the eight voices.
#[derive(Clone, Copy, Default)]
struct Voice {
    on: bool,
    /// Goes round in 512 bytes, for as long as the bank says so.
    repeats: bool,
    bank: u8,
    start: u32,
    at: u32,
    step: u32,
    volume: u8,
}

/// The sound chip: samples, whose loudness a ROM looks up.
struct Voices {
    samples: Box<[u8; 0x8000]>,
    volumes: Box<[u8; 0x4000]>,
    registers: [u8; 0x80],
    voices: [Voice; 8],
    done: u64,
    out: Stream,
}

impl Voices {
    fn run_to(&mut self, at: u64) {
        while self.done + SAMPLE <= at {
            self.done += SAMPLE;
            let mut sum = 0;
            for v in self.voices.iter_mut().filter(|v| v.on) {
                let part = v.at >> 7;
                let from = if v.repeats {
                    (v.start >> 7 & 0x7E00) | part & 0x1FF
                } else {
                    (v.start.wrapping_add(v.at) >> 7) & 0x7FFF
                };
                let sample = self.samples[from as usize];
                if v.repeats && v.bank & 0x10 == 0 || !v.repeats && sample == 0xFF {
                    v.on = false;
                    continue;
                }
                let loud = usize::from((v.volume | v.bank) & 0x2F) << 8;
                let half = (v.at as usize >> 6 & 1) << 12;
                let level = self.volumes[(loud | half | usize::from(sample)) & 0x3FFF];
                sum += i32::from(level) - 0x80;
                v.at = v.at.wrapping_add(v.step);
            }
            // Eight voices of 48 * 16 / 8 a step.
            self.out.push([(sum * 96).clamp(-32_767, 32_767) as i16]);
        }
    }

    fn write(&mut self, register: usize, value: u8, at: u64) {
        self.run_to(at);
        self.registers[register] = value;
        let nibble = |from: usize| u32::from(self.registers[register & 0x78 | from] & 15);
        let v = &mut self.voices[register >> 3 & 7];
        match register & 0x47 {
            0..=3 => v.step = nibble(2) << 12 | nibble(3) << 8 | nibble(0) << 4 | nibble(1),
            4 => v.repeats = value & 0x10 != 0,
            7 => v.volume = value >> 4,
            0x47 => {
                v.on = true;
                v.bank = (value & 3) << 4;
                v.at = 0;
                v.start = (0..6).rev().fold(0, |s, i| s << 4 | nibble(i));
            }
            _ => {}
        }
    }
}

struct Sound {
    rom: Box<[u8; 0x4000]>,
    ram: Box<[u8; 0x800]>,
    latch: u8,
    nmi_open: bool,
    voices: Voices,
    beat: u64,
    lines: Lines,
}

impl Map for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..=0x3FFF => self.rom[usize::from(address)],
            0x6000 => self.latch,
            0xC000..=0xC7FF => self.ram[usize::from(address & 0x7FF)],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0x4001 => self.nmi_open = value & 1 != 0,
            0x8000..=0x803F => self.voices.write(a & 0x3F, value, at),
            0xA000..=0xA03F => self.voices.write(a & 0x3F | 0x40, value, at),
            0xC000..=0xC7FF => self.ram[a & 0x7FF] = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

struct Shared {
    /// The objects are in its last 512 bytes.
    ram: Box<[u8; 0x2000]>,
    text: Box<[u8; 0x1000]>,
    /// The front layer's tiles and colours and its place, then the back one's.
    layers: [Box<[u8; 0x201]>; 2],
    latch: u8,
    ports: [u8; 4],
    sound_cpu: Side,
    sound: Sound,
}

impl Shared {
    fn sound_to(&mut self, at: u64) {
        while self.sound.beat <= at {
            let beat = self.sound.beat;
            self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), beat);
            self.sound.lines.once = true;
            self.sound.beat += BEAT;
        }
        self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), at);
    }
}

/// One of the two main Z80s' view.
struct View<'a> {
    which: usize,
    rom: &'a [u8; 0x8000],
    shared: &'a mut Shared,
    lines: &'a mut [Lines; 2],
}

impl Map for View<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        let s = &*self.shared;
        match address {
            0..=0x7FFF => self.rom[a],
            0xA100..=0xA103 => s.ports[a & 3],
            0xC000..=0xDFFF => s.ram[a & 0x1FFF],
            0xE000..=0xEFFF => s.text[a & 0xFFF],
            0xF000..=0xF200 | 0xF800..=0xFA00 => s.layers[a >> 11 & 1][a & 0x3FF],
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        let s = &mut *self.shared;
        match address {
            0xA000..=0xA007 => {
                let bit = 1 << (a & 7);
                let before = s.latch;
                s.latch = if value & 1 != 0 { before | bit } else { before & !bit };
                let fell = before & !s.latch;
                self.lines[0].held &= fell & 4 == 0;
                self.lines[1].held &= fell & 8 == 0;
            }
            0xA400 => {
                s.sound_to(at);
                s.sound.latch = value;
                s.sound.lines.nmi |= s.sound.nmi_open;
            }
            0xC000..=0xDFFF => s.ram[a & 0x1FFF] = value,
            0xE000..=0xEFFF => s.text[a & 0xFFF] = value,
            0xF000..=0xF200 | 0xF800..=0xFA00 => s.layers[a >> 11 & 1][a & 0x3FF] = value,
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines[self.which]
    }
}

/// The board.
pub struct Flower {
    cpu: Cpu,
    second: Side,
    roms: [Box<[u8; 0x8000]>; 2],
    lines: [Lines; 2],
    shared: Shared,
    coin: bool,
    now: u64,
    text: Sheet,
    tiles: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    picture: Picture,
}

impl Flower {
    fn layer(&mut self, n: usize, clear: u32) {
        let l = &self.shared.layers[n];
        let scroll = [i32::from(l[0x200])];
        self.picture.map(VIEW, &self.tiles, (16, 16), &[-16], &scroll, |col, row| {
            let i = row * 16 + col;
            let pen = u16::from(l[i + 0x100] >> 4) * 16;
            Tile { code: usize::from(l[i]), pen, clear, ..Tile::default() }
        });
    }

    fn objects(&mut self) {
        for o in self.shared.ram[0x1E08..].as_chunks::<8>().0.iter().rev() {
            let [y, code, more, size, x, far, colour, _] = *o;
            let (fx, fy) = (code & 0x40 != 0, code & 0x80 != 0);
            let (wide, tall) = (size & 8 != 0, size & 0x80 != 0);
            // Eighths of its size.
            let (zoom_x, zoom_y) = (u32::from(size & 7) + 1, u32::from(size >> 4 & 7) + 1);
            let (w, h) = (zoom_x as i32 * 2, zoom_y as i32 * 2);
            let code =
                usize::from(code & 0x3F) | usize::from(more & 1) << 6 | usize::from(more & 8) << 4;
            let left = i32::from(x) | i32::from(far) << 8;
            let x = left - 39 + (16 - w) / if wide { 1 } else { 2 };
            let top = 241 - i32::from(y) - if tall { 16 } else { 0 };
            let y = top + (16 - h) / if tall { 1 } else { 2 };
            for row in 0..=i32::from(tall) {
                for col in 0..=i32::from(wide) {
                    let part_x = if fx { i32::from(wide) - col } else { col };
                    let part_y = if fy { i32::from(tall) - row } else { row };
                    let t = Tile {
                        code: code + (part_x * 8 + part_y) as usize,
                        pen: u16::from(colour >> 4) * 16,
                        clear: 1 << 15,
                        fx,
                        fy,
                        mark: 0,
                    };
                    let at = (x + col * w, y + row * h);
                    self.picture.zoomed(VIEW, &self.sprites, t, at, (zoom_x << 13, zoom_y << 13));
                }
            }
        }
    }
}

impl Board for Flower {
    const PORTS: &'static [&'static str] = &["P1", "P2", "DSW1", "DSW2"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let sheet = |name: &str| {
            let rom = region(set, name)?;
            let half = rom.len() as u32 * 4;
            Ok::<_, String>(packed_sheet(rom, &[0, 4, half, half + 4], true, 256, 0xFF))
        };
        Ok(Self {
            cpu: crate::z80::power_on(),
            second: Side::default(),
            roms: [fixed(region(set, "mastercpu")?), fixed(region(set, "slavecpu")?)],
            lines: [Lines::default(); 2],
            shared: Shared {
                ram: Box::new([0; 0x2000]),
                text: Box::new([0; 0x1000]),
                layers: std::array::from_fn(|_| Box::new([0; 0x201])),
                latch: 0,
                ports: [0xFF; 4],
                sound_cpu: Side::default(),
                sound: Sound {
                    rom: fixed(region(set, "audiocpu")?),
                    ram: Box::new([0; 0x800]),
                    latch: 0,
                    nmi_open: false,
                    voices: Voices {
                        samples: fixed(region(set, "flower:samples")?),
                        volumes: fixed(region(set, "flower:soundvol")?),
                        registers: [0; 0x80],
                        voices: [Voice::default(); 8],
                        done: 0,
                        out: sound::stream(CLOCK, SAMPLE),
                    },
                    beat: BEAT,
                    lines: Lines::default(),
                },
            },
            coin: false,
            now: 0,
            text: packed_sheet(region(set, "text")?, &[0, 4], false, 0x200, 0xFF),
            tiles: sheet("tiles")?,
            sprites: sheet("sprites")?,
            colours: rgb444_proms(region(set, "proms")?, 256),
            picture: Picture::new(288, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(CLOCK * 4 / 3, 384 * 264)
    }

    fn summary(&self) -> &'static str {
        "Clarue Flower (3x Z80 at 4.608 MHz, 8 voices of samples)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.second.cpu.reset();
        self.lines = [Lines::default(); 2];
        self.shared.latch = 0;
        self.shared.sound_cpu.cpu.reset();
        let s = &mut self.shared.sound;
        s.nmi_open = false;
        s.lines = Lines::default();
        s.voices.voices = [Voice::default(); 8];
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.shared.ports = std::array::from_fn(|i| io.ports[i] as u8);
        // A coin is the first Z80's NMI.
        let coin = self.shared.ports[2] & 1 == 0;
        self.lines[0].nmi |= coin && !self.coin;
        self.coin = coin;
        for l in &mut self.lines {
            l.held |= io.vblank();
        }
        let [rom, second_rom] = &self.roms;
        for turn in 0..TURNS {
            self.now = self.grid().at(CLOCK, io.index, turn + 1, TURNS);
            let (shared, lines) = (&mut self.shared, &mut self.lines);
            let mut view = View { which: 0, rom, shared, lines };
            io.run_as("mastercpu", &mut self.cpu, &mut On(&mut view), self.now);
            let (shared, lines) = (&mut self.shared, &mut self.lines);
            let mut view = View { which: 1, rom: second_rom, shared, lines };
            self.second.run("slavecpu", &mut On(&mut view), self.now);
        }
        self.shared.sound_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(0);
        self.layer(1, 0);
        self.layer(0, 1 << 15);
        self.objects();
        let text = &self.shared.text;
        self.picture.map(VIEW, &self.text, (36, 32), &[0], &[-16], |col, row| {
            if row >= 28 {
                return Tile { clear: super::common::gfx::ALL, ..Tile::default() };
            }
            let i = wide_map(col, row);
            Tile {
                code: usize::from(text[i]),
                pen: u16::from(text[i + 0x400] >> 2) * 4,
                clear: 1 << 3,
                ..Tile::default()
            }
        });
        self.picture.show(VIEW, &self.colours, self.shared.latch & 2 != 0, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        let v = &mut self.shared.sound.voices;
        v.run_to(self.now);
        sound::mix(mixer, &mut v.out, 1.0);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.shared.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FLWR", 1, |io, _| {
            self.cpu.state(io);
            self.second.state(io);
            for l in &mut self.lines {
                l.state(io);
            }
            self.coin.state(io);
            self.now.state(io);
            let s = &mut self.shared;
            s.ram.state(io);
            s.text.state(io);
            for l in &mut s.layers {
                io.bytes(&mut l[..]);
            }
            s.latch.state(io);
            s.sound_cpu.state(io);
            let s = &mut s.sound;
            s.ram.state(io);
            s.latch.state(io);
            s.nmi_open.state(io);
            s.beat.state(io);
            s.lines.state(io);
            let v = &mut s.voices;
            v.registers.state(io);
            for v in &mut v.voices {
                v.on.state(io);
                v.repeats.state(io);
                v.bank.state(io);
                v.start.state(io);
                v.at.state(io);
                v.step.state(io);
                v.volume.state(io);
            }
            v.done.state(io);
            v.out.state(io);
        });
    }
}
