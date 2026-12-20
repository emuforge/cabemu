//! A vector monitor: what a board's vector generator draws, as lines of light on a picture.
//!
//! A generator (Atari's DVG and AVG, and later ones) gives [`Stroke`]s in the units of its own
//! screen; [`BeamScreen`] knows no generator. It turns them into pixels with integers only, so the
//! picture is the same on every host.
//!
//! The spot is round and soft, about two pixels wide. A line is the spot moved along it, so its ends
//! fade over the spot's width and two lines that meet end to end join without a gap or a knot.
//! Light adds where lines cross, up to full brightness. A picture keeps the last complete list
//! until the next one, so a game that draws slower than the screen refreshes does not flicker.

use forge_state::{StateIo, Stateful};

/// One line of light, or a dot when both ends are the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stroke {
    /// Where it starts, across and down, in 1/65536 of the generator's screen units.
    pub from: (i32, i32),
    /// Where it ends.
    pub to: (i32, i32),
    /// Its colour at full brightness.
    pub rgb: [u8; 3],
    /// Its brightness, `0..=255`.
    pub level: u8,
    /// How long the beam rests on a dot, from 0 (as long as it takes to cross a spot's width) to
    /// 255 (long enough to glare). Lines leave it 0.
    pub dwell: u8,
}

impl Stateful for Stroke {
    fn state(&mut self, io: &mut StateIo) {
        self.from.state(io);
        self.to.state(io);
        self.rgb.state(io);
        self.level.state(io);
        self.dwell.state(io);
    }
}

/// The part of the generator's screen that the monitor shows, in its units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    /// The left edge.
    pub x: i32,
    /// The top edge.
    pub y: i32,
    /// Units across.
    pub w: i32,
    /// Units down.
    pub h: i32,
}

/// A coloured sheet over a part of the screen: its rows up to `bottom` (in 1/1000 of the height)
/// and the light it lets through of each colour (`0..=255`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Where the sheet ends, in 1/1000 of the screen's height from the top.
    pub bottom: u32,
    /// The light it lets through, red, green and blue.
    pub rgb: [u8; 3],
}

/// Fraction bits of a pixel in the drawing.
const FRAC: i32 = 8;
const ONE: i32 = 1 << FRAC;
/// How far from a line's middle its light reaches, in 1/256 pixels.
const REACH: i32 = 2 * ONE;
/// Steps of the spot's profile in one pixel.
const STEPS: usize = 32;
/// Lines shorter than this are dots.
const DOT: i64 = 192;
/// A row band and a column block of the map of drawn blocks.
const BAND: usize = 8;
const BLOCK: usize = 32;

/// The light across a line, by the distance from its middle in 1/32 pixels: a raised cosine two
/// pixels wide at half its height, whose sum over whole pixels is the same wherever the line lies.
const ACROSS: [u16; 65] = [
    256, 256, 255, 255, 254, 252, 250, 249, 246, 244, 241, 238, 234, 231, 227, 223, 219, 214, 209,
    204, 199, 194, 188, 183, 177, 171, 165, 159, 153, 147, 141, 134, 128, 122, 115, 109, 103, 97,
    91, 85, 79, 73, 68, 62, 57, 52, 47, 42, 37, 33, 29, 25, 22, 18, 15, 12, 10, 7, 6, 4, 2, 1, 1,
    0, 0,
];

/// The share of a spot's light that has passed a point, by the point's distance behind the line's
/// end in 1/32 pixels, from two pixels outside to two inside: the sum of [`ACROSS`].
const ALONG: [u16; 129] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 3, 3, 4, 5, 5, 6, 7, 8, 9, 10, 12, 13, 14, 16, 18,
    19, 21, 23, 25, 27, 30, 32, 34, 37, 40, 42, 45, 48, 51, 54, 57, 61, 64, 67, 71, 74, 78, 81, 85,
    89, 93, 96, 100, 104, 108, 112, 116, 120, 124, 128, 132, 136, 140, 144, 148, 152, 156, 160,
    163, 167, 171, 175, 178, 182, 185, 189, 192, 195, 199, 202, 205, 208, 211, 214, 216, 219, 222,
    224, 226, 229, 231, 233, 235, 237, 238, 240, 242, 243, 244, 246, 247, 248, 249, 250, 251, 251,
    252, 253, 253, 254, 254, 255, 255, 255, 255, 256, 256, 256, 256, 256, 256, 256, 256, 256,
];

/// A vector monitor's picture.
#[derive(Clone, Debug)]
pub struct BeamScreen {
    width: usize,
    height: usize,
    window: Window,
    sheets: &'static [Sheet],
    /// Brightness that each level gives.
    tone: [u8; 256],
    rgba: Vec<[u8; 4]>,
    /// The strokes the picture shows.
    shown: Vec<Stroke>,
    /// Blocks of the picture with light in them, a bit for every 32 columns, a word for every 8 rows.
    lit: Vec<u64>,
    /// The colour `shades` holds, and its light at each step of brightness.
    shade_of: u32,
    shades: [u32; 257],
}

const BLACK: [u8; 4] = [0, 0, 0, 0xFF];

impl BeamScreen {
    /// A dark screen of `width` by `height` pixels (up to 2,048 across) that shows `window`.
    /// `sheets` colour it from the top down, none for a bare screen. `tone` is the monitor's
    /// brightness for each level.
    #[must_use]
    pub fn new(
        width: usize,
        height: usize,
        window: Window,
        sheets: &'static [Sheet],
        tone: [u8; 256],
    ) -> Self {
        assert!(width <= 64 * BLOCK);
        Self {
            width,
            height,
            window,
            sheets,
            tone,
            rgba: vec![BLACK; width * height],
            shown: Vec::new(),
            lit: vec![0; height.div_ceil(BAND)],
            shade_of: u32::MAX,
            shades: [0; 257],
        }
    }

    /// Pixels across.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width as u32
    }

    /// Pixels down.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height as u32
    }

    /// The picture.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        self.rgba.as_flattened()
    }

    /// Shows `list` in place of what the screen showed. The same list again costs nothing.
    pub fn show(&mut self, list: &[Stroke]) {
        if self.shown == list {
            return;
        }
        self.darken();
        self.shown.clear();
        self.shown.extend_from_slice(list);
        let shown = std::mem::take(&mut self.shown);
        for s in &shown {
            self.stroke(s);
        }
        self.shown = shown;
    }

    fn darken(&mut self) {
        for (band, bits) in self.lit.iter_mut().enumerate() {
            let mut left = *bits;
            *bits = 0;
            let rows = band * BAND..((band + 1) * BAND).min(self.height);
            while left != 0 {
                let first = left.trailing_zeros() as usize;
                let run = (left >> first).trailing_ones() as usize;
                left &= !(((1u128 << run) - 1) as u64) << first | ((1u64 << first) - 1);
                let x0 = first * BLOCK;
                let x1 = ((first + run) * BLOCK).min(self.width);
                for y in rows.clone() {
                    self.rgba[y * self.width + x0..y * self.width + x1].fill(BLACK);
                }
            }
        }
    }

    /// A position in pixels, in 1/256.
    fn place(&self, (x, y): (i32, i32)) -> (i64, i64) {
        let w = &self.window;
        let at = |v: i32, origin: i32, units: i32, pixels: usize| {
            ((i64::from(v) - (i64::from(origin) << 16)) * ((pixels as i64) << FRAC))
                .div_euclid(i64::from(units) << 16)
        };
        (at(x, w.x, w.w, self.width), at(y, w.y, w.h, self.height))
    }

    fn stroke(&mut self, s: &Stroke) {
        let level = self.tone[usize::from(s.level)];
        if level == 0 || s.rgb == [0; 3] {
            return;
        }
        let (a, b) = (self.place(s.from), self.place(s.to));
        if self.sheets.is_empty() {
            self.part(a, b, s, level, s.rgb);
            return;
        }
        // Each sheet colours its own part of the line.
        let mut top = i64::MIN / 4;
        for sheet in self.sheets {
            let bottom = if sheet.bottom >= 1000 {
                i64::MAX / 4
            } else {
                (i64::from(sheet.bottom) * ((self.height as i64) << FRAC)) / 1000
            };
            if let Some((a, b)) = cut(a, b, top, bottom) {
                let tint =
                    |k: usize| ((u32::from(s.rgb[k]) * u32::from(sheet.rgb[k]) + 127) / 255) as u8;
                self.part(a, b, s, level, [tint(0), tint(1), tint(2)]);
            }
            top = bottom;
        }
    }

    fn part(&mut self, a: (i64, i64), b: (i64, i64), s: &Stroke, level: u8, rgb: [u8; 3]) {
        let margin = i64::from(4 * ONE);
        let (right, down) = ((self.width as i64) << FRAC, (self.height as i64) << FRAC);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let colour = scale(u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 0]), u32::from(level) + 1);
        if dx.abs() < DOT && dy.abs() < DOT {
            let at = ((a.0 + b.0) >> 1, (a.1 + b.1) >> 1);
            if (-margin..right + margin).contains(&at.0) && (-margin..down + margin).contains(&at.1)
            {
                self.dot(at.0 as i32, at.1 as i32, colour, s.dwell);
            }
            return;
        }
        // What is far outside is cut off first, so that the rest fits in 32 bits.
        let Some((a, b)) = cut(a, b, -margin, down + margin) else { return };
        let Some((a, b)) = cut(swap(a), swap(b), -margin, right + margin) else { return };
        let (a, b) = (swap(a), swap(b));
        self.line((a.0 as i32, a.1 as i32), (b.0 as i32, b.1 as i32), colour);
    }

    fn set_shades(&mut self, colour: u32) {
        if self.shade_of != colour {
            self.shade_of = colour;
            for (w, shade) in self.shades.iter_mut().enumerate() {
                *shade = scale(colour, w as u32);
            }
        }
    }

    /// Draws a line between two positions in 1/256 pixels.
    fn line(&mut self, a: (i32, i32), b: (i32, i32), colour: u32) {
        self.set_shades(colour);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let steep = dy.abs() > dx.abs();
        // Along the longer axis (u) and across it (v), from the lower end of u.
        let turn = |p: (i32, i32)| if steep { (p.1, p.0) } else { p };
        let (mut p, mut q) = (turn(a), turn(b));
        if p.0 > q.0 {
            std::mem::swap(&mut p, &mut q);
        }
        let (du, dv) = (i64::from(q.0 - p.0), i64::from(q.1 - p.1));
        let length = isqrt((du * du + dv * dv) as u64) as i64;
        if length == 0 || du == 0 {
            return;
        }
        // v for each whole step of u, in 1/65536 pixels; the cosine and sine in 1/65536.
        let slope = (dv << 16) / du;
        let cos = ((du << 16) / length) as i32;
        let sin = (dv << 16) / length;
        let spread = ((i64::from(REACH) << 16) / i64::from(cos)) as i32;
        let (size_u, size_v) =
            if steep { (self.height, self.width) } else { (self.width, self.height) };
        let first = ((p.0 - REACH) >> FRAC).max(0);
        let last = ((q.0 + REACH) >> FRAC).min(size_u as i32 - 1);
        let along = |u: i32| (i64::from((u << FRAC) + ONE / 2 - p.0) * length) / du;
        let near_end = |u: i32| {
            let at = along(u);
            at < i64::from(3 * ONE) || length - at < i64::from(3 * ONE)
        };
        // Only a few steps are near an end, and those between need no more than the distance across.
        let (mut from, mut to) = (first, last);
        while from <= last && near_end(from) {
            from += 1;
        }
        while to >= from && near_end(to) {
            to -= 1;
        }
        // The line's middle at a step, in 1/65536 of 1/256 pixels past `p.1`.
        let mid = |u: i32| i64::from((u << FRAC) + ONE / 2 - p.0) * slope;
        let sides = Sides { steep, spread, size: size_v as i32 };
        for u in (first..from).chain(to + 1..=last) {
            let at = along(u);
            let shade = |off| weight(off, cos, sin, at, length, true);
            self.across(u as usize, p.1 + (mid(u) >> 16) as i32, sides, shade);
        }
        let mut v = mid(from);
        for u in from..=to {
            self.across(u as usize, p.1 + (v >> 16) as i32, sides, |off| across(off, cos));
            v += slope << FRAC;
        }
    }

    /// The pixels of a line at one step of its longer axis, whose middle is at `mid` on the other.
    #[inline(always)]
    fn across(&mut self, u: usize, mid: i32, sides: Sides, shade: impl Fn(i32) -> usize) {
        let Sides { steep, spread, size } = sides;
        let lo = ((mid - spread + ONE / 2) >> FRAC).max(0);
        let hi = ((mid + spread - ONE / 2) >> FRAC).min(size - 1);
        if lo > hi {
            return;
        }
        let mut off = (lo << FRAC) + ONE / 2 - mid;
        let (lo, hi, width) = (lo as usize, hi as usize, self.width);
        if steep {
            self.lit[u / BAND] |= 1 << (lo / BLOCK) | 1 << (hi / BLOCK);
            let row = u * width;
            for pixel in &mut self.rgba[row + lo..=row + hi] {
                add(pixel, self.shades[shade(off)]);
                off += ONE;
            }
        } else {
            let bit = 1 << (u / BLOCK);
            self.lit[lo / BAND] |= bit;
            self.lit[hi / BAND] |= bit;
            for pixel in self.rgba[lo * width + u..].iter_mut().step_by(width).take(hi - lo + 1) {
                add(pixel, self.shades[shade(off)]);
                off += ONE;
            }
        }
    }

    /// Draws a dot: a spot as wide as a line, and up to half as wide again and three times as much light
    /// the longer the beam rests there.
    fn dot(&mut self, x: i32, y: i32, colour: u32, dwell: u8) {
        let dwell = i32::from(dwell);
        self.set_shades(colour);
        let size = ONE + dwell / 2;
        // Light past full brightness widens the spot's core, as it does on the tube.
        let gain = 256 + dwell * 2;
        let reach = (REACH * size) >> FRAC;
        let (x0, x1) =
            (((x - reach) >> FRAC).max(0), ((x + reach) >> FRAC).min(self.width as i32 - 1));
        let (y0, y1) =
            (((y - reach) >> FRAC).max(0), ((y + reach) >> FRAC).min(self.height as i32 - 1));
        if x0 > x1 || y0 > y1 {
            return;
        }
        for py in y0..=y1 {
            let dy = (py << FRAC) + ONE / 2 - y;
            self.lit[py as usize / BAND] |= 1 << (x0 as usize / BLOCK) | 1 << (x1 as usize / BLOCK);
            for px in x0..=x1 {
                let dx = (px << FRAC) + ONE / 2 - x;
                let far = isqrt((dx * dx + dy * dy) as u64) as i32;
                let step = ((far << FRAC) / size) as usize * STEPS / ONE as usize;
                let w = i32::from(*ACROSS.get(step).unwrap_or(&0));
                let w = ((w * gain) >> 8).min(256) as usize;
                add(&mut self.rgba[py as usize * self.width + px as usize], self.shades[w]);
            }
        }
    }
}

impl Stateful for BeamScreen {
    /// The strokes shown; the picture is drawn from them again on loading.
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BEAM", 1, |io, _| {
            let mut shown = self.shown.clone();
            shown.state(io);
            if io.loading() {
                self.darken();
                self.shown.clear();
                self.show(&shown);
            }
        });
    }
}

/// Whether a line runs down more than across, how far its light reaches to each side of a step's
/// middle, and the picture's size that way.
#[derive(Clone, Copy)]
struct Sides {
    steep: bool,
    spread: i32,
    size: i32,
}

/// The light (`0..=256`) a line gives a pixel `off` from its middle across the longer axis.
#[inline(always)]
fn across(off: i32, cos: i32) -> usize {
    // At most 3 pixels and a bit, times 1.
    let step = (off.unsigned_abs() * cos as u32) >> 16;
    usize::from(*ACROSS.get(step as usize * STEPS / ONE as usize).unwrap_or(&0))
}

/// The same at a step whose middle is `along` from its start.
#[inline(always)]
fn weight(off: i32, cos: i32, sin: i64, along: i64, length: i64, near_end: bool) -> usize {
    let w = across(off, cos) as u32;
    if !near_end {
        return w as usize;
    }
    // The pixel's own place along the line: the middle's, moved by how far it is across.
    let t = along + ((i64::from(off) * sin) >> 16);
    let ramp = |d: i64| {
        let i = d * STEPS as i64 / i64::from(ONE) + 64;
        u32::from(ALONG[i.clamp(0, 128) as usize])
    };
    let end = (ramp(t) + ramp(length - t)).saturating_sub(256);
    ((w * end) >> 8) as usize
}

/// The part of the line from `a` to `b` whose second coordinate is in `low..high`.
fn cut(a: (i64, i64), b: (i64, i64), low: i64, high: i64) -> Option<((i64, i64), (i64, i64))> {
    if (a.1 < low && b.1 < low) || (a.1 >= high && b.1 >= high) {
        return None;
    }
    let at = |y: i64| {
        a.0 + ((i128::from(b.0 - a.0) * i128::from(y - a.1)) / i128::from(b.1 - a.1)) as i64
    };
    let fit = |p: (i64, i64)| {
        if p.1 < low {
            (at(low), low)
        } else if p.1 > high {
            (at(high), high)
        } else {
            p
        }
    };
    Some((fit(a), fit(b)))
}

fn swap(p: (i64, i64)) -> (i64, i64) {
    (p.1, p.0)
}

/// `colour`'s channels times `by` / 256.
#[inline(always)]
fn scale(colour: u32, by: u32) -> u32 {
    let rb = (((colour & 0x00FF_00FF) * by) >> 8) & 0x00FF_00FF;
    let g = (((colour & 0x0000_FF00) * by) >> 8) & 0x0000_FF00;
    rb | g
}

/// Adds light to a pixel, each channel up to 255.
#[inline(always)]
fn add(pixel: &mut [u8; 4], light: u32) {
    let a = u32::from_le_bytes(*pixel);
    let low = (a & 0x7F7F_7F7F) + (light & 0x7F7F_7F7F);
    let sum = low ^ ((a ^ light) & 0x8080_8080);
    let over = ((a & light) | ((a | light) & !sum)) & 0x8080_8080;
    *pixel = (sum | ((over >> 7) * 0xFF)).to_le_bytes();
}

/// The whole part of a square root.
fn isqrt(n: u64) -> u64 {
    n.isqrt()
}

/// A monitor's brightness for each level, from its brightness at 16 even steps of which the last
/// is level 240 and above.
#[must_use]
pub const fn tone(steps: &[u8; 16]) -> [u8; 256] {
    let mut t = [steps[15]; 256];
    let mut i = 0;
    while i < 240 {
        let (low, high) = (steps[i / 16] as usize, steps[i / 16 + 1] as usize);
        t[i] = (low + (high - low) * (i % 16) / 16) as u8;
        i += 1;
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [u8; 3] = [255; 3];
    const EVEN: [u8; 16] =
        [0, 17, 34, 51, 68, 85, 102, 119, 136, 153, 170, 187, 204, 221, 238, 255];

    fn screen(sheets: &'static [Sheet]) -> BeamScreen {
        BeamScreen::new(320, 240, Window { x: 0, y: 0, w: 320, h: 240 }, sheets, tone(&EVEN))
    }

    fn line(from: (i32, i32), to: (i32, i32)) -> Stroke {
        Stroke {
            from: (from.0 << 16, from.1 << 16),
            to: (to.0 << 16, to.1 << 16),
            rgb: WHITE,
            level: 255,
            dwell: 0,
        }
    }

    fn light(s: &BeamScreen) -> u64 {
        s.rgba().as_chunks::<4>().0.iter().map(|p| u64::from(p[0])).sum()
    }

    fn at(s: &BeamScreen, x: usize, y: usize) -> [u8; 3] {
        let p = (y * 320 + x) * 4;
        [s.rgba()[p], s.rgba()[p + 1], s.rgba()[p + 2]]
    }

    #[test]
    fn a_line_in_two_parts_looks_like_one() {
        let (mut one, mut two) = (screen(&[]), screen(&[]));
        one.show(&[line((10, 20), (200, 115))]);
        two.show(&[line((10, 20), (110, 70)), line((110, 70), (200, 115))]);
        let worst = one
            .rgba()
            .iter()
            .zip(two.rgba())
            .map(|(a, b)| (i32::from(*a) - i32::from(*b)).abs())
            .max();
        assert!(worst < Some(12), "{worst:?}");
    }

    #[test]
    fn lines_give_the_same_light_for_their_length_in_every_direction() {
        let mut per_pixel = Vec::new();
        for to in [(200, 100), (190, 150), (171, 171), (150, 190), (100, 200), (10, 130), (30, 30)]
        {
            let mut s = screen(&[]);
            s.show(&[line((100, 100), to)]);
            let (dx, dy) = (f64::from(to.0 - 100), f64::from(to.1 - 100));
            per_pixel.push(light(&s) as f64 / dx.hypot(dy));
        }
        let (lo, hi) = per_pixel.iter().fold((f64::MAX, 0f64), |(l, h), v| (l.min(*v), h.max(*v)));
        assert!(hi / lo < 1.04, "{per_pixel:?}");
    }

    #[test]
    fn light_adds_where_lines_cross_and_stops_at_full() {
        let mut half = line((10, 50), (100, 50));
        half.level = 100;
        let mut other = line((50, 10), (50, 100));
        other.level = 100;
        let mut s = screen(&[]);
        s.show(&[half, other]);
        assert!(at(&s, 50, 50)[0] > at(&s, 80, 50)[0] + 60);
        s.show(&[half, other, half, other, half]);
        assert_eq!(at(&s, 50, 50), [255; 3]);
    }

    #[test]
    fn a_new_list_leaves_nothing_of_the_old_one() {
        let mut s = screen(&[]);
        let mut dot = line((318, 238), (318, 238));
        dot.dwell = 255;
        s.show(&[line((0, 0), (319, 239)), line((319, 0), (0, 239)), dot]);
        assert!(light(&s) > 0);
        s.show(&[]);
        assert!(s.rgba().as_chunks::<4>().0.iter().all(|p| *p == BLACK));
    }

    #[test]
    fn a_dot_the_beam_rests_on_glares() {
        let (mut plain, mut rest) = (screen(&[]), screen(&[]));
        let mut dot = line((100, 100), (100, 100));
        dot.level = 120;
        plain.show(&[dot]);
        dot.dwell = 255;
        rest.show(&[dot]);
        assert!(light(&plain) > 0);
        assert!(light(&rest) > 3 * light(&plain));
    }

    #[test]
    fn lines_far_outside_are_cut_at_the_edge() {
        let mut s = screen(&[]);
        s.show(&[line((-30000, 120), (30000, 120)), line((-30000, -30000), (30000, 30000))]);
        assert_eq!(at(&s, 0, 120)[0], at(&s, 319, 119)[0]);
        assert!(at(&s, 100, 100)[0] > 100);
        s.show(&[line((500, 10), (500, 200)), line((10, -50), (200, -50))]);
        assert_eq!(light(&s), 0);
    }

    #[test]
    fn each_sheet_colours_its_own_part_of_a_line() {
        static TWO: [Sheet; 2] =
            [Sheet { bottom: 500, rgb: [255, 0, 0] }, Sheet { bottom: 1000, rgb: [0, 255, 0] }];
        let mut s = screen(&TWO);
        s.show(&[line((100, 10), (100, 230))]);
        assert_eq!(at(&s, 100, 60)[1], 0);
        assert!(at(&s, 100, 60)[0] > 100);
        assert_eq!(at(&s, 100, 180)[0], 0);
        assert!(at(&s, 100, 180)[1] > 100);
    }

    #[test]
    fn a_loaded_screen_shows_the_saved_picture() {
        let mut a = screen(&[]);
        a.show(&[line((5, 5), (300, 200)), line((7, 99), (7, 99))]);
        let mut io = StateIo::save();
        a.state(&mut io);
        let mut b = screen(&[]);
        b.show(&[line((9, 200), (300, 1))]);
        let mut io = StateIo::load(io.into_bytes());
        b.state(&mut io);
        assert_eq!(io.failed(), None);
        assert_eq!(a.rgba(), b.rgba());
        let mut probe = StateIo::probe();
        a.state(&mut probe);
        assert!(probe.shape().starts_with("BEAMv1{"), "{}", probe.shape());
    }
}
