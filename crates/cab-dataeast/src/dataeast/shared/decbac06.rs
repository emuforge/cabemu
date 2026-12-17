//! Data East BAC06 playfield tilemap generator (`decbac06`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `decbac06.cpp`, `decbac06.h`.

use cab_sched::Palette;
use forge_state::{StateIo, Stateful};

use super::deco16ic::DrawFlags;
use super::gfx::{DecoScreen, DecodedGfx};

/// Emulated Data East BAC06 tilemap generator used on `dec0`, `dec8`, `stadhero`, `actfancr`,
/// `madmotor`, `pcktgal`, and `thedeep`.
#[derive(Clone, Debug)]
pub struct DecoBac06 {
    /// Playfield VRAM (`0x2000` 16-bit words; `0x1000` per bank for `stadhero`).
    pub vram: Vec<u16>,
    /// Rowscroll RAM (`0x1000` 16-bit words).
    pub rowscroll: Vec<u16>,
    /// Columnscroll RAM (`0x1000` 16-bit words).
    pub colscroll: Vec<u16>,
    /// Control registers (`0..4`).
    pub ctrlreg: [u16; 4],
    /// Scroll registers (`0..8`: `0=scrollx`, `1=scrolly`, `2=col_shift`, `3=row_shift`).
    pub scrollreg: [u16; 8],
    /// Active VRAM bank (`0` or `1`, used by `stadhero`).
    pub rambank: u8,
    /// Global flip screen state.
    pub flip_screen: bool,
    /// Tilemap width multiplier shift (`0`, `1`, or `2`).
    pub wide: u8,
    /// Whether this chip supports 8x8 tile mode.
    pub supports_8x8: bool,
    /// Whether this chip supports 16x16 tile mode.
    pub supports_16x16: bool,
    /// Whether this chip supports row/column scroll.
    pub supports_rc_scroll: bool,
    /// Workaround flag for `thedeep` column-major X-flip polarity.
    pub thedeep_kludge: bool,
    /// Optional split transparency masks `(layer0_mask, layer1_mask)`.
    pub transmask: Option<(u16, u16)>,
}

impl Default for DecoBac06 {
    fn default() -> Self {
        Self::new()
    }
}

impl DecoBac06 {
    /// Creates a new BAC06 tilemap chip with standard DEC0 configuration.
    #[must_use]
    pub fn new() -> Self {
        Self {
            vram: vec![0u16; 0x2000],
            rowscroll: vec![0u16; 0x1000],
            colscroll: vec![0u16; 0x1000],
            ctrlreg: [0; 4],
            scrollreg: [0; 8],
            rambank: 0,
            flip_screen: false,
            wide: 0,
            supports_8x8: true,
            supports_16x16: true,
            supports_rc_scroll: true,
            thedeep_kludge: false,
            transmask: None,
        }
    }

    /// Resets RAM and registers to zero while preserving hardware configuration flags.
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.rowscroll.fill(0);
        self.colscroll.fill(0);
        self.ctrlreg = [0; 4];
        self.scrollreg = [0; 8];
        self.rambank = 0;
        self.flip_screen = false;
    }

    /// Reads control register `offset & 3`.
    #[inline]
    #[must_use]
    pub fn ctrlreg_r(&self, offset: usize) -> u16 {
        self.ctrlreg[offset & 3]
    }

    /// Writes control register `offset & 3` with `mem_mask`.
    pub fn ctrlreg_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let off = offset & 3;
        self.ctrlreg[off] = (self.ctrlreg[off] & !mem_mask) | (data & mem_mask);
        if off == 2 {
            self.rambank = (self.ctrlreg[2] & 1) as u8;
        }
    }

    /// Reads scroll register `offset & 7`.
    #[inline]
    #[must_use]
    pub fn scrollreg_r(&self, offset: usize) -> u16 {
        self.scrollreg[offset & 7]
    }

    /// Writes scroll register `offset & 7` with `mem_mask`.
    #[inline]
    pub fn scrollreg_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let off = offset & 7;
        self.scrollreg[off] = (self.scrollreg[off] & !mem_mask) | (data & mem_mask);
    }

    /// Reads VRAM word at `offset` (accounting for `rambank`).
    #[inline]
    #[must_use]
    pub fn vram_r(&self, offset: usize) -> u16 {
        let idx = (offset & 0x0FFF) + if (self.rambank & 1) != 0 { 0x1000 } else { 0 };
        self.vram[idx]
    }

    /// Writes VRAM word at `offset` with `mem_mask`.
    #[inline]
    pub fn vram_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let idx = (offset & 0x0FFF) + if (self.rambank & 1) != 0 { 0x1000 } else { 0 };
        self.vram[idx] = (self.vram[idx] & !mem_mask) | (data & mem_mask);
    }

    /// Reads rowscroll word at `offset`.
    #[inline]
    #[must_use]
    pub fn rowscroll_r(&self, offset: usize) -> u16 {
        self.rowscroll[offset & 0x0FFF]
    }

    /// Writes rowscroll word at `offset` with `mem_mask`.
    #[inline]
    pub fn rowscroll_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let idx = offset & 0x0FFF;
        self.rowscroll[idx] = (self.rowscroll[idx] & !mem_mask) | (data & mem_mask);
    }

    /// Reads columnscroll word at `offset`.
    #[inline]
    #[must_use]
    pub fn colscroll_r(&self, offset: usize) -> u16 {
        self.colscroll[offset & 0x0FFF]
    }

    /// Writes columnscroll word at `offset` with `mem_mask`.
    #[inline]
    pub fn colscroll_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let idx = offset & 0x0FFF;
        self.colscroll[idx] = (self.colscroll[idx] & !mem_mask) | (data & mem_mask);
    }

    /// Returns whether 8x8 tile mode is currently active.
    #[inline]
    #[must_use]
    pub const fn is_8x8(&self) -> bool {
        if (self.ctrlreg[0] & 1) != 0 {
            self.supports_8x8
        } else {
            !self.supports_16x16 && self.supports_8x8
        }
    }

    /// Draws this BAC06 playfield onto `fb`.
    ///
    /// - `col_base`: base palette entry offset (e.g. `0x000`, `0x100`, `0x200`).
    /// - `y_clip_top`: visible screen top offset (normally `8` for 256x240 DEC0/DEC8 screens).
    /// - `tile_cb`: adjusts `(tile_code, colour_bank, flip_x)` per tile.
    #[allow(clippy::too_many_arguments)]
    pub fn draw<F>(
        &self,
        fb: &mut DecoScreen,
        palette: &Palette,
        gfx_8x8: &DecodedGfx,
        gfx_16x16: &DecodedGfx,
        col_base: usize,
        y_clip_top: i32,
        flags: DrawFlags,
        priority: u8,
        pmask: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(&mut u32, &mut u32, &mut bool),
    {
        let mut shape = (self.ctrlreg[3] & 3) as usize;
        if shape == 3 {
            shape = 1;
        }
        self.draw_inner(
            fb,
            palette,
            gfx_8x8,
            gfx_16x16,
            self.is_8x8(),
            shape,
            true,
            col_base,
            y_clip_top,
            flags,
            priority,
            pmask,
            &mut tile_cb,
        );
    }

    /// Fixed-shape draw without scroll registers (used by `pcktgal` bootlegs).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bootleg<F>(
        &self,
        fb: &mut DecoScreen,
        palette: &Palette,
        gfx_8x8: &DecodedGfx,
        gfx_16x16: &DecodedGfx,
        is_16x16: bool,
        shape: usize,
        col_base: usize,
        y_clip_top: i32,
        flags: DrawFlags,
        priority: u8,
        pmask: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(&mut u32, &mut u32, &mut bool),
    {
        self.draw_inner(
            fb,
            palette,
            gfx_8x8,
            gfx_16x16,
            !is_16x16,
            shape.min(2),
            false,
            col_base,
            y_clip_top,
            flags,
            priority,
            pmask,
            &mut tile_cb,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_inner<F>(
        &self,
        fb: &mut DecoScreen,
        palette: &Palette,
        gfx_8x8: &DecodedGfx,
        gfx_16x16: &DecodedGfx,
        is_8x8: bool,
        shape: usize,
        use_regs: bool,
        col_base: usize,
        y_clip_top: i32,
        flags: DrawFlags,
        priority: u8,
        pmask: u8,
        tile_cb: &mut F,
    ) where
        F: FnMut(&mut u32, &mut u32, &mut bool),
    {
        let gfx = if is_8x8 { gfx_8x8 } else { gfx_16x16 };
        if gfx.count == 0 {
            return;
        }
        let wide = self.wide.min(2) as usize;
        let (num_cols, num_rows) = if is_8x8 {
            match shape {
                0 => (128usize, 32usize),
                1 => (64, 64),
                _ => (32, 128),
            }
        } else {
            match shape {
                0 => (64usize << wide, 16usize),
                1 => (32usize << wide, 32usize),
                _ => (16usize << wide, 64usize),
            }
        };
        let tile_px = if is_8x8 { 8usize } else { 16usize };
        let tile_shift = if is_8x8 { 3usize } else { 4usize };
        let tile_mask = tile_px - 1;
        let map_w = num_cols * tile_px;
        let map_h = num_rows * tile_px;
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;

        let row_major = !use_regs || (self.ctrlreg[0] & 2) != 0;
        let scrollx: i32 = if use_regs {
            if !row_major {
                -i32::from(self.scrollreg[0]) - 0x100
            } else {
                i32::from(self.scrollreg[0])
            }
        } else {
            0
        };
        let scrolly: i32 = if use_regs { i32::from(self.scrollreg[1]) } else { 0 };
        let row_en = use_regs && self.supports_rc_scroll && (self.ctrlreg[0] & 4) != 0;
        let col_en = use_regs && self.supports_rc_scroll && (self.ctrlreg[0] & 8) != 0;
        let col_shift = usize::from(self.scrollreg[2] & 0x0F);
        let row_shift = usize::from(self.scrollreg[3] & 0x0F);

        let screen_w = fb.width() as usize;
        let screen_h = fb.height() as usize;
        let opaque = (flags.0 & DrawFlags::OPAQUE.0) != 0;
        let draw_l0 = (flags.0 & DrawFlags::LAYER0.0) != 0;
        let draw_l1 = (flags.0 & DrawFlags::LAYER1.0) != 0;
        let bank_off = if (self.rambank & 1) != 0 { 0x1000usize } else { 0 };

        let vis_mask: u16 = if opaque {
            0xFFFF
        } else if let Some((m0, m1)) = self.transmask {
            let m = if draw_l0 && !draw_l1 {
                m0
            } else if draw_l1 && !draw_l0 {
                m1
            } else {
                m0 & m1
            };
            !m
        } else {
            0xFFFE
        };
        if vis_mask == 0 {
            return;
        }

        let span_size = if col_en { 8usize } else { tile_px };
        let span_mask = span_size - 1;
        let flip = self.flip_screen;
        let fb_rgba = fb.fb.rgba_mut();
        let fb_pri = &mut fb.pri;

        let base_sy =
            if flip { (map_h as i32 - 256) - scrolly + y_clip_top } else { scrolly + y_clip_top };

        for sy in 0..screen_h {
            let src_y_raw = base_sy + sy as i32;
            let row_off = if row_en {
                let r_idx = ((src_y_raw as usize) >> row_shift) & (0x1FF >> row_shift);
                i32::from(self.rowscroll[r_idx & 0x0FFF])
            } else {
                0
            };
            let mut src_x_raw = scrollx + row_off;
            if flip {
                src_x_raw = (map_w as i32 - 256) - src_x_raw;
            }

            let row_start = sy * screen_w;
            let pri_row = &mut fb_pri[row_start..row_start + screen_w];
            let rgba_row = &mut fb_rgba[row_start * 4..(row_start + screen_w) * 4];

            let mut sx = 0usize;
            while sx < screen_w {
                let cur_x = src_x_raw + sx as i32;
                let eff_x = cur_x as usize & w_mask;
                let map_x = if flip { w_mask - eff_x } else { eff_x };
                let span_fine = map_x & span_mask;
                let span = if flip {
                    (span_fine + 1).min(screen_w - sx)
                } else {
                    (span_size - span_fine).min(screen_w - sx)
                };

                let col_off = if col_en {
                    let c_idx = (((cur_x as usize) >> 3) >> col_shift) & (0x3F >> col_shift);
                    i32::from(self.colscroll[c_idx & 0x0FFF])
                } else {
                    0
                };

                let eff_y = (src_y_raw + col_off) as usize & h_mask;
                let map_y = if flip { h_mask - eff_y } else { eff_y };

                let col = map_x >> tile_shift;
                let row = map_y >> tile_shift;
                let tile_idx = if is_8x8 {
                    match shape {
                        0 => (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x60) << 5),
                        1 => {
                            (col & 0x1F)
                                + ((row & 0x1F) << 5)
                                + ((row & 0x20) << 5)
                                + ((col & 0x20) << 6)
                        }
                        _ => (col & 0x1F) + ((row & 0x7F) << 5),
                    }
                } else {
                    match shape {
                        0 => {
                            if !row_major {
                                let col_mask = num_cols - 1;
                                (row & 0x0F) + ((col_mask - (col & col_mask)) << 4)
                            } else {
                                (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x1F0) << 4)
                            }
                        }
                        1 => (col & 0x0F) + ((row & 0x1F) << 4) + ((col & 0xF0) << 5),
                        _ => (col & 0x0F) + ((row & 0x3F) << 4) + ((col & 0x70) << 6),
                    }
                };

                let raw = self.vram[((tile_idx & 0x0FFF) + bank_off) & 0x1FFF];
                let mut tile = u32::from(raw & 0x0FFF);
                let mut colour = u32::from(raw >> 12);
                let mut fx = if is_8x8 { !row_major } else { !(row_major ^ self.thedeep_kludge) };
                tile_cb(&mut tile, &mut colour, &mut fx);

                let py = map_y & tile_mask;
                let pixels = gfx.tile(tile as usize);
                let tile_row = &pixels[py * tile_px..py * tile_px + tile_px];
                let fine_x0 = map_x & tile_mask;
                let px0 = if fx { tile_mask - fine_x0 } else { fine_x0 };
                let step_rev = flip ^ fx;
                let pal_base = col_base + ((colour as usize) << 4);

                if vis_mask == 0xFFFF {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_row[px];
                        let rgba = palette.get(pal_base + usize::from(pen));
                        let dst_x = sx + k;
                        pri_row[dst_x] = (pri_row[dst_x] & pmask) | priority;
                        let off = dst_x * 4;
                        rgba_row[off..off + 4].copy_from_slice(&rgba);
                    }
                } else if vis_mask == 0xFFFE {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_row[px];
                        if pen != 0 {
                            let rgba = palette.get(pal_base + usize::from(pen));
                            let dst_x = sx + k;
                            pri_row[dst_x] = (pri_row[dst_x] & pmask) | priority;
                            let off = dst_x * 4;
                            rgba_row[off..off + 4].copy_from_slice(&rgba);
                        }
                    }
                } else {
                    for k in 0..span {
                        let px = if step_rev { px0 - k } else { px0 + k };
                        let pen = tile_row[px];
                        if (vis_mask & (1u16 << (pen & 0xF))) != 0 {
                            let rgba = palette.get(pal_base + usize::from(pen));
                            let dst_x = sx + k;
                            pri_row[dst_x] = (pri_row[dst_x] & pmask) | priority;
                            let off = dst_x * 4;
                            rgba_row[off..off + 4].copy_from_slice(&rgba);
                        }
                    }
                }
                sx += span;
            }
        }
    }
}

impl Stateful for DecoBac06 {
    fn state(&mut self, io: &mut StateIo) {
        self.vram.state(io);
        self.rowscroll.state(io);
        self.colscroll.state(io);
        self.ctrlreg.state(io);
        self.scrollreg.state(io);
        self.rambank.state(io);
        self.flip_screen.state(io);
    }
}
