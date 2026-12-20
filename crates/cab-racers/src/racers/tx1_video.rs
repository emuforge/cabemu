//! The pictures of TX-1 and Buggy Boy: characters, a road made line by line and scaled objects, on
//! three screens side by side or on one. From MAME 0.289's `tatsumi/tx1_v.cpp` (BSD-3-Clause,
//! Philip Bennett).
//!
//! The road's pixels come out of PALs. Their inputs change at a few places of a line only, where a wall
//! or a tunnel starts or the road tips over, but for the bits from the road ROMs: between two such
//! places a pixel is looked up in a table that is filled as the bits come.

use cab_rom::LoadedRomSet;

use super::roms::take;

/// Lines of the picture.
pub const LINES: usize = 240;
/// The pixels of a screen.
const SCREEN: usize = 256;

/// The video registers. A TZ113 is a chip of adders that the picture's lines step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Registers {
    /// Road colours.
    pub scol: u16,
    /// TX-1: the characters scroll.
    pub slock: bool,
    /// Road flags.
    pub flags: u8,
    /// The road's tilt: a value, what each line adds, and which side it tips to.
    pub ba_val: u32,
    /// What each line adds.
    pub ba_inc: u32,
    /// The side.
    pub bank_mode: bool,
    /// The road's depth.
    pub h_val: u16,
    /// What each line adds.
    pub h_inc: u16,
    /// The stripes' movement.
    pub slin_val: u8,
    /// What each frame adds.
    pub slin_inc: u8,
    /// Buggy Boy: the walls' slant, its fraction, the sky, the latched bus, and the count of lines
    /// after which the latch becomes the depth's increment.
    pub wa8: u8,
    /// The fraction.
    pub wa4: u8,
    /// The sky's height, and bit 7 its enable.
    pub sky: u8,
    /// The bus as it was last written.
    pub gas: u16,
    /// The count, in bits.
    pub shift: u8,
}

forge_state::state_struct!(Registers {
    scol,
    slock,
    flags,
    ba_val,
    ba_inc,
    bank_mode,
    h_val,
    h_inc,
    slin_val,
    slin_inc,
    wa8,
    wa4,
    sky,
    gas,
    shift
});

impl Registers {
    /// A line has passed.
    fn line(&mut self, buggy_boy: bool) {
        self.h_val = self.h_val.wrapping_add(self.h_inc);
        self.ba_val = self.ba_val.wrapping_add(self.ba_inc) & 0xFF_FFFF;
        if !buggy_boy {
            return;
        }
        let slants = self.flags & 1 != 0;
        let step = if self.flags & 0x10 != 0 { 0xFF } else { 1u8 };
        if slants {
            self.wa8 = self.wa8.wrapping_add(step);
        }
        if self.wa4 != 15 {
            self.wa4 += 1;
        } else {
            if slants {
                self.wa8 = self.wa8.wrapping_add(step);
            }
            self.wa4 = 1;
        }
        let before = self.shift;
        if before & 0x80 == 0 {
            self.shift <<= 1;
            if before & 8 == 0 {
                self.shift |= (self.h_val >> 15) as u8;
            }
        }
        if before & 8 != 0 && self.shift & 8 == 0 {
            self.h_inc = self.gas;
        }
    }

    /// A picture has passed: its lines, and the stripes move on.
    pub fn picture(&mut self, buggy_boy: bool) {
        for _ in 0..LINES {
            self.line(buggy_boy);
        }
    }

    /// For each screen, whether a pixel of this line is above the tilted road's edge: the places
    /// where that changes.
    fn bank(&self, x: usize) -> [bool; 3] {
        let on = if self.ba_val & 0x80_0000 != 0 {
            [true; 3]
        } else if self.ba_val & 0x7F_8000 != 0 {
            [false; 3]
        } else {
            let count = (self.ba_val as usize >> 5 & 0x3FF) + x;
            [count < 0x400, count < 0x300, count < 0x200]
        };
        on.map(|b| b != self.bank_mode)
    }

    /// The places of [`Self::bank`]'s changes.
    fn bank_edges(&self) -> [usize; 3] {
        let start = self.ba_val as usize >> 5 & 0x3FF;
        [0x400, 0x300, 0x200].map(|at: usize| at.saturating_sub(start))
    }
}

/// Fixed-size list of the places in a line where a road's PALs see something else.
struct Edges {
    at: [usize; 10],
    count: usize,
}

impl Edges {
    fn new(places: impl IntoIterator<Item = usize>) -> Self {
        let mut e = Self { at: [SCREEN; 10], count: 0 };
        for x in places {
            if x > 0 && x < SCREEN && e.count < 9 {
                e.at[e.count] = x;
                e.count += 1;
            }
        }
        e.at[e.count] = SCREEN;
        e.count += 1;
        e.at[..e.count].sort_unstable();
        e
    }

    /// The stretches between the places.
    fn spans(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let mut from = 0;
        self.at[..self.count].iter().filter_map(move |&to| {
            let span = (from, to);
            from = to;
            (span.0 < span.1).then_some(span)
        })
    }
}

/// The 8 pixels of a byte, its highest bit first, as bytes of 0 or 1.
const fn spread(v: u8) -> u64 {
    let mut out = 0;
    let mut i = 0;
    while i < 8 {
        out |= (v as u64 >> (7 - i) & 1) << (8 * i);
        i += 1;
    }
    out
}

static SPREAD: [u64; 256] = {
    let mut out = [0; 256];
    let mut i = 0;
    while i < 256 {
        out[i] = spread(i as u8);
        i += 1;
    }
    out
};

/// Puts strips of 8 pixels on a line. The first starts `skip` pixels before it.
fn strips(line: &mut [u8; SCREEN], skip: usize, mut strip: impl FnMut(usize) -> u64) {
    let mut wide = [0; SCREEN + 8];
    for (n, out) in wide.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        *out = strip(n).to_le_bytes();
    }
    line.copy_from_slice(&wide[skip..skip + SCREEN]);
}

/// The places in a picture where the spray's shift register may light a pixel, and its value there.
fn spray() -> Vec<Vec<(u8, u16)>> {
    let mut v = 0u16;
    (0..LINES)
        .map(|_| {
            let mut line = Vec::new();
            for x in 0..SCREEN {
                if v & 0xA820 == 0x2820 {
                    line.push((x as u8, v));
                }
                v = v << 1 | (v >> 6 & 1 ^ v >> 15 & 1 ^ 1);
            }
            line
        })
        .collect()
}

/// The video board of one of the two games.
#[derive(Clone, Debug)]
pub struct Video {
    buggy_boy: bool,
    /// One screen and not three.
    single: bool,
    width: usize,
    chars: Vec<u8>,
    objects: Vec<u8>,
    road: Vec<u8>,
    object_map: Vec<u8>,
    object_luts: Vec<u8>,
    proms: Vec<u8>,
    palette: [[u8; 4]; 256],
    spray: Vec<Vec<(u8, u16)>>,
    /// The picture as palette entries.
    picture: Vec<u8>,
}

impl Video {
    /// The board with a set's ROMs; `single` for one screen.
    ///
    /// # Errors
    /// When one is missing.
    pub fn new(set: &LoadedRomSet, buggy_boy: bool, single: bool) -> Result<Self, String> {
        let proms = take(set, "proms")?;
        let width = if single { SCREEN } else { 3 * SCREEN };
        let palette: [[u8; 4]; 256] = std::array::from_fn(|i| {
            let [r, g, b] = std::array::from_fn(|c| {
                if buggy_boy {
                    let v = proms[c * 0x100 + i];
                    let bright = proms[0x300 + i] >> (2 - c) & 1;
                    [0x0D, 0x1E, 0x41, 0x8A]
                        .iter()
                        .enumerate()
                        .fold(6 * bright, |sum, (b, w)| sum + (v >> b & 1) * w)
                } else {
                    // The middle screen's PROMs, which are the same as the others'.
                    let v = proms[0x300 + c * 0x100 + i];
                    // A TTL output gives 4 V through about 50 ohms, or takes all but 0.05 V.
                    let (mut amps, mut paths) = (0.0, 0.0);
                    for (b, r) in OHMS.iter().enumerate() {
                        let (volts, r) = if v >> b & 1 != 0 { (4.0, r + 50.0) } else { (0.05, *r) };
                        amps += volts / r;
                        paths += 1.0 / r;
                    }
                    (amps / paths * 255.0 / 5.0 + 0.4) as u8
                }
            });
            [r, g, b, 0xFF]
        });
        // Buggy Boy's objects have the first 64 entries and its road the next. They change places
        // here, so that no object's entry is 0.
        let palette =
            if buggy_boy { std::array::from_fn(|i: usize| palette[i ^ 0x40]) } else { palette };
        Ok(Self {
            buggy_boy,
            single,
            width,
            chars: take(set, "char_tiles")?,
            objects: take(set, "obj_tiles")?,
            road: take(set, "road")?,
            object_map: take(set, "obj_map")?,
            object_luts: take(set, "obj_luts")?,
            proms,
            palette,
            spray: if buggy_boy { spray() } else { Vec::new() },
            picture: vec![0; width * LINES],
        })
    }

    /// Draws the picture from the character, road and object RAM and the registers as its first
    /// line had them.
    pub fn draw(
        &mut self,
        vram: &[u16],
        road: &[u16],
        objects: &[u16],
        mut regs: Registers,
        rgba: &mut [[u8; 4]],
    ) {
        let start = regs;
        let mut picture = std::mem::take(&mut self.picture);
        let mut passed = 0;
        for (y, line) in picture.chunks_exact_mut(self.width).enumerate() {
            self.characters(vram, start, y, line, false);
            if self.buggy_boy {
                self.buggy_boy_road(road, &regs, y, line);
            } else {
                self.tx1_road(road, &regs, y, &mut passed, line);
            }
            regs.line(self.buggy_boy);
        }
        self.draw_objects(objects, &mut picture);
        for (y, line) in picture.chunks_exact_mut(self.width).enumerate() {
            self.characters(vram, start, y, line, true);
        }
        for (px, &i) in rgba.iter_mut().zip(&picture) {
            *px = self.palette[usize::from(i)];
        }
        self.picture = picture;
    }

    /// A line of characters: all that lies behind the road, or (`front`) those that lie before
    /// everything.
    fn characters(&self, vram: &[u16], regs: Registers, y: usize, line: &mut [u8], front: bool) {
        let columns = if self.single { 64 } else { 128 };
        let scroll = vram[if self.single { 0x7FF } else { 0xFFF }];
        let row = if !self.buggy_boy || y < 64 {
            y
        } else {
            let at = (y + usize::from(scroll >> 10 | 0xC0) + 1) & 0xFF;
            if at < 64 { at | 0xC0 } else { at }
        };
        let scrolls = (64..128).contains(&row) && (self.buggy_boy || regs.slock);
        let mut at = if scrolls { usize::from(scroll) & (columns * 8 - 1) } else { 0 };
        let colors = &self.proms[if self.buggy_boy { 0x400 } else { 0x900 }..][..0x100];
        let (front_bank, sky) = if self.buggy_boy {
            let height = usize::from(regs.sky & 0x7F) + y;
            (0x80, (regs.sky & 0x80 != 0).then_some(0xC0 | (height >> 2 & 0x3F) as u8))
        } else {
            (0x40, None)
        };
        let words = &vram[(row >> 3) * columns..][..columns];
        let mut x = 0;
        while x < self.width {
            let fine = at & 7;
            let run = (8 - fine).min(self.width - x);
            let word = words[at >> 3 & (columns - 1)];
            let at_rom = usize::from(word & 0x3FF | (word & 0x8000) >> 5) << 3 | row & 7;
            let (low, high) = (self.chars[0x4000 + at_rom], self.chars[at_rom]);
            let color = (word >> 8) as u8 & 0xFC;
            let out = &mut line[x..x + run];
            x += run;
            at += run;
            if front && (color & 0x80 == 0 || low | high == 0) {
                continue;
            }
            let pen = |p: u8| front_bank | color >> 2 & 0x30 | colors[usize::from(color | p)] & 15;
            let first = sky.unwrap_or_else(|| pen(0));
            if low | high == 0 {
                out.fill(first);
                continue;
            }
            let pens = [first, pen(1), pen(2), pen(3)];
            let pixels = (SPREAD[usize::from(high)] << 1 | SPREAD[usize::from(low)]).to_le_bytes();
            for (px, &p) in out.iter_mut().zip(&pixels[fine..]) {
                if !front || p != 0 {
                    *px = pens[usize::from(p)];
                }
            }
        }
    }

    /// Buggy Boy's road: one, with walls, tunnels, water and a line across it.
    fn buggy_boy_road(&self, ram: &[u16], regs: &Registers, y: usize, line: &mut [u8]) {
        let list = if regs.flags & 2 != 0 { 0x400 } else { 0x600 };
        let depth = usize::from(regs.h_val >> 7 & 0x7F);
        let word = ram[list + (!depth & 0x7F)];
        let sign = |w: u16| u16::from(w & 0xFC00 != 0) << 10;
        let across = (word & 0x8000) >> 1
            | u16::from(word & 0xFC00 == 0xFC00) << 11
            | sign(word)
            | word & 0x3FF;
        let sld = self.road[0x4600 + depth].wrapping_add(regs.slin_val) & 0x38;
        let passed = |n: usize| usize::from(ram[list + 0xF0 + n]) < y;
        // The walls' places: whether each counter runs, where it ends, and its two upper bits.
        let walls: [Wall; 4] = std::array::from_fn(|n| {
            let w = ram[list + 0xFC + n];
            let at = u32::from(regs.wa8) + u32::from((w >> 15) << 11 | sign(w) | w & 0x3FF);
            let (out, all) = (at & 0x800 != 0, at & 0x400 != 0);
            Wall {
                until: if all { 0 } else { SCREEN - (at & 0xFF) as usize },
                low: (at & 0x100 != 0 || all) && !out,
                high: (at & 0x200 != 0 || all) && !out,
            }
        });
        let vp: [bool; 8] = std::array::from_fn(|n| n > 0 && passed(n));
        let scol = if vp[7] { regs.scol } else { regs.scol >> 8 };
        let rules = BuggyBoyLine {
            single: self.single,
            vp,
            walls,
            flags: regs.flags,
            sld,
            near: regs.h_val & 0x8000 != 0 || regs.shift & 0x80 == 0,
            rm: [scol & 0x10 != 0, scol & 0x20 != 0],
            rcmd: (scol & 15) as u8,
            tcmd: ((regs.scol & 0xC000) >> 12 | (regs.scol & 0xC0) >> 6) as u8,
            colors: &self.proms[0x1500..0x1600],
        };
        let edges = Edges::new(walls.iter().map(|w| w.until).chain(regs.bank_edges()));
        let sparks = &self.spray[y];
        let wave = (u16::from(regs.flags >> 6 & 1), u16::from(regs.flags >> 7));
        let far = (depth >> 3 & 14 | depth >> 1 & 1) as u16;
        let mut strip = [0; SCREEN];
        for (n, out) in line.as_chunks_mut::<SCREEN>().0.iter_mut().enumerate() {
            let screen = if self.single { 1 } else { n };
            strips(&mut strip, usize::from(across & 7), |k| {
                self.road_strip(screen, across.wrapping_add(k as u16 * 8) & 0x7FFF, depth, sld)
            });
            let mut lit = [false; SCREEN];
            for (from, to) in edges.spans() {
                let rules = rules.at(screen, from, regs.bank(from)[screen]);
                let mut table = [EMPTY; 32];
                let mut x = from;
                while x < to {
                    let bits = strip[x];
                    let entry = &mut table[usize::from(bits & 31)];
                    if *entry == EMPTY {
                        *entry = rules.pixel(bits);
                    }
                    // Most of the road is wide and plain.
                    let plain = x + 8 <= to && strip[x..x + 8] == [bits; 8];
                    let next = if plain { x + 8 } else { x + 1 };
                    if *entry != 0 {
                        out[x..next].fill(*entry);
                        lit[x..next].fill(true);
                    }
                    x = next;
                }
            }
            for &(x, v) in sparks {
                let x = usize::from(x);
                if lit[x] && v & 1 != wave.0 && v >> 3 & 1 != wave.1 && far < v >> 8 & 15 {
                    out[x] &= !0x20;
                }
            }
        }
    }

    /// Eight pixels of Buggy Boy's road at `across` on `screen`: bits 0 to 3 from the ROMs, and bit
    /// 4 the side of the road.
    fn road_strip(&self, screen: usize, across: u16, depth: usize, sld: u8) -> u64 {
        const ONES: u64 = 0x0101_0101_0101_0101;
        let at = (usize::from(across) & 0x780) + 128 + SCREEN * screen;
        let flip = at & 0x200 == 0;
        let on = at & 0x400 == 0 && (at & 0x800 != 0) == (across & 0x800 != 0);
        let reverse = !(on && flip || !on && across & 0x4000 != 0);
        let side = if reverse { ONES << 4 } else { 0 };
        if !on {
            return side;
        }
        let column = (at & 0x180 | usize::from(across) & 0x78) ^ if flip { 0x1F8 } else { 0 };
        let rom = column << 4 | depth;
        let prom = usize::from(flip) << 7 | usize::from(self.road[0x2000 | rom] & 0x7F);
        let plane = |n: usize, prom: usize| self.road[0x4000 + n * 0x200 + prom];
        let mut dirt = 0;
        if sld & 0x10 != 0 {
            let prom = 0x100 | usize::from(self.road[rom]);
            let other = if sld & 0x20 != 0 { !plane(1, prom) } else { plane(1, prom) };
            dirt = plane(0, prom) & other;
            if flip {
                dirt = dirt.reverse_bits();
            }
        }
        [plane(0, prom), plane(1, prom), plane(2, prom), dirt]
            .iter()
            .enumerate()
            .fold(side, |bits, (n, &v)| bits | SPREAD[usize::from(v)] << n)
    }

    /// TX-1's road: two that can part, with a tunnel over either.
    fn tx1_road(&self, ram: &[u16], regs: &Registers, y: usize, passed: &mut u8, line: &mut [u8]) {
        let list = usize::from(regs.flags & 3) << 8;
        let depth =
            if regs.h_val & 0x8000 != 0 { 0x7F } else { usize::from(!regs.h_val >> 7 & 0x7F) };
        let sld = self.proms[0x1700 + depth].wrapping_add(regs.slin_val);
        let load = |at: usize| {
            let w = ram[at ^ 0x7FF];
            let tile = w >> 3 & 0x7F
                | u16::from(w & 0xFC00 != 0) << 7
                | u16::from(w & 0xFC00 == 0xFC00) << 8;
            (tile, usize::from(w & 7))
        };
        let second = usize::from(regs.flags & 4 == 0) << 7;
        let roads = [load(0x80 + (list | depth)), load(second + (list | depth))];
        let position = |n: usize| ram[(list + n) ^ 0x7F8];
        for n in 2..=6 {
            *passed += u8::from(y > 0 && y as u16 - 1 == position(n));
        }
        let half = |w: u16| [(w & 0xFF) as usize, usize::from(w >> 8)];
        let (tunnel, edge) = (half(position(1)), half(position(0)));
        let rules = Tx1Line {
            va: position(7),
            passed: *passed,
            flags: regs.flags,
            scol: regs.scol,
            sld,
            tunnel,
            edge,
        };
        let edges = Edges::new(
            tunnel.iter().chain(&edge).map(|&start| 0xFF - start).chain(regs.bank_edges()),
        );
        let planes = |road: usize, screen: usize, k: usize| {
            let tile = usize::from(roads[road].0) + k;
            let column = (tile >> 5 & 15) + screen;
            let prom = if column & 12 == 0 && column & 3 != 3 {
                usize::from(self.road[(column & 3) * 0x2000 + (depth << 5 | tile & 31)])
            } else {
                0
            };
            (0..3).fold(0u64, |bits, n| {
                bits | SPREAD[usize::from(self.proms[0x1100 + n * 0x200 + prom])] << n
            })
        };
        let mut one = [0; SCREEN];
        let mut two = [0; SCREEN];
        for (screen, out) in line.as_chunks_mut::<SCREEN>().0.iter_mut().enumerate() {
            strips(&mut one, roads[0].1, |k| planes(0, screen, k));
            strips(&mut two, roads[1].1, |k| planes(1, screen, k));
            for (from, to) in edges.spans() {
                let rules = rules.at(screen, from, regs.bank(from)[screen]);
                if rules.hidden() {
                    continue;
                }
                let mut table = [EMPTY; 64];
                for x in from..to {
                    let bits = one[x] | two[x] << 3;
                    let entry = &mut table[usize::from(bits & 63)];
                    if *entry == EMPTY {
                        *entry = rules.pixel(bits);
                    }
                    out[x] = 0xC0 | *entry;
                }
            }
        }
    }

    /// The objects, which a list in RAM places and scales.
    fn draw_objects(&self, ram: &[u16], picture: &mut [u8]) {
        let mask = match (self.buggy_boy, self.single) {
            (false, _) => 0xFFF,
            (true, false) => 0x7FF,
            (true, true) => 0x3FF,
        };
        for o in ram[..0x180].as_chunks::<8>().0 {
            if o[0] & 0xFF00 == 0xFF00 {
                return;
            }
            let wide = u32::from(o[2] & 0xFF);
            if wide == 0 {
                continue;
            }
            let object = Object {
                code: usize::from(o[0] & 0xFF),
                attributes: usize::from(o[2] >> 8),
                step: (128 << 16) / wide,
                mask,
            };
            let mut row = o[1];
            for y in usize::from(o[0] >> 8) + 1..LINES {
                let at = object.code << 4 | usize::from(row >> 11 & 15);
                let first = self.object_luts[at];
                if row & 0x8000 != 0 || first == 0xFF {
                    break;
                }
                let line = &mut picture[y * self.width..][..self.width];
                self.object_row(&object, first, row, u32::from(o[4]) & mask, line);
                row = row.wrapping_add(o[3]);
            }
        }
    }

    fn object_row(&self, o: &Object, first: u8, row: u16, left: u32, line: &mut [u8]) {
        let flip = o.attributes & 0x80 != 0;
        let (page, order) = if self.buggy_boy {
            let page = (o.code & 0x80) << 5 | (o.code & 0x40) << 6;
            let page = page & 0x1000 | usize::from(self.proms[0x1600 + o.code]) << 8 & 0x1F00;
            // The map's rows have 16, 8 or 4 tiles.
            let order = match (page & 0x800 != 0 || page & 0x1000 == 0, page & 0x200 == 0) {
                (true, _) => 15,
                (_, true) => 7,
                _ => 3,
            };
            (page, order)
        } else {
            let page = usize::from(self.proms[0x1000 + o.code] & 15) << 8;
            let order = match (page & 0xC00, page & 0x200) {
                (0xC00, _) => 15,
                (0, 0) => 3,
                _ => 7,
            };
            (page, order)
        };
        let mut x = left;
        let mut place = u32::from(first) << 21;
        let mut ended = false;
        // An object without an end would never stop.
        for _ in 0..0x1000 {
            let column = place >> 19 & o.mask;
            let at = (page << 2) + (column as usize ^ if flip { order } else { 0 });
            let tile = if self.buggy_boy {
                self.buggy_boy_tile(at, o.attributes, row)
            } else {
                self.tx1_tile(at, o.attributes, row)
            };
            let flip = if tile.flip != flip { 7 } else { 0 };
            while place >> 19 & o.mask == column {
                if let Some(px) = line.get_mut(x as usize) {
                    let bit = (place >> 16 & 7) ^ flip;
                    let pen = (tile.high >> bit & 1) << 1 | tile.low >> bit & 1;
                    let color = tile.colors[(x & 1) as usize][usize::from(pen)];
                    if color != 0 {
                        *px = color;
                    }
                }
                x = (x + 1) & o.mask;
                place = place.wrapping_add(o.step);
            }
            if tile.end && ended {
                return;
            }
            ended |= tile.end;
        }
    }

    fn buggy_boy_tile(&self, at: usize, attributes: usize, row: u16) -> Tile {
        let map = [self.object_map[at & 0x7FFF], self.object_map[0x8000 + (at & 0x7FFF)]];
        let word = usize::from(u16::from_le_bytes(map));
        let group = if word & 0x1000 != 0 { word } else { attributes << 6 } & 0xC0;
        let line = usize::from(row >> 8 & 7);
        let rom = ((word & !0xC0 | group) << 3 | line) & 0x7FFF;
        let bank = attributes >> 3 & 2 | word >> 13 & 1;
        let lut = (attributes >> 4 & 1) << 13 | (word >> 13 & 1) << 12 | word & 0xF3F | group;
        let code = (attributes << 8 & 0xC00 ^ 0xC00)
            | (attributes & 0x60) << 3
            | usize::from(self.object_luts[0x2000 + lut]);
        let color = |odd: usize, pen: usize| {
            let prom = code << 1 & 0x600 | (code & 0x7F) << 2 | pen;
            let prom = self.proms[if odd != 0 { 0x500 } else { 0xD00 } + prom];
            !((code >> 6 & 0x30) as u8 | prom) & 0x3F
        };
        // A bank has no ROMs on boards with three pairs of them.
        let data = |at: usize| self.objects.get(bank * 0x10000 + at).copied().unwrap_or(0);
        Tile {
            high: data(rom),
            low: data(0x8000 + rom),
            flip: word & 0x8000 == 0,
            end: word & 0x4000 != 0,
            colors: pens(code & 0x80 != 0, 0x40, color),
        }
    }

    fn tx1_tile(&self, at: usize, attributes: usize, row: u16) -> Tile {
        let map = [self.object_map[0x4000 + (at & 0x3FFF)], self.object_map[at & 0x3FFF]];
        let word = usize::from(u16::from_le_bytes(map));
        let mut tile = word & 0xC3F;
        tile |= if word & 0x1000 != 0 { word & 0x3C0 } else { (attributes & 15) << 6 };
        if word & 0x2000 == 0 {
            tile |= (attributes & 0x70) << 8;
        }
        tile = tile & !0x1000 | (word >> 10 & 1) << 12;
        let bank = (tile >> 11 & 1) * 0x8000;
        let rom = (tile << 3 | usize::from(row >> 8 & 7)) & 0x3FFF;
        let lut = tile & 0x3FF | (tile & 0x7000) >> 2 | (tile >> 11 & 1) << 13;
        let code = usize::from(self.object_luts[0x2000 + (lut & 0x3FFF)]);
        let color = |odd: usize, pen: usize| {
            let prom = (code << 2 | pen) & 0x1FF;
            !self.proms[if odd != 0 { 0xC00 } else { 0xE00 } + prom] & 0x3F
        };
        Tile {
            high: self.objects[bank + rom],
            low: self.objects[bank + 0x4000 + rom],
            flip: word & 0x8000 == 0,
            end: word & 0x4000 != 0,
            colors: pens(code & 0x80 != 0, 0x80, color),
        }
    }
}

/// The resistors of TX-1's colours, bit 0 first.
const OHMS: [f64; 4] = [2200.0, 1000.0, 470.0, 220.0];
/// A table entry not worked out yet: no road pixel is this.
const EMPTY: u8 = 0xFF;

/// An object of the list.
struct Object {
    code: usize,
    attributes: usize,
    /// Pixels of the object for one of the screen, in 65,536ths.
    step: u32,
    mask: u32,
}

/// Eight pixels of an object's line.
struct Tile {
    high: u8,
    low: u8,
    flip: bool,
    /// The map says that the object ends: at the second one it does.
    end: bool,
    /// Palette entries for even and odd pixels, 0 for none.
    colors: [[u8; 4]; 2],
}

/// Palette entries in `bank`, 0 for none.
fn pens(solid: bool, bank: u8, color: impl Fn(usize, usize) -> u8) -> [[u8; 4]; 2] {
    std::array::from_fn(|odd| {
        std::array::from_fn(|pen| if pen == 0 && !solid { 0 } else { bank | color(odd, pen) })
    })
}

/// One of the four counters that place Buggy Boy's walls.
#[derive(Clone, Copy)]
struct Wall {
    /// It runs up to this pixel.
    until: usize,
    low: bool,
    high: bool,
}

/// What Buggy Boy's PALs see on a line.
#[derive(Clone, Copy)]
struct BuggyBoyLine<'a> {
    single: bool,
    /// The positions down the screen that were passed, from 1 on.
    vp: [bool; 8],
    walls: [Wall; 4],
    flags: u8,
    sld: u8,
    near: bool,
    rm: [bool; 2],
    rcmd: u8,
    tcmd: u8,
    colors: &'a [u8],
}

impl<'a> BuggyBoyLine<'a> {
    /// The rest of the PALs' work that a stretch of pixels from `x` on shares.
    fn at(&self, screen: usize, x: usize, bank: bool) -> BuggyBoyPixels<'a> {
        let vp = &self.vp;
        let [tunnel, line, slants] = [8, 4, 1].map(|bit| self.flags & bit != 0);
        let [tm0, tm1] = [0x10, 0x20].map(|bit| self.flags & bit != 0);
        // Whether the pixel lies right of a left wall, and left of a right one, on each screen.
        let after = |w: Wall| {
            let done = x >= w.until;
            match screen {
                0 => done && w.low && w.high,
                1 => w.high && (w.low || done),
                _ => w.high || done && w.low,
            }
        };
        let before = |w: Wall| {
            let done = x >= w.until;
            match screen {
                0 => !(w.low && w.high && done),
                1 => !w.high || !done && !w.low,
                _ => !w.high && (!w.low || !done),
            }
        };
        let [w0, w1, w2, w3] = self.walls;
        let inside = !tunnel || (after(w1) || !vp[3] || vp[5]) && (before(w2) || vp[6] || !vp[4]);
        let mouth = if vp[2] { vp[7] || after(w0) && before(w3) } else { !vp[1] };
        let deep = vp[3] && vp[4] || tm0 || tm1 || !vp[1] || !tunnel;
        let plain = !vp[5] && !vp[6] || vp[7] || !line;
        BuggyBoyPixels {
            line: *self,
            bank,
            wall: !(inside && deep && (mouth || self.single)),
            slant: slants && bank,
            plain,
            side: [
                tm1 && !tm0 || !vp[1] && !vp[2] && (!vp[5] || vp[7]) || vp[3] && (!vp[5] || vp[7]),
                tm0 && !tm1 || !vp[1] && !vp[2] && (!vp[6] || vp[7]) || vp[4] && (!vp[6] || vp[7]),
            ],
            striped: self.sld & 8 == 0 || tm0 || tm1 || plain,
            tm: [tm0, tm1],
            tunnel,
            mouth,
            crossing: (vp[5] || vp[6]) && !vp[7] && !tm0 && !tm1,
        }
    }
}

struct BuggyBoyPixels<'a> {
    line: BuggyBoyLine<'a>,
    bank: bool,
    wall: bool,
    slant: bool,
    plain: bool,
    /// What the pixel's side of the road gives, for the left and the right one.
    side: [bool; 2],
    striped: bool,
    tm: [bool; 2],
    tunnel: bool,
    mouth: bool,
    crossing: bool,
}

impl BuggyBoyPixels<'_> {
    /// The palette entry for the ROMs' bits, 0 where there is no road.
    fn pixel(&self, bits: u8) -> u8 {
        let [p0, p1, p2, dirt, right] = std::array::from_fn(|n| bits >> n & 1 != 0);
        let l = &self.line;
        let [tm0, tm1] = self.tm;
        let o16 = self.plain || tm1 && (p1 && !p0 && !tm0 || p2 && tm0);
        let o15 = !self.tunnel
            || !self.wall && ((p0 || p1) && self.slant || self.side[usize::from(right)] || p2);
        let p5 = if l.tcmd & 8 != 0 { self.plain } else { o16 };
        if !(p2 && !l.near || !self.bank || !p5 || !o15) {
            return 0;
        }
        let edge = !p2 && right && o15
            || self.tunnel && !self.mouth
            || self.tunnel && self.crossing && p2 && o15;
        let [rm0, rm1] = l.rm;
        let [fast, slow] = [l.sld & 0x10 == 0, l.sld & 0x20 == 0];
        let light = self.striped
            && (l.near
                || !o15
                || !p5
                || p2 && p1 && p0 && rm1 && !rm0
                || !p2 && p1 && p0 && fast && rm0
                || p2 && p0 && slow && !rm1 && (!rm0 || !p1)
                || p2 && p1 && p0 && fast && (slow || rm1)
                || !dirt && (!p2 && !rm0 || !p1 && rm1 || !p2 && !p1 || !p0));
        let on = p5 && o15;
        let low = u8::from(p5 && (p2 && rm1 || l.near && o15 || !p0) || !o15)
            | u8::from(on && (p0 && !rm0 || !p1 || l.near)) << 1
            | u8::from(on && (!p2 || l.near)) << 2
            | u8::from(edge) << 3;
        let high = if !l.vp[6] && !o16 {
            15
        } else if on {
            !l.rcmd & 15
        } else {
            !(l.tcmd & 7 | u8::from(o16) << 3) & 15
        };
        0x20 | u8::from(light) << 4 | l.colors[usize::from(high << 4 | low)] & 15
    }
}

/// What TX-1's PALs see on a line.
#[derive(Clone, Copy)]
struct Tx1Line {
    va: u16,
    passed: u8,
    flags: u8,
    scol: u16,
    sld: u8,
    /// Where the counters of the tunnel's and the road edge's places start, low and high.
    tunnel: [usize; 2],
    edge: [usize; 2],
}

impl Tx1Line {
    fn at(&self, screen: usize, x: usize, bank: bool) -> Tx1Pixels {
        let va = |bit: u32| self.va >> bit & 1 != 0;
        let [v0, v1, v2] = [1, 2, 4].map(|bit| self.passed & bit != 0);
        let [tunnel, stripe, change] = [8, 16, 32].map(|bit| self.flags & bit != 0);
        let full = |starts: [usize; 2]| starts.map(|start| start + x >= 0xFF);
        // The PALs for the three screens look at the same bits in another order: a pair that says on
        // which screen the place lies, and the counters.
        let beyond = |starts: [usize; 2], base: u32| {
            let [low, high] = full(starts);
            let [b0, b1, b2, b3] = [0, 1, 2, 3].map(|n| va(base + n));
            match screen {
                0 => !b2 || !b3 || !low || b0 && b1 && high,
                1 => b0 && b1 || !b3 || !b2 && !low || b1 && high,
                _ => !b3 && !b2 || b1 || !b3 && !low || b0 && high,
            }
        };
        let r = tunnel
            && ((v2 && !v0 || !v2 && v0) && beyond(self.tunnel, 8)
                || v2 && !v1 && !v0
                || !v2 && v1 && !v0
                || !v2 && !v1 && v0);
        let edge =
            tunnel && ((v2 && !v0 || !v2 && v1) && beyond(self.edge, 12) || !v2 && !v1 && v0);
        let [low, high] = full(self.tunnel);
        let [a8, a9, a10, a11] = [8, 9, 10, 11].map(va);
        let third = v1 && v0 && a11;
        let shade = !tunnel
            || !v1 && !v0
            || v2
            || match screen {
                0 => third && a10 && (!a8 && low || !a9 && low || !high && !low),
                1 => {
                    third
                        && (!a8 && low && !high || !a8 && a10 && !high || !a9 && low || a10 && !a9)
                }
                _ => {
                    v1 && v0 && a10 && !a9 && low && (!a8 || !high)
                        || third && !a9 && (!high || !a8)
                }
            };
        let second = v2 || !change;
        let shift = if second { 0 } else { 8 };
        Tx1Pixels {
            bank,
            r,
            shade,
            edge,
            stl: !stripe || v0 || !v2 && !change || change,
            scol: (self.scol >> shift & 7) as u8,
            sld: self.sld,
        }
    }
}

struct Tx1Pixels {
    bank: bool,
    r: bool,
    shade: bool,
    edge: bool,
    stl: bool,
    scol: u8,
    sld: u8,
}

impl Tx1Pixels {
    /// Whether there is no road at all.
    const fn hidden(&self) -> bool {
        self.bank && !self.r
    }

    /// The colour for three bits of each road.
    fn pixel(&self, bits: u8) -> u8 {
        let [a0, a1, a2, b0, b1, b2] = std::array::from_fn(|n| bits >> n & 1 != 0);
        let Self { bank, stl, .. } = *self;
        let [c3, c4, c5, c6] = [2, 4, 5, 6].map(|bit| self.sld >> bit & 1 != 0);
        let sel = !bank && (a2 && !b0 || !a0 && b2 || !a1 || !a2 || !b1 || !b2);
        let all = a0 && a1 && a2 && b0 && b1 && b2;
        let d3 = all
            || bank
            || if stl {
                let six = a1 && b1 && (!b0 || !a0 || !b2) || !a2 && a1 && b2 || a2 && !b2 && b1;
                let four = a2 && b2 && (!b1 || !a1);
                let five = !a2 && !a1 || !b2 && !b1;
                six && !c6 || four && !c4 || five && !c5
            } else {
                !c3
            };
        let low = if self.edge {
            0
        } else if sel {
            let d2 = stl && (!a2 || !b2);
            let d1 = !stl || !a2 && !a1 || !b1 && !b2 || a2 && !b1 || b2 && !a1;
            let d0 = !stl
                || !a2 && !a0 && b1
                || a1 && !b2 && !b0
                || !a2 && !a1 && !a0
                || !b2 && !b1 && !b0
                || a2 && a1 && !b0
                || !a0 && b2 && b1
                || a2 && !b1 && !b0
                || !a1 && !a0 && b2
                || !a2 && !a0 && b2
                || a2 && !b2 && !b0;
            u8::from(d2) << 2 | u8::from(d1) << 1 | u8::from(d0)
        } else {
            self.scol
        };
        u8::from(self.r) << 5 | u8::from(!(sel && self.shade)) << 4 | u8::from(d3) << 3 | low
    }
}
