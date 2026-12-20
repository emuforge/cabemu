//! Cyberball 2072 for two players (1989): a 68000, a playfield and characters of double width,
//! motion objects, and a JSA II. The cabinet with two monitors is in `cyberbal4`.
//!
//! Ported from MAME 0.289's `atari/cyberbal.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::cyberbal_roms::CYBERBAL2P;
use super::motion::{Config, EMPTY, Field, MotionObjects};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{
    CLEAR, Cell, Layout, Tiles, irgb1555, overlay_row, overlay_wide, playfield_row, widen,
};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_cyberbal2p";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Cyberball 2072 (68000 + 6502, YM2151, MSM6295)";

/// Two pixels to each cycle of the 68000.
pub(super) const TIMING: Timing = Timing { width: 672, ..Timing::NTSC };

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[RomSetDesc {
    parent: Some("cyberbal"),
    ..Title {
        shortname: "cyberbal2p",
        description: "Cyberball 2072 (2 player, rev 4)",
        year: "1989",
        players: 2,
        buttons: 1,
        analog: false,
    }
    .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), CYBERBAL2P)
}];

const MOTION: Config = Config {
    count: 256,
    max: 256,
    // One list for the picture, whose start is a register.
    slip_height: 1024,
    palette: 0x600,
    space: (1024, 512),
    link: Field::new(2, 0x07F8),
    code: Field::new(0, 0x7FFF),
    hflip: Field::new(0, 0x8000),
    color: Field::new(3, 0x000F),
    x: Field::new(3, 0xFFC0),
    y: Field::new(1, 0xFF80),
    height: Field::new(1, 0x000F),
    hold: Field::new(3, 0x0010),
    hold_next: true,
    ..Config::BASE
};

/// Where things are in the RAM at `$FF0000`, in words: the playfield first.
const ALPHA_RAM: usize = 0x1000;
const MOTION_RAM: usize = 0x1800;

/// What the characters' hidden columns set, every eight lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Registers {
    /// The playfield's bank of colours.
    colors: u16,
    /// Its scrolling: the column, and the line at the picture's top.
    scroll: [u16; 2],
    /// Where the motion objects' list starts.
    slip: u16,
}

impl Registers {
    /// Takes what `row`, a row of the characters, says at line `y`. A word with its lowest bit
    /// set says nothing.
    fn take(&mut self, row: &[u16], y: i32) {
        let word = |n: usize| (row[n] & 1 == 0).then_some(row[n]);
        if let Some(v) = word(50) {
            self.colors = v >> 1 & 7;
        }
        if let Some(v) = word(51) {
            self.scroll[0] = ((v >> 7) + 4) & 0x1FF;
        }
        if let Some(v) = word(52) {
            self.scroll[1] = (v >> 7).wrapping_sub(y as u16) & 0x1FF;
        }
        if let Some(v) = word(54) {
            self.slip = v;
        }
    }
}

impl Stateful for Registers {
    fn state(&mut self, io: &mut StateIo) {
        self.colors.state(io);
        self.scroll.state(io);
        self.slip.state(io);
    }
}

/// The tiles of a board.
pub(super) struct Graphics {
    pub field: Tiles,
    pub characters: Tiles,
    pub objects: Tiles,
}

/// One monitor's picture.
pub(super) struct Screen {
    /// Where its memory starts in the RAM, in words, and its colours in the palette.
    ram: usize,
    colors: u16,
    pub registers: Registers,
    objects: MotionObjects,
}

impl Screen {
    pub fn new(ram: usize, colors: u16, shift: i32) -> Self {
        let mut objects = MotionObjects::new(MOTION, TIMING.width, TIMING.height);
        objects.scroll = (shift, 0);
        Self { ram, colors, registers: Registers::default(), objects }
    }

    /// What its characters say at line `y`: a row of them speaks for the one after it, and the
    /// last for the first.
    pub fn steered(&self, ram: &[u16], y: i32) -> Registers {
        let row = (y as usize / 8 + 31) & 31;
        let mut new = self.registers;
        new.take(&ram[self.ram + ALPHA_RAM + row * 64..][..64], y);
        new
    }

    /// Draws its motion objects on the lines `lines`.
    pub fn prepare(&mut self, ram: &[u16], graphics: &Graphics, lines: (i32, i32)) {
        let from = self.ram + MOTION_RAM;
        let slip = [self.registers.slip];
        self.objects.draw(&ram[from..from + 0x400], &slip, &graphics.objects, lines);
    }

    /// Line `y`, once its motion objects are drawn.
    pub fn row(&self, line: &mut [u16], ram: &[u16], graphics: &Graphics, y: i32) {
        let ram = &ram[self.ram..];
        let [x, down] = self.registers.scroll.map(usize::from);
        let bank = self.registers.colors << 8;
        let mut half = [0u16; TIMING.width / 2];
        let row = (y as usize + down) & 0x1FF;
        playfield_row(&mut half, &graphics.field, x, row & 7, |column| {
            let v = ram[row >> 3 << 6 | column & 63];
            Cell {
                tile: u32::from(v & 0x1FFF),
                color: bank | (v >> 11 & 15) << 4,
                flip: v & 0x8000 != 0,
            }
        });
        widen(line, &half);
        if let Some(objects) = self.objects.row(y as usize) {
            for (p, &o) in line.iter_mut().zip(objects) {
                if o != EMPTY {
                    *p = o;
                }
            }
        }
        half.fill(CLEAR);
        let characters = &ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
        overlay_row(&mut half, &graphics.characters, 0, y as usize & 7, |n| {
            let v = characters[n];
            Cell {
                tile: u32::from(v & 0xFFF),
                color: 0x780 | (v >> 12 & 7) << 4,
                flip: v & 0x8000 != 0,
            }
        });
        overlay_wide(line, &half);
        if self.colors != 0 {
            for p in line {
                *p += self.colors;
            }
        }
    }
}

struct Board {
    common: Common,
    rom: Vec<u16>,
    ram: Box<[u16; 0x8000]>,
    colors: Colors,
    ports: [u16; 2],
    graphics: Graphics,
    screen: Screen,
    raster: Raster,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a < 0x8_0000 {
            self.rom[(a >> 1) as usize]
        } else if a >> 16 == 0xFF {
            self.ram[(a >> 1) as usize & 0x7FFF]
        } else {
            self.io_read(a, at)
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 12 {
            0xFC0 => self.ports[0],
            0xFC2 => self.ports[1],
            0xFC4 => {
                let (command, _) = self.common.waiting(at);
                0x1FFF
                    | u16::from(!command) << 13
                    | u16::from(self.common.vblank(at)) << 14
                    | u16::from(!self.common.service) << 15
            }
            0xFC6 => u16::from(self.common.answer(at)) << 8,
            0xFC8 => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF)),
            0xFCA => self.colors.ram[(a >> 1) as usize & 0x7FF],
            0xFE0 => {
                let (command, _) = self.common.waiting(at);
                if command { 0 } else { 0xFFFF }
            }
            // Nothing drives the rest.
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a >> 16 == 0xFF {
            let w = &mut self.ram[(a >> 1) as usize & 0x7FFF];
            *w = merge(*w, v, mask);
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match a >> 12 {
            0xFC8 if mask & 0xFF != 0 => {
                self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8);
            }
            0xFCA => {
                let i = (a >> 1) as usize & 0x7FF;
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            0xFD0 => self.common.eeprom.unlock(),
            0xFD2 => self.common.reset_sound(at),
            0xFD4 => self.common.kick(),
            0xFD6 => self.common.irqs.clear(1),
            0xFD8 if mask >> 8 != 0 => self.common.command((v >> 8) as u8, at),
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a >> 16 == 0xFF
    }

    #[inline(always)]
    const fn pure(&self, a: u32) -> bool {
        a < 0x8_0000 || a >> 16 == 0xFF
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"CYB2", 1);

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
        let bits = [
            (0x01, ArcadePad::UP),
            (0x02, ArcadePad::DOWN),
            (0x04, ArcadePad::RIGHT),
            (0x08, ArcadePad::LEFT),
            (0x20, ArcadePad::BTN1),
            (0x20, ArcadePad::START),
        ];
        self.ports = [press(input, 0, 0xFFFF, &bits), press(input, 1, 0xFFFF, &bits)];
        self.common.coins(input, [0, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.common.irqs.raise(1, at);
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
        if y & 7 == 0 {
            let new = self.screen.steered(&self.ram[..], y);
            if new != self.screen.registers {
                self.draw_to(y - 1);
                self.screen.registers = new;
            }
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some(lines) = self.raster.take(last) else { return };
        self.screen.prepare(&self.ram[..], &self.graphics, lines);
        let mut line = [0u16; TIMING.width];
        for y in lines.0..=lines.1 {
            self.screen.row(&mut line, &self.ram[..], &self.graphics, y);
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn restart(&mut self) {}

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        for v in self.ram.iter_mut() {
            v.state(io);
        }
        self.colors.state(io);
        self.screen.registers.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("D-pad", "run, choose a play"),
            ("A, Start", "throw, pass, start"),
            ("Select", "coin"),
        ]
    }
}

/// The motion objects' tiles: 16 by 8 pixels, two from each quarter of the ROMs in turn.
pub(super) fn object_tiles(rom: &[u8]) -> Tiles {
    let q = rom.len() / 4 * 8;
    let x: Vec<usize> = (0..16).map(|i| (3 - i / 2 % 4) * q + i / 8 * 8 + i % 2 * 4).collect();
    let layout =
        Layout { planes: &[0, 1, 2, 3], x: &x, y: &[0, 16, 32, 48, 64, 80, 96, 112], step: 128 };
    Tiles::decode(rom, rom.len() / 64, &layout)
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    set: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let sound = SoundBoard::new(Parts {
        kind: Kind::Jsa2,
        program: set.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: set.require_region("jsa:oki1")?.to_vec(),
        swapped: false,
        mono: true,
        level: 256,
    });
    let mut common = Common::new(TIMING, Some(sound), 3, 0x800, 180).idle_low();
    if let Some(kept) = set.region("eeprom") {
        common.eeprom.load(kept);
    }
    let board = Board {
        common,
        rom: roms::program(set, &[])?,
        ram: Box::new([0; 0x8000]),
        colors: Colors::new(0x800, irgb1555),
        ports: [0xFFFF; 2],
        graphics: Graphics {
            field: Tiles::packed4(set.require_region("tiles")?),
            characters: Tiles::packed4(set.require_region("chars")?),
            objects: object_tiles(set.require_region("sprites")?),
        },
        screen: Screen::new(0, 0, 5),
        raster: Raster::new(&TIMING),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_whose_lowest_bit_is_set_leaves_its_register() {
        let mut row = [1u16; 64];
        let mut r = Registers::default();
        r.take(&row, 8);
        assert_eq!(r, Registers::default());
        row[50] = 5 << 1;
        row[51] = 10 << 7;
        row[52] = 20 << 7;
        row[54] = 0x28;
        r.take(&row, 8);
        assert_eq!(r, Registers { colors: 5, scroll: [14, 12], slip: 0x28 });
    }
}
