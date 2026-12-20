//! Atari's Klax board (1990): a 68000, a playfield of characters, motion objects, and an MSM6295
//! that the 68000 plays itself.
//!
//! Ported from MAME 0.289's `atari/klax.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::klax_roms::KLAX;
use super::motion::{Config, EMPTY, Field, MotionObjects};
use super::roms::{self, Title};
use super::sound::Voice;
use super::tiles::{Cell, Tiles, irgb1555, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_klax";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Klax (68000, MSM6295)";

const TIMING: Timing = Timing::NTSC;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "klax",
    description: "Klax (version 6)",
    year: "1990",
    players: 2,
    buttons: 1,
    analog: false,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), KLAX)];

const MOTION: Config = Config {
    count: 256,
    palette: 0,
    link: Field::new(0, 0x00FF),
    code: Field::new(1, 0x0FFF),
    color: Field::new(2, 0x000F),
    x: Field::new(2, 0xFF80),
    y: Field::new(3, 0xFF80),
    width: Field::new(3, 0x0070),
    height: Field::new(3, 0x0007),
    hflip: Field::new(3, 0x0008),
    ..Config::BASE
};

/// Where things are in the RAM at `$3F0000`, in words.
const SLIP_RAM: usize = 0x7C0;
const COLOR_RAM: usize = 0x800;
const MOTION_RAM: usize = 0x1000;

struct Board {
    common: Common,
    rom: Vec<u16>,
    ram: Box<[u16; 0x2000]>,
    colors: Colors,
    tiles: Tiles,
    sprites: Tiles,
    objects: MotionObjects,
    raster: Raster,
    voice: Voice,
    ports: [u16; 2],
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 16 {
            0x00..=0x03 => self.rom[(a >> 1) as usize],
            0x3F if a & 0xC000 == 0 => self.ram[(a >> 1) as usize & 0x1FFF],
            _ => self.io_read(a, at),
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 16 {
            0x0E if a & 0xF000 == 0 => {
                u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF))
            }
            0x26 if a & 2 == 0 => self.ports[0] | u16::from(self.common.vblank(at)) << 11,
            0x26 => self.ports[1] & !(u16::from(self.common.service) << 11),
            0x27 => u16::from(self.voice.status(at)),
            0x3E => {
                // The colour RAM is a byte wide.
                let i = (a >> 1) as usize & 0x3FF;
                let word = self.colors.ram[i >> 1];
                if i & 1 == 0 { word & 0xFF00 } else { word << 8 }
            }
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a >> 16 == 0x3F && a & 0xC000 == 0 {
            let w = &mut self.ram[(a >> 1) as usize & 0x1FFF];
            *w = merge(*w, v, mask);
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match a >> 16 {
            0x0E if mask & 0xFF != 0 => {
                self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8);
            }
            0x1F => self.common.eeprom.unlock(),
            0x27 if mask & 0xFF != 0 => self.voice.write(v as u8, at),
            0x2E => self.common.kick(),
            0x36 => self.common.irqs.clear(4),
            0x3E if mask & 0xFF00 != 0 => {
                let i = (a >> 1) as usize & 0x3FF;
                let old = self.colors.ram[i >> 1];
                let new = if i & 1 == 0 { old & 0xFF | v & 0xFF00 } else { old & 0xFF00 | v >> 8 };
                if new != old {
                    self.draw_before(at, 1);
                    self.colors.set(i >> 1, new);
                }
            }
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a >> 16 != 0x36
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        a < 0x4_0000 || a & 0xFF_C000 == 0x3F_0000
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"KLAX", 1);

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
        self.ports = std::array::from_fn(|p| {
            let switches = [
                (0x0100, ArcadePad::BTN1),
                (0x0100, ArcadePad::START),
                (0x1000, ArcadePad::RIGHT),
                (0x2000, ArcadePad::LEFT),
                (0x4000, ArcadePad::DOWN),
                (0x8000, ArcadePad::UP),
            ];
            press(input, p, 0xFFFF, &switches)
        });
        self.ports[0] = press(input, 0, self.ports[0] & !0x0800, &[(1, ArcadePad::COIN)]);
        self.ports[0] = press(input, 1, self.ports[0], &[(2, ArcadePad::COIN)]);
    }

    fn line(&mut self, y: i32, at: u64) {
        // The vertical blank's interrupt, and one every 64 lines from the picture's top.
        if y == TIMING.height as i32 || (y & 63 == 0 && y < TIMING.height as i32) {
            self.common.irqs.raise(4, at);
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        self.objects.draw(
            &self.ram[MOTION_RAM..MOTION_RAM + 0x400],
            &self.ram[SLIP_RAM..SLIP_RAM + 0x40],
            &self.sprites,
            (first, last),
        );
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = y as usize;
            let (ram, colors) = self.ram.split_at(COLOR_RAM);
            playfield_row(&mut line, &self.tiles, 0, row & 7, |column| {
                let i = column << 5 | row >> 3;
                let v = ram[i];
                Cell {
                    tile: u32::from(v & 0x1FFF),
                    color: 0x100 + (colors[i] >> 8 & 15) * 16,
                    flip: v & 0x8000 != 0,
                }
            });
            if let Some(objects) = self.objects.row(row) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    // The playfield's last colour is in front.
                    if o != EMPTY && *p & 0xF0 != 0xF0 {
                        *p = o;
                    }
                }
            }
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn end_sound(&mut self, at: u64, mixer: &mut AudioMixer, render: bool) {
        self.voice.end_frame(at, mixer, render);
    }

    fn restart(&mut self) {
        self.voice.reset();
    }

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.colors.state(io);
        self.voice.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick, D-pad", "move the paddle, down speeds a tile up, up throws one back"),
            ("A", "flip the top tile onto the pile"),
            ("Select", "coin"),
            ("Start, A", "start"),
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
    let board = Board {
        common: Common::new(TIMING, None, 0, 0x800, 180).idle_low(),
        rom: roms::program(roms, &[])?,
        ram: Box::new([0; 0x2000]),
        colors: Colors::new(0x200, irgb1555),
        tiles: Tiles::packed4(roms.require_region("tiles")?),
        sprites: Tiles::packed4(roms.require_region("sprites")?),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
        // A sixteenth of the crystal: an eighth of the 68000's clock.
        voice: Voice::new(roms.require_region("oki")?.to_vec(), 8, true, 256),
        ports: [0xFFFF; 2],
    };
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new(), board)))
}
