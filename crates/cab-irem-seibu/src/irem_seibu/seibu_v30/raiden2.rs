//! Seibu Kaihatsu Raiden II / Raiden DX / Zero Team / X Se Dae NEC V30 + COP arcade board driver.
//!
//! Hardware:
//! - Main CPU: NEC V30 @ 16 MHz (`32 MHz / 2`)
//! - Sound CPU: Z80 @ 3.579545 MHz (`28.636363 MHz / 8`)
//! - Audio:
//!   - Raiden II / Raiden DX: YM2151 (OPM) + 2x OKI MSM6295 (`1.0227 MHz`, Pin 7 high)
//!   - Zero Team: YM3812 (OPL2) + 1x OKI MSM6295
//!   - X Se Dae Quiz: YM2151 (OPM) + 1x OKI MSM6295
//! - Video: 320x240 (`Rotate270` for Raiden II/DX) or 320x256 (`Horizontal` for Zero Team/X Se Dae),
//!   4 tilemaps (BG/MID/FG 16x16, TX 8x8), SEI25x encrypted sprites, 2048-entry `xBGR_555` palette,
//!   hardware 50% alpha blending on selected pens, Seibu CRTC, Seibu COP coprocessor.
//!
//! Reference: MAME `seibu/raiden2.cpp`, `seibu/raiden2_v.cpp`, `seibu/r2crypt.cpp` (LGPL-2.1+ / BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::r2crypt::{raiden2_decrypt_sprites, zeroteam_decrypt_sprites};
use super::raiden2_roms::ROM_SETS;
use super::seibu_cop::{CopHost, SeibuCop};
use super::seibu_crtc::SeibuCrtc;
use super::seibu_sound::{SeibuFmKind, SeibuSound, SeibuSoundConfig};
use super::sprites::{
    GfxSheet, alpha_blend_50, decode_raiden2_chars, decode_raiden2_tiles, draw_sei25x_prio,
    draw_sei25x_raw, xbgr555_to_rgba,
};

const V30_CLOCK_HZ: u32 = 16_000_000;
const Z80_CLOCK_HZ: u32 = 3_579_545;
const OKI_CLOCK_HZ: u32 = 1_022_727;
const REFRESH_HZ: f64 = 55.47;
const VBLANK_VEC: u8 = 0xC0 / 4; // 0x30
const SLICES_PER_FRAME: usize = 64;

/// Palette indices that use 50% alpha blending in Raiden II / Raiden DX / Raiden II New.
pub(crate) const RAIDEN_BLENDED_COLORS: &[u16] = &[
    0x380, 0x3C0, 0x3C1, 0x3C2, 0x3C3, 0x3C4, 0x3C5, 0x3C6, 0x3C7, 0x3C8, 0x3C9, 0x3CA, 0x3CB,
    0x3CC, 0x3CD, 0x3CE, 0x3D0, 0x3D1, 0x3D2, 0x3D3, 0x3D4, 0x3D5, 0x3D6, 0x3D7, 0x3D8, 0x3D9,
    0x3DA, 0x3DB, 0x3DC, 0x3DD, 0x3DE, 0x3F0, 0x3F1, 0x3F2, 0x3F3, 0x3F4, 0x3F5, 0x3F6, 0x3F7,
    0x3F8, 0x3F9, 0x3FA, 0x3FB, 0x3FC, 0x3FD, 0x3FE, 0x4F8, 0x4F9, 0x4FA, 0x4FB, 0x4FC, 0x4FD,
    0x4FE, 0x5C8, 0x5C9, 0x5CA, 0x5CB, 0x5CC, 0x5CD, 0x5CE, 0x5DE, 0x5E8, 0x5E9, 0x5EA, 0x5EB,
    0x5EC, 0x5ED, 0x5EE, 0x5F8, 0x5F9, 0x5FA, 0x5FB, 0x5FC, 0x5FD, 0x5FE, 0x6C8, 0x6C9, 0x6CA,
    0x6CB, 0x6CC, 0x6CD, 0x6CE, 0x6D8, 0x6D9, 0x6DA, 0x6DB, 0x6DC, 0x6DD, 0x6DE, 0x6E8, 0x6E9,
    0x6EA, 0x6EB, 0x6EC, 0x6ED, 0x6EE, 0x6F8, 0x6F9, 0x6FA, 0x6FB, 0x6FC, 0x6FD, 0x6FE, 0x70D,
    0x70E, 0x71C, 0x71D, 0x71E, 0x72D, 0x72E, 0x73D, 0x73E, 0x74D, 0x74E, 0x75C, 0x76C, 0x76D,
    0x76E, 0x77D, 0x77E, 0x7C8, 0x7C9, 0x7CA, 0x7CB, 0x7CC, 0x7CD, 0x7CE,
];

/// Palette indices that use 50% alpha blending in Zero Team / New Zero Team / Zero Team 2000.
pub(crate) const ZEROTEAM_BLENDED_COLORS: &[u16] = &[0x37E, 0x38E, 0x52E, 0x5DE];

/// Shared SEI25x sprite-protection DMA register block (`0x6C0..0x6DF`, `0x762`).
#[derive(Clone, Debug, Default)]
pub(crate) struct SpriteProt {
    pub x: u16,
    pub y: u16,
    pub dst1: u16,
    pub maxx: u16,
    pub off: u16,
    pub src_addr: [u16; 2],
}

impl SpriteProt {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn trigger_src_w<FReadRom>(&mut self, data: u16, ram: &mut [u8], read_rom: FReadRom)
    where
        FReadRom: Fn(u32) -> u8,
    {
        self.src_addr[1] = data;
        let src = (u32::from(self.src_addr[0]) << 4).wrapping_add(u32::from(self.src_addr[1]));
        let read_byte = |mem: &[u8], addr: u32| -> u8 {
            let a = addr & 0xF_FFFF;
            if a < 0x20000 { mem[a as usize] } else { read_rom(a) }
        };
        let read_u16 = |mem: &[u8], addr: u32| -> u16 {
            u16::from_le_bytes([read_byte(mem, addr), read_byte(mem, addr.wrapping_add(1))])
        };
        let read_u32 = |mem: &[u8], addr: u32| -> u32 {
            u32::from_le_bytes([
                read_byte(mem, addr),
                read_byte(mem, addr.wrapping_add(1)),
                read_byte(mem, addr.wrapping_add(2)),
                read_byte(mem, addr.wrapping_add(3)),
            ])
        };

        let x = ((read_u32(ram, src.wrapping_add(0x08)) >> 16) as u16).wrapping_sub(self.x) as i16
            as i32;
        let y = ((read_u32(ram, src.wrapping_add(0x04)) >> 16) as u16).wrapping_sub(self.y) as i16
            as i32;

        let head1 = read_u16(ram, src.wrapping_add(u32::from(self.off)));
        let head2 = read_u16(ram, src.wrapping_add(u32::from(self.off) + 2));
        let orig_flag = read_u16(ram, src);

        let w = i32::from(((head1 >> 8) & 7) + 1) << 4;
        let h = i32::from(((head1 >> 12) & 7) + 1) << 4;

        let visible = (x - w / 2 > -w)
            && (x - w / 2 < i32::from(self.maxx) + w)
            && (y - h / 2 > -h)
            && (y - h / 2 < 256 + h);
        let flag = (orig_flag & 0xFFFE) | u16::from(visible);

        let write_u16 = |mem: &mut [u8], addr: u32, val: u16| {
            let [lo, hi] = val.to_le_bytes();
            let a0 = (addr & 0xF_FFFF) as usize;
            let a1 = (addr.wrapping_add(1) & 0xF_FFFF) as usize;
            if a0 < 0x20000 {
                mem[a0] = lo;
            }
            if a1 < 0x20000 {
                mem[a1] = hi;
            }
        };

        write_u16(ram, src, flag);

        if visible {
            let d = u32::from(self.dst1);
            write_u16(ram, d, head1);
            write_u16(ram, d.wrapping_add(2), head2);
            write_u16(ram, d.wrapping_add(4), (x - w / 2) as u16);
            write_u16(ram, d.wrapping_add(6), (y - h / 2) as u16);
            self.dst1 = self.dst1.wrapping_add(8);
        }
    }
}

impl Stateful for SpriteProt {
    fn state(&mut self, io: &mut StateIo) {
        self.x.state(io);
        self.y.state(io);
        self.dst1.state(io);
        self.maxx.state(io);
        self.off.state(io);
        self.src_addr.state(io);
    }
}

/// Shared Raiden II / Raiden DX / Zero Team / V33 video state and renderer.
#[derive(Clone)]
pub(crate) struct Raiden2Video {
    pub width: usize,
    pub height: usize,
    pub use_blending: bool,
    pub spri_order: [i8; 5],
    pub blend_active: [bool; 0x800],
    blend_row_any: [bool; 0x80],

    pub back_data: Vec<u16>, // 0x400 words
    pub fore_data: Vec<u16>, // 0x400 words
    pub mid_data: Vec<u16>,  // 0x400 words
    pub text_data: Vec<u16>, // 0x800 words
    pub pal_data: Vec<u16>,  // 0x800 words
    pub palette_rgba: Vec<[u8; 4]>,
    pub spriteram_buf: Vec<u16>, // 0x800 words

    pub bg_bank: u32,
    pub fg_bank: u32,
    pub mid_bank: u32,
    pub tx_bank: u32,

    pub crtc: SeibuCrtc,

    pub chars_gfx: GfxSheet,
    pub tiles_gfx: GfxSheet,
    pub sprites_gfx: GfxSheet,

    pub sprite_bitmap: Vec<u16>,
    pub primap: Vec<u8>,
}

impl Raiden2Video {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        width: usize,
        height: usize,
        use_blending: bool,
        spri_order: [i8; 5],
        blend_table: &[u16],
        chars_gfx: GfxSheet,
        tiles_gfx: GfxSheet,
        sprites_gfx: GfxSheet,
    ) -> Self {
        let mut blend_active = [false; 0x800];
        let mut blend_row_any = [false; 0x80];
        for &idx in blend_table {
            let i = usize::from(idx);
            if i < blend_active.len() {
                blend_active[i] = true;
                blend_row_any[i >> 4] = true;
            }
        }
        Self {
            width,
            height,
            use_blending,
            spri_order,
            blend_active,
            blend_row_any,
            back_data: vec![0; 0x400],
            fore_data: vec![0; 0x400],
            mid_data: vec![0; 0x400],
            text_data: vec![0; 0x800],
            pal_data: vec![0; 0x800],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x800],
            spriteram_buf: vec![0; 0x800],
            bg_bank: 0,
            fg_bank: 0,
            mid_bank: 0,
            tx_bank: 0,
            crtc: SeibuCrtc::new(),
            chars_gfx,
            tiles_gfx,
            sprites_gfx,
            sprite_bitmap: vec![0xFFFF; width * height],
            primap: vec![0; width * height],
        }
    }

    pub fn reset(&mut self, bg: u32, fg: u32, mid: u32, tx: u32) {
        self.back_data.fill(0);
        self.fore_data.fill(0);
        self.mid_data.fill(0);
        self.text_data.fill(0);
        self.pal_data.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.spriteram_buf.fill(0);
        self.bg_bank = bg;
        self.fg_bank = fg;
        self.mid_bank = mid;
        self.tx_bank = tx;
        self.crtc.reset();
    }

    pub fn rebuild_palette(&mut self) {
        for (i, &val) in self.pal_data.iter().enumerate() {
            self.palette_rgba[i] = xbgr555_to_rgba(val);
        }
    }

    #[inline]
    pub fn videoram_private_w(&mut self, word_off: usize, data: u16) {
        if word_off < 0x400 {
            self.back_data[word_off] = data;
        } else if word_off < 0x800 {
            self.fore_data[word_off - 0x400] = data;
        } else if word_off < 0xC00 {
            self.mid_data[word_off - 0x800] = data;
        } else if word_off < 0x1400 {
            self.text_data[word_off - 0xC00] = data;
        }
    }

    #[inline]
    pub fn paletteram_w(&mut self, word_off: usize, data: u16) {
        if word_off < self.pal_data.len() {
            self.pal_data[word_off] = data;
            self.palette_rgba[word_off] = xbgr555_to_rgba(data);
        }
    }

    pub fn copy_spriteram_from_bytes(&mut self, ram_slice: &[u8]) {
        for (i, pair) in
            ram_slice.as_chunks::<2>().0.iter().take(self.spriteram_buf.len()).enumerate()
        {
            self.spriteram_buf[i] = u16::from_le_bytes(*pair);
        }
    }

    fn blend_sprite_layer(&self, rgba: &mut [u8], layer: i8, used_layers: u8) {
        if !(0..4).contains(&layer) || (used_layers & (1u8 << layer)) == 0 {
            return;
        }
        let target = (layer as u16) << 14;
        for (dst, &val) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(&self.sprite_bitmap) {
            if (val & 0xC000) == target && (val & 0x000F) != 0x000F {
                let pen = usize::from(val & 0x07FF);
                let src = self.palette_rgba[pen];
                if self.blend_active[pen] {
                    *dst = alpha_blend_50(*dst, src);
                } else {
                    *dst = src;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16_blend(
        &self,
        rgba: &mut [u8],
        vram: &[u16],
        bank: u32,
        pal_group: usize,
        scroll_x: i32,
        scroll_y: i32,
    ) {
        if self.tiles_gfx.count == 0 {
            return;
        }
        let pal_base_group = 0x400 + (pal_group << 8);
        let bank_bits = (bank as usize) << 12;
        let w = self.width;
        let rgba_px = rgba.as_chunks_mut::<4>().0;
        for sy in 0..self.height {
            let map_y = (sy as i32).wrapping_add(scroll_y) & 511;
            let tile_row_base = ((map_y >> 4) as usize) * 32;
            let fine_y_off = ((map_y & 15) as usize) * 16;
            let dst_row = &mut rgba_px[sy * w..(sy + 1) * w];
            let mut sx = 0usize;
            while sx < w {
                let map_x = (sx as i32).wrapping_add(scroll_x) & 511;
                let tile_col = (map_x >> 4) as usize;
                let fine_x = (map_x & 15) as usize;
                let run = (16 - fine_x).min(w - sx);
                let entry = vram[tile_row_base + tile_col];
                let code = usize::from(entry & 0x0FFF) | bank_bits;
                let color = usize::from(entry >> 12);
                let tile = self.tiles_gfx.tile(code);
                let src_span = &tile[fine_y_off + fine_x..fine_y_off + fine_x + run];
                let pal_base = (pal_base_group + color * 16) & 0x7FF;
                let pal = &self.palette_rgba[pal_base..pal_base + 16];
                if self.blend_row_any[pal_base >> 4] {
                    let blend = &self.blend_active[pal_base..pal_base + 16];
                    for (dst, &pen) in dst_row[sx..sx + run].iter_mut().zip(src_span) {
                        if pen != 15 {
                            let p = usize::from(pen);
                            let src = pal[p];
                            if blend[p] {
                                *dst = alpha_blend_50(*dst, src);
                            } else {
                                *dst = src;
                            }
                        }
                    }
                } else {
                    for (dst, &pen) in dst_row[sx..sx + run].iter_mut().zip(src_span) {
                        if pen != 15 {
                            *dst = pal[usize::from(pen)];
                        }
                    }
                }
                sx += run;
            }
        }
    }

    fn draw_text_blend(&self, rgba: &mut [u8]) {
        if self.chars_gfx.count == 0 {
            return;
        }
        let tx_bank_bits = (self.tx_bank as usize) << 12;
        let w = self.width;
        let rgba_px = rgba.as_chunks_mut::<4>().0;
        for sy in 0..self.height {
            let tile_row_base = ((sy >> 3) & 31) * 64;
            let fine_y_off = (sy & 7) * 8;
            let dst_row = &mut rgba_px[sy * w..(sy + 1) * w];
            let mut sx = 0usize;
            while sx < w {
                let tile_col = (sx >> 3) & 63;
                let run = 8usize.min(w - sx);
                let entry = self.text_data[tile_row_base + tile_col];
                let code = usize::from(entry & 0x0FFF) | tx_bank_bits;
                let color = usize::from((entry >> 12) & 0x0F);
                let tile = self.chars_gfx.tile(code);
                let src_span = &tile[fine_y_off..fine_y_off + run];
                let pal_base = (0x700 + color * 16) & 0x7FF;
                let pal = &self.palette_rgba[pal_base..pal_base + 16];
                if self.blend_row_any[pal_base >> 4] {
                    let blend = &self.blend_active[pal_base..pal_base + 16];
                    for (dst, &pen) in dst_row[sx..sx + run].iter_mut().zip(src_span) {
                        if pen != 15 {
                            let p = usize::from(pen);
                            let src = pal[p];
                            if blend[p] {
                                *dst = alpha_blend_50(*dst, src);
                            } else {
                                *dst = src;
                            }
                        }
                    }
                } else {
                    for (dst, &pen) in dst_row[sx..sx + run].iter_mut().zip(src_span) {
                        if pen != 15 {
                            *dst = pal[usize::from(pen)];
                        }
                    }
                }
                sx += run;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16_prio(
        &self,
        rgba: &mut [u8],
        primap: &mut [u8],
        vram: &[u16],
        bank: u32,
        pal_group: usize,
        scroll_x: i32,
        scroll_y: i32,
        prio_bit: u8,
    ) {
        if self.tiles_gfx.count == 0 {
            return;
        }
        let pal_base_group = 0x400 + (pal_group << 8);
        let bank_bits = (bank as usize) << 12;
        let w = self.width;
        let rgba_px = rgba.as_chunks_mut::<4>().0;
        for sy in 0..self.height {
            let map_y = (sy as i32).wrapping_add(scroll_y) & 511;
            let tile_row_base = ((map_y >> 4) as usize) * 32;
            let fine_y_off = ((map_y & 15) as usize) * 16;
            let row_start = sy * w;
            let dst_row = &mut rgba_px[row_start..row_start + w];
            let pri_row = &mut primap[row_start..row_start + w];
            let mut sx = 0usize;
            while sx < w {
                let map_x = (sx as i32).wrapping_add(scroll_x) & 511;
                let tile_col = (map_x >> 4) as usize;
                let fine_x = (map_x & 15) as usize;
                let run = (16 - fine_x).min(w - sx);
                let entry = vram[tile_row_base + tile_col];
                let code = usize::from(entry & 0x0FFF) | bank_bits;
                let color = usize::from(entry >> 12);
                let tile = self.tiles_gfx.tile(code);
                let src_span = &tile[fine_y_off + fine_x..fine_y_off + fine_x + run];
                let pal_base = (pal_base_group + color * 16) & 0x7FF;
                let pal = &self.palette_rgba[pal_base..pal_base + 16];
                for ((dst, pri), &pen) in
                    dst_row[sx..sx + run].iter_mut().zip(&mut pri_row[sx..sx + run]).zip(src_span)
                {
                    if pen != 15 {
                        *pri |= prio_bit;
                        *dst = pal[usize::from(pen)];
                    }
                }
                sx += run;
            }
        }
    }

    fn draw_text_prio(&self, rgba: &mut [u8], primap: &mut [u8]) {
        if self.chars_gfx.count == 0 {
            return;
        }
        let tx_bank_bits = (self.tx_bank as usize) << 12;
        let w = self.width;
        let rgba_px = rgba.as_chunks_mut::<4>().0;
        for sy in 0..self.height {
            let tile_row_base = ((sy >> 3) & 31) * 64;
            let fine_y_off = (sy & 7) * 8;
            let row_start = sy * w;
            let dst_row = &mut rgba_px[row_start..row_start + w];
            let pri_row = &mut primap[row_start..row_start + w];
            let mut sx = 0usize;
            while sx < w {
                let tile_col = (sx >> 3) & 63;
                let run = 8usize.min(w - sx);
                let entry = self.text_data[tile_row_base + tile_col];
                let code = usize::from(entry & 0x0FFF) | tx_bank_bits;
                let color = usize::from((entry >> 12) & 0x0F);
                let tile = self.chars_gfx.tile(code);
                let src_span = &tile[fine_y_off..fine_y_off + run];
                let pal_base = (0x700 + color * 16) & 0x7FF;
                let pal = &self.palette_rgba[pal_base..pal_base + 16];
                for ((dst, pri), &pen) in
                    dst_row[sx..sx + run].iter_mut().zip(&mut pri_row[sx..sx + run]).zip(src_span)
                {
                    if pen != 15 {
                        *pri |= 8;
                        *dst = pal[usize::from(pen)];
                    }
                }
                sx += run;
            }
        }
    }

    pub fn render(&mut self, fb: &mut Framebuffer) {
        fb.clear([0, 0, 0, 0xFF]);
        let rgba = fb.rgba_mut();
        let en = self.crtc.layer_en;
        let bg_sx = i32::from(self.crtc.scroll[0]);
        let bg_sy = i32::from(self.crtc.scroll[1]);
        let mid_sx = i32::from(self.crtc.scroll[2]);
        let mid_sy = i32::from(self.crtc.scroll[3]);
        let fg_sx = i32::from(self.crtc.scroll[4]);
        let fg_sy = i32::from(self.crtc.scroll[5]);

        if self.use_blending {
            let used_layers = if (en & 0x10) == 0 {
                let mask = draw_sei25x_raw(
                    &mut self.sprite_bitmap,
                    self.width,
                    self.height,
                    &self.spriteram_buf,
                    &self.sprites_gfx,
                );
                self.blend_sprite_layer(rgba, self.spri_order[0], mask);
                mask
            } else {
                0
            };
            if (en & 0x01) == 0 {
                self.draw_tilemap_16_blend(rgba, &self.back_data, self.bg_bank, 0, bg_sx, bg_sy);
            }
            if used_layers != 0 {
                self.blend_sprite_layer(rgba, self.spri_order[1], used_layers);
            }
            if (en & 0x02) == 0 {
                self.draw_tilemap_16_blend(rgba, &self.mid_data, self.mid_bank, 2, mid_sx, mid_sy);
            }
            if used_layers != 0 {
                self.blend_sprite_layer(rgba, self.spri_order[2], used_layers);
            }
            if (en & 0x04) == 0 {
                self.draw_tilemap_16_blend(rgba, &self.fore_data, self.fg_bank, 1, fg_sx, fg_sy);
            }
            if used_layers != 0 {
                self.blend_sprite_layer(rgba, self.spri_order[3], used_layers);
            }
            if (en & 0x08) == 0 {
                self.draw_text_blend(rgba);
            }
            if used_layers != 0 {
                self.blend_sprite_layer(rgba, self.spri_order[4], used_layers);
            }
        } else {
            self.primap.fill(0);
            let mut primap = std::mem::take(&mut self.primap);
            if (en & 0x01) == 0 {
                self.draw_tilemap_16_prio(
                    rgba,
                    &mut primap,
                    &self.back_data,
                    self.bg_bank,
                    0,
                    bg_sx,
                    bg_sy,
                    1,
                );
            }
            if (en & 0x02) == 0 {
                self.draw_tilemap_16_prio(
                    rgba,
                    &mut primap,
                    &self.mid_data,
                    self.mid_bank,
                    2,
                    mid_sx,
                    mid_sy,
                    2,
                );
            }
            if (en & 0x04) == 0 {
                self.draw_tilemap_16_prio(
                    rgba,
                    &mut primap,
                    &self.fore_data,
                    self.fg_bank,
                    1,
                    fg_sx,
                    fg_sy,
                    4,
                );
            }
            if (en & 0x08) == 0 {
                self.draw_text_prio(rgba, &mut primap);
            }
            if (en & 0x10) == 0 {
                draw_sei25x_prio(
                    rgba,
                    &mut primap,
                    self.width,
                    self.height,
                    &self.spriteram_buf,
                    &self.sprites_gfx,
                    &self.palette_rgba,
                );
            }
            self.primap = primap;
        }
    }
}

impl Stateful for Raiden2Video {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"R2VD", 1, |io, _| {
            for w in &mut self.back_data {
                w.state(io);
            }
            for w in &mut self.fore_data {
                w.state(io);
            }
            for w in &mut self.mid_data {
                w.state(io);
            }
            for w in &mut self.text_data {
                w.state(io);
            }
            for w in &mut self.pal_data {
                w.state(io);
            }
            for w in &mut self.spriteram_buf {
                w.state(io);
            }
            self.bg_bank.state(io);
            self.fg_bank.state(io);
            self.mid_bank.state(io);
            self.tx_bank.state(io);
            self.crtc.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }
}

/// Hardware variant within `raiden2.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Raiden2Variant {
    Raiden2,
    RaidenDx,
    ZeroTeam,
    XSeDae,
}

impl Raiden2Variant {
    fn from_shortname(name: &str) -> Self {
        if name == "xsedae" {
            Self::XSeDae
        } else if name.starts_with("zeroteam") {
            Self::ZeroTeam
        } else if name.starts_with("raidendx") || name == "raiden2dx" {
            Self::RaidenDx
        } else {
            Self::Raiden2
        }
    }

    const fn spriteram_base(self) -> usize {
        match self {
            Self::Raiden2 | Self::RaidenDx => 0x0C000,
            Self::ZeroTeam | Self::XSeDae => 0x0F000,
        }
    }
}

struct Raiden2Board {
    variant: Raiden2Variant,
    main_rom: Vec<u8>,
    ram: Vec<u8>, // 0x20000 bytes (0x00000..0x20000; I/O overlaid at 0x00400..0x007FF)
    rdx_4d0: [u8; 8],

    main_bank: usize,
    prg_bank: u8,
    cop_bank: u16,

    spr_prot: SpriteProt,
    video: Raiden2Video,
    sound: SeibuSound,

    irq_pending: bool,
    total_cycles: u64,

    dsw: u16,
    p1_p2: u16,
    p3_p4: u16,
    system: u16,
}

impl Raiden2Board {
    fn reset(&mut self) {
        self.ram.fill(0);
        self.rdx_4d0 = [0; 8];
        self.prg_bank = 0;
        self.cop_bank = 0;
        self.spr_prot.reset();
        self.irq_pending = false;
        self.sound.reset();
        match self.variant {
            Raiden2Variant::Raiden2 => {
                self.video.reset(0, 6, 1, 0);
                self.main_bank = 1;
            }
            Raiden2Variant::RaidenDx => {
                self.video.reset(0, 6, 1, 0);
                self.main_bank = 0;
            }
            Raiden2Variant::ZeroTeam => {
                self.video.reset(0, 2, 1, 0);
                self.main_bank = 1;
            }
            Raiden2Variant::XSeDae => {
                self.video.reset(0, 2, 1, 0);
                self.main_bank = 0;
            }
        }
    }

    #[inline]
    fn read_rom(&self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        match self.variant {
            Raiden2Variant::RaidenDx => {
                if a < 0x30000 {
                    let bank_off = 0x100000 + (self.main_bank & 0x0F) * 0x10000 + (a - 0x20000);
                    self.main_rom.get(bank_off).copied().unwrap_or(0xFF)
                } else {
                    self.main_rom.get(a).copied().unwrap_or(0xFF)
                }
            }
            Raiden2Variant::Raiden2 | Raiden2Variant::ZeroTeam => {
                if a < 0x40000 {
                    let bank_off = (self.main_bank & 1) * 0x20000 + (a - 0x20000);
                    self.main_rom.get(bank_off).copied().unwrap_or(0xFF)
                } else {
                    self.main_rom.get(a).copied().unwrap_or(0xFF)
                }
            }
            Raiden2Variant::XSeDae => self.main_rom.get(a).copied().unwrap_or(0xFF),
        }
    }

    #[inline]
    fn read_mem_u8(&self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        if a < 0x20000 { self.ram[a] } else { self.read_rom(addr) }
    }

    #[inline]
    fn read_mem_u16(&self, addr: u32) -> u16 {
        let lo = self.read_mem_u8(addr);
        let hi = self.read_mem_u8(addr.wrapping_add(1));
        u16::from_le_bytes([lo, hi])
    }

    #[inline]
    fn read_mem_u32(&self, addr: u32) -> u32 {
        let lo = self.read_mem_u16(addr);
        let hi = self.read_mem_u16(addr.wrapping_add(2));
        u32::from(lo) | (u32::from(hi) << 16)
    }

    #[inline]
    fn write_mem_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        if a < 0x20000 {
            self.ram[a] = val;
        }
    }

    #[inline]
    fn write_mem_u16(&mut self, addr: u32, val: u16) {
        let [lo, hi] = val.to_le_bytes();
        self.write_mem_u8(addr, lo);
        self.write_mem_u8(addr.wrapping_add(1), hi);
    }

    #[inline]
    fn write_mem_u32(&mut self, addr: u32, val: u32) {
        self.write_mem_u16(addr, val as u16);
        self.write_mem_u16(addr.wrapping_add(2), (val >> 16) as u16);
    }

    fn copy_spriteram(&mut self) {
        let base = self.variant.spriteram_base();
        self.video.copy_spriteram_from_bytes(&self.ram[base..base + 0x1000]);
    }
}

impl CopHost for Raiden2Board {
    fn is_big_endian(&self) -> bool {
        false
    }

    fn total_cycles(&self) -> u64 {
        self.total_cycles
    }

    fn read_u8(&mut self, addr: u32) -> u8 {
        self.read_mem_u8(addr)
    }

    fn read_u16(&mut self, addr: u32) -> u16 {
        self.read_mem_u16(addr)
    }

    fn read_u32(&mut self, addr: u32) -> u32 {
        self.read_mem_u32(addr)
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        if a == 0x470 && self.variant == Raiden2Variant::RaidenDx {
            self.cop_bank = (self.cop_bank & 0xFF00) | u16::from(val);
            self.video.fg_bank = 4 | u32::from((self.cop_bank >> 4) & 3);
            self.main_bank = usize::from(self.cop_bank >> 12);
            return;
        }
        self.write_mem_u8(addr, val);
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        self.write_mem_u16(addr, val);
    }

    fn write_u32(&mut self, addr: u32, val: u32) {
        self.write_mem_u32(addr, val);
    }

    fn videoram_out(&mut self, word_off: usize, val: u16) {
        self.video.videoram_private_w(word_off, val);
    }

    fn paletteram_out(&mut self, word_off: usize, val: u16) {
        self.video.paletteram_w(word_off, val);
    }
}

struct Raiden2Bus<'a> {
    board: &'a mut Raiden2Board,
    cop: &'a mut SeibuCop,
}

impl Raiden2Bus<'_> {
    fn io_read_u16(&mut self, addr: u32) -> u16 {
        let a = (addr & 0xFFFF) as usize;
        match a {
            0x0470 => match self.board.variant {
                Raiden2Variant::Raiden2 | Raiden2Variant::RaidenDx => self.board.cop_bank,
                _ => 0,
            },
            0x047E => self.cop.dma_mode_r(),
            0x04A0..=0x04AD => self.cop.reg_high_r((a - 0x04A0) >> 1),
            0x04C0..=0x04CD => self.cop.reg_low_r((a - 0x04C0) >> 1),
            0x04D0..=0x04D7 if self.board.variant == Raiden2Variant::RaidenDx => {
                let off = a - 0x04D0;
                u16::from_le_bytes([self.board.rdx_4d0[off], self.board.rdx_4d0[(off + 1) & 7]])
            }
            0x0580 => self.cop.collision_status_r(),
            0x0582..=0x0587 => self.cop.collision_status_val_r((a - 0x0582) >> 1),
            0x0588 => self.cop.collision_status_stat_r(),
            0x0590..=0x0599 => self.cop.itoa_digits_r((a - 0x0590) >> 1),
            0x05A0..=0x05A7 => self.cop.prng_r(self.board),
            0x05B0 => self.cop.status_r(),
            0x05B2 => self.cop.dist_r(),
            0x05B4 => self.cop.angle_r(),
            0x0600..=0x063F => {
                let woff = (a - 0x0600) >> 1;
                if self.board.variant == Raiden2Variant::RaidenDx {
                    self.board.video.crtc.read_word_alt(woff)
                } else {
                    self.board.video.crtc.read_word(woff)
                }
            }
            0x06C0 => self.board.spr_prot.off,
            0x06C2 => self.board.spr_prot.src_addr[0],
            0x06DC => self.board.spr_prot.maxx,
            0x0700..=0x071F => u16::from(self.board.sound.main_read((a - 0x0700) >> 2)) | 0xFF00,
            0x0740 => self.board.dsw,
            0x0744 => self.board.p1_p2,
            0x0748 => self.board.p3_p4,
            0x074C => self.board.system,
            0x0762 => self.board.spr_prot.dst1,
            _ => 0xFFFF,
        }
    }

    fn io_write_u16(&mut self, addr: u32, data: u16, mask: u16) {
        let a = (addr & 0xFFFF) as usize;
        match a {
            0x041C => self.cop.angle_target_w(data, mask),
            0x041E => self.cop.angle_step_w(data, mask),
            0x0420 => self.cop.itoa_low_w(data, mask),
            0x0422 => self.cop.itoa_high_w(data, mask),
            0x0424 => self.cop.itoa_mode_w(data, mask),
            0x0428 => self.cop.dma_v1_w(data, mask),
            0x042A => self.cop.dma_v2_w(data, mask),
            0x042C => self.cop.prng_maxvalue_w(data, mask),
            0x0432 => self.cop.pgm_data_w(data),
            0x0434 => self.cop.pgm_addr_w(data),
            0x0436 => self.cop.hitbox_baseadr_w(data, mask),
            0x0438 => self.cop.pgm_value_w(data),
            0x043A => self.cop.pgm_mask_w(data),
            0x043C => self.cop.pgm_trigger_w(data),
            0x0444 => self.cop.scale_w(data, mask),
            0x0450 => self.cop.sort_ram_addr_hi_w(data),
            0x0452 => self.cop.sort_ram_addr_lo_w(data),
            0x0454 => self.cop.sort_lookup_hi_w(data),
            0x0456 => self.cop.sort_lookup_lo_w(data),
            0x0458 => self.cop.sort_param_w(data),
            0x045A => self.cop.pal_brightness_val_w(data, mask),
            0x045C => self.cop.pal_brightness_mode_w(data, mask),
            0x0470 => match self.board.variant {
                Raiden2Variant::Raiden2 => {
                    self.board.cop_bank = (self.board.cop_bank & !mask) | (data & mask);
                    if (mask & 0xFF00) != 0 {
                        self.board.video.fg_bank = 4 | u32::from(self.board.cop_bank >> 14);
                    }
                }
                Raiden2Variant::RaidenDx => {
                    self.board.cop_bank = (self.board.cop_bank & !mask) | (data & mask);
                    self.board.video.fg_bank = 4 | u32::from((self.board.cop_bank >> 4) & 3);
                    self.board.main_bank = usize::from(self.board.cop_bank >> 12);
                }
                _ => {}
            },
            0x0476 => self.cop.dma_adr_rel_w(data, mask),
            0x0478 => self.cop.dma_src_w(data, mask),
            0x047A => self.cop.dma_size_w(data, mask),
            0x047C => self.cop.dma_dst_w(data, mask),
            0x047E => self.cop.dma_mode_w(data, mask),
            0x04A0..=0x04AD => self.cop.reg_high_w((a - 0x04A0) >> 1, data, mask),
            0x04C0..=0x04CD => self.cop.reg_low_w((a - 0x04C0) >> 1, data, mask),
            0x04D0..=0x04D7 if self.board.variant == Raiden2Variant::RaidenDx => {
                let off = a - 0x04D0;
                if (mask & 0x00FF) != 0 {
                    self.board.rdx_4d0[off] = data as u8;
                }
                if (mask & 0xFF00) != 0 {
                    self.board.rdx_4d0[(off + 1) & 7] = (data >> 8) as u8;
                }
            }
            0x0500..=0x0505 => {
                let off = ((a - 0x0500) >> 1) as u32;
                self.cop.cmd_w(self.board, off, data);
            }
            0x0600..=0x063F => {
                let woff = (a - 0x0600) >> 1;
                if self.board.variant == Raiden2Variant::RaidenDx {
                    self.board.video.crtc.write_word_alt(woff, data, mask);
                } else {
                    self.board.video.crtc.write_word(woff, data, mask);
                }
            }
            0x068E => self.board.copy_spriteram(),
            0x06C0 => self.board.spr_prot.off = data,
            0x06C2 => self.board.spr_prot.src_addr[0] = data,
            0x06C6 => self.board.spr_prot.dst1 = data,
            0x06CA => {
                // Byte 0x06CB is raiden2_bank_w on Raiden2 / ZeroTeam.
                if (mask & 0xFF00) != 0
                    && matches!(
                        self.board.variant,
                        Raiden2Variant::Raiden2 | Raiden2Variant::ZeroTeam
                    )
                {
                    let b = (data >> 8) as u8;
                    self.board.main_bank = usize::from((!b >> 7) & 1);
                    self.board.prg_bank = (b >> 7) & 1;
                }
            }
            0x06CC => {
                // Byte 0x06CC is tile_bank_01_w on Raiden2 / RaidenDx.
                if (mask & 0x00FF) != 0
                    && matches!(
                        self.board.variant,
                        Raiden2Variant::Raiden2 | Raiden2Variant::RaidenDx
                    )
                {
                    let b = data as u8;
                    self.board.video.bg_bank = u32::from((b & 1) << 1);
                    self.board.video.mid_bank = u32::from(1 | (b & 2));
                }
            }
            0x06D8 => self.board.spr_prot.x = data,
            0x06DA => self.board.spr_prot.y = data,
            0x06DC => self.board.spr_prot.maxx = data,
            0x06DE => {
                let mut prot = self.board.spr_prot.clone();
                let b = &mut *self.board;
                let ram_ref = &mut b.ram;
                let rom_ref = &b.main_rom;
                let variant = b.variant;
                let main_bank = b.main_bank;
                let read_rom = |addr: u32| -> u8 {
                    let a = (addr & 0xF_FFFF) as usize;
                    match variant {
                        Raiden2Variant::RaidenDx => {
                            if a < 0x30000 {
                                rom_ref
                                    .get(0x100000 + (main_bank & 0x0F) * 0x10000 + (a - 0x20000))
                                    .copied()
                                    .unwrap_or(0xFF)
                            } else {
                                rom_ref.get(a).copied().unwrap_or(0xFF)
                            }
                        }
                        Raiden2Variant::Raiden2 | Raiden2Variant::ZeroTeam => {
                            if a < 0x40000 {
                                rom_ref
                                    .get((main_bank & 1) * 0x20000 + (a - 0x20000))
                                    .copied()
                                    .unwrap_or(0xFF)
                            } else {
                                rom_ref.get(a).copied().unwrap_or(0xFF)
                            }
                        }
                        Raiden2Variant::XSeDae => rom_ref.get(a).copied().unwrap_or(0xFF),
                    }
                };
                prot.trigger_src_w(data, ram_ref, read_rom);
                self.board.spr_prot = prot;
            }
            0x06FC => self.cop.dma_trigger_w(self.board, data),
            0x06FE => self.cop.sort_dma_trig_w(self.board, data),
            0x0700..=0x071F if (mask & 0x00FF) != 0 => {
                self.board.sound.main_write((a - 0x0700) >> 2, data as u8);
            }
            _ => {}
        }
    }
}

impl V30Bus for Raiden2Bus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        if (0x00400..0x00800).contains(&a) {
            let word = self.io_read_u16((a & !1) as u32);
            if (a & 1) == 0 { word as u8 } else { (word >> 8) as u8 }
        } else {
            self.board.read_mem_u8(addr)
        }
    }

    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = (addr & 0xF_FFFF) as usize;
        if (0x00400..0x00800).contains(&a) && (a & 1) == 0 {
            self.io_read_u16(a as u32)
        } else {
            let lo = self.read_u8(addr);
            let hi = self.read_u8((addr + 1) & 0xF_FFFF);
            u16::from_le_bytes([lo, hi])
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        if (0x00400..0x00800).contains(&a) {
            let (data, mask) =
                if (a & 1) == 0 { (u16::from(val), 0x00FF) } else { (u16::from(val) << 8, 0xFF00) };
            self.io_write_u16((a & !1) as u32, data, mask);
        } else {
            self.board.write_mem_u8(addr, val);
        }
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = (addr & 0xF_FFFF) as usize;
        if (0x00400..0x00800).contains(&a) && (a & 1) == 0 {
            self.io_write_u16(a as u32, val, 0xFFFF);
        } else {
            let [lo, hi] = val.to_le_bytes();
            self.write_u8(addr, lo);
            self.write_u8((addr + 1) & 0xF_FFFF, hi);
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        if self.board.irq_pending { Some(VBLANK_VEC) } else { None }
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.board.irq_pending = false;
    }

    /// Everything but the I/O window at `400h`: RAM, which only this CPU writes (the COP's DMA
    /// runs when the CPU writes its registers), and the program ROM (MAME `raiden2.cpp` main
    /// maps).
    fn read_is_pure(&self, addr: u32) -> bool {
        !(0x00400..0x00800).contains(&(addr & 0xF_FFFF))
    }
}

/// Seibu Raiden II / Raiden DX / Zero Team / X Se Dae arcade board driver.
pub struct Raiden2Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    cpu: V30,
    cop: SeibuCop,
    board: Raiden2Board,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_frac: u64,
}

impl Raiden2Driver {
    /// Constructs a new [`Raiden2Driver`] from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    #[allow(clippy::too_many_arguments)]
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Raiden2Variant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?;

        let (oki1_rom, oki2_rom, has_oki2, fm_kind) = match variant {
            Raiden2Variant::Raiden2 | Raiden2Variant::RaidenDx => (
                rom_set.require_region("oki1")?.to_vec(),
                rom_set.require_region("oki2")?.to_vec(),
                true,
                SeibuFmKind::Ym2151,
            ),
            Raiden2Variant::ZeroTeam => {
                (rom_set.require_region("oki")?.to_vec(), Vec::new(), false, SeibuFmKind::Ym3812)
            }
            Raiden2Variant::XSeDae => {
                (rom_set.require_region("oki")?.to_vec(), Vec::new(), false, SeibuFmKind::Ym2151)
            }
        };

        let chars_gfx = decode_raiden2_chars(rom_set.require_region("chars")?);
        let tiles_gfx = decode_raiden2_tiles(rom_set.require_region("tiles")?);
        let mut sprites_raw = rom_set.require_region("sprites")?.to_vec();
        match variant {
            Raiden2Variant::Raiden2 | Raiden2Variant::RaidenDx => {
                raiden2_decrypt_sprites(&mut sprites_raw);
            }
            Raiden2Variant::ZeroTeam => {
                zeroteam_decrypt_sprites(&mut sprites_raw, 0x400000);
            }
            Raiden2Variant::XSeDae => {}
        }
        let sprites_gfx = GfxSheet::decode_16x16_packed_lsb(&sprites_raw);

        let width = rom_set.desc.screen.width as usize;
        let height = rom_set.desc.screen.height as usize;
        let (use_blending, spri_order, blend_table): (bool, [i8; 5], &[u16]) = match variant {
            Raiden2Variant::Raiden2 | Raiden2Variant::RaidenDx => {
                (true, [0, 1, 2, 3, -1], RAIDEN_BLENDED_COLORS)
            }
            Raiden2Variant::ZeroTeam => (true, [-1, 0, 1, 2, 3], ZEROTEAM_BLENDED_COLORS),
            Raiden2Variant::XSeDae => (false, [-1, 0, 1, 2, 3], &[]),
        };

        let sound_cfg = SeibuSoundConfig {
            fm_kind,
            z80_clock_hz: Z80_CLOCK_HZ,
            fm_clock_hz: Z80_CLOCK_HZ,
            oki_clock_hz: OKI_CLOCK_HZ,
            has_oki2,
            encrypted_z80: false,
            bank_at_401a: true,
            invert_coins: true,
            coin_impulse_frames: 4,
            godzilla_oki_bank_io: false,
            fm_gain_q8: if fm_kind == SeibuFmKind::Ym2151 { 180 } else { 220 },
            oki_gain_q8: 110,
        };

        let mut cpu = V30::with_model(V30Model::V30);
        cpu.reset();

        let video = Raiden2Video::new(
            width,
            height,
            use_blending,
            spri_order,
            blend_table,
            chars_gfx,
            tiles_gfx,
            sprites_gfx,
        );

        let mut board = Raiden2Board {
            variant,
            main_rom,
            ram: vec![0; 0x20000],
            rdx_4d0: [0; 8],
            main_bank: 0,
            prg_bank: 0,
            cop_bank: 0,
            spr_prot: SpriteProt::default(),
            video,
            sound: SeibuSound::new(sound_cfg, audio_rom, oki1_rom, oki2_rom),
            irq_pending: false,
            total_cycles: 0,
            dsw: 0xFFFF,
            p1_p2: 0xFFFF,
            p3_p4: 0xFFFF,
            system: 0xFFFF,
        };
        board.reset();

        let mut drv = Self {
            desc: rom_set.desc,
            config: *config,
            cpu,
            cop: SeibuCop::new(),
            board,
            fb: Framebuffer::new(width as u32, height as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
        };
        drv.update_dsw();
        Ok(drv)
    }

    fn update_dsw(&mut self) {
        let mut dsw: u16 = 0xFFFF;
        match self.board.variant {
            Raiden2Variant::Raiden2 | Raiden2Variant::RaidenDx => {
                if self.config.free_play {
                    dsw &= !0x0007;
                }
                match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => dsw = (dsw & !0x0300) | 0x0200,
                    Difficulty::Normal | Difficulty::Default => dsw = (dsw & !0x0300) | 0x0300,
                    Difficulty::Hard => dsw = (dsw & !0x0300) | 0x0100,
                    Difficulty::Hardest => dsw &= !0x0300,
                }
            }
            Raiden2Variant::ZeroTeam => match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => dsw = (dsw & !0x0300) | 0x0100,
                Difficulty::Normal | Difficulty::Default => dsw = (dsw & !0x0300) | 0x0300,
                Difficulty::Hard => dsw = (dsw & !0x0300) | 0x0200,
                Difficulty::Hardest => dsw &= !0x0300,
            },
            Raiden2Variant::XSeDae => {}
        }
        self.board.dsw = dsw;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let pack_pair = |pa: ArcadePad, pb: ArcadePad| -> u16 {
            let mut w = 0xFFFFu16;
            if pa.has(ArcadePad::UP) {
                w &= !0x0001;
            }
            if pa.has(ArcadePad::DOWN) {
                w &= !0x0002;
            }
            if pa.has(ArcadePad::LEFT) {
                w &= !0x0004;
            }
            if pa.has(ArcadePad::RIGHT) {
                w &= !0x0008;
            }
            if pa.has(ArcadePad::BTN1) {
                w &= !0x0010;
            }
            if pa.has(ArcadePad::BTN2) {
                w &= !0x0020;
            }
            if pa.has(ArcadePad::BTN3) {
                w &= !0x0040;
            }
            if pb.has(ArcadePad::UP) {
                w &= !0x0100;
            }
            if pb.has(ArcadePad::DOWN) {
                w &= !0x0200;
            }
            if pb.has(ArcadePad::LEFT) {
                w &= !0x0400;
            }
            if pb.has(ArcadePad::RIGHT) {
                w &= !0x0800;
            }
            if pb.has(ArcadePad::BTN1) {
                w &= !0x1000;
            }
            if pb.has(ArcadePad::BTN2) {
                w &= !0x2000;
            }
            if pb.has(ArcadePad::BTN3) {
                w &= !0x4000;
            }
            w
        };
        self.board.p1_p2 = pack_pair(input.pads[0], input.pads[1]);
        self.board.p3_p4 = pack_pair(input.pads[2], input.pads[3]);

        let mut sys = 0xFFFFu16;
        if input.pads[0].has(ArcadePad::START) {
            sys &= !0x0001;
        }
        if input.pads[1].has(ArcadePad::START) {
            sys &= !0x0002;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            sys &= !0x0008;
        }
        if self.board.variant == Raiden2Variant::ZeroTeam {
            if input.pads[2].has(ArcadePad::START) {
                sys &= !0x0010;
            }
            if input.pads[3].has(ArcadePad::START) {
                sys &= !0x0020;
            }
            if self.config.free_play {
                sys = (sys & !0x0700) | 0x0100; // 2P Freeplay
            }
            if input.service_active || input.pads[0].has(ArcadePad::TEST) {
                sys &= !0x0800;
            }
        } else if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            self.board.dsw &= !0x8000;
        } else {
            self.board.dsw |= 0x8000;
        }
        self.board.system = sys;

        let mut coins = 0u8;
        for (i, pad) in input.pads.iter().enumerate() {
            if pad.has(ArcadePad::COIN) {
                coins |= 1 << i;
            }
        }
        self.board.sound.update_coins(coins);
    }
}

impl ArcadeDriver for Raiden2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.variant {
            Raiden2Variant::Raiden2 | Raiden2Variant::RaidenDx => {
                "NEC V30 (16 MHz) + Seibu COP + SEI25x + Z80 + YM2151 + 2x OKI6295".to_owned()
            }
            Raiden2Variant::ZeroTeam => {
                "NEC V30 (16 MHz) + Seibu COP + SEI25x + Z80 + YM3812 + OKI6295".to_owned()
            }
            Raiden2Variant::XSeDae => {
                "NEC V30 (16 MHz) + Seibu COP + SEI25x + Z80 + YM2151 + OKI6295".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.board.sound.begin_frame();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let v30_hz = u64::from(V30_CLOCK_HZ) * speed_pct / 100;
        let z80_frame_cycles = (f64::from(Z80_CLOCK_HZ) / REFRESH_HZ).round() as u64;
        let z80_slice = (z80_frame_cycles / SLICES_PER_FRAME as u64).max(1);

        // 512x282 pixels at 8 MHz (`raiden2.cpp` `set_raw`): 288,768 V30 clocks a frame. Frames
        // start at VBLANK with the held `INT` (`irq0_line_hold`), none at power on; the picture is
        // drawn at the frame's end.
        let slices = SLICES_PER_FRAME as i64;
        let (start, end) =
            crate::frame::bounds_rate(self.cpu.cycles(), v30_hz, 8_000_000, 512 * 282);
        let span = end as i64 - start;

        for s in 0..SLICES_PER_FRAME {
            if s == 0 && start >= 0 {
                self.board.irq_pending = true;
            }
            {
                let target = (start + span * (s as i64 + 1) / slices).max(0) as u64;
                let budget = target.saturating_sub(self.cpu.cycles()) as u32;
                let mut bus = Raiden2Bus { board: &mut self.board, cop: &mut self.cop };
                // MAME has no timer on this board inside a frame but VBLANK's, so a `REP` breaks only
                // at the frame's end; the slices here are for the sound CPU.
                let used = if s + 1 < SLICES_PER_FRAME {
                    crate::irem_seibu::irem_v30::common::step_v30(&mut self.cpu, &mut bus, target)
                } else {
                    crate::irem_seibu::irem_v30::common::run_v30(&mut self.cpu, &mut bus, budget)
                };
                bus.board.total_cycles = bus.board.total_cycles.wrapping_add(u64::from(used));
            }
            self.board.sound.step_cycles(z80_slice, render_audio);
        }

        if render_video {
            self.board.video.render(&mut self.fb);
        }

        let rate = u64::from(DEFAULT_SAMPLE_RATE);
        let num = rate * 100 + self.audio_frac;
        let denom = (REFRESH_HZ * 100.0).round() as u64;
        let samples_this_frame = (num / denom) as usize;
        self.audio_frac = num % denom;

        self.mixer.begin_frame(samples_this_frame);
        if render_audio {
            self.board.sound.mix_into(&mut self.mixer);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.cop.reset();
        self.board.reset();
        self.mixer.reset();
        self.audio_frac = 0;
        self.update_dsw();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.update_dsw();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"R2V3", 1, |io, _| {
            self.cpu.state(io);
            self.cop.state(io);
            self.board.ram.state(io);
            self.board.rdx_4d0.state(io);
            let mut mb = self.board.main_bank as u32;
            mb.state(io);
            self.board.main_bank = mb as usize;
            self.board.prg_bank.state(io);
            self.board.cop_bank.state(io);
            self.board.spr_prot.state(io);
            self.board.video.state(io);
            self.board.sound.state(io);
            self.board.irq_pending.state(io);
            self.board.total_cycles.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram)
    }
}

/// Constructs a boxed [`Raiden2Driver`] for the registry factory.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Raiden2Driver::new(rom_set, config)?))
}

/// Returns all static ROM set descriptors for Raiden II / DX / Zero Team / X Se Dae.
#[must_use]
pub fn rom_sets() -> &'static [RomSetDesc] {
    ROM_SETS
}
