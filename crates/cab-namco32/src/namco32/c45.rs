//! Namco C45 road generator ASIC.
//!
//! Used by Namco System 2 driving boards (`finallap`, `finalap2`, `finalap3`, `fourtrax`,
//! `suzuka8h`, `suzuk8h2`, `dirtfoxj`, `luckywld`). Renders a 64x512 tilemap of dynamic
//! 16x16x2bpp RAM tiles with per-scanline horizontal scroll, priority, source line select,
//! zoom factor, and optional 256-byte CLUT PROM remapping.
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namco_c45road.h` / `namco_c45road.cpp`

use forge_state::{StateIo, Stateful};

use super::c116::ClipRect;

const ROAD_COLS: usize = 64;
const ROAD_ROWS: usize = 512;
const ROAD_TILE_SIZE: usize = 16;
const ROAD_TILEMAP_WIDTH: u32 = (ROAD_COLS * ROAD_TILE_SIZE) as u32; // 1024
const ROAD_TILEMAP_HEIGHT: u32 = (ROAD_ROWS * ROAD_TILE_SIZE) as u32; // 8192
const ROAD_TILE_WORDS: usize = 32; // 64 bytes per 16x16x2bpp tile
const ROAD_MAX_TILES: usize = 0x7D00 / ROAD_TILE_WORDS; // 1000 tiles

/// Sign-extends the low `bits` of `val` into `i32`.
#[inline]
const fn sext(val: u32, bits: u32) -> i32 {
    let shift = 32 - bits;
    ((val << shift) as i32) >> shift
}

/// Namco C45 road generator state.
#[derive(Clone, Debug)]
pub struct NamcoC45Road {
    /// Road tilemap RAM (`0x00000..=0x0FFFF` = `0x8000` words, 64x512 tiles).
    pub tmapram: Vec<u16>,
    /// Dynamic 16x16x2bpp tile RAM (`0x10000..=0x1F9FF` = `0x7D00` words).
    pub tileram: Vec<u16>,
    /// Per-scanline attributes RAM (`0x1FA00..=0x1FFFF` = `0x300` words).
    pub lineram: [u16; 0x300],
    /// Decoded 16x16 linear pixel cache (`256` bytes per tile, values `0..=3`).
    tile_pixels: Vec<u8>,
    /// Horizontal placement offset (`m_xoffset` in MAME; `0` on System 2).
    pub xoffset: i32,
}

impl Default for NamcoC45Road {
    fn default() -> Self {
        Self::new(0)
    }
}

impl NamcoC45Road {
    /// Creates a freshly cleared Namco C45 road generator.
    #[must_use]
    pub fn new(xoffset: i32) -> Self {
        Self {
            tmapram: vec![0; 0x8000],
            tileram: vec![0; 0x7D00],
            lineram: [0; 0x300],
            tile_pixels: vec![0; ROAD_MAX_TILES * 256],
            xoffset,
        }
    }

    /// Resets road tilemap, tile RAM, line RAM, and decoded tile cache.
    pub fn reset(&mut self) {
        self.tmapram.fill(0);
        self.tileram.fill(0);
        self.lineram.fill(0);
        self.tile_pixels.fill(0);
    }

    /// Decodes a single 16x16x2bpp tile from `tileram` into `tile_pixels`.
    fn decode_tile(&mut self, tile: usize) {
        if tile >= ROAD_MAX_TILES {
            return;
        }
        let src_base = tile * ROAD_TILE_WORDS;
        let dst_base = tile * 256;
        for row in 0..16usize {
            let w0 = self.tileram[src_base + row * 2];
            let w1 = self.tileram[src_base + row * 2 + 1];
            let p0_l = (w0 >> 8) as u8;
            let p1_l = (w0 & 0xFF) as u8;
            let p0_r = (w1 >> 8) as u8;
            let p1_r = (w1 & 0xFF) as u8;
            let dst_row = dst_base + row * 16;
            for bit in 0..8usize {
                let shift = 7 - bit;
                self.tile_pixels[dst_row + bit] =
                    (((p0_l >> shift) & 1) << 1) | ((p1_l >> shift) & 1);
                self.tile_pixels[dst_row + 8 + bit] =
                    (((p0_r >> shift) & 1) << 1) | ((p1_r >> shift) & 1);
            }
        }
    }

    /// Rebuilds the entire decoded tile pixel cache (called after savestate restore).
    pub fn decode_all_tiles(&mut self) {
        for tile in 0..ROAD_MAX_TILES {
            self.decode_tile(tile);
        }
    }

    /// Reads a 16-bit word from the C45 128 KiB space (`word_offset` in `0x0000..=0xFFFF`).
    #[inline]
    #[must_use]
    pub fn read_u16(&self, word_offset: usize) -> u16 {
        let off = word_offset & 0xFFFF;
        if off < 0x8000 {
            self.tmapram[off]
        } else if off < 0xFD00 {
            self.tileram[off - 0x8000]
        } else {
            self.lineram[off - 0xFD00]
        }
    }

    /// Writes a 16-bit word to the C45 128 KiB space (`word_offset` in `0x0000..=0xFFFF`).
    #[inline]
    pub fn write_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let off = word_offset & 0xFFFF;
        if off < 0x8000 {
            self.tmapram[off] = (self.tmapram[off] & !mask) | (data & mask);
        } else if off < 0xFD00 {
            let idx = off - 0x8000;
            let next = (self.tileram[idx] & !mask) | (data & mask);
            if self.tileram[idx] != next {
                self.tileram[idx] = next;
                self.decode_tile(idx / ROAD_TILE_WORDS);
            }
        } else {
            let idx = off - 0xFD00;
            self.lineram[idx] = (self.lineram[idx] & !mask) | (data & mask);
        }
    }

    /// Renders all road scanlines matching `pri` (`0..=15`) into `pen_buf` and `pri_buf`.
    ///
    /// `clut` is the optional 256-byte road CLUT ROM (empty slice disables CLUT remapping).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_priority(
        &self,
        clut: &[u8],
        width: usize,
        clip: ClipRect,
        pri: u8,
        prival: u8,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
    ) {
        if clip.is_empty() {
            return;
        }
        let has_clut = clut.len() >= 256;
        let yscroll = u32::from(self.lineram[0x1FF]);

        for y in clip.min_y..=clip.max_y {
            let line_idx = (y + 15) as usize;
            if line_idx >= 0x100 {
                continue;
            }
            let attr = self.lineram[line_idx];
            if ((attr >> 12) as u8) != pri {
                continue;
            }
            let zoomx = u32::from(self.lineram[0x200 + line_idx] & 0x03FF);
            if zoomx == 0 {
                continue;
            }
            let dsourcex = (ROAD_TILEMAP_WIDTH << 16) / zoomx;
            if dsourcex == 0 {
                continue;
            }

            let sourcey = (u32::from(self.lineram[0x100 + line_idx]).wrapping_add(yscroll))
                & (ROAD_TILEMAP_HEIGHT - 1);
            let tile_row = (sourcey >> 4) as usize;
            let fine_y = (sourcey & 15) as usize;
            let tmap_row = tile_row * ROAD_COLS;

            let mut screenx = sext(u32::from(attr & 0x0FFF), 12) + self.xoffset;
            let mut numpixels = (((44 * ROAD_TILE_SIZE as u32) << 16) / dsourcex) as i32;
            let mut sourcex = 0u32;

            if screenx < clip.min_x {
                let skip = clip.min_x - screenx;
                numpixels -= skip;
                sourcex = sourcex.wrapping_add(dsourcex.wrapping_mul(skip as u32));
                screenx = clip.min_x;
            }
            let right_over = (screenx + numpixels) - (clip.max_x + 1);
            if right_over > 0 {
                numpixels -= right_over;
            }
            if numpixels <= 0 {
                continue;
            }

            let dst_row = (y as usize) * width;
            let mut cached_col = usize::MAX;
            let mut cached_tile_row = 0usize;
            let mut cached_color_base = 0x0F00u16;

            for sx_u in (screenx as usize..).take(numpixels as usize) {
                let px_x = (sourcex >> 16) as usize & 1023;
                let col = px_x >> 4;
                if col != cached_col {
                    cached_col = col;
                    let entry = self.tmapram[tmap_row + col];
                    let tile = usize::from(entry & 0x03FF) % ROAD_MAX_TILES;
                    let color = (entry >> 10) & 0x3F;
                    cached_tile_row = tile * 256 + fine_y * 16;
                    cached_color_base = 0x0F00 | (color << 2);
                }
                let pix = u16::from(self.tile_pixels[cached_tile_row + (px_x & 15)]);
                let mut pen = cached_color_base | pix;
                if has_clut {
                    pen = (pen & 0xFF00) | u16::from(clut[usize::from(pen & 0xFF)]);
                }
                pen_buf[dst_row + sx_u] = pen;
                pri_buf[dst_row + sx_u] = prival;
                sourcex = sourcex.wrapping_add(dsourcex);
            }
        }
    }
}

impl Stateful for NamcoC45Road {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C45R", 1, |io, _| {
            for w in &mut self.tmapram {
                w.state(io);
            }
            for w in &mut self.tileram {
                w.state(io);
            }
            for w in &mut self.lineram {
                w.state(io);
            }
            if io.loading() {
                self.decode_all_tiles();
            }
        });
    }
}
