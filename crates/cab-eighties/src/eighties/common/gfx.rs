//! Tiles, sprites and the picture: graphics ROMs decoded to a byte a dot, drawn into a picture of
//! pen numbers with a priority byte a dot, whose pens become colours at the end.

/// Where a graphics ROM keeps the bits of a tile, as bit addresses (bit 0 is a byte's highest).
#[derive(Clone, Copy, Debug)]
pub struct Layout<'a> {
    /// A bit plane's offset, the highest bit of the pen first.
    pub planes: &'a [u32],
    /// Each column's offset.
    pub x: &'a [u32],
    /// Each row's offset.
    pub y: &'a [u32],
    /// From one tile to the next.
    pub step: u32,
}

/// `N` offsets from `from`, `by` apart.
#[must_use]
pub const fn steps<const N: usize>(from: u32, by: u32) -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + i as u32 * by;
        i += 1;
    }
    out
}

/// The tiles of 8 and of 16 dots square of Taito's boards of the mid 1980s: two bit planes in each
/// half of `rom`, whose outputs are `inverted` on most of them.
#[must_use]
pub fn taito_sheets(rom: &[u8], inverted: bool) -> [Sheet; 2] {
    let turn = if inverted { 0xFF } else { 0 };
    let rom: Vec<u8> = rom.iter().map(|b| b ^ turn).collect();
    let half = rom.len() as u32 * 4;
    let planes = [half, half + 4, 0, 4];
    let x: [u32; 16] = std::array::from_fn(|i| {
        let i = i as u32;
        (3 - (i & 3)) + (i >> 2 & 1) * 8 + (i >> 3) * 128
    });
    let y: [u32; 16] = std::array::from_fn(|i| (i as u32 & 7) * 16 + (i as u32 >> 3) * 256);
    [(8, 128), (16, 512)].map(|(n, step)| {
        let layout = Layout { planes: &planes, x: &x[..n], y: &y[..n], step };
        Sheet::decode(&rom, rom.len() * 8 / step as usize / 2, &layout)
    })
}

/// The tiles of 8 dots square, or with `big` of 16, of boards that keep four dots of two planes in a
/// byte: `planes` are the offsets, and `turn` is what the ROMs' outputs are turned with.
#[must_use]
pub fn packed_sheet(rom: &[u8], planes: &[u32], big: bool, count: usize, turn: u8) -> Sheet {
    let rom: Vec<u8> = rom.iter().map(|b| b ^ turn).collect();
    let x: [u32; 16] = std::array::from_fn(|i| {
        let i = i as u32;
        (i & 3) + (i >> 2 & 1) * 8 + (i >> 3) * 128
    });
    let y: [u32; 16] = std::array::from_fn(|i| (i as u32 & 7) * 16 + (i as u32 >> 3) * 256);
    let (n, step) = if big { (16, 512) } else { (8, 128) };
    Sheet::decode(&rom, count, &Layout { planes, x: &x[..n], y: &y[..n], step })
}

/// Decoded tiles of one size.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    /// A tile's width and height.
    pub w: usize,
    /// Its height.
    pub h: usize,
    mask: usize,
    dots: Vec<u8>,
    /// The pens each tile uses, as bits; pens over 31 count as 31.
    used: Vec<u32>,
}

impl Sheet {
    /// The first `count` tiles of `rom`, filled up to a power of two with blank ones that use pen 0.
    #[must_use]
    pub fn decode(rom: &[u8], count: usize, layout: &Layout<'_>) -> Self {
        let (w, h) = (layout.x.len(), layout.y.len());
        let size = count.next_power_of_two().max(1);
        let mut dots = vec![0; size * w * h];
        for (n, tile) in dots.chunks_exact_mut(w * h).take(count).enumerate() {
            let base = n * layout.step as usize;
            for (row, &y) in tile.chunks_exact_mut(w).zip(layout.y) {
                for (dot, &x) in row.iter_mut().zip(layout.x) {
                    *dot = layout.planes.iter().fold(0, |pen, &p| {
                        let bit = base + (p + x + y) as usize;
                        let byte = rom.get(bit / 8).copied().unwrap_or(0);
                        pen << 1 | byte >> (7 - bit % 8) & 1
                    });
                }
            }
        }
        Self::from_dots(dots, w, h)
    }

    /// Tiles already a byte a dot, a power of two of them.
    #[must_use]
    pub fn from_dots(dots: Vec<u8>, w: usize, h: usize) -> Self {
        let count = dots.len() / (w * h);
        assert!(count.is_power_of_two(), "a power of two of tiles");
        let used = dots
            .chunks_exact(w * h)
            .map(|t| t.iter().fold(0, |m, &p| m | 1 << p.min(31)))
            .collect();
        Self { w, h, mask: count - 1, dots, used }
    }

    /// The number of tiles.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.mask + 1
    }

    /// Tile `code`'s dots.
    #[inline]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        let n = self.w * self.h;
        let at = (code & self.mask) * n;
        &self.dots[at..at + n]
    }

    /// The pens tile `code` uses, as bits.
    #[inline]
    #[must_use]
    pub fn used(&self, code: usize) -> u32 {
        self.used[code & self.mask]
    }
}

/// A rectangle: from `x0`, `y0` up to but not `x1`, `y1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    /// The first column.
    pub x0: i32,
    /// The first row.
    pub y0: i32,
    /// The column after the last.
    pub x1: i32,
    /// The row after the last.
    pub y1: i32,
}

impl Clip {
    /// The columns `x0..x1` of the rows `y0..y1`.
    #[must_use]
    pub const fn new(x0: i32, x1: i32, y0: i32, y1: i32) -> Self {
        Self { x0, y0, x1, y1 }
    }
}

/// A tile as it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile {
    /// Its number in the sheet.
    pub code: usize,
    /// The pen of its dots of value 0.
    pub pen: u16,
    /// The dot values that are not drawn, as bits.
    pub clear: u32,
    /// Bits set in the priorities of the dots drawn.
    pub mark: u8,
    /// Mirrored left to right.
    pub fx: bool,
    /// Mirrored top to bottom.
    pub fy: bool,
}

/// The pens transparent for every value.
pub const ALL: u32 = u32::MAX;

/// A picture of pen numbers.
#[derive(Clone, Debug)]
pub struct Picture {
    w: usize,
    /// The pens, row by row.
    pub pens: Vec<u16>,
    /// A priority byte a dot.
    pub over: Vec<u8>,
}

impl Picture {
    /// `w` by `h` dots.
    #[must_use]
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, pens: vec![0; w * h], over: vec![0; w * h] }
    }

    /// The width.
    #[must_use]
    pub const fn width(&self) -> usize {
        self.w
    }

    /// Every dot `pen`, with priority 0.
    pub fn fill(&mut self, pen: u16) {
        self.pens.fill(pen);
        self.over.fill(0);
    }

    /// Draws a tile's dots with `put(pen on the picture, priority, new pen)`.
    #[inline(always)]
    fn each(
        &mut self,
        clip: Clip,
        sheet: &Sheet,
        t: Tile,
        x: i32,
        y: i32,
        put: impl Fn(&mut u16, &mut u8, u16),
    ) {
        let used = sheet.used(t.code);
        if used & !t.clear == 0 {
            return;
        }
        let (w, h) = (sheet.w as i32, sheet.h as i32);
        let (x0, x1) = (x.max(clip.x0), (x + w).min(clip.x1));
        let (y0, y1) = (y.max(clip.y0), (y + h).min(clip.y1));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let dots = sheet.tile(t.code);
        let solid = used & t.clear == 0;
        let n = (x1 - x0) as usize;
        for dy in y0..y1 {
            let row = if t.fy { h - 1 - (dy - y) } else { dy - y } as usize * sheet.w;
            let to = dy as usize * self.w + x0 as usize;
            let (pens, over) = (&mut self.pens[to..to + n], &mut self.over[to..to + n]);
            let out = pens.iter_mut().zip(over);
            if t.fx {
                let from = row + (x + w - x1) as usize;
                let src = dots[from..from + n].iter().rev();
                span(out, src, t, solid, &put);
            } else {
                let from = row + (x0 - x) as usize;
                span(out, dots[from..from + n].iter(), t, solid, &put);
            }
        }
    }

    /// Draws a tile at `x`, `y`.
    pub fn tile(&mut self, clip: Clip, sheet: &Sheet, t: Tile, x: i32, y: i32) {
        if t.mark == 0 {
            self.each(clip, sheet, t, x, y, |pen, _, new| *pen = new);
        } else {
            self.each(clip, sheet, t, x, y, |pen, over, new| {
                *pen = new;
                *over |= t.mark;
            });
        }
    }

    /// Draws a sprite's dots where the bit numbered by the priority is not in `under`. A dot that a
    /// sprite has had, shown or not, is closed to later ones.
    pub fn sprite(&mut self, clip: Clip, sheet: &Sheet, t: Tile, x: i32, y: i32, under: u32) {
        let under = under | 1 << 31;
        self.each(clip, sheet, t, x, y, |pen, over, new| {
            if under >> (*over & 31) & 1 == 0 {
                *pen = new;
            }
            *over = 31;
        });
    }

    /// Draws a tile at `at`, `zoom` times its size (65,536 = once) across and down.
    pub fn zoomed(
        &mut self,
        clip: Clip,
        sheet: &Sheet,
        t: Tile,
        (x, y): (i32, i32),
        (zoom_x, zoom_y): (u32, u32),
    ) {
        if sheet.used(t.code) & !t.clear == 0 {
            return;
        }
        let size = |zoom: u32, dots: usize| ((zoom as usize * dots + 0x8000) >> 16) as i32;
        let (w, h) = (size(zoom_x, sheet.w), size(zoom_y, sheet.h));
        if w < 1 || h < 1 {
            return;
        }
        let (step_x, step_y) = ((sheet.w << 16) / w as usize, (sheet.h << 16) / h as usize);
        let (x0, x1) = (x.max(clip.x0), (x + w).min(clip.x1));
        let (y0, y1) = (y.max(clip.y0), (y + h).min(clip.y1));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let dots = sheet.tile(t.code);
        for dy in y0..y1 {
            let line = if t.fy { y + h - 1 - dy } else { dy - y } as usize;
            let row = &dots[((line * step_y) >> 16) * sheet.w..][..sheet.w];
            let to = dy as usize * self.w;
            let out = &mut self.pens[to + x0 as usize..to + x1 as usize];
            for (dx, pen) in (x0..x1).zip(out) {
                let col = if t.fx { x + w - 1 - dx } else { dx - x } as usize;
                let d = row[(col * step_x) >> 16];
                if t.clear >> d.min(31) & 1 == 0 {
                    *pen = t.pen + u16::from(d);
                }
            }
        }
    }

    /// Draws a map of `cols` by `rows` tiles that wraps round, moved left by `scroll_x` and up by
    /// `scroll_y`. Each has one value for the whole map, or one for each of an equal share of its
    /// rows and columns (only one of the two may have several).
    pub fn map(
        &mut self,
        clip: Clip,
        sheet: &Sheet,
        (cols, rows): (usize, usize),
        scroll_x: &[i32],
        scroll_y: &[i32],
        tile: impl Fn(usize, usize) -> Tile,
    ) {
        let (w, h) = (sheet.w as i32, sheet.h as i32);
        let (map_w, map_h) = (cols as i32 * w, rows as i32 * h);
        debug_assert!(scroll_x.len() == 1 || scroll_y.len() == 1);
        // Strips of columns (a value each of `scroll_y`) and rows (of `scroll_x`), in map dots.
        let strip_w = map_w / scroll_y.len() as i32;
        let strip_h = map_h / scroll_x.len() as i32;
        for (i, &sy) in scroll_y.iter().enumerate() {
            for (j, &sx) in scroll_x.iter().enumerate() {
                let (mx, my) = (i as i32 * strip_w, j as i32 * strip_h);
                let left = (mx - sx - clip.x0).rem_euclid(map_w) + clip.x0;
                let top = (my - sy - clip.y0).rem_euclid(map_h) + clip.y0;
                for x in [left - map_w, left] {
                    for y in [top - map_h, top] {
                        let c = Clip {
                            x0: clip.x0.max(x),
                            y0: clip.y0.max(y),
                            x1: clip.x1.min(x + strip_w),
                            y1: clip.y1.min(y + strip_h),
                        };
                        if c.x0 >= c.x1 || c.y0 >= c.y1 {
                            continue;
                        }
                        for row in (c.y0 - y + my) / h..=(c.y1 - 1 - y + my) / h {
                            for col in (c.x0 - x + mx) / w..=(c.x1 - 1 - x + mx) / w {
                                let (tx, ty) = (x - mx + col * w, y - my + row * h);
                                let t = tile(col as usize, row as usize);
                                self.tile(c, sheet, t, tx, ty);
                            }
                        }
                    }
                }
            }
        }
    }

    /// The part `view` in `colours` (a power of two of them), turned round when `flip` is set.
    pub fn show(&self, view: Clip, colours: &[[u8; 4]], flip: bool, rgba: &mut [u8]) {
        let mask = colours.len() - 1;
        assert!(colours.len().is_power_of_two(), "a power of two of colours");
        let n = (view.x1 - view.x0) as usize;
        for (i, out) in rgba.chunks_exact_mut(n * 4).enumerate() {
            let y = if flip { view.y1 - 1 - i as i32 } else { view.y0 + i as i32 };
            let at = y as usize * self.w + view.x0 as usize;
            let row = &self.pens[at..at + n];
            let out = out.as_chunks_mut::<4>().0;
            if flip {
                for (o, &p) in out.iter_mut().rev().zip(row) {
                    *o = colours[usize::from(p) & mask];
                }
            } else {
                for (o, &p) in out.iter_mut().zip(row) {
                    *o = colours[usize::from(p) & mask];
                }
            }
        }
    }
}

#[inline(always)]
fn span<'a>(
    out: impl Iterator<Item = (&'a mut u16, &'a mut u8)>,
    dots: impl Iterator<Item = &'a u8>,
    t: Tile,
    solid: bool,
    put: &impl Fn(&mut u16, &mut u8, u16),
) {
    if solid {
        for ((pen, over), &d) in out.zip(dots) {
            put(pen, over, t.pen + u16::from(d));
        }
    } else {
        for ((pen, over), &d) in out.zip(dots) {
            if t.clear >> d.min(31) & 1 == 0 {
                put(pen, over, t.pen + u16::from(d));
            }
        }
    }
}

/// An opaque colour.
#[must_use]
pub const fn rgb(r: u8, g: u8, b: u8) -> [u8; 4] {
    [r, g, b, 0xFF]
}

/// A colour of four bits each.
#[must_use]
pub const fn rgb444(r: u8, g: u8, b: u8) -> [u8; 4] {
    rgb((r & 15) * 17, (g & 15) * 17, (b & 15) * 17)
}

/// A colour of five bits each.
#[must_use]
pub const fn rgb555(r: u8, g: u8, b: u8) -> [u8; 4] {
    const fn wide(v: u8) -> u8 {
        (v & 31) << 3 | (v & 31) >> 2
    }
    rgb(wide(r), wide(g), wide(b))
}

/// The level of a nibble on resistors of 2,200, 1,000, 470 and 220 ohms.
#[must_use]
pub const fn resistors4(v: u8) -> u8 {
    0x0E * (v & 1) + 0x1F * (v >> 1 & 1) + 0x43 * (v >> 2 & 1) + 0x8F * (v >> 3 & 1)
}

/// A colour of a PROM's byte on resistors of 1,000, 470 and 220 ohms: three bits of red, three of
/// green, and two of blue on the last two.
#[must_use]
pub const fn rgb332(v: u8) -> [u8; 4] {
    const fn level(v: u8) -> u8 {
        (v & 1) * 0x21 + (v >> 1 & 1) * 0x47 + (v >> 2 & 1) * 0x97
    }
    rgb(level(v), level(v >> 3), level(v >> 5 & 6))
}

/// As [`rgb332`], with blue's two bits over the whole range.
#[must_use]
pub const fn rgb332_wide(v: u8) -> [u8; 4] {
    let [r, g, _, _] = rgb332(v);
    rgb(r, g, (v >> 6 & 1) * 0x52 + (v >> 7) * 0xAD)
}

/// Colours of three PROMs of `n` nibbles each, red, green and blue, one after another, on resistors.
#[must_use]
pub fn rgb444_proms(proms: &[u8], n: usize) -> Vec<[u8; 4]> {
    let at = |i: usize| resistors4(proms.get(i).copied().unwrap_or(0));
    (0..n).map(|i| rgb(at(i), at(i + n), at(i + 2 * n))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two tiles of 8x8 dots, a plane each: tile 1 has pen 1 in its first column.
    fn sheet() -> Sheet {
        let mut rom = [0; 32];
        rom[8..16].fill(0x80);
        Sheet::decode(
            &rom,
            2,
            &Layout { planes: &[16 * 8, 0], x: &steps::<8>(0, 1), y: &steps::<8>(0, 8), step: 64 },
        )
    }

    #[test]
    fn tiles_are_clipped_and_mirrored_and_their_clear_pens_left_out() {
        let s = sheet();
        assert_eq!((s.count(), s.used(0), s.used(1)), (2, 1, 3));
        let mut p = Picture::new(16, 16);
        p.fill(9);
        let clip = Clip::new(0, 16, 1, 16);
        let t = Tile { code: 1, pen: 4, clear: 1, ..Tile::default() };
        p.tile(clip, &s, t, 0, 0);
        p.tile(clip, &s, Tile { fx: true, ..t }, 7, 0);
        assert_eq!((p.pens[0], p.pens[16], p.pens[17], p.pens[16 + 14]), (9, 5, 9, 5));
        p.tile(clip, &s, Tile { clear: 0, ..t }, -7, 0);
        assert_eq!(p.pens[16], 4);
    }

    #[test]
    fn a_sprite_stays_under_the_priorities_it_names_and_over_the_rest() {
        let s = sheet();
        let mut p = Picture::new(16, 16);
        let clip = Clip::new(0, 16, 0, 16);
        let t = Tile { code: 1, pen: 4, clear: 1, ..Tile::default() };
        p.tile(clip, &s, Tile { pen: 20, mark: 2, ..t }, 0, 0);
        p.sprite(clip, &s, t, 0, 0, 1 << 2);
        assert_eq!((p.pens[0], p.over[0]), (21, 31));
        p.sprite(clip, &s, t, 1, 0, 1 << 2);
        p.sprite(clip, &s, Tile { pen: 8, ..t }, 1, 0, 0);
        assert_eq!(p.pens[1], 5);
    }

    #[test]
    fn a_map_wraps_round_and_its_columns_move_alone() {
        let s = sheet();
        let mut p = Picture::new(16, 16);
        let clip = Clip::new(0, 16, 0, 16);
        let one = |col: usize, row: usize| Tile {
            code: usize::from(col == 0 && row == 0),
            ..Tile::default()
        };
        p.map(clip, &s, (2, 2), &[-5], &[-15], one);
        assert_eq!((p.pens[15 * 16 + 5], p.pens[6 * 16 + 5], p.pens[7 * 16 + 5]), (1, 1, 0));
        p.map(clip, &s, (2, 2), &[0], &[8, 0], one);
        assert_eq!((p.pens[0], p.pens[8 * 16]), (0, 1));
    }

    #[test]
    fn a_flipped_picture_is_turned_round() {
        let mut p = Picture::new(2, 2);
        p.pens = vec![0, 1, 2, 3];
        let colours: Vec<_> = (0..4).map(|v| rgb(v, 0, 0)).collect();
        let mut out = [0; 16];
        p.show(Clip::new(0, 2, 0, 2), &colours, true, &mut out);
        assert_eq!([out[0], out[4], out[8], out[12]], [3, 2, 1, 0]);
    }
}
