//! The MB15511 and MB15512: a blitter that draws objects, stars and tiles into six layers.

use forge_state::{StateIo, Stateful};

/// Marks in a layer's dots besides the pen: drawn behind, part of an object that others can hit,
/// the stars' greys and the direct colours.
pub const BACK: u16 = 0x100;
const SOLID: u16 = 0x300;
const GREY: u16 = 0x400;
const DIRECT: u16 = 0x500;

/// The bits of an object's mode.
const KEEP: u8 = 1;
const COLOURED: u8 = 4;
const MIRROR_X: u8 = 8;
const MIRROR_Y: u8 = 0x10;
const GROUP: u8 = 0x80;

/// The rows that are seen.
const TOP: i32 = 8;
const BOTTOM: i32 = 248;

/// One of the six layers, 256 dots square.
pub type Layer = Box<[u16; 0x1_0000]>;

/// The blitter.
pub struct Blitter {
    /// Its registers: 256 objects of 16 bytes.
    pub ram: Box<[u8; 0x1000]>,
    /// The colours' bytes, for objects drawn in direct colours.
    pub palette: [u8; 32],
    /// What it has drawn.
    pub layers: [Layer; 6],
    /// Whether the stars are shown.
    pub stars: bool,
    /// The objects that hit something since the last vertical blank.
    pub hits: Vec<u8>,
    /// The graphics ROMs as the tiles want them, from the last byte to the first.
    bytes: Vec<u8>,
    /// Their dots.
    dots: Vec<u8>,
    /// Halley's Comet, rather than Ben Bero Beh.
    halley: bool,
}

impl Blitter {
    /// A blitter with the 128 KiB of graphics `rom`.
    pub fn new(rom: &[u8], halley: bool) -> Self {
        let mut bytes = rom.to_vec();
        bytes.resize(0x2_0000, 0);
        let (low, high) = bytes.split_at_mut(0x1_0000);
        low.reverse();
        high.reverse();
        let dots = low
            .iter()
            .zip(high.iter())
            .flat_map(|(&a, &b)| (0..8).map(move |i| a >> i & 1 | (b >> i & 1) << 2))
            .collect();
        Self {
            ram: Box::new([0; 0x1000]),
            palette: [0; 32],
            layers: std::array::from_fn(|_| Box::new([0; 0x1_0000])),
            stars: false,
            hits: Vec::new(),
            bytes,
            dots,
            halley,
        }
    }

    /// At reset.
    pub fn reset(&mut self) {
        for l in &mut self.layers {
            l.fill(0);
        }
        self.stars = false;
        self.hits.clear();
    }

    /// Clears the part of a layer that starts at `x`, `y` and is `w` by `h`, round its edges.
    fn wipe(&mut self, layer: usize, x: i32, y: i32, w: i32, h: i32) {
        for row in y..y + h {
            for col in x..x + w {
                self.layers[layer][((row & 0xFF) << 8 | col & 0xFF) as usize] = 0;
            }
        }
    }

    /// Draws the object whose registers start at `at`. `status` gives the byte of the program at an
    /// address.
    pub fn draw(&mut self, at: usize, status: impl Fn(u16) -> u8) {
        let r: [u8; 16] = std::array::from_fn(|i| self.ram[at + i]);
        let number = at >> 4;
        let word = |i: usize| u16::from(r[i]) << 8 | u16::from(r[i + 1]);
        let (mode, colour, code) = (r[5], r[6], r[7]);
        let layer = usize::from(code >> 3 & 2 | code >> 7);
        let active = word(2) == 0 || status(word(2)) & 2 != 0;
        let mut group = mode & GROUP != 0;
        if number & 1 != 0 && !(self.halley && number >= 0xF4) {
            // The odd one of two is what the other erases next time.
            self.ram.copy_within(at..at + 16, at - 16);
        } else if self.halley && number < 0xF4 {
            group = self.ram[at + 0x15] & GROUP != 0;
        }
        if self.halley && matches!(number, 0x1A | 0x1B) {
            group = false;
        }
        let o = Object {
            number: number as u8,
            mode,
            colour,
            code,
            layer,
            active,
            group,
            x: i32::from(r[9]),
            y: i32::from(r[8]),
            w: i32::from(r[11]) + 1,
            h: i32::from(r[10]),
            sources: [word(12), word(14)],
            bank: usize::from(code & 0x40 | colour & 0x80) << 8,
        };
        if o.h == 0 {
        } else if code & 0x17 == 0 {
            self.object(&o);
        } else {
            self.ground(&o);
        }
    }

    /// An object of two sources with two bits a dot each.
    fn object(&mut self, o: &Object) {
        let Object { mode, x, y, w, h, .. } = *o;
        let (mut fx, mut fy) = (mode & MIRROR_X != 0, mode & MIRROR_Y != 0);
        let x = if fx { x - (w - 1) } else { x };
        let y = if fy { y - (h - 1) } else { y };
        let (x0, x1) = (x.max(0), (x + w).min(256));
        let (y0, y1) = (y.max(TOP), (y + h).min(BOTTOM));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let mut start = 0;
        if o.sources.iter().any(|s| s & 0x8000 != 0) {
            (fx, fy) = (!fx, !fy);
            start = 8 - w * h;
        }
        if fy {
            start += w * (h - 1);
        }
        if fx {
            start += w - 1;
        }
        // A source that stands still gives the same dot all over.
        let still = o.sources.iter().any(|s| s & 0x4000 != 0);
        let across = if fx { -1 } else { 1 };
        let down = if fy { -w } else { w };
        let first = if still { start } else { start + (y0 - y) * down + (x0 - x) * across };
        let (across, down) = if still { (0, 0) } else { (across, down) };
        let [one, two] = o.sources.map(|s| ((o.bank + usize::from(s & 0x3FFF)) << 3) as i32);
        let dots = &self.dots;
        let dot = |from: i32| dots[from as usize & 0x7_FFFF];

        let coloured = mode & COLOURED != 0;
        let back = o.code & 15 == 8;
        let high = o.code >> 3 & 0x10;
        let single = o.sources[0] & 0x3FFF == o.sources[1] & 0x3FFF;
        const PENS: [u8; 16] = [3, 7, 11, 15, 2, 6, 10, 14, 1, 5, 9, 13, 0, 4, 8, 12];
        let pen = match PENS[usize::from(o.colour & 15)] {
            0 => 0,
            p => u16::from(high + p) | if back { BACK } else { 0 },
        };
        let direct = !single && o.colour & 15 != 0;
        let mask = if o.colour & 15 == 10 { 0xFFFC } else { 0xFFFF };
        // Halley's Comet's front layer tells which objects are hit.
        let detects = self.halley && o.layer == 0;
        let mut met = 0;
        for row in 0..y1 - y0 {
            let at = ((y0 + row) << 8 | x0) as usize;
            let line = &mut self.layers[o.layer][at..at + (x1 - x0) as usize];
            if mode & KEEP == 0 {
                line.fill(0);
            }
            let from = first + row * down;
            for (col, d) in line.iter_mut().enumerate() {
                let from = from + col as i32 * across;
                let a = dot(one + from);
                if coloured && single {
                    if a != 0 {
                        *d = pen;
                    }
                    continue;
                }
                let v = a | dot(two + from) << 1;
                if v == 0 {
                } else if !coloured {
                    *d = if detects && !o.group { *d & SOLID } else { 0 };
                } else if direct {
                    *d = (u16::from(self.palette[usize::from(high | v)]) | DIRECT) & mask;
                } else if !detects {
                    *d = u16::from(high | v) | if back { BACK } else { 0 };
                } else if o.group {
                    *d = u16::from(v) | SOLID;
                } else {
                    met |= *d;
                    *d = u16::from(v);
                }
            }
        }
        if o.active && met & SOLID != 0 && self.hits.len() < 256 {
            self.hits.push(o.number);
        }
    }

    /// The stars, the tiles and what else is drawn behind the objects.
    fn ground(&mut self, o: &Object) {
        let Object { mode, code, colour, bank, mut layer, mut x, mut y, mut w, mut h, .. } = *o;
        let command = code & 15;
        let coloured = mode & COLOURED != 0;
        let [one, two] = o.sources.map(|s| bank + usize::from(s & 0x3FFF));
        let mut low = false;
        if command != 0 {
            if h > 8 || (8..0xF8).contains(&y) {
                return;
            }
            if y >= 0xF8 {
                y -= 0xF8;
                low = true;
            }
            if command != 5 {
                (h, y) = (h << 5, y << 5);
            }
        }
        if matches!(command, 3 | 13) {
            layer = 4 + (layer & 1);
        }
        match command {
            _ if mode & (KEEP | COLOURED) == 0 => {
                if command == 0 && y == 0xFF && h == 1 {
                    self.wipe(4 + (layer & 1), x, 0, w, 256);
                    self.stars = layer & 1 == 0;
                } else {
                    self.wipe(layer, x, y, w, h);
                    if command == 0 {
                        self.wipe(layer & 1, x, y, w, h);
                    }
                }
            }
            3 if coloured => {
                let mut from = two + 0x1_0000;
                for sy in (y..y + h).step_by(16) {
                    for sx in (x..x + w).step_by(16) {
                        let which = self.bytes[from & 0x1_FFFF];
                        let place = self.bytes[(from - 0x100) & 0x1_FFFF];
                        from += 1;
                        for bit in (0..8).filter(|b| which >> b & 1 != 0) {
                            let p = i32::from(place.rotate_right(bit));
                            let at = ((sy + (p >> 4)) & 0xFF) << 8 | (sx + (p & 15)) & 0xFF;
                            self.layers[layer][at as usize] = u16::from(place) | GREY;
                        }
                    }
                }
                self.stars = layer & 1 != 0;
            }
            13 if coloured => {
                let turn = u16::from(!self.bytes[two]);
                for row in y..y + h {
                    for col in x..x + w {
                        let d = &mut self.layers[layer][((row & 0xFF) << 8 | col & 0xFF) as usize];
                        if *d != 0 {
                            *d ^= turn;
                        }
                    }
                }
            }
            5 if coloured => {
                const ROWS: [i32; 8] = [0, 5, 9, 13, 16, 20, 24, 28];
                if y & 1 != 0 {
                    x -= 8;
                }
                y = ROWS[y as usize] * 8 + if low { 8 } else { 0 };
                if y > 0xF8 || code & 0x80 != 0 {
                    return;
                }
                if mode & KEEP != 0 {
                    (w, h) = (8, 8);
                    self.wipe(layer, x, y, w, h);
                }
                for row in 0..8 {
                    let colour = u16::from(self.bytes[one + row]) | DIRECT;
                    let which = self.bytes[one + row + 0x1_0000];
                    for bit in (0..8).filter(|b| which >> b & 1 != 0) {
                        let at = (y + row as i32) * 256 + x + bit;
                        self.layers[2][(at & 0xFFFF) as usize] = colour;
                    }
                }
            }
            14 if coloured && layer & 1 == 0 => {
                let step = match o.sources[0] >> 14 {
                    0 => 1,
                    2 => -1,
                    _ => 0,
                };
                let mut sources = [one as i32, two as i32];
                let end;
                if o.sources[1] & 0x4000 == 0 {
                    sources[1] += 0x1_0000;
                    (end, w) = (x + w, 32);
                } else {
                    if colour & 4 != 0 {
                        sources[0] += 0x1_0000;
                    }
                    end = 32;
                }
                for bar in (x..end).step_by(32).take(8) {
                    for row in y..y + h {
                        let v = self.bytes[sources[0] as usize & 0x1_FFFF];
                        sources[0] += step;
                        if v == 0 {
                            continue;
                        }
                        for col in bar..bar + w {
                            let at = (row & 0xFF) << 8 | col & 0xFF;
                            self.layers[layer][at as usize] = u16::from(v) | DIRECT;
                        }
                    }
                    sources.swap(0, 1);
                }
            }
            _ => {}
        }
    }

    /// A block of the ground in one colour.
    pub fn block(&mut self, offset: usize, value: u8) {
        let Some(n) = offset.checked_sub(0x18).filter(|n| *n < 191 && n % 48 < 44) else { return };
        let (x, y) = (n % 48 * 5 + 2, n / 48 * 48 + 24);
        for row in y..y + 48 {
            self.layers[2][row * 256 + x..][..5].fill(u16::from(value) | DIRECT);
        }
    }
}

/// An object's registers.
#[derive(Clone, Copy)]
struct Object {
    number: u8,
    mode: u8,
    colour: u8,
    code: u8,
    layer: usize,
    active: bool,
    group: bool,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    sources: [u16; 2],
    bank: usize,
}

impl Stateful for Blitter {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.palette.state(io);
        for l in &mut self.layers {
            l.state(io);
        }
        self.stars.state(io);
        self.hits.state(io);
    }
}
