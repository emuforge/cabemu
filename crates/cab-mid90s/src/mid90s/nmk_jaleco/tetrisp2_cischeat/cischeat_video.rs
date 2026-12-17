//! Shared video and protection chips for Jaleco `cischeat` and `scudhamm` boards.
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/jaleco/ms1_tmap.cpp` / `ms1_tmap.h` (Mega System 1 tilemap generator)
//! - `src/mame/jaleco/jaleco_road.cpp` / `jaleco_road.h` (Standard & zoomable road generator)
//! - `src/mame/jaleco/jaleco_zoomspr.cpp` / `jaleco_zoomspr.h` (Zoomable sprite generator)
//! - `src/mame/jaleco/ms1_gatearray.cpp` / `ms1_gatearray.h` (D65006 / GS88000 sound gate array)
#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::tetrisp2::state_u16_slice;

/// Converts a 5-bit channel value (`0..=31`) to 8-bit (`0..=255`).
#[inline]
pub const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Decodes a Jaleco `RRRRGGGGBBBBRGBx` 16-bit palette word to RGBA8888.
///
/// Bit layout (matching MAME `palette_device::RRRRGGGGBBBBRGBx`):
/// - bits 15..12: R4..R1, bit 3: R0
/// - bits 11..8:  G4..G1, bit 2: G0
/// - bits 7..4:   B4..B1, bit 1: B0
/// - bit 0:       unused
#[inline]
#[must_use]
pub const fn rrrrggggbbbbrgbx_to_rgba(w: u16) -> [u8; 4] {
    let r5 = ((w >> 11) & 0x1E) | ((w >> 3) & 1);
    let g5 = ((w >> 7) & 0x1E) | ((w >> 2) & 1);
    let b5 = ((w >> 3) & 0x1E) | ((w >> 1) & 1);
    [pal5bit(r5), pal5bit(g5), pal5bit(b5), 0xFF]
}

/// Untangles Jaleco 16x16x4 sprite ROM data into row-major 16x16x4 tiles (128 bytes/tile).
///
/// In ROM, each 128-byte 16x16 sprite stores rows 0..15 of the left 8 pixels (64 bytes)
/// followed by rows 0..15 of the right 8 pixels (64 bytes). This is identical for both
/// `cischeat.cpp` (`cischeat_untangle_sprites`) and `scudhamm.cpp` (`gfx_8x8x4_col_2x2_group`).
#[must_use]
pub fn untangle_sprites_16x16x4(raw: &[u8]) -> Vec<u8> {
    let mut out = raw.to_vec();
    let num_sprites = out.len() / 128;
    let mut tmp = [0u8; 128];
    for s in 0..num_sprites {
        let base = s * 128;
        let src = &out[base..base + 128];
        for row in 0..16usize {
            tmp[row * 8..row * 8 + 4].copy_from_slice(&src[row * 4..row * 4 + 4]);
            tmp[row * 8 + 4..row * 8 + 8].copy_from_slice(&src[64 + row * 4..64 + row * 4 + 4]);
        }
        out[base..base + 128].copy_from_slice(&tmp);
    }
    out
}

/// Mega System 1 8x8 / 16x16 4bpp tilemap generator (`ms1_tmap.cpp`).
pub struct Ms1Tilemap {
    /// Scroll RAM (`0x4000` words = 32 KiB max).
    pub scrollram: Vec<u16>,
    /// Horizontal scroll register.
    pub scrollx: u16,
    /// Vertical scroll register.
    pub scrolly: u16,
    /// Control flag register (bit 4 = 8x8 vs 16x16, bits 1..0 = page layout).
    pub scroll_flag: u16,
    /// Optional tile bank offset (in 4096-tile units).
    pub tile_bank: u32,
    /// Base palette index for this layer.
    pub colorbase: usize,
    /// Number of color code bits in the upper bits of each 16-bit tile entry (4 or 5).
    pub bits_per_color_code: u8,
    /// Enable flag.
    pub enabled: bool,
}

impl Ms1Tilemap {
    /// Creates a new tilemap with `ram_words` words of scroll RAM and palette `colorbase`.
    #[must_use]
    pub fn new(ram_words: usize, colorbase: usize, bits_per_color_code: u8) -> Self {
        Self {
            scrollram: vec![0xFFFF; ram_words],
            scrollx: 0,
            scrolly: 0,
            scroll_flag: 0,
            tile_bank: 0,
            colorbase,
            bits_per_color_code,
            enabled: true,
        }
    }

    /// Resets scroll registers and initializes scroll RAM to `0xFFFF` (required by Big Run).
    pub fn reset(&mut self) {
        self.scrollram.fill(0xFFFF);
        self.scrollx = 0;
        self.scrolly = 0;
        self.scroll_flag = 0;
        self.tile_bank = 0;
        self.enabled = true;
    }

    /// Reads one of the 3 scroll registers (`0 = scrollx`, `1 = scrolly`, `2 = scroll_flag`).
    #[inline]
    #[must_use]
    pub const fn read_reg(&self, reg: usize) -> u16 {
        match reg {
            0 => self.scrollx,
            1 => self.scrolly,
            2 => self.scroll_flag,
            _ => 0xFFFF,
        }
    }

    /// Writes one of the 3 scroll registers with a 16-bit write mask.
    #[inline]
    pub fn write_reg(&mut self, reg: usize, val: u16, mask: u16) {
        match reg {
            0 => self.scrollx = (self.scrollx & !mask) | (val & mask),
            1 => self.scrolly = (self.scrolly & !mask) | (val & mask),
            2 => self.scroll_flag = (self.scroll_flag & !mask) | (val & mask),
            _ => {}
        }
    }

    /// Draws the tilemap into an RGBA8888 framebuffer (`vis_y0..vis_y1` visible scanlines).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        gfx_rom: &[u8],
        palette: &[[u8; 4]],
        fb: &mut [u8],
        width: usize,
        vis_y0: usize,
        vis_y1: usize,
    ) {
        if !self.enabled || gfx_rom.is_empty() || palette.is_empty() {
            return;
        }
        let num_tiles_8x8 = gfx_rom.len() / 32;
        if num_tiles_8x8 == 0 {
            return;
        }
        let tiles_pow2 = num_tiles_8x8.is_power_of_two();
        let tile_mask = num_tiles_8x8 - 1;
        let pal_mask = palette.len() - 1;
        let pal_fast =
            palette.len().is_power_of_two() && palette.len() >= 16 && (self.colorbase & 15) == 0;
        let is_8x8 = (self.scroll_flag & 0x10) != 0;
        let layout = (self.scroll_flag & 0x03) as usize;
        let color_shift = 16 - usize::from(self.bits_per_color_code);

        let (pages_x, pages_y): (usize, usize) = if is_8x8 {
            match layout {
                0 => (8, 1),
                1 | 2 => (4, 2),
                _ => (2, 4),
            }
        } else {
            match layout {
                0 => (16, 2),
                1 => (8, 4),
                2 => (4, 8),
                _ => (2, 16),
            }
        };

        let map_w = pages_x * 256;
        let map_h = pages_y * 256;
        let mask_x = map_w - 1;
        let mask_y = map_h - 1;
        let sx_base = usize::from(self.scrollx) & mask_x;
        let sy_base = usize::from(self.scrolly);
        let ram_len = self.scrollram.len();
        let fb_px = fb.as_chunks_mut::<4>().0;

        for screen_y in vis_y0..vis_y1 {
            let map_y = (screen_y + sy_base) & mask_y;
            let tile_row = map_y >> 3;
            let py = map_y & 7;
            let dst_row = &mut fb_px[(screen_y - vis_y0) * width..(screen_y - vis_y0 + 1) * width];

            let (row_base, row_sub) = if is_8x8 {
                ((tile_row >> 5) * 1024 * pages_x + (tile_row & 31), 0u32)
            } else {
                let brow = tile_row >> 1;
                ((brow >> 4) * 256 * pages_x + (brow & 15), (tile_row & 1) as u32)
            };

            let mut screen_x = 0usize;
            let mut map_x = sx_base;
            while screen_x < width {
                let tile_col = map_x >> 3;
                let px = map_x & 7;
                let span = (8 - px).min(width - screen_x);

                let (vram_idx, sub_tile) = if is_8x8 {
                    (tile_col * 32 + row_base, 0u32)
                } else {
                    let bcol = tile_col >> 1;
                    (bcol * 16 + row_base, row_sub + (((tile_col & 1) << 1) as u32))
                };

                if vram_idx < ram_len {
                    let entry = self.scrollram[vram_idx];
                    let raw_code = if is_8x8 {
                        (u32::from(entry & 0x0FFF) + self.tile_bank) as usize
                    } else {
                        ((u32::from(entry & 0x0FFF) + self.tile_bank) * 4 + sub_tile) as usize
                    };
                    let code =
                        if tiles_pow2 { raw_code & tile_mask } else { raw_code % num_tiles_8x8 };
                    let rom_off = code * 32 + py * 4;
                    let row_bytes = &gfx_rom[rom_off..rom_off + 4];
                    if row_bytes != [0xFFu8; 4] {
                        let color = usize::from(entry >> color_shift);
                        let pal_base = self.colorbase + color * 16;
                        let dst_span = &mut dst_row[screen_x..screen_x + span];

                        if pal_fast {
                            let pal_off = pal_base & pal_mask;
                            let pal_row = &palette[pal_off..pal_off + 16];
                            if px == 0 && span == 8 {
                                for (k, &b) in row_bytes.iter().enumerate() {
                                    if b != 0xFF {
                                        let p0 = b >> 4;
                                        if p0 != 15 {
                                            dst_span[k * 2] = pal_row[usize::from(p0)];
                                        }
                                        let p1 = b & 0x0F;
                                        if p1 != 15 {
                                            dst_span[k * 2 + 1] = pal_row[usize::from(p1)];
                                        }
                                    }
                                }
                            } else {
                                for (k, dst) in dst_span.iter_mut().enumerate() {
                                    let sx = px + k;
                                    let b = row_bytes[sx >> 1];
                                    let pen = if (sx & 1) == 0 { b >> 4 } else { b & 0x0F };
                                    if pen != 15 {
                                        *dst = pal_row[usize::from(pen)];
                                    }
                                }
                            }
                        } else {
                            for (k, dst) in dst_span.iter_mut().enumerate() {
                                let sx = px + k;
                                let b = row_bytes[sx >> 1];
                                let pen = if (sx & 1) == 0 { b >> 4 } else { b & 0x0F };
                                if pen != 15 {
                                    let pal_idx = (pal_base + usize::from(pen)) & pal_mask;
                                    *dst = palette[pal_idx];
                                }
                            }
                        }
                    }
                }

                screen_x += span;
                map_x = (map_x + span) & mask_x;
            }
        }
    }

    /// Serializes or restores tilemap state.
    pub fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(&mut self.scrollram, io);
        self.scrollx.state(io);
        self.scrolly.state(io);
        self.scroll_flag.state(io);
        self.tile_bank.state(io);
        self.enabled.state(io);
    }
}

/// Jaleco 1024-pixel-wide road generator (`jaleco_road.cpp`).
#[derive(Clone, Copy, Debug)]
pub struct JalecoRoad {
    /// Base palette index for this road layer.
    pub colorbase: usize,
    /// `true` for F1 GP Star / Wild Pilot zoomable road format, `false` for Cisco Heat / Big Run.
    pub zoomable: bool,
}

impl JalecoRoad {
    /// Creates a new road renderer configuration.
    #[must_use]
    pub const fn new(colorbase: usize, zoomable: bool) -> Self {
        Self { colorbase, zoomable }
    }

    /// Draws road scanlines matching `priority1..=priority2` into `fb`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        roadram: &[u16],
        road_rom: &[u8],
        palette: &[[u8; 4]],
        fb: &mut [u8],
        width: usize,
        vis_y0: usize,
        vis_y1: usize,
        priority1: u8,
        priority2: u8,
        transparency: bool,
    ) {
        if road_rom.is_empty() || palette.is_empty() {
            return;
        }
        let min_pri = priority1.min(priority2) & 7;
        let max_pri = priority1.max(priority2) & 7;
        let num_lines = road_rom.len() / 512;
        if num_lines == 0 {
            return;
        }
        let lines_pow2 = num_lines.is_power_of_two();
        let line_mask = num_lines - 1;
        let pal_mask = palette.len() - 1;
        let pal_fast =
            palette.len().is_power_of_two() && palette.len() >= 16 && (self.colorbase & 15) == 0;
        let fb_px = fb.as_chunks_mut::<4>().0;

        if !self.zoomable {
            // Standard Cisco Heat / Big Run road format.
            for sy in vis_y0..vis_y1 {
                let off = sy * 4;
                if off + 3 >= roadram.len() {
                    break;
                }
                let attr = roadram[off + 2];
                let pri = ((attr >> 8) & 7) as u8;
                if pri < min_pri || pri > max_pri {
                    continue;
                }
                let raw_code = usize::from(roadram[off]);
                let code = if lines_pow2 { raw_code & line_mask } else { raw_code % num_lines };
                let xscroll = usize::from(roadram[off + 1]) & 0x3FF;
                let color = usize::from(attr & 0x3F);
                let line_rom = &road_rom[code * 512..(code + 1) * 512];
                let dst_row = &mut fb_px[(sy - vis_y0) * width..(sy - vis_y0 + 1) * width];
                let pal_base = self.colorbase + color * 16;

                if pal_fast {
                    let pal_off = pal_base & pal_mask;
                    let pal_row = &palette[pal_off..pal_off + 16];
                    let mut out_x = 0usize;
                    let mut cur_rx = xscroll;

                    while out_x < width {
                        let seg = (1024 - cur_rx).min(width - out_x);
                        let dst_seg = &mut dst_row[out_x..out_x + seg];
                        let mut idx = 0usize;
                        let mut rx = cur_rx;

                        if (rx & 1) != 0 {
                            let pen = line_rom[rx >> 1] & 0x0F;
                            if !transparency || pen != 15 {
                                dst_seg[0] = pal_row[usize::from(pen)];
                            }
                            idx = 1;
                            rx += 1;
                        }

                        let pairs = (seg - idx) / 2;
                        let byte_start = rx >> 1;
                        let src_bytes = &line_rom[byte_start..byte_start + pairs];
                        let dst_pairs = dst_seg[idx..idx + pairs * 2].as_chunks_mut::<2>().0;
                        if transparency {
                            for (dst_pair, &b) in dst_pairs.iter_mut().zip(src_bytes.iter()) {
                                if b != 0xFF {
                                    let p0 = b >> 4;
                                    if p0 != 15 {
                                        dst_pair[0] = pal_row[usize::from(p0)];
                                    }
                                    let p1 = b & 0x0F;
                                    if p1 != 15 {
                                        dst_pair[1] = pal_row[usize::from(p1)];
                                    }
                                }
                            }
                        } else {
                            for (dst_pair, &b) in dst_pairs.iter_mut().zip(src_bytes.iter()) {
                                dst_pair[0] = pal_row[usize::from(b >> 4)];
                                dst_pair[1] = pal_row[usize::from(b & 0x0F)];
                            }
                        }

                        idx += pairs * 2;
                        rx += pairs * 2;
                        if idx < seg {
                            let pen = line_rom[rx >> 1] >> 4;
                            if !transparency || pen != 15 {
                                dst_seg[idx] = pal_row[usize::from(pen)];
                            }
                        }

                        out_x += seg;
                        cur_rx = (cur_rx + seg) & 0x3FF;
                    }
                } else {
                    for (sx, dst) in dst_row.iter_mut().enumerate() {
                        let rx = (xscroll + sx) & 0x3FF;
                        let b = line_rom[rx >> 1];
                        let pen = if (rx & 1) == 0 { b >> 4 } else { b & 0x0F };
                        if transparency && pen == 15 {
                            continue;
                        }
                        let pal_idx = (pal_base + usize::from(pen)) & pal_mask;
                        *dst = palette[pal_idx];
                    }
                }
            }
        } else {
            // Zoomable F1 GP Star / Wild Pilot road format (jaleco_road.cpp lines 225-288).
            let max_x_fp = ((width as i32) - 1) << 16;
            for sy in vis_y0..vis_y1 {
                let off = sy * 4;
                if off + 3 >= roadram.len() {
                    break;
                }
                let xscroll_raw = roadram[off];
                let pri = ((xscroll_raw >> 12) & 7) as u8;
                if pri < min_pri || pri > max_pri {
                    continue;
                }
                let xzoom = i32::from(roadram[off + 1] & 0x3FF);
                let attr = roadram[off + 2];
                let raw_code = usize::from(roadram[off + 3]);
                let line_code =
                    if lines_pow2 { raw_code & line_mask } else { raw_code % num_lines };
                let color = usize::from((attr >> 8) & 0x3F);

                // Zoom code 0..=0x3FF -> scale 0.0..=2.0 in 16.16 fixed point.
                let xscale = ((xzoom + 1) << 17) / 0x400;
                if xscale <= 0 {
                    continue;
                }
                let xdim = xscale << 6;
                let xscroll = i32::from(xscroll_raw & 0x7FF);
                let mut sx_fp = ((1024 - xscroll) << 16) - ((1024 * xscale) >> 1);
                let tile_xscale = xscale + (1 << 10);
                let line_rom = &road_rom[line_code * 512..(line_code + 1) * 512];
                let dst_row = &mut fb_px[(sy - vis_y0) * width..(sy - vis_y0 + 1) * width];
                let pal_base = self.colorbase + color * 16;

                let mut tile_in_line = 0usize;
                while sx_fp <= max_x_fp && tile_in_line < 16 {
                    let tile_x0 = sx_fp >> 16;
                    let tile_w = (64 * tile_xscale) >> 16;
                    if tile_w > 0 && tile_x0 < width as i32 && tile_x0 + tile_w > 0 {
                        let step = (64 << 16) / tile_w.max(1);
                        let start_px = tile_x0.max(0);
                        let end_px = (tile_x0 + tile_w).min(width as i32);
                        let mut u_fp = (start_px - tile_x0) * step;
                        let tile_byte_base = tile_in_line * 32;
                        let dst_span = &mut dst_row[start_px as usize..end_px as usize];

                        if pal_fast {
                            let pal_off = pal_base & pal_mask;
                            let pal_row = &palette[pal_off..pal_off + 16];
                            if transparency {
                                for dst in dst_span.iter_mut() {
                                    let u = ((u_fp >> 16) as usize).min(63);
                                    let b = line_rom[tile_byte_base + (u >> 1)];
                                    let pen = if (u & 1) == 0 { b >> 4 } else { b & 0x0F };
                                    if pen != 15 {
                                        *dst = pal_row[usize::from(pen)];
                                    }
                                    u_fp += step;
                                }
                            } else {
                                for dst in dst_span.iter_mut() {
                                    let u = ((u_fp >> 16) as usize).min(63);
                                    let b = line_rom[tile_byte_base + (u >> 1)];
                                    let pen = if (u & 1) == 0 { b >> 4 } else { b & 0x0F };
                                    *dst = pal_row[usize::from(pen)];
                                    u_fp += step;
                                }
                            }
                        } else {
                            for dst in dst_span.iter_mut() {
                                let u = ((u_fp >> 16) as usize).min(63);
                                let b = line_rom[tile_byte_base + (u >> 1)];
                                let pen = if (u & 1) == 0 { b >> 4 } else { b & 0x0F };
                                if !(transparency && pen == 15) {
                                    let pal_idx = (pal_base + usize::from(pen)) & pal_mask;
                                    *dst = palette[pal_idx];
                                }
                                u_fp += step;
                            }
                        }
                    }
                    sx_fp += xdim;
                    tile_in_line += 1;
                }
            }
        }
    }
}

/// Jaleco zoomable 16x16x4 sprite generator (`jaleco_zoomspr.cpp`).
#[derive(Clone, Copy, Debug)]
pub struct JalecoZoomSpr {
    /// Base palette index for sprites.
    pub colorbase: usize,
    /// `true` for Big Run sprite RAM layout, `false` for Cisco Heat / F1 GP Star / Scud Hammer.
    pub bigrun_format: bool,
}

#[inline]
const fn zoomspr_shrink(org: i32, fact: u16) -> i32 {
    ((org << 16) * ((fact & 0x01FF) as i32)) >> 7
}

impl JalecoZoomSpr {
    /// Creates a new zoomable sprite renderer configuration.
    #[must_use]
    pub const fn new(colorbase: usize, bigrun_format: bool) -> Self {
        Self { colorbase, bigrun_format }
    }

    /// Draws sprites matching priority range `priority1..=priority2` into `fb`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        spriteram: &[u16],
        sprite_rom: &[u8],
        palette: &[[u8; 4]],
        fb: &mut [u8],
        width: usize,
        vis_y0: usize,
        vis_y1: usize,
        priority1: i32,
        priority2: i32,
    ) {
        if sprite_rom.is_empty() || palette.is_empty() {
            return;
        }
        let num_tiles = sprite_rom.len() / 128;
        if num_tiles == 0 {
            return;
        }
        let tiles_pow2 = num_tiles.is_power_of_two();
        let tile_mask = num_tiles - 1;
        let pal_mask = palette.len() - 1;
        let pal_fast =
            palette.len().is_power_of_two() && palette.len() >= 16 && (self.colorbase & 15) == 0;
        let high_sprites = priority1 >= 16 || priority2 >= 16;
        let p1 = priority1 & 0x0F;
        let p2 = priority2 & 0x0F;
        let min_pri = p1.min(p2);
        let max_pri = p1.max(p2);

        let vis_h = vis_y1.saturating_sub(vis_y0) as i32;
        let fb_px = fb.as_chunks_mut::<4>().0;
        let mut off = 0usize;
        while off + 8 <= spriteram.len() {
            let size = spriteram[off];
            let attr = spriteram[off + 7];
            if (size & 0x1000) != 0 {
                off += 8;
                continue;
            }
            let pri = i32::from((attr >> 8) & 0x07);
            if pri < min_pri || pri > max_pri {
                off += 8;
                continue;
            }
            if high_sprites && (attr & 0x0080) == 0 {
                off += 8;
                continue;
            }

            let w1 = spriteram[off + 1];
            let w2 = spriteram[off + 2];
            let w3 = spriteram[off + 3];
            let w4 = spriteram[off + 4];
            let mut code = usize::from(spriteram[off + 6]);
            off += 8;

            let color = usize::from(attr & 0x007F);
            let shadow = (attr & 0x1000) != 0;
            let xnum = i32::from(size & 0x0F) + 1;
            let ynum = i32::from((size >> 4) & 0x0F) + 1;

            let (xdim, ydim, flipx, flipy, sx_fp, sy_fp) = if self.bigrun_format {
                let yzoom = (w1 >> 8) & 0xFF;
                let xzoom = w1 & 0xFF;
                let xd = zoomspr_shrink(16, xzoom);
                let yd = zoomspr_shrink(16, yzoom);
                if (xd >> 16) == 0 || (yd >> 16) == 0 {
                    continue;
                }
                let fx = (w2 & 0x1000) != 0;
                let fy = (w3 & 0x1000) != 0;
                let sx = (i32::from(((w2 & 0x01FF) as i16) << 7)) >> 7;
                let sy = (i32::from(((w3 & 0x01FF) as i16) << 7)) >> 7;
                (xd, yd, fx, fy, sx << 16, sy << 16)
            } else {
                let xd = zoomspr_shrink(16, w1);
                let yd = zoomspr_shrink(16, w2);
                if (xd >> 16) == 0 || (yd >> 16) == 0 {
                    continue;
                }
                let fx = (w1 & 0x1000) != 0;
                let fy = (w2 & 0x1000) != 0;
                let sx = (i32::from(((w3 & 0x07FF) as i16) << 5)) >> 5;
                let sy = (i32::from(((w4 & 0x07FF) as i16) << 5)) >> 5;
                (xd, yd, fx, fy, sx << 16, (sy << 16) - (yd * ynum))
            };

            let mut xscale = xdim >> 4;
            let mut yscale = ydim >> 4;
            if (xscale & 0xFFFF) != 0 {
                xscale += 1 << 12;
            }
            if (yscale & 0xFFFF) != 0 {
                yscale += 1 << 12;
            }
            let tile_w = (16 * xscale) >> 16;
            let tile_h = (16 * yscale) >> 16;
            if tile_w <= 0 || tile_h <= 0 {
                continue;
            }

            // Whole-sprite screen bounds rejection before per-tile loop.
            let min_dy0 = (sy_fp >> 16) - vis_y0 as i32;
            let max_dy1 = ((sy_fp + (ynum - 1) * ydim) >> 16) - vis_y0 as i32 + tile_h;
            if max_dy1 <= 0 || min_dy0 >= vis_h {
                continue;
            }
            let min_dx0 = sx_fp >> 16;
            let max_dx1 = ((sx_fp + (xnum - 1) * xdim) >> 16) + tile_w;
            if max_dx1 <= 0 || min_dx0 >= width as i32 {
                continue;
            }

            let du = (16 << 16) / tile_w;
            let dv = (16 << 16) / tile_h;
            let pal_base = self.colorbase + color * 16;
            let pal_off = pal_base & pal_mask;

            for ty_step in 0..ynum {
                let ty = if flipy { ynum - 1 - ty_step } else { ty_step };
                let dy0 = ((sy_fp + ty * ydim) >> 16) - vis_y0 as i32;
                if dy0 >= vis_h || dy0 + tile_h <= 0 {
                    code += xnum as usize;
                    continue;
                }
                let py_start = dy0.max(0);
                let py_end = (dy0 + tile_h).min(vis_h);

                for tx_step in 0..xnum {
                    let tx = if flipx { xnum - 1 - tx_step } else { tx_step };
                    let dx0 = (sx_fp + tx * xdim) >> 16;
                    let cur_code = code;
                    code += 1;

                    if dx0 >= width as i32 || dx0 + tile_w <= 0 {
                        continue;
                    }
                    let tile_idx =
                        if tiles_pow2 { cur_code & tile_mask } else { cur_code % num_tiles };
                    let tile_data = &sprite_rom[tile_idx * 128..(tile_idx + 1) * 128];
                    let px_start = dx0.max(0);
                    let px_end = (dx0 + tile_w).min(width as i32);
                    let u_fp_init = (px_start - dx0) * du;

                    let mut v_fp = (py_start - dy0) * dv;
                    let mut cached_src_y = usize::MAX;
                    let mut row_all_trans = false;
                    let mut row_pens = [15u8; 16];

                    for py in py_start..py_end {
                        let raw_v = ((v_fp >> 16) as usize).min(15);
                        let src_y = if flipy { 15 - raw_v } else { raw_v };
                        if src_y != cached_src_y {
                            cached_src_y = src_y;
                            let row_bytes = &tile_data[src_y * 8..src_y * 8 + 8];
                            if row_bytes == [0xFFu8; 8] {
                                row_all_trans = true;
                            } else {
                                row_all_trans = false;
                                if !flipx {
                                    for (k, &b) in row_bytes.iter().enumerate() {
                                        row_pens[k * 2] = b >> 4;
                                        row_pens[k * 2 + 1] = b & 0x0F;
                                    }
                                } else {
                                    for (k, &b) in row_bytes.iter().enumerate() {
                                        row_pens[15 - k * 2] = b >> 4;
                                        row_pens[14 - k * 2] = b & 0x0F;
                                    }
                                }
                            }
                        }

                        if !row_all_trans {
                            let dst_row = (py as usize) * width;
                            let dst_span =
                                &mut fb_px[dst_row + px_start as usize..dst_row + px_end as usize];
                            let mut u_fp = u_fp_init;
                            if pal_fast {
                                let pal_row = &palette[pal_off..pal_off + 16];
                                if !shadow {
                                    for dst in dst_span.iter_mut() {
                                        let pen = row_pens[((u_fp >> 16) as usize).min(15)];
                                        if pen != 15 {
                                            *dst = pal_row[usize::from(pen)];
                                        }
                                        u_fp += du;
                                    }
                                } else {
                                    for dst in dst_span.iter_mut() {
                                        let pen = row_pens[((u_fp >> 16) as usize).min(15)];
                                        if pen != 15 {
                                            if pen == 0 {
                                                dst[0] >>= 1;
                                                dst[1] >>= 1;
                                                dst[2] >>= 1;
                                                dst[3] = 0xFF;
                                            } else {
                                                *dst = pal_row[usize::from(pen)];
                                            }
                                        }
                                        u_fp += du;
                                    }
                                }
                            } else {
                                for dst in dst_span.iter_mut() {
                                    let pen = row_pens[((u_fp >> 16) as usize).min(15)];
                                    if pen != 15 {
                                        if pen == 0 && shadow {
                                            dst[0] >>= 1;
                                            dst[1] >>= 1;
                                            dst[2] >>= 1;
                                            dst[3] = 0xFF;
                                        } else {
                                            let pal_idx = (pal_base + usize::from(pen)) & pal_mask;
                                            *dst = palette[pal_idx];
                                        }
                                    }
                                    u_fp += du;
                                }
                            }
                        }
                        v_fp += dv;
                    }
                }
            }
        }
    }
}

/// Gate array variant used on `bigrun` and `cischeat` sound 68000 CPUs (`ms1_gatearray.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateArrayKind {
    /// No sound ROM scrambling or handshake overlay (`f1gpstar`, `f1gpstr2`, `wildplt`).
    None,
    /// NEC uPD65006 gate array (`bigrun`).
    D65006,
    /// Jaleco GS-88000 gate array (`cischeat`).
    Gs88000,
}

const D65006_SEQ: [u16; 5] = [0x0000, 0x0055, 0x00AA, 0x00FF, 0x835D];
const GS88000_SEQ: [u16; 5] = [0x00FF, 0x0055, 0x00AA, 0x0000, 0x889E];

/// Helper implementing MAME's `bitswap<16>` (MSB-first bit positions).
#[inline]
const fn bitswap16(x: u16, pos: [u8; 16]) -> u16 {
    let mut out = 0u16;
    let mut i = 0usize;
    while i < 16 {
        if ((x >> pos[i]) & 1) != 0 {
            out |= 1 << (15 - i);
        }
        i += 1;
    }
    out
}

/// Mega System 1 sound CPU gate array (ROM descrambling + 0x40-byte handshake overlay).
#[derive(Clone, Debug)]
pub struct Ms1GateArray {
    kind: GateArrayKind,
    hs_active: bool,
    hs_ram: [u16; 8],
}

impl Ms1GateArray {
    /// Creates a new gate array instance of `kind`.
    #[must_use]
    pub const fn new(kind: GateArrayKind) -> Self {
        Self { kind, hs_active: false, hs_ram: [0; 8] }
    }

    /// Resets handshake overlay state.
    pub fn reset(&mut self) {
        self.hs_active = false;
        self.hs_ram = [0; 8];
    }

    /// Descrambles the big-endian sound 68000 ROM in place according to `self.kind`.
    pub fn decode_rom(&self, rom: &mut [u8]) {
        if self.kind == GateArrayKind::None {
            return;
        }
        let words = (rom.len().min(0x40000)) / 2;
        for i in 0..words {
            let x = u16::from_be_bytes([rom[i * 2], rom[i * 2 + 1]]);
            let y = match self.kind {
                GateArrayKind::D65006 => {
                    let b0 = || {
                        bitswap16(
                            x,
                            [
                                0xD, 0xE, 0xF, 0x0, 0x1, 0x8, 0x9, 0xA, 0xB, 0xC, 0x5, 0x6, 0x7,
                                0x2, 0x3, 0x4,
                            ],
                        )
                    };
                    let b1 = || {
                        bitswap16(
                            x,
                            [
                                0xF, 0xD, 0xB, 0x9, 0x7, 0x5, 0x3, 0x1, 0xE, 0xC, 0xA, 0x8, 0x6,
                                0x4, 0x2, 0x0,
                            ],
                        )
                    };
                    let b2 = || {
                        bitswap16(
                            x,
                            [
                                0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xB, 0xA, 0x9, 0x8, 0xF,
                                0xE, 0xD, 0xC,
                            ],
                        )
                    };
                    if i < 0x08000 / 2 {
                        if (i | (0x248 / 2)) != i { b0() } else { b1() }
                    } else if i < 0x10000 / 2 {
                        b2()
                    } else if i < 0x18000 / 2 {
                        if (i | (0x248 / 2)) != i { b0() } else { b1() }
                    } else if i < 0x20000 / 2 {
                        b1()
                    } else {
                        b2()
                    }
                }
                GateArrayKind::Gs88000 => {
                    let b0 = || {
                        bitswap16(
                            x,
                            [
                                0xD, 0xE, 0xF, 0x0, 0xA, 0x9, 0x8, 0x1, 0x6, 0x5, 0xC, 0xB, 0x7,
                                0x2, 0x3, 0x4,
                            ],
                        )
                    };
                    let b1 = || {
                        bitswap16(
                            x,
                            [
                                0xF, 0xD, 0xB, 0x9, 0x7, 0x5, 0x3, 0x1, 0x8, 0xA, 0xC, 0xE, 0x0,
                                0x2, 0x4, 0x6,
                            ],
                        )
                    };
                    let b2 = || {
                        bitswap16(
                            x,
                            [
                                0x4, 0x5, 0x6, 0x7, 0x0, 0x1, 0x2, 0x3, 0xB, 0xA, 0x9, 0x8, 0xF,
                                0xE, 0xD, 0xC,
                            ],
                        )
                    };
                    if i < 0x08000 / 2 {
                        if (i | (0x248 / 2)) != i { b0() } else { b1() }
                    } else if i < 0x10000 / 2 {
                        b2()
                    } else if i < 0x18000 / 2 {
                        if (i | (0x248 / 2)) != i { b0() } else { b1() }
                    } else if i < 0x20000 / 2 {
                        b1()
                    } else {
                        b2()
                    }
                }
                GateArrayKind::None => x,
            };
            let bytes = y.to_be_bytes();
            rom[i * 2] = bytes[0];
            rom[i * 2 + 1] = bytes[1];
        }
    }

    const fn seq(&self) -> Option<&'static [u16; 5]> {
        match self.kind {
            GateArrayKind::D65006 => Some(&D65006_SEQ),
            GateArrayKind::Gs88000 => Some(&GS88000_SEQ),
            GateArrayKind::None => None,
        }
    }

    /// Reads a 16-bit word from the sound ROM space (`0x00000..=0x3FFFE`), returning the
    /// handshake overlay value when active at the matched 0x40-byte window.
    #[inline]
    #[must_use]
    pub fn read_rom_word(&self, rom: &[u8], byte_addr: u32) -> u16 {
        let a = (byte_addr & 0x3FFFE) as usize;
        if let Some(seq) = self.seq()
            && self.hs_active
            && ((usize::from(self.hs_ram[4]) << 6) & 0x3FFC0) == (a & 0x3FFC0)
        {
            return seq[4];
        }
        if a + 1 < rom.len() { u16::from_be_bytes([rom[a], rom[a + 1]]) } else { 0xFFFF }
    }

    /// Handles a write to the `0x20000..=0x2FFFF` handshake space.
    #[inline]
    pub fn write_overlay(&mut self, word_offset: usize, val: u16, mask: u16) {
        let Some(seq) = self.seq() else {
            return;
        };
        let idx = word_offset & 7;
        self.hs_ram[idx] = (self.hs_ram[idx] & !mask) | (val & mask);
        let matched = self.hs_ram[0] == seq[0]
            && self.hs_ram[1] == seq[1]
            && self.hs_ram[2] == seq[2]
            && self.hs_ram[3] == seq[3];
        self.hs_active = matched && idx == 4;
    }

    /// Serializes or restores gate array overlay state.
    pub fn state(&mut self, io: &mut StateIo) {
        self.hs_active.state(io);
        state_u16_slice(&mut self.hs_ram, io);
    }
}
