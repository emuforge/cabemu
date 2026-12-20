//! Shared custom video and protection chips for Kaneko 16, Snow Bros, Expro02,
//! and sibling Kaneko arcade boards.
//!
//! Includes:
//! - VIEW2 (`kaneko_tmap.cpp`) dual-layer 16x16 tilemap generator with line scroll
//! - VU002 (4bpp) and KC002 (8bpp) (`kaneko_spr.cpp`) sprite generators with priority compositing
//! - Pandora (`kan_pand.cpp`) double-buffered 256x256 sprite framebuffer chip
//! - CALC1 (`kaneko_hit.cpp`) collision + RNG ASIC
//! - Toybox (`kaneko_toybox.cpp`) and CALC3 (`kaneko_calc3.cpp`) protection MCU HLE
//! - GRAP2 (`kaneko_grap2.cpp`) and RLE Sprites (`kaneko_rlespr.cpp`) for Gals Panic 3

use forge_state::{StateIo, Stateful};

use super::tables::{
    BONKADV_MCU_4_30, BONKADV_MCU_4_31, BONKADV_MCU_4_32, BONKADV_MCU_4_33, BONKADV_MCU_4_34,
    BONKADV_MCU_43, CALC3_EXTRA1, CALC3_EXTRA2, TOYBOX_DECRYPT_ALT, TOYBOX_DECRYPT_NORMAL,
    calc3_key,
};
use crate::shmup16::cave::eeprom93c46::Eeprom93c46;

/// Expands a 5-bit channel to 8-bit full range.
#[inline]
#[must_use]
pub const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1f) as u8;
    (c << 3) | (c >> 2)
}

/// Converts a 15-bit `xGRB_555` color word (G:14..10, R:9..5, B:4..0) to RGBA8888.
#[inline]
#[must_use]
pub const fn xgrb555_to_rgba(raw: u16) -> [u8; 4] {
    [pal5bit(raw >> 5), pal5bit(raw >> 10), pal5bit(raw), 0xff]
}

/// Converts a 15-bit `xBGR_555` color word (B:14..10, G:9..5, R:4..0) to RGBA8888.
#[inline]
#[must_use]
pub const fn xbgr555_to_rgba(raw: u16) -> [u8; 4] {
    [pal5bit(raw), pal5bit(raw >> 5), pal5bit(raw >> 10), 0xff]
}

/// Converts a 15-bit `GRBx_555` color word (G:15..11, R:10..6, B:5..1) to RGBA8888.
#[inline]
#[must_use]
pub const fn grbx555_to_rgba(raw: u16) -> [u8; 4] {
    [pal5bit(raw >> 6), pal5bit(raw >> 11), pal5bit(raw >> 1), 0xff]
}

/// Converts a 12-bit `xRGB_444` color word (R:11..8, G:7..4, B:3..0) to RGBA8888.
#[inline]
#[must_use]
pub const fn xrgb444_to_rgba(raw: u16) -> [u8; 4] {
    let r = ((raw >> 8) & 0x0f) as u8;
    let g = ((raw >> 4) & 0x0f) as u8;
    let b = (raw & 0x0f) as u8;
    [(r << 4) | r, (g << 4) | g, (b << 4) | b, 0xff]
}

#[inline(always)]
const fn wrap_mod(idx: usize, count: usize) -> usize {
    if count.is_power_of_two() { idx & (count - 1) } else { idx % count }
}

/// Decodes a pixel from a 16x16 4bpp 2x2-block packed-MSB tile (`gfx_8x8x4_row_2x2_group_packed_msb`).
#[inline]
#[must_use]
pub fn decode_16x16x4_msb(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    let num_tiles = rom.len() >> 7;
    if num_tiles == 0 {
        return 0;
    }
    let tile = wrap_mod(code, num_tiles);
    let block = ((y >> 3) << 1) | (x >> 3);
    let idx = (tile << 7) + (block << 5) + ((y & 7) << 2) + ((x & 7) >> 1);
    let byte = rom[idx];
    if (x & 1) == 0 { (byte >> 4) & 0x0f } else { byte & 0x0f }
}

/// Decodes a pixel from a 16x16 4bpp 2x2-block packed-LSB tile (`gfx_8x8x4_row_2x2_group_packed_lsb`).
#[inline]
#[must_use]
pub fn decode_16x16x4_lsb(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    let num_tiles = rom.len() >> 7;
    if num_tiles == 0 {
        return 0;
    }
    let tile = wrap_mod(code, num_tiles);
    let block = ((y >> 3) << 1) | (x >> 3);
    let idx = (tile << 7) + (block << 5) + ((y & 7) << 2) + ((x & 7) >> 1);
    let byte = rom[idx];
    if (x & 1) == 0 { byte & 0x0f } else { (byte >> 4) & 0x0f }
}

/// Decodes a pixel from a 16x16 8bpp 2x2-block tile (`layout_16x16x8` for KC002).
#[inline]
#[must_use]
pub fn decode_16x16x8_kc002(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    let num_tiles = rom.len() >> 8;
    if num_tiles == 0 {
        return 0;
    }
    let tile = wrap_mod(code, num_tiles);
    let block = ((y >> 3) << 1) | (x >> 3);
    let idx = (tile << 8) + (block << 6) + ((y & 7) << 3) + (x & 7);
    rom[idx]
}

/// Decodes a pixel from the SemiCom `hyperpac_tilelayout` 16x16 4bpp format.
#[inline]
#[must_use]
pub fn decode_16x16x4_hyperpac(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    const X_OFF: [usize; 16] =
        [4, 0, 260, 256, 20, 16, 276, 272, 12, 8, 268, 264, 28, 24, 284, 280];
    const Y_OFF: [usize; 16] =
        [0, 64, 32, 96, 512, 576, 544, 608, 128, 192, 160, 224, 640, 704, 672, 736];
    let num_tiles = rom.len() >> 7;
    if num_tiles == 0 {
        return 0;
    }
    let tile = code % num_tiles;
    let bit_off = (tile << 10) + X_OFF[x & 15] + Y_OFF[y & 15];
    let byte = rom[bit_off >> 3];
    if (bit_off & 4) == 0 { (byte >> 4) & 0x0f } else { byte & 0x0f }
}

/// Decodes a pixel from the Winter Bobble 16x16 4bpp format (`tilelayout_wb`).
#[inline]
#[must_use]
pub fn decode_16x16x4_wintbob(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    const X_OFF: [usize; 16] = [12, 8, 4, 0, 28, 24, 20, 16, 44, 40, 36, 32, 60, 56, 52, 48];
    let num_tiles = rom.len() >> 7;
    if num_tiles == 0 {
        return 0;
    }
    let tile = code % num_tiles;
    let bit_off = (tile << 10) + (y & 15) * 64 + X_OFF[x & 15];
    let byte = rom[bit_off >> 3];
    if (bit_off & 4) == 0 { (byte >> 4) & 0x0f } else { byte & 0x0f }
}

/// Helper for saving/loading a `u16` slice with [`StateIo`].
pub fn state_u16_slice(io: &mut StateIo, slice: &mut [u16]) {
    for v in slice.iter_mut() {
        v.state(io);
    }
}

/// Kaneko VIEW2 dual-layer 16x16 tilemap generator (`kaneko_tmap.cpp`).
#[derive(Clone)]
pub struct KanekoView2 {
    /// Tilemap ROM data (`16x16x4` packed LSB).
    pub rom: Vec<u8>,
    /// Tilemap VRAM for layers 0 and 1 (each 0x800 words = 0x1000 bytes).
    /// Note: address `0x0000..=0x0fff` maps to `vram[1]`, `0x1000..=0x1fff` maps to `vram[0]`.
    pub vram: [[u16; 0x800]; 2],
    /// Line-scroll RAM for layers 0 and 1 (each 0x800 words = 0x1000 bytes; first 0x200 words used).
    /// Note: address `0x2000..=0x2fff` maps to `vscroll[1]`, `0x3000..=0x3fff` maps to `vscroll[0]`.
    pub vscroll: [[u16; 0x800]; 2],
    /// Control registers (0x10 words = 0x20 bytes).
    pub regs: [u16; 0x10],
    /// Base palette entry offset.
    pub colbase: usize,
    /// X scroll offset.
    pub dx: i32,
    /// Y scroll offset.
    pub dy: i32,
    /// Logical width for flip calculation.
    pub xdim: i32,
    /// Logical height for flip calculation.
    pub ydim: i32,
    /// Whether layer flip bits are inverted (Comad boards).
    pub invert_flip: bool,
    /// Optional per-layer additive tile code offset (`expro02` `tilebank_w`).
    pub tile_code_add: [u32; 2],
}

impl KanekoView2 {
    /// Creates a new VIEW2 chip instance.
    #[must_use]
    pub fn new(
        rom: Vec<u8>,
        colbase: usize,
        dx: i32,
        dy: i32,
        xdim: i32,
        ydim: i32,
        invert_flip: bool,
    ) -> Self {
        Self {
            rom,
            vram: [[0; 0x800]; 2],
            vscroll: [[0; 0x800]; 2],
            regs: [0; 0x10],
            colbase,
            dx,
            dy,
            xdim,
            ydim,
            invert_flip,
            tile_code_add: [0, 0],
        }
    }

    /// Resets volatile VIEW2 state.
    pub fn reset(&mut self) {
        self.vram = [[0; 0x800]; 2];
        self.vscroll = [[0; 0x800]; 2];
        self.regs = [0; 0x10];
    }

    /// Reads a 16-bit word from the 0x4000-byte VIEW2 VRAM/scroll address map.
    #[must_use]
    pub fn vram_read16(&self, byte_off: usize) -> u16 {
        let off = byte_off & 0x3ffe;
        match off {
            0x0000..=0x0fff => self.vram[1][off >> 1],
            0x1000..=0x1fff => self.vram[0][(off - 0x1000) >> 1],
            0x2000..=0x2fff => self.vscroll[1][(off - 0x2000) >> 1],
            0x3000..=0x3fff => self.vscroll[0][(off - 0x3000) >> 1],
            _ => 0,
        }
    }

    /// Writes a 16-bit word (with byte mask) to the 0x4000-byte VIEW2 VRAM/scroll address map.
    pub fn vram_write16(&mut self, byte_off: usize, value: u16, mask: u16) {
        let off = byte_off & 0x3ffe;
        match off {
            0x0000..=0x0fff => {
                let slot = &mut self.vram[1][off >> 1];
                *slot = (*slot & !mask) | (value & mask);
            }
            0x1000..=0x1fff => {
                let slot = &mut self.vram[0][(off - 0x1000) >> 1];
                *slot = (*slot & !mask) | (value & mask);
            }
            0x2000..=0x2fff => {
                let slot = &mut self.vscroll[1][(off - 0x2000) >> 1];
                *slot = (*slot & !mask) | (value & mask);
            }
            0x3000..=0x3fff => {
                let slot = &mut self.vscroll[0][(off - 0x3000) >> 1];
                *slot = (*slot & !mask) | (value & mask);
            }
            _ => {}
        }
    }

    /// Reads a 16-bit register (0x00..=0x1e).
    #[must_use]
    pub fn regs_read16(&self, byte_off: usize) -> u16 {
        self.regs[(byte_off >> 1) & 0x0f]
    }

    /// Writes a 16-bit register (0x00..=0x1e).
    pub fn regs_write16(&mut self, byte_off: usize, value: u16, mask: u16) {
        let idx = (byte_off >> 1) & 0x0f;
        self.regs[idx] = (self.regs[idx] & !mask) | (value & mask);
    }

    /// Renders one VIEW2 layer (`0` = BG, `1` = FG) for tiles matching `category` (`0..=7`),
    /// stamping `pri_stamp` into `primap`.
    #[allow(clippy::too_many_arguments)]
    pub fn render_layer(
        &self,
        layer: usize,
        category: u8,
        pri_stamp: u8,
        vis_x: usize,
        vis_y: usize,
        width: usize,
        height: usize,
        palette: &[[u8; 4]],
        fb: &mut [u8],
        primap: &mut [u8],
    ) {
        if self.rom.is_empty() {
            return;
        }
        let ctrl = self.regs[4];
        let enable = if layer == 0 { (ctrl & 0x1000) == 0 } else { (ctrl & 0x0010) == 0 };
        if !enable {
            return;
        }
        let line_scroll_en = if layer == 0 { (ctrl & 0x0800) != 0 } else { (ctrl & 0x0008) != 0 };
        let mut flip_x = (ctrl & 0x0200) != 0;
        let mut flip_y = (ctrl & 0x0100) != 0;
        if self.invert_flip {
            flip_x = !flip_x;
            flip_y = !flip_y;
        }

        let (scroll_x_raw, scroll_y_reg, layer_dx) = if layer == 0 {
            (self.regs[2], (self.regs[3] >> 6) as i32, self.dx)
        } else {
            (self.regs[0], (self.regs[1] >> 6) as i32, self.dx + 2)
        };

        let num_tiles = self.rom.len() >> 7;
        if num_tiles == 0 {
            return;
        }
        let pal_mask = palette.len().saturating_sub(1);
        let vram = &self.vram[layer];
        let tile_code_add = self.tile_code_add[layer] as usize;

        for sy in 0..height {
            let screen_y = (vis_y + sy) as i32;
            let map_y = if flip_y {
                ((self.ydim + self.dy - 1 - screen_y - scroll_y_reg) & 511) as usize
            } else {
                ((screen_y + scroll_y_reg + self.dy) & 511) as usize
            };
            let line_add = if line_scroll_en { self.vscroll[layer][map_y & 0x1ff] } else { 0 };
            let scroll_x = (scroll_x_raw.wrapping_add(line_add) >> 6) as i32;
            let tile_y = map_y >> 4;
            let fine_y = map_y & 15;
            let row_idx = sy * width;
            let fb_row = &mut fb[row_idx * 4..(row_idx + width) * 4];
            let pri_row = &mut primap[row_idx..row_idx + width];
            let x_const = if flip_x {
                self.xdim + layer_dx - 1 - vis_x as i32 - scroll_x
            } else {
                vis_x as i32 + scroll_x + layer_dx
            };

            let mut sx = 0usize;
            while sx < width {
                let map_x = if flip_x {
                    ((x_const - sx as i32) & 511) as usize
                } else {
                    ((x_const + sx as i32) & 511) as usize
                };
                let fine_x0 = map_x & 15;
                let span = if flip_x {
                    (fine_x0 + 1).min(width - sx)
                } else {
                    (16 - fine_x0).min(width - sx)
                };
                let cell = (tile_y << 5) | (map_x >> 4);
                let attr = vram[cell * 2];
                let cat = ((attr >> 8) & 0x07) as u8;
                if cat != category {
                    sx += span;
                    continue;
                }
                let code = (vram[cell * 2 + 1] as usize).wrapping_add(tile_code_add);
                let tile = wrap_mod(code, num_tiles);
                let t_flip_x = (attr & 0x0002) != 0;
                let t_flip_y = (attr & 0x0001) != 0;
                let py = if t_flip_y { 15 - fine_y } else { fine_y };
                let base_l = (tile << 7) + ((py >> 3) << 6) + ((py & 7) << 2);
                let base_r = base_l + 32;
                let rl = [
                    self.rom[base_l],
                    self.rom[base_l + 1],
                    self.rom[base_l + 2],
                    self.rom[base_l + 3],
                ];
                let rr = [
                    self.rom[base_r],
                    self.rom[base_r + 1],
                    self.rom[base_r + 2],
                    self.rom[base_r + 3],
                ];
                if (rl[0] | rl[1] | rl[2] | rl[3] | rr[0] | rr[1] | rr[2] | rr[3]) == 0 {
                    sx += span;
                    continue;
                }

                let color = ((attr >> 2) & 0x3f) as usize;
                let color_base = self.colbase + color * 16;
                let px0 = if t_flip_x { 15 - fine_x0 } else { fine_x0 };
                let step_rev = flip_x ^ t_flip_x;

                for k in 0..span {
                    let px = if step_rev { px0 - k } else { px0 + k };
                    let byte = if px < 8 { rl[px >> 1] } else { rr[(px - 8) >> 1] };
                    let pen = if (px & 1) == 0 { byte & 0x0f } else { (byte >> 4) & 0x0f };
                    if pen != 0 {
                        let pal_idx = (color_base + pen as usize) & pal_mask;
                        let dst = (sx + k) * 4;
                        fb_row[dst..dst + 4].copy_from_slice(&palette[pal_idx]);
                        pri_row[sx + k] = pri_stamp;
                    }
                }
                sx += span;
            }
        }
    }

    /// Renders both VIEW2 layers for `category` (`0..=7`), stamping `pri_stamp` into `primap`.
    #[allow(clippy::too_many_arguments)]
    pub fn render_tilemap(
        &self,
        category: u8,
        pri_stamp: u8,
        vis_x: usize,
        vis_y: usize,
        width: usize,
        height: usize,
        palette: &[[u8; 4]],
        fb: &mut [u8],
        primap: &mut [u8],
    ) {
        self.render_layer(0, category, pri_stamp, vis_x, vis_y, width, height, palette, fb, primap);
        self.render_layer(1, category, pri_stamp, vis_x, vis_y, width, height, palette, fb, primap);
    }
}

impl Stateful for KanekoView2 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KVW2", 1, |io, _| {
            state_u16_slice(io, &mut self.vram[0]);
            state_u16_slice(io, &mut self.vram[1]);
            state_u16_slice(io, &mut self.vscroll[0]);
            state_u16_slice(io, &mut self.vscroll[1]);
            state_u16_slice(io, &mut self.regs);
            self.tile_code_add[0].state(io);
            self.tile_code_add[1].state(io);
        });
    }
}

/// Sprite chip family for [`KanekoSprite`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KanekoSpriteKind {
    /// VU002 4bpp sprites (`berlwall`, `mgcrystl`, `bakubrkr`, `blazeon`, `shogwarr`, `brapboys`, `expro02`).
    Vu002,
    /// KC002 8bpp sprites (`gtmr`, `gtmr2`, `bloodwar`, `bonkadv`).
    Kc002,
}

/// Kaneko VU002 (4bpp) / KC002 (8bpp) sprite generator (`kaneko_spr.cpp`).
#[derive(Clone)]
pub struct KanekoSprite {
    /// Chip variant.
    pub kind: KanekoSpriteKind,
    /// Sprite graphics ROM.
    pub rom: Vec<u8>,
    /// Sprite registers (0x10 words).
    pub regs: [u16; 0x10],
    /// Priority comparison table for sprite priority levels 0..=3.
    pub pri_table: [u8; 4],
    /// Global X offset in 10.6 fixed-point units.
    pub xoffs: i32,
    /// Global Y offset in 10.6 fixed-point units.
    pub yoffs: i32,
    /// Base palette index.
    pub colbase: usize,
    /// Flip coordinate handling mode (`0` = normal, `1` = `shogwarr`/`brapboys`).
    pub fliptype: u8,
    /// Global X flip register.
    pub flipx: bool,
    /// Global Y flip register.
    pub flipy: bool,
    /// Whether sprites persist across frames (VU002 reg bit).
    pub keep_sprites: bool,
    /// Double-buffered rendered sprite bitmap (`512x512` storing `(pri << 14) | pen_with_color`).
    pub bitmap: Vec<u16>,
    /// Current sprite mask map (`512x512`) for first-sprite-wins masking.
    pub maskmap: Vec<u8>,
}

impl KanekoSprite {
    /// Creates a new VU002 or KC002 sprite chip.
    #[must_use]
    pub fn new(kind: KanekoSpriteKind, rom: Vec<u8>, colbase: usize) -> Self {
        Self {
            kind,
            rom,
            regs: [0; 0x10],
            pri_table: [1, 2, 3, 8],
            xoffs: 0,
            yoffs: 0,
            colbase,
            fliptype: 0,
            flipx: false,
            flipy: false,
            keep_sprites: false,
            bitmap: vec![0; 512 * 512],
            maskmap: vec![0; 512 * 512],
        }
    }

    /// Resets volatile sprite state.
    pub fn reset(&mut self) {
        self.regs = [0; 0x10];
        self.flipx = false;
        self.flipy = false;
        self.keep_sprites = false;
        self.bitmap.fill(0);
        self.maskmap.fill(0);
    }

    /// Reads a sprite control register.
    #[must_use]
    pub fn regs_read16(&self, byte_off: usize) -> u16 {
        self.regs[(byte_off >> 1) & 0x0f]
    }

    /// Writes a sprite control register (`kaneko_spr.cpp::regs_w`).
    pub fn regs_write16(&mut self, byte_off: usize, value: u16, mask: u16) {
        let idx = (byte_off >> 1) & 0x0f;
        let new_val = (self.regs[idx] & !mask) | (value & mask);
        self.regs[idx] = new_val;
        if idx == 0 && (mask & 0x00ff) != 0 {
            self.flipx = (new_val & 0x0002) != 0;
            self.flipy = (new_val & 0x0001) != 0;
            if self.kind == KanekoSpriteKind::Vu002 {
                self.keep_sprites = (new_val & 0x0004) == 0;
            }
        }
    }

    /// Renders the buffered sprite list into the internal sprite bitmap.
    pub fn render_sprites(
        &mut self,
        spriteram: &[u16],
        vis_x: usize,
        vis_y: usize,
        width: usize,
        height: usize,
    ) {
        self.maskmap.fill(0);
        if !self.keep_sprites {
            self.bitmap.fill(0);
        }
        if self.rom.is_empty() {
            return;
        }
        let max_x = vis_x + width;
        let max_y = vis_y + height;
        let max_coord = if (vis_x + width) > 0x100 { 0x200 << 6 } else { 0x100 << 6 };

        #[derive(Clone, Copy)]
        struct ParsedSprite {
            code: u32,
            color: u32,
            pri: u16,
            sx: i32,
            sy: i32,
            flipx: bool,
            flipy: bool,
        }

        let count = (spriteram.len() / 4).min(0x400);
        let mut parsed = Vec::with_capacity(count);

        let mut latched_x: i32 = 0;
        let mut latched_y: i32 = 0;
        let mut latched_code: u32 = 0;
        let mut latched_color: u32 = 0;
        let mut latched_pri: u16 = 0;
        let mut latched_xoffs: i32 = 0;
        let mut latched_yoffs: i32 = 0;
        let mut latched_flipx = false;
        let mut latched_flipy = false;

        for i in 0..count {
            let base = i * 4;
            let attr = spriteram[base];
            let raw_code = u32::from(spriteram[base + 1]);
            let x_word = spriteram[base + 2];
            let y_word = spriteram[base + 3];

            let (mut code, mut color, mut pri, mut fx, mut fy) = match self.kind {
                KanekoSpriteKind::Vu002 => (
                    raw_code,
                    u32::from((attr & 0x00fc) >> 2),
                    (attr & 0x0300) >> 8,
                    (attr & 0x0002) != 0,
                    (attr & 0x0001) != 0,
                ),
                KanekoSpriteKind::Kc002 => (
                    raw_code + (u32::from(y_word & 1) << 16),
                    u32::from(attr & 0x003f),
                    (attr & 0x00c0) >> 6,
                    (attr & 0x0200) != 0,
                    (attr & 0x0100) != 0,
                ),
            };

            let xoffs_idx = usize::from((attr & 0x1800) >> 11);
            let mut reg_xoffs = i32::from(self.regs[8 + xoffs_idx * 2] as i16);
            let mut reg_yoffs = i32::from(self.regs[8 + xoffs_idx * 2 + 1] as i16);
            reg_yoffs -= i32::from(self.regs[1] as i16);
            if self.flipy {
                reg_yoffs -= (vis_y as i32) << 6;
            } else {
                reg_yoffs += (vis_y as i32) << 6;
            }

            let use_latched_xy = (attr & 0x2000) != 0;
            let use_latched_color = (attr & 0x4000) != 0;
            let use_latched_code = (attr & 0x8000) != 0;

            if use_latched_code {
                latched_code = latched_code.wrapping_add(1);
                code = latched_code;
            } else {
                latched_code = code;
            }

            if use_latched_color {
                color = latched_color;
                pri = latched_pri;
                reg_xoffs = latched_xoffs;
                reg_yoffs = latched_yoffs;
                if self.fliptype == 0 {
                    fx = latched_flipx;
                    fy = latched_flipy;
                }
            } else {
                latched_color = color;
                latched_pri = pri;
                latched_xoffs = reg_xoffs;
                latched_yoffs = reg_yoffs;
                if self.fliptype == 0 {
                    latched_flipx = fx;
                    latched_flipy = fy;
                }
            }

            let mut x = i32::from(x_word);
            let mut y = i32::from(y_word);
            if use_latched_xy {
                x = x.wrapping_add(latched_x);
                y = y.wrapping_add(latched_y);
            }
            latched_x = x;
            latched_y = y;

            let mut fx_coord = reg_xoffs.wrapping_add(x).wrapping_add(self.xoffs);
            let mut fy_coord = reg_yoffs.wrapping_add(y).wrapping_add(self.yoffs);
            if self.flipx {
                fx_coord = max_coord - fx_coord - (16 << 6);
                fx = !fx;
            }
            if self.flipy {
                fy_coord = max_coord - fy_coord - (16 << 6);
                fy = !fy;
            }

            let sx = ((fx_coord & 0x7fc0) - (fx_coord & 0x8000)) / 0x40;
            let sy = ((fy_coord & 0x7fc0) - (fy_coord & 0x8000)) / 0x40;

            parsed.push(ParsedSprite { code, color, pri, sx, sy, flipx: fx, flipy: fy });
        }

        // Draw from last (frontmost) to first so frontmost sprites stamp `maskmap` first.
        for sp in parsed.into_iter().rev() {
            if sp.sx + 16 <= vis_x as i32
                || sp.sx >= max_x as i32
                || sp.sy + 16 <= vis_y as i32
                || sp.sy >= max_y as i32
            {
                continue;
            }

            let pri_bits = sp.pri << 14;
            let code_usize = sp.code as usize;

            for py in 0..16usize {
                let dy = sp.sy + py as i32;
                if dy < vis_y as i32 || dy >= max_y as i32 {
                    continue;
                }
                let src_y = if sp.flipy { 15 - py } else { py };
                let row = (dy as usize) * 512;
                for px in 0..16usize {
                    let dx = sp.sx + px as i32;
                    if dx < vis_x as i32 || dx >= max_x as i32 {
                        continue;
                    }
                    let idx = row + dx as usize;
                    if self.maskmap[idx] != 0 {
                        continue;
                    }
                    let src_x = if sp.flipx { 15 - px } else { px };
                    let pen = match self.kind {
                        KanekoSpriteKind::Vu002 => {
                            decode_16x16x4_msb(&self.rom, code_usize, src_x, src_y)
                        }
                        KanekoSpriteKind::Kc002 => {
                            decode_16x16x8_kc002(&self.rom, code_usize, src_x, src_y)
                        }
                    };
                    if pen != 0 {
                        self.maskmap[idx] = 1;
                        let val = match self.kind {
                            KanekoSpriteKind::Vu002 => ((sp.color as u16) << 4) | u16::from(pen),
                            KanekoSpriteKind::Kc002 => ((sp.color as u16) << 8) | u16::from(pen),
                        };
                        self.bitmap[idx] = pri_bits | (val & 0x3fff);
                    }
                }
            }
        }
    }

    /// Composites the rendered sprite bitmap onto `fb` using `primap` and `pri_table`.
    #[allow(clippy::too_many_arguments)]
    pub fn copy_to_fb(
        &self,
        vis_x: usize,
        vis_y: usize,
        width: usize,
        height: usize,
        palette: &[[u8; 4]],
        fb: &mut [u8],
        primap: &[u8],
    ) {
        let pal_mask = palette.len().saturating_sub(1);
        for sy in 0..height {
            let src_row = (vis_y + sy) * 512;
            let dst_row = sy * width;
            for sx in 0..width {
                let raw = self.bitmap[src_row + vis_x + sx];
                let pix = (raw & 0x3fff) as usize;
                if pix == 0 {
                    continue;
                }
                let pri = ((raw >> 14) & 3) as usize;
                if self.pri_table[pri] > primap[dst_row + sx] {
                    let pal_idx = (self.colbase + pix) & pal_mask;
                    let dst = (dst_row + sx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&palette[pal_idx]);
                }
            }
        }
    }

    /// Bootleg sprite renderer used by `galhustl` and `zipzap` (`kaneko_spr.cpp::bootleg_draw_sprites`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bootleg_sprites(
        &self,
        spriteram: &[u16],
        vis_x: usize,
        vis_y: usize,
        width: usize,
        height: usize,
        palette: &[[u8; 4]],
        fb: &mut [u8],
    ) {
        if self.rom.is_empty() {
            return;
        }
        let pal_mask = palette.len().saturating_sub(1);
        let mut sx: i32 = 0;
        let mut sy: i32 = 0;
        let count = spriteram.len() / 4;
        for i in 0..count {
            let base = i * 4;
            let attr = spriteram[base];
            let code = (spriteram[base + 1] & 0x1fff) as usize;
            let color = ((attr & 0x003c) >> 2) as usize;
            let flipx = (attr & 0x0002) != 0;
            let flipy = (attr & 0x0001) != 0;

            if (attr & 0x6000) == 0x6000 {
                sx += (spriteram[base + 2] >> 6) as i32;
                sy += (spriteram[base + 3] >> 6) as i32;
            } else {
                sx = (spriteram[base + 2] >> 6) as i32;
                sy = (spriteram[base + 3] >> 6) as i32;
            }
            let draw_x = (sx & 0x1ff) - (sx & 0x200);
            let draw_y = (sy & 0x1ff) - (sy & 0x200);

            for py in 0..16usize {
                let yy = draw_y + py as i32 - vis_y as i32;
                if yy < 0 || yy >= height as i32 {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                for px in 0..16usize {
                    let xx = draw_x + px as i32 - vis_x as i32;
                    if xx < 0 || xx >= width as i32 {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = decode_16x16x4_msb(&self.rom, code, src_x, src_y);
                    if pen != 0 {
                        let pal_idx = (self.colbase + color * 16 + pen as usize) & pal_mask;
                        let dst = (yy as usize * width + xx as usize) * 4;
                        fb[dst..dst + 4].copy_from_slice(&palette[pal_idx]);
                    }
                }
            }
        }
    }
}

impl Stateful for KanekoSprite {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KSPR", 1, |io, _| {
            state_u16_slice(io, &mut self.regs);
            self.flipx.state(io);
            self.flipy.state(io);
            self.keep_sprites.state(io);
            state_u16_slice(io, &mut self.bitmap);
            self.maskmap.state(io);
        });
    }
}

/// Graphics tile format for [`KanekoPandora`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PandoraGfxLayout {
    /// Standard `gfx_8x8x4_row_2x2_group_packed_msb` (`snowbros`, `airbustr`, `djboy`, `galpanic`, `hvyunit`, `sandscrp`).
    StandardMsb,
    /// SemiCom `hyperpac_tilelayout` (`hyperpac`, `cookbib2`, `finalttr`, `yutnori`, etc.).
    HyperPac,
}

/// Kaneko Pandora (`PX79C480FP-3`) double-buffered 256x256 sprite chip (`kan_pand.cpp`).
#[derive(Clone)]
pub struct KanekoPandora {
    /// Sprite graphics ROM.
    pub rom: Vec<u8>,
    /// Tile decoding format.
    pub layout: PandoraGfxLayout,
    /// Palette base offset.
    pub colbase: usize,
    /// 4 KiB internal sprite RAM (`0x1000` bytes).
    pub spriteram: Vec<u8>,
    /// Double-buffered 256x256 rendered sprite framebuffer (`0` = transparent).
    pub fb: Vec<u8>,
    /// X offset applied during draw.
    pub xoffset: i32,
    /// Y offset applied during draw.
    pub yoffset: i32,
    /// Background clear pen (`0` normally; `0xc0` for `pzlbreak`, `0xf0` for `yutnori`).
    pub bg_pen: u8,
    /// Whether framebuffer is cleared before each frame's `eof()` draw.
    pub clear_bitmap: bool,
    /// Screen flip flag.
    pub flip_screen: bool,
}

impl KanekoPandora {
    /// Creates a new Pandora sprite chip instance.
    #[must_use]
    pub fn new(rom: Vec<u8>, layout: PandoraGfxLayout, colbase: usize) -> Self {
        Self {
            rom,
            layout,
            colbase,
            spriteram: vec![0; 0x1000],
            fb: vec![0; 256 * 256],
            xoffset: 0,
            yoffset: 0,
            bg_pen: 0,
            clear_bitmap: true,
            flip_screen: false,
        }
    }

    /// Resets volatile Pandora state.
    pub fn reset(&mut self) {
        self.spriteram.fill(0);
        self.fb.fill(self.bg_pen);
        self.clear_bitmap = true;
        self.flip_screen = false;
    }

    #[inline]
    const fn swizzle_z80_offset(offset: usize) -> usize {
        (offset & 0x0800) | ((offset & 0x00ff) << 3) | ((offset >> 8) & 0x07)
    }

    /// Reads 8-bit sprite RAM (Z80 bus with Pandora address-line swizzle).
    #[inline]
    #[must_use]
    pub fn read8(&self, offset: usize) -> u8 {
        self.spriteram[Self::swizzle_z80_offset(offset & 0x0fff)]
    }

    /// Writes 8-bit sprite RAM (Z80 bus with Pandora address-line swizzle).
    #[inline]
    pub fn write8(&mut self, offset: usize, value: u8) {
        let idx = Self::swizzle_z80_offset(offset & 0x0fff);
        self.spriteram[idx] = value;
    }

    /// Reads 16-bit sprite RAM (68000 bus: mirrors byte into both halves).
    #[inline]
    #[must_use]
    pub fn read16_lsb(&self, word_offset: usize) -> u16 {
        let v = u16::from(self.spriteram[word_offset & 0x0fff]);
        v | (v << 8)
    }

    /// Writes 16-bit sprite RAM (68000 bus: accepts either MSB or LSB write).
    #[inline]
    pub fn write16_lsb(&mut self, word_offset: usize, value: u16, mask: u16) {
        let idx = word_offset & 0x0fff;
        if (mask & 0xff00) != 0 {
            self.spriteram[idx] = (value >> 8) as u8;
        }
        if (mask & 0x00ff) != 0 {
            self.spriteram[idx] = (value & 0xff) as u8;
        }
    }

    /// Renders sprite RAM into the 256x256 internal framebuffer (called on VBlank `eof()`).
    pub fn eof(&mut self) {
        if self.clear_bitmap {
            self.fb.fill(self.bg_pen);
        }
        if self.rom.is_empty() {
            return;
        }
        let mut x: i32 = 0;
        let mut y: i32 = 0;

        for offs in (0..0x1000usize).step_by(8) {
            let mut dx = i32::from(self.spriteram[offs + 4]);
            let mut dy = i32::from(self.spriteram[offs + 5]);
            let tilecolour = self.spriteram[offs + 3];
            let attr = self.spriteram[offs + 7];
            let mut flipx = (attr & 0x80) != 0;
            let mut flipy = (attr & 0x40) != 0;
            let tile = (usize::from(attr & 0x3f) << 8) + usize::from(self.spriteram[offs + 6]);

            if (tilecolour & 0x01) != 0 {
                dx |= 0x100;
            }
            if (tilecolour & 0x02) != 0 {
                dy |= 0x100;
            }
            if (tilecolour & 0x04) != 0 {
                x += dx;
                y += dy;
            } else {
                x = dx;
                y = dy;
            }

            let mut sx = x;
            let mut sy = y;
            if self.flip_screen {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            sx += self.xoffset;
            sy += self.yoffset;

            // Sign-extend 9-bit coordinates matching MAME util::sext(sx & 0x1ff, 9).
            sx = ((sx & 0x1ff) << 23) >> 23;
            sy = ((sy & 0x1ff) << 23) >> 23;

            let color = tilecolour & 0xf0;

            for py in 0..16usize {
                let yy = sy + py as i32;
                if !(0..256).contains(&yy) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                let row = (yy as usize) * 256;
                for px in 0..16usize {
                    let xx = sx + px as i32;
                    if !(0..256).contains(&xx) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = match self.layout {
                        PandoraGfxLayout::StandardMsb => {
                            decode_16x16x4_msb(&self.rom, tile, src_x, src_y)
                        }
                        PandoraGfxLayout::HyperPac => {
                            decode_16x16x4_hyperpac(&self.rom, tile, src_x, src_y)
                        }
                    };
                    if pen != 0 {
                        self.fb[row + xx as usize] = color | pen;
                    }
                }
            }
        }
    }

    /// Blits the Pandora 256x256 framebuffer onto `fb` (transparent pen = `0` unless `opaque`).
    #[allow(clippy::too_many_arguments)]
    pub fn update_fb(
        &self,
        opaque: bool,
        vis_x: usize,
        vis_y: usize,
        width: usize,
        height: usize,
        palette: &[[u8; 4]],
        fb: &mut [u8],
    ) {
        let pal_mask = palette.len().saturating_sub(1);
        for sy in 0..height {
            let src_row = ((vis_y + sy) & 0xff) * 256;
            let dst_row = sy * width;
            for sx in 0..width {
                let px = self.fb[src_row + ((vis_x + sx) & 0xff)];
                if px != 0 || opaque {
                    let pal_idx = (self.colbase + px as usize) & pal_mask;
                    let dst = (dst_row + sx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&palette[pal_idx]);
                }
            }
        }
    }
}

impl Stateful for KanekoPandora {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KPND", 1, |io, _| {
            self.spriteram.state(io);
            self.fb.state(io);
            self.clear_bitmap.state(io);
            self.flip_screen.state(io);
        });
    }
}

/// Kaneko CALC1 / hit detection and RNG ASIC (`kaneko_hit.cpp`).
#[derive(Clone)]
pub struct KanekoHit {
    /// Chip variant (`0` = CALC1 / `bonkadv` / `galpanic` / `airbustr` / `sandscrp`, `1` = `gtmr`/`shogwarr`, `2` = `brapboys`).
    pub hit_type: u8,
    /// Bounding box 0: `[x1p, y1p, x1s, y1s, x1_lo, y1_lo]`.
    pub h0: [u16; 6],
    /// Bounding box 1: `[x2p, y2p, x2s, y2s, x2_lo, y2_lo]`.
    pub h1: [u16; 6],
    /// Deterministic PRNG state.
    pub rng_state: u32,
    /// Type 0's multiplier operands (`mult_a`, `mult_b`).
    pub mult: [u16; 2],
    /// Set by a type 0 read of register 0, which resets the board's watchdog; the board clears it.
    pub watchdog_kicked: bool,
}

impl KanekoHit {
    /// Creates a new CALC1 hit-detection chip of the given `hit_type` (`0`, `1`, or `2`).
    #[must_use]
    pub const fn new(hit_type: u8) -> Self {
        Self {
            hit_type,
            h0: [0; 6],
            h1: [0; 6],
            rng_state: 0x1234_5678,
            mult: [0; 2],
            watchdog_kicked: false,
        }
    }

    /// Resets volatile CALC1 state.
    pub fn reset(&mut self) {
        self.h0 = [0; 6];
        self.h1 = [0; 6];
        self.rng_state = 0x1234_5678;
        self.mult = [0; 2];
        self.watchdog_kicked = false;
    }

    /// Type 0's collision word (MAME `kaneko_hit.cpp` `kaneko_hit_type0_r` register `$04`):
    /// the X and Y comparisons of the two positions and whether the boxes overlap.
    fn type0_hit(&self) -> u16 {
        let [x1p, y1p, x1s, y1s, ..] = self.h0;
        let [x2p, y2p, x2s, y2s, ..] = self.h1;
        let mut data = match x1p.cmp(&x2p) {
            core::cmp::Ordering::Greater => 0x0200,
            core::cmp::Ordering::Equal => 0x0400,
            core::cmp::Ordering::Less => 0x0800,
        };
        data |= match y1p.cmp(&y2p) {
            core::cmp::Ordering::Greater => 0x2000,
            core::cmp::Ordering::Equal => 0x4000,
            core::cmp::Ordering::Less => 0x8000,
        };
        // 16-bit arithmetic, kept as signed 16-bit results.
        let x12 = x1p.wrapping_sub(x2p.wrapping_add(x2s)) as i16;
        let y12 = y1p.wrapping_sub(y2p.wrapping_add(y2s)) as i16;
        let x21 = x1p.wrapping_add(x1s).wrapping_sub(x2p) as i16;
        let y21 = y1p.wrapping_add(y1s).wrapping_sub(y2p) as i16;
        if x12 < 0 && y12 < 0 && x21 >= 0 && y21 >= 0 {
            data |= 0x0001;
        }
        data
    }

    fn next_rand(&mut self) -> u16 {
        self.rng_state = self.rng_state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.rng_state >> 16) as u16
    }

    fn check_hit(&self) -> u16 {
        let x1p = self.h0[0] as i16 as i32;
        let x1s = self.h0[2] as i16 as i32;
        let y1p = self.h0[1] as i16 as i32;
        let y1s = self.h0[3] as i16 as i32;
        let x2p = self.h1[0] as i16 as i32;
        let x2s = self.h1[2] as i16 as i32;
        let y2p = self.h1[1] as i16 as i32;
        let y2s = self.h1[3] as i16 as i32;

        let dx = x2p - x1p;
        let dy = y2p - y1p;
        let x_hit = if dx >= 0 { dx <= x1s } else { -dx <= x2s };
        let y_hit = if dy >= 0 { dy <= y1s } else { -dy <= y2s };
        if x_hit && y_hit { 0xffff } else { 0x0000 }
    }

    /// Reads a 16-bit word from CALC1 (word offset `0..=0x0f`).
    pub fn read16(&mut self, word_off: usize) -> u16 {
        match self.hit_type {
            // MAME `kaneko_hit_type0_r`.
            0 => match word_off & 0x0f {
                0x00 => {
                    self.watchdog_kicked = true;
                    0
                }
                0x02 => self.type0_hit(),
                0x08 => ((u32::from(self.mult[0]) * u32::from(self.mult[1])) >> 16) as u16,
                0x09 => (u32::from(self.mult[0]) * u32::from(self.mult[1])) as u16,
                0x0a => self.next_rand(),
                _ => 0,
            },
            1 => match word_off & 0x0f {
                0x00 => self.check_hit(),
                0x02 => {
                    let x1p = (i32::from(self.h0[0] as i16) << 16) | i32::from(self.h0[4]);
                    let x2p = (i32::from(self.h1[0] as i16) << 16) | i32::from(self.h1[4]);
                    let y1p = (i32::from(self.h0[1] as i16) << 16) | i32::from(self.h0[5]);
                    let y2p = (i32::from(self.h1[1] as i16) << 16) | i32::from(self.h1[5]);
                    let _ = (x1p, x2p, y1p, y2p);
                    self.check_hit()
                }
                0x0a => self.next_rand(),
                _ => 0,
            },
            2 => match word_off & 0x0f {
                0x00 => self.check_hit(),
                0x08 | 0x0a => self.next_rand(),
                _ => 0,
            },
            _ => 0,
        }
    }

    /// Writes a 16-bit word to CALC1 (word offset `0..=0x0f`).
    pub fn write16(&mut self, word_off: usize, value: u16, mask: u16) {
        let apply = |slot: &mut u16| {
            *slot = (*slot & !mask) | (value & mask);
        };
        match self.hit_type {
            // MAME `kaneko_hit_type0_w`: x1p, x1s, y1p, y1s, x2p, x2s, y2p, y2s, mult_a, mult_b.
            0 => match word_off & 0x0f {
                0x00 => apply(&mut self.h0[0]),
                0x01 => apply(&mut self.h0[2]),
                0x02 => apply(&mut self.h0[1]),
                0x03 => apply(&mut self.h0[3]),
                0x04 => apply(&mut self.h1[0]),
                0x05 => apply(&mut self.h1[2]),
                0x06 => apply(&mut self.h1[1]),
                0x07 => apply(&mut self.h1[3]),
                0x08 => apply(&mut self.mult[0]),
                0x09 => apply(&mut self.mult[1]),
                _ => {}
            },
            _ => match word_off & 0x0f {
                0x00 => apply(&mut self.h0[0]),
                0x01 => apply(&mut self.h0[4]),
                0x02 => apply(&mut self.h0[1]),
                0x03 => apply(&mut self.h0[5]),
                0x04 => apply(&mut self.h0[2]),
                0x05 => apply(&mut self.h0[3]),
                0x06 => apply(&mut self.h1[0]),
                0x07 => apply(&mut self.h1[4]),
                0x08 => apply(&mut self.h1[1]),
                0x09 => apply(&mut self.h1[5]),
                0x0a => apply(&mut self.h1[2]),
                0x0b => apply(&mut self.h1[3]),
                _ => {}
            },
        }
    }
}

impl Stateful for KanekoHit {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KHIT", 2, |io, v| {
            state_u16_slice(io, &mut self.h0);
            state_u16_slice(io, &mut self.h1);
            self.rng_state.state(io);
            if v >= 2 {
                state_u16_slice(io, &mut self.mult);
                self.watchdog_kicked.state(io);
            }
        });
    }
}

/// Kaneko Toybox MCU HLE (`kaneko_toybox.cpp`, TBSOP01 / TBSOP02).
#[derive(Clone)]
pub struct KanekoToybox {
    /// Decrypted MCU data ROM (`0x20000` bytes, word-swapped matching MAME).
    pub mcudata: Vec<u8>,
    /// True for Bonk's Adventure special subcommands.
    pub is_bonk: bool,
    /// Four 16-bit command handshake registers.
    pub com: [u16; 4],
}

impl KanekoToybox {
    /// Creates and decrypts a Toybox MCU HLE instance.
    #[must_use]
    pub fn new(mut mcudata: Vec<u8>, alt_table: bool, is_bonk: bool) -> Self {
        let table = if alt_table { TOYBOX_DECRYPT_ALT } else { TOYBOX_DECRYPT_NORMAL };
        let len = mcudata.len().min(0x20000);
        for (i, byte) in mcudata.iter_mut().take(len).enumerate() {
            *byte = byte.wrapping_add(table[(i ^ 1) & 0xff]);
        }
        Self { mcudata, is_bonk, com: [0; 4] }
    }

    /// Resets Toybox handshake state.
    pub fn reset(&mut self) {
        self.com = [0; 4];
    }

    /// Writes one of the four `mcu_com{0..3}_w` registers; triggers `mcu_run` when all four are `0xffff`.
    pub fn write_com(
        &mut self,
        idx: usize,
        value: u16,
        mask: u16,
        mcuram: &mut [u8],
        eeprom: &mut Eeprom93c46,
        dsw1: u16,
    ) {
        let slot = &mut self.com[idx & 3];
        *slot = (*slot & !mask) | (value & mask);
        if self.com == [0xffff, 0xffff, 0xffff, 0xffff] {
            self.com = [0; 4];
            self.run_command(mcuram, eeprom, dsw1);
        }
    }

    fn read_mcuram_u16(mcuram: &[u8], byte_off: usize) -> u16 {
        let off = byte_off & (mcuram.len() - 2);
        u16::from_be_bytes([mcuram[off], mcuram[off + 1]])
    }

    fn write_mcuram_u16(mcuram: &mut [u8], byte_off: usize, val: u16) {
        let off = byte_off & (mcuram.len() - 2);
        let bytes = val.to_be_bytes();
        mcuram[off] = bytes[0];
        mcuram[off + 1] = bytes[1];
    }

    fn write_mcuram_words(mcuram: &mut [u8], byte_off: usize, words: &[u16]) {
        for (i, &w) in words.iter().enumerate() {
            Self::write_mcuram_u16(mcuram, byte_off + i * 2, w);
        }
    }

    fn run_command(&mut self, mcuram: &mut [u8], eeprom: &mut Eeprom93c46, dsw1: u16) {
        if mcuram.len() < 0x20 {
            return;
        }
        let mcu_command = Self::read_mcuram_u16(mcuram, 0x0010);
        let mcu_byte_off = Self::read_mcuram_u16(mcuram, 0x0012) as usize;
        let mcu_data = Self::read_mcuram_u16(mcuram, 0x0014);

        match mcu_command >> 8 {
            0x02 => {
                // Read 64 x 16-bit words from 93C46 EEPROM into MCU RAM.
                for i in 0..0x40 {
                    Self::write_mcuram_u16(mcuram, mcu_byte_off + i * 2, eeprom.read_word(i));
                }
            }
            0x42 => {
                // Write 64 x 16-bit words from MCU RAM to 93C46 EEPROM.
                for i in 0..0x40 {
                    eeprom.write_word(i, Self::read_mcuram_u16(mcuram, mcu_byte_off + i * 2));
                }
            }
            0x43 => {
                // Restore default factory EEPROM settings (Bonk's Adventure).
                if self.is_bonk {
                    eeprom.load_words(BONKADV_MCU_43);
                }
            }
            0x03 => {
                // Read DIP switch 1 into MCU RAM.
                Self::write_mcuram_u16(mcuram, mcu_byte_off, dsw1);
            }
            0x04 => {
                // Protection data/code transfer.
                if self.is_bonk {
                    match mcu_data {
                        0x34 => Self::write_mcuram_words(mcuram, mcu_byte_off, BONKADV_MCU_4_34),
                        0x30 => Self::write_mcuram_words(mcuram, mcu_byte_off, BONKADV_MCU_4_30),
                        0x31 => Self::write_mcuram_words(mcuram, mcu_byte_off, BONKADV_MCU_4_31),
                        0x32 => Self::write_mcuram_words(mcuram, mcu_byte_off, BONKADV_MCU_4_32),
                        0x33 => Self::write_mcuram_words(mcuram, mcu_byte_off, BONKADV_MCU_4_33),
                        _ => self.handle_04_subcommand(mcu_data as u8, mcu_byte_off, mcuram),
                    }
                } else {
                    self.handle_04_subcommand(mcu_data as u8, mcu_byte_off, mcuram);
                }
            }
            _ => {}
        }
    }

    fn handle_04_subcommand(&self, mcu_subcmd: u8, ramdest: usize, mcuram: &mut [u8]) {
        if self.mcudata.len() < 0x10200 {
            return;
        }
        let src = &self.mcudata[0x10000..];
        let offs = ((mcu_subcmd & 0x3f) as usize) * 8;
        if offs + 6 > src.len() {
            return;
        }
        let romstart = usize::from(src[offs + 2]) | (usize::from(src[offs + 3]) << 8);
        let romlength = usize::from(src[offs + 4]) | (usize::from(src[offs + 5]) << 8);
        let ram_mask = mcuram.len() - 1;
        for x in 0..romlength {
            if romstart + x < src.len() {
                // MAME writes into little_endian_cast<u8>(mcuram), which maps
                // byte offset `a` to big-endian 68k offset `a ^ 1`.
                mcuram[(ramdest + x) ^ 1 & ram_mask] = src[romstart + x];
            }
        }
    }
}

impl Stateful for KanekoToybox {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KTBX", 1, |io, _| {
            state_u16_slice(io, &mut self.com);
        });
    }
}

/// Kaneko CALC3 MCU HLE (`kaneko_calc3.cpp`) for Shogun Warriors and B.Rap Boys.
#[derive(Clone)]
pub struct KanekoCalc3 {
    /// Raw CALC3 data ROM (`0x20000` bytes).
    pub rom: Vec<u8>,
    /// Handshake status mask (`0x0f` when all 4 com regs written).
    pub status: u8,
    /// Current command base offset in MCU RAM.
    pub command_offset: u16,
    /// Precomputed 16-bit ROM checksum.
    pub crc: u16,
    /// DSW destination offset in MCU RAM.
    pub dsw_addr: u16,
    /// EEPROM dump destination offset in MCU RAM.
    pub eeprom_addr: u16,
    /// Poll/busy offset in MCU RAM.
    pub poll_addr: u16,
    /// Checksum destination offset in MCU RAM.
    pub checksum_addr: u16,
    /// Base 68000 write address (`0x20xxxx`).
    pub write_addr: u32,
    /// Current stack/write pointer (`0x20xxxx`).
    pub write_addr_current: u32,
    /// Last 2-byte header unpacked from a table.
    pub data_header: [u8; 2],
}

impl KanekoCalc3 {
    /// Creates a CALC3 MCU HLE instance and computes its ROM checksum.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let mut crc: u16 = 0;
        for &b in rom.iter().take(0x20000) {
            crc = crc.wrapping_add(u16::from(b));
        }
        Self {
            rom,
            status: 0,
            command_offset: 0,
            crc,
            dsw_addr: 0,
            eeprom_addr: 0,
            poll_addr: 0,
            checksum_addr: 0,
            write_addr: 0,
            write_addr_current: 0,
            data_header: [0; 2],
        }
    }

    /// Resets volatile CALC3 state.
    pub fn reset(&mut self) {
        self.status = 0;
        self.command_offset = 0;
        self.dsw_addr = 0;
        self.eeprom_addr = 0;
        self.poll_addr = 0;
        self.checksum_addr = 0;
        self.write_addr = 0;
        self.write_addr_current = 0;
        self.data_header = [0; 2];
    }

    /// Records a write to `mcu_com{n}_w`.
    pub fn write_com(&mut self, n: u8) {
        self.status |= 1 << (n & 3);
    }

    fn read_mcuram_u16(mcuram: &[u8], off: usize) -> u16 {
        let a = off & (mcuram.len() - 2);
        u16::from_be_bytes([mcuram[a], mcuram[a + 1]])
    }

    fn write_mcuram_u16(mcuram: &mut [u8], off: usize, val: u16) {
        let a = off & (mcuram.len() - 2);
        let b = val.to_be_bytes();
        mcuram[a] = b[0];
        mcuram[a + 1] = b[1];
    }

    fn write_mcuram_u8(mcuram: &mut [u8], off: usize, val: u8) {
        let a = off & (mcuram.len() - 1);
        mcuram[a] = val;
    }

    fn decompress_table(
        &mut self,
        tabnum: u8,
        dst_68k: u32,
        mcuram: &mut [u8],
        eeprom: &mut Eeprom93c46,
    ) -> usize {
        if self.rom.len() < 8 {
            return 0;
        }
        let mut offset = 1usize;
        for _ in 0..tabnum {
            if offset >= self.rom.len() {
                return 0;
            }
            let bso = usize::from(self.rom[offset]);
            offset += bso + 1;
            if offset + 2 > self.rom.len() {
                return 0;
            }
            let len = usize::from(self.rom[offset]) | (usize::from(self.rom[offset + 1]) << 8);
            offset += len + 2;
        }
        if offset + 4 > self.rom.len() {
            return 0;
        }
        let blocksize_offset = usize::from(self.rom[offset]);
        let mode = self.rom[offset + 1];
        let alt_raw = self.rom[offset + 2];
        let shift = (alt_raw & 0xf0) >> 4;
        let subtract_type = alt_raw & 0x03;
        let alt_swaps = (alt_raw & 0x0c) >> 2;
        let key_byte = self.rom[offset + 3];

        let (inline_base, inline_size) =
            if blocksize_offset > 3 { (offset + 4, blocksize_offset - 3) } else { (0, 0) };
        offset += blocksize_offset + 1;
        if offset + 2 > self.rom.len() {
            return 0;
        }
        let length = usize::from(self.rom[offset]) | (usize::from(self.rom[offset + 1]) << 8);
        offset += 2;

        if length == 0 {
            if mode == 0x06 {
                self.write_addr_current = 0x20_2000;
            } else if mode == 0x08 {
                for i in 0..0x40 {
                    eeprom.write_word(
                        i,
                        Self::read_mcuram_u16(mcuram, self.eeprom_addr as usize + i * 2),
                    );
                }
            }
            return 0;
        }

        let dst_off = (dst_68k.wrapping_sub(0x20_0000)) as usize;
        if inline_size > 0 {
            for i in 0..length {
                if offset + i >= self.rom.len() {
                    break;
                }
                let mut dat = self.rom[offset + i];
                let imod = i % inline_size;
                let inlinet = self.rom[inline_base + imod];
                if subtract_type == 3 && alt_swaps == 0 {
                    dat = dat.wrapping_sub(inlinet);
                    if (imod & 1) == 0 {
                        dat = dat.wrapping_sub(CALC3_EXTRA1[(imod >> 1) % CALC3_EXTRA1.len()]);
                    }
                } else if ((i / inline_size) & 1) == 0 {
                    if (imod & 1) != 0 {
                        dat = dat.wrapping_sub(inlinet).rotate_left(u32::from(shift));
                    } else {
                        let ex = CALC3_EXTRA1[(imod >> 1) % CALC3_EXTRA1.len()];
                        if subtract_type != 2 {
                            dat = dat.wrapping_sub(inlinet).wrapping_sub(ex);
                        } else {
                            dat = dat.wrapping_add(inlinet).wrapping_add(ex);
                        }
                        dat = dat.rotate_left(u32::from(8 - shift));
                    }
                } else if (imod & 1) == 0 {
                    dat = dat.wrapping_sub(inlinet).rotate_left(u32::from(shift));
                } else {
                    let ex = CALC3_EXTRA2[(imod >> 1) % CALC3_EXTRA2.len()];
                    if subtract_type != 2 {
                        dat = dat.wrapping_sub(ex);
                    } else {
                        dat = dat.wrapping_add(ex);
                    }
                    dat = dat.rotate_left(u32::from(8 - shift));
                }

                if i > 1 {
                    Self::write_mcuram_u8(mcuram, dst_off + i, dat);
                } else {
                    self.data_header[i] = dat;
                }
            }
        } else if let Some(key) = calc3_key(key_byte) {
            for i in 0..length {
                if offset + i >= self.rom.len() {
                    break;
                }
                let mut dat = self.rom[offset + i];
                let keydat = key[i & 0x3f];
                match subtract_type {
                    1 => {
                        if (i & 1) != 0 {
                            dat = dat.wrapping_add(keydat);
                        } else {
                            dat = dat.wrapping_sub(keydat);
                        }
                    }
                    2 => {
                        if (i & 1) == 0 {
                            dat = dat.wrapping_add(keydat);
                        } else {
                            dat = dat.wrapping_sub(keydat);
                        }
                    }
                    3 => dat = dat.wrapping_sub(keydat),
                    _ => {}
                }
                dat = match alt_swaps {
                    1 => dat.rotate_left(u32::from(8 - shift)),
                    2 => dat.rotate_left(u32::from(shift)),
                    _ => {
                        if (i & 1) == 0 {
                            dat.rotate_left(u32::from(8 - shift))
                        } else {
                            dat.rotate_left(u32::from(shift))
                        }
                    }
                };
                if i > 1 {
                    Self::write_mcuram_u8(mcuram, dst_off + i, dat);
                } else {
                    self.data_header[i] = dat;
                }
            }
        }
        length
    }

    /// Periodic CALC3 service tick (called once per frame, matching MAME's 59.1854 Hz timer).
    pub fn tick(&mut self, mcuram: &mut [u8], eeprom: &mut Eeprom93c46, dsw_byte: u8) {
        if self.status != 0x0f || mcuram.len() < 0x100 {
            return;
        }
        if self.dsw_addr != 0 {
            Self::write_mcuram_u8(mcuram, self.dsw_addr as usize, !dsw_byte);
        }
        let cmd_off = self.command_offset as usize;
        let cmd = Self::read_mcuram_u16(mcuram, cmd_off);
        if cmd == 0 {
            return;
        }
        if cmd == 0x00ff {
            Self::write_mcuram_u16(mcuram, cmd_off, 0);
            self.dsw_addr = Self::read_mcuram_u16(mcuram, 2);
            self.eeprom_addr = Self::read_mcuram_u16(mcuram, 4);
            self.command_offset = Self::read_mcuram_u16(mcuram, 6);
            self.poll_addr = Self::read_mcuram_u16(mcuram, 8);
            self.checksum_addr = Self::read_mcuram_u16(mcuram, 10);
            self.write_addr = (u32::from(Self::read_mcuram_u16(mcuram, 12)) << 16)
                | u32::from(Self::read_mcuram_u16(mcuram, 14));
            self.write_addr_current = self.write_addr;
            Self::write_mcuram_u16(mcuram, self.checksum_addr as usize, self.crc);
            for i in 0..0x40 {
                Self::write_mcuram_u16(
                    mcuram,
                    self.eeprom_addr as usize + i * 2,
                    eeprom.read_word(i),
                );
            }
        } else {
            let num_transfers = cmd as usize;
            Self::write_mcuram_u16(mcuram, cmd_off, 0);
            for i in 0..num_transfers.min(64) {
                let param1 = Self::read_mcuram_u16(mcuram, cmd_off + 2 + i * 4);
                let param2 = Self::read_mcuram_u16(mcuram, cmd_off + 4 + i * 4);
                let tab = (param1 >> 8) as u8;
                let cmd_addr = param2 as usize;
                let unk = (param1 & 0xff) as i8 as i32;
                let len = self.decompress_table(
                    tab,
                    self.write_addr_current.wrapping_sub(2),
                    mcuram,
                    eeprom,
                );
                if len > 0 {
                    Self::write_mcuram_u8(mcuram, cmd_addr, self.data_header[0]);
                    Self::write_mcuram_u8(mcuram, cmd_addr + 1, self.data_header[1]);
                    let wback = (cmd_addr as i32).wrapping_add(unk) as usize;
                    Self::write_mcuram_u16(
                        mcuram,
                        wback,
                        ((self.write_addr_current >> 16) & 0xffff) as u16,
                    );
                    Self::write_mcuram_u16(
                        mcuram,
                        wback + 2,
                        (self.write_addr_current & 0xffff) as u16,
                    );
                    self.write_addr_current =
                        self.write_addr_current.wrapping_add(((len + 3) & !1) as u32);
                }
            }
        }
    }
}

impl Stateful for KanekoCalc3 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KCL3", 1, |io, _| {
            self.status.state(io);
            self.command_offset.state(io);
            self.dsw_addr.state(io);
            self.eeprom_addr.state(io);
            self.poll_addr.state(io);
            self.checksum_addr.state(io);
            self.write_addr.state(io);
            self.write_addr_current.state(io);
            self.data_header.state(io);
        });
    }
}

/// Kaneko GRAP2 RLE background blitter + 512x512 framebuffer (`kaneko_grap2.cpp`, Gals Panic 3).
#[derive(Clone)]
pub struct KanekoGrap2 {
    /// 512x512 16-bit framebuffer (`0x40000` words).
    pub fb: Vec<u16>,
    /// 257-entry palette raw words (0..=255 + bgcol at 256).
    pub pal_raw: [u16; 257],
    /// Pre-converted RGBA palette.
    pub pal_rgba: [[u8; 4]; 257],
    /// Unknown RAM 1 (`0x200` words).
    pub unk1: Vec<u16>,
    /// Unknown RAM 2 (`0x200` words).
    pub unk2: Vec<u16>,
    /// Scroll X register.
    pub scroll_x: u16,
    /// Scroll Y register.
    pub scroll_y: u16,
    /// Enable register.
    pub enable: u16,
    /// Toggle status bit.
    pub regs1_i: u16,
    /// Brightness 1 register.
    pub bright1: u16,
    /// Brightness 2 register.
    pub bright2: u16,
    /// Source ROM address registers (high, low).
    pub addr_regs: [u16; 2],
    /// Destination Y register.
    pub regs2: u16,
}

impl KanekoGrap2 {
    /// Creates a new GRAP2 chip instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            fb: vec![0; 0x40000],
            pal_raw: [0; 257],
            pal_rgba: [[0, 0, 0, 0xff]; 257],
            unk1: vec![0; 0x200],
            unk2: vec![0; 0x200],
            scroll_x: 0,
            scroll_y: 0,
            enable: 0,
            regs1_i: 0,
            bright1: 0,
            bright2: 0,
            addr_regs: [0; 2],
            regs2: 0,
        }
    }

    /// Resets volatile GRAP2 state.
    pub fn reset(&mut self) {
        self.fb.fill(0);
        self.pal_raw = [0; 257];
        self.pal_rgba = [[0, 0, 0, 0xff]; 257];
        self.unk1.fill(0);
        self.unk2.fill(0);
        self.scroll_x = 0;
        self.scroll_y = 0;
        self.enable = 0;
        self.regs1_i = 0;
        self.bright1 = 0;
        self.bright2 = 0;
        self.addr_regs = [0; 2];
        self.regs2 = 0;
    }

    /// Reads 16-bit value from the 2 MiB GRAP2 region (`0x000000..=0x1fffff`).
    pub fn read16(&mut self, offset: u32) -> u16 {
        let off = offset & 0x1f_fffe;
        match off {
            0x00_0000..=0x00_03ff => self.unk1[(off >> 1) as usize],
            0x00_0800..=0x00_0bff => self.unk2[((off - 0x800) >> 1) as usize],
            0x00_0c00..=0x00_0c1f => match (off - 0xc00) >> 1 {
                0x02 => self.enable,
                0x08 => self.bright1,
                0x09 => self.bright2,
                0x0b => {
                    self.regs1_i ^= 1;
                    0xfffe | ((!self.regs1_i) & 1)
                }
                _ => 0,
            },
            0x08_0000..=0x08_01ff => self.pal_raw[((off - 0x8_0000) >> 1) as usize],
            0x10_0000..=0x17_ffff => self.fb[((off - 0x10_0000) >> 1) as usize],
            _ => 0,
        }
    }

    /// Writes 16-bit value to the 2 MiB GRAP2 region.
    pub fn write16(&mut self, offset: u32, value: u16, mask: u16, rle_rom: &[u8]) {
        let off = offset & 0x1f_fffe;
        let apply = |slot: &mut u16| *slot = (*slot & !mask) | (value & mask);
        match off {
            0x00_0000..=0x00_03ff => apply(&mut self.unk1[(off >> 1) as usize]),
            0x00_0400 => apply(&mut self.scroll_x),
            0x00_0800..=0x00_0bff => apply(&mut self.unk2[((off - 0x800) >> 1) as usize]),
            0x00_0c00 => apply(&mut self.scroll_y),
            0x00_0c02 => apply(&mut self.enable),
            0x00_0c06 => {
                apply(&mut self.pal_raw[0x100]);
                self.pal_rgba[0x100] = xgrb555_to_rgba(self.pal_raw[0x100]);
            }
            0x00_0c10 => apply(&mut self.bright1),
            0x00_0c12 => apply(&mut self.bright2),
            0x00_0c18 => apply(&mut self.addr_regs[0]),
            0x00_0c1a => apply(&mut self.addr_regs[1]),
            0x00_0c1c => apply(&mut self.regs2),
            0x00_0c1e => {
                let data = value & mask;
                let address = (u32::from(self.addr_regs[0]) << 16) | u32::from(self.addr_regs[1]);
                let dst = u32::from(data & 0x1ff) | (u32::from(self.regs2 & 0x1ff) << 9);
                if (data & 0xf000) == 0x3000 {
                    self.do_rle(address as usize, dst as usize, rle_rom);
                }
            }
            0x08_0000..=0x08_01ff => {
                let idx = ((off - 0x8_0000) >> 1) as usize;
                apply(&mut self.pal_raw[idx]);
                self.pal_rgba[idx] = xgrb555_to_rgba(self.pal_raw[idx]);
            }
            0x10_0000..=0x17_ffff => {
                apply(&mut self.fb[((off - 0x10_0000) >> 1) as usize]);
            }
            _ => {}
        }
    }

    fn do_rle(&mut self, mut address: usize, mut dst: usize, rom: &[u8]) {
        if rom.is_empty() {
            return;
        }
        let rom_mask = rom.len() - 1;
        let mut rle_count = 0usize;
        let mut normal_count = 0usize;
        let mut data = 0u8;
        let mut guard = 0usize;
        while dst < 0x40000 && guard < 0x80000 {
            guard += 1;
            if rle_count == 0 && normal_count == 0 {
                let code = rom[address & rom_mask];
                address += 1;
                if (code & 0x80) != 0 {
                    normal_count = usize::from(code & 0x7f) + 1;
                } else {
                    rle_count = usize::from(code & 0x7f) + 1;
                    data = rom[address & rom_mask];
                    address += 1;
                }
            } else if rle_count > 0 {
                self.fb[dst] = u16::from(data);
                dst += 1;
                rle_count -= 1;
            } else {
                data = rom[address & rom_mask];
                address += 1;
                self.fb[dst] = u16::from(data);
                dst += 1;
                normal_count -= 1;
            }
        }
    }
}

impl Default for KanekoGrap2 {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for KanekoGrap2 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KGP2", 1, |io, _| {
            state_u16_slice(io, &mut self.fb);
            state_u16_slice(io, &mut self.pal_raw);
            state_u16_slice(io, &mut self.unk1);
            state_u16_slice(io, &mut self.unk2);
            self.scroll_x.state(io);
            self.scroll_y.state(io);
            self.enable.state(io);
            self.regs1_i.state(io);
            self.bright1.state(io);
            self.bright2.state(io);
            state_u16_slice(io, &mut self.addr_regs);
            self.regs2.state(io);
        });
        if io.loading() {
            for i in 0..257 {
                self.pal_rgba[i] = xgrb555_to_rgba(self.pal_raw[i]);
            }
        }
    }
}

/// Kaneko Supernova / Gals Panic 3 RLE sprite generator (`kaneko_rlespr.cpp`).
#[derive(Clone)]
pub struct KanekoRleSprites {
    /// RLE sprite ROM.
    pub rom: Vec<u8>,
    /// 512x512 16-bit rendered sprite bitmap (`(pri << 14) | (color << 8) | pix`).
    pub bitmap: Vec<u16>,
    /// Temporary RLE decode buffer (64x64 = 4096 bytes).
    decode_buf: Vec<u8>,
}

impl KanekoRleSprites {
    /// Creates a new RLE sprite generator.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        Self { rom, bitmap: vec![0; 512 * 512], decode_buf: vec![0; 0x1000] }
    }

    /// Resets volatile sprite bitmap.
    pub fn reset(&mut self) {
        self.bitmap.fill(0);
    }

    /// Draws the decoded sprite of `size` at `at` (in 64ths of a pixel), zoomed by `zoom` (the shrink and the
    /// step of each axis, in 65536ths), as `kaneko_rlespr.cpp` steps through it.
    #[allow(clippy::too_many_arguments)]
    fn blit_zoomed(
        bitmap: &mut [u16],
        src: &[u8],
        at: (i32, i32),
        size: (i32, i32),
        zoom: [u16; 4],
        flip: (bool, bool),
        colour: u16,
        area: (i32, i32),
    ) {
        let zxs = 0x10000u32 - u32::from(zoom[0]);
        let zxd = 0x10000i32 - i32::from(zoom[1]);
        let zys = 0x10000u32 - u32::from(zoom[2]);
        let zyd = 0x10000i32 - i32::from(zoom[3]);
        if zxd <= 0 || zyd <= 0 {
            return;
        }
        let (max_x, max_y) = (area.0 << 16, area.1 << 16);
        let (sx_lim, sy_lim) = ((size.0 as u32) << 16, (size.1 as u32) << 16);
        let (mut x, mut y) = (at.0 << 10, at.1 << 10);
        let (mut bxs, mut bys) = (0u32, 0u32);
        let step = size.0 as usize;
        if !flip.0 {
            while x < 0 && bxs < sx_lim {
                bxs = bxs.wrapping_add(zxs);
                x = x.wrapping_add(zxd);
            }
        } else {
            while x >= max_x && bxs < sx_lim {
                bxs = bxs.wrapping_add(zxs);
                x = x.wrapping_sub(zxd);
            }
        }
        if !flip.1 {
            while y < 0 && bys < sy_lim {
                bys = bys.wrapping_add(zys);
                y = y.wrapping_add(zyd);
            }
        } else {
            while y >= max_y && bys < sy_lim {
                bys = bys.wrapping_add(zys);
                y = y.wrapping_sub(zyd);
            }
        }
        let mut row = ((bys >> 16) as usize) * step;
        let (mut ys, mut yd) = (bys, y);
        while ys < sy_lim && if !flip.1 { yd < max_y } else { yd >= 0 } {
            let dy = (yd >> 16) as usize;
            if dy < area.1 as usize {
                let line = &mut bitmap[dy * 512..dy * 512 + area.0 as usize];
                let (mut xs, mut xd) = (bxs, x);
                while xs < sx_lim && if !flip.0 { xd < max_x } else { xd >= 0 } {
                    let val = src[(row + ((xs >> 16) as usize & 0x3F)) % src.len()];
                    let dx = (xd >> 16) as usize;
                    if val != 0 && dx < line.len() {
                        line[dx] = u16::from(val) + colour;
                    }
                    let old = xd;
                    loop {
                        xs = xs.wrapping_add(zxs);
                        xd = if !flip.0 { xd.wrapping_add(zxd) } else { xd.wrapping_sub(zxd) };
                        if ((xd ^ old) & !0xFFFF) != 0 || xs >= sx_lim {
                            break;
                        }
                    }
                }
            }
            let old = yd;
            let mut old_ys = ys;
            loop {
                ys = ys.wrapping_add(zys);
                yd = if !flip.1 { yd.wrapping_add(zyd) } else { yd.wrapping_sub(zyd) };
                if ((yd ^ old) & !0xFFFF) != 0 || ys >= sy_lim {
                    break;
                }
            }
            while ((ys ^ old_ys) & !0xFFFF) != 0 {
                row += step;
                old_ys = old_ys.wrapping_add(0x10000);
            }
        }
    }

    fn rle_skip(&self, mut romoffset: usize, mut size: i32) -> usize {
        if self.rom.is_empty() {
            return 0;
        }
        let rom_mask = self.rom.len() - 1;
        let rom = &self.rom;
        while size > 0 {
            let code = rom[romoffset & rom_mask];
            romoffset += 1;
            let count = usize::from(code & 0x7f) + 1;
            size -= count as i32;
            if (code & 0x80) != 0 {
                romoffset += count;
            } else {
                romoffset += 1;
            }
        }
        romoffset & rom_mask
    }

    fn rle_decode(&mut self, mut romoffset: usize, mut size: i32) -> (usize, bool) {
        if self.rom.is_empty() {
            return (0, false);
        }
        let rom_len = self.rom.len();
        let rom_mask = rom_len - 1;
        let rom_pow2 = rom_len.is_power_of_two();
        let rom = &self.rom;
        let buf = &mut self.decode_buf;
        let mut decode_off = 0usize;
        let mut has_nonzero = false;
        while size > 0 {
            let code = rom[romoffset & rom_mask];
            romoffset += 1;
            let count = usize::from(code & 0x7f) + 1;
            size -= count as i32;
            if (code & 0x80) != 0 {
                let src_start = romoffset & rom_mask;
                if rom_pow2 && decode_off + count <= 0x1000 && src_start + count <= rom_len {
                    let src = &rom[src_start..src_start + count];
                    buf[decode_off..decode_off + count].copy_from_slice(src);
                    if !has_nonzero && src.iter().any(|&b| b != 0) {
                        has_nonzero = true;
                    }
                    romoffset += count;
                    decode_off += count;
                } else {
                    for _ in 0..count {
                        let b = rom[romoffset & rom_mask];
                        if b != 0 {
                            has_nonzero = true;
                        }
                        buf[decode_off & 0xfff] = b;
                        romoffset += 1;
                        decode_off += 1;
                    }
                }
            } else {
                let val = rom[romoffset & rom_mask];
                romoffset += 1;
                if val != 0 {
                    has_nonzero = true;
                }
                if decode_off + count <= 0x1000 {
                    buf[decode_off..decode_off + count].fill(val);
                    decode_off += count;
                } else {
                    for _ in 0..count {
                        buf[decode_off & 0xfff] = val;
                        decode_off += 1;
                    }
                }
            }
        }
        (romoffset & rom_mask, has_nonzero)
    }

    /// Renders RLE sprites from `spriteram32` and `regs32` into the 512x512 sprite bitmap.
    pub fn draw_sprites(
        &mut self,
        spriteram32: &[u32],
        regs32: &[u32],
        width: usize,
        height: usize,
    ) {
        let clear_bitmap = (regs32[1] & 0x04) == 0;
        let disabled = (regs32[1] & 0x08) != 0;
        let w_clamped = width.min(512);
        let h_clamped = height.min(512);
        if clear_bitmap {
            for y in 0..h_clamped {
                let row = y * 512;
                self.bitmap[row..row + w_clamped].fill(0);
            }
        }
        if disabled || self.rom.is_empty() {
            return;
        }
        let group_enable = (regs32[0] & 0x40) != 0;
        let sprite_flip = (regs32[1] & 0x03) as u8;
        let sprite_y_scroll = (((regs32[2] & 0x7fff) << 1) as i16 >> 1) as i32;
        let sprite_x_scroll = (((regs32[4] & 0x7fff) << 1) as i16 >> 1) as i32;
        let group_x: [i32; 4] = [
            (regs32[6] & 0xffff) as i16 as i32,
            (regs32[8] & 0xffff) as i16 as i32,
            (regs32[10] & 0xffff) as i16 as i32,
            (regs32[12] & 0xffff) as i16 as i32,
        ];
        let group_y: [i32; 4] = [
            (regs32[7] & 0xffff) as i16 as i32,
            (regs32[9] & 0xffff) as i16 as i32,
            (regs32[11] & 0xffff) as i16 as i32,
            (regs32[13] & 0xffff) as i16 as i32,
        ];

        let mut pri: u16 = 0;
        let mut colour: u16 = 0;
        let mut endromoffs: usize = 0;
        let mut xpos: i16 = 0;
        let mut ypos: i16 = 0;

        let w_i32 = width as i32;
        let h_i32 = height as i32;
        let chunks = spriteram32.as_chunks::<4>().0;

        for (idx, chunk) in chunks.iter().enumerate() {
            let mut xflip = (chunk[0] & 0x200) != 0;
            let mut yflip = (chunk[0] & 0x100) != 0;
            let ysize = ((((chunk[0] >> 28) & 3) + 1) * 16) as usize;
            let xsize = ((((chunk[0] >> 24) & 3) + 1) * 16) as usize;
            let joint = (chunk[0] >> 13) & 7;

            if (joint & 1) == 0 {
                xpos = (chunk[2] & 0xffff) as i16;
                ypos = (chunk[3] & 0xffff) as i16;
                xpos = xpos.wrapping_add(sprite_x_scroll as i16);
                ypos = ypos.wrapping_add(sprite_y_scroll as i16);
                if group_enable {
                    let g = ((chunk[0] >> 11) & 3) as usize;
                    xpos = xpos.wrapping_add(group_x[g] as i16);
                    ypos = ypos.wrapping_add(group_y[g] as i16);
                }
            } else {
                xpos = xpos.wrapping_add((chunk[2] & 0xffff) as i16);
                ypos = ypos.wrapping_add((chunk[3] & 0xffff) as i16);
            }

            let mut sx = i32::from(xpos);
            let mut sy = i32::from(ypos);
            if (sprite_flip & 2) != 0 {
                xflip = !xflip;
                sx = (w_i32 << 6) - sx;
            }
            if (sprite_flip & 1) != 0 {
                yflip = !yflip;
                sy = (h_i32 << 6) - sy;
            }

            if (joint & 2) == 0 {
                colour = (chunk[0] & 0x3f) as u16;
            }
            let romoffset = if (joint & 4) == 0 {
                pri = ((chunk[0] >> 6) & 3) as u16;
                (chunk[1] & 0x07ff_ffff) as usize
            } else {
                endromoffs
            };

            // Zoom: a shrink in the top byte of each position word and a step in the next, or with bit 23
            // a step of all of their top half.
            let (s2, s3) = (chunk[2], chunk[3]);
            let zoom = if chunk[0] & 0x0080_0000 == 0 {
                [s2 >> 24 << 8, (s2 >> 16 & 0xFF) << 8, s3 >> 24 << 8, (s3 >> 16 & 0xFF) << 8]
                    .map(|v| v as u16)
            } else {
                [0, (s2 >> 16) as u16, 0, (s3 >> 16) as u16]
            };
            let draw_x0 = (sx >> 6) - if xflip { xsize as i32 } else { 0 };
            let draw_y0 = (sy >> 6) - if yflip { ysize as i32 } else { 0 };
            let xs_i32 = xsize as i32;
            let ys_i32 = ysize as i32;
            let visible = zoom != [0; 4]
                || (draw_x0 + xs_i32 > 0
                    && draw_x0 < w_i32
                    && draw_y0 + ys_i32 > 0
                    && draw_y0 < h_i32);

            if !visible {
                let next_needs_offs =
                    chunks.get(idx + 1).is_some_and(|next| ((next[0] >> 13) & 4) != 0);
                if next_needs_offs {
                    endromoffs = self.rle_skip(romoffset, (xsize * ysize) as i32);
                }
                continue;
            }

            let (next_offs, has_nonzero) = self.rle_decode(romoffset, (xsize * ysize) as i32);
            endromoffs = next_offs;
            if !has_nonzero {
                continue;
            }

            let out_colour = (colour << 8) | (pri << 14);
            if zoom != [0; 4] {
                let area = (w_i32, h_i32);
                let size = (xsize as i32, ysize as i32);
                Self::blit_zoomed(
                    &mut self.bitmap,
                    &self.decode_buf,
                    (sx, sy),
                    size,
                    zoom,
                    (xflip, yflip),
                    out_colour,
                    area,
                );
                continue;
            }
            let dy_start = draw_y0.max(0);
            let dy_end = (draw_y0 + ys_i32).min(h_i32);
            let dx_start = draw_x0.max(0);
            let dx_end = (draw_x0 + xs_i32).min(w_i32);
            let x_span = (dx_end - dx_start) as usize;
            let dst_x0 = dx_start as usize;
            let rel_x0 = (dx_start - draw_x0) as usize;

            for dy in dy_start..dy_end {
                let rel_y = (dy - draw_y0) as usize;
                let yy = if yflip { ysize - 1 - rel_y } else { rel_y };
                let src_row = yy * xsize;
                let dst_start = (dy as usize) * 512 + dst_x0;
                let dst_span = &mut self.bitmap[dst_start..dst_start + x_span];

                if !xflip {
                    let src = &self.decode_buf[src_row + rel_x0..src_row + rel_x0 + x_span];
                    for (dst, &pix) in dst_span.iter_mut().zip(src.iter()) {
                        if pix != 0 {
                            *dst = u16::from(pix) + out_colour;
                        }
                    }
                } else {
                    let src = &self.decode_buf
                        [src_row + xsize - rel_x0 - x_span..src_row + xsize - rel_x0];
                    for (dst, &pix) in dst_span.iter_mut().zip(src.iter().rev()) {
                        if pix != 0 {
                            *dst = u16::from(pix) + out_colour;
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for KanekoRleSprites {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KRLE", 1, |io, _| {
            state_u16_slice(io, &mut self.bitmap);
        });
    }
}
