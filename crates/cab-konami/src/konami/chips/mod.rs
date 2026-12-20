//! Shared Konami custom arcade ASICs, graphics decoders, priority/shadow
//! rendering surface, and palette utilities.
//!
//! Hardware register maps, tile/sprite layouts, and ASIC behaviors are derived
//! from audited MAME `mame0289` device sources (`BSD-3-Clause` and `LGPL-2.1+`):
//! `k007121.cpp`, `k007342.cpp`, `k007420.cpp`, `k007452.cpp`, `k051733.cpp`,
//! `k052109.cpp`, `k051960.cpp`, `k053244_k053245.cpp`,
//! `k053246_k053247_k055673.cpp`, `k054156_k054157_k056832.cpp`, `k053251.cpp`,
//! `k055555.cpp`, `k054338.cpp`, `k054000.cpp`, `k051316.cpp`, `k053936.cpp`,
//! `k053250.cpp`, `k053252.cpp`, `k054321.cpp`, and `konami1.cpp`.

pub mod k007121;
pub mod k051316;
pub mod k051960;
pub mod k052109;
pub mod k053244;
pub mod k053246;
pub mod k056832;
pub mod misc;

pub use k007121::{K005885, K007121, K007342, K007420};
pub use k051316::{K051316, K053250, K053936, K053936DrawParams};
pub use k051960::{K051960, K051960PlaneOrder};
pub use k052109::K052109;
pub use k053244::K053244;
pub use k053246::{K053247, K055673Layout};
pub use k056832::{K056832, K056832Bpp};
pub use misc::{K007452, K051733, K053251, K053252, K054000, K054321, K054338, K055555};

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

use crate::VideoFrame;

/// Serializes or deserializes a slice of `u16` values via `forge-state`.
pub fn state_u16_slice(io: &mut StateIo, data: &mut [u16]) {
    for w in data.iter_mut() {
        w.state(io);
    }
}

/// Serializes or deserializes a slice of `i32` values via `forge-state`.
pub fn state_i32_slice(io: &mut StateIo, data: &mut [i32]) {
    for w in data.iter_mut() {
        w.state(io);
    }
}

/// Decodes a Konami-1 encrypted M6809 opcode byte at address `pc`.
///
/// Matches MAME `konami1.cpp` (`BSD-3-Clause`): opcodes at `pc >= boundary`
/// are XORed with `0x22`, `0x82`, `0x28`, or `0x88` based on `pc & 0x0A`.
#[inline]
#[must_use]
pub const fn konami1_decode(val: u8, pc: u16, boundary: u16) -> u8 {
    if pc < boundary {
        return val;
    }
    match pc & 0x0A {
        0x00 => val ^ 0x22,
        0x02 => val ^ 0x82,
        0x08 => val ^ 0x28,
        0x0A => val ^ 0x88,
        _ => val,
    }
}

/// Expands a 5-bit color channel (`0..=31`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Decodes a Konami 15-bit xBGR555 color (`xBBB_BBGG_GGGR_RRRR`) to RGBA8888.
#[inline]
#[must_use]
pub const fn decode_xbgr555(val: u16) -> [u8; 4] {
    [pal5bit(val), pal5bit(val >> 5), pal5bit(val >> 10), 0xFF]
}

/// Decodes a 15-bit xRGB555 color (`xRRR_RRGG_GGGB_BBBB`) to RGBA8888.
#[inline]
#[must_use]
pub const fn decode_xrgb555(val: u16) -> [u8; 4] {
    [pal5bit(val >> 10), pal5bit(val >> 5), pal5bit(val), 0xFF]
}

/// Color storage layout for Konami palette RAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KonamiPalFormat {
    /// Big-endian 16-bit `xBBBBBGGGGGRRRRR` (standard Konami 68000 / 052001).
    Xbgr555Be,
    /// Little-endian 16-bit `xBBBBBGGGGGRRRRR` (selected 8-bit Konami boards).
    Xbgr555Le,
    /// Split 2-bank byte RAM (`low` bank + `high` bank of `xBBBBBGGGGGRRRRR`).
    Xbgr555Split,
    /// 24-bit RGB888 stored across two 16-bit words (`00RR` + `GGBB`, e.g. `mystwarr`, `xexex`).
    Rgb888WordPair,
}

/// Reusable Konami palette RAM with shadow/highlight presets and `forge-state` support.
#[derive(Clone)]
pub struct KonamiPalette {
    /// Raw byte RAM (`entries * 2` for 15-bit formats, `entries * 4` for 24-bit).
    pub ram: Vec<u8>,
    /// Pre-decoded RGBA8888 entries.
    pub rgba: Vec<[u8; 4]>,
    /// Color format used to decode `ram` into `rgba`.
    pub format: KonamiPalFormat,
    /// Up to 3 shadow/highlight RGB delta presets (from `K054338`, or default three fifths).
    pub shadow_rgb: [[i16; 3]; 3],
    /// When `true`, preset 0 uses multiplicative darkening (~62.5%) instead of additive deltas.
    pub multiplicative_shadow: bool,
}

impl KonamiPalette {
    /// Creates a new palette with `entries` colors in `format`.
    #[must_use]
    pub fn new(entries: usize, format: KonamiPalFormat) -> Self {
        let bytes = match format {
            KonamiPalFormat::Rgb888WordPair => entries * 4,
            _ => entries * 2,
        };
        Self {
            ram: vec![0; bytes],
            rgba: vec![[0, 0, 0, 0xFF]; entries],
            format,
            shadow_rgb: [[-64, -64, -64], [-64, -64, -64], [-64, -64, -64]],
            multiplicative_shadow: true,
        }
    }

    /// Resets palette RAM to black.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.rgba.fill([0, 0, 0, 0xFF]);
    }

    /// Number of color entries.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.rgba.len()
    }

    /// Returns `true` when palette has zero entries.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rgba.is_empty()
    }

    /// Reads one byte from palette RAM.
    #[inline]
    #[must_use]
    pub fn read_u8(&self, offset: usize) -> u8 {
        self.ram.get(offset).copied().unwrap_or(0)
    }

    /// Writes one byte to palette RAM and updates the decoded RGBA entry.
    #[inline]
    pub fn write_u8(&mut self, offset: usize, val: u8) {
        if offset >= self.ram.len() {
            return;
        }
        self.ram[offset] = val;
        match self.format {
            KonamiPalFormat::Xbgr555Be => {
                let idx = offset >> 1;
                let base = idx << 1;
                let word = u16::from_be_bytes([self.ram[base], self.ram[base + 1]]);
                self.rgba[idx] = decode_xbgr555(word);
            }
            KonamiPalFormat::Xbgr555Le => {
                let idx = offset >> 1;
                let base = idx << 1;
                let word = u16::from_le_bytes([self.ram[base], self.ram[base + 1]]);
                self.rgba[idx] = decode_xbgr555(word);
            }
            KonamiPalFormat::Xbgr555Split => {
                let half = self.rgba.len();
                let idx = if offset < half { offset } else { offset - half };
                let lo = self.ram[idx];
                let hi = self.ram[idx + half];
                let word = u16::from_le_bytes([lo, hi]);
                self.rgba[idx] = decode_xbgr555(word);
            }
            KonamiPalFormat::Rgb888WordPair => {
                let idx = offset >> 2;
                let base = idx << 2;
                let r = self.ram[base + 1];
                let g = self.ram[base + 2];
                let b = self.ram[base + 3];
                self.rgba[idx] = [r, g, b, 0xFF];
            }
        }
    }

    /// Reads a big-endian 16-bit word at word index `word_offset`.
    #[inline]
    #[must_use]
    pub fn read_u16(&self, word_offset: usize) -> u16 {
        let base = word_offset << 1;
        if base + 1 >= self.ram.len() {
            return 0;
        }
        u16::from_be_bytes([self.ram[base], self.ram[base + 1]])
    }

    /// Writes a big-endian 16-bit word at word index `word_offset` with `mask` (`0xFFFF`, `0xFF00`, `0x00FF`).
    #[inline]
    pub fn write_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let base = word_offset << 1;
        if base + 1 >= self.ram.len() {
            return;
        }
        if (mask & 0xFF00) != 0 {
            self.write_u8(base, (data >> 8) as u8);
        }
        if (mask & 0x00FF) != 0 {
            self.write_u8(base + 1, data as u8);
        }
    }

    /// Recomputes all decoded RGBA entries from raw `ram` (called after savestate load).
    pub fn rebuild(&mut self) {
        let n = self.rgba.len();
        match self.format {
            KonamiPalFormat::Xbgr555Be => {
                for idx in 0..n {
                    let word = u16::from_be_bytes([self.ram[idx * 2], self.ram[idx * 2 + 1]]);
                    self.rgba[idx] = decode_xbgr555(word);
                }
            }
            KonamiPalFormat::Xbgr555Le => {
                for idx in 0..n {
                    let word = u16::from_le_bytes([self.ram[idx * 2], self.ram[idx * 2 + 1]]);
                    self.rgba[idx] = decode_xbgr555(word);
                }
            }
            KonamiPalFormat::Xbgr555Split => {
                for idx in 0..n {
                    let word = u16::from_le_bytes([self.ram[idx], self.ram[idx + n]]);
                    self.rgba[idx] = decode_xbgr555(word);
                }
            }
            KonamiPalFormat::Rgb888WordPair => {
                for idx in 0..n {
                    let base = idx * 4;
                    self.rgba[idx] =
                        [self.ram[base + 1], self.ram[base + 2], self.ram[base + 3], 0xFF];
                }
            }
        }
    }

    /// Returns RGBA8888 color at `index` (masked/clamped safely).
    #[inline(always)]
    #[must_use]
    pub fn get(&self, index: usize) -> [u8; 4] {
        let len = self.rgba.len();
        if len == 0 {
            return [0, 0, 0, 0xFF];
        }
        let idx = if len.is_power_of_two() { index & (len - 1) } else { index % len };
        self.rgba[idx]
    }

    /// Returns a 16-entry RGBA palette bank starting at `base` when it fits without wrapping.
    #[inline(always)]
    #[must_use]
    pub fn bank16(&self, base: usize) -> Option<&[[u8; 4]; 16]> {
        let len = self.rgba.len();
        if len == 0 {
            return None;
        }
        let start = if len.is_power_of_two() { base & (len - 1) } else { base % len };
        self.rgba.get(start..start + 16)?.try_into().ok()
    }

    /// Applies shadow/highlight preset `preset` (`0..=2`) to an RGBA pixel.
    #[inline]
    #[must_use]
    pub fn apply_shadow(&self, px: [u8; 4], preset: usize) -> [u8; 4] {
        if self.multiplicative_shadow {
            // Three fifths, MAME's factor for a shadow.
            let dim = |v: u8| (u16::from(v) * 3 / 5) as u8;
            [dim(px[0]), dim(px[1]), dim(px[2]), 0xFF]
        } else {
            let d = self.shadow_rgb[preset.min(2)];
            let r = (i16::from(px[0]) + d[0]).clamp(0, 255) as u8;
            let g = (i16::from(px[1]) + d[1]).clamp(0, 255) as u8;
            let b = (i16::from(px[2]) + d[2]).clamp(0, 255) as u8;
            [r, g, b, 0xFF]
        }
    }
}

impl Stateful for KonamiPalette {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        for row in &mut self.shadow_rgb {
            for c in row.iter_mut() {
                c.state(io);
            }
        }
        self.multiplicative_shadow.state(io);
        if io.loading() {
            self.rebuild();
        }
    }
}

/// The column or row (0 to 15) of a tile shown at pixel `d` of `size`, mirrored if `flip`: the chips
/// step through the tile by 16/`size` with 16 fraction bits.
#[inline(always)]
#[must_use]
pub const fn zoomed(d: i32, size: i32, flip: bool) -> usize {
    let d = if flip { size - 1 - d } else { d };
    if size == 16 {
        return (d & 15) as usize;
    }
    ((d * ((16 << 16) / size)) >> 16 & 15) as usize
}

/// Blends `src` over `dst` with 8-bit `alpha` (`0` = dst, `255` = src).
#[inline]
#[must_use]
pub fn alpha_blend(dst: [u8; 4], src: [u8; 4], alpha: u8, additive: bool) -> [u8; 4] {
    let a = u16::from(alpha);
    if additive {
        let r = (u16::from(dst[0]) + ((u16::from(src[0]) * a) >> 8)).min(255) as u8;
        let g = (u16::from(dst[1]) + ((u16::from(src[1]) * a) >> 8)).min(255) as u8;
        let b = (u16::from(dst[2]) + ((u16::from(src[2]) * a) >> 8)).min(255) as u8;
        [r, g, b, 0xFF]
    } else {
        let inv = 255u16 - a;
        let r = ((u16::from(dst[0]) * inv + u16::from(src[0]) * a) / 255) as u8;
        let g = ((u16::from(dst[1]) * inv + u16::from(src[1]) * a) / 255) as u8;
        let b = ((u16::from(dst[2]) * inv + u16::from(src[2]) * a) / 255) as u8;
        [r, g, b, 0xFF]
    }
}

/// Clipped rectangle in screen coordinates (inclusive `min`, exclusive `max`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipRect {
    /// Minimum X coordinate (inclusive).
    pub min_x: i32,
    /// Minimum Y coordinate (inclusive).
    pub min_y: i32,
    /// Maximum X coordinate (exclusive).
    pub max_x: i32,
    /// Maximum Y coordinate (exclusive).
    pub max_y: i32,
}

impl ClipRect {
    /// Full-surface clip rectangle (`0..width`, `0..height`).
    #[inline]
    #[must_use]
    pub const fn full(width: u32, height: u32) -> Self {
        Self { min_x: 0, min_y: 0, max_x: width as i32, max_y: height as i32 }
    }

    /// Intersects two clip rectangles.
    #[inline]
    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.max(other.min_x),
            min_y: self.min_y.max(other.min_y),
            max_x: self.max_x.min(other.max_x),
            max_y: self.max_y.min(other.max_y),
        }
    }

    /// Returns `true` if the rectangle has zero or negative area.
    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.min_x >= self.max_x || self.min_y >= self.max_y
    }
}

/// RGBA8888 framebuffer paired with a MAME-compatible per-pixel priority buffer
/// and optional sprite Z-depth buffer.
///
/// Priority bitmask semantics match MAME's `priority_bitmap` / `pdrawgfx`:
/// - Tilemaps write or OR `pri_val` into `prio[y * width + x]`.
/// - Front-to-back sprites test `((1u32 << (prio[idx] & 0x1F)) & pri_mask) == 0`
///   and mark drawn pixels with `prio[idx] |= 0x80` (or `0x1F`) so earlier
///   front sprites occlude later back sprites.
#[derive(Clone)]
pub struct KonamiSurface {
    /// Underlying RGBA8888 framebuffer.
    pub fb: Framebuffer,
    /// Per-pixel priority byte (`width * height`).
    pub prio: Vec<u8>,
    /// Per-pixel shadow-applied marker (`width * height`, prevents double shadowing).
    pub shadowed: Vec<u8>,
    /// Framebuffer width.
    pub width: u32,
    /// Framebuffer height.
    pub height: u32,
    /// Screen X origin in virtual Konami coordinates (e.g., `16`, `96`, `112`).
    pub origin_x: i32,
    /// Screen Y origin in virtual Konami coordinates (e.g., `16`).
    pub origin_y: i32,
}

impl KonamiSurface {
    /// Allocates a new rendering surface of `width x height` pixels with virtual origin `(origin_x, origin_y)`.
    #[must_use]
    pub fn new(width: u32, height: u32, origin_x: i32, origin_y: i32) -> Self {
        let len = (width as usize) * (height as usize);
        Self {
            fb: Framebuffer::new(width, height),
            prio: vec![0; len],
            shadowed: vec![0; len],
            width,
            height,
            origin_x,
            origin_y,
        }
    }

    /// Clears the surface to `bg_color` and resets priority/shadow buffers to `0`.
    pub fn clear(&mut self, bg_color: [u8; 4]) {
        self.fb.clear(bg_color);
        self.prio.fill(0);
        self.shadowed.fill(0);
    }

    /// Full clip rectangle in surface pixel coordinates.
    #[inline]
    #[must_use]
    pub const fn full_clip(&self) -> ClipRect {
        ClipRect::full(self.width, self.height)
    }

    /// Borrows the rendered framebuffer as a [`VideoFrame`].
    #[inline]
    #[must_use]
    pub fn as_video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.width, height: self.height, rgba: self.fb.rgba() }
    }

    /// Writes a tile pixel at surface coordinates `(x, y)` and updates priority with `(prio & mask) | val`.
    #[inline]
    pub fn put_tile_pixel(
        &mut self,
        x: usize,
        y: usize,
        rgba: [u8; 4],
        prio_val: u8,
        prio_mask: u8,
    ) {
        let idx = y * (self.width as usize) + x;
        let off = idx * 4;
        self.fb.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
        self.prio[idx] = (self.prio[idx] & prio_mask) | prio_val;
    }

    /// Writes a sprite pixel at surface coordinates `(x, y)` respecting MAME `prio_mask` semantics.
    ///
    /// If `prio_mask == 0`, draws unconditionally (painter's algorithm).
    /// Otherwise checks `((1u32 << (prio[idx] & 0x1F)) & prio_mask) == 0` and sets bit 5 (`0x20`? No: sets `prio[idx] = 0x1F` so `(1 << 31)` matches `GFX_PMASK_...` when `prio_mask` includes bit 31!).
    /// Specifically, MAME `pdrawgfx` tests `(1 << (p & 0x1F)) & prio_mask`: bit 31 (`0x8000_0000`)
    /// is always reserved for already-drawn sprites when `prio[idx] = 31`.
    #[inline]
    pub fn put_sprite_pixel(
        &mut self,
        x: usize,
        y: usize,
        rgba: [u8; 4],
        prio_mask: u32,
        mark_sprite_prio: bool,
    ) {
        let idx = y * (self.width as usize) + x;
        if mark_sprite_prio {
            let p = self.prio[idx];
            if p == 31 {
                return;
            }
            if ((1u32 << (p & 31)) & prio_mask) != 0 {
                self.prio[idx] = 31;
                return;
            }
            self.prio[idx] = 31;
        }
        let off = idx * 4;
        self.fb.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
    }

    /// Applies a shadow pixel at surface coordinates `(x, y)` respecting `prio_mask`.
    #[inline]
    pub fn put_shadow_pixel(
        &mut self,
        x: usize,
        y: usize,
        palette: &KonamiPalette,
        preset: usize,
        prio_mask: u32,
        check_prio: bool,
    ) {
        let idx = y * (self.width as usize) + x;
        if check_prio {
            let p = self.prio[idx];
            if p == 31 || ((1u32 << (p & 31)) & prio_mask) != 0 {
                return;
            }
        }
        if self.shadowed[idx] != 0 {
            return;
        }
        self.shadowed[idx] = 1;
        let off = idx * 4;
        let buf = self.fb.rgba_mut();
        let cur = [buf[off], buf[off + 1], buf[off + 2], 0xFF];
        let dimmed = palette.apply_shadow(cur, preset);
        buf[off..off + 4].copy_from_slice(&dimmed);
    }

    /// Blends an alpha sprite pixel at `(x, y)` respecting `prio_mask`.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn put_alpha_pixel(
        &mut self,
        x: usize,
        y: usize,
        rgba: [u8; 4],
        alpha: u8,
        additive: bool,
        prio_mask: u32,
        check_prio: bool,
    ) {
        let idx = y * (self.width as usize) + x;
        if check_prio {
            let p = self.prio[idx];
            if p == 31 {
                return;
            }
            if ((1u32 << (p & 31)) & prio_mask) != 0 {
                self.prio[idx] = 31;
                return;
            }
            self.prio[idx] = 31;
        }
        let off = idx * 4;
        let buf = self.fb.rgba_mut();
        let cur = [buf[off], buf[off + 1], buf[off + 2], 0xFF];
        let blended = alpha_blend(cur, rgba, alpha, additive);
        buf[off..off + 4].copy_from_slice(&blended);
    }
}

/// Decoded chunky graphics bank (`1` byte per pixel, row-major per tile/sprite).
#[derive(Clone, Debug)]
pub struct GfxBank {
    /// Width of one element in pixels (`8` or `16`).
    pub width: usize,
    /// Height of one element in pixels (`8` or `16`).
    pub height: usize,
    /// Number of decoded elements (`pixels.len() / (width * height)`).
    pub count: usize,
    /// Color depth granularity (number of pens per color bank: `16`, `32`, `64`, `128`, or `256`).
    pub granularity: usize,
    /// Flat chunky pixel buffer (`count * width * height`).
    pub pixels: Vec<u8>,
}

impl GfxBank {
    /// Returns the pixel slice for element `code` (wrapped safely by `count`).
    #[inline(always)]
    #[must_use]
    pub fn tile(&self, code: usize) -> &[u8] {
        if self.count == 0 {
            return &[];
        }
        let stride = self.width * self.height;
        let wrapped =
            if self.count.is_power_of_two() { code & (self.count - 1) } else { code % self.count };
        let idx = wrapped * stride;
        &self.pixels[idx..idx + stride]
    }

    /// Reads one bit at bit offset `bit_offset` in big-endian bit order (`bit 0 = MSB of byte 0`).
    #[inline]
    fn read_bit_msb(rom: &[u8], bit_offset: usize) -> u8 {
        let byte_idx = bit_offset >> 3;
        if byte_idx >= rom.len() {
            return 0;
        }
        let shift = 7 - (bit_offset & 7);
        (rom[byte_idx] >> shift) & 1
    }

    /// Generic MAME `gfx_layout`-compatible decoder (big-endian bit offsets, MSB-first planes).
    #[must_use]
    pub fn decode_layout(
        rom: &[u8],
        width: usize,
        height: usize,
        planes: &[usize],
        x_offsets: &[usize],
        y_offsets: &[usize],
        char_inc_bits: usize,
    ) -> Self {
        let bpp = planes.len();
        let granularity = 1usize << bpp;
        if rom.is_empty() || char_inc_bits == 0 {
            return Self { width, height, count: 0, granularity, pixels: Vec::new() };
        }
        let total_bits = rom.len() * 8;
        let count = total_bits / char_inc_bits;
        let stride = width * height;
        let mut pixels = vec![0u8; count * stride];

        for c in 0..count {
            let base = c * char_inc_bits;
            let dst_base = c * stride;
            for (y, &y_off) in y_offsets.iter().enumerate().take(height) {
                let row_off = base + y_off;
                let dst_row = dst_base + y * width;
                for (x, &x_off) in x_offsets.iter().enumerate().take(width) {
                    let pix_off = row_off + x_off;
                    let mut pen = 0u8;
                    for &p_off in planes {
                        pen = (pen << 1) | Self::read_bit_msb(rom, pix_off + p_off);
                    }
                    pixels[dst_row + x] = pen;
                }
            }
        }

        Self { width, height, count, granularity, pixels }
    }

    /// Decodes standard `K052109` 8x8 4bpp tile ROM (`planes = {24, 16, 8, 0}`, 32 bytes/tile).
    #[must_use]
    pub fn decode_k052109(rom: &[u8]) -> Self {
        let count = rom.len() / 32;
        let mut pixels = vec![0u8; count * 64];
        for c in 0..count {
            let src = &rom[c * 32..(c + 1) * 32];
            let dst = &mut pixels[c * 64..(c + 1) * 64];
            for y in 0..8 {
                let b0 = src[y * 4];
                let b1 = src[y * 4 + 1];
                let b2 = src[y * 4 + 2];
                let b3 = src[y * 4 + 3];
                for x in 0..8 {
                    let s = 7 - x;
                    let pen = (((b3 >> s) & 1) << 3)
                        | (((b2 >> s) & 1) << 2)
                        | (((b1 >> s) & 1) << 1)
                        | ((b0 >> s) & 1);
                    dst[y * 8 + x] = pen;
                }
            }
        }
        Self { width: 8, height: 8, count, granularity: 16, pixels }
    }

    /// Decodes `K052109` RAM-backed 8x8 4bpp packed nibbles (`gradius3`).
    #[must_use]
    pub fn decode_k052109_ram(ram: &[u8]) -> Self {
        let count = ram.len() / 32;
        let mut pixels = vec![0u8; count * 64];
        for c in 0..count {
            let src = &ram[c * 32..(c + 1) * 32];
            let dst = &mut pixels[c * 64..(c + 1) * 64];
            for i in 0..32 {
                dst[i * 2] = (src[i] >> 4) & 0x0F;
                dst[i * 2 + 1] = src[i] & 0x0F;
            }
        }
        Self { width: 8, height: 8, count, granularity: 16, pixels }
    }

    /// Decodes `K051960` / `K053244` 16x16 4bpp sprites (128 bytes/sprite).
    ///
    /// When `reverse_planes` is `false`, uses `K051960_PLANEORDER_BASE` (`{0, 8, 16, 24}`).
    /// When `reverse_planes` is `true`, uses `K051960_PLANEORDER_MIA` / `K053244` (`{24, 16, 8, 0}`).
    #[must_use]
    pub fn decode_k051960_or_244(rom: &[u8], reverse_planes: bool) -> Self {
        let count = rom.len() / 128;
        let mut pixels = vec![0u8; count * 256];
        for c in 0..count {
            let src = &rom[c * 128..(c + 1) * 128];
            let dst = &mut pixels[c * 256..(c + 1) * 256];
            for qy in 0..2 {
                for qx in 0..2 {
                    let q_off = (qy * 16 + qx * 8) * 4;
                    for y in 0..8 {
                        let row = q_off + y * 4;
                        let b0 = src[row];
                        let b1 = src[row + 1];
                        let b2 = src[row + 2];
                        let b3 = src[row + 3];
                        let dy = qy * 8 + y;
                        for x in 0..8 {
                            let s = 7 - x;
                            let pen = if reverse_planes {
                                (((b3 >> s) & 1) << 3)
                                    | (((b2 >> s) & 1) << 2)
                                    | (((b1 >> s) & 1) << 1)
                                    | ((b0 >> s) & 1)
                            } else {
                                (((b0 >> s) & 1) << 3)
                                    | (((b1 >> s) & 1) << 2)
                                    | (((b2 >> s) & 1) << 1)
                                    | ((b3 >> s) & 1)
                            };
                            dst[dy * 16 + qx * 8 + x] = pen;
                        }
                    }
                }
            }
        }
        Self { width: 16, height: 16, count, granularity: 16, pixels }
    }

    /// Decodes `K051960` Gradius III 16x16 4bpp layout.
    #[must_use]
    pub fn decode_k051960_gradius3(rom: &[u8]) -> Self {
        let planes = [0, 1, 2, 3];
        let x_off = [
            8,
            12,
            0,
            4,
            24,
            28,
            16,
            20,
            256 + 8,
            256 + 12,
            256,
            256 + 4,
            256 + 24,
            256 + 28,
            256 + 16,
            256 + 20,
        ];
        let y_off = [0, 32, 64, 96, 128, 160, 192, 224, 512, 544, 576, 608, 640, 672, 704, 736];
        Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 128 * 8)
    }

    /// Decodes `K053244` 6bpp sprites (`lethalen`).
    #[must_use]
    pub fn decode_k053244_6bpp(rom: &[u8]) -> Self {
        let half = rom.len() / 2;
        let half_bits = half * 8;
        let planes = [half_bits + 8, half_bits, 24, 16, 8, 0];
        let x_off = [0, 1, 2, 3, 4, 5, 6, 7, 256, 257, 258, 259, 260, 261, 262, 263];
        let y_off = [0, 32, 64, 96, 128, 160, 192, 224, 512, 544, 576, 608, 640, 672, 704, 736];
        let count = half / 128;
        let mut bank = Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 128 * 8);
        bank.count = count;
        bank.pixels.truncate(count * 256);
        bank
    }

    /// Decodes standard `K053247` 16x16 4bpp sprites (`planes = {0, 1, 2, 3}`, packed nibbles).
    #[must_use]
    pub fn decode_k053247_4bpp(rom: &[u8]) -> Self {
        let planes = [0, 1, 2, 3];
        let x_off = [0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60];
        let y_off = [0, 64, 128, 192, 256, 320, 384, 448, 512, 576, 640, 704, 768, 832, 896, 960];
        Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 128 * 8)
    }

    /// Decodes `K053247` / `K055673` 16x16 sprites per MAME `konami_decode_gfx` layout.
    #[must_use]
    pub fn decode_k055673(rom: &[u8], layout: K055673Layout) -> Self {
        match layout {
            K055673Layout::Normal4Bpp => {
                // Standard K053247 4bpp layout (simpsons, vendetta, xmen, moo, gijoe, xexex, dbz)
                // Byte-swapped 4bpp nibble layout: x_off = {2*4, 3*4, 0*4, 1*4, ...} or standard packed
                let planes = [0, 1, 2, 3];
                let x_off = [8, 12, 0, 4, 24, 28, 16, 20, 40, 44, 32, 36, 56, 60, 48, 52];
                let y_off =
                    [0, 64, 128, 192, 256, 320, 384, 448, 512, 576, 640, 704, 768, 832, 896, 960];
                Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 128 * 8)
            }
            K055673Layout::Gx5Bpp => {
                // Mystical Warriors / GX 5bpp planar (160 bytes/sprite)
                let planes = [32, 24, 16, 8, 0];
                let x_off = [0, 1, 2, 3, 4, 5, 6, 7, 40, 41, 42, 43, 44, 45, 46, 47];
                let mut y_off = [0usize; 16];
                for (i, slot) in y_off.iter_mut().enumerate() {
                    *slot = i * 80;
                }
                Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 160 * 8)
            }
            K055673Layout::Gx6Bpp => {
                // 6bpp planar (192 bytes/sprite)
                let planes = [40, 32, 24, 16, 8, 0];
                let x_off = [0, 1, 2, 3, 4, 5, 6, 7, 48, 49, 50, 51, 52, 53, 54, 55];
                let mut y_off = [0usize; 16];
                for (i, slot) in y_off.iter_mut().enumerate() {
                    *slot = i * 96;
                }
                Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 192 * 8)
            }
            K055673Layout::Rng4Bpp => {
                // 4bpp planar (128 bytes/sprite)
                let planes = [24, 16, 8, 0];
                let x_off = [0, 1, 2, 3, 4, 5, 6, 7, 32, 33, 34, 35, 36, 37, 38, 39];
                let mut y_off = [0usize; 16];
                for (i, slot) in y_off.iter_mut().enumerate() {
                    *slot = i * 64;
                }
                Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 128 * 8)
            }
            K055673Layout::Le28Bpp => {
                // 8bpp planar (256 bytes/sprite)
                let planes = [56, 48, 40, 32, 24, 16, 8, 0];
                let x_off = [0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71];
                let mut y_off = [0usize; 16];
                for (i, slot) in y_off.iter_mut().enumerate() {
                    *slot = i * 128;
                }
                Self::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 256 * 8)
            }
            K055673Layout::Linear4Bpp => Self::decode_k053247_4bpp(rom),
        }
    }

    /// Decodes `K056832` 8x8 tile ROM in any `K056832Bpp` format.
    #[must_use]
    pub fn decode_k056832(rom: &[u8], bpp: K056832Bpp) -> Self {
        match bpp {
            K056832Bpp::Bpp4 => {
                let planes = [0, 1, 2, 3];
                let x_off = [8, 12, 0, 4, 24, 28, 16, 20];
                let y_off = [0, 32, 64, 96, 128, 160, 192, 224];
                Self::decode_layout(rom, 8, 8, &planes, &x_off, &y_off, 32 * 8)
            }
            K056832Bpp::Bpp5 => {
                let planes = [32, 24, 8, 16, 0];
                let x_off = [0, 1, 2, 3, 4, 5, 6, 7];
                let y_off = [0, 40, 80, 120, 160, 200, 240, 280];
                Self::decode_layout(rom, 8, 8, &planes, &x_off, &y_off, 40 * 8)
            }
            K056832Bpp::Bpp6 => {
                let planes = [40, 32, 24, 8, 16, 0];
                let x_off = [0, 1, 2, 3, 4, 5, 6, 7];
                let y_off = [0, 48, 96, 144, 192, 240, 288, 336];
                Self::decode_layout(rom, 8, 8, &planes, &x_off, &y_off, 48 * 8)
            }
            K056832Bpp::Bpp8 => {
                let planes = [56, 24, 40, 8, 48, 16, 32, 0];
                let x_off = [0, 1, 2, 3, 4, 5, 6, 7];
                let y_off = [0, 64, 128, 192, 256, 320, 384, 448];
                Self::decode_layout(rom, 8, 8, &planes, &x_off, &y_off, 64 * 8)
            }
            K056832Bpp::Bpp8Le => {
                let half_bits = (rom.len() / 2) * 8;
                let planes = [half_bits, half_bits + 1, half_bits + 2, half_bits + 3, 0, 1, 2, 3];
                let x_off = [8, 12, 0, 4, 24, 28, 16, 20];
                let y_off = [0, 32, 64, 96, 128, 160, 192, 224];
                let count = (rom.len() / 2) / 32;
                let mut bank = Self::decode_layout(rom, 8, 8, &planes, &x_off, &y_off, 32 * 8);
                bank.count = count;
                bank.pixels.truncate(count * 64);
                bank
            }
        }
    }

    /// Decodes `K051316` 16x16 ROZ tile ROM (`4`, `7`, or `8` bpp).
    #[must_use]
    pub fn decode_k051316(rom: &[u8], bpp: u8) -> Self {
        match bpp {
            4 => {
                let count = rom.len() / 128;
                let mut pixels = vec![0u8; count * 256];
                for c in 0..count {
                    let src = &rom[c * 128..(c + 1) * 128];
                    let dst = &mut pixels[c * 256..(c + 1) * 256];
                    for i in 0..128 {
                        dst[i * 2] = (src[i] >> 4) & 0x0F;
                        dst[i * 2 + 1] = src[i] & 0x0F;
                    }
                }
                Self { width: 16, height: 16, count, granularity: 16, pixels }
            }
            7 => {
                let count = rom.len() / 256;
                let pixels = rom[..count * 256].iter().map(|&b| b & 0x7F).collect();
                Self { width: 16, height: 16, count, granularity: 128, pixels }
            }
            _ => {
                let count = rom.len() / 256;
                let pixels = rom[..count * 256].to_vec();
                Self { width: 16, height: 16, count, granularity: 256, pixels }
            }
        }
    }

    /// Decodes standard Konami 8x8 packed 4bpp tiles (`K007121`, `K007342`, `K005885`, 32 bytes/tile).
    #[must_use]
    pub fn decode_packed_4bpp_8x8(rom: &[u8]) -> Self {
        let count = rom.len() / 32;
        let mut pixels = vec![0u8; count * 64];
        for c in 0..count {
            let src = &rom[c * 32..(c + 1) * 32];
            let dst = &mut pixels[c * 64..(c + 1) * 64];
            for i in 0..32 {
                dst[i * 2] = (src[i] >> 4) & 0x0F;
                dst[i * 2 + 1] = src[i] & 0x0F;
            }
        }
        Self { width: 8, height: 8, count, granularity: 16, pixels }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn konami1_opcode_descrambling_matches_boundary_and_mask() {
        assert_eq!(konami1_decode(0x12, 0x7FFF, 0x8000), 0x12);
        assert_eq!(konami1_decode(0x00, 0x8000, 0x8000), 0x22);
        assert_eq!(konami1_decode(0x00, 0x8002, 0x8000), 0x82);
        assert_eq!(konami1_decode(0x00, 0x8008, 0x8000), 0x28);
        assert_eq!(konami1_decode(0x00, 0x800A, 0x8000), 0x88);
    }

    #[test]
    fn k007452_multiply_divide_and_div_by_zero_match_hardware() {
        let mut chip = K007452::new();
        chip.write(0, 17);
        chip.write(1, 23);
        let prod = u16::from_le_bytes([chip.read(0), chip.read(1)]);
        assert_eq!(prod, 391);

        // Dividend = 1000 (0x03E8), Divisor = 13 (0x000D) -> q = 76, r = 12
        chip.write(2, 0x00);
        chip.write(3, 13);
        chip.write(4, 0x03);
        chip.write(5, 0xE8);
        assert_eq!(u16::from_le_bytes([chip.read(4), chip.read(5)]), 76);
        assert_eq!(u16::from_le_bytes([chip.read(2), chip.read(3)]), 12);

        // Divide by zero yields 0xFFFF / 0x0000
        chip.write(2, 0);
        chip.write(3, 0);
        chip.write(4, 0x12);
        chip.write(5, 0x34);
        assert_eq!(u16::from_le_bytes([chip.read(4), chip.read(5)]), 0xFFFF);
        assert_eq!(u16::from_le_bytes([chip.read(2), chip.read(3)]), 0x0000);
    }

    #[test]
    fn k054000_hitbox_and_otg_delta_match_post_and_vendetta() {
        let mut chip = K054000::new();
        chip.write(0x06, 16);
        chip.write(0x07, 16);
        chip.write(0x0E, 16);
        chip.write(0x0F, 16);
        chip.write(0x01, 0);
        chip.write(0x02, 0);
        chip.write(0x03, 100);
        chip.write(0x04, 0);
        chip.write(0x09, 0);
        chip.write(0x0A, 0);
        chip.write(0x0B, 100);
        chip.write(0x0C, 0);
        chip.write(0x15, 0);
        chip.write(0x16, 0);
        chip.write(0x17, 120);
        chip.write(0x11, 0);
        chip.write(0x12, 0);
        chip.write(0x13, 120);
        assert_eq!(chip.read(0x18), 0, "overlapping boxes should collide");

        // Negative delta pushes A center left past overlap
        chip.write(0x04, 0xE0); // -32 -> acx = 68, |68 - 120| = 52 > 32
        assert_eq!(chip.read(0x18), 1, "separated boxes should not collide");
    }

    #[test]
    fn k053251_priority_and_palette_base_roundtrip_savestate() {
        let mut pri = K053251::new();
        pri.write(0, 0x3F);
        pri.write(2, 0x04);
        pri.write(9, 0x15); // CI0=1*32, CI1=1*32, CI2=1*32
        pri.write(10, 0x2B); // CI3=3*16=48, CI4=5*16=80
        assert_eq!(pri.get_priority(2), 0x04);
        assert_eq!(pri.get_palette_index(K053251::CI0), 32);
        assert_eq!(pri.get_palette_index(K053251::CI3), 48);
        assert_eq!(pri.get_palette_index(K053251::CI4), 80);

        let mut saver = StateIo::save();
        pri.state(&mut saver);
        let bytes = saver.into_bytes();

        let mut loaded = K053251::new();
        let mut loader = StateIo::load(bytes);
        loaded.state(&mut loader);
        assert_eq!(loaded.get_palette_index(K053251::CI3), 48);
        assert_eq!(loaded.get_palette_index(K053251::CI4), 80);
    }

    #[test]
    fn k054321_latches_and_volume_work_bidirectionally() {
        let mut comm = K054321::new();
        comm.reset();
        comm.main_write(0x00, 0x03);
        comm.main_write(0x02, 0);
        for _ in 0..40 {
            comm.main_write(0x03, 1);
        }
        assert_eq!(comm.stereo_gains_q8(), (256, 256));
        comm.main_write(0x06, 0xA5);
        comm.main_write(0x07, 0x5A);
        assert_eq!(comm.sound_read(0x02), 0xA5);
        assert_eq!(comm.sound_read(0x03), 0x5A);
        comm.sound_write(0x00, 0x3C);
        assert_eq!(comm.main_read(0x0A), 0x3C);
    }

    #[test]
    fn k052109_palette_and_k056832_roundtrip_savestate() {
        let mut pal = KonamiPalette::new(16, KonamiPalFormat::Xbgr555Be);
        pal.write_u16(1, 0x7FFF, 0xFFFF);
        assert_eq!(pal.get(1), [255, 255, 255, 255]);

        let mut k2109 = K052109::new();
        k2109.write(0x1D80, 0x21);
        k2109.write(0x1F00, 0x43);
        k2109.write(0x2000, 0x55);

        let mut k6832 = K056832::new(0x40000);
        k6832.word_w(0x19, 0x03, 0xFFFF);
        k6832.ram_word_w(0x10, 0xABCD, 0xFFFF);

        let mut saver = StateIo::save();
        pal.state(&mut saver);
        k2109.state(&mut saver);
        k6832.state(&mut saver);
        let bytes = saver.into_bytes();

        let mut pal2 = KonamiPalette::new(16, KonamiPalFormat::Xbgr555Be);
        let mut k2109_2 = K052109::new();
        let mut k6832_2 = K056832::new(0x40000);
        let mut loader = StateIo::load(bytes);
        pal2.state(&mut loader);
        k2109_2.state(&mut loader);
        k6832_2.state(&mut loader);

        assert_eq!(pal2.get(1), [255, 255, 255, 255]);
        assert_eq!(k2109_2.charrombank, [1, 2, 3, 4]);
        assert_eq!(k2109_2.ram[0x2000], 0x55);
        assert_eq!(k6832_2.ram_word_r(0x10), 0xABCD);
    }
}
