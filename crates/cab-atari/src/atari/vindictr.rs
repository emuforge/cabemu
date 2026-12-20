//! Atari's Vindicators board (1988): a 68010, a scrolling playfield, motion objects that can
//! shade and light what is under them, and characters whose hidden columns steer the video line
//! by line; a JSA I sound computer with a YM2151 and a POKEY.
//!
//! Ported from MAME 0.289's `atari/vindictr.cpp` (BSD-3-Clause, Aaron Giles).

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Common, Machine, Raster, Timing, bus, merge, press};
use super::motion::{Config, EMPTY, Field, MotionObjects, PRIORITY_SHIFT};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::tiles::{Cell, Layout, Tiles, alpha_row, playfield_row};
use super::treads;
use super::vindictr_roms::VINDICTR;
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_vindictr";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari Vindicators (68010 + 6502, YM2151, POKEY)";

const TIMING: Timing = Timing::NTSC;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[Title {
    shortname: "vindictr",
    description: "Vindicators (rev 5)",
    year: "1988",
    players: 2,
    buttons: 4,
    analog: true,
}
.on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), VINDICTR)];

const MOTION: Config = Config {
    link: Field::new(3, 0x03FF),
    code: Field::new(0, 0x7FFF),
    color: Field::new(1, 0x000F),
    priority: Field::new(1, 0x0070),
    x: Field::new(1, 0xFF80),
    y: Field::new(2, 0xFF80),
    width: Field::new(2, 0x0038),
    height: Field::new(2, 0x0007),
    hflip: Field::new(2, 0x0040),
    ..Config::BASE
};

/// Where things are in the RAM at `$3F0000`, in words.
const MOTION_RAM: usize = 0x1000;
const ALPHA_RAM: usize = 0x2000;
const SLIP_RAM: usize = 0x27C0;
/// Colours at one intensity, and the intensities.
const COLORS: usize = 0x800;
const LEVELS: usize = 8;

/// Where the playfield and the motion objects are, as the characters' hidden columns say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Scroll {
    bank: u16,
    playfield_x: u16,
    objects_x: u16,
    y: u16,
}

impl Stateful for Scroll {
    fn state(&mut self, io: &mut StateIo) {
        self.bank.state(io);
        self.playfield_x.state(io);
        self.objects_x.state(io);
        self.y.state(io);
    }
}

struct Board {
    common: Common,
    rom: Vec<u16>,
    ram: Box<[u16; 0x4000]>,
    colors: Box<[u16; COLORS]>,
    rgba: Vec<[u8; 4]>,
    scroll: Scroll,
    tiles: Tiles,
    characters: Tiles,
    objects: MotionObjects,
    raster: Raster,
    ports: [u16; 3],
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        let a = a & 0x3F_FFFF;
        match a >> 16 {
            0x00..=0x05 => self.rom[(a >> 1) as usize],
            0x3F => self.ram[(a >> 1) as usize & 0x3FFF],
            _ => self.io_read(a, at),
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match (a >> 16, a >> 4 & 0xFFF) {
            (0x0E, 0x00..=0x3F) => {
                0xFF00 | u16::from(self.common.eeprom.read((a >> 1) as usize & 0x1FF))
            }
            (0x26, 0) => self.ports[0],
            (0x26, 1) => {
                let (command, answer) = self.common.waiting(at);
                self.ports[1] & 0xFF00
                    | 0xF0
                    | u16::from(!self.common.vblank(at))
                    | u16::from(!self.common.service) << 1
                    | u16::from(!answer) << 2
                    | u16::from(!command) << 3
            }
            (0x26, 2) => self.ports[2],
            (0x26, 3) => 0xFF00 | u16::from(self.common.answer(at)),
            (0x3E, 0x00..=0xFF) => self.colors[(a >> 1) as usize & 0x7FF],
            _ => 0xFFFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let a = a & 0x3F_FFFF;
        if a >> 16 == 0x3F {
            let w = &mut self.ram[(a >> 1) as usize & 0x3FFF];
            *w = merge(*w, v, mask);
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        match (a >> 16, a >> 4 & 0xFFF) {
            (0x0E, 0x00..=0x3F) if mask & 0xFF != 0 => {
                self.common.eeprom.write((a >> 1) as usize & 0x1FF, v as u8);
            }
            (0x1F, _) => self.common.eeprom.unlock(),
            (0x2E, _) => self.common.kick(),
            (0x36, 0) => self.common.irqs.clear(4),
            (0x36, 2) => self.common.reset_sound(at),
            (0x36, 3) if mask & 0xFF != 0 => self.common.command(v as u8, at),
            (0x3E, 0x00..=0xFF) => {
                let i = (a >> 1) as usize & 0x7FF;
                let new = merge(self.colors[i], v, mask);
                if new != self.colors[i] {
                    self.draw_before(at, 1);
                    self.colors[i] = new;
                    self.light(i);
                }
            }
            _ => {}
        }
    }

    /// Works out colour `i` at each intensity.
    fn light(&mut self, i: usize) {
        let v = self.colors[i];
        for level in 0..LEVELS {
            // Intensity 0 is black, and the others start at 3.
            let step = (usize::from(v >> 12) + level * 2) & 15;
            let by = if step == 0 { 0 } else { step as u16 + 2 };
            let c = |s: u32| ((v >> s & 15) * by) as u8;
            self.rgba[level * COLORS + i] = [c(8), c(4), c(0), 0xFF];
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a & 0x3F_0000 != 0x36_0000 && a & 0x3F_0000 != 0x26_0000
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        let a = a & 0x3F_FFFF;
        a < 0x6_0000 || a >> 16 == 0x3F
    }

    /// Reads what the characters' hidden columns say at line `y`, as the beam starts it.
    fn steer(&mut self, y: i32, at: u64) {
        let row = match y / 8 - 1 {
            -1 => 30,
            row @ 0..=30 => row as usize,
            _ => return,
        };
        for column in 42..64 {
            let v = self.ram[ALPHA_RAM + (row << 6 | column)];
            let mut new = self.scroll;
            match v >> 9 & 7 {
                2 => new.bank = v & 7,
                3 => new.playfield_x = v & 0x1FF,
                4 => new.objects_x = v & 0x1FF,
                6 => self.common.irqs.raise(4, at),
                7 => {
                    // The row goes to a counter that starts now.
                    let height = TIMING.height as i32;
                    let passed = if y >= height { y - height } else { y };
                    new.y = v.wrapping_sub(passed as u16) & 0x1FF;
                }
                _ => {}
            }
            if new != self.scroll {
                self.draw_to(y - 1);
                self.scroll = new;
            }
        }
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"VIND", 1);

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
        let tank = |p| !(treads::read(input, p).port() << 8);
        let starts = press(input, 0, 0xFFFF, &[(0x100, ArcadePad::START)]);
        self.ports = [tank(0), tank(1), press(input, 1, starts, &[(0x200, ArcadePad::START)])];
        self.common.coins(input, [0, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y & 63 == 0 {
            self.draw_to(y - 1);
        }
        if y & 7 == 0 {
            self.steer(y, at);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let scroll = self.scroll;
        self.objects.scroll = (i32::from(scroll.objects_x), i32::from(scroll.y));
        self.objects.draw(
            &self.ram[MOTION_RAM..MOTION_RAM + 0x1000],
            &self.ram[SLIP_RAM..SLIP_RAM + 0x40],
            &self.tiles,
            (first, last),
        );
        let bank = u32::from(scroll.bank) << 12;
        let mut line = [0u16; TIMING.width];
        let ram = &self.ram;
        for y in first..=last {
            let row = (y as usize + usize::from(scroll.y)) & 0x1FF;
            let x = usize::from(scroll.playfield_x);
            playfield_row(&mut line, &self.tiles, x, row & 7, |column| {
                let v = ram[(column & 63) << 6 | row >> 3];
                Cell {
                    tile: bank | u32::from(v & 0xFFF),
                    color: 0x200 + (v >> 12 & 7) * 32,
                    flip: v & 0x8000 != 0,
                }
            });
            let objects = self.objects.row(y as usize);
            let mut lights = false;
            if let Some(objects) = objects {
                for (p, &o) in line.iter_mut().zip(objects) {
                    if o == EMPTY {
                        continue;
                    }
                    if o >> PRIORITY_SHIFT & 4 != 0 {
                        lights = true;
                    } else if o & 0x0F != 1 {
                        *p = o & 0x0FFF;
                    } else if o & 0xF0 != 0 {
                        *p |= 0x100;
                    }
                }
            }
            let characters = &ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                let color = (v >> 10 & 0x0F | v >> 9 & 0x20) << 2;
                (u32::from(v & 0x3FF), color, v & 0x8000 != 0)
            });
            if lights && let Some(objects) = objects {
                light_up(&mut line, objects);
            }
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
        self.scroll.state(io);
        if io.loading() {
            for i in 0..COLORS {
                self.light(i);
            }
        }
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        treads::hints()
    }
}

/// Objects of priority 4 and up are not drawn: their pens change the colours of what is there.
fn light_up(line: &mut [u16], objects: &[u16]) {
    const LIGHT: u16 = 4 << PRIORITY_SHIFT;
    for x in 0..line.len() {
        let o = objects[x];
        if o == EMPTY || o & LIGHT == 0 {
            continue;
        }
        if o & 2 != 0 {
            stain(&mut line[x..], &objects[x..]);
        }
        if o & 8 != 0 {
            line[x] |= (!o & 0xE0) << 6;
        }
    }
}

/// The upper half of the colours, from a pen with bit 1 to the end of one with bit 2.
fn stain(line: &mut [u16], objects: &[u16]) {
    const START: u16 = 4 << PRIORITY_SHIFT | 2;
    const END: u16 = 4 << PRIORITY_SHIFT | 4;
    let mut ends = false;
    for (p, &o) in line.iter_mut().zip(objects) {
        *p |= 0x400;
        if ends && (o == EMPTY || o & START != START) {
            break;
        }
        ends = o != EMPTY && o & END == END;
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
    let mut tiles = roms.require_region("sprites_pf")?.to_vec();
    for at in [0x2_0000, 0x6_0000, 0xA_0000, 0xE_0000] {
        roms::repeat(&mut tiles, &[(at, at + 0x1_0000, 0x1_0000)]);
    }
    for b in &mut tiles {
        *b = !*b;
    }
    let q = tiles.len() / 4 * 8;
    let layout = Layout {
        planes: &[0, q, q * 2, q * 3],
        x: &[0, 1, 2, 3, 4, 5, 6, 7],
        y: &[0, 8, 16, 24, 32, 40, 48, 56],
        step: 64,
    };
    let sound = SoundBoard::new(Parts {
        kind: Kind::Jsa1,
        program: roms.require_region("jsa:cpu")?.to_vec(),
        pokey: true,
        speech: false,
        samples: Vec::new(),
        swapped: false,
        level: 256,
    });
    let board = Board {
        common: Common::new(TIMING, Some(sound), 6, 0x200, 180),
        rom: roms::program(roms, &[])?,
        ram: Box::new([0; 0x4000]),
        colors: Box::new([0; COLORS]),
        rgba: vec![[0, 0, 0, 0xFF]; COLORS * LEVELS],
        scroll: Scroll::default(),
        tiles: Tiles::decode(&tiles, tiles.len() / 32, &layout),
        characters: Tiles::alpha(roms.require_region("chars")?),
        objects: MotionObjects::new(MOTION, TIMING.width, TIMING.height),
        raster: Raster::new(&TIMING),
        ports: [0xFFFF; 3],
    };
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new_68010(), board)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_changes_colours_from_its_start_to_its_end() {
        let light = |pen: u16| 4 << PRIORITY_SHIFT | 0x100 | pen;
        let objects = [EMPTY, light(2), EMPTY, light(4), EMPTY, EMPTY, light(0xE8)];
        let mut line = [0x20; 7];
        light_up(&mut line, &objects);
        assert_eq!(line, [0x20, 0x420, 0x420, 0x420, 0x420, 0x20, 0x20]);
        let mut line = [0x20; 1];
        light_up(&mut line, &[light(0xA8)]);
        assert_eq!(line, [0x20 | 0x40 << 6]);
    }
}
