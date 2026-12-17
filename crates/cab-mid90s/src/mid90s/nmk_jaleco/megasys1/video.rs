//! Jaleco MegaSystem 1 video hardware: 3x `ms1_tmap` scrolling tilemaps
//! (8x8 and 16x16 modes), double-buffered object/sprite engine with mosaic and
//! trail effects, priority PROM decoder, and 1024-color palette RAM.
//!
//! Derived from audited MAME `mame0289` (`src/mame/jaleco/megasys1_v.cpp`,
//! `ms1_tmap.cpp`, and `ms1_tmap.h`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

use super::config::SystemKind;

/// Native visible horizontal resolution in pixels.
pub const SCREEN_WIDTH: u32 = 256;
/// Native visible vertical resolution in pixels (`visarea` lines `16..240`).
pub const SCREEN_HEIGHT: u32 = 224;
/// First visible screen scanline (`visarea.min_y`).
pub const VIS_MIN_Y: usize = 16;
/// Exclusive last visible screen scanline (`visarea.max_y + 1`).
pub const VIS_MAX_Y: usize = 240;

const TILES_PER_PAGE_X: usize = 32;
const TILES_PER_PAGE_Y: usize = 32;
const TILES_PER_PAGE: usize = TILES_PER_PAGE_X * TILES_PER_PAGE_Y;

/// Decodes MAME `gfx_8x8x4_packed_msb` tile ROM into chunky 8x8 pixels (64 bytes per tile).
#[must_use]
pub fn decode_8x8_packed_msb(rom: &[u8]) -> (Vec<u8>, usize) {
    let num_tiles = rom.len() / 32;
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        let src = &rom[t * 32..t * 32 + 32];
        let dst = &mut out[t * 64..t * 64 + 64];
        for (i, &b) in src.iter().enumerate() {
            dst[i * 2] = (b >> 4) & 0x0F;
            dst[i * 2 + 1] = b & 0x0F;
        }
    }
    (out, num_tiles)
}

/// Decodes MAME `gfx_8x8x4_col_2x2_group_packed_msb` sprite ROM into chunky 16x16 sprites
/// (256 bytes per sprite).
#[must_use]
pub fn decode_16x16_col2x2_packed_msb(rom: &[u8]) -> (Vec<u8>, usize) {
    let (tiles8, num8) = decode_8x8_packed_msb(rom);
    let num16 = num8 / 4;
    let mut out = vec![0u8; num16 * 256];
    for t in 0..num16 {
        let s0 = &tiles8[(t * 4) * 64..(t * 4 + 1) * 64];
        let s1 = &tiles8[(t * 4 + 1) * 64..(t * 4 + 2) * 64];
        let s2 = &tiles8[(t * 4 + 2) * 64..(t * 4 + 3) * 64];
        let s3 = &tiles8[(t * 4 + 3) * 64..(t * 4 + 4) * 64];
        let dst = &mut out[t * 256..t * 256 + 256];
        for y in 0..8 {
            dst[y * 16..y * 16 + 8].copy_from_slice(&s0[y * 8..y * 8 + 8]);
            dst[(y + 8) * 16..(y + 8) * 16 + 8].copy_from_slice(&s1[y * 8..y * 8 + 8]);
            dst[y * 16 + 8..y * 16 + 16].copy_from_slice(&s2[y * 8..y * 8 + 8]);
            dst[(y + 8) * 16 + 8..(y + 8) * 16 + 16].copy_from_slice(&s3[y * 8..y * 8 + 8]);
        }
    }
    (out, num16)
}

/// Converts a MegaSystem 1 A/B/C/Z palette word (`RRRRGGGGBBBBRGBx`) into RGBA8888.
#[inline]
const fn r4g4b4rgbx_to_rgba(word: u16) -> [u8; 4] {
    let r5 = (((word >> 12) & 0x0F) << 1) | ((word >> 3) & 1);
    let g5 = (((word >> 8) & 0x0F) << 1) | ((word >> 2) & 1);
    let b5 = (((word >> 4) & 0x0F) << 1) | ((word >> 1) & 1);
    let r = ((r5 << 3) | (r5 >> 2)) as u8;
    let g = ((g5 << 3) | (g5 >> 2)) as u8;
    let b = ((b5 << 3) | (b5 >> 2)) as u8;
    [r, g, b, 0xFF]
}

/// Converts a MegaSystem 1 System D palette word (`RGBx_555`) into RGBA8888.
#[inline]
const fn rgbx555_to_rgba(word: u16) -> [u8; 4] {
    let r5 = (word >> 11) & 0x1F;
    let g5 = (word >> 6) & 0x1F;
    let b5 = (word >> 1) & 0x1F;
    let r = ((r5 << 3) | (r5 >> 2)) as u8;
    let g = ((g5 << 3) | (g5 >> 2)) as u8;
    let b = ((b5 << 3) | (b5 >> 2)) as u8;
    [r, g, b, 0xFF]
}

/// One `ms1_tmap` scrolling tilemap generator (8 KiW scroll RAM + scroll registers).
#[derive(Clone, Debug)]
pub struct Ms1Tilemap {
    /// Whether this tilemap exists on the current board variant.
    pub present: bool,
    /// Decoded chunky 8x8 tiles (64 bytes per tile).
    gfx: Vec<u8>,
    /// Number of decoded 8x8 tiles.
    num_tiles: usize,
    /// 8 KiW (`0x4000` bytes) scroll tilemap RAM.
    pub vram: Vec<u16>,
    /// Horizontal scroll register.
    pub scrollx: u16,
    /// Vertical scroll register.
    pub scrolly: u16,
    /// Scroll control flag (`bit 4` = 8x8 mode, `bits 1..0` = page layout).
    pub scroll_flag: u16,
    /// Tile code multiplier in 8x8 mode (`1`, or `4` for Soldam layer 1).
    pub factor_8x8: u32,
    /// Tile code multiplier in 16x16 mode (`4`).
    pub factor_16x16: u32,
    /// Base palette index (`0`, `256`, or `512`).
    pub colorbase: u16,
}

impl Ms1Tilemap {
    /// Constructs a new `ms1_tmap` layer from raw tile ROM bytes.
    #[must_use]
    pub fn new(present: bool, rom: &[u8], colorbase: u16, factor_8x8: u32) -> Self {
        let (gfx, num_tiles) =
            if present && !rom.is_empty() { decode_8x8_packed_msb(rom) } else { (Vec::new(), 0) };
        Self {
            present,
            gfx,
            num_tiles,
            vram: vec![0xFFFF; 0x2000],
            scrollx: 0,
            scrolly: 0,
            scroll_flag: 0,
            factor_8x8,
            factor_16x16: 4,
            colorbase,
        }
    }

    /// Resets VRAM and scroll registers to power-on state (`0xFFFF` VRAM per `ms1_tmap.cpp`).
    pub fn reset(&mut self) {
        self.vram.fill(0xFFFF);
        self.scrollx = 0;
        self.scrolly = 0;
        self.scroll_flag = 0;
    }

    /// Reads one scroll register (`0=scrollx`, `1=scrolly`, `2=scroll_flag`).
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

    /// Writes one scroll register with a 16-bit write mask.
    #[inline]
    pub fn write_reg(&mut self, reg: usize, data: u16, mask: u16) {
        match reg {
            0 => self.scrollx = (self.scrollx & !mask) | (data & mask),
            1 => self.scrolly = (self.scrolly & !mask) | (data & mask),
            2 => self.scroll_flag = (self.scroll_flag & !mask) | (data & mask),
            _ => {}
        }
    }

    /// Reads one word from scroll VRAM.
    #[inline]
    #[must_use]
    pub fn read_vram(&self, word_off: usize) -> u16 {
        self.vram[word_off & 0x1FFF]
    }

    /// Writes one word to scroll VRAM with a 16-bit write mask.
    #[inline]
    pub fn write_vram(&mut self, word_off: usize, data: u16, mask: u16) {
        let slot = &mut self.vram[word_off & 0x1FFF];
        *slot = (*slot & !mask) | (data & mask);
    }

    /// Renders a single visible scanline (`screen_y` in `16..240`) into `dst_rgba` (256 RGBA pixels)
    /// and updates `prio_line` (256 priority bytes).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_scanline(
        &self,
        screen_y: usize,
        flip: bool,
        opaque: bool,
        primask: u8,
        palette_rgba: &[[u8; 4]; 1024],
        dst_rgba: &mut [u8],
        prio_line: &mut [u8],
    ) {
        if !self.present || self.num_tiles == 0 {
            return;
        }
        let is_8x8 = (self.scroll_flag & 0x10) != 0;
        let size_code = (self.scroll_flag & 0x03) as usize;
        let (pages_x, pages_y) = if is_8x8 {
            match size_code {
                0 => (8usize, 1usize),
                1 | 2 => (4, 2),
                _ => (2, 4),
            }
        } else {
            match size_code {
                0 => (16usize, 2usize),
                1 => (8, 4),
                2 => (4, 8),
                _ => (2, 16),
            }
        };

        let map_w = pages_x * TILES_PER_PAGE_X * 8;
        let map_h = pages_y * TILES_PER_PAGE_Y * 8;
        let mask_x = map_w - 1;
        let mask_y = map_h - 1;

        let eff_y = if flip { 255 - screen_y } else { screen_y };
        let map_y = eff_y.wrapping_add(usize::from(self.scrolly)) & mask_y;
        let row = map_y >> 3;
        let ty = map_y & 7;
        let num_tiles = self.num_tiles;
        let tiles_pow2 = num_tiles.is_power_of_two();
        let tile_mask = num_tiles - 1;
        let colorbase = usize::from(self.colorbase);
        let dst_px = dst_rgba.as_chunks_mut::<4>().0;
        let mut map_x = if flip {
            255usize.wrapping_add(usize::from(self.scrollx)) & mask_x
        } else {
            usize::from(self.scrollx) & mask_x
        };
        let mut x = 0usize;

        if is_8x8 {
            let row_page_base = (row >> 5) * TILES_PER_PAGE * pages_x + (row & 31);
            let factor = self.factor_8x8 as usize;
            while x < 256 {
                let col = map_x >> 3;
                let tx = map_x & 7;
                let span = if flip { (tx + 1).min(256 - x) } else { (8 - tx).min(256 - x) };
                let tile_idx = (col * TILES_PER_PAGE_Y + row_page_base) & 0x1FFF;
                let entry = self.vram[tile_idx];
                let raw_tile = usize::from(entry & 0x0FFF) * factor;
                let tile = if tiles_pow2 { raw_tile & tile_mask } else { raw_tile % num_tiles };
                let row_off = tile * 64 + ty * 8;
                let tile_row = &self.gfx[row_off..row_off + 8];
                if opaque || tile_row != [15u8; 8] {
                    let pal_base = (colorbase + usize::from(entry >> 12) * 16) & 0x3FF;
                    let pal = &palette_rgba[pal_base..pal_base + 16];
                    blit_ms1_tile_span(
                        tile_row,
                        &mut dst_px[x..x + span],
                        &mut prio_line[x..x + span],
                        pal,
                        opaque,
                        primask,
                        flip,
                        tx,
                        span,
                    );
                }
                x += span;
                map_x =
                    if flip { map_x.wrapping_sub(span) & mask_x } else { (map_x + span) & mask_x };
            }
        } else {
            let row2 = row >> 1;
            let row_sub = row & 1;
            let row_page_base = (row2 >> 4) * 256 * pages_x + (row2 & 15);
            let factor = self.factor_16x16 as usize;
            while x < 256 {
                let col = map_x >> 3;
                let tx = map_x & 7;
                let span = if flip { (tx + 1).min(256 - x) } else { (8 - tx).min(256 - x) };
                let col2 = col >> 1;
                let sub = row_sub + ((col & 1) << 1);
                let ram_idx = (col2 * 16 + row_page_base) & 0x1FFF;
                let entry = self.vram[ram_idx];
                let raw_tile = usize::from(entry & 0x0FFF) * factor + sub;
                let tile = if tiles_pow2 { raw_tile & tile_mask } else { raw_tile % num_tiles };
                let row_off = tile * 64 + ty * 8;
                let tile_row = &self.gfx[row_off..row_off + 8];
                if opaque || tile_row != [15u8; 8] {
                    let pal_base = (colorbase + usize::from(entry >> 12) * 16) & 0x3FF;
                    let pal = &palette_rgba[pal_base..pal_base + 16];
                    blit_ms1_tile_span(
                        tile_row,
                        &mut dst_px[x..x + span],
                        &mut prio_line[x..x + span],
                        pal,
                        opaque,
                        primask,
                        flip,
                        tx,
                        span,
                    );
                }
                x += span;
                map_x =
                    if flip { map_x.wrapping_sub(span) & mask_x } else { (map_x + span) & mask_x };
            }
        }
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn blit_ms1_tile_span(
    tile_row: &[u8],
    dst_span: &mut [[u8; 4]],
    prio_span: &mut [u8],
    pal: &[[u8; 4]],
    opaque: bool,
    primask: u8,
    flip: bool,
    tx: usize,
    span: usize,
) {
    if !flip {
        let src = &tile_row[tx..tx + span];
        if opaque {
            if primask == 0 {
                for (dst, &pen) in dst_span.iter_mut().zip(src.iter()) {
                    *dst = pal[usize::from(pen)];
                }
            } else {
                for ((dst, prio), &pen) in
                    dst_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter())
                {
                    *dst = pal[usize::from(pen)];
                    *prio |= primask;
                }
            }
        } else if primask == 0 {
            for (dst, &pen) in dst_span.iter_mut().zip(src.iter()) {
                if pen != 15 {
                    *dst = pal[usize::from(pen)];
                }
            }
        } else {
            for ((dst, prio), &pen) in dst_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter())
            {
                if pen != 15 {
                    *dst = pal[usize::from(pen)];
                    *prio |= primask;
                }
            }
        }
    } else {
        let src = &tile_row[tx + 1 - span..tx + 1];
        if opaque {
            if primask == 0 {
                for (dst, &pen) in dst_span.iter_mut().zip(src.iter().rev()) {
                    *dst = pal[usize::from(pen)];
                }
            } else {
                for ((dst, prio), &pen) in
                    dst_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter().rev())
                {
                    *dst = pal[usize::from(pen)];
                    *prio |= primask;
                }
            }
        } else if primask == 0 {
            for (dst, &pen) in dst_span.iter_mut().zip(src.iter().rev()) {
                if pen != 15 {
                    *dst = pal[usize::from(pen)];
                }
            }
        } else {
            for ((dst, prio), &pen) in
                dst_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter().rev())
            {
                if pen != 15 {
                    *dst = pal[usize::from(pen)];
                    *prio |= primask;
                }
            }
        }
    }
}

impl Stateful for Ms1Tilemap {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MSTM", 1, |io, _| {
            self.vram.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.scroll_flag.state(io);
        });
    }
}

/// Decodes the 512-byte MegaSystem 1 priority PROM into 16 layer-order words,
/// following `megasys1_state::priority_create()` in `megasys1_v.cpp`.
#[must_use]
pub fn decode_priority_prom(prom: &[u8]) -> [u32; 16] {
    let mut layers_order = [0x04132u32; 16];
    if prom.len() < 0x200 {
        return layers_order;
    }

    for pri_code in 0..16usize {
        let mut lo_pair = [0xFFFFFu32; 2];

        for (offset, order_slot) in lo_pair.iter_mut().enumerate() {
            let mut enable_mask: u8 = 0x0F;
            let mut cur_order: u32 = 0xFFFFF;

            while enable_mask != 0 {
                let top = prom[pri_code * 0x20 + offset + usize::from(enable_mask) * 2] & 3;
                let top_mask = 1u8 << top;
                let mut result: u8 = 0;

                for i in 0..16u8 {
                    let opacity = i & enable_mask;
                    let layer = prom[pri_code * 0x20 + offset + usize::from(opacity) * 2];
                    if opacity != 0 {
                        if (opacity & top_mask) != 0 {
                            if layer != top {
                                result |= 1;
                            }
                        } else if layer == top {
                            result |= 2;
                        } else {
                            result |= 4;
                        }
                    }
                }

                cur_order = ((cur_order << 4) | u32::from(top)) & 0xFFFFF;
                enable_mask &= !top_mask;

                if (result & 1) != 0 || (result & 6) == 6 {
                    cur_order = 0xFFFFF;
                    break;
                }
                if result == 2 {
                    enable_mask = 0;
                }
            }

            *order_slot = cur_order;
        }

        let mut order: u32 = 0xFFFFF;
        let mut l0_shift = lo_pair[0];
        let mut l1_shift = lo_pair[1];
        let mut i = 5i32;

        while i > 0 {
            let layer0 = (l0_shift & 0x0F) as u8;
            let layer1 = (l1_shift & 0x0F) as u8;
            let layer: u32;

            if layer0 != 3 {
                if layer1 == 3 {
                    layer = 4;
                    l0_shift <<= 4;
                } else {
                    layer = u32::from(layer0);
                    if layer0 != layer1 {
                        order = 0xFFFFF;
                        break;
                    }
                }
            } else if layer1 == 3 {
                layer = 0x43;
                order <<= 4;
                i -= 1;
            } else {
                layer = 3;
                l1_shift <<= 4;
            }

            order = (order << 4) | layer;
            i -= 1;
            l0_shift >>= 4;
            l1_shift >>= 4;
        }

        layers_order[pri_code] = order & 0xFFFFF;
    }

    layers_order
}

/// Converts `monkelf` bootleg priority PROM bytes into the standard MegaSystem 1 format.
pub fn unmangle_monkelf_prom(prom: &mut [u8]) {
    if prom.len() < 0x200 {
        return;
    }
    let mut i = 0x1FEisize;
    while i >= 0 {
        let idx = i as usize;
        let val = (prom[idx / 2] >> 4) & 0x0F;
        prom[idx] = val;
        prom[idx + 1] = val;
        i -= 2;
    }
}

/// Sign-extends a 9-bit coordinate into a signed `i32`.
#[inline]
const fn sext9(v: u16) -> i32 {
    let v = (v & 0x1FF) as i32;
    if (v & 0x100) != 0 { v - 0x200 } else { v }
}

/// Complete MegaSystem 1 video subsystem state.
#[derive(Clone, Debug)]
pub struct MegaSys1Video {
    /// Board variant (controls System Z sprite path, System D palette, etc.).
    pub system: SystemKind,
    /// Three tilemap layers (`scroll0`, `scroll1`, `scroll2`).
    pub tmaps: [Ms1Tilemap; 3],
    /// Decoded 16x16 chunky sprites (256 bytes per sprite).
    sprites_gfx: Vec<u8>,
    /// Number of decoded 16x16 sprites.
    num_sprites: usize,
    /// Base palette index for sprites (`256` on System Z, `768` on A/B/C/D).
    sprite_colorbase: u16,
    /// Precomputed 16 priority-PROM layer orderings.
    layers_order: [u32; 16],

    /// 1024-entry raw 16-bit palette RAM (`0x800` bytes).
    pub palette_ram: Vec<u16>,
    /// Cached RGBA8888 palette colors derived from `palette_ram`.
    palette_rgba: [[u8; 4]; 1024],

    /// Live object RAM (`0x1000` words = `0x2000` bytes).
    pub objectram: Vec<u16>,
    /// 1-frame delayed object RAM buffer.
    buf1_objectram: Vec<u16>,
    /// 2-frame delayed object RAM buffer (drawn to screen).
    buf2_objectram: Vec<u16>,
    /// 1-frame delayed sprite RAM buffer (`&ram[0x8000 / 2]`, `0x1000` words).
    buf1_spriteram: Vec<u16>,
    /// 2-frame delayed sprite RAM buffer (drawn to screen).
    buf2_spriteram: Vec<u16>,

    /// Persistent `256 x 256` sprite buffer bitmap (supports `p47` sprite trails).
    sprite_buf: Vec<u16>,

    /// Layer enable and priority select register (`active_layers`).
    pub active_layers: u16,
    /// Screen control register (`bit 0` = flip screen, `bit 4` = sound reset).
    pub screen_flag: u16,
    /// Sprite control register (`bit 8` = split priority, `bit 4` = trail effect).
    pub sprite_flag: u16,
    /// System C sprite bank register (`bit 0` = +0x1000 tile bank).
    pub sprite_bank: u16,

    /// Per-pixel tilemap priority buffer for the visible `256 x 224` frame.
    prio_buf: Vec<u8>,
    /// Per-scanline sprite-enable flag captured as each visible line renders.
    sprite_en_line: [bool; SCREEN_HEIGHT as usize],
    /// Output native `256 x 224` RGBA8888 framebuffer.
    pub fb: Framebuffer,
}

impl MegaSys1Video {
    /// Builds a new MegaSystem 1 video subsystem from loaded GFX and PROM regions.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        system: SystemKind,
        scroll1_rom: &[u8],
        scroll2_rom: &[u8],
        scroll3_rom: &[u8],
        sprites_rom: &[u8],
        prom: &[u8],
        scroll1_8x8_factor: u32,
    ) -> Self {
        let is_z = system == SystemKind::SystemZ;
        let has_scroll3 = !matches!(system, SystemKind::SystemZ | SystemKind::SystemD);

        let tmap0 = Ms1Tilemap::new(true, scroll1_rom, 0, 1);
        let tmap1 =
            Ms1Tilemap::new(true, scroll2_rom, if is_z { 512 } else { 256 }, scroll1_8x8_factor);
        let tmap2 = Ms1Tilemap::new(has_scroll3, scroll3_rom, 512, 1);

        let (sprites_gfx, num_sprites) = if !sprites_rom.is_empty() {
            decode_16x16_col2x2_packed_msb(sprites_rom)
        } else {
            (Vec::new(), 0)
        };

        let layers_order = decode_priority_prom(prom);
        let sprite_colorbase = if is_z { 256 } else { 768 };

        Self {
            system,
            tmaps: [tmap0, tmap1, tmap2],
            sprites_gfx,
            num_sprites,
            sprite_colorbase,
            layers_order,
            palette_ram: vec![0; 1024],
            palette_rgba: [[0, 0, 0, 0xFF]; 1024],
            objectram: vec![0; 0x1000],
            buf1_objectram: vec![0; 0x1000],
            buf2_objectram: vec![0; 0x1000],
            buf1_spriteram: vec![0; 0x1000],
            buf2_spriteram: vec![0; 0x1000],
            sprite_buf: vec![0x7FFF; 256 * 256],
            active_layers: 0,
            screen_flag: 0,
            sprite_flag: 0,
            sprite_bank: 0,
            prio_buf: vec![0; (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
            sprite_en_line: [false; SCREEN_HEIGHT as usize],
            fb: Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT),
        }
    }

    /// Resets video registers, tilemaps, palette, and sprite buffers.
    pub fn reset(&mut self) {
        for tm in &mut self.tmaps {
            tm.reset();
        }
        self.palette_ram.fill(0);
        self.rebuild_palette();
        self.objectram.fill(0);
        self.buf1_objectram.fill(0);
        self.buf2_objectram.fill(0);
        self.buf1_spriteram.fill(0);
        self.buf2_spriteram.fill(0);
        self.sprite_buf.fill(0x7FFF);
        self.active_layers = 0;
        self.screen_flag = 0;
        self.sprite_flag = 0;
        self.sprite_bank = 0;
        self.prio_buf.fill(0);
        self.sprite_en_line.fill(false);
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    /// Rebuilds the cached RGBA palette table from `palette_ram`.
    pub fn rebuild_palette(&mut self) {
        let is_d = self.system == SystemKind::SystemD;
        for (i, &w) in self.palette_ram.iter().enumerate() {
            self.palette_rgba[i] = if is_d { rgbx555_to_rgba(w) } else { r4g4b4rgbx_to_rgba(w) };
        }
    }

    /// Reads one 16-bit palette word.
    #[inline]
    #[must_use]
    pub fn read_palette(&self, word_off: usize) -> u16 {
        self.palette_ram[word_off & 0x3FF]
    }

    /// Writes one 16-bit palette word with mask and updates the RGBA cache.
    #[inline]
    pub fn write_palette(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0x3FF;
        let w = (self.palette_ram[idx] & !mask) | (data & mask);
        self.palette_ram[idx] = w;
        self.palette_rgba[idx] = if self.system == SystemKind::SystemD {
            rgbx555_to_rgba(w)
        } else {
            r4g4b4rgbx_to_rgba(w)
        };
    }

    /// Latches the 2-frame sprite/object pipeline at VBlank rising edge (`screen_vblank`).
    pub fn latch_vblank_sprites(&mut self, work_ram: &[u16]) {
        self.buf2_objectram.copy_from_slice(&self.buf1_objectram);
        self.buf1_objectram.copy_from_slice(&self.objectram);
        self.buf2_spriteram.copy_from_slice(&self.buf1_spriteram);
        if work_ram.len() >= 0x5000 {
            self.buf1_spriteram.copy_from_slice(&work_ram[0x4000..0x5000]);
        }
    }

    /// Computes `(active_layers, pri_code)` for the current video registers.
    #[inline]
    fn resolve_layers(&self) -> (u32, u32) {
        if self.system == SystemKind::SystemZ {
            return (0x000B, 0x0314F);
        }
        let mut pri = self.layers_order[usize::from((self.active_layers >> 8) & 0x0F)];
        if pri == 0xFFFFF {
            pri = 0x04132;
        }
        let mut really_active = 0u32;
        for i in 0..5 {
            really_active |= 1u32 << ((pri >> (4 * i)) & 0x0F);
        }
        let mut active = u32::from(self.active_layers) & really_active;
        // Bottom layer can never be disabled.
        active |= 1u32 << ((pri & 0xF0000) >> 16);
        (active, pri)
    }

    /// Renders tilemap layers and builds the priority line for visible scanline `screen_y` (`16..240`).
    pub fn render_scanline(&mut self, screen_y: usize) {
        if !(VIS_MIN_Y..VIS_MAX_Y).contains(&screen_y) {
            return;
        }
        let fb_y = screen_y - VIS_MIN_Y;
        let (active_layers, mut pri) = self.resolve_layers();
        let flip = (self.screen_flag & 1) != 0;
        let split_sprites = (self.sprite_flag & 0x0100) != 0;

        let line_start = fb_y * 256;
        let prio_line = &mut self.prio_buf[line_start..line_start + 256];
        prio_line.fill(0);
        let dst_rgba = &mut self.fb.rgba_mut()[line_start * 4..(line_start + 256) * 4];

        let mut opaque = true;
        let mut primask = 0u8;

        for _ in 0..5 {
            let layer = ((pri & 0xF0000) >> 16) as u8;
            pri <<= 4;
            match layer {
                0..=2 => {
                    let l = usize::from(layer);
                    if self.tmaps[l].present && ((active_layers >> l) & 1) != 0 {
                        self.tmaps[l].draw_scanline(
                            screen_y,
                            flip,
                            opaque,
                            primask,
                            &self.palette_rgba,
                            dst_rgba,
                            prio_line,
                        );
                        opaque = false;
                    }
                }
                3 | 4 => {
                    if opaque {
                        opaque = false;
                        let bg = self.palette_rgba[0];
                        for px in dst_rgba.as_chunks_mut::<4>().0 {
                            *px = bg;
                        }
                    }
                    if split_sprites {
                        primask |= 1u8 << (layer - 3);
                    } else if layer == 3 {
                        primask |= 3;
                    }
                }
                _ => {}
            }
        }

        if opaque {
            let bg = self.palette_rgba[0];
            for px in dst_rgba.as_chunks_mut::<4>().0 {
                *px = bg;
            }
        }

        self.sprite_en_line[fb_y] = (active_layers & 0x08) != 0;
    }

    /// Draws and composites sprites over the rendered tilemap frame (called at end of active display).
    pub fn finish_frame_sprites(&mut self, work_ram: &[u16]) {
        if self.num_sprites == 0 {
            return;
        }
        if !self.sprite_en_line.iter().any(|&en| en) {
            return;
        }

        if self.system == SystemKind::SystemZ {
            self.draw_sprites_typez(work_ram);
        } else {
            self.draw_sprites_abc();
            self.mix_sprite_bitmap();
        }
    }

    /// System Z (`lomakai` / `makaiden`) direct sprite renderer (128 sprites, reverse order).
    fn draw_sprites_typez(&mut self, work_ram: &[u16]) {
        if work_ram.len() < 0x4400 {
            return;
        }
        let spriteram = &work_ram[0x4000..0x4400];
        let flip_screen = (self.screen_flag & 1) != 0;
        let colorbase = usize::from(self.sprite_colorbase);
        let num_sprites = self.num_sprites;
        let spr_pow2 = num_sprites.is_power_of_two();
        let spr_mask = num_sprites - 1;
        let fb_px = self.fb.rgba_mut().as_chunks_mut::<4>().0;

        for sprite in (0..0x80usize).rev() {
            let base = sprite * 8;
            let attr = spriteram[base + 4];
            let mut sx = sext9(spriteram[base + 5]);
            let mut sy = sext9(spriteram[base + 6]);
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;

            if flip_screen {
                flipx = !flipx;
                flipy = !flipy;
                sx = 240 - sx;
                sy = 240 - sy;
            }
            if sy + 16 <= VIS_MIN_Y as i32 || sy >= VIS_MAX_Y as i32 || sx + 16 <= 0 || sx >= 256 {
                continue;
            }

            let raw_code = usize::from(spriteram[base + 7]);
            let code = if spr_pow2 { raw_code & spr_mask } else { raw_code % num_sprites };
            let color = usize::from(attr & 0x0F);
            let pri_mask: u32 = if (attr & 0x08) != 0 { 0x0C } else { 0x0A };
            let pal_base = (colorbase + color * 16) & 0x3FF;
            let pal = &self.palette_rgba[pal_base..pal_base + 16];

            let gfx = &self.sprites_gfx[code * 256..code * 256 + 256];
            let yxor = if flipy { 15usize } else { 0 };
            let y_start = (VIS_MIN_Y as i32 - sy).max(0) as usize;
            let y_end = (VIS_MAX_Y as i32 - sy).min(16) as usize;
            let x_start = (-sx).max(0) as usize;
            let x_end = (256 - sx).min(16) as usize;
            let dst_x0 = (sx + x_start as i32) as usize;
            let span = x_end - x_start;

            for y in y_start..y_end {
                let fb_y = (sy + y as i32) as usize - VIS_MIN_Y;
                if !self.sprite_en_line[fb_y] {
                    continue;
                }
                let src_row = &gfx[(y ^ yxor) * 16..(y ^ yxor) * 16 + 16];
                if src_row == [15u8; 16] {
                    continue;
                }
                let row_off = fb_y * 256 + dst_x0;
                let dst_span = &mut fb_px[row_off..row_off + span];
                let prio_span = &self.prio_buf[row_off..row_off + span];

                if !flipx {
                    for ((dst, &bg_p), &pen) in dst_span
                        .iter_mut()
                        .zip(prio_span.iter())
                        .zip(src_row[x_start..x_end].iter())
                    {
                        if pen != 15 && ((pri_mask >> (bg_p & 0x1F)) & 1) == 0 {
                            *dst = pal[usize::from(pen)];
                        }
                    }
                } else {
                    for ((dst, &bg_p), &pen) in dst_span
                        .iter_mut()
                        .zip(prio_span.iter())
                        .zip(src_row[16 - x_end..16 - x_start].iter().rev())
                    {
                        if pen != 15 && ((pri_mask >> (bg_p & 0x1F)) & 1) == 0 {
                            *dst = pal[usize::from(pen)];
                        }
                    }
                }
            }
        }
    }

    /// System A/B/C/D sprite renderer into the persistent `sprite_buf` bitmap.
    fn draw_sprites_abc(&mut self) {
        if (self.sprite_flag & 0x10) == 0 {
            self.sprite_buf[VIS_MIN_Y * 256..VIS_MAX_Y * 256].fill(0x7FFF);
        } else {
            let param = self.sprite_flag & 0x0F;
            for px in &mut self.sprite_buf[VIS_MIN_Y * 256..VIS_MAX_Y * 256] {
                let p = *px & 0x7FFF;
                *px = if ((p & 0x00F0) >> 4) < param { 0x7FFF } else { p };
            }
        }

        let color_mask: u16 = if (self.sprite_flag & 0x0100) != 0 { 0x07 } else { 0x0F };
        let bank_off: usize = usize::from(self.sprite_bank & 1) << 12;
        let flip_screen = (self.screen_flag & 1) != 0;
        let num_sprites = self.num_sprites;
        let spr_pow2 = num_sprites.is_power_of_two();
        let spr_mask = num_sprites - 1;

        let mut offs = (0x800usize - 8) / 2;
        loop {
            for sprite in 0..4usize {
                let obj_base = offs + (0x800 / 2) * sprite;
                let obj0 = self.buf2_objectram[obj_base];
                let spr_base = usize::from(obj0 & 0x7F) * 8;
                let attr = self.buf2_spriteram[spr_base + 4];
                if usize::from((attr & 0xC0) >> 6) != sprite {
                    continue;
                }

                let obj1 = self.buf2_objectram[obj_base + 1];
                let obj2 = self.buf2_objectram[obj_base + 2];
                let mut sx = sext9(self.buf2_spriteram[spr_base + 5].wrapping_add(obj1));
                let mut sy = sext9(self.buf2_spriteram[spr_base + 6].wrapping_add(obj2));
                let mut flipx = (attr & 0x40) != 0;
                let mut flipy = (attr & 0x80) != 0;

                if flip_screen {
                    flipx = !flipx;
                    flipy = !flipy;
                    sx = 240 - sx;
                    sy = 240 - sy;
                }
                if sy + 16 <= VIS_MIN_Y as i32
                    || sy >= VIS_MAX_Y as i32
                    || sx + 16 <= 0
                    || sx >= 256
                {
                    continue;
                }

                let obj3 = self.buf2_objectram[obj_base + 3];
                let raw_code = self.buf2_spriteram[spr_base + 7].wrapping_add(obj3);
                let code_unwrapped = usize::from(raw_code & 0x0FFF) + bank_off;
                let code =
                    if spr_pow2 { code_unwrapped & spr_mask } else { code_unwrapped % num_sprites };
                let color = (attr & color_mask) << 4;
                let pri_bit: u16 = if (attr & 0x08) != 0 { 0x4000 } else { 0 };
                let base_val = color | pri_bit | 0x8000;
                let mosaic = ((attr >> 8) & 0x0F) as usize;

                let gfx = &self.sprites_gfx[code * 256..code * 256 + 256];
                let yxor = if flipy { 15usize } else { 0 };
                let y_start = (VIS_MIN_Y as i32 - sy).max(0) as usize;
                let y_end = (VIS_MAX_Y as i32 - sy).min(16) as usize;
                let x_start = (-sx).max(0) as usize;
                let x_end = (256 - sx).min(16) as usize;
                let dst_x0 = (sx + x_start as i32) as usize;
                let span = x_end - x_start;

                if mosaic == 0 {
                    for y in y_start..y_end {
                        let src_row = &gfx[(y ^ yxor) * 16..(y ^ yxor) * 16 + 16];
                        if src_row == [15u8; 16] {
                            continue;
                        }
                        let dst_start = (sy + y as i32) as usize * 256 + dst_x0;
                        let dst_span = &mut self.sprite_buf[dst_start..dst_start + span];
                        if !flipx {
                            for (dst_px, &pen) in
                                dst_span.iter_mut().zip(src_row[x_start..x_end].iter())
                            {
                                if pen != 15 && (*dst_px & 0x8000) == 0 {
                                    *dst_px = base_val | u16::from(pen);
                                }
                            }
                        } else {
                            for (dst_px, &pen) in dst_span
                                .iter_mut()
                                .zip(src_row[16 - x_end..16 - x_start].iter().rev())
                            {
                                if pen != 15 && (*dst_px & 0x8000) == 0 {
                                    *dst_px = base_val | u16::from(pen);
                                }
                            }
                        }
                    }
                } else {
                    let mosaicsol = (attr & 0x1000) != 0;
                    let xxor = if flipx { 15usize } else { 0 };
                    for y in y_start..y_end {
                        let srcy = y ^ yxor;
                        let eff_y = if mosaicsol { srcy | mosaic } else { srcy & !mosaic };
                        let src_row = &gfx[eff_y * 16..eff_y * 16 + 16];
                        let dst_start = (sy + y as i32) as usize * 256 + dst_x0;
                        let dst_span = &mut self.sprite_buf[dst_start..dst_start + span];
                        for (k, dst_px) in dst_span.iter_mut().enumerate() {
                            let srcx = (x_start + k) ^ xxor;
                            let eff_x = if mosaicsol { srcx | mosaic } else { srcx & !mosaic };
                            let pen = src_row[eff_x];
                            if pen != 15 && (*dst_px & 0x8000) == 0 {
                                *dst_px = base_val | u16::from(pen);
                            }
                        }
                    }
                }
            }
            if offs == 0 {
                break;
            }
            offs -= 4;
        }
    }

    /// Composites `sprite_buf` onto the RGBA framebuffer using per-pixel tilemap priorities.
    fn mix_sprite_bitmap(&mut self) {
        let colorbase = usize::from(self.sprite_colorbase);
        let fb_px = self.fb.rgba_mut().as_chunks_mut::<4>().0;
        let palette = &self.palette_rgba;
        for (fb_y, &enabled) in self.sprite_en_line.iter().enumerate() {
            if !enabled {
                continue;
            }
            let screen_y = fb_y + VIS_MIN_Y;
            let src_row = &self.sprite_buf[screen_y * 256..screen_y * 256 + 256];
            let prio_row = &self.prio_buf[fb_y * 256..fb_y * 256 + 256];
            let dst_row = &mut fb_px[fb_y * 256..(fb_y + 1) * 256];

            for ((dst, &pixel), &prio) in
                dst_row.iter_mut().zip(src_row.iter()).zip(prio_row.iter())
            {
                if (pixel & 0x0F) != 0x0F {
                    let pri_mask: u32 = if (pixel & 0x4000) != 0 { 0x0C } else { 0x0A };
                    if ((pri_mask >> (prio & 0x1F)) & 1) == 0 {
                        let coldat = usize::from(pixel & 0x3FFF);
                        let pal_idx = (coldat + colorbase) & 0x3FF;
                        *dst = palette[pal_idx];
                    }
                }
            }
        }
    }
}

impl Stateful for MegaSys1Video {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MS1V", 1, |io, _| {
            for tm in &mut self.tmaps {
                tm.state(io);
            }
            self.palette_ram.state(io);
            self.objectram.state(io);
            self.buf1_objectram.state(io);
            self.buf2_objectram.state(io);
            self.buf1_spriteram.state(io);
            self.buf2_spriteram.state(io);
            self.sprite_buf.state(io);
            self.active_layers.state(io);
            self.screen_flag.state(io);
            self.sprite_flag.state(io);
            self.sprite_bank.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }
}
