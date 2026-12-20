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
    cuts: Vec<f64>,
    tinted: Vec<Stroke>,
}

impl Overlay {
    /// `sheet` in front of a screen of `units`, drawn in `pixels`.
    pub fn new(sheet: Sheet, units: (i32, i32), pixels: (usize, usize)) -> Self {
        let (_, _, w, h) = sheet.view;
        let scale = |size: f64, units: i32| size / (f64::from(units) * 65_536.0);
        let mut light = Vec::new();
        if !sheet.lit.is_empty() {
            light.reserve(pixels.0 * pixels.1 * 4);
            for py in 0..pixels.1 {
                for px in 0..pixels.0 {
                    light.extend(sheet.glow(px, py, pixels));
                }
            }
        }
        Self {
            scale: (scale(w, units.0), scale(h, units.1)),
            sheet,
            picture: vec![0; light.len()],
            light,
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
        let place = |p: (i32, i32)| {
            (f64::from(p.0) * scale.0 + left, f64::from(p.1) * scale.1 + top)
        };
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
                let tint = |k: usize| {
                    ((u32::from(s.rgb[k]) * u32::from(colour[k]) + 127) / 255) as u8
                };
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

    /// The lines of `rgba` in front of the sheet's own light. The same again when the sheet gives
    /// none.
    pub fn lit<'a>(&'a mut self, rgba: &'a [u8]) -> &'a [u8] {
        if self.light.is_empty() {
            return rgba;
        }
        for ((p, l), r) in self.picture.iter_mut().zip(&self.light).zip(rgba) {
            *p = l.saturating_add(*r);
        }
        &self.picture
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

    /// The light it gives itself at a pixel: the mean of four places in it.
    fn glow(&self, px: usize, py: usize, pixels: (usize, usize)) -> [u8; 4] {
        let (left, top, w, h) = self.view;
        let mut sum = [0u32; 3];
        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let x = left + (px as f64 + dx) * w / pixels.0 as f64;
            let y = top + (py as f64 + dy) * h / pixels.1 as f64;
            let front = self.lit.iter().rposition(|s| s.0.holds(x, y));
            let Some(front) = front else { continue };
            // Ink lies along the edges of a shape, and over the one behind it.
            let r = self.ink * 0.5;
            let near = [(-r, 0.0), (r, 0.0), (0.0, -r), (0.0, r)];
            let inked = r > 0.0
                && near.iter().any(|(dx, dy)| {
                    self.lit.iter().rposition(|s| s.0.holds(x + dx, y + dy)) != Some(front)
                });
            if !inked {
                for (s, c) in sum.iter_mut().zip(self.lit[front].1) {
                    *s += u32::from(c);
                }
            }
        }
        let [r, g, b] = sum.map(|s| (s / 4) as u8);
        [r, g, b, 0xFF]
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
        let lit = o.lit(&lines);
        assert_eq!(lit[..4], [9, 0, 255, 255]);
        assert_eq!(lit[(5 * 10 + 8) * 4..][..4], [0, 255, 0, 255]);
    }
}
