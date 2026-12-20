//! Atari's motion objects: a linked list of sprites, one list for each band of lines ("slip").
//!
//! Ported from MAME 0.289's `atari/atarimo.cpp` (BSD-3-Clause, Aaron Giles).

use super::tiles::Tiles;

/// Nothing is drawn here.
pub const EMPTY: u16 = 0xFFFF;
/// The bits above the palette index that hold an object's priority.
pub const PRIORITY_SHIFT: u32 = 12;

/// Where a value is in an object's four words: the word and its mask there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Field {
    word: u8,
    shift: u8,
    mask: u16,
}

impl Field {
    /// The value that `mask` covers in word `word`.
    #[must_use]
    pub const fn new(word: u8, mask: u16) -> Self {
        let shift = mask.trailing_zeros() as u8;
        Self { word, shift, mask: mask >> shift }
    }

    /// No such value: it reads 0.
    pub const NONE: Self = Self { word: 0, shift: 0, mask: 0 };

    #[inline(always)]
    const fn get(self, entry: &[u16; 4]) -> u16 {
        (entry[(self.word & 3) as usize] >> self.shift) & self.mask
    }
}

/// How a board's motion objects are laid out.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Objects in a bank (a power of two).
    pub count: usize,
    /// Each object names the next one; otherwise they follow one another.
    pub linked: bool,
    /// The four words of an object are `count` apart.
    pub split: bool,
    /// The last object of the list is drawn first.
    pub reverse: bool,
    /// An object's tiles go down first, then across.
    pub swap_xy: bool,
    /// Lines for each entry of the slip RAM (0: one list for the screen).
    pub slip_height: u16,
    /// Lines the bands are moved by.
    pub slip_offset: i32,
    /// The most objects in one list.
    pub max: usize,
    /// The first palette entry.
    pub palette: u16,
    /// The pen that is not drawn.
    pub transparent: u8,
    /// The size of the space the objects move in (powers of two).
    pub space: (i32, i32),
    /// The link to the next object.
    pub link: Field,
    /// The first tile.
    pub code: Field,
    /// The bits of its number above those of `code`.
    pub code_high: Field,
    /// The colour.
    pub color: Field,
    /// The place.
    pub x: Field,
    /// The place.
    pub y: Field,
    /// Tiles across, less 1.
    pub width: Field,
    /// Tiles down, less 1.
    pub height: Field,
    /// Mirrored left to right.
    pub hflip: Field,
    /// Mirrored top to bottom.
    pub vflip: Field,
    /// The priority.
    pub priority: Field,
    /// The place is the screen's, not the scrolled space's.
    pub absolute: Field,
    /// The object hangs on to another: it stands a tile to the right of the one drawn before it.
    pub hold: Field,
    /// The bit of `hold` moves the next object instead.
    pub hold_next: bool,
}

impl Config {
    /// A layout with nothing set but what most boards share.
    pub const BASE: Self = Self {
        count: 1024,
        linked: true,
        split: false,
        reverse: false,
        swap_xy: false,
        slip_height: 8,
        slip_offset: 0,
        max: 1024,
        palette: 0x100,
        transparent: 0,
        space: (512, 512),
        link: Field::NONE,
        code: Field::NONE,
        code_high: Field::NONE,
        color: Field::NONE,
        x: Field::NONE,
        y: Field::NONE,
        width: Field::NONE,
        height: Field::NONE,
        hflip: Field::NONE,
        vflip: Field::NONE,
        priority: Field::NONE,
        absolute: Field::NONE,
        hold: Field::NONE,
        hold_next: false,
    };
}

/// The motion objects of one screen: where they are scrolled to, and their picture.
#[derive(Clone, Debug)]
pub struct MotionObjects {
    config: Config,
    width: i32,
    height: i32,
    /// The scroll position.
    pub scroll: (i32, i32),
    /// Pixels all objects are moved right by.
    pub offset: i32,
    /// A change of the tile numbers.
    pub code_xor: u32,
    /// The bank of objects shown.
    pub bank: usize,
    picture: Vec<u16>,
    used: Vec<bool>,
    list: Vec<[u16; 4]>,
    /// Where the last object stood, and where the next one has to.
    last_x: i32,
    next_x: Option<i32>,
}

/// The lines drawn at once: from and to, both drawn.
pub type Lines = (i32, i32);

impl MotionObjects {
    /// Objects for a screen of `width` by `height` pixels.
    #[must_use]
    pub fn new(config: Config, width: usize, height: usize) -> Self {
        Self {
            config,
            width: width as i32,
            height: height as i32,
            scroll: (0, 0),
            offset: 0,
            code_xor: 0,
            bank: 0,
            picture: vec![EMPTY; width * height],
            used: vec![false; height],
            list: Vec::with_capacity(config.count),
            last_x: 0,
            next_x: None,
        }
    }

    /// Line `y` of the picture, when something was drawn there: palette indices with the
    /// priority above them, [`EMPTY`] where nothing is.
    #[inline]
    #[must_use]
    pub fn row(&self, y: usize) -> Option<&[u16]> {
        let w = self.width as usize;
        self.used[y].then(|| &self.picture[y * w..(y + 1) * w])
    }

    /// Draws the objects of `ram` on the lines `lines`, with the lists that `slip` starts.
    pub fn draw(&mut self, ram: &[u16], slip: &[u16], tiles: &Tiles, lines: Lines) {
        let (top, bottom) = (lines.0.max(0), lines.1.min(self.height - 1));
        if top > bottom {
            return;
        }
        let w = self.width as usize;
        for y in top as usize..=bottom as usize {
            if std::mem::take(&mut self.used[y]) {
                self.picture[y * w..(y + 1) * w].fill(EMPTY);
            }
        }
        let slip_height = i32::from(self.config.slip_height);
        if slip_height == 0 {
            self.build(ram, 0);
            self.render(tiles, (top, bottom));
            return;
        }
        let space = self.config.space.1;
        let mut y = top;
        let mut last = None;
        while y <= bottom {
            let at = (y + self.scroll.1 - self.config.slip_offset) & (space - 1);
            let band = at / slip_height;
            let end = (y + slip_height - 1 - at % slip_height).min(bottom);
            let link = self.config.link;
            let first = (slip[band as usize & (slip.len() - 1)] >> link.shift) & link.mask;
            if last != Some(first) {
                self.build(ram, first);
                last = Some(first);
            }
            self.render(tiles, (y, end));
            y = end + 1;
        }
    }

    /// Follows the links from object `first`, until one comes again.
    fn build(&mut self, ram: &[u16], first: u16) {
        let c = &self.config;
        self.list.clear();
        let mut seen = [0u64; 16];
        let mut at = usize::from(first) & (c.count - 1);
        let bank = &ram[self.bank * c.count * 4..][..c.count * 4];
        while self.list.len() < c.max && seen[at >> 6] & (1 << (at & 63)) == 0 {
            seen[at >> 6] |= 1 << (at & 63);
            let entry = if c.split {
                [bank[at], bank[at + c.count], bank[at + 2 * c.count], bank[at + 3 * c.count]]
            } else {
                [bank[at * 4], bank[at * 4 + 1], bank[at * 4 + 2], bank[at * 4 + 3]]
            };
            self.list.push(entry);
            at = if c.linked { usize::from(c.link.get(&entry)) } else { at + 1 } & (c.count - 1);
        }
    }

    fn render(&mut self, tiles: &Tiles, lines: Lines) {
        let list = std::mem::take(&mut self.list);
        self.next_x = None;
        if self.config.reverse {
            for e in list.iter().rev() {
                self.object(tiles, e, lines);
            }
        } else {
            for e in &list {
                self.object(tiles, e, lines);
            }
        }
        self.list = list;
    }

    fn object(&mut self, tiles: &Tiles, e: &[u16; 4], lines: Lines) {
        let c = &self.config;
        let (tw, th) = (tiles.width as i32, tiles.height as i32);
        let across = i32::from(c.width.get(e)) + 1;
        let down = i32::from(c.height.get(e)) + 1;
        let mut y = -i32::from(c.y.get(e)) - down * th;
        let mut x = i32::from(c.x.get(e)) + self.offset;
        if c.absolute.get(e) == 0 {
            x -= self.scroll.0;
            y -= self.scroll.1;
        }
        if let Some(next) = self.next_x.take() {
            x = next;
        }
        if c.hold.get(e) != 0 {
            if c.hold_next {
                self.next_x = Some(x + tw);
            } else {
                x = self.last_x + tw;
            }
        }
        self.last_x = x;
        y &= c.space.1 - 1;
        if y >= self.height {
            y -= c.space.1;
        }
        if y > lines.1 || y + down * th <= lines.0 {
            return;
        }
        x &= c.space.0 - 1;
        if x >= self.width {
            x -= c.space.0;
        }
        if x >= self.width || x + across * tw <= 0 {
            return;
        }
        let high = u32::from(c.code_high.get(e)) << c.code.mask.count_ones();
        let code = high | u32::from(c.code.get(e));
        let pen =
            ((c.color.get(e) * tiles.pens) | (c.priority.get(e) << PRIORITY_SHIFT)) + c.palette;
        let (hflip, vflip) = (c.hflip.get(e) != 0, c.vflip.get(e) != 0);
        let (swap_xy, transparent) = (c.swap_xy, c.transparent);
        for row in 0..down {
            let sy = y + if vflip { down - 1 - row } else { row } * th;
            let (from, to) = (sy.max(lines.0), (sy + th - 1).min(lines.1));
            if from > to {
                continue;
            }
            for col in 0..across {
                let sx = x + if hflip { across - 1 - col } else { col } * tw;
                if sx <= -tw || sx >= self.width {
                    continue;
                }
                let n = if swap_xy { col * down + row } else { row * across + col } as u32;
                // The lookup covers the tile number the object gives, before its tiles are counted.
                let tile = (code ^ self.code_xor).wrapping_add(n);
                let Some(pixels) = tiles.visible(tile) else { continue };
                let left = (-sx).max(0);
                let right = (self.width - sx).min(tw);
                for py in from..=to {
                    let ty = if vflip { th - 1 - (py - sy) } else { py - sy };
                    let src = &pixels[(ty * tw) as usize..((ty + 1) * tw) as usize];
                    let start = (py * self.width + sx + left) as usize;
                    let dst = &mut self.picture[start..start + (right - left) as usize];
                    self.used[py as usize] = true;
                    if hflip {
                        let src = &src[(tw - right) as usize..(tw - left) as usize];
                        for (d, &p) in dst.iter_mut().zip(src.iter().rev()) {
                            if p != transparent {
                                *d = pen + u16::from(p);
                            }
                        }
                    } else {
                        let src = &src[left as usize..right as usize];
                        for (d, &p) in dst.iter_mut().zip(src) {
                            if p != transparent {
                                *d = pen + u16::from(p);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The upper half of the colours, from a pen with bit 1 to the end of one with bit 2.
pub fn stain(line: &mut [u16], objects: &[u16]) {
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

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: Config = Config {
        count: 4,
        link: Field::new(0, 0x00FF),
        code: Field::new(1, 0x7FFF),
        hflip: Field::new(1, 0x8000),
        color: Field::new(2, 0x000F),
        x: Field::new(2, 0xFF80),
        y: Field::new(3, 0xFF80),
        width: Field::new(3, 0x0070),
        height: Field::new(3, 0x0007),
        ..Config::BASE
    };

    fn tiles() -> Tiles {
        // Tile 0 is empty; tile 1 has pen 1 at its left edge and 2 elsewhere.
        let mut px = vec![0; 128];
        for (i, p) in px[64..].iter_mut().enumerate() {
            *p = if i % 8 == 0 { 1 } else { 2 };
        }
        Tiles::from_pixels(8, 8, 16, px)
    }

    /// An object of one tile at (`x`, `y`) that links to `link`.
    fn object(link: u16, code: u16, x: u16, y: i32) -> [u16; 4] {
        let y = ((-(y + 8)) as u16) & 0x1FF;
        [link, code, x << 7 | 3, y << 7]
    }

    #[test]
    fn a_band_draws_the_list_that_its_slip_entry_starts() {
        let mut ram = Vec::new();
        ram.extend(object(0, 1, 10, 4));
        ram.extend(object(1, 1, 30, 4));
        ram.resize(16, 0);
        // Lines 0 to 7 start at object 0, the others at object 1.
        let mut slip = [1u16; 64];
        slip[0] = 0;
        let mut mo = MotionObjects::new(CONFIG, 64, 32);
        mo.draw(&ram, &slip, &tiles(), (0, 31));
        assert!(mo.row(3).is_none());
        let row = mo.row(4).unwrap();
        assert_eq!((row[9], row[10], row[11], row[30]), (EMPTY, 0x131, 0x132, EMPTY));
        let row = mo.row(8).unwrap();
        assert_eq!((row[10], row[30]), (EMPTY, 0x131));
        assert!(mo.row(12).is_none());
    }

    #[test]
    fn objects_mirror_scroll_and_wrap_at_the_edge() {
        let mut ram = vec![0; 16];
        ram[..4].copy_from_slice(&object(0, 0x8001, 0, 0));
        let slip = [0; 64];
        let mut mo = MotionObjects::new(CONFIG, 64, 32);
        mo.scroll = (4, 0);
        mo.draw(&ram, &slip, &tiles(), (0, 31));
        let row = mo.row(0).unwrap();
        assert_eq!(row[..5], [0x132, 0x132, 0x132, 0x131, EMPTY]);
    }

    #[test]
    fn a_picture_drawn_in_pieces_is_the_same() {
        let mut ram = vec![0; 16];
        ram[..4].copy_from_slice(&object(0, 1, 10, 3));
        let slip = [0; 64];
        let (mut a, mut b) =
            (MotionObjects::new(CONFIG, 64, 32), MotionObjects::new(CONFIG, 64, 32));
        a.draw(&ram, &slip, &tiles(), (0, 31));
        b.draw(&ram, &slip, &tiles(), (0, 5));
        b.draw(&ram, &slip, &tiles(), (6, 31));
        for y in 0..32 {
            assert_eq!(a.row(y), b.row(y));
        }
    }
}
