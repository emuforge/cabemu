//! Jaleco MegaSystem 32 (`jaleco_ms32`) and Vs. Janshi Brandnew Stars (`jaleco_bnstars`)
//! arcade board drivers.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/jaleco/ms32.cpp`,
//! `src/mame/jaleco/ms32_v.cpp`, `src/mame/jaleco/ms32_sprite.cpp`,
//! `src/mame/jaleco/jaleco_ms32_sysctrl.cpp`, `src/mame/jaleco/jalcrpt.cpp`,
//! `src/mame/jaleco/bnstars.cpp`, all `BSD-3-Clause`):
//! - Main CPU: NEC V70 (`uPD70632`, `Model::V70`) @ 20 MHz (`40 MHz / 2`).
//! - Sound CPU: Zilog Z80 @ 8 MHz, NMI on V70 sound latch write, banked ROM (`2 x 16 KiB` windows).
//! - Audio: Yamaha YMF271 (OPX) @ 16.9344 MHz (native `44,100 Hz` stereo; dual YMF271 on `bnstars1`).
//! - Video: `320 x 224` @ `59.406 Hz` (`6 MHz / (384 * 263)`), 32,768-entry 24-bit RGB palette
//!   with brightness control, 8x8 8bpp ASCII layer, 16x16 8bpp BG layer (64x64 or 256x16 alt mode),
//!   16x16 8bpp ROZ layer (simple + per-line super mode), 256x256 8bpp zoomed/priority sprites,
//!   and 8 KiB priority mixer RAM.
//! - Protection: Pre-decrypted TX and BG ROM caches for `SS91022-10`, `SS92046-01`,
//!   `SS92047-01`, and `SS92048-01`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_v60::{Bus as V60Bus, Model as V60Model, V60};
use forge_ymf271::Ymf271;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{
    ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame, frame, z80,
};

use super::ms32_roms::{Ms32Crypt, Ms32InputKind, Ms32Variant, variant_for};

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 224;
const V70_CLOCK_HZ: u64 = 20_000_000;
const Z80_CLOCK_HZ: u64 = 8_000_000;
const DOT_CLOCK_HZ: u64 = 6_000_000;
const HTOTAL: u64 = 384;
const VTOTAL: u64 = 263;
const V70_CYCLES_PER_SLICE: u64 = 4_000;
const SAMPLES_PER_FRAME: usize = 742; // 44100 / 59.406 Hz

const STATE_TAG_MS32: [u8; 4] = *b"MS32";
const STATE_TAG_BNST: [u8; 4] = *b"BNST";
const STATE_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// Jaleco MS32 ROM decryption (audited MAME src/mame/jaleco/jalcrpt.cpp)
// ---------------------------------------------------------------------------

fn decrypt_ms32_tx(src: &[u8], addr_xor: usize, data_xor: u8) -> Vec<u8> {
    let len = src.len();
    if len == 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; len];
    let ax = addr_xor ^ 0x1005d;
    for (i, slot) in out.iter_mut().enumerate() {
        let m = i ^ ax;
        let mut j = 0usize;
        if (m & (1 << 18)) != 0 {
            j ^= 0x40000;
        }
        if (m & (1 << 17)) != 0 {
            j ^= 0x60000;
        }
        if (m & (1 << 7)) != 0 {
            j ^= 0x70000;
        }
        if (m & (1 << 3)) != 0 {
            j ^= 0x78000;
        }
        if (m & (1 << 14)) != 0 {
            j ^= 0x7c000;
        }
        if (m & (1 << 13)) != 0 {
            j ^= 0x7e000;
        }
        if (m & (1 << 0)) != 0 {
            j ^= 0x7f000;
        }
        if (m & (1 << 11)) != 0 {
            j ^= 0x7f800;
        }
        if (m & (1 << 10)) != 0 {
            j ^= 0x7fc00;
        }
        if (m & (1 << 9)) != 0 {
            j ^= 0x00200;
        }
        if (m & (1 << 8)) != 0 {
            j ^= 0x00300;
        }
        if (m & (1 << 16)) != 0 {
            j ^= 0x00380;
        }
        if (m & (1 << 6)) != 0 {
            j ^= 0x003c0;
        }
        if (m & (1 << 12)) != 0 {
            j ^= 0x003e0;
        }
        if (m & (1 << 4)) != 0 {
            j ^= 0x003f0;
        }
        if (m & (1 << 15)) != 0 {
            j ^= 0x003f8;
        }
        if (m & (1 << 2)) != 0 {
            j ^= 0x003fc;
        }
        if (m & (1 << 1)) != 0 {
            j ^= 0x003fe;
        }
        if (m & (1 << 5)) != 0 {
            j ^= 0x003ff;
        }
        let b = src[j % len];
        *slot = b ^ (i as u8) ^ data_xor;
    }
    out
}

fn decrypt_ms32_bg(src: &[u8], addr_xor: usize, data_xor: u8) -> Vec<u8> {
    let len = src.len();
    if len == 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; len];
    let ax = addr_xor ^ 0xc1c5b;
    for (i, slot) in out.iter_mut().enumerate() {
        let mut j = i & !0xfffff;
        let m = i ^ ax;
        if (m & (1 << 19)) != 0 {
            j ^= 0x80000;
        }
        if (m & (1 << 8)) != 0 {
            j ^= 0xc0000;
        }
        if (m & (1 << 17)) != 0 {
            j ^= 0xe0000;
        }
        if (m & (1 << 2)) != 0 {
            j ^= 0xf0000;
        }
        if (m & (1 << 15)) != 0 {
            j ^= 0xf8000;
        }
        if (m & (1 << 14)) != 0 {
            j ^= 0xfc000;
        }
        if (m & (1 << 13)) != 0 {
            j ^= 0xfe000;
        }
        if (m & (1 << 12)) != 0 {
            j ^= 0xff000;
        }
        if (m & (1 << 1)) != 0 {
            j ^= 0xff800;
        }
        if (m & (1 << 10)) != 0 {
            j ^= 0xffc00;
        }
        if (m & (1 << 9)) != 0 {
            j ^= 0x00200;
        }
        if (m & (1 << 3)) != 0 {
            j ^= 0x00300;
        }
        if (m & (1 << 7)) != 0 {
            j ^= 0x00380;
        }
        if (m & (1 << 6)) != 0 {
            j ^= 0x003c0;
        }
        if (m & (1 << 5)) != 0 {
            j ^= 0x003e0;
        }
        if (m & (1 << 4)) != 0 {
            j ^= 0x003f0;
        }
        if (m & (1 << 18)) != 0 {
            j ^= 0x003f8;
        }
        if (m & (1 << 16)) != 0 {
            j ^= 0x003fc;
        }
        if (m & (1 << 11)) != 0 {
            j ^= 0x003fe;
        }
        if (m & (1 << 0)) != 0 {
            j ^= 0x003ff;
        }
        let b = src[j % len];
        *slot = b ^ (i as u8) ^ data_xor;
    }
    out
}

fn crypt_params(crypt: Ms32Crypt) -> ((usize, u8), (usize, u8)) {
    match crypt {
        Ms32Crypt::Ss91022_10 => ((0x00000, 0x35), (0x00000, 0xa3)),
        Ms32Crypt::Ss92046_01 => ((0x00020, 0x7e), (0x00001, 0x9b)),
        Ms32Crypt::Ss92047_01 => ((0x24000, 0x18), (0x24000, 0x55)),
        Ms32Crypt::Ss92048_01 => ((0x20400, 0xd6), (0x20400, 0xd4)),
    }
}

/// Untiles MS32 256x256x8bpp sprite textures (stored as 32x32 8x8 tiles) into linear rows.
fn untile_ms32_sprites(rom: &[u8]) -> Vec<u8> {
    let textures = rom.len() / 65_536;
    let mut out = vec![0u8; textures * 65_536];
    for t in 0..textures {
        let sbase = t * 65_536;
        let dbase = t * 65_536;
        for by in 0..32 {
            for bx in 0..32 {
                let tile_off = sbase + (by * 32 + bx) * 64;
                for fy in 0..8 {
                    let src = &rom[tile_off + fy * 8..tile_off + fy * 8 + 8];
                    let dst_off = dbase + (by * 8 + fy) * 256 + bx * 8;
                    out[dst_off..dst_off + 8].copy_from_slice(src);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Shared MS32 / BnStars System Control & Video helpers
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct Ms32SysCtrl {
    invert_vblank: bool,
    dotclock: bool,
    flip_screen: bool,
    timer_enable: bool,
    timer_interval: u16,
    timer_acc_cycles: u64,
    irqreq: u16,
}

impl Ms32SysCtrl {
    fn new(invert_vblank: bool) -> Self {
        Self {
            invert_vblank,
            dotclock: false,
            flip_screen: false,
            timer_enable: false,
            timer_interval: 1,
            timer_acc_cycles: 0,
            irqreq: 0,
        }
    }

    fn reset(&mut self) {
        self.dotclock = false;
        self.flip_screen = false;
        self.timer_enable = false;
        self.timer_interval = 1;
        self.timer_acc_cycles = 0;
        self.irqreq = 0;
    }

    #[inline]
    fn raise_irq(&mut self, bit: u8, active: bool) {
        if active {
            self.irqreq |= 1u16 << bit;
        } else {
            self.irqreq &= !(1u16 << bit);
        }
    }

    #[inline]
    fn highest_irq(&self) -> u8 {
        if self.irqreq == 0 { 0 } else { (15 - self.irqreq.leading_zeros()) as u8 }
    }

    fn write_reg(&mut self, reg: u8, val: u16, reset_z80: &mut bool, to_main: &mut u8) {
        match reg {
            0x00 => {
                self.dotclock = (val & 1) != 0;
                self.flip_screen = (val & 2) != 0;
                self.timer_enable = (val & 8) != 0;
                if !self.timer_enable {
                    self.raise_irq(0, false);
                    self.timer_acc_cycles = 0;
                }
            }
            0x18 => {
                self.timer_interval = 0x1000u16.wrapping_sub(val & 0x0FFF).max(1);
            }
            0x1A => self.raise_irq(0, false),
            0x1C => {
                if (val & 1) != 0 {
                    *reset_z80 = true;
                }
            }
            0x1E => {
                self.raise_irq(10, false);
                self.raise_irq(9, false);
            }
            0x26 => {
                *to_main = 0xFF;
            }
            0x2C => self.raise_irq(9, false),
            0x2E => self.raise_irq(10, false),
            _ => {}
        }
    }

    fn trigger_vblank(&mut self, frame_count: u64) {
        if self.invert_vblank {
            self.raise_irq(9, true);
            if (frame_count & 1) != 0 {
                self.raise_irq(10, true);
            }
        } else {
            self.raise_irq(10, true);
            if (frame_count & 1) != 0 {
                self.raise_irq(9, true);
            }
        }
    }

    fn advance_timer(&mut self, v70_cycles: u64) {
        if !self.timer_enable {
            return;
        }
        // 500 us per interval tick at 20 MHz = 10,000 V70 cycles * interval.
        let period = u64::from(self.timer_interval.max(1)) * 10_000;
        self.timer_acc_cycles += v70_cycles;
        if self.timer_acc_cycles >= period {
            self.timer_acc_cycles %= period;
            self.raise_irq(0, true);
        }
    }
}

impl Stateful for Ms32SysCtrl {
    fn state(&mut self, io: &mut StateIo) {
        self.dotclock.state(io);
        self.flip_screen.state(io);
        self.timer_enable.state(io);
        self.timer_interval.state(io);
        self.timer_acc_cycles.state(io);
        self.irqreq.state(io);
    }
}

#[inline]
fn sext18(v: u32) -> i32 {
    if (v & 0x20000) != 0 { (v | !0x3FFFF) as i32 } else { (v & 0x3FFFF) as i32 }
}

#[inline]
fn sext17(v: u32) -> i32 {
    if (v & 0x10000) != 0 { (v | !0x1FFFF) as i32 } else { (v & 0x1FFFF) as i32 }
}

/// Renders MS32 sprites into a `320 x 224` u16 buffer (`bits 15..12 = pri >> 4`, `11..8 = color`, `7..0 = pen`).
fn render_ms32_sprites(spr_tex: &[u8], sprram: &[u16], reverse_order: bool, dst: &mut [u16]) {
    dst.fill(0);
    let num_tex = spr_tex.len() / 65_536;
    if num_tex == 0 || sprram.len() < 8 {
        return;
    }
    let tex_mask = if num_tex.is_power_of_two() { Some(num_tex - 1) } else { None };
    let w = SCREEN_W as i32;
    let h = SCREEN_H as i32;
    let count = sprram.len() / 8;

    let mut idx_i: i32 = if reverse_order { (count as i32) - 1 } else { 0 };
    let end_i: i32 = if reverse_order { -1 } else { count as i32 };
    let step_i: i32 = if reverse_order { -1 } else { 1 };

    let mut tx_lut = [0u8; 320];

    while idx_i != end_i {
        let base = (idx_i as usize) * 8;
        idx_i += step_i;

        let attr = sprram[base];
        if (attr & 0x0004) == 0 {
            continue;
        }
        let xzoom = u32::from(sprram[base + 6]);
        let yzoom = u32::from(sprram[base + 7]);
        if xzoom == 0 || yzoom == 0 {
            continue;
        }

        let pri_hi = (attr & 0x00F0) << 8; // stored in bits 15..12
        let flipx = (attr & 1) != 0;
        let flipy = (attr & 2) != 0;
        let w1 = sprram[base + 1];
        let tx = usize::from(w1 & 0xFF);
        let ty = usize::from(w1 >> 8);
        let w2 = sprram[base + 2];
        let raw_code = usize::from(w2 & 0x0FFF);
        let color_hi = (w2 & 0xF000) >> 4; // stored in bits 11..8
        let hi_bits = pri_hi | color_hi;
        let w3 = sprram[base + 3];
        let src_w = u32::from(w3 & 0xFF) + 1;
        let src_h = u32::from(w3 >> 8) + 1;
        let sy_raw = sprram[base + 4];
        let sx_raw = sprram[base + 5];
        let sy = i32::from(sy_raw & 0x1FF) - i32::from(sy_raw & 0x200);
        let sx = i32::from(sx_raw & 0x3FF) - i32::from(sx_raw & 0x400);

        let dst_w = (src_w << 8).div_ceil(xzoom) as i32;
        let dst_h = (src_h << 8).div_ceil(yzoom) as i32;
        if dst_w <= 0 || dst_h <= 0 || sx + dst_w <= 0 || sx >= w || sy + dst_h <= 0 || sy >= h {
            continue;
        }

        let code = match tex_mask {
            Some(m) => raw_code & m,
            None => raw_code % num_tex,
        };
        let tex = &spr_tex[code * 65_536..(code + 1) * 65_536];

        let x0 = (-sx).max(0);
        let x1 = (w - sx).min(dst_w);
        let y0 = (-sy).max(0);
        let y1 = (h - sy).min(dst_h);
        let span_w = (x1 - x0) as usize;
        if span_w == 0 || y0 >= y1 {
            continue;
        }

        // Precompute source X coordinates into stack LUT.
        let src_w_m1 = (src_w - 1) as usize;
        for (k, slot) in tx_lut[..span_w].iter_mut().enumerate() {
            let dx = (x0 as usize) + k;
            let raw_sx = ((dx as u32 * xzoom) >> 8) as usize;
            let local_x =
                if flipx { src_w_m1.saturating_sub(raw_sx) } else { raw_sx.min(src_w_m1) };
            *slot = ((tx + local_x) & 0xFF) as u8;
        }

        let src_h_m1 = (src_h - 1) as usize;
        for dy in y0..y1 {
            let raw_sy = (((dy as u32) * yzoom) >> 8) as usize;
            let local_y =
                if flipy { src_h_m1.saturating_sub(raw_sy) } else { raw_sy.min(src_h_m1) };
            let src_y = (ty + local_y) & 0xFF;
            let src_row = &tex[src_y * 256..src_y * 256 + 256];
            let dst_row = &mut dst[((sy + dy) as usize) * (w as usize)..];
            let base_x = (sx + x0) as usize;
            for (k, &src_x) in tx_lut[..span_w].iter().enumerate() {
                let pen = src_row[usize::from(src_x)];
                if pen != 0 {
                    dst_row[base_x + k] = hi_bits | u16::from(pen);
                }
            }
        }
    }
}

/// Renders an 8x8 or 16x16 8bpp MS32 scrolling tilemap into tilemap + priority buffers.
#[allow(clippy::too_many_arguments)]
fn render_ms32_tilemap(
    tiles: &[u8],
    tile_shift: usize, // 3 for 8x8, 4 for 16x16
    map_cols: usize,   // 64 or 256
    map_rows: usize,   // 64 or 16
    vram: &[u16],
    pal_base: u16,
    scrollx: i32,
    scrolly: i32,
    flip: bool,
    pri_bit: u8,
    dst_tile: &mut [u16],
    dst_pri: &mut [u8],
) {
    let tile_dim = 1usize << tile_shift;
    let tile_bytes = tile_dim * tile_dim;
    let num_tiles = tiles.len() / tile_bytes;
    if num_tiles == 0 {
        return;
    }
    let tile_mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };
    let map_w_mask = (map_cols * tile_dim) - 1;
    let map_h_mask = (map_rows * tile_dim) - 1;
    let w = SCREEN_W as usize;
    let h = SCREEN_H as usize;

    for sy in 0..h {
        let my = if flip {
            (map_h_mask as i32 - sy as i32 - scrolly) & (map_h_mask as i32)
        } else {
            (sy as i32 + scrolly) & (map_h_mask as i32)
        } as usize;
        let ty = my >> tile_shift;
        let fy = my & (tile_dim - 1);
        let row_tile_base = ty * map_cols;
        let row_dst = sy * w;

        let mut sx = 0usize;
        while sx < w {
            let mx = if flip {
                (map_w_mask as i32 - sx as i32 - scrollx) & (map_w_mask as i32)
            } else {
                (sx as i32 + scrollx) & (map_w_mask as i32)
            } as usize;
            let tx = mx >> tile_shift;
            let fx = mx & (tile_dim - 1);
            let run = if flip { (fx + 1).min(w - sx) } else { (tile_dim - fx).min(w - sx) };

            let ti = (row_tile_base + tx) * 2;
            let raw_code = usize::from(vram[ti]);
            let colour = vram[ti + 1] & 0x000F;
            let code = match tile_mask {
                Some(m) => raw_code & m,
                None => raw_code % num_tiles,
            };
            let pbase = pal_base + (colour << 8);
            let tile_row =
                &tiles[code * tile_bytes + fy * tile_dim..code * tile_bytes + (fy + 1) * tile_dim];

            if flip {
                for k in 0..run {
                    let pen = tile_row[fx - k];
                    if pen != 0 {
                        dst_tile[row_dst + sx + k] = pbase | u16::from(pen);
                        dst_pri[row_dst + sx + k] |= pri_bit;
                    }
                }
            } else {
                for k in 0..run {
                    let pen = tile_row[fx + k];
                    if pen != 0 {
                        dst_tile[row_dst + sx + k] = pbase | u16::from(pen);
                        dst_pri[row_dst + sx + k] |= pri_bit;
                    }
                }
            }
            sx += run;
        }
    }
}

/// Renders the MS32 128x128 16x16 8bpp ROZ tilemap (both simple and per-line super mode).
#[allow(clippy::too_many_arguments)]
fn render_ms32_roz(
    tiles: &[u8],
    rozram: &[u16],
    lineram: Option<&[u16]>,
    roz_ctrl: &[u32; 24],
    pal_base: u16,
    pri_bit: u8,
    dst_tile: &mut [u16],
    dst_pri: &mut [u8],
) {
    let num_tiles = tiles.len() / 256;
    if num_tiles == 0 {
        return;
    }
    let tile_mask = if num_tiles.is_power_of_two() { Some(num_tiles - 1) } else { None };
    let w = SCREEN_W as usize;
    let h = SCREEN_H as usize;

    let startx_base = sext18((roz_ctrl[0] & 0xFFFF) | ((roz_ctrl[1] & 3) << 16));
    let starty_base = sext18((roz_ctrl[2] & 0xFFFF) | ((roz_ctrl[3] & 3) << 16));
    let offsx = (roz_ctrl[12] as i32) + i32::from((roz_ctrl[14] & 1) != 0) * 0x400;
    let offsy = (roz_ctrl[13] as i32) + i32::from((roz_ctrl[15] & 1) != 0) * 0x400;

    let super_mode = (roz_ctrl[23] & 1) != 0 && lineram.is_some();

    let simple_incxx = sext17((roz_ctrl[4] & 0xFFFF) | ((roz_ctrl[5] & 1) << 16)).wrapping_shl(8);
    let simple_incxy = sext17((roz_ctrl[6] & 0xFFFF) | ((roz_ctrl[7] & 1) << 16)).wrapping_shl(8);
    let simple_incyy = sext17((roz_ctrl[8] & 0xFFFF) | ((roz_ctrl[9] & 1) << 16)).wrapping_shl(8);
    let simple_incyx = sext17((roz_ctrl[10] & 0xFFFF) | ((roz_ctrl[11] & 1) << 16)).wrapping_shl(8);

    for sy in 0..h {
        let (mut cur_x, mut cur_y, incxx, incxy) = if super_mode {
            let lr = lineram.unwrap();
            let loff = 8 * (sy & 0xFF);
            let s2x = sext18(u32::from(lr[loff]) | (u32::from(lr[loff + 1] & 3) << 16));
            let s2y = sext18(u32::from(lr[loff + 2]) | (u32::from(lr[loff + 3] & 3) << 16));
            let ixx = sext17(u32::from(lr[loff + 4]) | (u32::from(lr[loff + 5] & 1) << 16))
                .wrapping_shl(8);
            let ixy = sext17(u32::from(lr[loff + 6]) | (u32::from(lr[loff + 7] & 1) << 16))
                .wrapping_shl(8);
            (
                s2x.wrapping_add(startx_base).wrapping_add(offsx).wrapping_shl(16),
                s2y.wrapping_add(starty_base).wrapping_add(offsy).wrapping_shl(16),
                ixx,
                ixy,
            )
        } else {
            let sx0 = startx_base.wrapping_add(offsx).wrapping_shl(16);
            let sy0 = starty_base.wrapping_add(offsy).wrapping_shl(16);
            (
                sx0.wrapping_add((sy as i32).wrapping_mul(simple_incyx)),
                sy0.wrapping_add((sy as i32).wrapping_mul(simple_incyy)),
                simple_incxx,
                simple_incxy,
            )
        };

        let row_dst = sy * w;
        // Axis-aligned 1:1 span fast path
        if incxy == 0 && incxx == 0x1_0000 {
            let my = ((cur_y >> 16) & 2047) as usize;
            let ty = my >> 4;
            let fy = my & 15;
            let row_tbase = ty * 128;
            let mut sx = 0usize;
            while sx < w {
                let mx = ((cur_x >> 16) & 2047) as usize;
                let tx = mx >> 4;
                let fx = mx & 15;
                let run = (16 - fx).min(w - sx);
                let ti = (row_tbase + tx) * 2;
                let raw_code = usize::from(rozram[ti]);
                let colour = rozram[ti + 1] & 0x000F;
                let code = match tile_mask {
                    Some(m) => raw_code & m,
                    None => raw_code % num_tiles,
                };
                let pbase = pal_base + (colour << 8);
                let tile_row = &tiles[code * 256 + fy * 16..code * 256 + fy * 16 + 16];
                for k in 0..run {
                    let pen = tile_row[fx + k];
                    if pen != 0 {
                        dst_tile[row_dst + sx + k] = pbase | u16::from(pen);
                        dst_pri[row_dst + sx + k] |= pri_bit;
                    }
                }
                cur_x = cur_x.wrapping_add((run as i32) << 16);
                sx += run;
            }
        } else {
            let mut cached_ti = usize::MAX;
            let mut cached_code = 0usize;
            let mut cached_pbase = pal_base;
            for sx in 0..w {
                let mx = ((cur_x >> 16) & 2047) as usize;
                let my = ((cur_y >> 16) & 2047) as usize;
                let ti = ((my >> 4) << 7) | (mx >> 4);
                if ti != cached_ti {
                    cached_ti = ti;
                    let raw_code = usize::from(rozram[ti * 2]);
                    let colour = rozram[ti * 2 + 1] & 0x000F;
                    cached_code = match tile_mask {
                        Some(m) => raw_code & m,
                        None => raw_code % num_tiles,
                    };
                    cached_pbase = pal_base + (colour << 8);
                }
                let pen = tiles[cached_code * 256 + (my & 15) * 16 + (mx & 15)];
                if pen != 0 {
                    dst_tile[row_dst + sx] = cached_pbase | u16::from(pen);
                    dst_pri[row_dst + sx] |= pri_bit;
                }
                cur_x = cur_x.wrapping_add(incxx);
                cur_y = cur_y.wrapping_add(incxy);
            }
        }
    }
}

/// Maps standard arcade pad buttons onto a 5-row active-low mahjong key matrix.
fn read_mahjong_matrix_row(pad: ArcadePad, row: usize) -> u8 {
    let mut v = 0x3Fu8;
    match row {
        0 => {
            if pad.has(ArcadePad::BTN1) {
                v &= !0x01;
            } // A
            if pad.has(ArcadePad::BTN2) {
                v &= !0x02;
            } // E
            if pad.has(ArcadePad::BTN3) {
                v &= !0x04;
            } // I
            if pad.has(ArcadePad::BTN4) {
                v &= !0x08;
            } // M
            if pad.has(ArcadePad::BTN5) {
                v &= !0x10;
            } // Kan
            if pad.has(ArcadePad::START) {
                v &= !0x20;
            } // Start
        }
        1 => {
            if pad.has(ArcadePad::LEFT) {
                v &= !0x01;
            } // B
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x02;
            } // F
            if pad.has(ArcadePad::UP) {
                v &= !0x04;
            } // J
            if pad.has(ArcadePad::DOWN) {
                v &= !0x08;
            } // N
            if pad.has(ArcadePad::BTN6) {
                v &= !0x10;
            } // Reach
        }
        _ => {}
    }
    v
}

#[inline]
fn bitswap6_mahjong(mj: u8) -> u8 {
    // MAME: bitswap<6>(mj_input, 4, 2, 3, 1, 0, 5) | 0xc0
    let b5 = (mj >> 4) & 1;
    let b4 = (mj >> 2) & 1;
    let b3 = (mj >> 3) & 1;
    let b2 = (mj >> 1) & 1;
    let b1 = mj & 1;
    let b0 = (mj >> 5) & 1;
    (b5 << 5) | (b4 << 4) | (b3 << 3) | (b2 << 2) | (b1 << 1) | b0 | 0xC0
}

// ---------------------------------------------------------------------------
// Jaleco MegaSystem 32 (single screen) driver
// ---------------------------------------------------------------------------

struct Ms32State {
    rom_set: &'static RomSetDesc,
    variant: Ms32Variant,
    config: DriverConfig,

    // ROMs (decrypted/untiled on load)
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    ymf_rom: Vec<u8>,
    tx_tiles: Vec<u8>,
    bg_tiles: Vec<u8>,
    roz_tiles: Vec<u8>,
    spr_tex: Vec<u8>,

    // V70 RAM & Video RAM
    work_ram: Vec<u8>,      // 128 KiB (0xFEE00000..=0xFEE1FFFF)
    nvram: Vec<u8>,         // 8 KiB
    priram: Vec<u8>,        // 8 KiB
    palram: Vec<u16>,       // 0x10000 u16s (32768 colors x 2)
    pal_rgba: Vec<[u8; 4]>, // 32768 cached RGBA entries
    pal_dirty: bool,
    rozram: Vec<u16>,      // 0x8000 u16s
    lineram: Vec<u16>,     // 0x800 u16s
    sprram: Vec<u16>,      // 0x8000 u16s
    sprram_buf: Vec<u16>,  // VBlank double-buffered copy
    txram: Vec<u16>,       // 0x2000 u16s
    bgram: Vec<u16>,       // 0x2000 u16s
    f1_extra_ram: Vec<u8>, // F-1 Super Battle comms/copro scratch

    // Registers
    sysctrl: Ms32SysCtrl,
    sprite_ctrl: [u32; 32],
    brt: [u32; 4],
    brt_r: u32,
    brt_g: u32,
    brt_b: u32,
    roz_ctrl: [u32; 24],
    tx_scroll: [u32; 6],
    bg_scroll: [u32; 6],
    bgmode: u32,
    mahjong_select: u32,
    coin_counters: u8,
    f1_shift_high: bool,
    f1_shift_prev: bool,

    // Sound subsystem
    z80_ram: Vec<u8>, // 16 KiB (0x4000..=0x7FFF)
    z80_banks: [u8; 2],
    sound_latch: u8,
    sound_queue: [u8; 32],
    sound_q_head: u8,
    sound_q_len: u8,
    sound_nmi_cooldown: u32,
    to_main: u8,
    z80_nmi_pending: bool,
    z80_reset_req: bool,
    ymf: Ymf271,
    ymf_cycle_rem: u64,
    ymf_stereo_buf: Vec<i16>,
    render_audio: bool,

    // Persistent scratch bitmaps (zero per-frame alloc)
    tmp_tile: Vec<u16>,
    tmp_pri: Vec<u8>,
    tmp_spr: Vec<u16>,

    input: FrameInput,
    frame_count: u64,
}

impl Ms32State {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let variant = variant_for(rom_set.desc.shortname);
        let ((tx_ax, tx_dx), (bg_ax, bg_dx)) = crypt_params(variant.crypt);

        let main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let ymf_rom = rom_set.region("ymf").unwrap_or(&[]).to_vec();
        let tx_tiles = decrypt_ms32_tx(rom_set.region("txtiles").unwrap_or(&[]), tx_ax, tx_dx);
        let bg_tiles = decrypt_ms32_bg(rom_set.region("bgtiles").unwrap_or(&[]), bg_ax, bg_dx);
        let roz_tiles = rom_set.region("roztiles").unwrap_or(&[]).to_vec();
        let spr_tex = untile_ms32_sprites(rom_set.region("sprite").unwrap_or(&[]));

        let mut sprite_ctrl = [0u32; 32];
        sprite_ctrl[0x10 / 4] = 0x8000;

        let f1_extra_ram = if variant.is_f1superb { vec![0u8; 0x10000] } else { Vec::new() };

        Self {
            rom_set: rom_set.desc,
            variant,
            config: *config,
            main_rom,
            audio_rom,
            ymf_rom,
            tx_tiles,
            bg_tiles,
            roz_tiles,
            spr_tex,
            work_ram: vec![0; 0x20000],
            nvram: vec![0; 0x2000],
            priram: vec![0; 0x2000],
            palram: vec![0; 0x10000],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 0x8000],
            pal_dirty: true,
            rozram: vec![0; 0x8000],
            lineram: vec![0; 0x800],
            sprram: vec![0; 0x8000],
            sprram_buf: vec![0; 0x8000],
            txram: vec![0; 0x2000],
            bgram: vec![0; 0x2000],
            f1_extra_ram,
            sysctrl: Ms32SysCtrl::new(variant.invert_vblank_lines),
            sprite_ctrl,
            brt: [0xFFFF, 0xFFFF, 0, 0],
            brt_r: 0x100,
            brt_g: 0x100,
            brt_b: 0x100,
            roz_ctrl: [0; 24],
            tx_scroll: [0; 6],
            bg_scroll: [0; 6],
            bgmode: 0,
            mahjong_select: 0,
            coin_counters: 0,
            f1_shift_high: false,
            f1_shift_prev: false,
            z80_ram: vec![0; 0x4000],
            z80_banks: [0, 1],
            sound_latch: 0,
            sound_queue: [0; 32],
            sound_q_head: 0,
            sound_q_len: 0,
            sound_nmi_cooldown: 0,
            to_main: 0,
            z80_nmi_pending: false,
            z80_reset_req: false,
            ymf: Ymf271::new(),
            ymf_cycle_rem: 0,
            ymf_stereo_buf: Vec::with_capacity(2048),
            render_audio: true,
            tmp_tile: vec![0; (SCREEN_W * SCREEN_H) as usize],
            tmp_pri: vec![0; (SCREEN_W * SCREEN_H) as usize],
            tmp_spr: vec![0; (SCREEN_W * SCREEN_H) as usize],
            input: FrameInput::default(),
            frame_count: 0,
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.priram.fill(0);
        self.palram.fill(0);
        self.pal_dirty = true;
        self.rozram.fill(0);
        self.lineram.fill(0);
        self.sprram.fill(0);
        self.sprram_buf.fill(0);
        self.txram.fill(0);
        self.bgram.fill(0);
        self.f1_extra_ram.fill(0);
        self.sysctrl.reset();
        self.sprite_ctrl = [0; 32];
        self.sprite_ctrl[0x10 / 4] = 0x8000;
        self.brt = [0xFFFF, 0xFFFF, 0, 0];
        self.brt_r = 0x100;
        self.brt_g = 0x100;
        self.brt_b = 0x100;
        self.roz_ctrl = [0; 24];
        self.tx_scroll = [0; 6];
        self.bg_scroll = [0; 6];
        self.bgmode = 0;
        self.mahjong_select = 0;
        self.coin_counters = 0;
        self.f1_shift_high = false;
        self.f1_shift_prev = false;
        self.z80_ram.fill(0);
        self.z80_banks = [0, 1];
        self.sound_latch = 0;
        self.sound_queue = [0; 32];
        self.sound_q_head = 0;
        self.sound_q_len = 0;
        self.sound_nmi_cooldown = 0;
        self.to_main = 0;
        self.z80_nmi_pending = false;
        self.z80_reset_req = false;
        self.ymf.reset();
        self.ymf_cycle_rem = 0;
        self.frame_count = 0;
    }

    fn rebuild_palette(&mut self) {
        let br = self.brt_r;
        let bg = self.brt_g;
        let bb = self.brt_b;
        for c in 0..0x8000 {
            let w0 = self.palram[c * 2];
            let w1 = self.palram[c * 2 + 1];
            let r_raw = u32::from((w0 >> 8) & 0xFF);
            let g_raw = u32::from(w0 & 0xFF);
            let b_raw = u32::from(w1 & 0xFF);
            let (r, g, b) = if (c & 0x4000) == 0 {
                ((r_raw * br) >> 8, (g_raw * bg) >> 8, (b_raw * bb) >> 8)
            } else {
                (r_raw, g_raw, b_raw)
            };
            self.pal_rgba[c] = [r.min(255) as u8, g.min(255) as u8, b.min(255) as u8, 0xFF];
        }
        self.pal_dirty = false;
    }

    fn read_inputs(&self) -> u32 {
        let p0 = self.input.pads[0];
        let p1 = self.input.pads[1];
        let mut v = 0xFFFF_FFFFu32;

        match self.variant.input_kind {
            Ms32InputKind::Mahjong1P => {
                let mut mj = 0x3Fu8;
                for r in 0..5 {
                    if (self.mahjong_select & (1 << r)) != 0 {
                        mj &= read_mahjong_matrix_row(p0, r);
                    }
                }
                v = (v & !0xFF) | u32::from(bitswap6_mahjong(mj));
            }
            Ms32InputKind::Driving => {
                // f1superb: bit 0 = Shift toggle, bit 1 = Brake.
                if self.f1_shift_high {
                    v &= !0x0001;
                }
                let brake = p0.has(ArcadePad::BTN2)
                    || p0.has(ArcadePad::DOWN)
                    || self.input.triggers[0][0] > 32
                    || self.input.axes[0][3] < -8192;
                if brake {
                    v &= !0x0002;
                }
            }
            Ms32InputKind::Standard | Ms32InputKind::Mahjong2P => {
                if p0.has(ArcadePad::UP) {
                    v &= !0x0001;
                }
                if p0.has(ArcadePad::DOWN) {
                    v &= !0x0002;
                }
                if p0.has(ArcadePad::LEFT) {
                    v &= !0x0004;
                }
                if p0.has(ArcadePad::RIGHT) {
                    v &= !0x0008;
                }
                if p0.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p0.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p0.has(ArcadePad::BTN3) {
                    v &= !0x0040;
                }
                if p0.has(ArcadePad::BTN4) {
                    v &= !0x0080;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x0100;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x0200;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x0400;
                }
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x0800;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x1000;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x2000;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x4000;
                }
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x8000;
                }
                if p0.has(ArcadePad::START) {
                    v &= !0x0010_0000;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x0020_0000;
                }
                if p0.has(ArcadePad::BTN5) {
                    v &= !0x0040_0000;
                }
                if p1.has(ArcadePad::BTN5) {
                    v &= !0x0080_0000;
                }
            }
        }
        if p0.has(ArcadePad::COIN) {
            v &= !0x0001_0000;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x0002_0000;
        }
        if p0.has(ArcadePad::SERVICE) {
            v &= !0x0004_0000;
        }
        if self.input.service_active || p0.has(ArcadePad::TEST) {
            v &= !0x0008_0000;
        }
        if self.variant.input_kind == Ms32InputKind::Driving && p0.has(ArcadePad::START) {
            v &= !0x0010_0000;
        }
        v
    }

    fn read_dsw(&self) -> u32 {
        let family = self.rom_set.parent.unwrap_or(self.rom_set.shortname);
        let mut dsw = ms32_default_dsw(family);
        if self.config.free_play {
            dsw &= !0x0000_0200;
        }
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x00,
            Difficulty::Hard => 0x40,
            Difficulty::Hardest => 0x80,
            Difficulty::Default | Difficulty::Normal => 0xC0,
        };
        dsw = (dsw & !0xC0) | diff;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw &= !0x0000_0100;
        }
        dsw ^ (u32::from(self.input.dip_a) | (u32::from(self.input.dip_b) << 8))
    }

    fn read_f1_analog(&self) -> u32 {
        let p0 = self.input.pads[0];
        let ax = self.input.axes[0];
        let trig = self.input.triggers[0];
        let gas: u8 = if trig[1] > 0 {
            trig[1]
        } else if p0.has(ArcadePad::BTN1) || p0.has(ArcadePad::UP) || ax[3] > 8192 {
            0xFF
        } else {
            0x00
        };
        let steer: u8 = if ax[0].abs() > 2048 {
            (((i32::from(ax[0]) + 32768) >> 8).clamp(0, 255)) as u8
        } else if p0.has(ArcadePad::LEFT) {
            0x10
        } else if p0.has(ArcadePad::RIGHT) {
            0xF0
        } else {
            0x80
        };
        let d = gas.wrapping_sub(0xB0);
        0xFFFF_0000 | (u32::from(steer) << 8) | u32::from(d)
    }

    fn advance_audio_v70_cycles(&mut self, v70_cycles: u64) {
        // YMF271 native rate = 44,100 Hz; V70 = 20,000,000 Hz.
        // Accumulate `v70_cycles * 44100` against `20_000_000`.
        self.ymf_cycle_rem += v70_cycles * 44_100;
        while self.ymf_cycle_rem >= V70_CLOCK_HZ {
            self.ymf_cycle_rem -= V70_CLOCK_HZ;
            let ch = self.ymf.step_channels(&self.ymf_rom);
            if self.render_audio {
                self.ymf_stereo_buf.push(ch[0]);
                self.ymf_stereo_buf.push(ch[1]);
            }
        }
    }

    fn render_frame(&mut self, fb: &mut Framebuffer) {
        if self.pal_dirty {
            self.rebuild_palette();
        }
        let reverse_order = (self.sprite_ctrl[0x10 / 4] & 0x8000) == 0;
        render_ms32_sprites(&self.spr_tex, &self.sprram_buf, reverse_order, &mut self.tmp_spr);

        self.tmp_tile.fill(0);
        self.tmp_pri.fill(0);

        let mut asc_pri = 0u8;
        let mut scr_pri = 0u8;
        let mut rot_pri = 0u8;
        if self.priram[0x2B00 / 2] == 0x34 {
            asc_pri += 1;
        } else {
            rot_pri += 1;
        }
        if self.priram[0x2E00 / 2] == 0x34 {
            asc_pri += 1;
        } else {
            scr_pri += 1;
        }
        if self.priram[0x3A00 / 2] == 0x09 {
            asc_pri = 3;
        }
        if (self.priram[0x3A00 / 2] & 0x30) == 0 {
            scr_pri += 1;
        } else {
            rot_pri += 1;
        }

        let tx_sx = self.tx_scroll[0].wrapping_add(self.tx_scroll[2]).wrapping_add(0x18) as i32;
        let tx_sy = self.tx_scroll[3].wrapping_add(self.tx_scroll[5]) as i32;
        let bg_sx = self.bg_scroll[0].wrapping_add(self.bg_scroll[2]).wrapping_add(0x10) as i32;
        let bg_sy = self.bg_scroll[3].wrapping_add(self.bg_scroll[5]) as i32;
        let flip = self.sysctrl.flip_screen;

        for prin in 0..4u8 {
            if rot_pri == prin {
                render_ms32_roz(
                    &self.roz_tiles,
                    &self.rozram,
                    Some(&self.lineram),
                    &self.roz_ctrl,
                    0x2000,
                    1 << 1,
                    &mut self.tmp_tile,
                    &mut self.tmp_pri,
                );
            } else if scr_pri == prin {
                let (cols, rows) = if (self.bgmode & 1) != 0 { (256, 16) } else { (64, 64) };
                render_ms32_tilemap(
                    &self.bg_tiles,
                    4,
                    cols,
                    rows,
                    &self.bgram,
                    0x1000,
                    bg_sx,
                    bg_sy,
                    flip,
                    1 << 0,
                    &mut self.tmp_tile,
                    &mut self.tmp_pri,
                );
            } else if asc_pri == prin {
                render_ms32_tilemap(
                    &self.tx_tiles,
                    3,
                    64,
                    64,
                    &self.txram,
                    0x6000,
                    tx_sx,
                    tx_sy,
                    flip,
                    1 << 2,
                    &mut self.tmp_tile,
                    &mut self.tmp_pri,
                );
            }
        }

        // Precompute the 16-entry sprite priority mask lookup table once per frame.
        let mut primask_lut = [0u8; 16];
        for (p, slot) in primask_lut.iter_mut().enumerate() {
            let sp = p << 4;
            let mut m = 0u8;
            if (self.priram[(sp | 0x0A00 | 0x1500) >> 1] & 0x38) != 0 {
                m |= 1 << 0;
            }
            if (self.priram[(sp | 0x0A00 | 0x1400) >> 1] & 0x38) != 0 {
                m |= 1 << 1;
            }
            if (self.priram[(sp | 0x0A00 | 0x1100) >> 1] & 0x38) != 0 {
                m |= 1 << 2;
            }
            if (self.priram[(sp | 0x0A00 | 0x1000) >> 1] & 0x38) != 0 {
                m |= 1 << 3;
            }
            if (self.priram[(sp | 0x0A00 | 0x0500) >> 1] & 0x38) != 0 {
                m |= 1 << 4;
            }
            if (self.priram[(sp | 0x0A00 | 0x0400) >> 1] & 0x38) != 0 {
                m |= 1 << 5;
            }
            if (self.priram[(sp | 0x0A00 | 0x0100) >> 1] & 0x38) != 0 {
                m |= 1 << 6;
            }
            if (self.priram[(sp | 0x0A00) >> 1] & 0x38) != 0 {
                m |= 1 << 7;
            }
            *slot = m;
        }

        let pal = &self.pal_rgba;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        for (i, dst) in pixels.iter_mut().enumerate() {
            let tile_idx = usize::from(self.tmp_tile[i]) & 0x7FFF;
            let tpri = self.tmp_pri[i];
            let spr_raw = self.tmp_spr[i];
            let spr_pen = spr_raw & 0x00FF;
            if spr_pen == 0 {
                *dst = pal[tile_idx];
                continue;
            }
            let spr_idx = usize::from(spr_raw & 0x0FFF);
            let pm = primask_lut[usize::from(spr_raw >> 12)];
            *dst = match pm {
                0x00 => pal[spr_idx],
                0xCC => {
                    if (tpri & 2) != 0 {
                        pal[tile_idx]
                    } else {
                        pal[spr_idx]
                    }
                }
                0xF0 => {
                    if tpri < 4 {
                        pal[spr_idx]
                    } else {
                        pal[tile_idx]
                    }
                }
                0xFC => {
                    if tpri < 2 {
                        pal[spr_idx]
                    } else {
                        pal[tile_idx]
                    }
                }
                0xFE => match tpri {
                    0 => pal[spr_idx],
                    1..=3 => {
                        let c = pal[tile_idx];
                        [c[0] >> 1, c[1] >> 1, c[2] >> 1, 0xFF]
                    }
                    _ => pal[tile_idx],
                },
                0xF8 => {
                    if tpri == 2 {
                        pal[spr_idx]
                    } else {
                        pal[tile_idx]
                    }
                }
                _ => pal[tile_idx],
            };
        }
    }
}

struct Ms32V70Bus<'a>(&'a mut Ms32State);

impl Ms32V70Bus<'_> {
    fn read_word32(&mut self, addr: u32) -> u32 {
        let aligned = addr & !3;
        // Fast-first ROM & work RAM checks inside the 0xC0000000..=0xFFFFFFFF 64 MiB mirror window.
        if aligned >= 0xC000_0000 {
            let off = aligned & 0x03FF_FFFF;
            if off >= 0x03E0_0000 {
                let r = (off - 0x03E0_0000) as usize;
                if r + 3 < self.0.main_rom.len() {
                    return u32::from_le_bytes([
                        self.0.main_rom[r],
                        self.0.main_rom[r + 1],
                        self.0.main_rom[r + 2],
                        self.0.main_rom[r + 3],
                    ]);
                }
                return 0xFFFF_FFFF;
            }
            if (0x02E0_0000..0x02F0_0000).contains(&off) {
                let r = (off & 0x1FFFF) as usize;
                return u32::from_le_bytes([
                    self.0.work_ram[r],
                    self.0.work_ram[r + 1],
                    self.0.work_ram[r + 2],
                    self.0.work_ram[r + 3],
                ]);
            }
            match off {
                0x0000_0000..=0x001F_FFFF => {
                    return 0xFFFF_FF00 | u32::from(self.0.nvram[((off >> 2) & 0x1FFF) as usize]);
                }
                0x0080_0000..=0x009F_FFFF => return 0xFFFF_FFFF,
                0x00C0_0004 => return self.0.read_inputs(),
                0x00C0_0010 => return self.0.read_dsw(),
                0x00E0_0200..=0x00E0_027F => {
                    return self.0.sprite_ctrl[((off - 0x00E0_0200) >> 2) as usize];
                }
                0x00E0_0600..=0x00E0_065F => {
                    return self.0.roz_ctrl[((off - 0x00E0_0600) >> 2) as usize];
                }
                0x00E0_0A00..=0x00E0_0A17 => {
                    return self.0.tx_scroll[((off - 0x00E0_0A00) >> 2) as usize];
                }
                0x00E0_0A20..=0x00E0_0A37 => {
                    return self.0.bg_scroll[((off - 0x00E0_0A20) >> 2) as usize];
                }
                0x0100_0000..=0x0100_0003 => {
                    self.0.sysctrl.raise_irq(1, false);
                    return 0xFFFF_FF00 | u32::from(self.0.to_main ^ 0xFF);
                }
                0x0118_0000..=0x011B_FFFF => {
                    return 0x00FF_FF00 | u32::from(self.0.priram[((off >> 2) & 0x1FFF) as usize]);
                }
                0x0140_0000..=0x015F_FFFF => {
                    return 0xFFFF_0000 | u32::from(self.0.palram[((off >> 2) & 0xFFFF) as usize]);
                }
                0x0200_0000..=0x021F_FFFF => {
                    return u32::from(self.0.rozram[((off >> 2) & 0x7FFF) as usize]);
                }
                0x0220_0000..=0x023F_FFFF => {
                    return u32::from(self.0.lineram[((off >> 2) & 0x7FF) as usize]);
                }
                0x0280_0000..=0x029F_FFFF => {
                    return 0xFFFF_0000 | u32::from(self.0.sprram[((off >> 2) & 0x7FFF) as usize]);
                }
                0x02C0_0000..=0x02DF_FFFF => {
                    let idx = ((off >> 2) & 0x1FFF) as usize;
                    return if (off & 0x8000) == 0 {
                        u32::from(self.0.txram[idx])
                    } else {
                        u32::from(self.0.bgram[idx])
                    };
                }
                _ => {
                    if self.0.variant.is_f1superb {
                        match aligned {
                            0xFD0D_0000 => return 0xFFFF_FF00,
                            0xFD0E_0000 => return self.0.read_f1_analog(),
                            0xFD0C_0000..=0xFD0C_0FFF
                            | 0xFD10_0000..=0xFD10_5FFF
                            | 0xFD14_0000..=0xFD14_5FFF
                            | 0xFDC0_0000..=0xFDC1_FFFF
                            | 0xFDE0_0000..=0xFDE1_FFFF => {
                                let i = (aligned as usize) & (self.0.f1_extra_ram.len() - 4);
                                return u32::from_le_bytes([
                                    self.0.f1_extra_ram[i],
                                    self.0.f1_extra_ram[i + 1],
                                    self.0.f1_extra_ram[i + 2],
                                    self.0.f1_extra_ram[i + 3],
                                ]);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        0xFFFF_FFFF
    }

    fn write_word32(&mut self, addr: u32, val: u32, mask: u32) {
        let aligned = addr & !3;
        if aligned < 0xC000_0000 {
            return;
        }
        let off = aligned & 0x03FF_FFFF;
        if (0x02E0_0000..0x02F0_0000).contains(&off) {
            let r = (off & 0x1FFFF) as usize;
            let cur = u32::from_le_bytes([
                self.0.work_ram[r],
                self.0.work_ram[r + 1],
                self.0.work_ram[r + 2],
                self.0.work_ram[r + 3],
            ]);
            let next = (cur & !mask) | (val & mask);
            self.0.work_ram[r..r + 4].copy_from_slice(&next.to_le_bytes());
            return;
        }
        match off {
            0x0000_0000..=0x001F_FFFF if (mask & 0xFF) != 0 => {
                self.0.nvram[((off >> 2) & 0x1FFF) as usize] = val as u8;
            }
            0x0080_0000..=0x0080_0003 => {
                let len = usize::from(self.0.sound_q_len);
                if len < self.0.sound_queue.len() {
                    let idx = (usize::from(self.0.sound_q_head) + len) % self.0.sound_queue.len();
                    self.0.sound_queue[idx] = val as u8;
                    self.0.sound_q_len += 1;
                } else {
                    self.0.sound_latch = val as u8;
                    self.0.z80_nmi_pending = true;
                }
            }
            0x00E0_0000..=0x00E0_005F => {
                let reg = ((off - 0x00E0_0000) >> 1) as u8;
                let mut reset_z80 = false;
                let mut to_main = self.0.to_main;
                self.0.sysctrl.write_reg(reg, val as u16, &mut reset_z80, &mut to_main);
                self.0.to_main = to_main;
                if reset_z80 {
                    self.0.z80_reset_req = true;
                }
            }
            0x00E0_0200..=0x00E0_027F => {
                let idx = ((off - 0x00E0_0200) >> 2) as usize;
                self.0.sprite_ctrl[idx] = (self.0.sprite_ctrl[idx] & !mask) | (val & mask);
            }
            0x00E0_0280..=0x00E0_028F => {
                let idx = ((off - 0x00E0_0280) >> 2) as usize;
                let old = self.0.brt[idx];
                self.0.brt[idx] = (old & !mask) | (val & mask);
                if self.0.brt[idx] != old && (idx & 2) == 0 {
                    self.0.brt_r = 0x100u32.saturating_sub((self.0.brt[0] >> 8) & 0xFF);
                    self.0.brt_g = 0x100u32.saturating_sub(self.0.brt[0] & 0xFF);
                    self.0.brt_b = 0x100u32.saturating_sub(self.0.brt[1] & 0xFF);
                    self.0.pal_dirty = true;
                }
            }
            0x00E0_0600..=0x00E0_065F => {
                let idx = ((off - 0x00E0_0600) >> 2) as usize;
                self.0.roz_ctrl[idx] = (self.0.roz_ctrl[idx] & !mask) | (val & mask);
            }
            0x00E0_0A00..=0x00E0_0A17 => {
                let idx = ((off - 0x00E0_0A00) >> 2) as usize;
                self.0.tx_scroll[idx] = (self.0.tx_scroll[idx] & !mask) | (val & mask);
            }
            0x00E0_0A20..=0x00E0_0A37 => {
                let idx = ((off - 0x00E0_0A20) >> 2) as usize;
                self.0.bg_scroll[idx] = (self.0.bg_scroll[idx] & !mask) | (val & mask);
            }
            0x00E0_0A7C => self.0.bgmode = val,
            0x00E0_0E00 => self.0.coin_counters = ((val >> 4) & 3) as u8,
            0x0118_0000..=0x011B_FFFF if (mask & 0xFF) != 0 => {
                self.0.priram[((off >> 2) & 0x1FFF) as usize] = val as u8;
            }
            0x011C_0000 => self.0.mahjong_select = val,
            0x0140_0000..=0x015F_FFFF if (mask & 0xFFFF) != 0 => {
                let idx = ((off >> 2) & 0xFFFF) as usize;
                let m16 = mask as u16;
                self.0.palram[idx] = (self.0.palram[idx] & !m16) | ((val as u16) & m16);
                self.0.pal_dirty = true;
            }
            0x0200_0000..=0x021F_FFFF if (mask & 0xFFFF) != 0 => {
                let idx = ((off >> 2) & 0x7FFF) as usize;
                let m16 = mask as u16;
                self.0.rozram[idx] = (self.0.rozram[idx] & !m16) | ((val as u16) & m16);
            }
            0x0220_0000..=0x023F_FFFF if (mask & 0xFFFF) != 0 => {
                let idx = ((off >> 2) & 0x7FF) as usize;
                let m16 = mask as u16;
                self.0.lineram[idx] = (self.0.lineram[idx] & !m16) | ((val as u16) & m16);
            }
            0x0280_0000..=0x029F_FFFF if (mask & 0xFFFF) != 0 => {
                let idx = ((off >> 2) & 0x7FFF) as usize;
                let m16 = mask as u16;
                self.0.sprram[idx] = (self.0.sprram[idx] & !m16) | ((val as u16) & m16);
            }
            0x02C0_0000..=0x02DF_FFFF if (mask & 0xFFFF) != 0 => {
                let idx = ((off >> 2) & 0x1FFF) as usize;
                let m16 = mask as u16;
                if (off & 0x8000) == 0 {
                    self.0.txram[idx] = (self.0.txram[idx] & !m16) | ((val as u16) & m16);
                } else {
                    self.0.bgram[idx] = (self.0.bgram[idx] & !m16) | ((val as u16) & m16);
                }
            }
            _ => {
                if self.0.variant.is_f1superb && !self.0.f1_extra_ram.is_empty() {
                    let i = (aligned as usize) & (self.0.f1_extra_ram.len() - 4);
                    let cur = u32::from_le_bytes([
                        self.0.f1_extra_ram[i],
                        self.0.f1_extra_ram[i + 1],
                        self.0.f1_extra_ram[i + 2],
                        self.0.f1_extra_ram[i + 3],
                    ]);
                    let next = (cur & !mask) | (val & mask);
                    self.0.f1_extra_ram[i..i + 4].copy_from_slice(&next.to_le_bytes());
                }
            }
        }
    }
}

impl V60Bus for Ms32V70Bus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let w = self.read_word32(addr);
        ((w >> ((addr & 3) * 8)) & 0xFF) as u8
    }

    fn read_u16(&mut self, addr: u32) -> u16 {
        if (addr & 3) <= 2 {
            let w = self.read_word32(addr);
            ((w >> ((addr & 3) * 8)) & 0xFFFF) as u16
        } else {
            u16::from_le_bytes([self.read_u8(addr), self.read_u8(addr.wrapping_add(1))])
        }
    }

    fn read_u32(&mut self, addr: u32) -> u32 {
        if (addr & 3) == 0 {
            self.read_word32(addr)
        } else {
            let lo = self.read_u16(addr);
            let hi = self.read_u16(addr.wrapping_add(2));
            u32::from(lo) | (u32::from(hi) << 16)
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let shift = (addr & 3) * 8;
        self.write_word32(addr, u32::from(val) << shift, 0xFFu32 << shift);
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        if (addr & 3) <= 2 {
            let shift = (addr & 3) * 8;
            self.write_word32(addr, u32::from(val) << shift, 0xFFFFu32 << shift);
        } else {
            let [lo, hi] = val.to_le_bytes();
            self.write_u8(addr, lo);
            self.write_u8(addr.wrapping_add(1), hi);
        }
    }

    fn write_u32(&mut self, addr: u32, val: u32) {
        if (addr & 3) == 0 {
            self.write_word32(addr, val, 0xFFFF_FFFF);
        } else {
            self.write_u16(addr, val as u16);
            self.write_u16(addr.wrapping_add(2), (val >> 16) as u16);
        }
    }

    fn irq_pending(&mut self) -> bool {
        self.0.sysctrl.irqreq != 0
    }

    fn acknowledge_irq(&mut self) -> u8 {
        // V70 external maskable interrupt vectors map into SBT entries 0x40..=0xFF.
        0x40 + self.0.sysctrl.highest_irq()
    }
}

struct Ms32Z80Bus<'a>(&'a mut Ms32State);

impl Z80Bus for Ms32Z80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3EFF => self.0.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x3F00..=0x3F0F => self.0.ymf.read((addr & 0x0F) as u8, &self.0.ymf_rom),
            0x3F10 => self.0.sound_latch ^ 0xFF,
            0x4000..=0x7FFF => self.0.z80_ram[usize::from(addr - 0x4000)],
            0x8000..=0xBFFF => {
                let off = 0x4000
                    + usize::from(self.0.z80_banks[0] & 0x0F) * 0x4000
                    + usize::from(addr - 0x8000);
                if self.0.audio_rom.is_empty() {
                    0xFF
                } else {
                    self.0.audio_rom[off % self.0.audio_rom.len()]
                }
            }
            0xC000..=0xFFFF => {
                let off = 0x4000
                    + usize::from(self.0.z80_banks[1] & 0x0F) * 0x4000
                    + usize::from(addr - 0xC000);
                if self.0.audio_rom.is_empty() {
                    0xFF
                } else {
                    self.0.audio_rom[off % self.0.audio_rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x3F00..=0x3F0F => self.0.ymf.write((addr & 0x0F) as u8, val),
            0x3F10 => {
                self.0.to_main = val;
                self.0.sysctrl.raise_irq(1, true);
            }
            0x3F80 => {
                self.0.z80_banks[0] = val & 0x0F;
                self.0.z80_banks[1] = (val >> 4) & 0x0F;
            }
            0x4000..=0x7FFF => self.0.z80_ram[usize::from(addr - 0x4000)] = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

/// Jaleco MegaSystem 32 arcade driver.
pub struct Ms32Driver {
    main_cpu: V60,
    sound_cpu: Z80Cpu,
    z80_cycle_rem: u64,
    state: Ms32State,
    fb: Framebuffer,
    mixer: AudioMixer,
}

/// Constructs an [`Ms32Driver`] for any Jaleco MegaSystem 32 ROM set.
///
/// # Errors
/// Returns an error if the ROM set has no `"maincpu"` region.
pub fn create_ms32(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    if rom_set.region("maincpu").is_none() {
        return Err(format!("'{}' missing 'maincpu' region", rom_set.desc.shortname));
    }
    Ok(Box::new(Ms32Driver {
        main_cpu: V60::with_model(V60Model::V70),
        sound_cpu: z80::power_on(),
        z80_cycle_rem: 0,
        state: Ms32State::new(rom_set, config),
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    }))
}

impl ArcadeDriver for Ms32Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        "NEC V70 (20 MHz) + Z80 (8 MHz) + YMF271 (OPX) + MS32 Video".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        if self.state.variant.input_kind == Ms32InputKind::Driving {
            let shift_now = input.pads[0].has(ArcadePad::BTN3)
                || input.pads[0].has(ArcadePad::BTN5)
                || input.pads[0].has(ArcadePad::BTN6);
            if shift_now && !self.state.f1_shift_prev {
                self.state.f1_shift_high = !self.state.f1_shift_high;
            }
            self.state.f1_shift_prev = shift_now;
        }
        self.state.render_audio = render_audio;
        self.state.ymf_stereo_buf.clear();

        let (start, end) =
            frame::bounds_rate(self.main_cpu.cycles(), V70_CLOCK_HZ, DOT_CLOCK_HZ, HTOTAL * VTOTAL);
        if start >= 0 {
            self.state.sprram_buf.copy_from_slice(&self.state.sprram);
            self.state.sysctrl.trigger_vblank(self.state.frame_count);
        }

        while self.main_cpu.cycles() < end {
            let target = (self.main_cpu.cycles() + V70_CYCLES_PER_SLICE).min(end);
            let before = self.main_cpu.cycles();
            {
                let mut bus = Ms32V70Bus(&mut self.state);
                let budget = (target - before) as u32;
                self.main_cpu.run(&mut bus, budget);
            }
            let ran = self.main_cpu.cycles() - before;
            self.state.sysctrl.advance_timer(ran);

            if self.state.z80_reset_req {
                self.state.z80_reset_req = false;
                self.sound_cpu = z80::power_on();
            }

            let z_num = ran * Z80_CLOCK_HZ + self.z80_cycle_rem;
            let z_budget = z_num / V70_CLOCK_HZ;
            self.z80_cycle_rem = z_num % V70_CLOCK_HZ;
            if z_budget > 0 {
                let z_target = self.sound_cpu.cycles() + z_budget;
                while self.sound_cpu.cycles() < z_target {
                    if self.state.sound_nmi_cooldown == 0 && self.state.sound_q_len > 0 {
                        let head = usize::from(self.state.sound_q_head);
                        self.state.sound_latch = self.state.sound_queue[head];
                        self.state.sound_q_head = ((head + 1) % self.state.sound_queue.len()) as u8;
                        self.state.sound_q_len -= 1;
                        self.state.sound_nmi_cooldown = 320;
                        self.sound_cpu.nmi();
                    } else if self.state.z80_nmi_pending {
                        self.state.z80_nmi_pending = false;
                        self.sound_cpu.nmi();
                    }
                    let z_before = self.sound_cpu.cycles();
                    {
                        let mut sbus = Ms32Z80Bus(&mut self.state);
                        self.sound_cpu.step(&mut sbus);
                    }
                    let z_ran = (self.sound_cpu.cycles() - z_before) as u32;
                    self.state.sound_nmi_cooldown =
                        self.state.sound_nmi_cooldown.saturating_sub(z_ran);
                }
            }

            self.state.advance_audio_v70_cycles(ran);
        }

        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio && !self.state.ymf_stereo_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.state.ymf_stereo_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.state.frame_count = self.state.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sound_cpu = z80::power_on();
        self.z80_cycle_rem = 0;
        self.state.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.state.nvram.len());
        self.state.nvram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG_MS32, STATE_VERSION, |io, _v| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.z80_cycle_rem.state(io);
            self.state.work_ram.state(io);
            self.state.nvram.state(io);
            self.state.priram.state(io);
            self.state.palram.state(io);
            self.state.rozram.state(io);
            self.state.lineram.state(io);
            self.state.sprram.state(io);
            self.state.sprram_buf.state(io);
            self.state.txram.state(io);
            self.state.bgram.state(io);
            self.state.f1_extra_ram.state(io);
            self.state.sysctrl.state(io);
            self.state.sprite_ctrl.state(io);
            self.state.brt.state(io);
            self.state.brt_r.state(io);
            self.state.brt_g.state(io);
            self.state.brt_b.state(io);
            self.state.roz_ctrl.state(io);
            self.state.tx_scroll.state(io);
            self.state.bg_scroll.state(io);
            self.state.bgmode.state(io);
            self.state.mahjong_select.state(io);
            self.state.coin_counters.state(io);
            self.state.f1_shift_high.state(io);
            self.state.f1_shift_prev.state(io);
            self.state.z80_ram.state(io);
            self.state.z80_banks.state(io);
            self.state.sound_latch.state(io);
            self.state.sound_queue.state(io);
            self.state.sound_q_head.state(io);
            self.state.sound_q_len.state(io);
            self.state.sound_nmi_cooldown.state(io);
            self.state.to_main.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.z80_reset_req.state(io);
            self.state.ymf.state(io);
            self.state.ymf_cycle_rem.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.state.pal_dirty = true;
        }
    }
}

// ---------------------------------------------------------------------------
// Jaleco Vs. Janshi Brandnew Stars (dual-screen MS32 derivative, `jaleco_bnstars`)
// ---------------------------------------------------------------------------

struct BnStarsState {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,

    // ROMs
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    ymf_rom: [Vec<u8>; 2],
    tx_tiles: Vec<u8>,
    bg_tiles: Vec<u8>,
    roz_tiles: Vec<u8>,
    spr_tex: Vec<u8>,

    // V70 RAM & dual-chip VRAM (screen 0 = primary, screen 1 = secondary)
    work_ram: Vec<u8>,
    priram: [Vec<u8>; 2],
    palram: [Vec<u16>; 2],
    pal_rgba0: Vec<[u8; 4]>,
    pal_dirty: bool,
    rozram: [Vec<u16>; 2],
    objram: [Vec<u16>; 2],
    txram: [Vec<u16>; 2],
    bgram: [Vec<u16>; 2],

    // Control regs
    sysctrl: Ms32SysCtrl,
    sprite_ctrl: [u32; 32],
    roz_ctrl: [[u32; 24]; 2],
    tx_ctrl: [[u32; 6]; 2],
    bg_ctrl: [[u32; 6]; 2],
    mahjong_select: u32,

    // Sound subsystem (Z80 + dual YMF271)
    z80_ram: Vec<u8>,
    z80_banks: [u8; 2],
    sound_latch: u8,
    sound_queue: [u8; 32],
    sound_q_head: u8,
    sound_q_len: u8,
    sound_nmi_cooldown: u32,
    to_main: u8,
    z80_nmi_pending: bool,
    z80_reset_req: bool,
    ymf: [Ymf271; 2],
    ymf_cycle_rem: u64,
    ymf_stereo_buf: Vec<i16>,
    render_audio: bool,

    // Scratch buffers
    tmp_tile: Vec<u16>,
    tmp_pri: Vec<u8>,
    tmp_spr: Vec<u16>,

    input: FrameInput,
    frame_count: u64,
}

impl BnStarsState {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let ymf0 = rom_set.region("ymf.1").unwrap_or(&[]).to_vec();
        let ymf1 = rom_set.region("ymf.2").unwrap_or(&[]).to_vec();
        let tx_tiles = decrypt_ms32_tx(rom_set.region("txtiles_l").unwrap_or(&[]), 0x00020, 0x7e);
        let bg_tiles = decrypt_ms32_bg(rom_set.region("bgtiles_l").unwrap_or(&[]), 0x00001, 0x9b);
        let roz_tiles = rom_set.region("roztiles_l").unwrap_or(&[]).to_vec();
        let spr_tex = untile_ms32_sprites(rom_set.region("sprite.0").unwrap_or(&[]));

        let mut sprite_ctrl = [0u32; 32];
        sprite_ctrl[0x10 / 4] = 0x8000;

        Self {
            rom_set: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            ymf_rom: [ymf0, ymf1],
            tx_tiles,
            bg_tiles,
            roz_tiles,
            spr_tex,
            work_ram: vec![0; 0x20000],
            priram: [vec![0; 0x8000], vec![0; 0x8000]],
            palram: [vec![0; 0x10000], vec![0; 0x10000]],
            pal_rgba0: vec![[0, 0, 0, 0xFF]; 0x8000],
            pal_dirty: true,
            rozram: [vec![0; 0x8000], vec![0; 0x8000]],
            objram: [vec![0; 0x8000], vec![0; 0x8000]],
            txram: [vec![0; 0x2000], vec![0; 0x2000]],
            bgram: [vec![0; 0x2000], vec![0; 0x2000]],
            sysctrl: Ms32SysCtrl::new(false),
            sprite_ctrl,
            roz_ctrl: [[0; 24]; 2],
            tx_ctrl: [[0; 6]; 2],
            bg_ctrl: [[0; 6]; 2],
            mahjong_select: 0,
            z80_ram: vec![0; 0x4000],
            z80_banks: [0, 1],
            sound_latch: 0,
            sound_queue: [0; 32],
            sound_q_head: 0,
            sound_q_len: 0,
            sound_nmi_cooldown: 0,
            to_main: 0,
            z80_nmi_pending: false,
            z80_reset_req: false,
            ymf: [Ymf271::new(), Ymf271::new()],
            ymf_cycle_rem: 0,
            ymf_stereo_buf: Vec::with_capacity(2048),
            render_audio: true,
            tmp_tile: vec![0; (SCREEN_W * SCREEN_H) as usize],
            tmp_pri: vec![0; (SCREEN_W * SCREEN_H) as usize],
            tmp_spr: vec![0; (SCREEN_W * SCREEN_H) as usize],
            input: FrameInput::default(),
            frame_count: 0,
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        for c in 0..2 {
            self.priram[c].fill(0);
            self.palram[c].fill(0);
            self.rozram[c].fill(0);
            self.objram[c].fill(0);
            self.txram[c].fill(0);
            self.bgram[c].fill(0);
        }
        self.pal_dirty = true;
        self.sysctrl.reset();
        self.sprite_ctrl = [0; 32];
        self.sprite_ctrl[0x10 / 4] = 0x8000;
        self.roz_ctrl = [[0; 24]; 2];
        self.tx_ctrl = [[0; 6]; 2];
        self.bg_ctrl = [[0; 6]; 2];
        self.mahjong_select = 0;
        self.z80_ram.fill(0);
        self.z80_banks = [0, 1];
        self.sound_latch = 0;
        self.sound_queue = [0; 32];
        self.sound_q_head = 0;
        self.sound_q_len = 0;
        self.sound_nmi_cooldown = 0;
        self.to_main = 0;
        self.z80_nmi_pending = false;
        self.z80_reset_req = false;
        self.ymf[0].reset();
        self.ymf[1].reset();
        self.ymf_cycle_rem = 0;
        self.frame_count = 0;
    }

    fn rebuild_palette(&mut self) {
        for c in 0..0x8000 {
            let w0 = self.palram[0][c * 2];
            let w1 = self.palram[0][c * 2 + 1];
            let r = (w0 >> 8) as u8;
            let g = w0 as u8;
            let b = w1 as u8;
            self.pal_rgba0[c] = [r, g, b, 0xFF];
        }
        self.pal_dirty = false;
    }

    fn read_player(&self, p: usize) -> u32 {
        let pad = self.input.pads[p];
        let which =
            ((((self.mahjong_select >> 13) & 1) << 1) | ((self.mahjong_select >> 7) & 1)) as usize;
        let mj = bitswap6_mahjong(read_mahjong_matrix_row(pad, which));
        let mut v = 0xFFFF_FF00u32 | u32::from(mj);
        if pad.has(ArcadePad::COIN) {
            v &= !0x0001_0000;
        }
        if pad.has(ArcadePad::SERVICE) {
            v &= !0x0004_0000;
        }
        if p == 0 && (self.input.service_active || pad.has(ArcadePad::TEST)) {
            v &= !0x0008_0000;
        }
        v
    }

    fn read_dsw(&self) -> u32 {
        let mut dsw = 0xFFFF_FFFFu32;
        if matches!(self.rom_set.shortname, "p47aces" | "p47acesa") {
            // MAME default for p47aces SW3:1 (bit 23) is 0 = English (1 = Japanese).
            dsw &= !0x0080_0000;
        }
        if self.config.free_play {
            dsw &= !0x0000_0002;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw &= !0x0000_0001;
        }
        dsw ^ (u32::from(self.input.dip_a) | (u32::from(self.input.dip_b) << 8))
    }

    fn advance_audio_v70_cycles(&mut self, v70_cycles: u64) {
        self.ymf_cycle_rem += v70_cycles * 44_100;
        while self.ymf_cycle_rem >= V70_CLOCK_HZ {
            self.ymf_cycle_rem -= V70_CLOCK_HZ;
            let ch0 = self.ymf[0].step_channels(&self.ymf_rom[0]);
            let ch1 = self.ymf[1].step_channels(&self.ymf_rom[1]);
            if self.render_audio {
                let l = (i32::from(ch0[0]) + i32::from(ch1[0])).clamp(-32768, 32767) as i16;
                let r = (i32::from(ch0[1]) + i32::from(ch1[1])).clamp(-32768, 32767) as i16;
                self.ymf_stereo_buf.push(l);
                self.ymf_stereo_buf.push(r);
            }
        }
    }

    fn render_frame(&mut self, fb: &mut Framebuffer) {
        if self.pal_dirty {
            self.rebuild_palette();
        }
        self.tmp_tile.fill(0);
        self.tmp_pri.fill(0);

        let flip = self.sysctrl.flip_screen;
        let bg_sx = self.bg_ctrl[0][0].wrapping_add(self.bg_ctrl[0][2]).wrapping_add(0x10) as i32;
        let bg_sy = self.bg_ctrl[0][3].wrapping_add(self.bg_ctrl[0][5]) as i32;
        render_ms32_tilemap(
            &self.bg_tiles,
            4,
            64,
            64,
            &self.bgram[0],
            0x1000,
            bg_sx,
            bg_sy,
            flip,
            1,
            &mut self.tmp_tile,
            &mut self.tmp_pri,
        );

        render_ms32_roz(
            &self.roz_tiles,
            &self.rozram[0],
            None,
            &self.roz_ctrl[0],
            0x5000,
            2,
            &mut self.tmp_tile,
            &mut self.tmp_pri,
        );

        let tx_sx = self.tx_ctrl[0][0].wrapping_add(self.tx_ctrl[0][2]).wrapping_add(0x18) as i32;
        let tx_sy = self.tx_ctrl[0][3].wrapping_add(self.tx_ctrl[0][5]) as i32;
        render_ms32_tilemap(
            &self.tx_tiles,
            3,
            64,
            64,
            &self.txram[0],
            0x6000,
            tx_sx,
            tx_sy,
            flip,
            4,
            &mut self.tmp_tile,
            &mut self.tmp_pri,
        );

        let reverse_order = (self.sprite_ctrl[0x10 / 4] & 0x8000) == 0;
        render_ms32_sprites(&self.spr_tex, &self.objram[0], reverse_order, &mut self.tmp_spr);

        let pal = &self.pal_rgba0;
        let pixels = fb.rgba_mut().as_chunks_mut::<4>().0;
        for (i, dst) in pixels.iter_mut().enumerate() {
            let tile_idx = usize::from(self.tmp_tile[i]) & 0x7FFF;
            let tpri = self.tmp_pri[i];
            let spr_raw = self.tmp_spr[i];
            if (spr_raw & 0xFF) == 0 {
                *dst = pal[tile_idx];
                continue;
            }
            let spri = spr_raw >> 12;
            let hidden = match spri {
                0 => false,
                1..=13 => (tpri & 4) != 0,
                14 => (tpri & (2 | 4)) != 0,
                _ => tpri != 0,
            };
            *dst = if hidden { pal[tile_idx] } else { pal[usize::from(spr_raw & 0x0FFF)] };
        }
    }
}

struct BnStarsV70Bus<'a>(&'a mut BnStarsState);

impl BnStarsV70Bus<'_> {
    fn read_word32(&mut self, addr: u32) -> u32 {
        let a = addr & !3;
        if !(0x0020_0000..0xFFE0_0000).contains(&a) {
            let r = (a & 0x1F_FFFF) as usize;
            if r + 3 < self.0.main_rom.len() {
                return u32::from_le_bytes([
                    self.0.main_rom[r],
                    self.0.main_rom[r + 1],
                    self.0.main_rom[r + 2],
                    self.0.main_rom[r + 3],
                ]);
            }
            return 0xFFFF_FFFF;
        }
        if (0xFEE0_0000..=0xFEE1_FFFF).contains(&a) {
            let r = (a - 0xFEE0_0000) as usize;
            return u32::from_le_bytes([
                self.0.work_ram[r],
                self.0.work_ram[r + 1],
                self.0.work_ram[r + 2],
                self.0.work_ram[r + 3],
            ]);
        }
        match a {
            0xFCC0_0004 => self.0.read_player(0),
            0xFCC0_0008 => self.0.read_player(1),
            0xFCC0_0010 => self.0.read_dsw(),
            0xFCE0_0200..=0xFCE0_027F => self.0.sprite_ctrl[((a - 0xFCE0_0200) >> 2) as usize],
            0xFD00_0000 => {
                self.0.sysctrl.raise_irq(1, false);
                0xFFFF_FF00 | u32::from(self.0.to_main ^ 0xFF)
            }
            0xFD04_0000..=0xFD04_7FFF => {
                let r = (a - 0xFD04_0000) as usize;
                u32::from_le_bytes([
                    self.0.priram[0][r],
                    self.0.priram[0][r + 1],
                    self.0.priram[0][r + 2],
                    self.0.priram[0][r + 3],
                ])
            }
            0xFD08_0000..=0xFD08_7FFF => {
                let r = (a - 0xFD08_0000) as usize;
                u32::from_le_bytes([
                    self.0.priram[1][r],
                    self.0.priram[1][r + 1],
                    self.0.priram[1][r + 2],
                    self.0.priram[1][r + 3],
                ])
            }
            0xFD20_0000..=0xFD23_FFFF => {
                u32::from(self.0.palram[1][((a - 0xFD20_0000) >> 2) as usize])
            }
            0xFD40_0000..=0xFD43_FFFF => {
                u32::from(self.0.palram[0][((a - 0xFD40_0000) >> 2) as usize])
            }
            0xFE00_0000..=0xFE01_FFFF => {
                u32::from(self.0.rozram[1][((a - 0xFE00_0000) >> 2) as usize])
            }
            0xFE40_0000..=0xFE41_FFFF => {
                u32::from(self.0.rozram[0][((a - 0xFE40_0000) >> 2) as usize])
            }
            0xFE80_0000..=0xFE81_FFFF => {
                u32::from(self.0.objram[0][((a - 0xFE80_0000) >> 2) as usize])
            }
            0xFE82_0000..=0xFE83_FFFF => {
                u32::from(self.0.objram[1][((a - 0xFE82_0000) >> 2) as usize])
            }
            0xFEA0_0000..=0xFEA0_7FFF => {
                u32::from(self.0.txram[1][((a - 0xFEA0_0000) >> 2) as usize])
            }
            0xFEA0_8000..=0xFEA0_FFFF => {
                u32::from(self.0.bgram[1][((a - 0xFEA0_8000) >> 2) as usize])
            }
            0xFEC0_0000..=0xFEC0_7FFF => {
                u32::from(self.0.txram[0][((a - 0xFEC0_0000) >> 2) as usize])
            }
            0xFEC0_8000..=0xFEC0_FFFF => {
                u32::from(self.0.bgram[0][((a - 0xFEC0_8000) >> 2) as usize])
            }
            _ => 0xFFFF_FFFF,
        }
    }

    fn write_word32(&mut self, addr: u32, val: u32, mask: u32) {
        let a = addr & !3;
        if (0xFEE0_0000..=0xFEE1_FFFF).contains(&a) {
            let r = (a - 0xFEE0_0000) as usize;
            let cur = u32::from_le_bytes([
                self.0.work_ram[r],
                self.0.work_ram[r + 1],
                self.0.work_ram[r + 2],
                self.0.work_ram[r + 3],
            ]);
            let next = (cur & !mask) | (val & mask);
            self.0.work_ram[r..r + 4].copy_from_slice(&next.to_le_bytes());
            return;
        }
        let m16 = mask as u16;
        match a {
            0xFC80_0000 => {
                let len = usize::from(self.0.sound_q_len);
                if len < self.0.sound_queue.len() {
                    let idx = (usize::from(self.0.sound_q_head) + len) % self.0.sound_queue.len();
                    self.0.sound_queue[idx] = val as u8;
                    self.0.sound_q_len += 1;
                } else {
                    self.0.sound_latch = val as u8;
                    self.0.z80_nmi_pending = true;
                }
            }
            0xFCE0_0000..=0xFCE0_005F => {
                let reg = ((a - 0xFCE0_0000) >> 1) as u8;
                let mut reset_z80 = false;
                let mut to_main = self.0.to_main;
                self.0.sysctrl.write_reg(reg, val as u16, &mut reset_z80, &mut to_main);
                self.0.to_main = to_main;
                if reset_z80 {
                    self.0.z80_reset_req = true;
                }
            }
            0xFCE0_0200..=0xFCE0_027F => {
                let i = ((a - 0xFCE0_0200) >> 2) as usize;
                self.0.sprite_ctrl[i] = (self.0.sprite_ctrl[i] & !mask) | (val & mask);
            }
            0xFCE0_0400..=0xFCE0_045F => {
                let i = ((a - 0xFCE0_0400) >> 2) as usize;
                self.0.roz_ctrl[0][i] = (self.0.roz_ctrl[0][i] & !mask) | (val & mask);
            }
            0xFCE0_0700..=0xFCE0_075F => {
                let i = ((a - 0xFCE0_0700) >> 2) as usize;
                self.0.roz_ctrl[1][i] = (self.0.roz_ctrl[1][i] & !mask) | (val & mask);
            }
            0xFCE0_0A00..=0xFCE0_0A17 => {
                let i = ((a - 0xFCE0_0A00) >> 2) as usize;
                self.0.tx_ctrl[0][i] = (self.0.tx_ctrl[0][i] & !mask) | (val & mask);
            }
            0xFCE0_0A20..=0xFCE0_0A37 => {
                let i = ((a - 0xFCE0_0A20) >> 2) as usize;
                self.0.bg_ctrl[0][i] = (self.0.bg_ctrl[0][i] & !mask) | (val & mask);
            }
            0xFCE0_0C00..=0xFCE0_0C17 => {
                let i = ((a - 0xFCE0_0C00) >> 2) as usize;
                self.0.tx_ctrl[1][i] = (self.0.tx_ctrl[1][i] & !mask) | (val & mask);
            }
            0xFCE0_0C20..=0xFCE0_0C37 => {
                let i = ((a - 0xFCE0_0C20) >> 2) as usize;
                self.0.bg_ctrl[1][i] = (self.0.bg_ctrl[1][i] & !mask) | (val & mask);
            }
            0xFCE0_0E00 => self.0.mahjong_select = val,
            0xFD04_0000..=0xFD04_7FFF => {
                let r = (a - 0xFD04_0000) as usize;
                let cur = u32::from_le_bytes([
                    self.0.priram[0][r],
                    self.0.priram[0][r + 1],
                    self.0.priram[0][r + 2],
                    self.0.priram[0][r + 3],
                ]);
                let next = (cur & !mask) | (val & mask);
                self.0.priram[0][r..r + 4].copy_from_slice(&next.to_le_bytes());
            }
            0xFD08_0000..=0xFD08_7FFF => {
                let r = (a - 0xFD08_0000) as usize;
                let cur = u32::from_le_bytes([
                    self.0.priram[1][r],
                    self.0.priram[1][r + 1],
                    self.0.priram[1][r + 2],
                    self.0.priram[1][r + 3],
                ]);
                let next = (cur & !mask) | (val & mask);
                self.0.priram[1][r..r + 4].copy_from_slice(&next.to_le_bytes());
            }
            0xFD20_0000..=0xFD23_FFFF if m16 != 0 => {
                let i = ((a - 0xFD20_0000) >> 2) as usize;
                self.0.palram[1][i] = (self.0.palram[1][i] & !m16) | ((val as u16) & m16);
            }
            0xFD40_0000..=0xFD43_FFFF if m16 != 0 => {
                let i = ((a - 0xFD40_0000) >> 2) as usize;
                self.0.palram[0][i] = (self.0.palram[0][i] & !m16) | ((val as u16) & m16);
                self.0.pal_dirty = true;
            }
            0xFE00_0000..=0xFE01_FFFF if m16 != 0 => {
                let i = ((a - 0xFE00_0000) >> 2) as usize;
                self.0.rozram[1][i] = (self.0.rozram[1][i] & !m16) | ((val as u16) & m16);
            }
            0xFE40_0000..=0xFE41_FFFF if m16 != 0 => {
                let i = ((a - 0xFE40_0000) >> 2) as usize;
                self.0.rozram[0][i] = (self.0.rozram[0][i] & !m16) | ((val as u16) & m16);
            }
            0xFE80_0000..=0xFE81_FFFF if m16 != 0 => {
                let i = ((a - 0xFE80_0000) >> 2) as usize;
                self.0.objram[0][i] = (self.0.objram[0][i] & !m16) | ((val as u16) & m16);
            }
            0xFE82_0000..=0xFE83_FFFF if m16 != 0 => {
                let i = ((a - 0xFE82_0000) >> 2) as usize;
                self.0.objram[1][i] = (self.0.objram[1][i] & !m16) | ((val as u16) & m16);
            }
            0xFEA0_0000..=0xFEA0_7FFF if m16 != 0 => {
                let i = ((a - 0xFEA0_0000) >> 2) as usize;
                self.0.txram[1][i] = (self.0.txram[1][i] & !m16) | ((val as u16) & m16);
            }
            0xFEA0_8000..=0xFEA0_FFFF if m16 != 0 => {
                let i = ((a - 0xFEA0_8000) >> 2) as usize;
                self.0.bgram[1][i] = (self.0.bgram[1][i] & !m16) | ((val as u16) & m16);
            }
            0xFEC0_0000..=0xFEC0_7FFF if m16 != 0 => {
                let i = ((a - 0xFEC0_0000) >> 2) as usize;
                self.0.txram[0][i] = (self.0.txram[0][i] & !m16) | ((val as u16) & m16);
            }
            0xFEC0_8000..=0xFEC0_FFFF if m16 != 0 => {
                let i = ((a - 0xFEC0_8000) >> 2) as usize;
                self.0.bgram[0][i] = (self.0.bgram[0][i] & !m16) | ((val as u16) & m16);
            }
            _ => {}
        }
    }
}

impl V60Bus for BnStarsV70Bus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let w = self.read_word32(addr);
        ((w >> ((addr & 3) * 8)) & 0xFF) as u8
    }

    fn read_u16(&mut self, addr: u32) -> u16 {
        if (addr & 3) <= 2 {
            let w = self.read_word32(addr);
            ((w >> ((addr & 3) * 8)) & 0xFFFF) as u16
        } else {
            u16::from_le_bytes([self.read_u8(addr), self.read_u8(addr.wrapping_add(1))])
        }
    }

    fn read_u32(&mut self, addr: u32) -> u32 {
        if (addr & 3) == 0 {
            self.read_word32(addr)
        } else {
            let lo = self.read_u16(addr);
            let hi = self.read_u16(addr.wrapping_add(2));
            u32::from(lo) | (u32::from(hi) << 16)
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let shift = (addr & 3) * 8;
        self.write_word32(addr, u32::from(val) << shift, 0xFFu32 << shift);
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        if (addr & 3) <= 2 {
            let shift = (addr & 3) * 8;
            self.write_word32(addr, u32::from(val) << shift, 0xFFFFu32 << shift);
        } else {
            let [lo, hi] = val.to_le_bytes();
            self.write_u8(addr, lo);
            self.write_u8(addr.wrapping_add(1), hi);
        }
    }

    fn write_u32(&mut self, addr: u32, val: u32) {
        if (addr & 3) == 0 {
            self.write_word32(addr, val, 0xFFFF_FFFF);
        } else {
            self.write_u16(addr, val as u16);
            self.write_u16(addr.wrapping_add(2), (val >> 16) as u16);
        }
    }

    fn irq_pending(&mut self) -> bool {
        self.0.sysctrl.irqreq != 0
    }

    fn acknowledge_irq(&mut self) -> u8 {
        // V70 external maskable interrupt vectors map into SBT entries 0x40..=0xFF.
        0x40 + self.0.sysctrl.highest_irq()
    }
}

struct BnStarsZ80Bus<'a>(&'a mut BnStarsState);

impl Z80Bus for BnStarsZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3EFF => self.0.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x3F00..=0x3F0F => self.0.ymf[1].read((addr & 0x0F) as u8, &self.0.ymf_rom[1]),
            0x3F10 => self.0.sound_latch ^ 0xFF,
            0x3F20..=0x3F2F => self.0.ymf[0].read((addr & 0x0F) as u8, &self.0.ymf_rom[0]),
            0x4000..=0x7FFF => self.0.z80_ram[usize::from(addr - 0x4000)],
            0x8000..=0xBFFF => {
                let off = 0x4000
                    + usize::from(self.0.z80_banks[0] & 0x0F) * 0x4000
                    + usize::from(addr - 0x8000);
                if self.0.audio_rom.is_empty() {
                    0xFF
                } else {
                    self.0.audio_rom[off % self.0.audio_rom.len()]
                }
            }
            0xC000..=0xFFFF => {
                let off = 0x4000
                    + usize::from(self.0.z80_banks[1] & 0x0F) * 0x4000
                    + usize::from(addr - 0xC000);
                if self.0.audio_rom.is_empty() {
                    0xFF
                } else {
                    self.0.audio_rom[off % self.0.audio_rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x3F00..=0x3F0F => self.0.ymf[1].write((addr & 0x0F) as u8, val),
            0x3F10 => {
                self.0.to_main = val;
                self.0.sysctrl.raise_irq(1, true);
            }
            0x3F20..=0x3F2F => self.0.ymf[0].write((addr & 0x0F) as u8, val),
            0x3F80 => {
                self.0.z80_banks[0] = val & 0x0F;
                self.0.z80_banks[1] = (val >> 4) & 0x0F;
            }
            0x4000..=0x7FFF => self.0.z80_ram[usize::from(addr - 0x4000)] = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

/// Jaleco Vs. Janshi Brandnew Stars dual-screen arcade driver.
pub struct BnStarsDriver {
    main_cpu: V60,
    sound_cpu: Z80Cpu,
    z80_cycle_rem: u64,
    state: BnStarsState,
    fb: Framebuffer,
    mixer: AudioMixer,
}

/// Constructs a [`BnStarsDriver`] for Vs. Janshi Brandnew Stars (`bnstars1`).
///
/// # Errors
/// Returns an error if the ROM set has no `"maincpu"` region.
pub fn create_bnstars(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    if rom_set.region("maincpu").is_none() {
        return Err(format!("'{}' missing 'maincpu' region", rom_set.desc.shortname));
    }
    Ok(Box::new(BnStarsDriver {
        main_cpu: V60::with_model(V60Model::V70),
        sound_cpu: z80::power_on(),
        z80_cycle_rem: 0,
        state: BnStarsState::new(rom_set, config),
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    }))
}

impl ArcadeDriver for BnStarsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        "NEC V70 (20 MHz) + Z80 (8 MHz) + Dual YMF271 (OPX) + Dual MS32 Video".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.ymf_stereo_buf.clear();

        let (start, end) =
            frame::bounds_rate(self.main_cpu.cycles(), V70_CLOCK_HZ, DOT_CLOCK_HZ, HTOTAL * VTOTAL);
        if start >= 0 {
            self.state.sysctrl.trigger_vblank(self.state.frame_count);
        }

        while self.main_cpu.cycles() < end {
            let target = (self.main_cpu.cycles() + V70_CYCLES_PER_SLICE).min(end);
            let before = self.main_cpu.cycles();
            {
                let mut bus = BnStarsV70Bus(&mut self.state);
                let budget = (target - before) as u32;
                self.main_cpu.run(&mut bus, budget);
            }
            let ran = self.main_cpu.cycles() - before;
            self.state.sysctrl.advance_timer(ran);

            if self.state.z80_reset_req {
                self.state.z80_reset_req = false;
                self.sound_cpu = z80::power_on();
            }

            let z_num = ran * Z80_CLOCK_HZ + self.z80_cycle_rem;
            let z_budget = z_num / V70_CLOCK_HZ;
            self.z80_cycle_rem = z_num % V70_CLOCK_HZ;
            if z_budget > 0 {
                let z_target = self.sound_cpu.cycles() + z_budget;
                while self.sound_cpu.cycles() < z_target {
                    if self.state.sound_nmi_cooldown == 0 && self.state.sound_q_len > 0 {
                        let head = usize::from(self.state.sound_q_head);
                        self.state.sound_latch = self.state.sound_queue[head];
                        self.state.sound_q_head = ((head + 1) % self.state.sound_queue.len()) as u8;
                        self.state.sound_q_len -= 1;
                        self.state.sound_nmi_cooldown = 320;
                        self.sound_cpu.nmi();
                    } else if self.state.z80_nmi_pending {
                        self.state.z80_nmi_pending = false;
                        self.sound_cpu.nmi();
                    }
                    let z_before = self.sound_cpu.cycles();
                    {
                        let mut sbus = BnStarsZ80Bus(&mut self.state);
                        self.sound_cpu.step(&mut sbus);
                    }
                    let z_ran = (self.sound_cpu.cycles() - z_before) as u32;
                    self.state.sound_nmi_cooldown =
                        self.state.sound_nmi_cooldown.saturating_sub(z_ran);
                }
            }

            self.state.advance_audio_v70_cycles(ran);
        }

        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio && !self.state.ymf_stereo_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.state.ymf_stereo_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.state.frame_count = self.state.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sound_cpu = z80::power_on();
        self.z80_cycle_rem = 0;
        self.state.reset();
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG_BNST, STATE_VERSION, |io, _v| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.z80_cycle_rem.state(io);
            self.state.work_ram.state(io);
            for c in 0..2 {
                self.state.priram[c].state(io);
                self.state.palram[c].state(io);
                self.state.rozram[c].state(io);
                self.state.objram[c].state(io);
                self.state.txram[c].state(io);
                self.state.bgram[c].state(io);
                self.state.roz_ctrl[c].state(io);
                self.state.tx_ctrl[c].state(io);
                self.state.bg_ctrl[c].state(io);
                self.state.ymf[c].state(io);
            }
            self.state.sysctrl.state(io);
            self.state.sprite_ctrl.state(io);
            self.state.mahjong_select.state(io);
            self.state.z80_ram.state(io);
            self.state.z80_banks.state(io);
            self.state.sound_latch.state(io);
            self.state.sound_queue.state(io);
            self.state.sound_q_head.state(io);
            self.state.sound_q_len.state(io);
            self.state.sound_nmi_cooldown.state(io);
            self.state.to_main.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.z80_reset_req.state(io);
            self.state.ymf_cycle_rem.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.state.pal_dirty = true;
        }
    }
}

/// The DIP switches' factory settings of a game family (its parent set), as MAME 0.289
/// `jaleco/ms32.cpp`'s input ports give them; SW3:1 is English rather than Japanese on the
/// games that have a language switch.
const fn ms32_default_dsw(parent: &str) -> u32 {
    match parent.as_bytes() {
        b"p47aces" | b"tetrisp" | b"gratia" | b"gametngk" => 0xFF7F_FFFF,
        b"desertwr" => 0xFF6F_FFFF,
        b"wpksocv2" => 0xFF1F_FFFF,
        b"bbbxing" => 0xFFFF_FFFD,
        _ => 0xFFFF_FFFF,
    }
}

#[cfg(test)]
mod dsw_tests {
    use super::ms32_default_dsw;

    #[test]
    fn games_with_a_language_switch_start_in_english() {
        for game in ["p47aces", "tetrisp", "gratia", "gametngk", "desertwr", "wpksocv2"] {
            assert_eq!(ms32_default_dsw(game) & 0x0080_0000, 0, "{game}: SW3:1 English");
        }
        assert_eq!(ms32_default_dsw("hayaosi2"), 0xFFFF_FFFF);
    }
}
