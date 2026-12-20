//! A picture of palette pens, with the scrolling maps of tiles and the sprites that most of these boards
//! draw into it, and their tiles.

use cab_sched::Framebuffer;

/// How a tile lies in its ROM, as MAME's `gfx_layout` has it: bit offsets, where bit 0 is a byte's highest.
#[derive(Clone, Copy, Debug)]
pub struct Layout<'a> {
    /// Each bit of a pixel, the highest first.
    pub planes: &'a [usize],
    /// Each column and each line.
    pub columns: &'a [usize],
    pub lines: &'a [usize],
    /// From a tile to the next.
    pub step: usize,
}

/// Tiles of one size, a byte a pixel.
pub struct Tiles {
    width: usize,
    height: usize,
    count: usize,
    pens: Vec<u8>,
}

impl Tiles {
    /// The first `count` tiles of `rom`.
    #[must_use]
    pub fn new(rom: &[u8], layout: &Layout, count: usize) -> Self {
        let (width, height) = (layout.columns.len(), layout.lines.len());
        let mut pens = Vec::with_capacity(count * width * height);
        for tile in 0..count {
            for line in layout.lines {
                for column in layout.columns {
                    let at = tile * layout.step + line + column;
                    pens.push(layout.planes.iter().fold(0, |pen, plane| {
                        let bit = at + plane;
                        pen << 1 | rom.get(bit / 8).map_or(0, |b| b >> (7 - bit % 8) & 1)
                    }));
                }
            }
        }
        Self { width, height, count: count.max(1), pens }
    }

    /// Adds the pens of `high`, tiles of the same size and number, as the bits above these.
    #[must_use]
    pub fn with_high(mut self, high: &Self, shift: u32) -> Self {
        for (pen, top) in self.pens.iter_mut().zip(&high.pens) {
            *pen |= top << shift;
        }
        self
    }

    /// Line `line` of tile `code`; codes wrap.
    #[inline(always)]
    pub fn line(&self, code: usize, line: usize) -> &[u8] {
        &self.pens[(code % self.count * self.height + line) * self.width..][..self.width]
    }
}

/// A tile in a map or a sprite.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cell {
    /// Its place among the tiles.
    pub code: usize,
    /// The first of its pens.
    pub pens: u16,
    /// Mirrored across and down.
    pub flip: (bool, bool),
}

/// A map of tiles.
pub struct Map<'a> {
    /// Its tiles, and how many it has across and down, both powers of two.
    pub tiles: &'a Tiles,
    pub size: (usize, usize),
    /// The pen that shows what is behind; none shows all pens.
    pub clear: Option<u8>,
    /// Bits set in the marks of its pixels.
    pub mark: u8,
}

/// The picture: pens, and marks of what drew each pixel.
pub struct Canvas {
    width: usize,
    origin: (i32, i32),
    pens: Vec<u16>,
    marks: Vec<u8>,
}

/// The mark of a sprite's pixel.
const SPRITE: u8 = 31;

impl Canvas {
    /// A picture of `size` whose top left pixel has the board's coordinates `origin`.
    #[must_use]
    pub fn new(size: (usize, usize), origin: (i32, i32)) -> Self {
        let pixels = size.0 * size.1;
        Self { width: size.0, origin, pens: vec![0; pixels], marks: vec![0; pixels] }
    }

    /// Starts over with `pen` everywhere.
    pub fn clear(&mut self, pen: u16) {
        self.pens.fill(pen);
        self.marks.fill(0);
    }

    /// Draws `map`. `scroll` gives what is at the left of a line of the board's: the map's column and line;
    /// `cell` gives the tile in a column and row.
    #[inline(always)]
    pub fn map(
        &mut self,
        map: &Map,
        scroll: impl Fn(i32) -> (i32, i32),
        cell: impl Fn(usize, usize) -> Cell,
    ) {
        self.map_some(map, scroll, |column, row| Some(cell(column, row)));
    }

    /// [`Canvas::map`] where `cell` gives no tile for the places that this pass leaves alone.
    #[inline(always)]
    pub fn map_some(
        &mut self,
        map: &Map,
        scroll: impl Fn(i32) -> (i32, i32),
        cell: impl Fn(usize, usize) -> Option<Cell>,
    ) {
        let (width, height) = (map.tiles.width, map.tiles.height);
        let across = map.size.0 * width - 1;
        let down = map.size.1 * height - 1;
        let lines =
            self.pens.chunks_exact_mut(self.width).zip(self.marks.chunks_exact_mut(self.width));
        for (n, (pens, marks)) in lines.enumerate() {
            let (left, line) = scroll(n as i32 + self.origin.1);
            let line = line as usize & down;
            let mut column = (left + self.origin.0) as usize & across;
            let mut x = 0;
            while x < pens.len() {
                let first = column % width;
                let run = (width - first).min(pens.len() - x);
                let Some(tile) = cell(column / width, line / height) else {
                    x += run;
                    column = (column + run) & across;
                    continue;
                };
                let fine = line % height;
                let row =
                    map.tiles.line(tile.code, if tile.flip.1 { height - 1 - fine } else { fine });
                let to = pens[x..x + run].iter_mut().zip(&mut marks[x..x + run]);
                for (k, (pen, mark)) in to.enumerate() {
                    let from = first + k;
                    let dot = row[if tile.flip.0 { width - 1 - from } else { from }];
                    if map.clear != Some(dot) {
                        *pen = tile.pens + u16::from(dot);
                        *mark |= map.mark;
                    }
                }
                x += run;
                column = (column + run) & across;
            }
        }
    }

    /// Draws a tile at `at`, whose pen `clear` is clear. `hidden` has a bit for each mark that is in front of it;
    /// `None` draws over all. Where a sprite was drawn with a `hidden`, the next ones are behind it.
    #[inline(always)]
    pub fn sprite(
        &mut self,
        tiles: &Tiles,
        tile: Cell,
        at: (i32, i32),
        clear: u8,
        hidden: Option<u32>,
    ) {
        let (x0, y0) = (at.0 - self.origin.0, at.1 - self.origin.1);
        let (width, height) = (tiles.width as i32, tiles.height as i32);
        let high = (self.pens.len() / self.width) as i32;
        let (left, right) = (x0.max(0), (x0 + width).min(self.width as i32));
        if left >= right {
            return;
        }
        for y in y0.max(0)..(y0 + height).min(high) {
            let line = if tile.flip.1 { height - 1 - (y - y0) } else { y - y0 };
            let row = tiles.line(tile.code, line as usize);
            let first = y as usize * self.width;
            for x in left..right {
                let dot = row[(if tile.flip.0 { width - 1 - (x - x0) } else { x - x0 }) as usize];
                if dot == clear {
                    continue;
                }
                let place = first + x as usize;
                let Some(hidden) = hidden else {
                    self.pens[place] = tile.pens + u16::from(dot);
                    continue;
                };
                let mark = self.marks[place] & 31;
                if mark != SPRITE {
                    if hidden >> mark & 1 == 0 {
                        self.pens[place] = tile.pens + u16::from(dot);
                    }
                    self.marks[place] = SPRITE;
                }
            }
        }
    }

    /// The pens and marks of each line from column `from` on.
    #[must_use]
    pub fn save_from(&self, from: usize) -> Vec<(u16, u8)> {
        let lines = self.pens.chunks_exact(self.width).zip(self.marks.chunks_exact(self.width));
        lines
            .flat_map(|(p, m)| {
                p[from.min(self.width)..]
                    .iter()
                    .copied()
                    .zip(m[from.min(self.width)..].iter().copied())
            })
            .collect()
    }

    /// Puts back what [`Canvas::save_from`] took.
    pub fn restore_from(&mut self, from: usize, kept: &[(u16, u8)]) {
        let from = from.min(self.width);
        let lines =
            self.pens.chunks_exact_mut(self.width).zip(self.marks.chunks_exact_mut(self.width));
        for ((p, m), kept) in lines.zip(kept.chunks_exact((self.width - from).max(1))) {
            for ((pen, mark), &(kp, km)) in p[from..].iter_mut().zip(&mut m[from..]).zip(kept) {
                (*pen, *mark) = (kp, km);
            }
        }
    }

    /// Puts the picture on the screen.
    pub fn show(&self, colours: &[[u8; 4]], fb: &mut Framebuffer) {
        for (to, &pen) in fb.rgba_mut().as_chunks_mut::<4>().0.iter_mut().zip(&self.pens) {
            *to = colours[usize::from(pen) % colours.len()];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 8x8 tiles of 4 bits a pixel, packed: tile 1 has its column's number in each pixel of line 0, and 15 in
    /// the others.
    fn tiles() -> Tiles {
        let mut rom = vec![0; 64];
        rom[32..36].copy_from_slice(&[0x01, 0x23, 0x45, 0x67]);
        rom[36..].fill(0xFF);
        let columns: [usize; 8] = std::array::from_fn(|x| x * 4);
        let lines: [usize; 8] = std::array::from_fn(|y| y * 32);
        let layout = Layout { planes: &[0, 1, 2, 3], columns: &columns, lines: &lines, step: 256 };
        Tiles::new(&rom, &layout, 2)
    }

    #[test]
    fn a_map_scrolls_and_shows_what_is_behind_its_clear_pen() {
        let tiles = tiles();
        let mut canvas = Canvas::new((16, 1), (4, 2));
        canvas.clear(99);
        let map = Map { tiles: &tiles, size: (2, 2), clear: Some(0), mark: 1 };
        canvas.map(
            &map,
            |line| (3, line - 2),
            |column, _| Cell { code: column, pens: 0x100, flip: (column == 1, false) },
        );
        // Column 7 of the empty tile, then the other one mirrored, whose last pixel is clear.
        assert_eq!(canvas.pens[..10], [99, 263, 262, 261, 260, 259, 258, 257, 99, 99]);
        assert_eq!(canvas.marks[..10], [0, 1, 1, 1, 1, 1, 1, 1, 0, 0]);
    }

    #[test]
    fn a_sprite_is_behind_the_marks_that_hide_it_and_before_later_sprites() {
        let tiles = tiles();
        let mut canvas = Canvas::new((8, 1), (0, 0));
        canvas.clear(99);
        canvas.marks[2] = 2;
        let tile = Cell { code: 1, pens: 0, flip: (false, false) };
        canvas.sprite(&tiles, tile, (0, 0), 0, Some(1 << 2));
        canvas.sprite(&tiles, Cell { pens: 0x200, ..tile }, (0, 0), 0, Some(0));
        assert_eq!(canvas.pens, [99, 1, 99, 3, 4, 5, 6, 7]);
    }
}
