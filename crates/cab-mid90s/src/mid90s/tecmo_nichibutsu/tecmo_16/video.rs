//! Shared video helpers for Tecmo 16-bit boards (`gaiden`, `tecmo16`, `spbactn`, `tecmosys`):
//! 4bpp/8bpp graphics decoders, palette converters, Tecmo chained sprite blitter
//! (`tecmo_spr`), and the Tecmo 16-bit priority/additive-blending pixel mixer (`tecmo_mix`).
//!
//! Derived from audited MAME `mame0289` (`src/mame/shared/tecmo_spr.cpp`,
//! `src/mame/tecmo/tecmo_mix.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

/// Chained sprite sub-tile offset layout (`tecmo_spr.cpp`).
pub const TECMO_SPRITE_LAYOUT: [[u32; 8]; 8] = [
    [0, 1, 4, 5, 16, 17, 20, 21],
    [2, 3, 6, 7, 18, 19, 22, 23],
    [8, 9, 12, 13, 24, 25, 28, 29],
    [10, 11, 14, 15, 26, 27, 30, 31],
    [32, 33, 36, 37, 48, 49, 52, 53],
    [34, 35, 38, 39, 50, 51, 54, 55],
    [40, 41, 44, 45, 56, 57, 60, 61],
    [42, 43, 46, 47, 58, 59, 62, 63],
];

/// Converts a 12-bit MAME `xBGR_444` color word (`B:11..8, G:7..4, R:3..0`) to RGBA8888.
#[inline]
#[must_use]
pub const fn xbgr444_to_rgba(raw: u16) -> [u8; 4] {
    let r = ((raw & 0x000F) as u8) * 17;
    let g = (((raw >> 4) & 0x000F) as u8) * 17;
    let b = (((raw >> 8) & 0x000F) as u8) * 17;
    [r, g, b, 0xFF]
}

/// Converts a 12-bit MAME `xBRG_444` color word (`B:11..8, R:7..4, G:3..0`) to RGBA8888.
#[inline]
#[must_use]
pub const fn xbrg444_to_rgba(raw: u16) -> [u8; 4] {
    let g = ((raw & 0x000F) as u8) * 17;
    let r = (((raw >> 4) & 0x000F) as u8) * 17;
    let b = (((raw >> 8) & 0x000F) as u8) * 17;
    [r, g, b, 0xFF]
}

/// Converts a 15-bit MAME `xGRB_555` color word (`G:14..10, R:9..5, B:4..0`) to RGBA8888.
#[inline]
#[must_use]
pub const fn xgrb555_to_rgba(raw: u16) -> [u8; 4] {
    let g5 = ((raw >> 10) & 0x1F) as u8;
    let r5 = ((raw >> 5) & 0x1F) as u8;
    let b5 = (raw & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Decoded chunky tile atlas (1 byte per pixel, `0..=15` for 4bpp).
#[derive(Clone, Debug)]
pub struct DecodedTiles {
    /// Width of one tile in pixels.
    pub width: usize,
    /// Height of one tile in pixels.
    pub height: usize,
    /// Total number of decoded tiles.
    pub count: usize,
    /// Flat pixel buffer (`count * width * height` bytes).
    pub pixels: Vec<u8>,
}

impl DecodedTiles {
    /// Returns the pixel slice for tile `code` (wrapped modulo `count`), or empty if `count == 0`.
    #[inline]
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
}

/// Decodes MAME `gfx_8x8x4_packed_msb` (32 bytes per 8x8 tile, high nibble = even x).
#[must_use]
pub fn decode_8x8_packed_msb(rom: &[u8]) -> DecodedTiles {
    let count = rom.len() / 32;
    let mut pixels = vec![0u8; count * 64];
    for t in 0..count {
        let src = &rom[t * 32..(t + 1) * 32];
        let dst = &mut pixels[t * 64..(t + 1) * 64];
        for (i, &b) in src.iter().enumerate() {
            dst[i * 2] = b >> 4;
            dst[i * 2 + 1] = b & 0x0F;
        }
    }
    DecodedTiles { width: 8, height: 8, count, pixels }
}

/// Decodes MAME `gfx_8x8x4_row_2x2_group_packed_msb` (128 bytes per 16x16 tile).
///
/// Sub-tiles are laid out in row-major order: top-left (0), top-right (1),
/// bottom-left (2), bottom-right (3).
#[must_use]
pub fn decode_16x16_row_2x2_packed_msb(rom: &[u8]) -> DecodedTiles {
    let count = rom.len() / 128;
    let mut pixels = vec![0u8; count * 256];
    for t in 0..count {
        let base = t * 128;
        let dst = &mut pixels[t * 256..(t + 1) * 256];
        for sub_y in 0..2 {
            for sub_x in 0..2 {
                let sub = sub_y * 2 + sub_x;
                let sub_base = base + sub * 32;
                for y in 0..8 {
                    let row_off = (sub_y * 8 + y) * 16 + sub_x * 8;
                    for bx in 0..4 {
                        let b = rom[sub_base + y * 4 + bx];
                        dst[row_off + bx * 2] = b >> 4;
                        dst[row_off + bx * 2 + 1] = b & 0x0F;
                    }
                }
            }
        }
    }
    DecodedTiles { width: 16, height: 16, count, pixels }
}

/// Decodes `spbactn` 16x8 foreground tiles (`fgtilelayout`: two 8x8 packed-MSB halves side by side).
#[must_use]
pub fn decode_16x8_spbactn_fg(rom: &[u8]) -> DecodedTiles {
    let count = rom.len() / 64;
    let mut pixels = vec![0u8; count * 128];
    for t in 0..count {
        let base = t * 64;
        let dst = &mut pixels[t * 128..(t + 1) * 128];
        for half in 0..2 {
            let hbase = base + half * 32;
            for y in 0..8 {
                let row = y * 16 + half * 8;
                for bx in 0..4 {
                    let b = rom[hbase + y * 4 + bx];
                    dst[row + bx * 2] = b >> 4;
                    dst[row + bx * 2 + 1] = b & 0x0F;
                }
            }
        }
    }
    DecodedTiles { width: 16, height: 8, count, pixels }
}

/// Decodes `spbactn` 16x8 background tiles (`bgtilelayout`: split across two ROM halves).
#[must_use]
pub fn decode_16x8_spbactn_bg(rom: &[u8]) -> DecodedTiles {
    let half_len = rom.len() / 2;
    let count = half_len / 32;
    let mut pixels = vec![0u8; count * 128];
    let read_bit = |bit_off: usize| -> u8 {
        let byte_idx = bit_off >> 3;
        let bit_idx = 7 - (bit_off & 7);
        (rom.get(byte_idx).copied().unwrap_or(0) >> bit_idx) & 1
    };
    let half_bits = half_len * 8;
    let xoffs = [
        half_bits + 4,
        half_bits,
        4,
        0,
        half_bits + 12,
        half_bits + 8,
        12,
        8,
        128 + half_bits + 4,
        128 + half_bits,
        128 + 4,
        128,
        128 + half_bits + 12,
        128 + half_bits + 8,
        128 + 12,
        128 + 8,
    ];
    for t in 0..count {
        let tbit = t * 256;
        let dst = &mut pixels[t * 128..(t + 1) * 128];
        for y in 0..8 {
            let ybit = tbit + y * 16;
            for (x, &xo) in xoffs.iter().enumerate() {
                let b0 = read_bit(ybit + xo + 3);
                let b1 = read_bit(ybit + xo + 2);
                let b2 = read_bit(ybit + xo + 1);
                let b3 = read_bit(ybit + xo);
                dst[y * 16 + x] = (b0 << 3) | (b1 << 2) | (b2 << 1) | b3;
            }
        }
    }
    DecodedTiles { width: 16, height: 8, count, pixels }
}

/// Decodes planar 16x16 4bpp tiles from 4 equal-sized planes (`drgnbowl` / `mastninj`).
///
/// `plane_order` selects which quarter of `rom` supplies `[MSB..LSB]` (bit 3 down to bit 0).
#[must_use]
pub fn decode_16x16_planar4(
    rom: &[u8],
    offset: usize,
    plane_stride: usize,
    tile_count: usize,
    plane_order: [usize; 4],
) -> DecodedTiles {
    let mut pixels = vec![0u8; tile_count * 256];
    for t in 0..tile_count {
        let dst = &mut pixels[t * 256..(t + 1) * 256];
        for y in 0..16 {
            for col_byte in 0..2 {
                let off_in_plane = offset + t * 32 + col_byte * 16 + y;
                let p3 =
                    rom.get(plane_order[0] * plane_stride + off_in_plane).copied().unwrap_or(0);
                let p2 =
                    rom.get(plane_order[1] * plane_stride + off_in_plane).copied().unwrap_or(0);
                let p1 =
                    rom.get(plane_order[2] * plane_stride + off_in_plane).copied().unwrap_or(0);
                let p0 =
                    rom.get(plane_order[3] * plane_stride + off_in_plane).copied().unwrap_or(0);
                for bit in 0..8 {
                    let s = 7 - bit;
                    let pix = (((p3 >> s) & 1) << 3)
                        | (((p2 >> s) & 1) << 2)
                        | (((p1 >> s) & 1) << 1)
                        | ((p0 >> s) & 1);
                    dst[y * 16 + col_byte * 8 + bit] = pix;
                }
            }
        }
    }
    DecodedTiles { width: 16, height: 16, count: tile_count, pixels }
}

/// Decodes `mastninj` 16x16 BG/FG tiles (`mastninj_tile2layout`: 128 bytes per tile, 4 interleaved bitplanes).
#[must_use]
pub fn decode_16x16_mastninj_tiles(rom: &[u8]) -> DecodedTiles {
    let count = rom.len() / 128;
    let mut pixels = vec![0u8; count * 256];
    for t in 0..count {
        let base = t * 128;
        let dst = &mut pixels[t * 256..(t + 1) * 256];
        for sy in 0..2 {
            for sx in 0..2 {
                for y in 0..8 {
                    let row_byte = base + sy * 64 + sx * 32 + y * 4;
                    let p0 = rom[row_byte];
                    let p1 = rom[row_byte + 1];
                    let p2 = rom[row_byte + 2];
                    let p3 = rom[row_byte + 3];
                    for bit in 0..8 {
                        let s = 7 - bit;
                        let pix = (((p3 >> s) & 1) << 3)
                            | (((p2 >> s) & 1) << 2)
                            | (((p1 >> s) & 1) << 1)
                            | ((p0 >> s) & 1);
                        dst[(sy * 8 + y) * 16 + sx * 8 + bit] = pix;
                    }
                }
            }
        }
    }
    DecodedTiles { width: 16, height: 16, count, pixels }
}

/// Renders Tecmo 16-bit chained sprites (`tecmo_spr_device::gaiden_draw_sprites`)
/// into a 16-bit indexed sprite bitmap matching `clip_y_min..clip_y_max`.
///
/// The bitmap has width `screen_w` and height `vis_h` corresponding to raw screen Y
/// coordinates `vis_y_min .. vis_y_min + vis_h`.
#[allow(clippy::too_many_arguments)]
pub fn draw_gaiden_sprites(
    sprite_bitmap: &mut [u16],
    screen_w: usize,
    vis_y_min: i32,
    vis_h: usize,
    spriteram: &[u16],
    gfx: &DecodedTiles,
    sprite_sizey_shift: u32,
    spr_offset_y: i32,
    flip_screen: bool,
) {
    let xmask: i32 = if screen_w >= 512 { 512 } else { 256 };
    let vis_y_max = vis_y_min + vis_h as i32;
    let num_sprites = (spriteram.len() / 8).min(256);

    for idx in 0..num_sprites {
        let base = idx * 8;
        let attributes = spriteram[base];
        if (attributes & 0x0004) == 0 {
            continue;
        }

        let mut flipx = (attributes & 0x0001) != 0;
        let mut flipy = (attributes & 0x0002) != 0;

        let color_word = spriteram[base + 2];
        let sizex = 1usize << (color_word & 3);
        let sizey = 1usize << ((color_word >> sprite_sizey_shift) & 3);

        let mut number = u32::from(spriteram[base + 1]);
        if sizex >= 2 {
            number &= !0x01;
        }
        if sizey >= 2 {
            number &= !0x02;
        }
        if sizex >= 4 {
            number &= !0x04;
        }
        if sizey >= 4 {
            number &= !0x08;
        }
        if sizex >= 8 {
            number &= !0x10;
        }
        if sizey >= 8 {
            number &= !0x20;
        }

        let mut ypos = (i32::from(spriteram[base + 3]).wrapping_add(spr_offset_y)) & 0x01FF;
        let mut xpos = i32::from(spriteram[base + 4]) & ((xmask * 2) - 1);

        if xpos >= xmask {
            xpos -= xmask * 2;
        }
        if ypos >= 256 {
            ypos -= 512;
        }

        if flip_screen {
            flipx = !flipx;
            flipy = !flipy;
            xpos = 256 - (8 * sizex as i32) - xpos;
            ypos = 256 - (8 * sizey as i32) - ypos;
            if xpos <= -256 {
                xpos += 512;
            }
            if ypos <= -256 {
                ypos += 512;
            }
        }

        let color = ((u32::from(color_word) >> 4) & 0x0F) | u32::from(attributes & 0x03F0);
        let color_shifted = (color << 4) as u16;

        for (row, layout_row) in TECMO_SPRITE_LAYOUT.iter().take(sizey).enumerate() {
            let draw_row = if flipy { sizey - 1 - row } else { row };
            let sy = ypos + 8 * draw_row as i32;
            if sy + 8 <= vis_y_min || sy >= vis_y_max {
                continue;
            }
            for (col, &tile_off) in layout_row.iter().take(sizex).enumerate() {
                let draw_col = if flipx { sizex - 1 - col } else { col };
                let sx = xpos + 8 * draw_col as i32;
                if sx + 8 <= 0 || sx >= screen_w as i32 {
                    continue;
                }
                let code = number.wrapping_add(tile_off) as usize;
                let tile = gfx.tile(code);
                if tile.is_empty() {
                    continue;
                }
                for py in 0..8usize {
                    let dy = sy + py as i32;
                    if dy < vis_y_min || dy >= vis_y_max {
                        continue;
                    }
                    let ty = if flipy { 7 - py } else { py };
                    let dst_row = ((dy - vis_y_min) as usize) * screen_w;
                    let src_row = ty * 8;
                    for px in 0..8usize {
                        let dx = sx + px as i32;
                        if dx < 0 || dx >= screen_w as i32 {
                            continue;
                        }
                        let tx = if flipx { 7 - px } else { px };
                        let pix = tile[src_row + tx];
                        if pix != 0 {
                            sprite_bitmap[dst_row + dx as usize] = color_shifted | u16::from(pix);
                        }
                    }
                }
            }
        }
    }
}

/// Configuration for the Tecmo 16-bit video layer mixer (`tecmo_mix_device`).
#[derive(Clone, Copy, Debug)]
pub struct TecmoMixerConfig {
    /// Bit shift for sprite priority bits (2 bits).
    pub sprpri_shift: u32,
    /// Bit shift for sprite blend bit (1 bit).
    pub sprbln_shift: u32,
    /// Bit shift for sprite color bank bits (4 bits).
    pub sprcol_shift: u32,
    /// Blend source palette base for sprites.
    pub spblend_source: usize,
    /// Blend source palette base for foreground tiles.
    pub fgblend_source: usize,
    /// Blend destination palette base for background tiles.
    pub bgblend_comp: usize,
    /// Blend destination palette base for foreground tiles.
    pub fgblend_comp: usize,
    /// Blend destination palette base for text tiles.
    pub txblend_comp: usize,
    /// Blend destination palette base for sprites.
    pub spblend_comp: usize,
    /// Regular palette base for background tiles.
    pub bgregular_comp: usize,
    /// Regular palette base for foreground tiles.
    pub fgregular_comp: usize,
    /// Regular palette base for text tiles.
    pub txregular_comp: usize,
    /// Regular palette base for sprites.
    pub spregular_comp: usize,
    /// Regular background fill pen index.
    pub bgpen: usize,
    /// Blended background fill pen index.
    pub bgpen_blend: usize,
    /// XOR mask applied to sprite priority (`3` when reversed, `0` otherwise).
    pub revspritetile: u16,
}

impl TecmoMixerConfig {
    /// Mixer configuration for `gaiden` / `shadoww` / `wildfang` / `raiga`.
    pub const GAIDEN: Self = Self {
        sprpri_shift: 10,
        sprbln_shift: 9,
        sprcol_shift: 4,
        bgblend_comp: 0x0400 + 0x300,
        fgblend_comp: 0x0400 + 0x200,
        txblend_comp: 0x0400 + 0x100,
        spblend_comp: 0x0400,
        bgregular_comp: 0x0300,
        fgregular_comp: 0x0200,
        txregular_comp: 0x0100,
        spregular_comp: 0x0000,
        spblend_source: 0x0800,
        fgblend_source: 0x0800 + 0x200,
        bgpen: 0x0200,
        bgpen_blend: 0x0400 + 0x200,
        revspritetile: 3,
    };

    /// Mixer configuration for `tecmo16` (`fstarfrc`, `ginkun`, `riot`).
    pub const TECMO16: Self = Self {
        sprpri_shift: 10,
        sprbln_shift: 9,
        sprcol_shift: 4,
        bgblend_comp: 0x0400 + 0x300,
        fgblend_comp: 0x0400 + 0x200,
        txblend_comp: 0x0400 + 0x100,
        spblend_comp: 0x0400,
        bgregular_comp: 0x0300,
        fgregular_comp: 0x0200,
        txregular_comp: 0x0100,
        spregular_comp: 0x0000,
        spblend_source: 0x0800,
        fgblend_source: 0x0800 + 0x100,
        bgpen: 0x0300,
        bgpen_blend: 0x0400 + 0x300,
        revspritetile: 3,
    };

    /// Mixer configuration for `spbactn` / `spbactnj`.
    pub const SPBACTN: Self = Self {
        sprpri_shift: 8,
        sprbln_shift: 10,
        sprcol_shift: 4,
        bgblend_comp: 0x0300,
        fgblend_comp: 0x0200,
        txblend_comp: 0x0100,
        spblend_comp: 0x0000,
        bgregular_comp: 0x0800 + 0x300,
        fgregular_comp: 0x0800 + 0x200,
        txregular_comp: 0x0800 + 0x100,
        spregular_comp: 0x0800,
        spblend_source: 0x1000,
        fgblend_source: 0x1000 + 0x100,
        bgpen: 0x0800 + 0x300,
        bgpen_blend: 0x0300,
        revspritetile: 0,
    };

    /// Mixer configuration for `spbactnp` (prototype).
    pub const SPBACTNP: Self =
        Self { sprpri_shift: 12, sprbln_shift: 14, sprcol_shift: 8, ..Self::SPBACTN };

    /// Mixes background, foreground, optional text, and sprite index bitmaps into `dst_rgba`.
    #[allow(clippy::too_many_arguments)]
    pub fn mix_bitmaps(
        &self,
        dst_rgba: &mut [u8],
        palette: &[[u8; 4]],
        bitmap_bg: &[u16],
        bitmap_fg: &[u16],
        bitmap_tx: Option<&[u16]>,
        bitmap_sp: &[u16],
    ) {
        let count = bitmap_bg.len().min(bitmap_fg.len()).min(bitmap_sp.len());
        let pal_len = palette.len();
        let pal =
            |idx: usize| -> [u8; 4] { if idx < pal_len { palette[idx] } else { [0, 0, 0, 0xFF] } };
        let sum = |c1: usize, c2: usize| -> [u8; 4] {
            let a = pal(c1);
            let b = pal(c2);
            [a[0].saturating_add(b[0]), a[1].saturating_add(b[1]), a[2].saturating_add(b[2]), 0xFF]
        };

        for i in 0..count {
            let raw_sp = bitmap_sp[i];
            let sprpri = (raw_sp >> self.sprpri_shift) & 0x3;
            let sprbln = ((raw_sp >> self.sprbln_shift) & 0x1) != 0;
            let sprcol = (raw_sp >> self.sprcol_shift) & 0xF;
            let sprpixel = usize::from((raw_sp & 0xF) | (sprcol << 4));

            let raw_fg = bitmap_fg[i];
            let fgbln = (raw_fg & 0x0100) != 0;
            let fgpixel = usize::from(raw_fg & 0xFF);

            let bgpixel = usize::from(bitmap_bg[i] & 0xFF);
            let txpixel = bitmap_tx.map_or(0, |tx| usize::from(tx[i] & 0xFF));

            let rgba = if (sprpixel & 0xF) != 0 {
                let pri = sprpri ^ self.revspritetile;
                if pri == 0 {
                    if (txpixel & 0xF) != 0 {
                        pal(txpixel + self.txregular_comp)
                    } else if (fgpixel & 0xF) != 0 {
                        if fgbln {
                            sum(fgpixel + self.fgblend_source, bgpixel + self.bgblend_comp)
                        } else {
                            pal(fgpixel + self.fgregular_comp)
                        }
                    } else if (bgpixel & 0xF) != 0 {
                        pal(bgpixel + self.bgregular_comp)
                    } else if sprbln {
                        sum(self.bgpen_blend, sprpixel + self.spblend_source)
                    } else {
                        pal(sprpixel + self.spregular_comp)
                    }
                } else if pri == 1 {
                    if (txpixel & 0xF) != 0 {
                        pal(txpixel + self.txregular_comp)
                    } else if (fgpixel & 0xF) != 0 {
                        if fgbln {
                            if sprbln {
                                sum(bgpixel + self.bgblend_comp, sprpixel + self.spblend_source)
                            } else {
                                sum(fgpixel + self.fgblend_source, sprpixel + self.spblend_comp)
                            }
                        } else {
                            pal(fgpixel + self.fgregular_comp)
                        }
                    } else if sprbln {
                        if (bgpixel & 0xF) != 0 {
                            sum(bgpixel + self.bgblend_comp, sprpixel + self.spblend_source)
                        } else {
                            sum(self.bgpen_blend, sprpixel + self.spblend_source)
                        }
                    } else {
                        pal(sprpixel + self.spregular_comp)
                    }
                } else if pri == 2 {
                    if (txpixel & 0xF) != 0 {
                        pal(txpixel + self.txregular_comp)
                    } else if sprbln {
                        if (fgpixel & 0xF) != 0 {
                            if fgbln {
                                sum(fgpixel + self.fgblend_source, sprpixel + self.spblend_source)
                            } else {
                                sum(fgpixel + self.fgblend_comp, sprpixel + self.spblend_source)
                            }
                        } else if (bgpixel & 0xF) != 0 {
                            sum(bgpixel + self.bgblend_comp, sprpixel + self.spblend_source)
                        } else {
                            sum(self.bgpen_blend, sprpixel + self.spblend_source)
                        }
                    } else {
                        pal(sprpixel + self.spregular_comp)
                    }
                } else if sprbln {
                    if (txpixel & 0xF) != 0 {
                        sum(txpixel + self.txblend_comp, sprpixel + self.spblend_source)
                    } else if (fgpixel & 0xF) != 0 {
                        if fgbln {
                            sum(fgpixel + self.fgblend_source, sprpixel + self.spblend_source)
                        } else {
                            sum(fgpixel + self.fgblend_comp, sprpixel + self.spblend_source)
                        }
                    } else if (bgpixel & 0xF) != 0 {
                        sum(bgpixel + self.bgblend_comp, sprpixel + self.spblend_source)
                    } else {
                        sum(self.bgpen_blend, sprpixel + self.spblend_source)
                    }
                } else {
                    pal(sprpixel + self.spregular_comp)
                }
            } else if (txpixel & 0xF) != 0 {
                pal(txpixel + self.txregular_comp)
            } else if (fgpixel & 0xF) != 0 {
                if fgbln {
                    if (bgpixel & 0xF) != 0 {
                        sum(fgpixel + self.fgblend_source, bgpixel + self.bgblend_comp)
                    } else {
                        sum(fgpixel + self.fgblend_source, self.bgpen_blend)
                    }
                } else {
                    pal(fgpixel + self.fgregular_comp)
                }
            } else if (bgpixel & 0xF) != 0 {
                pal(bgpixel + self.bgregular_comp)
            } else {
                pal(self.bgpen)
            };

            let off = i * 4;
            dst_rgba[off..off + 4].copy_from_slice(&rgba);
        }
    }
}
