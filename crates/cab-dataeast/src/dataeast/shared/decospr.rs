//! Data East 52 / 71 16-bit sprite generator (`decospr`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `shared/decospr.cpp`, `shared/decospr.h`.

use cab_sched::Palette;
use forge_state::{StateIo, Stateful};

use super::gfx::{DecoScreen, DecodedGfx, alpha_blend_rgba};

/// Emulated Data East DECO 52 / 71 sprite generator.
#[derive(Clone, Debug)]
pub struct DecoSpr {
    /// Use alternate sprite list format (`mutantf`).
    pub alt_format: bool,
    /// Bootleg mode (disables multi-sprite tile masking on `tumbleb` clones).
    pub is_bootleg: bool,
    /// Bootleg sub-type (`1` = `puzzlove` bit arrangement).
    pub bootleg_type: u8,
    /// Horizontal sprite coordinate offset (used by bootlegs).
    pub x_offset: i32,
    /// Vertical sprite coordinate offset (used by bootlegs).
    pub y_offset: i32,
    /// Flip all sprite X coordinates.
    pub flipallx: bool,
    /// Transparent pen index (normally `0`, `15` for `fncywld`).
    pub transpen: u8,
    /// Raw sprite bitmap pixel mask (default `0x0F`, `0x3F` for 6bpp).
    pub pixmask: u16,
    /// Raw sprite bitmap color shift (default `4`).
    pub raw_shift: u8,
    /// Global screen flip flag.
    pub flip_screen: bool,
}

impl Default for DecoSpr {
    fn default() -> Self {
        Self::new()
    }
}

impl DecoSpr {
    /// Creates a new DECO 52 sprite generator with standard defaults.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            alt_format: false,
            is_bootleg: false,
            bootleg_type: 0,
            x_offset: 0,
            y_offset: 0,
            flipallx: false,
            transpen: 0,
            pixmask: 0x0F,
            raw_shift: 4,
            flip_screen: false,
        }
    }

    /// Resets dynamic runtime flags (preserving PCB configuration).
    pub fn reset(&mut self) {
        self.flip_screen = false;
    }

    /// Draws sprites directly to `fb` with priority-mask checking (`(fb.prio & pri_mask) == 0`).
    ///
    /// - `y_clip_top`: visible screen top in hardware coordinates (normally `8` for 240-line screens).
    /// - `col_base`: palette entry base offset for sprites (e.g. `0x200` or `0x300`).
    /// - `col_cb`: maps `(word2, ext_pri)` to palette bank number.
    /// - `pri_cb`: optional priority mask callback; when `Some`, sprites draw back-to-front with
    ///   priority masking matching MAME `prio_transpen`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites<FC, FP>(
        &self,
        fb: &mut DecoScreen,
        palette: &Palette,
        gfx: &DecodedGfx,
        spriteram: &[u16],
        frame_number: u64,
        y_clip_top: i32,
        col_base: usize,
        mut col_cb: FC,
        mut pri_cb: Option<FP>,
    ) where
        FC: FnMut(u16, bool) -> u16,
        FP: FnMut(u16, bool) -> u8,
    {
        if gfx.count == 0 || spriteram.len() < 4 {
            return;
        }
        let width = fb.width() as i32;
        let height = fb.height() as i32;
        let wide_screen = width > 256;
        let sizewords = spriteram.len() & !3;

        let reverse = pri_cb.is_some();
        let mut offs: isize = if reverse { sizewords as isize - 4 } else { 0 };
        let end: isize = if reverse { -4 } else { sizewords as isize };
        let incr: isize = if reverse { -4 } else { 4 };

        while offs != end {
            let o = offs as usize;
            if !self.alt_format {
                let mut sprite = i32::from(spriteram[o + 1]);
                let raw_y = spriteram[o];
                let flash = if self.is_bootleg && self.bootleg_type == 1 {
                    (raw_y & (1 << 10)) != 0
                } else {
                    (raw_y & (1 << 12)) != 0
                };
                if !(flash && (frame_number & 1) != 0) {
                    let w_flag = (raw_y & (1 << 11)) != 0;
                    let raw_x = spriteram[o + 2];
                    let ext_pri = (raw_y & 0x8000) != 0;
                    let colour = usize::from(col_cb(raw_x, ext_pri));
                    let pri_mask = pri_cb.as_mut().map_or(0, |f| f(raw_x, ext_pri));

                    let mut fx = (raw_y & (1 << 13)) != 0;
                    let mut fy = (raw_y & (1 << 14)) != 0;
                    let tempwidth = if self.is_bootleg && self.bootleg_type == 1 {
                        (((raw_y >> 9) & 1) << 1) | ((raw_y >> 12) & 1)
                    } else {
                        (raw_y >> 9) & 3
                    };
                    let mut multi = (1i32 << tempwidth) - 1;

                    let mut x = if self.flip_screen {
                        (i32::from(raw_x & 0x1FF) - self.x_offset) & 0x1FF
                    } else {
                        (i32::from(raw_x & 0x1FF) + self.x_offset) & 0x1FF
                    };
                    let mut y = (i32::from(raw_y & 0x1FF) + self.y_offset) & 0x1FF;

                    if wide_screen {
                        if x >= 320 {
                            x -= 512;
                        }
                        if y >= 256 {
                            y -= 512;
                        }
                        y = 240 - y;
                        x = 304 - x;
                    } else {
                        if x >= 256 {
                            x -= 512;
                        }
                        if y >= 256 {
                            y -= 512;
                        }
                        y = 240 - y;
                        x = 240 - x;
                    }

                    if !self.is_bootleg {
                        sprite &= !multi;
                    }
                    let inc = if fy {
                        -1
                    } else {
                        sprite += multi;
                        1
                    };
                    let mult = if self.flip_screen {
                        y = 240 - y;
                        fy = !fy;
                        16
                    } else {
                        -16
                    };
                    if self.flip_screen ^ self.flipallx {
                        x = if wide_screen { 304 - x } else { 240 - x };
                        fx = !fx;
                    }
                    let mult2 = multi + 1;

                    while multi >= 0 {
                        let ypos = y + mult * multi - y_clip_top;
                        let code = (sprite - multi * inc) as usize;
                        self.blit_tile_fb(
                            fb, palette, gfx, code, colour, col_base, fx, fy, x, ypos, width,
                            height, pri_mask, reverse,
                        );
                        if w_flag {
                            let wx = if !self.flip_screen { x - 16 } else { x + 16 };
                            let wcode = (sprite - multi * inc - mult2) as usize;
                            self.blit_tile_fb(
                                fb, palette, gfx, wcode, colour, col_base, fx, fy, wx, ypos, width,
                                height, pri_mask, reverse,
                            );
                        }
                        multi -= 1;
                    }
                }
            } else {
                // Alternate format (Mutant Fighter)
                let raw_y = spriteram[o];
                if !((raw_y & (1 << 13)) != 0 && (frame_number & 1) != 0) {
                    let sprite = i32::from(spriteram[o + 3]);
                    let raw_attr = spriteram[o + 2];
                    let pri_mask = pri_cb.as_mut().map_or(0, |f| f(raw_attr & 0xFF, false));
                    let colour = usize::from(raw_attr & 0x1F);
                    let h = i32::from((raw_attr >> 12) & 0xF);
                    let w = i32::from((raw_attr >> 8) & 0xF);
                    let mut fx = (raw_y & (1 << 14)) == 0;
                    let mut fy = (raw_y & (1 << 15)) == 0;
                    let raw_x = spriteram[o + 1];

                    let (x, y, mult, mult2) = if !self.flip_screen {
                        let mut x = i32::from(raw_x & 0x1FF);
                        let mut y = i32::from(raw_y & 0x1FF);
                        if x > 0x180 {
                            x -= 512;
                        }
                        if y > 0x180 {
                            y -= 512;
                        }
                        let mult = if fx {
                            x += 16 * w;
                            -16
                        } else {
                            x -= 16;
                            16
                        };
                        let mult2 = if fy {
                            y += 16 * h;
                            -16
                        } else {
                            y -= 16;
                            16
                        };
                        (x, y, mult, mult2)
                    } else {
                        fx = !fx;
                        fy = !fy;
                        let sx_sext = if (raw_x & 0x100) != 0 {
                            i32::from(raw_x & 0x1FF) - 512
                        } else {
                            i32::from(raw_x & 0x1FF)
                        };
                        let sy_sext = if (raw_y & 0x100) != 0 {
                            i32::from(raw_y & 0x1FF) - 512
                        } else {
                            i32::from(raw_y & 0x1FF)
                        };
                        let mut x = 304 - sx_sext;
                        let mut y = 240 - sy_sext;
                        if x >= 432 {
                            x -= 512;
                        }
                        if y >= 384 {
                            y -= 512;
                        }
                        let mult = if fx {
                            x += 16;
                            -16
                        } else {
                            x -= 16 * w;
                            16
                        };
                        let mult2 = if fy {
                            y += 16;
                            -16
                        } else {
                            y -= 16 * h;
                            16
                        };
                        (x, y, mult, mult2)
                    };

                    for xx in 0..w {
                        for yy in 0..h {
                            let code = (sprite + yy + h * xx) as usize;
                            let xpos = x + mult * (w - xx);
                            let ypos = y + mult2 * (h - yy) - y_clip_top;
                            self.blit_tile_fb(
                                fb, palette, gfx, code, colour, col_base, fx, fy, xpos, ypos,
                                width, height, pri_mask, reverse,
                            );
                            self.blit_tile_fb(
                                fb,
                                palette,
                                gfx,
                                code,
                                colour,
                                col_base,
                                fx,
                                fy,
                                xpos,
                                ypos - 512,
                                width,
                                height,
                                pri_mask,
                                reverse,
                            );
                        }
                    }
                }
            }
            offs += incr;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_tile_fb(
        &self,
        fb: &mut DecoScreen,
        palette: &Palette,
        gfx: &DecodedGfx,
        code: usize,
        colour: usize,
        col_base: usize,
        fx: bool,
        fy: bool,
        x0: i32,
        y0: i32,
        screen_w: i32,
        screen_h: i32,
        pri_mask: u8,
        use_prio: bool,
    ) {
        if x0 >= screen_w || x0 + 16 <= 0 || y0 >= screen_h || y0 + 16 <= 0 {
            return;
        }
        let tile = gfx.tile(code);
        if tile.is_empty() {
            return;
        }
        let pal_shift = usize::from(self.raw_shift);
        let base = col_base + (colour << pal_shift);
        for py in 0..16i32 {
            let sy = y0 + py;
            if sy < 0 || sy >= screen_h {
                continue;
            }
            let src_y = if fy { 15 - py } else { py } as usize;
            let row = src_y * 16;
            for px in 0..16i32 {
                let sx = x0 + px;
                if sx < 0 || sx >= screen_w {
                    continue;
                }
                let src_x = if fx { 15 - px } else { px } as usize;
                let pen = tile[row + src_x];
                if pen == self.transpen {
                    continue;
                }
                if use_prio {
                    let cur_pri = fb.priority_at(sx as u32, sy as u32);
                    if (cur_pri & pri_mask) != 0 {
                        continue;
                    }
                    fb.set_pixel_with_prio(
                        sx as u32,
                        sy as u32,
                        palette.get(base + usize::from(pen)),
                        0x80,
                        0xFF,
                    );
                } else {
                    fb.set_pixel(sx as u32, sy as u32, palette.get(base + usize::from(pen)));
                }
            }
        }
    }

    /// Renders sprites into a raw 16-bit indexed sprite buffer (`width * height`) for custom
    /// priority mixing and alpha blending (`rohga`, `wizdfire`, `boogwing`, `cbuster`, `darkseal`,
    /// `dassault`, `dietgo`, `funkyjet`, `sshangha`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_to_raw_bitmap(
        &self,
        raw_buf: &mut [u16],
        width: usize,
        height: usize,
        gfx: &DecodedGfx,
        spriteram: &[u16],
        frame_number: u64,
        y_clip_top: i32,
    ) {
        raw_buf.fill(0);
        if gfx.count == 0 || spriteram.len() < 4 {
            return;
        }
        let w_i32 = width as i32;
        let h_i32 = height as i32;
        let wide_screen = w_i32 > 256;
        let sizewords = spriteram.len() & !3;

        let mut offs = 0usize;
        while offs < sizewords {
            if !self.alt_format {
                let mut sprite = i32::from(spriteram[offs + 1]);
                let raw_y = spriteram[offs];
                let flash = (raw_y & (1 << 12)) != 0;
                if !(flash && (frame_number & 1) != 0) {
                    let w_flag = (raw_y & (1 << 11)) != 0;
                    let raw_x = spriteram[offs + 2];
                    let mut colour = (raw_x >> 9) & 0x7F;
                    if (raw_y & 0x8000) != 0 {
                        colour |= 0x80;
                    }
                    let mut fx = (raw_y & (1 << 13)) != 0;
                    let mut fy = (raw_y & (1 << 14)) != 0;
                    let tempwidth = (raw_y >> 9) & 3;
                    let mut multi = (1i32 << tempwidth) - 1;

                    let mut x = if self.flip_screen {
                        (i32::from(raw_x & 0x1FF) - self.x_offset) & 0x1FF
                    } else {
                        (i32::from(raw_x & 0x1FF) + self.x_offset) & 0x1FF
                    };
                    let mut y = (i32::from(raw_y & 0x1FF) + self.y_offset) & 0x1FF;

                    if wide_screen {
                        if x >= 320 {
                            x -= 512;
                        }
                        if y >= 256 {
                            y -= 512;
                        }
                        y = 240 - y;
                        x = 304 - x;
                    } else {
                        if x >= 256 {
                            x -= 512;
                        }
                        if y >= 256 {
                            y -= 512;
                        }
                        y = 240 - y;
                        x = 240 - x;
                    }

                    if !self.is_bootleg {
                        sprite &= !multi;
                    }
                    let inc = if fy {
                        -1
                    } else {
                        sprite += multi;
                        1
                    };
                    let mult = if self.flip_screen {
                        y = 240 - y;
                        fy = !fy;
                        16
                    } else {
                        -16
                    };
                    if self.flip_screen ^ self.flipallx {
                        x = if wide_screen { 304 - x } else { 240 - x };
                        fx = !fx;
                    }
                    let mult2 = multi + 1;
                    let col_hi = colour << self.raw_shift;

                    while multi >= 0 {
                        let ypos = y + mult * multi - y_clip_top;
                        let code = (sprite - multi * inc) as usize;
                        self.blit_tile_raw(
                            raw_buf, width, w_i32, h_i32, gfx, code, col_hi, fx, fy, x, ypos,
                        );
                        if w_flag {
                            let wx = if !self.flip_screen { x - 16 } else { x + 16 };
                            let wcode = (sprite - multi * inc - mult2) as usize;
                            self.blit_tile_raw(
                                raw_buf, width, w_i32, h_i32, gfx, wcode, col_hi, fx, fy, wx, ypos,
                            );
                        }
                        multi -= 1;
                    }
                }
            }
            offs += 4;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_tile_raw(
        &self,
        raw_buf: &mut [u16],
        stride: usize,
        screen_w: i32,
        screen_h: i32,
        gfx: &DecodedGfx,
        code: usize,
        col_hi: u16,
        fx: bool,
        fy: bool,
        x0: i32,
        y0: i32,
    ) {
        if x0 >= screen_w || x0 + 16 <= 0 || y0 >= screen_h || y0 + 16 <= 0 {
            return;
        }
        let tile = gfx.tile(code);
        if tile.is_empty() {
            return;
        }
        for py in 0..16i32 {
            let sy = y0 + py;
            if sy < 0 || sy >= screen_h {
                continue;
            }
            let src_y = if fy { 15 - py } else { py } as usize;
            let src_row = src_y * 16;
            let dst_row = sy as usize * stride;
            for px in 0..16i32 {
                let sx = x0 + px;
                if sx < 0 || sx >= screen_w {
                    continue;
                }
                let src_x = if fx { 15 - px } else { px } as usize;
                let pen = tile[src_row + src_x];
                if pen != self.transpen {
                    raw_buf[dst_row + sx as usize] = col_hi | u16::from(pen);
                }
            }
        }
    }

    /// Draws the sprite list, both formats, as [`Self::draw_to_raw_bitmap`] does its own: each pixel
    /// of `raw` gets its sprite's colour field above [`Self::raw_shift`] bits and its pen, and
    /// the list's last sprite is in front. The colour field is bits 9 to 15 of the standard format's
    /// X word with bit 15 of its Y word above them, or the alternate format's whole low byte. `raw`
    /// has `width` pixels a line, its first line at raster line `top`.
    pub fn draw_list(
        &self,
        raw: &mut [u16],
        width: usize,
        top: i32,
        gfx: &DecodedGfx,
        list: &[u16],
        odd_frame: bool,
    ) {
        raw.fill(0);
        if gfx.count == 0 || width == 0 {
            return;
        }
        for s in list.as_chunks::<4>().0 {
            if self.alt_format {
                self.draw_block(raw, width, top, gfx, s, odd_frame);
            } else {
                self.draw_column(raw, width, top, gfx, s, odd_frame);
            }
        }
    }

    /// A sprite of the standard format: 1 to 8 tiles high, 1 or 2 wide.
    fn draw_column(
        &self,
        raw: &mut [u16],
        width: usize,
        top: i32,
        gfx: &DecodedGfx,
        s: &[u16; 4],
        odd_frame: bool,
    ) {
        let (attr, word_x) = (s[0], s[2]);
        if attr & 0x1000 != 0 && odd_frame {
            return;
        }
        let colour = ((word_x >> 9) | (attr >> 15 << 7)) << self.raw_shift;
        let (mut fx, mut fy) = (attr & 0x2000 != 0, attr & 0x4000 != 0);
        let high = 1i32 << ((attr >> 9) & 3);
        let (edge, right) = if width > 256 { (320, 304) } else { (256, 240) };
        let x_offset = if self.flip_screen { -self.x_offset } else { self.x_offset };
        let mut x = (i32::from(word_x) + x_offset) & 0x1FF;
        let mut y = (i32::from(attr) + self.y_offset) & 0x1FF;
        if x >= edge {
            x -= 512;
        }
        if y >= 256 {
            y -= 512;
        }
        (x, y) = (right - x, 240 - y);
        let code = i32::from(s[1]) & !(high - 1);
        // Tile `k` from the sprite's bottom (its top when the screen is flipped).
        let (first, inc) = if fy { (code, 1) } else { (code + high - 1, -1) };
        let mut step = -16;
        if self.flip_screen {
            y = 240 - y;
            fy = !fy;
            step = 16;
        }
        if self.flip_screen ^ self.flipallx {
            x = right - x;
            fx = !fx;
        }
        let x2 = if self.flip_screen { x + 16 } else { x - 16 };
        for k in 0..high {
            let y = y + step * k - top;
            let code = first + inc * k;
            self.blit(raw, width, gfx, code, colour, fx, fy, x, y);
            if attr & 0x0800 != 0 {
                self.blit(raw, width, gfx, code - high, colour, fx, fy, x2, y);
            }
        }
    }

    /// A sprite of the alternate format: a block of up to 15 by 15 tiles, numbered down its columns.
    fn draw_block(
        &self,
        raw: &mut [u16],
        width: usize,
        top: i32,
        gfx: &DecodedGfx,
        s: &[u16; 4],
        odd_frame: bool,
    ) {
        if s[0] & 0x2000 != 0 && odd_frame {
            return;
        }
        let colour = (s[2] & 0xFF) << self.raw_shift;
        let (h, w) = (i32::from(s[2] >> 12), i32::from((s[2] >> 8) & 15));
        let mut fx = s[0] & 0x4000 == 0;
        let mut fy = s[0] & 0x8000 == 0;
        let (mut x, mut y) = (i32::from(s[1] & 0x1FF), i32::from(s[0] & 0x1FF));
        // The place of the block's last column and row, and the way to the ones before.
        let (dx, dy);
        if self.flip_screen {
            (fx, fy) = (!fx, !fy);
            x = 304 - if x & 0x100 != 0 { x - 512 } else { x };
            y = 240 - if y & 0x100 != 0 { y - 512 } else { y };
            if x >= 432 {
                x -= 512;
            }
            if y >= 384 {
                y -= 512;
            }
            (dx, x) = if fx { (-16, x + 16) } else { (16, x - 16 * w) };
            (dy, y) = if fy { (-16, y + 16) } else { (16, y - 16 * h) };
        } else {
            if x > 0x180 {
                x -= 512;
            }
            if y > 0x180 {
                y -= 512;
            }
            (dx, x) = if fx { (-16, x + 16 * w) } else { (16, x - 16) };
            (dy, y) = if fy { (-16, y + 16 * h) } else { (16, y - 16) };
        }
        for i in 0..w {
            for j in 0..h {
                let code = i32::from(s[3]) + j + h * i;
                let (x, y) = (x + dx * (w - i), y + dy * (h - j) - top);
                self.blit(raw, width, gfx, code, colour, fx, fy, x, y);
                self.blit(raw, width, gfx, code, colour, fx, fy, x, y - 512);
            }
        }
    }

    /// One 16x16 tile at `(x, y)` of `raw`.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn blit(
        &self,
        raw: &mut [u16],
        width: usize,
        gfx: &DecodedGfx,
        code: i32,
        colour: u16,
        fx: bool,
        fy: bool,
        x: i32,
        y: i32,
    ) {
        let height = (raw.len() / width) as i32;
        if x <= -16 || y <= -16 || x >= width as i32 || y >= height {
            return;
        }
        let Some(tile) = gfx.tile(code as usize).first_chunk::<256>() else { return };
        let tile = tile.as_chunks::<16>().0;
        let (from, to) = ((-x).max(0) as usize, (width as i32 - x).min(16) as usize);
        for row in (-y).max(0)..(height - y).min(16) {
            let pixels = &tile[if fy { 15 - row } else { row } as usize];
            let at = (y + row) as usize * width + (x + from as i32) as usize;
            let out = &mut raw[at..at + to - from];
            let put = |d: &mut u16, pen: u8| {
                *d = if pen == self.transpen { *d } else { colour | u16::from(pen) };
            };
            if fx {
                let pixels = pixels[16 - to..16 - from].iter().rev();
                out.iter_mut().zip(pixels).for_each(|(d, &pen)| put(d, pen));
            } else {
                out.iter_mut().zip(&pixels[from..to]).for_each(|(d, &pen)| put(d, pen));
            }
        }
    }

    /// Copies pixels from a raw sprite buffer matching `(pix & priority_mask) == pri` onto `fb`
    /// with optional alpha blending (`alpha = 255` opaque).
    #[allow(clippy::too_many_arguments)]
    pub fn copy_sprite_bitmap(
        &self,
        fb: &mut DecoScreen,
        palette: &Palette,
        raw_buf: &[u16],
        pri: u16,
        priority_mask: u16,
        colbase: usize,
        palmask: u16,
        alpha: u8,
    ) {
        let w = fb.width() as usize;
        let h = fb.height() as usize;
        for y in 0..h {
            let row = y * w;
            for x in 0..w {
                let pix = raw_buf[row + x];
                if (pix & self.pixmask) != 0 && (pix & priority_mask) == pri {
                    let src = palette.get(usize::from(pix & palmask) + colbase);
                    if alpha == 0xFF {
                        fb.set_pixel(x as u32, y as u32, src);
                    } else {
                        let dst = fb.pixel_at(x as u32, y as u32);
                        fb.set_pixel(x as u32, y as u32, alpha_blend_rgba(dst, src, alpha));
                    }
                }
            }
        }
    }
}

impl Stateful for DecoSpr {
    fn state(&mut self, io: &mut StateIo) {
        self.flip_screen.state(io);
    }
}
