//! Shared graphics decoding, palette conversion, sound-latch, and audio clock helpers
//! for Tecmo / Tehkan 8-bit Z80 arcade boards.
#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

/// Decoded planar tile/sprite bank stored as 1 byte per pixel (`0..15`).
#[derive(Clone, Debug)]
pub struct DecodedGfx {
    /// Tile width in pixels (`8` or `16`).
    pub width: usize,
    /// Tile height in pixels (`8` or `16`).
    pub height: usize,
    /// Total number of decoded tiles.
    pub count: usize,
    /// Flat pixel data (`count * width * height` bytes, row-major per tile).
    pub pixels: Vec<u8>,
}

impl DecodedGfx {
    /// Decodes a ROM region using a MAME-style bit-offset planar layout.
    ///
    /// - `plane_offsets`: MSB-first bit offsets for each bitplane (matching MAME `planeoffset`).
    /// - `x_offsets`: left-to-right pixel bit offsets (`width` entries).
    /// - `y_offsets`: top-to-bottom row bit offsets (`height` entries).
    /// - `char_inc`: bit stride between consecutive tiles.
    /// - `count`: number of tiles to decode (`0` computes `rom_bits / char_inc`).
    #[must_use]
    pub fn decode(
        rom: &[u8],
        plane_offsets: &[usize],
        x_offsets: &[usize],
        y_offsets: &[usize],
        char_inc: usize,
        count: usize,
    ) -> Self {
        let width = x_offsets.len();
        let height = y_offsets.len();
        let total_bits = rom.len().saturating_mul(8);
        let tile_count =
            if count > 0 { count } else { total_bits.checked_div(char_inc).unwrap_or(0) };
        let mut pixels = vec![0u8; tile_count.saturating_mul(width).saturating_mul(height)];
        if rom.is_empty() || width == 0 || height == 0 || plane_offsets.is_empty() {
            return Self { width, height, count: tile_count, pixels };
        }

        let planes = plane_offsets.len();
        let tile_stride = width * height;
        for tile in 0..tile_count {
            let base_bit = tile * char_inc;
            let dst_base = tile * tile_stride;
            for (y, &y_off) in y_offsets.iter().enumerate() {
                let row_bit = base_bit + y_off;
                let dst_row = dst_base + y * width;
                for (x, &x_off) in x_offsets.iter().enumerate() {
                    let px_bit = row_bit + x_off;
                    let mut pen = 0u8;
                    for (p, &p_off) in plane_offsets.iter().enumerate() {
                        let bit_idx = px_bit + p_off;
                        let byte_idx = bit_idx >> 3;
                        if byte_idx < rom.len() {
                            let bit = (rom[byte_idx] >> (7 - (bit_idx & 7))) & 1;
                            pen |= bit << (planes - 1 - p);
                        }
                    }
                    pixels[dst_row + x] = pen;
                }
            }
        }

        Self { width, height, count: tile_count, pixels }
    }

    /// Returns the pixel slice for tile `code` (wrapped modulo `count`).
    #[inline]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        if self.count == 0 {
            return &[];
        }
        let idx = code % self.count;
        let stride = self.width * self.height;
        let start = idx * stride;
        &self.pixels[start..start + stride]
    }
}

/// Computes a MAME `RGN_FRAC(num, den)` bit offset for a ROM region of `rom_len` bytes.
#[inline]
#[must_use]
pub const fn rgn_frac(rom_len: usize, num: usize, den: usize) -> usize {
    match (rom_len * 8 * num).checked_div(den) {
        Some(v) => v,
        None => 0,
    }
}

/// Expands a 4-bit color channel (`0..15`) to 8 bits (`0..255`).
#[inline]
#[must_use]
pub const fn expand4(v: u8) -> u8 {
    let n = v & 0x0F;
    (n << 4) | n
}

/// Decodes a 12-bit `xxxx_RRRR_GGGG_BBBB` big-endian palette pair (`hi`, `lo`) into RGBA8888.
#[inline]
#[must_use]
pub const fn rgb444_be_xrgb(hi: u8, lo: u8) -> [u8; 4] {
    [expand4(hi & 0x0F), expand4(lo >> 4), expand4(lo & 0x0F), 0xFF]
}

/// Decodes a 12-bit `RRRR_GGGG_BBBB_xxxx` big-endian palette pair (`hi`, `lo`) into RGBA8888.
#[inline]
#[must_use]
pub const fn rgb444_be_rgbx(hi: u8, lo: u8) -> [u8; 4] {
    [expand4(hi >> 4), expand4(hi & 0x0F), expand4(lo >> 4), 0xFF]
}

/// Decodes a 12-bit `xxxx_BBBB_GGGG_RRRR` pair (`hi` = `xxxxBBBB`, `lo` = `GGGGRRRR`) into RGBA8888.
#[inline]
#[must_use]
pub const fn rgb444_xbgr(hi: u8, lo: u8) -> [u8; 4] {
    [expand4(lo & 0x0F), expand4(lo >> 4), expand4(hi & 0x0F), 0xFF]
}

/// Decodes a 12-bit `GGGG_RRRR_xxxx_BBBB` pair (`b0` = `GGGGRRRR`, `b1` = `xxxxBBBB`) into RGBA8888.
///
/// Used by Tehkan / Tecmo 8-bit boards (`bombjack`, `solomon`, `tehkanwc`, `pbaction`, `senjyo`, `tecmo`).
#[inline]
#[must_use]
pub const fn rgb444_gr_xb(b0: u8, b1: u8) -> [u8; 4] {
    [expand4(b0 & 0x0F), expand4(b0 >> 4), expand4(b1 & 0x0F), 0xFF]
}

/// Decodes a 12-bit `RRRR_GGGG_xxxx_BBBB` pair (`b0` = `RRRRGGGG`, `b1` = `xxxxBBBB`) into RGBA8888.
#[inline]
#[must_use]
pub const fn rgb444_rg_xb(b0: u8, b1: u8) -> [u8; 4] {
    [expand4(b0 >> 4), expand4(b0 & 0x0F), expand4(b1 & 0x0F), 0xFF]
}

/// Decodes a 12-bit `GGGG_BBBB_xxxx_RRRR` pair (`b0` = `GGGGBBBB`, `b1` = `xxxxRRRR`) into RGBA8888.
#[inline]
#[must_use]
pub const fn rgb444_gb_xr(b0: u8, b1: u8) -> [u8; 4] {
    [expand4(b1 & 0x0F), expand4(b0 >> 4), expand4(b0 & 0x0F), 0xFF]
}

/// Decodes a 12-bit `BBBB_GGGG_xxxx_RRRR` pair (`b0` = `BBBBGGGG`, `b1` = `xxxxRRRR`) into RGBA8888.
#[inline]
#[must_use]
pub const fn rgb444_bg_xr(b0: u8, b1: u8) -> [u8; 4] {
    [expand4(b1 & 0x0F), expand4(b0 & 0x0F), expand4(b0 >> 4), 0xFF]
}

/// Decodes a 12-bit `xxxx_RRRR_BBBB_GGGG` or generic `RRRR_GGGG` + `BBBB_xxxx` pair (`hi`, `lo`).
#[inline]
#[must_use]
pub const fn rgb444_le_rgb_hi_b(lo: u8, hi: u8) -> [u8; 4] {
    [expand4(lo & 0x0F), expand4(lo >> 4), expand4(hi & 0x0F), 0xFF]
}

/// Returns the active DIP override if non-zero, otherwise the provided default.
#[inline]
#[must_use]
pub const fn dip_override(input_dip: u8, config_dip: u8, default: u8) -> u8 {
    if input_dip != 0 {
        input_dip
    } else if config_dip != 0 {
        config_dip
    } else {
        default
    }
}

/// Inter-CPU 8-bit sound command latch with pending flag.
#[derive(Clone, Copy, Debug, Default)]
pub struct SoundLatch {
    /// Latched command byte.
    pub data: u8,
    /// Whether an unread command is currently latched.
    pub pending: bool,
}

impl SoundLatch {
    /// Writes a new command byte and marks it pending.
    #[inline]
    pub fn write(&mut self, val: u8) {
        self.data = val;
        self.pending = true;
    }

    /// Reads the latched byte and clears the pending flag.
    #[inline]
    pub fn read(&mut self) -> u8 {
        self.pending = false;
        self.data
    }

    /// Peeks the latched byte without clearing the pending flag.
    #[inline]
    #[must_use]
    pub const fn peek(&self) -> u8 {
        self.data
    }

    /// Clears latch data and pending flag.
    #[inline]
    pub fn clear(&mut self) {
        self.data = 0;
        self.pending = false;
    }
}

impl Stateful for SoundLatch {
    fn state(&mut self, io: &mut StateIo) {
        self.data.state(io);
        self.pending.state(io);
    }
}

/// Converts a normalized `f32` sample (`0.0..=1.0` or `-1.0..=1.0`) to `i16`.
#[inline]
#[must_use]
pub fn f32_to_i16(v: f32, scale: f32) -> i16 {
    (v * scale).clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16
}

/// Simple DC-blocking high-pass filter (`y[n] = x[n] - x[n-1] + 0.996 * y[n-1]`)
/// for unipolar PSG chips (`AY-3-8910` / `YM2149`) so idle output settles cleanly to `0`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DcBlocker {
    prev_in: i32,
    prev_out: i32,
}

impl DcBlocker {
    /// Resets filter state to zero.
    pub fn reset(&mut self) {
        self.prev_in = 0;
        self.prev_out = 0;
    }

    /// Filters one `i16` sample, removing constant DC offset.
    #[inline]
    pub fn process(&mut self, sample: i16) -> i16 {
        let x = i32::from(sample);
        let y = x - self.prev_in + ((self.prev_out * 255) >> 8);
        self.prev_in = x;
        self.prev_out = y;
        y.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        self.prev_in.state(io);
        self.prev_out.state(io);
    }
}

/// Standard 8x8 tile X bit offsets (`0..8` MSB-first).
pub const X_OFF_8: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

/// Standard 8x8 tile Y bit offsets (`0, 8, 16, ..., 56`).
pub const Y_OFF_8: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];

/// Standard 16x16 tile X bit offsets for 2x2 8x8 blocks (8x8x2-column Tecmo layout).
pub const X_OFF_16_TECMO: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71];

/// Standard 16x16 tile Y bit offsets for 2x2 8x8 blocks (Tecmo layout).
pub const Y_OFF_16_TECMO: [usize; 16] =
    [0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184];

/// Draws a single decoded tile into an RGBA8888 framebuffer with optional X/Y flip
/// and transparent pen (`Some(0)` skips pen `0`; `None` draws opaque).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn draw_tile(
    rgba: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    gfx: &DecodedGfx,
    code: usize,
    palette: &[[u8; 4]],
    color_base: usize,
    sx: i32,
    sy: i32,
    flip_x: bool,
    flip_y: bool,
    trans_pen: Option<u8>,
) {
    let tile = gfx.tile(code);
    if tile.is_empty() {
        return;
    }
    let tw = gfx.width;
    let th = gfx.height;
    let fb_w_i = fb_w as i32;
    let fb_h_i = fb_h as i32;

    if sx >= fb_w_i || sy >= fb_h_i || sx + tw as i32 <= 0 || sy + th as i32 <= 0 {
        return;
    }

    let y_start = (-sy).max(0) as usize;
    let y_end = (fb_h_i - sy).min(th as i32) as usize;
    let x_start = (-sx).max(0) as usize;
    let x_end = (fb_w_i - sx).min(tw as i32) as usize;

    for py in y_start..y_end {
        let src_y = if flip_y { th - 1 - py } else { py };
        let src_row = src_y * tw;
        let dst_row = ((sy + py as i32) as usize) * fb_w;
        for px in x_start..x_end {
            let src_x = if flip_x { tw - 1 - px } else { px };
            let pen = tile[src_row + src_x];
            if trans_pen == Some(pen) {
                continue;
            }
            let cidx = color_base + usize::from(pen);
            let color = if cidx < palette.len() { palette[cidx] } else { [0, 0, 0, 0xFF] };
            let off = (dst_row + (sx + px as i32) as usize) * 4;
            rgba[off..off + 4].copy_from_slice(&color);
        }
    }
}
