//! Atari's Blasteroids board (1987): a 68000, a still playfield of wide tiles, motion objects on
//! a picture 640 pixels across, a RAM that says which of them is in front, and a JSA I sound
//! computer with the YM2151 alone. Each ship turns with a dial.
//!
//! Ported from MAME 0.289's `atari/blstroid.cpp` and `atari/atarigen.cpp` (BSD-3-Clause, Aaron
//! Giles).

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::blstroid_roms::BLSTROID;
use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::dial::{Dial, Feel};
use super::motion::{Config, EMPTY, Field, MotionObjects};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Layout, Tiles, rgb555};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_blstroid";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Blasteroids (68000 + 6502, YM2151)";

/// Two pixels to each cycle of the 68000.
const TIMING: Timing = Timing { width: 640, ..Timing::NTSC };
/// The cycle of a line where a halted 68000 goes on.
const RESUME: u64 = TIMING.line * 9 / 10;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "blstroid",
    description: "Blasteroids (rev 4)",
    year: "1987",
    players: 2,
    buttons: 4,
    analog: true,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), BLSTROID)];

const MOTION: Config = Config {
    count: 512,
    max: 512,
    slip_height: 0,
    palette: 0,
    space: (1024, 512),
    y: Field::new(0, 0xFF80),
    height: Field::new(0, 0x000F),
    code: Field::new(1, 0x3FFF),
    hflip: Field::new(1, 0x8000),
    vflip: Field::new(1, 0x4000),
    link: Field::new(2, 0x0FF8),
    x: Field::new(3, 0xFFC0),
    color: Field::new(3, 0x000F),
    ..Config::BASE
};

/// How the ship's dial answers. 256 steps turn the ship once: a full push does it in three
/// quarters of a second, and the mouse in the width of the picture.
const FEEL: Feel = Feel { full: 1456, least: 64, tap: 256, mouse: 256 };

/// The motion objects' place in the RAM at `$804000`, in words.
const MOTION_RAM: usize = 0x800;

struct Board {
    common: Common,
    rom: Vec<u16>,
    ram: Box<[u16; 0x2000]>,
    priority: Box<[u16; 0x100]>,
    colors: Colors,
    tiles: Tiles,
    sprites: Tiles,
    objects: MotionObjects,
    raster: Raster,
    /// The cycle to which the 68000 is halted.
    halt: u64,
    ports: [u16; 2],
    dials: [Dial; 2],
    turned: [u8; 2],
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a & 0x80_0000 == 0 {
            self.rom[(a >> 1) as usize & 0x1_FFFF]
        } else if a & 0x4000 != 0 {
            self.ram[(a >> 1) as usize & 0x1FFF]
        } else {
            self.io_read(a, at)
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 10 & 15 {
            5 => 0xFF00 | u16::from(self.common.answer(at)),
            6 if a & 2 == 0 => 0xFF00 | u16::from(self.turned[(a >> 2) as usize & 1]),
            7 => {
                let (command, _) = self.common.waiting(at);
                let (line, into) = self.common.beam(at);
                let p = (a >> 1) as usize & 1;
                self.ports[p] & !0x0030
                    | u16::from(into >= TIMING.width as u64 / 2) << 4
                    | u16::from(line >= TIMING.height as i32) << 5
                        & !(u16::from(command) << 6)
                        & !(u16::from(p == 0 && self.common.service) << 7)
            }
            8..=11 => self.colors.ram[(a >> 1) as usize & 0x1FF],
            12..=15 => 0xFF00 | u16::from(self.common.eeprom.read((a >> 1) as usize & 0x1FF)),
            _ => 0xFFFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a & 0x80_4000 == 0x80_4000 {
            let w = &mut self.ram[(a >> 1) as usize & 0x1FFF];
            *w = merge(*w, v, mask);
        } else if a & 0x80_0000 != 0 {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        match a >> 9 & 31 {
            0 => self.common.kick(),
            1 => self.common.irqs.clear(1),
            2 => self.common.irqs.clear(2),
            3 => self.common.eeprom.unlock(),
            4 => {
                let w = &mut self.priority[(a >> 1) as usize & 0xFF];
                *w = merge(*w, v, mask);
            }
            5 if low => self.common.command(v as u8, at),
            6 => self.common.reset_sound(at),
            7 => {
                // The 68000 waits for the next horizontal blank.
                let into = self.common.beam(at).1;
                let next = if into >= RESUME { RESUME + TIMING.line } else { RESUME };
                self.halt = at + next - into;
            }
            16..=23 => {
                let i = (a >> 1) as usize & 0x1FF;
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            24..=31 if low => self.common.eeprom.write((a >> 1) as usize & 0x1FF, v as u8),
            _ => {}
        }
    }

    #[inline(always)]
    const fn stall(&self, at: u64) -> u64 {
        self.halt.saturating_sub(at)
    }

    const fn quiet(&self, a: u32) -> bool {
        a & 0x80_4000 != 0x80_0000
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        a & 0x80_0000 == 0 || a & 0x4000 != 0
    }
}

bus!(Board, stall);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"BLST", 1);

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
        for p in 0..2 {
            self.ports[p] = press(
                input,
                p,
                0xFFFF,
                &[
                    (1, ArcadePad::BTN1),
                    (2, ArcadePad::BTN2),
                    (4, ArcadePad::BTN3),
                    (8, ArcadePad::BTN4),
                    (8, ArcadePad::START),
                ],
            );
            let turned = self.dials[p].turn(input, p, FEEL);
            self.turned[p] = self.turned[p].wrapping_add(turned as u8);
        }
        self.common.coins(input, [0, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.common.irqs.raise(2, at);
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let objects = &self.ram[MOTION_RAM..MOTION_RAM + 0x800];
        self.objects.draw(objects, &[], &self.sprites, (first, last));
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = &self.ram[y as usize >> 3 << 6..][..40];
            for (out, &v) in line.as_chunks_mut::<16>().0.iter_mut().zip(row) {
                let color = 0x100 + (v >> 13) * 16;
                let pixels = self.tiles.row(u32::from(v & 0x1FFF), y as usize & 7);
                for (pair, &p) in out.as_chunks_mut::<2>().0.iter_mut().zip(pixels) {
                    *pair = [color + u16::from(p); 2];
                }
            }
            if let Some(objects) = self.objects.row(y as usize) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o != EMPTY {
                        let at = (*p & 8) << 4 | *p & 0x70 | o >> 4 & 15;
                        if self.priority[usize::from(at)] & 1 != 0 {
                            *p = o;
                        }
                    }
                }
            }
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn restart(&mut self) {
        self.halt = 0;
    }

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.priority.state(io);
        self.colors.state(io);
        self.halt.state(io);
        self.dials.state(io);
        self.turned.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad, mouse", "turn the ship"),
            ("A", "fire"),
            ("B", "thrust"),
            ("X", "transform"),
            ("Y, Start", "start"),
            ("Select", "coin"),
        ]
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
    let sprites = roms.require_region("sprites")?;
    let half = sprites.len() / 2 * 8;
    // Four pixels from one half of the chips, then four from the other.
    let x: Vec<usize> =
        (0..4).flat_map(|n| [half + n * 8, half + n * 8 + 4, n * 8, n * 8 + 4]).collect();
    let y: Vec<usize> = (0..8).map(|y| y * 32).collect();
    let layout = Layout { planes: &[0, 1, 2, 3], x: &x, y: &y, step: 256 };
    let sound = SoundBoard::new(Parts {
        kind: Kind::Jsa1,
        program: roms.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: Vec::new(),
        swapped: false,
        mono: false,
        level: 256,
    });
    let board = Board {
        common: Common::new(TIMING, Some(sound), 4, 0x200, 180),
        rom: roms::program(roms, &[])?,
        ram: Box::new([0; 0x2000]),
        priority: Box::new([0; 0x100]),
        colors: Colors::new(0x200, rgb555),
        tiles: Tiles::packed4(roms.require_region("tiles")?),
        sprites: Tiles::decode(sprites, sprites.len() / 64, &layout),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
        halt: 0,
        ports: [0xFFFF; 2],
        dials: [Dial::default(), Dial::default()],
        turned: [0; 2],
    };
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new(), board)))
}
