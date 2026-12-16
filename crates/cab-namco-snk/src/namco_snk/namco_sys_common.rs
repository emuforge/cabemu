//! Shared Namco System 1 / System 86 hardware helpers: CUS39 + CUS35/CUS48 sprite
//! generator, sprite ROM decoder, and Namco resistor-weighted palette helpers.
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namcos1_sprite.h` / `namcos1_sprite.cpp`

use forge_state::{StateIo, Stateful};

/// Native visible screen width in pixels for Namco System 86 and System 1.
pub const SCREEN_WIDTH: usize = 288;

/// Native visible screen height in pixels for Namco System 86 and System 1.
pub const SCREEN_HEIGHT: usize = 224;

/// Total visible pixels per frame (`288 * 224`).
pub const SCREEN_PIXELS: usize = SCREEN_WIDTH * SCREEN_HEIGHT;

/// Native refresh rate (`49.152 MHz / 8 / 384 / 264 = 60.6061 Hz`).
pub const REFRESH_HZ: f64 = 49_152_000.0 / 8.0 / 384.0 / 264.0;

/// Decodes a Namco System 86 / System 1 32x32 4bpp sprite ROM into linear 1-byte-per-pixel
/// indices (`0..=15`), returning `(pixels, sprite_count)`.
///
/// Layout (512 bytes per 32x32 sprite): four 16x16 quadrants (top-left, top-right,
/// bottom-left, bottom-right), each stored row-major with 2 pixels per byte
/// (high nibble = even X, low nibble = odd X).
#[must_use]
pub fn decode_namco_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 512;
    let mut out = vec![0u8; count * 1024];
    for s in 0..count {
        let src_base = s * 512;
        let dst_base = s * 1024;
        for qy in 0..2usize {
            for qx in 0..2usize {
                let quad_off = src_base + (qy * 2 + qx) * 128;
                for y in 0..16usize {
                    let row_off = quad_off + y * 8;
                    let dst_row = dst_base + (qy * 16 + y) * 32 + qx * 16;
                    for bx in 0..8usize {
                        let b = rom[row_off + bx];
                        out[dst_row + bx * 2] = (b >> 4) & 0x0F;
                        out[dst_row + bx * 2 + 1] = b & 0x0F;
                    }
                }
            }
        }
    }
    (out, count)
}

/// Inclusive framebuffer clipping rectangle in `0..288` x `0..224` coordinates.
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
    /// Full 288x224 visible framebuffer clip rectangle.
    pub const FULL: Self = Self {
        min_x: 0,
        max_x: (SCREEN_WIDTH as i32) - 1,
        min_y: 0,
        max_y: (SCREEN_HEIGHT as i32) - 1,
    };

    /// Returns `true` when the rectangle contains no pixels.
    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.min_x > self.max_x || self.min_y > self.max_y
    }
}

/// Namco CUS39 + CUS35/CUS48 sprite generator shared by System 86 and System 1.
#[derive(Clone, Debug)]
pub struct NamcoSpriteChip {
    /// 2 KiB sprite RAM (entries `0..127` at `0x000..0x7EF`, control registers at `0x7F0..0x7FF`).
    pub ram: [u8; 0x800],
    /// Pending sprite buffer copy triggered by writes to offset `0x7F2`.
    pub copy_sprites: bool,
    /// Global screen flip state latched from bit 0 of offset `0x7F6`.
    pub flip_screen: bool,
}

impl Default for NamcoSpriteChip {
    fn default() -> Self {
        Self::new()
    }
}

impl NamcoSpriteChip {
    /// Creates a freshly cleared sprite generator.
    #[must_use]
    pub const fn new() -> Self {
        Self { ram: [0; 0x800], copy_sprites: false, flip_screen: false }
    }

    /// Resets sprite RAM and control latches to power-on state.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.copy_sprites = false;
        self.flip_screen = false;
    }

    /// Reads one byte from sprite RAM (`0x000..=0x7FF`).
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.ram[offset & 0x7FF]
    }

    /// Writes one byte to sprite RAM (`0x000..=0x7FF`), updating copy/flip latches.
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        let off = offset & 0x7FF;
        self.ram[off] = data;
        if off == 0x7F2 {
            self.copy_sprites = true;
        }
        if off == 0x7F6 {
            self.flip_screen = (data & 1) != 0;
        }
    }

    /// Executes the VBLANK buffered copy from bytes `4..10` to `10..16` of each 16-byte slot.
    pub fn copy_sprites_on_vblank(&mut self) {
        if self.copy_sprites {
            for base in (0..0x800).step_by(16) {
                for j in 10..16 {
                    self.ram[base + j] = self.ram[base + j - 6];
                }
            }
            self.copy_sprites = false;
        }
    }

    /// Renders all 127 hardware sprites into `pen_buf` using `pri_buf` for tile/sprite priority.
    ///
    /// - `vis_min_x`, `vis_min_y`: origin of the visible area in MAME screen coordinates
    ///   (`(67, 16)` on System 86, `(73, 16)` on System 1).
    /// - `color_base`: base pen index for sprite palette entries (`2048` on System 86, `0` on System 1).
    /// - `enable_shadow`: when `true` (System 1), sprite color `0x7F` shifts tilemap pens
    ///   `0x0800..0x1000` into shadow palette page `0x1000..0x1800`.
    /// - `bank_fn`: maps `(code_low8, bank_3bit) -> sprite_index`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites<F>(
        &self,
        sprite_pixels: &[u8],
        sprite_count: usize,
        vis_min_x: i32,
        vis_min_y: i32,
        clip: ClipRect,
        color_base: usize,
        enable_shadow: bool,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
        bank_fn: F,
    ) where
        F: Fn(u32, u32) -> u32,
    {
        if sprite_count == 0 || clip.is_empty() {
            return;
        }
        const SPRITE_SIZE: [i32; 4] = [16, 8, 32, 4];

        let sprite_xoffs = i32::from(self.ram[0x7F5]) + (i32::from(self.ram[0x7F4] & 1) << 8);
        let sprite_yoffs = i32::from(self.ram[0x7F7]);

        // Entry 127 (0x7F0..0x7FF) holds control registers; draw entries 126 down to 0
        // so higher indices win sprite-vs-sprite priority via pri_buf = 31.
        for slot in (0..127usize).rev() {
            let base = slot * 16;
            let attr1 = self.ram[base + 10];
            let attr2 = self.ram[base + 14];
            let color_raw = self.ram[base + 12];
            let mut flipx = (attr1 & 0x20) != 0;
            let mut flipy = (attr2 & 0x01) != 0;
            let sizex = SPRITE_SIZE[usize::from((attr1 & 0xC0) >> 6)];
            let sizey = SPRITE_SIZE[usize::from((attr2 & 0x06) >> 1)];
            let tx = usize::from((attr1 & 0x18) & !((sizex - 1) as u8));
            let ty = usize::from((attr2 & 0x18) & !((sizey - 1) as u8));

            let mut sx = i32::from(self.ram[base + 13]) + (i32::from(color_raw & 0x01) << 8);
            let mut sy = -i32::from(self.ram[base + 15]) - sizey;
            let sprite_idx = (bank_fn(u32::from(self.ram[base + 11]), u32::from(attr1 & 7))
                as usize)
                % sprite_count;
            let color = usize::from(color_raw >> 1);
            let priority = (attr2 & 0xE0) >> 5;

            sx += sprite_xoffs;
            sy -= sprite_yoffs;

            if self.flip_screen {
                sx = -sx - sizex;
                sy = -sy - sizey;
                flipx = !flipx;
                flipy = !flipy;
            }

            // Hardware buffers sprites with a 1-scanline delay.
            sy += 1;

            let draw_x = (sx & 0x1FF) - vis_min_x;
            let draw_y = (((sy + 16) & 0xFF) - 16) - vis_min_y;

            if draw_x + sizex <= clip.min_x
                || draw_x > clip.max_x
                || draw_y + sizey <= clip.min_y
                || draw_y > clip.max_y
            {
                continue;
            }

            let is_shadow = enable_shadow && color == 0x7F;
            let pal_base = color_base + color * 16;
            let sprite_base = sprite_idx * 1024;

            let py_start = (clip.min_y - draw_y).max(0);
            let py_end = (clip.max_y - draw_y + 1).min(sizey);
            let px_start = (clip.min_x - draw_x).max(0);
            let px_end = (clip.max_x - draw_x + 1).min(sizex);

            for py in py_start..py_end {
                let src_y = ty + if flipy { (sizey - 1 - py) as usize } else { py as usize };
                let row_src = sprite_base + src_y * 32;
                let dst_row = ((draw_y + py) as usize) * SCREEN_WIDTH;

                for px in px_start..px_end {
                    let src_x = tx + if flipx { (sizex - 1 - px) as usize } else { px as usize };
                    let pen = sprite_pixels[row_src + src_x];
                    if pen == 0x0F {
                        continue;
                    }
                    let dst_idx = dst_row + (draw_x + px) as usize;
                    let dst_pri = pri_buf[dst_idx];
                    if dst_pri != 31 && dst_pri <= priority {
                        if is_shadow {
                            let cur = pen_buf[dst_idx];
                            if (0x0800..0x1000).contains(&cur) {
                                pen_buf[dst_idx] = cur + 0x0800;
                            }
                        } else {
                            pen_buf[dst_idx] = (pal_base + usize::from(pen)) as u16;
                        }
                    }
                    pri_buf[dst_idx] = 31;
                }
            }
        }
    }
}

impl Stateful for NamcoSpriteChip {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NSPR", 1, |io, _| {
            self.ram.state(io);
            self.copy_sprites.state(io);
            self.flip_screen.state(io);
        });
    }
}

/// Computes resistor-weighted 4-bit DAC lookup weights (2200, 1000, 470, 220 ohm)
/// matching Namco System 86 color PROM output networks.
#[must_use]
pub fn compute_4bit_resistor_lut(r0: f64, r1: f64, r2: f64, r3: f64) -> [u8; 16] {
    let g = [1.0 / r0, 1.0 / r1, 1.0 / r2, 1.0 / r3];
    let g_sum = g[0] + g[1] + g[2] + g[3];
    let mut lut = [0u8; 16];
    for (v, slot) in lut.iter_mut().enumerate() {
        let mut num = 0.0;
        for (bit, &cond) in g.iter().enumerate() {
            if (v & (1 << bit)) != 0 {
                num += cond;
            }
        }
        *slot = ((num / g_sum) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    }
    lut
}
