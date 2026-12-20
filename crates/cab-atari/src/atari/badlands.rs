//! Bad Lands (1989): a 68000, a playfield without scrolling, 32 motion objects, and a sound
//! computer with a YM2151 alone.
//!
//! Ported from MAME 0.289's `atari/badlands.cpp` and `atari/badlands_v.cpp` (BSD-3-Clause, Aaron
//! Giles).

use cab_board::drive::{self, Drive, Shifter};
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::badlands_roms::BADLANDS;
use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge};
use super::dial::{Dial, Feel};
use super::motion::{Config, EMPTY, Field, MotionObjects, PRIORITY_SHIFT};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Cell, Tiles, irgb1555, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_badlands";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Bad Lands (68000 + 6502, YM2151)";

const TIMING: Timing = Timing::NTSC;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "badlands",
    description: "Bad Lands",
    year: "1989",
    players: 2,
    buttons: 2,
    analog: true,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), BADLANDS)];

const MOTION: Config = Config {
    count: 64,
    max: 64,
    linked: false,
    split: true,
    slip_height: 0,
    palette: 0x80,
    code: Field::new(0, 0x0FFF),
    y: Field::new(1, 0xFF80),
    height: Field::new(1, 0x000F),
    x: Field::new(3, 0xFF80),
    color: Field::new(3, 0x0007),
    priority: Field::new(3, 0x0008),
    ..Config::BASE
};

/// The motion objects' place in the RAM at `$FFE000`, in words.
const MOTION_RAM: usize = 0x800;

/// How a wheel answers.
const WHEEL: Feel = Feel { full: 1280, least: 64, tap: 256, mouse: 256 };

struct Board {
    common: Common,
    rom: Vec<u16>,
    ram: Box<[u16; 0x1000]>,
    colors: Colors,
    bank: u16,
    wheels: [Dial; 2],
    turned: [u8; 2],
    /// The pedals' counters, which go on while a pedal is up.
    pedals: [u8; 2],
    down: [bool; 2],
    fire: u16,
    tiles: Tiles,
    sprites: Tiles,
    objects: MotionObjects,
    raster: Raster,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a < 0x4_0000 {
            self.rom[(a >> 1) as usize]
        } else if a >= 0xFF_E000 {
            self.ram[(a >> 1) as usize & 0xFFF]
        } else {
            self.io_read(a, at)
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 12 {
            0xFC0 | 0xFC1 => {
                let (command, _) = self.common.waiting(at);
                0xFEFF | u16::from(command) << 8
            }
            0xFD0 | 0xFD1 => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF)),
            0xFE4 | 0xFE5 => {
                0xFF0F
                    | self.fire
                    | u16::from(self.common.vblank(at)) << 6
                    | u16::from(!self.common.service) << 7
            }
            0xFE6 => match a >> 1 & 0x7FF {
                n @ (0 | 1) => 0xFF00 | u16::from(self.turned[n as usize]),
                n @ (2 | 3) => u16::from(self.pedals[n as usize - 2]),
                _ => 0,
            },
            0xFEA | 0xFEB => u16::from(self.common.answer(at)) << 8,
            0xFFC if a & 0xFFF < 0x400 => {
                // Each colour is two bytes, at the upper halves of two words.
                let v = self.colors.ram[(a >> 2) as usize & 0xFF];
                if a & 2 == 0 { v & 0xFF00 } else { v << 8 }
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a >= 0xFF_E000 {
            let w = &mut self.ram[(a >> 1) as usize & 0xFFF];
            *w = merge(*w, v, mask);
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let (high, low) = (mask >> 8 != 0, mask & 0xFF != 0);
        match a >> 12 {
            0xFC0 | 0xFC1 => self.common.reset_sound(at),
            0xFD0 | 0xFD1 if low => {
                self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8);
            }
            0xFE0 | 0xFE1 => self.common.kick(),
            0xFE2 | 0xFE3 => self.common.irqs.clear(1),
            0xFE8 | 0xFE9 if high => self.common.command((v >> 8) as u8, at),
            0xFEC | 0xFED if low && v & 1 != self.bank => {
                self.draw_before(at, 0);
                self.bank = v & 1;
            }
            0xFEE | 0xFEF => self.common.eeprom.unlock(),
            0xFFC if high && a & 0xFFF < 0x400 => {
                let i = (a >> 2) as usize & 0xFF;
                let old = self.colors.ram[i];
                let new = if a & 2 == 0 { old & 0xFF | v & 0xFF00 } else { old & 0xFF00 | v >> 8 };
                if new != old {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a >= 0xFF_E000
    }

    #[inline(always)]
    const fn pure(&self, a: u32) -> bool {
        a < 0x4_0000 || a >= 0xFF_E000
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"BADL", 1);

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
        self.fire = 0x30;
        for p in 0..2 {
            let drive = Drive::read(input, p);
            let turn = self.wheels[p].turn(input, p, WHEEL);
            self.turned[p] = self.turned[p].wrapping_add(turn as u8);
            self.down[p] = drive.gas_on();
            let [x, y, b, _] = drive.extra;
            if x || y || b || input.pads[p].has(ArcadePad::START) {
                self.fire &= !(0x10 << p);
            }
        }
        self.common.coins(input, [1, 0]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            for (n, &down) in self.pedals.iter_mut().zip(&self.down) {
                *n = n.wrapping_sub(u8::from(!down));
            }
            self.common.irqs.raise(1, at);
        }
        if y & 63 == 0 && y < 240 {
            self.draw_to(y - 1);
            self.common.catch_up(at);
            if let Some(s) = &mut self.common.sound {
                s.raise_timed();
            }
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let ram = &self.ram;
        self.objects.draw(&ram[MOTION_RAM..MOTION_RAM + 0x100], &[], &self.sprites, (first, last));
        let bank = u32::from(self.bank) << 12;
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = &ram[y as usize >> 3 << 6..][..64];
            playfield_row(&mut line, &self.tiles, 0, y as usize & 7, |column| {
                let v = row[column];
                let more = if v & 0x1000 != 0 { bank } else { 0 };
                Cell { tile: u32::from(v & 0x1FFF) + more, color: (v >> 13) << 4, flip: false }
            });
            if let Some(objects) = self.objects.row(y as usize) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o != EMPTY && (o >> PRIORITY_SHIFT != 0 || *p & 8 == 0) {
                        *p = o & 0xFFF;
                    }
                }
            }
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn restart(&mut self) {
        self.pedals = [0x80; 2];
    }

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        for v in self.ram.iter_mut() {
            v.state(io);
        }
        self.colors.state(io);
        self.bank.state(io);
        self.wheels.state(io);
        self.turned.state(io);
        self.pedals.state(io);
        self.down.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        drive::hints(Shifter::None, false, &["fire, start"])
    }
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
        kind: Kind::BadLands,
        program: set.require_region("audiocpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: Vec::new(),
        swapped: false,
        mono: true,
        level: 256,
    });
    // Two pixels to a byte, inverted.
    let pixels = |region: &str| -> Result<Vec<u8>, String> {
        Ok(set.require_region(region)?.iter().flat_map(|b| [!b >> 4, !b & 15]).collect())
    };
    let board = Board {
        common: Common::new(TIMING, Some(sound), 2, 0x800, 180).idle_low(),
        rom: roms::program(set, &[])?,
        ram: Box::new([0; 0x1000]),
        colors: Colors::new(0x100, irgb1555),
        bank: 0,
        wheels: Default::default(),
        turned: [0; 2],
        pedals: [0x80; 2],
        down: [false; 2],
        fire: 0x30,
        tiles: Tiles::from_pixels(8, 8, 16, pixels("tiles")?),
        sprites: Tiles::from_pixels(16, 8, 16, pixels("sprites")?),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}
