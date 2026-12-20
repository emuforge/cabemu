//! What the boards' pictures share: tile decoding and line buffers.

use cab_board::VideoFrame;
use cab_dataeast::dataeast::shared::{DecoLine, DecodedGfx};
use forge_state::{StateIo, Stateful};

use super::arm::merge;

/// Visible pixels a line.
pub const WIDTH: usize = 320;
/// Visible lines.
pub const HEIGHT: usize = 240;
/// The first visible raster line.
pub const TOP: i32 = 8;

/// One line of tilemap pixels being put together.
#[derive(Clone, Debug)]
pub struct Line {
    /// Palette index of each pixel.
    pub pens: [u16; WIDTH],
    /// The priority bits of the layers drawn at each pixel.
    pub pri: [u8; WIDTH],
}

impl Line {
    /// A line of palette index `pen`.
    #[must_use]
    pub const fn new(pen: u16) -> Self {
        Self { pens: [pen; WIDTH], pri: [0; WIDTH] }
    }

    /// The line as a playfield's target.
    pub fn out(&mut self) -> DecoLine<'_> {
        DecoLine { pens: &mut self.pens, pri: &mut self.pri }
    }
}

/// A playfield's scroll RAM: 32 bits wide to the processor, 16 to the tilemap chip.
#[derive(Clone, Debug)]
pub struct ScrollRam {
    ram: Vec<u32>,
    words: Vec<u16>,
}

impl ScrollRam {
    /// Scroll RAM of `len` words (a power of two, at least 1,024).
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self { ram: vec![0; len], words: vec![0; len] }
    }

    /// Clears it.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.words.fill(0);
    }

    /// What the chip reads.
    #[inline]
    #[must_use]
    pub fn words(&self) -> &[u16] {
        &self.words
    }

    /// The processor reads word `at`.
    #[inline]
    #[must_use]
    pub fn read(&self, at: usize) -> u32 {
        self.ram[at & (self.ram.len() - 1)]
    }

    /// The processor writes word `at`.
    #[inline]
    pub fn write(&mut self, at: usize, data: u32, mask: u32) {
        let at = at & (self.ram.len() - 1);
        self.ram[at] = merge(self.ram[at], data, mask);
        self.words[at] = self.ram[at] as u16;
    }
}

impl Stateful for ScrollRam {
    fn state(&mut self, io: &mut StateIo) {
        u32::states(&mut self.ram, io);
        if io.loading() {
            self.words.iter_mut().zip(&self.ram).for_each(|(w, r)| *w = *r as u16);
        }
    }
}

/// The picture, drawn from the top as far as the beam has come when a register changes.
#[derive(Clone, Debug)]
pub struct Picture {
    /// RGBA pixels.
    pub rgba: Vec<u8>,
    /// The first visible line not drawn yet.
    next: usize,
}

impl Default for Picture {
    fn default() -> Self {
        Self { rgba: [0, 0, 0, 0xFF].repeat(WIDTH * HEIGHT), next: 0 }
    }
}

impl Picture {
    /// The visible lines to draw now that the beam is at raster line `line` and `along` thousandths
    /// of it: those above, and this one once its visible part (320 of 442 clocks) is past.
    pub fn due(&mut self, line: u32, along: u32) -> std::ops::Range<usize> {
        let end = line as i32 - TOP + i32::from(along > 723);
        let end = (end.max(0) as usize).min(HEIGHT);
        let from = self.next;
        self.next = from.max(end);
        from..self.next
    }

    /// The lines left at the end of the frame, after which the next one starts from the top.
    pub fn rest(&mut self) -> std::ops::Range<usize> {
        let from = core::mem::take(&mut self.next);
        from..HEIGHT
    }

    /// Visible line `y`, a pixel at a time.
    pub fn line(&mut self, y: usize) -> &mut [[u8; 4]] {
        &mut self.rgba.as_chunks_mut::<4>().0[y * WIDTH..][..WIDTH]
    }

    /// The whole picture.
    #[must_use]
    pub fn frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: WIDTH as u32, height: HEIGHT as u32, rgba: &self.rgba }
    }
}

/// Decodes `count` tiles of `rom` (MAME's `gfx_layout`: bit offsets of each plane, the highest
/// first, each column and each line, and from one tile to the next).
#[must_use]
pub fn decode(
    rom: &[u8],
    count: usize,
    planes: &[usize],
    xs: &[usize],
    ys: &[usize],
    next: usize,
) -> DecodedGfx {
    let (width, height) = (xs.len(), ys.len());
    let mut pixels = vec![0u8; count * width * height];
    for (p, &plane) in planes.iter().enumerate() {
        let bit = 1u8 << (planes.len() - 1 - p);
        for (tile, out) in pixels.chunks_exact_mut(width * height).enumerate() {
            for (&y, out) in ys.iter().zip(out.chunks_exact_mut(width)) {
                let at = tile * next + plane + y;
                for (&x, out) in xs.iter().zip(out) {
                    let at = at + x;
                    if rom.get(at >> 3).is_some_and(|b| b >> (7 - (at & 7)) & 1 != 0) {
                        *out |= bit;
                    }
                }
            }
        }
    }
    DecodedGfx { width, height, count, pixels }
}

/// `0, step, 2 * step, ...`
#[must_use]
pub const fn steps<const N: usize>(from: usize, step: usize) -> [usize; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + i * step;
        i += 1;
    }
    out
}

/// The columns of Data East's 16x16 tiles: the second 8 of `bytes` a line come first.
#[must_use]
pub fn wide(bytes: usize) -> [usize; 16] {
    let mut xs = steps::<16>(0, 1);
    for x in 0..8 {
        xs[x] = 16 * 8 * bytes + x;
        xs[x + 8] = x;
    }
    xs
}

/// Data East's 8x8 and 16x16 tiles of `2 * pairs` planes, a pair in each part of `rom`, the last
/// part's the highest.
#[must_use]
pub fn decode_pairs(rom: &[u8], pairs: usize, size: usize) -> DecodedGfx {
    let part = rom.len() * 8 / pairs;
    let planes: Vec<usize> = (0..pairs).rev().flat_map(|p| [p * part + 8, p * part]).collect();
    if size == 8 {
        decode(rom, part / 128, &planes, &steps::<8>(0, 1), &steps::<8>(0, 16), 128)
    } else {
        decode(rom, part / 512, &planes, &wide(2), &steps::<16>(0, 16), 512)
    }
}

/// `level / 256` of `src` over the rest of `dst`, as MAME's `alpha_blend_r32`: each channel
/// rounds down, and the byte that is not a channel stays 255.
#[inline(always)]
#[must_use]
pub const fn blend(dst: u32, src: u32, level: u32) -> u32 {
    let keep = 256 - level;
    let pair = (((src & 0x00FF_00FF) * level + (dst & 0x00FF_00FF) * keep) >> 8) & 0x00FF_00FF;
    let mid = (((src & 0xFF00) * level + (dst & 0xFF00) * keep) >> 8) & 0xFF00;
    0xFF00_0000 | pair | mid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_weighs_each_channel_by_itself_and_rounds_down() {
        assert_eq!(blend(0xFF00_0000, 0xFFFF_FFFF, 255), 0xFFFE_FEFE);
        assert_eq!(blend(0xFF10_20FF, 0xFF30_4000, 128), 0xFF20_307F);
        assert_eq!(blend(0xFF12_3456, 0xFFFF_FFFF, 0), 0xFF12_3456);
    }

    #[test]
    fn a_tile_line_has_its_left_half_in_the_later_bytes() {
        // Tile 0, line 0: plane 0 (first byte of a pair) of the left half set, in the low part.
        let mut rom = vec![0u8; 256];
        rom[32] = 0xFF;
        rom[128] = 0x80;
        let gfx = decode_pairs(&rom, 2, 16);
        assert_eq!(gfx.count, 2);
        assert_eq!(gfx.tile(0)[..9], [1, 1, 1, 1, 1, 1, 1, 1, 4]);
    }
}
