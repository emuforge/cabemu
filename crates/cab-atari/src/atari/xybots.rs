//! Atari's Xybots board (1987): a 68000, a playfield and characters that stand still, 64 motion
//! objects with priorities, a slapstic and a JSA I sound computer with the YM2151 alone.
//!
//! Ported from MAME 0.289's `atari/xybots.cpp` (BSD-3-Clause, Aaron Giles).

use cab_board::drive::PEDAL_DOWN;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::motion::{Config, EMPTY, Field, MotionObjects, PRIORITY_SHIFT};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Cell, Tiles, alpha_row, irgb4444, playfield_row};
use super::xybots_roms::XYBOTS;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};
use cab_board::slapstic::Slapstic;

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_xybots";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Xybots (68000 + 6502, YM2151)";

const TIMING: Timing = Timing::NTSC;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "xybots",
    description: "Xybots (rev 2)",
    year: "1987",
    players: 2,
    buttons: 3,
    analog: false,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), XYBOTS)];

const MOTION: Config = Config {
    count: 64,
    max: 64,
    linked: false,
    slip_height: 0,
    code: Field::new(0, 0x3FFF),
    hflip: Field::new(0, 0x8000),
    priority: Field::new(1, 0x000F),
    y: Field::new(2, 0xFF80),
    height: Field::new(2, 0x0007),
    x: Field::new(3, 0xFF80),
    color: Field::new(3, 0x000F),
    ..Config::BASE
};

/// Where things are in the RAM at `$800000`, in words.
const MOTION_RAM: usize = 0x1700;
const PLAYFIELD_RAM: usize = 0x1800;

struct Board {
    common: Common,
    rom: Vec<u16>,
    slapstic: Slapstic,
    ram: Box<[u16; 0x2000]>,
    colors: Colors,
    tiles: Tiles,
    sprites: Tiles,
    characters: Tiles,
    objects: MotionObjects,
    raster: Raster,
    port: u16,
    /// The bit that stands for 256H: each read finds it changed.
    beam: bool,
}

impl Board {
    /// The chip that guards the protected ROM sees every address. The access that changes the bank
    /// still reads the old one.
    #[inline(always)]
    fn guard(&mut self, a: u32) {
        let inside = a & 0x83_8000 == 0x8000;
        if inside || self.slapstic.listens() {
            self.slapstic.access(a >> 1, inside);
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
        if a & 0x80_0000 == 0 {
            let i = (a >> 1) as usize & 0x1_FFFF;
            return if i & 0x1_C000 == 0x4000 {
                self.rom[0x4000 | self.slapstic.bank() << 12 | i & 0xFFF]
            } else {
                self.rom[i]
            };
        }
        if a & 0x4000 == 0 {
            return self.ram[(a >> 1) as usize & 0x1FFF];
        }
        self.io_read(a & 0x7FFF, at)
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 8 {
            0x40..=0x4F => self.colors.ram[(a >> 1) as usize & 0x3FF],
            0x50..=0x5F => 0xFF00 | u16::from(self.common.eeprom.read((a >> 1) as usize & 0x1FF)),
            0x60 => 0xFF00 | u16::from(self.common.answer(at)),
            0x61 => self.port,
            0x62 => {
                let (command, _) = self.common.waiting(at);
                self.beam = !self.beam;
                0xF0FF
                    | u16::from(!self.common.service) << 8
                    | u16::from(!command) << 9
                    | u16::from(self.beam) << 10
                    | u16::from(self.common.vblank(at)) << 11
            }
            _ => 0xFFFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        self.guard(a);
        if a & 0x80_4000 == 0x80_0000 {
            let w = &mut self.ram[(a >> 1) as usize & 0x1FFF];
            *w = merge(*w, v, mask);
        } else if a & 0x80_0000 != 0 {
            self.io_write(a & 0x7FFF, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match a >> 8 {
            0x40..=0x4F => {
                let i = (a >> 1) as usize & 0x3FF;
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            0x50..=0x5F if mask & 0xFF != 0 => {
                self.common.eeprom.write((a >> 1) as usize & 0x1FF, v as u8);
            }
            0x68 => self.common.eeprom.unlock(),
            0x69 if mask & 0xFF != 0 => self.common.command(v as u8, at),
            0x6A => self.common.kick(),
            0x6B => self.common.irqs.clear(1),
            0x6E => self.common.reset_sound(at),
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a & 0x80_6000 != 0x80_6000
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        !self.slapstic.listens()
            && if a & 0x80_0000 == 0 { a & 0x3_8000 != 0x8000 } else { a & 0x4000 == 0 }
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"XYBO", 1);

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
        let player = |p: usize, port: u16| {
            let port = press(
                input,
                p,
                port,
                &[
                    (0x01, ArcadePad::START),
                    (0x02, ArcadePad::BTN1),
                    (0x04, ArcadePad::BTN3),
                    (0x04, ArcadePad::BTN6),
                    (0x08, ArcadePad::BTN2),
                    (0x08, ArcadePad::BTN5),
                    (0x10, ArcadePad::RIGHT),
                    (0x20, ArcadePad::LEFT),
                    (0x40, ArcadePad::DOWN),
                    (0x80, ArcadePad::UP),
                ],
            );
            let [left, right] = input.triggers[p];
            port & !(u16::from(left >= PEDAL_DOWN) << 3) & !(u16::from(right >= PEDAL_DOWN) << 2)
        };
        self.port = player(0, 0xFF) << 8 | player(1, 0xFF);
        self.common.coins(input, [1, 0]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.common.irqs.raise(1, at);
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let objects = &self.ram[MOTION_RAM..MOTION_RAM + 0x100];
        self.objects.draw(objects, &[], &self.sprites, (first, last));
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = y as usize;
            let start = row >> 3 << 6;
            let playfield = &self.ram[PLAYFIELD_RAM + start..][..64];
            playfield_row(&mut line, &self.tiles, 0, row & 7, |column| {
                let v = playfield[column & 63];
                Cell {
                    tile: u32::from(v & 0x1FFF),
                    color: 0x200 + (v >> 11 & 15) * 16,
                    flip: v & 0x8000 != 0,
                }
            });
            if let Some(objects) = self.objects.row(row) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o != EMPTY {
                        *p = over(*p, o);
                    }
                }
            }
            let characters = &self.ram[start..][..64];
            alpha_row(&mut line, &self.characters, row & 7, |n| {
                let v = characters[n];
                (u32::from(v & 0x3FF), (v >> 12 & 7) << 2, v & 0x8000 != 0)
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
        self.beam.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "walk"),
            ("A", "shoot"),
            ("L1, R1 (or L2, R2; B, X)", "turn left, right"),
            ("Select", "coin"),
            ("Start", "start"),
        ]
    }
}

/// What is seen of the playfield's `p` and the motion object's `o`: the playfield's colour number
/// is its priority.
#[inline]
fn over(p: u16, o: u16) -> u16 {
    let priority = o >> PRIORITY_SHIFT ^ 15;
    let depth = p >> 4 & 15;
    let pen = o & 0x0FFF;
    if o & 0x0F > 1 {
        if priority > depth {
            p
        } else if o & 0x80 != 0 {
            pen ^ 0x2F0
        } else {
            pen
        }
    } else if priority < depth {
        pen
    } else {
        p
    }
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut tiles = roms.require_region("tiles")?.to_vec();
    roms::repeat(&mut tiles, &[(0, 0x8000, 0x8000)]);
    let sound = SoundBoard::new(Parts {
        kind: Kind::Jsa1,
        program: roms.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: Vec::new(),
        swapped: true,
        mono: false,
        level: 256,
    });
    let board = Board {
        common: Common::new(TIMING, Some(sound), 2, 0x200, 180),
        rom: roms::program(roms, &[])?,
        slapstic: Slapstic::new(107),
        ram: Box::new([0; 0x2000]),
        colors: Colors::new(0x400, irgb4444),
        tiles: Tiles::packed4(&tiles),
        sprites: Tiles::packed4(roms.require_region("sprites")?),
        characters: Tiles::alpha(roms.require_region("chars")?),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
        port: 0xFFFF,
        beam: false,
    };
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new(), board)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_motion_object_is_seen_where_its_priority_beats_the_playfields_colour() {
        // Priority 15 counts as 0: in front of everything.
        assert_eq!(over(0x200, 0xF132), 0x132);
        assert_eq!(over(0x250, 0x9132), 0x250);
        assert_eq!(over(0x260, 0x9132), 0x132);
        // Pen 1 needs more than a tie, and the upper colours are the playfield's.
        assert_eq!(over(0x260, 0x9131), 0x260);
        assert_eq!(over(0x260, 0x9182), 0x182 ^ 0x2F0);
    }
}
