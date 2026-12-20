//! SunA's eight-bit boards: Hard Head, Spark Man, Star Fighter, Hard Head 2 and Brick Zone.
//!
//! Port of MAME 0.289's `src/mame/suna/suna8.cpp`, `suna8.h`, `suna8_v.cpp` and `suna8_a.cpp` by Luca
//! Elia (BSD-3-Clause). A Z80 whose program is encrypted runs the game, and another plays a YM3812, an
//! AY-3-8910 and samples; on the later two a third Z80 plays the samples. The picture is made of
//! columns of tiles only.

mod decrypt;
mod roms;
mod sound;

use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use decrypt::{Program, program};
use forge_state::{StateIo, Stateful};
use forge_z80::Cpu;
pub use roms::ROM_SETS;
use sound::Sound;

use super::common::gfx::{Clip, Picture, Sheet, Tile, rgb444, taito_sheets};
use super::common::{Board, Frame, Grid, Lines, Map, On, create, region};
use crate::registry::DriverFactory;

/// The driver.
pub const DRIVER: DriverFactory =
    DriverFactory { driver_id: "suna8", family_name: "SunA 8-bit", create: create::<Suna> };

const CLOCK: u64 = 6_000_000;
const VIEW: Clip = Clip { x0: 0, x1: 256, y0: 16, y1: 240 };
/// The lines of a frame, which starts at line 240.
const LINES: u64 = 264;

/// Which game's map and protection the board has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    HardHead,
    HardHead2,
    SparkMan,
    StarFighter,
    BrickZone,
}

/// What Brick Zone's protection has been told.
#[derive(Clone, Copy)]
struct Guard {
    select: u8,
    /// The last two bytes to `$C0C0`.
    last: [u8; 2],
    /// Opcodes of the first 32 KiB come as data does.
    plain: bool,
    /// The work RAM takes no writes.
    locked: bool,
    /// Sound commands have two bits swapped.
    swaps: bool,
    palette_open: bool,
    flips: bool,
}

struct Main {
    game: Game,
    program: Program,
    bank: usize,
    /// The work RAM: two banks on Hard Head 2.
    ram: Box<[u8; 0x4000]>,
    ram_bank: bool,
    /// The columns' RAM: four banks.
    objects: Box<[u8; 0x8000]>,
    object_bank: usize,
    palette: Box<[u8; 0x400]>,
    palette_bank: usize,
    /// Brick Zone's colours, put in order as they are written.
    sorted: Box<[u16; 0x200]>,
    flipped: bool,
    nmi_open: bool,
    /// Registers that wait for another write to count.
    bank_latch: u8,
    object_latch: u8,
    locked: bool,
    gfx_bank: bool,
    /// Hard Head's: which port is read, and the protection's byte.
    chosen: u8,
    checked: u8,
    guard: Guard,
    /// `P1`, `P2`, `DSW1`, `DSW2` and the rest.
    ports: [u8; 5],
    /// The frame's number, and when its vertical blank ends.
    frame: u64,
    blank_until: u64,
    sound: Sound,
    lines: Lines,
}

impl Main {
    fn command(&mut self, value: u8, at: u64) {
        self.sound.command(value, at);
    }

    fn select_bank(&mut self, value: u8) {
        self.bank = self.bank & 0x10 | usize::from(value & 15);
    }

    fn object_ram(&self, a: usize) -> usize {
        self.object_bank * 0x2000 + (a & 0x1FFF)
    }

    /// Hard Head's registers.
    fn head_read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0xC000..=0xD7FF => self.ram[a - 0xC000],
            0xD800..=0xD9FF => self.palette[a & 0x1FF],
            0xDA00 => self.ports.get(usize::from(self.chosen)).copied().unwrap_or(0xFF),
            0xDA80 => self.sound.answer(at),
            0xDD80..=0xDDFF => {
                let low = u8::from(!address as u8 & 0x20 != 0) << 5;
                let v = self.checked;
                if v & 0x80 != 0 {
                    low | (v & 4) << 5 | (v & 1) << 2
                } else {
                    low | if (address as u8 ^ v) & 1 != 0 { 0x84 } else { 0 }
                }
            }
            _ => 0,
        }
    }

    fn head_write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xC000..=0xD7FF => self.ram[a - 0xC000] = value,
            0xD800..=0xD9FF => self.palette[a & 0x1FF] = value,
            0xDA00 => self.chosen = value,
            0xDA80 => self.select_bank(value),
            0xDB00 => self.command(value, at),
            0xDB80 => self.flipped = value & 4 != 0,
            0xDD80..=0xDDFF => {
                self.checked = if value & 0x80 != 0 { value } else { address as u8 & 1 };
            }
            _ => {}
        }
    }

    /// The registers of Hard Head 2, Star Fighter and Spark Man.
    fn later_write(&mut self, address: u16, value: u8, at: u64) {
        let on = value & 1 != 0;
        match (self.game, address) {
            (Game::HardHead2, 0xC200) => self.object_bank = usize::from(value >> 1 & 1),
            (Game::HardHead2, 0xC280 | 0xC28C) => self.select_bank(value),
            (Game::HardHead2 | Game::StarFighter, 0xC300) => self.flipped = on,
            (Game::HardHead2, 0xC380) => self.nmi_open = on,
            (Game::HardHead2, 0xC500) => self.command(value, at),
            (Game::HardHead2, 0xC508 | 0xC50F) => self.object_bank = usize::from(address & 1),
            (Game::HardHead2, 0xC507 | 0xC556 | 0xC560) => self.ram_bank = true,
            (Game::HardHead2, 0xC522 | 0xC528 | 0xC533) => self.ram_bank = false,

            (Game::StarFighter, 0xC200) => self.object_bank = usize::from(self.object_latch),
            (Game::StarFighter | Game::SparkMan, 0xC280..=0xC2FF) => self.bank_latch = value,
            (Game::StarFighter, 0xC380..=0xC3FF) => {
                self.object_latch = value >> 2 & 1;
                self.nmi_open = value & 0x20 != 0;
            }
            (Game::StarFighter | Game::SparkMan, 0xC400..=0xC47F) => {
                self.gfx_bank = self.game == Game::StarFighter && value & 8 != 0;
                self.select_bank(self.bank_latch);
            }
            (Game::StarFighter, 0xC500) | (Game::SparkMan, 0xC500..=0xC57F)
                if self.bank_latch & 0x20 == 0 =>
            {
                self.command(value, at);
            }

            (Game::SparkMan, 0xC200..=0xC27F) => {
                let bank = usize::from(value >> 1 & 1 | (value & 1) << 1);
                self.object_bank = bank ^ if self.object_latch & 2 != 0 { 3 } else { 0 };
            }
            (Game::SparkMan, 0xC300..=0xC37F) => {
                self.flipped = on;
                self.object_latch = value >> 4 & 3;
            }
            (Game::SparkMan, 0xC380..=0xC3FF) => {
                self.locked = on;
                self.nmi_open = value & 0x20 != 0;
            }
            (_, 0xC600..=0xC7FF) => self.palette[usize::from(address & 0x1FF)] = value,
            _ => {}
        }
    }

    fn later_read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0xC000..=0xC003 => self.ports[usize::from(address & 3)],
            0xC080 | 0xC081 => {
                // Bit 6 is the vertical blank, but on Spark Man.
                let blank = u8::from(at < self.blank_until) << 6;
                match (self.game, address) {
                    (Game::SparkMan, _) => self.ports[4],
                    (_, 0xC080) => self.ports[4] & !0x40 | blank,
                    _ => 0,
                }
            }
            0xC0A3 if self.game == Game::SparkMan => u8::from(self.frame & 1 == 0) << 7,
            0xC600..=0xC7FF => self.palette[usize::from(address & 0x1FF)],
            _ => 0,
        }
    }

    fn brick_read(&mut self, address: u16) -> u8 {
        match address {
            0xC100..=0xC103 => self.ports[usize::from(address & 3)],
            0xC108 | 0xC10C => 0xFF,
            0xC140 => {
                self.guard.flips = !self.guard.flips;
                self.ports[4] & !4 | u8::from(self.guard.flips) << 2
            }
            0xC600..=0xC7FF => {
                self.palette[self.palette_bank * 0x200 + usize::from(address & 0x1FF)]
            }
            _ => 0,
        }
    }

    fn brick_write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC040 => self.select_bank(value),
            0xC060 => {
                self.guard.select = value;
                self.flipped = value & 1 != 0;
                self.object_bank = usize::from(value >> 1 & 1);
            }
            0xC0A0 => {
                match self.guard.select & 0xFC {
                    0x88 | 0x8C => self.palette_bank = usize::from(value & 1),
                    0x90 => {
                        let swap = if self.guard.swaps { (value >> 5 ^ value >> 3) & 1 } else { 0 };
                        self.command(value ^ swap << 5 ^ swap << 3, at);
                    }
                    _ => {}
                }
                self.guard.plain ^= self.guard.select & 0x1F == 0x1C;
            }
            0xC0C0 => {
                let g = &mut self.guard;
                g.locked = g.last[1] ^ value == 0x24;
                g.swaps = g.last[1] ^ value == 0xF8;
                let upper = g.last[1] == value | 0xDC;
                self.bank = self.bank & 15 | usize::from(upper) << 4;
                g.last = [g.last[1], value];
            }
            0xC600..=0xC7FF if self.guard.palette_open => {
                let a = self.palette_bank * 0x200 + usize::from(address & 0x1FF);
                self.palette[a] = value;
                let v = u16::from_be_bytes([self.palette[a & !1], self.palette[a | 1]]);
                // The protection has three ways of keeping a colour.
                let pick = |lines: [u32; 4]| lines.iter().fold(0, |o, l| o << 1 | v >> l & 1);
                self.sorted[a / 2] = match self.guard.last {
                    [0x3C, 0x80] => (v ^ 0x4444) >> 4,
                    [0xA8, 0x00] => {
                        pick([15, 14, 11, 12]) << 8 | pick([13, 10, 9, 8]) << 4 | pick([7, 6, 3, 4])
                    }
                    _ => v >> 4,
                };
            }
            _ => {}
        }
    }
}

impl Map for Main {
    #[inline(always)]
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF if self.guard.plain => self.program.data[a],
            0..=0x7FFF => self.program.opcodes[a],
            0x8000..=0xBFFF if self.game == Game::BrickZone => {
                self.program.opcodes[0x1_0000 + (self.bank & 15) * 0x4000 + (a & 0x3FFF)]
            }
            _ => self.read(address, at),
        }
    }

    #[inline(always)]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0..=0x7FFF => self.program.data[a],
            0x8000..=0xBFFF => self.program.data[0x1_0000 + self.bank * 0x4000 + (a & 0x3FFF)],
            0xE000.. => self.objects[self.object_ram(a)],
            _ if self.game == Game::HardHead => self.head_read(address, at),
            0xC800..=0xDFFF => self.ram[usize::from(self.ram_bank) * 0x2000 + a - 0xC800],
            _ if self.game == Game::BrickZone => self.brick_read(address),
            _ => self.later_read(address, at),
        }
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0..=0xBFFF => {}
            0xE000.. => {
                let a = self.object_ram(a);
                self.objects[a] = value;
            }
            _ if self.game == Game::HardHead => self.head_write(address, value, at),
            0xC800..=0xDFFF => {
                if !(self.locked || self.guard.locked) {
                    self.ram[usize::from(self.ram_bank) * 0x2000 + a - 0xC800] = value;
                }
            }
            _ if self.game == Game::BrickZone => self.brick_write(address, value, at),
            _ => self.later_write(address, value, at),
        }
    }

    fn output(&mut self, port: u16, _value: u8, _at: u64) {
        if self.game == Game::BrickZone {
            match port {
                0 => self.guard.palette_open = false,
                0xA1 => self.guard.palette_open = true,
                _ => {}
            }
        }
    }

    fn lines(&mut self) -> &mut Lines {
        &mut self.lines
    }
}

/// The board.
pub struct Suna {
    cpu: Cpu,
    main: Main,
    now: u64,
    tiles: Vec<Sheet>,
    picture: Picture,
}

/// A block of tiles in the columns' RAM.
struct Block {
    page: usize,
    col: usize,
    row: usize,
    wide: usize,
    tall: usize,
    fx: bool,
    fy: bool,
    /// What is added to the tiles' numbers, and turned in their colours.
    bank: usize,
    tint: u16,
}

impl Suna {
    /// Draws a block with its corner at `x`, `y`. Lines in `covered` are not drawn on.
    fn block(&mut self, chip: usize, b: &Block, x: i32, y: i32, covered: &[bool; 256]) {
        let ram = &self.main.objects[chip * 0x4000..][..0x4000];
        for ty in 0..b.tall {
            let sy = (y + ty as i32 * 8) & 0xFF;
            let row = (b.row + if b.fy { b.tall - 1 - ty } else { ty }) & 31;
            for tx in 0..b.wide {
                let col = (b.col + if b.fx { b.wide - 1 - tx } else { tx }) & 31;
                let i = (b.page * 0x400 + col * 32 + row) * 2;
                let (tile, flags) = (ram[i], ram[i + 1]);
                let t = Tile {
                    code: usize::from(tile) | usize::from(flags & 3) << 8 | b.bank << 10,
                    pen: (u16::from(flags >> 2 & 15) ^ b.tint) * 16
                        + self.main.palette_bank as u16 * 256,
                    clear: 1 << 15,
                    fx: (flags & 0x40 != 0) != b.fx,
                    fy: (flags & 0x80 != 0) != b.fy,
                    mark: 0,
                };
                let sx = x + tx as i32 * 8;
                let mut lines = sy..(sy + 8).min(256);
                if lines.clone().all(|l| !covered[l as usize]) {
                    self.picture.tile(VIEW, &self.tiles[chip], t, sx, sy);
                    continue;
                }
                for l in lines.by_ref().filter(|l| !covered[*l as usize]) {
                    let clip = Clip { y0: VIEW.y0.max(l), y1: VIEW.y1.min(l + 1), ..VIEW };
                    if clip.y0 < clip.y1 {
                        self.picture.tile(clip, &self.tiles[chip], t, sx, sy);
                    }
                }
            }
        }
    }

    /// The objects of one of the chips.
    fn objects(&mut self, chip: usize) {
        let head = self.main.game == Game::HardHead;
        let mut covered = [false; 256];
        // Where the next of a row of objects goes.
        let mut along = 0;
        for i in (0x1D00..0x2000).step_by(4) {
            let at = chip * 0x4000 + i;
            let o: [u8; 4] = std::array::from_fn(|n| self.main.objects[at + n]);
            let [y, code, x, flags] = o;
            if head && flags & 0xC0 == 0xC0 {
                self.line_of_text(i & 0x20 == 0, y, &mut covered);
                continue;
            }
            let (b, row_of) = if head { head_block(code, flags) } else { self.later_block(o) };
            let mut x = i32::from(x) - i32::from(flags & 0x40) * 4;
            let y = 0x100 - i32::from(y) - b.tall as i32 * 8;
            along = if row_of { along + b.wide as i32 * 8 } else { x };
            x = along;
            self.block(chip, &b, x, y & 0xFF, &covered);
        }
    }

    /// The block of an object of the later games.
    fn later_block(&self, [_, code, _, flags]: [u8; 4]) -> (Block, bool) {
        let (f, c) = (usize::from(flags), usize::from(code));
        let third = matches!(self.main.game, Game::HardHead2 | Game::BrickZone);
        let small_bank = |bank: usize| bank + if bank == 3 && self.main.gfx_bank { 4 } else { 0 };
        let tall = code & 0x80 != 0;
        let b = match code >> 6 {
            3 => Block {
                page: c >> 4 & 3,
                col: (c & 14) * 2,
                row: 0,
                wide: 4,
                tall: 32,
                fx: c & 1 != 0,
                fy: false,
                bank: f & 0x1F,
                tint: 0,
            },
            2 => Block {
                page: c >> 4 & 3,
                col: (c & 15) * 2,
                row: 0,
                wide: 2,
                tall: 32,
                fx: false,
                fy: false,
                bank: f & 0x1F,
                tint: 0,
            },
            1 => Block {
                page: (c >> 4 & 3) + 4,
                col: (c & 14) * 2,
                row: (f >> 4 & 8 | f & 4 | !f >> 4 & 2) * 2,
                wide: 4,
                tall: 4,
                fx: c & 1 != 0,
                fy: f & 0x10 != 0,
                bank: small_bank(f & 3) + if third { 4 } else { 0 },
                tint: u16::from(flags >> 3 & 1),
            },
            _ => Block {
                page: c >> 4 & 3,
                col: (c & 15) * 2,
                row: (f >> 4 & 8 | f & 4 | !f >> 4 & 3) * 2,
                wide: 2,
                tall: 2,
                fx: false,
                fy: false,
                bank: small_bank(f & 3),
                tint: 0,
            },
        };
        (b, tall && flags & 0x80 != 0)
    }

    /// Hard Head's text: up to 32 pairs of letters at the height `y`. One of its two lists covers what
    /// comes after it.
    fn line_of_text(&mut self, first: bool, y: u8, covered: &mut [bool; 256]) {
        let start = if first { 0x1980 } else { 0x19C0 };
        for i in (start..start + 0x80).step_by(4) {
            let [oy, code, x, flags]: [u8; 4] = std::array::from_fn(|n| self.main.objects[i + n]);
            if code & 0x80 == 0 {
                continue;
            }
            let row = (i32::from(oy & 0xF8) - i32::from(y & 0xF8) - 0x10) / 8;
            let b = Block {
                page: usize::from(code >> 4 & 3),
                col: usize::from(code & 15) * 2,
                row: (row & 31) as usize,
                wide: 2,
                tall: 2,
                fx: false,
                fy: false,
                bank: usize::from(flags & 0x3F),
                tint: 0,
            };
            let x = i32::from(x) - i32::from(flags & 0x40) * 4;
            self.block(0, &b, x, 0xF0 - i32::from(y), &[false; 256]);
            if flags & 0x80 == 0 {
                break;
            }
        }
        if first {
            let top = usize::from(0xF0_u8.wrapping_sub(y));
            covered.fill(false);
            covered[top..(top + 16).min(256)].fill(true);
        }
    }
}

/// The block of an object of Hard Head's.
fn head_block(code: u8, flags: u8) -> (Block, bool) {
    let c = usize::from(code);
    let tall = code & 0x80 != 0;
    let b = Block {
        page: c >> 4 & if tall { 3 } else { 1 },
        col: (c & 15) * 2,
        row: if tall { 0 } else { (c >> 5 & 3) * 8 + 6 },
        wide: 2,
        tall: if tall { 32 } else { 2 },
        fx: false,
        fy: false,
        bank: usize::from(flags & 0x3F),
        tint: 0,
    };
    (b, tall && code & 0x40 != 0)
}

impl Board for Suna {
    const PORTS: &'static [&'static str] = &["P1", "P2", "DSW1", "DSW2", "BUTTONS", "CHEATS"];

    fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let game = match set.desc.shortname {
            "hardhea2" => Game::HardHead2,
            "sparkman" => Game::SparkMan,
            "starfigh" => Game::StarFighter,
            "brickzn" => Game::BrickZone,
            _ => Game::HardHead,
        };
        let mut gfx = region(set, "gfx1")?.to_vec();
        let mut second = Vec::new();
        match game {
            Game::HardHead => gfx = roms::HARDHEAD_GFX1.place(&gfx),
            // Parts of the sockets read the same chip again.
            Game::StarFighter => {
                for quarter in gfx.as_chunks_mut::<0x4_0000>().0 {
                    let (chip, again) = quarter.split_at_mut(0x2_0000);
                    again.copy_from_slice(chip);
                }
            }
            Game::SparkMan => {
                second = region(set, "gfx2")?.to_vec();
                for half in second.as_chunks_mut::<0x8_0000>().0 {
                    for i in 1..8 {
                        half.copy_within(0..0x1_0000, i * 0x1_0000);
                    }
                }
            }
            _ => {}
        }
        let mut tiles = Vec::new();
        for rom in [&gfx, &second] {
            if !rom.is_empty() {
                let [small, _] = taito_sheets(rom, true);
                tiles.push(small);
            }
        }
        Ok(Self {
            cpu: crate::z80::power_on(),
            main: Main {
                game,
                program: program(game, region(set, "maincpu")?),
                bank: 0,
                ram: Box::new([0; 0x4000]),
                ram_bank: false,
                objects: Box::new([0; 0x8000]),
                object_bank: 0,
                palette: Box::new([0; 0x400]),
                palette_bank: 0,
                sorted: Box::new([0; 0x200]),
                flipped: false,
                nmi_open: false,
                bank_latch: 0,
                object_latch: 0,
                locked: false,
                gfx_bank: false,
                chosen: 0,
                checked: 0,
                guard: Guard {
                    select: 0xFF,
                    last: [0xFF; 2],
                    plain: false,
                    locked: false,
                    swaps: false,
                    palette_open: true,
                    flips: false,
                },
                ports: [0xFF; 5],
                frame: 0,
                blank_until: 0,
                sound: Sound::new(set, game)?,
                lines: Lines::default(),
            },
            now: 0,
            tiles,
            picture: Picture::new(256, 256),
        })
    }

    fn grid(&self) -> Grid {
        Grid::raw(CLOCK, 384 * LINES)
    }

    fn summary(&self) -> &'static str {
        match self.main.game {
            Game::HardHead => "SunA (Z80 at 6 MHz, Z80 at 3 MHz, YM3812, AY-3-8910, samples)",
            Game::SparkMan | Game::StarFighter => {
                "SunA (2x Z80 at 6 MHz, YM3812, AY-3-8910, samples)"
            }
            _ => "SunA (3x Z80 at 6 MHz, YM3812, AY-3-8910, 4 DACs)",
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        let m = &mut self.main;
        m.lines = Lines::default();
        (m.bank, m.ram_bank) = (0, false);
        m.guard.select = 0xFF;
        m.guard.last = [0xFF; 2];
        m.guard.palette_open = true;
        (m.guard.plain, m.guard.locked, m.guard.swaps) = (false, false, false);
        m.sound.reset(self.now);
    }

    fn frame(&mut self, io: &Frame<'_>) {
        let grid = self.grid();
        let m = &mut self.main;
        let p: [u8; 6] = std::array::from_fn(|i| io.ports[i] as u8);
        let last = if matches!(m.game, Game::StarFighter | Game::BrickZone) { p[5] } else { p[4] };
        m.ports = [p[0], p[1], p[2], p[3], last];
        m.frame = io.index;
        m.blank_until = grid.at(CLOCK, io.index, 40, LINES) + 1;
        m.lines.once |= io.vblank();
        // Line 112, for the NMI.
        self.now = grid.at(CLOCK, io.index, 136, LINES);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.lines.nmi |= self.main.nmi_open;
        self.now = grid.at(CLOCK, io.index, 1, 1);
        io.run(&mut self.cpu, &mut On(&mut self.main), self.now);
        self.main.sound.run_to(self.now);
    }

    fn draw(&mut self, rgba: &mut [u8]) {
        self.picture.fill(0xFF);
        for chip in 0..self.tiles.len() {
            self.objects(chip);
        }
        let m = &self.main;
        let brick = m.game == Game::BrickZone;
        let colours: [[u8; 4]; 0x200] = std::array::from_fn(|i| {
            let v = if brick {
                m.sorted[i]
            } else {
                u16::from_be_bytes([m.palette[i * 2], m.palette[i * 2 + 1]]) >> 4
            };
            rgb444((v >> 8) as u8 & 15, (v >> 4) as u8 & 15, v as u8 & 15)
        });
        self.picture.show(VIEW, &colours, m.flipped, rgba);
    }

    fn mix(&mut self, mixer: &mut AudioMixer) {
        self.main.sound.mix(mixer, self.now);
    }

    fn ram(&mut self) -> &mut [u8] {
        &mut self.main.ram[..0x1800]
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SUN8", 1, |io, _| {
            self.cpu.state(io);
            self.now.state(io);
            let m = &mut self.main;
            let mut banks = [m.bank as u8, m.object_bank as u8, m.palette_bank as u8];
            banks.state(io);
            m.bank = usize::from(banks[0] & if m.game == Game::BrickZone { 31 } else { 15 });
            m.object_bank = usize::from(banks[1] & 3);
            m.palette_bank = usize::from(banks[2] & 1);
            m.ram.state(io);
            m.ram_bank.state(io);
            m.objects.state(io);
            m.palette.state(io);
            m.sorted.state(io);
            m.flipped.state(io);
            m.nmi_open.state(io);
            m.bank_latch.state(io);
            m.object_latch.state(io);
            m.locked.state(io);
            m.gfx_bank.state(io);
            m.chosen.state(io);
            m.checked.state(io);
            let g = &mut m.guard;
            g.select.state(io);
            g.last.state(io);
            g.plain.state(io);
            g.locked.state(io);
            g.swaps.state(io);
            g.palette_open.state(io);
            g.flips.state(io);
            m.frame.state(io);
            m.blank_until.state(io);
            m.sound.state(io);
            m.lines.state(io);
        });
    }
}
