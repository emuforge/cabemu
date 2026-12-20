//! Taito's Return of the Invaders.
//!
//! Port of MAME 0.289's `src/mame/taito/retofinv.cpp` by Jarek Parchanski and Andrea Mazzoleni
//! (BSD-3-Clause). Three Z80s at 3.072 MHz, the first two on the same RAM and the third with two
//! SN76489As, and a 68705 with the coins and some of the rules.

mod roms;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;

use super::common::gfx::{Clip, Layout, Picture, Sheet, Tile, rgb444, steps};
use super::common::mcu::Taito68705;
use super::common::roms::fixed;
use super::common::sound::Sn;
use super::common::{Board, Frame, Grid, Lines, Map, On, Side, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory = DriverFactory {
    driver_id: "retofinv",
    family_name: "Taito Return of the Invaders",
    create: create::<Retofinv>,
};

const CLOCK: u64 = 3_072_000;
/// The two main Z80s' turns in a frame.
const TURNS: u64 = 256;
/// The sound Z80's NMIs a second.
const BEATS: u64 = 120;
const VIEW: Clip = Clip::new(0, 288, 0, 224);

struct Sound {
    rom: Box<[u8; 0x2000]>,
    ram: Box<[u8; 0x800]>,
    latch: u8,
    answer: u8,
    chips: [Sn; 2],
    lines: Lines,
}

impl Map for Sound {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x1FFF => self.rom[a],
            0x2000..=0x27FF => self.ram[a & 0x7FF],
            0x4000 => {
                self.lines.held = false;
                self.latch
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x2000..=0x27FF => self.ram[usize::from(address & 0x7FF)] = value,
            0x6000 => self.answer = value,
            0x8000 => self.chips[0].write(value, at),
            0xA000 => self.chips[1].write(value, at),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// What the two main Z80s share.
struct Shared {
    /// `$8000..$A800`: the characters, work RAM with the sprites, and the background.
    ram: Box<[u8; 0x2800]>,
    banks: [bool; 2],
    flipped: bool,
    /// The 74LS259's outputs, and when the second Z80's reset line last changed.
    latch: u8,
    sub_at: u64,
    ports: [u8; 6],
    mcu: Taito68705,
    sound_cpu: Side,
    sound: Sound,
    beats: u64,
}

impl Shared {
    /// Runs the sound Z80 to cycle `at`, with its NMIs on the way.
    fn sound_to(&mut self, at: u64) {
        loop {
            let beat = (self.beats + 1) * CLOCK / BEATS;
            self.sound_cpu.run("audiocpu", &mut On(&mut self.sound), at.min(beat));
            if beat > at {
                return;
            }
            self.beats += 1;
            self.sound.lines.nmi = !self.sound_cpu.held();
        }
    }

    fn device(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0xC000 | 0xC001 => self.ports[usize::from(address & 1)],
            0xC004..=0xC007 => self.ports[usize::from(address & 3) + 2],
            0xC003 => {
                let (to_mcu, to_main) = self.mcu.flags(at);
                u8::from(!to_mcu) << 4 | u8::from(to_main) << 5
            }
            0xE000 => self.mcu.read(at),
            0xF800 => {
                self.sound_to(at);
                self.sound.answer
            }
            _ => 0,
        }
    }

    fn device_write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xB800 => self.flipped = value & 1 != 0,
            0xB801 | 0xB802 => self.banks[usize::from(address) - 0xB801] = value & 1 != 0,
            0xC800..=0xC807 => {
                let bit = 1 << (address & 7);
                let on = value & 1 != 0;
                self.latch = if on { self.latch | bit } else { self.latch & !bit };
                match bit {
                    4 => {
                        self.sound_to(at);
                        self.sound_cpu.hold(!on);
                    }
                    8 => self.mcu.hold_reset(!on, at),
                    0x20 => self.sub_at = at,
                    _ => {}
                }
            }
            0xD800 => {
                self.sound_to(at);
                self.sound.latch = value;
                self.sound.lines.held = true;
            }
            0xE800 => self.mcu.write(value, at),
            _ => {}
        }
    }
}

/// One of the two main Z80s' view. Their interrupt waits for its bit of the latch.
struct View<'a> {
    rom: &'a [u8; 0x8000],
    shared: &'a mut Shared,
    lines: &'a mut Lines,
    /// The latch bit that opens its interrupt.
    gate: u8,
    main: bool,
}

impl Map for View<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0..=0x7FFF => self.rom[usize::from(address)],
            0x8000..=0xA7FF => self.shared.ram[usize::from(address) - 0x8000],
            _ if self.main => self.shared.device(address, at),
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0xA7FF => self.shared.ram[usize::from(address) - 0x8000] = value,
            0xC800..=0xC807 => {
                self.shared.device_write(address, value, at);
                self.lines.held &= self.shared.latch & self.gate != 0;
            }
            _ if self.main => self.shared.device_write(address, value, at),
            _ => {}
        }
    }

    fn lines(&mut self) -> &mut Lines {
        self.lines
    }
}

/// The board.
pub struct Retofinv {
    cpu: Cpu,
    sub: Side,
    roms: [Box<[u8; 0x8000]>; 2],
    lines: [Lines; 2],
    shared: Shared,
    now: u64,
    chars: Sheet,
    backs: Sheet,
    sprites: Sheet,
    colours: Vec<[u8; 4]>,
    /// The transparent dots of each sprite colour.
    clear: [u32; 64],
    picture: Picture,
}

/// The place in a map of 32 columns of a tile of a picture 36 tiles wide, whose two outer columns on
/// each side are kept in the rows above and below.
pub(super) const fn wide_map(col: usize, row: usize) -> usize {
    let (col, row) = (col.wrapping_sub(2), row + 2);
    if col & 32 != 0 { (col & 31) * 32 + row } else { row * 32 + (col & 31) }
}

impl Board for Retofinv {
    const PORTS: &'static [&'static str] = &["P1", "P2", "SYSTEM", "DSW1", "DSW2", "DSW3"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let x: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 2) * 64 + (i as u32 & 3));
        let y: [u32; 16] = std::array::from_fn(|i| (i as u32 >> 3) * 256 + (i as u32 & 7) * 8);
        let tiles = |name: &str, n: usize, step: u32| {
            let rom = region(set, name)?;
            let half = rom.len() as u32 * 4;
            let planes = [0, half + 4, half, 4];
            let layout = Layout { planes: &planes, x: &x[..n], y: &y[..n], step };
            Ok::<_, String>(Sheet::decode(rom, rom.len() / (n * n / 2), &layout))
        };
        let chars =
            Layout { planes: &[0], x: &[7, 6, 5, 4, 3, 2, 1, 0], y: &steps::<8>(0, 8), step: 64 };
        let (palette, clut) = (region(set, "palette")?, region(set, "clut")?);
        let colour = |n: u8| {
            let n = usize::from(n);
            rgb444(palette[n], palette[n + 0x100], palette[n + 0x200])
        };
        // High nibbles, low ones, then the same for the second half.
        let table: Vec<u8> = (0..0x800)
            .map(|i| {
                let i = i & !7 | (i & 1) << 2 | i & 2 | i >> 2 & 1;
                let at = (i & 0x400) * 2 + (i & 0x3FF);
                clut[at] << 4 | clut[at + 0x400] & 15
            })
            .collect();
        // A character is of one colour on colour 0.
        let mut colours: Vec<_> =
            (0..0x200).map(|i| colour(if i & 1 != 0 { (i >> 1) as u8 } else { 0 })).collect();
        colours.extend(table.iter().map(|&n| colour(n)));
        colours.resize(0x1000, [0, 0, 0, 0xFF]);
        let clear = std::array::from_fn(|c| {
            (0..16).fold(0, |m, d| m | u32::from(table[c * 16 + d] == 0xFF) << d)
        });
        Ok(Self {
            cpu: crate::z80::power_on(),
            sub: {
                let mut s = Side::default();
                s.hold(true);
                s
            },
            roms: [fixed(region(set, "maincpu")?), fixed(region(set, "sub")?)],
            lines: [Lines::default(); 2],
            shared: Shared {
                ram: Box::new([0; 0x2800]),
                banks: [false; 2],
                flipped: false,
                latch: 0,
                sub_at: 0,
                ports: [0xFF; 6],
                mcu: {
                    let mut m = Taito68705::new(region(set, "68705:mcu")?, CLOCK, CLOCK);
                    m.hold_reset(true, 0);
                    m
                },
                sound_cpu: {
                    let mut s = Side::default();
                    s.hold(true);
                    s
                },
                sound: Sound {
                    rom: fixed(region(set, "audiocpu")?),
                    ram: Box::new([0; 0x800]),
                    latch: 0,
                    answer: 0,
                    chips: [Sn::new(CLOCK), Sn::new(CLOCK)],
                    lines: Lines::default(),
                },
                beats: 0,
            },
            now: 0,
            chars: Sheet::decode(region(set, "fgtiles")?, 512, &chars),
            backs: tiles("bgtiles", 8, 128)?,
            sprites: tiles("sprites", 16, 512)?,
            colours,
            clear,
            picture: Picture::new(288, 224),
        })
    }

    fn grid(&self) -> Grid {
        Grid { num: 6_058, den: 100 }
    }

    fn summary(&self) -> &'static str {
        "Taito Return of the Invaders (3x Z80 at 3.072 MHz, MC68705P5, 2x SN76489A)"
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.lines = [Lines::default(); 2];
        for bit in 0xC800..0xC808 {
            self.shared.device_write(bit, 0, self.now);
        }
        self.sub.hold(true);
    }

    fn frame(&mut self, io: &Frame<'_>) {
        self.shared.ports = std::array::from_fn(|i| io.ports[i] as u8);
        if io.vblank() {
            for (l, gate) in self.lines.iter_mut().zip([1, 16]) {
                l.held |= self.shared.latch & gate != 0;
            }
        }
        for turn in 0..TURNS {
            self.now = self.grid().at(CLOCK, io.index, turn + 1, TURNS);
            let [rom, sub_rom] = &self.roms;
            let [lines, sub_lines] = &mut self.lines;
            let mut view = View { rom, shared: &mut self.shared, lines, gate: 1, main: true };
            io.run(&mut self.cpu, &mut On(&mut view), self.now);
            let held = self.shared.latch & 0x20 == 0;
            if held != self.sub.held() {
                self.sub.hold_at(held, self.shared.sub_at);
            }
            let mut view = View {
                rom: sub_rom,
                shared: &mut self.shared,
                lines: sub_lines,
                gate: 16,
                main: false,
            };
            self.sub.run("sub", &mut On(&mut view), self.now);
        }
        self.shared.mcu.run_to(self.now);
        self.shared.sound_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        let (ram, banks) = (&self.shared.ram, self.shared.banks);
        let bank = |b: bool| usize::from(b) << 8;
        self.picture.map(VIEW, &self.backs, (36, 28), &[0], &[0], |col, row| {
            let i = 0x2000 + wide_map(col, row);
            Tile {
                code: usize::from(ram[i]) | bank(banks[1]),
                pen: 0x600 + u16::from(ram[i + 0x400] & 63) * 16,
                ..Tile::default()
            }
        });
        // The sprites' three lists are at the ends of the work RAM's 2 KiB.
        let clip = Clip { x0: 16, x1: 272, ..VIEW };
        for i in (0x0F80..0x1000).step_by(2) {
            let [one, two, three] = [0, 0x800, 0x1000].map(|n| [ram[i + n], ram[i + n + 1]]);
            let place = |n: usize| i32::from(two[n]) << 1 | i32::from(three[n] >> 7);
            let (x, y) = (place(1) - 39, 257 - place(0));
            let flags = three[0];
            let (fx, fy) = (flags & 1 != 0, flags & 2 != 0);
            let (high, wide) = (usize::from(flags >> 2 & 1), usize::from(flags >> 3 & 1));
            let code = usize::from(one[0]) & !wide & !(high << 1);
            let colour = usize::from(one[1] & 63);
            let y = ((y - 16 * high as i32) & 0xFF) - 32;
            for row in 0..=high {
                for col in 0..=wide {
                    // The game gives the places for the turned picture, and the mirrors for this one.
                    let turned = self.shared.flipped;
                    let part = (row ^ (high * usize::from(fy ^ turned))) * 2
                        + (col ^ (wide * usize::from(fx ^ turned)));
                    let t = Tile {
                        code: code + part,
                        pen: 0x200 + colour as u16 * 16,
                        clear: self.clear[colour],
                        fx,
                        fy,
                        mark: 0,
                    };
                    let (x, y) = (x + col as i32 * 16, y + row as i32 * 16);
                    let (x, y) = if turned { (272 - x, 208 - y) } else { (x, y) };
                    self.picture.tile(clip, &self.sprites, t, x, y);
                }
            }
        }
        self.picture.map(VIEW, &self.chars, (36, 28), &[0], &[0], |col, row| {
            let i = wide_map(col, row);
            let colour = ram[i + 0x400];
            Tile {
                code: usize::from(ram[i]) | bank(banks[0]),
                pen: u16::from(colour) * 2,
                clear: if colour == 0 { 3 } else { 1 },
                ..Tile::default()
            }
        });
        self.picture.show(VIEW, &self.colours, self.shared.flipped, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        for c in &mut self.shared.sound.chips {
            c.run_to(self.now);
            c.mix(mixer, 0.8);
        }
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.shared.ram[..]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RETO", 1, |io, _| {
            self.cpu.state(io);
            self.sub.state(io);
            for l in &mut self.lines {
                l.state(io);
            }
            self.now.state(io);
            let s = &mut self.shared;
            s.ram.state(io);
            s.banks.state(io);
            s.flipped.state(io);
            s.latch.state(io);
            s.sub_at.state(io);
            s.mcu.state(io);
            s.sound_cpu.state(io);
            s.sound.ram.state(io);
            s.sound.latch.state(io);
            s.sound.answer.state(io);
            for c in &mut s.sound.chips {
                c.state(io);
            }
            s.sound.lines.state(io);
            s.beats.state(io);
        });
    }
}
