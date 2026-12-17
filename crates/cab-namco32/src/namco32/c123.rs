//! Namco C123 6-layer tilemap generator (4 scrolling + 2 fixed layers).
//!
//! Shared across Namco System 2 (`namcos2`) and Namco System NB-1/NB-2 (`namconb1`).
//! Renders 8x8 8bpp tiles with an external 1bpp mask ROM in horizontal 8-pixel tile spans,
//! using power-of-two bitmasking and early-out transparent row checks.
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namco_c123tmap.h` / `namco_c123tmap.cpp`

use forge_state::{StateIo, Stateful};

use super::c116::ClipRect;

/// Namco C123 6-layer tilemap controller.
#[derive(Clone, Debug)]
pub struct NamcoC123 {
    /// Tilemap VRAM (`0x10000` words = 128 KiB, or `0x8000` words when `tmap3_half_height`).
    pub vram: Vec<u16>,
    /// Control registers (`0x20` words = 64 bytes: scroll X/Y, priority/enable, palette).
    pub control: [u16; 0x20],
    /// Global flip X/Y flag controlled by bit 15 of control word `0x01` (byte offset `0x02`).
    pub flip_screen: bool,
    /// Per-layer enable flags (`control[0x10 + i]` bit 3 clear = enabled).
    pub layer_enabled: [bool; 6],
    /// Per-layer palette pen offset (`((control[0x18 + i] & 7) << 8) + color_base`).
    pub layer_pal_offset: [u16; 6],
    /// Per-layer scroll X (layers `0..4`).
    pub scroll_x: [i32; 4],
    /// Per-layer scroll Y (layers `0..4`).
    pub scroll_y: [i32; 4],
    /// Base palette pen offset configured by the host board.
    pub color_base: u16,
    /// Board-specific X scroll offset (`m_xoffs` in MAME).
    pub xoffs: i32,
    /// Board-specific Y scroll offset (`m_yoffs` in MAME).
    pub yoffs: i32,
    /// True when layer 3 is 64x32 instead of 64x64 (System 1 mode; false on S2/NB1).
    pub tmap3_half_height: bool,
}

impl Default for NamcoC123 {
    fn default() -> Self {
        Self::new(0, 0, 0, false)
    }
}

impl NamcoC123 {
    /// Creates a new Namco C123 tilemap generator.
    #[must_use]
    pub fn new(color_base: u16, xoffs: i32, yoffs: i32, tmap3_half_height: bool) -> Self {
        let vram_words = if tmap3_half_height { 0x8000 } else { 0x10000 };
        Self {
            vram: vec![0; vram_words],
            control: [0; 0x20],
            flip_screen: false,
            layer_enabled: [true; 6],
            layer_pal_offset: [color_base; 6],
            scroll_x: [0; 4],
            scroll_y: [0; 4],
            color_base,
            xoffs,
            yoffs,
            tmap3_half_height,
        }
    }

    /// Resets VRAM and control registers to power-on state.
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.control.fill(0);
        self.flip_screen = false;
        self.layer_enabled = [true; 6];
        self.layer_pal_offset = [self.color_base; 6];
        self.scroll_x = [0; 4];
        self.scroll_y = [0; 4];
    }

    /// Recomputes derived enable, palette, flip, and scroll fields from `self.control`.
    pub fn sync_from_control(&mut self) {
        self.flip_screen = (self.control[0x01] & 0x8000) != 0;
        for i in 0..6 {
            self.layer_enabled[i] = (self.control[0x10 + i] & 0x0008) == 0;
            self.layer_pal_offset[i] =
                ((self.control[0x18 + i] & 0x0007) << 8).wrapping_add(self.color_base);
        }
        for i in 0..4 {
            let raw_x = i32::from(self.control[i * 4 + 1] & 0x01FF);
            let raw_y = i32::from(self.control[i * 4 + 3] & 0x01FF);
            if self.flip_screen {
                self.scroll_x[i] = -raw_x;
                self.scroll_y[i] = -raw_y;
            } else {
                self.scroll_x[i] = raw_x;
                self.scroll_y[i] = raw_y;
            }
        }
    }

    /// Reads a 16-bit word from tilemap VRAM.
    #[inline]
    #[must_use]
    pub fn read_vram_u16(&self, word_offset: usize) -> u16 {
        self.vram[word_offset & (self.vram.len() - 1)]
    }

    /// Writes a 16-bit word to tilemap VRAM with an optional byte mask (`0xFFFF`, `0xFF00`, `0x00FF`).
    #[inline]
    pub fn write_vram_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & (self.vram.len() - 1);
        self.vram[idx] = (self.vram[idx] & !mask) | (data & mask);
    }

    /// Reads a byte from tilemap VRAM (big-endian).
    #[inline]
    #[must_use]
    pub fn read_vram_u8(&self, byte_offset: usize) -> u8 {
        let word = self.read_vram_u16(byte_offset >> 1);
        if (byte_offset & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    /// Writes a byte to tilemap VRAM (big-endian).
    #[inline]
    pub fn write_vram_u8(&mut self, byte_offset: usize, val: u8) {
        if (byte_offset & 1) == 0 {
            self.write_vram_u16(byte_offset >> 1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_vram_u16(byte_offset >> 1, u16::from(val), 0x00FF);
        }
    }

    /// Reads a 16-bit control register (`word_offset & 0x1F`).
    #[inline]
    #[must_use]
    pub fn read_control_u16(&self, word_offset: usize) -> u16 {
        self.control[word_offset & 0x1F]
    }

    /// Writes a 16-bit control register (`word_offset & 0x1F`) with write mask.
    #[inline]
    pub fn write_control_u16(&mut self, word_offset: usize, data: u16, mask: u16) {
        let off = word_offset & 0x1F;
        let old = self.control[off];
        let next = (old & !mask) | (data & mask);
        if old == next {
            return;
        }
        self.control[off] = next;

        if (0x10..=0x15).contains(&off) {
            self.layer_enabled[off & 7] = (next & 0x0008) == 0;
        } else if (0x18..=0x1D).contains(&off) {
            self.layer_pal_offset[off & 7] = ((next & 0x0007) << 8).wrapping_add(self.color_base);
        } else if off < 0x10 && (off & 1) != 0 {
            if off == 0x01 {
                let new_flip = (next & 0x8000) != 0;
                if new_flip != self.flip_screen {
                    self.flip_screen = new_flip;
                    for i in 0..4 {
                        let rx = i32::from(self.control[i * 4 + 1] & 0x01FF);
                        let ry = i32::from(self.control[i * 4 + 3] & 0x01FF);
                        self.scroll_x[i] = if new_flip { -rx } else { rx };
                        self.scroll_y[i] = if new_flip { -ry } else { ry };
                    }
                    return;
                }
            }
            let raw = i32::from(next & 0x01FF);
            let val = if self.flip_screen { -raw } else { raw };
            let layer = off >> 2;
            if (off & 2) != 0 {
                self.scroll_y[layer] = val;
            } else {
                self.scroll_x[layer] = val;
            }
        }
    }

    /// Reads an 8-bit control register (big-endian view of the 16-bit control array).
    #[inline]
    #[must_use]
    pub fn read_control_u8(&self, byte_offset: usize) -> u8 {
        let word = self.read_control_u16(byte_offset >> 1);
        if (byte_offset & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    /// Writes an 8-bit control register (big-endian view of the 16-bit control array).
    #[inline]
    pub fn write_control_u8(&mut self, byte_offset: usize, val: u8) {
        if (byte_offset & 1) == 0 {
            self.write_control_u16(byte_offset >> 1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_control_u16(byte_offset >> 1, u16::from(val), 0x00FF);
        }
    }

    /// Draws all enabled tilemap layers matching hardware priority `pri` (`0..=7`) into
    /// `pen_buf` and `pri_buf` (`width x height`), writing `prival` into `pri_buf`.
    ///
    /// - `gfx_rom`: raw 8x8x8bpp tile ROM (64 bytes per tile, 1 byte per pixel).
    /// - `mask_rom`: raw 8x8x1bpp mask ROM (8 bytes per tile, bit 7 = leftmost pixel, 1 = opaque).
    /// - `tile_cb`: maps a 16-bit VRAM word to `(tile_code, mask_code)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_priority<F>(
        &self,
        gfx_rom: &[u8],
        mask_rom: &[u8],
        width: usize,
        clip: ClipRect,
        pri: u8,
        prival: u8,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
        tile_cb: F,
    ) where
        F: Fn(u16) -> (usize, usize),
    {
        if clip.is_empty() || gfx_rom.len() < 64 || mask_rom.len() < 8 {
            return;
        }
        let tile_count = gfx_rom.len() >> 6;
        let mask_count = mask_rom.len() >> 3;
        let tile_pow2 = tile_count.is_power_of_two();
        let mask_pow2 = mask_count.is_power_of_two();
        let tile_mask = tile_count.wrapping_sub(1);
        let mask_mask = mask_count.wrapping_sub(1);

        const SCROLL_ADJ: [i32; 4] = [4, 2, 1, 0];

        for layer in 0..6usize {
            if !self.layer_enabled[layer] || ((self.control[0x10 + layer] & 7) as u8) != pri {
                continue;
            }
            let pal_offset = self.layer_pal_offset[layer];

            if layer < 4 {
                let vram_base = layer << 12;
                let rows = if layer == 3 && self.tmap3_half_height { 32usize } else { 64usize };
                let row_mask = rows - 1;
                let map_h_mask = (rows * 8) - 1;
                let dx = 44 + SCROLL_ADJ[layer];
                let scrolldx =
                    if self.flip_screen { self.xoffs + 288 + dx } else { self.xoffs - dx };
                let scrolldy =
                    if self.flip_screen { self.yoffs + 224 + 24 } else { self.yoffs - 24 };
                let base_sx = self.scroll_x[layer] - scrolldx;
                let base_sy = self.scroll_y[layer] - scrolldy;

                if !self.flip_screen {
                    self.draw_scrolling_unflipped(
                        vram_base, row_mask, map_h_mask, base_sx, base_sy, pal_offset, prival,
                        width, clip, gfx_rom, mask_rom, tile_count, mask_count, tile_pow2,
                        mask_pow2, tile_mask, mask_mask, pen_buf, pri_buf, &tile_cb,
                    );
                } else {
                    self.draw_scrolling_flipped(
                        vram_base, rows, base_sx, base_sy, pal_offset, prival, width, clip,
                        gfx_rom, mask_rom, tile_count, mask_count, tile_pow2, mask_pow2, tile_mask,
                        mask_mask, pen_buf, pri_buf, &tile_cb,
                    );
                }
            } else {
                let vram_base = if self.tmap3_half_height {
                    if layer == 4 { 0x3808 } else { 0x3C08 }
                } else if layer == 4 {
                    0x4008
                } else {
                    0x4408
                };
                self.draw_fixed(
                    vram_base, pal_offset, prival, width, clip, gfx_rom, mask_rom, tile_count,
                    mask_count, tile_pow2, mask_pow2, tile_mask, mask_mask, pen_buf, pri_buf,
                    &tile_cb,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_scrolling_unflipped<F>(
        &self,
        vram_base: usize,
        row_mask: usize,
        map_h_mask: usize,
        base_sx: i32,
        base_sy: i32,
        pal_offset: u16,
        prival: u8,
        width: usize,
        clip: ClipRect,
        gfx_rom: &[u8],
        mask_rom: &[u8],
        tile_count: usize,
        mask_count: usize,
        tile_pow2: bool,
        mask_pow2: bool,
        tile_mask: usize,
        mask_mask: usize,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
        tile_cb: &F,
    ) where
        F: Fn(u16) -> (usize, usize),
    {
        let min_x = clip.min_x as usize;
        let max_x_excl = (clip.max_x + 1) as usize;
        let min_y = clip.min_y as usize;
        let max_y_excl = (clip.max_y + 1) as usize;

        for y in min_y..max_y_excl {
            let map_y = (y as i32 + base_sy) as usize & map_h_mask;
            let tile_row = (map_y >> 3) & row_mask;
            let fine_y = map_y & 7;
            let vram_row = vram_base + (tile_row << 6);
            let dst_row = y * width;

            let mut x = min_x;
            while x < max_x_excl {
                let map_x = (x as i32 + base_sx) as usize & 511;
                let tile_col = map_x >> 3;
                let fine_x = map_x & 7;
                let run = (8 - fine_x).min(max_x_excl - x);

                let code = self.vram[vram_row + tile_col];
                let (mut tile, mut mask) = tile_cb(code);
                mask = if mask_pow2 { mask & mask_mask } else { mask % mask_count };
                let mask_byte = mask_rom[(mask << 3) + fine_y];

                if mask_byte != 0 {
                    tile = if tile_pow2 { tile & tile_mask } else { tile % tile_count };
                    let gfx_row =
                        &gfx_rom[(tile << 6) + (fine_y << 3)..(tile << 6) + (fine_y << 3) + 8];
                    let dst_pen = &mut pen_buf[dst_row + x..dst_row + x + run];
                    let dst_pri = &mut pri_buf[dst_row + x..dst_row + x + run];

                    if mask_byte == 0xFF {
                        for i in 0..run {
                            dst_pen[i] = pal_offset.wrapping_add(u16::from(gfx_row[fine_x + i]));
                            dst_pri[i] = prival;
                        }
                    } else {
                        for i in 0..run {
                            let px = fine_x + i;
                            if (mask_byte & (0x80 >> px)) != 0 {
                                dst_pen[i] = pal_offset.wrapping_add(u16::from(gfx_row[px]));
                                dst_pri[i] = prival;
                            }
                        }
                    }
                }
                x += run;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_scrolling_flipped<F>(
        &self,
        vram_base: usize,
        rows: usize,
        base_sx: i32,
        base_sy: i32,
        pal_offset: u16,
        prival: u8,
        width: usize,
        clip: ClipRect,
        gfx_rom: &[u8],
        mask_rom: &[u8],
        tile_count: usize,
        mask_count: usize,
        tile_pow2: bool,
        mask_pow2: bool,
        tile_mask: usize,
        mask_mask: usize,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
        tile_cb: &F,
    ) where
        F: Fn(u16) -> (usize, usize),
    {
        let map_h = (rows * 8) as i32;
        let map_h_mask = (rows * 8) - 1;
        let min_x = clip.min_x as usize;
        let max_x_excl = (clip.max_x + 1) as usize;
        let min_y = clip.min_y as usize;
        let max_y_excl = (clip.max_y + 1) as usize;

        for y in min_y..max_y_excl {
            let map_y = (map_h - 1 - (y as i32) - base_sy) as usize & map_h_mask;
            let tile_row = map_y >> 3;
            let fine_y = map_y & 7;
            let vram_row = vram_base + (tile_row << 6);
            let dst_row = y * width;

            let mut x = min_x;
            while x < max_x_excl {
                let map_x = (511 - (x as i32) - base_sx) as usize & 511;
                let tile_col = map_x >> 3;
                let fine_x = map_x & 7;
                let run = (fine_x + 1).min(max_x_excl - x);

                let code = self.vram[vram_row + tile_col];
                let (mut tile, mut mask) = tile_cb(code);
                mask = if mask_pow2 { mask & mask_mask } else { mask % mask_count };
                let mask_byte = mask_rom[(mask << 3) + fine_y];

                if mask_byte != 0 {
                    tile = if tile_pow2 { tile & tile_mask } else { tile % tile_count };
                    let gfx_row =
                        &gfx_rom[(tile << 6) + (fine_y << 3)..(tile << 6) + (fine_y << 3) + 8];
                    let dst_pen = &mut pen_buf[dst_row + x..dst_row + x + run];
                    let dst_pri = &mut pri_buf[dst_row + x..dst_row + x + run];

                    if mask_byte == 0xFF {
                        for i in 0..run {
                            dst_pen[i] = pal_offset.wrapping_add(u16::from(gfx_row[fine_x - i]));
                            dst_pri[i] = prival;
                        }
                    } else {
                        for i in 0..run {
                            let px = fine_x - i;
                            if (mask_byte & (0x80 >> px)) != 0 {
                                dst_pen[i] = pal_offset.wrapping_add(u16::from(gfx_row[px]));
                                dst_pri[i] = prival;
                            }
                        }
                    }
                }
                x += run;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_fixed<F>(
        &self,
        vram_base: usize,
        pal_offset: u16,
        prival: u8,
        width: usize,
        clip: ClipRect,
        gfx_rom: &[u8],
        mask_rom: &[u8],
        tile_count: usize,
        mask_count: usize,
        tile_pow2: bool,
        mask_pow2: bool,
        tile_mask: usize,
        mask_mask: usize,
        pen_buf: &mut [u16],
        pri_buf: &mut [u8],
        tile_cb: &F,
    ) where
        F: Fn(u16) -> (usize, usize),
    {
        // Fixed layers are 36x28 tiles = 288x224 pixels, positioned at (xoffs, yoffs).
        let min_x = clip.min_x;
        let max_x = clip.max_x;
        let min_y = clip.min_y;
        let max_y = clip.max_y;

        for y in min_y..=max_y {
            let local_y = if self.flip_screen { 223 - (y - self.yoffs) } else { y - self.yoffs };
            if !(0..224).contains(&local_y) {
                continue;
            }
            let tile_row = (local_y >> 3) as usize;
            let fine_y = (local_y & 7) as usize;
            let vram_row = vram_base + tile_row * 36;
            let dst_row = (y as usize) * width;

            let mut x = min_x;
            while x <= max_x {
                let local_x =
                    if self.flip_screen { 287 - (x - self.xoffs) } else { x - self.xoffs };
                if !(0..288).contains(&local_x) {
                    x += 1;
                    continue;
                }
                let tile_col = (local_x >> 3) as usize;
                let fine_x = (local_x & 7) as usize;
                let max_rem = (max_x - x + 1) as usize;
                let run = if self.flip_screen {
                    (fine_x + 1).min(max_rem)
                } else {
                    (8 - fine_x).min(max_rem)
                };

                let code = self.vram[vram_row + tile_col];
                let (mut tile, mut mask) = tile_cb(code);
                mask = if mask_pow2 { mask & mask_mask } else { mask % mask_count };
                let mask_byte = mask_rom[(mask << 3) + fine_y];

                if mask_byte != 0 {
                    tile = if tile_pow2 { tile & tile_mask } else { tile % tile_count };
                    let gfx_row =
                        &gfx_rom[(tile << 6) + (fine_y << 3)..(tile << 6) + (fine_y << 3) + 8];
                    let xu = x as usize;
                    let dst_pen = &mut pen_buf[dst_row + xu..dst_row + xu + run];
                    let dst_pri = &mut pri_buf[dst_row + xu..dst_row + xu + run];

                    if !self.flip_screen {
                        if mask_byte == 0xFF {
                            for i in 0..run {
                                dst_pen[i] =
                                    pal_offset.wrapping_add(u16::from(gfx_row[fine_x + i]));
                                dst_pri[i] = prival;
                            }
                        } else {
                            for i in 0..run {
                                let px = fine_x + i;
                                if (mask_byte & (0x80 >> px)) != 0 {
                                    dst_pen[i] = pal_offset.wrapping_add(u16::from(gfx_row[px]));
                                    dst_pri[i] = prival;
                                }
                            }
                        }
                    } else if mask_byte == 0xFF {
                        for i in 0..run {
                            dst_pen[i] = pal_offset.wrapping_add(u16::from(gfx_row[fine_x - i]));
                            dst_pri[i] = prival;
                        }
                    } else {
                        for i in 0..run {
                            let px = fine_x - i;
                            if (mask_byte & (0x80 >> px)) != 0 {
                                dst_pen[i] = pal_offset.wrapping_add(u16::from(gfx_row[px]));
                                dst_pri[i] = prival;
                            }
                        }
                    }
                }
                x += run as i32;
            }
        }
    }
}

impl Stateful for NamcoC123 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C123", 1, |io, _| {
            for w in &mut self.vram {
                w.state(io);
            }
            for c in &mut self.control {
                c.state(io);
            }
            if io.loading() {
                self.sync_from_control();
            }
        });
    }
}
