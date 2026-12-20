//! Atari's run-length coded motion objects (1990 to 1996): up to 256 objects of any size, each
//! zoomed, drawn into one of two frame buffers while the other is shown.
//!
//! Ported from MAME 0.289's `atari/atarirle.cpp` (BSD-3-Clause, Aaron Giles).

use forge_state::{StateIo, Stateful};

/// The bits above the palette index that hold an object's priority.
pub const PRIORITY_SHIFT: u32 = 12;

/// The control register's bits: draw, erase what was shown, and which buffer is shown.
const GO: u8 = 1;
const ERASE: u8 = 2;
const FRAME: u8 = 4;

/// Where a value is in an object's eight words.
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
    const fn get(self, object: &[u16; 8]) -> u16 {
        (object[(self.word & 7) as usize] >> self.shift) & self.mask
    }

    /// The value with its top bit as a sign.
    const fn signed(self, object: &[u16; 8]) -> i32 {
        let v = self.get(object) as i32;
        if v & ((self.mask as i32 + 1) >> 1) != 0 { v - self.mask as i32 - 1 } else { v }
    }
}

/// How a board's objects are laid out.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// The first and the last column that objects are drawn in.
    pub columns: (i32, i32),
    /// The first palette entry.
    pub palette: u16,
    /// Which object.
    pub code: Field,
    /// Its colour.
    pub color: Field,
    /// Its place.
    pub x: Field,
    /// Its place.
    pub y: Field,
    /// Its size, 4096 for that of the ROM.
    pub scale: Field,
    /// Mirrored left to right.
    pub hflip: Field,
    /// When it is drawn: from 1 up. 0 is never.
    pub order: Field,
    /// Its priority.
    pub priority: Field,
    /// Whether it goes to the second pair of buffers.
    pub layer: Field,
}

/// One object of the ROM.
#[derive(Clone, Debug, Default)]
struct Shape {
    /// The point that its place means, from its left upper corner.
    origin: (i32, i32),
    width: i32,
    /// Where each row starts in the ROM.
    rows: Vec<u32>,
    table: u8,
}

/// The objects, and the buffers they are drawn in.
pub struct RleObjects {
    config: Config,
    rom: Vec<u16>,
    shapes: Vec<Shape>,
    /// For each of the five codes: a byte's run length (upper half) and pen.
    tables: [[u16; 256]; 5],
    sums: Vec<u16>,
    width: usize,
    height: i32,
    /// Two buffers for each layer.
    buffers: Vec<[Vec<u16>; 2]>,
    control: u8,
    /// The next command is a checksum of the ROMs, not a picture.
    sum: bool,
    /// The last line that was erased in this frame, -1 for none.
    erased: i32,
}

/// Which of the five codes each of the eight depths has.
const CODES: [u8; 8] = [0, 1, 2, 2, 3, 4, 3, 4];

fn tables() -> [[u16; 256]; 5] {
    let run = |i: u16, bits: u32| ((i >> bits) + 1) << 8 | (i & ((1 << bits) - 1));
    // The odd ones have long runs of pens whose lower four bits are clear.
    let mixed = |i: u16, bits: u32| run(i, if i & 15 == 0 { 4 } else { bits });
    let of = |f: &dyn Fn(u16) -> u16| std::array::from_fn(|i| f(i as u16));
    [
        of(&|i| run(i, 4)),
        of(&|i| mixed(i, 5)),
        of(&|i| run(i, 5)),
        of(&|i| mixed(i, 6)),
        of(&|i| run(i, 6)),
    ]
}

impl RleObjects {
    /// The objects of `rom` for a screen of `width` by `height`, with `layers` pairs of buffers.
    #[must_use]
    pub fn new(config: Config, rom: Vec<u16>, width: usize, height: usize, layers: usize) -> Self {
        let tables = tables();
        let sums = rom
            .as_chunks::<0x1_0000>()
            .0
            .iter()
            .map(|c| c.iter().fold(0u16, |s, &w| s.wrapping_add(w)))
            .collect();
        // The table of objects ends where the first of them starts.
        let start = |i: usize| {
            let e = rom.get(i * 4..i * 4 + 4)?;
            Some(usize::from(e[2] & 0xFF) << 16 | usize::from(e[3]))
        };
        let mut end = rom.len();
        let mut i = 0;
        while i * 4 < end {
            if let Some(s) = start(i)
                && s > i * 4
            {
                end = end.min(s);
            }
            i += 1;
        }
        let shapes = (0..end / 4).map(|i| shape(&rom, i, start(i), &tables)).collect();
        let empty = || vec![0; width * height];
        Self {
            config,
            rom,
            shapes,
            tables,
            sums,
            width,
            height: height as i32,
            buffers: (0..layers).map(|_| [empty(), empty()]).collect(),
            control: 0,
            sum: false,
            erased: -1,
        }
    }

    /// Line `y` of layer `layer` as it is shown: palette indices with the priority above them, 0
    /// where nothing is.
    #[inline]
    #[must_use]
    pub fn row(&self, layer: usize, y: usize) -> &[u16] {
        let shown = usize::from(self.control >> 2 & 1);
        &self.buffers[layer][shown][y * self.width..(y + 1) * self.width]
    }

    /// Says what the next start does: checksums or a picture.
    pub fn command(&mut self, sum: bool) {
        self.sum = sum;
    }

    /// Whether the control register would change.
    #[must_use]
    pub const fn changes(&self, v: u8) -> bool {
        self.control != v
    }

    /// Writes the control register while the beam is on line `y`. What was shown up to there has
    /// to be drawn before.
    pub fn control(&mut self, v: u8, ram: &mut [u16], y: i32) {
        if !self.changes(v) {
            return;
        }
        self.erase(y);
        let old = std::mem::replace(&mut self.control, v);
        if old & GO == 0 && v & GO != 0 {
            if self.sum {
                let n = usize::from(ram[0]).min(255) + 1;
                for (i, w) in ram[..n].iter_mut().enumerate() {
                    *w = self.sums.get(i).copied().unwrap_or(0);
                }
            } else {
                self.render(ram);
            }
        }
        self.erased = y;
    }

    /// The vertical blank starts.
    pub fn vblank(&mut self) {
        self.erase(self.height - 1);
        self.erased = -1;
    }

    /// Erases what was shown up to line `y`, when the program asks for that.
    fn erase(&mut self, y: i32) {
        let (from, to) = (self.erased + 1, (y + 1).min(self.height));
        if self.control & ERASE == 0 || from >= to {
            return;
        }
        let (from, to) = (from as usize * self.width, to as usize * self.width);
        let shown = usize::from(self.control >> 2 & 1);
        let (left, right) = self.config.columns;
        for layer in &mut self.buffers {
            for row in layer[shown][from..to].chunks_mut(self.width) {
                row[left as usize..=(right as usize).min(self.width - 1)].fill(0);
            }
        }
    }

    /// Draws all objects into the buffers that are not shown.
    fn render(&mut self, ram: &[u16]) {
        let c = self.config;
        let objects = ram.as_chunks::<8>().0;
        // Lists by order, the last object of each first.
        let mut list: Vec<(u16, usize)> = objects
            .iter()
            .enumerate()
            .take(256)
            .map(|(i, o)| (c.order.get(o), i))
            .filter(|&(order, _)| order != 0)
            .collect();
        list.sort_unstable_by_key(|&(order, i)| (order, std::cmp::Reverse(i)));
        let hidden = usize::from(!self.control & FRAME != 0);
        for (_, i) in list {
            let o = &objects[i];
            let scale = i32::from(c.scale.get(o));
            let code = usize::from(c.code.get(o));
            if scale == 0 || code >= self.shapes.len() {
                continue;
            }
            let layer = usize::from(c.layer.get(o));
            let Some(buffers) = self.buffers.get_mut(layer) else { continue };
            let pen = c.palette + (c.color.get(o) << 4 | c.priority.get(o) << PRIORITY_SHIFT);
            let place = Place {
                x: c.x.signed(o) + c.columns.0,
                y: c.y.signed(o),
                scale,
                flip: c.hflip.get(o) != 0,
                columns: (c.columns.0, c.columns.1.min(self.width as i32 - 1)),
                lines: self.height,
                width: self.width,
            };
            let shape = &self.shapes[code];
            let table = &self.tables[usize::from(shape.table)];
            draw(&mut buffers[hidden], shape, &self.rom, table, pen, place);
        }
    }
}

/// Where an object goes.
struct Place {
    x: i32,
    y: i32,
    scale: i32,
    flip: bool,
    columns: (i32, i32),
    lines: i32,
    width: usize,
}

/// Finds object `i`'s size and its rows, whose words start at `start`.
fn shape(rom: &[u16], i: usize, start: Option<usize>, tables: &[[u16; 256]; 5]) -> Shape {
    let Some(mut at) = start.filter(|&s| s >= i * 4 && s < rom.len()) else {
        return Shape::default();
    };
    let head = &rom[i * 4..];
    let origin = (i32::from(head[0] as i16), i32::from(head[1] as i16));
    let code = CODES[usize::from(head[2] >> 8 & 7)];
    let table = &tables[usize::from(code)];
    let mut rows = Vec::new();
    let mut width = 0;
    while rows.len() < 1024 && at < rom.len() {
        let count = entries(rom[at]);
        if count == 0 {
            break;
        }
        rows.push(at as u32);
        let words = &rom[at + 1..(at + 1 + count).min(rom.len())];
        let pixels = |w: u16| table[usize::from(w & 0xFF)] >> 8;
        let across: i32 =
            words.iter().map(|&w| i32::from(pixels(w)) + i32::from(pixels(w >> 8))).sum();
        width = width.max(across);
        at += 1 + count;
    }
    Shape { origin, width, rows, table: code }
}

/// The words of a row, from its first: the count, or its complement.
#[inline(always)]
const fn entries(w: u16) -> usize {
    (if w & 0x8000 != 0 { !w } else { w }) as usize
}

fn draw(buffer: &mut [u16], s: &Shape, rom: &[u16], table: &[u16; 256], pen: u16, p: Place) {
    if s.rows.is_empty() || s.width == 0 {
        return;
    }
    let height = s.rows.len() as i32;
    let scaled = |v: i32| ((i64::from(p.scale) * i64::from(v)) >> 12) as i32;
    let across = if p.flip { scaled(s.width) - scaled(s.origin.0) } else { scaled(s.origin.0) };
    let (sx, sy) = (p.x - across, p.y - scaled(s.origin.1));
    // Sizes are rounded, and at least 1. Places in the ROM's picture are in 65536ths.
    let size = |v: i32| (((i64::from(p.scale) << 4) * i64::from(v) + 0x7FFF) >> 16).max(1) as i32;
    let (w, h) = (size(s.width), size(height));
    let (dx, dy) = ((s.width << 16) / w, (i64::from(height) << 16) / i64::from(h));
    let (left, right) = p.columns;
    let ex = sx + w - 1;
    if sx > right || ex < left {
        return;
    }
    // How many pixels come before the first one that is seen, and how many are seen.
    let skipped = if p.flip { (ex - right).max(0) } else { (left - sx).max(0) };
    let seen = ex.min(right) - sx.max(left) + 1;
    let first = if p.flip { ex - skipped } else { sx + skipped };
    let from = i64::from(dx / 2) + i64::from(skipped) * i64::from(dx);
    for y in sy.max(0)..(sy + h).min(p.lines) {
        let row = (dy / 2 + i64::from(y - sy) * dy) >> 16;
        let Some(&at) = s.rows.get(row as usize) else { break };
        let at = at as usize;
        let words = &rom[at + 1..(at + 1 + entries(rom[at])).min(rom.len())];
        let line = &mut buffer[y as usize * p.width..][..p.width];
        let (mut source, mut end, mut n) = (from, 0i64, 0);
        'row: for code in words.iter().flat_map(|w| [w & 0xFF, w >> 8]) {
            let run = table[usize::from(code)];
            end += i64::from(run >> 8) << 16;
            let value = run & 0xFF;
            while source < end {
                if n >= seen {
                    break 'row;
                }
                if value != 0 {
                    line[(if p.flip { first - n } else { first + n }) as usize] = pen + value;
                }
                source += i64::from(dx);
                n += 1;
            }
        }
    }
}

impl Stateful for RleObjects {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.sum.state(io);
        self.erased.state(io);
        for v in self.buffers.iter_mut().flatten().flatten() {
            v.state(io);
        }
        if io.loading() {
            self.erased = self.erased.clamp(-1, i32::from(i16::MAX));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: Config = Config {
        columns: (0, 15),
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

    /// One object of 4 by 2 pixels: pens 1 1 2 3, then 4 4 4 4.
    fn objects() -> RleObjects {
        let mut rom = vec![0; 16];
        rom[2] = 0;
        rom[3] = 4;
        // Runs of up to 16 of 16 pens: the length less 1 is in a byte's upper half.
        rom[4..11].copy_from_slice(&[2, 0x0211, 0x0003, !1, 0x0034, 0, 0]);
        // The spare half word is a run of one of pen 0: the first row is 5 wide.
        RleObjects::new(CONFIG, rom, 16, 4, 1)
    }

    fn object(flip: bool, x: i32, scale: u16, order: u16) -> [u16; 8] {
        [u16::from(flip) << 15, 0x10, (x << 6) as u16, 1 << 6, scale, order, 0, 0]
    }

    #[test]
    fn an_object_is_drawn_into_the_hidden_buffer_and_then_shown() {
        let mut o = objects();
        assert_eq!(o.shapes.len(), 1);
        assert_eq!((o.shapes[0].width, o.shapes[0].rows.len()), (5, 2));
        let mut ram = vec![0; 0x800];
        ram[..8].copy_from_slice(&object(false, 2, 0x1000, 1));
        o.control(GO, &mut ram, 0);
        assert_eq!(o.row(0, 1)[..8], [0; 8], "not shown yet");
        o.control(FRAME, &mut ram, 3);
        assert_eq!(o.row(0, 1)[..8], [0, 0, 0x211, 0x211, 0x212, 0x213, 0, 0]);
        assert_eq!(o.row(0, 2)[..8], [0, 0, 0x214, 0x214, 0x214, 0x214, 0, 0]);
    }

    #[test]
    fn objects_zoom_mirror_and_are_cut_at_the_edges() {
        let mut o = objects();
        let mut ram = vec![0; 0x800];
        ram[..8].copy_from_slice(&object(false, -2, 0x2000, 1));
        o.control(GO, &mut ram, 0);
        o.control(FRAME, &mut ram, 3);
        assert_eq!(o.row(0, 1)[..8], [0x211, 0x211, 0x212, 0x212, 0x213, 0x213, 0, 0]);
        let mut o = objects();
        ram[..8].copy_from_slice(&object(true, 8, 0x1000, 1));
        o.control(GO, &mut ram, 0);
        o.control(FRAME, &mut ram, 3);
        assert_eq!(o.row(0, 1)[..9], [0, 0, 0, 0, 0x213, 0x212, 0x211, 0x211, 0]);
    }

    #[test]
    fn order_0_is_not_drawn_and_a_shown_buffer_is_erased_line_by_line() {
        let mut o = objects();
        let mut ram = vec![0; 0x800];
        ram[..8].copy_from_slice(&object(false, 2, 0x1000, 0));
        o.control(GO, &mut ram, 0);
        o.control(FRAME, &mut ram, 0);
        assert_eq!(o.row(0, 1), [0; 16]);
        ram[5] = 1;
        o.control(FRAME | GO, &mut ram, 0);
        o.vblank();
        o.control(ERASE, &mut ram, -1);
        assert_ne!(o.row(0, 1), [0; 16]);
        o.control(0, &mut ram, 1);
        assert_eq!(o.row(0, 1), [0; 16], "lines 0 and 1 are over");
        assert_ne!(o.row(0, 2), [0; 16]);
    }

    #[test]
    fn the_codes_have_their_runs() {
        let t = tables();
        assert_eq!((t[0][0x21], t[2][0x41], t[4][0x81]), (0x301, 0x301, 0x301));
        assert_eq!((t[1][0x20], t[1][0x21], t[3][0x41]), (0x300, 0x201, 0x201));
    }
}
