//! Atari's Toobin' board (1988): a 68010, a playfield with priorities, motion objects of 16 by
//! 16 pixels and characters on an upright screen of 384 lines, and a JSA I sound computer with a
//! YM2151 and a POKEY.
//!
//! Ported from MAME 0.289's `atari/toobin.cpp` (BSD-3-Clause, Aaron Giles).

use cab_board::drive::PEDAL_DOWN;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Common, Machine, Raster, Timing, bus, merge, press};
use super::motion::{Config, EMPTY, Field, MotionObjects};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Cell, Layout, Tiles, alpha_row, playfield_row};
use super::toobin_roms::TOOBIN;
use super::treads;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_toobin";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Toobin' (68010 + 6502, YM2151, POKEY)";

/// The 68010 runs at a quarter of 32 MHz, the pixels at half of it: 640 by 416 of them.
const TIMING: Timing =
    Timing { clock8: 64_000_000, line: 320, lines: 416, width: 512, height: 384 };

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "toobin",
    description: "Toobin' (rev 3)",
    year: "1988",
    players: 2,
    buttons: 5,
    analog: true,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Rotate270), TOOBIN)];

const MOTION: Config = Config {
    count: 256,
    swap_xy: true,
    slip_height: 1024,
    space: (1024, 512),
    y: Field::new(0, 0x7FC0),
    width: Field::new(0, 0x0007),
    height: Field::new(0, 0x0038),
    absolute: Field::new(0, 0x8000),
    code: Field::new(1, 0x3FFF),
    hflip: Field::new(1, 0x4000),
    vflip: Field::new(1, 0x8000),
    link: Field::new(2, 0x00FF),
    x: Field::new(3, 0xFFC0),
    color: Field::new(3, 0x000F),
    ..Config::BASE
};

/// Where things are in the RAM, in words: the playfield's two words a tile, then the characters,
/// the motion objects and the 68010's own.
const ALPHA_RAM: usize = 0x4000;
const MOTION_RAM: usize = 0x4C00;
const WORK_RAM: usize = 0x5000;

struct Board {
    common: Common,
    rom: Vec<u16>,
    ram: Box<[u16; 0x7000]>,
    colors: Box<[u16; 0x400]>,
    rgba: Vec<[u8; 4]>,
    /// How bright the colours without their top bit are, 0 to 31.
    brightness: u8,
    scroll: [u16; 2],
    slip: [u16; 1],
    /// The line that interrupts, once it was set.
    alarm: u16,
    tiles: Tiles,
    sprites: Tiles,
    characters: Tiles,
    objects: MotionObjects,
    raster: Raster,
    port: u16,
}

impl Board {
    /// Where `a` is in the RAM, if it is there.
    #[inline(always)]
    const fn ram_at(a: u32) -> Option<usize> {
        if a & 0x80_0000 == 0 {
            None
        } else if a & 0x2_0000 != 0 {
            if a & 0xC000 == 0xC000 { Some(WORK_RAM + ((a >> 1) as usize & 0x1FFF)) } else { None }
        } else {
            match a & 0x1_8000 {
                0 => Some((a >> 1) as usize & 0x3FFF),
                0x8000 => Some(ALPHA_RAM | (a >> 1) as usize & 0xFFF),
                _ => None,
            }
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a & 0xC0_0000 == 0 {
            return self.rom[(a >> 1) as usize & 0x3_FFFF];
        }
        if let Some(i) = Self::ram_at(a) { self.ram[i] } else { self.io_read(a, at) }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        if a & 0x2_0000 == 0 {
            return self.colors[(a >> 1) as usize & 0x3FF];
        }
        match a & 0xF800 {
            0x8800 => self.port,
            0x9000 => {
                let (command, _) = self.common.waiting(at);
                let (line, into) = self.common.beam(at);
                let visible = into < TIMING.width as u64 / 2;
                0x0FFF
                    | u16::from(!self.common.service) << 12
                    | u16::from(visible) << 13
                    | u16::from(line < TIMING.height as i32) << 14
                    | u16::from(!command) << 15
            }
            0x9800 => 0xFF00 | u16::from(self.common.answer(at)),
            0xA000..=0xB800 => {
                0xFF00 | u16::from(self.common.eeprom.read((a >> 1) as usize & 0x1FF))
            }
            _ => 0xFFFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if let Some(i) = Self::ram_at(a) {
            self.ram[i] = merge(self.ram[i], v, mask);
        } else if a & 0x80_0000 != 0 {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        if a & 0x2_0000 == 0 {
            let i = (a >> 1) as usize & 0x3FF;
            let new = merge(self.colors[i], v, mask);
            if new != self.colors[i] {
                self.draw_before(at, 1);
                self.colors[i] = new;
                self.light(i);
            }
            return;
        }
        if a & 0xE000 == 0xA000 {
            if low {
                self.common.eeprom.write((a >> 1) as usize & 0x1FF, v as u8);
            }
            return;
        }
        if a & 0xF800 != 0x8000 {
            return;
        }
        match (a >> 8 & 7, a >> 6 & 3) {
            (0, _) => self.common.kick(),
            (1, _) if low => self.common.command(v as u8, at),
            (3, 0) if low => {
                self.draw_before(at, 1);
                self.brightness = !v as u8 & 31;
                for i in 0..self.colors.len() {
                    self.light(i);
                }
            }
            (3, 1) => self.alarm = merge(self.alarm, v, mask),
            (3, 2) => {
                let new = merge(self.slip[0], v, mask);
                if new != self.slip[0] {
                    self.draw_before(at, 0);
                    self.slip[0] = new;
                }
            }
            (3, _) => self.common.irqs.clear(1),
            (4, _) => self.common.reset_sound(at),
            (5, _) => self.common.eeprom.unlock(),
            (n @ (6 | 7), _) => {
                let i = n as usize - 6;
                let new = merge(self.scroll[i], v, mask);
                if new != self.scroll[i] {
                    self.draw_before(at, 0);
                    self.scroll[i] = new;
                }
            }
            _ => {}
        }
    }

    /// Works out colour `i`.
    fn light(&mut self, i: usize) {
        let v = self.colors[i];
        let c = |s: u32| {
            let c = (u32::from(v >> s & 31) * 224) >> 5;
            let c = if c != 0 { c + 38 } else { 0 };
            (if v & 0x8000 == 0 { c * u32::from(self.brightness) / 31 } else { c }) as u8
        };
        self.rgba[i] = [c(10), c(5), c(0), 0xFF];
    }

    const fn quiet(&self, a: u32) -> bool {
        a & 0x82_C000 != 0x82_8000
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        a & 0xC0_0000 == 0 || Self::ram_at(a).is_some()
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"TOOB", 1);

    fn common(&mut self) -> &mut Common {
        &mut self.common
    }

    fn eeprom(&self) -> &[u8] {
        self.common.eeprom.data()
    }

    fn raster(&self) -> &Raster {
        &self.raster
    }

    fn raster_mut(&mut self) -> &mut Raster {
        &mut self.raster
    }

    fn input(&mut self, input: &FrameInput) {
        self.port = 0xFC00 | !(paddles(input, 1) | paddles(input, 0) << 4) & 0xFF;
        self.port |= 0x0300;
        for (p, bit) in [(0, 0x100), (1, 0x200)] {
            let throws = [(bit, ArcadePad::BTN1), (bit, ArcadePad::BTN3)];
            self.port = press(input, p, self.port, &throws);
        }
        self.common.coins(input, [0, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
        if y == i32::from(self.alarm & 0x1FF) {
            self.common.irqs.raise(1, at);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let (x, y_scroll) = (usize::from(self.scroll[0] >> 6), usize::from(self.scroll[1] >> 6));
        self.objects.scroll = (x as i32, y_scroll as i32 & 0x1FF);
        let objects = &self.ram[MOTION_RAM..MOTION_RAM + 0x400];
        self.objects.draw(objects, &self.slip, &self.sprites, (first, last));
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = (y as usize + y_scroll) & 0x1FF;
            let playfield = &self.ram[row >> 3 << 8..][..256];
            playfield_row(&mut line, &self.tiles, x, 0, |column| {
                let i = (column & 127) * 2;
                let (high, low) = (playfield[i], playfield[i + 1]);
                let ty = if low & 0x8000 != 0 { 7 - (row & 7) } else { row & 7 };
                Cell {
                    // One row of a tile counts as a tile here, for the mirrored ones.
                    tile: u32::from(low & 0x3FFF) * 8 + ty as u32,
                    // The priority stays above the colour until the objects are in.
                    color: ((high & 15) * 16) | ((high >> 4 & 3) << 12),
                    flip: low & 0x4000 != 0,
                }
            });
            let objects = self.objects.row(y as usize);
            if let Some(objects) = objects {
                for (p, &o) in line.iter_mut().zip(objects) {
                    // A playfield with a priority has its pens 8 to 15 in front.
                    if o != EMPTY && (*p >> 12 == 0 || *p & 8 == 0) {
                        *p = o;
                    }
                }
            }
            for p in &mut line {
                *p &= 0x3FF;
            }
            let characters = &self.ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            characters_row(&mut line, &self.characters, characters, y as usize & 7);
            self.raster.put(y, &line, &self.rgba);
        }
    }

    fn restart(&mut self) {}

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.colors.state(io);
        self.brightness.state(io);
        self.scroll.state(io);
        self.slip.state(io);
        self.alarm.state(io);
        if io.loading() {
            for i in 0..self.colors.len() {
                self.light(i);
            }
        }
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left and right stick", "up and down: one paddle each"),
            ("R1, R2 and L1, L2", "right and left paddle forward, back"),
            ("D-pad", "up, down: both paddles; left, right: turn"),
            ("A", "throw a can, start"),
            ("Select", "coin"),
        ]
    }
}

/// The characters' row `y` over `line`; some are mirrored.
fn characters_row(line: &mut [u16], tiles: &Tiles, row: &[u16], y: usize) {
    if row.iter().all(|v| v & 0x400 == 0) {
        alpha_row(line, tiles, y, |n| {
            (u32::from(row[n] & 0x3FF), 0x200 + (row[n] >> 12) * 4, false)
        });
        return;
    }
    for (out, &v) in line.as_chunks_mut::<8>().0.iter_mut().zip(row) {
        let src = tiles.row(u32::from(v & 0x3FF), y);
        for x in 0..8 {
            let pen = src[if v & 0x400 != 0 { 7 - x } else { x }];
            if pen != 0 {
                out[x] = 0x200 + (v >> 12) * 4 + u16::from(pen);
            }
        }
    }
}

/// Player `p`'s paddles, a bit for each switch that is closed: right and left forward, left and
/// right back.
fn paddles(input: &FrameInput, p: usize) -> u16 {
    let (mut forward, mut back) = treads::sticks(input, p);
    let pad = input.pads[p];
    let [l2, r2] = input.triggers[p];
    forward[0] |= pad.has(ArcadePad::BTN5);
    forward[1] |= pad.has(ArcadePad::BTN6);
    back[0] |= l2 >= PEDAL_DOWN;
    back[1] |= r2 >= PEDAL_DOWN;
    u16::from(forward[1])
        | u16::from(forward[0]) << 1
        | u16::from(back[0]) << 2
        | u16::from(back[1]) << 3
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut sprites = roms.require_region("sprites")?.to_vec();
    roms::repeat(&mut sprites, &[(0x8_0000, 0xC_0000, 0x4_0000), (0x18_0000, 0x1C_0000, 0x4_0000)]);
    // Both have the two high planes in the second half, two pixels of each plane pair a byte.
    let layout = |rom: &[u8], x, y, step, count| {
        let half = rom.len() / 2 * 8;
        Tiles::decode(rom, count, &Layout { planes: &[half, half + 4, 0, 4], x, y, step })
    };
    const X: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27];
    let rows: Vec<usize> = (0..16).map(|y| y * 32).collect();
    let tiles = roms.require_region("tiles")?;
    let sound = SoundBoard::new(Parts {
        kind: Kind::Jsa1,
        program: roms.require_region("jsa:cpu")?.to_vec(),
        pokey: true,
        speech: false,
        samples: Vec::new(),
        swapped: false,
        mono: false,
        level: 256,
    });
    let mut common = Common::new(TIMING, Some(sound), 2, 0x200, 8);
    common.encoded = true;
    let board = Board {
        common,
        rom: roms::program(roms, &[])?,
        ram: Box::new([0; 0x7000]),
        colors: Box::new([0; 0x400]),
        rgba: vec![[0, 0, 0, 0xFF]; 0x400],
        brightness: 31,
        scroll: [0; 2],
        slip: [0],
        alarm: 0x1FF,
        tiles: layout(tiles, &X[..8], &[0], 16, tiles.len() / 4),
        sprites: layout(&sprites, &X, &rows, 512, sprites.len() / 128),
        characters: Tiles::alpha(roms.require_region("chars")?),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
        port: 0xFFFF,
    };
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new_68010(), board)))
}
