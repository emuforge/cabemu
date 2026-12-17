//! Cave 1st-Gen 68000 video ASICs: NEC 038 tilemap generator (up to 4 layers)
//! and NEC 013 zooming/non-zooming sprite generator.
//!
//! Hardware register layouts, pixel bit-packing, priority ordering, and sprite
//! ROM decryptions are derived from audited MAME `mame0289`
//! (`src/mame/atlus/cave_v.cpp`, `src/mame/atlus/sprite013.cpp`,
//! `src/devices/video/tmap038.cpp`, and `src/mame/atlus/cave.cpp`, `BSD-3-Clause`).

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

/// Tile ROM pixel encoding for a NEC 038 layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileFormat {
    /// Standard 4bpp packed MSB-first 8x8 tiles (`32` bytes/tile).
    Bpp4Msb,
    /// 6bpp packed in 8bpp layout (`64` bytes/tile, `mazinger` layer 1).
    Bpp6In8,
    /// 6bpp split across lower 4bpp half and upper 2bpp half (`sailormn` / `agallet` layer 2).
    Bpp6Split,
    /// 8bpp interleaved 16-bit pair layout (`64` bytes/tile, `ddonpach` L2 / `esprade` / `guwange` / `uopoko`).
    Bpp8Pair,
}

/// Sprite ROM pixel encoding for the NEC 013 sprite chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteFormat {
    /// 4bpp nibble-swapped 16x1 lines (`layout_sprites`, default zoomed boards).
    Bpp4LsbNib,
    /// 4bpp MSB-first 16x1 lines (`layout_sprites_msb`: `donpachi`, `ddonpach`, `pwrinst2`).
    Bpp4MsbNib,
    /// 8bpp 4-pixel-group reversed 16x1 lines (`layout_sprites_8bpp`: `esprade`, `guwange`).
    Bpp8Cave,
}

/// Sprite ROM address-line decryption variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteDecrypt {
    /// Unencrypted sprite ROM.
    None,
    /// Mazinger Z sprite decryption (`atlus/cave.cpp`).
    Mazinger,
    /// Power Instinct 2 / Gogetsuji Legends sprite decryption (`atlus/cave.cpp`).
    PwrInst2,
    /// Sailor Moon sprite decryption (`atlus/cave.cpp`).
    SailorMn,
}

/// Converts Cave `xGRB555` 16-bit palette word to RGBA8888.
#[inline]
#[must_use]
pub const fn xgrb555_to_rgba(word: u16) -> [u8; 4] {
    let g5 = ((word >> 10) & 0x1F) as u8;
    let r5 = ((word >> 5) & 0x1F) as u8;
    let b5 = (word & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Sign-extends the lowest `bits` of `val` into `i32`.
#[inline]
#[must_use]
const fn sext(val: i32, bits: u32) -> i32 {
    let shift = 32 - bits;
    (val << shift) >> shift
}

/// Decodes a 24-bit address permutation matching MAME `bitswap<24>`.
#[inline]
fn bitswap24(val: u32, order: [u8; 24]) -> u32 {
    let mut out = 0u32;
    for (idx, &src_bit) in order.iter().enumerate() {
        if ((val >> src_bit) & 1) != 0 {
            out |= 1u32 << (23 - idx);
        }
    }
    out
}

/// Decrypts a Cave sprite ROM in place if required by the board variant.
pub fn decrypt_sprite_rom(rom: &mut [u8], mode: SpriteDecrypt) {
    let len = rom.len();
    if len == 0 || mode == SpriteDecrypt::None {
        return;
    }
    let mut buf = vec![0u8; len];
    match mode {
        SpriteDecrypt::None => return,
        SpriteDecrypt::Mazinger => {
            const ORDER: [u8; 24] = [
                23, 22, 21, 20, 19, 9, 7, 3, 15, 4, 17, 14, 18, 2, 16, 5, 11, 8, 6, 13, 1, 10, 12,
                0,
            ];
            for i in 0..len {
                let src_idx = (i & !0xFF_FFFF) | (bitswap24(i as u32, ORDER) as usize);
                let dst_idx = i ^ 0xDF88;
                if dst_idx < len && src_idx < len {
                    buf[dst_idx] = rom[src_idx];
                }
            }
        }
        SpriteDecrypt::PwrInst2 => {
            const ORDER: [u8; 24] = [
                23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 2, 4, 6, 1, 5, 3,
                0,
            ];
            for (i, &b) in rom.iter().enumerate() {
                let mut j = (i & !0xFF_FFFF) | (bitswap24(i as u32, ORDER) as usize);
                if (j & 6) == 0 || (j & 6) == 6 {
                    j ^= 6;
                }
                let dst_idx = j ^ 7;
                if dst_idx < len {
                    buf[dst_idx] = b;
                }
            }
        }
        SpriteDecrypt::SailorMn => {
            const ORDER: [u8; 24] = [
                23, 22, 21, 20, 15, 10, 12, 6, 11, 1, 13, 3, 16, 17, 2, 5, 14, 7, 18, 8, 4, 19, 9,
                0,
            ];
            for i in 0..len {
                let src_idx = (i & !0xFF_FFFF) | (bitswap24(i as u32, ORDER) as usize);
                let dst_idx = i ^ 0x9_50C4;
                if dst_idx < len && src_idx < len {
                    buf[dst_idx] = rom[src_idx];
                }
            }
        }
    }
    rom.copy_from_slice(&buf);
}

/// Unpacks 2bpp upper tile planes into 4bpp nibbles for `sailormn` / `agallet` layer 2.
pub fn unpack_sailormn_layer2(rom: &mut [u8], has_overdump_tail: bool, overdump_offset: usize) {
    // Handle MAME ROM_LOAD(off, 0x100000) + ROM_CONTINUE(off, 0x100000) where the second
    // 0x100000 overwrote the first 0x100000 at `overdump_offset`.
    if has_overdump_tail && overdump_offset + 0x20_0000 <= rom.len() {
        rom.copy_within(overdump_offset + 0x10_0000..overdump_offset + 0x20_0000, overdump_offset);
    }
    let len = rom.len();
    if len < 4 {
        return;
    }
    let mut src = (len / 4) * 3;
    let mut dst = len;
    while src > (len / 2) && dst >= 2 {
        src -= 1;
        dst -= 2;
        let data = rom[src];
        rom[dst] = ((data & 0x03) << 4) + ((data & 0x0C) >> 2);
        rom[dst + 1] = (data & 0x30) + ((data & 0xC0) >> 6);
    }
}

/// Decodes an 8x8 tile ROM into flat 1-byte-per-pixel slices (`num_tiles * 64` bytes).
#[must_use]
pub fn decode_tiles(raw: &[u8], fmt: TileFormat) -> Vec<u8> {
    match fmt {
        TileFormat::Bpp4Msb => {
            let num_tiles = raw.len() / 32;
            let mut out = vec![0u8; num_tiles * 64];
            for t in 0..num_tiles {
                let s = &raw[t * 32..t * 32 + 32];
                let d = &mut out[t * 64..t * 64 + 64];
                for i in 0..32 {
                    let b = s[i];
                    d[i * 2] = b >> 4;
                    d[i * 2 + 1] = b & 0x0F;
                }
            }
            out
        }
        TileFormat::Bpp6In8 => {
            let num_tiles = raw.len() / 64;
            let mut out = vec![0u8; num_tiles * 64];
            for t in 0..num_tiles {
                let s = &raw[t * 64..t * 64 + 64];
                let d = &mut out[t * 64..t * 64 + 64];
                for y in 0..8 {
                    let row = &s[y * 8..y * 8 + 8];
                    for p in 0..4 {
                        let lo = row[p * 2];
                        let hi = row[p * 2 + 1];
                        d[y * 8 + p * 2] = (((hi >> 6) & 3) << 4) | (lo >> 4);
                        d[y * 8 + p * 2 + 1] = (((hi >> 2) & 3) << 4) | (lo & 0x0F);
                    }
                }
            }
            out
        }
        TileFormat::Bpp6Split => {
            let half = raw.len() / 2;
            let num_tiles = half / 32;
            let mut out = vec![0u8; num_tiles * 64];
            for t in 0..num_tiles {
                let s_lo = &raw[t * 32..t * 32 + 32];
                let s_hi = &raw[half + t * 32..half + t * 32 + 32];
                let d = &mut out[t * 64..t * 64 + 64];
                for i in 0..32 {
                    let bl = s_lo[i];
                    let bh = s_hi[i];
                    d[i * 2] = (((bh >> 4) & 3) << 4) | (bl >> 4);
                    d[i * 2 + 1] = ((bh & 3) << 4) | (bl & 0x0F);
                }
            }
            out
        }
        TileFormat::Bpp8Pair => {
            let num_tiles = raw.len() / 64;
            let mut out = vec![0u8; num_tiles * 64];
            for t in 0..num_tiles {
                let s = &raw[t * 64..t * 64 + 64];
                let d = &mut out[t * 64..t * 64 + 64];
                for y in 0..8 {
                    let row = &s[y * 8..y * 8 + 8];
                    for p in 0..4 {
                        let lo = row[p * 2];
                        let hi = row[p * 2 + 1];
                        d[y * 8 + p * 2] = (hi & 0xF0) | (lo >> 4);
                        d[y * 8 + p * 2 + 1] = ((hi & 0x0F) << 4) | (lo & 0x0F);
                    }
                }
            }
            out
        }
    }
}

/// Decodes a Cave sprite ROM into flat power-of-two masked pixel storage (`(pixels, mask)`).
#[must_use]
pub fn decode_sprites(raw: &[u8], fmt: SpriteFormat) -> (Vec<u8>, usize) {
    let raw_pixels = match fmt {
        SpriteFormat::Bpp4LsbNib => {
            let lines = raw.len() / 8;
            let mut out = vec![0u8; lines * 16];
            for (i, &b) in raw.iter().take(lines * 8).enumerate() {
                out[i * 2] = b & 0x0F;
                out[i * 2 + 1] = b >> 4;
            }
            out
        }
        SpriteFormat::Bpp4MsbNib => {
            let lines = raw.len() / 8;
            let mut out = vec![0u8; lines * 16];
            for (i, &b) in raw.iter().take(lines * 8).enumerate() {
                out[i * 2] = b >> 4;
                out[i * 2 + 1] = b & 0x0F;
            }
            out
        }
        SpriteFormat::Bpp8Cave => {
            let lines = raw.len() / 16;
            let mut out = vec![0u8; lines * 16];
            for l in 0..lines {
                let s = &raw[l * 16..l * 16 + 16];
                let d = &mut out[l * 16..l * 16 + 16];
                for g in 0..4 {
                    let b0 = s[g * 4];
                    let b1 = s[g * 4 + 1];
                    let b2 = s[g * 4 + 2];
                    let b3 = s[g * 4 + 3];
                    // x = g*4 + 0..3 -> k = 3, 2, 1, 0
                    d[g * 4] = ((b1 & 0x0F) << 4) | (b3 & 0x0F);
                    d[g * 4 + 1] = (b1 & 0xF0) | (b3 >> 4);
                    d[g * 4 + 2] = ((b0 & 0x0F) << 4) | (b2 & 0x0F);
                    d[g * 4 + 3] = (b0 & 0xF0) | (b2 >> 4);
                }
            }
            out
        }
    };
    let mut size = 1usize;
    while size < raw_pixels.len().max(1) {
        size <<= 1;
    }
    let mut padded = vec![0u8; size];
    padded[..raw_pixels.len()].copy_from_slice(&raw_pixels);
    (padded, size - 1)
}

/// Single NEC 038 tilemap chip (512x512 virtual playfield, 8x8 or 16x16 tiles).
pub struct Tilemap038 {
    /// Decoded 8x8 tile pixel ROM (64 bytes per tile).
    pub gfx: Vec<u8>,
    /// Number of decoded 8x8 tiles.
    pub num_tiles: usize,
    /// Palette base pen index.
    pub color_base: u16,
    /// Number of palette banks (`0x40` or `0x10`).
    pub num_colors: u16,
    /// Palette granularity (`16`, `64`, or `256`).
    pub granularity: u16,
    /// Whether only 8x8 VRAM is wired (no 16x16 or lineram, e.g., `donpachi` / `ddonpach` L2).
    pub only_8x8: bool,
    /// 16x16 tilemap RAM (`0x0000..0x0FFF`, 2048 u16 words = 32x32 entries x 2 words).
    pub vram_16x16: Vec<u16>,
    /// Row-select / row-scroll RAM (`0x1000..0x17FF`, 1024 u16 words = 512 lines x 2 words).
    pub lineram: Vec<u16>,
    /// Scratchpad RAM (`0x1800..0x3FFF`, 5120 u16 words).
    pub scratchpad: Vec<u16>,
    /// 8x8 tilemap RAM (`0x4000..0x7FFF`, 8192 u16 words = 64x64 entries x 2 words).
    pub vram_8x8: Vec<u16>,
    /// Control registers (`vregs[0..3]`).
    pub vregs: [u16; 3],
    /// Extra X offset (e.g., `sailormn` / `tjumpman`).
    pub xoffs: i32,
}

impl Tilemap038 {
    /// Creates a new NEC 038 tilemap layer from decoded 8x8 tiles.
    #[must_use]
    pub fn new(
        gfx: Vec<u8>,
        color_base: u16,
        num_colors: u16,
        granularity: u16,
        only_8x8: bool,
    ) -> Self {
        let num_tiles = (gfx.len() / 64).max(1);
        Self {
            gfx,
            num_tiles,
            color_base,
            num_colors: num_colors.max(1),
            granularity,
            only_8x8,
            vram_16x16: vec![0u16; 0x0800],
            lineram: vec![0u16; 0x0400],
            scratchpad: vec![0u16; 0x1400],
            vram_8x8: vec![0u16; 0x2000],
            vregs: [0; 3],
            xoffs: 0,
        }
    }

    /// Resets VRAM and control registers.
    pub fn reset(&mut self) {
        self.vram_16x16.fill(0);
        self.lineram.fill(0);
        self.scratchpad.fill(0);
        self.vram_8x8.fill(0);
        self.vregs = [0; 3];
    }

    /// Reads a 16-bit word from the `0x0000..0x7FFF` VRAM window.
    #[must_use]
    pub fn vram_read(&self, byte_off: u32) -> u16 {
        if self.only_8x8 {
            let idx = ((byte_off & 0x3FFE) >> 1) as usize;
            return self.vram_8x8[idx];
        }
        let off = byte_off & 0x7FFE;
        match off {
            0x0000..=0x0FFE => self.vram_16x16[(off >> 1) as usize],
            0x1000..=0x17FE => self.lineram[((off - 0x1000) >> 1) as usize],
            0x1800..=0x3FFE => self.scratchpad[((off - 0x1800) >> 1) as usize],
            _ => self.vram_8x8[((off - 0x4000) >> 1) as usize],
        }
    }

    /// Writes a 16-bit word (with `mask`) to the `0x0000..0x7FFF` VRAM window.
    pub fn vram_write(&mut self, byte_off: u32, data: u16, mask: u16) {
        let slot = if self.only_8x8 {
            let idx = ((byte_off & 0x3FFE) >> 1) as usize;
            &mut self.vram_8x8[idx]
        } else {
            let off = byte_off & 0x7FFE;
            match off {
                0x0000..=0x0FFE => &mut self.vram_16x16[(off >> 1) as usize],
                0x1000..=0x17FE => &mut self.lineram[((off - 0x1000) >> 1) as usize],
                0x1800..=0x3FFE => &mut self.scratchpad[((off - 0x1800) >> 1) as usize],
                _ => &mut self.vram_8x8[((off - 0x4000) >> 1) as usize],
            }
        };
        *slot = (*slot & !mask) | (data & mask);
    }

    /// Writes to the 16x16 sub-window directly (used by `tjumpman` mirrored at `+0x4000`).
    pub fn vram_16x16_write(&mut self, byte_off: u32, data: u16, mask: u16) {
        let off = byte_off & 0x3FFE;
        let slot = match off {
            0x0000..=0x0FFE => &mut self.vram_16x16[(off >> 1) as usize],
            0x1000..=0x17FE => &mut self.lineram[((off - 0x1000) >> 1) as usize],
            _ => &mut self.scratchpad[((off - 0x1800) >> 1) as usize],
        };
        *slot = (*slot & !mask) | (data & mask);
    }

    /// Reads one of the 3 control registers (`0..=2`).
    #[must_use]
    pub fn vreg_read(&self, reg: usize) -> u16 {
        self.vregs.get(reg).copied().unwrap_or(0)
    }

    /// Writes one of the 3 control registers (`0..=2`).
    pub fn vreg_write(&mut self, reg: usize, data: u16, mask: u16) {
        if let Some(slot) = self.vregs.get_mut(reg) {
            *slot = (*slot & !mask) | (data & mask);
        }
    }

    /// Returns `true` when 16x16 tile mode is active.
    #[inline]
    #[must_use]
    pub fn is_16x16(&self) -> bool {
        !self.only_8x8 && (self.vregs[1] & 0x2000) != 0
    }

    /// Returns `true` when the layer is enabled (`vregs[2]` bit 4 clear).
    #[inline]
    #[must_use]
    pub fn enabled(&self) -> bool {
        (self.vregs[2] & 0x0010) == 0
    }

    /// Returns the layer's global priority (`vregs[2] & 3`).
    #[inline]
    #[must_use]
    pub fn layer_priority(&self) -> u8 {
        (self.vregs[2] & 0x0003) as u8
    }

    /// Returns `true` when horizontal flip is active (`vregs[0]` bit 15 == 0).
    #[inline]
    #[must_use]
    pub fn flipx(&self) -> bool {
        (self.vregs[0] & 0x8000) == 0
    }

    /// Returns `true` when vertical flip is active (`vregs[1]` bit 15 == 0).
    #[inline]
    #[must_use]
    pub fn flipy(&self) -> bool {
        (self.vregs[1] & 0x8000) == 0
    }

    /// Draws tiles of priority `req_pri` into `dest` and updates `primap` with `req_pri + 1`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_priority(
        &self,
        dest: &mut [u16],
        primap: &mut [u8],
        vis_x: i32,
        vis_y: i32,
        vis_w: usize,
        vis_h: usize,
        layer_idx: usize,
        req_pri: u8,
        req_layer_pri: u8,
        videoregs: &[u16; 64],
        layers_offs_x: i32,
        layers_offs_y: i32,
        row_offs_n: i32,
        row_offs_f: i32,
        sailormn_bank: u8,
    ) {
        if !self.enabled() || self.layer_priority() != req_layer_pri || self.gfx.len() < 64 {
            return;
        }
        let is_16 = self.is_16x16();
        let flipx = self.flipx();
        let flipy = self.flipy();
        let rowscroll_en = !self.only_8x8 && (self.vregs[0] & 0x4000) != 0;
        let rowselect_en = !self.only_8x8 && (self.vregs[1] & 0x4000) != 0;

        let mut offs_x = layers_offs_x - (layer_idx as i32 + 1) - if is_16 { 0 } else { 8 };
        offs_x += self.xoffs;
        let offs_y = layers_offs_y;

        let scroll_x_reg = i32::from(self.vregs[0] & 0x01FF);
        let scroll_y_reg = i32::from(self.vregs[1] & 0x01FF);
        let sx_base =
            scroll_x_reg - i32::from(videoregs[0]) + if flipx { offs_x + 2 } else { -offs_x };
        let sy_base =
            scroll_y_reg - i32::from(videoregs[1]) + if flipy { offs_y + 2 } else { -offs_y };

        let row_offs = if flipy { row_offs_f } else { row_offs_n };
        let pri_write = req_pri + 1;
        let num_tiles = self.num_tiles;
        let num_tiles_pow2 = num_tiles.is_power_of_two();
        let num_tiles_mask = num_tiles.wrapping_sub(1);
        let color_base = self.color_base;
        let num_colors = self.num_colors;
        let num_colors_pow2 = num_colors.is_power_of_two();
        let num_colors_mask = num_colors.wrapping_sub(1);
        let granularity = self.granularity;

        for dy in 0..vis_h {
            let screen_y = vis_y + dy as i32;
            let eff_y = if flipy { vis_y + (vis_h as i32 - 1 - dy as i32) } else { screen_y };
            let line_idx = ((sy_base + row_offs + eff_y) & 511) as usize;
            let map_y = if rowselect_en {
                i32::from(self.lineram[line_idx * 2] & 0x01FF)
            } else {
                (eff_y + sy_base) & 511
            };
            let line_sx = if rowscroll_en {
                sx_base + i32::from(self.lineram[line_idx * 2 + 1] & 0x01FF)
            } else {
                sx_base
            };

            let tile_row = (map_y as usize) >> 3;
            let py = (map_y as usize) & 7;
            let dst_row = dy * vis_w;
            let dest_line = &mut dest[dst_row..dst_row + vis_w];
            let pri_line = &mut primap[dst_row..dst_row + vis_w];
            let x_const = if flipx { vis_x + vis_w as i32 - 1 + line_sx } else { vis_x + line_sx };

            let mut dx = 0usize;
            while dx < vis_w {
                let map_x =
                    if flipx { (x_const - dx as i32) & 511 } else { (x_const + dx as i32) & 511 }
                        as usize;
                let fine_x0 = map_x & 7;
                let span = if flipx {
                    (fine_x0 + 1).min(vis_w - dx)
                } else {
                    (8 - fine_x0).min(vis_w - dx)
                };
                let tile_col = map_x >> 3;

                let (code, color) = if is_16 {
                    let t16 = (tile_col >> 1) + (tile_row >> 1) * 32;
                    let hi = u32::from(self.vram_16x16[t16 * 2]);
                    let lo = u32::from(self.vram_16x16[t16 * 2 + 1]);
                    let word = (hi << 16) | lo;
                    let pri = ((word >> 30) & 3) as u8;
                    if pri != req_pri {
                        dx += span;
                        continue;
                    }
                    let color = ((word >> 24) & 0x3F) as u16;
                    let mut code = ((word & 0xFFFF) * 4) as usize;
                    code ^= tile_col & 1;
                    code ^= (tile_row & 1) * 2;
                    (code, color)
                } else {
                    let tidx = tile_row * 64 + tile_col;
                    let hi = u32::from(self.vram_8x8[tidx * 2]);
                    let lo = u32::from(self.vram_8x8[tidx * 2 + 1]);
                    let word = (hi << 16) | lo;
                    let pri = ((word >> 30) & 3) as u8;
                    if pri != req_pri {
                        dx += span;
                        continue;
                    }
                    let color = ((word >> 24) & 0x3F) as u16;
                    let mut code = (word & 0x0003_FFFF) as usize;
                    if sailormn_bank != 0 && code < 0x1_0000 {
                        code += 0x4_0000;
                    }
                    (code, color)
                };

                let wrapped_tile =
                    if num_tiles_pow2 { code & num_tiles_mask } else { code % num_tiles };
                let tile_row_px =
                    &self.gfx[wrapped_tile * 64 + py * 8..wrapped_tile * 64 + py * 8 + 8];
                let wrapped_color =
                    if num_colors_pow2 { color & num_colors_mask } else { color % num_colors };
                let pal_base = color_base.wrapping_add(wrapped_color.wrapping_mul(granularity));

                if !flipx {
                    for k in 0..span {
                        let pen = tile_row_px[fine_x0 + k];
                        if pen != 0 {
                            dest_line[dx + k] = pal_base.wrapping_add(u16::from(pen));
                            pri_line[dx + k] = pri_write;
                        }
                    }
                } else {
                    for k in 0..span {
                        let pen = tile_row_px[fine_x0 - k];
                        if pen != 0 {
                            dest_line[dx + k] = pal_base.wrapping_add(u16::from(pen));
                            pri_line[dx + k] = pri_write;
                        }
                    }
                }
                dx += span;
            }
        }
    }
}

impl Stateful for Tilemap038 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T038", 1, |io, _| {
            for w in &mut self.vram_16x16 {
                w.state(io);
            }
            for w in &mut self.lineram {
                w.state(io);
            }
            for w in &mut self.scratchpad {
                w.state(io);
            }
            for w in &mut self.vram_8x8 {
                w.state(io);
            }
            self.vregs.state(io);
        });
    }
}

/// NEC 013 Cave sprite generator with 512x512 sprite composition buffer.
pub struct Sprite013 {
    /// Decoded flat sprite pixel ROM (power-of-two size).
    pub gfx: Vec<u8>,
    /// Bitmask for wrapping pixel lookups (`gfx.len() - 1`).
    pub gfx_mask: usize,
    /// Sprite RAM (`0x8000` or `0x10000` bytes = 2 or 4 banks of `0x4000` bytes).
    pub spriteram: Vec<u16>,
    /// Video registers (`0x80` bytes = 64 u16 words).
    pub videoregs: [u16; 64],
    /// Intermediate 512x512 sprite bitmap storing `(colpri << 8) | pen`.
    pub bitmap: Vec<u16>,
    /// Latched active sprite RAM bank.
    pub bank: u8,
    /// One-frame delayed sprite bank (used by `mazinger`, `metmqstr`, `tjumpman`).
    pub bank_delay: u8,
    /// `true` for non-zooming alternate sprite format (`donpachi`, `ddonpach`, `pwrinst2`).
    pub alt_format: bool,
    /// `true` for one-frame delayed sprite bank latching.
    pub delay_sprite: bool,
    /// `true` for Power Instinct 2 expanded 128-color priority callback.
    pub pwrinst2_colpri: bool,
    /// Palette base pen index (`0x0000` or `0x3C00`).
    pub color_base: u16,
    /// Palette banks (`0x40` or `0x80`).
    pub num_colors: u16,
    /// Palette granularity (`16` or `256`).
    pub granularity: u16,
    /// Screen X offset for sprites.
    pub x_offset: i32,
    /// Screen Y offset for sprites.
    pub y_offset: i32,
    /// Flipped screen X dimension for global sprite flip.
    pub x_offset_flip: i32,
    /// Flipped screen Y dimension for global sprite flip.
    pub y_offset_flip: i32,
    /// Maximum sprite clock cycles per frame (`(w > 360 ? 512 : 448) * 272 * 2`).
    pub max_sprite_clk: u32,
}

impl Sprite013 {
    /// Creates a new NEC 013 sprite generator.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        gfx: Vec<u8>,
        gfx_mask: usize,
        spriteram_bytes: usize,
        alt_format: bool,
        delay_sprite: bool,
        pwrinst2_colpri: bool,
        color_base: u16,
        num_colors: u16,
        granularity: u16,
        x_offset: i32,
        y_offset: i32,
        full_w: i32,
        full_h: i32,
        vis_w: i32,
    ) -> Self {
        let max_sprite_clk = (if vis_w > 360 { 512u32 } else { 448u32 }) * 272 * 2;
        Self {
            gfx,
            gfx_mask,
            spriteram: vec![0u16; spriteram_bytes / 2],
            videoregs: [0; 64],
            bitmap: vec![0u16; 512 * 512],
            bank: 0,
            bank_delay: 0,
            alt_format,
            delay_sprite,
            pwrinst2_colpri,
            color_base,
            num_colors: num_colors.max(1),
            granularity,
            x_offset,
            y_offset,
            x_offset_flip: full_w,
            y_offset_flip: full_h,
            max_sprite_clk,
        }
    }

    /// Resets sprite RAM, video registers, and bank latches.
    pub fn reset(&mut self) {
        self.spriteram.fill(0);
        self.videoregs = [0; 64];
        self.bitmap.fill(0);
        self.bank = 0;
        self.bank_delay = 0;
    }

    /// Latches the active sprite RAM bank at VBlank start and rasterizes into `self.bitmap`.
    pub fn latch_and_render(&mut self, vis_x: i32, vis_y: i32, vis_w: i32, vis_h: i32) {
        let bank_max = (self.spriteram.len() / 0x2000).max(1) as u8;
        let next_bank = (self.videoregs[4] as u8 & 3) % bank_max;
        if self.delay_sprite {
            self.bank = self.bank_delay;
            self.bank_delay = next_bank;
        } else {
            self.bank = next_bank;
        }
        self.render_sprite_bitmap(vis_x, vis_y, vis_w, vis_h);
    }

    fn render_sprite_bitmap(&mut self, vis_x: i32, vis_y: i32, vis_w: i32, vis_h: i32) {
        let min_x = vis_x.clamp(0, 511);
        let max_x = (vis_x + vis_w - 1).clamp(0, 511);
        let min_y = vis_y.clamp(0, 511);
        let max_y = (vis_y + vis_h - 1).clamp(0, 511);

        for y in min_y..=max_y {
            let row = (y as usize) * 512;
            self.bitmap[row + min_x as usize..=row + max_x as usize].fill(0);
        }

        let glob_flipx = (self.videoregs[0] & 0x8000) != 0;
        let glob_flipy = (self.videoregs[1] & 0x8000) != 0;
        let max_screen_x = self.x_offset_flip;
        let max_screen_y = self.y_offset_flip;
        let fixed_pos = (self.videoregs[5] & 0x3000) != 0;

        let base = usize::from(self.bank) * 0x2000;
        if base + 0x2000 > self.spriteram.len() {
            return;
        }
        let mut clk = 0u32;

        for idx in (0..0x2000).step_by(8) {
            clk += 32;
            if clk > self.max_sprite_clk {
                break;
            }
            let s = &self.spriteram[base + idx..base + idx + 8];
            if self.alt_format {
                let attr = s[0];
                let code = u32::from(s[1]) | (u32::from(attr & 3) << 16);
                let mut x = i32::from(s[2] & 0x03FF);
                let mut y = i32::from(s[3] & 0x03FF);
                let size = s[4];
                let tile_w = i32::from((size >> 8) & 0x1F) * 16;
                let tile_h = i32::from(size & 0x1F) * 16;

                x = sext((x + self.x_offset) & 0x03FF, 10);
                y = sext((y + self.y_offset) & 0x03FF, 10);

                if tile_w == 0
                    || tile_h == 0
                    || x + tile_w <= 0
                    || x >= max_screen_x
                    || y + tile_h <= 0
                    || y >= max_screen_y
                {
                    continue;
                }
                clk += (tile_w * tile_h) as u32;
                if clk > self.max_sprite_clk {
                    break;
                }

                let mut flipx = (attr & 0x0008) != 0;
                let mut flipy = (attr & 0x0004) != 0;
                let colpri = ((attr & 0x0030) << 10) | (attr & 0x3F00);
                if glob_flipx {
                    x = self.x_offset_flip - x - tile_w;
                    flipx = !flipx;
                }
                if glob_flipy {
                    y = self.y_offset_flip - y - tile_h;
                    flipy = !flipy;
                }
                self.draw_nozoom(
                    min_x, max_x, min_y, max_y, code, colpri, x, y, flipx, flipy, tile_w, tile_h,
                );
            } else {
                let (mut x, mut y) = if !fixed_pos {
                    (i32::from(s[0] & 0x03FF) << 8, i32::from(s[1] & 0x03FF) << 8)
                } else {
                    (i32::from(s[0]) << 2, i32::from(s[1]) << 2)
                };
                let attr = s[2];
                let code = u32::from(s[3]) | (u32::from(attr & 3) << 16);
                let zoomx = i32::from(s[4]);
                let zoomy = i32::from(s[5]);
                let size = s[6];
                let tile_w = i32::from((size >> 8) & 0x1F) * 16;
                let tile_h = i32::from(size & 0x1F) * 16;

                if tile_w == 0 || tile_h == 0 {
                    continue;
                }
                clk += (tile_w * tile_h) as u32;
                if clk > self.max_sprite_clk {
                    break;
                }

                let mut flipx = (attr & 0x0008) != 0;
                let mut flipy = (attr & 0x0004) != 0;

                let total_w_f = tile_w * zoomx;
                let total_h_f = tile_h * zoomy;
                let total_w = total_w_f / 0x100;
                let total_h = total_h_f / 0x100;

                if total_w <= 1 {
                    x -= 0x80;
                }
                if total_h <= 1 {
                    y -= 0x80;
                }
                if !fixed_pos {
                    x >>= 8;
                    y >>= 8;
                    if flipx && zoomx != 0x100 {
                        x += tile_w - total_w;
                    }
                    if flipy && zoomy != 0x100 {
                        y += tile_h - total_h;
                    }
                } else {
                    if flipx && zoomx != 0x100 {
                        x += (tile_w << 8) - total_w_f - 0x80;
                    }
                    if flipy && zoomy != 0x100 {
                        y += (tile_h << 8) - total_h_f - 0x80;
                    }
                    x >>= 8;
                    y >>= 8;
                }

                x = sext((x + self.x_offset) & 0x03FF, 10);
                y = sext((y + self.y_offset) & 0x03FF, 10);

                if x + total_w <= 0 || x >= max_screen_x || y + total_h <= 0 || y >= max_screen_y {
                    continue;
                }

                let colpri = ((attr & 0x0030) << 10) | (attr & 0x3F00);
                if glob_flipx {
                    x = self.x_offset_flip - x - total_w;
                    flipx = !flipx;
                }
                if glob_flipy {
                    y = self.y_offset_flip - y - total_h;
                    flipy = !flipy;
                }

                if zoomx == 0x100 && zoomy == 0x100 {
                    self.draw_nozoom(
                        min_x, max_x, min_y, max_y, code, colpri, x, y, flipx, flipy, tile_w,
                        tile_h,
                    );
                } else if zoomx > 0 && zoomy > 0 {
                    self.draw_zoom(
                        min_x, max_x, min_y, max_y, code, colpri, x, y, flipx, flipy, tile_w,
                        tile_h, zoomx, zoomy,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_nozoom(
        &mut self,
        min_x: i32,
        max_x: i32,
        min_y: i32,
        max_y: i32,
        code: u32,
        colpri: u16,
        x: i32,
        y: i32,
        flipx: bool,
        flipy: bool,
        width: i32,
        height: i32,
    ) {
        let mut drawx_start = x;
        let mut drawy_start = y;
        let (mut srcx_base, srcx_end, srcx_inc) =
            if flipx { (width - 1, -1, -1) } else { (0, width, 1) };
        let (mut srcy, srcy_end, srcy_inc) =
            if flipy { (height - 1, -1, -1) } else { (0, height, 1) };

        if drawx_start < min_x {
            let diff = min_x - drawx_start;
            srcx_base += srcx_inc * diff;
            if (flipx && srcx_base < 0) || (!flipx && srcx_base >= width) {
                return;
            }
            drawx_start = min_x;
        }
        if drawy_start < min_y {
            let diff = min_y - drawy_start;
            srcy += srcy_inc * diff;
            if (flipy && srcy < 0) || (!flipy && srcy >= height) {
                return;
            }
            drawy_start = min_y;
        }
        if drawx_start > max_x || drawy_start > max_y {
            return;
        }

        let base_offs = (code as usize) << 8;
        let mask = self.gfx_mask;
        let mut drawy = drawy_start;
        while srcy != srcy_end && drawy <= max_y {
            let dst_row = (drawy as usize) * 512;
            let src_row = base_offs.wrapping_add((srcy as usize).wrapping_mul(width as usize));
            let mut drawx = drawx_start;
            let mut srcx = srcx_base;
            while srcx != srcx_end && drawx <= max_x {
                let pix = self.gfx[src_row.wrapping_add(srcx as usize) & mask];
                if pix != 0 {
                    self.bitmap[dst_row + drawx as usize] = u16::from(pix) | colpri;
                }
                drawx += 1;
                srcx += srcx_inc;
            }
            drawy += 1;
            srcy += srcy_inc;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_zoom(
        &mut self,
        min_x: i32,
        max_x: i32,
        min_y: i32,
        max_y: i32,
        code: u32,
        colpri: u16,
        x: i32,
        y: i32,
        flipx: bool,
        flipy: bool,
        width: i32,
        height: i32,
        zoomx: i32,
        zoomy: i32,
    ) {
        let clip_min_x = min_x << 8;
        let clip_max_x = (max_x + 1) << 8;
        let clip_min_y = min_y << 8;
        let clip_max_y = (max_y + 1) << 8;
        let mut drawx_start = x << 8;
        let mut drawy_start = y << 8;
        let (mut srcx_base, srcx_end, srcx_inc) =
            if flipx { (width - 1, -1, -1) } else { (0, width, 1) };
        let (mut srcy, srcy_end, srcy_inc) =
            if flipy { (height - 1, -1, -1) } else { (0, height, 1) };

        while drawx_start < clip_min_x {
            srcx_base += srcx_inc;
            if srcx_base == srcx_end {
                return;
            }
            drawx_start += zoomx;
        }
        while drawy_start < clip_min_y {
            srcy += srcy_inc;
            if srcy == srcy_end {
                return;
            }
            drawy_start += zoomy;
        }
        if drawx_start >= clip_max_x || drawy_start >= clip_max_y {
            return;
        }

        let base_offs = (code as usize) << 8;
        let mask = self.gfx_mask;
        let mut drawy = drawy_start;
        while srcy != srcy_end && drawy < clip_max_y {
            let dst_row = ((drawy >> 8) as usize) * 512;
            let src_row = base_offs.wrapping_add((srcy as usize).wrapping_mul(width as usize));
            let mut drawx = drawx_start;
            let mut srcx = srcx_base;
            while srcx != srcx_end && drawx < clip_max_x {
                let pix = self.gfx[src_row.wrapping_add(srcx as usize) & mask];
                if pix != 0 {
                    self.bitmap[dst_row + (drawx >> 8) as usize] = u16::from(pix) | colpri;
                }
                drawx += zoomx;
                srcx += srcx_inc;
            }
            drawy += zoomy;
            srcy += srcy_inc;
        }
    }

    /// Composites `self.bitmap` over `dest` using per-pixel priority comparisons in `primap`.
    #[allow(clippy::too_many_arguments)]
    pub fn composite(
        &self,
        dest: &mut [u16],
        primap: &mut [u8],
        vis_x: i32,
        vis_y: i32,
        vis_w: usize,
        vis_h: usize,
    ) {
        let num_colors = self.num_colors;
        let num_colors_pow2 = num_colors.is_power_of_two();
        let num_colors_mask = num_colors.wrapping_sub(1);
        for dy in 0..vis_h {
            let sy = (vis_y + dy as i32) as usize;
            if sy >= 512 {
                continue;
            }
            let src_row = sy * 512;
            let dst_row = dy * vis_w;
            let dest_line = &mut dest[dst_row..dst_row + vis_w];
            let pri_line = &mut primap[dst_row..dst_row + vis_w];
            let sx_start = vis_x as usize;
            let max_dx = vis_w.min(512usize.saturating_sub(sx_start));
            let bmp_line = &self.bitmap[src_row + sx_start..src_row + sx_start + max_dx];
            for dx in 0..max_dx {
                let pixel = bmp_line[dx];
                if pixel == 0 {
                    continue;
                }
                let pen = pixel & 0x00FF;
                let colpri = (pixel >> 8) & 0x00FF;
                let dst_pri = &mut pri_line[dx];
                let (pass, color) = if self.pwrinst2_colpri {
                    let pri = (((colpri >> 6) & 1) + 2) as u8;
                    if *dst_pri <= pri {
                        let col = (colpri & 0x3F) | ((colpri & 0x80) >> 1);
                        *dst_pri = 0xFF;
                        (true, col)
                    } else {
                        (false, 0)
                    }
                } else {
                    let pri = ((colpri >> 6) & 3) as u8;
                    if *dst_pri <= pri {
                        *dst_pri = 0xFF;
                        (true, colpri & 0x3F)
                    } else {
                        (false, 0)
                    }
                };
                if pass {
                    let wrapped =
                        if num_colors_pow2 { color & num_colors_mask } else { color % num_colors };
                    dest_line[dx] = self
                        .color_base
                        .wrapping_add(wrapped.wrapping_mul(self.granularity))
                        .wrapping_add(pen);
                }
            }
        }
    }
}

impl Stateful for Sprite013 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S013", 1, |io, _| {
            for w in &mut self.spriteram {
                w.state(io);
            }
            self.videoregs.state(io);
            self.bank.state(io);
            self.bank_delay.state(io);
        });
    }
}

/// Blits an indexed palette framebuffer to RGBA8888 using `palette_rgba`.
pub fn blit_cave_palette(fb: &mut Framebuffer, indexed: &[u16], palette_rgba: &[[u8; 4]]) {
    let mask = palette_rgba.len().saturating_sub(1);
    let dst = fb.rgba_mut();
    for (i, &pen) in indexed.iter().enumerate() {
        let idx = usize::from(pen) & mask;
        let rgba = palette_rgba[idx];
        let off = i * 4;
        if off + 4 <= dst.len() {
            dst[off..off + 4].copy_from_slice(&rgba);
        }
    }
}
