//! A picture of 256x256 pens, which characters and sprites are drawn on.

use super::{Rgba, Screen};

/// The picture.
pub struct Canvas(Box<[[u16; 256]; 256]>);

/// A character or a sprite.
#[derive(Clone, Copy)]
pub struct Piece<'a> {
    /// Its dots, line by line.
    pub dots: &'a [u8],
    /// Its width.
    pub width: usize,
    /// Its first pen.
    pub pens: u16,
    /// Whether it is turned left to right and upside down.
    pub turned: (bool, bool),
}

impl Canvas {
    /// A picture of one pen.
    pub fn new(pen: u16) -> Self {
        Self(Box::new([[pen; 256]; 256]))
    }

    fn put(&mut self, p: &Piece<'_>, at: (i32, i32), wraps: bool, clear: impl Fn(u8) -> bool) {
        let height = p.dots.len() / p.width;
        for (n, line) in p.dots.chunks_exact(p.width).enumerate() {
            let n = if p.turned.1 { height - 1 - n } else { n };
            let y = at.1 + n as i32;
            if !wraps && !(0..256).contains(&y) {
                continue;
            }
            let row = &mut self.0[(y & 0xFF) as usize];
            for (n, &dot) in line.iter().enumerate() {
                let x = at.0 + if p.turned.0 { p.width - 1 - n } else { n } as i32;
                if !clear(dot) && (wraps || (0..256).contains(&x)) {
                    row[(x & 0xFF) as usize] = p.pens + u16::from(dot);
                }
            }
        }
    }

    /// Draws a sprite at `at`, but the dots that `clear` names.
    pub fn sprite(&mut self, p: &Piece<'_>, at: (i32, i32), clear: impl Fn(u8) -> bool) {
        self.put(p, at, false, clear);
    }

    /// Draws a character, which comes in on the other side where it leaves the picture. `turned`
    /// turns the whole layer.
    pub fn tile(
        &mut self,
        p: &Piece<'_>,
        at: (i32, i32),
        turned: (bool, bool),
        clear: impl Fn(u8) -> bool,
    ) {
        let height = p.dots.len() / p.width;
        let at = (
            if turned.0 { 256 - p.width as i32 - at.0 } else { at.0 },
            if turned.1 { 256 - height as i32 - at.1 } else { at.1 },
        );
        let p = Piece { turned: (p.turned.0 != turned.0, p.turned.1 != turned.1), ..*p };
        self.put(&p, at, true, clear);
    }

    /// Lays another picture over this one, but the pens that `clear` names.
    pub fn lay(&mut self, over: &Self, clear: impl Fn(u16) -> bool) {
        for (to, &pen) in self.0.as_flattened_mut().iter_mut().zip(over.0.as_flattened()) {
            if !clear(pen) {
                *to = pen;
            }
        }
    }

    /// Shows the part from `left` and `top` in the pens' `colours`.
    pub fn show(
        &self,
        screen: &mut Screen<'_>,
        left: usize,
        top: usize,
        height: usize,
        colours: &[Rgba],
    ) {
        self.show_with(screen, left, top, height, |pen| colours[usize::from(pen)]);
    }

    /// As [`Self::show`], with the colour that `colour` gives each pen.
    pub fn show_with(
        &self,
        screen: &mut Screen<'_>,
        left: usize,
        top: usize,
        height: usize,
        colour: impl Fn(u16) -> Rgba,
    ) {
        for (y, line) in self.0[top..top + height].iter().enumerate() {
            for (to, &pen) in screen.row(y).iter_mut().zip(&line[left..]) {
                *to = colour(pen);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_comes_in_on_the_other_side_and_a_sprite_does_not() {
        let dots: [u8; 64] = std::array::from_fn(|i| (i % 8) as u8);
        let p = Piece { dots: &dots, width: 8, pens: 8, turned: (false, false) };
        let mut c = Canvas::new(0);
        c.tile(&p, (252, 252), (false, false), |_| false);
        assert_eq!((c.0[255][252], c.0[255][0], c.0[3][3], c.0[4][0]), (8, 12, 15, 0));
        let mut c = Canvas::new(0);
        c.sprite(&Piece { turned: (true, false), ..p }, (-4, 0), |dot| dot == 0);
        assert_eq!((c.0[0][0], c.0[0][3], c.0[0][252]), (11, 0, 0));
    }
}
