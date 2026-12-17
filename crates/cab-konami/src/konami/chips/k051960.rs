//! Konami `051960` / `051937` 128-sprite generator with zoom, shadow, and ROM readback.
//!
//! Hardware register layout, Devastators Y-zoom LUT, ROM readback, and DMA busy pulse
//! are derived from audited MAME `mame0289` (`k051960.cpp`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::{ClipRect, GfxBank, KonamiPalette, KonamiSurface};

/// Bitplane order configuration for `K051960` sprites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K051960PlaneOrder {
    /// Standard plane order (`{0, 8, 16, 24}`).
    Base,
    /// Reversed plane order (`{24, 16, 8, 0}`: `tmnt`, `mia`, `cuebrick`).
    Mia,
    /// Gradius III custom direct-68K sprite layout.
    Gradius3,
}

/// Decoded sprite attributes returned by a board's `K051960` callback.
#[derive(Clone, Copy, Debug, Default)]
pub struct K051960Sprite {
    /// Final sprite tile index.
    pub code: usize,
    /// Palette base color index (in 16-color units).
    pub color: usize,
    /// Priority value (`0..=255`) or MAME `priority_mask` when `max_priority == -1`.
    pub priority: u32,
    /// Shadow enable for pen 15.
    pub shadow: bool,
}

/// Devastators-measured nonlinear Y-zoom table from MAME `k051960.cpp`.
const ZOOMY_TABLE: [u8; 64] = [
    0x00, 0x01, 0x03, 0x05, 0x07, 0x09, 0x0A, 0x0C, 0x0E, 0x0F, 0x11, 0x12, 0x14, 0x15, 0x16, 0x18,
    0x19, 0x1A, 0x1C, 0x1D, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29,
    0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2E, 0x2F, 0x30, 0x31, 0x31, 0x32, 0x33, 0x34, 0x34, 0x35, 0x36,
    0x36, 0x37, 0x38, 0x38, 0x39, 0x39, 0x3A, 0x3B, 0x3B, 0x3C, 0x3C, 0x3D, 0x3D, 0x3E, 0x3E, 0x3F,
];

/// Konami `051960` / `051937` sprite generator.
#[derive(Clone)]
pub struct K051960 {
    /// 1 KiB live sprite RAM (`0x0400` bytes = 128 x 8-byte sprites).
    pub ram: [u8; 0x400],
    /// 1 KiB VBlank-latched sprite DMA buffer.
    pub buffer: [u8; 0x400],
    /// `051937` registers `2..=4` (sprite ROM readback bank).
    pub spriterombank: [u8; 3],
    /// Last latched `051960` address (`(offset & 0x3FC) >> 2`) for ROM readback.
    pub romoffset: u8,
    /// `051937` control register `0` (IRQ/FIRQ/NMI/flip/DMA-disable/ROM-read).
    pub control: u8,
    /// `051937` shadow configuration register `1`.
    pub shadow_config: u8,
    /// Remaining busy poll countdown after VBlank DMA (needed by `aliens` and `thndrx2`).
    pub busy_ticks: u32,
}

impl Default for K051960 {
    fn default() -> Self {
        Self::new()
    }
}

impl K051960 {
    /// Creates a reset `K051960`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ram: [0; 0x400],
            buffer: [0; 0x400],
            spriterombank: [0; 3],
            romoffset: 0,
            control: 0,
            shadow_config: 0,
            busy_ticks: 0,
        }
    }

    /// Resets RAM and registers.
    pub fn reset(&mut self) {
        self.ram = [0; 0x400];
        self.buffer = [0; 0x400];
        self.spriterombank = [0; 3];
        self.romoffset = 0;
        self.control = 0;
        self.shadow_config = 0;
        self.busy_ticks = 0;
    }

    /// Returns whether VBlank IRQ (`control bit 0`) is enabled.
    #[inline]
    #[must_use]
    pub const fn irq_enabled(&self) -> bool {
        (self.control & 0x01) != 0
    }

    /// Returns whether FIRQ (`control bit 1`) is enabled.
    #[inline]
    #[must_use]
    pub const fn firq_enabled(&self) -> bool {
        (self.control & 0x02) != 0
    }

    /// Returns whether NMI (`control bit 2`) is enabled.
    #[inline]
    #[must_use]
    pub const fn nmi_enabled(&self) -> bool {
        (self.control & 0x04) != 0
    }

    /// Runs VBlank sprite DMA (copies `ram` -> `buffer` unless `control bit 4` is set).
    pub fn vblank_dma(&mut self) {
        if (self.control & 0x10) == 0 {
            self.buffer = self.ram;
            self.busy_ticks = 8;
        }
    }

    /// Advances the DMA busy flag countdown (call once per scanline or periodically).
    #[inline]
    pub fn tick_busy(&mut self) {
        if self.busy_ticks > 0 {
            self.busy_ticks -= 1;
        }
    }

    fn fetch_rom_byte<F>(&self, offset: usize, sprite_rom: &[u8], mut sprite_cb: F) -> u8
    where
        F: FnMut(usize, u8, bool) -> K051960Sprite,
    {
        if sprite_rom.is_empty() {
            return 0;
        }
        let addr_raw = usize::from(self.romoffset)
            + (usize::from(self.spriterombank[0]) << 8)
            + (usize::from(self.spriterombank[1] & 0x03) << 16);
        let code = (addr_raw & 0x3FFE0) >> 5;
        let off1 = addr_raw & 0x1F;
        let color = ((self.spriterombank[1] & 0xFC) >> 2) | ((self.spriterombank[2] & 0x03) << 6);
        let info = sprite_cb(code, color, false);
        let addr = ((info.code << 7) | (off1 << 2) | (offset & 3)) & (sprite_rom.len() - 1);
        sprite_rom[addr]
    }

    /// Reads `K051960` sprite RAM (`0x000..0x400`) or sprite ROM when `control bit 5` is set.
    pub fn read<F>(&mut self, offset: usize, sprite_rom: &[u8], sprite_cb: F) -> u8
    where
        F: FnMut(usize, u8, bool) -> K051960Sprite,
    {
        if (self.control & 0x20) != 0 {
            self.romoffset = ((offset & 0x3FC) >> 2) as u8;
            self.fetch_rom_byte(offset & 3, sprite_rom, sprite_cb)
        } else {
            self.ram[offset & 0x3FF]
        }
    }

    /// Writes `K051960` sprite RAM (`0x000..0x400`).
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.ram[offset & 0x3FF] = data;
    }

    /// Reads `K051937` register (`0..8`).
    pub fn read_1937<F>(&mut self, offset: usize, sprite_rom: &[u8], sprite_cb: F) -> u8
    where
        F: FnMut(usize, u8, bool) -> K051960Sprite,
    {
        let idx = offset & 7;
        if (self.control & 0x20) != 0 && (idx & 4) != 0 {
            self.fetch_rom_byte(idx & 3, sprite_rom, sprite_cb)
        } else if idx == 0 {
            let busy = if self.busy_ticks > 0 { 1 } else { 0 };
            if self.busy_ticks > 0 {
                self.busy_ticks -= 1;
            }
            busy
        } else {
            0
        }
    }

    /// Writes `K051937` register (`0..8`).
    ///
    /// Returns `(clear_irq, clear_firq, clear_nmi)` edge signals.
    pub fn write_1937(&mut self, offset: usize, data: u8) -> (bool, bool, bool) {
        let idx = offset & 7;
        let mut clear = (false, false, false);
        match idx {
            0 => {
                let cleared = !data & self.control;
                clear = ((cleared & 1) != 0, (cleared & 2) != 0, (cleared & 4) != 0);
                self.control = data;
            }
            1 => self.shadow_config = data & 0x07,
            2..=4 => self.spriterombank[idx - 2] = data,
            _ => {}
        }
        clear
    }

    /// Draws `K051960` sprites onto `surface`.
    ///
    /// - When `max_priority < 0`, draws front-to-back using `surface.prio` and each sprite's
    ///   `priority` as a MAME `prio_mask` bitmask.
    /// - When `max_priority >= 0`, draws back-to-front only sprites with
    ///   `min_priority <= pri <= max_priority`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites<F>(
        &self,
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        min_priority: i32,
        max_priority: i32,
        mut sprite_cb: F,
    ) where
        F: FnMut(usize, u8, bool) -> K051960Sprite,
    {
        const X_OFFSET: [usize; 8] = [0, 1, 4, 5, 16, 17, 20, 21];
        const Y_OFFSET: [usize; 8] = [0, 2, 8, 10, 32, 34, 40, 42];
        const WIDTHS: [usize; 8] = [1, 2, 1, 2, 4, 2, 4, 8];
        const HEIGHTS: [usize; 8] = [1, 1, 2, 2, 2, 4, 4, 8];

        if gfx.count == 0 {
            return;
        }
        let use_prio_buf = max_priority < 0;
        let mut sorted = [-1i32; 128];
        for offs in (0..0x400).step_by(8) {
            if (self.buffer[offs] & 0x80) != 0 {
                let mut pri_code = usize::from(self.buffer[offs] & 0x7F);
                if use_prio_buf {
                    pri_code ^= 0x7F;
                }
                sorted[pri_code] = offs as i32;
            }
        }

        let clip = surface.full_clip();
        let flip_screen = (self.control & 0x08) != 0;

        for &offs_i in &sorted {
            if offs_i < 0 {
                continue;
            }
            let offs = offs_i as usize;
            let raw_code = usize::from(self.buffer[offs + 2])
                + (usize::from(self.buffer[offs + 1] & 0x1F) << 8);
            let raw_color = self.buffer[offs + 3];
            let default_shadow = (self.shadow_config & 0x04) == 0
                && ((self.shadow_config & 0x02) != 0 || (raw_color & 0x80) != 0);

            let info = sprite_cb(raw_code, raw_color, default_shadow);
            if !use_prio_buf {
                let p = info.priority as i32;
                if p < min_priority || p > max_priority {
                    continue;
                }
            }

            let size = usize::from((self.buffer[offs + 1] & 0xE0) >> 5);
            let w = WIDTHS[size];
            let h = HEIGHTS[size];
            let mut code = info.code;
            if w >= 2 {
                code &= !0x01;
            }
            if h >= 2 {
                code &= !0x02;
            }
            if w >= 4 {
                code &= !0x04;
            }
            if h >= 4 {
                code &= !0x08;
            }
            if w >= 8 {
                code &= !0x10;
            }
            if h >= 8 {
                code &= !0x20;
            }

            let mut ox = ((i32::from(self.buffer[offs + 6]) << 8)
                | i32::from(self.buffer[offs + 7]))
                & 0x01FF;
            let mut oy = 256
                - (((i32::from(self.buffer[offs + 4]) << 8) | i32::from(self.buffer[offs + 5]))
                    & 0x01FF);
            let mut flipx = (self.buffer[offs + 6] & 0x02) != 0;
            let mut flipy = (self.buffer[offs + 4] & 0x02) != 0;

            let zx_raw = i32::from((self.buffer[offs + 6] & 0xFC) >> 2);
            let zoomx = (0x10000 / 128) * (128 - zx_raw);

            let zy_idx = usize::from((self.buffer[offs + 4] & 0xFC) >> 2);
            let mut zy = 128 - i32::from(ZOOMY_TABLE[zy_idx]);
            for i in 0..3 {
                if h <= (1 << i) {
                    zy = (zy + 1) / 2;
                }
            }
            zy *= 8 / (h as i32);
            let zoomy = (0x10000 / 128) * zy;

            if flip_screen {
                ox = 512 - ((zoomx * (w as i32)) >> 12) - ox;
                oy = 256 - ((zoomy * (h as i32)) >> 12) - oy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_base = info.color * 16;
            let no_zoom = zoomx == 0x10000 && zoomy == 0x10000;

            for y in 0..h {
                let (sy, zh) = if no_zoom {
                    (oy + 16 * (y as i32), 16)
                } else {
                    let s = oy + ((zoomy * (y as i32) + (1 << 11)) >> 12);
                    let e = oy + ((zoomy * ((y + 1) as i32) + (1 << 11)) >> 12);
                    (s, e - s)
                };
                if zh <= 0 {
                    continue;
                }
                let screen_y = sy - surface.origin_y;
                if screen_y >= clip.max_y || screen_y + zh <= clip.min_y {
                    continue;
                }
                for x in 0..w {
                    let (sx, zw) = if no_zoom {
                        (ox + 16 * (x as i32), 16)
                    } else {
                        let s = ox + ((zoomx * (x as i32) + (1 << 11)) >> 12);
                        let e = ox + ((zoomx * ((x + 1) as i32) + (1 << 11)) >> 12);
                        (s, e - s)
                    };
                    if zw <= 0 {
                        continue;
                    }
                    let screen_x = (sx & 0x1FF) - 96 - surface.origin_x;
                    if screen_x >= clip.max_x || screen_x + zw <= clip.min_x {
                        continue;
                    }
                    let c = code
                        + X_OFFSET[if flipx { w - 1 - x } else { x }]
                        + Y_OFFSET[if flipy { h - 1 - y } else { y }];
                    let tile = gfx.tile(c);
                    if tile.len() < 256 {
                        continue;
                    }
                    blit_16x16_scaled(
                        surface,
                        clip,
                        tile,
                        palette,
                        pal_base,
                        15,
                        info.shadow,
                        flipx,
                        flipy,
                        screen_x,
                        screen_y,
                        zw,
                        zh,
                        info.priority,
                        use_prio_buf,
                    );
                }
            }
        }
    }
}

#[inline(always)]
fn fetch_col(
    palette: &KonamiPalette,
    pal_rgba: &[[u8; 4]],
    pal_pow2: bool,
    pal_mask: usize,
    idx: usize,
) -> [u8; 4] {
    if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) }
}

/// Shared fast 16x16 sprite blitter (unscaled or zoomed) with optional pen-15/top-pen shadow.
#[allow(clippy::too_many_arguments)]
pub(crate) fn blit_16x16_scaled(
    surface: &mut KonamiSurface,
    clip: ClipRect,
    tile: &[u8],
    palette: &KonamiPalette,
    pal_base: usize,
    shadow_pen: u8,
    shadow: bool,
    flipx: bool,
    flipy: bool,
    dst_x: i32,
    dst_y: i32,
    zw: i32,
    zh: i32,
    prio_mask: u32,
    use_prio_buf: bool,
) {
    if zw <= 0 || zh <= 0 || tile.len() < 256 {
        return;
    }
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

    if zw == 16 && zh == 16 {
        let x0u = x0 as usize;
        let start_rev = 15 - x0u;
        if !shadow {
            if use_prio_buf {
                for dy in y0..y1 {
                    let py = (dst_y + dy) as usize;
                    let src_y = if flipy { 15 - dy as usize } else { dy as usize };
                    let tile_row = &tile[src_y * 16..src_y * 16 + 16];
                    let row_off = py * surf_w + dst_x0;
                    let dst_rgba = &mut fb_pixels[row_off..row_off + span_w];
                    let dst_prio = &mut prio_buf[row_off..row_off + span_w];
                    if !flipx {
                        let src = &tile_row[x0u..x0u + span_w];
                        for k in 0..span_w {
                            let pen = src[k];
                            if pen != 0 {
                                let p = dst_prio[k];
                                if p != 31 {
                                    dst_prio[k] = 31;
                                    if ((1u32 << (p & 31)) & prio_mask) == 0 {
                                        dst_rgba[k] = fetch_col(
                                            palette,
                                            pal_rgba,
                                            pal_pow2,
                                            pal_mask,
                                            pal_base + usize::from(pen),
                                        );
                                    }
                                }
                            }
                        }
                    } else {
                        for k in 0..span_w {
                            let pen = tile_row[start_rev - k];
                            if pen != 0 {
                                let p = dst_prio[k];
                                if p != 31 {
                                    dst_prio[k] = 31;
                                    if ((1u32 << (p & 31)) & prio_mask) == 0 {
                                        dst_rgba[k] = fetch_col(
                                            palette,
                                            pal_rgba,
                                            pal_pow2,
                                            pal_mask,
                                            pal_base + usize::from(pen),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                for dy in y0..y1 {
                    let py = (dst_y + dy) as usize;
                    let src_y = if flipy { 15 - dy as usize } else { dy as usize };
                    let tile_row = &tile[src_y * 16..src_y * 16 + 16];
                    let row_off = py * surf_w + dst_x0;
                    let dst_rgba = &mut fb_pixels[row_off..row_off + span_w];
                    if !flipx {
                        let src = &tile_row[x0u..x0u + span_w];
                        for (dst, &pen) in dst_rgba.iter_mut().zip(src) {
                            if pen != 0 {
                                *dst = fetch_col(
                                    palette,
                                    pal_rgba,
                                    pal_pow2,
                                    pal_mask,
                                    pal_base + usize::from(pen),
                                );
                            }
                        }
                    } else {
                        for k in 0..span_w {
                            let pen = tile_row[start_rev - k];
                            if pen != 0 {
                                dst_rgba[k] = fetch_col(
                                    palette,
                                    pal_rgba,
                                    pal_pow2,
                                    pal_mask,
                                    pal_base + usize::from(pen),
                                );
                            }
                        }
                    }
                }
            }
        } else {
            for dy in y0..y1 {
                let py = (dst_y + dy) as usize;
                let src_y = if flipy { 15 - dy as usize } else { dy as usize };
                let tile_row = &tile[src_y * 16..src_y * 16 + 16];
                let row_off = py * surf_w + dst_x0;
                let dst_rgba = &mut fb_pixels[row_off..row_off + span_w];
                let dst_prio = &mut prio_buf[row_off..row_off + span_w];
                let dst_shd = &mut shadowed_buf[row_off..row_off + span_w];
                for k in 0..span_w {
                    let pen = if !flipx { tile_row[x0u + k] } else { tile_row[start_rev - k] };
                    if pen == 0 {
                        continue;
                    }
                    if pen == shadow_pen {
                        if use_prio_buf {
                            let p = dst_prio[k];
                            if p == 31 || ((1u32 << (p & 31)) & prio_mask) != 0 {
                                continue;
                            }
                        }
                        if dst_shd[k] == 0 {
                            dst_shd[k] = 1;
                            dst_rgba[k] = palette.apply_shadow(dst_rgba[k], 0);
                        }
                    } else if use_prio_buf {
                        let p = dst_prio[k];
                        if p != 31 {
                            dst_prio[k] = 31;
                            if ((1u32 << (p & 31)) & prio_mask) == 0 {
                                dst_rgba[k] = fetch_col(
                                    palette,
                                    pal_rgba,
                                    pal_pow2,
                                    pal_mask,
                                    pal_base + usize::from(pen),
                                );
                            }
                        }
                    } else {
                        dst_rgba[k] = fetch_col(
                            palette,
                            pal_rgba,
                            pal_pow2,
                            pal_mask,
                            pal_base + usize::from(pen),
                        );
                    }
                }
            }
        }
    } else {
        // Precompute source X column table once so inner pixel loops execute zero divisions.
        let mut tx_lut = [0u8; 512];
        let use_lut = span_w <= 512;
        if use_lut {
            for (k, slot) in tx_lut[..span_w].iter_mut().enumerate() {
                let dx = x0 + (k as i32);
                let tx = ((dx * 16) / zw).clamp(0, 15) as u8;
                *slot = if flipx { 15 - tx } else { tx };
            }
        }

        if use_lut && !shadow && use_prio_buf {
            let tx_slice = &tx_lut[..span_w];
            for dy in y0..y1 {
                let py = (dst_y + dy) as usize;
                let ty =
                    if zh == 16 { dy as usize } else { ((dy * 16) / zh).clamp(0, 15) as usize };
                let src_y = if flipy { 15 - ty } else { ty };
                let tile_row = &tile[src_y * 16..src_y * 16 + 16];
                let row_off = py * surf_w + dst_x0;
                let dst_rgba = &mut fb_pixels[row_off..row_off + span_w];
                let dst_prio = &mut prio_buf[row_off..row_off + span_w];
                for k in 0..span_w {
                    let pen = tile_row[usize::from(tx_slice[k])];
                    if pen != 0 {
                        let p = dst_prio[k];
                        if p != 31 {
                            dst_prio[k] = 31;
                            if ((1u32 << (p & 31)) & prio_mask) == 0 {
                                dst_rgba[k] = fetch_col(
                                    palette,
                                    pal_rgba,
                                    pal_pow2,
                                    pal_mask,
                                    pal_base + usize::from(pen),
                                );
                            }
                        }
                    }
                }
            }
        } else {
            for dy in y0..y1 {
                let py = (dst_y + dy) as usize;
                let ty =
                    if zh == 16 { dy as usize } else { ((dy * 16) / zh).clamp(0, 15) as usize };
                let src_y = if flipy { 15 - ty } else { ty };
                let tile_row = &tile[src_y * 16..src_y * 16 + 16];
                let row_off = py * surf_w + dst_x0;
                let dst_rgba = &mut fb_pixels[row_off..row_off + span_w];
                let dst_prio = &mut prio_buf[row_off..row_off + span_w];
                let dst_shd = &mut shadowed_buf[row_off..row_off + span_w];
                for k in 0..span_w {
                    let src_x = if use_lut {
                        usize::from(tx_lut[k])
                    } else {
                        let tx = (((x0 + (k as i32)) * 16) / zw).clamp(0, 15) as usize;
                        if flipx { 15 - tx } else { tx }
                    };
                    let pen = tile_row[src_x];
                    if pen == 0 {
                        continue;
                    }
                    if shadow && pen == shadow_pen {
                        if use_prio_buf {
                            let p = dst_prio[k];
                            if p == 31 || ((1u32 << (p & 31)) & prio_mask) != 0 {
                                continue;
                            }
                        }
                        if dst_shd[k] == 0 {
                            dst_shd[k] = 1;
                            dst_rgba[k] = palette.apply_shadow(dst_rgba[k], 0);
                        }
                    } else if use_prio_buf {
                        let p = dst_prio[k];
                        if p != 31 {
                            dst_prio[k] = 31;
                            if ((1u32 << (p & 31)) & prio_mask) == 0 {
                                dst_rgba[k] = fetch_col(
                                    palette,
                                    pal_rgba,
                                    pal_pow2,
                                    pal_mask,
                                    pal_base + usize::from(pen),
                                );
                            }
                        }
                    } else {
                        dst_rgba[k] = fetch_col(
                            palette,
                            pal_rgba,
                            pal_pow2,
                            pal_mask,
                            pal_base + usize::from(pen),
                        );
                    }
                }
            }
        }
    }
}

impl Stateful for K051960 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        io.bytes(&mut self.buffer);
        io.bytes(&mut self.spriterombank);
        self.romoffset.state(io);
        self.control.state(io);
        self.shadow_config.state(io);
        self.busy_ticks.state(io);
    }
}
