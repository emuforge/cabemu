//! Data East Boogie Wings / The Great Ragtime Show (`boogwing.cpp`, PCB DE-0379-1) arcade driver.
//!
//! Supports all 5 sets: `boogwing`, `boogwingu`, `boogwinga`, `ragtime`, and `ragtimea`.
//!
//! Hardware:
//! - Main CPU: Data East 102 (encrypted Motorola 68000) @ 14 MHz (`address_xor = 0x42BA`,
//!   `data_select_xor = 0x00`, `opcode_select_xor = 0x18`)
//! - Protection / I/O: Data East 104 (`DecoProtChip::new_deco104()`, reversed scramble + magic read XOR)
//! - Sound CPU: HuC6280A @ 8.055 MHz
//! - Sound chips: YM2151 @ 3.58 MHz (CT1/CT2 bankswitch OKI1/OKI2), 2x OKI MSM6295 @ 1.0068 / 2.01375 MHz
//! - Video: Dual DECO 141 encrypted tilemap generators (5bpp PF2 + 8bpp combined PF3/PF4),
//!   dual DECO 52 sprite generators, DECO 99 ACE double-buffered 24-bit palette + alpha/fade controller
//!
//! Derived from audited MAME `mame0289` (`src/mame/dataeast/boogwing.cpp`, `deco102.cpp`,
//! `deco104.cpp`, `deco_ace.cpp`, `deco16ic.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::{Bus as HucBus, Huc6280, irq as huc_irq};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use crate::dataeast::shared::deco_audio::{Commands, SLICES, deco_oki};
use crate::dataeast::shared::{
    Deco16Ic, Deco16Layer, Deco16Size, DecoAce, DecoProtChip, DecoScreen, DecoSpr, DecodedGfx,
    DrawFlags, alpha_blend_rgba, deco_audio::oki_bank_slice, deco56_decrypt_gfx, deco56_remap_gfx,
    deco102_decrypt_cpu,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    cycles_per_frame, optional_region, read_rom_u8, read_rom_u16, read_word_ram, read_word_ram_u8,
    require_region, stereo_frames_per_video_frame, write_word_ram, write_word_ram_u8,
};

/// Registered driver ID for the Boogie Wings / Great Ragtime Show board family.
pub const DRIVER_ID: &str = "deco_boogwing";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Boogie Wings / The Great Ragtime Show";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const VIS_Y_TOP: i32 = 8;
const REFRESH_HZ: f64 = 7_000_000.0 / (442.0 * 274.0);
const MAIN_CLOCK_HZ: u32 = 14_000_000;
const SCANLINES_PER_FRAME: u32 = 274;
const VBLANK_START_LINE: u32 = 248;

const HUC_CLOCK_HZ: u32 = 32_220_000 / 4 / 3;
const YM2151_CLOCK_HZ: u32 = 32_220_000 / 9;
const OKI1_CLOCK_HZ: u32 = 32_220_000 / 32;
const OKI2_CLOCK_HZ: u32 = 32_220_000 / 16;

/// Decodes planar ROM tiles with an explicit tile count (avoids fractional plane ambiguity).
#[allow(clippy::too_many_arguments)]
fn decode_planar_exact(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    if rom.is_empty() || count == 0 || plane_offsets.is_empty() {
        return DecodedGfx { width, height, count: 0, pixels: Vec::new() };
    }
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    let planes = plane_offsets.len();

    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }
    DecodedGfx { width, height, count, pixels }
}

fn decode_boogwing_8x8_4bpp(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (8 * 16);
    let planes = [half + 8, half, 8, 0];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112];
    decode_planar_exact(rom, 8, 8, count, &planes, &xoff, &yoff, 8 * 16)
}

fn decode_boogwing_16x16_4bpp(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (32 * 16);
    let planes = [half + 8, half, 8, 0];
    let xoff = [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    decode_planar_exact(rom, 16, 16, count, &planes, &xoff, &yoff, 32 * 16)
}

fn decode_boogwing_16x16_5bpp(rom: &[u8]) -> DecodedGfx {
    let third = (rom.len() * 8) / 3;
    let count = third / (32 * 16);
    let planes = [2 * third, third + 8, third, 8, 0];
    let xoff = [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    decode_planar_exact(rom, 16, 16, count, &planes, &xoff, &yoff, 32 * 16)
}

/// Applies Boogie Wings' external address line permutation to the DECO 104 byte offset.
#[inline]
const fn boogwing_ioprot_addr(word_offset: usize) -> u16 {
    let real = (word_offset * 2) as u32;
    let lo = real & 0x07FF;
    let mid = ((real >> 14) & 0x0F) << 11;
    (lo | mid) as u16
}

/// Inverted-source shadow blend matching `boogwing.cpp` `sub_blend_r32` (ACE mode `0x22`).
#[inline]
const fn sub_blend_rgba(dst: [u8; 4], src: [u8; 4], level: u8) -> [u8; 4] {
    let lv = level as u32;
    let inv = 256u32 - lv;
    let sr = (src[0] ^ 0xFF) as u32;
    let sg = (src[1] ^ 0xFF) as u32;
    let sb = (src[2] ^ 0xFF) as u32;
    let r = ((sr * lv + dst[0] as u32 * inv) >> 9) as u8;
    let g = ((sg * lv + dst[1] as u32 * inv) >> 9) as u8;
    let b = ((sb * lv + dst[2] as u32 * inv) >> 9) as u8;
    [r, g, b, 0xFF]
}

/// Samples a single pixel `(pen, colour_bank)` from a DECO 141 layer at tilemap coordinates `(mx, my)`.
#[inline]
fn sample_deco141_pixel(
    layer: &Deco16Layer,
    mx: usize,
    my: usize,
    gfx: &DecodedGfx,
    bank_offset: u32,
) -> (u8, u32) {
    let col = (mx >> 4) & (layer.size.cols() - 1);
    let row = (my >> 4) & (layer.size.rows() - 1);
    let vram_idx = layer.vram_index(col, row, false);
    let raw = layer.vram[vram_idx & 0x1FFF];
    let mut colour = u32::from((raw >> 12) & 0x0F);
    let mut fx = false;
    let mut fy = false;
    if (raw & 0x8000) != 0 {
        if (layer.control1 & 0x01) != 0 {
            fx = true;
            colour &= 0x07;
        }
        if (layer.control1 & 0x02) != 0 {
            fy = true;
            colour &= 0x07;
        }
    }
    let tile = (u32::from(raw & 0x0FFF) + bank_offset) as usize;
    let final_col = (colour & layer.colour_mask) + layer.colour_bank;

    let px = if fx { 15 - (mx & 15) } else { mx & 15 };
    let py = if fy { 15 - (my & 15) } else { my & 15 };
    let pixels = gfx.tile(tile);
    let pen = if pixels.is_empty() { 0 } else { pixels[py * 16 + px] };
    (pen, final_col)
}

/// Renders one 16x16 Boogie Wings playfield into an indexed 16-bit buffer + priority map.
#[allow(clippy::too_many_arguments)]
fn draw_boogwing_layer_indexed(
    layer: &Deco16Layer,
    flip: bool,
    gfx: &DecodedGfx,
    rowscroll: &[u16],
    bank_offset: u32,
    pal_base: u16,
    col_shift: u32,
    opaque: bool,
    priority: u8,
    write_prio: bool,
    dst: &mut [u16],
    pri_buf: &mut [u8],
) {
    if !layer.enabled() || gfx.count == 0 {
        return;
    }
    let map_w = layer.size.cols() * 16;
    let map_h = layer.size.rows() * 16;
    let w_mask = map_w - 1;
    let h_mask = map_h - 1;

    let row_en = (layer.control1 & 0x40) != 0;
    let col_en = (layer.control1 & 0x20) != 0;
    let row_style = (layer.control0 >> 3) & 0x0F;
    let col_style = layer.control0 & 0x07;

    let row_count = match row_style {
        0 => 512usize,
        1 => 256,
        2 => 128,
        3 => 64,
        4 => 32,
        5 => 16,
        6 => 8,
        7 => 4,
        8 => 2,
        _ => 1,
    }
    .min(map_h);
    let row_div = (map_h / row_count).max(1);
    let col_type = 8usize << col_style;
    let col_mask = if col_style >= 7 { 0 } else { (0x40usize >> col_style).saturating_sub(1) };

    let screen_w = SCREEN_W as usize;
    let screen_h = SCREEN_H as usize;
    let col_mask_tiles = layer.size.cols() - 1;
    let row_mask_tiles = layer.size.rows() - 1;
    let flipx_en = (layer.control1 & 0x01) != 0;
    let flipy_en = (layer.control1 & 0x02) != 0;

    for sy in 0..screen_h {
        let vy = if flip { (screen_h - 1 - sy) as i32 + VIS_Y_TOP } else { sy as i32 + VIS_Y_TOP };
        let src_y = (i32::from(layer.scrolly) + vy) as usize & h_mask;
        let row_off = if row_en {
            let r_idx = (src_y / row_div) & (rowscroll.len().saturating_sub(1));
            i32::from(rowscroll[r_idx])
        } else {
            0
        };
        let base_x = i32::from(layer.scrollx) + row_off;
        let row_dst = sy * screen_w;

        if !col_en && !flip {
            let row = (src_y >> 4) & row_mask_tiles;
            let fine_y = src_y & 15;
            let mut sx = 0usize;
            while sx < screen_w {
                let src_x = (base_x + sx as i32) as usize & w_mask;
                let col = (src_x >> 4) & col_mask_tiles;
                let fine_x = src_x & 15;
                let run = (16 - fine_x).min(screen_w - sx);

                let vram_idx = layer.vram_index(col, row, false);
                let raw = layer.vram[vram_idx & 0x1FFF];
                let mut colour = u32::from((raw >> 12) & 0x0F);
                let mut fx = false;
                let mut fy = false;
                if (raw & 0x8000) != 0 {
                    if flipx_en {
                        fx = true;
                        colour &= 0x07;
                    }
                    if flipy_en {
                        fy = true;
                        colour &= 0x07;
                    }
                }
                let tile = (u32::from(raw & 0x0FFF) + bank_offset) as usize;
                let final_col = (colour & layer.colour_mask) + layer.colour_bank;
                let pal_hi = pal_base.wrapping_add((final_col << col_shift) as u16);
                let py = if fy { 15 - fine_y } else { fine_y };
                let pixels = gfx.tile(tile);
                if pixels.is_empty() {
                    if opaque {
                        let d_off = row_dst + sx;
                        dst[d_off..d_off + run].fill(pal_hi);
                        if write_prio {
                            pri_buf[d_off..d_off + run].fill(priority);
                        }
                    }
                } else {
                    let row_pix = &pixels[py * 16..(py + 1) * 16];
                    if opaque {
                        let d_off = row_dst + sx;
                        if !fx {
                            for k in 0..run {
                                let pen = row_pix[fine_x + k];
                                dst[d_off + k] = pal_hi | u16::from(pen);
                            }
                        } else {
                            for k in 0..run {
                                let pen = row_pix[15 - (fine_x + k)];
                                dst[d_off + k] = pal_hi | u16::from(pen);
                            }
                        }
                        if write_prio {
                            pri_buf[d_off..d_off + run].fill(priority);
                        }
                    } else if !fx {
                        for k in 0..run {
                            let pen = row_pix[fine_x + k];
                            if pen != 0 {
                                let idx = row_dst + sx + k;
                                dst[idx] = pal_hi | u16::from(pen);
                                if write_prio {
                                    pri_buf[idx] = priority;
                                }
                            }
                        }
                    } else {
                        for k in 0..run {
                            let pen = row_pix[15 - (fine_x + k)];
                            if pen != 0 {
                                let idx = row_dst + sx + k;
                                dst[idx] = pal_hi | u16::from(pen);
                                if write_prio {
                                    pri_buf[idx] = priority;
                                }
                            }
                        }
                    }
                }
                sx += run;
            }
            continue;
        }

        for sx in 0..screen_w {
            let vx = if flip { (screen_w - 1 - sx) as i32 } else { sx as i32 };
            let src_x = (base_x + vx) as usize & w_mask;
            let col_off = if col_en {
                let c_slot = ((src_x & 0x1FF) / col_type) & col_mask;
                let c_idx = 0x200 + c_slot;
                if c_idx < rowscroll.len() { i32::from(rowscroll[c_idx]) } else { 0 }
            } else {
                0
            };
            let eff_y = src_y.wrapping_add(col_off as usize) & h_mask;

            let (pen, col_bank) = sample_deco141_pixel(layer, src_x, eff_y, gfx, bank_offset);
            if opaque || pen != 0 {
                let idx = row_dst + sx;
                dst[idx] = pal_base.wrapping_add(((col_bank << col_shift) | u32::from(pen)) as u16);
                if write_prio {
                    pri_buf[idx] = priority;
                }
            }
        }
    }
}

/// Renders combined 8bpp playfields (PF3 low 4 bits + PF4 high 4 bits) into an indexed 16-bit buffer.
#[allow(clippy::too_many_arguments)]
fn draw_boogwing_combine_indexed(
    tilegen: &Deco16Ic,
    flip: bool,
    gfx: &DecodedGfx,
    rowscroll: &[u16],
    bank0: u32,
    bank1: u32,
    opaque: bool,
    priority: u8,
    dst: &mut [u16],
    pri_buf: &mut [u8],
) {
    let layer0 = &tilegen.layers[0];
    let layer1 = &tilegen.layers[1];
    if !layer0.enabled() || gfx.count == 0 {
        return;
    }
    let map_w = layer0.size.cols() * 16;
    let map_h = layer0.size.rows() * 16;
    let w_mask = map_w - 1;
    let h_mask = map_h - 1;

    let row_en = (layer0.control1 & 0x40) != 0;
    let col_en = (layer0.control1 & 0x20) != 0;
    let row_type = 1usize << ((layer0.control0 >> 3) & 0x0F);
    let col_type = 8usize << (layer0.control0 & 0x07);

    let screen_w = SCREEN_W as usize;
    let screen_h = SCREEN_H as usize;
    let col_mask0 = layer0.size.cols() - 1;
    let row_mask0 = layer0.size.rows() - 1;
    let col_mask1 = layer1.size.cols() - 1;
    let row_mask1 = layer1.size.rows() - 1;
    let fx0_en = (layer0.control1 & 0x01) != 0;
    let fy0_en = (layer0.control1 & 0x02) != 0;
    let fx1_en = (layer1.control1 & 0x01) != 0;
    let fy1_en = (layer1.control1 & 0x02) != 0;

    for sy in 0..screen_h {
        let vy = if flip { (screen_h - 1 - sy) as i32 + VIS_Y_TOP } else { sy as i32 + VIS_Y_TOP };
        let src_y = (i32::from(layer0.scrolly) + vy) as usize & h_mask;
        let row_off = if row_en {
            let r_idx = (src_y / row_type) & (rowscroll.len().saturating_sub(1));
            i32::from(rowscroll[r_idx])
        } else {
            0
        };
        let base_x = i32::from(layer0.scrollx) + row_off;
        let row_dst = sy * screen_w;

        if !col_en && !flip {
            let row0 = (src_y >> 4) & row_mask0;
            let row1 = (src_y >> 4) & row_mask1;
            let fine_y = src_y & 15;
            let mut sx = 0usize;
            while sx < screen_w {
                let src_x = (base_x + sx as i32) as usize & w_mask;
                let fine_x = src_x & 15;
                let run = (16 - fine_x).min(screen_w - sx);

                let raw0 =
                    layer0.vram[layer0.vram_index((src_x >> 4) & col_mask0, row0, false) & 0x1FFF];
                let mut c0 = u32::from((raw0 >> 12) & 0x0F);
                let mut fx0 = false;
                let mut fy0 = false;
                if (raw0 & 0x8000) != 0 {
                    if fx0_en {
                        fx0 = true;
                        c0 &= 0x07;
                    }
                    if fy0_en {
                        fy0 = true;
                        c0 &= 0x07;
                    }
                }
                let col0 = (c0 & layer0.colour_mask) + layer0.colour_bank;
                let pix0 = gfx.tile((u32::from(raw0 & 0x0FFF) + bank0) as usize);
                let py0 = if fy0 { 15 - fine_y } else { fine_y };

                let raw1 =
                    layer1.vram[layer1.vram_index((src_x >> 4) & col_mask1, row1, false) & 0x1FFF];
                let mut c1 = u32::from((raw1 >> 12) & 0x0F);
                let mut fx1 = false;
                let mut fy1 = false;
                if (raw1 & 0x8000) != 0 {
                    if fx1_en {
                        fx1 = true;
                        c1 &= 0x07;
                    }
                    if fy1_en {
                        fy1 = true;
                        c1 &= 0x07;
                    }
                }
                let col1 = (c1 & layer1.colour_mask) + layer1.colour_bank;
                let pix1 = gfx.tile((u32::from(raw1 & 0x0FFF) + bank1) as usize);
                let py1 = if fy1 { 15 - fine_y } else { fine_y };

                let p0_base = 0x300u16.wrapping_add((col0 << 4) as u16);
                let p1_base = 0x300u16.wrapping_add((col1 << 4) as u16);
                let row_pix0 = if pix0.is_empty() { &[] } else { &pix0[py0 * 16..(py0 + 1) * 16] };
                let row_pix1 = if pix1.is_empty() { &[] } else { &pix1[py1 * 16..(py1 + 1) * 16] };

                for k in 0..run {
                    let fx_k = fine_x + k;
                    let pen0 = if row_pix0.is_empty() {
                        0
                    } else {
                        row_pix0[if fx0 { 15 - fx_k } else { fx_k }]
                    };
                    let pen1 = if row_pix1.is_empty() {
                        0
                    } else {
                        row_pix1[if fx1 { 15 - fx_k } else { fx_k }]
                    };
                    if opaque || pen0 != 0 || pen1 != 0 {
                        let p0 = p0_base | u16::from(pen0);
                        let p1 = p1_base | u16::from(pen1);
                        let idx = row_dst + sx + k;
                        dst[idx] = p0 | ((p1 & 0x0F) << 4);
                        pri_buf[idx] = priority;
                    }
                }
                sx += run;
            }
            continue;
        }

        for sx in 0..screen_w {
            let vx = if flip { (screen_w - 1 - sx) as i32 } else { sx as i32 };
            let src_x = (base_x + vx) as usize & w_mask;
            let col_off = if col_en {
                let c_idx = 0x200 + ((src_x & 0x1FF) / col_type);
                if c_idx < rowscroll.len() { i32::from(rowscroll[c_idx]) } else { 0 }
            } else {
                0
            };
            let eff_y = src_y.wrapping_add(col_off as usize) & h_mask;

            let (pen0, col0) = sample_deco141_pixel(layer0, src_x, eff_y, gfx, bank0);
            let (pen1, col1) = sample_deco141_pixel(layer1, src_x, eff_y, gfx, bank1);

            if opaque || pen0 != 0 || pen1 != 0 {
                let p0 = 0x300u16.wrapping_add(((col0 << 4) | u32::from(pen0)) as u16);
                let p1 = 0x300u16.wrapping_add(((col1 << 4) | u32::from(pen1)) as u16);
                let combined = p0 | ((p1 & 0x0F) << 4);
                let idx = row_dst + sx;
                dst[idx] = combined;
                pri_buf[idx] = priority;
            }
        }
    }
}

/// Dedicated HuC6280 sound board for Boogie Wings with immediate YM2151 CT1/CT2 -> OKI1/OKI2 banking.
struct BoogwingSound {
    cpu: Huc6280,
    rom: Vec<u8>,
    ram: Vec<u8>,
    ym2151: Ym2151,
    oki1: Oki6295,
    oki2: Oki6295,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    oki1_bank: usize,
    oki2_bank: usize,
    soundlatch: u8,
    soundlatch_pending: bool,
    /// Commands sent while one was unread.
    waiting: Commands,
    ym2151_frac: u64,
    oki1_frac: u64,
    oki2_frac: u64,
    ym2151_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,
}

impl BoogwingSound {
    fn new(rom: Vec<u8>, oki1_rom: Vec<u8>, oki2_rom: Vec<u8>) -> Self {
        let mut cpu = Huc6280::new();
        cpu.internal_io = true;
        let mut s = Self {
            cpu,
            rom,
            ram: vec![0u8; 0x2000],
            ym2151: Ym2151::new(),
            oki1: deco_oki(true),
            oki2: deco_oki(true),
            oki1_rom,
            oki2_rom,
            oki1_bank: 0,
            oki2_bank: 0,
            soundlatch: 0,
            soundlatch_pending: false,
            waiting: Commands::default(),
            ym2151_frac: 0,
            oki1_frac: 0,
            oki2_frac: 0,
            ym2151_buf: Vec::with_capacity(2048),
            oki1_buf: Vec::with_capacity(1024),
            oki2_buf: Vec::with_capacity(1024),
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.ym2151.reset();
        self.oki1.reset();
        self.oki2.reset();
        self.oki1_bank = 0;
        self.oki2_bank = 0;
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.ym2151_frac = 0;
        self.oki1_frac = 0;
        self.oki2_frac = 0;

        let mut cpu = core::mem::take(&mut self.cpu);
        cpu.reset(self);
        self.cpu = cpu;
    }

    fn write_soundlatch(&mut self, data: u8) {
        self.waiting.send(data, &mut self.soundlatch, &mut self.soundlatch_pending);
    }

    fn step_frame(&mut self, render_audio: bool, mixer: &mut AudioMixer) {
        let slices = SLICES;
        let master_per_frame = ((f64::from(HUC_CLOCK_HZ) * 3.0) / REFRESH_HZ).round() as u32;
        let master_per_slice = (master_per_frame / slices).max(1);

        let ym2151_rate = f64::from(YM2151_CLOCK_HZ) / 64.0;
        let ym2151_q16 = ((ym2151_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        let oki1_rate = f64::from(OKI1_CLOCK_HZ) / f64::from(self.oki1.clocks_per_sample());
        let oki1_q16 = ((oki1_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        let oki2_rate = f64::from(OKI2_CLOCK_HZ) / f64::from(self.oki2.clocks_per_sample());
        let oki2_q16 = ((oki2_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        self.ym2151_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();

        for _ in 0..slices {
            self.waiting.deliver(&mut self.soundlatch, &mut self.soundlatch_pending);
            let mut cpu = core::mem::take(&mut self.cpu);
            cpu.run_budget(self, master_per_slice);
            self.cpu = cpu;

            self.ym2151_frac += ym2151_q16;
            let n_opm = (self.ym2151_frac >> 16) as u32;
            self.ym2151_frac &= 0xFFFF;
            if render_audio {
                for _ in 0..n_opm {
                    let (l, r) = self.ym2151.step_sample();
                    self.ym2151_buf.push(l);
                    self.ym2151_buf.push(r);
                }
            } else {
                self.ym2151.step_timers_only(n_opm);
            }

            self.oki1_frac += oki1_q16;
            let n_oki1 = (self.oki1_frac >> 16) as u32;
            self.oki1_frac &= 0xFFFF;
            let oki1_slice = oki_bank_slice(&self.oki1_rom, self.oki1_bank);
            for _ in 0..n_oki1 {
                let s = self.oki1.step_sample(oki1_slice);
                if render_audio {
                    self.oki1_buf.push(s);
                }
            }

            self.oki2_frac += oki2_q16;
            let n_oki2 = (self.oki2_frac >> 16) as u32;
            self.oki2_frac &= 0xFFFF;
            let oki2_slice = oki_bank_slice(&self.oki2_rom, self.oki2_bank);
            for _ in 0..n_oki2 {
                let s = self.oki2.step_sample(oki2_slice);
                if render_audio {
                    self.oki2_buf.push(s);
                }
            }
        }

        self.waiting.finish(&mut self.soundlatch, &mut self.soundlatch_pending);

        if render_audio {
            if !self.ym2151_buf.is_empty() {
                mixer.mix_resampled_stereo(&self.ym2151_buf, route(0.32, YM2151));
            }
            if !self.oki1_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki1_buf, route(0.56, MSM6295));
            }
            if !self.oki2_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki2_buf, route(0.12, MSM6295));
            }
        }
    }
}

impl HucBus for BoogwingSound {
    fn read(&mut self, phys: u32) -> u8 {
        if phys < 0x10_0000 {
            return if self.rom.is_empty() {
                0xFF
            } else {
                self.rom[(phys as usize) % self.rom.len()]
            };
        }
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            return self.ram[(phys - 0x1F_0000) as usize];
        }
        match phys & !0xFF {
            0x10_0000 => 0xFF,
            0x11_0000 => self.ym2151.read_port((phys & 1) as u8),
            0x12_0000 => self.oki1.read_status(),
            0x13_0000 => self.oki2.read_status(),
            0x14_0000 => {
                self.soundlatch_pending = false;
                self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, phys: u32, val: u8) {
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            self.ram[(phys - 0x1F_0000) as usize] = val;
            return;
        }
        match phys & !0xFF {
            0x11_0000 => {
                self.ym2151.write_port((phys & 1) as u8, val);
                self.oki1_bank = usize::from(self.ym2151.ct1());
                self.oki2_bank = usize::from(self.ym2151.ct2());
            }
            0x12_0000 => {
                let slice = oki_bank_slice(&self.oki1_rom, self.oki1_bank);
                self.oki1.write(val, slice);
            }
            0x13_0000 => {
                let slice = oki_bank_slice(&self.oki2_rom, self.oki2_bank);
                self.oki2.write(val, slice);
            }
            _ => {}
        }
    }

    fn irq_lines(&self) -> u8 {
        let mut lines = 0u8;
        if self.soundlatch_pending {
            lines |= huc_irq::IRQ1;
        }
        if self.ym2151.irq() {
            lines |= huc_irq::IRQ2;
        }
        lines
    }
}

impl Stateful for BoogwingSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.ym2151.state(io);
        self.oki1.state(io);
        self.oki2.state(io);
        let mut b1 = self.oki1_bank as u32;
        b1.state(io);
        self.oki1_bank = b1 as usize;
        let mut b2 = self.oki2_bank as u32;
        b2.state(io);
        self.oki2_bank = b2 as usize;
        self.soundlatch.state(io);
        self.soundlatch_pending.state(io);
        self.ym2151_frac.state(io);
        self.oki1_frac.state(io);
        self.oki2_frac.state(io);
    }
}

struct BoogwingBoard {
    main_data_rom: Vec<u8>,
    main_op_rom: Vec<u8>,
    main_ram: Vec<u8>,
    deco104: DecoProtChip,
    ace: DecoAce,
    tilegen: [Deco16Ic; 2],
    rowscroll: [Vec<u16>; 4],
    spriteram: [Vec<u16>; 2],
    spriteram_buf: [Vec<u16>; 2],
    sprgen: [DecoSpr; 2],
    sound: BoogwingSound,
    priority: u16,
    vbl_irq: bool,
    in_vblank: bool,
    inputs: u16,
    system: u16,
    dsw: u16,
    frame_count: u64,
}

impl BoogwingBoard {
    fn new(
        main_data_rom: Vec<u8>,
        main_op_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        oki1_rom: Vec<u8>,
        oki2_rom: Vec<u8>,
        config: &DriverConfig,
    ) -> Self {
        let mut deco104 = DecoProtChip::new_deco104();
        deco104.set_interface_scramble_reverse();
        deco104.set_use_magic_read_address_xor(true);

        let mut board = Self {
            main_data_rom,
            main_op_rom,
            main_ram: vec![0u8; 0x10000],
            deco104,
            ace: DecoAce::new(),
            tilegen: [
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x80, 0x00),
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x10),
            ],
            rowscroll: [vec![0u16; 0x800], vec![0u16; 0x800], vec![0u16; 0x800], vec![0u16; 0x800]],
            spriteram: [vec![0u16; 0x400], vec![0u16; 0x400]],
            spriteram_buf: [vec![0u16; 0x400], vec![0u16; 0x400]],
            sprgen: [DecoSpr::new(), DecoSpr::new()],
            sound: BoogwingSound::new(audio_rom, oki1_rom, oki2_rom),
            priority: 0,
            vbl_irq: false,
            in_vblank: false,
            inputs: 0xFFFF,
            system: 0x0007,
            dsw: 0x7FFF,
            frame_count: 0,
        };
        board.apply_config(config);
        board
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.deco104.reset();
        self.ace.reset();
        self.tilegen[0].reset();
        self.tilegen[1].reset();
        for rs in &mut self.rowscroll {
            rs.fill(0);
        }
        self.spriteram[0].fill(0);
        self.spriteram[1].fill(0);
        self.spriteram_buf[0].fill(0);
        self.spriteram_buf[1].fill(0);
        self.sprgen[0].reset();
        self.sprgen[1].reset();
        self.sound.reset();
        self.priority = 0;
        self.vbl_irq = false;
        self.in_vblank = false;
        self.frame_count = 0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        // SW1 = 0xFF (1C/1C, Flip Off, Normal Continue), SW2 = 0x7F (2 lives, Normal, Common slots, Demo Sound On).
        let mut dsw: u16 = 0x7FFF;
        let diff_bits: u16 = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x0800,
            Difficulty::Default | Difficulty::Normal => 0x0C00,
            Difficulty::Hard => 0x0400,
            Difficulty::Hardest => 0x0000,
        };
        dsw = (dsw & !0x0C00) | diff_bits;
        self.dsw = dsw;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut inp = 0xFFFFu16;
        let p1 = input.pads[0];
        if p1.has(ArcadePad::UP) {
            inp &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            inp &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            inp &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            inp &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            inp &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            inp &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            inp &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            inp &= !0x0080;
        }

        let p2 = input.pads[1];
        if p2.has(ArcadePad::UP) {
            inp &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            inp &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            inp &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            inp &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            inp &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            inp &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            inp &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            inp &= !0x8000;
        }
        self.inputs = inp;

        let mut sys = 0x0007u16;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            sys &= !0x0004;
        }
        self.system = sys;
    }

    fn read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x0FFFFF => read_rom_u16(&self.main_data_rom, a as usize),
            0x200000..=0x20FFFF => {
                let off = (a - 0x200000) as usize;
                u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
            }
            0x220002..=0x22000F => 0,
            0x242000..=0x2427FF => {
                read_word_ram(&self.spriteram[0], ((a - 0x242000) >> 1) as usize)
            }
            0x246000..=0x2467FF => {
                read_word_ram(&self.spriteram[1], ((a - 0x246000) >> 1) as usize)
            }
            0x24E000..=0x24EFFF => {
                let deco_addr = boogwing_ioprot_addr(((a - 0x24E000) >> 1) as usize);
                let sys = self.system | if self.in_vblank { 0x0008 } else { 0x0000 };
                let (val, _) = self.deco104.read_data(deco_addr, self.inputs, sys, self.dsw);
                val
            }
            0x264000..=0x265FFF => self.tilegen[0].vram_r(0, ((a - 0x264000) >> 1) as usize),
            0x266000..=0x267FFF => self.tilegen[0].vram_r(1, ((a - 0x266000) >> 1) as usize),
            0x268000..=0x268FFF => {
                read_word_ram(&self.rowscroll[0], ((a - 0x268000) >> 1) as usize)
            }
            0x26A000..=0x26AFFF => {
                read_word_ram(&self.rowscroll[1], ((a - 0x26A000) >> 1) as usize)
            }
            0x274000..=0x275FFF => self.tilegen[1].vram_r(0, ((a - 0x274000) >> 1) as usize),
            0x276000..=0x277FFF => self.tilegen[1].vram_r(1, ((a - 0x276000) >> 1) as usize),
            0x278000..=0x278FFF => {
                read_word_ram(&self.rowscroll[2], ((a - 0x278000) >> 1) as usize)
            }
            0x27A000..=0x27AFFF => {
                read_word_ram(&self.rowscroll[3], ((a - 0x27A000) >> 1) as usize)
            }
            0x280000..=0x28000F | 0x282000 => 0,
            0x284000..=0x285FFF => self.ace.buffered_palette16_r(((a - 0x284000) >> 1) as usize),
            0x3C0000..=0x3C004F => self.ace.ace_r(((a - 0x3C0000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn read_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x0FFFFF => read_rom_u8(&self.main_data_rom, a as usize),
            0x200000..=0x20FFFF => self.main_ram[(a - 0x200000) as usize],
            0x242000..=0x2427FF => read_word_ram_u8(&self.spriteram[0], (a - 0x242000) as usize),
            0x246000..=0x2467FF => read_word_ram_u8(&self.spriteram[1], (a - 0x246000) as usize),
            0x268000..=0x268FFF => read_word_ram_u8(&self.rowscroll[0], (a - 0x268000) as usize),
            0x26A000..=0x26AFFF => read_word_ram_u8(&self.rowscroll[1], (a - 0x26A000) as usize),
            0x278000..=0x278FFF => read_word_ram_u8(&self.rowscroll[2], (a - 0x278000) as usize),
            0x27A000..=0x27AFFF => read_word_ram_u8(&self.rowscroll[3], (a - 0x27A000) as usize),
            _ => {
                let w = self.read_word(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
            }
        }
    }

    fn write_word_masked(&mut self, addr: u32, val: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x200000..=0x20FFFF => {
                let off = (a - 0x200000) as usize;
                if (mem_mask & 0xFF00) != 0 {
                    self.main_ram[off] = (val >> 8) as u8;
                }
                if (mem_mask & 0x00FF) != 0 {
                    self.main_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x220000 => {
                self.priority = (self.priority & !mem_mask) | (val & mem_mask);
            }
            0x220002..=0x22000F => {}
            0x240000 => {
                self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
            }
            0x242000..=0x2427FF => {
                write_word_ram(
                    &mut self.spriteram[0],
                    ((a - 0x242000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x244000 => {
                self.spriteram_buf[1].copy_from_slice(&self.spriteram[1]);
            }
            0x246000..=0x2467FF => {
                write_word_ram(
                    &mut self.spriteram[1],
                    ((a - 0x246000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x24E000..=0x24EFFF => {
                let deco_addr = boogwing_ioprot_addr(((a - 0x24E000) >> 1) as usize);
                let (_, snd) = self.deco104.write_data(deco_addr, val, mem_mask);
                if let Some(cmd) = snd {
                    let _ = self.deco104.read_soundlatch();
                    self.sound.write_soundlatch(cmd);
                }
            }
            0x260000..=0x26000F => {
                self.tilegen[0].control_w(((a - 0x260000) >> 1) as usize, val, mem_mask);
            }
            0x264000..=0x265FFF => {
                self.tilegen[0].vram_w(0, ((a - 0x264000) >> 1) as usize, val, mem_mask);
            }
            0x266000..=0x267FFF => {
                self.tilegen[0].vram_w(1, ((a - 0x266000) >> 1) as usize, val, mem_mask);
            }
            0x268000..=0x268FFF => {
                write_word_ram(
                    &mut self.rowscroll[0],
                    ((a - 0x268000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x26A000..=0x26AFFF => {
                write_word_ram(
                    &mut self.rowscroll[1],
                    ((a - 0x26A000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x270000..=0x27000F => {
                self.tilegen[1].control_w(((a - 0x270000) >> 1) as usize, val, mem_mask);
            }
            0x274000..=0x275FFF => {
                self.tilegen[1].vram_w(0, ((a - 0x274000) >> 1) as usize, val, mem_mask);
            }
            0x276000..=0x277FFF => {
                self.tilegen[1].vram_w(1, ((a - 0x276000) >> 1) as usize, val, mem_mask);
            }
            0x278000..=0x278FFF => {
                write_word_ram(
                    &mut self.rowscroll[2],
                    ((a - 0x278000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x27A000..=0x27AFFF => {
                write_word_ram(
                    &mut self.rowscroll[3],
                    ((a - 0x27A000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x280000..=0x28000F | 0x282000 => {}
            0x282008 => {
                self.ace.palette_dma_w();
            }
            0x284000..=0x285FFF => {
                self.ace.buffered_palette16_w(((a - 0x284000) >> 1) as usize, val, mem_mask);
            }
            0x3C0000..=0x3C004F => {
                self.ace.ace_w(((a - 0x3C0000) >> 1) as usize, val, mem_mask);
            }
            _ => {}
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x200000..=0x20FFFF => self.main_ram[(a - 0x200000) as usize] = val,
            0x242000..=0x2427FF => {
                write_word_ram_u8(&mut self.spriteram[0], (a - 0x242000) as usize, val);
            }
            0x246000..=0x2467FF => {
                write_word_ram_u8(&mut self.spriteram[1], (a - 0x246000) as usize, val);
            }
            0x268000..=0x268FFF => {
                write_word_ram_u8(&mut self.rowscroll[0], (a - 0x268000) as usize, val);
            }
            0x26A000..=0x26AFFF => {
                write_word_ram_u8(&mut self.rowscroll[1], (a - 0x26A000) as usize, val);
            }
            0x278000..=0x278FFF => {
                write_word_ram_u8(&mut self.rowscroll[2], (a - 0x278000) as usize, val);
            }
            0x27A000..=0x27AFFF => {
                write_word_ram_u8(&mut self.rowscroll[3], (a - 0x27A000) as usize, val);
            }
            _ => {
                if (a & 1) == 0 {
                    self.write_word_masked(a, u16::from(val) << 8, 0xFF00);
                } else {
                    self.write_word_masked(a & !1, u16::from(val), 0x00FF);
                }
            }
        }
    }
}

impl Stateful for BoogwingBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.deco104.state(io);
        self.ace.state(io);
        self.tilegen[0].state(io);
        self.tilegen[1].state(io);
        for rs in &mut self.rowscroll {
            rs.state(io);
        }
        self.spriteram[0].state(io);
        self.spriteram[1].state(io);
        self.spriteram_buf[0].state(io);
        self.spriteram_buf[1].state(io);
        self.sprgen[0].state(io);
        self.sprgen[1].state(io);
        self.sound.state(io);
        self.priority.state(io);
        self.vbl_irq.state(io);
        self.in_vblank.state(io);
        self.frame_count.state(io);
    }
}

struct BoogwingBus<'a>(&'a mut BoogwingBoard);

impl M68kBus for BoogwingBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_byte(addr)
    }

    fn fetch_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a <= 0x0FFFFF {
            read_rom_u8(&self.0.main_op_rom, a as usize)
        } else {
            self.0.read_byte(a)
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_word(addr)
    }

    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a <= 0x0FFFFF {
            read_rom_u16(&self.0.main_op_rom, a as usize)
        } else {
            self.0.read_word(a)
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.vbl_irq { 6 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.vbl_irq { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.0.vbl_irq = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a <= 0x0FFFFF || (0x200000..=0x20FFFF).contains(&a)
    }
}

#[inline]
const fn bank_cb_pf2(bank: u8) -> u32 {
    ((bank & 0x70) as u32) << 8
}

#[inline]
const fn bank_cb_tiles3(bank: u8) -> u32 {
    let mut offset = ((bank & 0x70) as u32) << 8;
    if (bank & 0x0F) == 0x0A {
        offset += 0x800;
    }
    offset
}

struct BoogwingDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: BoogwingBoard,
    gfx_tiles1: DecodedGfx,
    gfx_tiles2: DecodedGfx,
    gfx_tiles3: DecodedGfx,
    gfx_sprites1: DecodedGfx,
    gfx_sprites2: DecodedGfx,
    sprite_raw1: Vec<u16>,
    sprite_raw2: Vec<u16>,
    temp_bitmap: Vec<u16>,
    alpha_tmap_bitmap: Vec<u16>,
    pri_buf: Vec<u8>,
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
}

impl BoogwingDriver {
    fn mix_video(&mut self) {
        let priority = self.board.priority & 0x7;
        let calculated_coloffs: usize = if (self.board.priority & 8) != 0 { 0x800 } else { 0 };
        let alpha3 = self.board.ace.get_alpha(0x1F);
        let sub_mode = self.board.ace.ace_r(0x1F) == 0x22;
        let pal = &self.board.ace.palette;
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;

        for y in 0..h {
            let row = y * w;
            for x in 0..w {
                let idx = row + x;
                let pix1 = self.sprite_raw1[idx];
                let pix2 = self.sprite_raw2[idx];
                let pix3 = self.alpha_tmap_bitmap[idx];
                let tmappix = self.temp_bitmap[idx];

                let spri1: i32 = match priority {
                    0 => {
                        if (pix1 & 0x600) == 0x600 {
                            2
                        } else if (pix1 & 0x600) == 0x400 {
                            8
                        } else {
                            32
                        }
                    }
                    _ => {
                        if (pix1 & 0x400) != 0 {
                            8
                        } else {
                            32
                        }
                    }
                };

                let pri1: i32 = match priority {
                    1 => {
                        if (pix1 & 0x600) != 0 {
                            16
                        } else {
                            64
                        }
                    }
                    0 => {
                        if (pix1 & 0x400) == 0x400 {
                            16
                        } else {
                            64
                        }
                    }
                    _ => {
                        if (pix1 & 0x600) == 0x600 {
                            4
                        } else if (pix1 & 0x600) == 0x400 {
                            16
                        } else {
                            64
                        }
                    }
                };

                let spri2: i32 = if (pix2 & 0x600) == 0x600 {
                    4
                } else if (pix2 & 0x600) != 0 {
                    16
                } else {
                    64
                };

                let alpha2: u8 = if (pix2 & 0x100) != 0 {
                    if (pix2 & 0x800) != 0 {
                        if (pix2 & 8) != 0 {
                            0xFF
                        } else {
                            self.board.ace.get_alpha((0x14 + (pix2.wrapping_sub(1) & 7)) as u8)
                        }
                    } else {
                        self.board.ace.get_alpha((0x10 + ((pix2 & 0x80) >> 7)) as u8)
                    }
                } else if (pix2 & 0x800) != 0 {
                    self.board.ace.get_alpha((0x12 + ((pix2 & 0x80) >> 7)) as u8)
                } else {
                    self.board.ace.get_alpha(((pix2 >> 4) & 0x0F) as u8)
                };

                let (pri2, pri3): (i32, i32) = match priority {
                    2 => {
                        let p2 = if (pix2 & 0x600) == 0x600 {
                            4
                        } else if (pix2 & 0x600) == 0x400 {
                            16
                        } else {
                            64
                        };
                        (p2, 0)
                    }
                    3 => (if (pix2 & 0x400) == 0x400 { 16 } else { 64 }, 32),
                    _ => (if (pix2 & 0x400) == 0x400 { 16 } else { 64 }, 0),
                };

                let bgpri = i32::from(self.pri_buf[idx]);
                let mut drawn: u8 = 0;

                if (pix1 & 0x0F) != 0 && pri1 > bgpri {
                    let c = pal.get(calculated_coloffs | (usize::from(pix1 & 0x1FF) + 0x500));
                    self.screen.set_pixel(x as u32, y as u32, c);
                    drawn |= 1;
                }

                if (pix2 & 0x0F) != 0 {
                    if drawn == 0 && tmappix != 0xFFFF {
                        let c = pal.get(calculated_coloffs | usize::from(tmappix));
                        self.screen.set_pixel(x as u32, y as u32, c);
                    }
                    if pri2 > bgpri && (drawn == 0 || spri2 > spri1) {
                        let src = pal.get(calculated_coloffs | (usize::from(pix2 & 0xFF) + 0x700));
                        if alpha2 == 0xFF {
                            self.screen.set_pixel(x as u32, y as u32, src);
                        } else {
                            let base = self.screen.pixel_at(x as u32, y as u32);
                            self.screen.set_pixel(
                                x as u32,
                                y as u32,
                                alpha_blend_rgba(base, src, alpha2),
                            );
                        }
                        drawn |= 2;
                    }
                }

                if drawn == 0 && tmappix != 0xFFFF {
                    self.screen.set_pixel(x as u32, y as u32, pal.get(usize::from(tmappix)));
                }

                if (pix3 & 0x0F) != 0 && priority == 3 {
                    let bg2_drawn = bgpri == 8 && drawn == 0;
                    let s1_drawn = (drawn & 1) != 0 && pri1 <= pri3;
                    let s2_drawn = (drawn & 2) != 0 && pri2 <= pri3;
                    let cond = bg2_drawn
                        || (s1_drawn && (drawn & 2) == 0)
                        || (s2_drawn && (drawn & 1) == 0)
                        || (s1_drawn && s2_drawn);
                    if cond && ((pix2 & 0x900) != 0x900 || (spri2 <= spri1 && s1_drawn)) {
                        let col_off = if (drawn & 3) != 0 { calculated_coloffs } else { 0 };
                        let src = pal.get(col_off | usize::from(pix3));
                        let base = self.screen.pixel_at(x as u32, y as u32);
                        let blended = if sub_mode {
                            sub_blend_rgba(base, src, alpha3)
                        } else {
                            alpha_blend_rgba(base, src, alpha3)
                        };
                        self.screen.set_pixel(x as u32, y as u32, blended);
                    }
                }
            }
        }
    }

    fn render_video(&mut self) {
        let flip = (self.board.tilegen[0].control_r(0) & 0x0080) != 0;
        let priority = self.board.priority & 0x7;

        // Sprites are flipped relative to tilemaps on Boogie Wings.
        self.board.sprgen[0].flip_screen = !flip;
        self.board.sprgen[1].flip_screen = !flip;

        self.board.sprgen[1].draw_to_raw_bitmap(
            &mut self.sprite_raw2,
            SCREEN_W as usize,
            SCREEN_H as usize,
            &self.gfx_sprites2,
            &self.board.spriteram_buf[1],
            self.board.frame_count,
            VIS_Y_TOP,
        );
        self.board.sprgen[0].draw_to_raw_bitmap(
            &mut self.sprite_raw1,
            SCREEN_W as usize,
            SCREEN_H as usize,
            &self.gfx_sprites1,
            &self.board.spriteram_buf[0],
            self.board.frame_count,
            VIS_Y_TOP,
        );

        let bank_pf2 = bank_cb_pf2(self.board.tilegen[0].layers[1].bankval);
        let bank_pf3 = bank_cb_tiles3(self.board.tilegen[1].layers[0].bankval);
        let bank_pf4 = bank_cb_tiles3(self.board.tilegen[1].layers[1].bankval);

        self.screen.clear(self.board.ace.palette.get(0x400));
        self.temp_bitmap.fill(0xFFFF);
        self.pri_buf.fill(0);

        match priority {
            5 => {
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[0].layers[1],
                    flip,
                    &self.gfx_tiles2,
                    &self.board.rowscroll[1],
                    bank_pf2,
                    0x100,
                    5,
                    true,
                    0,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                draw_boogwing_combine_indexed(
                    &self.board.tilegen[1],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[2],
                    bank_pf3,
                    bank_pf4,
                    false,
                    32,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
            }
            4 => {
                draw_boogwing_combine_indexed(
                    &self.board.tilegen[1],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[2],
                    bank_pf3,
                    bank_pf4,
                    true,
                    0,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[0].layers[1],
                    flip,
                    &self.gfx_tiles2,
                    &self.board.rowscroll[1],
                    bank_pf2,
                    0x100,
                    5,
                    false,
                    32,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
            }
            1 | 2 => {
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[1].layers[1],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[3],
                    bank_pf4,
                    0x300,
                    4,
                    true,
                    0,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[0].layers[1],
                    flip,
                    &self.gfx_tiles2,
                    &self.board.rowscroll[1],
                    bank_pf2,
                    0x100,
                    5,
                    false,
                    8,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[1].layers[0],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[2],
                    bank_pf3,
                    0x300,
                    4,
                    false,
                    32,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
            }
            3 => {
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[1].layers[1],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[3],
                    bank_pf4,
                    0x300,
                    4,
                    true,
                    0,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[0].layers[1],
                    flip,
                    &self.gfx_tiles2,
                    &self.board.rowscroll[1],
                    bank_pf2,
                    0x100,
                    5,
                    false,
                    8,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                self.alpha_tmap_bitmap.fill(0);
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[1].layers[0],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[2],
                    bank_pf3,
                    0x300,
                    4,
                    false,
                    0,
                    false,
                    &mut self.alpha_tmap_bitmap,
                    &mut self.pri_buf,
                );
            }
            _ => {
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[1].layers[1],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[3],
                    bank_pf4,
                    0x300,
                    4,
                    true,
                    0,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[1].layers[0],
                    flip,
                    &self.gfx_tiles3,
                    &self.board.rowscroll[2],
                    bank_pf3,
                    0x300,
                    4,
                    false,
                    8,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
                draw_boogwing_layer_indexed(
                    &self.board.tilegen[0].layers[1],
                    flip,
                    &self.gfx_tiles2,
                    &self.board.rowscroll[1],
                    bank_pf2,
                    0x100,
                    5,
                    false,
                    32,
                    true,
                    &mut self.temp_bitmap,
                    &mut self.pri_buf,
                );
            }
        }

        self.mix_video();

        // Foreground HUD (tilegen[0] layer 0, 8x8 4bpp using raw ACE palette bank 0x80 -> 0x800..0x8FF).
        self.board.tilegen[0].draw_playfield(
            0,
            &mut self.screen,
            &self.board.ace.palette,
            &self.gfx_tiles1,
            &self.gfx_tiles2,
            Some(&self.board.rowscroll[0]),
            0,
            VIS_Y_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );
    }
}

impl ArcadeDriver for BoogwingDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "DECO102 (M68000) @ 14 MHz + DECO104 + DECO99 ACE + HuC6280 @ 8.055 MHz + YM2151 + 2x OKI6295 + 2x DECO141 + 2x DECO52"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input);

        let total_cycles = cycles_per_frame(MAIN_CLOCK_HZ, REFRESH_HZ, self.cpu_speed_percent);
        let start_cycle = self.cpu.cycles();

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_START_LINE {
                self.board.in_vblank = true;
                self.board.vbl_irq = true;
                self.cpu.invalidate_irq_cache();
            } else if line == 0 {
                self.board.in_vblank = false;
            }

            let target =
                start_cycle + (total_cycles * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let mut bus = BoogwingBus(&mut self.board);
            self.cpu.run(&mut bus, target);
        }

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(stereo_frames);
        }
        self.board.sound.step_frame(render_audio, &mut self.mixer);
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_video();
        }
        self.board.frame_count = self.board.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.board.reset();
        let mut bus = BoogwingBus(&mut self.board);
        self.cpu.reset(&mut bus);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        self.board.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.board.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.main_ram)
    }
}

/// Instantiates a Boogie Wings / The Great Ragtime Show arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_raw = require_region(rom_set, "maincpu")?;
    let (main_data_rom, main_op_rom) = deco102_decrypt_cpu(&main_raw, 0x42BA, 0x00, 0x18);

    let audio_rom = require_region(rom_set, "audiocpu")?;
    let mut tiles1_rom = require_region(rom_set, "tiles1")?;
    let mut tiles2_rom = require_region(rom_set, "tiles2")?;
    let mut tiles3_rom = require_region(rom_set, "tiles3")?;
    let mut tiles2_hi_rom = require_region(rom_set, "tiles2_hi")?;
    let sprites1_rom = require_region(rom_set, "sprites1")?;
    let sprites2_rom = require_region(rom_set, "sprites2")?;
    let oki1_rom = optional_region(rom_set, "oki1");
    let oki2_rom = optional_region(rom_set, "oki2");

    deco56_decrypt_gfx(&mut tiles1_rom);
    deco56_decrypt_gfx(&mut tiles2_rom);
    deco56_decrypt_gfx(&mut tiles3_rom);
    deco56_remap_gfx(&mut tiles2_hi_rom);

    if tiles2_rom.len() >= 0x300000 && tiles2_hi_rom.len() >= 0x100000 {
        tiles2_rom[0x200000..0x300000].copy_from_slice(&tiles2_hi_rom[0x000000..0x100000]);
    }

    let gfx_tiles1 = decode_boogwing_8x8_4bpp(&tiles1_rom);
    let gfx_tiles2 = decode_boogwing_16x16_5bpp(&tiles2_rom);
    let gfx_tiles3 = decode_boogwing_16x16_4bpp(&tiles3_rom);
    let gfx_sprites1 = decode_boogwing_16x16_4bpp(&sprites1_rom);
    let gfx_sprites2 = decode_boogwing_16x16_4bpp(&sprites2_rom);

    let mut board =
        BoogwingBoard::new(main_data_rom, main_op_rom, audio_rom, oki1_rom, oki2_rom, config);
    let mut cpu = M68kCpu::new();
    {
        let mut bus = BoogwingBus(&mut board);
        cpu.reset(&mut bus);
    }

    let pixels = (SCREEN_W * SCREEN_H) as usize;
    Ok(Box::new(BoogwingDriver {
        desc: rom_set.desc,
        cpu,
        board,
        gfx_tiles1,
        gfx_tiles2,
        gfx_tiles3,
        gfx_sprites1,
        gfx_sprites2,
        sprite_raw1: vec![0u16; pixels],
        sprite_raw2: vec![0u16; pixels],
        temp_bitmap: vec![0xFFFFu16; pixels],
        alpha_tmap_bitmap: vec![0u16; pixels],
        pri_buf: vec![0u8; pixels],
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_speed_percent: config.cpu_speed_percent,
    }))
}
