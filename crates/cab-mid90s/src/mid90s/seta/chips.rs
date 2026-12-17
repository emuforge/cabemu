//! Shared custom silicon and support peripherals for Seta arcade boards.
//!
//! Covers:
//! - Seta X1-001A / X1-002A sprite and column-tilemap generator (`x1_001.cpp`)
//! - Seta X1-012 / X1-011 dual-bank 16x16 tilemap layer (`x1_012.cpp`)
//! - Allumer X1-020 / NEC DX-101 variable-bpp sprite and floating-tilemap VDP (`x1_020_dx_101.cpp`)
//! - Toshiba TMP68301 internal peripheral controller (ICU, timers, parallel I/O, UARTs)
//! - Intel 8254 / NEC uPD71054C 3-channel programmable interval timer
//! - NEC uPD4701A 2-axis 12-bit incremental encoder counter (rotary / trackball)
//! - National Semiconductor ADC0834 4-channel serial ADC (lightgun analog inputs)
//! - 93C46 16-bit Microwire serial EEPROM (`gundamex`)
//! - Seta IOX HLE I/O controller (`iox_hle.cpp`)
//! - Modern gamepad rotary (12-way / 24-way) and trackball input adapters
#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput};

/// Clip rectangle in framebuffer pixel coordinates (inclusive bounds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipRect {
    /// Minimum X coordinate (inclusive).
    pub min_x: i32,
    /// Maximum X coordinate (inclusive).
    pub max_x: i32,
    /// Minimum Y coordinate (inclusive).
    pub min_y: i32,
    /// Maximum Y coordinate (inclusive).
    pub max_y: i32,
}

impl ClipRect {
    /// Creates a clip rectangle spanning `[0, width - 1] x [0, height - 1]`.
    #[inline]
    #[must_use]
    pub const fn full(width: usize, height: usize) -> Self {
        Self { min_x: 0, max_x: width as i32 - 1, min_y: 0, max_y: height as i32 - 1 }
    }
}

/// Converts a 15-bit `xRRRRRGGGGGBBBBB` word to RGBA8888.
#[inline]
#[must_use]
pub const fn xrgb555_to_rgba(raw: u16) -> [u8; 4] {
    let r5 = ((raw >> 10) & 0x1F) as u8;
    let g5 = ((raw >> 5) & 0x1F) as u8;
    let b5 = (raw & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Converts a 15-bit `xBBBBBGGGGGRRRRR` word to RGBA8888.
#[inline]
#[must_use]
pub const fn xbgr555_to_rgba(raw: u16) -> [u8; 4] {
    let b5 = ((raw >> 10) & 0x1F) as u8;
    let g5 = ((raw >> 5) & 0x1F) as u8;
    let r5 = (raw & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Converts a 15-bit `RRRRRGGGGGBBBBBx` word (Seta palette RAM with bit 0 unused or shadow) to RGBA8888.
#[inline]
#[must_use]
pub const fn rgb555x_to_rgba(raw: u16) -> [u8; 4] {
    let r5 = ((raw >> 11) & 0x1F) as u8;
    let g5 = ((raw >> 6) & 0x1F) as u8;
    let b5 = ((raw >> 1) & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Converts a 15-bit `GGGGGRRRRRBBBBBx` or standard `xRRRRRGGGGGBBBBB` byte-swapped word.
/// Converts a 12-bit `xxxxRRRRGGGGBBBB` word to RGBA8888.
#[inline]
#[must_use]
pub const fn xrgb444_to_rgba(raw: u16) -> [u8; 4] {
    let r = ((raw >> 8) & 0x0F) as u8;
    let g = ((raw >> 4) & 0x0F) as u8;
    let b = (raw & 0x0F) as u8;
    [(r << 4) | r, (g << 4) | g, (b << 4) | b, 0xFF]
}

/// Converts an indexed 16-bit palette framebuffer into packed RGBA8888 pixels.
pub fn resolve_indexed_to_rgba(indexed: &[u16], palette: &[[u8; 4]], rgba: &mut [u8]) {
    let pal_len = palette.len();
    if pal_len == 0 {
        rgba.fill(0);
        return;
    }
    let dst_px = rgba.as_chunks_mut::<4>().0;
    if pal_len.is_power_of_two() {
        let mask = pal_len - 1;
        for (dst, &pen) in dst_px.iter_mut().zip(indexed.iter()) {
            *dst = palette[(pen as usize) & mask];
        }
    } else {
        for (dst, &pen) in dst_px.iter_mut().zip(indexed.iter()) {
            *dst = palette[(pen as usize) % pal_len];
        }
    }
}

/// Decoded linear tile bank (1 byte per pixel, row-major within each tile).
#[derive(Clone, Debug)]
pub struct TileSet {
    /// Tile width in pixels (`8` or `16`).
    pub width: usize,
    /// Tile height in pixels (`8` or `16`).
    pub height: usize,
    /// Number of tiles in this bank.
    pub count: usize,
    /// Color granularity (16 for 4bpp, 64 for 6bpp, 256 for 8bpp, or 16 for X1-020).
    pub granularity: usize,
    /// Total number of color codes in the palette range.
    pub colors: usize,
    /// Base pen offset added to `color * granularity`.
    pub colorbase: usize,
    /// Linear pixel data (`count * width * height` bytes).
    pub data: Vec<u8>,
}

impl TileSet {
    /// Creates an empty dummy tileset with 1 blank tile.
    #[must_use]
    pub fn empty(width: usize, height: usize, granularity: usize, colors: usize) -> Self {
        Self {
            width,
            height,
            count: 1,
            granularity,
            colors: colors.max(1),
            colorbase: 0,
            data: vec![0; width * height],
        }
    }

    /// Returns the pixel slice for tile `code` (wrapped modulo `self.count`).
    #[inline]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        let stride = self.width * self.height;
        let idx = if self.count == 0 {
            0
        } else if self.count.is_power_of_two() {
            code & (self.count - 1)
        } else {
            code % self.count
        };
        &self.data[idx * stride..(idx + 1) * stride]
    }
}

/// Generic MAME-style bitplane tile decoder supporting arbitrary bit offsets.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn decode_tiles_bitplanes(
    rom: &[u8],
    width: usize,
    height: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_increment_bits: usize,
    granularity: usize,
    colors: usize,
    colorbase: usize,
) -> TileSet {
    if rom.is_empty() || char_increment_bits == 0 {
        return TileSet::empty(width, height, granularity, colors);
    }
    let total_bits = rom.len() * 8;
    // Check if any plane offset uses a second half/fraction of the ROM.
    let max_plane = plane_offsets.iter().copied().max().unwrap_or(0);
    let max_x = x_offsets.iter().copied().max().unwrap_or(0);
    let max_y = y_offsets.iter().copied().max().unwrap_or(0);
    let needed_extra = max_plane + max_x + max_y;
    let count = if total_bits <= needed_extra {
        0
    } else {
        (total_bits - needed_extra).div_ceil(char_increment_bits)
    };
    let count = count.min(total_bits / char_increment_bits.max(1));
    if count == 0 {
        return TileSet::empty(width, height, granularity, colors);
    }

    let stride = width * height;
    let mut data = vec![0u8; count * stride];
    let planes = plane_offsets.len();

    for t in 0..count {
        let base_bit = t * char_increment_bits;
        let tile_dst = &mut data[t * stride..(t + 1) * stride];
        for (y, &y_off) in y_offsets.iter().enumerate() {
            let row_base = y * width;
            for (x, &x_off) in x_offsets.iter().enumerate() {
                let mut pen = 0u8;
                for (p, &p_off) in plane_offsets.iter().enumerate() {
                    let bit_pos = base_bit + p_off + y_off + x_off;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let bit_in_byte = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> bit_in_byte) & 1;
                        pen |= bit << (planes - 1 - p);
                    }
                }
                tile_dst[row_base + x] = pen;
            }
        }
    }

    TileSet { width, height, count, granularity, colors: colors.max(1), colorbase, data }
}

/// Decodes standard Seta 16x16 4bpp split-half sprites/tiles (`layout_sprites` / `setac_charlayout`):
/// Planes `{ RGN_FRAC(1,2) + 8, RGN_FRAC(1,2) + 0, 8, 0 }`,
/// X `{ 0..7, 128..135 }`, Y `{ 0, 16, .., 112, 256, 272, .., 368 }`, charinc `512` bits (64 bytes).
#[must_use]
pub fn decode_seta_16x16_4bpp_split(rom: &[u8], colors: usize, colorbase: usize) -> TileSet {
    let half = rom.len() / 2;
    let count = half / 64;
    if count == 0 {
        return TileSet::empty(16, 16, 16, colors);
    }
    let mut data = vec![0u8; count * 256];
    let lo_half = &rom[..half];
    let hi_half = &rom[half..half * 2];

    for t in 0..count {
        let dst = &mut data[t * 256..(t + 1) * 256];
        let base = t * 64;
        for y in 0..16usize {
            let y_byte = if y < 8 { y * 2 } else { 32 + (y - 8) * 2 };
            // Left 8 pixels: byte_off = y_byte + 0..1; Right 8 pixels: byte_off = y_byte + 16..17
            for quad in 0..2usize {
                let off = base + y_byte + quad * 16;
                let p0 = lo_half[off];
                let p1 = lo_half[off + 1];
                let p2 = hi_half[off];
                let p3 = hi_half[off + 1];
                let row_x = y * 16 + quad * 8;
                for x in 0..8usize {
                    let shift = 7 - x;
                    // Plane order in MAME: MSB is RGN_FRAC(1,2)+8 (p3), then RGN_FRAC(1,2)+0 (p2), then 8 (p1), LSB is 0 (p0)
                    let pen = (((p3 >> shift) & 1) << 3)
                        | (((p2 >> shift) & 1) << 2)
                        | (((p1 >> shift) & 1) << 1)
                        | ((p0 >> shift) & 1);
                    dst[row_x + x] = pen;
                }
            }
        }
    }

    TileSet {
        width: 16,
        height: 16,
        count,
        granularity: 16,
        colors: colors.max(1),
        colorbase,
        data,
    }
}

/// Decodes Seta 16x16 4bpp packed layout (planes `{ 24, 16, 8, 0 }`, charinc `1024` bits = 128 bytes).
/// Used by `seta` non-split 4bpp tiles and `kiwame`? Wait: `kiwame` uses split-half, `madshark`/`zingzip` etc. use interleaved planes!
#[must_use]
pub fn decode_seta_16x16_4bpp_packed(rom: &[u8], colors: usize, colorbase: usize) -> TileSet {
    let count = rom.len() / 128;
    if count == 0 {
        return TileSet::empty(16, 16, 16, colors);
    }
    let mut data = vec![0u8; count * 256];
    for t in 0..count {
        let dst = &mut data[t * 256..(t + 1) * 256];
        let base = t * 128;
        for y in 0..16usize {
            let y_byte = if y < 8 { y * 4 } else { 64 + (y - 8) * 4 };
            for quad in 0..2usize {
                let off = base + y_byte + quad * 32;
                let p0 = rom[off];
                let p1 = rom[off + 1];
                let p2 = rom[off + 2];
                let p3 = rom[off + 3];
                let row_x = y * 16 + quad * 8;
                for x in 0..8usize {
                    let shift = 7 - x;
                    let pen = (((p3 >> shift) & 1) << 3)
                        | (((p2 >> shift) & 1) << 2)
                        | (((p1 >> shift) & 1) << 1)
                        | ((p0 >> shift) & 1);
                    dst[row_x + x] = pen;
                }
            }
        }
    }
    TileSet {
        width: 16,
        height: 16,
        count,
        granularity: 16,
        colors: colors.max(1),
        colorbase,
        data,
    }
}

/// Decodes Seta 16x16 6bpp tilemap layout (charinc `16*16*6 = 1536` bits = 192 bytes, 3 bytes per 8px row x 2 halves):
/// Planes `{ RGN_FRAC(1,2)+16, RGN_FRAC(1,2)+8, RGN_FRAC(1,2)+0, 16, 8, 0 }` (when split in two halves),
/// OR interleaved 24-bit stream from `ROM_LOAD24_BYTE` + `ROM_LOAD24_WORD_SWAP`.
/// Here `rom` is already assembled into the linear MAME region bytes!
#[must_use]
pub fn decode_seta_16x16_6bpp_split(rom: &[u8], colors: usize, colorbase: usize) -> TileSet {
    let half = rom.len() / 2;
    let count = half / 96;
    if count == 0 {
        return TileSet::empty(16, 16, 64, colors);
    }
    let mut data = vec![0u8; count * 256];
    let lo_half = &rom[..half];
    let hi_half = &rom[half..half * 2];

    for t in 0..count {
        let dst = &mut data[t * 256..(t + 1) * 256];
        let base = t * 96;
        for y in 0..16usize {
            let y_byte = if y < 8 { y * 3 } else { 48 + (y - 8) * 3 };
            for quad in 0..2usize {
                let off = base + y_byte + quad * 24;
                let p0 = lo_half[off];
                let p1 = lo_half[off + 1];
                let p2 = lo_half[off + 2];
                let p3 = hi_half[off];
                let p4 = hi_half[off + 1];
                let p5 = hi_half[off + 2];
                let row_x = y * 16 + quad * 8;
                for x in 0..8usize {
                    let shift = 7 - x;
                    let pen = (((p5 >> shift) & 1) << 5)
                        | (((p4 >> shift) & 1) << 4)
                        | (((p3 >> shift) & 1) << 3)
                        | (((p2 >> shift) & 1) << 2)
                        | (((p1 >> shift) & 1) << 1)
                        | ((p0 >> shift) & 1);
                    dst[row_x + x] = pen;
                }
            }
        }
    }
    TileSet {
        width: 16,
        height: 16,
        count,
        granularity: 64,
        colors: colors.max(1),
        colorbase,
        data,
    }
}

/// Decodes Seta 16x16 4bpp layout inside a 6bpp (3-byte-per-row) split-half ROM
/// (`charlayout_16x16_4bpp_6` in `seta.cpp` / `downtown.cpp`: planes `{ RGN_FRAC(1,2)+8, RGN_FRAC(1,2)+0, 8, 0 }`
/// with 24-bit stride per row = 96 bytes per tile half).
#[must_use]
pub fn decode_seta_16x16_4bpp_from_6bpp_split(
    rom: &[u8],
    colors: usize,
    colorbase: usize,
) -> TileSet {
    let half = rom.len() / 2;
    let count = half / 96;
    if count == 0 {
        return TileSet::empty(16, 16, 16, colors);
    }
    let mut data = vec![0u8; count * 256];
    let lo_half = &rom[..half];
    let hi_half = &rom[half..half * 2];

    for t in 0..count {
        let dst = &mut data[t * 256..(t + 1) * 256];
        let base = t * 96;
        for y in 0..16usize {
            let y_byte = if y < 8 { y * 3 } else { 48 + (y - 8) * 3 };
            for quad in 0..2usize {
                let off = base + y_byte + quad * 24;
                let p0 = lo_half[off];
                let p1 = lo_half[off + 1];
                let p2 = hi_half[off];
                let p3 = hi_half[off + 1];
                let row_x = y * 16 + quad * 8;
                for x in 0..8usize {
                    let shift = 7 - x;
                    let pen = (((p3 >> shift) & 1) << 3)
                        | (((p2 >> shift) & 1) << 2)
                        | (((p1 >> shift) & 1) << 1)
                        | ((p0 >> shift) & 1);
                    dst[row_x + x] = pen;
                }
            }
        }
    }
    TileSet {
        width: 16,
        height: 16,
        count,
        granularity: 16,
        colors: colors.max(1),
        colorbase,
        data,
    }
}

/// Decodes Seta X1-020 / DX-101 8x8 8bpp tiles (`x1_020_dx_101.cpp` `tile_layout`):
/// 8 bytes per row (`planes { 56, 48, 40, 32, 24, 16, 8, 0 }`, `x { 0..7 }`, `y { 0, 64, .., 448 }`).
/// Every 8 consecutive bytes form one row of 8 pixels across 8 bitplanes (byte 7 = MSB, byte 0 = LSB).
#[must_use]
pub fn decode_x1_020_8x8_8bpp(rom: &[u8]) -> TileSet {
    let count = rom.len() / 64;
    if count == 0 {
        return TileSet::empty(8, 8, 16, 0x8000 / 16);
    }
    let mut data = vec![0u8; count * 64];
    for t in 0..count {
        let src = &rom[t * 64..(t + 1) * 64];
        let dst = &mut data[t * 64..(t + 1) * 64];
        for y in 0..8usize {
            let row = &src[y * 8..y * 8 + 8];
            let out = &mut dst[y * 8..y * 8 + 8];
            for (x, slot) in out.iter_mut().enumerate() {
                let shift = 7 - x;
                let pen = (((row[7] >> shift) & 1) << 7)
                    | (((row[6] >> shift) & 1) << 6)
                    | (((row[5] >> shift) & 1) << 5)
                    | (((row[4] >> shift) & 1) << 4)
                    | (((row[3] >> shift) & 1) << 3)
                    | (((row[2] >> shift) & 1) << 2)
                    | (((row[1] >> shift) & 1) << 1)
                    | ((row[0] >> shift) & 1);
                *slot = pen;
            }
        }
    }
    TileSet { width: 8, height: 8, count, granularity: 16, colors: 0x8000 / 16, colorbase: 0, data }
}

/// Interleaves a 1-byte plane ROM (`ROM_LOAD24_BYTE` at offset 0) and a 2-byte word-swapped plane ROM
/// (`ROM_LOAD24_WORD_SWAP` at offset 1) into a 3-byte-per-word stream matching MAME's 24-bit ROM loading.
#[must_use]
pub fn interleave_24bit_byte_word_swap(byte_rom: &[u8], word_rom: &[u8]) -> Vec<u8> {
    let n = byte_rom.len().min(word_rom.len() / 2);
    let mut out = vec![0u8; n * 3];
    for i in 0..n {
        out[i * 3] = byte_rom[i];
        out[i * 3 + 1] = word_rom[i * 2 + 1];
        out[i * 3 + 2] = word_rom[i * 2];
    }
    out
}

/// Interleaves three 1-byte plane ROMs (`ROM_LOAD24_BYTE` at offsets 0, 1, 2) into a 3-byte-per-word stream.
#[must_use]
pub fn interleave_24bit_three_bytes(r0: &[u8], r1: &[u8], r2: &[u8]) -> Vec<u8> {
    let n = r0.len().min(r1.len()).min(r2.len());
    let mut out = vec![0u8; n * 3];
    for i in 0..n {
        out[i * 3] = r0[i];
        out[i * 3 + 1] = r1[i];
        out[i * 3 + 2] = r2[i];
    }
    out
}

// ============================================================================
// Seta X1-001A / X1-002A Sprite Generator (x1_001.cpp)
// ============================================================================

/// Configuration offsets for [`X1001`] (matches MAME per-game kludges in `seta.cpp`/`downtown.cpp`/`kiwame.cpp`).
#[derive(Clone, Copy, Debug)]
pub struct X1001Config {
    /// Foreground X offset when screen is flipped.
    pub fg_flipxoffs: i32,
    /// Foreground X offset when screen is unflipped.
    pub fg_noflipxoffs: i32,
    /// Foreground Y offset when screen is flipped.
    pub fg_flipyoffs: i32,
    /// Foreground Y offset when screen is unflipped.
    pub fg_noflipyoffs: i32,
    /// Background X offset when screen is flipped.
    pub bg_flipxoffs: i32,
    /// Background X offset when screen is unflipped.
    pub bg_noflipxoffs: i32,
    /// Background Y offset when screen is flipped.
    pub bg_flipyoffs: i32,
    /// Background Y offset when screen is unflipped.
    pub bg_noflipyoffs: i32,
    /// Color code base added to foreground sprites.
    pub colorbase: i32,
    /// Maximum sprite index to draw (`0x1FF` by default, lower on `mjyuugi` etc.).
    pub spritelimit: i32,
    /// Transparent pen index (`0` by default).
    pub transpen: u8,
}

impl Default for X1001Config {
    fn default() -> Self {
        Self {
            fg_flipxoffs: 0,
            fg_noflipxoffs: 0,
            fg_flipyoffs: 0,
            fg_noflipyoffs: 0,
            bg_flipxoffs: 0,
            bg_noflipxoffs: 0,
            bg_flipyoffs: 0,
            bg_noflipyoffs: 0,
            colorbase: 0,
            spritelimit: 0x1FF,
            transpen: 0,
        }
    }
}

/// Seta X1-001A / X1-002A sprite and column-tilemap chip.
pub struct X1001 {
    /// Static alignment configuration.
    pub cfg: X1001Config,
    /// Sprite Y low bytes (0x000..0x1FF) + background scroll RAM (0x200..0x2FF).
    pub spriteylow: Vec<u8>,
    /// Sprite code / X / attribute RAM (0x2000 16-bit words).
    pub spritecode: Vec<u16>,
    /// 4 sprite control registers.
    pub spritectrl: [u8; 4],
    /// Background opaque/transparency control byte (bit 7 = opaque).
    pub bgflag: u8,
}

impl X1001 {
    /// Creates a new X1-001 with MAME's power-on RAM fill (`0xFF` / `0xFFFF`).
    #[must_use]
    pub fn new(cfg: X1001Config) -> Self {
        Self {
            cfg,
            spriteylow: vec![0xFF; 0x300],
            spritecode: vec![0xFFFF; 0x2000],
            spritectrl: [0xFF; 4],
            bgflag: 0,
        }
    }

    /// Resets volatile state to power-on values.
    pub fn reset(&mut self) {
        self.spriteylow.fill(0xFF);
        self.spritecode.fill(0xFFFF);
        self.spritectrl = [0xFF; 4];
        self.bgflag = 0;
    }

    /// 16-bit read of sprite control register (`offset: 0..4`).
    #[inline]
    #[must_use]
    pub fn spritectrl_r16(&self, offset: usize) -> u16 {
        u16::from(self.spritectrl[offset & 3])
    }

    /// 16-bit write to sprite control register (low byte only, matching MAME `ACCESSING_BITS_0_7`).
    #[inline]
    pub fn spritectrl_w16(&mut self, offset: usize, data: u16, mask: u16) {
        if (mask & 0x00FF) != 0 {
            self.spritectrl[offset & 3] = data as u8;
        }
    }

    /// 8-bit read of sprite control register.
    #[inline]
    #[must_use]
    pub fn spritectrl_r8(&self, offset: usize) -> u8 {
        self.spritectrl[offset & 3]
    }

    /// 8-bit write to sprite control register.
    #[inline]
    pub fn spritectrl_w8(&mut self, offset: usize, data: u8) {
        self.spritectrl[offset & 3] = data;
    }

    /// 16-bit read of sprite Y-low / scroll RAM (`offset: 0..0x300`).
    #[inline]
    #[must_use]
    pub fn spriteylow_r16(&self, offset: usize) -> u16 {
        if offset < self.spriteylow.len() { u16::from(self.spriteylow[offset]) } else { 0xFF }
    }

    /// 16-bit write to sprite Y-low / scroll RAM (low byte only).
    #[inline]
    pub fn spriteylow_w16(&mut self, offset: usize, data: u16, mask: u16) {
        if (mask & 0x00FF) != 0 && offset < self.spriteylow.len() {
            self.spriteylow[offset] = data as u8;
        }
    }

    /// 8-bit read of sprite Y-low / scroll RAM.
    #[inline]
    #[must_use]
    pub fn spriteylow_r8(&self, offset: usize) -> u8 {
        if offset < self.spriteylow.len() { self.spriteylow[offset] } else { 0xFF }
    }

    /// 8-bit write to sprite Y-low / scroll RAM.
    #[inline]
    pub fn spriteylow_w8(&mut self, offset: usize, data: u8) {
        if offset < self.spriteylow.len() {
            self.spriteylow[offset] = data;
        }
    }

    /// 16-bit read of sprite code/X/attr RAM (`offset: 0..0x2000`).
    #[inline]
    #[must_use]
    pub fn spritecode_r16(&self, offset: usize) -> u16 {
        if offset < self.spritecode.len() { self.spritecode[offset] } else { 0xFFFF }
    }

    /// 16-bit write to sprite code/X/attr RAM with byte mask.
    #[inline]
    pub fn spritecode_w16(&mut self, offset: usize, data: u16, mask: u16) {
        if offset < self.spritecode.len() {
            self.spritecode[offset] = (self.spritecode[offset] & !mask) | (data & mask);
        }
    }

    /// 8-bit low-byte read of spritecode RAM.
    #[inline]
    #[must_use]
    pub fn spritecodelow_r8(&self, offset: usize) -> u8 {
        if offset < self.spritecode.len() { (self.spritecode[offset] & 0xFF) as u8 } else { 0xFF }
    }

    /// 8-bit low-byte write to spritecode RAM.
    #[inline]
    pub fn spritecodelow_w8(&mut self, offset: usize, data: u8) {
        if offset < self.spritecode.len() {
            self.spritecode[offset] = (self.spritecode[offset] & 0xFF00) | u16::from(data);
        }
    }

    /// 8-bit high-byte read of spritecode RAM.
    #[inline]
    #[must_use]
    pub fn spritecodehigh_r8(&self, offset: usize) -> u8 {
        if offset < self.spritecode.len() { (self.spritecode[offset] >> 8) as u8 } else { 0xFF }
    }

    /// 8-bit high-byte write to spritecode RAM.
    #[inline]
    pub fn spritecodehigh_w8(&mut self, offset: usize, data: u8) {
        if offset < self.spritecode.len() {
            self.spritecode[offset] = (self.spritecode[offset] & 0x00FF) | (u16::from(data) << 8);
        }
    }

    /// Writes the background transparency control byte.
    #[inline]
    pub fn spritebgflag_w8(&mut self, data: u8) {
        self.bgflag = data;
    }

    /// Returns `true` when the X1-001 screen-flip bit (`spritectrl[0] & 0x40`) is active.
    #[inline]
    #[must_use]
    pub const fn flip_screen(&self) -> bool {
        (self.spritectrl[0] & 0x40) != 0
    }

    /// Performs Seta-style end-of-frame sprite buffer copy (`setac_eof`).
    pub fn setac_eof(&mut self) {
        let ctrl2 = self.spritectrl[1];
        if (ctrl2 & 0x20) == 0 {
            if (ctrl2 & 0x40) != 0 {
                self.spritecode.copy_within(0x1000..0x1800, 0x0000);
            } else {
                self.spritecode.copy_within(0x0000..0x0800, 0x1000);
            }
        }
    }

    /// Performs TNZS-style end-of-frame sprite buffer copy (`tnzs_eof`, used by `srmp2`/`champbwl`).
    pub fn tnzs_eof(&mut self) {
        let ctrl2 = self.spritectrl[1];
        if (ctrl2 & 0x20) == 0 {
            if (ctrl2 & 0x40) != 0 {
                self.spritecode.copy_within(0x0800..0x0C00, 0x0000);
            } else {
                self.spritecode.copy_within(0x0000..0x0400, 0x0800);
            }
            self.spritecode.copy_within(0x0C00..0x1000, 0x0400);
        }
    }

    /// Draws the X1-001 column-based background layer into an indexed framebuffer.
    pub fn draw_background(
        &self,
        gfx: &TileSet,
        fb: &mut [u16],
        fb_width: usize,
        clip: ClipRect,
        bank_size: usize,
    ) {
        let total_color_codes = gfx.colors.max(1);
        let ctrl = self.spritectrl[0];
        let ctrl2 = self.spritectrl[1];
        let flip = (ctrl & 0x40) != 0;
        let mut numcol = usize::from(ctrl2 & 0x0F);
        if numcol == 1 {
            numcol = 16;
        }

        let scrollram = &self.spriteylow[0x200..0x300];
        let bank = if ((ctrl2 ^ (!ctrl2 << 1)) & 0x40) != 0 { bank_size } else { 0 };

        let mut startcol = 0usize;
        if (ctrl & 0x01) != 0 {
            startcol += 4;
        }
        if (ctrl & 0x02) != 0 {
            startcol += 8;
        }

        let xoffs = if flip { self.cfg.bg_flipxoffs } else { self.cfg.bg_noflipxoffs };
        let yoffs = if flip { self.cfg.bg_flipyoffs } else { self.cfg.bg_noflipyoffs };
        let transpen = if (self.bgflag & 0x80) != 0 { None } else { Some(self.cfg.transpen) };
        let upper = u32::from(self.spritectrl[2]) | (u32::from(self.spritectrl[3]) << 8);
        let max_y = 0xF0i32;

        for col in 0..numcol {
            let scrollx = i32::from(scrollram[col * 0x10 + 4]);
            let scrolly = i32::from(scrollram[col * 0x10]);

            for offs in 0..0x20usize {
                let i = ((col + startcol) & 0x0F) * 32 + offs;
                let code_idx = i + 0x400 + bank;
                let color_idx = i + 0x600 + bank;
                if color_idx >= self.spritecode.len() {
                    continue;
                }
                let raw_code = self.spritecode[code_idx];
                let raw_color = self.spritecode[color_idx];

                let mut flipx = (raw_code & 0x8000) != 0;
                let mut flipy = (raw_code & 0x4000) != 0;
                let mut sx = scrollx + xoffs + ((offs & 1) as i32) * 16;
                let mut sy = -(scrolly + yoffs) + ((offs / 2) as i32) * 16;

                if (upper & (1 << col)) != 0 {
                    sx -= 256;
                }
                if flip {
                    sy = max_y - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let color = (usize::from(raw_color >> 11)) % total_color_codes;
                let code = usize::from(raw_code & 0x3FFF);
                let pal_base = (gfx.colorbase + color * gfx.granularity) as u16;
                let wx = sx & 0x1FF;
                let wy = sy & 0x0FF;

                blit_tile_16x16(
                    gfx, code, pal_base, flipx, flipy, wx, wy, transpen, fb, fb_width, clip,
                );
                blit_tile_16x16(
                    gfx,
                    code,
                    pal_base,
                    flipx,
                    flipy,
                    wx - 512,
                    wy,
                    transpen,
                    fb,
                    fb_width,
                    clip,
                );
                blit_tile_16x16(
                    gfx,
                    code,
                    pal_base,
                    flipx,
                    flipy,
                    wx,
                    wy - 256,
                    transpen,
                    fb,
                    fb_width,
                    clip,
                );
                blit_tile_16x16(
                    gfx,
                    code,
                    pal_base,
                    flipx,
                    flipy,
                    wx - 512,
                    wy - 256,
                    transpen,
                    fb,
                    fb_width,
                    clip,
                );
            }
        }
    }

    /// Draws the X1-001 foreground sprites into an indexed framebuffer.
    ///
    /// `screen_height` and `vis_max_y` match MAME's `screen.height()` and `screen.visible_area().max_y`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_foreground<F>(
        &self,
        gfx: &TileSet,
        fb: &mut [u16],
        fb_width: usize,
        screen_height: i32,
        vis_max_y: i32,
        clip: ClipRect,
        bank_size: usize,
        gfxbank_cb: F,
    ) where
        F: Fn(usize, u16) -> usize,
    {
        let screenflip = (self.spritectrl[0] & 0x40) != 0;
        let ctrl2 = self.spritectrl[1];
        let total_color_codes = gfx.colors.max(1);

        let xoffs = if screenflip { self.cfg.fg_flipxoffs } else { self.cfg.fg_noflipxoffs };
        let yoffs = if screenflip { self.cfg.fg_flipyoffs } else { self.cfg.fg_noflipyoffs };

        let bank = if ((ctrl2 ^ (!ctrl2 << 1)) & 0x40) != 0 { bank_size } else { 0 };

        let char_base = bank;
        let x_base = 0x200 + bank;
        let transpen = Some(self.cfg.transpen);
        let max_y = screen_height;

        let mut i = self.cfg.spritelimit;
        while i >= 0 {
            let idx = i as usize;
            let raw_char = self.spritecode[char_base + idx];
            let raw_x = self.spritecode[x_base + idx];

            let mut code = usize::from(raw_char & 0x3FFF);
            let mut color = usize::from((raw_x & 0xF800) >> 11);
            let sx = i32::from(raw_x & 0x00FF) - i32::from(raw_x & 0x0100);
            let mut sy = i32::from(self.spriteylow[idx]);
            let mut flipx = (raw_char & 0x8000) != 0;
            let mut flipy = (raw_char & 0x4000) != 0;

            code = gfxbank_cb(code, raw_x >> 8);
            color %= total_color_codes;
            color = (color as i32 + self.cfg.colorbase).max(0) as usize;

            if screenflip {
                sy = max_y - sy + (screen_height - (vis_max_y + 1));
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_base = (gfx.colorbase + color * gfx.granularity) as u16;
            let wx = (sx + xoffs) & 0x1FF;
            let wy = max_y - ((sy + yoffs) & 0x0FF);

            blit_tile_16x16(
                gfx, code, pal_base, flipx, flipy, wx, wy, transpen, fb, fb_width, clip,
            );
            blit_tile_16x16(
                gfx,
                code,
                pal_base,
                flipx,
                flipy,
                wx - 512,
                wy,
                transpen,
                fb,
                fb_width,
                clip,
            );
            blit_tile_16x16(
                gfx,
                code,
                pal_base,
                flipx,
                flipy,
                wx,
                wy - 256,
                transpen,
                fb,
                fb_width,
                clip,
            );
            blit_tile_16x16(
                gfx,
                code,
                pal_base,
                flipx,
                flipy,
                wx - 512,
                wy - 256,
                transpen,
                fb,
                fb_width,
                clip,
            );

            i -= 1;
        }
    }

    /// Convenience helper calling [`Self::draw_background`] then [`Self::draw_foreground`].
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites<F>(
        &self,
        gfx: &TileSet,
        fb: &mut [u16],
        fb_width: usize,
        screen_height: i32,
        vis_max_y: i32,
        clip: ClipRect,
        bank_size: usize,
        gfxbank_cb: F,
    ) where
        F: Fn(usize, u16) -> usize,
    {
        self.draw_background(gfx, fb, fb_width, clip, bank_size);
        self.draw_foreground(
            gfx,
            fb,
            fb_width,
            screen_height,
            vis_max_y,
            clip,
            bank_size,
            gfxbank_cb,
        );
    }
}

impl Stateful for X1001 {
    fn state(&mut self, io: &mut StateIo) {
        self.spriteylow.state(io);
        self.spritecode.state(io);
        self.spritectrl.state(io);
        self.bgflag.state(io);
    }
}

/// Fast 16x16 tile blitter into an indexed `u16` framebuffer with clipping and flip.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn blit_tile_16x16(
    gfx: &TileSet,
    code: usize,
    pal_base: u16,
    flipx: bool,
    flipy: bool,
    dx: i32,
    dy: i32,
    transpen: Option<u8>,
    fb: &mut [u16],
    fb_width: usize,
    clip: ClipRect,
) {
    if dx + 15 < clip.min_x || dx > clip.max_x || dy + 15 < clip.min_y || dy > clip.max_y {
        return;
    }
    let tile = gfx.tile(code);
    let y_start = (clip.min_y - dy).max(0);
    let y_end = (clip.max_y - dy).min(15);
    let x_start = (clip.min_x - dx).max(0);
    let x_end = (clip.max_x - dx).min(15);

    for py in y_start..=y_end {
        let sy = if flipy { 15 - py } else { py } as usize;
        let src_row = &tile[sy * 16..sy * 16 + 16];
        let dst_y = (dy + py) as usize;
        let dst_row = &mut fb[dst_y * fb_width..(dst_y + 1) * fb_width];

        for px in x_start..=x_end {
            let sx = if flipx { 15 - px } else { px } as usize;
            let pen = src_row[sx];
            if transpen == Some(pen) {
                continue;
            }
            dst_row[(dx + px) as usize] = pal_base.wrapping_add(u16::from(pen));
        }
    }
}

// ============================================================================
// Seta X1-012 / X1-011 Tilemap Layer (x1_012.cpp)
// ============================================================================

/// Seta X1-012 64x32 16x16 dual-bank tilemap layer.
pub struct X1012 {
    /// Video RAM (0x2000 16-bit words = 0x4000 bytes: two 0x1000-word banks).
    pub vram: Vec<u16>,
    /// Video control registers (0: scroll X, 1: scroll Y, 2: bank/mode/flags).
    pub vctrl: [u16; 3],
    /// Selected RAM bank (`0` or `1`).
    pub rambank: u8,
    /// Per-layer X offsets `[noflip, flip]`.
    pub xoffsets: [i32; 2],
    /// Computed effective scroll X.
    pub scrollx: i32,
    /// Computed effective scroll Y.
    pub scrolly: i32,
}

impl X1012 {
    /// Creates a new X1-012 tilemap layer with the given `[noflip, flip]` X offsets.
    #[must_use]
    pub fn new(xoffsets: [i32; 2]) -> Self {
        Self { vram: vec![0; 0x2000], vctrl: [0; 3], rambank: 0, xoffsets, scrollx: 0, scrolly: 0 }
    }

    /// Resets VRAM and control registers.
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.vctrl = [0; 3];
        self.rambank = 0;
        self.scrollx = 0;
        self.scrolly = 0;
    }

    /// 16-bit VRAM read (`offset: 0..0x2000`).
    #[inline]
    #[must_use]
    pub fn vram_r(&self, offset: usize) -> u16 {
        self.vram[offset & 0x1FFF]
    }

    /// 16-bit VRAM write with byte mask.
    #[inline]
    pub fn vram_w(&mut self, offset: usize, data: u16, mask: u16) {
        let idx = offset & 0x1FFF;
        self.vram[idx] = (self.vram[idx] & !mask) | (data & mask);
    }

    /// 16-bit control register read (`offset: 0..3`).
    #[inline]
    #[must_use]
    pub fn vctrl_r(&self, offset: usize) -> u16 {
        if offset < 3 { self.vctrl[offset] } else { 0 }
    }

    /// 16-bit control register write with byte mask.
    #[inline]
    pub fn vctrl_w(&mut self, offset: usize, data: u16, mask: u16) {
        if offset >= 3 {
            return;
        }
        if offset == 2 && (mask & 0x00FF) != 0 {
            self.rambank = if (data & 0x0008) != 0 { 1 } else { 0 };
        }
        self.vctrl[offset] = (self.vctrl[offset] & !mask) | (data & mask);
    }

    /// Updates effective scroll coordinates (`update_scroll` from `x1_012.cpp`).
    pub fn update_scroll(&mut self, vis_dimy: i32, flip: bool) {
        let mut x = i32::from(self.vctrl[0] as i16);
        let mut y = i32::from(self.vctrl[1] as i16);

        x += 0x10 - self.xoffsets[usize::from(flip)];
        y -= (256 - vis_dimy) / 2;
        if flip {
            x = -x - 512;
            y -= vis_dimy;
        }
        self.scrollx = x;
        self.scrolly = y;
    }

    /// Draws the tilemap layer into an indexed framebuffer.
    ///
    /// Supports both 4bpp (`gfx0`) and optional 6bpp (`gfx1`, selected when `vctrl[2] & 0x10 != 0`).
    /// When `palette_effect` is `true` and `palette_entries > 0`, pixels with the last color code
    /// add `palette_entries / 2` to the destination pen (exact `draw_tilemap_palette_effect`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw<F>(
        &self,
        gfx0: &TileSet,
        gfx1: Option<&TileSet>,
        fb: &mut [u16],
        fb_width: usize,
        clip: ClipRect,
        flip: bool,
        opaque: bool,
        palette_effect: bool,
        palette_entries: usize,
        tile_offset_cb: F,
    ) where
        F: Fn(u16) -> u16,
    {
        let use_gfx1 = (self.vctrl[2] & 0x10) != 0;
        let gfx = if use_gfx1 { gfx1.unwrap_or(gfx0) } else { gfx0 };
        let vram_base = if self.rambank != 0 { 0x1000 } else { 0 };
        let vram = &self.vram[vram_base..vram_base + 0x1000];

        let gran = gfx.granularity;
        let opaque_mask = gran.saturating_sub(1);
        let effect_color = gfx.colors.saturating_sub(1);
        let half_pal = (palette_entries / 2) as u16;

        // Tilemap dimensions: 64x32 tiles of 16x16 = 1024x512 pixels.
        for sy in clip.min_y..=clip.max_y {
            let map_y = if !flip {
                (sy + self.scrolly) & 511
            } else {
                // MAME tilemap flip_xy flips both X and Y relative to screen size (vis_dimy handled by scrolly)
                (511 - ((sy + self.scrolly) & 511)) & 511
            };
            let ty = (map_y >> 4) as usize;
            let py_base = (map_y & 15) as usize;
            let dst_row = &mut fb[sy as usize * fb_width..(sy as usize + 1) * fb_width];

            for sx in clip.min_x..=clip.max_x {
                let map_x = if !flip {
                    (sx + self.scrollx) & 1023
                } else {
                    (1023 - ((sx + self.scrollx) & 1023)) & 1023
                };
                let tx = (map_x >> 4) as usize;
                let px_base = (map_x & 15) as usize;

                let tile_idx = (ty << 6) | tx;
                let raw = vram[tile_idx];
                let attr = vram[tile_idx + 0x800];

                let code = usize::from(tile_offset_cb(raw & 0x3FFF));
                // MAME TILE_FLIPXY((raw & 0xC000) >> 14): bit 15 flips X, bit 14 flips Y.
                let flipx = (raw & 0x8000) != 0;
                let flipy = (raw & 0x4000) != 0;
                let color = usize::from(attr & 0x1F) % gfx.colors.max(1);

                let tile = gfx.tile(code);
                let px = if flipx { 15 - px_base } else { px_base };
                let py = if flipy { 15 - py_base } else { py_base };
                let pen = usize::from(tile[py * 16 + px]);

                if !opaque && (pen & opaque_mask) == 0 {
                    continue;
                }

                if palette_effect && color == effect_color && half_pal > 0 {
                    dst_row[sx as usize] = dst_row[sx as usize].wrapping_add(half_pal);
                } else {
                    dst_row[sx as usize] = (gfx.colorbase + color * gran + pen) as u16;
                }
            }
        }
    }
}

impl Stateful for X1012 {
    fn state(&mut self, io: &mut StateIo) {
        self.vram.state(io);
        self.vctrl.state(io);
        self.rambank.state(io);
        self.scrollx.state(io);
        self.scrolly.state(io);
    }
}

// ============================================================================
// Allumer X1-020 / NEC DX-101 VDP (x1_020_dx_101.cpp)
// ============================================================================

/// Variable-bpp draw mode entry from `x1_020_dx_101.cpp` (`BPP_MASK_TABLE`).
#[derive(Clone, Copy)]
struct X1020DrawMode {
    gfx_mask: u8,
    gfx_shift: u8,
    shadow: i32,
}

const X1020_BPP_TABLE: [X1020DrawMode; 8] = [
    X1020DrawMode { gfx_mask: 0xFF, gfx_shift: 0, shadow: 4 },
    X1020DrawMode { gfx_mask: 0x30, gfx_shift: 4, shadow: 2 },
    X1020DrawMode { gfx_mask: 0x07, gfx_shift: 0, shadow: 3 },
    X1020DrawMode { gfx_mask: 0xFF, gfx_shift: 0, shadow: 0 },
    X1020DrawMode { gfx_mask: 0x0F, gfx_shift: 0, shadow: 3 },
    X1020DrawMode { gfx_mask: 0xF0, gfx_shift: 4, shadow: 4 },
    X1020DrawMode { gfx_mask: 0x3F, gfx_shift: 0, shadow: 5 },
    X1020DrawMode { gfx_mask: 0xFF, gfx_shift: 0, shadow: 8 },
];

/// Allumer X1-020 / NEC DX-101 video controller (`seta2`).
pub struct X1020 {
    /// 256 KiB sprite / floating-tilemap RAM (0x20000 16-bit words).
    pub spriteram: Vec<u16>,
    /// 4 KiB private buffered sprite list (0x800 16-bit words).
    pub private_spriteram: Vec<u16>,
    /// 32 16-bit video control registers (`0x00..=0x3E` byte offsets).
    pub vregs: [u16; 0x20],
    /// Raster IRQ enable register (`vreg 0x3C`).
    pub raster_enabled: u16,
    /// Raster IRQ target scanline (`vreg 0x3E`).
    pub raster_position: u16,
    /// Armed raster trigger flag for the current/next scanline pass.
    pub raster_armed: bool,
    /// Flip-screen latches from `vreg 0x1C / 0x2A / 0x2C`.
    pub flip_screen: bool,
    /// Horizontal flip latch.
    pub flip_x: bool,
    /// Vertical flip latch.
    pub flip_y: bool,
}

impl X1020 {
    /// Creates a cleared X1-020 VDP instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            spriteram: vec![0; 0x20000],
            private_spriteram: vec![0; 0x800],
            vregs: [0; 0x20],
            raster_enabled: 0,
            raster_position: 0,
            raster_armed: false,
            flip_screen: false,
            flip_x: false,
            flip_y: false,
        }
    }

    /// Resets volatile VDP state.
    pub fn reset(&mut self) {
        self.spriteram.fill(0);
        self.private_spriteram.fill(0);
        self.vregs = [0; 0x20];
        self.raster_enabled = 0;
        self.raster_position = 0;
        self.raster_armed = false;
        self.flip_screen = false;
        self.flip_x = false;
        self.flip_y = false;
    }

    /// 16-bit read of sprite RAM (`word_offset: 0..0x20000`).
    #[inline]
    #[must_use]
    pub fn spriteram_r(&self, word_offset: usize) -> u16 {
        self.spriteram[word_offset & 0x1FFFF]
    }

    /// 16-bit write to sprite RAM with byte mask.
    #[inline]
    pub fn spriteram_w(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & 0x1FFFF;
        self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
    }

    /// 16-bit read of VDP register (`word_offset: 0..0x20`).
    #[inline]
    #[must_use]
    pub fn vregs_r(&self, word_offset: usize) -> u16 {
        self.vregs[word_offset & 0x1F]
    }

    /// 16-bit write to VDP register (`word_offset: 0..0x20`).
    ///
    /// Returns `true` if a same-line raster IRQ should be scheduled immediately.
    pub fn vregs_w(&mut self, word_offset: usize, data: u16, mask: u16) {
        let reg = word_offset & 0x1F;
        self.vregs[reg] = (self.vregs[reg] & !mask) | (data & mask);
        let val = self.vregs[reg];

        match reg * 2 {
            0x1C => {
                self.flip_screen = (val & 1) != 0;
            }
            0x2A => {
                self.flip_x = (val & 1) != 0;
            }
            0x2C => {
                self.flip_y = (val & 1) != 0;
            }
            0x24 | 0x26 => {
                if data != 0 {
                    self.copy_sprite_list();
                }
            }
            0x3C => {
                self.raster_enabled = (self.raster_enabled & !mask) | (data & mask);
                self.raster_armed = true;
            }
            0x3E => {
                self.raster_position = (self.raster_position & !mask) | (data & mask);
            }
            _ => {}
        }
    }

    /// Copies and reformats the display list at `0x3000` into `private_spriteram` and `spriteram[0..]`,
    /// matching `x1_020_dx_101.cpp` lines 313-358.
    fn copy_sprite_list(&mut self) {
        let mut current_sprite_entry = 0usize;
        let mut i = 0usize;
        while i < 0x1000 / 2 {
            let base = (0x3000 / 2) + i;
            let raw0 = self.spriteram[base];
            self.private_spriteram[i] = raw0;
            self.private_spriteram[i + 1] = self.spriteram[base + 1];
            self.private_spriteram[i + 2] = self.spriteram[base + 2];

            let sprite = self.spriteram[base + 3];
            self.private_spriteram[i + 3] =
                (((current_sprite_entry / 4) as u16) & 0x7FFF) | (sprite & 0x8000);

            let list2addr = usize::from(sprite & 0x7FFF) * 4;
            let num = usize::from(raw0 & 0xFF);

            for j in 0..=num {
                if current_sprite_entry < 0x3000 / 2 {
                    let src = list2addr + j * 4;
                    self.spriteram[current_sprite_entry] = self.spriteram[src & 0x1FFFF];
                    self.spriteram[current_sprite_entry + 1] = self.spriteram[(src + 1) & 0x1FFFF];
                    self.spriteram[current_sprite_entry + 2] = self.spriteram[(src + 2) & 0x1FFFF];
                    self.spriteram[current_sprite_entry + 3] = self.spriteram[(src + 3) & 0x1FFFF];
                    current_sprite_entry += 4;
                }
            }

            if (raw0 & 0x8000) != 0 {
                if sprite == 0x0000 {
                    self.private_spriteram[i + 3] |= 0x4000;
                }
                break;
            }
            i += 4;
        }
    }

    /// Checks whether a raster IRQ should fire on `scanline` (consumes `raster_armed` when fired).
    #[inline]
    pub fn check_raster_irq(&mut self, scanline: i32) -> bool {
        if self.raster_armed
            && (self.raster_enabled & 1) != 0
            && i32::from(self.raster_position) == scanline
        {
            self.raster_armed = false;
            true
        } else {
            false
        }
    }

    /// Renders a single visible scanline `y` (in `0..screen_height`) into `fb`.
    #[allow(clippy::too_many_arguments)]
    pub fn render_scanline(
        &self,
        gfx: &TileSet,
        fb: &mut [u16],
        fb_width: usize,
        min_x: i32,
        max_x: i32,
        y: i32,
        bg_pen: u16,
    ) {
        let row_start = y as usize * fb_width;
        let row_end = row_start + fb_width;
        if row_end > fb.len() {
            return;
        }
        let dest = &mut fb[row_start..row_end];
        let x0 = min_x.max(0) as usize;
        let x1 = (max_x + 1).min(fb_width as i32) as usize;
        dest[x0..x1].fill(bg_pen);

        // Bit 0 of vreg 0x30 blanks the screen.
        if (self.vregs[0x30 / 2] & 1) != 0 {
            return;
        }

        let mut yoffset = ((u32::from(self.vregs[0x1A / 2]) << 16)
            | u32::from(self.vregs[0x18 / 2]))
            & 0x07FF_FFFF;
        yoffset = 0x07FF_FFFF - yoffset;

        let mut yzoom = ((u32::from(self.vregs[0x1E / 2]) << 16) | u32::from(self.vregs[0x1C / 2]))
            & 0x07FF_FFFF;
        let mut yzoom_inverted = false;
        if (yzoom & 0x0400_0000) != 0 {
            yzoom = 0x0800_0000 - yzoom;
            yzoom_inverted = true;
        }

        let mut xoffset = (((u32::from(self.vregs[0x12 / 2]) << 16)
            | u32::from(self.vregs[0x10 / 2]))
            & 0x07FF_FFFF) as i32;
        if (xoffset & 0x0400_0000) != 0 {
            xoffset -= 0x0800_0000;
        }

        let mut xzoom = (u32::from(self.vregs[0x16 / 2]) << 16) | u32::from(self.vregs[0x14 / 2]);
        if (xzoom & 0x0400_0000) != 0 {
            xzoom = 0x0800_0000u32.wrapping_sub(xzoom);
        }
        if xzoom == 0 {
            return;
        }

        let inc2 = (0x1_0000_0000u64 / u64::from(xzoom)) as u32;

        let yy = if !yzoom_inverted {
            y
        } else {
            let mut v = ((y as u32).wrapping_mul(yzoom).wrapping_add(yoffset) & 0x07FF_FFFF) >> 16;
            if (v & 0x400) != 0 {
                v = v.wrapping_sub(0x800);
            }
            v as i32
        };

        self.draw_sprites_line(gfx, dest, min_x, max_x, yy, y, xoffset, inc2);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprites_line(
        &self,
        gfx: &TileSet,
        dest: &mut [u16],
        min_x: i32,
        max_x: i32,
        scanline: i32,
        realscanline: i32,
        xoffset: i32,
        xzoom: u32,
    ) {
        let mut s1_idx = 0usize;
        let spr_end = self.spriteram.len();

        while s1_idx < 0x1000 / 2 {
            let raw0 = self.private_spriteram[s1_idx];
            let raw1 = self.private_spriteram[s1_idx + 1];
            let raw2 = self.private_spriteram[s1_idx + 2];
            let sprite = self.private_spriteram[s1_idx + 3];

            let global_sizex = i32::from(raw1 & 0xFC00);
            let global_sizey = i32::from(raw2 & 0xFC00);

            let nozoom_fixed = (raw0 & 0x4000) != 0;
            let opaque = (raw0 & 0x2000) != 0;
            let use_global_size = (raw0 & 0x1000) != 0;
            let mut use_shadow = (raw0 & 0x0800) != 0;
            let which_gfx = usize::from((raw0 & 0x0700) >> 8);
            let xoffs = i32::from(raw1 & 0x03FF);
            let mut yoffs = i32::from(raw2 & 0x03FF);
            if (yoffs & 0x200) != 0 {
                yoffs -= 0x400;
            }

            let global_xoffset = if nozoom_fixed { 0x80 } else { 0 };
            let global_yoffset = if nozoom_fixed { -0x90 } else { 0 };

            let (usedscanline, usedxzoom, usedxoffset) = if nozoom_fixed {
                use_shadow = false;
                (realscanline, 0x10000u32, 0i32)
            } else {
                (scanline, xzoom, xoffset)
            };

            let num = usize::from(raw0 & 0x00FF) + 1;
            let sprite_ptr = usize::from(sprite & 0x7FFF);
            let mode = X1020_BPP_TABLE[which_gfx & 7];
            let shadow = if use_shadow { mode.shadow } else { 0 };
            let xoff_px = usedxoffset >> 16;
            let is_unit_zoom = usedxzoom == 0x10000;

            if sprite_ptr < 0x3000 / 8 {
                let mut s2_idx = sprite_ptr * 4;
                for _ in 0..num {
                    if s2_idx + 3 >= spr_end {
                        break;
                    }
                    let w0 = self.spriteram[s2_idx];
                    let w1 = self.spriteram[s2_idx + 1];
                    let w2 = self.spriteram[s2_idx + 2];
                    let w3 = self.spriteram[s2_idx + 3];
                    s2_idx += 4;

                    if (sprite & 0x8000) != 0 {
                        // Floating tilemap sprite
                        let mut sy = (i32::from(w1 & 0x3FF) + global_yoffset) & 0x3FF;
                        if (sy & 0x200) != 0 {
                            sy -= 0x400;
                        }
                        let local_sizey = i32::from(w1 & 0xFC00);
                        let height = (((if use_global_size { global_sizey } else { local_sizey })
                            & 0xFC00)
                            >> 10)
                            + 1;

                        let mut firstline = (sy + yoffs) & 0x3FF;
                        if (firstline & 0x200) != 0 {
                            firstline -= 0x400;
                        }
                        let mut endline = firstline + height * 0x10 - 1;
                        if (endline & 0x200) != 0 {
                            endline -= 0x400;
                        }
                        if endline >= firstline {
                            if firstline > usedscanline || endline < usedscanline {
                                continue;
                            }
                        } else if usedscanline > endline && usedscanline < firstline {
                            continue;
                        }

                        let local_sizex = i32::from(w0 & 0xFC00);
                        let sx = i32::from(w0 & 0x3FF) - global_xoffset;
                        let width = ((if use_global_size { global_sizex } else { local_sizex })
                            & 0xFC00)
                            >> 10;
                        if width == 0 {
                            continue;
                        }

                        let fc_raw = sx + xoffs;
                        let firstcolumn = (fc_raw & 0x1FF) - (fc_raw & 0x200);
                        let lastcolumn = firstcolumn + width * 0x10 - 1;
                        if firstcolumn > max_x || lastcolumn < min_x {
                            continue;
                        }

                        let scrolly = i32::from(w3 & 0x1FF) + global_yoffset;
                        let sourceline = (usedscanline - scrolly) & 0x1FF;

                        let is_16x16 = (w2 & 0x8000) != 0;
                        let page = usize::from((w2 & 0x7C00) >> 10);
                        let scrollx = i32::from(w2 & 0x03FF);

                        let tileline = (sourceline & 7) as usize;
                        let dx_base = sx + scrollx + xoffs + 0x10;
                        let min_col = firstcolumn - 8;
                        let shift = if is_16x16 { 4 } else { 3 };
                        let ytile = ((sourceline >> shift) ^ 0x1F) & 0x1F;
                        let page_row_base = (page * (0x2000 / 4)) + ((ytile as usize) << 6);
                        let y_sub_bit = (sourceline & 8) != 0;

                        for x in 0..0x80i32 {
                            let px = dx_base + (x << 3);
                            let dst_x = (px & 0x1FF) - (px & 0x200);
                            if dst_x < min_col || dst_x > lastcolumn {
                                continue;
                            }

                            if is_unit_zoom {
                                let screen_x = dst_x.wrapping_sub(xoff_px);
                                if screen_x + 7 < min_x || screen_x > max_x {
                                    continue;
                                }
                                let (code, flipx, flipy, color) = self.get_tile_fast(
                                    is_16x16,
                                    shift,
                                    x,
                                    page_row_base,
                                    y_sub_bit,
                                );
                                draw_x1020_line_unit(
                                    dest,
                                    min_x,
                                    max_x,
                                    mode,
                                    gfx.tile(code),
                                    (color as u32) << 4,
                                    flipx,
                                    flipy,
                                    screen_x,
                                    shadow,
                                    tileline,
                                    opaque,
                                );
                            } else {
                                let (code, flipx, flipy, color) = self.get_tile_fast(
                                    is_16x16,
                                    shift,
                                    x,
                                    page_row_base,
                                    y_sub_bit,
                                );
                                let realsx =
                                    dst_x.wrapping_sub(xoff_px).wrapping_mul(usedxzoom as i32);
                                draw_x1020_line_zoomed(
                                    dest,
                                    min_x,
                                    max_x,
                                    mode,
                                    gfx.tile(code),
                                    (color as u32) << 4,
                                    flipx,
                                    flipy,
                                    realsx,
                                    usedxzoom,
                                    shadow,
                                    tileline,
                                    opaque,
                                );
                            }
                        }
                    } else {
                        // Normal sprite
                        let mut sy = i32::from(w1 & 0x1FF);
                        if (sy & 0x100) != 0 {
                            sy -= 0x200;
                        }
                        sy = (sy + global_yoffset) & 0x3FF;

                        let sizey_bits =
                            if use_global_size { global_sizey } else { i32::from(w1 & 0xFC00) };
                        let sizey = (1i32 << ((sizey_bits & 0x0C00) >> 10)) - 1;

                        let mut firstline = (sy + yoffs) & 0x3FF;
                        let mut endline = (firstline + (sizey + 1) * 8 - 1) & 0x3FF;
                        if (firstline & 0x200) != 0 {
                            firstline -= 0x400;
                        }
                        if (endline & 0x200) != 0 {
                            endline -= 0x400;
                        }
                        if endline >= firstline {
                            if firstline > usedscanline || endline < usedscanline {
                                continue;
                            }
                        } else if usedscanline > endline && usedscanline < firstline {
                            continue;
                        }

                        let attr = w2;
                        let mut code = usize::from(w3) | (usize::from(attr & 0x0007) << 16);
                        let flipx = (attr & 0x0010) != 0;
                        let flipy = (attr & 0x0008) != 0;
                        let mut color = usize::from((attr & 0xFFE0) >> 5);

                        let sizex_bits = if use_global_size { global_sizex } else { i32::from(w0) };
                        let sizex = (1i32 << ((sizex_bits & 0x0C00) >> 10)) - 1;

                        let mut sx = i32::from(w0) + xoffs;
                        sx = (sx & 0x1FF) - (sx & 0x200);
                        sx -= global_xoffset;

                        if is_unit_zoom {
                            let sprite_screen_x0 = sx.wrapping_sub(xoff_px);
                            if sprite_screen_x0 + (sizex + 1) * 8 <= min_x
                                || sprite_screen_x0 > max_x
                            {
                                continue;
                            }
                        }

                        let line_full = usedscanline - firstline;
                        let tile_y = line_full >> 3;
                        let tile_line = (line_full & 7) as usize;

                        if nozoom_fixed {
                            color = 0x7FF;
                        }

                        let block_mask = ((sizex + 1) * (sizey + 1) - 1) as usize;
                        code &= !block_mask;
                        let row_sel = if flipy { sizey - tile_y } else { tile_y } as usize;
                        let col_start = if flipx { sizex } else { 0 } as usize;
                        let mut basecode =
                            (code + row_sel * (sizex + 1) as usize + col_start) as isize;
                        let code_inc: isize = if flipx { -1 } else { 1 };
                        let realcolor = (color as u32) << 4;

                        if is_unit_zoom {
                            let sprite_screen_x0 = sx.wrapping_sub(xoff_px);
                            for x in 0..=sizex {
                                let screen_x = sprite_screen_x0 + (x << 3);
                                if screen_x + 7 >= min_x && screen_x <= max_x {
                                    draw_x1020_line_unit(
                                        dest,
                                        min_x,
                                        max_x,
                                        mode,
                                        gfx.tile(basecode.max(0) as usize),
                                        realcolor,
                                        flipx,
                                        flipy,
                                        screen_x,
                                        shadow,
                                        tile_line,
                                        opaque,
                                    );
                                }
                                basecode += code_inc;
                            }
                        } else {
                            for x in 0..=sizex {
                                let realsx = (sx + x * 8)
                                    .wrapping_sub(xoff_px)
                                    .wrapping_mul(usedxzoom as i32);
                                draw_x1020_line_zoomed(
                                    dest,
                                    min_x,
                                    max_x,
                                    mode,
                                    gfx.tile(basecode.max(0) as usize),
                                    realcolor,
                                    flipx,
                                    flipy,
                                    realsx,
                                    usedxzoom,
                                    shadow,
                                    tile_line,
                                    opaque,
                                );
                                basecode += code_inc;
                            }
                        }
                    }
                }
            }

            if (raw0 & 0x8000) != 0 {
                break;
            }
            s1_idx += 4;
        }
    }

    #[inline]
    fn get_tile_fast(
        &self,
        is_16x16: bool,
        shift: i32,
        x_tile8: i32,
        page_row_base: usize,
        y_sub_bit: bool,
    ) -> (usize, bool, bool, usize) {
        let xtile = ((x_tile8 << 3) >> shift) & 0x3F;
        let idx = 2 * (page_row_base + xtile as usize);
        let attr = self.spriteram[idx & 0x1FFFF];
        let lo = self.spriteram[(idx + 1) & 0x1FFFF];
        let mut code = usize::from(lo) | (usize::from(attr & 0x0007) << 16);
        let flipx = (attr & 0x0010) != 0;
        let flipy = (attr & 0x0008) != 0;
        let color = usize::from((attr & 0xFFE0) >> 5);

        if is_16x16 {
            code &= !3;
            let x_odd = (x_tile8 & 1) != 0;
            if flipx != x_odd {
                code += 1;
            }
            if flipy != y_sub_bit {
                code += 2;
            }
        }
        (code, flipx, flipy, color)
    }
}

impl Default for X1020 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for X1020 {
    fn state(&mut self, io: &mut StateIo) {
        self.spriteram.state(io);
        self.private_spriteram.state(io);
        self.vregs.state(io);
        self.raster_enabled.state(io);
        self.raster_position.state(io);
        self.raster_armed.state(io);
        self.flip_screen.state(io);
        self.flip_x.state(io);
        self.flip_y.state(io);
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn blit_x1020_unit_iter<I: Iterator<Item = u8>>(
    dst_span: &mut [u16],
    src_iter: I,
    realcolor: u32,
    shadow: i32,
    gfx_mask: u8,
    gfx_shift: u8,
    opaque: bool,
) {
    if shadow == 0 {
        if opaque {
            for (dst, s) in dst_span.iter_mut().zip(src_iter) {
                let pen = (s & gfx_mask) >> gfx_shift;
                *dst = (realcolor.wrapping_add(u32::from(pen)) & 0x7FFF) as u16;
            }
        } else {
            for (dst, s) in dst_span.iter_mut().zip(src_iter) {
                let pen = (s & gfx_mask) >> gfx_shift;
                if pen != 0 {
                    *dst = (realcolor.wrapping_add(u32::from(pen)) & 0x7FFF) as u16;
                }
            }
        }
    } else {
        let pen_shift = (15 - shadow).max(0) as u32;
        let pen_mask = ((1u32 << pen_shift) - 1) as u16;
        if opaque {
            for (dst, s) in dst_span.iter_mut().zip(src_iter) {
                let pen = (s & gfx_mask) >> gfx_shift;
                *dst = ((*dst & pen_mask) | (u16::from(pen) << pen_shift)) & 0x7FFF;
            }
        } else {
            for (dst, s) in dst_span.iter_mut().zip(src_iter) {
                let pen = (s & gfx_mask) >> gfx_shift;
                if pen != 0 {
                    *dst = ((*dst & pen_mask) | (u16::from(pen) << pen_shift)) & 0x7FFF;
                }
            }
        }
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn draw_x1020_line_unit(
    dest: &mut [u16],
    min_x: i32,
    max_x: i32,
    mode: X1020DrawMode,
    tile_data: &[u8],
    realcolor: u32,
    flipx: bool,
    flipy: bool,
    screen_x: i32,
    shadow: i32,
    mut line: usize,
    opaque: bool,
) {
    if flipy {
        line = 7 - line;
    }
    let source = &tile_data[line * 8..line * 8 + 8];
    if !opaque {
        let src_bits = u64::from_ne_bytes([
            source[0], source[1], source[2], source[3], source[4], source[5], source[6], source[7],
        ]);
        let mask_bits = u64::from_ne_bytes([mode.gfx_mask; 8]);
        if (src_bits & mask_bits) == 0 {
            return;
        }
    }

    let start = (min_x - screen_x).max(0) as usize;
    let end = (max_x + 1 - screen_x).min(8) as usize;
    if start >= end {
        return;
    }
    let dst_start = (screen_x + start as i32) as usize;
    let dst_span = &mut dest[dst_start..dst_start + (end - start)];

    if !flipx {
        blit_x1020_unit_iter(
            dst_span,
            source[start..end].iter().copied(),
            realcolor,
            shadow,
            mode.gfx_mask,
            mode.gfx_shift,
            opaque,
        );
    } else {
        blit_x1020_unit_iter(
            dst_span,
            source[8 - end..8 - start].iter().rev().copied(),
            realcolor,
            shadow,
            mode.gfx_mask,
            mode.gfx_shift,
            opaque,
        );
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn draw_x1020_pixel_zoomed(
    dest: &mut [u16],
    source: &[u8],
    realcolor: u32,
    sx: i32,
    minx: i32,
    maxx: i32,
    column: usize,
    shadow: i32,
    pen_shift: u32,
    pen_mask: u16,
    gfx_mask: u8,
    gfx_shift: u8,
    opaque: bool,
) {
    if sx >= minx && sx < maxx {
        let realsx = (sx >> 16) as usize;
        let pen = (source[column] & gfx_mask) >> gfx_shift;
        if pen != 0 || opaque {
            if shadow == 0 {
                dest[realsx] = (realcolor.wrapping_add(u32::from(pen)) & 0x7FFF) as u16;
            } else {
                dest[realsx] = ((dest[realsx] & pen_mask) | (u16::from(pen) << pen_shift)) & 0x7FFF;
            }
        }
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn draw_x1020_line_zoomed(
    dest: &mut [u16],
    min_x: i32,
    max_x: i32,
    mode: X1020DrawMode,
    tile_data: &[u8],
    realcolor: u32,
    flipx: bool,
    flipy: bool,
    base_sx: i32,
    xzoom: u32,
    shadow: i32,
    mut line: usize,
    opaque: bool,
) {
    let minx = min_x << 16;
    let maxx = (max_x + 1) << 16;

    if flipy {
        line = 7 - line;
    }
    let source = &tile_data[line * 8..line * 8 + 8];
    if !opaque {
        let src_bits = u64::from_ne_bytes([
            source[0], source[1], source[2], source[3], source[4], source[5], source[6], source[7],
        ]);
        let mask_bits = u64::from_ne_bytes([mode.gfx_mask; 8]);
        if (src_bits & mask_bits) == 0 {
            return;
        }
    }

    let pen_shift = (15 - shadow).max(0) as u32;
    let pen_mask = ((1u32 << pen_shift) - 1) as u16;

    if xzoom < 0x10000 {
        let xz = xzoom as i32;
        if base_sx >= maxx || base_sx.wrapping_add(7 * xz) < minx {
            return;
        }
        let x0 = if flipx { base_sx.wrapping_add(8 * xz).wrapping_sub(xz) } else { base_sx };
        let dx = if flipx { -xz } else { xz };
        let mut sx = x0;
        for column in 0..8usize {
            draw_x1020_pixel_zoomed(
                dest,
                source,
                realcolor,
                sx,
                minx,
                maxx,
                column,
                shadow,
                pen_shift,
                pen_mask,
                mode.gfx_mask,
                mode.gfx_shift,
                opaque,
            );
            sx = sx.wrapping_add(dx);
        }
    } else {
        let x0 = base_sx;
        let x1 = x0.wrapping_add((8u32.wrapping_mul(xzoom)) as i32);
        if x1 <= minx || (x0 >= maxx && x1 <= i32::MAX - 0x10000) {
            return;
        }
        let col_inc: i32 = if flipx { -1 } else { 1 };
        let mut column: i32 = if flipx { 7 } else { 0 };
        let mut countx: u32 = 0;
        let mut sx = x0;
        while sx < x1 && (0..8).contains(&column) {
            draw_x1020_pixel_zoomed(
                dest,
                source,
                realcolor,
                sx,
                minx,
                maxx,
                column as usize,
                shadow,
                pen_shift,
                pen_mask,
                mode.gfx_mask,
                mode.gfx_shift,
                opaque,
            );
            countx = countx.wrapping_add(0x10000);
            if countx >= xzoom {
                column += col_inc;
                countx -= xzoom;
            }
            sx = sx.wrapping_add(0x10000);
        }
    }
}

// ============================================================================
// Toshiba TMP68301 Internal Peripherals (seta2, kiwame)
// ============================================================================

/// Toshiba TMP68301 internal peripheral block (`0xFFFC00..=0xFFFFFF`).
///
/// Integrates:
/// - Address decoder registers (`0xFFFC00..=0xFFFC7F`)
/// - 10-channel Interrupt Controller (`0xFFFC80..=0xFFFC9B`: ICR0..9, IMR, IPR, ISR, IVNR)
/// - 16-bit Parallel I/O port (`0xFFFD00..=0xFFFD0F`: PDIR, PCR, PDATA)
/// - 3-channel Serial I/O (`0xFFFD80..=0xFFFDAF`)
/// - 3-channel 16-bit Timers (`0xFFFE00`, `0xFFFE20`, `0xFFFE40`)
pub struct Tmp68301 {
    /// Raw internal peripheral register storage (512 16-bit words for `0xFFFC00..=0xFFFFFF`).
    pub regs: Vec<u16>,
    /// Interrupt Mask Register (`0xFFFC94`, bit=1 masks source).
    pub imr: u16,
    /// Interrupt Pending Register (`0xFFFC96`, bit=1 pending).
    pub ipr: u16,
    /// Interrupt In-Service Register (`0xFFFC98`).
    pub isr: u16,
    /// Interrupt Vector Number Register (`0xFFFC9A`, bits 7..5 = base vector).
    pub ivnr: u8,
    /// External IRQ line states (EXT0, EXT1, EXT2).
    pub ext_lines: [bool; 3],
    /// Parallel port direction register (`0xFFFD00`).
    pub pdir: u16,
    /// Parallel port output data latch (`0xFFFD0A`).
    pub pdata_out: u16,
    /// Parallel port external input value (sampled on read of `0xFFFD0A`).
    pub pdata_in: u16,
    /// Timer control/status registers (T0, T1, T2).
    pub tcsr: [u16; 3],
    /// Timer max/compare 1 registers.
    pub tmax1: [u16; 3],
    /// Timer max/compare 2 registers.
    pub tmax2: [u16; 3],
    /// Timer counters.
    pub tcnt: [u16; 3],
    /// Timer prescaler cycle accumulators.
    pub t_acc: [u32; 3],
}

/// TMP68301 interrupt source descriptors: `(icr_idx, mask_bit, vector_offset)`.
const TMP68301_IRQ_SOURCES: [(usize, u16, u8); 10] = [
    (0, 1 << 0, 0x00),  // EXT0 (VBlank)
    (1, 1 << 1, 0x01),  // EXT1 (Raster)
    (2, 1 << 2, 0x02),  // EXT2
    (6, 1 << 7, 0x03),  // PIO
    (7, 1 << 8, 0x04),  // Timer 0
    (8, 1 << 9, 0x05),  // Timer 1
    (9, 1 << 10, 0x06), // Timer 2
    (3, 1 << 4, 0x07),  // SIO0
    (4, 1 << 5, 0x08),  // SIO1
    (5, 1 << 6, 0x09),  // SIO2
];

impl Tmp68301 {
    /// Creates a new TMP68301 peripheral block in reset state.
    #[must_use]
    pub fn new() -> Self {
        let mut s = Self {
            regs: vec![0; 0x200],
            imr: 0x07F7,
            ipr: 0,
            isr: 0,
            ivnr: 0,
            ext_lines: [false; 3],
            pdir: 0,
            pdata_out: 0,
            pdata_in: 0xFFFF,
            tcsr: [0; 3],
            tmax1: [0; 3],
            tmax2: [0; 3],
            tcnt: [0; 3],
            t_acc: [0; 3],
        };
        s.reset();
        s
    }

    /// Resets internal peripherals to power-on state.
    pub fn reset(&mut self) {
        self.regs.fill(0);
        // ICR0..ICR9 reset to 0x0007 (level 7, internal vector) or 0x0000; mask all via IMR = 0x07F7.
        self.imr = 0x07F7;
        self.ipr = 0;
        self.isr = 0;
        self.ivnr = 0;
        self.ext_lines = [false; 3];
        self.pdir = 0;
        self.pdata_out = 0;
        self.pdata_in = 0xFFFF;
        self.tcsr = [0; 3];
        self.tmax1 = [0; 3];
        self.tmax2 = [0; 3];
        self.tcnt = [0; 3];
        self.t_acc = [0; 3];
    }

    /// Reads a 16-bit internal register (`word_offset = (addr & 0x3FF) >> 1`).
    pub fn read16(&self, word_offset: usize) -> u16 {
        let byte_off = (word_offset & 0x1FF) * 2;
        match byte_off {
            0x080..=0x092 => self.regs[word_offset & 0x1FF],
            0x094 => self.imr,
            0x096 => self.ipr,
            0x098 => self.isr,
            0x09A => u16::from(self.ivnr),
            0x100 => self.pdir,
            0x10A => (self.pdata_out & self.pdir) | (self.pdata_in & !self.pdir),
            // Serial status registers: report TX buffer empty / ready.
            0x184 | 0x194 | 0x1A4 => 0x0005,
            0x200 => self.tcsr[0],
            0x204 => self.tmax1[0],
            0x20C => self.tcnt[0],
            0x220 => self.tcsr[1],
            0x224 => self.tmax1[1],
            0x228 => self.tmax2[1],
            0x22C => self.tcnt[1],
            0x240 => self.tcsr[2],
            0x244 => self.tmax1[2],
            0x248 => self.tmax2[2],
            0x24C => self.tcnt[2],
            _ => self.regs[word_offset & 0x1FF],
        }
    }

    /// Writes a 16-bit internal register (`word_offset = (addr & 0x3FF) >> 1`).
    ///
    /// Returns `Some(new_pdata)` when `PDATA` (`0xFFFD0A`) is written so the board can update
    /// parallel-port peripherals (EEPROM, mahjong row select, LEDs).
    pub fn write16(&mut self, word_offset: usize, data: u16, mask: u16) -> Option<u16> {
        let idx = word_offset & 0x1FF;
        self.regs[idx] = (self.regs[idx] & !mask) | (data & mask);
        let val = self.regs[idx];
        let byte_off = idx * 2;

        match byte_off {
            0x094 => {
                self.imr = (self.imr & !mask) | (data & mask);
                None
            }
            0x096 => {
                // Writing 0 bits clears pending flags on TMP68301 (or writing clears IPR).
                self.ipr &= val;
                None
            }
            0x098 => {
                self.isr &= val;
                None
            }
            0x09A => {
                if (mask & 0x00FF) != 0 {
                    self.ivnr = (data & 0xFF) as u8;
                }
                None
            }
            0x100 => {
                self.pdir = val;
                None
            }
            0x10A => {
                self.pdata_out = (self.pdata_out & !mask) | (data & mask);
                Some(self.pdata_out)
            }
            0x200 => {
                self.write_tcsr(0, data, mask);
                None
            }
            0x204 => {
                self.tmax1[0] = (self.tmax1[0] & !mask) | (data & mask);
                None
            }
            0x20C => {
                self.tcnt[0] = (self.tcnt[0] & !mask) | (data & mask);
                None
            }
            0x220 => {
                self.write_tcsr(1, data, mask);
                None
            }
            0x224 => {
                self.tmax1[1] = (self.tmax1[1] & !mask) | (data & mask);
                None
            }
            0x228 => {
                self.tmax2[1] = (self.tmax2[1] & !mask) | (data & mask);
                None
            }
            0x22C => {
                self.tcnt[1] = (self.tcnt[1] & !mask) | (data & mask);
                None
            }
            0x240 => {
                self.write_tcsr(2, data, mask);
                None
            }
            0x244 => {
                self.tmax1[2] = (self.tmax1[2] & !mask) | (data & mask);
                None
            }
            0x248 => {
                self.tmax2[2] = (self.tmax2[2] & !mask) | (data & mask);
                None
            }
            0x24C => {
                self.tcnt[2] = (self.tcnt[2] & !mask) | (data & mask);
                None
            }
            _ => None,
        }
    }

    fn write_tcsr(&mut self, ch: usize, data: u16, mask: u16) {
        let old = self.tcsr[ch];
        // Bit 15 (N/F) is cleared when written with 0.
        let mut next = (old & !mask) | (data & mask);
        if (mask & 0x8000) != 0 && (data & 0x8000) == 0 {
            next &= !0x8000;
        }
        // Starting timer (bit 0 transitioning 0 -> 1) resets counter.
        if (old & 1) == 0 && (next & 1) != 0 {
            self.tcnt[ch] = 0;
            self.t_acc[ch] = 0;
        }
        self.tcsr[ch] = next;
    }

    /// Sets external interrupt line `line` (`0` = EXT0, `1` = EXT1, `2` = EXT2).
    pub fn set_ext_irq(&mut self, line: usize, asserted: bool) {
        if line >= 3 {
            return;
        }
        let prev = self.ext_lines[line];
        self.ext_lines[line] = asserted;
        if asserted && !prev {
            self.ipr |= 1 << line;
        }
    }

    /// Pulses an external interrupt line (asserts pending flag immediately).
    #[inline]
    pub fn pulse_ext_irq(&mut self, line: usize) {
        if line < 3 {
            self.ipr |= 1 << line;
        }
    }

    /// Advances the 3 internal 16-bit timers by `cpu_cycles`.
    pub fn step_timers(&mut self, cpu_cycles: u32) {
        for ch in 0..3 {
            let tcsr = self.tcsr[ch];
            if (tcsr & 0x0001) == 0 {
                continue;
            }
            // Prescaler from P2..P0 bits (14..12): divide by 2^(P+1) (base /2 * 2^P).
            let p = ((tcsr >> 12) & 7) as u32;
            let prescale = 1u32 << (p + 1);
            self.t_acc[ch] = self.t_acc[ch].wrapping_add(cpu_cycles);
            let ticks = self.t_acc[ch] / prescale;
            self.t_acc[ch] %= prescale;
            if ticks == 0 {
                continue;
            }
            let target = u32::from(self.tmax1[ch]);
            let period = if target == 0 { 0x10000u32 } else { target };
            let next = u32::from(self.tcnt[ch]) + ticks;
            if next >= period {
                self.tcnt[ch] = (next % period) as u16;
                self.tcsr[ch] |= 0x8000;
                // Bit 7 (IE) enables timer interrupt on TMP68301.
                if (tcsr & 0x0090) != 0 {
                    self.ipr |= 1 << (8 + ch);
                }
            } else {
                self.tcnt[ch] = next as u16;
            }
        }
    }

    /// Returns the highest pending unmasked 68000 IPL level (`0..=7`).
    #[must_use]
    pub fn highest_irq(&self) -> u8 {
        let active = self.ipr & !self.imr;
        if active == 0 {
            return 0;
        }
        let mut best = 0u8;
        for &(icr_idx, bit, _vec) in &TMP68301_IRQ_SOURCES {
            if (active & bit) != 0 {
                let icr = self.regs[0x40 + icr_idx];
                let level = (icr & 0x07) as u8;
                if level > best {
                    best = level;
                }
            }
        }
        best
    }

    /// Acknowledges an interrupt at 68000 `level` and returns the TMP68301 interrupt vector.
    ///
    /// Clears the acknowledged pending bit in `IPR`. Returns `Some(vector)` for internal
    /// vectoring (the standard TMP68301 mode) or `None` for autovectoring.
    pub fn acknowledge_irq(&mut self, level: u8) -> Option<u8> {
        let active = self.ipr & !self.imr;
        for &(icr_idx, bit, vec_off) in &TMP68301_IRQ_SOURCES {
            if (active & bit) != 0 {
                let icr = self.regs[0x40 + icr_idx];
                let src_level = (icr & 0x07) as u8;
                if src_level == level {
                    self.ipr &= !bit;
                    // For EXT0..EXT2, bit 4 (V) selects external/autovector when set on some configs;
                    // however MAME TMP68301 uses (IVNR & 0xE0) | vec_off whenever V=0 (or default).
                    // If ICR bit 4 is set on EXT0..2 AND IVNR is 0, fall back to autovector.
                    if icr_idx < 3 && (icr & 0x0010) != 0 {
                        return None;
                    }
                    return Some((self.ivnr & 0xE0) | vec_off);
                }
            }
        }
        None
    }
}

impl Default for Tmp68301 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for Tmp68301 {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
        self.imr.state(io);
        self.ipr.state(io);
        self.isr.state(io);
        self.ivnr.state(io);
        self.ext_lines.state(io);
        self.pdir.state(io);
        self.pdata_out.state(io);
        self.pdata_in.state(io);
        self.tcsr.state(io);
        self.tmax1.state(io);
        self.tmax2.state(io);
        self.tcnt.state(io);
        self.t_acc.state(io);
    }
}

// ============================================================================
// Intel 8254 / NEC uPD71054C Programmable Interval Timer
// ============================================================================

/// Single channel of an Intel 8254 / NEC uPD71054C PIT.
#[derive(Clone, Debug, Default)]
struct PitChannel {
    mode: u8,
    rw_mode: u8,
    bcd: bool,
    reload: u16,
    count: u16,
    latch: u16,
    latched: bool,
    read_hi: bool,
    write_hi: bool,
    active: bool,
    out: bool,
}

impl Stateful for PitChannel {
    fn state(&mut self, io: &mut StateIo) {
        self.mode.state(io);
        self.rw_mode.state(io);
        self.bcd.state(io);
        self.reload.state(io);
        self.count.state(io);
        self.latch.state(io);
        self.latched.state(io);
        self.read_hi.state(io);
        self.write_hi.state(io);
        self.active.state(io);
        self.out.state(io);
    }
}

/// Intel 8254 / NEC uPD71054C 3-channel PIT (used by `gundhara`, `madshark`, `msgundam`, etc.).
pub struct Pit8254 {
    ch: [PitChannel; 3],
    frac: [u64; 3],
}

impl Pit8254 {
    /// Creates a new PIT in power-on reset state.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ch: [PitChannel::default(), PitChannel::default(), PitChannel::default()],
            frac: [0; 3],
        }
    }

    /// Resets all 3 channels.
    pub fn reset(&mut self) {
        for c in &mut self.ch {
            *c = PitChannel::default();
        }
        self.frac = [0; 3];
    }

    /// Reads channel `port` (`0..=2`; port 3 returns `0xFF`).
    pub fn read(&mut self, port: usize) -> u8 {
        if port >= 3 {
            return 0xFF;
        }
        let c = &mut self.ch[port];
        let val = if c.latched { c.latch } else { c.count };
        match c.rw_mode {
            1 => {
                c.latched = false;
                (val & 0xFF) as u8
            }
            2 => {
                c.latched = false;
                (val >> 8) as u8
            }
            3 => {
                if !c.read_hi {
                    c.read_hi = true;
                    (val & 0xFF) as u8
                } else {
                    c.read_hi = false;
                    c.latched = false;
                    (val >> 8) as u8
                }
            }
            _ => (val & 0xFF) as u8,
        }
    }

    /// Writes channel `port` (`0..=2`) or control register (`3`).
    pub fn write(&mut self, port: usize, data: u8) {
        if port == 3 {
            let sc = usize::from((data >> 6) & 3);
            if sc == 3 {
                // Read-back command: latch selected counters if bit 5 == 0.
                if (data & 0x20) == 0 {
                    for (i, ch) in self.ch.iter_mut().enumerate() {
                        if (data & (2 << i)) != 0 {
                            ch.latch = ch.count;
                            ch.latched = true;
                            ch.read_hi = false;
                        }
                    }
                }
                return;
            }
            let rw = (data >> 4) & 3;
            if rw == 0 {
                self.ch[sc].latch = self.ch[sc].count;
                self.ch[sc].latched = true;
                self.ch[sc].read_hi = false;
            } else {
                let mode = (data >> 1) & 7;
                self.ch[sc].mode = if mode >= 6 { mode - 4 } else { mode };
                self.ch[sc].rw_mode = rw;
                self.ch[sc].bcd = (data & 1) != 0;
                self.ch[sc].read_hi = false;
                self.ch[sc].write_hi = false;
                self.ch[sc].latched = false;
                self.ch[sc].active = false;
                self.ch[sc].out = self.ch[sc].mode != 0;
            }
            return;
        }
        if port >= 3 {
            return;
        }
        let c = &mut self.ch[port];
        let loaded = match c.rw_mode {
            1 => {
                c.reload = u16::from(data);
                true
            }
            2 => {
                c.reload = u16::from(data) << 8;
                true
            }
            3 => {
                if !c.write_hi {
                    c.reload = (c.reload & 0xFF00) | u16::from(data);
                    c.write_hi = true;
                    false
                } else {
                    c.reload = (c.reload & 0x00FF) | (u16::from(data) << 8);
                    c.write_hi = false;
                    true
                }
            }
            _ => false,
        };
        if loaded {
            c.count = c.reload;
            c.active = true;
            if c.mode == 0 {
                c.out = false;
            }
        }
    }

    /// Advances channel `idx` by `ticks` input clock pulses. Returns the number of output
    /// expirations (rising edges / pulses) that occurred.
    pub fn step_channel(&mut self, idx: usize, ticks: u32) -> u32 {
        if idx >= 3 || ticks == 0 || !self.ch[idx].active {
            return 0;
        }
        let c = &mut self.ch[idx];
        let reload = if c.reload == 0 { 0x10000u32 } else { u32::from(c.reload) };
        let cur = if c.count == 0 { 0x10000u32 } else { u32::from(c.count) };

        if ticks < cur {
            c.count = (cur - ticks) as u16;
            return 0;
        }
        let rem = ticks - cur;
        let fires = 1 + rem / reload;
        let left = reload - (rem % reload);
        c.count = if left == 0x10000 { 0 } else { left as u16 };
        match c.mode {
            0 => {
                c.out = true;
                c.active = false;
                1
            }
            _ => {
                c.out = !c.out;
                fires
            }
        }
    }

    /// Advances channel `idx` proportionally from a CPU step of `cpu_cycles` at `cpu_hz`,
    /// given the channel's input clock `ch_hz`. Returns how many times the channel expired.
    pub fn step_channel_scaled(
        &mut self,
        idx: usize,
        cpu_cycles: u64,
        cpu_hz: u64,
        ch_hz: u64,
    ) -> u32 {
        if idx >= 3 || cpu_hz == 0 || ch_hz == 0 {
            return 0;
        }
        self.frac[idx] += cpu_cycles * ch_hz;
        let ticks = (self.frac[idx] / cpu_hz) as u32;
        self.frac[idx] %= cpu_hz;
        self.step_channel(idx, ticks)
    }
}

impl Default for Pit8254 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for Pit8254 {
    fn state(&mut self, io: &mut StateIo) {
        self.ch[0].state(io);
        self.ch[1].state(io);
        self.ch[2].state(io);
        self.frac.state(io);
    }
}

// ============================================================================
// NEC uPD4701A 2-Axis Incremental Encoder Counter (upd4701.cpp)
// ============================================================================

/// NEC uPD4701A 2-axis 12-bit incremental counter for trackballs and rotary sticks.
pub struct Upd4701 {
    cs: bool,
    xy: bool,
    ul: bool,
    resetx: bool,
    resety: bool,
    latchx: u16,
    latchy: u16,
    startx: u16,
    starty: u16,
    x: u16,
    y: u16,
    switches: u8,
    latchswitches: u8,
    cf: bool,
}

impl Upd4701 {
    /// Creates a new uPD4701A in reset state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cs: true,
            xy: false,
            ul: false,
            resetx: false,
            resety: false,
            latchx: 0,
            latchy: 0,
            startx: 0,
            starty: 0,
            x: 0,
            y: 0,
            switches: 0,
            latchswitches: 0,
            cf: true,
        }
    }

    /// Resets counters and control lines.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Sets the U/L (upper/lower byte select) line.
    #[inline]
    pub fn ul_w(&mut self, state: bool) {
        self.ul = state;
    }

    /// Sets the X/Y axis select line.
    #[inline]
    pub fn xy_w(&mut self, state: bool) {
        self.xy = state;
    }

    /// Sets the active-low CS line; falling edge latches both counters and switches.
    pub fn cs_w(&mut self, state: bool) {
        if self.cs != state {
            self.cs = state;
            if !self.cs {
                self.latchx = self.x.wrapping_sub(self.startx) & 0x0FFF;
                self.latchy = self.y.wrapping_sub(self.starty) & 0x0FFF;
                self.latchswitches = self.switches;
                if self.switches != 0 {
                    self.latchswitches |= 8;
                }
                self.cf = true;
            }
        }
    }

    /// Sets the X counter reset line.
    pub fn resetx_w(&mut self, state: bool) {
        if self.resetx != state {
            self.resetx = state;
            if self.resetx {
                self.startx = self.x;
            }
        }
    }

    /// Sets the Y counter reset line.
    pub fn resety_w(&mut self, state: bool) {
        if self.resety != state {
            self.resety = state;
            if self.resety {
                self.starty = self.y;
            }
        }
    }

    /// Pulses the X reset line.
    pub fn reset_x(&mut self) {
        self.resetx_w(true);
        self.resetx_w(false);
    }

    /// Pulses the Y reset line.
    pub fn reset_y(&mut self) {
        self.resety_w(true);
        self.resety_w(false);
    }

    /// Pulses both X and Y reset lines.
    pub fn reset_xy(&mut self) {
        self.resetx_w(true);
        self.resety_w(true);
        self.resetx_w(false);
        self.resety_w(false);
    }

    /// Adds signed delta `delta` to the X counter.
    pub fn x_add(&mut self, delta: i16) {
        if !self.resetx && delta != 0 {
            self.x = self.x.wrapping_add(delta as u16);
            if self.cs && self.cf {
                self.cf = false;
            }
        }
    }

    /// Adds signed delta `delta` to the Y counter.
    pub fn y_add(&mut self, delta: i16) {
        if !self.resety && delta != 0 {
            self.y = self.y.wrapping_add(delta as u16);
            if self.cs && self.cf {
                self.cf = false;
            }
        }
    }

    /// Updates switch inputs (active-low lines: `left`, `right`, `middle` -> `false` = pressed).
    pub fn set_switches(&mut self, left_high: bool, right_high: bool, middle_high: bool) {
        let mut sw = 0u8;
        if !left_high {
            sw |= 4;
        }
        if !right_high {
            sw |= 2;
        }
        if !middle_high {
            sw |= 1;
        }
        self.switches = sw;
    }

    /// Reads the latched data byte according to current `cs`, `xy`, `ul`.
    #[must_use]
    pub fn d_r(&self) -> u8 {
        if self.cs {
            return 0xFF;
        }
        let mut data = if self.xy { self.latchy } else { self.latchx };
        data |= u16::from(self.latchswitches) << 12;
        if self.ul { (data >> 8) as u8 } else { (data & 0xFF) as u8 }
    }

    /// Convenience bus read (`offset` bit 1 = X/Y, bit 0 = L/U) matching `upd4701_device::read_xy`.
    pub fn read_xy(&mut self, offset: usize) -> u8 {
        let old_cs = self.cs;
        self.cs_w(false);
        self.xy_w((offset & 2) != 0);
        self.ul_w((offset & 1) != 0);
        let res = self.d_r();
        self.cs_w(old_cs);
        res
    }

    /// Convenience X-axis bus read (`offset` bit 0 = L/U).
    pub fn read_x(&mut self, offset: usize) -> u8 {
        self.read_xy(offset & 1)
    }

    /// Convenience Y-axis bus read (`offset` bit 0 = L/U).
    pub fn read_y(&mut self, offset: usize) -> u8 {
        self.read_xy((offset & 1) | 2)
    }

    /// Reads the active-low switch flag (`0` when any switch is active, `1` otherwise).
    #[must_use]
    pub const fn sf_r(&self) -> bool {
        self.switches == 0
    }

    /// Reads the active-low counter-changed flag.
    #[must_use]
    pub const fn cf_r(&self) -> bool {
        self.cf
    }
}

impl Default for Upd4701 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for Upd4701 {
    fn state(&mut self, io: &mut StateIo) {
        self.cs.state(io);
        self.xy.state(io);
        self.ul.state(io);
        self.resetx.state(io);
        self.resety.state(io);
        self.latchx.state(io);
        self.latchy.state(io);
        self.startx.state(io);
        self.starty.state(io);
        self.x.state(io);
        self.y.state(io);
        self.switches.state(io);
        self.latchswitches.state(io);
        self.cf.state(io);
    }
}

// ============================================================================
// National Semiconductor ADC0834 4-Channel Serial ADC (adc083x.cpp)
// ============================================================================

/// National Semiconductor ADC0834 4-channel 8-bit serial ADC (`zombraid` lightguns).
pub struct Adc0834 {
    cs: bool,
    clk: bool,
    di: bool,
    sars: bool,
    do_pin: bool,
    sgl: bool,
    odd: bool,
    sel1: bool,
    state: u8,
    bit: i8,
    output: u8,
    /// Current 4-channel 8-bit analog input values (`0..=255`).
    pub channels: [u8; 4],
}

impl Adc0834 {
    const ST_IDLE: u8 = 0;
    const ST_WAIT_START: u8 = 1;
    const ST_SHIFT_MUX: u8 = 2;
    const ST_MUX_SETTLE: u8 = 3;
    const ST_OUT_MSB: u8 = 4;
    const ST_WAIT_SE: u8 = 5;
    const ST_OUT_LSB: u8 = 6;
    const ST_FINISHED: u8 = 7;

    /// Creates a new ADC0834 with channels centered at `0x80`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cs: true,
            clk: false,
            di: false,
            sars: true,
            do_pin: true,
            sgl: false,
            odd: false,
            sel1: false,
            state: Self::ST_IDLE,
            bit: 0,
            output: 0,
            channels: [0x80; 4],
        }
    }

    /// Resets serial state.
    pub fn reset(&mut self) {
        let ch = self.channels;
        *self = Self::new();
        self.channels = ch;
    }

    /// Writes the active-low chip-select pin.
    pub fn cs_w(&mut self, state: bool) {
        if !self.cs && state {
            self.state = Self::ST_IDLE;
            self.sars = true;
            self.do_pin = true;
        } else if self.cs && !state {
            self.state = Self::ST_WAIT_START;
            self.sars = true;
            self.do_pin = true;
        }
        self.cs = state;
    }

    /// Writes the serial data input pin.
    #[inline]
    pub fn di_w(&mut self, state: bool) {
        self.di = state;
    }

    /// Writes the serial clock pin.
    pub fn clk_w(&mut self, state: bool) {
        if !self.cs {
            // Rising edge
            if !self.clk && state {
                match self.state {
                    Self::ST_WAIT_START => {
                        if self.di {
                            self.state = Self::ST_SHIFT_MUX;
                            self.sars = false;
                            self.sgl = false;
                            self.odd = false;
                            self.sel1 = false;
                            self.bit = 0;
                        }
                    }
                    Self::ST_SHIFT_MUX => {
                        match self.bit {
                            0 => self.sgl = self.di,
                            1 => self.odd = self.di,
                            2 => self.sel1 = self.di,
                            _ => {}
                        }
                        self.bit += 1;
                        if self.bit == 3 {
                            self.state = Self::ST_MUX_SETTLE;
                        }
                    }
                    Self::ST_WAIT_SE => {
                        self.sars = false;
                        self.state = Self::ST_OUT_LSB;
                        self.bit = 1;
                    }
                    _ => {}
                }
            }
            // Falling edge
            if self.clk && !state {
                match self.state {
                    Self::ST_MUX_SETTLE => {
                        let ch = usize::from(self.odd) + usize::from(self.sel1) * 2;
                        self.output = if self.sgl {
                            self.channels[ch & 3]
                        } else {
                            self.channels[ch & 3].saturating_sub(self.channels[(ch ^ 1) & 3])
                        };
                        self.state = Self::ST_OUT_MSB;
                        self.bit = 7;
                        self.sars = true;
                        self.do_pin = false;
                    }
                    Self::ST_OUT_MSB => {
                        self.do_pin = ((self.output >> self.bit) & 1) != 0;
                        self.bit -= 1;
                        if self.bit < 0 {
                            self.state = Self::ST_WAIT_SE;
                        }
                    }
                    Self::ST_OUT_LSB => {
                        self.do_pin = ((self.output >> self.bit) & 1) != 0;
                        self.bit += 1;
                        if self.bit == 8 {
                            self.state = Self::ST_FINISHED;
                        }
                    }
                    Self::ST_FINISHED => {
                        self.state = Self::ST_IDLE;
                        self.do_pin = false;
                    }
                    _ => {}
                }
            }
        }
        self.clk = state;
    }

    /// Reads the serial data output pin.
    #[inline]
    #[must_use]
    pub const fn do_r(&self) -> bool {
        self.do_pin
    }

    /// Reads the SARS status pin.
    #[inline]
    #[must_use]
    pub const fn sars_r(&self) -> bool {
        self.sars
    }
}

impl Default for Adc0834 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for Adc0834 {
    fn state(&mut self, io: &mut StateIo) {
        self.cs.state(io);
        self.clk.state(io);
        self.di.state(io);
        self.sars.state(io);
        self.do_pin.state(io);
        self.sgl.state(io);
        self.odd.state(io);
        self.sel1.state(io);
        self.state.state(io);
        self.bit.state(io);
        self.output.state(io);
        self.channels.state(io);
    }
}

// ============================================================================
// 93C46 16-Bit Microwire Serial EEPROM (gundamex)
// ============================================================================

/// 16-bit Microwire 93C46 EEPROM (64 x 16-bit = 128 bytes, big-endian byte layout).
pub struct Eeprom93c46x16 {
    /// Raw 128-byte storage (64 big-endian 16-bit words).
    pub data: Vec<u8>,
    cs: bool,
    clk: bool,
    di: bool,
    do_pin: bool,
    write_enabled: bool,
    state: u8,
    bits_in: u8,
    cmd_shift: u32,
    out_shift: u16,
    out_bits: u8,
}

impl Eeprom93c46x16 {
    const ST_IDLE: u8 = 0;
    const ST_CMD: u8 = 1;
    const ST_READ: u8 = 2;
    const ST_WRITE_DATA: u8 = 3;

    /// Creates a new 93C46x16 initialized to `0xFF` (erased).
    #[must_use]
    pub fn new() -> Self {
        Self {
            data: vec![0xFF; 128],
            cs: false,
            clk: false,
            di: false,
            do_pin: true,
            write_enabled: false,
            state: Self::ST_IDLE,
            bits_in: 0,
            cmd_shift: 0,
            out_shift: 0,
            out_bits: 0,
        }
    }

    /// Resets serial interface state while keeping EEPROM memory intact.
    pub fn reset(&mut self) {
        self.cs = false;
        self.clk = false;
        self.di = false;
        self.do_pin = true;
        self.state = Self::ST_IDLE;
        self.bits_in = 0;
        self.cmd_shift = 0;
        self.out_shift = 0;
        self.out_bits = 0;
    }

    /// Loads persisted EEPROM bytes (up to 128 bytes).
    pub fn load(&mut self, bytes: &[u8]) {
        let len = bytes.len().min(self.data.len());
        self.data[..len].copy_from_slice(&bytes[..len]);
    }

    /// Updates CS, CLK, and DI pins simultaneously (matches `gundamex` parallel-port bitbang).
    pub fn write_pins(&mut self, cs: bool, clk: bool, di: bool) {
        self.di = di;
        if !cs {
            self.cs = false;
            self.clk = clk;
            self.state = Self::ST_IDLE;
            self.bits_in = 0;
            self.cmd_shift = 0;
            self.do_pin = true;
            return;
        }
        let rising = !self.clk && clk;
        self.cs = true;
        self.clk = clk;
        if !rising {
            return;
        }

        match self.state {
            Self::ST_IDLE => {
                if self.di {
                    // Start bit received
                    self.state = Self::ST_CMD;
                    self.bits_in = 0;
                    self.cmd_shift = 0;
                }
            }
            Self::ST_CMD => {
                self.cmd_shift = (self.cmd_shift << 1) | u32::from(self.di);
                self.bits_in += 1;
                if self.bits_in == 8 {
                    let opcode = (self.cmd_shift >> 6) & 3;
                    let addr = (self.cmd_shift & 0x3F) as usize;
                    match opcode {
                        0b10 => {
                            // READ: 16 bits output starting after dummy 0 bit
                            let hi = self.data[addr * 2];
                            let lo = self.data[addr * 2 + 1];
                            self.out_shift = u16::from_be_bytes([hi, lo]);
                            self.out_bits = 16;
                            self.do_pin = false; // dummy 0 bit
                            self.state = Self::ST_READ;
                        }
                        0b01 => {
                            // WRITE: shift in 16 data bits
                            self.state = Self::ST_WRITE_DATA;
                            self.bits_in = 0;
                            self.cmd_shift = addr as u32;
                        }
                        0b11 => {
                            // ERASE word
                            if self.write_enabled {
                                self.data[addr * 2] = 0xFF;
                                self.data[addr * 2 + 1] = 0xFF;
                            }
                            self.do_pin = true;
                            self.state = Self::ST_IDLE;
                        }
                        0b00 => {
                            match (addr >> 4) & 3 {
                                0b00 => {
                                    // EWDS
                                    self.write_enabled = false;
                                    self.state = Self::ST_IDLE;
                                }
                                0b11 => {
                                    // EWEN
                                    self.write_enabled = true;
                                    self.state = Self::ST_IDLE;
                                }
                                0b10 => {
                                    // ERAL
                                    if self.write_enabled {
                                        self.data.fill(0xFF);
                                    }
                                    self.state = Self::ST_IDLE;
                                }
                                0b01 => {
                                    // WRAL (use addr sentinel 0xFF)
                                    self.state = Self::ST_WRITE_DATA;
                                    self.bits_in = 0;
                                    self.cmd_shift = 0xFF;
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }
            Self::ST_READ => {
                if self.out_bits > 0 {
                    self.do_pin = (self.out_shift & 0x8000) != 0;
                    self.out_shift <<= 1;
                    self.out_bits -= 1;
                } else {
                    self.do_pin = true;
                    self.state = Self::ST_IDLE;
                }
            }
            Self::ST_WRITE_DATA => {
                self.out_shift = (self.out_shift << 1) | u16::from(self.di);
                self.bits_in += 1;
                if self.bits_in == 16 {
                    if self.write_enabled {
                        let bytes = self.out_shift.to_be_bytes();
                        if self.cmd_shift == 0xFF {
                            for i in 0..64 {
                                self.data[i * 2] = bytes[0];
                                self.data[i * 2 + 1] = bytes[1];
                            }
                        } else {
                            let addr = (self.cmd_shift & 0x3F) as usize;
                            self.data[addr * 2] = bytes[0];
                            self.data[addr * 2 + 1] = bytes[1];
                        }
                    }
                    self.do_pin = true;
                    self.state = Self::ST_IDLE;
                }
            }
            _ => {
                self.state = Self::ST_IDLE;
            }
        }
    }

    /// Reads the serial DO pin.
    #[inline]
    #[must_use]
    pub const fn do_r(&self) -> bool {
        self.do_pin
    }
}

impl Default for Eeprom93c46x16 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for Eeprom93c46x16 {
    fn state(&mut self, io: &mut StateIo) {
        self.data.state(io);
        self.cs.state(io);
        self.clk.state(io);
        self.di.state(io);
        self.do_pin.state(io);
        self.write_enabled.state(io);
        self.state.state(io);
        self.bits_in.state(io);
        self.cmd_shift.state(io);
        self.out_shift.state(io);
        self.out_bits.state(io);
    }
}

// ============================================================================
// Seta IOX HLE I/O Controller (iox_hle.cpp)
// ============================================================================

/// Seta IOX HLE keyboard/matrix controller used by `srmp2`, `speedatk`, `hanadojo`, `albazg`, etc.
#[derive(Clone, Debug, Default)]
pub struct IoxHle {
    data: u8,
    command: u8,
    direct_mode: bool,
}

impl IoxHle {
    /// Creates a new IOX HLE instance.
    #[must_use]
    pub const fn new() -> Self {
        Self { data: 0, command: 0, direct_mode: false }
    }

    /// Resets IOX state.
    pub fn reset(&mut self) {
        self.data = 0;
        self.command = 0;
        self.direct_mode = false;
    }

    /// Reads IOX status register (`bit 0 = 1` ready/not-busy).
    #[inline]
    #[must_use]
    pub const fn status_r(&self) -> u8 {
        0xFF
    }

    /// Writes IOX command register.
    #[inline]
    pub fn command_w(&mut self, data: u8) {
        self.command = data;
        match data & 0xF0 {
            0x50 => self.direct_mode = false,
            0x90 => self.direct_mode = true,
            _ => {}
        }
    }

    /// Writes IOX data register.
    #[inline]
    pub fn data_w(&mut self, data: u8) {
        self.data = data;
    }

    /// Reads IOX data given active-low 4x8 key matrices for P1/P2 and 2 direct inputs.
    #[must_use]
    pub fn data_r(&self, p1_keys: [u8; 4], p2_keys: [u8; 4], direct: [u8; 2]) -> u8 {
        if self.data != 1 && self.data != 2 && self.data != 4 {
            return 0xFF;
        }
        if self.direct_mode {
            return if self.data == 1 {
                direct[0] & direct[1]
            } else {
                direct[usize::from((self.data & 4) != 0)]
            };
        }
        let scan = |rows: [u8; 4]| -> u8 {
            for (r, &byte) in rows.iter().enumerate() {
                for bit in 0..8u8 {
                    if (byte & (1 << bit)) == 0 {
                        return ((r as u8) << 3) | bit;
                    }
                }
            }
            0
        };
        match self.data {
            1 => {
                let p1 = scan(p1_keys);
                if p1 != 0 { p1 } else { scan(p2_keys) }
            }
            2 => scan(p1_keys),
            _ => scan(p2_keys),
        }
    }
}

impl Stateful for IoxHle {
    fn state(&mut self, io: &mut StateIo) {
        self.data.state(io);
        self.command.state(io);
        self.direct_mode.state(io);
    }
}

// ============================================================================
// Modern Gamepad Rotary, Trackball, and Coin-Impulse Input Helpers
// ============================================================================

/// 5-frame coin impulse latch (matches MAME `PORT_IMPULSE(5)`).
#[derive(Clone, Debug, Default)]
pub struct CoinImpulse {
    prev: [bool; 4],
    timer: [u8; 4],
}

impl CoinImpulse {
    /// Updates impulse latches from current raw coin/service switches.
    pub fn update(&mut self, raw: [bool; 4], frames: u8) {
        for i in 0..4 {
            if raw[i] && !self.prev[i] {
                self.timer[i] = frames;
            } else if self.timer[i] > 0 {
                self.timer[i] -= 1;
            }
            self.prev[i] = raw[i];
        }
    }

    /// Returns `true` while channel `idx` impulse is active.
    #[inline]
    #[must_use]
    pub const fn active(&self, idx: usize) -> bool {
        self.timer[idx] > 0
    }
}

impl Stateful for CoinImpulse {
    fn state(&mut self, io: &mut StateIo) {
        self.prev.state(io);
        self.timer.state(io);
    }
}

/// Converts a gamepad right-stick `(rx, ry)` vector (`-32767..=32767`, up positive)
/// into a 12-way positional index (`0..=11`, `0` = Up, clockwise), or `None` inside deadzone.
#[must_use]
pub fn right_stick_to_rotary12(rx: i16, ry: i16) -> Option<u8> {
    let x = f32::from(rx);
    let y = f32::from(ry);
    if x * x + y * y < 10_000.0 * 10_000.0 {
        return None;
    }
    // atan2(x, y): 0 = Up (0, +1), +PI/2 = Right (+1, 0), +-PI = Down, -PI/2 = Left
    let angle = x.atan2(y);
    let norm = if angle < 0.0 { angle + std::f32::consts::TAU } else { angle };
    let step = ((norm / std::f32::consts::TAU) * 12.0 + 0.5).floor() as i32;
    Some((step.rem_euclid(12)) as u8)
}

/// Converts a gamepad right-stick `(rx, ry)` vector into a 24-way positional index
/// (`0..=23`, `0` = Up, clockwise) for Loop24 rotary games (`calibr50`), or `None` in deadzone.
#[must_use]
pub fn right_stick_to_rotary24(rx: i16, ry: i16) -> Option<u8> {
    let x = f32::from(rx);
    let y = f32::from(ry);
    if x * x + y * y < 10_000.0 * 10_000.0 {
        return None;
    }
    let angle = x.atan2(y);
    let norm = if angle < 0.0 { angle + std::f32::consts::TAU } else { angle };
    let step = ((norm / std::f32::consts::TAU) * 24.0 + 0.5).floor() as i32;
    Some((step.rem_euclid(24)) as u8)
}

/// Modern gamepad 12-way positional rotary tracker (`downtown`, `gundhara` assist).
///
/// Supports:
/// - Direct aiming via Right Stick (`axes[p][2..4]`)
/// - Incremental CCW/CW stepping via L1/R1 (`BTN5`/`BTN6`) or face buttons (`BTN3`/`BTN4`)
#[derive(Clone, Debug, Default)]
pub struct Rotary12State {
    /// Current 12-way position (`0..=11`).
    pub pos: u8,
    hold_ccw: u8,
    hold_cw: u8,
}

impl Rotary12State {
    /// Updates rotary position for player `p` from `FrameInput`.
    ///
    /// When `use_face_btns` is `true`, `BTN3`/`BTN4` also rotate CCW/CW alongside `BTN5`/`BTN6`.
    pub fn update(&mut self, input: &FrameInput, p: usize, use_face_btns: bool) {
        let rx = input.axes[p][2];
        let ry = input.axes[p][3];
        if let Some(dir) = right_stick_to_rotary12(rx, ry) {
            self.pos = dir;
            self.hold_ccw = 0;
            self.hold_cw = 0;
            return;
        }
        let pad = input.pads[p];
        let ccw = pad.has(ArcadePad::BTN5) || (use_face_btns && pad.has(ArcadePad::BTN3));
        let cw = pad.has(ArcadePad::BTN6) || (use_face_btns && pad.has(ArcadePad::BTN4));
        if ccw && !cw {
            if self.hold_ccw == 0 || (self.hold_ccw >= 8 && self.hold_ccw.is_multiple_of(4)) {
                self.pos = (self.pos + 11) % 12;
            }
            self.hold_ccw = self.hold_ccw.saturating_add(1);
            self.hold_cw = 0;
        } else if cw && !ccw {
            if self.hold_cw == 0 || (self.hold_cw >= 8 && self.hold_cw.is_multiple_of(4)) {
                self.pos = (self.pos + 1) % 12;
            }
            self.hold_cw = self.hold_cw.saturating_add(1);
            self.hold_ccw = 0;
        } else {
            self.hold_ccw = 0;
            self.hold_cw = 0;
        }
    }

    /// Returns the active-low 12-bit rotary word (`~(0x800 >> pos) & 0xFFF`) used by `downtown`.
    #[inline]
    #[must_use]
    pub const fn downtown_mask(&self) -> u16 {
        !(0x800u16 >> (self.pos % 12)) & 0x0FFF
    }
}

impl Stateful for Rotary12State {
    fn state(&mut self, io: &mut StateIo) {
        self.pos.state(io);
        self.hold_ccw.state(io);
        self.hold_cw.state(io);
    }
}

/// Modern gamepad 24-way incremental rotary tracker (`calibr50` Loop24 via uPD4701A).
#[derive(Clone, Debug, Default)]
pub struct Rotary24State {
    /// Current tracked 24-way orientation (`0..=23`).
    pub pos: u8,
    hold_ccw: u8,
    hold_cw: u8,
}

impl Rotary24State {
    /// Computes the signed incremental rotary delta for this frame (feeds `Upd4701::x_add` / `y_add`).
    ///
    /// Supports Right Stick direct angle tracking (shortest-path delta, clamped to +-2 ticks/frame
    /// so the game never misses steps), plus L1/R1 (`BTN5`/`BTN6`) and face buttons (`BTN3`/`BTN4`).
    pub fn update_delta(&mut self, input: &FrameInput, p: usize) -> i16 {
        let rx = input.axes[p][2];
        let ry = input.axes[p][3];
        if let Some(target) = right_stick_to_rotary24(rx, ry) {
            self.hold_ccw = 0;
            self.hold_cw = 0;
            let mut diff = i16::from(target) - i16::from(self.pos);
            if diff > 12 {
                diff -= 24;
            } else if diff < -12 {
                diff += 24;
            }
            let step = diff.clamp(-2, 2);
            self.pos = (i16::from(self.pos) + step).rem_euclid(24) as u8;
            return step;
        }
        let pad = input.pads[p];
        let ccw = pad.has(ArcadePad::BTN5) || pad.has(ArcadePad::BTN3);
        let cw = pad.has(ArcadePad::BTN6) || pad.has(ArcadePad::BTN4);
        if ccw && !cw {
            let fire =
                self.hold_ccw == 0 || (self.hold_ccw >= 6 && self.hold_ccw.is_multiple_of(3));
            self.hold_ccw = self.hold_ccw.saturating_add(1);
            self.hold_cw = 0;
            if fire {
                self.pos = (self.pos + 23) % 24;
                return -1;
            }
        } else if cw && !ccw {
            let fire = self.hold_cw == 0 || (self.hold_cw >= 6 && self.hold_cw.is_multiple_of(3));
            self.hold_cw = self.hold_cw.saturating_add(1);
            self.hold_ccw = 0;
            if fire {
                self.pos = (self.pos + 1) % 24;
                return 1;
            }
        } else {
            self.hold_ccw = 0;
            self.hold_cw = 0;
        }
        0
    }
}

impl Stateful for Rotary24State {
    fn state(&mut self, io: &mut StateIo) {
        self.pos.state(io);
        self.hold_ccw.state(io);
        self.hold_cw.state(io);
    }
}

/// Trackball accumulator combining mouse/pointer deltas, Left/Right analog sticks, and D-pad.
#[derive(Clone, Debug, Default)]
pub struct TrackballState {
    rem_x: i32,
    rem_y: i32,
}

impl TrackballState {
    /// Computes integer `(dx, dy)` counts for player `p` (with mouse pointer routed to P1).
    pub fn sample_delta(&mut self, input: &FrameInput, p: usize, scale: i32) -> (i16, i16) {
        let mut fx = 0.0f32;
        let mut fy = 0.0f32;
        if p == 0 {
            fx += input.pointer.dx * 1.5;
            fy += input.pointer.dy * 1.5;
        }
        // Left stick (axes 0, 1) and Right stick (axes 2, 3); note Y axis is up-positive in FrameInput.
        let lx = f32::from(input.axes[p][0]);
        let ly = -f32::from(input.axes[p][1]);
        let rx = f32::from(input.axes[p][2]);
        let ry = -f32::from(input.axes[p][3]);
        if lx.abs() > 4000.0 {
            fx += (lx / 32767.0) * (scale as f32);
        }
        if ly.abs() > 4000.0 {
            fy += (ly / 32767.0) * (scale as f32);
        }
        if rx.abs() > 4000.0 {
            fx += (rx / 32767.0) * (scale as f32);
        }
        if ry.abs() > 4000.0 {
            fy += (ry / 32767.0) * (scale as f32);
        }
        // D-pad fallback for players without mouse or analog stick
        let pad = input.pads[p];
        if pad.has(ArcadePad::LEFT) {
            fx -= scale as f32 * 0.75;
        }
        if pad.has(ArcadePad::RIGHT) {
            fx += scale as f32 * 0.75;
        }
        if pad.has(ArcadePad::UP) {
            fy -= scale as f32 * 0.75;
        }
        if pad.has(ArcadePad::DOWN) {
            fy += scale as f32 * 0.75;
        }

        // Accumulate in 1/16th-tick fixed point for smooth slow motion
        self.rem_x += (fx * 16.0) as i32;
        self.rem_y += (fy * 16.0) as i32;
        let dx = self.rem_x / 16;
        let dy = self.rem_y / 16;
        self.rem_x -= dx * 16;
        self.rem_y -= dy * 16;
        (dx.clamp(-127, 127) as i16, dy.clamp(-127, 127) as i16)
    }
}

impl Stateful for TrackballState {
    fn state(&mut self, io: &mut StateIo) {
        self.rem_x.state(io);
        self.rem_y.state(io);
    }
}

/// Decodes Seta `layout_tilemap` (4bpp 16x16 packed tilemap used by `downtown`, `seta1` X1-012):
/// planes `{0, 4, 8, 12}`, x `{384..387, 256..259, 128..131, 0..3}`,
/// y `{0, 16..112, 512, 528..624}`, charinc `1024` bits (128 bytes).
#[must_use]
pub fn decode_seta_tilemap_4bpp(rom: &[u8], colors: usize, colorbase: usize) -> TileSet {
    const PLANES: [usize; 4] = [0, 4, 8, 12];
    const X_OFFS: [usize; 16] =
        [384, 385, 386, 387, 256, 257, 258, 259, 128, 129, 130, 131, 0, 1, 2, 3];
    const Y_OFFS: [usize; 16] =
        [0, 16, 32, 48, 64, 80, 96, 112, 512, 528, 544, 560, 576, 592, 608, 624];
    decode_tiles_bitplanes(rom, 16, 16, &PLANES, &X_OFFS, &Y_OFFS, 1024, 16, colors, colorbase)
}

/// Decodes Seta `layout_tilemap_6bpp` (6bpp 16x16 packed tilemap used by `usclssic` and 6bpp `seta1`):
/// planes `{0, 4, 8, 12, 16, 20}`, x `{576..579, 384..387, 192..195, 0..3}`,
/// y `{0, 24..168, 768, 792..936}`, charinc `1536` bits (192 bytes).
#[must_use]
pub fn decode_seta_tilemap_6bpp(rom: &[u8], colors: usize, colorbase: usize) -> TileSet {
    const PLANES: [usize; 6] = [0, 4, 8, 12, 16, 20];
    const X_OFFS: [usize; 16] =
        [576, 577, 578, 579, 384, 385, 386, 387, 192, 193, 194, 195, 0, 1, 2, 3];
    const Y_OFFS: [usize; 16] =
        [0, 24, 48, 72, 96, 120, 144, 168, 768, 792, 816, 840, 864, 888, 912, 936];
    decode_tiles_bitplanes(rom, 16, 16, &PLANES, &X_OFFS, &Y_OFFS, 1536, 64, colors, colorbase)
}

/// Decodes Seta `layout_tilemap_4bpp_6` (4bpp view of a 6bpp 24-bit-word tilemap):
/// planes `{0, 4, 8, 12}` with 24-bit row stride, charinc `1536` bits (192 bytes).
#[must_use]
pub fn decode_seta_tilemap_4bpp_in_6bpp(rom: &[u8], colors: usize, colorbase: usize) -> TileSet {
    const PLANES: [usize; 4] = [0, 4, 8, 12];
    const X_OFFS: [usize; 16] =
        [576, 577, 578, 579, 384, 385, 386, 387, 192, 193, 194, 195, 0, 1, 2, 3];
    const Y_OFFS: [usize; 16] =
        [0, 24, 48, 72, 96, 120, 144, 168, 768, 792, 816, 840, 864, 888, 912, 936];
    decode_tiles_bitplanes(rom, 16, 16, &PLANES, &X_OFFS, &Y_OFFS, 1536, 16, colors, colorbase)
}

/// Wrapper around [`forge_x1_010::X1010`] adding MAME's 16-bit high-byte scratch RAM (`m_HI_WORD_BUF`),
/// mute control, and optional 1 MiB banked ROM window.
pub struct X1010Wrap {
    /// Underlying X1-010 synthesizer.
    pub chip: forge_x1_010::X1010,
    /// High-byte buffer for 16-bit CPU accesses (`word_r` / `word_w`).
    pub hi_word_buf: Vec<u8>,
    /// Output mute flag (`true` silences output, used by `calibr50`/`usclssic` `/PCMMUTE`).
    pub muted: bool,
    /// 8 bank indices for 128 KiB slots (`seta2`) or single upper bank (`seta1`).
    pub banks: [u8; 8],
    /// Materialized 1 MiB ROM window passed to `X1010::step_sample`.
    pub rom_window: Vec<u8>,
}

impl X1010Wrap {
    /// Creates a new X1-010 wrapper with initial linear ROM copied into the 1 MiB window.
    #[must_use]
    pub fn new(clock_hz: u32, rom: &[u8]) -> Self {
        let mut rom_window = vec![0u8; 0x10_0000];
        if !rom.is_empty() {
            for i in 0..rom_window.len() {
                rom_window[i] = rom[i % rom.len()];
            }
        }
        Self {
            chip: forge_x1_010::X1010::new(clock_hz),
            hi_word_buf: vec![0u8; 0x2000],
            muted: false,
            banks: [0, 1, 2, 3, 4, 5, 6, 7],
            rom_window,
        }
    }

    /// Resets chip and high-byte buffer.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.hi_word_buf.fill(0);
        self.muted = false;
    }

    /// Rebuilds the 1 MiB window for 8 x 128 KiB banks (`seta2`).
    pub fn set_bank_128k(&mut self, slot: usize, bank: u8, full_rom: &[u8]) {
        if slot >= 8 || full_rom.is_empty() {
            return;
        }
        self.banks[slot] = bank;
        let bank_size = 0x20000usize;
        let num_banks = (full_rom.len() / bank_size).max(1);
        let src_start = (usize::from(bank) % num_banks) * bank_size;
        let dst_start = slot * bank_size;
        for i in 0..bank_size {
            self.rom_window[dst_start + i] = full_rom[(src_start + i) % full_rom.len()];
        }
    }

    /// Rebuilds the upper 256 KiB window (`0xC0000..0xFFFFF`) for `blandia`/`eightfrc`.
    pub fn set_bank_256k_hi(&mut self, bank: u8, full_rom: &[u8]) {
        if full_rom.is_empty() {
            return;
        }
        self.banks[0] = bank;
        let bank_size = 0x40000usize;
        let num_banks = (full_rom.len() / bank_size).max(1);
        let src_start = (usize::from(bank) % num_banks) * bank_size;
        for i in 0..bank_size {
            self.rom_window[0xC0000 + i] = full_rom[(src_start + i) % full_rom.len()];
        }
    }

    /// Rebuilds the upper 512 KiB window (`0x80000..0xFFFFF`) for `zombraid`.
    pub fn set_bank_512k_hi(&mut self, bank: u8, full_rom: &[u8]) {
        if full_rom.is_empty() {
            return;
        }
        self.banks[0] = bank;
        let bank_size = 0x80000usize;
        let num_banks = (full_rom.len() / bank_size).max(1);
        let src_start = (usize::from(bank) % num_banks) * bank_size;
        for i in 0..bank_size {
            self.rom_window[0x80000 + i] = full_rom[(src_start + i) % full_rom.len()];
        }
    }

    /// 8-bit register/RAM read.
    #[inline]
    #[must_use]
    pub fn byte_r(&self, offset: usize) -> u8 {
        self.chip.read_ram((offset & 0x1FFF) as u16)
    }

    /// 8-bit register/RAM write.
    #[inline]
    pub fn byte_w(&mut self, offset: usize, data: u8) {
        self.chip.write_ram((offset & 0x1FFF) as u16, data);
    }

    /// 16-bit CPU read (`word_r`: high byte from `hi_word_buf`, low byte from X1-010).
    #[inline]
    #[must_use]
    pub fn word_r(&self, word_offset: usize) -> u16 {
        let idx = word_offset & 0x1FFF;
        (u16::from(self.hi_word_buf[idx]) << 8) | u16::from(self.chip.read_ram(idx as u16))
    }

    /// 16-bit CPU write (`word_w`: high byte to `hi_word_buf`, low byte to X1-010).
    ///
    /// On 68000 boards, an 8-bit write to an even address duplicates the byte onto
    /// both D8-D15 and D0-D7 and X1-010 latches D0-D7 without `/LDS` gating
    /// (used by `metafox` and `arbalest` when writing channel frequency at `+4`).
    #[inline]
    pub fn word_w(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & 0x1FFF;
        if (mask & 0xFF00) != 0 {
            self.hi_word_buf[idx] = (data >> 8) as u8;
        }
        let low_byte = if (mask & 0x00FF) != 0 { (data & 0xFF) as u8 } else { (data >> 8) as u8 };
        self.chip.write_ram(idx as u16, low_byte);
    }

    /// Steps one native stereo sample (`clock / 512`).
    #[inline]
    pub fn step_sample(&mut self) -> (i16, i16) {
        let (l, r) = self.chip.step_sample(&self.rom_window);
        if self.muted { (0, 0) } else { (l, r) }
    }
}

impl Stateful for X1010Wrap {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.hi_word_buf.state(io);
        self.muted.state(io);
        self.banks.state(io);
    }
}
