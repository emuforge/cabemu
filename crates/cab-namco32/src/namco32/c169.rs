//! Namco C169 dual-layer rotate-and-zoom (ROZ) video ASIC.
//!
//! Shared across Namco System 2 (`metlhawk`, `luckywld`) and Namco System NB-2
//! (`outfxies`, `machbrkr`). Manages two affine-transformed layers drawn from a shared
//! 256x256 map of 16x16x8bpp tiles with 1bpp transparency mask ROM and optional
//! per-scanline ROZ register tables.
//!
//! Includes a fast path for 1:1 axis-aligned horizontal spans and caches the active 16x16
//! tile across consecutive pixels in general rotated/zoomed spans.
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namco_c169roz.h` / `namco_c169roz.cpp`

use forge_state::{StateIo, Stateful};

use super::c116::ClipRect;

/// Unpacked affine parameters for one C169 ROZ layer or scanline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct C169Params {
    /// Whether the coordinate space wraps modulo `size`.
    pub wrap: bool,
    /// Active tilemap window dimension in pixels (`512`, `1024`, `2048`, or `4096`).
    pub size: u32,
    /// Layer palette base (`(color & 0x0F) * 256`).
    pub color: u16,
    /// Layer priority (`0..=15`).
    pub priority: u8,
    /// Horizontal sub-window origin in the 4096x4096 master map.
    pub left: u32,
    /// Vertical sub-window origin in the 4096x4096 master map.
    pub top: u32,
    /// Fixed-point 16.16 X increment per screen X step.
    pub incxx: i32,
    /// Fixed-point 16.16 Y increment per screen X step.
    pub incxy: i32,
    /// Fixed-point 16.16 X increment per screen Y step.
    pub incyx: i32,
    /// Fixed-point 16.16 Y increment per screen Y step.
    pub incyy: i32,
    /// Fixed-point 16.16 starting X coordinate at `(0, 0)`.
    pub startx: i32,
    /// Fixed-point 16.16 starting Y coordinate at `(0, 0)`.
    pub starty: i32,
}

/// Namco C169 dual-layer ROZ controller.
#[derive(Clone, Debug)]
pub struct NamcoC169 {
    /// ROZ tilemap VRAM (`0x8000` words on System 2, `0x10000` words on NB-2).
    pub vram: Vec<u16>,
    /// Control register block (`16` words = 32 bytes: 8 words per layer).
    pub control: [u16; 16],
    /// Base palette pen offset configured by the host board.
    pub color_base: u16,
    /// Namco System FL's wiring: eight colour banks, the per-line registers on the first layer,
    /// and the whole 4096-pixel map, which wraps or not by the layer's bit.
    pub namcofl: bool,
}

impl Default for NamcoC169 {
    fn default() -> Self {
        Self::new(0x10000, 0)
    }
}

impl NamcoC169 {
    /// Creates a new Namco C169 ROZ controller with `ram_words` words of VRAM.
    #[must_use]
    pub fn new(ram_words: usize, color_base: u16) -> Self {
        let len = ram_words.next_power_of_two().max(0x8000);
        Self { vram: vec![0; len], control: [0; 16], color_base, namcofl: false }
    }

    /// Resets VRAM and control registers to power-on state.
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.control.fill(0);
    }

    /// Reads a 16-bit control register (`word_offset & 0x0F`).
    #[inline]
    #[must_use]
    pub fn read_control_u16(&self, word_offset: usize) -> u16 {
        self.control[word_offset & 0x0F]
    }

    /// Writes a 16-bit control register (`word_offset & 0x0F`) with write mask.
    #[inline]
    pub fn write_control_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let off = word_offset & 0x0F;
        self.control[off] = (self.control[off] & !mask) | (data & mask);
    }

    /// Reads a 16-bit word from ROZ VRAM.
    #[inline]
    #[must_use]
    pub fn read_vram_u16(&self, word_offset: usize) -> u16 {
        self.vram[word_offset & (self.vram.len() - 1)]
    }

    /// Writes a 16-bit word to ROZ VRAM with write mask.
    #[inline]
    pub fn write_vram_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & (self.vram.len() - 1);
        self.vram[idx] = (self.vram[idx] & !mask) | (data & mask);
    }

    /// Maps `(col, row)` in the 256x256 master map to a word offset in `vram`.
    #[inline]
    #[must_use]
    pub const fn map_tile_index(col: u32, row: u32) -> usize {
        (((col & 0x80) << 8) | ((row & 0xFF) << 7) | (col & 0x7F)) as usize
    }

    /// Unpacks an 8-word C169 register block into [`C169Params`].
    #[must_use]
    pub fn unpack_params(source: &[u16; 8]) -> C169Params {
        const XOFFSET: i32 = 36;
        const YOFFSET: i32 = 3;

        let attrs = source[1];
        let wrap = (attrs & 0x0800) == 0;
        let size = 512u32 << ((attrs & 0x0300) >> 8);
        let color = (attrs & 0x000F) << 8;
        let priority = ((attrs & 0x00F0) >> 4) as u8;

        let sext12 = |w: u16| -> i32 {
            let signed = if (w & 0x8000) != 0 { w | 0xF000 } else { w & 0x0FFF };
            i32::from(signed as i16)
        };

        let left = u32::from((source[2] & 0x7000) >> 3);
        let incxx = sext12(source[2]);
        let top = u32::from((source[3] & 0x7000) >> 3);
        let incxy = sext12(source[3]);
        let incyx = sext12(source[4]);
        let incyy = sext12(source[5]);

        let mut startx = i32::from(source[6] as i16) << 4;
        let mut starty = i32::from(source[7] as i16) << 4;
        startx = startx
            .wrapping_add(XOFFSET.wrapping_mul(incxx))
            .wrapping_add(YOFFSET.wrapping_mul(incyx));
        starty = starty
            .wrapping_add(XOFFSET.wrapping_mul(incxy))
            .wrapping_add(YOFFSET.wrapping_mul(incyy));

        C169Params {
            wrap,
            size,
            color,
            priority,
            left,
            top,
            incxx: incxx << 8,
            incxy: incxy << 8,
            incyx: incyx << 8,
            incyy: incyy << 8,
            startx: startx << 8,
            starty: starty << 8,
        }
    }

    /// Draws all active C169 ROZ layers matching `pri` into `pen_buf` and `pri_buf`.
    ///
    /// - `gfx_rom`: 16x16x8bpp tile ROM (256 bytes per tile).
    /// - `mask_rom`: 16x16x1bpp mask ROM (32 bytes per tile, 2 bytes per row, MSB = leftmost pixel).
    /// - `tile_cb`: maps `(raw_vram_word_14bit, layer_index)` -> `(tile_code, mask_code)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_priority<F>(
        &self,
        gfx_rom: &[u8],
        mask_rom: &[u8],
        width: usize,
        clip: ClipRect,
        pri: u8,
        prival: u8,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
        tile_cb: F,
    ) where
        F: Fn(u16, usize) -> (usize, usize),
    {
        if clip.is_empty() || gfx_rom.len() < 256 || mask_rom.len() < 32 {
            return;
        }
        let mode = self.control[0];

        for which in (0..2usize).rev() {
            let base = which * 8;
            let attrs = self.control[base + 1];
            if (attrs & 0x8000) != 0 {
                continue;
            }
            let lines = if self.namcofl { 0 } else { 1 };
            if which == lines && mode == 0x8000 {
                for line in clip.min_y..=clip.max_y {
                    let row = (line >> 3) as usize;
                    let word_off = ((row * 0x100 + ((line & 7) as usize) * 0x10 + 0xE080) >> 1)
                        & (self.vram.len() - 1);
                    if word_off + 8 > self.vram.len() {
                        continue;
                    }
                    let mut src = [0u16; 8];
                    src.copy_from_slice(&self.vram[word_off..word_off + 8]);
                    if (src[1] & 0x8000) != 0 {
                        continue;
                    }
                    let params = Self::unpack_params(&src);
                    if params.priority == pri {
                        let line_clip = ClipRect {
                            min_x: clip.min_x,
                            max_x: clip.max_x,
                            min_y: line,
                            max_y: line,
                        };
                        self.draw_layer(
                            which, &params, gfx_rom, mask_rom, width, line_clip, prival, pen_buf,
                            pri_buf, &tile_cb,
                        );
                    }
                }
            } else {
                let mut src = [0u16; 8];
                src.copy_from_slice(&self.control[base..base + 8]);
                let params = Self::unpack_params(&src);
                if params.priority == pri {
                    self.draw_layer(
                        which, &params, gfx_rom, mask_rom, width, clip, prival, pen_buf, pri_buf,
                        &tile_cb,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_layer<F>(
        &self,
        which: usize,
        params: &C169Params,
        gfx_rom: &[u8],
        mask_rom: &[u8],
        width: usize,
        clip: ClipRect,
        prival: u8,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
        tile_cb: &F,
    ) where
        F: Fn(u16, usize) -> (usize, usize),
    {
        let tile_count = gfx_rom.len() >> 8;
        let mask_count = mask_rom.len() >> 5;
        let tile_pow2 = tile_count.is_power_of_two();
        let mask_pow2 = mask_count.is_power_of_two();
        let tile_mask = tile_count.wrapping_sub(1);
        let mask_mask = mask_count.wrapping_sub(1);
        let vram_mask = self.vram.len() - 1;
        let fl = self.namcofl;
        let mut params = *params;
        if fl {
            params.color &= 0x700;
            (params.size, params.left, params.top) = (0x1000, 0, 0);
        }
        let params = &params;
        let size_mask = params.size - 1;
        let pal_base = params.color.wrapping_add(self.color_base);

        let mut row_sx = params
            .startx
            .wrapping_add(clip.min_x.wrapping_mul(params.incxx))
            .wrapping_add(clip.min_y.wrapping_mul(params.incyx)) as u32;
        let mut row_sy = params
            .starty
            .wrapping_add(clip.min_x.wrapping_mul(params.incxy))
            .wrapping_add(clip.min_y.wrapping_mul(params.incyy)) as u32;

        let incxx = params.incxx as u32;
        let incxy = params.incxy as u32;
        let incyx = params.incyx as u32;
        let incyy = params.incyy as u32;
        let min_x = clip.min_x as usize;
        let max_x_excl = (clip.max_x + 1) as usize;

        // Fast path: 1:1 axis-aligned horizontal spans (tile-span decoding).
        if params.incxy == 0 && params.incxx == 0x0001_0000 && !(fl && !params.wrap) {
            for y in (clip.min_y as usize)..=(clip.max_y as usize) {
                let ypos = (((row_sy >> 16) & size_mask).wrapping_add(params.top)) & 0x0FFF;
                let tile_row = ypos >> 4;
                let fine_y = (ypos & 15) as usize;
                let dst_row = y * width;
                let mut cur_x_px = row_sx >> 16;

                let mut x = min_x;
                while x < max_x_excl {
                    let xpos = ((cur_x_px & size_mask).wrapping_add(params.left)) & 0x0FFF;
                    let tile_col = xpos >> 4;
                    let fine_x = (xpos & 15) as usize;
                    let run = (16 - fine_x).min(max_x_excl - x);

                    let vram_idx = Self::map_tile_index(tile_col, tile_row) & vram_mask;
                    let raw = self.vram[vram_idx] & 0x3FFF;
                    let (mut tile, mut mask) = tile_cb(raw, which);
                    mask = if mask_pow2 { mask & mask_mask } else { mask % mask_count };
                    let m_off = (mask << 5) + (fine_y << 1);
                    let mask_word = u16::from_be_bytes([mask_rom[m_off], mask_rom[m_off + 1]]);

                    if mask_word != 0 {
                        tile = if tile_pow2 { tile & tile_mask } else { tile % tile_count };
                        let g_off = (tile << 8) + (fine_y << 4);
                        let gfx_row = &gfx_rom[g_off..g_off + 16];
                        let dst_pen = &mut pen_buf[dst_row + x..dst_row + x + run];
                        let dst_pri = &mut pri_buf[dst_row + x..dst_row + x + run];

                        if mask_word == 0xFFFF {
                            for i in 0..run {
                                dst_pen[i] = pal_base.wrapping_add(u16::from(gfx_row[fine_x + i]));
                                dst_pri[i] = prival;
                            }
                        } else {
                            for i in 0..run {
                                let px = fine_x + i;
                                if (mask_word & (0x8000 >> px)) != 0 {
                                    dst_pen[i] = pal_base.wrapping_add(u16::from(gfx_row[px]));
                                    dst_pri[i] = prival;
                                }
                            }
                        }
                    }

                    x += run;
                    cur_x_px = cur_x_px.wrapping_add(run as u32);
                }

                row_sx = row_sx.wrapping_add(incyx);
                row_sy = row_sy.wrapping_add(incyy);
            }
            return;
        }

        // General affine ROZ path with active 16x16 tile cache.
        let mut cached_key = u32::MAX;
        let mut cached_tile_base = 0usize;
        let mut cached_mask_base = 0usize;

        for y in (clip.min_y as usize)..=(clip.max_y as usize) {
            let mut cx = row_sx;
            let mut cy = row_sy;
            let dst_row = y * width;

            for x in min_x..max_x_excl {
                if fl && !params.wrap && ((cx as i32) >> 16 | (cy as i32) >> 16) as u32 > 0x0FFF {
                    cx = cx.wrapping_add(incxx);
                    cy = cy.wrapping_add(incxy);
                    continue;
                }
                let xpos = (((cx >> 16) & size_mask).wrapping_add(params.left)) & 0x0FFF;
                let ypos = (((cy >> 16) & size_mask).wrapping_add(params.top)) & 0x0FFF;
                let tile_col = xpos >> 4;
                let tile_row = ypos >> 4;
                let key = (tile_row << 8) | tile_col;
                if key != cached_key {
                    cached_key = key;
                    let vram_idx = Self::map_tile_index(tile_col, tile_row) & vram_mask;
                    let raw = self.vram[vram_idx] & 0x3FFF;
                    let (mut tile, mut mask) = tile_cb(raw, which);
                    tile = if tile_pow2 { tile & tile_mask } else { tile % tile_count };
                    mask = if mask_pow2 { mask & mask_mask } else { mask % mask_count };
                    cached_tile_base = tile << 8;
                    cached_mask_base = mask << 5;
                }
                let fine_x = (xpos & 15) as usize;
                let fine_y = (ypos & 15) as usize;
                let m_byte = mask_rom[cached_mask_base + (fine_y << 1) + (fine_x >> 3)];
                if (m_byte & (0x80 >> (fine_x & 7))) != 0 {
                    let pen = gfx_rom[cached_tile_base + (fine_y << 4) + fine_x];
                    pen_buf[dst_row + x] = pal_base.wrapping_add(u16::from(pen));
                    pri_buf[dst_row + x] = prival;
                }
                cx = cx.wrapping_add(incxx);
                cy = cy.wrapping_add(incxy);
            }

            row_sx = row_sx.wrapping_add(incyx);
            row_sy = row_sy.wrapping_add(incyy);
        }
    }
}

impl Stateful for NamcoC169 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C169", 1, |io, _| {
            for w in &mut self.vram {
                w.state(io);
            }
            for c in &mut self.control {
                c.state(io);
            }
        });
    }
}
