//! Konami affine ROZ and scaled scanline background ASICs:
//! - [`K051316`]: PSAC 32x32 (16x16 tiles, 512x512) affine rotation/zoom playfield
//!   (`ajax`, `88games`, `bottom9`, `chqflag`, `rollerg`, `wecleman`, `divebomb`, `ultraman`)
//! - [`K053936`]: PSAC2 16-bit affine + per-scanline ROZ generator
//!   (`tmnt2`/`glfgreat`/`prmrsocr`, `mystwarr`/`dadandrn`/`gaiapols`, `dbz`)
//! - [`K053250`]: LVC scaled horizontal/vertical scanline background (`xexex`, `mystwarr`)
//!
//! Hardware register layouts and fixed-point coordinates are derived from audited MAME
//! `mame0289` (`k051316.cpp`, `k053936.cpp`, `k053250.cpp`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::{ClipRect, GfxBank, KonamiPalette, KonamiSurface, alpha_blend, state_u16_slice};

#[inline(always)]
fn fetch_pal(
    palette: &KonamiPalette,
    pal_rgba: &[[u8; 4]],
    pal_pow2: bool,
    pal_mask: usize,
    idx: usize,
) -> [u8; 4] {
    if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) }
}

/// Parameters for [`K053936::zoom_draw_tiled`].
#[derive(Clone, Copy, Debug)]
pub struct K053936DrawParams {
    /// Destination screen clip rectangle.
    pub clip: ClipRect,
    /// Virtual tilemap width in pixels (power of two).
    pub map_w: i32,
    /// Virtual tilemap height in pixels (power of two).
    pub map_h: i32,
    /// Optional inclusive map-space clip window `(min_x, max_x, min_y, max_y)`.
    pub map_clip: Option<(i32, i32, i32, i32)>,
    /// When `true`, pen 0 is drawn opaque instead of transparent.
    pub opaque: bool,
    /// Priority bits ORed into `surface.prio`.
    pub prio_val: u8,
    /// Priority mask ANDed with existing `surface.prio`.
    pub prio_mask: u8,
    /// Alpha level (`255` = opaque; `< 255` = blended).
    pub alpha: u8,
    /// Additive blend flag when alpha blending is active.
    pub additive: bool,
}

// ---------------------------------------------------------------------------
// K051316: PSAC (512x512 32x32x16x16 affine ROZ)
// ---------------------------------------------------------------------------

/// Konami `051316` PSAC rotation/zoom tilemap generator.
#[derive(Clone)]
pub struct K051316 {
    /// 2 KiB internal tilemap RAM (`0x000..0x3FF` code, `0x400..0x7FF` color/attr).
    pub ram: Vec<u8>,
    /// 14 control registers (`0x00..0x0D`).
    pub ctrlram: [u8; 14],
    /// Screen wraparound enable (`true` wraps 512x512 seamlessly, `false` clips outside 0..511).
    pub wrap: bool,
    /// ROM readback enable (active low on reg `0x0E` bit 0; reset `true`).
    pub readout_enabled: bool,
    /// Tile flip-X enable (`reg 0x0E bit 1`).
    pub flipx_enabled: bool,
    /// Tile flip-Y enable (`reg 0x0E bit 2`).
    pub flipy_enabled: bool,
    /// Pixels per ROM byte (`2` for 4bpp, `1` for 7/8bpp).
    pub pixels_per_byte: usize,
    /// Board-specific X offset (`m_dx`).
    pub dx: i32,
    /// Board-specific Y offset (`m_dy`).
    pub dy: i32,
}

impl Default for K051316 {
    fn default() -> Self {
        Self::new(4, 0, 0)
    }
}

impl K051316 {
    /// Creates a reset `K051316` configured for `bpp` (`4`, `7`, or `8`) and `(dx, dy)` offsets.
    #[must_use]
    pub fn new(bpp: u8, dx: i32, dy: i32) -> Self {
        Self {
            ram: vec![0; 0x800],
            ctrlram: [0; 14],
            wrap: false,
            readout_enabled: true,
            flipx_enabled: false,
            flipy_enabled: false,
            pixels_per_byte: if bpp == 4 { 2 } else { 1 },
            dx,
            dy,
        }
    }

    /// Resets RAM and control registers while preserving `(pixels_per_byte, dx, dy)`.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ctrlram = [0; 14];
        self.wrap = false;
        self.readout_enabled = true;
        self.flipx_enabled = false;
        self.flipy_enabled = false;
    }

    /// Reads tilemap RAM (`0..0x800`).
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.ram[offset & 0x7FF]
    }

    /// Writes tilemap RAM (`0..0x800`).
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.ram[offset & 0x7FF] = data;
    }

    /// Writes control register (`0..0x10`).
    pub fn ctrl_w(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        if idx == 0x0E {
            self.readout_enabled = (data & 0x01) == 0;
            self.flipx_enabled = (data & 0x02) != 0;
            self.flipy_enabled = (data & 0x04) != 0;
        } else if idx < 0x0E {
            self.ctrlram[idx] = data;
        }
    }

    /// Reads zoom ROM during ROM test (`offset`).
    #[must_use]
    pub fn rom_r(&self, offset: usize, zoom_rom: &[u8]) -> u8 {
        if !self.readout_enabled || zoom_rom.is_empty() {
            return 0;
        }
        let mut addr = offset
            + (usize::from(self.ctrlram[0x0C]) << 11)
            + (usize::from(self.ctrlram[0x0D]) << 19);
        addr /= self.pixels_per_byte;
        zoom_rom[addr & (zoom_rom.len() - 1)]
    }

    /// Renders the affine-transformed 512x512 ROZ layer onto `surface`.
    ///
    /// `tile_cb(code, color) -> (final_code, palette_base)`.
    #[allow(clippy::too_many_arguments)]
    pub fn zoom_draw<F>(
        &self,
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        opaque: bool,
        prio_val: u8,
        prio_mask: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(usize, u8) -> (usize, usize),
    {
        let tile_stride = gfx.width * gfx.height;
        if gfx.count == 0 || tile_stride < 256 {
            return;
        }
        let mut startx = i64::from(i16::from_be_bytes([self.ctrlram[0], self.ctrlram[1]])) * 256;
        let incxx = i64::from(i16::from_be_bytes([self.ctrlram[2], self.ctrlram[3]]));
        let incyx = i64::from(i16::from_be_bytes([self.ctrlram[4], self.ctrlram[5]]));
        let mut starty = i64::from(i16::from_be_bytes([self.ctrlram[6], self.ctrlram[7]])) * 256;
        let incxy = i64::from(i16::from_be_bytes([self.ctrlram[8], self.ctrlram[9]]));
        let incyy = i64::from(i16::from_be_bytes([self.ctrlram[10], self.ctrlram[11]]));

        // Shift to MAME's 16.16 fixed point (<< 5 from 11-bit fractional counters)
        startx -= i64::from(16 + self.dy) * incyx;
        starty -= i64::from(16 + self.dy) * incyy;
        startx -= i64::from(-7 + self.dx) * incxx;
        starty -= i64::from(-7 + self.dx) * incxy;

        // Adjust for surface virtual origin
        startx += i64::from(surface.origin_x) * incxx + i64::from(surface.origin_y) * incyx;
        starty += i64::from(surface.origin_x) * incxy + i64::from(surface.origin_y) * incyy;

        let w = surface.width as usize;
        let h = surface.height as usize;
        let gfx_count = gfx.count;
        let gfx_pow2 = gfx_count.is_power_of_two();
        let gfx_mask = gfx_count - 1;
        let gfx_pixels = gfx.pixels.as_slice();
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let wrap = self.wrap;
        let update_prio = !(prio_mask == 0xFF && prio_val == 0);
        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio_buf = &mut surface.prio;

        if incxy == 0 && incxx == 0 {
            // Degenerate constant-pixel scanline (e.g. blank or solid layer).
            for sy in 0..h {
                let px_raw = ((startx + (sy as i64) * incyx) >> 11) as i32;
                let py_raw = ((starty + (sy as i64) * incyy) >> 11) as i32;
                if !wrap && ((px_raw as u32) >= 512 || (py_raw as u32) >= 512) {
                    continue;
                }
                let mx = (px_raw & 511) as usize;
                let my = (py_raw & 511) as usize;
                let tile_idx = ((my >> 4) << 5) | (mx >> 4);
                let raw_code = usize::from(self.ram[tile_idx]);
                let raw_color = self.ram[tile_idx + 0x400];
                let fx = self.flipx_enabled && (raw_color & 0x40) != 0;
                let fy = self.flipy_enabled && (raw_color & 0x80) != 0;
                let (code, pal_base) = tile_cb(raw_code, raw_color);
                let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                let tx = if fx { 15 - (mx & 15) } else { mx & 15 };
                let ty = if fy { 15 - (my & 15) } else { my & 15 };
                let pen = gfx_pixels[wrapped * tile_stride + ty * 16 + tx];
                if pen == 0 && !opaque {
                    continue;
                }
                let rgba =
                    fetch_pal(palette, pal_rgba, pal_pow2, pal_mask, pal_base + usize::from(pen));
                let row_start = sy * w;
                fb_pixels[row_start..row_start + w].fill(rgba);
                if update_prio {
                    for p in &mut prio_buf[row_start..row_start + w] {
                        *p = (*p & prio_mask) | prio_val;
                    }
                }
            }
            return;
        }

        if incxy == 0 && incxx == 2048 {
            // Fast 1:1 unrotated horizontal span path (exact +1 map pixel per screen pixel).
            for sy in 0..h {
                let py_raw = ((starty + (sy as i64) * incyy) >> 11) as i32;
                if !wrap && (py_raw as u32) >= 512 {
                    continue;
                }
                let my = (py_raw & 511) as usize;
                let tile_row = (my >> 4) << 5;
                let fine_y = my & 15;
                let px0 = ((startx + (sy as i64) * incyx) >> 11) as i32;

                let (sx_start, sx_end) = if wrap {
                    (0usize, w)
                } else {
                    let p64 = i64::from(px0);
                    ((-p64).clamp(0, w as i64) as usize, (512 - p64).clamp(0, w as i64) as usize)
                };
                if sx_start >= sx_end {
                    continue;
                }

                let row_start = sy * w;
                let dst_rgba = &mut fb_pixels[row_start..row_start + w];
                let dst_prio = &mut prio_buf[row_start..row_start + w];
                let mut sx = sx_start;
                while sx < sx_end {
                    let mx = (px0.wrapping_add(sx as i32) & 511) as usize;
                    let fine_x = mx & 15;
                    let span = (16 - fine_x).min(sx_end - sx);
                    let tile_idx = tile_row | (mx >> 4);
                    let raw_code = usize::from(self.ram[tile_idx]);
                    let raw_color = self.ram[tile_idx + 0x400];
                    let fx = self.flipx_enabled && (raw_color & 0x40) != 0;
                    let fy = self.flipy_enabled && (raw_color & 0x80) != 0;
                    let (code, pal_base) = tile_cb(raw_code, raw_color);
                    let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                    let ty = if fy { 15 - fine_y } else { fine_y };
                    let tile_line = &gfx_pixels[wrapped * tile_stride + ty * 16..][..16];
                    let out_rgba = &mut dst_rgba[sx..sx + span];
                    let out_prio = &mut dst_prio[sx..sx + span];

                    if !fx {
                        let src = &tile_line[fine_x..fine_x + span];
                        if opaque {
                            if update_prio {
                                for k in 0..span {
                                    out_rgba[k] = fetch_pal(
                                        palette,
                                        pal_rgba,
                                        pal_pow2,
                                        pal_mask,
                                        pal_base + usize::from(src[k]),
                                    );
                                    out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                                }
                            } else {
                                for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                    *dst = fetch_pal(
                                        palette,
                                        pal_rgba,
                                        pal_pow2,
                                        pal_mask,
                                        pal_base + usize::from(pen),
                                    );
                                }
                            }
                        } else if update_prio {
                            for k in 0..span {
                                let pen = src[k];
                                if pen != 0 {
                                    out_rgba[k] = fetch_pal(
                                        palette,
                                        pal_rgba,
                                        pal_pow2,
                                        pal_mask,
                                        pal_base + usize::from(pen),
                                    );
                                    out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                                }
                            }
                        } else {
                            for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                if pen != 0 {
                                    *dst = fetch_pal(
                                        palette,
                                        pal_rgba,
                                        pal_pow2,
                                        pal_mask,
                                        pal_base + usize::from(pen),
                                    );
                                }
                            }
                        }
                    } else {
                        let start_px = 15 - fine_x;
                        if opaque {
                            for k in 0..span {
                                let pen = tile_line[start_px - k];
                                out_rgba[k] = fetch_pal(
                                    palette,
                                    pal_rgba,
                                    pal_pow2,
                                    pal_mask,
                                    pal_base + usize::from(pen),
                                );
                                if update_prio {
                                    out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                                }
                            }
                        } else {
                            for k in 0..span {
                                let pen = tile_line[start_px - k];
                                if pen != 0 {
                                    out_rgba[k] = fetch_pal(
                                        palette,
                                        pal_rgba,
                                        pal_pow2,
                                        pal_mask,
                                        pal_base + usize::from(pen),
                                    );
                                    if update_prio {
                                        out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                                    }
                                }
                            }
                        }
                    }
                    sx += span;
                }
            }
            return;
        }

        if incxy == 0 {
            // Unrotated zoomed scanlines: py is constant per scanline, cache tile per horizontal span.
            for sy in 0..h {
                let py_raw = ((starty + (sy as i64) * incyy) >> 11) as i32;
                if !wrap && (py_raw as u32) >= 512 {
                    continue;
                }
                let my = (py_raw & 511) as usize;
                let tile_row = (my >> 4) << 5;
                let fine_y = my & 15;
                let mut cx = startx + (sy as i64) * incyx;
                let row_start = sy * w;
                let dst_rgba = &mut fb_pixels[row_start..row_start + w];
                let dst_prio = &mut prio_buf[row_start..row_start + w];

                let mut last_tile_idx = usize::MAX;
                let mut cur_row_off = 0usize;
                let mut cur_fx = false;
                let mut cur_pal_base = 0usize;

                for sx in 0..w {
                    let px_raw = (cx >> 11) as i32;
                    cx += incxx;
                    if !wrap && (px_raw as u32) >= 512 {
                        continue;
                    }
                    let mx = (px_raw & 511) as usize;
                    let tile_idx = tile_row | (mx >> 4);
                    if tile_idx != last_tile_idx {
                        last_tile_idx = tile_idx;
                        let raw_code = usize::from(self.ram[tile_idx]);
                        let raw_color = self.ram[tile_idx + 0x400];
                        cur_fx = self.flipx_enabled && (raw_color & 0x40) != 0;
                        let fy = self.flipy_enabled && (raw_color & 0x80) != 0;
                        let (code, pal_base) = tile_cb(raw_code, raw_color);
                        let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                        let ty = if fy { 15 - fine_y } else { fine_y };
                        cur_row_off = wrapped * tile_stride + ty * 16;
                        cur_pal_base = pal_base;
                    }
                    let tx = if cur_fx { 15 - (mx & 15) } else { mx & 15 };
                    let pen = gfx_pixels[cur_row_off + tx];
                    if pen != 0 || opaque {
                        dst_rgba[sx] = fetch_pal(
                            palette,
                            pal_rgba,
                            pal_pow2,
                            pal_mask,
                            cur_pal_base + usize::from(pen),
                        );
                        if update_prio {
                            dst_prio[sx] = (dst_prio[sx] & prio_mask) | prio_val;
                        }
                    }
                }
            }
            return;
        }

        // General rotated affine path with per-tile caching along each scanline.
        for sy in 0..h {
            let mut cx = startx + (sy as i64) * incyx;
            let mut cy = starty + (sy as i64) * incyy;
            let row_start = sy * w;
            let dst_rgba = &mut fb_pixels[row_start..row_start + w];
            let dst_prio = &mut prio_buf[row_start..row_start + w];

            let mut last_tile_idx = usize::MAX;
            let mut cur_tile_off = 0usize;
            let mut cur_fx = false;
            let mut cur_fy = false;
            let mut cur_pal_base = 0usize;

            for sx in 0..w {
                let px_raw = (cx >> 11) as i32;
                let py_raw = (cy >> 11) as i32;
                cx += incxx;
                cy += incxy;

                if !wrap && ((px_raw as u32) >= 512 || (py_raw as u32) >= 512) {
                    continue;
                }
                let mx = (px_raw & 511) as usize;
                let my = (py_raw & 511) as usize;
                let tile_idx = ((my >> 4) << 5) | (mx >> 4);
                if tile_idx != last_tile_idx {
                    last_tile_idx = tile_idx;
                    let raw_code = usize::from(self.ram[tile_idx]);
                    let raw_color = self.ram[tile_idx + 0x400];
                    cur_fx = self.flipx_enabled && (raw_color & 0x40) != 0;
                    cur_fy = self.flipy_enabled && (raw_color & 0x80) != 0;
                    let (code, pal_base) = tile_cb(raw_code, raw_color);
                    let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                    cur_tile_off = wrapped * tile_stride;
                    cur_pal_base = pal_base;
                }
                let tx = if cur_fx { 15 - (mx & 15) } else { mx & 15 };
                let ty = if cur_fy { 15 - (my & 15) } else { my & 15 };
                let pen = gfx_pixels[cur_tile_off + ty * 16 + tx];
                if pen != 0 || opaque {
                    dst_rgba[sx] = fetch_pal(
                        palette,
                        pal_rgba,
                        pal_pow2,
                        pal_mask,
                        cur_pal_base + usize::from(pen),
                    );
                    if update_prio {
                        dst_prio[sx] = (dst_prio[sx] & prio_mask) | prio_val;
                    }
                }
            }
        }
    }
}

impl Stateful for K051316 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        io.bytes(&mut self.ctrlram);
        self.wrap.state(io);
        self.readout_enabled.state(io);
        self.flipx_enabled.state(io);
        self.flipy_enabled.state(io);
    }
}

// ---------------------------------------------------------------------------
// K053936: PSAC2 (16-bit affine + per-scanline super ROZ)
// ---------------------------------------------------------------------------

/// Konami `053936` PSAC2 coordinate generator (simple affine + per-scanline super mode).
#[derive(Clone)]
pub struct K053936 {
    /// 16 control words (`0..0x20`).
    pub ctrl: [u16; 0x20],
    /// Per-scanline control RAM (`0x4000` words = 4096 x 4 words).
    pub linectrl: Vec<u16>,
    /// Wraparound enable.
    pub wrap: bool,
    /// Horizontal screen offset.
    pub xoff: i32,
    /// Vertical screen offset.
    pub yoff: i32,
}

impl Default for K053936 {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl K053936 {
    /// Creates a reset `K053936` with `(xoff, yoff)`.
    #[must_use]
    pub fn new(xoff: i32, yoff: i32) -> Self {
        Self { ctrl: [0; 0x20], linectrl: vec![0; 0x4000], wrap: false, xoff, yoff }
    }

    /// Resets control registers and line RAM.
    pub fn reset(&mut self) {
        self.ctrl = [0; 0x20];
        self.linectrl.fill(0);
    }

    /// Reads 16-bit control register.
    #[inline]
    #[must_use]
    pub fn ctrl_r(&self, offset: usize) -> u16 {
        self.ctrl[offset & 0x1F]
    }

    /// Writes 16-bit control register.
    #[inline]
    pub fn ctrl_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.ctrl[offset & 0x1F];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// Reads 16-bit line control RAM.
    #[inline]
    #[must_use]
    pub fn linectrl_r(&self, offset: usize) -> u16 {
        self.linectrl[offset & 0x3FFF]
    }

    /// Writes 16-bit line control RAM.
    #[inline]
    pub fn linectrl_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.linectrl[offset & 0x3FFF];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// Where screen line `y` starts in the map at its pixel `x`, and the step to the next pixel:
    /// `[x, y, step x, step y]` with 11 fraction bits.
    #[must_use]
    pub fn line(&self, x: i32, y: i32) -> [i64; 4] {
        let word = |v: u16| i64::from(v as i16);
        let by = |bit: u16| if self.ctrl[6] & bit != 0 { 256 } else { 1 };
        let across = i64::from(x - self.xoff);
        if self.ctrl[7] & 0x0040 != 0 {
            let line = &self.linectrl[((y - self.yoff) & 0x1FF) as usize * 4..][..4];
            let (dx, dy) = (word(line[2]) * by(0x8000), word(line[3]) * by(0x0080));
            return [
                word(line[0].wrapping_add(self.ctrl[0])) * 256 + across * dx,
                word(line[1].wrapping_add(self.ctrl[1])) * 256 + across * dy,
                dx,
                dy,
            ];
        }
        let down = i64::from(y - self.yoff) * by(0x4000);
        let (dx, dy) = (word(self.ctrl[4]) * by(0x0040), word(self.ctrl[5]) * by(0x0040));
        [
            word(self.ctrl[0]) * 256 + down * word(self.ctrl[2]) + across * dx,
            word(self.ctrl[1]) * 256 + down * word(self.ctrl[3]) + across * dy,
            dx,
            dy,
        ]
    }

    /// Renders a caller-supplied pixel source `sample_pixel(mx, my) -> Option<[u8; 4]>`
    /// of virtual dimensions `(map_w, map_h)` (powers of two) onto `surface`.
    #[allow(clippy::too_many_arguments)]
    pub fn zoom_draw<F>(
        &self,
        surface: &mut KonamiSurface,
        clip: ClipRect,
        map_w: i32,
        map_h: i32,
        prio_val: u8,
        prio_mask: u8,
        mut sample_pixel: F,
    ) where
        F: FnMut(usize, usize) -> Option<[u8; 4]>,
    {
        let clip_c = clip.intersect(surface.full_clip());
        if clip_c.is_empty() || map_w <= 0 || map_h <= 0 {
            return;
        }
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;
        let surf_w = surface.width as usize;
        let origin_x = surface.origin_x;
        let origin_y = surface.origin_y;
        let x0 = clip_c.min_x as usize;
        let x1 = clip_c.max_x as usize;
        let span_w = x1 - x0;
        let wrap = self.wrap;
        let update_prio = !(prio_mask == 0xFF && prio_val == 0);
        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio_buf = &mut surface.prio;

        if (self.ctrl[7] & 0x0040) != 0 {
            // Super mode (per-scanline affine parameters from linectrl)
            for sy in clip_c.min_y..clip_c.max_y {
                let vy = sy + origin_y;
                let line_idx = (((vy - self.yoff) & 0x1FF) as usize) * 4;
                let mut startx =
                    i64::from(self.linectrl[line_idx].wrapping_add(self.ctrl[0]) as i16) * 256;
                let mut starty =
                    i64::from(self.linectrl[line_idx + 1].wrapping_add(self.ctrl[1]) as i16) * 256;
                let mut incxx = i64::from(self.linectrl[line_idx + 2] as i16);
                let mut incxy = i64::from(self.linectrl[line_idx + 3] as i16);
                if (self.ctrl[6] & 0x8000) != 0 {
                    incxx *= 256;
                }
                if (self.ctrl[6] & 0x0080) != 0 {
                    incxy *= 256;
                }
                startx -= i64::from(self.xoff) * incxx;
                starty -= i64::from(self.xoff) * incxy;

                let vx0 = clip_c.min_x + origin_x;
                let mut cx = startx + i64::from(vx0) * incxx;
                let mut cy = starty + i64::from(vx0) * incxy;
                let row_start = (sy as usize) * surf_w + x0;
                let dst_rgba = &mut fb_pixels[row_start..row_start + span_w];
                let dst_prio = &mut prio_buf[row_start..row_start + span_w];
                for k in 0..span_w {
                    let px_raw = (cx >> 11) as i32;
                    let py_raw = (cy >> 11) as i32;
                    cx += incxx;
                    cy += incxy;
                    if !wrap && ((px_raw & !w_mask) != 0 || (py_raw & !h_mask) != 0) {
                        continue;
                    }
                    let mx = (px_raw & w_mask) as usize;
                    let my = (py_raw & h_mask) as usize;
                    if let Some(rgba) = sample_pixel(mx, my) {
                        dst_rgba[k] = rgba;
                        if update_prio {
                            dst_prio[k] = (dst_prio[k] & prio_mask) | prio_val;
                        }
                    }
                }
            }
        } else {
            // Simple mode (whole-screen affine)
            let mut startx = i64::from(self.ctrl[0] as i16) * 256;
            let mut starty = i64::from(self.ctrl[1] as i16) * 256;
            let mut incyx = i64::from(self.ctrl[2] as i16);
            let mut incyy = i64::from(self.ctrl[3] as i16);
            let mut incxx = i64::from(self.ctrl[4] as i16);
            let mut incxy = i64::from(self.ctrl[5] as i16);
            if (self.ctrl[6] & 0x4000) != 0 {
                incyx *= 256;
                incyy *= 256;
            }
            if (self.ctrl[6] & 0x0040) != 0 {
                incxx *= 256;
                incxy *= 256;
            }
            startx -= i64::from(self.yoff) * incyx + i64::from(self.xoff) * incxx;
            starty -= i64::from(self.yoff) * incyy + i64::from(self.xoff) * incxy;
            let vx0 = clip_c.min_x + origin_x;

            for sy in clip_c.min_y..clip_c.max_y {
                let vy = sy + origin_y;
                let mut cx = startx + i64::from(vy) * incyx + i64::from(vx0) * incxx;
                let mut cy = starty + i64::from(vy) * incyy + i64::from(vx0) * incxy;
                let row_start = (sy as usize) * surf_w + x0;
                let dst_rgba = &mut fb_pixels[row_start..row_start + span_w];
                let dst_prio = &mut prio_buf[row_start..row_start + span_w];
                for k in 0..span_w {
                    let px_raw = (cx >> 11) as i32;
                    let py_raw = (cy >> 11) as i32;
                    cx += incxx;
                    cy += incxy;
                    if !wrap && ((px_raw & !w_mask) != 0 || (py_raw & !h_mask) != 0) {
                        continue;
                    }
                    let mx = (px_raw & w_mask) as usize;
                    let my = (py_raw & h_mask) as usize;
                    if let Some(rgba) = sample_pixel(mx, my) {
                        dst_rgba[k] = rgba;
                        if update_prio {
                            dst_prio[k] = (dst_prio[k] & prio_mask) | prio_val;
                        }
                    }
                }
            }
        }
    }

    /// Fast tile-cached renderer for 16x16-tiled `K053936` ROZ playfields.
    ///
    /// `tile_cb(tx, ty) -> (code, pal_base, flip_x, flip_y)` is invoked only when the
    /// sampled 16x16 tile changes along a scanline, avoiding redundant tilemap/GFX/palette
    /// lookups and supporting direct in-place alpha blending without temporary surfaces.
    pub fn zoom_draw_tiled<F>(
        &self,
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        params: K053936DrawParams,
        mut tile_cb: F,
    ) where
        F: FnMut(usize, usize) -> (usize, usize, bool, bool),
    {
        let tile_stride = gfx.width * gfx.height;
        let clip_c = params.clip.intersect(surface.full_clip());
        if clip_c.is_empty()
            || params.map_w <= 0
            || params.map_h <= 0
            || gfx.count == 0
            || tile_stride < 256
        {
            return;
        }
        let w_mask = params.map_w - 1;
        let h_mask = params.map_h - 1;
        let surf_w = surface.width as usize;
        let origin_x = surface.origin_x;
        let origin_y = surface.origin_y;
        let x0 = clip_c.min_x as usize;
        let x1 = clip_c.max_x as usize;
        let span_w = x1 - x0;
        let gfx_count = gfx.count;
        let gfx_pow2 = gfx_count.is_power_of_two();
        let gfx_mask = gfx_count - 1;
        let gfx_pixels = gfx.pixels.as_slice();
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let wrap = self.wrap;
        let opaque = params.opaque;
        let prio_val = params.prio_val;
        let prio_mask = params.prio_mask;
        let update_prio = !(prio_mask == 0xFF && prio_val == 0);
        let use_alpha = params.alpha < 255 || params.additive;
        let alpha = params.alpha;
        let additive = params.additive;
        let map_clip = params.map_clip;
        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio_buf = &mut surface.prio;

        let mut render_line = |sy: i32, mut cx: i64, mut cy: i64, incxx: i64, incxy: i64| {
            let row_start = (sy as usize) * surf_w + x0;
            let dst_rgba = &mut fb_pixels[row_start..row_start + span_w];
            let dst_prio = &mut prio_buf[row_start..row_start + span_w];

            if incxy == 0 {
                let py_raw = (cy >> 11) as i32;
                if !wrap && (py_raw & !h_mask) != 0 {
                    return;
                }
                let my = (py_raw & h_mask) as usize;
                if let Some((_, _, c_miny, c_maxy)) = map_clip
                    && ((my as i32) < c_miny || (my as i32) > c_maxy)
                {
                    return;
                }
                let ty = my >> 4;
                let fine_y = my & 15;

                if incxx == 0 {
                    let px_raw = (cx >> 11) as i32;
                    if !wrap && (px_raw & !w_mask) != 0 {
                        return;
                    }
                    let mx = (px_raw & w_mask) as usize;
                    if let Some((c_minx, c_maxx, _, _)) = map_clip
                        && ((mx as i32) < c_minx || (mx as i32) > c_maxx)
                    {
                        return;
                    }
                    let (code, pal_base, fx, fy) = tile_cb(mx >> 4, ty);
                    let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                    let lx = if fx { 15 - (mx & 15) } else { mx & 15 };
                    let ly = if fy { 15 - fine_y } else { fine_y };
                    let pen = gfx_pixels[wrapped * tile_stride + ly * 16 + lx];
                    if pen == 0 && !opaque {
                        return;
                    }
                    let rgba = fetch_pal(
                        palette,
                        pal_rgba,
                        pal_pow2,
                        pal_mask,
                        pal_base + usize::from(pen),
                    );
                    if !use_alpha {
                        dst_rgba.fill(rgba);
                    } else {
                        for dst in dst_rgba.iter_mut() {
                            *dst = alpha_blend(*dst, rgba, alpha, additive);
                        }
                    }
                    if update_prio {
                        for p in dst_prio.iter_mut() {
                            *p = (*p & prio_mask) | prio_val;
                        }
                    }
                    return;
                }

                if incxx == 2048 && map_clip.is_none() && !use_alpha {
                    // 1:1 unscaled horizontal span path (16 pixels per tile lookup).
                    let px0 = (cx >> 11) as i32;
                    let (k_start, k_end) = if wrap {
                        (0usize, span_w)
                    } else {
                        let p64 = i64::from(px0);
                        let mw64 = i64::from(params.map_w);
                        (
                            (-p64).clamp(0, span_w as i64) as usize,
                            (mw64 - p64).clamp(0, span_w as i64) as usize,
                        )
                    };
                    let mut k = k_start;
                    while k < k_end {
                        let mx = (px0.wrapping_add(k as i32) & w_mask) as usize;
                        let fine_x = mx & 15;
                        let run = (16 - fine_x).min(k_end - k);
                        let (code, pal_base, fx, fy) = tile_cb(mx >> 4, ty);
                        let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                        let ly = if fy { 15 - fine_y } else { fine_y };
                        let tile_line = &gfx_pixels[wrapped * tile_stride + ly * 16..][..16];
                        let out_rgba = &mut dst_rgba[k..k + run];
                        let out_prio = &mut dst_prio[k..k + run];
                        if !fx {
                            let src = &tile_line[fine_x..fine_x + run];
                            if opaque {
                                if update_prio {
                                    for j in 0..run {
                                        out_rgba[j] = fetch_pal(
                                            palette,
                                            pal_rgba,
                                            pal_pow2,
                                            pal_mask,
                                            pal_base + usize::from(src[j]),
                                        );
                                        out_prio[j] = (out_prio[j] & prio_mask) | prio_val;
                                    }
                                } else {
                                    for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                        *dst = fetch_pal(
                                            palette,
                                            pal_rgba,
                                            pal_pow2,
                                            pal_mask,
                                            pal_base + usize::from(pen),
                                        );
                                    }
                                }
                            } else if update_prio {
                                for j in 0..run {
                                    let pen = src[j];
                                    if pen != 0 {
                                        out_rgba[j] = fetch_pal(
                                            palette,
                                            pal_rgba,
                                            pal_pow2,
                                            pal_mask,
                                            pal_base + usize::from(pen),
                                        );
                                        out_prio[j] = (out_prio[j] & prio_mask) | prio_val;
                                    }
                                }
                            } else {
                                for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                    if pen != 0 {
                                        *dst = fetch_pal(
                                            palette,
                                            pal_rgba,
                                            pal_pow2,
                                            pal_mask,
                                            pal_base + usize::from(pen),
                                        );
                                    }
                                }
                            }
                        } else {
                            let start_px = 15 - fine_x;
                            for j in 0..run {
                                let pen = tile_line[start_px - j];
                                if pen != 0 || opaque {
                                    out_rgba[j] = fetch_pal(
                                        palette,
                                        pal_rgba,
                                        pal_pow2,
                                        pal_mask,
                                        pal_base + usize::from(pen),
                                    );
                                    if update_prio {
                                        out_prio[j] = (out_prio[j] & prio_mask) | prio_val;
                                    }
                                }
                            }
                        }
                        k += run;
                    }
                    return;
                }

                // General horizontal zoom with per-tile caching along scanline.
                let mut last_tx = usize::MAX;
                let mut cur_row_off = 0usize;
                let mut cur_fx = false;
                let mut cur_pal_base = 0usize;

                for k in 0..span_w {
                    let px_raw = (cx >> 11) as i32;
                    cx += incxx;
                    if !wrap && (px_raw & !w_mask) != 0 {
                        continue;
                    }
                    let mx = (px_raw & w_mask) as usize;
                    if let Some((c_minx, c_maxx, _, _)) = map_clip
                        && ((mx as i32) < c_minx || (mx as i32) > c_maxx)
                    {
                        continue;
                    }
                    let tx = mx >> 4;
                    if tx != last_tx {
                        last_tx = tx;
                        let (code, pal_base, fx, fy) = tile_cb(tx, ty);
                        let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                        let ly = if fy { 15 - fine_y } else { fine_y };
                        cur_row_off = wrapped * tile_stride + ly * 16;
                        cur_fx = fx;
                        cur_pal_base = pal_base;
                    }
                    let lx = if cur_fx { 15 - (mx & 15) } else { mx & 15 };
                    let pen = gfx_pixels[cur_row_off + lx];
                    if pen != 0 || opaque {
                        let rgba = fetch_pal(
                            palette,
                            pal_rgba,
                            pal_pow2,
                            pal_mask,
                            cur_pal_base + usize::from(pen),
                        );
                        if !use_alpha {
                            dst_rgba[k] = rgba;
                        } else {
                            dst_rgba[k] = alpha_blend(dst_rgba[k], rgba, alpha, additive);
                        }
                        if update_prio {
                            dst_prio[k] = (dst_prio[k] & prio_mask) | prio_val;
                        }
                    }
                }
                return;
            }

            // Rotated affine scanline with per-tile caching.
            let mut last_key = usize::MAX;
            let mut cur_tile_off = 0usize;
            let mut cur_fx = false;
            let mut cur_fy = false;
            let mut cur_pal_base = 0usize;

            for k in 0..span_w {
                let px_raw = (cx >> 11) as i32;
                let py_raw = (cy >> 11) as i32;
                cx += incxx;
                cy += incxy;
                if !wrap && ((px_raw & !w_mask) != 0 || (py_raw & !h_mask) != 0) {
                    continue;
                }
                let mx = (px_raw & w_mask) as usize;
                let my = (py_raw & h_mask) as usize;
                if let Some((c_minx, c_maxx, c_miny, c_maxy)) = map_clip {
                    let ix = mx as i32;
                    let iy = my as i32;
                    if ix < c_minx || ix > c_maxx || iy < c_miny || iy > c_maxy {
                        continue;
                    }
                }
                let tx = mx >> 4;
                let ty = my >> 4;
                let key = (ty << 16) | tx;
                if key != last_key {
                    last_key = key;
                    let (code, pal_base, fx, fy) = tile_cb(tx, ty);
                    let wrapped = if gfx_pow2 { code & gfx_mask } else { code % gfx_count };
                    cur_tile_off = wrapped * tile_stride;
                    cur_fx = fx;
                    cur_fy = fy;
                    cur_pal_base = pal_base;
                }
                let lx = if cur_fx { 15 - (mx & 15) } else { mx & 15 };
                let ly = if cur_fy { 15 - (my & 15) } else { my & 15 };
                let pen = gfx_pixels[cur_tile_off + ly * 16 + lx];
                if pen != 0 || opaque {
                    let rgba = fetch_pal(
                        palette,
                        pal_rgba,
                        pal_pow2,
                        pal_mask,
                        cur_pal_base + usize::from(pen),
                    );
                    if !use_alpha {
                        dst_rgba[k] = rgba;
                    } else {
                        dst_rgba[k] = alpha_blend(dst_rgba[k], rgba, alpha, additive);
                    }
                    if update_prio {
                        dst_prio[k] = (dst_prio[k] & prio_mask) | prio_val;
                    }
                }
            }
        };

        let vx0 = clip_c.min_x + origin_x;
        if (self.ctrl[7] & 0x0040) != 0 {
            // Super mode (per-scanline affine parameters from linectrl)
            for sy in clip_c.min_y..clip_c.max_y {
                let vy = sy + origin_y;
                let line_idx = (((vy - self.yoff) & 0x1FF) as usize) * 4;
                let mut startx =
                    i64::from(self.linectrl[line_idx].wrapping_add(self.ctrl[0]) as i16) * 256;
                let mut starty =
                    i64::from(self.linectrl[line_idx + 1].wrapping_add(self.ctrl[1]) as i16) * 256;
                let mut incxx = i64::from(self.linectrl[line_idx + 2] as i16);
                let mut incxy = i64::from(self.linectrl[line_idx + 3] as i16);
                if (self.ctrl[6] & 0x8000) != 0 {
                    incxx *= 256;
                }
                if (self.ctrl[6] & 0x0080) != 0 {
                    incxy *= 256;
                }
                startx -= i64::from(self.xoff) * incxx;
                starty -= i64::from(self.xoff) * incxy;

                let cx = startx + i64::from(vx0) * incxx;
                let cy = starty + i64::from(vx0) * incxy;
                render_line(sy, cx, cy, incxx, incxy);
            }
        } else {
            // Simple mode (whole-screen affine)
            let mut startx = i64::from(self.ctrl[0] as i16) * 256;
            let mut starty = i64::from(self.ctrl[1] as i16) * 256;
            let mut incyx = i64::from(self.ctrl[2] as i16);
            let mut incyy = i64::from(self.ctrl[3] as i16);
            let mut incxx = i64::from(self.ctrl[4] as i16);
            let mut incxy = i64::from(self.ctrl[5] as i16);
            if (self.ctrl[6] & 0x4000) != 0 {
                incyx *= 256;
                incyy *= 256;
            }
            if (self.ctrl[6] & 0x0040) != 0 {
                incxx *= 256;
                incxy *= 256;
            }
            startx -= i64::from(self.yoff) * incyx + i64::from(self.xoff) * incxx;
            starty -= i64::from(self.yoff) * incyy + i64::from(self.xoff) * incxy;

            for sy in clip_c.min_y..clip_c.max_y {
                let vy = sy + origin_y;
                let cx = startx + i64::from(vy) * incyx + i64::from(vx0) * incxx;
                let cy = starty + i64::from(vy) * incyy + i64::from(vx0) * incxy;
                render_line(sy, cx, cy, incxx, incxy);
            }
        }
    }
}

impl Stateful for K053936 {
    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(io, &mut self.ctrl);
        state_u16_slice(io, &mut self.linectrl);
        self.wrap.state(io);
    }
}

// ---------------------------------------------------------------------------
// K053250: LVC (Line Video Controller for Xexex / Mystical Warriors / Metamorphic Force)
// ---------------------------------------------------------------------------

/// Konami `053250` LVC scaled scanline road/background generator.
#[derive(Clone)]
pub struct K053250 {
    /// 24 KiB RAM (`0x3000` words).
    pub ram: Vec<u16>,
    /// 8 control registers.
    pub regs: [u8; 8],
    /// Active double-buffer page (`0` or `1`).
    pub page: usize,
    /// Horizontal screen offset.
    pub offx: i32,
    /// Vertical screen offset.
    pub offy: i32,
    /// Unpacked 4-bit nibbles from LVC ROM.
    unpacked_rom: Vec<u8>,
}

impl Default for K053250 {
    fn default() -> Self {
        Self::new(&[], 0, 0)
    }
}

impl K053250 {
    /// Creates a `K053250` unpacking `rom` into 4-bit nibbles.
    #[must_use]
    pub fn new(rom: &[u8], offx: i32, offy: i32) -> Self {
        let mut unpacked_rom = Vec::with_capacity(rom.len() * 2);
        for &b in rom {
            unpacked_rom.push(b >> 4);
            unpacked_rom.push(b & 0x0F);
        }
        Self { ram: vec![0; 0x3000], regs: [0; 8], page: 0, offx, offy, unpacked_rom }
    }

    /// Resets RAM and registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.regs = [0; 8];
        self.page = 0;
    }

    /// Writes register (`0..8`).
    #[inline]
    pub fn reg_w(&mut self, offset: usize, data: u8) {
        let idx = offset & 7;
        self.regs[idx] = data;
        if idx == 4 {
            self.page = usize::from((data & 0x40) != 0);
        }
    }

    /// Reads 16-bit RAM (`0..0x3000`).
    #[inline]
    #[must_use]
    pub fn ram_r(&self, offset: usize) -> u16 {
        self.ram[offset % self.ram.len()]
    }

    /// Writes 16-bit RAM (`0..0x3000`).
    #[inline]
    pub fn ram_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let idx = offset % self.ram.len();
        self.ram[idx] = (self.ram[idx] & !mem_mask) | (data & mem_mask);
    }

    /// Renders the `K053250` LVC layer onto `surface` with palette base `colorbase` (in 16-color units).
    pub fn draw(
        &self,
        surface: &mut KonamiSurface,
        palette: &KonamiPalette,
        colorbase: usize,
        prio_val: u8,
        prio_mask: u8,
    ) {
        if self.unpacked_rom.is_empty() {
            return;
        }
        let buf_base = if self.page != 0 { 0x2800 } else { 0x2000 };
        let w = surface.width as usize;
        let h = surface.height as i32;
        let origin_x = surface.origin_x;
        let origin_y = surface.origin_y;
        let rom = self.unpacked_rom.as_slice();
        let rom_len = rom.len();
        let rom_pow2 = rom_len.is_power_of_two();
        let rom_mask = rom_len - 1;
        let pal_rgba = palette.rgba.as_slice();
        let pal_len = pal_rgba.len();
        let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
        let pal_mask = pal_len.wrapping_sub(1);
        let update_prio = !(prio_mask == 0xFF && prio_val == 0);
        let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio_buf = &mut surface.prio;

        for sy in 0..h {
            let line = (sy + origin_y - self.offy) as usize;
            if line >= 512 {
                continue;
            }
            let entry = buf_base + line * 4;
            if entry + 3 >= self.ram.len() {
                continue;
            }
            let w0 = self.ram[entry];
            let w1 = self.ram[entry + 1];
            let w2 = self.ram[entry + 2];
            let w3 = self.ram[entry + 3];
            let zoom = i32::from(w1 & 0x0FFF);
            if zoom == 0 {
                continue;
            }
            let src_line = usize::from(w0 & 0x0FFF);
            let scroll = i32::from(w2 as i16);
            let pal_base = (colorbase + usize::from((w3 >> 8) & 0x0F)) * 16;
            let src_base =
                if rom_pow2 { (src_line * 512) & rom_mask } else { (src_line * 512) % rom_len };
            let row_start = (sy as usize) * w;
            let dst_rgba = &mut fb_pixels[row_start..row_start + w];
            let dst_prio = &mut prio_buf[row_start..row_start + w];

            for sx in 0..w {
                let vx = (sx as i32) + origin_x - self.offx;
                let src_x = ((vx.wrapping_add(scroll)) * zoom) >> 6;
                let tx = (src_x & 511) as usize;
                let r_idx =
                    if rom_pow2 { (src_base + tx) & rom_mask } else { (src_base + tx) % rom_len };
                let pen = rom[r_idx];
                if pen == 0 {
                    continue;
                }
                dst_rgba[sx] =
                    fetch_pal(palette, pal_rgba, pal_pow2, pal_mask, pal_base + usize::from(pen));
                if update_prio {
                    dst_prio[sx] = (dst_prio[sx] & prio_mask) | prio_val;
                }
            }
        }
    }
}

impl Stateful for K053250 {
    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(io, &mut self.ram);
        io.bytes(&mut self.regs);
        let mut p = self.page as u8;
        p.state(io);
        self.page = usize::from(p);
    }
}
