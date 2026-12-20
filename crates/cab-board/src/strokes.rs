//! The lines a vector generator has drawn, kept as whole pictures.
//!
//! Ported from MAME's `src/devices/video/avgdvg.cpp` (`BSD-3-Clause`, Mathis Rosenhauer).

use crate::beam::Stroke;
use forge_state::{StateIo, Stateful};

/// Strokes a picture holds at most.
const MOST: usize = 20_000;
/// A list of no more points than this belongs to the picture before it: Major Havoc starts its
/// generator again after some very short lists.
const SHORT: usize = 10;

/// A box that cuts what is drawn, as the analog switches on the colour boards do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Clip {
    low: (i32, i32),
    high: (i32, i32),
}

const OPEN: Clip = Clip { low: (0, 0), high: (0x500_0000, 0x500_0000) };

/// The strokes of the list being drawn, and the last whole picture.
#[derive(Clone, Debug)]
pub struct Strokes {
    /// Where the beam is, once the list has placed it.
    at: Option<(i32, i32)>,
    clip: Clip,
    points: usize,
    drawing: Vec<Stroke>,
    whole: Vec<Stroke>,
}

impl Default for Strokes {
    fn default() -> Self {
        Self::new()
    }
}

impl Strokes {
    /// Nothing drawn.
    pub fn new() -> Self {
        Self { at: None, clip: OPEN, points: 0, drawing: Vec::new(), whole: Vec::new() }
    }

    /// The last whole picture.
    pub fn whole(&self) -> &[Stroke] {
        &self.whole
    }

    /// Moves the beam to `to` (16.16 units), lit at `level` (dark at 0).
    pub fn to(&mut self, to: (i32, i32), rgb: [u8; 3], level: u8, dwell: u8) {
        self.points += 1;
        let from = self.at.replace(to).unwrap_or(to);
        if level == 0 || self.drawing.len() >= MOST {
            return;
        }
        if self.clip == OPEN && inside(from) && inside(to) {
            self.drawing.push(Stroke { from, to, rgb, level, dwell });
        } else if let Some((from, to)) = cut(from, to, self.clip) {
            self.drawing.push(Stroke { from, to, rgb, level, dwell });
        }
    }

    /// Cuts what follows to a box between two corners.
    pub fn clip(&mut self, a: (i32, i32), b: (i32, i32)) {
        self.points += 1;
        self.clip = Clip { low: (a.0.min(b.0), a.1.min(b.1)), high: (a.0.max(b.0), a.1.max(b.1)) };
    }

    /// The list ended: it is the picture now, or the end of the picture before when it is short.
    pub fn end(&mut self) {
        if self.points > SHORT {
            self.whole.clear();
        }
        self.flush();
    }

    /// The list started over at its beginning (a generator that never halts).
    pub fn wrap(&mut self) {
        self.whole.clear();
        self.flush();
    }

    /// A new list starts. What is there of one that a reset cut short is a picture of its own until
    /// the new one ends, and what a list that still runs has drawn joins the picture (`runs`).
    pub fn start(&mut self, runs: bool) {
        if runs {
            self.flush();
        } else if !self.drawing.is_empty() {
            self.end();
        }
    }

    /// What was drawn so far joins the picture, and a new list starts.
    pub fn flush(&mut self) {
        let room = MOST - self.whole.len().min(MOST);
        self.drawing.truncate(room);
        if self.whole.is_empty() {
            std::mem::swap(&mut self.whole, &mut self.drawing);
        } else {
            self.whole.append(&mut self.drawing);
        }
        self.drawing.clear();
        self.points = 0;
        self.at = None;
        self.clip = OPEN;
    }
}

impl Stateful for Strokes {
    fn state(&mut self, io: &mut StateIo) {
        self.at.state(io);
        self.clip.low.state(io);
        self.clip.high.state(io);
        self.points.state(io);
        self.drawing.state(io);
        self.whole.state(io);
    }
}

#[inline(always)]
fn inside(p: (i32, i32)) -> bool {
    p.0 >= 0 && p.1 >= 0 && p.0 <= OPEN.high.0 && p.1 <= OPEN.high.1
}

/// The part of a line inside `clip`.
fn cut(a: (i32, i32), b: (i32, i32), clip: Clip) -> Option<((i32, i32), (i32, i32))> {
    let turn = |p: (i32, i32)| (p.1, p.0);
    let (a, b) = cut_x(a, b, clip.low.0, clip.high.0)?;
    let (a, b) = cut_x(turn(a), turn(b), clip.low.1, clip.high.1)?;
    Some((turn(a), turn(b)))
}

fn cut_x(a: (i32, i32), b: (i32, i32), low: i32, high: i32) -> Option<((i32, i32), (i32, i32))> {
    if (a.0 < low && b.0 < low) || (a.0 > high && b.0 > high) {
        return None;
    }
    let fit = |p: (i32, i32)| {
        let x = p.0.clamp(low, high);
        if x == p.0 {
            return p;
        }
        let (dx, dy) = (i64::from(b.0) - i64::from(a.0), i64::from(b.1) - i64::from(a.1));
        (x, (i64::from(a.1) + (i64::from(x) - i64::from(a.0)) * dy / dx) as i32)
    };
    Some((fit(a), fit(b)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: [u8; 3] = [255; 3];

    #[test]
    fn a_picture_is_replaced_only_by_a_whole_list() {
        let mut s = Strokes::new();
        for i in 0..12 {
            s.to((i, 0), W, 100, 0);
        }
        assert!(s.whole().is_empty());
        s.end();
        assert_eq!(s.whole().len(), 12);
        // A short list adds to it.
        s.to((5, 5), W, 0, 0);
        s.to((9, 9), W, 100, 0);
        s.end();
        assert_eq!(s.whole().len(), 13);
        assert_eq!(s.whole()[12].from, (5, 5));
        for i in 0..20 {
            s.to((i, 1), W, 100, 0);
        }
        s.end();
        assert_eq!(s.whole().len(), 20);
    }

    #[test]
    fn a_box_cuts_lines_at_its_edges() {
        let mut s = Strokes::new();
        s.clip((100, 300), (200, 100));
        s.to((0, 150), W, 0, 0);
        s.to((300, 150), W, 9, 0);
        s.to((300, 400), W, 9, 0);
        s.to((100, 100), W, 9, 0);
        s.wrap();
        assert_eq!(s.whole().len(), 2);
        assert_eq!((s.whole()[0].from, s.whole()[0].to), ((100, 150), (200, 150)));
        assert_eq!((s.whole()[1].from, s.whole()[1].to), ((200, 250), (100, 100)));
    }

    #[test]
    fn a_list_cut_short_by_a_reset_does_not_show_in_the_next() {
        let mut s = Strokes::new();
        let draw = |s: &mut Strokes, n: i32| {
            for k in 0..n {
                s.to((k << 16, 0), [255; 3], 100, 0);
            }
        };
        draw(&mut s, 30);
        // A reset: no end of the list.
        s.start(false);
        assert_eq!(s.whole().len(), 30);
        draw(&mut s, 20);
        s.end();
        assert_eq!(s.whole().len(), 20);
    }
}
