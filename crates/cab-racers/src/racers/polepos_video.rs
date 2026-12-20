//! Pole Position's picture: a scrolling view above a road made line by line, 64 scaled sprites and a
//! layer of characters. From MAME 0.289's `namco/polepos_v.cpp` (BSD-3-Clause, Ernesto Corvi, Juergen
//! Buchmueller, Alex Pasadyn, Aaron Giles and Nicola Salmoria).

use cab_rom::LoadedRomSet;

use super::roms::take;

/// Words of the video RAM: sprites, then road, characters and view.
pub const RAM: usize = 0x1800;
const ROAD: usize = 0x800;
const TEXT: usize = 0xC00;
const VIEW: usize = 0x1000;
/// The first visible line, and those that are.
const TOP: usize = 16;
const LINES: usize = 224;
const WIDTH: usize = 256;
/// The first line of the road, where the palette's other half starts.
const HALF: usize = 128;
/// A colour that shows what is behind.
const CLEAR: u8 = 0xFF;

/// The video board's ROMs, decoded.
#[derive(Clone, Debug)]
pub struct Video {
    /// A byte for each pixel, 64 for a tile.
    chars: Vec<u8>,
    tiles: Vec<u8>,
    /// 256 for a small sprite, 1,024 for a big one.
    small: Vec<u8>,
    big: Vec<u8>,
    road: Vec<u8>,
    scale: Vec<u8>,
    palette: [[u8; 4]; 128],
    char_colors: [u8; 256],
    tile_colors: [u8; 256],
    sprite_colors: Vec<u8>,
    road_colors: Vec<u8>,
    /// What each line adds to the road's vertical position.
    slope: [u16; 256],
    line: [u8; 264],
}

/// The scroll registers and the character layer's colour enable.
#[derive(Clone, Copy, Debug, Default)]
pub struct Registers {
    /// The view's horizontal position.
    pub view: u16,
    /// The road's vertical position.
    pub road: u16,
    /// The characters have colours and their ninth code bit.
    pub color: bool,
}

forge_state::state_struct!(Registers { view, road, color });

fn chars(rom: &[u8]) -> Vec<u8> {
    let mut out = vec![0; rom.len() * 4];
    for (i, px) in out.iter_mut().enumerate() {
        let (tile, y, x) = (i >> 6, i >> 3 & 7, i & 7);
        let b = rom[tile * 16 + y + (x >> 2) * 8];
        let x = x & 3;
        *px = (b >> (7 - x) & 1) << 1 | b >> (3 - x) & 1;
    }
    out
}

fn sprites(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let mut out = vec![0; half * 4];
    for (i, px) in out.iter_mut().enumerate() {
        let x = i & 3;
        let two = |b: u8| (b >> (7 - x) & 1) << 1 | b >> (3 - x) & 1;
        *px = two(rom[i >> 2]) << 2 | two(rom[half + (i >> 2)]);
    }
    out
}

impl Video {
    /// The board with a set's ROMs.
    ///
    /// # Errors
    /// When one is missing.
    pub fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let proms = take(set, "proms")?;
        let level = |v: u8| {
            [0x0E, 0x1F, 0x43, 0x8F].iter().enumerate().map(|(b, w)| (v >> b & 1) * w).sum::<u8>()
        };
        let clear = |v: u8| if v & 15 == 15 { CLEAR } else { v & 15 };
        Ok(Self {
            chars: chars(&take(set, "chars")?),
            tiles: chars(&take(set, "tiles")?),
            small: sprites(&take(set, "sprites")?),
            big: sprites(&take(set, "bigsprites")?),
            road: take(set, "road")?,
            scale: take(set, "scalelut")?,
            palette: std::array::from_fn(|i| {
                [level(proms[i]), level(proms[0x100 + i]), level(proms[0x200 + i]), 0xFF]
            }),
            char_colors: std::array::from_fn(|i| clear(proms[0x300 + i])),
            tile_colors: std::array::from_fn(|i| proms[0x400 + i] & 15),
            sprite_colors: proms[0xC00..0x1000].iter().map(|&v| clear(v)).collect(),
            road_colors: proms[0x800..0xC00].iter().map(|v| 0x40 | v & 15).collect(),
            slope: std::array::from_fn(|i| {
                let part = |at: usize| u16::from(proms[at + i] & 15);
                part(0x500) | part(0x600) << 4 | part(0x700) << 8
            }),
            line: [0; 264],
        })
    }

    /// Draws the frame.
    pub fn draw(&mut self, ram: &[u16; RAM], regs: Registers, rgba: &mut [[u8; 4]]) {
        for (y, out) in (TOP..).zip(rgba.as_chunks_mut::<WIDTH>().0).take(LINES) {
            if y < HALF {
                self.view_line(ram, regs, y, out);
            } else {
                self.road_line(ram, regs, y, out);
            }
        }
        for i in 0..64 {
            self.sprite(ram, i, rgba);
        }
        for (y, out) in (TOP..).zip(rgba.as_chunks_mut::<WIDTH>().0).take(LINES) {
            self.text_line(ram, regs, y, out);
        }
    }

    fn view_line(&self, ram: &[u16; RAM], regs: Registers, y: usize, out: &mut [[u8; 4]; WIDTH]) {
        let mut at = usize::from(regs.view);
        let mut x = 0;
        while x < WIDTH {
            let word = usize::from(ram[VIEW + ((at >> 3 & 63) << 4 | y >> 3)]);
            let code = word & 0xFF | (word & 0x4000) >> 6;
            let row = (code * 64 + (y & 7) * 8) & (self.tiles.len() - 1);
            let colors = &self.tile_colors[(word >> 8 & 63) * 4..][..4];
            let run = (8 - (at & 7)).min(WIDTH - x);
            let source = &self.tiles[row + (at & 7)..][..run];
            for (px, &p) in out[x..x + run].iter_mut().zip(source) {
                *px = self.palette[usize::from(colors[usize::from(p & 3)])];
            }
            x += run;
            at += run;
        }
    }

    fn road_line(
        &mut self,
        ram: &[u16; RAM],
        regs: Registers,
        y: usize,
        out: &mut [[u8; 4]; WIDTH],
    ) {
        let depth = usize::from(self.slope[y].wrapping_add(regs.road) >> 3 & 0x1FF);
        let colors = &self.road_colors[usize::from(ram[ROAD + depth] & 15) << 6..][..64];
        let at = usize::from(ram[ROAD + 0x380 + (y & 0x7F)] & 0x3FF);
        for (n, out) in self.line.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let place = (at & !7) + n * 8;
            if place & 0x200 != 0 {
                *out = [0; 8];
                continue;
            }
            let rom = (y & 0x7F) << 6 | (place & 0x1F8) >> 3;
            let control = self.road[rom];
            let one = u16::from(self.road[0x2000 + rom]);
            let two = u16::from(self.road[0x4000 + (rom & 0xFFF | (rom & 0x1000) >> 1)]);
            let mut value = control & 63;
            for (px, bit) in out.iter_mut().zip((1..=8).rev()) {
                *px = value & 63;
                let by = (one >> bit & 1 | (two >> bit & 1) << 1) as u8;
                value += by + u8::from(control & 0x80 == 0 && by != 0);
            }
        }
        for (px, &v) in out.iter_mut().zip(&self.line[at & 7..]) {
            *px = self.palette[usize::from(colors[usize::from(v & 63)])];
        }
    }

    fn sprite(&self, ram: &[u16; RAM], i: usize, rgba: &mut [[u8; 4]]) {
        let [pos_y, pos_x] = [ram[0x380 + i * 2], ram[0x381 + i * 2]];
        let [size_y, size_x] = [ram[0x780 + i * 2], ram[0x781 + i * 2]];
        let left = (i32::from(pos_x & 0x3FF) - 0x40 + 4) & 0x3FF;
        let top = 513 - usize::from(pos_y & 0x1FF);
        let (wide, high) = (u32::from(size_x >> 8 & 63), usize::from(size_y >> 8 & 63));
        let big = size_y & 0x8000 != 0;
        let code = usize::from(size_y & 0x7F);
        let colors = &self.sprite_colors[usize::from(size_x & 63) * 16..][..16];
        let edge = if big { 32 } else { 16 };
        // Its columns run from `left` for at most 64 pixels, the last ones past 1,023 from 0 on.
        if left >= 0x100 && left + 64 <= 0x400 {
            return;
        }
        let flip = if size_y & 0x80 != 0 { edge - 1 } else { 0 };
        let data =
            if big { &self.big[code * 1024..][..1024] } else { &self.small[code * 256..][..256] };
        for n in 0..=high {
            let y = (top + n) & 0x1FF;
            if !(TOP..TOP + LINES).contains(&y) {
                continue;
            }
            let mut row = usize::from(self.scale[n << 6 | high] & 31);
            if !big {
                row >>= 1;
            }
            let source = &data[row * edge..][..edge];
            let out = &mut rgba[(y - TOP) * WIDTH..][..WIDTH];
            let bank = if y < HALF { 0x10 } else { 0x50 };
            let (mut x, mut part) = (left as usize, 0);
            for step in 0..edge * 2 {
                if x < WIDTH {
                    let color = colors[usize::from(source[(step / 2) ^ flip] & 15)];
                    if color != CLEAR {
                        out[x] = self.palette[usize::from(bank | color)];
                    }
                }
                part += 1 + wide;
                if part & 0x40 != 0 {
                    part &= 63;
                    x = (x + 1) & 0x3FF;
                }
            }
        }
    }

    fn text_line(&self, ram: &[u16; RAM], regs: Registers, y: usize, out: &mut [[u8; 4]; WIDTH]) {
        let bank = if y < HALF { 0x20 } else { 0x60 };
        let words = &ram[TEXT + (y >> 3) * 32..][..32];
        for (px, &word) in out.as_chunks_mut::<8>().0.iter_mut().zip(words) {
            let word = usize::from(if regs.color { word } else { word & 0xFF });
            let code = word & 0xFF | (word & 0x4000) >> 6;
            let colors = &self.char_colors[(word >> 8 & 63) * 4..][..4];
            let row = (code * 64 + (y & 7) * 8) & (self.chars.len() - 1);
            for (px, &p) in px.iter_mut().zip(&self.chars[row..row + 8]) {
                let color = colors[usize::from(p & 3)];
                if color != CLEAR {
                    *px = self.palette[usize::from(bank | color)];
                }
            }
        }
    }
}
