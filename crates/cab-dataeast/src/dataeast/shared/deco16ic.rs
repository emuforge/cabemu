//! Data East 16-bit dual playfield tilemap generator (IC 55 / 56 / 74 / 141).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `deco16ic.cpp`, `deco16ic.h`.

use cab_sched::Palette;
use forge_state::{StateIo, Stateful};

use super::gfx::{DecoScreen, DecodedGfx};

/// Playfield tile dimensions configured on a DECO 55/56/74/141 layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deco16Size {
    /// 32x32 tiles (`512x512` px in 16x16 mode, `256x256` px in 8x8 mode).
    Size32x32,
    /// 64x32 tiles (`1024x512` px in 16x16 mode, `512x256` px in 8x8 mode).
    Size64x32,
    /// 32x64 tiles (`512x1024` px in 16x16 mode, `256x512` px in 8x8 mode).
    Size32x64,
    /// 64x64 tiles (`1024x1024` px in 16x16 mode, `512x512` px in 8x8 mode).
    Size64x64,
}

impl Deco16Size {
    /// Width in tiles (`32` or `64`).
    #[inline]
    #[must_use]
    pub const fn cols(self) -> usize {
        match self {
            Self::Size32x32 | Self::Size32x64 => 32,
            Self::Size64x32 | Self::Size64x64 => 64,
        }
    }

    /// Height in tiles (`32` or `64`).
    #[inline]
    #[must_use]
    pub const fn rows(self) -> usize {
        match self {
            Self::Size32x32 | Self::Size64x32 => 32,
            Self::Size32x64 | Self::Size64x64 => 64,
        }
    }
}

/// Draw flags matching MAME's `TILEMAP_DRAW_*` conventions for DECO16 playfields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawFlags(pub u8);

impl DrawFlags {
    /// Draw opaque (including pen 0).
    pub const OPAQUE: Self = Self(1 << 0);
    /// Draw transparent (skip pen 0, or apply transmask layer 0).
    pub const TRANSPARENT: Self = Self(1 << 1);
    /// Draw layer 0 pixels only (when split transmask is configured, e.g. `cninja`).
    pub const LAYER0: Self = Self(1 << 2);
    /// Draw layer 1 pixels only (when split transmask is configured, e.g. `cninja`).
    pub const LAYER1: Self = Self(1 << 3);
}

/// Per-layer state of one playfield inside a [`Deco16Ic`].
#[derive(Clone, Debug)]
pub struct Deco16Layer {
    /// Playfield VRAM (`0x2000` 16-bit words).
    pub vram: Vec<u16>,
    /// Configured tilemap size.
    pub size: Deco16Size,
    /// Base palette bank offset (in 16-color banks).
    pub colour_bank: u32,
    /// Mask applied to the 4-bit tile palette code (`0x0F` default; `0x07` or `0x00` for 8bpp).
    pub colour_mask: u32,
    /// Horizontal scroll register.
    pub scrollx: u16,
    /// Vertical scroll register.
    pub scrolly: u16,
    /// Control byte 0 (bit 7 = enable, bits 6..3 = rowscroll style, bits 2..0 = colscroll style).
    pub control0: u8,
    /// Control byte 1 (bit 7 = 8x8 mode, bit 6 = rowscroll, bit 5 = colscroll, bit 1 = flipy, bit 0 = flipx).
    pub control1: u8,
    /// Raw 8-bit bank selector byte from control word 7.
    pub bankval: u8,
    /// Optional X scroll adjustment for 16x16 tiles (normal, flipped).
    pub scrolldx_16: (i32, i32),
    /// Optional X scroll adjustment for 8x8 tiles (normal, flipped).
    pub scrolldx_8: (i32, i32),
    /// Optional split transparency masks `(layer0_mask, layer1_mask)` indexed by 4bpp pen bit.
    /// When `None`, pen 0 is transparent and pens 1..15 are drawn.
    pub transmask: Option<(u16, u16)>,
}

impl Deco16Layer {
    fn new(size: Deco16Size, colour_bank: u32) -> Self {
        Self {
            vram: vec![0u16; 0x2000],
            size,
            colour_bank,
            colour_mask: 0x0F,
            scrollx: 0,
            scrolly: 0,
            control0: 0,
            control1: 0,
            bankval: 0,
            scrolldx_16: (0, 0),
            scrolldx_8: (0, 0),
            transmask: None,
        }
    }

    /// Resets layer registers (leaving VRAM zeroed).
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.scrollx = 0;
        self.scrolly = 0;
        self.control0 = 0;
        self.control1 = 0;
        self.bankval = 0;
    }

    /// Returns whether this playfield is enabled (`control0` bit 7).
    #[inline]
    #[must_use]
    pub const fn enabled(&self) -> bool {
        (self.control0 & 0x80) != 0
    }

    /// Returns whether 8x8 tile mode is active (`control1` bit 7).
    #[inline]
    #[must_use]
    pub const fn is_8x8(&self) -> bool {
        (self.control1 & 0x80) != 0
    }

    /// Forces the playfield enable bit (used by `cninjabl` bootlegs).
    pub fn set_enable(&mut self, enable: bool) {
        if enable {
            self.control0 |= 0x80;
        } else {
            self.control0 &= !0x80;
        }
    }

    /// Computes the VRAM word index for `(col, row)` in 16x16 (`scan_rows`) or 8x8 (linear) mode.
    #[inline]
    #[must_use]
    pub fn vram_index(&self, col: usize, row: usize, is_8x8: bool) -> usize {
        if is_8x8 {
            row * self.size.cols() + col
        } else {
            (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x20) << 5) + ((row & 0x20) << 6)
        }
    }

    /// The row scroll word that applies at tilemap line `src_y`: each stands for `2^style` lines,
    /// and styles past 8 have one for the whole map.
    #[inline]
    fn row_scroll_index(&self, src_y: usize) -> usize {
        src_y >> ((self.control0 >> 3) & 15)
    }

    /// The column scroll word that applies at tilemap column `src_x`: each stands for
    /// `8 * 2^style` pixels of the first 512.
    #[inline]
    fn column_scroll_index(&self, src_x: usize) -> usize {
        0x200 + ((src_x & 0x1FF) >> (3 + (self.control0 & 7)))
    }

    /// Resolves tile pixels, palette bank, and flip flags for tile cell `(col, row)`.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn resolve_tile<'a, F>(
        &self,
        col: usize,
        row: usize,
        is_8x8: bool,
        gfx: &'a DecodedGfx,
        bank_offset: u32,
        layer_idx: usize,
        tile_cb: &mut F,
    ) -> (&'a [u8], u32, bool, bool)
    where
        F: FnMut(&mut u32, &mut u32, usize, bool),
    {
        let vram_idx = self.vram_index(col, row, is_8x8);
        let raw = self.vram[vram_idx & 0x1FFF];
        let mut colour = u32::from((raw >> 12) & 0x0F);
        let mut fx = false;
        let mut fy = false;
        if (raw & 0x8000) != 0 {
            if (self.control1 & 0x01) != 0 {
                fx = true;
                colour &= 0x07;
            }
            if (self.control1 & 0x02) != 0 {
                fy = true;
                colour &= 0x07;
            }
        }
        let mut tile = u32::from(raw & 0x0FFF);
        tile_cb(&mut tile, &mut colour, layer_idx, is_8x8);
        let final_tile = (tile + bank_offset) as usize;
        let final_col = (colour & self.colour_mask) + self.colour_bank;
        (gfx.tile(final_tile), final_col, fx, fy)
    }
}

impl Stateful for Deco16Layer {
    fn state(&mut self, io: &mut StateIo) {
        self.vram.state(io);
        self.colour_bank.state(io);
        self.colour_mask.state(io);
        self.scrollx.state(io);
        self.scrolly.state(io);
        self.control0.state(io);
        self.control1.state(io);
        self.bankval.state(io);
    }
}

/// Emulated Data East IC 55 / 56 / 74 / 141 dual-playfield tilemap generator.
#[derive(Clone, Debug)]
pub struct Deco16Ic {
    /// Two playfield layers (`layers[0]` = PF1 / control1..2, `layers[1]` = PF2 / control3..4).
    pub layers: [Deco16Layer; 2],
    /// Eight 16-bit control registers (`control[0..8]`).
    pub control: [u16; 8],
}

impl Deco16Ic {
    /// Creates a new dual-playfield DECO16IC with configured sizes and palette banks.
    #[must_use]
    pub fn new(size0: Deco16Size, size1: Deco16Size, col_bank0: u32, col_bank1: u32) -> Self {
        Self {
            layers: [Deco16Layer::new(size0, col_bank0), Deco16Layer::new(size1, col_bank1)],
            control: [0; 8],
        }
    }

    /// Resets both playfields and all control registers.
    pub fn reset(&mut self) {
        self.layers[0].reset();
        self.layers[1].reset();
        self.control = [0; 8];
    }

    /// Returns whether global screen flip (`control[0]` bit 7) is active.
    #[inline]
    #[must_use]
    pub const fn flip_screen(&self) -> bool {
        (self.control[0] & 0x0080) != 0
    }

    /// Reads a 16-bit word from playfield `which` (`0` or `1`) VRAM.
    #[inline]
    #[must_use]
    pub fn vram_r(&self, which: usize, word_offset: usize) -> u16 {
        self.layers[which & 1].vram[word_offset & 0x1FFF]
    }

    /// Writes a 16-bit word to playfield `which` (`0` or `1`) VRAM with `mem_mask`.
    #[inline]
    pub fn vram_w(&mut self, which: usize, word_offset: usize, data: u16, mem_mask: u16) {
        let cell = &mut self.layers[which & 1].vram[word_offset & 0x1FFF];
        *cell = (*cell & !mem_mask) | (data & mem_mask);
    }

    /// Reads control register `word_offset` (`0..8`).
    #[inline]
    #[must_use]
    pub fn control_r(&self, word_offset: usize) -> u16 {
        self.control[word_offset & 7]
    }

    /// Writes control register `word_offset` (`0..8`) with `mem_mask`.
    pub fn control_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        let off = word_offset & 7;
        let combined = (self.control[off] & !mem_mask) | (data & mem_mask);
        self.control[off] = combined;
        match off {
            1 => self.layers[0].scrollx = combined,
            2 => self.layers[0].scrolly = combined,
            3 => self.layers[1].scrollx = combined,
            4 => self.layers[1].scrolly = combined,
            5 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.layers[0].control0 = (combined & 0xFF) as u8;
                }
                if (mem_mask & 0xFF00) != 0 {
                    self.layers[1].control0 = ((combined >> 8) & 0xFF) as u8;
                }
            }
            6 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.layers[0].control1 = (combined & 0xFF) as u8;
                }
                if (mem_mask & 0xFF00) != 0 {
                    self.layers[1].control1 = ((combined >> 8) & 0xFF) as u8;
                }
            }
            7 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.layers[0].bankval = (combined & 0xFF) as u8;
                }
                if (mem_mask & 0xFF00) != 0 {
                    self.layers[1].bankval = ((combined >> 8) & 0xFF) as u8;
                }
            }
            _ => {}
        }
    }

    /// Renders playfield `which` (`0` or `1`) onto `fb` using `palette`, writing `priority`
    /// (`pri[i] = (pri[i] & pmask) | priority`) for every drawn pixel.
    ///
    /// `y_offset` shifts screen Y to match MAME's visible cliprect top (typically `8` for 240-line DECO16 screens).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_playfield<F>(
        &self,
        which: usize,
        fb: &mut DecoScreen,
        palette: &Palette,
        gfx_8x8: &DecodedGfx,
        gfx_16x16: &DecodedGfx,
        rowscroll: Option<&[u16]>,
        bank_offset: u32,
        y_offset: i32,
        flags: DrawFlags,
        priority: u8,
        pmask: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(&mut u32, &mut u32, usize, bool),
    {
        let layer = &self.layers[which & 1];
        if !layer.enabled() {
            return;
        }
        let is_8x8 = layer.is_8x8();
        let gfx = if is_8x8 { gfx_8x8 } else { gfx_16x16 };
        if gfx.count == 0 {
            return;
        }

        let tile_shift = if is_8x8 { 3usize } else { 4usize };
        let tile_px = 1usize << tile_shift;
        let tile_mask = tile_px - 1;
        let cols_mask = layer.size.cols() - 1;
        let rows_mask = layer.size.rows() - 1;
        let map_w = layer.size.cols() * tile_px;
        let map_h = layer.size.rows() * tile_px;
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;

        let flip = self.flip_screen();
        let dx = if is_8x8 {
            if flip { layer.scrolldx_8.1 } else { layer.scrolldx_8.0 }
        } else if flip {
            layer.scrolldx_16.1
        } else {
            layer.scrolldx_16.0
        };

        let row_en = rowscroll.is_some() && (layer.control1 & 0x40) != 0;
        let col_en = rowscroll.is_some() && (layer.control1 & 0x20) != 0;
        let row_style = (layer.control0 >> 3) & 0x0F;
        let col_style = layer.control0 & 0x07;

        let row_count = match row_style {
            0 => 512usize,
            1 => 256,
            2 => 128,
            3 => 64,
            4 => 32,
            5 => 16,
            6 => 8,
            7 => 4,
            8 => 2,
            _ => 1,
        };
        let row_count_eff =
            if is_8x8 && !matches!(layer.size, Deco16Size::Size32x64 | Deco16Size::Size64x64) {
                (row_count >> 1).max(1)
            } else {
                row_count
            }
            .min(map_h);
        let row_div = (map_h / row_count_eff).max(1);
        let col_shift = 3usize + usize::from(col_style);
        let col_mask = if col_style >= 7 { 0 } else { (0x40usize >> col_style).saturating_sub(1) };

        let screen_w = fb.width() as usize;
        let screen_h = fb.height() as usize;
        let opaque = (flags.0 & DrawFlags::OPAQUE.0) != 0;
        let draw_l0 = (flags.0 & DrawFlags::LAYER0.0) != 0;
        let draw_l1 = (flags.0 & DrawFlags::LAYER1.0) != 0;
        let vis_mask: u16 = if opaque {
            0xFFFF
        } else if let Some((m0, m1)) = layer.transmask {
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
        let layer_idx = which & 1;
        let gfx_w = gfx.width;
        let fb_rgba = fb.fb.rgba_mut();
        let fb_pri = &mut fb.pri;

        for sy in 0..screen_h {
            let vy =
                if flip { (screen_h - 1 - sy) as i32 + y_offset } else { sy as i32 + y_offset };
            let src_y = (i32::from(layer.scrolly) + vy) as usize & h_mask;
            let row_off = if row_en {
                let rs = rowscroll.unwrap();
                let r_idx = (src_y / row_div) & (rs.len().saturating_sub(1));
                i32::from(rs[r_idx])
            } else {
                0
            };
            let base_x = i32::from(layer.scrollx) + row_off - dx;
            let row_start = sy * screen_w;
            let pri_row = &mut fb_pri[row_start..row_start + screen_w];
            let rgba_row = &mut fb_rgba[row_start * 4..(row_start + screen_w) * 4];

            let mut sx = 0usize;
            while sx < screen_w {
                let vx = if flip { (screen_w - 1 - sx) as i32 } else { sx as i32 };
                let src_x = (base_x + vx) as usize & w_mask;
                let span_fine = src_x & span_mask;
                let span = if flip {
                    (span_fine + 1).min(screen_w - sx)
                } else {
                    (span_size - span_fine).min(screen_w - sx)
                };

                let eff_y = if col_en {
                    let rs = rowscroll.unwrap();
                    let c_slot = ((src_x & 0x1FF) >> col_shift) & col_mask;
                    let c_idx = 0x200 + c_slot;
                    let col_off = if c_idx < rs.len() { i32::from(rs[c_idx]) } else { 0 };
                    src_y.wrapping_add(col_off as usize) & h_mask
                } else {
                    src_y
                };

                let col = (src_x >> tile_shift) & cols_mask;
                let row = (eff_y >> tile_shift) & rows_mask;
                let (pixels, col_bank, fx, fy) =
                    layer.resolve_tile(col, row, is_8x8, gfx, bank_offset, layer_idx, &mut tile_cb);

                if !pixels.is_empty() {
                    let fine_y = eff_y & tile_mask;
                    let py = if fy { tile_mask - fine_y } else { fine_y };
                    let tile_row = &pixels[py * gfx_w..py * gfx_w + tile_px];
                    let fine_x0 = src_x & tile_mask;
                    let px0 = if fx { tile_mask - fine_x0 } else { fine_x0 };
                    let step_rev = flip ^ fx;
                    let pal_base = (col_bank << 4) as usize;

                    if vis_mask == 0xFFFF {
                        for k in 0..span {
                            let px = if step_rev { px0 - k } else { px0 + k };
                            let pen = tile_row[px];
                            let rgba = palette.get(pal_base | usize::from(pen));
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
                                let rgba = palette.get(pal_base | usize::from(pen));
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
                                let rgba = palette.get(pal_base | usize::from(pen));
                                let dst_x = sx + k;
                                pri_row[dst_x] = (pri_row[dst_x] & pmask) | priority;
                                let off = dst_x * 4;
                                rgba_row[off..off + 4].copy_from_slice(&rgba);
                            }
                        }
                    }
                } else if (vis_mask & 1) != 0 {
                    let rgba = palette.get((col_bank << 4) as usize);
                    for k in 0..span {
                        let dst_x = sx + k;
                        pri_row[dst_x] = (pri_row[dst_x] & pmask) | priority;
                        let off = dst_x * 4;
                        rgba_row[off..off + 4].copy_from_slice(&rgba);
                    }
                }
                sx += span;
            }
        }
    }

    /// Combines playfields 0 (low 4 bits) and 1 (high 4 bits) into an 8bpp layer (used by
    /// `boogwing`, `nitrobal`, `robocop2`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_combine_12<F, M>(
        &self,
        fb: &mut DecoScreen,
        palette: &Palette,
        gfx_16x16: &DecodedGfx,
        rowscroll: Option<&[u16]>,
        bank0: u32,
        bank1: u32,
        y_offset: i32,
        opaque: bool,
        priority: u8,
        pmask: u8,
        mut tile_cb: F,
        mut mix_cb: M,
    ) where
        F: FnMut(&mut u32, &mut u32, usize, bool),
        M: FnMut(u16, u16) -> u16,
    {
        let layer0 = &self.layers[0];
        let layer1 = &self.layers[1];
        if !layer0.enabled() || gfx_16x16.count == 0 {
            return;
        }
        let cols0_mask = layer0.size.cols() - 1;
        let rows0_mask = layer0.size.rows() - 1;
        let cols1_mask = layer1.size.cols() - 1;
        let rows1_mask = layer1.size.rows() - 1;
        let map_w = layer0.size.cols() * 16;
        let map_h = layer0.size.rows() * 16;
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;
        let flip = self.flip_screen();
        let row_en = rowscroll.is_some() && (layer0.control1 & 0x40) != 0;
        let col_en = rowscroll.is_some() && (layer0.control1 & 0x20) != 0;
        let row_shift = usize::from((layer0.control0 >> 3) & 0x0F);
        let col_shift = 3usize + usize::from(layer0.control0 & 0x07);

        let screen_w = fb.width() as usize;
        let screen_h = fb.height() as usize;
        let span_size = if col_en { 8usize } else { 16usize };
        let span_mask = span_size - 1;
        let gfx_w = gfx_16x16.width;
        let fb_rgba = fb.fb.rgba_mut();
        let fb_pri = &mut fb.pri;

        for sy in 0..screen_h {
            let vy =
                if flip { (screen_h - 1 - sy) as i32 + y_offset } else { sy as i32 + y_offset };
            let src_y = (i32::from(layer0.scrolly) + vy) as usize & h_mask;
            let row_off = if row_en {
                let rs = rowscroll.unwrap();
                let r_idx = (src_y >> row_shift) & (rs.len().saturating_sub(1));
                i32::from(rs[r_idx])
            } else {
                0
            };
            let base_x = i32::from(layer0.scrollx) + row_off;
            let row_start = sy * screen_w;
            let pri_row = &mut fb_pri[row_start..row_start + screen_w];
            let rgba_row = &mut fb_rgba[row_start * 4..(row_start + screen_w) * 4];

            let mut sx = 0usize;
            while sx < screen_w {
                let vx = if flip { (screen_w - 1 - sx) as i32 } else { sx as i32 };
                let src_x = (base_x + vx) as usize & w_mask;
                let span_fine = src_x & span_mask;
                let span = if flip {
                    (span_fine + 1).min(screen_w - sx)
                } else {
                    (span_size - span_fine).min(screen_w - sx)
                };

                let eff_y = if col_en {
                    let rs = rowscroll.unwrap();
                    let c_idx = 0x200 + ((src_x & 0x1FF) >> col_shift);
                    let col_off = if c_idx < rs.len() { i32::from(rs[c_idx]) } else { 0 };
                    src_y.wrapping_add(col_off as usize) & h_mask
                } else {
                    src_y
                };

                let (pix0, col0, fx0, fy0) = layer0.resolve_tile(
                    (src_x >> 4) & cols0_mask,
                    (eff_y >> 4) & rows0_mask,
                    false,
                    gfx_16x16,
                    bank0,
                    0,
                    &mut tile_cb,
                );
                let (pix1, col1, fx1, fy1) = layer1.resolve_tile(
                    (src_x >> 4) & cols1_mask,
                    (eff_y >> 4) & rows1_mask,
                    false,
                    gfx_16x16,
                    bank1,
                    1,
                    &mut tile_cb,
                );

                let fine_x0 = src_x & 15;
                let fine_y = eff_y & 15;
                let py0 = if fy0 { 15 - fine_y } else { fine_y };
                let py1 = if fy1 { 15 - fine_y } else { fine_y };
                let px0_start = if fx0 { 15 - fine_x0 } else { fine_x0 };
                let px1_start = if fx1 { 15 - fine_x0 } else { fine_x0 };
                let rev0 = flip ^ fx0;
                let rev1 = flip ^ fx1;
                let row0 =
                    if pix0.is_empty() { None } else { Some(&pix0[py0 * gfx_w..py0 * gfx_w + 16]) };
                let row1 =
                    if pix1.is_empty() { None } else { Some(&pix1[py1 * gfx_w..py1 * gfx_w + 16]) };
                let base0 = (col0 << 4) as u16;
                let base1 = (col1 << 4) as u16;

                for k in 0..span {
                    let pen0 =
                        row0.map_or(0, |r| r[if rev0 { px0_start - k } else { px0_start + k }]);
                    let pen1 =
                        row1.map_or(0, |r| r[if rev1 { px1_start - k } else { px1_start + k }]);
                    if opaque || pen0 != 0 || pen1 != 0 {
                        let pal_idx =
                            usize::from(mix_cb(base0 | u16::from(pen0), base1 | u16::from(pen1)));
                        let rgba = palette.get(pal_idx);
                        let dst_x = sx + k;
                        pri_row[dst_x] = (pri_row[dst_x] & pmask) | priority;
                        let off = dst_x * 4;
                        rgba_row[off..off + 4].copy_from_slice(&rgba);
                    }
                }
                sx += span;
            }
        }
    }
}

/// Where a playfield's pixels go on one line, for [`Deco16Ic::draw_line`]: palette indices and, per
/// pixel, the bits of the layers drawn there.
pub struct DecoLine<'a> {
    /// Palette index of each pixel.
    pub pens: &'a mut [u16],
    /// Priority bits of each pixel.
    pub pri: &'a mut [u8],
}

/// How a playfield draws a line, beside what its registers say.
#[derive(Clone, Copy)]
pub struct DecoLineStyle<'a> {
    /// The 8x8 tiles.
    pub gfx_8x8: &'a DecodedGfx,
    /// The 16x16 tiles.
    pub gfx_16x16: &'a DecodedGfx,
    /// Row scroll words, then from `0x200` column scroll words.
    pub scroll: &'a [u16],
    /// Added to each tile number.
    pub bank: u32,
    /// Bits of a pixel below the colour number (4, or 8 for 8bpp tiles).
    pub depth: u32,
    /// Added to each palette index of the 8x8 tiles and of the 16x16 tiles.
    pub base: (u16, u16),
    /// Or-ed into the priority of each pixel drawn.
    pub priority: u8,
    /// Draw pen 0 too.
    pub opaque: bool,
}

impl Deco16Ic {
    /// Draws line `y` of playfield `which` (a raster line, unflipped), skipping pen 0 unless the
    /// style is opaque, as
    /// `tilemap_1_draw` and `tilemap_2_draw` do. `tile_cb` changes a tile's number and colour.
    pub fn draw_line<F>(
        &self,
        which: usize,
        y: i32,
        style: &DecoLineStyle<'_>,
        out: DecoLine<'_>,
        mut tile_cb: F,
    ) where
        F: FnMut(&mut u32, &mut u32),
    {
        let layer = &self.layers[which & 1];
        let small = layer.is_8x8();
        let (gfx, shift, base) = if small {
            (style.gfx_8x8, 3usize, style.base.0)
        } else {
            (style.gfx_16x16, 4, style.base.1)
        };
        if !layer.enabled() || gfx.count == 0 {
            return;
        }
        let size = 1usize << shift;
        let w_mask = (layer.size.cols() << shift) - 1;
        let h_mask = (layer.size.rows() << shift) - 1;
        let src_y = (i32::from(layer.scrolly) + y) as usize & h_mask;
        let mut src_x = usize::from(layer.scrollx);
        if layer.control1 & 0x40 != 0 {
            src_x += usize::from(style.scroll[layer.row_scroll_index(src_y)]);
        }
        let columns = layer.control1 & 0x20 != 0;
        let span = if columns { 8 } else { size };
        let flips = layer.control1 & 3;
        let width = out.pens.len().min(out.pri.len());
        let (pens, pri) = (&mut out.pens[..width], &mut out.pri[..width]);
        let mut x = 0;
        while x < width {
            src_x &= w_mask;
            let run = (span - (src_x & (span - 1))).min(width - x);
            let row = if columns {
                src_y + usize::from(style.scroll[layer.column_scroll_index(src_x)])
            } else {
                src_y
            } & h_mask;
            let raw = layer.vram[layer.vram_index(src_x >> shift, row >> shift, small) & 0x1FFF];
            let mut colour = u32::from(raw >> 12);
            let (mut fx, mut fy) = (0, 0);
            if raw & 0x8000 != 0 && flips != 0 {
                colour &= 7;
                fx = if flips & 1 != 0 { size - 1 } else { 0 };
                fy = if flips & 2 != 0 { size - 1 } else { 0 };
            }
            let mut tile = u32::from(raw & 0x0FFF);
            tile_cb(&mut tile, &mut colour);
            let pixels = gfx.tile((tile + style.bank) as usize);
            let line = ((row & (size - 1)) ^ fy) << shift;
            let pixels = &pixels[line..line + size];
            if style.opaque || !row_is_empty(pixels) {
                let hi = base
                    + (((colour & layer.colour_mask) + layer.colour_bank) << style.depth) as u16;
                let (pens, pri) = (&mut pens[x..x + run], &mut pri[x..x + run]);
                let first = src_x & (size - 1);
                if fx == 0 {
                    let pixels = &pixels[first..first + run];
                    for ((d, p), &pen) in pens.iter_mut().zip(pri).zip(pixels) {
                        let on = pen != 0 || style.opaque;
                        *d = if on { hi + u16::from(pen) } else { *d };
                        *p |= if on { style.priority } else { 0 };
                    }
                } else {
                    let pixels = &pixels[size - first - run..size - first];
                    for ((d, p), &pen) in pens.iter_mut().zip(pri).zip(pixels.iter().rev()) {
                        let on = pen != 0 || style.opaque;
                        *d = if on { hi + u16::from(pen) } else { *d };
                        *p |= if on { style.priority } else { 0 };
                    }
                }
            }
            x += run;
            src_x += run;
        }
    }

    /// Draws line `y` of both playfields joined as one of 8 bits a pixel, scrolled as playfield 0, as
    /// `tilemap_12_combine_draw` does. `mix` makes the palette index of the two playfields'
    /// own; a pixel is drawn where either has a pen other than 0.
    pub fn draw_joined_line<M>(
        &self,
        y: i32,
        style: &DecoLineStyle<'_>,
        banks: (u32, u32),
        out: DecoLine<'_>,
        mix: M,
    ) where
        M: Fn(u16, u16) -> u16,
    {
        let layer = &self.layers[0];
        let gfx = style.gfx_16x16;
        if !layer.enabled() || gfx.count == 0 {
            return;
        }
        let w_mask = layer.size.cols() * 16 - 1;
        let h_mask = layer.size.rows() * 16 - 1;
        let src_y = (i32::from(layer.scrolly) + y) as usize & h_mask;
        let mut src_x = usize::from(layer.scrollx);
        if layer.control1 & 0x40 != 0 {
            src_x += usize::from(style.scroll[layer.row_scroll_index(src_y)]);
        }
        let columns = layer.control1 & 0x20 != 0;
        let span = if columns { 8 } else { 16 };
        let width = out.pens.len().min(out.pri.len());
        let mut x = 0;
        while x < width {
            src_x &= w_mask;
            let run = (span - (src_x & (span - 1))).min(width - x);
            let row = if columns {
                src_y + usize::from(style.scroll[layer.column_scroll_index(src_x)])
            } else {
                src_y
            } & h_mask;
            let resolve = |l: &Deco16Layer, bank: u32| {
                let at = l.vram_index(src_x >> 4, (row >> 4) & (l.size.rows() - 1), false);
                let raw = l.vram[at & 0x1FFF];
                let mut colour = u32::from(raw >> 12);
                let (mut fx, mut fy) = (0, 0);
                if raw & 0x8000 != 0 && l.control1 & 3 != 0 {
                    colour &= 7;
                    fx = if l.control1 & 1 != 0 { 15 } else { 0 };
                    fy = if l.control1 & 2 != 0 { 15 } else { 0 };
                }
                let pixels = gfx.tile((u32::from(raw & 0x0FFF) + bank) as usize);
                let line = ((row & 15) ^ fy) * 16;
                let hi = style.base.1 + (((colour & l.colour_mask) + l.colour_bank) << 4) as u16;
                (&pixels[line..line + 16], fx, hi)
            };
            let (a, a_flip, a_hi) = resolve(layer, banks.0);
            let (b, b_flip, b_hi) = resolve(&self.layers[1], banks.1);
            if !(row_is_empty(a) && row_is_empty(b)) {
                let first = src_x & 15;
                for k in 0..run {
                    let (p, q) = (a[(first + k) ^ a_flip], b[(first + k) ^ b_flip]);
                    if p | q != 0 {
                        out.pens[x + k] = mix(a_hi + u16::from(p), b_hi + u16::from(q));
                        out.pri[x + k] |= style.priority;
                    }
                }
            }
            x += run;
            src_x += run;
        }
    }
}

/// Whether every pixel of a tile's row (8 or 16 bytes) is pen 0.
#[inline(always)]
fn row_is_empty(row: &[u8]) -> bool {
    row.as_chunks::<8>().0.iter().all(|c| u64::from_ne_bytes(*c) == 0)
}

impl Stateful for Deco16Ic {
    fn state(&mut self, io: &mut StateIo) {
        self.layers[0].state(io);
        self.layers[1].state(io);
        self.control.state(io);
    }
}
