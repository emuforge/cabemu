//! Namco's C45 road: a map of 64 by 512 tiles of RAM, of which each line of the picture shows one row,
//! shrunk and moved by that line's registers, at that line's priority.
//!
//! Port of MAME 0.289's `src/mame/namco/namco_c45road.cpp` by Phil Stroffolino, Aaron Giles and Alex
//! W. Jackson (BSD-3-Clause).

use super::super::common::gfx::{Clip, Picture};

/// Words of the map, the tiles and the lines' registers.
pub const WORDS: usize = 0x1_0000;
const TILES: usize = 0x8000;
const LINES: usize = 0xFD00;
/// The registers' first line is 15 lines above the picture.
const ABOVE: usize = 15;
/// How far left the picture starts in the road's columns.
const LEFT: i32 = 64;

/// Line `y`'s priority, 0 to 15.
#[must_use]
pub fn priority(ram: &[u16], y: usize) -> u8 {
    (ram[LINES + y + ABOVE] >> 12) as u8
}

/// Draws line `y` of the road; `clear` has a bit for each of the 256 pens that is not drawn.
pub fn draw_line(
    ram: &[u16],
    picture: &mut Picture,
    view: Clip,
    y: usize,
    pen: u16,
    clear: &[u64; 4],
) {
    let line = &ram[LINES..];
    let zoom = u32::from(line[0x200 + y + ABOVE] & 0x3FF);
    if zoom == 0 {
        return;
    }
    let row = usize::from(line[0x100 + y + ABOVE].wrapping_add(line[0x1FF])) & 0x1FFF;
    let step = (1024 << 16) / zoom;
    // The place is 12 bits with a sign.
    let left = (i32::from(line[y + ABOVE] << 4) as i16 >> 4) as i32 - LEFT;
    let width = ((44 * 16) << 16) / step;
    let (x0, x1) = (left.max(view.x0), (left + width as i32).min(view.x1));
    if x0 >= x1 {
        return;
    }
    let map = &ram[(row >> 4) * 64..(row >> 4) * 64 + 64];
    let width = picture.width();
    let out = &mut picture.pens[y * width + x0 as usize..y * width + x1 as usize];
    let mut x = step * (x0 - left) as u32;
    // The row of the tile under the dot before, kept while the next is in it too.
    let (mut column, mut bits, mut base) = (usize::MAX, 0u32, 0u16);
    for p in out {
        let at = (x >> 16) as usize;
        x += step;
        if at >> 4 != column {
            column = at >> 4;
            let t = map[column & 63];
            let words = TILES + usize::from(t & 0x3FF) * 32 + (row & 15) * 2;
            // Tiles past the RAM's end would be the registers': none is there.
            bits = if words + 1 < LINES {
                u32::from(ram[words]) << 16 | u32::from(ram[words + 1])
            } else {
                0
            };
            base = (t >> 10) * 4;
        }
        // Each half of eight dots has its high bits in the first byte and its low ones in the second.
        let half = bits >> (16 - (at as u32 & 8) * 2);
        let dot = at as u32 & 7;
        let value = base | ((half >> (15 - dot) & 1) << 1 | half >> (7 - dot) & 1) as u16;
        if clear[usize::from(value >> 6)] >> (value & 63) & 1 == 0 {
            *p = pen + value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_shows_its_row_at_its_place_and_size() {
        let mut ram = vec![0; WORDS];
        // Row 5 of the map's first tile, number 3 in colour 2: dots 1, 2, 3, then 0.
        ram[0] = 3 | 2 << 10;
        ram[TILES + 3 * 32 + 5 * 2] = 0b0110_0000_1010_0000;
        ram[LINES + ABOVE + 7] = 0x9000 | 80;
        ram[LINES + 0x100 + ABOVE + 7] = 5;
        ram[LINES + 0x200 + ABOVE + 7] = 512;
        assert_eq!(priority(&ram, 7), 9);
        let mut p = Picture::new(64, 8);
        p.fill(1);
        draw_line(&ram, &mut p, Clip::new(0, 64, 0, 8), 7, 0x100, &[1 << 8, 0, 0, 0]);
        // Half as wide: every second dot, from column 80 - 64; dots of value 0 in colour 2 are clear.
        assert_eq!(p.pens[7 * 64 + 15..7 * 64 + 19], [1, 0x109, 0x10B, 1]);
    }
}
