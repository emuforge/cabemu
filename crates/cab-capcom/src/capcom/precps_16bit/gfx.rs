//! Shared graphics decoding, palette conversion, and sprite blitting helpers for
//! Pre-CPS 16-bit Capcom boards (`bionicc`, `tigeroad`, `lastduel`, `sf`).
//!
//! Tile layouts, palette formulas, and the shared Tiger Road / Bionic Commando
//! 16x16x4 sprite generator are derived from audited MAME `mame0289`
//! (`src/mame/capcom/tigeroad_spr.cpp`, `bionicc.cpp`, `tigeroad.cpp`,
//! `lastduel.cpp`, `sf.cpp`, BSD-3-Clause).

/// Decodes a planar MAME-format tile ROM into 1-byte-per-pixel chunky tiles.
///
/// Follows MAME's `gfx_element::decode` convention:
/// - `plane_offsets[0]` is the MSB of each pixel (`1 << (planes - 1)`), down to
///   `plane_offsets[planes - 1]` as the LSB (`1`).
/// - Bit `0` of a byte is bit 7 (MSB), bit `7` is bit 0 (LSB).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn decode_gfx_layout(
    src: &[u8],
    width: usize,
    height: usize,
    total_tiles: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc_bits: usize,
) -> Vec<u8> {
    let tile_pixels = width * height;
    let mut out = vec![0u8; total_tiles * tile_pixels];
    let total_bits = src.len() * 8;
    let planes = plane_offsets.len();

    for tile in 0..total_tiles {
        let tile_bit_base = tile * char_inc_bits;
        let dst_tile = &mut out[tile * tile_pixels..(tile + 1) * tile_pixels];
        for (p_idx, &p_off) in plane_offsets.iter().enumerate() {
            let planebit = 1u8 << (planes - 1 - p_idx);
            let plane_base = tile_bit_base + p_off;
            for (y, &y_off) in y_offsets.iter().enumerate() {
                let row_bit_base = plane_base + y_off;
                let dst_row = &mut dst_tile[y * width..(y + 1) * width];
                for (x, &x_off) in x_offsets.iter().enumerate() {
                    let bitpos = row_bit_base + x_off;
                    if bitpos < total_bits {
                        let byte = src[bitpos >> 3];
                        if ((byte >> (7 - (bitpos & 7))) & 1) != 0 {
                            dst_row[x] |= planebit;
                        }
                    }
                }
            }
        }
    }
    out
}

/// Decodes an xRGB-4444 palette word (`xxxx_RRRR_GGGG_BBBB`) into RGBA8888.
#[inline]
#[must_use]
pub fn decode_xrgb444(word: u16) -> [u8; 4] {
    let r = (((word >> 8) & 0x0F) as u8) * 0x11;
    let g = (((word >> 4) & 0x0F) as u8) * 0x11;
    let b = ((word & 0x0F) as u8) * 0x11;
    [r, g, b, 0xFF]
}

/// Decodes a Bionic Commando `RRRR_GGGG_BBBB_IIII` palette word into RGBA8888
/// (MAME `bionicc_state::RRRRGGGGBBBBIIII`).
#[inline]
#[must_use]
pub fn decode_bionicc_rgb4i(word: u16) -> [u8; 4] {
    let bright = (word & 0x0F) as u32;
    let mut r = (((word >> 12) & 0x0F) as u32) * 0x11;
    let mut g = (((word >> 8) & 0x0F) as u32) * 0x11;
    let mut b = (((word >> 4) & 0x0F) as u32) * 0x11;
    if (bright & 0x08) == 0 {
        // MAME: r / 2 + bright * 18.15 (18.15 == 363 / 20)
        let add = (bright * 363) / 20;
        r = (r / 2 + add).min(255);
        g = (g / 2 + add).min(255);
        b = (b / 2 + add).min(255);
    }
    [r as u8, g as u8, b as u8, 0xFF]
}

/// Decodes a Last Duel / Mad Gear `RRRR_GGGG_BBBB_IIII` palette word into RGBA8888
/// (MAME `lastduel_state::lastduel_RRRRGGGGBBBBIIII`).
#[inline]
#[must_use]
pub fn decode_lastduel_rgb4i(word: u16) -> [u8; 4] {
    let bright = 0x10u32 + u32::from(word & 0x0F);
    let r = (u32::from((word >> 12) & 0x0F) * bright * 0x11) / 0x1F;
    let g = (u32::from((word >> 8) & 0x0F) * bright * 0x11) / 0x1F;
    let b = (u32::from((word >> 4) & 0x0F) * bright * 0x11) / 0x1F;
    [r as u8, g as u8, b as u8, 0xFF]
}

/// Decodes the shared Capcom Tiger Road / Bionic Commando 16x16x4 sprite ROM
/// (`tigeroad_spr.cpp`: `STEP4(0, 8)`, `STEP8(0, 1) + STEP8(512, 1)`, `STEP16(0, 32)`).
#[must_use]
pub fn decode_tigeroad_sprites(src: &[u8]) -> (Vec<u8>, usize) {
    let total = src.len() / 128;
    let plane_offsets = [0, 8, 16, 24];
    let mut x_offsets = [0usize; 16];
    for i in 0..8 {
        x_offsets[i] = i;
        x_offsets[i + 8] = 512 + i;
    }
    let mut y_offsets = [0usize; 16];
    for (y, slot) in y_offsets.iter_mut().enumerate() {
        *slot = y * 32;
    }
    let pixels =
        decode_gfx_layout(src, 16, 16, total, &plane_offsets, &x_offsets, &y_offsets, 1024);
    (pixels, total)
}

/// Draws sprites from a Tiger Road / Bionic Commando 16-bit buffered sprite RAM table
/// into an RGBA8888 framebuffer spanning `width x height` starting at hardware `vis_y0`.
///
/// Matches `tigeroad_spr_device::draw_sprites` in MAME `tigeroad_spr.cpp`.
#[allow(clippy::too_many_arguments)]
pub fn draw_tigeroad_sprites(
    rgba: &mut [u8],
    width: i32,
    height: i32,
    vis_y0: i32,
    sprite_pixels: &[u8],
    sprite_count: usize,
    spriteram: &[u16],
    palette: &[[u8; 4]],
    color_base: usize,
    flip_screen: bool,
    rev_y: bool,
) {
    if sprite_count == 0 || spriteram.len() < 4 {
        return;
    }
    let mut idx = spriteram.len() & !3;
    while idx >= 4 {
        idx -= 4;
        let tile = usize::from(spriteram[idx]) % sprite_count;
        let attr = spriteram[idx + 1];
        let mut sy = sign_extend_9(spriteram[idx + 2]);
        let mut sx = sign_extend_9(spriteram[idx + 3]);

        let mut flipx = (attr & 0x02) != 0;
        let mut flipy = (attr & 0x01) != 0;
        let color = usize::from((attr >> 2) & 0x0F);

        if flip_screen {
            sx = 240 - sx;
            sy = 240 - sy;
            flipx = !flipx;
            flipy = !flipy;
        }
        if rev_y {
            sy = 240 - sy;
        }

        let tile_data = &sprite_pixels[tile * 256..(tile + 1) * 256];
        let pal_base = color_base + color * 16;

        for py in 0..16i32 {
            let screen_y = sy + py - vis_y0;
            if screen_y < 0 || screen_y >= height {
                continue;
            }
            let src_y = if flipy { 15 - py } else { py } as usize;
            let row_off = src_y * 16;
            let dst_row = (screen_y * width) as usize;
            for px in 0..16i32 {
                let screen_x = sx + px;
                if screen_x < 0 || screen_x >= width {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px } as usize;
                let pen = tile_data[row_off + src_x];
                if pen == 15 {
                    continue;
                }
                let c = palette[(pal_base + usize::from(pen)) % palette.len()];
                let dst = (dst_row + screen_x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }
}

/// Sign-extends a 9-bit two's-complement coordinate (`-256..=255`).
#[inline]
#[must_use]
pub const fn sign_extend_9(v: u16) -> i32 {
    let raw = (v & 0x01FF) as i32;
    if (raw & 0x0100) != 0 { raw - 0x0200 } else { raw }
}

/// Writes a 16-bit big-endian word to a byte slice with a byte-lane mask (`0xFF00`, `0x00FF`, or `0xFFFF`).
#[inline]
pub fn write_be_word_masked(buf: &mut [u8], byte_off: usize, val: u16, mask: u16) {
    if (mask & 0xFF00) != 0 && byte_off < buf.len() {
        buf[byte_off] = (val >> 8) as u8;
    }
    if (mask & 0x00FF) != 0 && byte_off + 1 < buf.len() {
        buf[byte_off + 1] = val as u8;
    }
}

/// Writes a 16-bit word to a `u16` slice with a byte-lane mask (`0xFF00`, `0x00FF`, or `0xFFFF`).
#[inline]
pub fn write_u16_masked(slot: &mut u16, val: u16, mask: u16) {
    *slot = (*slot & !mask) | (val & mask);
}

/// A chip's sample at a board's level, within 16 bits.
#[inline]
#[must_use]
pub fn level(sample: i32) -> i16 {
    sample.clamp(-32_768, 32_767) as i16
}

/// Halves sample amplitude in place before calling `AudioMixer::mix_resampled_mono`,
/// ensuring `|s1 - s0| <= 32767` so 16-bit fractional `i32` linear interpolation cannot overflow,
/// while preserving output level by doubling `gain_q8`.
#[inline]
pub fn mix_resampled_mono_safe(mixer: &mut cab_sched::AudioMixer, buf: &mut [i16], gain_q8: i32) {
    if buf.is_empty() {
        return;
    }
    for s in buf.iter_mut() {
        *s >>= 1;
    }
    mixer.mix_resampled_mono(buf, gain_q8 * 2);
}

/// Halves stereo sample amplitude in place before calling `AudioMixer::mix_resampled_stereo`,
/// ensuring `|s1 - s0| <= 32767` so 16-bit fractional `i32` linear interpolation cannot overflow,
/// while preserving output level by doubling `gain_q8`.
#[inline]
pub fn mix_resampled_stereo_safe(mixer: &mut cab_sched::AudioMixer, buf: &mut [i16], gain_q8: i32) {
    if buf.is_empty() {
        return;
    }
    for s in buf.iter_mut() {
        *s >>= 1;
    }
    mixer.mix_resampled_stereo(buf, gain_q8 * 2);
}
