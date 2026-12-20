//! Coloured sheets in front of a black and white vector monitor: shapes that give the lines under
//! them their colour, and what a sheet shows of itself where no line is.

use cab_board::beam::Stroke;

/// A shape, in a drawing's own units.
#[derive(Clone, Copy, Debug)]
pub enum Form {
    /// Left, top, right and bottom.
    Rect(f64, f64, f64, f64),
    /// The middle, and how far it reaches across and down.
    Disk(f64, f64, f64, f64),
    /// Corners.
    Poly(&'static [(f64, f64)]),
}

/// A shape with the share of the light it lets through of each colour, in 1/255.
pub type Shape = (Form, [u8; 3]);

/// What a game's screen has in front of it.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// Shapes from the back to the front. A line outside all keeps its colour.
    pub shapes: &'static [Shape],
    /// The light that the sheet itself gives, from the back to the front.
    pub lit: &'static [Shape],
    /// How wide the black line around each lit shape is, in the drawing's units.
    pub ink: f64,
    /// The part of the drawing that the screen shows: left, top, width and height.
    pub view: (f64, f64, f64, f64),
}

/// No sheet.
pub const CLEAR: Sheet = Sheet { shapes: &[], lit: &[], ink: 0.0, view: (0.0, 0.0, 1.0, 1.0) };

impl Form {
    fn holds(&self, x: f64, y: f64) -> bool {
        match *self {
            Self::Rect(l, t, r, b) => x >= l && x < r && y >= t && y < b,
            Self::Disk(cx, cy, rx, ry) => {
                let (u, v) = ((x - cx) / rx, (y - cy) / ry);
                u * u + v * v < 1.0
            }
            Self::Poly(corners) => {
                let mut inside = false;
                let mut last = corners[corners.len() - 1];
                for &c in corners {
                    if (c.1 > y) != (last.1 > y)
                        && x < (last.0 - c.0) * (y - c.1) / (last.1 - c.1) + c.0
                    {
                        inside = !inside;
                    }
                    last = c;
                }
                inside
            }
        }
    }

    /// Where a row at `y` goes into it and out of it, in turn.
    fn spans(&self, y: f64, out: &mut Vec<f64>) {
        out.clear();
        match *self {
            Self::Rect(l, t, r, b) => {
                if y >= t && y < b {
                    out.extend([l, r]);
                }
            }
            Self::Disk(cx, cy, rx, ry) => {
                let v = (y - cy) / ry;
                if v * v < 1.0 {
                    let half = rx * (1.0 - v * v).sqrt();
                    out.extend([cx - half, cx + half]);
                }
            }
            Self::Poly(corners) => {
                let mut last = corners[corners.len() - 1];
                for &c in corners {
                    if (c.1 > y) != (last.1 > y) {
                        out.push((last.0 - c.0) * (y - c.1) / (last.1 - c.1) + c.0);
                    }
                    last = c;
                }
                out.sort_unstable_by(f64::total_cmp);
            }
        }
    }

    /// Where on the way from `a` by `d` (0 to 1) its edge is crossed.
    fn crossings(&self, a: (f64, f64), d: (f64, f64), out: &mut Vec<f64>) {
        let mut keep = |t: f64| {
            if t > 0.0 && t < 1.0 {
                out.push(t);
            }
        };
        match *self {
            Self::Rect(l, t, r, b) => {
                for x in [l, r] {
                    keep((x - a.0) / d.0);
                }
                for y in [t, b] {
                    keep((y - a.1) / d.1);
                }
            }
            Self::Disk(cx, cy, rx, ry) => {
                let (u, v) = ((a.0 - cx) / rx, (a.1 - cy) / ry);
                let (du, dv) = (d.0 / rx, d.1 / ry);
                let (p, q) = (du * du + dv * dv, u * du + v * dv);
                let under = q * q - p * (u * u + v * v - 1.0);
                if under > 0.0 && p > 0.0 {
                    let root = under.sqrt();
                    keep((-q - root) / p);
                    keep((-q + root) / p);
                }
            }
            Self::Poly(corners) => {
                let mut last = corners[corners.len() - 1];
                for &c in corners {
                    let e = (c.0 - last.0, c.1 - last.1);
                    let cross = d.0 * e.1 - d.1 * e.0;
                    if cross != 0.0 {
                        let to = (last.0 - a.0, last.1 - a.1);
                        let along = (to.0 * d.1 - to.1 * d.0) / cross;
                        if (0.0..=1.0).contains(&along) {
                            keep((to.0 * e.1 - to.1 * e.0) / cross);
                        }
                    }
                    last = c;
                }
            }
        }
    }
}

/// A sheet over a screen of so many units.
pub struct Overlay {
    sheet: Sheet,
    /// Units of the drawing in a unit of the screen (1/65536 of the generator's).
    scale: (f64, f64),
    /// The light of the sheet itself, for each pixel.
    light: Vec<u8>,
    /// That light and the lines.
    picture: Vec<u8>,
    /// Pixels across and down, and a bit for each block of 32 by 32 that the last picture has lines
    /// in, a word a row of blocks.
    pixels: (usize, usize),
    lined: Vec<u64>,
    cuts: Vec<f64>,
    tinted: Vec<Stroke>,
}

/// Pixels across and down a block.
const BLOCK: usize = 32;

impl Overlay {
    /// `sheet` in front of a screen of `units`, drawn in `pixels`.
    pub fn new(sheet: Sheet, units: (i32, i32), pixels: (usize, usize)) -> Self {
        let (_, _, w, h) = sheet.view;
        let scale = |size: f64, units: i32| size / (f64::from(units) * 65_536.0);
        let light = if sheet.lit.is_empty() { Vec::new() } else { sheet.glow(pixels) };
        Self {
            scale: (scale(w, units.0), scale(h, units.1)),
            sheet,
            picture: light.clone(),
            light,
            pixels,
            lined: vec![0; pixels.1.div_ceil(BLOCK)],
            cuts: Vec::new(),
            tinted: Vec::new(),
        }
    }

    /// `strokes` in the colours of the sheet, each cut where the colour changes.
    pub fn tint<'a>(&'a mut self, strokes: &'a [Stroke]) -> &'a [Stroke] {
        let Self { sheet, scale, cuts, tinted, .. } = self;
        if sheet.shapes.is_empty() {
            return strokes;
        }
        tinted.clear();
        let (left, top, ..) = sheet.view;
        let place =
            |p: (i32, i32)| (f64::from(p.0) * scale.0 + left, f64::from(p.1) * scale.1 + top);
        for s in strokes {
            let (a, b) = (place(s.from), place(s.to));
            let d = (b.0 - a.0, b.1 - a.1);
            cuts.clear();
            if s.from != s.to {
                for (form, _) in sheet.shapes {
                    form.crossings(a, d, cuts);
                }
                cuts.sort_unstable_by(f64::total_cmp);
            }
            cuts.push(1.0);
            let mut from = 0.0;
            let mut piece: Option<Stroke> = None;
            for &to in cuts.iter() {
                let mid = (from + to) * 0.5;
                let colour = sheet.colour(a.0 + d.0 * mid, a.1 + d.1 * mid);
                let tint =
                    |k: usize| ((u32::from(s.rgb[k]) * u32::from(colour[k]) + 127) / 255) as u8;
                let rgb = [tint(0), tint(1), tint(2)];
                let at = |t: f64, a: i32, b: i32| a + ((f64::from(b) - f64::from(a)) * t) as i32;
                let end = if to == 1.0 {
                    s.to
                } else {
                    (at(to, s.from.0, s.to.0), at(to, s.from.1, s.to.1))
                };
                match &mut piece {
                    Some(p) if p.rgb == rgb => p.to = end,
                    _ => {
                        let start = piece.map_or(s.from, |p: Stroke| p.to);
                        tinted.extend(piece.take());
                        piece = Some(Stroke { from: start, to: end, rgb, ..*s });
                    }
                }
                from = to;
            }
            tinted.extend(piece);
        }
        tinted
    }

    /// The blocks that `strokes` light.
    fn lines(&self, strokes: &[Stroke]) -> Vec<u64> {
        let mut out = vec![0u64; self.lined.len()];
        // A line's light, and the widest dot's, ends well within this of its middle.
        const NEAR: f64 = 6.0;
        let (left, top, w, h) = self.sheet.view;
        let (across, down) = (self.pixels.0 as f64 / w, self.pixels.1 as f64 / h);
        let at = |p: (i32, i32)| {
            let (x, y) =
                (f64::from(p.0) * self.scale.0 + left, f64::from(p.1) * self.scale.1 + top);
            ((x - left) * across, (y - top) * down)
        };
        let block = |v: f64, most: usize| ((v.max(0.0) as usize).min(most - 1)) / BLOCK;
        for s in strokes {
            let (a, b) = (at(s.from), at(s.to));
            let d = (b.0 - a.0, b.1 - a.1);
            let steps = (d.0.abs().max(d.1.abs()) / BLOCK as f64).ceil().clamp(1.0, 1_000.0);
            for i in 0..steps as usize {
                let part = |t: f64| (a.0 + d.0 * t / steps, a.1 + d.1 * t / steps);
                let (p, q) = (part(i as f64), part(i as f64 + 1.0));
                let from = block(p.0.min(q.0) - NEAR, self.pixels.0);
                let to = block(p.0.max(q.0) + NEAR, self.pixels.0);
                let rows = block(p.1.min(q.1) - NEAR, self.pixels.1)
                    ..=block(p.1.max(q.1) + NEAR, self.pixels.1);
                for row in &mut out[rows] {
                    *row |= u64::MAX >> (63 - (to - from)) << from;
                }
            }
        }
        out
    }

    /// Puts the picture `rgba` of the strokes last tinted in front of the sheet's own light.
    pub fn lit(&mut self, rgba: &[u8], strokes: &[Stroke]) {
        if self.light.is_empty() {
            return;
        }
        let lines = self.lines(strokes);
        let wide = self.pixels.0 * 4;
        for (band, (now, was)) in lines.iter().zip(&self.lined).enumerate() {
            let mut blocks = now | was;
            while blocks != 0 {
                let first = blocks.trailing_zeros() as usize;
                let run = (blocks >> first).trailing_ones() as usize;
                blocks &= u64::MAX.checked_shl((first + run) as u32).unwrap_or(0);
                let (x0, x1) = (first * BLOCK * 4, ((first + run) * BLOCK * 4).min(wide));
                for y in band * BLOCK..((band + 1) * BLOCK).min(self.pixels.1) {
                    let row = y * wide + x0..y * wide + x1;
                    let lines = self.light[row.clone()].iter().zip(&rgba[row.clone()]);
                    for (p, (l, r)) in self.picture[row].iter_mut().zip(lines) {
                        *p = l.saturating_add(*r);
                    }
                }
            }
        }
        self.lined = lines;
    }

    /// The same of a picture that nothing is known of.
    pub fn relight(&mut self, rgba: &[u8]) {
        for ((p, l), r) in self.picture.iter_mut().zip(&self.light).zip(rgba) {
            *p = l.saturating_add(*r);
        }
        self.lined.fill(u64::MAX >> (64 - self.pixels.0.div_ceil(BLOCK)));
    }

    /// The last picture of [`Overlay::lit`], or `rgba` when the sheet gives no light.
    pub fn picture<'a>(&'a self, rgba: &'a [u8]) -> &'a [u8] {
        if self.light.is_empty() { rgba } else { &self.picture }
    }
}

impl Sheet {
    /// The light it lets through at a place in its drawing.
    fn colour(&self, x: f64, y: f64) -> [u8; 3] {
        self.shapes.iter().rev().find(|s| s.0.holds(x, y)).map_or([255; 3], |s| s.1)
    }

    /// The light it gives itself in each pixel: the mean of four places in it.
    fn glow(&self, pixels: (usize, usize)) -> Vec<u8> {
        let (left, top, w, h) = self.view;
        let (wide, tall) = (pixels.0 * 2, pixels.1 * 2);
        // The number of the shape in front at each place, from 1.
        let mut front = vec![0u16; wide * tall];
        let column = |x: f64| ((x - left) * wide as f64 / w - 0.5).ceil().clamp(0.0, wide as f64);
        let mut edges = Vec::new();
        for (row, places) in front.chunks_exact_mut(wide).enumerate() {
            let y = top + (row as f64 + 0.5) * h / tall as f64;
            for (n, (form, _)) in self.lit.iter().enumerate() {
                form.spans(y, &mut edges);
                for &[into, out] in edges.as_chunks::<2>().0 {
                    let (from, to) = (column(into) as usize, column(out) as usize);
                    if from < to {
                        places[from..to].fill(n as u16 + 1);
                    }
                }
            }
        }
        // Ink lies along the edges of a shape, and over the one behind it.
        let reach = |size: f64, places: usize| match self.ink * 0.5 * places as f64 / size {
            0.0 => 0,
            r => (r.round() as usize).max(1),
        };
        let (across, down) = (reach(w, wide), reach(h, tall));
        let at = |x: usize, y: usize| front[y * wide + x];
        let shown = |x: usize, y: usize| {
            let n = at(x, y);
            let near = [
                at(x.saturating_sub(across), y),
                at((x + across).min(wide - 1), y),
                at(x, y.saturating_sub(down)),
                at(x, (y + down).min(tall - 1)),
            ];
            if n == 0 || near.iter().any(|o| *o != n) {
                [0; 3]
            } else {
                self.lit[usize::from(n) - 1].1
            }
        };
        let mut light = Vec::with_capacity(pixels.0 * pixels.1 * 4);
        for y in 0..pixels.1 {
            for x in 0..pixels.0 {
                let four =
                    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| shown(x * 2 + i, y * 2 + j));
                light.extend(
                    (0..3).map(|k| (four.iter().map(|c| u32::from(c[k])).sum::<u32>() / 4) as u8),
                );
                light.push(0xFF);
            }
        }
        light
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SHAPES: &[Shape] = &[
        (Form::Rect(0.0, 0.0, 100.0, 100.0), [0, 0, 255]),
        (Form::Disk(50.0, 50.0, 10.0, 10.0), [255, 0, 0]),
        (Form::Poly(&[(70.0, 40.0), (90.0, 40.0), (90.0, 60.0), (70.0, 60.0)]), [0, 255, 0]),
    ];

    fn line(from: (i32, i32), to: (i32, i32)) -> Stroke {
        let at = |p: (i32, i32)| (p.0 << 16, p.1 << 16);
        Stroke { from: at(from), to: at(to), rgb: [255; 3], level: 200, dwell: 0 }
    }

    #[test]
    fn a_line_changes_colour_at_the_edges_of_shapes() {
        let sheet = Sheet { shapes: SHAPES, view: (0.0, 0.0, 100.0, 100.0), ..CLEAR };
        let mut o = Overlay::new(sheet, (200, 200), (20, 20));
        let strokes = [line((0, 100), (200, 100)), line((100, 100), (100, 100))];
        let cut = o.tint(&strokes).to_vec();
        let seen: Vec<_> = cut.iter().map(|s| (s.from.0 >> 16, s.to.0 >> 16, s.rgb)).collect();
        assert_eq!(
            seen,
            [
                (0, 80, [0, 0, 255]),
                (80, 120, [255, 0, 0]),
                (120, 140, [0, 0, 255]),
                (140, 180, [0, 255, 0]),
                (180, 200, [0, 0, 255]),
                (100, 100, [255, 0, 0]),
            ]
        );
        assert!(cut.iter().all(|s| s.level == 200));
    }

    #[test]
    fn a_sheet_shows_itself_under_the_lines() {
        let sheet = Sheet { lit: SHAPES, view: (0.0, 0.0, 100.0, 100.0), ..CLEAR };
        let mut o = Overlay::new(sheet, (200, 200), (10, 10));
        let mut lines = vec![0u8; 400];
        lines[0] = 9;
        o.lit(&lines, &[line((0, 0), (0, 0))]);
        let lit = o.picture(&lines);
        assert_eq!(lit[..4], [9, 0, 255, 255]);
        assert_eq!(lit[(5 * 10 + 8) * 4..][..4], [0, 255, 0, 255]);
    }

    #[test]
    fn blocks_hold_all_that_the_beam_lights() {
        use cab_board::beam::{BeamScreen, Window, tone};
        let sheet = Sheet { lit: SHAPES, view: (0.0, 0.0, 100.0, 100.0), ..CLEAR };
        let mut o = Overlay::new(sheet, (200, 150), (400, 300));
        let levels = tone(&[255; 16]);
        let mut screen =
            BeamScreen::new(400, 300, Window { x: 0, y: 0, w: 200, h: 150 }, &[], levels);
        let mut rnd = 7u32;
        for _ in 0..40 {
            let mut at = || {
                rnd = rnd.wrapping_mul(69_069).wrapping_add(1);
                ((rnd >> 8 & 0xFFFF) % 240) as i32 - 20
            };
            let mut strokes: Vec<_> = (0..6).map(|_| line((at(), at()), (at(), at()))).collect();
            let spot = (at(), at());
            strokes.push(Stroke { dwell: 255, ..line(spot, spot) });
            screen.show(&strokes);
            o.lit(screen.rgba(), &strokes);
            let quick = o.picture(&[]).to_vec();
            let whole = o.light.iter().zip(screen.rgba()).map(|(l, r)| l.saturating_add(*r));
            assert!(whole.eq(quick));
        }
    }
}
