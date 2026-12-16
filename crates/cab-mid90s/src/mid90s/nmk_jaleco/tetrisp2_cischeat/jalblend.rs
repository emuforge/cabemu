//! Jaleco additive/subtractive color blending helper (`jalblend`).
//!
//! Hardware model derived from audited MAME `mame0289`
//! (`src/mame/jaleco/jalblend.cpp`, `src/mame/jaleco/jalblend.h`, `BSD-3-Clause`).
#![forbid(unsafe_code)]

/// Bitmask for the alpha blend enable flag in Jaleco 4-bit alpha control bytes.
pub const ALPHA_ENABLE_BIT: u8 = 0x08;
/// Bitmask selecting red channel subtraction (clear = addition).
pub const ALPHA_SUB_RED: u8 = 0x04;
/// Bitmask selecting green channel subtraction (clear = addition).
pub const ALPHA_SUB_GREEN: u8 = 0x02;
/// Bitmask selecting blue channel subtraction (clear = addition).
pub const ALPHA_SUB_BLUE: u8 = 0x01;

/// Jaleco color blending device implementing per-channel clamped add/subtract.
///
/// Alpha byte format (bits `3..0`):
/// - bit 3 (`0x08`): blend enable (when clear, `src` replaces `dest` directly)
/// - bit 2 (`0x04`): `1` = subtract red, `0` = add red
/// - bit 1 (`0x02`): `1` = subtract green, `0` = add green
/// - bit 0 (`0x01`): `1` = subtract blue, `0` = add blue
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JalecoBlend;

impl JalecoBlend {
    /// Blends `src` (`[r, g, b, alpha_ctrl]`) onto `dest` (`[r, g, b, 0xFF]`).
    ///
    /// When bit 3 of `src[3]` is clear, returns `src` with opaque alpha (`0xFF`).
    /// When bit 3 is set, performs clamped per-channel add/subtract against `dest`.
    #[inline]
    #[must_use]
    pub const fn blend_rgba(dest: [u8; 4], src: [u8; 4]) -> [u8; 4] {
        let alpha = src[3];
        if (alpha & ALPHA_ENABLE_BIT) != 0 {
            Self::blend_with_alpha(dest, src, alpha)
        } else {
            [src[0], src[1], src[2], 0xFF]
        }
    }

    /// Blends `src` onto `dest` using an explicit 4-bit Jaleco `alpha` control byte.
    #[inline]
    #[must_use]
    pub const fn blend_with_alpha(dest: [u8; 4], src: [u8; 4], alpha: u8) -> [u8; 4] {
        let r = if (alpha & ALPHA_SUB_RED) != 0 {
            dest[0].saturating_sub(src[0])
        } else {
            dest[0].saturating_add(src[0])
        };
        let g = if (alpha & ALPHA_SUB_GREEN) != 0 {
            dest[1].saturating_sub(src[1])
        } else {
            dest[1].saturating_add(src[1])
        };
        let b = if (alpha & ALPHA_SUB_BLUE) != 0 {
            dest[2].saturating_sub(src[2])
        } else {
            dest[2].saturating_add(src[2])
        };
        [r, g, b, 0xFF]
    }

    /// Blends an indexed pixel tile into an RGBA8888 framebuffer slice.
    ///
    /// `palette` entries carry `[r, g, b, alpha_ctrl]` where bit 3 of `alpha_ctrl`
    /// enables clamped add/subtract blending over the destination pixel.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_tile_rgba(
        fb: &mut [u8],
        fb_w: usize,
        fb_h: usize,
        tile_pixels: &[u8],
        tile_w: usize,
        tile_h: usize,
        palette: &[[u8; 4]],
        flip_x: bool,
        flip_y: bool,
        offs_x: i32,
        offs_y: i32,
        transparent_pen: u8,
    ) {
        if tile_w == 0 || tile_h == 0 || fb_w == 0 || fb_h == 0 {
            return;
        }
        let sx = offs_x.max(0);
        let sy = offs_y.max(0);
        let ex = (offs_x + tile_w as i32).min(fb_w as i32);
        let ey = (offs_y + tile_h as i32).min(fb_h as i32);
        if sx >= ex || sy >= ey {
            return;
        }
        for py in sy..ey {
            let ty = (py - offs_y) as usize;
            let src_y = if flip_y { tile_h - 1 - ty } else { ty };
            let row_off = src_y * tile_w;
            let dst_row = (py as usize) * fb_w;
            for px in sx..ex {
                let tx = (px - offs_x) as usize;
                let src_x = if flip_x { tile_w - 1 - tx } else { tx };
                let Some(&pen) = tile_pixels.get(row_off + src_x) else {
                    continue;
                };
                if pen == transparent_pen {
                    continue;
                }
                let Some(&color) = palette.get(usize::from(pen)) else {
                    continue;
                };
                let dst_idx = (dst_row + px as usize) * 4;
                if dst_idx + 4 <= fb.len() {
                    let dest = [fb[dst_idx], fb[dst_idx + 1], fb[dst_idx + 2], fb[dst_idx + 3]];
                    let out = Self::blend_rgba(dest, color);
                    fb[dst_idx..dst_idx + 4].copy_from_slice(&out);
                }
            }
        }
    }
}
