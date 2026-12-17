//! Konami `052109` / `051962` 3-layer 64x32 scrolling tilemap generator.
//!
//! Hardware register layout, scroll modes, ROM readback, and IRQ/FIRQ/NMI
//! control are derived from audited MAME `mame0289` (`k052109.cpp`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::{GfxBank, KonamiPalette, KonamiSurface};

/// Decoded tile attributes returned by a board's `K052109` tile callback.
#[derive(Clone, Copy, Debug, Default)]
pub struct K052109Tile {
    /// Final tile index into the `GfxBank`.
    pub code: usize,
    /// Palette base color index (in units of 16 colors, i.e., color * 16 is added to pen).
    pub color: usize,
    /// Horizontal flip flag (masked internally by `tileflip_enable` bit 1).
    pub flip_x: bool,
    /// Optional per-tile priority category (`0` or `1`).
    pub category: u8,
}

/// Konami `052109` / `051962` 3-layer tilemap controller.
///
/// Manages 3 layers (`0` = FIX, `1` = A, `2` = B), 24 KiB of private RAM
/// (including X-Men's extra upper tile code RAM at `0x4000..0x5FFF`),
/// row/column/mixed scrolling, ROM readback via `rmrd_line`, and IRQ/FIRQ/NMI enables.
#[derive(Clone)]
pub struct K052109 {
    /// 24 KiB internal RAM (`0x0000..0x6000`).
    pub ram: Vec<u8>,
    /// 4 character ROM bank registers (`1d80` / `1f00`).
    pub charrombank: [u8; 4],
    /// Secondary ROM bank registers (`3d80` / `3f00`, used by Surprise Attack ROM test).
    pub charrombank_2: [u8; 4],
    /// `1e80` register (`bit 0` = screen flip, `bit 1` = flipX enable, `bit 2` = flipY enable).
    pub tileflip_enable: u8,
    /// `1c00` RAM address map & color attribute preservation (`bit 6`).
    pub addrmap: u8,
    /// `1c80` row/column scroll control.
    pub scrollctrl: u8,
    /// `1d00` interrupt control (`bit 0` = NMI, `bit 1` = FIRQ, `bit 2` = IRQ).
    pub irq_control: u8,
    /// `1e00` / `3e00` ROM readback subbank.
    pub romsubbank: u8,
    /// `RMRD` pin state (`true` = CPU reads char ROM instead of tilemap RAM).
    pub rmrd_line: bool,
    /// Set automatically when `0x4000..0x5FFF` is written (`xmen` extra video RAM).
    pub has_extra_video_ram: bool,
    /// Optional per-layer X scroll offsets (`default = [-96, -90, -90]` matching MAME).
    pub scrolldx: [i32; 3],
    /// Optional per-layer Y scroll offsets (`default = [0, 0, 0]`).
    pub scrolldy: [i32; 3],
}

impl Default for K052109 {
    fn default() -> Self {
        Self::new()
    }
}

impl K052109 {
    /// Layer 0: Fixed overlay (`FIX`).
    pub const LAYER_FIX: usize = 0;
    /// Layer 1: Scroll plane A.
    pub const LAYER_A: usize = 1;
    /// Layer 2: Scroll plane B.
    pub const LAYER_B: usize = 2;

    /// Creates a reset `K052109`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ram: vec![0; 0x6000],
            charrombank: [0; 4],
            charrombank_2: [0; 4],
            tileflip_enable: 0,
            addrmap: 0,
            scrollctrl: 0,
            irq_control: 0,
            romsubbank: 0,
            rmrd_line: false,
            has_extra_video_ram: false,
            scrolldx: [-96, -90, -90],
            scrolldy: [0, 0, 0],
        }
    }

    /// Resets registers and `RMRD` line while preserving configured scroll offsets.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.charrombank = [0; 4];
        self.charrombank_2 = [0; 4];
        self.tileflip_enable = 0;
        self.addrmap = 0;
        self.scrollctrl = 0;
        self.irq_control = 0;
        self.romsubbank = 0;
        self.rmrd_line = false;
        self.has_extra_video_ram = false;
    }

    /// Sets the `RMRD` pin state (`true` enables tile ROM readback).
    #[inline]
    pub fn set_rmrd(&mut self, state: bool) {
        self.rmrd_line = state;
    }

    /// Returns whether VBlank IRQ (`bit 2`), FIRQ (`bit 1`), or NMI (`bit 0`) is enabled.
    #[inline]
    #[must_use]
    pub const fn irq_enabled(&self) -> bool {
        (self.irq_control & 0x04) != 0
    }

    /// Returns whether FIRQ (`bit 1`) is enabled.
    #[inline]
    #[must_use]
    pub const fn firq_enabled(&self) -> bool {
        (self.irq_control & 0x02) != 0
    }

    /// Returns whether NMI (`bit 0`) is enabled.
    #[inline]
    #[must_use]
    pub const fn nmi_enabled(&self) -> bool {
        (self.irq_control & 0x01) != 0
    }

    /// Reads one byte from `K052109` address space (`0x0000..0x6000`).
    ///
    /// When `rmrd_line` is asserted, reads from `char_rom` using the board's tile callback.
    pub fn read<F>(&self, offset: usize, char_rom: &[u8], mut tile_cb: F) -> u8
    where
        F: FnMut(usize, u8, usize, u8) -> K052109Tile,
    {
        if !self.rmrd_line {
            return self.ram.get(offset).copied().unwrap_or(0);
        }
        if char_rom.is_empty() {
            return 0;
        }
        let mut code = (offset & 0x1FFF) >> 5;
        let color = self.romsubbank;
        let bank_idx = usize::from((color & 0x0C) >> 2);
        let bank = (self.charrombank[bank_idx] >> 2) | (self.charrombank_2[bank_idx] >> 2);

        if self.has_extra_video_ram {
            code |= usize::from(color) << 8;
        } else {
            let t = tile_cb(0, bank, code, color);
            code = t.code;
        }
        let addr = ((code << 5) + (offset & 0x1F)) & (char_rom.len() - 1);
        char_rom[addr]
    }

    /// Writes one byte to `K052109` address space (`0x0000..0x6000`).
    ///
    /// Returns `(clear_nmi, clear_firq, clear_irq)` edge signals from `0x1D00`.
    pub fn write(&mut self, offset: usize, data: u8) -> (bool, bool, bool) {
        if offset >= self.ram.len() {
            return (false, false, false);
        }
        if (offset & 0x1FFF) < 0x1800 {
            if offset >= 0x4000 {
                self.has_extra_video_ram = true;
            }
            self.ram[offset] = data;
            return (false, false, false);
        }

        self.ram[offset] = data;
        let mut clear = (false, false, false);
        match offset {
            0x1C00 => self.addrmap = data,
            0x1C80 => self.scrollctrl = data,
            0x1D00 => {
                let cleared = !data & self.irq_control;
                clear = ((cleared & 1) != 0, (cleared & 2) != 0, (cleared & 4) != 0);
                self.irq_control = data;
            }
            0x1D80 => {
                self.charrombank[0] = data & 0x0F;
                self.charrombank[1] = (data >> 4) & 0x0F;
            }
            0x1E00 | 0x3E00 => self.romsubbank = data,
            0x1E80 => self.tileflip_enable = data & 0x07,
            0x1F00 => {
                self.charrombank[2] = data & 0x0F;
                self.charrombank[3] = (data >> 4) & 0x0F;
            }
            0x3D80 => {
                self.charrombank_2[0] = data & 0x0F;
                self.charrombank_2[1] = (data >> 4) & 0x0F;
            }
            0x3F00 => {
                self.charrombank_2[2] = data & 0x0F;
                self.charrombank_2[3] = (data >> 4) & 0x0F;
            }
            _ => {}
        }
        clear
    }

    /// Renders tilemap `layer` (`0` = FIX, `1` = A, `2` = B) onto `surface`.
    ///
    /// - `opaque`: when `true`, pen `0` is drawn solid (typically for the backmost layer).
    /// - `category_filter`: `Some(cat)` draws only tiles whose callback `category == cat`.
    /// - `prio_val` / `prio_mask`: priority byte update `prio[i] = (prio[i] & prio_mask) | prio_val`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer<F>(
        &self,
        surface: &mut KonamiSurface,
        layer: usize,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        opaque: bool,
        category_filter: Option<u8>,
        prio_val: u8,
        prio_mask: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(usize, u8, usize, u8) -> K052109Tile,
    {
        if layer > 2 || gfx.count == 0 {
            return;
        }
        let cram_base = layer * 0x0800;
        let vram1_base = 0x2000 + layer * 0x0800;
        let vram2_base = 0x4000 + layer * 0x0800;
        let flip_screen = (self.tileflip_enable & 0x01) != 0;
        let allow_fx = (self.tileflip_enable & 0x02) != 0;
        let allow_fy = (self.tileflip_enable & 0x04) != 0;
        let preserve_color = (self.addrmap & 0x40) != 0;

        let scroll_dx = self.scrolldx[layer];
        let scroll_dy = self.scrolldy[layer];

        let (rows, cols, scroll_y_base, scroll_x_base) = if layer == 0 {
            (1usize, 1usize, 0usize, 0usize)
        } else {
            let tmap = layer - 1;
            let sc = (self.scrollctrl >> (tmap * 3)) & 7;
            let r = match sc & 3 {
                2 => 32,
                3 => 256,
                _ => 1,
            };
            let c = if (sc & 4) != 0 { 64 } else { 1 };
            let mask = if tmap != 0 { 0x2000 } else { 0 };
            (r, c, 0x1800 | mask, 0x1A00 | mask)
        };

        let w = surface.width as usize;
        let h = surface.height as usize;
        let w_i32 = w as i32;
        let origin_x = surface.origin_x;
        let origin_y = surface.origin_y;
        let has_colscroll = layer != 0 && cols != 1;

        // Precompute base scroll values for fast non-rowscroll/non-colscroll path.
        let base_scrollx = if layer == 0 {
            0
        } else {
            i32::from(self.ram[scroll_x_base]) + (i32::from(self.ram[scroll_x_base + 1]) << 8)
        };
        let base_scrolly = if layer == 0 { 0 } else { i32::from(self.ram[scroll_y_base + 12]) };

        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio_buf = &mut surface.prio;

        for sy in 0..h {
            let sy_i32 = sy as i32;
            // Virtual screen Y coordinate (MAME visible coordinates)
            let vy = if flip_screen { 255 - (sy_i32 + origin_y) } else { sy_i32 + origin_y };
            let row_scrollx = if layer == 0 || rows == 1 {
                base_scrollx
            } else {
                let offs_mask = if rows == 256 { 0xFF } else { 0xF8 };
                let line = (vy.wrapping_add(scroll_dy)) as usize & offs_mask;
                i32::from(self.ram[scroll_x_base + 2 * line])
                    + (i32::from(self.ram[scroll_x_base + 2 * line + 1]) << 8)
            };

            let row_start = sy * w;
            let dst_rgba = &mut fb_pixels[row_start..row_start + w];
            let dst_prio = &mut prio_buf[row_start..row_start + w];
            let fixed_map_y = (vy.wrapping_add(scroll_dy).wrapping_add(base_scrolly)) & 0xFF;

            let mut sx = 0usize;
            while sx < w {
                let sx_i32 = sx as i32;
                let vx =
                    if flip_screen { origin_x + w_i32 - 1 - sx_i32 } else { sx_i32 + origin_x };
                let map_x = (vx.wrapping_add(scroll_dx).wrapping_add(row_scrollx)) & 0x1FF;
                let tx = (map_x & 7) as usize;

                let (map_y, span) = if !has_colscroll {
                    let s = if flip_screen { (tx + 1).min(w - sx) } else { (8 - tx).min(w - sx) };
                    (fixed_map_y, s)
                } else {
                    let col_x = vx.wrapping_add(scroll_dx);
                    let col_fine = (col_x & 7) as usize;
                    let c_idx = ((col_x >> 3) & 0x3F) as usize;
                    let col_scrolly = i32::from(self.ram[scroll_y_base + c_idx]);
                    let my = (vy.wrapping_add(scroll_dy).wrapping_add(col_scrolly)) & 0xFF;
                    let s_tile = if flip_screen { tx + 1 } else { 8 - tx };
                    let s_col = if flip_screen { col_fine + 1 } else { 8 - col_fine };
                    (my, s_tile.min(s_col).min(w - sx))
                };

                let tile_col = (map_x >> 3) as usize;
                let tile_row = (map_y >> 3) as usize;
                let tile_idx = (tile_row << 6) | tile_col;

                let raw_code = usize::from(self.ram[vram1_base + tile_idx])
                    | (usize::from(self.ram[vram2_base + tile_idx]) << 8);
                let mut attr = self.ram[cram_base + tile_idx];
                let raw_bank = self.charrombank[usize::from((attr & 0x0C) >> 2)];
                if !preserve_color {
                    attr = (attr & 0xF3) | ((raw_bank & 0x03) << 2);
                }
                let bank = raw_bank >> 2;
                let attr_flipy = (attr & 0x02) != 0;

                let info = tile_cb(layer, bank, raw_code, attr);
                if let Some(want) = category_filter
                    && info.category != want
                {
                    sx += span;
                    continue;
                }

                let tile = gfx.tile(info.code);
                if tile.len() < 64 {
                    sx += span;
                    continue;
                }

                let fx = allow_fx && info.flip_x;
                let fy = allow_fy && attr_flipy;
                let ty = (map_y & 7) as usize;
                let py = if fy { 7 - ty } else { ty };
                let tile_line = &tile[py * 8..py * 8 + 8];
                let pal_base = info.color * 16;
                // Direction through tile_line as screen sx increments by +1:
                // forward when (flip_screen == fx), backward when (flip_screen != fx).
                let start_px = if fx { 7 - tx } else { tx };
                let step_forward = flip_screen == fx;

                let out_rgba = &mut dst_rgba[sx..sx + span];
                let out_prio = &mut dst_prio[sx..sx + span];

                if gfx.granularity <= 16
                    && let Some(pal16) = palette.bank16(pal_base)
                {
                    if step_forward {
                        let src = &tile_line[start_px..start_px + span];
                        if opaque {
                            for k in 0..span {
                                out_rgba[k] = pal16[usize::from(src[k]) & 0x0F];
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        } else {
                            for k in 0..span {
                                let pen = src[k];
                                if pen != 0 {
                                    out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                                    out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                                }
                            }
                        }
                    } else if opaque {
                        for k in 0..span {
                            let pen = tile_line[start_px - k];
                            out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                            out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                        }
                    } else {
                        for k in 0..span {
                            let pen = tile_line[start_px - k];
                            if pen != 0 {
                                out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        }
                    }
                } else {
                    for k in 0..span {
                        let px = if step_forward { start_px + k } else { start_px - k };
                        let pen = tile_line[px];
                        if pen != 0 || opaque {
                            out_rgba[k] = palette.get(pal_base + usize::from(pen));
                            out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                        }
                    }
                }
                sx += span;
            }
        }
    }
}

impl Stateful for K052109 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        io.bytes(&mut self.charrombank);
        io.bytes(&mut self.charrombank_2);
        self.tileflip_enable.state(io);
        self.addrmap.state(io);
        self.scrollctrl.state(io);
        self.irq_control.state(io);
        self.romsubbank.state(io);
        self.rmrd_line.state(io);
        self.has_extra_video_ram.state(io);
    }
}
