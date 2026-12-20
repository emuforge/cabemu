//! The MLC boards' sprite chip, which draws the whole picture.
//!
//! A list in sprite RAM places blocks of tiles; a block's size, place and first tile come from
//! block RAM or ROM, and its tiles count up or come from a list there. Blocks zoom, clip to one of
//! eight windows, follow a set of raster registers, and darken or lighten what is under them. The
//! first in the list is in front.
//!
//! From MAME 0.289's `deco_mlc_v.cpp` (BSD-3-Clause, Bryan McPhail), whose notes say that its zoom and
//! blending are not checked against a board.

use std::ops::Range;

use cab_dataeast::dataeast::shared::DecodedGfx;

use super::video::{Picture, TOP, WIDTH};

/// What the chip reads.
pub struct Sprites<'a> {
    /// The sprite list, as it was when vertical blank started: 8 words a block.
    pub list: &'a [u16; 0xC00],
    /// Block and list RAM.
    pub blocks: &'a [u32; 0x8000],
    /// Block and list ROM.
    pub lists: &'a [u8],
    /// The tiles.
    pub gfx: &'a DecodedGfx,
    /// Their planes.
    pub planes: u32,
    /// Eight windows: first and last line, first and last column.
    pub clip: &'a [u32; 32],
    /// The registers at 200000.
    pub regs: &'a [u32; 32],
    /// Colours, red in the low byte.
    pub palette: &'a [u32; 0x800],
    /// Whether blocks that flicker are hidden in this frame.
    pub odd: bool,
}

/// A pixel is settled: nothing behind it shows.
const DONE: u8 = 0x80;

/// A signed 11-bit number.
const fn signed11(v: u32) -> i32 {
    ((v << 21) as i32) >> 21
}

/// A block's entry: size, place in it, orientation and tiles.
#[derive(Clone, Copy, Default)]
struct Block {
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    flip_x: bool,
    flip_y: bool,
    tile: i32,
    /// Its tiles come from a list, whose entries have 4 bits of colour above 12 of number.
    listed: bool,
    coloured: bool,
    /// The list is in ROM.
    in_rom: bool,
    /// High bits of the tiles that a list gives.
    high: i32,
}

/// A size of 0 means 16.
const fn tiles(v: u32) -> i32 {
    if v & 15 == 0 { 16 } else { (v & 15) as i32 }
}

impl Sprites<'_> {
    fn rom(&self, at: usize) -> u32 {
        self.lists.get(at).map_or(0, |b| u32::from(*b))
    }

    /// Entry `index` of the blocks, or `None` when it is hidden in this frame.
    fn block(&self, index: usize) -> Option<Block> {
        if index & 0x4000 != 0 {
            let b = |i: usize| self.rom(index * 8 + i);
            if b(5) & 1 != 0 && self.odd {
                return None;
            }
            return Some(Block {
                h: tiles(b(1)),
                w: tiles(b(3)),
                y: b(0) as i32,
                x: b(2) as i32,
                flip_y: b(1) & 0x10 != 0,
                flip_x: b(3) & 0x10 != 0,
                tile: ((b(4) & 3) << 16 | b(7) << 8 | b(6)) as i32,
                listed: b(4) & 0xC0 != 0,
                coloured: b(4) & 0x80 != 0,
                in_rom: false,
                high: 0,
            });
        }
        let e = &self.blocks[(index & 0x1FFF) * 4..][..4];
        if e[2] & 0x100 != 0 && self.odd {
            return None;
        }
        Some(Block {
            h: tiles(e[0] >> 8),
            w: tiles(e[1] >> 8),
            y: (e[0] & 0xFF) as i32,
            x: (e[1] & 0xFF) as i32,
            flip_y: e[0] & 0x1000 != 0,
            flip_x: e[1] & 0x1000 != 0,
            tile: ((e[2] & 3) << 16 | e[3] & 0xFFFF) as i32,
            listed: e[2] & 0xC0 != 0,
            coloured: e[2] & 0x80 != 0,
            in_rom: e[2] & 3 != 0,
            high: ((e[2] & 0x3C) << 10) as i32,
        })
    }

    /// The first tile of the block whose 4 low planes join another's.
    fn low_tile(&self, index: usize) -> i32 {
        if index & 0x4000 != 0 {
            (self.rom(index * 8 + 7) << 8 | self.rom(index * 8 + 6)) as i32
        } else {
            let e = &self.blocks[(index & 0x1FFF) * 4..][..4];
            ((e[2] & 3) << 16 | e[3] & 0xFFFF) as i32
        }
    }

    /// A list's entry `at`, in the list memory of `block`.
    fn entry(&self, block: &Block, at: i32) -> i32 {
        if block.in_rom {
            let at = at as usize * 2;
            (self.rom(at) | self.rom(at + 1) << 8) as i32
        } else {
            (self.blocks[at as usize & 0x7FFF] & 0xFFFF) as i32
        }
    }
}

/// Draws the visible lines `lines` of `picture`. `marks` is kept between calls for its memory.
pub fn draw(s: &Sprites<'_>, lines: Range<usize>, picture: &mut Picture, marks: &mut Vec<u8>) {
    marks.clear();
    marks.resize(lines.len() * WIDTH, 0);
    let back = (s.palette[0] | 0xFF00_0000).to_le_bytes();
    let out = &mut picture.rgba.as_chunks_mut::<4>().0[lines.start * WIDTH..lines.end * WIDTH];
    out.fill(back);
    let top = lines.start as i32 + TOP;

    // A colour number past the palette darkens (1) or lightens (2).
    let granularity = 1u32 << s.planes;
    let colours = 0x800 / granularity;
    let shades = s.regs[1] & 0xC0 != 0;

    let mut at = 0;
    while at < s.list.len() {
        // Two blocks of 4 planes make one of 8: the first has the low planes and the colour.
        let next = at + 8;
        let wide =
            next < s.list.len() && s.list[next + 1] & 0x1000 != 0 && s.list[next] & 0x8000 != 0;
        let low = at;
        if wide {
            at = next;
        }
        let w = &s.list[at..at + 8];
        let first = &s.list[low..low + 8];
        at += 8;
        if w[0] & 0x8000 == 0 || (w[1] & 0x2000 != 0 && s.odd) {
            continue;
        }
        let (mut x, mut y) = (signed11(w[3].into()), signed11(w[2].into()));
        let mut colour = u32::from(w[1] & 0xFF);
        let shade = ((colour & (colours | colours << 1)) / colours) as u8;
        colour = if wide { (first[1] & 0x7F).into() } else { colour & (colours - 1) };
        // The window's two low bits are the other way round; the block's bit 11 is its third.
        let window = (w[1] >> 9 & 1 | (w[1] >> 8 & 1) << 1 | (w[1] >> 11 & 1) << 2) as usize * 4;
        let [min_y, max_y, min_x, max_x] = [0, 1, 2, 3].map(|i| s.clip[window + i] as i32);
        let (min_x, max_x) = (min_x.max(0), max_x.min(WIDTH as i32 - 1));
        let (y_zoom, mut x_zoom) = (i32::from(w[4] & 0x3FF), i32::from(w[5] & 0x3FF));
        let Some(block) = s.block((w[0] & 0x7FFF).into()) else { continue };
        let low_tile = if wide { s.low_tile((first[0] & 0x7FFF).into()) } else { 0 };
        let flip_x = (w[1] & 0x8000 != 0) ^ block.flip_x;
        let flip_y = (w[1] & 0x4000 != 0) ^ block.flip_y;
        // A set of raster registers moves the block and zooms it across.
        let set = usize::from(w[1] >> 7 & 3);
        let mut across = 0x100;
        if w[1] & 0x400 != 0 && set != 0 {
            let r = &s.regs[3 + set * 3..][..3];
            y += signed11(r[0]);
            x += signed11(r[1]);
            across = (r[2] & 0x3FF) as i32;
        }
        x_zoom *= across;
        let ratio = y_zoom << 8;
        if ratio == 0 || x_zoom == 0 {
            continue;
        }
        let place = |at: i32, off: i32, zoom: i32, size: i32, flip: bool| {
            let at = at << 16;
            if flip {
                at.wrapping_add((off - 15).wrapping_mul(zoom)).wrapping_sub((size - 1) * zoom * 16)
            } else {
                at.wrapping_sub(off.wrapping_mul(zoom))
            }
        };
        let y0 = place(y, block.y, ratio, block.h, flip_y) >> 16;
        let x0 = place(x, block.x, x_zoom, block.w, flip_x);

        let from = y0.max(min_y).max(top);
        let to = max_y.min(TOP + lines.end as i32 - 1);
        for line in from..=to {
            let row = ((i64::from(line - y0) << 16) / i64::from(ratio)) as i32;
            let by = row >> 4;
            if by >= block.h {
                break;
            }
            let fine = if flip_y { 15 - (row & 15) } else { row & 15 } as usize * 16;
            let start = (line - top) as usize * WIDTH;
            let out = &mut out[start..start + WIDTH];
            let marks = &mut marks[start..start + WIDTH];
            for bx in 0..block.w {
                // The tile's columns on the screen, in 16.16.
                let left = x0.wrapping_add(bx.wrapping_mul(x_zoom * 16));
                let size = (x_zoom * 16 + (left & 0xFFFF)) >> 16;
                let left = left >> 16;
                if size == 0 || left > max_x || left + size <= min_x {
                    continue;
                }
                let column = if flip_x { block.w - 1 - bx } else { bx };
                let line_of = if flip_y { block.h - 1 - by } else { by };
                let count = line_of * block.w + column;
                let (mut tile, mut tile2) = (block.tile + count, low_tile + count);
                let mut extra = 0;
                if block.listed {
                    let entry = s.entry(&block, tile);
                    let entry2 = if wide && block.in_rom { s.entry(&block, tile2) } else { 0 };
                    let second = block.in_rom;
                    if block.coloured {
                        extra = (entry >> 12) as u32;
                        tile = entry & 0xFFF | block.high;
                        tile2 = if second { entry2 & 0xFFF | block.high } else { 0 };
                    } else {
                        tile = entry | block.high << 2;
                        tile2 = if second { entry2 | block.high << 2 } else { 0 };
                    }
                }
                let pens = (colour + extra) % colours * granularity;
                let a = &s.gfx.tile(tile as usize)[fine..fine + 16];
                let b = &s.gfx.tile(tile2 as usize)[fine..fine + 16];
                if !wide && a.as_chunks::<8>().0.iter().all(|c| *c == [0; 8]) {
                    continue;
                }
                let step = (16 << 16) / size;
                let (mut source, step) =
                    if flip_x { ((size - 1) * step, -step) } else { (0, step) };
                let begin = left.max(min_x);
                source += (begin - left) * step;
                let end = (left + size).min(max_x + 1);
                let cells = out[begin as usize..end as usize]
                    .iter_mut()
                    .zip(&mut marks[begin as usize..end as usize]);
                for (out, mark) in cells {
                    if *mark & DONE == 0 {
                        let i = (source >> 16) as usize & 15;
                        let pen = if wide { a[i] << 4 | b[i] } else { a[i] };
                        if pen != 0 {
                            if shade != 0 && shades {
                                *mark |= shade;
                            } else {
                                let colour = s.palette[(pens as usize + usize::from(pen)) & 0x7FF];
                                *out = (colour | 0xFF00_0000).to_le_bytes();
                                *mark |= DONE | shade;
                            }
                        }
                    }
                    source += step;
                }
            }
        }
    }
    for (out, mark) in out.iter_mut().zip(marks) {
        match *mark & 3 {
            1 => *out = out.map(|c| c >> 1),
            2 => *out = out.map(|c| c >> 1 | 0x80),
            _ => continue,
        }
        out[3] = 0xFF;
    }
}
