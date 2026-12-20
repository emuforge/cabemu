//! Atari G1 (1990): a 68000 at 14.3 MHz, a playfield whose scrolling is steered line by line,
//! zoomed run-length coded motion objects, and a JSA II.
//!
//! Ported from MAME 0.289's `atari/atarig1.cpp` and `atari/atarig1_v.cpp` (BSD-3-Clause, Aaron
//! Giles).

use cab_board::drive::PEDAL_DOWN;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use forge_m68000::Cpu;
use forge_state::{StateIo, Stateful};

use super::atarig1_roms::{HYDRA, PITFIGHT};
use super::common::{Cabinet, Colors, Common, Machine, Raster, Timing, bus, merge, press};
use super::rle::{self, Field, RleObjects};
use super::roms::{self, Title};
use super::sound::{Kind, Parts, SoundBoard};
use super::sticks::{self, Converter};
use super::tiles::{Cell, Layout, Tiles, alpha_row, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};
use cab_board::slapstic::Slapstic;

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_g1";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari G1 (68000 + 6502, YM2151, MSM6295)";

/// The 68000 has the whole 14.318181 MHz, the pixels half of it.
const TIMING: Timing = Timing { clock8: 14_318_181 * 8, line: 912, ..Timing::NTSC };

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    Title {
        shortname: "hydra",
        description: "Hydra",
        year: "1990",
        players: 1,
        buttons: 5,
        analog: true,
    }
    .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), HYDRA),
    Title {
        shortname: "pitfight",
        description: "Pit Fighter (rev 9)",
        year: "1990",
        players: 3,
        buttons: 3,
        analog: false,
    }
    .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), PITFIGHT),
];

const HYDRA_OBJECTS: rle::Config = rle::Config {
    columns: (0, 255),
    palette: 0x200,
    code: Field::new(0, 0x7FFF),
    color: Field::new(1, 0x00F0),
    x: Field::new(2, 0xFFC0),
    y: Field::new(3, 0xFFC0),
    scale: Field::new(4, 0xFFFF),
    hflip: Field::new(0, 0x8000),
    order: Field::new(5, 0x00FF),
    priority: Field::NONE,
    layer: Field::NONE,
};
const PITFIGHT_OBJECTS: rle::Config =
    rle::Config { columns: (40, 295), order: Field::new(6, 0x00FF), ..HYDRA_OBJECTS };

/// Where things are in the RAM at `$FF0000`, in words.
const OBJECT_RAM: usize = 0x800;
const COMMAND: usize = 0x1000;
const FIELD_RAM: usize = 0x2000;
const ALPHA_RAM: usize = 0x3000;

/// Cycles in a conversion of the ADC0809: 64 of its clocks, a sixteenth of the 68000's.
const CONVERSION: u64 = 64 * 16;

struct Board {
    common: Common,
    pitfight: bool,
    rom: Vec<u16>,
    /// Where the protected part of the program is seen, and what is there.
    window: u32,
    guarded: Vec<u16>,
    slapstic: Slapstic,
    ram: Box<[u16; 0x8000]>,
    colors: Colors,
    /// The playfield: its scrolling and its bank of tiles.
    scroll: [u16; 2],
    bank: u16,
    converter: Converter,
    ports: [u16; 2],
    tiles: Tiles,
    characters: Tiles,
    objects: RleObjects,
    raster: Raster,
}

impl Board {
    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        let v = if a < 0x8_0000 {
            if a & !0x7FFF == self.window {
                self.guarded[self.slapstic.bank() << 12 | (a >> 1 & 0xFFF) as usize]
            } else {
                self.rom[(a >> 1) as usize]
            }
        } else if a >> 16 == 0xFF {
            self.ram[(a >> 1) as usize & 0x7FFF]
        } else {
            self.io_read(a, at)
        };
        self.guard(a);
        v
    }

    /// The slapstic sees every address.
    #[inline(always)]
    fn guard(&mut self, a: u32) {
        let inside = a & !0x7FFF == self.window;
        if inside || self.slapstic.listens() {
            self.slapstic.access(a >> 1, inside);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        match a >> 15 {
            0x1F8 => {
                let (command, _) = self.common.waiting(at);
                self.ports[0] & 0x0FFF
                    | u16::from(!command) << 12
                    | u16::from(self.pitfight || self.converter.done(at)) << 13
                    | u16::from(!self.common.service) << 14
                    | u16::from(self.common.vblank(at)) << 15
            }
            0x1F9 if self.pitfight => self.ports[1],
            0x1F9 => u16::from(self.converter.result(at)) << 8,
            0x1FA => u16::from(self.common.answer(at)) << 8,
            0x1FB => u16::from(self.common.eeprom.read((a >> 1) as usize & 0x7FF)),
            0x1FD if a & 0x7FFF < 0xA00 => self.colors.ram[(a >> 1) as usize & 0x7FF],
            // Nothing drives the rest.
            _ => 0,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if a >> 16 == 0xFF {
            let i = (a >> 1) as usize & 0x7FFF;
            self.ram[i] = merge(self.ram[i], v, mask);
            if i == COMMAND {
                self.objects.command(self.pitfight && self.ram[i] == 0);
            }
        } else {
            self.io_write(a, v, mask, at);
        }
        self.guard(a);
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        match a >> 15 {
            0x1F0 => self.common.kick(),
            0x1F1 => self.common.eeprom.unlock(),
            0x1F2 if mask >> 8 != 0 => self.common.command((v >> 8) as u8, at),
            0x1F3 => self.common.reset_sound(at),
            0x1F4 if low && self.objects.changes(v as u8) => {
                self.draw_before(at, 0);
                let line = self.common.line(at).min(TIMING.height as i32);
                self.objects.control(v as u8, &mut self.ram[..OBJECT_RAM], line);
            }
            0x1F6 => self.common.irqs.clear(1),
            0x1F9 => self.converter.start((a >> 1) as usize & 3, at),
            0x1FB if low => self.common.eeprom.write((a >> 1) as usize & 0x7FF, v as u8),
            0x1FD if a & 0x7FFF < 0xA00 => {
                let i = (a >> 1) as usize & 0x7FF;
                let new = merge(self.colors.ram[i], v, mask);
                if new != self.colors.ram[i] {
                    self.draw_before(at, 1);
                    self.colors.set(i, new);
                }
            }
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a >> 16 == 0xFF
    }

    #[inline(always)]
    const fn pure(&self, a: u32) -> bool {
        // The slapstic has to see what is read.
        !self.slapstic.listens() && (a < 0x8_0000 && a & !0x7FFF != self.window || a >> 16 == 0xFF)
    }

    /// Takes the scrolling of the eight lines from `y` on, which the characters' hidden columns
    /// hold.
    fn steer(&mut self, y: i32) {
        let from = ALPHA_RAM + (y as usize / 8) * 64 + 48;
        for i in 0..8 {
            let line = y + i;
            let across = self.ram[from + i as usize * 2];
            let down = self.ram[from + i as usize * 2 + 1];
            let mut new = (self.scroll, self.bank);
            if across & 0x8000 != 0 {
                let more = if self.pitfight { 2 } else { 0 };
                new.0[0] = ((across >> 6) + more) & 0x1FF;
            }
            if down & 0x8000 != 0 {
                new.0[1] = (down >> 6).wrapping_sub(line as u16) & 0x1FF;
                new.1 = down & 7;
            }
            if new != (self.scroll, self.bank) {
                self.draw_to(line - 1);
                (self.scroll, self.bank) = new;
            }
        }
    }
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"ATG1", 1);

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
        if self.pitfight {
            let fighter = |p| {
                let bits = [
                    (0x01, ArcadePad::DOWN),
                    (0x02, ArcadePad::UP),
                    (0x04, ArcadePad::RIGHT),
                    (0x08, ArcadePad::LEFT),
                    (0x10, ArcadePad::BTN1),
                    (0x20, ArcadePad::BTN2),
                    (0x40, ArcadePad::BTN3),
                    (0x40, ArcadePad::START),
                ];
                press(input, p, 0xFFFF, &bits)
            };
            self.ports = [fighter(0), fighter(2) & 0xFF | fighter(1) << 8];
        } else {
            let buttons = [
                (0x01, ArcadePad::BTN3),
                (0x02, ArcadePad::BTN1),
                (0x04, ArcadePad::BTN4),
                (0x08, ArcadePad::BTN2),
                (0x10, ArcadePad::BTN6),
                (0x10, ArcadePad::START),
            ];
            let mut port = press(input, 0, 0xFFFF, &buttons);
            let [l2, r2] = input.triggers[0];
            if l2 >= PEDAL_DOWN {
                port &= !0x10;
            }
            self.ports = [port, 0xFFFF];
            let (x, y) = sticks::volts(input, 0);
            // The title wants the pedal to start, and the map the boost button.
            let start = input.pads[0].has(ArcadePad::START);
            self.converter.inputs = [x, y, if start { 0xFF } else { r2 }, 0xFF];
        }
        // Pit-Fighter does not count the third slot.
        self.common.coins(input, [0, 1, 1]);
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.objects.vblank();
            self.common.irqs.raise(1, at);
        }
        if y & 7 == 0 && y < 256 {
            self.draw_to(y - 1);
            self.steer(y);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let mut line = [0u16; TIMING.width];
        let ram = &self.ram;
        let bank = u32::from(self.bank) << 12;
        let [x, down] = self.scroll.map(usize::from);
        for y in first..=last {
            let row = (y as usize + down) & 0x1FF;
            playfield_row(&mut line, &self.tiles, x, row & 7, |column| {
                let v = ram[FIELD_RAM + (row >> 3 << 6 | column & 63)];
                Cell {
                    tile: bank | u32::from(v & 0xFFF),
                    color: 0x300 + (v >> 12 & 7) * 32,
                    flip: v & 0x8000 != 0,
                }
            });
            for (p, &o) in line.iter_mut().zip(self.objects.row(0, y as usize)) {
                if o != 0 {
                    *p = o;
                }
            }
            let characters = &ram[ALPHA_RAM + (y as usize >> 3 << 6)..][..64];
            alpha_row(&mut line, &self.characters, y as usize & 7, |n| {
                let v = characters[n];
                (u32::from(v & 0xFFF), 0x100 + (v >> 12) * 16, v & 0x8000 != 0)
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
        for v in self.ram.iter_mut() {
            v.state(io);
        }
        self.slapstic.state(io);
        self.colors.state(io);
        self.scroll.state(io);
        self.bank.state(io);
        self.converter.state(io);
        self.objects.state(io);
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        if self.pitfight {
            return vec![
                ("D-pad", "move"),
                ("A", "punch"),
                ("B", "kick"),
                ("X, Start", "jump, start"),
                ("Select", "coin"),
            ];
        }
        vec![
            ("Left stick", "steer, climb and dive"),
            ("R2", "gas"),
            ("A", "right trigger"),
            ("X", "left trigger"),
            ("B, Y", "right and left thumb buttons"),
            ("L2, R1, Start", "boost, start"),
            ("Select", "coin"),
        ]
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
    let pitfight = set.desc.parent.unwrap_or(set.desc.shortname) == "pitfight";
    let (window, number) = if pitfight { (0x3_8000, 114) } else { (0x7_8000, 116) };
    let rom = roms::program(set, &[])?;
    let guarded = rom[window as usize / 2..][..0x4000].to_vec();
    let words = |region: &str| -> Result<Vec<u16>, String> {
        let bytes = set.require_region(region)?;
        Ok(bytes.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect())
    };
    let sound = SoundBoard::new(Parts {
        kind: Kind::Jsa2,
        program: set.require_region("jsa:cpu")?.to_vec(),
        pokey: false,
        speech: false,
        samples: set.require_region("jsa:oki1")?.to_vec(),
        swapped: false,
        mono: true,
        level: 154,
    });
    let board = Board {
        common: Common::new(TIMING, Some(sound), 2, 0x800, 180).idle_low(),
        pitfight,
        rom,
        window,
        guarded,
        slapstic: Slapstic::new(number),
        ram: Box::new([0; 0x8000]),
        colors: Colors::new(0x800, super::tiles::irgb1555),
        scroll: [0; 2],
        bank: 0,
        converter: Converter::new(CONVERSION),
        ports: [0xFFFF; 2],
        tiles: playfield_tiles(set.require_region("tiles")?),
        characters: Tiles::packed4(set.require_region("chars")?),
        objects: RleObjects::new(
            if pitfight { PITFIGHT_OBJECTS } else { HYDRA_OBJECTS },
            words("rle")?,
            TIMING.width,
            TIMING.height,
            1,
        ),
        raster: Raster::new(&TIMING),
    };
    Ok(Box::new(Cabinet::new(set.desc, FAMILY_NAME, Cpu::new(), board)))
}

/// The playfield's tiles have five planes: four packed in two ROMs, and one by itself.
fn playfield_tiles(rom: &[u8]) -> Tiles {
    let fifth = rom.len() / 5;
    let f = fifth * 2 * 8;
    let top = fifth * 4 * 8;
    let count = fifth * 2 / 16;
    let y: [usize; 8] = std::array::from_fn(|i| i * 16);
    let packed = Layout {
        planes: &[0, 1, 2, 3],
        x: &[f, f + 4, 0, 4, f + 8, f + 12, 8, 12],
        y: &y,
        step: 128,
    };
    let mut pixels = Vec::with_capacity(count * 64);
    let tiles = Tiles::decode(rom, count, &packed);
    for tile in 0..count {
        for y in 0..8 {
            let bits = rom[top / 8 + tile * 8 + y];
            let row = tiles.row(tile as u32, y);
            pixels.extend(row.iter().enumerate().map(|(x, &p)| p | (bits << x & 0x80) >> 3));
        }
    }
    Tiles::from_pixels(8, 8, 32, pixels)
}
