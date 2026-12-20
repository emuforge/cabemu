//! The picture half of Gaelco's custom chip GAE1 (later CG-1V): two layers of 64x32 tiles with
//! a scroll value a line, and sprites of up to 16x16 tiles, all 16x16 pixels and 5 bits deep.
//!
//! A port of MAME 0.289's `src/mame/gaelco/gaelco2_v.cpp` (BSD-3-Clause, Manuel Abadia, David
//! Haywood). Boards for two monitors give each a layer, half of the colours and the sprites
//! marked for it.

use super::common::{Tiles, is_empty, pal5};

/// The first visible line.
const TOP: usize = 16;

/// The memory a picture is made of.
pub struct Memory<'a> {
    /// Video RAM: tiles, scroll values.
    pub vram: &'a [u16],
    /// Video RAM as it was at the last vertical blank, for the sprites.
    pub sprites: &'a [u16],
    /// The two control registers.
    pub vregs: [u16; 2],
    /// Colours.
    pub palette: &'a [[u8; 4]],
}

/// Which monitor's picture to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Monitor {
    /// The only one: both layers.
    Only,
    /// Monitor 0 or 1 of a board for two.
    One(usize),
}

/// The renderer.
pub struct Gae1Video {
    tiles: Tiles,
    width: usize,
    /// Colour numbers, with the shade of a shadow or highlight in bits 12 to 15.
    pens: Vec<u16>,
}

/// How much a shade changes each colour level: darker for 1 to 7, brighter for 8 to 15.
const SHADES: [i16; 16] = [0, -8, -16, -24, -32, -40, -48, -56, 64, 56, 48, 40, 32, 24, 16, 8];

/// Opaque RGBA for a palette word, `xRRRRRGGGGGBBBBB`.
#[must_use]
pub const fn colour(w: u16) -> [u8; 4] {
    [pal5(w >> 10), pal5(w >> 5), pal5(w), 0xFF]
}

/// The place in the linescroll table, after its first 64 words, of the entry whose bit 12 adds
/// 31 - n lines to a layer's vertical scroll, for n from 0; the first that is set counts.
const LINE_OFFSETS: [usize; 32] = [
    0x02, 0x0E, 0x0A, 0x1B, 0x15, 0x13, 0x04, 0x19, 0x0C, 0x1F, 0x08, 0x1D, 0x11, 0x06, 0x17, 0x10,
    0x01, 0x0D, 0x16, 0x09, 0x1A, 0x05, 0x1E, 0x00, 0x12, 0x0B, 0x14, 0x03, 0x1C, 0x18, 0x07, 0x0F,
];

impl Gae1Video {
    /// A renderer `width` pixels wide and 240 high.
    #[must_use]
    pub fn new(tiles: Tiles, width: usize) -> Self {
        Self { tiles, width, pens: vec![0; width * 240] }
    }

    fn layer(&mut self, mem: &Memory, layer: usize, monitor: Monitor) {
        let control = mem.vregs[layer];
        let by_line = control & 0x8000 != 0;
        let table = &mem.vram[0x1000 + layer * 0x200..][..0x200];
        let x_offset = if layer == 0 { 0x14 } else { 0x10 };
        let mut scroll_y = usize::from(mem.vram[0x1400 + layer * 2]) + 1;
        if by_line && monitor != Monitor::Only {
            let found = LINE_OFFSETS.iter().position(|o| table[0x41 + o * 3] & 0x1000 != 0);
            scroll_y += found.map_or(0, |n| 31 - n);
        }
        let scroll_x = mem.vram[0x1401 + layer * 2];
        let (bank, mask) = match monitor {
            Monitor::Only => (0, 0x7F),
            Monitor::One(_) => (layer * 0x40, 0x3F),
        };
        let first = usize::from((control >> 9) & 7) * 0x1000;
        let map = &mem.vram[first..first + 0x1000];
        for (y, line) in self.pens.chunks_exact_mut(self.width).enumerate() {
            let y = (y + TOP + scroll_y) & 0x1FF;
            let scroll = if by_line { table[y] } else { scroll_x };
            let x = (usize::from(scroll) + x_offset) & 0x3FF;
            let row = &map[(y >> 4) * 128..][..128];
            let fine = x & 15;
            let mut column = x >> 4;
            let mut at = 0;
            while at < line.len() {
                let skip = if at == 0 { fine } else { 0 };
                let run = (16 - skip).min(line.len() - at);
                let [w0, w1] = [row[column * 2], row[column * 2 + 1]];
                column = (column + 1) & 63;
                let code = (usize::from(w0 & 7) << 16) | usize::from(w1);
                // Bit 6 turns the tile over, bit 7 mirrors it.
                let pens =
                    self.tiles.row(code, if w0 & 0x40 != 0 { 15 - (y & 15) } else { y & 15 });
                let span = &mut line[at..at + run];
                at += run;
                if is_empty(pens) {
                    continue;
                }
                let colour = ((bank + (usize::from(w0 >> 9) & mask)) << 5) as u16;
                if w0 & 0x80 == 0 {
                    for (to, &pen) in span.iter_mut().zip(&pens[skip..]) {
                        if pen != 0 {
                            *to = colour | u16::from(pen);
                        }
                    }
                } else {
                    for (to, &pen) in span.iter_mut().zip(pens[..16 - skip].iter().rev()) {
                        if pen != 0 {
                            *to = colour | u16::from(pen);
                        }
                    }
                }
            }
        }
    }

    fn sprites(&mut self, mem: &Memory, monitor: Monitor) {
        let ram = mem.sprites;
        let first = if mem.vregs[1] & 0x10 != 0 { 0x800 } else { 0 };
        // The chip places sprites against its widest picture.
        let shift = self.width as i32 - 510 - i32::from((mem.vregs[0] >> 4) & 1);
        for s in ram[first..first + 0x800].as_chunks::<4>().0 {
            let &[head, size_y, size_x, data] = s;
            if size_y & 0x0200 == 0 {
                continue;
            }
            if let Monitor::One(n) = monitor
                && usize::from(head >> 15) != n
            {
                continue;
            }
            let (x, y) = (i32::from(size_x & 0x3FF), i32::from(size_y & 0x1FF));
            let (cols, rows) = (i32::from(size_x >> 12) + 1, i32::from(size_y >> 12) + 1);
            let (flip_x, flip_y) = (size_y & 0x0800 != 0, size_y & 0x0400 != 0);
            let mut from = usize::from(data >> 1);
            for row in 0..rows {
                let row = if flip_y { rows - 1 - row } else { row };
                let top = ((y + row * 16) & 0x1FF) - TOP as i32;
                for col in 0..cols {
                    let part = ram[from & 0x7FFF];
                    from += 1;
                    if top <= -16 || top >= 240 {
                        continue;
                    }
                    let col = if flip_x { cols - 1 - col } else { col };
                    let left = ((x + col * 16) & 0x3FF) + shift;
                    if left <= -16 || left >= self.width as i32 {
                        continue;
                    }
                    let code = (usize::from(head & 0x1FF) << 10) + usize::from(part & 0x0FFF);
                    let colour = (head >> 9) + (part >> 12);
                    let shade = match monitor {
                        Monitor::Only => colour == 0x7F,
                        Monitor::One(_) => colour & 0x3F == 0x3F,
                    };
                    self.square(code, (left, top), (flip_x, flip_y), (colour & 0x7F) << 5, shade);
                }
            }
        }
    }

    /// Draws one tile of a sprite, or lays a shadow or highlight over what is there.
    #[inline]
    fn square(
        &mut self,
        code: usize,
        (left, top): (i32, i32),
        (flip_x, flip_y): (bool, bool),
        colour: u16,
        shade: bool,
    ) {
        let cols = (-left).max(0) as usize..16.min((self.width as i32 - left) as usize);
        for py in (-top).max(0) as usize..16.min((240 - top) as usize) {
            let pens = self.tiles.row(code, if flip_y { 15 - py } else { py });
            if is_empty(pens) {
                continue;
            }
            let line = &mut self.pens[(top + py as i32) as usize * self.width..][..self.width];
            let line = &mut line[(left + cols.start as i32) as usize..];
            for (px, to) in cols.clone().zip(line) {
                let pen = pens[if flip_x { 15 - px } else { px }];
                if pen == 0 {
                    continue;
                }
                if !shade {
                    *to = colour | u16::from(pen);
                } else if pen < 16 {
                    *to = (*to & 0x0FFF) | (u16::from(pen) << 12);
                }
            }
        }
    }

    /// Draws one monitor's picture into `rgba`, whose lines are `stride` pixels apart, from
    /// column `left` on.
    pub fn render(
        &mut self,
        mem: &Memory,
        monitor: Monitor,
        rgba: &mut [u8],
        stride: usize,
        left: usize,
    ) {
        self.pens.fill(0);
        match monitor {
            Monitor::Only => {
                self.layer(mem, 1, monitor);
                self.layer(mem, 0, monitor);
            }
            Monitor::One(n) => self.layer(mem, n, monitor),
        }
        self.sprites(mem, monitor);
        let Some(palette) = mem.palette.first_chunk::<0x1000>() else { return };
        let out = rgba.as_chunks_mut::<4>().0.chunks_exact_mut(stride);
        for (line, pens) in out.zip(self.pens.chunks_exact(self.width)) {
            for (to, &pen) in line[left..left + self.width].iter_mut().zip(pens) {
                *to = palette[usize::from(pen & 0x0FFF)];
                let shade = pen >> 12;
                if shade != 0 {
                    for level in &mut to[..3] {
                        *level =
                            (i16::from(*level) + SHADES[usize::from(shade)]).clamp(0, 255) as u8;
                    }
                }
            }
        }
    }
}
