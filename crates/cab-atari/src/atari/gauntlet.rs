//! Atari's Gauntlet board (1985): Gauntlet, Gauntlet II and Vindicators Part II.
//!
//! A 68010 at 7.16 MHz, a playfield of 64 by 64 tiles, motion objects linked in lists with a
//! start for every eight lines, a layer of characters, and a 6502 with a YM2151, a POKEY and a
//! TMS5220C. Four players have a joystick and two buttons each.
//!
//! Ported from MAME 0.289's `atari/gauntlet.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::gauntlet_roms::{GAUNT2, GAUNTLET, VINDCTR2};
use super::motion::{Config, EMPTY, Field, MotionObjects};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Cell, Tiles, alpha_row, irgb4444, playfield_row};
use super::treads;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};
use cab_board::slapstic::Slapstic;

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_gauntlet";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Gauntlet (68010 + 6502, YM2151, POKEY, TMS5220C)";

const TIMING: Timing = Timing::NTSC;
const WIDTH: usize = TIMING.width;

const fn set(
    shortname: &'static str,
    description: &'static str,
    year: &'static str,
    players: u8,
    buttons: u8,
    regions: &'static [cab_rom::RomRegionDesc],
) -> RomSetDesc {
    Title { shortname, description, year, players, buttons, analog: buttons == 4 }.on(
        DRIVER_ID,
        TIMING.screen(Orientation::Horizontal),
        regions,
    )
}

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    set("gauntlet", "Gauntlet (rev 14)", "1985", 4, 2, GAUNTLET),
    set("gaunt2", "Gauntlet II", "1986", 4, 2, GAUNT2),
    set("vindctr2", "Vindicators Part II (rev 3)", "1988", 2, 4, VINDCTR2),
];

const MOTION: Config = Config {
    split: true,
    slip_offset: 1,
    link: Field::new(3, 0x03FF),
    code: Field::new(0, 0x7FFF),
    color: Field::new(1, 0x000F),
    x: Field::new(1, 0xFF80),
    y: Field::new(2, 0xFF80),
    width: Field::new(2, 0x0038),
    height: Field::new(2, 0x0007),
    hflip: Field::new(2, 0x0040),
    ..Config::BASE
};

/// Where things are in the video RAM, in words.
const MOTION_RAM: usize = 0x1000;
const ALPHA_RAM: usize = 0x2800;
const Y_SCROLL: usize = 0x2FB7;
const SLIP_RAM: usize = 0x2FC0;
/// The 68010's own RAM is kept behind it.
const WORK_RAM: usize = 0x3000;
const RAM_WORDS: usize = 0x4000;

/// A Gauntlet board.
struct Board {
    common: Common,
    rom: Vec<u16>,
    slapstic: Slapstic,
    ram: Box<[u16; RAM_WORDS]>,
    colors: Colors,
    x_scroll: u16,
    tiles: Tiles,
    characters: Tiles,
    objects: MotionObjects,
    raster: Raster,
    /// Vindicators Part II: the playfield's colours start lower, and its bases' shadows are off.
    vindicators: bool,
    /// Each player's port, as the 68010 reads them.
    ports: [u16; 4],
}

/// What an address is.
enum Place {
    Rom(usize),
    Protected(usize),
    /// The board's own RAM or the video RAM, as [`Board::ram`] has them.
    Ram(usize),
    Eeprom(usize),
    Io(u32),
    Color(usize),
    XScroll,
    Nothing,
}

impl Board {
    #[inline(always)]
    fn place(a: u32) -> Place {
        let word = |m: u32| ((a & m) >> 1) as usize;
        if a & 0x50_0000 == 0 && a < 0x80_0000 {
            return if a & 0x7_8000 == 0x3_8000 {
                Place::Protected(word(0x1FFF))
            } else {
                Place::Rom(word(0x7_FFFF))
            };
        }
        match a & 0xD0_0000 {
            0x80_0000 => match a & 0x3000 {
                0x2000 => Place::Eeprom(word(0x3FF)),
                0x3000 => Place::Io(a & 0x17F),
                _ => Place::Ram(WORK_RAM | word(0x1FFF)),
            },
            0x90_0000 => match a & 0x3_0000 {
                0 if a & 0x7FFF < 0x6000 => Place::Ram(word(0x7FFF)),
                0x1_0000 => Place::Color(word(0x7FF)),
                0x3_0000 => Place::XScroll,
                _ => Place::Nothing,
            },
            _ => Place::Nothing,
        }
    }

    /// The chip that guards the protected ROM sees every address. The access that changes the bank
    /// still reads the old one.
    #[inline(always)]
    fn guard(&mut self, a: u32) {
        let inside = a & 0xD7_8000 == 0x3_8000;
        if inside || self.slapstic.listens() {
            self.slapstic.access(a >> 1, inside);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a & 0x10E {
            n @ (0 | 2 | 4 | 6) => self.ports[n as usize / 2],
            8 => {
                let (command, answer) = self.common.waiting(at);
                u16::from(!self.common.service) << 3
                    | u16::from(answer) << 4
                    | u16::from(command) << 5
                    | u16::from(!self.common.vblank(at)) << 6
            }
            0xE => 0xFF00 | u16::from(self.common.answer(at)),
            _ => 0xFFFF,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, at: u64) {
        match a & 0x170 {
            0x100 => self.common.kick(),
            0x120 if a & 0xE == 0xE => {
                self.common.catch_up(at);
                if let Some(s) = &mut self.common.sound {
                    s.set_running(v & 1 != 0);
                    if !s.answer_waits() {
                        self.common.irqs.clear(6);
                    }
                }
            }
            0x140 => self.common.irqs.clear(4),
            0x150 => self.common.eeprom.unlock(),
            0x170 => self.common.command(v as u8, at),
            _ => {}
        }
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        let v = self.fetch(a, at);
        self.guard(a);
        v
    }

    #[inline(always)]
    fn fetch(&mut self, a: u32, at: u64) -> u16 {
        match Self::place(a) {
            Place::Rom(i) => self.rom[i],
            Place::Protected(i) => self.rom[0x1_C000 | self.slapstic.bank() << 12 | i],
            Place::Ram(i) => self.ram[i],
            Place::Color(i) => self.colors.ram[i],
            Place::Eeprom(i) => 0xFF00 | u16::from(self.common.eeprom.read(i)),
            Place::Io(a) => self.io_read(a, at),
            Place::XScroll | Place::Nothing => 0xFFFF,
        }
    }

    /// Writes the bits of `v` that `mask` covers.
    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        self.guard(a);
        match Self::place(a) {
            Place::Ram(i) => {
                let new = merge(self.ram[i], v, mask);
                if i == Y_SCROLL && new != self.ram[i] {
                    self.draw_before(at, 0);
                }
                self.ram[i] = new;
            }
            Place::Color(i) => {
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            Place::XScroll => {
                let new = merge(self.x_scroll, v, mask);
                if new != self.x_scroll {
                    self.draw_before(at, 0);
                    self.x_scroll = new;
                }
            }
            Place::Eeprom(i) if mask & 0xFF != 0 => self.common.eeprom.write(i, v as u8),
            Place::Io(a) if mask & 0xFF != 0 || a & 0x170 != 0x170 => self.io_write(a, v, at),
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a & 0xD0_3000 != 0x80_3000
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        !self.slapstic.listens() && matches!(Self::place(a), Place::Rom(_) | Place::Ram(_))
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"GAUN", 1);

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
        let mut coins = 0xFF;
        for (p, pad) in input.pads.iter().enumerate() {
            if pad.has(ArcadePad::COIN) {
                coins &= !(8 >> p);
            }
        }
        if input.service_active {
            coins &= !0x80;
        }
        if let Some(s) = &mut self.common.sound {
            s.set_switches(coins);
        }
        self.ports = if self.vindicators { tanks(input) } else { heroes(input) };
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.common.irqs.raise(4, at);
        }
        if y & 63 == 32
            && let Some(s) = &mut self.common.sound
        {
            s.raise_timed();
        }
        // The motion objects are read as the beam comes to them.
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
    }

    /// Draws the lines up to `last` as the registers and the RAM stand.
    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let y_word = self.ram[Y_SCROLL];
        let y_scroll = i32::from(y_word >> 7);
        self.objects.scroll = (i32::from(self.x_scroll & 0x1FF), y_scroll);
        self.objects.draw(
            &self.ram[MOTION_RAM..MOTION_RAM + 0x1000],
            &self.ram[SLIP_RAM..SLIP_RAM + 0x40],
            &self.tiles,
            (first, last),
        );
        let bank = u32::from(y_word & 3) << 12;
        let base = if self.vindicators { 0x200 } else { 0x280 };
        let x_scroll = usize::from(self.x_scroll & 0x1FF);
        let mut line = [0u16; WIDTH];
        let ram = &self.ram;
        for y in first..=last {
            let row = (y + y_scroll) as usize & 0x1FF;
            playfield_row(&mut line, &self.tiles, x_scroll, row & 7, |column| {
                let v = ram[(column & 63) << 6 | row >> 3];
                Cell {
                    tile: (bank | u32::from(v & 0xFFF)) ^ 0x800,
                    color: base + ((v >> 12 & 7) << 4),
                    flip: v & 0x8000 != 0,
                }
            });
            if let Some(objects) = self.objects.row(y as usize) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o == EMPTY {
                        continue;
                    }
                    // Pen 1 is a shadow: it changes the playfield's colour.
                    if o & 0x0F != 1 {
                        *p = o;
                    } else if !self.vindicators || o & 0xF0 != 0 {
                        *p ^= 0x80;
                    }
                }
            }
            let characters = &ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                let color = (v >> 10 & 0x0F | v >> 9 & 0x20) << 2;
                (u32::from(v & 0x3FF), color, v & 0x8000 != 0)
            });
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn restart(&mut self) {
        self.slapstic.reset();
    }

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.slapstic.state(io);
        self.ram.state(io);
        self.colors.state(io);
        self.x_scroll.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        if self.vindicators {
            return treads::hints();
        }
        vec![
            ("Left stick, D-pad", "walk"),
            ("A", "shoot (stand and turn while held)"),
            ("B", "magic"),
            ("Select", "coin"),
            ("Start, B", "join the game"),
        ]
    }
}

/// Gauntlet's ports: each player's stick, fire, and magic, which starts the game too.
fn heroes(input: &FrameInput) -> [u16; 4] {
    std::array::from_fn(|p| {
        press(
            input,
            p,
            0xFFFF,
            &[
                (0x01, ArcadePad::BTN2),
                (0x01, ArcadePad::START),
                (0x02, ArcadePad::BTN1),
                (0x10, ArcadePad::RIGHT),
                (0x20, ArcadePad::LEFT),
                (0x40, ArcadePad::DOWN),
                (0x80, ArcadePad::UP),
            ],
        )
    })
}

/// Vindicators Part II's ports: a stick for each tread.
fn tanks(input: &FrameInput) -> [u16; 4] {
    let starts = press(input, 0, 0xFFFF, &[(1, ArcadePad::START)]);
    let starts = press(input, 1, starts, &[(2, ArcadePad::START)]);
    [!treads::read(input, 0).port(), !treads::read(input, 1).port(), starts, 0xFFFF]
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let (chip, swapped): (u8, &[usize]) = match roms.desc.shortname {
        "gaunt2" => (106, &[0, 0x4_0000, 0x5_0000]),
        "vindctr2" => (118, &[0, 0x4_0000, 0x5_0000, 0x6_0000, 0x7_0000]),
        _ => (104, &[0, 0x4_0000]),
    };
    let vindicators = chip == 118;
    let mut tiles = roms.require_region("spr_tiles")?.to_vec();
    if chip == 106 {
        // Four chips are half the size of the others.
        for at in [0x1_0000, 0x2_8000, 0x4_0000, 0x5_8000] {
            roms::repeat(&mut tiles, &[(at, at + 0x4000, 0x4000)]);
        }
    }
    if vindicators {
        // The address lines of the chip at 2J, and of no other, are crossed.
        let chip = tiles[0x8_8000..0x9_0000].to_vec();
        for (i, t) in tiles[0x8_8000..0x9_0000].iter_mut().enumerate() {
            *t = chip[i & 0x4000 | i << 11 & 0x3800 | i >> 3 & 0x07FF];
        }
    }
    for b in &mut tiles {
        *b = !*b;
    }
    let mut objects = MotionObjects::new(MOTION, TIMING.width, TIMING.height);
    objects.code_xor = 0x800;
    let sound = SoundBoard::new(Parts {
        kind: Kind::Gauntlet,
        program: roms.require_region("audiocpu")?.to_vec(),
        pokey: true,
        speech: true,
        samples: Vec::new(),
        swapped: true,
        mono: false,
        level: 256,
    });
    let board = Board {
        common: Common::new(TIMING, Some(sound), 6, 0x200, 8),
        rom: roms::program(roms, swapped)?,
        slapstic: Slapstic::new(chip),
        ram: Box::new([0; RAM_WORDS]),
        colors: Colors::new(0x400, irgb4444),
        x_scroll: 0,
        tiles: Tiles::planar4(&tiles),
        characters: Tiles::alpha(roms.require_region("chars")?),
        objects,
        raster: Raster::new(&TIMING),
        vindicators,
        ports: [0xFFFF; 4],
    };
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new_68010(), board)))
}
