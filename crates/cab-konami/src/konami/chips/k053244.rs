//! Konami `053244` / `053245` 128-sprite generator with mirror, zoom, shadow, and ROM readback.
//!
//! Hardware register layout, sprite format, mirror/zoom math, and ROM readback are derived
//! from audited MAME `mame0289` (`k053244_k053245.cpp`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::k051960::blit_16x16_scaled;
use super::{ClipRect, GfxBank, KonamiPalette, KonamiSurface, state_u16_slice};

/// Decoded sprite attributes returned by a board's `K053244` callback.
#[derive(Clone, Copy, Debug, Default)]
pub struct K053244Sprite {
    /// Final sprite tile index.
    pub code: usize,
    /// Palette base color index (in `gfx.granularity` units: `16` for 4bpp, `64` for 6bpp).
    pub color: usize,
    /// MAME `priority_mask` bitmask.
    pub prio_mask: u32,
}

/// Konami `053244` / `053245` sprite generator.
#[derive(Clone)]
pub struct K053244 {
    /// Live 2 KiB sprite RAM (1024 x `u16` = 128 x 8-word entries).
    pub ram: Vec<u16>,
    /// Buffered 2 KiB sprite RAM updated via register `0x06`.
    pub buffer: Vec<u16>,
    /// 16 `K053244` 8-bit control registers.
    pub regs: [u8; 16],
    /// External ROM bank selector (used by `tmnt2`, `asterix`, `prmrsocr` ROM test).
    pub rombank: usize,
    /// Optional Z-code rejection filter (`-1` = disabled).
    pub z_rejection: i32,
    /// Horizontal sprite placement offset.
    pub dx: i32,
    /// Vertical sprite placement offset.
    pub dy: i32,
}

impl Default for K053244 {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl K053244 {
    /// Creates a reset `K053244` with board-specific `(dx, dy)` offsets.
    #[must_use]
    pub fn new(dx: i32, dy: i32) -> Self {
        Self {
            ram: vec![0; 0x400],
            buffer: vec![0; 0x400],
            regs: [0; 16],
            rombank: 0,
            z_rejection: -1,
            dx,
            dy,
        }
    }

    /// Resets RAM and registers while keeping `(dx, dy)`.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.buffer.fill(0);
        self.regs = [0; 16];
        self.rombank = 0;
        self.z_rejection = -1;
    }

    /// Sets external ROM readback bank (`bankselect`).
    #[inline]
    pub fn set_rombank(&mut self, bank: usize) {
        self.rombank = bank;
    }

    /// Sets Z-code rejection value (`-1` disables).
    #[inline]
    pub fn set_z_rejection(&mut self, zcode: i32) {
        self.z_rejection = zcode;
    }

    /// Copies live `ram` into internal `buffer` (register `0x06`).
    #[inline]
    pub fn update_buffer(&mut self) {
        self.buffer.copy_from_slice(&self.ram);
    }

    /// Clears active flags in `buffer` (register `0x07`).
    #[inline]
    pub fn clear_buffer(&mut self) {
        for i in (0..self.buffer.len()).step_by(8) {
            self.buffer[i] = 0;
        }
    }

    /// 16-bit read from `K053245` sprite RAM (`0..0x400`).
    #[inline]
    #[must_use]
    pub fn ram_word_r(&self, word_offset: usize) -> u16 {
        self.ram[word_offset & 0x3FF]
    }

    /// 16-bit write to `K053245` sprite RAM (`0..0x400`).
    #[inline]
    pub fn ram_word_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.ram[word_offset & 0x3FF];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// 8-bit big-endian read from `K053245` sprite RAM (`0..0x800`).
    #[inline]
    #[must_use]
    pub fn ram_r(&self, offset: usize) -> u8 {
        let w = self.ram[(offset >> 1) & 0x3FF];
        if (offset & 1) != 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
    }

    /// 8-bit big-endian write to `K053245` sprite RAM (`0..0x800`).
    #[inline]
    pub fn ram_w(&mut self, offset: usize, data: u8) {
        let slot = &mut self.ram[(offset >> 1) & 0x3FF];
        if (offset & 1) != 0 {
            *slot = (*slot & 0xFF00) | u16::from(data);
        } else {
            *slot = (*slot & 0x00FF) | (u16::from(data) << 8);
        }
    }

    /// 8-bit read from `K053244` control / ROM-readback registers (`0..16`).
    pub fn reg_r(&mut self, offset: usize, sprite_rom: &[u8]) -> u8 {
        match offset & 0x0F {
            0x06 => {
                self.update_buffer();
                0
            }
            0x07 => {
                self.clear_buffer();
                0
            }
            0x0C..=0x0F => {
                if sprite_rom.is_empty() {
                    return 0;
                }
                let addr = ((self.rombank << 19)
                    | (usize::from(self.regs[11] & 0x07) << 18)
                    | (usize::from(self.regs[8]) << 10)
                    | (usize::from(self.regs[9]) << 2)
                    | ((offset & 3) ^ 1))
                    & (sprite_rom.len() - 1);
                sprite_rom[addr]
            }
            _ => 0,
        }
    }

    /// 8-bit write to `K053244` control registers (`0..16`).
    pub fn reg_w(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        self.regs[idx] = data;
        match idx {
            0x06 => self.update_buffer(),
            0x07 => self.clear_buffer(),
            _ => {}
        }
    }

    /// Draws all active sprites in `buffer` onto `surface`.
    ///
    /// `sprite_cb(code, color_byte) -> K053244Sprite`.
    pub fn draw_sprites<F>(
        &self,
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        mut sprite_cb: F,
    ) where
        F: FnMut(usize, u8) -> K053244Sprite,
    {
        if gfx.count == 0 {
            return;
        }
        let flip_screen_x = (self.regs[5] & 0x01) != 0;
        let flip_screen_y = (self.regs[5] & 0x02) != 0;
        let spriteoffs_x = i32::from(i16::from_be_bytes([self.regs[0], self.regs[1]]));
        let spriteoffs_y = i32::from(i16::from_be_bytes([self.regs[2], self.regs[3]]));

        let mut sorted = [-1i32; 128];
        for offs in (0..0x400).step_by(8) {
            let w0 = self.buffer[offs];
            if (w0 & 0x8000) != 0 {
                let pri_code = usize::from(w0 & 0x007F);
                if offs != 0 && (pri_code as i32) == self.z_rejection {
                    continue;
                }
                if sorted[pri_code] == -1 {
                    sorted[pri_code] = offs as i32;
                }
            }
        }

        let full_clip = surface.full_clip();
        let shadow_pen = (gfx.granularity - 1) as u8;

        for pri_code in (0..128).rev() {
            let offs_i = sorted[pri_code];
            if offs_i < 0 {
                continue;
            }
            let offs = offs_i as usize;
            let w0 = self.buffer[offs];
            let raw_code = usize::from(self.buffer[offs + 1]);
            // Convert 8x8 tile ordering per MAME k053244_k053245.cpp
            let code_remapped = (raw_code & 0xFFE1)
                + ((raw_code & 0x0010) >> 2)
                + ((raw_code & 0x0008) << 1)
                + ((raw_code & 0x0004) >> 1)
                + ((raw_code & 0x0002) << 2);
            let w6 = self.buffer[offs + 6];
            let info = sprite_cb(code_remapped, (w6 & 0xFF) as u8);

            let size = usize::from((w0 & 0x0F00) >> 8);
            let w = 1usize << (size & 3);
            let h = 1usize << ((size >> 2) & 3);

            let raw_zy = i32::from(self.buffer[offs + 4]);
            if raw_zy > 0x2000 {
                continue;
            }
            let zoomy = if raw_zy != 0 { (0x400000 + raw_zy / 2) / raw_zy } else { 0x800000 };
            let zoomx = if (w0 & 0x4000) == 0 {
                let raw_zx = i32::from(self.buffer[offs + 5]);
                if raw_zx > 0x2000 {
                    continue;
                }
                if raw_zx != 0 { (0x400000 + raw_zx / 2) / raw_zx } else { 0x800000 }
            } else {
                zoomy
            };

            let mut ox = i32::from(self.buffer[offs + 3]) + spriteoffs_x - 96 + self.dx;
            let mut oy = i32::from(self.buffer[offs + 2]) + self.dy;

            let mut flipx = (w0 & 0x1000) != 0;
            let mut flipy = (w0 & 0x2000) != 0;
            let mirrorx = (w6 & 0x0100) != 0;
            if mirrorx {
                flipx = false;
            }
            let mirrory = (w6 & 0x0200) != 0;
            let shadow = (w6 & 0x0080) != 0;

            if flip_screen_x {
                ox = 320 - ox;
                if !mirrorx {
                    flipx = !flipx;
                }
            }
            if flip_screen_y {
                oy = -oy;
                if !mirrory {
                    flipy = !flipy;
                }
            }

            ox = (ox + 0x5D) & 0x3FF;
            if ox >= 768 {
                ox -= 1024;
            }
            oy = (-(oy + spriteoffs_y + 0x07)) & 0x3FF;
            if oy >= 640 {
                oy -= 1024;
            }

            let spr_clip = ClipRect {
                min_x: ox - 0x200 - surface.origin_x,
                max_x: ox + 0x200 - surface.origin_x,
                min_y: oy - 0x100 - surface.origin_y,
                max_y: oy + 0x100 - surface.origin_y,
            }
            .intersect(full_clip);
            if spr_clip.is_empty() {
                continue;
            }

            ox -= (zoomx * (w as i32)) >> 13;
            oy -= (zoomy * (h as i32)) >> 13;

            let pal_base = info.color * gfx.granularity;
            let no_zoom = zoomx == 0x10000 && zoomy == 0x10000;

            for y in 0..h {
                let (sy, zh) = if no_zoom {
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
                if dst_y >= spr_clip.max_y || dst_y + zh <= spr_clip.min_y {
                    continue;
                }
                for x in 0..w {
                    let (sx, zw) = if no_zoom {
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
                    if dst_x >= spr_clip.max_x || dst_x + zw <= spr_clip.min_x {
                        continue;
                    }
                    let mut c = info.code;
                    let fx = if mirrorx {
                        if (!flipx) ^ (2 * x < w) {
                            c += w - x - 1;
                            true
                        } else {
                            c += x;
                            false
                        }
                    } else {
                        c += if flipx { w - 1 - x } else { x };
                        flipx
                    };
                    let fy = if mirrory {
                        if (!flipy) ^ (2 * y >= h) {
                            c += 8 * (h - y - 1);
                            true
                        } else {
                            c += 8 * y;
                            false
                        }
                    } else {
                        c += 8 * (if flipy { h - 1 - y } else { y });
                        flipy
                    };
                    c = (c & 0x3F) | (info.code & !0x3F);
                    let tile = gfx.tile(c);
                    blit_16x16_scaled(
                        surface,
                        spr_clip,
                        tile,
                        palette,
                        pal_base,
                        shadow_pen,
                        shadow,
                        fx,
                        fy,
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

impl Stateful for K053244 {
    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(io, &mut self.ram);
        state_u16_slice(io, &mut self.buffer);
        io.bytes(&mut self.regs);
        let mut rb = self.rombank as u32;
        rb.state(io);
        self.rombank = rb as usize;
        self.z_rejection.state(io);
    }
}
