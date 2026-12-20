//! General Computer's Food Fight board for Atari (1983): a 68000 at 6 MHz, a playfield, small
//! motion objects, three POKEYs, and a stick that is read as two voltages.
//!
//! Ported from MAME 0.289's `atari/foodf.cpp` and `machine/x2212.cpp` (BSD-3-Clause, Aaron
//! Giles).

use cab_board::drive::PEDAL_DOWN;
use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::AudioMixer;
use forge_m68000::Cpu;
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};

use super::common::{Cabinet, Common, Machine, Raster, Timing, bus, merge, press};
use super::foodf_roms::FOODF;
use super::roms::{self, Title};
use super::tiles::{Cell, Layout, Tiles, playfield_row};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput};

/// Unique driver identifier of the board.
pub const DRIVER_ID: &str = "atari_foodf";
/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Atari / General Computer Food Fight (68000, three POKEYs)";

/// The 68000 and the pixels at half of 12.096 MHz: 384 to a line.
const TIMING: Timing =
    Timing { clock8: 6_048_000 * 8, line: 384, lines: 259, width: 256, height: 224 };
/// 68000 cycles to one of the POKEYs', and POKEY cycles in one of their samples.
const POKEY_DIVIDER: u64 = 10;
const SAMPLE: u32 = 12;

/// The board's ROM sets.
pub static ROM_SETS: &[RomSetDesc] = &[RomSetDesc {
    manufacturer: "General Computer Corporation (Atari license)",
    ..Title {
        shortname: "foodf",
        description: "Food Fight (rev 3)",
        year: "1982",
        players: 2,
        buttons: 1,
        analog: true,
    }
    .on(DRIVER_ID, TIMING.screen(Orientation::Horizontal), FOODF)
}];

struct Board {
    common: Common,
    rom: Vec<u16>,
    /// `$14000`, `$18000` and `$1C000`: 4 KiB each, the last with the motion objects' 256 bytes.
    ram: Box<[u16; 0x1800]>,
    playfield: Box<[u16; 0x400]>,
    colors: Box<[u16; 0x100]>,
    rgba: Vec<[u8; 4]>,
    /// The X2212: four-bit words in RAM, and the copy that stays.
    nvram: Box<[u8; 0x100]>,
    kept: Vec<u8>,
    flip: bool,
    tiles: Tiles,
    sprites: Tiles,
    raster: Raster,
    pokeys: [Pokey; 3],
    /// The POKEY cycle that each has reached.
    heard: [u64; 3],
    both: Vec<i16>,
    switches: u16,
    /// The sticks as the converter's inputs see them, and what it gave last.
    sticks: [u8; 4],
    converted: u8,
}

impl Board {
    /// Where `a` is in the board's RAM, if it is there.
    #[inline(always)]
    const fn ram_at(a: u32) -> Option<usize> {
        if a & 0xC1_0000 != 0x01_0000 {
            return None;
        }
        match a >> 14 & 3 {
            1 => Some((a >> 1) as usize & 0x7FF),
            2 => Some(0x800 | (a >> 1) as usize & 0x7FF),
            3 => Some(0x1000 | (a >> 1) as usize & 0x7F),
            _ => None,
        }
    }

    fn run_pokey(&mut self, i: usize, at: u64) {
        let now = at / POKEY_DIVIDER;
        let cycles = now.saturating_sub(self.heard[i]);
        self.heard[i] = self.heard[i].max(now);
        self.pokeys[i].tick(cycles as u32);
    }

    #[inline(always)]
    fn read(&mut self, a: u32, at: u64) -> u16 {
        if a & 0xC1_0000 == 0 {
            return self.rom[(a >> 1) as usize & 0x7FFF];
        }
        if let Some(i) = Self::ram_at(a) { self.ram[i] } else { self.io_read(a, at) }
    }

    /// Which POKEY an address means, if one.
    const fn pokey_at(a: u32) -> Option<usize> {
        match a & 0xFC_0000 {
            0xA4_0000 => Some(1),
            0xA8_0000 => Some(0),
            0xAC_0000 => Some(2),
            _ => None,
        }
    }

    #[cold]
    #[inline(never)]
    fn io_read(&mut self, a: u32, at: u64) -> u16 {
        if let Some(i) = Self::pokey_at(a) {
            self.run_pokey(i, at);
            return 0xFF00 | u16::from(self.pokeys[i].read((a >> 1) as u16 & 15));
        }
        match a & 0xFC_0000 {
            0x80_0000 => self.playfield[(a >> 1) as usize & 0x3FF],
            0x90_0000 => 0xFFF0 | u16::from(self.nvram[(a >> 1) as usize & 0xFF]),
            0x94_0000 | 0x95_0000 => match a >> 14 & 7 {
                0 => 0xFF00 | u16::from(self.converted),
                2 => self.switches & !(u16::from(self.common.service) << 7),
                6 => {
                    self.common.kick();
                    0xFFFF
                }
                _ => 0xFFFF,
            },
            _ => 0xFFFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        if let Some(i) = Self::ram_at(a) {
            self.ram[i] = merge(self.ram[i], v, mask);
        } else {
            self.io_write(a, v, mask, at);
        }
    }

    #[cold]
    #[inline(never)]
    fn io_write(&mut self, a: u32, v: u16, mask: u16, at: u64) {
        let low = mask & 0xFF != 0;
        if let Some(i) = Self::pokey_at(a) {
            if low {
                self.run_pokey(i, at);
                self.pokeys[i].write((a >> 1) as u16 & 15, v as u8);
            }
            return;
        }
        match a & 0xFC_0000 {
            0x80_0000 => {
                let w = &mut self.playfield[(a >> 1) as usize & 0x3FF];
                *w = merge(*w, v, mask);
            }
            0x90_0000 if low => self.nvram[(a >> 1) as usize & 0xFF] = v as u8 & 15,
            0x94_0000 | 0x95_0000 => match a >> 14 & 7 {
                1 if low => self.converted = self.sticks[(a >> 1) as usize & 3],
                2 if low => {
                    self.flip = v & 1 != 0;
                    if v & 2 != 0 {
                        self.kept.copy_from_slice(&self.nvram[..]);
                    }
                    if v & 4 == 0 {
                        self.common.irqs.clear(1);
                    }
                    if v & 8 == 0 {
                        self.common.irqs.clear(2);
                    }
                }
                4 => {
                    let i = (a >> 1) as usize & 0xFF;
                    self.colors[i] = merge(self.colors[i], v, mask);
                    self.rgba[i] = color(self.colors[i]);
                }
                5 => self.nvram.copy_from_slice(&self.kept),
                6 => self.common.kick(),
                _ => {}
            },
            _ => {}
        }
    }

    const fn quiet(&self, a: u32) -> bool {
        a & 0xFC_0000 != 0x94_0000
    }

    #[inline(always)]
    fn pure(&self, a: u32) -> bool {
        a & 0xC1_0000 == 0 || Self::ram_at(a).is_some()
    }

    /// Puts the motion objects over line `y`, the first in front. `solid` marks the playfield's
    /// pens other than 0, which are in front of some.
    fn objects(&self, line: &mut [u16; 256], solid: &[bool; 256], y: i32) {
        let mut taken = [false; 256];
        for n in (0x10..0x40).rev() {
            let (shape, place) = (self.ram[0x1000 + n * 2], self.ram[0x1001 + n * 2]);
            let row = (y - i32::from(0xFFu16.wrapping_sub(place).wrapping_sub(16) & 0xFF)) as usize;
            if row >= 16 {
                continue;
            }
            let Some(pixels) = self.sprites.visible(u32::from(shape & 0xFF)) else { continue };
            let row = if shape & 0x4000 != 0 { 15 - row } else { row };
            let behind = shape & 0x2000 != 0;
            let color = (shape >> 8 & 31) * 4;
            for i in 0..16 {
                let pen = pixels[row * 16 + if shape & 0x8000 != 0 { 15 - i } else { i }];
                // A motion object goes on at the left edge.
                let x = (usize::from(place >> 8) + i) & 0xFF;
                if pen != 0 && !taken[x] {
                    if !(behind && solid[x]) {
                        line[x] = color + u16::from(pen);
                    }
                    taken[x] = true;
                }
            }
        }
    }
}

/// A colour: three resistors for red and for green (1 kOhm, 470 and 220 Ohm), two for blue.
fn color(v: u16) -> [u8; 4] {
    const G: [f64; 3] = [1.0 / 1000.0, 1.0 / 470.0, 1.0 / 220.0];
    let level = |bits: u16, g: &[f64]| {
        let on: f64 =
            g.iter().enumerate().filter(|(i, _)| bits >> i & 1 != 0).map(|(_, g)| g).sum();
        (on / g.iter().sum::<f64>() * 255.0 + 0.5) as u8
    };
    [level(v, &G), level(v >> 3, &G), level(v >> 6, &G[1..]), 0xFF]
}

bus!(Board);

impl Machine for Board {
    const STATE: ([u8; 4], u32) = (*b"FOOD", 1);

    fn common(&mut self) -> &mut Common {
        &mut self.common
    }

    fn eeprom(&self) -> &[u8] {
        &self.kept
    }

    fn load_eeprom(&mut self, data: &[u8]) {
        for (k, &d) in self.kept.iter_mut().zip(data) {
            *k = d & 15;
        }
        self.nvram.copy_from_slice(&self.kept);
    }

    fn raster(&self) -> &Raster {
        &self.raster
    }

    fn raster_mut(&mut self) -> &mut Raster {
        &mut self.raster
    }

    fn input(&mut self, input: &FrameInput) {
        let one = [(0x01, ArcadePad::COIN), (0x04, ArcadePad::START), (0x20, ArcadePad::BTN1)];
        let two = [(0x02, ArcadePad::COIN), (0x08, ArcadePad::START), (0x40, ArcadePad::BTN1)];
        self.switches = press(input, 1, press(input, 0, 0xFFFF, &one), &two);
        for (p, bit) in [(0, 0x20), (1, 0x40)] {
            if input.triggers[p][1] >= PEDAL_DOWN {
                self.switches &= !bit;
            }
        }
        let (a, b) = (stick(input, 0), stick(input, 1));
        self.sticks = [b.1, a.1, b.0, a.0];
    }

    fn line(&mut self, y: i32, at: u64) {
        if y == TIMING.height as i32 {
            self.common.irqs.raise(2, at);
        }
        if y & 63 == 0 && y <= 192 {
            self.common.irqs.raise(1, at);
        }
    }

    fn draw_to(&mut self, last: i32) {
        let Some((first, last)) = self.raster.take(last) else { return };
        let mut line = [0u16; TIMING.width];
        for y in first..=last {
            let row = y as usize;
            // The picture starts 8 pixels into the playfield's last column.
            playfield_row(&mut line, &self.tiles, 248, row & 7, |column| {
                let v = self.playfield[(column & 31) << 5 | row >> 3];
                Cell {
                    tile: u32::from(v & 0xFF | v >> 7 & 0x100),
                    color: (v >> 8 & 63) * 4,
                    flip: false,
                }
            });
            let solid = std::array::from_fn(|x| line[x] & 3 != 0);
            self.objects(&mut line, &solid, y);
            self.raster.put(y, &line, &self.rgba);
        }
    }

    fn end_sound(&mut self, at: u64, mixer: &mut AudioMixer, render: bool) {
        for i in 0..3 {
            self.run_pokey(i, at);
        }
        if render {
            let [a, b, c] = self.pokeys.each_ref().map(Pokey::audio);
            self.both.clear();
            self.both.extend(a.iter().zip(b).zip(c).map(|((&a, &b), &c)| {
                ((i32::from(a) + i32::from(b) + i32::from(c)) * 33 / 100) as i16
            }));
            mixer.mix_resampled_mono(&self.both, 256);
        }
        for p in &mut self.pokeys {
            p.clear_audio();
        }
    }

    fn restart(&mut self) {}

    fn clear(&mut self) {
        self.ram.fill(0);
        self.playfield.fill(0);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.playfield.state(io);
        self.colors.state(io);
        self.nvram.state(io);
        io.bytes(&mut self.kept);
        self.flip.state(io);
        self.pokeys.state(io);
        self.heard.state(io);
        self.converted.state(io);
        if io.loading() {
            for (c, &v) in self.rgba.iter_mut().zip(self.colors.iter()) {
                *c = color(v);
            }
        }
    }

    fn ram(&self) -> &[u16] {
        &self.ram[..]
    }

    fn hints(&self) -> Vec<ControlHint> {
        vec![
            ("Left stick", "run, in any direction"),
            ("D-pad", "run in eight directions"),
            ("A, R2", "throw food"),
            ("Select", "coin"),
            ("Start", "start"),
        ]
    }
}

/// Player `p`'s stick as the converter's two voltages: across and down are both lower to the
/// right and to the bottom, and `$7F` at rest.
fn stick(input: &FrameInput, p: usize) -> (u8, u8) {
    let pad = input.pads[p];
    let way = |a, b| i32::from(pad.has(a)) - i32::from(pad.has(b));
    let (mut x, mut y) = (
        way(ArcadePad::RIGHT, ArcadePad::LEFT) * 32_767,
        way(ArcadePad::UP, ArcadePad::DOWN) * 32_767,
    );
    if x == 0 && y == 0 {
        let [sx, sy, ..] = input.axes[p].map(i32::from);
        // A stick that rests a little off its centre is at rest.
        if sx * sx + sy * sy > 2_500 * 2_500 {
            (x, y) = (sx, sy);
        }
    }
    let volts = |v: i32| (0x7F - v * 0x7F / 32_767).clamp(0, 0xFF) as u8;
    (volts(x), volts(-y))
}

/// Makes the board for a loaded set.
///
/// # Errors
/// When a region is missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    _config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let tiles = roms.require_region("tiles")?;
    let sprites = roms.require_region("sprites")?;
    let rows: Vec<usize> = (0..16).map(|y| y * 8).collect();
    let playfield =
        Layout { planes: &[0, 4], x: &[64, 65, 66, 67, 0, 1, 2, 3], y: &rows[..8], step: 128 };
    let across: Vec<usize> = (128..136).chain(0..8).collect();
    let objects = Layout { planes: &[sprites.len() / 2 * 8, 0], x: &across, y: &rows, step: 256 };
    let pokey = || {
        let mut p = Pokey::new();
        p.set_output((TIMING.clock8 / 8 / POKEY_DIVIDER) as u32, SAMPLE, Load::Linear(745));
        p
    };
    let mut pokeys = [pokey(), pokey(), pokey()];
    for i in 0..8 {
        // The eight coin switches, all off, are the first POKEY's pots.
        pokeys[0].set_pot(i, 0);
    }
    let mut common = Common::new(TIMING, None, 0, 0, 8);
    common.encoded = true;
    let mut board = Board {
        common,
        rom: roms::program(roms, &[])?,
        ram: Box::new([0; 0x1800]),
        playfield: Box::new([0; 0x400]),
        colors: Box::new([0; 0x100]),
        rgba: vec![[0, 0, 0, 0xFF]; 0x100],
        nvram: Box::new([15; 0x100]),
        kept: vec![15; 0x100],
        flip: false,
        tiles: Tiles::decode(tiles, tiles.len() / 16, &playfield),
        sprites: Tiles::decode(sprites, sprites.len() / 64, &objects),
        raster: Raster::new(&TIMING),
        pokeys,
        heard: [0; 3],
        both: Vec::with_capacity(1024),
        switches: 0xFFFF,
        sticks: [0x7F; 4],
        converted: 0xFF,
    };
    board.load_eeprom(roms.require_region("nvram")?);
    Ok(Box::new(Cabinet::new(roms.desc, FAMILY_NAME, Cpu::new(), board)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stick_goes_straight_to_the_converter() {
        let mut input = FrameInput::default();
        assert_eq!(stick(&input, 0), (0x7F, 0x7F));
        input.axes[0] = [1_500, -1_500, 0, 0];
        assert_eq!(stick(&input, 0), (0x7F, 0x7F));
        input.axes[0] = [32_767, 0, 0, 0];
        assert_eq!(stick(&input, 0), (0, 0x7F));
        input.axes[0] = [-16_384, 16_384, 0, 0];
        assert_eq!(stick(&input, 0), (0xBE, 0xBE));
        input.pads[0] = ArcadePad(ArcadePad::DOWN);
        assert_eq!(stick(&input, 0), (0x7F, 0));
    }

    #[test]
    fn colours_are_their_resistors_shares() {
        assert_eq!(color(0xFF), [255, 255, 255, 255]);
        assert_eq!(color(0), [0, 0, 0, 255]);
        assert_eq!(color(1), [33, 0, 0, 255]);
    }
}
