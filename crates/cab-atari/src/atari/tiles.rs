//! Tiles decoded to a byte a pixel, rows of them, and the palettes of Atari's boards.

/// Where a tile's bits are: each list gives bit places, the most significant plane first.
#[derive(Clone, Copy, Debug)]
pub struct Layout<'a> {
    /// The bit planes, most significant first.
    pub planes: &'a [usize],
    /// Each column.
    pub x: &'a [usize],
    /// Each row.
    pub y: &'a [usize],
    /// From one tile to the next.
    pub step: usize,
}

/// A set of tiles.
#[derive(Clone, Debug)]
pub struct Tiles {
    /// Pixels across.
    pub width: usize,
    /// Pixels down.
    pub height: usize,
    /// Colours in one palette row.
    pub pens: u16,
    count: u32,
    pixels: Vec<u8>,
    /// Tiles with a pen that is drawn.
    seen: Vec<bool>,
}

impl Tiles {
    /// Decodes `count` tiles of `rom`.
    #[must_use]
    pub fn decode(rom: &[u8], count: usize, layout: &Layout<'_>) -> Self {
        let (w, h) = (layout.x.len(), layout.y.len());
        let mut pixels = Vec::with_capacity(count * w * h);
        for tile in 0..count {
            for y in layout.y {
                for x in layout.x {
                    let at = tile * layout.step + y + x;
                    let pen = layout.planes.iter().fold(0, |pen, p| {
                        let bit = at + p;
                        let b = rom.get(bit / 8).copied().unwrap_or(0);
                        pen << 1 | (b >> (7 - bit % 8)) & 1
                    });
                    pixels.push(pen);
                }
            }
        }
        Self::from_pixels(w, h, 1 << layout.planes.len(), pixels)
    }

    /// Tiles of `width` by `height` given pixels.
    #[must_use]
    pub fn from_pixels(width: usize, height: usize, pens: u16, pixels: Vec<u8>) -> Self {
        let size = width * height;
        let seen: Vec<bool> = pixels.chunks(size).map(|t| t.iter().any(|&p| p != 0)).collect();
        Self { width, height, pens, count: seen.len() as u32, pixels, seen }
    }

    /// The four-plane 8x8 tiles of most boards: a quarter of `rom` for each plane, the lowest first.
    #[must_use]
    pub fn planar4(rom: &[u8]) -> Self {
        let q = rom.len() / 4 * 8;
        const X: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
        const Y: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];
        let layout = Layout { planes: &[q * 3, q * 2, q, 0], x: &X, y: &Y, step: 64 };
        Self::decode(rom, rom.len() / 32, &layout)
    }

    /// The four-plane 8x8 tiles of the later boards, whose first quarter is the highest plane.
    /// The ROMs hold them inverted.
    #[must_use]
    pub fn inverted4(rom: &[u8]) -> Self {
        let rom: Vec<u8> = rom.iter().map(|b| !b).collect();
        let q = rom.len() / 4 * 8;
        let layout = Layout {
            planes: &[0, q, q * 2, q * 3],
            x: &[0, 1, 2, 3, 4, 5, 6, 7],
            y: &[0, 8, 16, 24, 32, 40, 48, 56],
            step: 64,
        };
        Self::decode(&rom, rom.len() / 32, &layout)
    }

    /// The four-plane 8x8 tiles that have two pixels to a byte.
    #[must_use]
    pub fn packed4(rom: &[u8]) -> Self {
        let pixels = rom.iter().flat_map(|b| [b >> 4, b & 15]).collect();
        Self::from_pixels(8, 8, 16, pixels)
    }

    /// The four-plane 8x8 tiles whose halves hold every other two pixels.
    #[must_use]
    pub fn halves4(rom: &[u8]) -> Self {
        let h = rom.len() / 2 * 8;
        let layout = Layout {
            planes: &[0, 1, 2, 3],
            x: &[h, h + 4, 0, 4, h + 8, h + 12, 8, 12],
            y: &[0, 16, 32, 48, 64, 80, 96, 112],
            step: 128,
        };
        Self::decode(rom, rom.len() / 32, &layout)
    }

    /// The two-plane 8x8 characters of most boards: 16 bytes each, four pixels a byte.
    #[must_use]
    pub fn alpha(rom: &[u8]) -> Self {
        const X: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
        const Y: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];
        let layout = Layout { planes: &[0, 4], x: &X, y: &Y, step: 128 };
        Self::decode(rom, rom.len() / 16, &layout)
    }

    /// The same tiles, of which `pen` is the one that is not drawn instead of 0.
    #[must_use]
    pub fn with_transparent(mut self, pen: u8) -> Self {
        let tiles = self.pixels.chunks(self.width * self.height);
        self.seen = tiles.map(|t| t.iter().any(|&p| p != pen)).collect();
        self
    }

    #[inline(always)]
    const fn index(&self, tile: u32) -> usize {
        (if self.count.is_power_of_two() { tile & (self.count - 1) } else { tile % self.count })
            as usize
    }

    /// Tile `tile`'s pixels, or `None` when it has only the pen that is not drawn.
    #[inline(always)]
    #[must_use]
    pub fn visible(&self, tile: u32) -> Option<&[u8]> {
        let i = self.index(tile);
        let size = self.width * self.height;
        self.seen[i].then(|| &self.pixels[i * size..(i + 1) * size])
    }

    /// Row `y` of tile `tile`.
    #[inline(always)]
    #[must_use]
    pub fn row(&self, tile: u32, y: usize) -> &[u8] {
        let at = self.index(tile) * self.width * self.height + y * self.width;
        &self.pixels[at..at + self.width]
    }
}

/// One place of a playfield: its tile, its first palette entry, and whether it is mirrored.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    /// The tile.
    pub tile: u32,
    /// The palette entry of its pen 0.
    pub color: u16,
    /// Mirrored left to right.
    pub flip: bool,
}

/// Fills `line` with an opaque row of 8-pixel tiles, scrolled left by `scroll`; `cell(n)` gives
/// the one at column `n` (which wraps at the caller), `y` the row in the tiles.
#[inline(always)]
pub fn playfield_row(
    line: &mut [u16],
    tiles: &Tiles,
    scroll: usize,
    y: usize,
    mut cell: impl FnMut(usize) -> Cell,
) {
    let mut skip = scroll & 7;
    let mut column = scroll >> 3;
    let mut rest = line;
    while !rest.is_empty() {
        let n = (8 - skip).min(rest.len());
        let (out, after) = rest.split_at_mut(n);
        let c = cell(column);
        let src = tiles.row(c.tile, y);
        if c.flip {
            for (d, &p) in out.iter_mut().zip(src[..8 - skip].iter().rev()) {
                *d = c.color + u16::from(p);
            }
        } else {
            for (d, &p) in out.iter_mut().zip(&src[skip..]) {
                *d = c.color + u16::from(p);
            }
        }
        skip = 0;
        column += 1;
        rest = after;
    }
}

/// Puts a row of 8-pixel tiles over `line` where their pen is not 0; the rest as
/// [`playfield_row`].
#[inline(always)]
pub fn overlay_row(
    line: &mut [u16],
    tiles: &Tiles,
    scroll: usize,
    y: usize,
    mut cell: impl FnMut(usize) -> Cell,
) {
    let mut skip = scroll & 7;
    let mut column = scroll >> 3;
    let mut rest = line;
    while !rest.is_empty() {
        let n = (8 - skip).min(rest.len());
        let (out, after) = rest.split_at_mut(n);
        let c = cell(column);
        if tiles.visible(c.tile).is_some() {
            let src = tiles.row(c.tile, y);
            for (i, d) in out.iter_mut().enumerate() {
                let p = src[if c.flip { 7 - skip - i } else { skip + i }];
                if p != 0 {
                    *d = c.color + u16::from(p);
                }
            }
        }
        skip = 0;
        column += 1;
        rest = after;
    }
}

/// Nothing is drawn here: what a row over others starts with, for [`overlay_wide`].
pub const CLEAR: u16 = 0xFFFF;

/// Fills `line` with `half`, each pixel twice.
#[inline]
pub fn widen(line: &mut [u16], half: &[u16]) {
    for (pair, &p) in line.as_chunks_mut::<2>().0.iter_mut().zip(half) {
        *pair = [p; 2];
    }
}

/// Puts `half`, each pixel twice, over `line` where it is not [`CLEAR`].
#[inline]
pub fn overlay_wide(line: &mut [u16], half: &[u16]) {
    for (pair, &p) in line.as_chunks_mut::<2>().0.iter_mut().zip(half) {
        if p != CLEAR {
            *pair = [p; 2];
        }
    }
}

/// Puts the characters' row over `line`: `cell(n)` gives the tile, its palette entry and whether
/// its pen 0 is drawn too.
#[inline(always)]
pub fn alpha_row(
    line: &mut [u16],
    tiles: &Tiles,
    y: usize,
    mut cell: impl FnMut(usize) -> (u32, u16, bool),
) {
    for (n, out) in line.chunks_mut(8).enumerate() {
        let (tile, color, opaque) = cell(n);
        if opaque {
            for (d, &p) in out.iter_mut().zip(tiles.row(tile, y)) {
                *d = color + u16::from(p);
            }
        } else if tiles.visible(tile).is_some() {
            for (d, &p) in out.iter_mut().zip(tiles.row(tile, y)) {
                if p != 0 {
                    *d = color + u16::from(p);
                }
            }
        }
    }
}

/// A colour word with four bits each of intensity, red, green and blue (`palette_device`'s
/// `IRGB_4444`: the intensity scales the others).
#[must_use]
pub fn irgb4444(v: u16) -> [u8; 4] {
    let nibble = |s: u32| u32::from(v >> s & 15) * 17;
    let i = nibble(12);
    let c = |s| ((i * nibble(s)) >> 8) as u8;
    [c(8), c(4), c(0), 0xFF]
}

/// A colour word with one bit of intensity and five each of red, green and blue
/// (`IRGB_1555`: the intensity is the lowest bit of all three).
#[must_use]
pub fn irgb1555(v: u16) -> [u8; 4] {
    let i = v >> 15;
    let c = |s: u32| {
        let six = ((v >> s & 31) << 1 | i) as u8;
        six << 2 | six >> 4
    };
    [c(10), c(5), c(0), 0xFF]
}

/// A colour word with five bits each of red, green and blue.
#[must_use]
pub fn rgb555(v: u16) -> [u8; 4] {
    let c = |s: u32| {
        let five = (v >> s & 31) as u8;
        five << 3 | five >> 2
    };
    [c(10), c(5), c(0), 0xFF]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scrolled_row_starts_inside_its_first_tile_and_mirrors_whole_tiles() {
        let tiles = Tiles::from_pixels(8, 1, 16, (0..8).chain(8..16).collect());
        let mut line = [0u16; 12];
        playfield_row(&mut line, &tiles, 3, 0, |n| Cell { tile: n as u32, color: 0, flip: n == 1 });
        assert_eq!(line, [3, 4, 5, 6, 7, 15, 14, 13, 12, 11, 10, 9]);
        playfield_row(&mut line, &tiles, 3, 0, |_| Cell { tile: 0, color: 0x10, flip: true });
        assert_eq!(line[..6], [0x14, 0x13, 0x12, 0x11, 0x10, 0x17]);
    }

    #[test]
    fn a_half_row_is_drawn_twice_as_wide() {
        let mut line = [0; 4];
        widen(&mut line, &[5, 6]);
        assert_eq!(line, [5, 5, 6, 6]);
        overlay_wide(&mut line, &[CLEAR, 7]);
        assert_eq!(line, [5, 5, 7, 7]);
    }

    #[test]
    fn an_overlay_leaves_what_is_under_pen_0() {
        let tiles = Tiles::from_pixels(8, 1, 16, vec![0, 1, 2, 3, 0, 0, 0, 7]);
        let mut line = [9u16; 12];
        overlay_row(&mut line, &tiles, 2, 0, |n| Cell { tile: 0, color: 0x20, flip: n == 1 });
        assert_eq!(line, [0x22, 0x23, 9, 9, 9, 0x27, 0x27, 9, 9, 9, 0x23, 0x22]);
    }

    #[test]
    fn characters_leave_pen_0_clear_unless_they_are_opaque() {
        let tiles = Tiles::from_pixels(8, 1, 4, vec![0, 1, 2, 3, 0, 0, 0, 0]);
        let mut line = [9u16; 16];
        alpha_row(&mut line, &tiles, 0, |n| (0, 0x20, n == 1));
        assert_eq!(line[..5], [9, 0x21, 0x22, 0x23, 9]);
        assert_eq!(line[8..13], [0x20, 0x21, 0x22, 0x23, 0x20]);
    }

    #[test]
    fn colours_have_their_intensity() {
        assert_eq!(irgb4444(0xFFFF), [254, 254, 254, 255]);
        assert_eq!(irgb4444(0x0FFF), [0, 0, 0, 255]);
        assert_eq!(irgb1555(0xFFFF), [255, 255, 255, 255]);
        assert_eq!(irgb1555(0x7C00), [251, 0, 0, 255]);
    }
}
