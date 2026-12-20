//! Taito's zoomed sprites: a map in ROM or RAM puts tiles together, and each is drawn at its own whole
//! number of pixels, in front of what its priority says. From MAME 0.289's `taito/undrfire_v.cpp` and
//! `emu/drawgfx.cpp` (BSD-3-Clause, Bryan McPhail, David Graves, Nicola Salmoria, Aaron Giles).

/// A picture of palette entries, with the priority of each pixel.
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    /// The screen's line that the first one here is.
    pub top: i32,
    pub pens: Vec<u16>,
    pub priority: Vec<u8>,
}

impl Canvas {
    pub fn new(width: usize, height: usize, top: i32) -> Self {
        let size = width * height;
        Self { width, height, top, pens: vec![0; size], priority: vec![0; size] }
    }

    pub fn clear(&mut self) {
        self.pens.fill(0);
        self.priority.fill(0);
    }
}

/// Where a tile goes: its corner and size on the screen, its colour, whether it is turned around, and
/// the priorities (a bit each) that hide it.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub color: u16,
    pub flip: (bool, bool),
    pub behind: u32,
}

/// The priority of a pixel that has a sprite: the ones behind it do not show.
const TAKEN: u8 = 31;

impl Canvas {
    /// Draws a tile of 16 pixels by `lines`, whose rows `row` gives, before all sprites drawn so far.
    pub fn tile(&mut self, p: Place, lines: i32, row: impl Fn(usize) -> [u8; 16]) {
        if p.width <= 0 || p.height <= 0 {
            return;
        }
        let (step_x, step_y) = ((16 << 16) / p.width, (lines << 16) / p.height);
        let (from, to) = (p.x.max(0), (p.x + p.width).min(self.width as i32));
        if from >= to {
            return;
        }
        for line in 0..p.height {
            let y = p.y + line - self.top;
            if y < 0 || y >= self.height as i32 {
                continue;
            }
            let at = (if p.flip.1 { p.height - 1 - line } else { line } * step_y) >> 16;
            let pixels = row(at as usize);
            if pixels == [0; 16] {
                continue;
            }
            let start = y as usize * self.width;
            for x in from..to {
                let n = (if p.flip.0 { p.width - 1 - (x - p.x) } else { x - p.x } * step_x) >> 16;
                let pen = pixels[(n & 15) as usize];
                if pen != 0 {
                    let at = start + x as usize;
                    if (p.behind | 1 << TAKEN) >> (self.priority[at] & 31) & 1 == 0 {
                        self.pens[at] = p.color | u16::from(pen);
                    }
                    self.priority[at] = TAKEN;
                }
            }
        }
    }
}

/// The eight pixels of a byte, its highest bit first, as bytes of 0 or 1.
pub const SPREAD: [[u8; 8]; 256] = {
    let mut out = [[0; 8]; 256];
    let mut i = 0;
    while i < 2048 {
        out[i / 8][i % 8] = ((i / 8) >> (7 - i % 8) & 1) as u8;
        i += 1;
    }
    out
};

/// Eight pixels from a byte of each of three planes, the lowest plane first and the highest bit
/// leftmost, a byte each.
#[inline]
#[must_use]
pub fn planes3(p: [u8; 3]) -> [u8; 8] {
    let spread = |b: u8| u64::from_le_bytes(SPREAD[usize::from(b)]);
    (spread(p[0]) | spread(p[1]) << 1 | spread(p[2]) << 2).to_le_bytes()
}

/// Sixteen pixels from one word of each plane, the lowest bit's first.
#[inline]
pub fn planes(words: impl Iterator<Item = [u8; 2]>) -> [u8; 16] {
    let mut out = [0; 16];
    for (n, [high, low]) in words.enumerate() {
        for i in 0..8 {
            out[i] |= SPREAD[usize::from(high)][i] << n;
            out[i + 8] |= SPREAD[usize::from(low)][i] << n;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_tile_drawn_stays_in_front_and_one_behind_a_layer_still_hides_later_ones() {
        let mut c = Canvas::new(32, 16, 0);
        c.priority.fill(2);
        let p = Place {
            x: 4,
            y: 0,
            width: 8,
            height: 16,
            color: 0x100,
            flip: (false, false),
            behind: 1 << 2,
        };
        c.tile(p, 16, |_| [1; 16]);
        c.tile(Place { x: 0, behind: 0, color: 0x200, ..p }, 16, |_| [2; 16]);
        assert_eq!(c.pens[..12], [0x202, 0x202, 0x202, 0x202, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_flipped_tile_at_half_size_takes_every_other_pixel_from_its_end() {
        let mut c = Canvas::new(8, 1, 0);
        let row: [u8; 16] = std::array::from_fn(|i| i as u8 + 1);
        let p = Place { x: 0, y: 0, width: 8, height: 1, color: 0, flip: (true, false), behind: 0 };
        c.tile(p, 16, |_| row);
        assert_eq!(c.pens, [15, 13, 11, 9, 7, 5, 3, 1]);
    }
}
