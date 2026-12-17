//! Shared Video System 68000 video ASICs, GFX decoders, `VS9209` I/O, and `K053936` ROZ.
//!
//! Hardware behavior is derived from audited MAME `mame0289` (`src/mame/vsystem/vsystem_spr.cpp`,
//! `vsystem_spr2.cpp`, `vs9209.cpp`, `vsystem_gga.cpp`, `pspikes.cpp`, `rpunch.cpp`, `f1gp.cpp`,
//! `crshrace.cpp`, `taotaido.cpp`, `welltris.cpp`, `inufuku.cpp`, and
//! `src/devices/video/k053936.cpp`, all `BSD-3-Clause`).

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

/// Serializes or deserializes a slice of `u16` values via `forge-state`.
pub fn state_u16_slice(io: &mut StateIo, data: &mut [u16]) {
    for w in data.iter_mut() {
        w.state(io);
    }
}

/// Converts a 5-bit color channel (`0..=31`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Color bitfield format used by Video System 16-bit palette RAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VsPalFormat {
    /// `xRRR_RRGG_GGGB_BBBB` (`pspikes`, `aerofgt`, `rpunch`, `f1gp`, `taotaido`, `welltris`).
    Xrgb555,
    /// `xGGG_GGBB_BBBR_RRRR` (`crshrace`, `inufuku`, `3on3dunk`).
    Xgbr555,
}

/// Decodes a 16-bit Video System palette word into `[R, G, B, 0xFF]`.
#[inline]
#[must_use]
pub const fn decode_vs_color(val: u16, fmt: VsPalFormat) -> [u8; 4] {
    match fmt {
        VsPalFormat::Xrgb555 => [pal5bit(val >> 10), pal5bit(val >> 5), pal5bit(val), 0xFF],
        VsPalFormat::Xgbr555 => [pal5bit(val), pal5bit(val >> 10), pal5bit(val >> 5), 0xFF],
    }
}

// ---------------------------------------------------------------------------
// GFX decoders
// ---------------------------------------------------------------------------

/// Decodes `gfx_8x8x4_packed_lsb` (32 bytes/tile -> 64 bytes/tile, low nibble first).
#[must_use]
pub fn decode_8x8_4bpp_lsb(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 32;
    let mut out = vec![0u8; tiles * 64];
    for (i, &b) in rom[..tiles * 32].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = (b >> 4) & 0x0F;
    }
    out
}

/// Decodes `gfx_8x8x4_packed_msb` (32 bytes/tile -> 64 bytes/tile, high nibble first).
#[must_use]
pub fn decode_8x8_4bpp_msb(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 32;
    let mut out = vec![0u8; tiles * 64];
    for (i, &b) in rom[..tiles * 32].iter().enumerate() {
        out[i * 2] = (b >> 4) & 0x0F;
        out[i * 2 + 1] = b & 0x0F;
    }
    out
}

/// Decodes `gfx_16x16x4_packed_lsb` (128 bytes/tile -> 256 bytes/tile, low nibble first).
#[must_use]
pub fn decode_16x16_4bpp_lsb(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for (i, &b) in rom[..tiles * 128].iter().enumerate() {
        out[i * 2] = b & 0x0F;
        out[i * 2 + 1] = (b >> 4) & 0x0F;
    }
    out
}

/// Decodes `gfx_16x16x4_packed_msb` (128 bytes/tile -> 256 bytes/tile, high nibble first).
#[must_use]
pub fn decode_16x16_4bpp_msb(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for (i, &b) in rom[..tiles * 128].iter().enumerate() {
        out[i * 2] = (b >> 4) & 0x0F;
        out[i * 2 + 1] = b & 0x0F;
    }
    out
}

/// Decodes a single 16x16 4bpp MSB tile from `src` (128 bytes) into `dst` (256 bytes).
#[inline]
pub fn decode_single_16x16_4bpp_msb(src: &[u8], dst: &mut [u8]) {
    for (i, &b) in src.iter().take(128).enumerate() {
        dst[i * 2] = (b >> 4) & 0x0F;
        dst[i * 2 + 1] = b & 0x0F;
    }
}

/// Decodes `gfx_16x16x4_planar` (`spikes91` sprites, 4 bitplanes split across 4 quarters,
/// plane 3 MSB, active-low pixels inverted to match the `pspikes` pen-15 transparency palette).
#[must_use]
pub fn decode_16x16_4bpp_planar_quarters(rom: &[u8]) -> Vec<u8> {
    let q = rom.len() / 4;
    let tiles = q / 32;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for y in 0..16 {
            for col_byte in 0..2 {
                let off = t * 32 + y * 2 + col_byte;
                let p0 = rom[off];
                let p1 = rom[q + off];
                let p2 = rom[2 * q + off];
                let p3 = rom[3 * q + off];
                let dst = t * 256 + y * 16 + col_byte * 8;
                for x in 0..8 {
                    let s = 7 - x;
                    out[dst + x] = ((((p3 >> s) & 1) << 3)
                        | (((p2 >> s) & 1) << 2)
                        | (((p1 >> s) & 1) << 1)
                        | ((p0 >> s) & 1))
                        ^ 0x0F;
                }
            }
        }
    }
    out
}

/// Decodes `pspikesb_charlayout` (8x8 4bpp across 4 ROM quarters).
#[must_use]
pub fn decode_pspikesb_8x8(rom: &[u8]) -> Vec<u8> {
    let q = rom.len() / 4;
    let tiles = q / 8;
    let mut out = vec![0u8; tiles * 64];
    for t in 0..tiles {
        for y in 0..8 {
            let off = t * 8 + y;
            let p0 = rom[off];
            let p1 = rom[q + off];
            let p2 = rom[2 * q + off];
            let p3 = rom[3 * q + off];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let s = 7 - x;
                out[dst + x] = (((p0 >> s) & 1) << 3)
                    | (((p1 >> s) & 1) << 2)
                    | (((p2 >> s) & 1) << 1)
                    | ((p3 >> s) & 1);
            }
        }
    }
    out
}

/// Decodes `pspikesb_spritelayout` (16x16 4bpp across 4 ROM quarters, left half at +0, right at +16,
/// plane 0 MSB, active-low pixels inverted to match pen-15 transparency).
#[must_use]
pub fn decode_pspikesb_16x16(rom: &[u8]) -> Vec<u8> {
    let q = rom.len() / 4;
    let tiles = q / 32;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for y in 0..16 {
            for half in 0..2 {
                let off = t * 32 + y + half * 16;
                let p0 = rom[off];
                let p1 = rom[q + off];
                let p2 = rom[2 * q + off];
                let p3 = rom[3 * q + off];
                let dst = t * 256 + y * 16 + half * 8;
                for x in 0..8 {
                    let s = 7 - x;
                    out[dst + x] = ((((p0 >> s) & 1) << 3)
                        | (((p1 >> s) & 1) << 2)
                        | (((p2 >> s) & 1) << 1)
                        | ((p3 >> s) & 1))
                        ^ 0x0F;
                }
            }
        }
    }
    out
}

/// Decodes `kickball_spritelayout` (16x16 4bpp across 4 quarters with pair-swapped X).
#[must_use]
pub fn decode_kickball_16x16(rom: &[u8]) -> Vec<u8> {
    const X_BITS: [usize; 16] = [6, 7, 4, 5, 2, 3, 0, 1, 14, 15, 12, 13, 10, 11, 8, 9];
    let q = rom.len() / 4;
    let tiles = q / 32;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for y in 0..16 {
            let row_off = t * 32 + y * 2;
            let dst = t * 256 + y * 16;
            for (x, &xb) in X_BITS.iter().enumerate() {
                let byte_idx = row_off + (xb >> 3);
                let bit_shift = 7 - (xb & 7);
                let p0 = (rom[byte_idx] >> bit_shift) & 1;
                let p1 = (rom[q + byte_idx] >> bit_shift) & 1;
                let p2 = (rom[2 * q + byte_idx] >> bit_shift) & 1;
                let p3 = (rom[3 * q + byte_idx] >> bit_shift) & 1;
                out[dst + x] = (p0 << 3) | (p1 << 2) | (p2 << 1) | p3;
            }
        }
    }
    out
}

/// Decodes `aerfboot_charlayout` (8x8 4bpp across 4 quarters, reversed bit order).
#[must_use]
pub fn decode_aerfboot_8x8(rom: &[u8], base_offset: usize) -> Vec<u8> {
    let q = rom.len() / 4;
    let tiles = rom.len() / 8 / 8; // RGN_FRAC(1, 8), 8 bytes per plane tile
    let mut out = vec![0u8; tiles * 64];
    for t in 0..tiles {
        for y in 0..8 {
            let off = base_offset + t * 8 + y;
            if off + 3 * q >= rom.len() {
                continue;
            }
            let p0 = rom[3 * q + off];
            let p1 = rom[2 * q + off];
            let p2 = rom[q + off];
            let p3 = rom[off];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                out[dst + x] = (((p0 >> x) & 1) << 3)
                    | (((p1 >> x) & 1) << 2)
                    | (((p2 >> x) & 1) << 1)
                    | ((p3 >> x) & 1);
            }
        }
    }
    out
}

/// Decodes `aerfboot_spritelayout` (16x16 4bpp split across two halves of the ROM).
#[must_use]
pub fn decode_aerfboot_16x16(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let tiles = half / 64;
    let mut out = vec![0u8; tiles * 256];
    let nibble = |base: usize, nib_idx: usize| -> u8 {
        let byte_idx = base + (nib_idx >> 1);
        let b = rom[byte_idx];
        if (nib_idx & 1) == 0 { (b >> 4) & 0x0F } else { b & 0x0F }
    };
    for t in 0..tiles {
        for y in 0..16 {
            let b0 = t * 64 + y * 4;
            let b1 = half + b0;
            let dst = t * 256 + y * 16;
            out[dst] = nibble(b0, 2);
            out[dst + 1] = nibble(b0, 3);
            out[dst + 2] = nibble(b1, 2);
            out[dst + 3] = nibble(b1, 3);
            out[dst + 4] = nibble(b0, 0);
            out[dst + 5] = nibble(b0, 1);
            out[dst + 6] = nibble(b1, 0);
            out[dst + 7] = nibble(b1, 1);
            out[dst + 8] = nibble(b0, 6);
            out[dst + 9] = nibble(b0, 7);
            out[dst + 10] = nibble(b1, 6);
            out[dst + 11] = nibble(b1, 7);
            out[dst + 12] = nibble(b0, 4);
            out[dst + 13] = nibble(b0, 5);
            out[dst + 14] = nibble(b1, 4);
            out[dst + 15] = nibble(b1, 5);
        }
    }
    out
}

/// Decodes `aerfboo2_charlayout` (8x8 4bpp split across two halves of the ROM).
#[must_use]
pub fn decode_aerfboo2_8x8(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let tiles = half / 16;
    let mut out = vec![0u8; tiles * 64];
    for t in 0..tiles {
        for y in 0..8 {
            let off = t * 16 + y * 2;
            let a0 = rom[off];
            let a1 = rom[off + 1];
            let b0 = rom[half + off];
            let b1 = rom[half + off + 1];
            let dst = t * 64 + y * 8;
            out[dst] = a0 & 0x0F;
            out[dst + 1] = (a0 >> 4) & 0x0F;
            out[dst + 2] = b0 & 0x0F;
            out[dst + 3] = (b0 >> 4) & 0x0F;
            out[dst + 4] = a1 & 0x0F;
            out[dst + 5] = (a1 >> 4) & 0x0F;
            out[dst + 6] = b1 & 0x0F;
            out[dst + 7] = (b1 >> 4) & 0x0F;
        }
    }
    out
}

/// Decodes `aerfboo2_spritelayout` (16x16 4bpp, 128 bytes/tile with reversed 8-nibble groups).
#[must_use]
pub fn decode_aerfboo2_16x16(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        for y in 0..16 {
            let row = t * 128 + y * 8;
            let dst = t * 256 + y * 16;
            for grp in 0..2 {
                let gbase = row + grp * 4;
                for i in 0..4 {
                    let b = rom[gbase + (3 - i)];
                    out[dst + grp * 8 + i * 2] = b & 0x0F;
                    out[dst + grp * 8 + i * 2 + 1] = (b >> 4) & 0x0F;
                }
            }
        }
    }
    out
}

/// Decodes `rpunch` 16x32 4bpp sprite layout (`splayout`, 256 bytes/tile -> 512 bytes/tile).
#[must_use]
pub fn decode_rpunch_16x32(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 256;
    let mut out = vec![0u8; tiles * 512];
    for t in 0..tiles {
        for y in 0..32 {
            let row = t * 256 + y * 8;
            let dst = t * 512 + y * 16;
            for grp in 0..4 {
                let b0 = rom[row + grp * 2];
                let b1 = rom[row + grp * 2 + 1];
                // MAME xoffset: STEP4(3*4,-4) => nibbles 3,2,1,0 inside each 16-bit pair.
                out[dst + grp * 4] = b1 & 0x0F;
                out[dst + grp * 4 + 1] = (b1 >> 4) & 0x0F;
                out[dst + grp * 4 + 2] = b0 & 0x0F;
                out[dst + grp * 4 + 3] = (b0 >> 4) & 0x0F;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// VS9209 8-port programmable I/O chip
// ---------------------------------------------------------------------------

/// Video System `VS9209` custom 8-port programmable I/O chip.
#[derive(Clone, Debug, Default)]
pub struct Vs9209 {
    /// Latched output register per port (`A..=H`).
    pub data_latch: [u8; 8],
    /// Direction register per port (`0` = input, `1` = output).
    pub data_dir: [u8; 8],
}

impl Vs9209 {
    /// Resets direction registers to all inputs while preserving latches.
    pub fn reset(&mut self) {
        self.data_dir = [0; 8];
    }

    /// Reads register `offset` (`0..=7` data ports `A..=H`).
    #[must_use]
    pub fn read(&self, offset: usize, inputs: [u8; 8]) -> u8 {
        let port = offset & 7;
        if (offset & 8) == 0 {
            let mut input_mask = !self.data_dir[port];
            if port == 7 {
                input_mask &= 0x0F;
            }
            (inputs[port] & input_mask) | (self.data_latch[port] & self.data_dir[port])
        } else {
            0xFF
        }
    }

    /// Writes register `offset` (`0..=7` output latch, `8..=15` direction register).
    pub fn write(&mut self, offset: usize, mut data: u8) {
        let port = offset & 7;
        if port == 7 {
            data &= 0x0F;
        }
        if (offset & 8) == 0 {
            self.data_latch[port] = data;
        } else {
            self.data_dir[port] = data;
        }
    }
}

impl Stateful for Vs9209 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VS09", 1, |io, _| {
            self.data_latch.state(io);
            self.data_dir.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// K053936 (PSAC2) ROZ tilemap controller (f1gp, f1gp2, crshrace)
// ---------------------------------------------------------------------------

/// Konami `K053936` (PSAC2) rotate/zoom address generator used on `f1gp`, `f1gp2`, `crshrace`.
#[derive(Clone, Debug, Default)]
pub struct K053936 {
    /// 16 control registers (`0..=15`).
    pub ctrl: [u16; 16],
    /// X screen offset applied to ROZ origin.
    pub offset_x: i32,
    /// Y screen offset applied to ROZ origin.
    pub offset_y: i32,
}

impl K053936 {
    /// Creates a new `K053936` with the board's fixed screen offsets.
    #[must_use]
    pub const fn new(offset_x: i32, offset_y: i32) -> Self {
        Self { ctrl: [0; 16], offset_x, offset_y }
    }

    /// Resets all control registers to zero.
    pub fn reset(&mut self) {
        self.ctrl = [0; 16];
    }

    /// Writes a 16-bit control register (`offset & 0x0F`) with byte mask.
    pub fn write_ctrl(&mut self, offset: usize, data: u16, mask: u16) {
        let reg = offset & 0x0F;
        self.ctrl[reg] = (self.ctrl[reg] & !mask) | (data & mask);
    }

    /// Renders a 64x64 16x16-tile ROZ plane onto the 512x256 indexed screen buffer.
    #[allow(clippy::too_many_arguments)]
    pub fn zoom_draw(
        &self,
        screen: &mut [u16],
        pri_buf: &mut [u8],
        vis_x: usize,
        vis_y: usize,
        vis_w: usize,
        vis_h: usize,
        vram: &[u16],
        gfx: &[u8],
        tile_mask: usize,
        tile_bank_add: usize,
        pal_base: u16,
        transpen: Option<u8>,
        pri_stamp: u8,
    ) {
        let num_tiles = gfx.len() / 256;
        if num_tiles == 0 {
            return;
        }
        let mut startx = i32::from(self.ctrl[0] as i16).wrapping_mul(256);
        let mut starty = i32::from(self.ctrl[1] as i16).wrapping_mul(256);
        let mut incyx = i32::from(self.ctrl[2] as i16);
        let mut incyy = i32::from(self.ctrl[3] as i16);
        let mut incxx = i32::from(self.ctrl[4] as i16);
        let mut incxy = i32::from(self.ctrl[5] as i16);

        if (self.ctrl[6] & 0x4000) != 0 {
            incyx = incyx.wrapping_mul(256);
            incyy = incyy.wrapping_mul(256);
        }
        if (self.ctrl[6] & 0x0040) != 0 {
            incxx = incxx.wrapping_mul(256);
            incxy = incxy.wrapping_mul(256);
        }

        startx = startx
            .wrapping_sub(self.offset_y.wrapping_mul(incyx))
            .wrapping_sub(self.offset_x.wrapping_mul(incxx));
        starty = starty
            .wrapping_sub(self.offset_y.wrapping_mul(incyy))
            .wrapping_sub(self.offset_x.wrapping_mul(incxy));

        let sx0 = startx.wrapping_shl(5);
        let sy0 = starty.wrapping_shl(5);
        let dxx = incxx.wrapping_shl(5);
        let dxy = incxy.wrapping_shl(5);
        let dyx = incyx.wrapping_shl(5);
        let dyy = incyy.wrapping_shl(5);

        let y_end = (vis_y + vis_h).min(256);
        let x_end = (vis_x + vis_w).min(512);

        for sy in vis_y..y_end {
            let row_x = sx0.wrapping_add((sy as i32).wrapping_mul(dyx));
            let row_y = sy0.wrapping_add((sy as i32).wrapping_mul(dyy));
            let row_dst = sy * 512;
            let mut cx = row_x.wrapping_add((vis_x as i32).wrapping_mul(dxx));
            let mut cy = row_y.wrapping_add((vis_x as i32).wrapping_mul(dxy));
            for sx in vis_x..x_end {
                let px = ((cx >> 16) & 0x3FF) as usize;
                let py = ((cy >> 16) & 0x3FF) as usize;
                let tx = px >> 4;
                let ty = py >> 4;
                let entry = vram[(ty << 6) | tx];
                let code = ((usize::from(entry) & tile_mask) + tile_bank_add) % num_tiles;
                let pen = gfx[code * 256 + ((py & 15) << 4) + (px & 15)];
                if transpen.is_none_or(|tp| pen != tp) {
                    let color = (entry >> 12) & 0x0F;
                    screen[row_dst + sx] = pal_base + (color << 4) + u16::from(pen);
                    pri_buf[row_dst + sx] = 1u8 << pri_stamp;
                }
                cx = cx.wrapping_add(dxx);
                cy = cy.wrapping_add(dxy);
            }
        }
    }
}

impl Stateful for K053936 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"K936", 1, |io, _| {
            state_u16_slice(io, &mut self.ctrl);
        });
    }
}

// ---------------------------------------------------------------------------
// Zoomed 16x16 sprite blitter + VS9108 / VS8904 sprite engines
// ---------------------------------------------------------------------------

/// Blits one zoomed 16x16 4bpp sprite tile onto the 512x256 indexed screen buffer.
///
/// When `pri_mask` is `Some(mask)`, pixels are drawn only when `(pri_buf[p] & (mask | 0x80)) == 0`,
/// and drawn pixels stamp `0x80` into `pri_buf` (front-to-back MAME `pdrawgfx` semantics).
#[allow(clippy::too_many_arguments)]
pub fn blit_16x16_zoom(
    screen: &mut [u16],
    pri_buf: &mut [u8],
    gfx: &[u8],
    tile_idx: usize,
    pal_offset: u16,
    flipx: bool,
    flipy: bool,
    sx: i32,
    sy: i32,
    zx: u32,
    zy: u32,
    transpen: u8,
    pri_mask: Option<u8>,
) {
    let num_tiles = gfx.len() / 256;
    if num_tiles == 0 || zx == 0 || zy == 0 {
        return;
    }
    let tile_base = (tile_idx % num_tiles) * 256;
    let dst_w = ((16 * zx) >> 16) as i32;
    let dst_h = ((16 * zy) >> 16) as i32;
    if dst_w <= 0 || dst_h <= 0 {
        return;
    }
    // Quick screen-bounds reject (512x256 backing buffer).
    if sx + dst_w <= 0 || sx >= 512 || sy + dst_h <= 0 || sy >= 256 {
        return;
    }

    let step_x = (16u32 << 16) / (dst_w as u32);
    let step_y = (16u32 << 16) / (dst_h as u32);

    let y0 = (-sy).max(0);
    let y1 = (256 - sy).min(dst_h);
    let x0 = (-sx).max(0);
    let x1 = (512 - sx).min(dst_w);

    for dy in y0..y1 {
        let mut src_y = ((dy as u32 * step_y) >> 16) as usize;
        if src_y >= 16 {
            src_y = 15;
        }
        if flipy {
            src_y = 15 - src_y;
        }
        let row_src = tile_base + src_y * 16;
        let row_dst = ((sy + dy) as usize) * 512;

        for dx in x0..x1 {
            let mut src_x = ((dx as u32 * step_x) >> 16) as usize;
            if src_x >= 16 {
                src_x = 15;
            }
            if flipx {
                src_x = 15 - src_x;
            }
            let pen = gfx[row_src + src_x];
            if pen == transpen {
                continue;
            }
            let idx = row_dst + (sx + dx) as usize;
            if let Some(mask) = pri_mask {
                let p = pri_buf[idx];
                if (p & (mask | 0x80)) == 0 {
                    screen[idx] = pal_offset + u16::from(pen);
                }
                pri_buf[idx] = p | 0x80;
            } else {
                screen[idx] = pal_offset + u16::from(pen);
            }
        }
    }
}

/// Blits a non-zoomed 16x16 or 16x32 4bpp sprite tile onto the 512x256 indexed screen buffer.
#[allow(clippy::too_many_arguments)]
pub fn blit_tile_4bpp(
    screen: &mut [u16],
    pri_buf: &mut [u8],
    gfx: &[u8],
    tile_w: usize,
    tile_h: usize,
    tile_idx: usize,
    pal_offset: u16,
    flipx: bool,
    flipy: bool,
    sx: i32,
    sy: i32,
    transpen: u8,
    pri_mask: Option<u8>,
) {
    let tile_bytes = tile_w * tile_h;
    let num_tiles = gfx.len() / tile_bytes;
    if num_tiles == 0 {
        return;
    }
    let w = tile_w as i32;
    let h = tile_h as i32;
    if sx + w <= 0 || sx >= 512 || sy + h <= 0 || sy >= 256 {
        return;
    }
    let tile_base = (tile_idx % num_tiles) * tile_bytes;
    let y0 = (-sy).max(0);
    let y1 = (256 - sy).min(h);
    let x0 = (-sx).max(0);
    let x1 = (512 - sx).min(w);

    for dy in y0..y1 {
        let src_y = if flipy { tile_h - 1 - dy as usize } else { dy as usize };
        let row_src = tile_base + src_y * tile_w;
        let row_dst = ((sy + dy) as usize) * 512;
        for dx in x0..x1 {
            let src_x = if flipx { tile_w - 1 - dx as usize } else { dx as usize };
            let pen = gfx[row_src + src_x];
            if pen == transpen {
                continue;
            }
            let idx = row_dst + (sx + dx) as usize;
            if let Some(mask) = pri_mask {
                let p = pri_buf[idx];
                if (p & (mask | 0x80)) == 0 {
                    screen[idx] = pal_offset + u16::from(pen);
                }
                pri_buf[idx] = p | 0x80;
            } else {
                screen[idx] = pal_offset + u16::from(pen);
            }
        }
    }
}

/// Configuration for rendering `VSYSTEM_SPR` (`VS9108` / Fujitsu `CG10103`).
#[derive(Clone, Copy)]
pub struct VsSprConfig {
    /// Horizontal offset added to sprite `ox`.
    pub xoffs: i32,
    /// Vertical offset added to sprite `oy`.
    pub yoffs: i32,
    /// Mask applied to 6-bit sprite color index (typically `0x3F`).
    pub pal_mask: u16,
    /// Base palette index added to `color * 16`.
    pub pal_base_entry: u16,
    /// Transparent pen (`15` for all 4bpp sprites).
    pub transpen: u8,
    /// Whether `pri_cb` is active (enables reverse-order front-to-back priority drawing).
    pub use_priority: bool,
}

/// Renders Video System `VS9108` / `CG10103` sprites (`aerofgt`, `crshrace`, `f1gp2`, `taotaido`, `inufuku`).
#[allow(clippy::too_many_arguments)]
pub fn draw_vsystem_spr<FTile, FPri>(
    screen: &mut [u16],
    pri_buf: &mut [u8],
    spriteram: &[u16],
    gfx: &[u8],
    cfg: VsSprConfig,
    tile_cb: FTile,
    pri_cb: FPri,
) where
    FTile: Fn(u32) -> usize,
    FPri: Fn(u16) -> u8,
{
    let list_len = spriteram.len() / 8;
    let mut end = 0usize;
    while end < list_len {
        if (spriteram[end] & 0x4000) != 0 {
            break;
        }
        end += 1;
    }

    let count = end;
    for step in 0..count {
        let offs = if cfg.use_priority { end - 1 - step } else { step };
        let entry = spriteram[offs];
        if (entry & 0x8000) != 0 {
            continue;
        }
        let attr_start = 4 * usize::from(entry & 0x03FF);
        if attr_start + 3 >= spriteram.len() {
            continue;
        }

        let w0 = spriteram[attr_start];
        let w1 = spriteram[attr_start + 1];
        let w2 = spriteram[attr_start + 2];
        let w3 = spriteram[attr_start + 3];

        let oy = i32::from(w0 & 0x01FF) + cfg.yoffs;
        let ysize = i32::from((w0 >> 9) & 0x07);
        let zoomy = 32 - i32::from((w0 >> 12) & 0x0F);

        let ox = i32::from(w1 & 0x01FF) + cfg.xoffs;
        let xsize = i32::from((w1 >> 9) & 0x07);
        let zoomx = 32 - i32::from((w1 >> 12) & 0x0F);

        let flipx = (w2 & 0x4000) != 0;
        let flipy = (w2 & 0x8000) != 0;
        let raw_color = (w2 >> 8) & 0x3F;
        let pri_mask = if cfg.use_priority { Some(pri_cb(raw_color)) } else { None };
        let color = raw_color & cfg.pal_mask;
        let pal_offset = cfg.pal_base_entry + (color << 4);
        let mut map = ((u32::from(w2 & 0x0001)) << 16) | u32::from(w3);

        let zx = (zoomx as u32) << 11;
        let zy = (zoomy as u32) << 11;

        for yi in 0..=ysize {
            let ycnt = if flipy { ysize - yi } else { yi };
            let yoffs = oy + (ycnt * zoomy) / 2;
            for xi in 0..=xsize {
                let xcnt = if flipx { xsize - xi } else { xi };
                let xoffs = ox + (xcnt * zoomx) / 2;
                let tile = tile_cb(map);
                map = map.wrapping_add(1);

                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    tile,
                    pal_offset,
                    flipx,
                    flipy,
                    xoffs,
                    yoffs,
                    zx,
                    zy,
                    cfg.transpen,
                    pri_mask,
                );
                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    tile,
                    pal_offset,
                    flipx,
                    flipy,
                    xoffs - 512,
                    yoffs,
                    zx,
                    zy,
                    cfg.transpen,
                    pri_mask,
                );
                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    tile,
                    pal_offset,
                    flipx,
                    flipy,
                    xoffs,
                    yoffs - 512,
                    zx,
                    zy,
                    cfg.transpen,
                    pri_mask,
                );
                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    tile,
                    pal_offset,
                    flipx,
                    flipy,
                    xoffs - 512,
                    yoffs - 512,
                    zx,
                    zy,
                    cfg.transpen,
                    pri_mask,
                );
            }
        }
    }
}

/// Configuration for rendering `VSYSTEM_SPR2` (`VS8904` / `VS8905`).
#[derive(Clone, Copy)]
pub struct VsSpr2Config {
    /// Horizontal offset added to sprite `ox`.
    pub xoffs: i32,
    /// Vertical offset added to sprite `oy`.
    pub yoffs: i32,
    /// Base palette entry (in 16-color palette entries, i.e. `gfx` color base).
    pub pal_base_entry: u16,
    /// Priority mode matching MAME `vsystem_spr2_device::m_pritype` (`-1`, `0`, `1`, `2`, `3`).
    pub pritype: i8,
}

/// Renders Video System `VS8904`/`VS8905` sprites (`pspikes`, `spinlbrk`, `karatblz`, `turbofrc`, `aerofgtb`, `f1gp`, `welltris`).
#[allow(clippy::too_many_arguments)]
pub fn draw_vsystem_spr2<FTile>(
    screen: &mut [u16],
    pri_buf: &mut [u8],
    spriteram: &[u16],
    gfx: &[u8],
    cfg: VsSpr2Config,
    sprite_pal_bank: u16,
    pri_param: u8,
    flip_screen: bool,
    tile_cb: FTile,
) where
    FTile: Fn(u32) -> usize,
{
    if spriteram.len() < 0x200 {
        return;
    }
    let first = (4 * usize::from(spriteram[0x1FE])) & 0x1FF;
    let first = first.min(0x200 - 4);
    let use_pdraw = matches!(cfg.pritype, 0..=2);

    let mut attr_start: i32 = if use_pdraw { 0x200 - 8 } else { first as i32 };
    let end: i32 = if use_pdraw { first as i32 - 4 } else { 0x200 - 4 };
    let inc: i32 = if use_pdraw { -4 } else { 4 };

    while attr_start != end {
        let base = attr_start as usize;
        attr_start += inc;
        if base + 3 >= spriteram.len() {
            continue;
        }
        let w0 = spriteram[base];
        let w1 = spriteram[base + 1];
        let w2 = spriteram[base + 2];
        let w3 = spriteram[base + 3];

        // Sprite disabled when bit 7 of word 2 is 0.
        if (w2 & 0x0080) == 0 {
            continue;
        }

        let pri = ((w2 & 0x0010) >> 4) as u8;
        if matches!(cfg.pritype, 0 | 1 | 3) && pri != pri_param {
            continue;
        }

        let pri_mask = match cfg.pritype {
            0 => Some(if pri != 0 { 0 } else { 2 }),
            1 => Some(if pri != 0 { 2 } else { 0 }),
            2 => Some(pri_param),
            _ => None,
        };

        let mut oy = i32::from(w0 & 0x01FF) + cfg.yoffs;
        let zoomy = 32 - i32::from((w0 >> 12) & 0x0F);
        let mut ox = i32::from(w1 & 0x01FF) + cfg.xoffs;
        let zoomx = 32 - i32::from((w1 >> 12) & 0x0F);

        let xsize = i32::from((w2 >> 8) & 0x07);
        let flipx_raw = (w2 & 0x0800) != 0;
        let ysize = i32::from((w2 >> 12) & 0x07);
        let flipy_raw = (w2 & 0x8000) != 0;
        let color = (w2 & 0x000F) + 16 * sprite_pal_bank;
        let pal_offset = cfg.pal_base_entry + (color << 4);
        let mut map = u32::from(w3);

        let mut fx = flipx_raw;
        let mut fy = flipy_raw;
        if flip_screen {
            ox = 308 - ox;
            oy = 208 - oy;
            fx = !fx;
            fy = !fy;
        }

        let zx = (zoomx as u32) << 11;
        let zy = (zoomy as u32) << 11;

        for y in 0..=ysize {
            let cy = if flipy_raw { ysize - y } else { y };
            let sy = ((oy + (zoomy * if flip_screen { -cy } else { cy }) / 2 + 16) & 0x1FF) - 16;
            for x in 0..=xsize {
                let cx = if flipx_raw { xsize - x } else { x };
                let sx =
                    ((ox + (zoomx * if flip_screen { -cx } else { cx }) / 2 + 16) & 0x1FF) - 16;
                let tile = tile_cb(map);
                map = map.wrapping_add(1);

                blit_16x16_zoom(
                    screen, pri_buf, gfx, tile, pal_offset, fx, fy, sx, sy, zx, zy, 15, pri_mask,
                );
                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    tile,
                    pal_offset,
                    fx,
                    fy,
                    sx - 512,
                    sy,
                    zx,
                    zy,
                    15,
                    pri_mask,
                );
                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    tile,
                    pal_offset,
                    fx,
                    fy,
                    sx,
                    sy - 512,
                    zx,
                    zy,
                    15,
                    pri_mask,
                );
                blit_16x16_zoom(
                    screen,
                    pri_buf,
                    gfx,
                    tile,
                    pal_offset,
                    fx,
                    fy,
                    sx - 512,
                    sy - 512,
                    zx,
                    zy,
                    15,
                    pri_mask,
                );
            }
            map = map.wrapping_add(match xsize {
                2 | 6 => 1,
                4 => 3,
                5 => 2,
                _ => 0,
            });
        }
    }
}

/// Blits the visible window `(vis_x, vis_y, width, height)` from a 512x256 indexed buffer
/// into an RGBA8888 [`Framebuffer`].
pub fn blit_visarea_to_fb(
    fb: &mut Framebuffer,
    screen: &[u16],
    palette_rgba: &[[u8; 4]],
    vis_x: usize,
    vis_y: usize,
) {
    let w = fb.width() as usize;
    let h = fb.height() as usize;
    let pal_mask = palette_rgba.len().saturating_sub(1);
    let dst = fb.rgba_mut();
    for y in 0..h {
        let src_row = ((vis_y + y) & 0xFF) * 512;
        let dst_row = y * w * 4;
        for x in 0..w {
            let pen = usize::from(screen[src_row + ((vis_x + x) & 0x1FF)]) & pal_mask;
            let c = palette_rgba[pen];
            let p = dst_row + x * 4;
            dst[p] = c[0];
            dst[p + 1] = c[1];
            dst[p + 2] = c[2];
            dst[p + 3] = c[3];
        }
    }
}
