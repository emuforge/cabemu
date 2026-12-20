//! The Imagetek chips' pictures: layers from back to front, then the sprites between them.
//!
//! Ported from MAME 0.289 (`src/devices/video/imagetek_i4100.cpp`, BSD-3-Clause, Luca Elia,
//! David Haywood and Angelo Salese), drawn in runs of whole tiles.

use super::i4100::{CLEAR, I4100, LAYER_WORDS, MIXED, Model, SOLID};

/// The exponential curve of sprite sizes, 8.8 (read by MAME's authors from Daitoride).
const ZOOM: [u16; 64] = [
    0xAAC, 0x800, 0x668, 0x554, 0x494, 0x400, 0x390, 0x334, 0x2E8, 0x2AC, 0x278, 0x248, 0x224,
    0x200, 0x1E0, 0x1C8, 0x1B0, 0x198, 0x188, 0x174, 0x164, 0x154, 0x148, 0x13C, 0x130, 0x124,
    0x11C, 0x110, 0x108, 0x100, 0x0F8, 0x0F0, 0x0EC, 0x0E4, 0x0DC, 0x0D8, 0x0D4, 0x0CC, 0x0C8,
    0x0C4, 0x0C0, 0x0BC, 0x0B8, 0x0B4, 0x0B0, 0x0AC, 0x0A8, 0x0A4, 0x0A0, 0x09C, 0x098, 0x094,
    0x090, 0x08C, 0x088, 0x080, 0x078, 0x070, 0x068, 0x060, 0x058, 0x050, 0x048, 0x040,
];

/// The widest picture of a board.
const MAX_WIDTH: usize = 384;

/// A picture in palette indices, with what each pixel's layer lets through.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Pixels across.
    pub width: usize,
    /// Lines.
    pub height: usize,
    /// Palette indices.
    pub pens: Vec<u16>,
    /// The priority of the layer that drew each pixel: 3 in front, `FF` under a sprite.
    pri: Vec<u8>,
    /// The size of the screen with its blanking, which the flipped picture is mirrored in.
    total: [i32; 2],
}

impl Picture {
    /// A picture on a screen of `total` pixels and lines with its blanking.
    #[must_use]
    pub fn new(width: usize, height: usize, total: [i32; 2]) -> Self {
        Self { width, height, pens: vec![0; width * height], pri: vec![0; width * height], total }
    }

    /// Fills lines `from..to` with the background color.
    pub fn clear(&mut self, chip: &I4100, from: usize, to: usize) {
        self.pens[from * self.width..to * self.width].fill(chip.background);
    }

    /// Draws the layers and sprites on lines `from..to`, over what is there.
    pub fn draw(&mut self, chip: &I4100, from: usize, to: usize) {
        if chip.screen & 2 != 0 || from >= to {
            return;
        }
        self.pri[from * self.width..to * self.width].fill(0);
        for pri in (0..4).rev() {
            for layer in (0..3).rev().filter(|&l| chip.layer_priority[l] == pri) {
                if chip.screen & 1 != 0 {
                    self.layer_flipped(chip, layer, 3 - pri, from, to);
                } else {
                    self.layer(chip, layer, 3 - pri, from, to);
                }
            }
        }
        self.sprites(chip, from, to);
    }

    /// Writes lines `from..to` in color.
    pub fn colors(&self, chip: &I4100, rgba: &mut [u8], from: usize, to: usize) {
        let (from, to) = (from * self.width, to * self.width);
        let out = &mut rgba.as_chunks_mut::<4>().0[from..to];
        for (px, &pen) in out.iter_mut().zip(&self.pens[from..to]) {
            *px = chip.colors[usize::from(pen & 0xFFF)];
        }
    }

    fn layer(&mut self, chip: &I4100, layer: usize, pri: u8, from: usize, to: usize) {
        let big = chip.cfg.model != Model::I4100 && chip.screen >> (5 + layer) & 1 != 0;
        let shift = if big { 4 } else { 3 };
        let size = 1usize << shift;
        let (map_mask, win_w, win_h) = ((256 << shift) - 1, 64 << shift, 32 << shift);
        let (wy, wx) =
            (usize::from(chip.window[layer * 2]), usize::from(chip.window[layer * 2 + 1]));
        let at = |i: usize, d: i32, w: usize| {
            (i32::from(chip.scroll[layer * 2 + i]) + d).wrapping_sub(w as i32) as usize
        };
        let (dy, dx) = (at(0, chip.cfg.dy[layer], wy), at(1, chip.cfg.dx[layer], wx));
        let vram = &chip.vram[layer * LAYER_WORDS..(layer + 1) * LAYER_WORDS];
        let mut y = from;
        while y < to {
            let in_win = dy.wrapping_add(y) & (win_h - 1);
            let line = (wy + in_win) & map_mask;
            let fine_y = line & (size - 1);
            let rows = (size - fine_y).min(to - y).min(win_h - in_win);
            let map_row = &vram[(line >> shift) * 256..][..256];
            let mut x = 0;
            while x < self.width {
                let in_win = dx.wrapping_add(x) & (win_w - 1);
                let col = (wx + in_win) & map_mask;
                let fine_x = col & (size - 1);
                let run = (size - fine_x).min(self.width - x).min(win_w - in_win);
                let code = map_row[col >> shift];
                self.tile(chip, code, big, [x, y], [fine_x, fine_y], [run, rows], pri);
                x += run;
            }
            y += rows;
        }
    }

    /// Draws `run` pixels of `rows` lines of a tile, from its pixel `fine`, at `at`.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn tile(
        &mut self,
        chip: &I4100,
        code: u16,
        big: bool,
        at: [usize; 2],
        fine: [usize; 2],
        [run, rows]: [usize; 2],
        pri: u8,
    ) {
        let width = self.width;
        let start = at[1] * width + at[0];
        if code & 0x8000 != 0 {
            if code & 15 != 15 {
                for row in 0..rows {
                    let at = start + row * width;
                    self.pens[at..at + run].fill(code & 0xFFF);
                    self.pri[at..at + run].fill(pri);
                }
            }
            return;
        }
        let Some(tile) = Tile::new(chip, code, big) else { return };
        let size = if big { 16 } else { 8 };
        for row in 0..rows {
            let y = fine[1] + row;
            let y = if code & 0x2000 != 0 { size - 1 - y } else { y };
            let at = start + row * width;
            let pens = &mut self.pens[at..at + run];
            let pris = &mut self.pri[at..at + run];
            if code & 0x4000 == 0 {
                let src = &tile.pixels[y * size + fine[0]..][..run];
                tile.row(src.iter(), pens, pris, pri);
            } else {
                let src = &tile.pixels[y * size + size - fine[0] - run..][..run];
                tile.row(src.iter().rev(), pens, pris, pri);
            }
        }
    }

    /// [`Picture::layer`] with the picture turned around, a pixel at a time.
    fn layer_flipped(&mut self, chip: &I4100, layer: usize, pri: u8, from: usize, to: usize) {
        let big = chip.cfg.model != Model::I4100 && chip.screen >> (5 + layer) & 1 != 0;
        let shift = if big { 4 } else { 3 };
        let size = 1usize << shift;
        let (map_mask, win_w, win_h) = ((256 << shift) - 1, 64 << shift, 32 << shift);
        let (wy, wx) = (i32::from(chip.window[layer * 2]), i32::from(chip.window[layer * 2 + 1]));
        let sy = i32::from(chip.scroll[layer * 2]) - chip.cfg.flip_dy[layer];
        let sx = i32::from(chip.scroll[layer * 2 + 1]) - chip.cfg.flip_dx[layer];
        let vram = &chip.vram[layer * LAYER_WORDS..(layer + 1) * LAYER_WORDS];
        for y in from..to {
            let in_win = (self.total[1] - (wy + y as i32 - sy) - 1) as usize & (win_h - 1);
            let line = (wy as usize + in_win) & map_mask;
            for x in 0..self.width {
                let in_win = (self.total[0] - (wx + x as i32 - sx) - 1) as usize & (win_w - 1);
                let col = (wx as usize + in_win) & map_mask;
                let code = vram[(line >> shift) * 256 + (col >> shift)];
                let fine = [col & (size - 1), line & (size - 1)];
                self.tile(chip, code, big, [x, y], fine, [1, 1], pri);
            }
        }
    }

    fn sprites(&mut self, chip: &I4100, from: usize, to: usize) {
        let count = usize::from(chip.sprite_count) % 512;
        let ctrl = chip.sprite_priority;
        // Bit 15 ignores the layers' own priority field and turns the list around.
        let plain = ctrl & 0x8000 != 0;
        let (pri, masked_pri) = ((ctrl >> 8 & 3) as u8, (ctrl >> 10 & 3) as u8);
        let masked_from = (ctrl & 0x1F) as u8;
        let center = chip.center.map(|c| i32::from(c) + 1);
        let offset = [0, 1].map(|i| i32::from(chip.sprite_offset[i]) - center[i]);
        let flip = chip.screen & 1 != 0;
        // The sprites that show on these lines, in the list's order, and each priority's first.
        let mut shown = [Sprite::NONE; 512];
        let mut n = 0;
        let mut of = [0u16; 33];
        let list = chip.sprite_list().as_chunks::<4>().0;
        for i in 0..count {
            let words = &list[if plain { i } else { count - 1 - i }];
            let order = (words[0] >> 11) as u8;
            if order == 31 {
                continue;
            }
            let sprite = Sprite::new(words, order, offset, flip.then_some(center));
            if sprite.y < to as i32
                && sprite.y + sprite.h > from as i32
                && sprite.x < self.width as i32
                && sprite.x + sprite.w > 0
            {
                shown[n] = sprite;
                n += 1;
                of[usize::from(order) + 1] += 1;
            }
        }
        for i in 1..33 {
            of[i] += of[i - 1];
        }
        let mut sorted = [0u16; 512];
        for (i, s) in shown[..n].iter().enumerate() {
            let slot = &mut of[usize::from(s.order)];
            sorted[usize::from(*slot)] = i as u16;
            *slot += 1;
        }
        // The first one drawn stays in front.
        for &i in &sorted[..n] {
            let s = &shown[usize::from(i)];
            let pri = if !plain && s.order > masked_from { masked_pri } else { pri };
            self.sprite(chip, s, 3 - pri, from, to);
        }
    }

    fn sprite(&mut self, chip: &I4100, s: &Sprite, pri: u8, from: usize, to: usize) {
        let page = (chip.sprite_color & 15) << 8;
        let deep = s.color == 15 && chip.cfg.model != Model::I4100;
        let size = s.src_w * s.src_h;
        let (pixels, base, clear) = if deep {
            (chip.rom.get(s.gfx * 32..s.gfx * 32 + size), page, 0xFF)
        } else {
            (chip.pens.get(s.gfx * 64..s.gfx * 64 + size), page | u16::from(s.color) << 4, 15)
        };
        let Some(pixels) = pixels else { return };
        let (step_x, step_y) = ((s.src_w as i32) << 16, (s.src_h as i32) << 16);
        let (step_x, step_y) = (step_x / s.w, step_y / s.h);
        let x0 = s.x.max(0);
        let x1 = (s.x + s.w).min(self.width as i32);
        let run = (x1 - x0) as usize;
        // Where each pixel across comes from.
        let mut across = [0u8; MAX_WIDTH];
        let across = &mut across[..run];
        for (i, col) in across.iter_mut().enumerate() {
            let k = x0 - s.x + i as i32;
            let k = if s.flip_x { s.w - 1 - k } else { k };
            *col = ((k * step_x) >> 16) as u8;
        }
        let whole = s.w as usize == s.src_w && !s.flip_x;
        for y in s.y.max(from as i32)..(s.y + s.h).min(to as i32) {
            let k = y - s.y;
            let k = if s.flip_y { s.h - 1 - k } else { k };
            let line = &pixels[((k * step_y) >> 16) as usize * s.src_w..][..s.src_w];
            let at = y as usize * self.width + x0 as usize;
            let pens = &mut self.pens[at..at + run];
            let pris = &mut self.pri[at..at + run];
            if whole {
                let line = &line[usize::from(across[0])..][..run];
                for ((pen, p), &c) in pens.iter_mut().zip(pris.iter_mut()).zip(line) {
                    sprite_pixel(pen, p, c, clear, base, pri);
                }
            } else {
                for ((pen, p), &col) in pens.iter_mut().zip(pris.iter_mut()).zip(across.iter()) {
                    sprite_pixel(pen, p, line[usize::from(col)], clear, base, pri);
                }
            }
        }
    }
}

/// A sprite's pixel shows where no nearer layer and no sprite is, and hides later ones anyway.
#[inline(always)]
fn sprite_pixel(pen: &mut u16, at: &mut u8, c: u8, clear: u8, base: u16, pri: u8) {
    let solid = c != clear;
    if solid && *at <= pri {
        *pen = base + u16::from(c);
    }
    if solid {
        *at = 0xFF;
    }
}

/// A tile's pixels, and its first color.
struct Tile<'a> {
    pixels: &'a [u8],
    color: u16,
    clear: u8,
    kind: u8,
}

impl<'a> Tile<'a> {
    /// The tile of `code`, when some of it shows.
    #[inline(always)]
    fn new(chip: &'a I4100, code: u16, big: bool) -> Option<Self> {
        let entry = usize::from(code & 0x1FF0) >> 3;
        let (hi, lo) = (chip.tiletable[entry], chip.tiletable[entry + 1]);
        let color = hi & 0x0FF0;
        let deep = color & 0xF0 == 0xF0 && chip.cfg.model != Model::I4100;
        let units = if big { 4 } else { 1 } << u32::from(deep);
        let first = (usize::from(hi & 15) << 16 | usize::from(lo)) + usize::from(code & 15) * units;
        let kinds = chip.kinds.get(first..first + units)?;
        let kind = if kinds.iter().all(|&k| k == kinds[0]) { kinds[0] } else { MIXED };
        if kind == CLEAR {
            return None;
        }
        Some(if deep {
            let pixels = &chip.rom[first * 32..][..units * 32];
            Self { pixels, color: color & 0xF00, clear: 0xFF, kind }
        } else {
            Self { pixels: &chip.pens[first * 64..][..units * 64], color, clear: 15, kind }
        })
    }

    #[inline(always)]
    fn row<'p>(
        &self,
        src: impl Iterator<Item = &'p u8>,
        pens: &mut [u16],
        pris: &mut [u8],
        pri: u8,
    ) {
        if self.kind == SOLID {
            for (pen, &c) in pens.iter_mut().zip(src) {
                *pen = self.color | u16::from(c);
            }
            pris.fill(pri);
            return;
        }
        for ((pen, p), &c) in pens.iter_mut().zip(pris).zip(src) {
            let solid = c != self.clear;
            *pen = if solid { self.color | u16::from(c) } else { *pen };
            *p = if solid { pri } else { *p };
        }
    }
}

/// A sprite on the screen.
#[derive(Clone, Copy)]
struct Sprite {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    src_w: usize,
    src_h: usize,
    /// The first pixels, in units of 32 bytes.
    gfx: usize,
    color: u8,
    order: u8,
    flip_x: bool,
    flip_y: bool,
}

impl Sprite {
    const NONE: Self = Self {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
        src_w: 0,
        src_h: 0,
        gfx: 0,
        color: 0,
        order: 0,
        flip_x: false,
        flip_y: false,
    };

    #[inline(always)]
    fn new(words: &[u16; 4], order: u8, offset: [i32; 2], flipped: Option<[i32; 2]>) -> Self {
        let [x, y, attr, code] = *words;
        let zoom = u32::from(ZOOM[usize::from(y >> 10)]) << 8;
        let src_w = (usize::from(attr >> 11 & 7) + 1) * 8;
        let src_h = (usize::from(attr >> 8 & 7) + 1) * 8;
        let size = |n: usize| ((zoom * n as u32 + 0x8000) >> 16) as i32;
        let mut s = Self {
            x: i32::from(x & 0x7FF) - offset[1],
            y: i32::from(y & 0x3FF) - offset[0],
            w: size(src_w),
            h: size(src_h),
            src_w,
            src_h,
            gfx: usize::from(attr & 15) << 16 | usize::from(code),
            color: (attr >> 4 & 15) as u8,
            order,
            flip_x: attr & 0x8000 != 0,
            flip_y: attr & 0x4000 != 0,
        };
        if let Some(center) = flipped {
            let size = |n: usize| ((zoom * n as u32) >> 16) as i32;
            s.flip_x = !s.flip_x;
            s.flip_y = !s.flip_y;
            s.x = center[1] * 2 - s.x - size(src_w);
            s.y = center[0] * 2 - s.y - size(src_h);
        }
        s
    }
}
