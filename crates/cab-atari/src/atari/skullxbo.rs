//! Skull & Crossbones (1989): a 68000, a playfield and characters of double width, motion objects
//! of 32 colours with shadows, and a JSA II.
//!
//! Ported from MAME 0.289's `atari/skullxbo.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::motion::{Config, EMPTY, Field, MotionObjects, PRIORITY_SHIFT};
use super::roms::{self, Title};
use super::skullxbo_roms::SKULLXBO;
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{
    CLEAR, Cell, Layout, Tiles, alpha_row, irgb1555, overlay_wide, playfield_row, widen,
};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_skullxbo";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Skull & Crossbones (68000 + 6502, YM2151, MSM6295)";

/// Two pixels to each cycle of the 68000.
const TIMING: Timing = Timing { width: 672, ..Timing::NTSC };
/// The cycle of a line where a halted 68000 goes on, and where the line interrupt comes.
const BLANK: u64 = TIMING.line * 9 / 10;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "skullxbo",
    description: "Skull & Crossbones (rev 5)",
    year: "1989",
    players: 2,
    buttons: 2,
    analog: false,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), SKULLXBO)];

const MOTION: Config = Config {
    count: 256,
    max: 256,
    palette: 0,
    space: (1024, 512),
    link: Field::new(0, 0x00FF),
    code: Field::new(1, 0x7FFF),
    color: Field::new(2, 0x000F),
    x: Field::new(2, 0xFFC0),
    y: Field::new(3, 0xFF80),
    width: Field::new(3, 0x0070),
    height: Field::new(3, 0x000F),
    hflip: Field::new(1, 0x8000),
    priority: Field::new(2, 0x0030),
    ..Config::BASE
};

/// Where things are in the RAM at `$FF8000`, in words: the playfield first.
const FIELD_COLORS: usize = 0x1000;
const ALPHA_RAM: usize = 0x2000;
const SLIP_RAM: usize = 0x27C0;
const MOTION_RAM: usize = 0x2800;

struct Board {
    common: Common,
    rom: Vec<u16>,
    ram: Box<[u16; 0x4000]>,
    colors: Colors,
    /// The colours that a write to the playfield stores, once there are any.
    latch: Option<u8>,
    /// The scroll registers, and the playfield's line at the picture's top.
    scroll: [u16; 2],
    top: u16,
    /// The line whose blank interrupts.
    interrupt: Option<i32>,
    halt: u64,
    ports: [u16; 2],
    tiles: Tiles,
    characters: Tiles,
    sprites: Tiles,
    objects: MotionObjects,
    raster: Raster,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a < 0x8_0000 {
            self.rom[(a >> 1) as usize]
        } else if a >= 0xFF_8000 {
            self.ram[(a >> 1) as usize & 0x3FFF]
        } else {
            self.io_read(a, at)
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a {
            0xFF_2000..=0xFF_2FFF => self.colors.ram[(a >> 1) as usize & 0x7FF],
            0xFF_5000 => u16::from(self.common.answer(at)),
            0xFF_5800 => self.ports[0],
            0xFF_5802 => {
                let (command, _) = self.common.waiting(at);
                let (line, into) = self.common.beam(at);
                self.ports[1] & 0xFF00
                    | 0x0F
                    | u16::from(into >= TIMING.width as u64 / 2) << 4
                    | u16::from(line >= TIMING.height as i32) << 5
                    | u16::from(!command) << 6
                    | u16::from(!self.common.service) << 7
            }
            0xFF_6000..=0xFF_6FFF => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF)),
            // Nothing drives the rest.
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a >= 0xFF_8000 {
            let i = (a >> 1) as usize & 0x3FFF;
            self.ram[i] = merge(self.ram[i], v, mask);
            if i < FIELD_COLORS
                && let Some(color) = self.latch
            {
                let c = &mut self.ram[FIELD_COLORS + i];
                *c = *c & 0xFF00 | u16::from(color);
            }
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        match a {
            0xFF_0000..=0xFF_07FF => {
                self.draw_before(at, 0);
                self.objects.bank = (a >> 10) as usize & 1;
            }
            0xFF_0800..=0xFF_0BFF => {
                // The 68000 waits for the next horizontal blank.
                let into = self.common.beam(at).1;
                let next = if into >= BLANK { BLANK + TIMING.line } else { BLANK };
                self.halt = at + next - into;
            }
            0xFF_0C00..=0xFF_0FFF => self.common.eeprom.unlock(),
            0xFF_1000..=0xFF_13FF => self.common.irqs.clear(2),
            0xFF_1400..=0xFF_17FF if low => self.common.command(v as u8, at),
            0xFF_1800..=0xFF_1BFF => self.common.reset_sound(at),
            0xFF_1C00..=0xFF_1FFF => match a >> 7 & 3 {
                0 => self.latch = Some(v as u8),
                1 => {
                    let new = merge(self.scroll[0], v, mask);
                    if new != self.scroll[0] {
                        self.draw_before(at, 0);
                        self.scroll[0] = new;
                    }
                }
                2 => self.common.irqs.clear(1),
                _ => self.common.kick(),
            },
            0xFF_2000..=0xFF_2FFF => {
                let i = (a >> 1) as usize & 0x7FF;
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            0xFF_4000..=0xFF_47FF => {
                let new = merge(self.scroll[1], v, mask);
                if new != self.scroll[1] {
                    self.draw_before(at, 0);
                }
                self.scroll[1] = new;
                // The counter takes it at once.
                let line = self.common.line(at);
                let passed = if line >= TIMING.height as i32 { 0 } else { line as u16 };
                self.top = (new >> 7).wrapping_sub(passed) & 0x1FF;
            }
            0xFF_6000..=0xFF_6FFF if low => {
                self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8);
            }
            _ => {}
        }
    }

    #[inline(always)]
    const fn stall(&self, at: u64) -> u64 {
        self.halt.saturating_sub(at)
    }

    const fn quiet(&self, a: u32) -> bool {
        a >= 0xFF_8000
    }

    #[inline(always)]
    const fn pure(&self, a: u32) -> bool {
        a < 0x8_0000 || a >= 0xFF_8000
    }
}

bus!(Board, stall);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"SKUL", 1);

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
            (0x0100, ArcadePad::BTN1),
            (0x0100, ArcadePad::START),
            (0x0200, ArcadePad::BTN2),
            (0x1000, ArcadePad::RIGHT),
            (0x2000, ArcadePad::LEFT),
            (0x4000, ArcadePad::DOWN),
            (0x8000, ArcadePad::UP),
        ];
        self.ports = [press(input, 0, 0xFFFF, &bits), press(input, 1, 0xFFFF, &bits)];
        self.common.coins(input, [0, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.common.irqs.raise(2, at);
        }
        if self.interrupt == Some(y) {
            self.interrupt = None;
            self.common.irqs.raise(1, at + BLANK);
        }
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
        if y & 7 != 0 || y >= 248 {
            return;
        }
        // The characters' hidden columns: the first one's top bit asks for an interrupt six lines
        // on, and each may set the vertical scroll.
        let row = y as usize / 8 * 64;
        if self.ram[ALPHA_RAM + row + 42] & 0x8000 != 0 {
            self.interrupt = Some(y + 6);
        }
        if y == 0 {
            self.top = self.scroll[1] >> 7;
        }
        for column in 42..64 {
            let v = self.ram[ALPHA_RAM + row + column];
            if v & 15 == 13 {
                self.draw_to(y - 1);
                self.top = (v >> 7).wrapping_sub(y as u16) & 0x1FF;
                self.scroll[1] = v;
            }
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let x = usize::from(self.scroll[0] >> 7);
        self.objects.scroll = (x as i32 * 2, i32::from(self.top));
        self.objects.draw(
            &self.ram[MOTION_RAM..MOTION_RAM + 0x800],
            &self.ram[SLIP_RAM..SLIP_RAM + 0x40],
            &self.sprites,
            (first, last),
        );
        let ram = &self.ram;
        let mut half = [0u16; TIMING.width / 2];
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = (y as usize + usize::from(self.top)) & 0x1FF;
            playfield_row(&mut half, &self.tiles, x, row & 7, |column| {
                let i = (column & 63) << 6 | row >> 3;
                Cell {
                    tile: u32::from(ram[i] & 0x7FFF),
                    color: 0x200 | (ram[FIELD_COLORS + i] & 15) << 4,
                    flip: ram[i] & 0x8000 != 0,
                }
            });
            widen(&mut line, &half);
            if let Some(objects) = self.objects.row(y as usize) {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o != EMPTY {
                        *p = over(*p, o);
                    }
                }
            }
            half.fill(CLEAR);
            let characters = &ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut half, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                (u32::from((v ^ 0x400) & 0x7FF), 0x300 | (v >> 11 & 15) << 2, v & 0x8000 != 0)
            });
            overlay_wide(&mut line, &half);
            self.raster.put(y, &line, &self.colors.rgba);
        }
    }

    fn restart(&mut self) {
        self.halt = 0;
        self.interrupt = None;
        self.latch = None;
    }

    fn clear(&mut self) {
        self.ram.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        for v in self.ram.iter_mut() {
            v.state(io);
        }
        self.colors.state(io);
        self.latch.state(io);
        self.scroll.state(io);
        self.top.state(io);
        self.interrupt.state(io);
        self.halt.state(io);
        let mut bank = self.objects.bank as u8;
        bank.state(io);
        self.objects.bank = usize::from(bank & 1);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("D-pad", "move"),
            ("A, Start", "attack, start"),
            ("B", "turn, jump"),
            ("Select", "coin"),
        ]
    }
}

/// What is seen of playfield pen `p` under pen `o` of a motion object, as the board's logic
/// chips decide. Pen 1 is a shadow: it chooses the upper half of the colours.
#[inline(always)]
fn over(p: u16, o: u16) -> u16 {
    let front = p & 8 == 0
        || match o >> PRIORITY_SHIFT & 3 {
            0 => p & 0xC8 != 0xC8,
            1 => p & 0x80 == 0,
            _ => p & 0xC0 == 0,
        };
    match (front, o & 0x1F) {
        (false, _) => p,
        (true, 1) => p | 0x400,
        _ => o & 0xFFF,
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
        kind: Kind::Jsa2,
        program: set.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: set.require_region("jsa:oki1")?.to_vec(),
        swapped: false,
        mono: true,
        level: 205,
    });
    let field: Vec<u8> = set.require_region("playfield")?.iter().map(|b| !b).collect();
    let chars = set.require_region("chars")?;
    let characters = Layout {
        planes: &[0, 1],
        x: &[0, 2, 4, 6, 8, 10, 12, 14],
        y: &[0, 16, 32, 48, 64, 80, 96, 112],
        step: 128,
    };
    let sprites = set.require_region("sprites")?;
    let fifth = sprites.len() / 5 * 8;
    let x: Vec<usize> = (0..16).collect();
    let objects = Layout {
        planes: &[fifth * 4, fifth * 3, fifth * 2, fifth, 0],
        x: &x,
        y: &[0, 16, 32, 48, 64, 80, 96, 112],
        step: 128,
    };
    let board = Board {
        common: Common::new(TIMING, Some(sound), 4, 0x800, 180).idle_low(),
        rom: roms::program(set, &[])?,
        ram: Box::new([0; 0x4000]),
        colors: Colors::new(0x800, irgb1555),
        latch: None,
        scroll: [0; 2],
        top: 0,
        interrupt: None,
        halt: 0,
        ports: [0xFFFF; 2],
        tiles: Tiles::halves4(&field),
        characters: Tiles::decode(chars, chars.len() / 16, &characters),
        sprites: Tiles::decode(sprites, sprites.len() / 80, &objects),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_goes_behind_the_upper_pens_of_some_colours() {
        let object = |priority: u16, pen: u16| priority << PRIORITY_SHIFT | 0x40 | pen;
        assert_eq!(over(0x2C7, object(2, 5)), 0x45, "lower pens are never in front");
        assert_eq!(over(0x2B8, object(0, 5)), 0x45);
        assert_eq!(over(0x2C8, object(0, 5)), 0x2C8);
        assert_eq!(over(0x288, object(1, 5)), 0x288);
        assert_eq!(over(0x248, object(2, 5)), 0x248);
        assert_eq!(over(0x238, object(2, 1)), 0x638, "a shadow");
    }
}
