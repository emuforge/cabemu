//! Shared Data East graphics decoding, palette conversion, blending, and cabinet input helpers.
//!
//! Palette resistor weights are derived from audited MAME `mame0289` (`BSD-3-Clause`): `decrmc3.cpp`.

use cab_sched::{Framebuffer, Palette};
use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput, VideoFrame};

/// RGBA8888 framebuffer paired with a MAME-compatible bitmask priority buffer (`u8` per pixel).
#[derive(Clone, Debug)]
pub struct DecoScreen {
    /// Underlying RGBA8888 framebuffer.
    pub fb: Framebuffer,
    /// Per-pixel bitmask priority map (`width * height`).
    pub pri: Vec<u8>,
}

impl DecoScreen {
    /// Allocates a new screen of `width x height` pixels.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let count = (width as usize) * (height as usize);
        Self { fb: Framebuffer::new(width, height), pri: vec![0; count] }
    }

    /// Screen width in pixels.
    #[inline]
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.fb.width()
    }

    /// Screen height in pixels.
    #[inline]
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.fb.height()
    }

    /// Clears the framebuffer to `color` and resets all priority bits to `0`.
    pub fn clear(&mut self, color: [u8; 4]) {
        self.fb.clear(color);
        self.pri.fill(0);
    }

    /// Reads the RGBA8888 pixel at `(x, y)`.
    #[inline]
    #[must_use]
    pub fn pixel_at(&self, x: u32, y: u32) -> [u8; 4] {
        let idx = ((y as usize) * (self.fb.width() as usize) + (x as usize)) * 4;
        let rgba = self.fb.rgba();
        [rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3]]
    }

    /// Writes the RGBA8888 pixel at `(x, y)` without modifying priority.
    #[inline]
    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 4]) {
        let idx = ((y as usize) * (self.fb.width() as usize) + (x as usize)) * 4;
        let rgba = self.fb.rgba_mut();
        rgba[idx..idx + 4].copy_from_slice(&color);
    }

    /// Reads the priority byte at `(x, y)`.
    #[inline]
    #[must_use]
    pub fn priority_at(&self, x: u32, y: u32) -> u8 {
        self.pri[(y as usize) * (self.fb.width() as usize) + (x as usize)]
    }

    /// Writes pixel `(x, y)` and updates `pri = (pri & pmask) | priority`.
    #[inline]
    pub fn set_pixel_with_prio(&mut self, x: u32, y: u32, color: [u8; 4], priority: u8, pmask: u8) {
        let pidx = (y as usize) * (self.fb.width() as usize) + (x as usize);
        self.pri[pidx] = (self.pri[pidx] & pmask) | priority;
        let off = pidx * 4;
        self.fb.rgba_mut()[off..off + 4].copy_from_slice(&color);
    }

    /// Borrows this screen as a [`VideoFrame`].
    #[inline]
    #[must_use]
    pub fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }
}

/// Decoded 8-bit indexed tile sheet (one byte per pixel, row-major within each tile).
#[derive(Clone, Debug, Default)]
pub struct DecodedGfx {
    /// Width of each tile in pixels (typically 8 or 16).
    pub width: usize,
    /// Height of each tile in pixels (typically 8 or 16).
    pub height: usize,
    /// Total number of decoded tiles.
    pub count: usize,
    /// Flat pixel buffer (`count * width * height` bytes).
    pub pixels: Vec<u8>,
}

impl DecodedGfx {
    /// Decodes planar ROM bytes into indexed tiles using a MAME-equivalent layout description.
    ///
    /// - `plane_offsets`: bit offsets from the start of the ROM (or char) for each bitplane,
    ///   MSB plane first (index 0 = highest bit `1 << (planes - 1)`).
    /// - `x_offsets`: bit offsets for each pixel column `0..width`.
    /// - `y_offsets`: bit offsets for each pixel row `0..height`.
    /// - `char_inc`: bit increment between consecutive tiles.
    #[must_use]
    pub fn decode_layout(
        rom: &[u8],
        width: usize,
        height: usize,
        plane_offsets: &[usize],
        x_offsets: &[usize],
        y_offsets: &[usize],
        char_inc: usize,
    ) -> Self {
        if rom.is_empty() || char_inc == 0 || plane_offsets.is_empty() {
            return Self { width, height, count: 0, pixels: Vec::new() };
        }
        let total_bits = rom.len() * 8;
        let max_plane = plane_offsets.iter().copied().max().unwrap_or(0);
        // Compute tile count matching MAME's RGN_FRAC convention:
        // if planes live in equal fractions of ROM (max_plane >= char_inc), count = region_per_plane / char_inc.
        let count = if max_plane >= char_inc {
            let planes = plane_offsets.len();
            // Find smallest nonzero plane_offset or deduce fraction
            let mut min_nonzero = total_bits;
            for &po in plane_offsets {
                if po > 0 && po < min_nonzero {
                    min_nonzero = po;
                }
            }
            if min_nonzero < total_bits && total_bits.is_multiple_of(min_nonzero) {
                min_nonzero / char_inc
            } else {
                (total_bits / planes) / char_inc
            }
        } else {
            total_bits / char_inc
        };

        let tile_pixels = width * height;
        let mut pixels = vec![0u8; count * tile_pixels];
        let planes = plane_offsets.len();

        for tile in 0..count {
            let tile_base = tile * char_inc;
            let dst_base = tile * tile_pixels;
            for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
                let row_dst = dst_base + y * width;
                for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                    let mut pix = 0u8;
                    for (p, &poff) in plane_offsets.iter().enumerate() {
                        let bit_pos = tile_base + poff + yoff + xoff;
                        let byte_idx = bit_pos >> 3;
                        if byte_idx < rom.len() {
                            let shift = 7 - (bit_pos & 7);
                            let bit = (rom[byte_idx] >> shift) & 1;
                            pix |= bit << (planes - 1 - p);
                        }
                    }
                    pixels[row_dst + x] = pix;
                }
            }
        }

        Self { width, height, count, pixels }
    }

    /// Standard Data East 8x8 4bpp tile layout (4 quarter-ROM bitplanes, 8 bytes per plane per tile).
    #[must_use]
    pub fn decode_deco_8x8_4bpp(rom: &[u8]) -> Self {
        let q = (rom.len() * 8) / 4;
        let planes = [3 * q, 2 * q, q, 0];
        let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
        let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
        Self::decode_layout(rom, 8, 8, &planes, &xoff, &yoff, 8 * 8)
    }

    /// Standard Data East 16x16 4bpp tile/sprite layout (4 quarter-ROM bitplanes, 32 bytes per plane per tile).
    #[must_use]
    pub fn decode_deco_16x16_4bpp(rom: &[u8]) -> Self {
        let q = (rom.len() * 8) / 4;
        let planes = [3 * q, 2 * q, q, 0];
        let xoff = [
            16 * 8,
            16 * 8 + 1,
            16 * 8 + 2,
            16 * 8 + 3,
            16 * 8 + 4,
            16 * 8 + 5,
            16 * 8 + 6,
            16 * 8 + 7,
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
        ];
        let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
        Self::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 32 * 8)
    }

    /// Data East 8x8 4bpp interleaved 2-half layout (`DECO16` / `deco_tile_8x8_layout`:
    /// plane 0/1 in first half, plane 2/3 in second half, nibbles interleaved per byte).
    #[must_use]
    pub fn decode_deco16_8x8_4bpp(rom: &[u8]) -> Self {
        let half = (rom.len() * 8) / 2;
        let planes = [half + 4, half, 4, 0];
        let xoff = [0, 1, 2, 3, 8, 9, 10, 11];
        let yoff = [0, 16, 32, 48, 64, 80, 96, 112];
        Self::decode_layout(rom, 8, 8, &planes, &xoff, &yoff, 16 * 8)
    }

    /// Data East 16x16 4bpp interleaved 2-half layout (`DECO16` / `deco_tile_16x16_layout`).
    #[must_use]
    pub fn decode_deco16_16x16_4bpp(rom: &[u8]) -> Self {
        let half = (rom.len() * 8) / 2;
        let planes = [half + 4, half, 4, 0];
        let xoff = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
        let yoff = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
        Self::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 64 * 8)
    }

    /// Data East 16x16 4bpp single-region packed layout (`tumbleb`, `cninja` sprites, etc.:
    /// planes `[24, 16, 8, 0]` across 32-bit words).
    #[must_use]
    pub fn decode_deco_16x16_4bpp_packed(rom: &[u8]) -> Self {
        let planes = [24, 16, 8, 0];
        let xoff = [0, 1, 2, 3, 4, 5, 6, 7, 512, 513, 514, 515, 516, 517, 518, 519];
        let yoff = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
        Self::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 128 * 8)
    }

    /// Data East 8x8 4bpp single-region packed layout (`planes = [24, 16, 8, 0]`).
    #[must_use]
    pub fn decode_deco_8x8_4bpp_packed(rom: &[u8]) -> Self {
        let planes = [24, 16, 8, 0];
        let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
        let yoff = [0, 32, 64, 96, 128, 160, 192, 224];
        Self::decode_layout(rom, 8, 8, &planes, &xoff, &yoff, 32 * 8)
    }

    /// Returns the flat pixel slice for `tile_index` (wrapped modulo `count`).
    #[inline]
    #[must_use]
    pub fn tile(&self, tile_index: usize) -> &[u8] {
        let count = self.count;
        if count == 0 {
            return &[];
        }
        let idx =
            if count.is_power_of_two() { tile_index & (count - 1) } else { tile_index % count };
        let stride = self.width * self.height;
        let start = idx * stride;
        &self.pixels[start..start + stride]
    }
}

/// Converts a 4-bit channel value using Data East RM-C3 resistor weighting
/// (220 ohm MSB, 470 ohm, 1 kohm, 2.2 kohm LSB).
#[inline]
#[must_use]
pub const fn deco_rmc3_channel(v: u8) -> u8 {
    let b0 = if (v & 1) != 0 { 0x0E } else { 0 };
    let b1 = if (v & 2) != 0 { 0x1F } else { 0 };
    let b2 = if (v & 4) != 0 { 0x43 } else { 0 };
    let b3 = if (v & 8) != 0 { 0x8F } else { 0 };
    b0 + b1 + b2 + b3
}

/// Converts a 12-bit DECO RM-C3 color (`bits 0..3 = R`, `4..7 = G`, `8..11 = B`) to RGBA8888.
#[inline]
#[must_use]
pub const fn deco_rmc3_rgba(raw: u16) -> [u8; 4] {
    let r = deco_rmc3_channel((raw & 0xF) as u8);
    let g = deco_rmc3_channel(((raw >> 4) & 0xF) as u8);
    let b = deco_rmc3_channel(((raw >> 8) & 0xF) as u8);
    [r, g, b, 0xFF]
}

/// Initializes a [`Palette`] from a Data East RM-C3 color PROM (two halves: RG in low half, B in high half).
pub fn init_rmc3_palette_from_prom(palette: &mut Palette, prom: &[u8]) {
    let entries = palette.len().min(prom.len() / 2);
    for i in 0..entries {
        let r = deco_rmc3_channel(prom[i] & 0xF);
        let g = deco_rmc3_channel((prom[i] >> 4) & 0xF);
        let b = deco_rmc3_channel(prom[i + entries] & 0xF);
        palette.set_rgb(i, r, g, b);
    }
}

/// Converts a DECO16 24-bit xBGR888 palette entry (`lo = GG_RR`, `hi = 00_BB`) to RGBA8888.
#[inline]
#[must_use]
pub const fn deco_xbgr888_rgba(lo: u16, hi: u16) -> [u8; 4] {
    let r = (lo & 0xFF) as u8;
    let g = (lo >> 8) as u8;
    let b = (hi & 0xFF) as u8;
    [r, g, b, 0xFF]
}

/// Converts a 32-bit `0x00BBGGRR` value to RGBA8888.
#[inline]
#[must_use]
pub const fn xbgr888_u32_to_rgba(v: u32) -> [u8; 4] {
    [(v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8, 0xFF]
}

/// Alpha-blends `src` over `dst` (`alpha = 255` is fully opaque `src`, `0` is fully transparent).
#[inline]
#[must_use]
pub const fn alpha_blend_rgba(dst: [u8; 4], src: [u8; 4], alpha: u8) -> [u8; 4] {
    let a = alpha as u16;
    let inv = 255 - a;
    let r = ((src[0] as u16 * a + dst[0] as u16 * inv) / 255) as u8;
    let g = ((src[1] as u16 * a + dst[1] as u16 * inv) / 255) as u8;
    let b = ((src[2] as u16 * a + dst[2] as u16 * inv) / 255) as u8;
    [r, g, b, 0xFF]
}

/// 12-position rotary joystick adapter (used by `hbarrel`, `midres`, `gondo`, etc.).
///
/// Supports modern gamepad input out of the box:
/// - Right Analog Stick (`axes[p][2..4]`, `+X` right, `+Y` up) aims directly to the nearest
///   12-way sector.
/// - Shoulder buttons `L1` (`BTN5`) / `R1` (`BTN6`) and `BTN3` / `BTN4` step counter-clockwise
///   and clockwise with crisp edge + repeat stepping.
#[derive(Clone, Debug, Default)]
pub struct RotaryStick {
    /// Current 12-way rotary position (`0..12`, clockwise from up).
    pub pos: u8,
    hold_ccw: u8,
    hold_cw: u8,
}

impl RotaryStick {
    /// Creates a rotary stick centered at position `0` (facing up).
    #[must_use]
    pub const fn new() -> Self {
        Self { pos: 0, hold_ccw: 0, hold_cw: 0 }
    }

    /// Resets the rotary encoder to position `0`.
    pub fn reset(&mut self) {
        self.pos = 0;
        self.hold_ccw = 0;
        self.hold_cw = 0;
    }

    /// Updates rotary state for player `player` (`0..4`) from one frame's [`FrameInput`].
    pub fn update(&mut self, input: &FrameInput, player: usize) {
        let pad = input.pads[player.min(3)];
        let axes = input.axes[player.min(3)];
        let rx = i32::from(axes[2]);
        let ry = i32::from(axes[3]);

        // Direct 12-way aiming from Right Analog Stick when pushed past deadzone.
        if rx * rx + ry * ry > 10_000 * 10_000 {
            // atan2 with 0 = Up (+Y), increasing clockwise (+X).
            let angle = (rx as f64).atan2(ry as f64); // -PI..PI, 0 = up, PI/2 = right
            let mut deg = angle.to_degrees();
            if deg < 0.0 {
                deg += 360.0;
            }
            let sector = ((deg + 15.0) / 30.0).floor() as u8 % 12;
            self.pos = sector;
            self.hold_ccw = 0;
            self.hold_cw = 0;
            return;
        }

        let ccw = pad.has(ArcadePad::BTN5) || pad.has(ArcadePad::BTN3);
        let cw = pad.has(ArcadePad::BTN6) || pad.has(ArcadePad::BTN4);

        if ccw && !cw {
            if self.hold_ccw == 0 || (self.hold_ccw >= 12 && self.hold_ccw.is_multiple_of(4)) {
                self.pos = (self.pos + 11) % 12;
            }
            self.hold_ccw = self.hold_ccw.saturating_add(1);
        } else {
            self.hold_ccw = 0;
        }

        if cw && !ccw {
            if self.hold_cw == 0 || (self.hold_cw >= 12 && self.hold_cw.is_multiple_of(4)) {
                self.pos = (self.pos + 1) % 12;
            }
            self.hold_cw = self.hold_cw.saturating_add(1);
        } else {
            self.hold_cw = 0;
        }
    }

    /// Returns the 12-bit active-low one-hot bitmask (standard Data East rotary opto-switch layout).
    #[inline]
    #[must_use]
    pub const fn active_low_mask(&self) -> u16 {
        !(1u16 << (self.pos % 12)) & 0x0FFF
    }
}

impl Stateful for RotaryStick {
    fn state(&mut self, io: &mut StateIo) {
        self.pos.state(io);
        self.hold_ccw.state(io);
        self.hold_cw.state(io);
    }
}

/// Trackball / spinner accumulator supporting mouse pointer, analog sticks, and D-pad fallback.
#[derive(Clone, Debug, Default)]
pub struct TrackballState {
    /// Accumulated 8-bit X quadrature counter.
    pub x: u8,
    /// Accumulated 8-bit Y quadrature counter.
    pub y: u8,
    frac_x: i32,
    frac_y: i32,
}

impl TrackballState {
    /// Resets trackball accumulators to zero.
    pub fn reset(&mut self) {
        self.x = 0;
        self.y = 0;
        self.frac_x = 0;
        self.frac_y = 0;
    }

    /// Advances trackball counters from pointer delta, analog sticks, and D-pad for `player`.
    pub fn update(&mut self, input: &FrameInput, player: usize, invert_y: bool) {
        let mut dx = 0i32;
        let mut dy = 0i32;

        if player == 0 {
            dx += (input.pointer.dx * 256.0) as i32;
            dy += (input.pointer.dy * 256.0) as i32;
        }

        let axes = input.axes[player.min(3)];
        let ax = if axes[0].abs() > axes[2].abs() { axes[0] } else { axes[2] };
        let ay = if axes[1].abs() > axes[3].abs() { axes[1] } else { axes[3] };
        if ax.abs() > 4_096 {
            dx += i32::from(ax) / 24;
        }
        if ay.abs() > 4_096 {
            // Host axes have +Y = up; screen trackball Y usually increases downward unless inverted.
            dy += if invert_y { i32::from(ay) / 24 } else { -i32::from(ay) / 24 };
        }

        let pad = input.pads[player.min(3)];
        if pad.has(ArcadePad::LEFT) {
            dx -= 768;
        }
        if pad.has(ArcadePad::RIGHT) {
            dx += 768;
        }
        if pad.has(ArcadePad::UP) {
            dy += if invert_y { 768 } else { -768 };
        }
        if pad.has(ArcadePad::DOWN) {
            dy += if invert_y { -768 } else { 768 };
        }

        self.frac_x += dx;
        self.frac_y += dy;
        let step_x = self.frac_x >> 8;
        let step_y = self.frac_y >> 8;
        self.frac_x -= step_x << 8;
        self.frac_y -= step_y << 8;

        self.x = self.x.wrapping_add(step_x as u8);
        self.y = self.y.wrapping_add(step_y as u8);
    }
}

impl Stateful for TrackballState {
    fn state(&mut self, io: &mut StateIo) {
        self.x.state(io);
        self.y.state(io);
        self.frac_x.state(io);
        self.frac_y.state(io);
    }
}
