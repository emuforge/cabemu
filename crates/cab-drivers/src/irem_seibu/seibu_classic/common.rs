//! Shared helpers for classic Seibu Kaihatsu arcade board drivers:
//! bit-manipulation, Seibu color conversion, tile decoding, palette/tilemap
//! helpers, coin impulse shaping, and `forge-state` slice serialization.

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

/// Rising-edge coin switch pulse shaper matching MAME's `PORT_IMPULSE(N)`.
///
/// Seibu sound Z80 / T5182 coin handlers detect stuck coin switches as coin
/// errors when the input remains asserted for too long. Shaping each rising
/// edge into a fixed frame-duration pulse prevents false coin-jam errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoinImpulse {
    prev: bool,
    remaining: u8,
}

impl CoinImpulse {
    /// Resets the pulse shaper to idle.
    pub fn reset(&mut self) {
        self.prev = false;
        self.remaining = 0;
    }

    /// Updates the pulse state for one frame and returns `true` while the
    /// shaped coin pulse is active.
    pub fn update(&mut self, pressed: bool, frames: u8) -> bool {
        if pressed && !self.prev {
            self.remaining = frames.max(1);
        }
        self.prev = pressed;
        if self.remaining > 0 {
            self.remaining -= 1;
            true
        } else {
            false
        }
    }
}

impl Stateful for CoinImpulse {
    fn state(&mut self, io: &mut StateIo) {
        self.prev.state(io);
        self.remaining.state(io);
    }
}

/// Rearranges the 8 bits of `val` using bit indices `[b7, b6, b5, b4, b3, b2, b1, b0]`.
#[allow(clippy::too_many_arguments)]
#[inline]
#[must_use]
pub const fn bitswap8(
    val: u8,
    b7: u8,
    b6: u8,
    b5: u8,
    b4: u8,
    b3: u8,
    b2: u8,
    b1: u8,
    b0: u8,
) -> u8 {
    (((val >> b7) & 1) << 7)
        | (((val >> b6) & 1) << 6)
        | (((val >> b5) & 1) << 5)
        | (((val >> b4) & 1) << 4)
        | (((val >> b3) & 1) << 3)
        | (((val >> b2) & 1) << 2)
        | (((val >> b1) & 1) << 1)
        | ((val >> b0) & 1)
}

/// Expands a 4-bit color component (`0..=15`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u8) -> u8 {
    let n = v & 0x0F;
    (n << 4) | n
}

/// Expands a 5-bit color component (`0..=31`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5bit(v: u8) -> u8 {
    let n = v & 0x1F;
    (n << 3) | (n >> 2)
}

/// Converts a 16-bit Seibu `xBGR_444` word (`0000_BBBB_GGGG_RRRR`) into packed `[R, G, B, 255]`.
#[inline]
#[must_use]
pub const fn xbgr444_to_rgba(raw: u16) -> [u8; 4] {
    let r = pal4bit((raw & 0x000F) as u8);
    let g = pal4bit(((raw >> 4) & 0x000F) as u8);
    let b = pal4bit(((raw >> 8) & 0x000F) as u8);
    [r, g, b, 0xFF]
}

/// Converts a 16-bit `xRGB_444` word (`0000_RRRR_GGGG_BBBB`) into packed `[R, G, B, 255]`.
#[inline]
#[must_use]
pub const fn xrgb444_to_rgba(raw: u16) -> [u8; 4] {
    let r = pal4bit(((raw >> 8) & 0x000F) as u8);
    let g = pal4bit(((raw >> 4) & 0x000F) as u8);
    let b = pal4bit((raw & 0x000F) as u8);
    [r, g, b, 0xFF]
}

/// Converts a 16-bit `xBGR_555` word (`0_BBBBB_GGGGG_RRRRR`) into packed `[R, G, B, 255]`.
#[inline]
#[must_use]
pub const fn xbgr555_to_rgba(raw: u16) -> [u8; 4] {
    let r = pal5bit((raw & 0x001F) as u8);
    let g = pal5bit(((raw >> 5) & 0x001F) as u8);
    let b = pal5bit(((raw >> 10) & 0x001F) as u8);
    [r, g, b, 0xFF]
}

/// Converts two 4-bit-per-channel palette bytes (`R/G` byte and `B` byte) into `[R, G, B, 255]`.
#[inline]
#[must_use]
pub const fn rg_b_444_to_rgba(rg: u8, b: u8) -> [u8; 4] {
    [pal4bit(rg >> 4), pal4bit(rg & 0x0F), pal4bit(b & 0x0F), 0xFF]
}

/// Serializes or deserializes a mutable slice of `u16` values into `forge-state`.
pub fn state_u16_slice(slice: &mut [u16], io: &mut StateIo) {
    for word in slice.iter_mut() {
        word.state(io);
    }
}

/// Reads a big-endian 16-bit word from a byte slice, returning `0` if out of bounds.
#[inline]
#[must_use]
pub fn read_be_u16(mem: &[u8], addr: usize) -> u16 {
    if addr + 1 < mem.len() {
        u16::from_be_bytes([mem[addr], mem[addr + 1]])
    } else if addr < mem.len() {
        u16::from(mem[addr]) << 8
    } else {
        0
    }
}

/// Writes a big-endian 16-bit word into a byte slice, ignoring out-of-bounds writes.
#[inline]
pub fn write_be_u16(mem: &mut [u8], addr: usize, val: u16) {
    if addr + 1 < mem.len() {
        let [hi, lo] = val.to_be_bytes();
        mem[addr] = hi;
        mem[addr + 1] = lo;
    }
}

/// Generic MAME-style `gfx_layout` tile decoder producing 1 byte per pixel (`width * height` per tile).
///
/// Bit offsets follow MAME's MSB-first bit numbering within each byte (`bit 0` is `0x80`,
/// `bit 7` is `0x01`). `plane_offsets` are ordered from MSB plane to LSB plane.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn decode_gfx_layout(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> Vec<u8> {
    if rom.is_empty() || count == 0 || width == 0 || height == 0 {
        return vec![0; width.max(1) * height.max(1)];
    }
    let total_bits = rom.len() * 8;
    let tile_pixels = width * height;
    let mut out = vec![0u8; count * tile_pixels];
    let num_planes = plane_offsets.len();

    for tile in 0..count {
        let tile_bit_base = tile * char_inc;
        let dst_tile = tile * tile_pixels;
        for (y, &y_off) in y_offsets.iter().enumerate().take(height) {
            let dst_row = dst_tile + y * width;
            for (x, &x_off) in x_offsets.iter().enumerate().take(width) {
                let mut px = 0u8;
                for (p_idx, &p_off) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_bit_base + p_off + y_off + x_off;
                    if bit_pos < total_bits {
                        let byte = rom[bit_pos >> 3];
                        let bit = (byte >> (7 - (bit_pos & 7))) & 1;
                        px |= bit << (num_planes - 1 - p_idx);
                    }
                }
                out[dst_row + x] = px;
            }
        }
    }
    out
}

/// Draws a decoded tile (`tile_w x tile_h`, 1 byte per pixel) onto `fb` at `(sx, sy)`.
///
/// Pixels equal to `trans_pen` are skipped (pass `u8::MAX` for opaque blitting).
#[allow(clippy::too_many_arguments)]
pub fn blit_tile(
    fb: &mut Framebuffer,
    tiles: &[u8],
    tile_w: usize,
    tile_h: usize,
    code: usize,
    sx: i32,
    sy: i32,
    flip_x: bool,
    flip_y: bool,
    color_base: usize,
    palette: &[[u8; 4]],
    trans_pen: u8,
) {
    let tile_size = tile_w * tile_h;
    let num_tiles = tiles.len() / tile_size.max(1);
    if num_tiles == 0 {
        return;
    }
    let code = code % num_tiles;
    let src_base = code * tile_size;
    let fb_w = fb.width() as i32;
    let fb_h = fb.height() as i32;
    let pal_len = palette.len();
    if pal_len == 0 {
        return;
    }
    let fb_stride = fb.width() as usize;
    let rgba = fb.rgba_mut();

    for py in 0..tile_h {
        let dy = sy + py as i32;
        if dy < 0 || dy >= fb_h {
            continue;
        }
        let ty = if flip_y { tile_h - 1 - py } else { py };
        let src_row = src_base + ty * tile_w;
        let dst_row = (dy as usize) * fb_stride;
        for px in 0..tile_w {
            let dx = sx + px as i32;
            if dx < 0 || dx >= fb_w {
                continue;
            }
            let tx = if flip_x { tile_w - 1 - px } else { px };
            let pen = tiles[src_row + tx];
            if pen == trans_pen {
                continue;
            }
            let idx = (color_base + usize::from(pen)) % pal_len;
            let off = (dst_row + dx as usize) * 4;
            rgba[off..off + 4].copy_from_slice(&palette[idx]);
        }
    }
}

/// Draws a decoded tile (`tile_w x tile_h`) clipped to `clip_y0..clip_y1` and `clip_x0..clip_x1`.
#[allow(clippy::too_many_arguments)]
pub fn blit_tile_clipped(
    fb: &mut Framebuffer,
    tiles: &[u8],
    tile_w: usize,
    tile_h: usize,
    code: usize,
    sx: i32,
    sy: i32,
    flip_x: bool,
    flip_y: bool,
    color_base: usize,
    palette: &[[u8; 4]],
    trans_pen: u8,
    clip_x0: i32,
    clip_y0: i32,
    clip_x1: i32,
    clip_y1: i32,
) {
    let tile_size = tile_w * tile_h;
    let num_tiles = tiles.len() / tile_size.max(1);
    if num_tiles == 0 || palette.is_empty() {
        return;
    }
    let code = code % num_tiles;
    let src_base = code * tile_size;
    let pal_len = palette.len();
    let fb_w = fb.width() as i32;
    let fb_h = fb.height() as i32;
    let x0 = clip_x0.max(0);
    let y0 = clip_y0.max(0);
    let x1 = clip_x1.min(fb_w);
    let y1 = clip_y1.min(fb_h);
    let fb_stride = fb.width() as usize;
    let rgba = fb.rgba_mut();

    for py in 0..tile_h {
        let dy = sy + py as i32;
        if dy < y0 || dy >= y1 {
            continue;
        }
        let ty = if flip_y { tile_h - 1 - py } else { py };
        let src_row = src_base + ty * tile_w;
        let dst_row = (dy as usize) * fb_stride;
        for px in 0..tile_w {
            let dx = sx + px as i32;
            if dx < x0 || dx >= x1 {
                continue;
            }
            let tx = if flip_x { tile_w - 1 - px } else { px };
            let pen = tiles[src_row + tx];
            if pen == trans_pen {
                continue;
            }
            let idx = (color_base + usize::from(pen)) % pal_len;
            let off = (dst_row + dx as usize) * 4;
            rgba[off..off + 4].copy_from_slice(&palette[idx]);
        }
    }
}
