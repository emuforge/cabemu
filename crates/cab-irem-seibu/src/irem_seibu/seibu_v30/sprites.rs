//! Shared Seibu graphics decoding, xBGR palette conversion, and SEI021x / SEI25x sprite renderers.
//!
//! References:
//! - MAME `seibu/sei021x_sei0220_spr.cpp` (BSD-3-Clause)
//! - MAME `seibu/sei25x_rise1x_spr.cpp` (BSD-3-Clause)
//! - MAME `seibu/raiden.cpp`, `seibu/raiden2.cpp`, `seibu/legionna.cpp`

/// Converts a 12-bit `xBGR_444` palette entry (R in bits 3..0, G in 7..4, B in 11..8) to RGBA8888.
#[inline]
#[must_use]
pub const fn xbgr444_to_rgba(v: u16) -> [u8; 4] {
    let r = (v & 0x0F) as u8;
    let g = ((v >> 4) & 0x0F) as u8;
    let b = ((v >> 8) & 0x0F) as u8;
    [(r << 4) | r, (g << 4) | g, (b << 4) | b, 0xFF]
}

/// Converts a 15-bit `xBGR_555` palette entry (R in bits 4..0, G in 9..5, B in 14..10) to RGBA8888.
#[inline]
#[must_use]
pub const fn xbgr555_to_rgba(v: u16) -> [u8; 4] {
    let r = (v & 0x1F) as u8;
    let g = ((v >> 5) & 0x1F) as u8;
    let b = ((v >> 10) & 0x1F) as u8;
    [(r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2), 0xFF]
}

/// 50% alpha blend between existing `dst` RGBA pixel and `src` RGBA pixel (Raiden II/DX blending).
#[inline]
#[must_use]
pub const fn alpha_blend_50(dst: [u8; 4], src: [u8; 4]) -> [u8; 4] {
    [
        ((dst[0] as u16 + src[0] as u16) >> 1) as u8,
        ((dst[1] as u16 + src[1] as u16) >> 1) as u8,
        ((dst[2] as u16 + src[2] as u16) >> 1) as u8,
        0xFF,
    ]
}

/// Pre-decoded 4bpp tile/sprite sheet (chunky 1 byte per pixel, `tile_w * tile_h` bytes per tile).
#[derive(Clone, Debug)]
pub struct GfxSheet {
    /// Tile width in pixels (`8` or `16`).
    pub tile_w: usize,
    /// Tile height in pixels (`8` or `16`).
    pub tile_h: usize,
    /// Number of tiles in the sheet.
    pub count: usize,
    /// Chunky pixel indices (`0..=15`), row-major per tile.
    pub pixels: Vec<u8>,
}

impl GfxSheet {
    /// Decodes a 4bpp MAME `gfx_layout` into chunky 1-byte-per-pixel tiles.
    ///
    /// Bit indices follow MAME convention: bit 0 is bit 7 (MSB) of byte 0, and `planes[0]`
    /// is the most significant bit (bit 3) of the 4-bit pixel index.
    #[must_use]
    pub fn decode_4bpp(
        src: &[u8],
        tile_w: usize,
        tile_h: usize,
        planes: [usize; 4],
        xoffset: &[usize],
        yoffset: &[usize],
        char_inc_bits: usize,
    ) -> Self {
        let char_bytes = char_inc_bits / 8;
        let count = src.len().checked_div(char_bytes).unwrap_or(0);
        let tile_pixels = tile_w * tile_h;
        let mut pixels = vec![0u8; count * tile_pixels];

        for t in 0..count {
            let base_bit = t * char_inc_bits;
            let dst_tile = &mut pixels[t * tile_pixels..(t + 1) * tile_pixels];
            for (y, &yo) in yoffset.iter().enumerate().take(tile_h) {
                let row_bit = base_bit + yo;
                let row_off = y * tile_w;
                for (x, &xo) in xoffset.iter().enumerate().take(tile_w) {
                    let px_bit = row_bit + xo;
                    let mut pen = 0u8;
                    for &po in &planes {
                        let bp = px_bit + po;
                        let b = src[bp >> 3];
                        let bit = (b >> (7 - (bp & 7))) & 1;
                        pen = (pen << 1) | bit;
                    }
                    dst_tile[row_off + x] = pen;
                }
            }
        }

        Self { tile_w, tile_h, count, pixels }
    }

    /// Decodes `gfx_16x16x4_packed_lsb` (2 pixels per byte, low nibble first, 128 bytes per tile).
    #[must_use]
    pub fn decode_16x16_packed_lsb(src: &[u8]) -> Self {
        let count = src.len() / 128;
        let mut pixels = vec![0u8; count * 256];
        for (i, &byte) in src.iter().take(count * 128).enumerate() {
            pixels[i * 2] = byte & 0x0F;
            pixels[i * 2 + 1] = byte >> 4;
        }
        Self { tile_w: 16, tile_h: 16, count, pixels }
    }

    /// Returns the pixel slice for tile `code` (wrapped modulo `self.count`).
    #[inline]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        if self.count == 0 {
            return &[];
        }
        let idx =
            if self.count.is_power_of_two() { code & (self.count - 1) } else { code % self.count };
        let sz = self.tile_w * self.tile_h;
        let off = idx * sz;
        &self.pixels[off..off + sz]
    }
}

/// Decodes Raiden 1 8x8 text layer characters (`raiden.cpp` `charlayout`).
#[must_use]
pub fn decode_raiden1_chars(src: &[u8]) -> GfxSheet {
    const XOFF: [usize; 8] = [0, 1, 2, 3, 16, 17, 18, 19];
    const YOFF: [usize; 8] = [0, 32, 64, 96, 128, 160, 192, 224];
    GfxSheet::decode_4bpp(src, 8, 8, [12, 8, 4, 0], &XOFF, &YOFF, 8 * 8 * 4)
}

/// Decodes Raiden 1 16x16 background, foreground, and sprite tiles (`raiden.cpp` `tilelayout`).
#[must_use]
pub fn decode_raiden1_tiles(src: &[u8]) -> GfxSheet {
    const XOFF: [usize; 16] = [0, 1, 2, 3, 16, 17, 18, 19, 512, 513, 514, 515, 528, 529, 530, 531];
    const YOFF: [usize; 16] =
        [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
    GfxSheet::decode_4bpp(src, 16, 16, [12, 8, 4, 0], &XOFF, &YOFF, 16 * 16 * 4)
}

/// Decodes Raiden II / Raiden DX / Zero Team / V33 8x8 text characters (`raiden2.cpp` `charlayout`).
#[must_use]
pub fn decode_raiden2_chars(src: &[u8]) -> GfxSheet {
    const XOFF: [usize; 8] = [3, 2, 1, 0, 19, 18, 17, 16];
    const YOFF: [usize; 8] = [0, 32, 64, 96, 128, 160, 192, 224];
    GfxSheet::decode_4bpp(src, 8, 8, [8, 12, 0, 4], &XOFF, &YOFF, 32 * 8)
}

/// Decodes Raiden II / Raiden DX / Zero Team / V33 16x16 tilemap tiles (`raiden2.cpp` `tilelayout`).
#[must_use]
pub fn decode_raiden2_tiles(src: &[u8]) -> GfxSheet {
    const XOFF: [usize; 16] = [3, 2, 1, 0, 19, 18, 17, 16, 515, 514, 513, 512, 531, 530, 529, 528];
    const YOFF: [usize; 16] =
        [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
    GfxSheet::decode_4bpp(src, 16, 16, [8, 12, 0, 4], &XOFF, &YOFF, 128 * 8)
}

/// Decodes Legionnaire / Heated Barrel / Godzilla / Denjin Makai 8x8 chars (`legionna.cpp`).
#[must_use]
pub fn decode_legionna_chars(src: &[u8]) -> GfxSheet {
    const XOFF: [usize; 8] = [3, 2, 1, 0, 19, 18, 17, 16];
    const YOFF: [usize; 8] = [0, 32, 64, 96, 128, 160, 192, 224];
    GfxSheet::decode_4bpp(src, 8, 8, [0, 4, 8, 12], &XOFF, &YOFF, 8 * 8 * 4)
}

/// Decodes Legionnaire / Heated Barrel / Godzilla / Denjin Makai 16x16 tiles and sprites.
#[must_use]
pub fn decode_legionna_tiles(src: &[u8]) -> GfxSheet {
    const XOFF: [usize; 16] = [3, 2, 1, 0, 19, 18, 17, 16, 515, 514, 513, 512, 531, 530, 529, 528];
    const YOFF: [usize; 16] =
        [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
    GfxSheet::decode_4bpp(src, 16, 16, [0, 4, 8, 12], &XOFF, &YOFF, 16 * 16 * 4)
}

/// Descrambles the first 64 KiB of Legionnaire's foreground ROM (`legionna.cpp` `descramble_legionnaire_gfx`).
pub fn descramble_legionnaire_fore(rom: &mut [u8]) {
    let len = 0x10000usize.min(rom.len());
    let mut buf = vec![0u8; len];
    for (i, dst) in buf.iter_mut().enumerate() {
        let src_idx = (i & 0xFF_000F)
            | (((i >> 6) & 1) << 15)
            | (((i >> 5) & 1) << 14)
            | (((i >> 15) & 1) << 13)
            | (((i >> 14) & 1) << 12)
            | (((i >> 13) & 1) << 11)
            | (((i >> 12) & 1) << 10)
            | (((i >> 11) & 1) << 9)
            | (((i >> 10) & 1) << 8)
            | (((i >> 9) & 1) << 7)
            | (((i >> 8) & 1) << 6)
            | (((i >> 7) & 1) << 5)
            | (((i >> 4) & 1) << 4);
        *dst = rom[src_idx];
    }
    rom[..len].copy_from_slice(&buf);
}

/// Renders SEI25x / RISE1x sprites into a raw 16-bit intermediate bitmap for Raiden II / DX / Zero Team
/// priority and alpha-blending composition (`sei25x_rise1x_spr.cpp` `draw_raw`).
///
/// Each plotted pixel stores `(pri << 14) | (color << 4) | pen`; empty pixels hold `0xFFFF`.
/// Returns a 4-bit mask where bit `pri` (`0..4`) is set if at least one non-transparent pixel
/// was plotted with that priority.
pub fn draw_sei25x_raw(
    sprite_bitmap: &mut [u16],
    width: usize,
    height: usize,
    spriteram: &[u16],
    gfx: &GfxSheet,
) -> u8 {
    sprite_bitmap.fill(0xFFFF);
    if gfx.count == 0 || spriteram.len() < 4 || width == 0 || height == 0 {
        return 0;
    }
    let count = gfx.count;
    let count_pow2 = count.is_power_of_two();
    let count_mask = count - 1;
    let w_i32 = width as i32;
    let h_i32 = height as i32;
    let mut used_layers = 0u8;

    let mut i = spriteram.len() & !3;
    while i >= 4 {
        i -= 4;
        let mut code = usize::from(spriteram[i + 1]);
        let wrapped = if count_pow2 { code & count_mask } else { code % count };
        if wrapped == 0 {
            continue;
        }
        let attr = spriteram[i];
        let flipy = (attr & 0x8000) != 0;
        let sizey = usize::from((attr >> 12) & 7) + 1;
        let flipx = (attr & 0x0800) != 0;
        let sizex = usize::from((attr >> 8) & 7) + 1;
        let pri = (attr >> 6) & 3;
        let color = attr & 0x3F;
        let mut x = i32::from(spriteram[i + 2] & 0x01FF);
        let mut y = i32::from(spriteram[i + 3] & 0x01FF);
        if x >= 0x180 {
            x -= 0x200;
        }
        if y >= 0x180 {
            y -= 0x200;
        }
        let raw_hi = (pri << 14) | (color << 4);
        let pri_bit = 1u8 << pri;

        for ax in 0..sizex {
            let sx = if flipx { x + 16 * ((sizex - ax - 1) as i32) } else { x + 16 * (ax as i32) };
            if sx >= w_i32 || sx + 16 <= 0 {
                code += sizey;
                continue;
            }
            let tx_start = (-sx).max(0) as usize;
            let tx_end = (w_i32 - sx).min(16) as usize;
            let dst_x = (sx + tx_start as i32) as usize;
            let span = tx_end - tx_start;

            for ay in 0..sizey {
                let sy =
                    if flipy { y + 16 * ((sizey - ay - 1) as i32) } else { y + 16 * (ay as i32) };
                let cur_code = code;
                code += 1;
                if sy >= h_i32 || sy + 16 <= 0 {
                    continue;
                }
                let tile = gfx.tile(cur_code);
                let ty_start = (-sy).max(0) as usize;
                let ty_end = (h_i32 - sy).min(16) as usize;
                let mut plotted = false;

                for ty in ty_start..ty_end {
                    let py = (sy + ty as i32) as usize;
                    let src_y = if flipy { 15 - ty } else { ty };
                    let src_row = &tile[src_y * 16..src_y * 16 + 16];
                    let dst_off = py * width + dst_x;
                    let dst_slice = &mut sprite_bitmap[dst_off..dst_off + span];
                    if flipx {
                        for (dst, &pen) in dst_slice
                            .iter_mut()
                            .zip(src_row[16 - tx_end..16 - tx_start].iter().rev())
                        {
                            if pen != 15 {
                                *dst = raw_hi | u16::from(pen);
                                plotted = true;
                            }
                        }
                    } else {
                        for (dst, &pen) in dst_slice.iter_mut().zip(&src_row[tx_start..tx_end]) {
                            if pen != 15 {
                                *dst = raw_hi | u16::from(pen);
                                plotted = true;
                            }
                        }
                    }
                }
                if plotted {
                    used_layers |= pri_bit;
                }
            }
        }
    }
    used_layers
}

/// Renders SEI25x / RISE1x sprites directly with MAME priority-mask comparison (`xsedae`).
#[allow(clippy::too_many_arguments)]
pub fn draw_sei25x_prio(
    rgba: &mut [u8],
    primap: &mut [u8],
    width: usize,
    height: usize,
    spriteram: &[u16],
    gfx: &GfxSheet,
    palette: &[[u8; 4]],
) {
    if gfx.count == 0 || spriteram.len() < 4 || width == 0 || height == 0 || palette.is_empty() {
        return;
    }
    let count = gfx.count;
    let count_pow2 = count.is_power_of_two();
    let count_mask = count - 1;
    let pal_len = palette.len();
    let pal_pow2 = pal_len.is_power_of_two();
    let pal_mask = pal_len - 1;
    let w_i32 = width as i32;
    let h_i32 = height as i32;
    let rgba_px = rgba.as_chunks_mut::<4>().0;

    // MAME pmask check: pixel is drawn if ((1 << primap[p]) & pri_mask) == 0; then primap |= 0x80.
    // xsedae pri_callback: 0 -> 0xE (2|4|8), 1 -> 0xC (4|8), 2 -> 0x8, 3 -> 0x0
    for i in (0..(spriteram.len() & !3)).step_by(4) {
        let mut code = usize::from(spriteram[i + 1]);
        let wrapped = if count_pow2 { code & count_mask } else { code % count };
        if wrapped == 0 {
            continue;
        }
        let attr = spriteram[i];
        let flipy = (attr & 0x8000) != 0;
        let sizey = usize::from((attr >> 12) & 7) + 1;
        let flipx = (attr & 0x0800) != 0;
        let sizex = usize::from((attr >> 8) & 7) + 1;
        let pri = (attr >> 6) & 3;
        let color = usize::from(attr & 0x3F);
        let mut x = i32::from(spriteram[i + 2] & 0x01FF);
        let mut y = i32::from(spriteram[i + 3] & 0x01FF);
        if x >= 0x180 {
            x -= 0x200;
        }
        if y >= 0x180 {
            y -= 0x200;
        }
        let block_bits: u8 = match pri {
            0 => 2 | 4 | 8,
            1 => 4 | 8,
            2 => 8,
            _ => 0,
        };
        let pal_base = color * 16;

        for ax in 0..sizex {
            let sx = if flipx { x + 16 * ((sizex - ax - 1) as i32) } else { x + 16 * (ax as i32) };
            if sx >= w_i32 || sx + 16 <= 0 {
                code += sizey;
                continue;
            }
            let tx_start = (-sx).max(0) as usize;
            let tx_end = (w_i32 - sx).min(16) as usize;
            let dst_x = (sx + tx_start as i32) as usize;
            let span = tx_end - tx_start;

            for ay in 0..sizey {
                let sy =
                    if flipy { y + 16 * ((sizey - ay - 1) as i32) } else { y + 16 * (ay as i32) };
                let cur_code = code;
                code += 1;
                if sy >= h_i32 || sy + 16 <= 0 {
                    continue;
                }
                let tile = gfx.tile(cur_code);
                let ty_start = (-sy).max(0) as usize;
                let ty_end = (h_i32 - sy).min(16) as usize;

                for ty in ty_start..ty_end {
                    let py = (sy + ty as i32) as usize;
                    let src_y = if flipy { 15 - ty } else { ty };
                    let src_row = &tile[src_y * 16..src_y * 16 + 16];
                    let dst_off = py * width + dst_x;
                    let dst_slice = &mut rgba_px[dst_off..dst_off + span];
                    let pri_slice = &mut primap[dst_off..dst_off + span];
                    if flipx {
                        for ((dst, pri_slot), &pen) in dst_slice
                            .iter_mut()
                            .zip(pri_slice.iter_mut())
                            .zip(src_row[16 - tx_end..16 - tx_start].iter().rev())
                        {
                            if pen != 15 {
                                let p = *pri_slot;
                                if (p & 0x80) == 0 {
                                    if (p & block_bits) == 0 {
                                        let pi = pal_base + usize::from(pen);
                                        let c = if pal_pow2 {
                                            palette[pi & pal_mask]
                                        } else {
                                            palette[pi % pal_len]
                                        };
                                        *dst = c;
                                    }
                                    *pri_slot = p | 0x80;
                                }
                            }
                        }
                    } else {
                        for ((dst, pri_slot), &pen) in dst_slice
                            .iter_mut()
                            .zip(pri_slice.iter_mut())
                            .zip(&src_row[tx_start..tx_end])
                        {
                            if pen != 15 {
                                let p = *pri_slot;
                                if (p & 0x80) == 0 {
                                    if (p & block_bits) == 0 {
                                        let pi = pal_base + usize::from(pen);
                                        let c = if pal_pow2 {
                                            palette[pi & pal_mask]
                                        } else {
                                            palette[pi % pal_len]
                                        };
                                        *dst = c;
                                    }
                                    *pri_slot = p | 0x80;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Renders SEI0211 sprites (`legionna.cpp`) with MAME `prio_transpen` semantics.
///
/// `pri_masks[0..4]` are MAME priority masks (e.g. `0x0000`, `0xFFF0`, `0xFFFC`, `0xFFFE`).
/// In MAME, a sprite pixel passes if `((1 << primap[idx]) & pri_mask) == 0`, and marks bit 7
/// of `primap[idx]` so later sprites in the table do not overwrite earlier ones.
#[allow(clippy::too_many_arguments)]
pub fn draw_sei0211_sprites(
    rgba: &mut [u8],
    primap: &mut [u8],
    width: usize,
    height: usize,
    vis_x0: i32,
    vis_y0: i32,
    x_offset: i32,
    y_offset: i32,
    spriteram: &[u16],
    gfx: &GfxSheet,
    palette: &[[u8; 4]],
    pal_base_offset: usize,
    pri_masks: [u16; 4],
    grainbow_pri_mode: bool,
    godzilla_bank_mode: bool,
) {
    if gfx.count == 0 || spriteram.len() < 4 || width == 0 || height == 0 || palette.is_empty() {
        return;
    }
    let pal_len = palette.len();
    let pal_pow2 = pal_len.is_power_of_two();
    let pal_mask = pal_len - 1;
    let w_i32 = width as i32;
    let h_i32 = height as i32;
    let rgba_px = rgba.as_chunks_mut::<4>().0;

    for i in (0..(spriteram.len() & !3)).step_by(4) {
        let attr = spriteram[i];
        if (attr & 0x8000) == 0 {
            continue;
        }
        let flipx = (attr & 0x4000) != 0;
        let flipy = (attr & 0x2000) != 0;
        let sizex = usize::from((attr >> 10) & 7) + 1;
        let sizey = usize::from((attr >> 7) & 7) + 1;
        let ext = ((attr >> 6) & 1) as u8;
        let color = usize::from(attr & 0x3F);

        let w1 = spriteram[i + 1];
        let mut pri = ((w1 >> 14) & 3) as u8;
        let mut code = usize::from(w1 & 0x3FFF);

        let mut x = i32::from(spriteram[i + 2] & 0x01FF);
        let mut y = i32::from(spriteram[i + 3] & 0x01FF);
        if x >= 0x180 {
            x -= 0x200;
        }
        if y >= 0x180 {
            y -= 0x200;
        }
        x += x_offset - vis_x0;
        y += y_offset - vis_y0;

        if grainbow_pri_mode {
            pri = (pri & 2) | (ext & 1);
        }
        let pri_mask = u32::from(pri_masks[usize::from(pri & 3)]);

        if godzilla_bank_mode {
            if ext != 0 {
                code |= 0x4000;
            }
            if (spriteram[i + 3] & 0x8000) != 0 {
                code |= 0x8000;
            }
        }

        let pal_base = pal_base_offset + color * 16;

        for ax in 0..sizex {
            let sx = if flipx { x + 16 * ((sizex - ax - 1) as i32) } else { x + 16 * (ax as i32) };
            if sx >= w_i32 || sx + 16 <= 0 {
                code += sizey;
                continue;
            }
            let tx_start = (-sx).max(0) as usize;
            let tx_end = (w_i32 - sx).min(16) as usize;
            let dst_x = (sx + tx_start as i32) as usize;
            let span = tx_end - tx_start;

            for ay in 0..sizey {
                let sy =
                    if flipy { y + 16 * ((sizey - ay - 1) as i32) } else { y + 16 * (ay as i32) };
                let cur_code = code;
                code += 1;
                if sy >= h_i32 || sy + 16 <= 0 {
                    continue;
                }
                let tile = gfx.tile(cur_code);
                let ty_start = (-sy).max(0) as usize;
                let ty_end = (h_i32 - sy).min(16) as usize;

                for ty in ty_start..ty_end {
                    let py = (sy + ty as i32) as usize;
                    let src_y = if flipy { 15 - ty } else { ty };
                    let src_row = &tile[src_y * 16..src_y * 16 + 16];
                    let dst_off = py * width + dst_x;
                    let dst_slice = &mut rgba_px[dst_off..dst_off + span];
                    let pri_slice = &mut primap[dst_off..dst_off + span];
                    if flipx {
                        for ((dst, pri_slot), &pen) in dst_slice
                            .iter_mut()
                            .zip(pri_slice.iter_mut())
                            .zip(src_row[16 - tx_end..16 - tx_start].iter().rev())
                        {
                            if pen != 15 {
                                let p = *pri_slot;
                                if (p & 0x80) == 0 {
                                    let bit = 1u32 << (p & 0x0F);
                                    if (bit & pri_mask) == 0 {
                                        let pi = pal_base + usize::from(pen);
                                        let c = if pal_pow2 {
                                            palette[pi & pal_mask]
                                        } else {
                                            palette[pi % pal_len]
                                        };
                                        *dst = c;
                                    }
                                    *pri_slot = p | 0x80;
                                }
                            }
                        }
                    } else {
                        for ((dst, pri_slot), &pen) in dst_slice
                            .iter_mut()
                            .zip(pri_slice.iter_mut())
                            .zip(&src_row[tx_start..tx_end])
                        {
                            if pen != 15 {
                                let p = *pri_slot;
                                if (p & 0x80) == 0 {
                                    let bit = 1u32 << (p & 0x0F);
                                    if (bit & pri_mask) == 0 {
                                        let pi = pal_base + usize::from(pen);
                                        let c = if pal_pow2 {
                                            palette[pi & pal_mask]
                                        } else {
                                            palette[pi % pal_len]
                                        };
                                        *dst = c;
                                    }
                                    *pri_slot = p | 0x80;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
