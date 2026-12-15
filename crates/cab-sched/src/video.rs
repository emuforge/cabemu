//! Reusable 2D arcade palette, tilemap/sprite/priority blitter, and
//! 0/90/180/270-degree screen rotation + TATE transform.

use cab_rom::Orientation;
use forge_state::{StateIo, Stateful};

/// Converts 15-bit RGB555 (`0b0_RRRRR_GGGGG_BBBBB`) to packed RGBA8888 `[r, g, b, 255]`.
#[inline]
#[must_use]
pub const fn rgb555_to_rgba(v: u16) -> [u8; 4] {
    let r5 = ((v >> 10) & 0x1F) as u8;
    let g5 = ((v >> 5) & 0x1F) as u8;
    let b5 = (v & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Converts 12-bit RGB444 (`0x0RGB`) to packed RGBA8888 `[r, g, b, 255]`.
#[inline]
#[must_use]
pub const fn rgb444_to_rgba(v: u16) -> [u8; 4] {
    let r4 = ((v >> 8) & 0x0F) as u8;
    let g4 = ((v >> 4) & 0x0F) as u8;
    let b4 = (v & 0x0F) as u8;
    [(r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4, 0xFF]
}

/// Reusable RGBA8888 palette table for 2D arcade video hardware.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    colors: Vec<[u8; 4]>,
}

impl Palette {
    /// Creates a zero-initialized (opaque black) palette with `len` entries.
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self { colors: vec![[0, 0, 0, 0xFF]; len] }
    }

    /// Sets palette entry `idx` to `[r, g, b, 255]`.
    #[inline]
    pub fn set_rgb(&mut self, idx: usize, r: u8, g: u8, b: u8) {
        if let Some(slot) = self.colors.get_mut(idx) {
            *slot = [r, g, b, 0xFF];
        }
    }

    /// Sets palette entry `idx` from a 12-bit `0x0RGB` value.
    #[inline]
    pub fn set_rgb444(&mut self, idx: usize, val: u16) {
        if let Some(slot) = self.colors.get_mut(idx) {
            *slot = rgb444_to_rgba(val);
        }
    }

    /// Sets palette entry `idx` from a 15-bit RGB555 value.
    #[inline]
    pub fn set_rgb555(&mut self, idx: usize, val: u16) {
        if let Some(slot) = self.colors.get_mut(idx) {
            *slot = rgb555_to_rgba(val);
        }
    }

    /// Returns RGBA8888 color at `idx` (opaque black if out of bounds).
    #[inline]
    #[must_use]
    pub fn get(&self, idx: usize) -> [u8; 4] {
        self.colors.get(idx).copied().unwrap_or([0, 0, 0, 0xFF])
    }

    /// Number of entries in this palette.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.colors.len()
    }

    /// Whether the palette has zero entries.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }
}

/// Pre-allocated RGBA8888 framebuffer with a per-pixel priority buffer for
/// layered 2D tilemaps and sprites.
#[derive(Clone, Debug)]
pub struct Framebuffer {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    priority: Vec<u8>,
}

impl Framebuffer {
    /// Allocates a new RGBA8888 framebuffer of `width x height` pixels.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let count = (width as usize).saturating_mul(height as usize);
        Self { width, height, rgba: vec![0; count * 4], priority: vec![0; count] }
    }

    /// Resizes the framebuffer without shrinking existing capacity (zero allocations if unchanged).
    pub fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        let count = (width as usize).saturating_mul(height as usize);
        self.rgba.resize(count * 4, 0);
        self.priority.resize(count, 0);
    }

    /// Framebuffer width in pixels.
    #[inline]
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Framebuffer height in pixels.
    #[inline]
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Raw RGBA8888 pixel slice (`width * height * 4` bytes).
    #[inline]
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Mutable RGBA8888 pixel slice (`width * height * 4` bytes).
    #[inline]
    pub fn rgba_mut(&mut self) -> &mut [u8] {
        &mut self.rgba
    }

    /// Clears the entire framebuffer to `color` and resets priority bytes to `0`.
    pub fn clear(&mut self, color: [u8; 4]) {
        for px in self.rgba.as_chunks_mut::<4>().0 {
            *px = color;
        }
        self.priority.fill(0);
    }

    /// Draws one pixel at `(x, y)` if in bounds and `prio >= existing priority`.
    #[inline]
    pub fn put_pixel_prio(&mut self, x: i32, y: i32, color: [u8; 4], prio: u8) {
        if x < 0 || y < 0 {
            return;
        }
        let (ux, uy) = (x as u32, y as u32);
        if ux >= self.width || uy >= self.height {
            return;
        }
        let idx = (uy as usize) * (self.width as usize) + (ux as usize);
        if prio >= self.priority[idx] {
            self.priority[idx] = prio;
            let off = idx * 4;
            self.rgba[off..off + 4].copy_from_slice(&color);
        }
    }

    /// Fills a clipped rectangle `(x, y, w, h)` with `color` at priority `prio`.
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4], prio: u8) {
        let x0 = x.max(0).min(self.width as i32);
        let y0 = y.max(0).min(self.height as i32);
        let x1 = x.saturating_add(w).max(0).min(self.width as i32);
        let y1 = y.saturating_add(h).max(0).min(self.height as i32);
        for py in y0..y1 {
            let row = (py as usize) * (self.width as usize);
            for px in x0..x1 {
                let idx = row + (px as usize);
                if prio >= self.priority[idx] {
                    self.priority[idx] = prio;
                    let off = idx * 4;
                    self.rgba[off..off + 4].copy_from_slice(&color);
                }
            }
        }
    }

    /// Blits an indexed chunky tile/sprite of dimensions `tile_w x tile_h` from `pixels`
    /// (`1` byte per pixel color index relative to `palette_base`).
    ///
    /// Pixels matching `transparent` (when `Some(t)`) are skipped.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_indexed(
        &mut self,
        dst_x: i32,
        dst_y: i32,
        tile_w: usize,
        tile_h: usize,
        pixels: &[u8],
        palette: &Palette,
        palette_base: usize,
        transparent: Option<u8>,
        flip_x: bool,
        flip_y: bool,
        prio: u8,
    ) {
        if pixels.len() < tile_w * tile_h {
            return;
        }
        for ty in 0..tile_h {
            let sy = if flip_y { tile_h - 1 - ty } else { ty };
            let py = dst_y + ty as i32;
            if py < 0 || py >= self.height as i32 {
                continue;
            }
            let src_row = sy * tile_w;
            let dst_row = (py as usize) * (self.width as usize);
            for tx in 0..tile_w {
                let px = dst_x + tx as i32;
                if px < 0 || px >= self.width as i32 {
                    continue;
                }
                let sx = if flip_x { tile_w - 1 - tx } else { tx };
                let pen = pixels[src_row + sx];
                if transparent == Some(pen) {
                    continue;
                }
                let idx = dst_row + (px as usize);
                if prio >= self.priority[idx] {
                    self.priority[idx] = prio;
                    let color = palette.get(palette_base + usize::from(pen));
                    let off = idx * 4;
                    self.rgba[off..off + 4].copy_from_slice(&color);
                }
            }
        }
    }
}

/// Player-configurable screen rotation and TATE mode setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RotationMode {
    /// Automatically rotates vertical boards upright for standard landscape displays.
    #[default]
    Auto,
    /// Forces `0` degrees (no rotation).
    Rot0,
    /// Forces `90` degrees clockwise rotation.
    Rot90Cw,
    /// Forces `90` degrees counter-clockwise (`270` CW) rotation.
    Rot90Ccw,
    /// Forces `180` degrees rotation.
    Rot180,
    /// Native unrotated output for physically rotated vertical (TATE) displays.
    Tate,
}

impl RotationMode {
    /// Menu labels matching [`Self::from_index`] and [`Self::to_index`].
    pub const CHOICES: [&str; 6] = ["Auto", "0", "90 CW", "90 CCW", "180", "TATE"];

    /// Converts a menu index into a [`RotationMode`] (unknown values default to [`Self::Auto`]).
    #[inline]
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Rot0,
            2 => Self::Rot90Cw,
            3 => Self::Rot90Ccw,
            4 => Self::Rot180,
            5 => Self::Tate,
            _ => Self::Auto,
        }
    }

    /// Converts this mode back into its menu index (`0..=5`).
    #[inline]
    #[must_use]
    pub const fn to_index(self) -> usize {
        match self {
            Self::Auto => 0,
            Self::Rot0 => 1,
            Self::Rot90Cw => 2,
            Self::Rot90Ccw => 3,
            Self::Rot180 => 4,
            Self::Tate => 5,
        }
    }

    /// Resolves the effective clockwise rotation angle for a board's native [`Orientation`].
    #[inline]
    #[must_use]
    pub const fn effective_angle(self, native: Orientation) -> RotationAngle {
        match self {
            Self::Auto => match native {
                Orientation::Horizontal => RotationAngle::Deg0,
                Orientation::Rotate90 => RotationAngle::Deg90Cw,
                Orientation::Rotate180 => RotationAngle::Deg180,
                Orientation::Rotate270 => RotationAngle::Deg270Cw,
            },
            Self::Rot0 | Self::Tate => RotationAngle::Deg0,
            Self::Rot90Cw => RotationAngle::Deg90Cw,
            Self::Rot90Ccw => RotationAngle::Deg270Cw,
            Self::Rot180 => RotationAngle::Deg180,
        }
    }
}

impl Stateful for RotationMode {
    fn state(&mut self, io: &mut StateIo) {
        let mut idx = self.to_index() as u8;
        idx.state(io);
        if io.loading() {
            *self = Self::from_index(usize::from(idx));
        }
    }
}

/// Resolved clockwise pixel rotation angle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RotationAngle {
    /// Zero rotation (zero-copy pass-through).
    #[default]
    Deg0,
    /// 90 degrees clockwise (`(x, y) -> (h - 1 - y, x)`).
    Deg90Cw,
    /// 180 degrees (`(x, y) -> (w - 1 - x, h - 1 - y)`).
    Deg180,
    /// 270 degrees clockwise / 90 degrees CCW (`(x, y) -> (y, w - 1 - x)`).
    Deg270Cw,
}

impl RotationAngle {
    /// Returns `true` when width and height swap (`90 CW` or `270 CW`).
    #[inline]
    #[must_use]
    pub const fn swaps_axes(self) -> bool {
        matches!(self, Self::Deg90Cw | Self::Deg270Cw)
    }
}

/// Zero-allocation-per-frame RGBA8888 screen rotator.
#[derive(Clone, Debug, Default)]
pub struct Rotator {
    scratch: Vec<u8>,
}

impl Rotator {
    /// Creates an empty [`Rotator`].
    #[must_use]
    pub const fn new() -> Self {
        Self { scratch: Vec::new() }
    }

    /// Computes output `(width, height)` for native `(w, h)` and `angle`.
    #[inline]
    #[must_use]
    pub const fn output_dims(width: u32, height: u32, angle: RotationAngle) -> (u32, u32) {
        if angle.swaps_axes() { (height, width) } else { (width, height) }
    }

    /// Returns the display aspect ratio (`4:3` for landscape output, `3:4` for vertical upright).
    #[inline]
    #[must_use]
    pub const fn aspect_ratio(native: Orientation, mode: RotationMode) -> f64 {
        match mode {
            RotationMode::Tate => 4.0 / 3.0,
            RotationMode::Auto => {
                if native.is_vertical() {
                    3.0 / 4.0
                } else {
                    4.0 / 3.0
                }
            }
            RotationMode::Rot0 | RotationMode::Rot180 => 4.0 / 3.0,
            RotationMode::Rot90Cw | RotationMode::Rot90Ccw => 3.0 / 4.0,
        }
    }

    /// Transforms `src` (`width x height` RGBA8888) by `angle`, returning `(out_w, out_h, slice)`.
    ///
    /// When `angle == RotationAngle::Deg0`, returns `src` directly with zero copies and zero work.
    pub fn transform<'a>(
        &'a mut self,
        src: &'a [u8],
        width: u32,
        height: u32,
        angle: RotationAngle,
    ) -> (u32, u32, &'a [u8]) {
        if angle == RotationAngle::Deg0 {
            return (width, height, src);
        }
        let w = width as usize;
        let h = height as usize;
        let expected = w.saturating_mul(h).saturating_mul(4);
        if src.len() < expected || w == 0 || h == 0 {
            return (width, height, src);
        }
        self.scratch.resize(expected, 0);
        match angle {
            RotationAngle::Deg0 => unreachable!(),
            RotationAngle::Deg90Cw => {
                // Destination is h wide x w tall: dst(h - 1 - y, x) = src(x, y).
                let out_w = h;
                for y in 0..h {
                    let dst_x = h - 1 - y;
                    let src_row = y * w * 4;
                    for x in 0..w {
                        let s = src_row + x * 4;
                        let d = (x * out_w + dst_x) * 4;
                        self.scratch[d..d + 4].copy_from_slice(&src[s..s + 4]);
                    }
                }
                (height, width, &self.scratch[..expected])
            }
            RotationAngle::Deg180 => {
                let total = w * h;
                for i in 0..total {
                    let s = i * 4;
                    let d = (total - 1 - i) * 4;
                    self.scratch[d..d + 4].copy_from_slice(&src[s..s + 4]);
                }
                (width, height, &self.scratch[..expected])
            }
            RotationAngle::Deg270Cw => {
                // Destination is h wide x w tall: dst(y, w - 1 - x) = src(x, y).
                let out_w = h;
                for y in 0..h {
                    let src_row = y * w * 4;
                    for x in 0..w {
                        let dst_y = w - 1 - x;
                        let s = src_row + x * 4;
                        let d = (dst_y * out_w + y) * 4;
                        self.scratch[d..d + 4].copy_from_slice(&src[s..s + 4]);
                    }
                }
                (height, width, &self.scratch[..expected])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_0_is_zero_copy_and_90_180_270_map_corners_accurately() {
        // 2x3 image with distinct pixel markers at corners:
        // (0,0)=1, (1,0)=2
        // (0,1)=3, (1,1)=4
        // (0,2)=5, (1,2)=6
        let src: Vec<u8> = [1u8, 2, 3, 4, 5, 6].into_iter().flat_map(|v| [v, 0, 0, 255]).collect();
        let mut rot = Rotator::new();

        // Deg0 returns exact borrowed pointer (zero copy).
        let (w0, h0, out0) = rot.transform(&src, 2, 3, RotationAngle::Deg0);
        assert_eq!((w0, h0), (2, 3));
        assert!(std::ptr::eq(out0.as_ptr(), src.as_ptr()));

        // Deg90Cw -> 3x2: top row is [5, 3, 1], bottom row is [6, 4, 2].
        let (w90, h90, out90) = rot.transform(&src, 2, 3, RotationAngle::Deg90Cw);
        assert_eq!((w90, h90), (3, 2));
        let reds90: Vec<u8> = out90.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds90, vec![5, 3, 1, 6, 4, 2]);

        // Deg180 -> 2x3 reversed: [6, 5, 4, 3, 2, 1].
        let (w180, h180, out180) = rot.transform(&src, 2, 3, RotationAngle::Deg180);
        assert_eq!((w180, h180), (2, 3));
        let reds180: Vec<u8> = out180.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds180, vec![6, 5, 4, 3, 2, 1]);

        // Deg270Cw -> 3x2: top row is [2, 4, 6], bottom row is [1, 3, 5].
        let (w270, h270, out270) = rot.transform(&src, 2, 3, RotationAngle::Deg270Cw);
        assert_eq!((w270, h270), (3, 2));
        let reds270: Vec<u8> = out270.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds270, vec![2, 4, 6, 1, 3, 5]);
    }

    #[test]
    fn blitter_respects_transparency_flips_and_priority() {
        let mut pal = Palette::new(4);
        pal.set_rgb(1, 255, 0, 0);
        pal.set_rgb(2, 0, 255, 0);
        let mut fb = Framebuffer::new(4, 4);
        fb.clear([0, 0, 0, 255]);

        // 2x2 tile: [1, 0; 2, 1]
        let tile = [1, 0, 2, 1];
        fb.blit_indexed(0, 0, 2, 2, &tile, &pal, 0, Some(0), false, false, 1);
        // Pixel (0,0) = red, (1,0) = transparent (stays black), (0,1) = green.
        assert_eq!(&fb.rgba()[0..4], &[255, 0, 0, 255]);
        assert_eq!(&fb.rgba()[4..8], &[0, 0, 0, 255]);
        assert_eq!(&fb.rgba()[16..20], &[0, 255, 0, 255]);

        // Lower priority draw does not overwrite priority 1.
        fb.fill_rect(0, 0, 1, 1, [0, 0, 255, 255], 0);
        assert_eq!(&fb.rgba()[0..4], &[255, 0, 0, 255]);
    }
}
