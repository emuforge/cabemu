//! Konami `053246` / `053247` / `055673` 256-sprite generator with Z-sorting,
//! zoom, mirror, shadow/highlight, alpha blending, and ROM readback.
//!
//! Hardware register layout, sprite format, Z-sorting, and ROM readback formulas
//! are derived from audited MAME `mame0289` (`k053246_k053247_k055673.{h,cpp}`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::k051960::blit_16x16_scaled;
use super::{GfxBank, KonamiPalette, KonamiSurface, alpha_blend, state_u16_slice};

/// Sprite ROM bitplane/packing layout for `K053247` / `K055673`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K055673Layout {
    /// Standard `K053247` 4bpp nibble-swapped 16x16 layout (`simpsons`, `vendetta`, `xmen`, `moo`, `gijoe`, `xexex`, `dbz`).
    Normal4Bpp,
    /// `K055673` GX 5bpp planar 16x16 layout (`mystwarr`, `viostorm`, `metamrph`, `gaiapols`, `mmaulers`, `dadandrn`).
    Gx5Bpp,
    /// `K055673` GX 6bpp planar 16x16 layout.
    Gx6Bpp,
    /// `K055673` 4bpp planar 16x16 layout.
    Rng4Bpp,
    /// `K055673` 8bpp planar 16x16 layout.
    Le28Bpp,
    /// Plain linear packed 4bpp 16x16 layout.
    Linear4Bpp,
}

/// Decoded sprite attributes returned by a board's `K053247` callback.
#[derive(Clone, Copy, Debug, Default)]
pub struct K053247Sprite {
    /// Final sprite tile index.
    pub code: usize,
    /// Palette base color index (in `gfx.granularity` units), or `None` to draw entire sprite as shadow.
    pub color: Option<usize>,
    /// MAME `priority_mask` bitmask.
    pub prio_mask: u32,
    /// Shadow preset (`0` = off, `1..=3` = preset `0..=2`).
    pub shadow_preset: u8,
    /// Optional alpha level (`255` = opaque; `< 255` = alpha-blended).
    pub alpha: u8,
    /// Additive blend flag when `alpha < 255`.
    pub additive: bool,
}

impl K053247Sprite {
    /// Convenience constructor for a normal opaque sprite with optional default shadow.
    #[inline]
    #[must_use]
    pub const fn normal(code: usize, color: usize, prio_mask: u32, shadow_preset: u8) -> Self {
        Self { code, color: Some(color), prio_mask, shadow_preset, alpha: 255, additive: false }
    }
}

/// Konami `053246` / `053247` / `055673` 256-sprite generator.
#[derive(Clone)]
pub struct K053247 {
    /// 4 KiB sprite RAM (2048 x `u16` = 256 x 8-word sprites).
    pub ram: Vec<u16>,
    /// 8 `K053246` control registers (`0..8`).
    pub kx46_regs: [u8; 8],
    /// 16 `K053247` / `K055673` OBJSET2 word registers (`0..16`).
    pub kx47_regs: [u16; 16],
    /// `OBJCHA` pin state (enables `k053246_r` ROM readback).
    pub objcha_line: bool,
    /// Optional Z-code rejection filter (`-1` = disabled).
    pub z_rejection: i32,
    /// Horizontal offset (`m_dx`).
    pub dx: i32,
    /// Vertical offset (`m_dy`).
    pub dy: i32,
    /// Bits per pixel (`4`, `5`, `6`, `8`) for `K055673` ROM readback.
    pub bpp: usize,
    /// When `true`, apply `(dx, dy)` before coordinate wrapping (GX/MystWarr behavior).
    pub gx_offsets: bool,
}

impl Default for K053247 {
    fn default() -> Self {
        Self::new(4, 0, 0)
    }
}

impl K053247 {
    /// Creates a reset `K053247` with `bpp` and `(dx, dy)` offsets.
    #[must_use]
    pub fn new(bpp: usize, dx: i32, dy: i32) -> Self {
        Self {
            ram: vec![0; 0x800],
            kx46_regs: [0; 8],
            kx47_regs: [0; 16],
            objcha_line: false,
            z_rejection: -1,
            dx,
            dy,
            bpp,
            gx_offsets: false,
        }
    }

    /// Resets RAM and registers while preserving `(bpp, dx, dy, gx_offsets)`.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.kx46_regs = [0; 8];
        self.kx47_regs = [0; 16];
        self.objcha_line = false;
        self.z_rejection = -1;
    }

    /// Sets `OBJCHA` line state for `K053246` ROM readback.
    #[inline]
    pub fn set_objcha(&mut self, state: bool) {
        self.objcha_line = state;
    }

    /// Returns whether `OBJ DMA / IRQ` (`kx46_regs[5] bit 4`) is enabled.
    #[inline]
    #[must_use]
    pub const fn is_irq_enabled(&self) -> bool {
        (self.kx46_regs[5] & 0x10) != 0
    }

    /// 16-bit read from sprite RAM (`0..0x800`).
    #[inline]
    #[must_use]
    pub fn ram_word_r(&self, word_offset: usize) -> u16 {
        self.ram[word_offset & 0x7FF]
    }

    /// 16-bit write to sprite RAM (`0..0x800`).
    #[inline]
    pub fn ram_word_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.ram[word_offset & 0x7FF];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// 8-bit big-endian read from sprite RAM (`0..0x1000`).
    #[inline]
    #[must_use]
    pub fn ram_r(&self, offset: usize) -> u8 {
        let w = self.ram[(offset >> 1) & 0x7FF];
        if (offset & 1) != 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
    }

    /// 8-bit big-endian write to sprite RAM (`0..0x1000`).
    #[inline]
    pub fn ram_w(&mut self, offset: usize, data: u8) {
        let slot = &mut self.ram[(offset >> 1) & 0x7FF];
        if (offset & 1) != 0 {
            *slot = (*slot & 0xFF00) | u16::from(data);
        } else {
            *slot = (*slot & 0x00FF) | (u16::from(data) << 8);
        }
    }

    /// Writes `K053246` control register (`0..8`).
    #[inline]
    pub fn k053246_w(&mut self, offset: usize, data: u8) {
        self.kx46_regs[offset & 7] = data;
    }

    /// Reads `K053246` ROM readback window when `objcha_line` is asserted.
    #[must_use]
    pub fn k053246_r(&self, offset: usize, sprite_rom: &[u8]) -> u8 {
        if !self.objcha_line || sprite_rom.is_empty() {
            return 0;
        }
        let addr = ((usize::from(self.kx46_regs[6]) << 17)
            | (usize::from(self.kx46_regs[7]) << 9)
            | (usize::from(self.kx46_regs[4]) << 1)
            | ((offset & 1) ^ 1))
            & (sprite_rom.len() - 1);
        sprite_rom[addr]
    }

    /// Writes `K055673` OBJSET2 16-bit register (`0..16`).
    #[inline]
    pub fn k055673_reg_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.kx47_regs[offset & 0x0F];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// `K055673` 16-bit ROM readback window (`4`, `5`, `6`, or `8` bpp).
    #[must_use]
    pub fn k055673_rom_word_r(&self, offset: usize, sprite_rom: &[u8]) -> u16 {
        if sprite_rom.len() < 4 {
            return 0;
        }
        let romofs = (usize::from(self.kx46_regs[6]) << 16)
            | (usize::from(self.kx46_regs[7]) << 8)
            | usize::from(self.kx46_regs[4]);

        if self.bpp == 5 {
            let size4 = ((sprite_rom.len() / (1024 * 1024)) / 5) * 4 * 1024 * 1024;
            let read_u16_le = |word_idx: usize| -> u16 {
                let b = (word_idx * 2) % sprite_rom.len();
                let lo = sprite_rom[b];
                let hi = sprite_rom[(b + 1) % sprite_rom.len()];
                u16::from_le_bytes([lo, hi])
            };
            return match offset & 7 {
                0 => read_u16_le(romofs + 2),
                1 => read_u16_le(romofs + 3),
                2 | 3 => {
                    let b = (size4 + (romofs / 2) + 1) % sprite_rom.len();
                    u16::from(sprite_rom[b])
                }
                4 => read_u16_le(romofs),
                5 => read_u16_le(romofs + 1),
                6 | 7 => {
                    let b = (size4 + (romofs / 2)) % sprite_rom.len();
                    u16::from(sprite_rom[b])
                }
                _ => 0,
            };
        }

        let mut w_ofs = (romofs >> 2) * self.bpp;
        if (offset & 4) == 0 {
            w_ofs += self.bpp >> 1;
        }
        let byte_idx = ((w_ofs + (offset & 3)) * 2) % sprite_rom.len();
        let lo = sprite_rom[byte_idx];
        let hi = sprite_rom[(byte_idx + 1) % sprite_rom.len()];
        u16::from_le_bytes([lo, hi])
    }

    /// Draws all active sprites in `ram` onto `surface`.
    ///
    /// `sprite_cb(raw_code, raw_attr_w6, raw_w7) -> K053247Sprite`.
    pub fn draw_sprites<F>(
        &self,
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        mut sprite_cb: F,
    ) where
        F: FnMut(usize, u16, u16) -> K053247Sprite,
    {
        const X_OFFSET: [usize; 8] = [0, 1, 4, 5, 16, 17, 20, 21];
        const Y_OFFSET: [usize; 8] = [0, 2, 8, 10, 32, 34, 40, 42];

        if gfx.count == 0 {
            return;
        }

        let mut sorted = [0usize; 256];
        let mut count = 0usize;
        for offs in (0..0x800).step_by(8) {
            let w0 = self.ram[offs];
            if (w0 & 0x8000) != 0 {
                if self.z_rejection >= 0 && i32::from(w0 & 0xFF) == self.z_rejection {
                    continue;
                }
                sorted[count] = offs;
                count += 1;
            }
        }
        if count == 0 {
            return;
        }

        // Exact MAME k053247 Z-sorting (descending by default, ascending when OPSET PRI bit 4 set)
        let asc = (self.kx47_regs[6] & 0x10) != 0;
        for y in 0..count.saturating_sub(1) {
            let mut best_offs = sorted[y];
            let mut best_z = self.ram[best_offs] & 0xFF;
            for x in (y + 1)..count {
                let cand = sorted[x];
                let cz = self.ram[cand] & 0xFF;
                let swap = if !asc { best_z <= cz } else { best_z >= cz };
                if swap {
                    best_z = cz;
                    sorted[x] = best_offs;
                    sorted[y] = cand;
                    best_offs = cand;
                }
            }
        }

        let flipscreen_x = (self.kx46_regs[5] & 0x01) != 0;
        let flipscreen_y = (self.kx46_regs[5] & 0x02) != 0;
        let half_width_mode = (self.kx46_regs[5] & 0x08) != 0; // Escape Kids
        let opset = self.kx47_regs[6];
        let (wrapsize, xwraplim, ywraplim) = if (opset & 0x40) != 0 {
            (512i32, 512 - 64, 512 - 128)
        } else {
            (1024i32, 1024 - 384, 1024 - 512)
        };
        let offx = i32::from(i16::from_be_bytes([self.kx46_regs[0], self.kx46_regs[1]]));
        let offy = i32::from(i16::from_be_bytes([self.kx46_regs[2], self.kx46_regs[3]]));
        let clip = surface.full_clip();
        let shadow_pen = (gfx.granularity - 1) as u8;

        for idx in (0..count).rev() {
            let offs = sorted[idx];
            let w0 = self.ram[offs];
            let raw_code = usize::from(self.ram[offs + 1]);
            let w6 = self.ram[offs + 6];
            let w7 = self.ram[offs + 7];

            let info = sprite_cb(raw_code, w6, w7);

            let mut code = info.code;
            let mut xa = 0usize;
            let mut ya = 0usize;
            if (code & 0x01) != 0 {
                xa += 1;
            }
            if (code & 0x02) != 0 {
                ya += 1;
            }
            if (code & 0x04) != 0 {
                xa += 2;
            }
            if (code & 0x08) != 0 {
                ya += 2;
            }
            if (code & 0x10) != 0 {
                xa += 4;
            }
            if (code & 0x20) != 0 {
                ya += 4;
            }
            code &= !0x3F;

            let mut oy = i32::from(self.ram[offs + 2] & 0x3FF);
            let mut ox = i32::from(self.ram[offs + 3] & 0x3FF);

            let raw_zy = i32::from(self.ram[offs + 4] & 0x3FF);
            let zoomy = if raw_zy != 0 { (0x400000 + (raw_zy >> 1)) / raw_zy } else { 0x800000 };
            let (mut zoomx, scalex, scaley) = if (w0 & 0x4000) == 0 {
                let raw_zx = i32::from(self.ram[offs + 5] & 0x3FF);
                let zx = if raw_zx != 0 { (0x400000 + (raw_zx >> 1)) / raw_zx } else { 0x800000 };
                (zx, raw_zx, raw_zy)
            } else {
                (zoomy, raw_zy, raw_zy)
            };
            let mut nozoom = scalex == 0x40 && scaley == 0x40;

            let mut flipx = (w0 & 0x1000) != 0;
            let mut flipy = (w0 & 0x2000) != 0;
            let mirrorx = (w6 & 0x4000) != 0;
            if mirrorx {
                flipx = false;
            }
            let mirrory = (w6 & 0x8000) != 0;

            if half_width_mode {
                zoomx >>= 1;
                ox = (ox >> 1) + 1;
                if flipscreen_x {
                    ox += surface.width as i32;
                }
                nozoom = false;
            }

            if flipscreen_x {
                ox = -ox;
                if !mirrorx {
                    flipx = !flipx;
                }
            }
            if flipscreen_y {
                oy = -oy;
                if !mirrory {
                    flipy = !flipy;
                }
            }

            let wrap_mask = wrapsize - 1;
            if self.gx_offsets {
                ox += self.dx;
                oy -= self.dy;
            }
            ox = (ox - offx) & wrap_mask;
            oy = (-oy - offy) & wrap_mask;
            if ox >= xwraplim {
                ox -= wrapsize;
            }
            if oy >= ywraplim {
                oy -= wrapsize;
            }

            let size = usize::from((w0 >> 8) & 0x0F);
            let width = 1usize << (size & 3);
            let height = 1usize << ((size >> 2) & 3);

            if !self.gx_offsets {
                ox += self.dx;
                oy -= self.dy;
            }

            ox -= (zoomx * (width as i32)) >> 13;
            oy -= (zoomy * (height as i32)) >> 13;

            let full_shadow = info.color.is_none();
            let pal_base = info.color.unwrap_or(0) * gfx.granularity;
            let has_shadow = info.shadow_preset != 0;
            let preset = info.shadow_preset.saturating_sub(1) as usize;

            for y in 0..height {
                let (sy, zh) = if nozoom {
                    (oy + (y as i32) * 16, 16)
                } else {
                    let s = oy + ((zoomy * (y as i32) + (1 << 11)) >> 12);
                    let e = oy + ((zoomy * ((y + 1) as i32) + (1 << 11)) >> 12);
                    (s, e - s)
                };
                if zh <= 0 {
                    continue;
                }
                let dst_y = sy - surface.origin_y;
                if dst_y >= clip.max_y || dst_y + zh <= clip.min_y {
                    continue;
                }
                for x in 0..width {
                    let (sx, zw) = if nozoom {
                        (ox + (x as i32) * 16, 16)
                    } else {
                        let s = ox + ((zoomx * (x as i32) + (1 << 11)) >> 12);
                        let e = ox + ((zoomx * ((x + 1) as i32) + (1 << 11)) >> 12);
                        (s, e - s)
                    };
                    if zw <= 0 {
                        continue;
                    }
                    let dst_x = sx - surface.origin_x;
                    if dst_x >= clip.max_x || dst_x + zw <= clip.min_x {
                        continue;
                    }
                    let mut tempcode = code;
                    let fx = if mirrorx {
                        if (!flipx) ^ ((x << 1) < width) {
                            tempcode += X_OFFSET[(width - 1 - x + xa) & 7];
                            true
                        } else {
                            tempcode += X_OFFSET[(x + xa) & 7];
                            false
                        }
                    } else {
                        tempcode += X_OFFSET[(if flipx { width - 1 - x + xa } else { x + xa }) & 7];
                        flipx
                    };
                    let fy = if mirrory {
                        if (!flipy) ^ ((y << 1) >= height) {
                            tempcode += Y_OFFSET[(height - 1 - y + ya) & 7];
                            true
                        } else {
                            tempcode += Y_OFFSET[(y + ya) & 7];
                            false
                        }
                    } else {
                        tempcode +=
                            Y_OFFSET[(if flipy { height - 1 - y + ya } else { y + ya }) & 7];
                        flipy
                    };

                    let tile = gfx.tile(tempcode);
                    if tile.len() < 256 {
                        continue;
                    }

                    let passes = if mirrory && height == 1 { 2 } else { 1 };
                    for pass in 0..passes {
                        let p_fy = if pass == 0 { fy } else { !fy };
                        if full_shadow || info.alpha < 255 || (has_shadow && preset != 0) {
                            blit_k053247_special(
                                surface,
                                clip,
                                tile,
                                palette,
                                pal_base,
                                shadow_pen,
                                full_shadow,
                                has_shadow,
                                preset,
                                info.alpha,
                                info.additive,
                                fx,
                                p_fy,
                                dst_x,
                                dst_y,
                                zw,
                                zh,
                                info.prio_mask,
                            );
                        } else {
                            blit_16x16_scaled(
                                surface,
                                clip,
                                tile,
                                palette,
                                pal_base,
                                shadow_pen,
                                has_shadow,
                                fx,
                                p_fy,
                                dst_x,
                                dst_y,
                                zw,
                                zh,
                                info.prio_mask,
                                true,
                            );
                        }
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_k053247_special(
    surface: &mut KonamiSurface,
    clip: super::ClipRect,
    tile: &[u8],
    palette: &KonamiPalette,
    pal_base: usize,
    shadow_pen: u8,
    full_shadow: bool,
    has_shadow: bool,
    preset: usize,
    alpha: u8,
    additive: bool,
    flipx: bool,
    flipy: bool,
    dst_x: i32,
    dst_y: i32,
    zw: i32,
    zh: i32,
    prio_mask: u32,
) {
    let y0 = (clip.min_y - dst_y).max(0);
    let y1 = (clip.max_y - dst_y).min(zh);
    let x0 = (clip.min_x - dst_x).max(0);
    let x1 = (clip.max_x - dst_x).min(zw);
    if x0 >= x1 || y0 >= y1 {
        return;
    }

    let surf_w = surface.width as usize;
    let span_w = (x1 - x0) as usize;
    let dst_x0 = (dst_x + x0) as usize;
    let pal_rgba = palette.rgba.as_slice();
    let pal_len = pal_rgba.len();
    let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
    let pal_mask = pal_len.wrapping_sub(1);
    let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
    let prio_buf = &mut surface.prio;
    let shadowed_buf = &mut surface.shadowed;

    // Precompute source X column table once so inner pixel loops execute zero divisions.
    let mut tx_lut = [0u8; 512];
    let use_lut = span_w <= 512;
    if use_lut {
        if zw == 16 {
            for (k, slot) in tx_lut[..span_w].iter_mut().enumerate() {
                let tx = (x0 + (k as i32)) as u8;
                *slot = if flipx { 15 - tx } else { tx };
            }
        } else {
            for (k, slot) in tx_lut[..span_w].iter_mut().enumerate() {
                let dx = x0 + (k as i32);
                let tx = ((dx * 16) / zw).clamp(0, 15) as u8;
                *slot = if flipx { 15 - tx } else { tx };
            }
        }
    }

    for dy in y0..y1 {
        let py = (dst_y + dy) as usize;
        let ty = if zh == 16 { dy as usize } else { ((dy * 16) / zh).clamp(0, 15) as usize };
        let src_y = if flipy { 15 - ty } else { ty };
        let tile_row = &tile[src_y * 16..src_y * 16 + 16];
        let row_off = py * surf_w + dst_x0;
        let dst_rgba = &mut fb_pixels[row_off..row_off + span_w];
        let dst_prio = &mut prio_buf[row_off..row_off + span_w];
        let dst_shd = &mut shadowed_buf[row_off..row_off + span_w];

        if full_shadow {
            for k in 0..span_w {
                let src_x = if use_lut {
                    usize::from(tx_lut[k])
                } else {
                    let dx = x0 + (k as i32);
                    let tx =
                        if zw == 16 { dx as usize } else { ((dx * 16) / zw).clamp(0, 15) as usize };
                    if flipx { 15 - tx } else { tx }
                };
                if tile_row[src_x] == 0 {
                    continue;
                }
                let p = dst_prio[k];
                if p == 31 || ((1u32 << (p & 31)) & prio_mask) != 0 {
                    continue;
                }
                if dst_shd[k] == 0 {
                    dst_shd[k] = 1;
                    dst_rgba[k] = palette.apply_shadow(dst_rgba[k], preset);
                }
            }
        } else if alpha < 255 {
            for k in 0..span_w {
                let src_x = if use_lut {
                    usize::from(tx_lut[k])
                } else {
                    let dx = x0 + (k as i32);
                    let tx =
                        if zw == 16 { dx as usize } else { ((dx * 16) / zw).clamp(0, 15) as usize };
                    if flipx { 15 - tx } else { tx }
                };
                let pen = tile_row[src_x];
                if pen == 0 {
                    continue;
                }
                if has_shadow && pen == shadow_pen {
                    let p = dst_prio[k];
                    if p == 31 || ((1u32 << (p & 31)) & prio_mask) != 0 {
                        continue;
                    }
                    if dst_shd[k] == 0 {
                        dst_shd[k] = 1;
                        dst_rgba[k] = palette.apply_shadow(dst_rgba[k], preset);
                    }
                } else {
                    let p = dst_prio[k];
                    if p != 31 {
                        dst_prio[k] = 31;
                        if ((1u32 << (p & 31)) & prio_mask) == 0 {
                            let idx = pal_base + usize::from(pen);
                            let rgba =
                                if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) };
                            dst_rgba[k] = alpha_blend(dst_rgba[k], rgba, alpha, additive);
                        }
                    }
                }
            }
        } else {
            // Opaque sprite with shadow preset >= 1 (common in moo/bucky/xexex).
            for k in 0..span_w {
                let src_x = if use_lut {
                    usize::from(tx_lut[k])
                } else {
                    let dx = x0 + (k as i32);
                    let tx =
                        if zw == 16 { dx as usize } else { ((dx * 16) / zw).clamp(0, 15) as usize };
                    if flipx { 15 - tx } else { tx }
                };
                let pen = tile_row[src_x];
                if pen == 0 {
                    continue;
                }
                if has_shadow && pen == shadow_pen {
                    let p = dst_prio[k];
                    if p == 31 || ((1u32 << (p & 31)) & prio_mask) != 0 {
                        continue;
                    }
                    if dst_shd[k] == 0 {
                        dst_shd[k] = 1;
                        dst_rgba[k] = palette.apply_shadow(dst_rgba[k], preset);
                    }
                } else {
                    let p = dst_prio[k];
                    if p != 31 {
                        dst_prio[k] = 31;
                        if ((1u32 << (p & 31)) & prio_mask) == 0 {
                            let idx = pal_base + usize::from(pen);
                            dst_rgba[k] =
                                if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) };
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for K053247 {
    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(io, &mut self.ram);
        io.bytes(&mut self.kx46_regs);
        state_u16_slice(io, &mut self.kx47_regs);
        self.objcha_line.state(io);
        self.z_rejection.state(io);
    }
}
