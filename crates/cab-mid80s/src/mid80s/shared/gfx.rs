//! Tiles and sprites decoded to a byte a pixel, and the picture of pens they are drawn into.

/// Where each bit of a tile lies in its ROMs, in bits from the tile's start.
pub struct Layout<'a> {
    /// Width in pixels.
    pub w: usize,
    /// Height in pixels.
    pub h: usize,
    /// Tiles in the sheet.
    pub count: usize,
    /// The planes, the highest bit of a pixel first.
    pub planes: &'a [usize],
    /// Each column's bit.
    pub x: &'a [usize],
    /// Each row's bit.
    pub y: &'a [usize],
    /// Bits from one tile to the next.
    pub step: usize,
}

/// A sheet of tiles, a byte a pixel.
pub struct Gfx {
    w: usize,
    h: usize,
    mask: usize,
    count: usize,
    pix: Vec<u8>,
    /// Tiles whose pixels are all 0.
    empty: Vec<bool>,
}

impl Gfx {
    /// Decodes `rom`; bits past its end are 0.
    #[must_use]
    pub fn decode(rom: &[u8], l: &Layout) -> Self {
        let bit = |b: usize| rom.get(b >> 3).map_or(0, |v| (v >> (7 - (b & 7))) & 1);
        let mut pix = Vec::with_capacity(l.count * l.w * l.h);
        for tile in 0..l.count {
            let base = tile * l.step;
            for &y in &l.y[..l.h] {
                for &x in &l.x[..l.w] {
                    pix.push(l.planes.iter().fold(0, |v, &p| (v << 1) | bit(base + p + x + y)));
                }
            }
        }
        let empty = pix.chunks(l.w * l.h).map(|t| t.iter().all(|&p| p == 0)).collect();
        let mask = if l.count.is_power_of_two() { l.count - 1 } else { usize::MAX };
        Self { w: l.w, h: l.h, mask, count: l.count, pix, empty }
    }

    /// The number of tiles.
    #[must_use]
    pub fn count(&self) -> usize {
        self.count
    }

    #[inline]
    fn index(&self, code: usize) -> usize {
        if self.mask == usize::MAX { code % self.count } else { code & self.mask }
    }

    /// Tile `code`'s pixels, row by row.
    #[inline]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        let n = self.w * self.h;
        let i = self.index(code) * n;
        &self.pix[i..i + n]
    }

    /// Whether all of tile `code`'s pixels are 0.
    #[inline]
    #[must_use]
    pub fn is_empty(&self, code: usize) -> bool {
        self.empty[self.index(code)]
    }
}

/// `n` bits from `first`, `step` apart.
#[must_use]
pub fn steps(first: usize, n: usize, step: isize) -> Vec<usize> {
    (0..n as isize).map(|i| (first as isize + i * step) as usize).collect()
}

/// A rectangle of the bitmap: the first and last column, and the first and last row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    /// First column.
    pub x0: i32,
    /// Last column.
    pub x1: i32,
    /// First row.
    pub y0: i32,
    /// Last row.
    pub y1: i32,
}

/// Which pixels of a tile are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skip {
    /// None.
    Nothing,
    /// Those of one value.
    Pen(u8),
    /// Those whose bit is set.
    Mask(u32),
}

/// One tile to draw.
#[derive(Clone, Copy, Debug)]
pub struct Draw {
    /// The tile in its sheet.
    pub code: usize,
    /// The pen of its pixel 0.
    pub base: u16,
    /// Mirrored left to right.
    pub flip_x: bool,
    /// Mirrored top to bottom.
    pub flip_y: bool,
    /// Its left edge.
    pub x: i32,
    /// Its top edge.
    pub y: i32,
    /// The pixels left out.
    pub skip: Skip,
}

/// A picture of pens, in the coordinates the board counts in.
pub struct Bitmap {
    w: usize,
    h: usize,
    pens: Vec<u16>,
    /// The part on the screen.
    pub clip: Clip,
}

impl Bitmap {
    /// `w` by `h` pens, of which `clip` is on the screen.
    #[must_use]
    pub fn new(w: usize, h: usize, clip: Clip) -> Self {
        Self { w, h, pens: vec![0; w * h], clip }
    }

    /// Every pen becomes `pen`.
    pub fn fill(&mut self, pen: u16) {
        self.pens.fill(pen);
    }

    /// Row `y`'s pens.
    #[inline]
    pub fn row(&mut self, y: usize) -> &mut [u16] {
        &mut self.pens[y * self.w..(y + 1) * self.w]
    }

    /// The pen at `x`, `y`.
    #[inline]
    #[must_use]
    pub fn at(&self, x: usize, y: usize) -> u16 {
        self.pens[y * self.w + x]
    }

    /// Draws a tile inside `clip`.
    #[inline]
    pub fn draw(&mut self, gfx: &Gfx, clip: Clip, d: Draw) {
        let (w, h) = (gfx.w as i32, gfx.h as i32);
        let (x0, x1) = (d.x.max(clip.x0), (d.x + w - 1).min(clip.x1));
        let (y0, y1) = (d.y.max(clip.y0), (d.y + h - 1).min(clip.y1));
        if x0 > x1 || y0 > y1 || (d.skip == Skip::Pen(0) && gfx.is_empty(d.code)) {
            return;
        }
        debug_assert!(x1 < self.w as i32 && y1 < self.h as i32 && x0 >= 0 && y0 >= 0);
        let tile = gfx.tile(d.code);
        let n = (x1 - x0 + 1) as usize;
        let from = (x0 - d.x) as usize;
        for y in y0..=y1 {
            let ty = if d.flip_y { h - 1 - (y - d.y) } else { y - d.y } as usize;
            let src = &tile[ty * gfx.w..(ty + 1) * gfx.w];
            let at = y as usize * self.w + x0 as usize;
            let dst = &mut self.pens[at..at + n];
            if d.flip_x {
                let end = gfx.w - from;
                put(dst, src[end - n..end].iter().rev(), d.base, d.skip);
            } else {
                put(dst, src[from..from + n].iter(), d.base, d.skip);
            }
        }
    }

    /// Turns the visible part into RGBA through `palette`, upside down when `flip`.
    pub fn show(&self, palette: &[[u8; 4]], rgba: &mut [u8], flip: bool) {
        let c = self.clip;
        let n = (c.x1 - c.x0 + 1) as usize;
        for (i, out) in rgba.chunks_exact_mut(n * 4).enumerate() {
            let y = if flip { c.y1 as usize - i } else { c.y0 as usize + i };
            let row = &self.pens[y * self.w + c.x0 as usize..][..n];
            let out = out.as_chunks_mut::<4>().0;
            if flip {
                for (o, &p) in out.iter_mut().zip(row.iter().rev()) {
                    *o = palette[usize::from(p)];
                }
            } else {
                for (o, &p) in out.iter_mut().zip(row) {
                    *o = palette[usize::from(p)];
                }
            }
        }
    }
}

#[inline]
fn put<'a>(dst: &mut [u16], src: impl Iterator<Item = &'a u8>, base: u16, skip: Skip) {
    match skip {
        Skip::Nothing => {
            for (o, &p) in dst.iter_mut().zip(src) {
                *o = base + u16::from(p);
            }
        }
        Skip::Pen(t) => {
            for (o, &p) in dst.iter_mut().zip(src) {
                if p != t {
                    *o = base + u16::from(p);
                }
            }
        }
        Skip::Mask(m) => {
            for (o, &p) in dst.iter_mut().zip(src) {
                if (m >> (p & 31)) & 1 == 0 {
                    *o = base + u16::from(p);
                }
            }
        }
    }
}

/// Draws a tile map that repeats every `cols` by `rows` tiles, moved left by `scroll.0` and up by
/// `scroll.1` pixels; `tile` gives each cell's tile by column and row (its place is filled in here).
pub fn draw_map(
    bmp: &mut Bitmap,
    gfx: &Gfx,
    clip: Clip,
    (cols, rows): (usize, usize),
    scroll: (i32, i32),
    mut tile: impl FnMut(usize, usize) -> Option<Draw>,
) {
    let (tw, th) = (gfx.w as i32, gfx.h as i32);
    let (scroll_x, scroll_y) = scroll;
    for cy in (clip.y0 + scroll_y).div_euclid(th)..=(clip.y1 + scroll_y).div_euclid(th) {
        let row = cy.rem_euclid(rows as i32) as usize;
        for cx in (clip.x0 + scroll_x).div_euclid(tw)..=(clip.x1 + scroll_x).div_euclid(tw) {
            let col = cx.rem_euclid(cols as i32) as usize;
            if let Some(mut d) = tile(col, row) {
                d.x = cx * tw - scroll_x;
                d.y = cy * th - scroll_y;
                bmp.draw(gfx, clip, d);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIP: Clip = Clip { x0: 0, x1: 9, y0: 0, y1: 0 };
    const PLAIN: Draw =
        Draw { code: 0, base: 0, flip_x: false, flip_y: false, x: 0, y: 0, skip: Skip::Nothing };

    /// An 8 by 1 tile of two planes: 0 1 2 3 0 0 0 1.
    fn one_tile() -> Gfx {
        let x = steps(0, 8, 1);
        let l = Layout { w: 8, h: 1, count: 1, planes: &[0, 8], x: &x, y: &[0], step: 16 };
        Gfx::decode(&[0b0011_0000, 0b0101_0001], &l)
    }

    #[test]
    fn a_tile_is_decoded_drawn_flipped_and_clipped() {
        let gfx = one_tile();
        assert_eq!(gfx.tile(0), [0, 1, 2, 3, 0, 0, 0, 1]);
        let mut b = Bitmap::new(10, 1, CLIP);
        b.fill(9);
        let d = Draw { base: 16, x: -1, skip: Skip::Pen(0), ..PLAIN };
        b.draw(&gfx, CLIP, d);
        assert_eq!(b.row(0), [17, 18, 19, 9, 9, 9, 17, 9, 9, 9]);
        b.fill(9);
        b.draw(&gfx, CLIP, Draw { flip_x: true, x: 4, skip: Skip::Mask(0b1001), ..d });
        assert_eq!(b.row(0), [9, 9, 9, 9, 17, 9, 9, 9, 9, 18]);
    }

    #[test]
    fn a_map_repeats_on_both_sides() {
        let gfx = one_tile();
        let mut b = Bitmap::new(10, 1, CLIP);
        draw_map(&mut b, &gfx, CLIP, (1, 1), (6, 0), |_, _| Some(PLAIN));
        assert_eq!(b.row(0), [0, 1, 0, 1, 2, 3, 0, 0, 0, 1]);
    }
}
