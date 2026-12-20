//! System 1's picture: how its two PROMs choose the graphics ROMs and colours of each tile, and
//! its motion objects.
//!
//! Ported from MAME 0.289's `atari/atarisy1_v.cpp` and `atari/atarimo.cpp` (BSD-3-Clause, Aaron
//! Giles).

use super::motion::{EMPTY, PRIORITY_SHIFT};

/// The picture's size.
pub const WIDTH: usize = 336;
/// The picture's lines.
pub const HEIGHT: usize = 240;

/// Objects in a bank of the objects' RAM; their four words are this far apart.
const OBJECTS: usize = 64;
/// The most objects that the board visits in a line.
const VISITS: usize = 56;
/// Between two banks of the graphics ROMs, and between two of their planes.
const BANK: usize = 0x8_0000;
const PLANE: usize = 0x1_0000;
/// Tiles in a set: one plane's ROMs of a bank.
const SET: usize = 4096;

/// What a tile number's upper byte stands for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// The tile that the lower byte counts from.
    first: u32,
    /// The colour of pen 0, from the first of the playfield's or the objects' colours.
    color: u16,
}

/// The tiles of every bank that the PROMs name, a byte a pixel, and what they name.
pub struct Graphics {
    pixels: Vec<[u8; 64]>,
    /// Tiles with a pen other than 0.
    seen: Vec<bool>,
    /// For the playfield's tile bank 0 and 1.
    playfield: [Look; 256],
    objects: [Look; 256],
}

/// The bank of graphics ROMs that the two PROMs' bits enable (active low), counted from 1.
const fn bank(prom1: u8, prom2: u8) -> usize {
    if prom1 & 0x10 == 0 {
        1
    } else if prom1 & 0x20 == 0 {
        2
    } else if prom1 & 0x40 == 0 {
        3
    } else if prom1 & 0x80 == 0 {
        4
    } else if prom2 & 0x40 == 0 {
        5
    } else if prom2 & 0x80 == 0 {
        if prom2 & 0x08 == 0 { 7 } else { 6 }
    } else {
        0
    }
}

impl Graphics {
    /// Decodes `rom` (the bits as the ROMs have them, inverted) with the two PROMs, 512 bytes
    /// each: the playfield's half, then the objects'.
    #[must_use]
    pub fn new(rom: &[u8], proms: &[u8]) -> Self {
        // The first set is empty: it stands for banks that no ROM is in.
        let mut g = Self {
            pixels: vec![[0; 64]; 256],
            seen: vec![false; 256],
            playfield: [Look::default(); 256],
            objects: [Look::default(); 256],
        };
        let mut sets: Vec<(usize, u32, u32)> = Vec::new();
        for i in 0..512 {
            let (p1, p2) = (proms[i], proms[0x200 + i]);
            let planes = match p2 >> 4 & 3 {
                1 => 5,
                3 => 6,
                _ => 4,
            };
            let bank = bank(p1, p2);
            if bank == 0 || (bank - 1) * BANK >= rom.len() {
                continue;
            }
            let known = sets.iter().find(|s| (s.0, s.1) == (bank, planes)).map(|s| s.2);
            let set = known.unwrap_or_else(|| {
                let set = g.decode(&rom[(bank - 1) * BANK..], planes as usize);
                sets.push((bank, planes, set));
                set
            });
            let first = set + (u32::from(p1 & 15) << 8);
            if i < 256 {
                let color = u16::from(!p2 & 15) >> (planes - 4);
                g.playfield[i] = Look { first, color: color << planes };
            } else {
                let color = u16::from(!p2 & 7) >> (planes - 4);
                g.objects[i - 256] = Look { first, color: color << 4 };
            }
        }
        g
    }

    /// Decodes a bank, the lowest plane first, and returns its first tile.
    fn decode(&mut self, rom: &[u8], planes: usize) -> u32 {
        let first = self.pixels.len();
        for tile in 0..SET {
            let mut out = [0; 64];
            for plane in 0..planes {
                for y in 0..8 {
                    let byte = !rom.get(plane * PLANE + tile * 8 + y).copied().unwrap_or(0xFF);
                    for x in 0..8 {
                        out[y * 8 + x] |= (byte >> (7 - x) & 1) << plane;
                    }
                }
            }
            self.seen.push(out != [0; 64]);
            self.pixels.push(out);
        }
        first as u32
    }

    /// Fills `line` with row `row` (0 to 511) of the playfield, scrolled left by `scroll`: its RAM
    /// is 64 by 64 words, and `bank` the tile bank (0 or 1).
    pub fn playfield(
        &self,
        line: &mut [u16; WIDTH],
        ram: &[u16],
        scroll: usize,
        row: usize,
        bank: usize,
    ) {
        let cells = &ram[(row >> 3 & 63) << 6..][..64];
        let (mut skip, mut column) = (scroll & 7, scroll >> 3);
        let mut rest = &mut line[..];
        while !rest.is_empty() {
            let n = (8 - skip).min(rest.len());
            let (out, after) = rest.split_at_mut(n);
            let v = cells[column & 63];
            let look = self.playfield[bank << 7 | usize::from(v >> 8 & 0x7F)];
            let tile = &self.pixels[look.first as usize + usize::from(v & 0xFF)];
            let src: &[u8; 8] = &tile.as_chunks::<8>().0[row & 7];
            let color = 0x200 + look.color;
            if v & 0x8000 == 0 {
                for (d, &p) in out.iter_mut().zip(&src[skip..]) {
                    *d = color + u16::from(p);
                }
            } else {
                for (d, &p) in out.iter_mut().zip(src[..8 - skip].iter().rev()) {
                    *d = color + u16::from(p);
                }
            }
            skip = 0;
            column += 1;
            rest = after;
        }
    }
}

/// An object's words: where it is, its tile, across, and the next one.
#[inline]
fn entry(bank: &[u16], i: usize) -> [u16; 4] {
    [bank[i], bank[i + OBJECTS], bank[i + 2 * OBJECTS], bank[i + 3 * OBJECTS]]
}

/// Follows the links of `bank` from its first object, until one comes again.
fn follow(bank: &[u16], mut each: impl FnMut([u16; 4])) {
    let (mut seen, mut at) = (0u64, 0);
    for _ in 0..OBJECTS {
        if seen >> at & 1 != 0 {
            return;
        }
        seen |= 1 << at;
        let e = entry(bank, at);
        each(e);
        at = usize::from(e[3] & 63);
    }
}

/// The tile number of an object that is not drawn, but interrupts.
pub const TIMER: u16 = 0xFFFF;

/// The line whose interrupt comes next after line `now`, by the timer objects of `bank`: the
/// nearest after it, or else the first of the next picture.
#[must_use]
pub fn next_timer(bank: &[u16], now: i32) -> Option<i32> {
    let mut best = now;
    let mut found = false;
    follow(bank, |e| {
        if e[1] != TIMER {
            return;
        }
        found = true;
        let down = i32::from(e[0] & 15) + 1;
        let y = (256 - i32::from(e[0] >> 5) - down * 8 - 1) & 0x1FF;
        let nearer = if best > now { y > now && y < best } else { y > now || y < best };
        if nearer {
            best = y;
        }
    });
    found.then_some(best)
}

/// The motion objects' picture.
pub struct Objects {
    picture: Vec<[u16; WIDTH]>,
    used: [bool; HEIGHT],
}

impl Default for Objects {
    fn default() -> Self {
        Self { picture: vec![[EMPTY; WIDTH]; HEIGHT], used: [false; HEIGHT] }
    }
}

impl Objects {
    /// Line `y`, when something was drawn there: colours with the priority above them, [`EMPTY`]
    /// where nothing is.
    #[inline]
    #[must_use]
    pub fn row(&self, y: usize) -> Option<&[u16; WIDTH]> {
        self.used[y].then(|| &self.picture[y])
    }

    /// Draws the objects of `bank` on the lines `lines` (both drawn). Each is one tile wide.
    pub fn draw(&mut self, bank: &[u16], graphics: &Graphics, lines: (i32, i32)) {
        for y in lines.0 as usize..=lines.1 as usize {
            if std::mem::take(&mut self.used[y]) {
                self.picture[y].fill(EMPTY);
            }
        }
        let mut visits = 0;
        follow(bank, |e| {
            visits += 1;
            if visits > VISITS || e[1] == TIMER {
                return;
            }
            let down = i32::from(e[0] & 15) + 1;
            let mut top = (-i32::from(e[0] >> 5 & 0x1FF) - 256 - down * 8) & 0x1FF;
            if top >= HEIGHT as i32 {
                top -= 512;
            }
            let (from, to) = (top.max(lines.0), (top + down * 8 - 1).min(lines.1));
            let mut x = i32::from(e[2] >> 5 & 0x1FF);
            if x >= WIDTH as i32 {
                x -= 512;
            }
            if from > to || x <= -8 {
                return;
            }
            let look = graphics.objects[usize::from(e[1] >> 8)];
            let color = (0x100 + look.color) | ((e[2] >> 15) << PRIORITY_SHIFT);
            let first = look.first as usize + usize::from(e[1] & 0xFF);
            let left = (-x).max(0) as usize;
            let right = (WIDTH as i32 - x).min(8) as usize;
            for y in from..=to {
                let row = (y - top) as usize;
                let tile = first + (row >> 3);
                if !graphics.seen.get(tile).copied().unwrap_or(false) {
                    continue;
                }
                let mut src = graphics.pixels[tile].as_chunks::<8>().0[row & 7];
                if e[0] & 0x8000 != 0 {
                    src.reverse();
                }
                self.used[y as usize] = true;
                let start = (x + left as i32) as usize;
                let out = &mut self.picture[y as usize][start..start + right - left];
                for (d, &p) in out.iter_mut().zip(&src[left..right]) {
                    if p != 0 {
                        *d = color + u16::from(p);
                    }
                }
            }
        });
    }
}

/// Puts the objects' row over the playfield's. One with priority shines through: its pen chooses
/// in the colours of the playfield's pen, but for pen 1, which is clear. One without is hidden by
/// those of the playfield's first eight colours that `pens` names.
pub fn merge(line: &mut [u16; WIDTH], objects: &[u16; WIDTH], pens: u16) {
    for (p, &o) in line.iter_mut().zip(objects) {
        if o == EMPTY {
            continue;
        }
        if o >> PRIORITY_SHIFT != 0 {
            if o & 15 != 1 {
                *p = 0x300 + ((*p & 15) << 4) + (o & 15);
            }
        } else if *p & 0xF8 != 0 || pens >> (*p & 7) & 1 == 0 {
            *p = o;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PROMs where every tile is of bank 1, with 4 planes and colour 0.
    fn proms() -> Vec<u8> {
        let mut p = vec![0xE0; 0x200];
        p.extend([0xCF; 0x200]);
        p
    }

    /// Bank 1 with tile 1 of pen 1 at its left edge and pen 3 elsewhere.
    fn graphics() -> Graphics {
        let mut rom = vec![0xFF; BANK];
        rom[8..16].fill(0x00);
        rom[PLANE + 8..PLANE + 16].fill(0x80);
        Graphics::new(&rom, &proms())
    }

    /// A bank with one object at (`x`, `y`) that links to itself.
    fn one(code: u16, x: u16, y: i32) -> Vec<u16> {
        let mut bank = vec![0; 256];
        bank[0] = (((256 - y - 8) & 0x1FF) as u16) << 5;
        bank[64] = code;
        bank[128] = x << 5;
        bank
    }

    #[test]
    fn the_proms_bits_enable_a_bank_and_the_lowest_one_wins() {
        assert_eq!(bank(0xE0, 0xC0), 1);
        assert_eq!(bank(0x00, 0xC0), 1);
        assert_eq!(bank(0x70, 0xC0), 4);
        assert_eq!(bank(0xF0, 0x80), 5);
        assert_eq!(bank(0xF0, 0x48), 6);
        assert_eq!(bank(0xF0, 0x40), 7);
        assert_eq!(bank(0xF0, 0xC0), 0);
    }

    #[test]
    fn an_object_stands_where_its_words_say_and_mirrors() {
        let g = graphics();
        let mut o = Objects::default();
        let mut ram = one(1, 10, 20);
        o.draw(&ram, &g, (0, 239));
        assert!(o.row(19).is_none() && o.row(28).is_none());
        let row = o.row(20).unwrap();
        assert_eq!((row[9], row[10], row[11], row[18]), (EMPTY, 0x101, 0x103, EMPTY));
        ram[0] |= 0x8000;
        ram[128] |= 0x8000;
        o.draw(&ram, &g, (0, 239));
        assert_eq!(
            o.row(20).unwrap()[10..18],
            [0x1103, 0x1103, 0x1103, 0x1103, 0x1103, 0x1103, 0x1103, 0x1101]
        );
    }

    #[test]
    fn a_picture_drawn_in_pieces_is_the_same() {
        let g = graphics();
        let ram = one(1, 340, 100);
        let (mut a, mut b) = (Objects::default(), Objects::default());
        a.draw(&ram, &g, (0, 239));
        b.draw(&ram, &g, (0, 102));
        b.draw(&ram, &g, (103, 239));
        for y in 0..HEIGHT {
            assert_eq!(a.row(y), b.row(y));
        }
    }

    #[test]
    fn a_scrolled_playfield_mirrors_whole_tiles() {
        let g = graphics();
        let mut ram = vec![0; 0x1000];
        ram[64] = 1;
        ram[65] = 0x8001;
        let mut line = [0; WIDTH];
        g.playfield(&mut line, &ram, 6, 8, 0);
        assert_eq!(line[..11], [3, 3, 3, 3, 3, 3, 3, 3, 3, 1, 0].map(|p| 0x200 + p));
        g.playfield(&mut line, &ram, 0, 7, 0);
        assert_eq!(line[0], 0x200);
    }

    #[test]
    fn the_next_timer_is_the_nearest_after_the_line() {
        let mut ram = one(TIMER, 0, 101);
        ram[192] = 1;
        ram[1] = ((256 - 51 - 8) as u16) << 5;
        ram[65] = TIMER;
        // An object's timer comes a line before its top.
        assert_eq!(next_timer(&ram, 10), Some(50));
        assert_eq!(next_timer(&ram, 50), Some(100));
        assert_eq!(next_timer(&ram, 100), Some(50));
        assert_eq!(next_timer(&[0; 256], 100), None);
    }

    #[test]
    fn priority_chooses_between_playfield_and_objects() {
        let mut line = [0x200; WIDTH];
        line[1] = 0x203;
        line[2] = 0x213;
        line[3] = 0x213;
        let mut o = [EMPTY; WIDTH];
        o[..5].copy_from_slice(&[0x105, 0x105, 0x105, 0x1105, 0x1101]);
        merge(&mut line, &o, 0x08);
        assert_eq!(line[..6], [0x105, 0x203, 0x105, 0x335, 0x200, 0x200]);
    }
}
