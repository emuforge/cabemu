//! Taito The NewZealand Story / SETA X1-001 arcade board driver (`tnzs`).
//!
//! Supports the complete Taito/SETA X1-001 2-Z80 and 3-Z80 hardware family:
//! - Early PROM-palette + i8742 MCU boards: `plumppop` (with uPD4701A spinner),
//!   `extrmatn`, `drtoppel`, `chukataija`.
//! - Early PROM-palette + simulated MCU + uPD4701A spinner board: `arknoid2`.
//! - RAM-palette + i8742 MCU boards: `chukatai`, `tnzso` / `tnzsjo` / `tnzsuo` /
//!   `tnzsoa` / `tnzsop`.
//! - Later 3-Z80 MCU-less boards: `tnzs` / `tnzsj` (YM2203 audio Z80),
//!   `kabukiz` (YM2203 + banked audio Z80 + R2R DAC), `kageki` (YM2203 +
//!   sample Z80 + R2R DAC).
//! - MCU-less 2-Z80 boards: `insectx` (interleaved 16x16 GFX layout) and
//!   `jpopnics` (YM2151 + 1024-entry GBRx444 palette RAM + uPD4701A).
//!
//! Hardware details verified against audited MAME `mame0289` (`BSD-3-Clause`)
//! sources (`src/mame/taito/tnzs.cpp`, `src/mame/taito/tnzs_video.cpp`,
//! `src/devices/video/x1_001.cpp`, `src/devices/cpu/mcs48/mcs48.cpp`,
//! `src/devices/machine/upd4701.cpp`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DAC, DOUBLE, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, rgb555_to_rgba};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Taito TNZS / SETA X1-001 hardware.
pub const DRIVER_ID: &str = "tnzs";

/// Native unrotated visible screen width in pixels (32 tiles x 8 px).
const SCREEN_W: u32 = 256;
/// Native unrotated visible screen height in pixels (28 visible tiles x 8 px, y = 16..240).
const SCREEN_H: u32 = 224;
/// Total raster lines per frame (32 tiles x 8 px).
const TOTAL_LINES: u32 = 256;
/// First visible scanline (`2 * 8`).
const VIS_Y_START: i32 = 16;

/// Main and sub Z80 clock (`12 MHz / 2`).
const Z80_CLOCK_HZ: f64 = 6_000_000.0;
/// Sample Z80 clock on `kageki` and sound chip clock (`12 MHz / 4`).
const SOUND_CLOCK_HZ: f64 = 3_000_000.0;
/// Intel 8742 (UPI-41A) machine cycle clock (`6 MHz / 15 = 400 kHz`).
const I8742_MCYCLE_HZ: f64 = 400_000.0;

/// Hardware PCB family variant within the `tnzs` driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TnzsVariant {
    /// Plump Pop: PROM palette + i8742 MCU + uPD4701A spinner + YM2203.
    PlumpPop,
    /// Jumping Pop (Nics): 1024-entry GBRx444 RAM palette + YM2151 + uPD4701A.
    JpopNics,
    /// Extermination / Dr. Toppel / Chuka Taisen (P0-025-A): PROM palette + i8742 MCU + YM2203.
    Extrmatn,
    /// Arkanoid Revenge of DOH: PROM palette + simulated MCU + uPD4701A spinner + YM2203.
    Arknoid2,
    /// Chuka Taisen (P0-028-A) / old TNZS (P0-041A): main RAM palette + i8742 MCU + YM2203.
    TnzsMcu,
    /// New TNZS (P0-043A): 3-Z80, sub RAM palette at `$F000`, YM2203 on audio Z80.
    TnzsB,
    /// Kabuki-Z (P0-043A): 3-Z80, sub RAM palette at `$F800`, YM2203 + banked audio Z80 + DAC.
    KabukiZ,
    /// Kageki (P0-038A): 3-Z80, main RAM palette, YM2203 on sub, sample Z80 + DAC.
    Kageki,
    /// Insector X (P0-056A): 2-Z80, main RAM palette, custom 16x16 GFX layout, YM2203.
    InsectX,
}

impl TnzsVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "plumppop" => Self::PlumpPop,
            "jpopnics" => Self::JpopNics,
            "extrmatn" | "extrmatnu" | "extrmatnur" | "extrmatnj" | "drtoppel" | "drtoppelu"
            | "drtoppelj" | "chukataija" => Self::Extrmatn,
            "arknoid2" | "arknoid2u" | "arknoid2j" | "arknoid2b" => Self::Arknoid2,
            "chukatai" | "chukataiu" | "chukataij" | "tnzso" | "tnzsjo" | "tnzsuo" | "tnzsoa"
            | "tnzsop" => Self::TnzsMcu,
            "tnzs" | "tnzsj" => Self::TnzsB,
            "kabukiz" | "kabukizj" => Self::KabukiZ,
            "kageki" | "kagekiu" | "kagekij" | "kagekih" => Self::Kageki,
            "insectx" | "insectxj" | "insectxbl" => Self::InsectX,
            _ => Self::TnzsB,
        }
    }

    const fn uses_i8742(self) -> bool {
        matches!(self, Self::PlumpPop | Self::Extrmatn | Self::TnzsMcu)
    }

    const fn uses_prom_palette(self) -> bool {
        matches!(self, Self::PlumpPop | Self::Extrmatn | Self::Arknoid2)
    }

    const fn main_has_palette_ram(self) -> bool {
        matches!(self, Self::TnzsMcu | Self::Kageki | Self::InsectX | Self::JpopNics)
    }

    const fn has_audio_cpu(self) -> bool {
        matches!(self, Self::TnzsB | Self::KabukiZ)
    }

    const fn has_sample_cpu(self) -> bool {
        matches!(self, Self::Kageki)
    }

    const fn uses_ym2151(self) -> bool {
        matches!(self, Self::JpopNics)
    }

    const fn uses_upd4701(self) -> bool {
        matches!(self, Self::PlumpPop | Self::Arknoid2 | Self::JpopNics)
    }

    const fn uses_dac(self) -> bool {
        matches!(self, Self::KabukiZ | Self::Kageki)
    }

    const fn refresh_hz(self) -> f64 {
        match self {
            Self::TnzsMcu | Self::TnzsB | Self::KabukiZ => 59.15,
            _ => 60.0,
        }
    }
}

/// Decodes a 16-bit big-endian `GBRx_444` word (used by `jpopnics`) to RGBA8888.
#[inline]
const fn decode_gbrx444(raw: u16) -> [u8; 4] {
    let g4 = ((raw >> 12) & 0x0F) as u8;
    let b4 = ((raw >> 8) & 0x0F) as u8;
    let r4 = ((raw >> 4) & 0x0F) as u8;
    [(r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4, 0xFF]
}

/// Reconstructs the 1 MiB `gfx1` region for `jpopnics` from its 512 KiB `gfx_raw` region.
fn reconstruct_jpopnics_gfx(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x100000];
    if raw.len() < 0x80000 {
        let copy = raw.len().min(out.len());
        out[..copy].copy_from_slice(&raw[..copy]);
        return out;
    }
    let mapping: [(usize, usize); 8] = [
        (0x00000, 0x00000),
        (0x10000, 0x20000),
        (0x20000, 0x40000),
        (0x30000, 0x60000),
        (0x40000, 0x80000),
        (0x50000, 0xA0000),
        (0x60000, 0xC0000),
        (0x70000, 0xE0000),
    ];
    for (src, dst) in mapping {
        out[dst..dst + 0x10000].copy_from_slice(&raw[src..src + 0x10000]);
    }
    out
}

/// Pre-decodes standard `tnzs_charlayout` 16x16 4bpp planar tiles (`256` bytes/tile).
fn decode_tnzs_tiles(raw: &[u8]) -> Vec<u8> {
    let quarter = raw.len() / 4;
    let num_tiles = quarter / 32;
    let mut out = vec![0u8; num_tiles * 256];
    let p0_base = 0;
    let p1_base = quarter;
    let p2_base = quarter * 2;
    let p3_base = quarter * 3;

    for t in 0..num_tiles {
        let toff = t * 32;
        let dst = &mut out[t * 256..(t + 1) * 256];
        for y in 0..16 {
            let row_byte = if y < 8 { y } else { 16 + (y - 8) };
            for half in 0..2 {
                let off = toff + row_byte + half * 8;
                let b0 = raw[p0_base + off];
                let b1 = raw[p1_base + off];
                let b2 = raw[p2_base + off];
                let b3 = raw[p3_base + off];
                let row_dst = y * 16 + half * 8;
                for x in 0..8 {
                    let shift = 7 - x;
                    let pen = (((b3 >> shift) & 1) << 3)
                        | (((b2 >> shift) & 1) << 2)
                        | (((b1 >> shift) & 1) << 1)
                        | ((b0 >> shift) & 1);
                    dst[row_dst + x] = pen;
                }
            }
        }
    }
    out
}

/// Pre-decodes `insectx_charlayout` 16x16 4bpp tiles (`8192` tiles across `1 MiB`).
fn decode_insectx_tiles(raw: &[u8]) -> Vec<u8> {
    let half = raw.len() / 2;
    let num_tiles = (half / 64).min(8192);
    let mut out = vec![0u8; num_tiles * 256];

    for t in 0..num_tiles {
        let toff = t * 64;
        let dst = &mut out[t * 256..(t + 1) * 256];
        for y in 0..16 {
            let row_byte = if y < 8 { y * 2 } else { (16 + (y - 8)) * 2 };
            for col_half in 0..2 {
                let off = toff + row_byte + col_half * 16;
                let b_p2 = raw[off];
                let b_p3 = raw[off + 1];
                let b_p0 = raw[half + off];
                let b_p1 = raw[half + off + 1];
                let row_dst = y * 16 + col_half * 8;
                for x in 0..8 {
                    let shift = 7 - x;
                    let pen = (((b_p3 >> shift) & 1) << 3)
                        | (((b_p2 >> shift) & 1) << 2)
                        | (((b_p1 >> shift) & 1) << 1)
                        | ((b_p0 >> shift) & 1);
                    dst[row_dst + x] = pen;
                }
            }
        }
    }
    out
}

/// NEC uPD4701A 2-axis 12-bit incremental encoder counter (for `arknoid2`, `plumppop`, `jpopnics`).
#[derive(Clone, Debug, Default)]
struct Upd4701 {
    x: i32,
    y: i32,
    start_x: i32,
    start_y: i32,
    latch_x: u16,
    latch_y: u16,
    reset_x_pin: bool,
    reset_y_pin: bool,
    switches: u8,
}

impl Upd4701 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn set_reset_xy(&mut self, active: bool) {
        if active && !self.reset_x_pin {
            self.start_x = self.x;
        }
        if active && !self.reset_y_pin {
            self.start_y = self.y;
        }
        self.reset_x_pin = active;
        self.reset_y_pin = active;
    }

    fn add_xy(&mut self, dx: i32, dy: i32) {
        if !self.reset_x_pin {
            self.x = self.x.wrapping_add(dx);
        }
        if !self.reset_y_pin {
            self.y = self.y.wrapping_add(dy);
        }
    }

    fn set_switch(&mut self, mask: u8, active_high_pin_level: bool) {
        // Active-low switch inputs on uPD4701A: pin low sets bit in switches.
        if !active_high_pin_level {
            self.switches |= mask;
        } else {
            self.switches &= !mask;
        }
    }

    fn read_xy(&mut self, offset: u8) -> u8 {
        self.latch_x = (self.x.wrapping_sub(self.start_x) & 0x0FFF) as u16;
        self.latch_y = (self.y.wrapping_sub(self.start_y) & 0x0FFF) as u16;
        let sw = if self.switches != 0 { self.switches | 0x08 } else { 0 };
        let val =
            if (offset & 2) != 0 { self.latch_y } else { self.latch_x } | (u16::from(sw) << 12);
        if (offset & 1) != 0 { (val >> 8) as u8 } else { (val & 0xFF) as u8 }
    }
}

impl Stateful for Upd4701 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"4701", 1, |io, _| {
            self.x.state(io);
            self.y.state(io);
            self.start_x.state(io);
            self.start_y.state(io);
            self.latch_x.state(io);
            self.latch_y.state(io);
            self.reset_x_pin.state(io);
            self.reset_y_pin.state(io);
            self.switches.state(io);
        });
    }
}

/// SETA X1-001 / X1-002 sprite and column-scroll tilemap ASIC.
#[derive(Clone)]
struct X1001 {
    spriteylow: [u8; 0x300],
    spritecode: Vec<u16>, // 0x2000 entries
    spritectrl: [u8; 4],
    bgflag: u8,
}

impl X1001 {
    fn new() -> Self {
        let mut s = Self {
            spriteylow: [0xFF; 0x300],
            spritecode: vec![0xFFFF; 0x2000],
            spritectrl: [0xFF; 4],
            bgflag: 0,
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.spriteylow.fill(0xFF);
        self.spritecode.fill(0xFFFF);
        self.spritectrl = [0xFF; 4];
        self.bgflag = 0;
    }

    #[inline]
    fn spritecodelow_r(&self, off: usize) -> u8 {
        (self.spritecode[off & 0x0FFF] & 0xFF) as u8
    }

    #[inline]
    fn spritecodelow_w(&mut self, off: usize, data: u8) {
        let idx = off & 0x0FFF;
        self.spritecode[idx] = (self.spritecode[idx] & 0xFF00) | u16::from(data);
    }

    #[inline]
    fn spritecodehigh_r(&self, off: usize) -> u8 {
        (self.spritecode[off & 0x0FFF] >> 8) as u8
    }

    #[inline]
    fn spritecodehigh_w(&mut self, off: usize, data: u8) {
        let idx = off & 0x0FFF;
        self.spritecode[idx] = (self.spritecode[idx] & 0x00FF) | (u16::from(data) << 8);
    }

    #[inline]
    fn spriteylow_r(&self, off: usize) -> u8 {
        self.spriteylow[off % 0x300]
    }

    #[inline]
    fn spriteylow_w(&mut self, off: usize, data: u8) {
        self.spriteylow[off % 0x300] = data;
    }

    #[inline]
    fn spritectrl_w(&mut self, off: usize, data: u8) {
        self.spritectrl[off & 3] = data;
    }

    #[inline]
    fn spritebgflag_w(&mut self, data: u8) {
        self.bgflag = data;
    }

    fn tnzs_eof(&mut self) {
        let ctrl2 = self.spritectrl[1];
        if (ctrl2 & 0x20) == 0 {
            if (ctrl2 & 0x40) != 0 {
                for i in 0..0x400 {
                    self.spritecode[i] = self.spritecode[0x800 + i];
                }
            } else {
                for i in 0..0x400 {
                    self.spritecode[0x800 + i] = self.spritecode[i];
                }
            }
            // Copy floating tilemap backwards (fixes kabukiz).
            for i in 0..0x400 {
                self.spritecode[0x400 + i] = self.spritecode[0xC00 + i];
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tile_wrapped(
        tiles: &[u8],
        num_tiles: usize,
        palette: &[[u8; 4]],
        code: usize,
        color: usize,
        flipx: bool,
        flipy: bool,
        raw_x: i32,
        raw_y: i32,
        opaque: bool,
        rgba: &mut [u8],
    ) {
        if num_tiles == 0 || palette.is_empty() {
            return;
        }
        let tile_off = (code % num_tiles) * 256;
        let pal_base = (color * 16) % palette.len();
        let x0 = raw_x & 0x1FF;
        let y0 = raw_y & 0xFF;

        for &bx in &[x0, x0 - 512] {
            if bx + 16 <= 0 || bx >= SCREEN_W as i32 {
                continue;
            }
            for &by in &[y0, y0 - 256] {
                if by + 16 <= VIS_Y_START || by >= VIS_Y_START + SCREEN_H as i32 {
                    continue;
                }
                for py in 0..16i32 {
                    let fb_y = by + py - VIS_Y_START;
                    if fb_y < 0 || fb_y >= SCREEN_H as i32 {
                        continue;
                    }
                    let src_y = if flipy { 15 - py } else { py } as usize;
                    let tile_row = tile_off + src_y * 16;
                    let dst_row = (fb_y as usize) * (SCREEN_W as usize);
                    for px in 0..16i32 {
                        let fb_x = bx + px;
                        if fb_x < 0 || fb_x >= SCREEN_W as i32 {
                            continue;
                        }
                        let src_x = if flipx { 15 - px } else { px } as usize;
                        let pen = tiles[tile_row + src_x];
                        if opaque || pen != 0 {
                            let p = (dst_row + fb_x as usize) * 4;
                            rgba[p..p + 4].copy_from_slice(&palette[pal_base | usize::from(pen)]);
                        }
                    }
                }
            }
        }
    }

    fn draw_screen(
        &self,
        tiles: &[u8],
        num_tiles: usize,
        palette: &[[u8; 4]],
        fb: &mut Framebuffer,
    ) {
        let rgba = fb.rgba_mut();
        let bg_pen = palette.get(0x1F0).copied().unwrap_or([0, 0, 0, 0xFF]);
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = bg_pen;
        }

        let bank_size = 0x800usize;
        let total_colors = (palette.len() / 16).max(1);
        let ctrl = self.spritectrl[0];
        let ctrl2 = self.spritectrl[1];
        let flip = (ctrl & 0x40) != 0;
        let bank = if ((ctrl2 ^ (!ctrl2 << 1)) & 0x40) != 0 { bank_size } else { 0 };

        // 1. Background column-scrolled tilemap.
        let mut numcol = usize::from(ctrl2 & 0x0F);
        if numcol == 1 {
            numcol = 16;
        }
        let startcol = usize::from(ctrl & 0x03) << 2;
        let bg_yoffs: i32 = if flip { 1 } else { -1 };
        let bg_opaque = (self.bgflag & 0x80) != 0;
        let upper = u32::from(self.spritectrl[2]) | (u32::from(self.spritectrl[3]) << 8);
        let scrollram = &self.spriteylow[0x200..0x300];

        for col in 0..numcol {
            let scrollx = i32::from(scrollram[col * 0x10 + 4]);
            let scrolly = i32::from(scrollram[col * 0x10]);
            for offs in 0..0x20usize {
                let i = ((col + startcol) & 0x0F) * 32 + offs;
                let code_w = self.spritecode[i + 0x400 + bank];
                let color_w = self.spritecode[i + 0x600 + bank];
                let mut flipx = (code_w & 0x8000) != 0;
                let mut flipy = (code_w & 0x4000) != 0;
                let mut sx = scrollx + ((offs & 1) as i32) * 16;
                let mut sy = -(scrolly + bg_yoffs) + ((offs / 2) as i32) * 16;
                if (upper & (1u32 << col)) != 0 {
                    sx -= 256;
                }
                if flip {
                    sy = 0xF0 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                let color = usize::from(color_w >> 11) % total_colors;
                let code = usize::from(code_w & 0x3FFF);
                Self::draw_tile_wrapped(
                    tiles, num_tiles, palette, code, color, flipx, flipy, sx, sy, bg_opaque, rgba,
                );
            }
        }

        // 2. Foreground sprites (511 down to 0).
        let fg_yoffs: i32 = if flip { -0x12 } else { 0x0E };
        let max_y: i32 = 256;
        for i in (0..=0x1FFusize).rev() {
            let code_w = self.spritecode[bank + i];
            let x_w = self.spritecode[bank + 0x200 + i];
            let code = usize::from(code_w & 0x3FFF);
            let color = usize::from((x_w & 0xF800) >> 11) % total_colors;
            let sx = i32::from(x_w & 0x00FF) - i32::from(x_w & 0x0100);
            let mut sy = i32::from(self.spriteylow[i]);
            let mut flipx = (code_w & 0x8000) != 0;
            let mut flipy = (code_w & 0x4000) != 0;
            if flip {
                sy = max_y - sy + (256 - 240);
                flipx = !flipx;
                flipy = !flipy;
            }
            let draw_y = max_y - ((sy + fg_yoffs) & 0xFF);
            // Notice: draw_tile_wrapped masks raw_y & 0xFF; preserve draw_y and draw_y - 256
            // exactly as in x1_001.cpp (max_y - ((sy + yoffs) & 0xFF)).
            let x0 = sx & 0x1FF;
            let y0 = draw_y;
            if num_tiles == 0 || palette.is_empty() {
                continue;
            }
            let tile_off = (code % num_tiles) * 256;
            let pal_base = (color * 16) % palette.len();
            for &bx in &[x0, x0 - 512] {
                if bx + 16 <= 0 || bx >= SCREEN_W as i32 {
                    continue;
                }
                for &by in &[y0, y0 - 256] {
                    if by + 16 <= VIS_Y_START || by >= VIS_Y_START + SCREEN_H as i32 {
                        continue;
                    }
                    for py in 0..16i32 {
                        let fb_y = by + py - VIS_Y_START;
                        if fb_y < 0 || fb_y >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py } as usize;
                        let tile_row = tile_off + src_y * 16;
                        let dst_row = (fb_y as usize) * (SCREEN_W as usize);
                        for px in 0..16i32 {
                            let fb_x = bx + px;
                            if fb_x < 0 || fb_x >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = tiles[tile_row + src_x];
                            if pen != 0 {
                                let p = (dst_row + fb_x as usize) * 4;
                                rgba[p..p + 4]
                                    .copy_from_slice(&palette[pal_base | usize::from(pen)]);
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for X1001 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"X101", 1, |io, _| {
            io.bytes(&mut self.spriteylow);
            for w in &mut self.spritecode {
                w.state(io);
            }
            io.bytes(&mut self.spritectrl);
            self.bgflag.state(io);
        });
    }
}

/// Simulated M-Chip i8742 MCU for `arknoid2` (whose internal MCU ROM is undumped).
#[derive(Clone, Debug)]
struct Arknoid2McuSim {
    initializing: u8,
    coinage_init: u8,
    command: u8,
    readcredits: u8,
    reportcoin: u8,
    insertcoin: u8,
    coinage: [u8; 4],
    coins_a: u8,
    coins_b: u8,
    credits: u8,
}

impl Default for Arknoid2McuSim {
    fn default() -> Self {
        let mut s = Self {
            initializing: 3,
            coinage_init: 0,
            command: 0,
            readcredits: 0,
            reportcoin: 0,
            insertcoin: 0,
            coinage: [1; 4],
            coins_a: 0,
            coins_b: 0,
            credits: 0,
        };
        s.reset();
        s
    }
}

impl Arknoid2McuSim {
    fn reset(&mut self) {
        self.initializing = 3;
        self.coinage_init = 0;
        self.coinage = [1; 4];
        self.coins_a = 0;
        self.coins_b = 0;
        self.credits = 0;
        self.reportcoin = 0;
        self.command = 0;
        self.readcredits = 0;
        self.insertcoin = 0;
    }

    fn reset_mcu_only(&mut self) {
        self.initializing = 3;
        self.coinage_init = 0;
        self.coinage = [1; 4];
        self.coins_a = 0;
        self.coins_b = 0;
        self.credits = 0;
        self.reportcoin = 0;
        self.command = 0;
    }

    fn handle_coins(&mut self, coin: u8) {
        if (coin & 0x08) != 0 {
            self.reportcoin = coin;
        } else if coin != 0 && coin != self.insertcoin {
            if (coin & 0x01) != 0 {
                self.coins_a = self.coins_a.wrapping_add(1);
                if self.coins_a >= self.coinage[0].max(1) {
                    self.coins_a -= self.coinage[0].max(1);
                    self.credits = self.credits.saturating_add(self.coinage[1]).min(9);
                }
            }
            if (coin & 0x02) != 0 {
                self.coins_b = self.coins_b.wrapping_add(1);
                if self.coins_b >= self.coinage[2].max(1) {
                    self.coins_b -= self.coinage[2].max(1);
                    self.credits = self.credits.saturating_add(self.coinage[3]).min(9);
                }
            }
            if (coin & 0x04) != 0 {
                self.credits = self.credits.saturating_add(1);
            }
            self.reportcoin = coin;
        } else {
            self.reportcoin = 0;
        }
        self.insertcoin = coin;
    }

    fn read(&mut self, offset: u8, in0: u8) -> u8 {
        const STARTUP: [u8; 3] = [0x55, 0xAA, 0x5A];
        if (offset & 1) == 0 {
            if self.initializing > 0 {
                self.initializing -= 1;
                return STARTUP[usize::from(2 - self.initializing)];
            }
            match self.command {
                0x41 => self.credits,
                0xC1 => {
                    if self.readcredits == 0 {
                        self.readcredits = 1;
                        if (self.reportcoin & 0x08) != 0 {
                            self.initializing = 3;
                            0xEE
                        } else {
                            self.credits
                        }
                    } else {
                        in0
                    }
                }
                _ => 0xFF,
            }
        } else if (self.reportcoin & 0x08) != 0 {
            0xE1
        } else if (self.reportcoin & 0x01) != 0 {
            0x11
        } else if (self.reportcoin & 0x02) != 0 {
            0x21
        } else if (self.reportcoin & 0x04) != 0 {
            0x31
        } else {
            0x01
        }
    }

    fn write(&mut self, offset: u8, data: u8) {
        if (offset & 1) == 0 {
            if self.command == 0x41 {
                self.credits = self.credits.wrapping_add(data);
            }
        } else {
            if self.initializing > 0 {
                let idx = usize::from(self.coinage_init & 3);
                self.coinage[idx] = data;
                self.coinage_init = (self.coinage_init + 1) & 3;
            }
            if data == 0xC1 {
                self.readcredits = 0;
            }
            if data == 0x15 {
                self.credits = self.credits.saturating_sub(1);
            }
            self.command = data;
        }
    }
}

impl Stateful for Arknoid2McuSim {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"A2MC", 1, |io, _| {
            self.initializing.state(io);
            self.coinage_init.state(io);
            self.command.state(io);
            self.readcredits.state(io);
            self.reportcoin.state(io);
            self.insertcoin.state(io);
            io.bytes(&mut self.coinage);
            self.coins_a.state(io);
            self.coins_b.state(io);
            self.credits.state(io);
        });
    }
}

/// Intel 8742 (UPI-41A) microcontroller core for `plumppop`, `extrmatn`, `drtoppel`,
/// `chukatai`, and old-PCB `tnzs` sets.
#[derive(Clone)]
struct I8742 {
    rom: [u8; 0x800],
    enabled: bool,
    ram: [u8; 128],
    a: u8,
    pc: u16,
    prev_pc: u16,
    psw: u8,
    f1: bool,
    timer: u8,
    prescaler: u8,
    timer_mode: u8, // 0=stopped, 1=timer, 2=counter
    t1_history: u8,
    timer_flag: bool,
    timer_overflow: bool,
    xirq_en: bool,
    tirq_en: bool,
    irq_in_progress: bool,
    irq_polled: bool,
    p1: u8,
    p2: u8,
    dbbi: u8,
    dbbo: u8,
    sts: u8,
    flags_en: bool,
    dma_en: bool,
    input_select: u8,
}

const UPI_C: u8 = 0x80;
const UPI_AC: u8 = 0x40;
const UPI_F0: u8 = 0x20;
const UPI_BS: u8 = 0x10;
const UPI_STS_OBF: u8 = 0x01;
const UPI_STS_IBF: u8 = 0x02;
const UPI_P2_OBF: u8 = 0x10;
const UPI_P2_NIBF: u8 = 0x20;

impl I8742 {
    fn new(rom_opt: Option<&[u8]>) -> Self {
        let mut rom = [0u8; 0x800];
        let mut enabled = false;
        if let Some(src) = rom_opt {
            let n = src.len().min(0x800);
            rom[..n].copy_from_slice(&src[..n]);
            enabled = src.iter().any(|&b| b != 0 && b != 0xFF);
        }
        let mut mcu = Self {
            rom,
            enabled,
            ram: [0; 128],
            a: 0,
            pc: 0,
            prev_pc: 0,
            psw: 0x08,
            f1: false,
            timer: 0,
            prescaler: 0,
            timer_mode: 0,
            t1_history: 0,
            timer_flag: false,
            timer_overflow: false,
            xirq_en: false,
            tirq_en: false,
            irq_in_progress: false,
            irq_polled: false,
            p1: 0xFF,
            p2: 0xFF,
            dbbi: 0,
            dbbo: 0,
            sts: 0,
            flags_en: false,
            dma_en: false,
            input_select: 0,
        };
        mcu.reset();
        mcu
    }

    fn reset(&mut self) {
        self.pc = 0;
        self.prev_pc = 0;
        self.psw &= !0x07;
        self.psw |= 0x08;
        self.psw &= !(UPI_BS | UPI_F0);
        self.f1 = false;
        self.timer_mode = 0;
        self.timer_flag = false;
        self.timer_overflow = false;
        self.xirq_en = false;
        self.tirq_en = false;
        self.irq_in_progress = false;
        self.irq_polled = false;
        self.p1 = 0xFF;
        self.p2 = 0xFF;
        self.sts = 0;
        self.flags_en = false;
        self.dma_en = false;
        self.input_select = 0x0F;
    }

    fn master_r(&mut self, offset: u8) -> u8 {
        if (offset & 1) != 0 {
            return (self.sts & 0xF3)
                | (if self.f1 { 0x08 } else { 0 })
                | (if (self.psw & UPI_F0) != 0 { 0x04 } else { 0 });
        }
        if (self.sts & UPI_STS_OBF) != 0 {
            self.sts &= !UPI_STS_OBF;
            if self.flags_en {
                self.p2 &= !UPI_P2_OBF;
                self.input_select = self.p2 & 0x0F;
            }
        }
        self.dbbo
    }

    fn master_w(&mut self, offset: u8, data: u8) {
        self.dbbi = data;
        if (self.sts & UPI_STS_IBF) == 0 {
            self.sts |= UPI_STS_IBF;
            if self.flags_en {
                self.p2 &= !UPI_P2_NIBF;
                self.input_select = self.p2 & 0x0F;
            }
        }
        self.f1 = (offset & 1) != 0;
    }

    #[inline]
    fn reg_idx(&self, r: u8) -> usize {
        let base = if (self.psw & UPI_BS) != 0 { 24 } else { 0 };
        base + usize::from(r & 7)
    }

    #[inline]
    fn fetch(&mut self) -> u8 {
        let b = self.rom[usize::from(self.pc & 0x7FF)];
        self.pc = (self.pc + 1) & 0x7FF;
        b
    }

    #[inline]
    fn p2_mask(&self) -> u8 {
        let mut m = 0xFFu8;
        if self.flags_en {
            m &= !(UPI_P2_OBF | UPI_P2_NIBF);
        }
        if self.dma_en {
            m &= !0xC0;
        }
        m
    }

    fn push_pc_psw(&mut self) {
        let sp = usize::from(self.psw & 0x07);
        let addr = 8 + sp * 2;
        self.ram[addr] = (self.pc & 0xFF) as u8;
        self.ram[addr + 1] = (((self.pc >> 8) as u8) & 0x0F) | (self.psw & 0xF0);
        self.psw = (self.psw & !0x07) | ((self.psw + 1) & 0x07);
    }

    fn pull_pc(&mut self) {
        self.psw = (self.psw & !0x07) | (self.psw.wrapping_sub(1) & 0x07);
        let sp = usize::from(self.psw & 0x07);
        let addr = 8 + sp * 2;
        let lo = u16::from(self.ram[addr]);
        let hi = u16::from(self.ram[addr + 1] & 0x07);
        self.pc = (hi << 8) | lo;
    }

    fn pull_pc_psw(&mut self) {
        self.psw = (self.psw & !0x07) | (self.psw.wrapping_sub(1) & 0x07);
        let sp = usize::from(self.psw & 0x07);
        let addr = 8 + sp * 2;
        let lo = u16::from(self.ram[addr]);
        let hi = self.ram[addr + 1];
        self.pc = (u16::from(hi & 0x07) << 8) | lo;
        self.psw = (self.psw & 0x0F) | (hi & 0xF0);
    }

    #[inline]
    fn add_a(&mut self, val: u8, carry_in: bool) {
        let c = u16::from(u8::from(carry_in));
        let half = (self.a & 0x0F) + (val & 0x0F) + (c as u8);
        let full = u16::from(self.a) + u16::from(val) + c;
        self.a = (full & 0xFF) as u8;
        self.psw &= !(UPI_C | UPI_AC);
        if full > 0xFF {
            self.psw |= UPI_C;
        }
        if half > 0x0F {
            self.psw |= UPI_AC;
        }
    }

    fn burn(&mut self, cycles: u8, t1_level: bool) {
        if self.timer_mode == 1 {
            let old = self.timer;
            self.prescaler += cycles;
            self.timer = self.timer.wrapping_add(self.prescaler >> 5);
            self.prescaler &= 0x1F;
            if self.timer < old {
                self.timer_flag = true;
                if self.tirq_en {
                    self.timer_overflow = true;
                }
            }
        } else if self.timer_mode == 2 {
            let bit = u8::from(t1_level);
            for _ in 0..cycles {
                self.t1_history = (self.t1_history << 1) | bit;
                if (self.t1_history & 3) == 2 {
                    self.timer = self.timer.wrapping_add(1);
                    if self.timer == 0 {
                        self.timer_flag = true;
                        if self.tirq_en {
                            self.timer_overflow = true;
                        }
                    }
                }
            }
        }
    }

    fn step_cycles(&mut self, mut budget: i32, in0: u8, in1: u8, in2: u8, t0: bool, t1: bool) {
        if !self.enabled {
            return;
        }
        while budget > 0 {
            // Check interrupts.
            if !self.irq_in_progress {
                if (self.sts & UPI_STS_IBF) != 0 && self.xirq_en {
                    self.burn(2, t1);
                    budget -= 2;
                    self.irq_in_progress = true;
                    if self.irq_polled {
                        let off = self.rom[usize::from((self.prev_pc + 1) & 0x7FF)];
                        self.pc = (self.pc & 0x700) | u16::from(off);
                    }
                    self.push_pc_psw();
                    self.pc = 0x003;
                    self.irq_polled = false;
                    continue;
                } else if self.timer_overflow && self.tirq_en {
                    self.burn(2, t1);
                    budget -= 2;
                    self.irq_in_progress = true;
                    self.push_pc_psw();
                    self.pc = 0x007;
                    self.timer_overflow = false;
                    self.irq_polled = false;
                    continue;
                }
            }
            self.irq_polled = false;
            self.prev_pc = self.pc;
            let op = self.fetch();
            let cyc: u8 = match op {
                0x00 => 1, // NOP
                0x02 => {
                    // OUT DBB,A
                    self.dbbo = self.a;
                    self.sts |= UPI_STS_OBF;
                    if self.flags_en && (self.p2 & UPI_P2_OBF) == 0 {
                        self.p2 |= UPI_P2_OBF;
                        self.input_select = self.p2 & 0x0F;
                    }
                    1
                }
                0x03 => {
                    let n = self.fetch();
                    self.add_a(n, false);
                    2
                }
                0x04 | 0x24 | 0x44 | 0x64 | 0x84 | 0xA4 | 0xC4 | 0xE4 => {
                    let lo = self.fetch();
                    self.pc = (u16::from(op & 0xE0) << 3) | u16::from(lo);
                    2
                }
                0x05 => {
                    self.xirq_en = true;
                    1
                }
                0x07 => {
                    self.a = self.a.wrapping_sub(1);
                    1
                }
                0x09 => {
                    // IN A,P1
                    let ext = match self.input_select {
                        0x0A => in2,
                        0x0C => in0,
                        0x0D => in1,
                        _ => 0xFF,
                    };
                    self.a = ext & self.p1;
                    2
                }
                0x0A => {
                    // IN A,P2
                    self.a = in2 & self.p2;
                    2
                }
                0x10 | 0x11 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    self.ram[ptr] = self.ram[ptr].wrapping_add(1);
                    1
                }
                0x12 | 0x32 | 0x52 | 0x72 | 0x92 | 0xB2 | 0xD2 | 0xF2 => {
                    let bit = (op >> 5) & 7;
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if (self.a & (1 << bit)) != 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x13 => {
                    let n = self.fetch();
                    self.add_a(n, (self.psw & UPI_C) != 0);
                    2
                }
                0x14 | 0x34 | 0x54 | 0x74 | 0x94 | 0xB4 | 0xD4 | 0xF4 => {
                    let lo = self.fetch();
                    self.push_pc_psw();
                    self.pc = (u16::from(op & 0xE0) << 3) | u16::from(lo);
                    2
                }
                0x15 => {
                    self.xirq_en = false;
                    1
                }
                0x16 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if self.timer_flag {
                        self.pc = pch | u16::from(dest);
                    }
                    self.timer_flag = false;
                    2
                }
                0x17 => {
                    self.a = self.a.wrapping_add(1);
                    1
                }
                0x18..=0x1F => {
                    let r = self.reg_idx(op);
                    self.ram[r] = self.ram[r].wrapping_add(1);
                    1
                }
                0x20 | 0x21 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    std::mem::swap(&mut self.a, &mut self.ram[ptr]);
                    1
                }
                0x22 => {
                    // IN A,DBB
                    self.sts &= !UPI_STS_IBF;
                    if self.flags_en && (self.p2 & UPI_P2_NIBF) == 0 {
                        self.p2 |= UPI_P2_NIBF;
                        self.input_select = self.p2 & 0x0F;
                    }
                    self.a = self.dbbi;
                    1
                }
                0x23 => {
                    self.a = self.fetch();
                    2
                }
                0x25 => {
                    self.tirq_en = true;
                    1
                }
                0x26 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if !t0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x27 => {
                    self.a = 0;
                    1
                }
                0x28..=0x2F => {
                    let r = self.reg_idx(op);
                    std::mem::swap(&mut self.a, &mut self.ram[r]);
                    1
                }
                0x30 | 0x31 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    let old = self.ram[ptr];
                    self.ram[ptr] = (old & 0xF0) | (self.a & 0x0F);
                    self.a = (self.a & 0xF0) | (old & 0x0F);
                    1
                }
                0x35 => {
                    self.tirq_en = false;
                    self.timer_overflow = false;
                    1
                }
                0x36 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if t0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x37 => {
                    self.a ^= 0xFF;
                    1
                }
                0x39 => {
                    self.p1 = self.a;
                    2
                }
                0x3A => {
                    let m = self.p2_mask();
                    self.p2 = (self.p2 & !m) | (self.a & m);
                    self.input_select = self.p2 & 0x0F;
                    2
                }
                0x40 | 0x41 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    self.a |= self.ram[ptr];
                    1
                }
                0x42 => {
                    self.a = self.timer;
                    1
                }
                0x43 => {
                    self.a |= self.fetch();
                    2
                }
                0x45 => {
                    if self.timer_mode != 2 {
                        self.t1_history = u8::from(t1);
                    }
                    self.timer_mode = 2;
                    1
                }
                0x46 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if !t1 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x47 => {
                    self.a = self.a.rotate_left(4);
                    1
                }
                0x48..=0x4F => {
                    let r = self.reg_idx(op);
                    self.a |= self.ram[r];
                    1
                }
                0x50 | 0x51 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    self.a &= self.ram[ptr];
                    1
                }
                0x53 => {
                    self.a &= self.fetch();
                    2
                }
                0x55 => {
                    self.timer_mode = 1;
                    self.prescaler = 0;
                    1
                }
                0x56 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if t1 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x57 => {
                    // DA A
                    if (self.a & 0x0F) > 0x09 || (self.psw & UPI_AC) != 0 {
                        if self.a > 0xF9 {
                            self.psw |= UPI_C;
                        }
                        self.a = self.a.wrapping_add(0x06);
                    }
                    if (self.a & 0xF0) > 0x90 || (self.psw & UPI_C) != 0 {
                        self.a = self.a.wrapping_add(0x60);
                        self.psw |= UPI_C;
                    }
                    1
                }
                0x58..=0x5F => {
                    let r = self.reg_idx(op);
                    self.a &= self.ram[r];
                    1
                }
                0x60 | 0x61 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    let v = self.ram[ptr];
                    self.add_a(v, false);
                    1
                }
                0x62 => {
                    self.timer = self.a;
                    1
                }
                0x65 => {
                    self.timer_mode = 0;
                    1
                }
                0x67 => {
                    let new_c = (self.a & 1) != 0;
                    let old_c = if (self.psw & UPI_C) != 0 { 0x80 } else { 0 };
                    self.a = (self.a >> 1) | old_c;
                    if new_c {
                        self.psw |= UPI_C;
                    } else {
                        self.psw &= !UPI_C;
                    }
                    1
                }
                0x68..=0x6F => {
                    let v = self.ram[self.reg_idx(op)];
                    self.add_a(v, false);
                    1
                }
                0x70 | 0x71 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    let v = self.ram[ptr];
                    self.add_a(v, (self.psw & UPI_C) != 0);
                    1
                }
                0x76 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if self.f1 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x77 => {
                    self.a = self.a.rotate_right(1);
                    1
                }
                0x78..=0x7F => {
                    let v = self.ram[self.reg_idx(op)];
                    self.add_a(v, (self.psw & UPI_C) != 0);
                    1
                }
                0x83 => {
                    self.pull_pc();
                    2
                }
                0x85 => {
                    self.psw &= !UPI_F0;
                    1
                }
                0x86 => {
                    // JOBF
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if (self.sts & UPI_STS_OBF) != 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x89 => {
                    let n = self.fetch();
                    self.p1 |= n;
                    2
                }
                0x8A => {
                    let n = self.fetch() & self.p2_mask();
                    self.p2 |= n;
                    self.input_select = self.p2 & 0x0F;
                    2
                }
                0x90 => {
                    // MOV STS,A
                    self.sts = (self.sts & 0x0F) | (self.a & 0xF0);
                    1
                }
                0x93 => {
                    self.irq_in_progress = false;
                    self.pull_pc_psw();
                    2
                }
                0x95 => {
                    self.psw ^= UPI_F0;
                    1
                }
                0x96 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if self.a != 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0x97 => {
                    self.psw &= !UPI_C;
                    1
                }
                0x99 => {
                    let n = self.fetch();
                    self.p1 &= n;
                    2
                }
                0x9A => {
                    let n = self.fetch() | !self.p2_mask();
                    self.p2 &= n;
                    self.input_select = self.p2 & 0x0F;
                    2
                }
                0xA0 | 0xA1 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    self.ram[ptr] = self.a;
                    1
                }
                0xA3 => {
                    let addr = usize::from((self.pc & 0x700) | u16::from(self.a));
                    self.a = self.rom[addr];
                    2
                }
                0xA5 => {
                    self.f1 = false;
                    1
                }
                0xA7 => {
                    self.psw ^= UPI_C;
                    1
                }
                0xA8..=0xAF => {
                    let r = self.reg_idx(op);
                    self.ram[r] = self.a;
                    1
                }
                0xB0 | 0xB1 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    self.ram[ptr] = self.fetch();
                    2
                }
                0xB3 => {
                    let addr = usize::from((self.pc & 0x700) | u16::from(self.a));
                    self.pc = (self.pc & 0x700) | u16::from(self.rom[addr]);
                    2
                }
                0xB5 => {
                    self.f1 = !self.f1;
                    1
                }
                0xB6 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if (self.psw & UPI_F0) != 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0xB8..=0xBF => {
                    let r = self.reg_idx(op);
                    self.ram[r] = self.fetch();
                    2
                }
                0xC5 => {
                    self.psw &= !UPI_BS;
                    1
                }
                0xC6 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if self.a == 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0xC7 => {
                    self.a = self.psw | 0x08;
                    1
                }
                0xC8..=0xCF => {
                    let r = self.reg_idx(op);
                    self.ram[r] = self.ram[r].wrapping_sub(1);
                    1
                }
                0xD0 | 0xD1 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    self.a ^= self.ram[ptr];
                    1
                }
                0xD3 => {
                    self.a ^= self.fetch();
                    2
                }
                0xD5 => {
                    self.psw |= UPI_BS;
                    1
                }
                0xD6 => {
                    // JNIBF
                    self.irq_polled = (self.sts & UPI_STS_IBF) != 0;
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if (self.sts & UPI_STS_IBF) == 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0xD7 => {
                    self.psw = self.a & !0x08;
                    1
                }
                0xD8..=0xDF => {
                    let r = self.reg_idx(op);
                    self.a ^= self.ram[r];
                    1
                }
                0xE3 => {
                    let addr = 0x300 | usize::from(self.a);
                    self.a = self.rom[addr];
                    2
                }
                0xE5 => {
                    self.dma_en = true;
                    1
                }
                0xE6 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if (self.psw & UPI_C) == 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0xE7 => {
                    self.a = self.a.rotate_left(1);
                    1
                }
                0xE8..=0xEF => {
                    let r = self.reg_idx(op);
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    self.ram[r] = self.ram[r].wrapping_sub(1);
                    if self.ram[r] != 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0xF0 | 0xF1 => {
                    let ptr = usize::from(self.ram[self.reg_idx(op & 1)] & 0x7F);
                    self.a = self.ram[ptr];
                    1
                }
                0xF5 => {
                    self.flags_en = true;
                    1
                }
                0xF6 => {
                    let pch = self.pc & 0x700;
                    let dest = self.fetch();
                    if (self.psw & UPI_C) != 0 {
                        self.pc = pch | u16::from(dest);
                    }
                    2
                }
                0xF7 => {
                    let new_c = (self.a & 0x80) != 0;
                    let old_c = u8::from((self.psw & UPI_C) != 0);
                    self.a = (self.a << 1) | old_c;
                    if new_c {
                        self.psw |= UPI_C;
                    } else {
                        self.psw &= !UPI_C;
                    }
                    1
                }
                0xF8..=0xFF => {
                    self.a = self.ram[self.reg_idx(op)];
                    1
                }
                _ => 1,
            };
            self.burn(cyc, t1);
            budget -= i32::from(cyc);
        }
    }
}

impl Stateful for I8742 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"8742", 1, |io, _| {
            self.enabled.state(io);
            io.bytes(&mut self.ram);
            self.a.state(io);
            self.pc.state(io);
            self.prev_pc.state(io);
            self.psw.state(io);
            self.f1.state(io);
            self.timer.state(io);
            self.prescaler.state(io);
            self.timer_mode.state(io);
            self.t1_history.state(io);
            self.timer_flag.state(io);
            self.timer_overflow.state(io);
            self.xirq_en.state(io);
            self.tirq_en.state(io);
            self.irq_in_progress.state(io);
            self.irq_polled.state(io);
            self.p1.state(io);
            self.p2.state(io);
            self.dbbi.state(io);
            self.dbbo.state(io);
            self.sts.state(io);
            self.flags_en.state(io);
            self.dma_en.state(io);
            self.input_select.state(io);
        });
    }
}

/// Shared hardware state for the `tnzs` board family.
struct TnzsBoard {
    variant: TnzsVariant,
    shortname: &'static str,

    // Immutable ROMs and decoded GFX
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    sample_rom: Vec<u8>,
    proms: Vec<u8>,
    gfx_tiles: Vec<u8>,
    num_gfx_tiles: usize,

    // RAMs and banks
    main_ram_banks: Vec<u8>, // 2 x 16 KiB (banks 0..1 at 0x8000..0xBFFF)
    shared_ram: [u8; 0x1000],
    sub_ram: [u8; 0x1000],
    audio_ram: [u8; 0x2000],
    main_bank: u8,
    sub_bank: u8,
    audio_bank: u8,
    sub_reset_held: bool,
    sub_reset_edge: bool,

    // Video & Palette
    x1001: X1001,
    palette_ram: Vec<u8>, // 1024 bytes (512 entries) or 2048 bytes (jpopnics 1024 entries)
    palette_rgba: Vec<[u8; 4]>,

    // Interrupt & sound comms
    main_irq_line: bool,
    sub_irq_line: bool,
    audio_irq_line: bool,
    audio_nmi_pending: bool,
    audio_prev_ym_irq: bool,
    sample_nmi_pending: bool,
    sound_latch: u8,
    csport_sel: u8,

    // Audio chips
    ym2203: Ym2203,
    ym2151: Ym2151,
    dac_level: u8,

    // Input / MCU devices
    upd4701: Upd4701,
    mcu: I8742,
    ark2_mcu: Arknoid2McuSim,

    // Current frame input snapshot
    dsw_a: u8,
    dsw_b: u8,
    in0: u8,
    in1: u8,
    in2: u8,
    coin1_t0: bool,
    coin2_t1: bool,
    ark2_coin_bits: u8,
}

impl TnzsBoard {
    fn reset(&mut self) {
        self.main_ram_banks.fill(0);
        self.shared_ram.fill(0);
        self.sub_ram.fill(0);
        self.audio_ram.fill(0);
        self.main_bank = 2;
        self.sub_bank = 0;
        self.audio_bank = 0;
        self.sub_reset_held = false;
        self.sub_reset_edge = false;

        self.x1001.reset();
        self.palette_ram.fill(0);
        self.rebuild_palette();

        self.main_irq_line = false;
        self.sub_irq_line = false;
        self.audio_irq_line = false;
        self.audio_nmi_pending = false;
        self.audio_prev_ym_irq = false;
        self.sample_nmi_pending = false;
        self.sound_latch = 0;
        self.csport_sel = 0;

        self.ym2203.reset();
        self.ym2151.reset();
        self.dac_level = 0x80;

        self.upd4701.reset();
        if self.variant == TnzsVariant::Arknoid2 {
            // MAME kludge: initialize active-high coin switches idle low on uPD4701A.
            self.upd4701.set_switch(4, false);
            self.upd4701.set_switch(2, false);
        }
        self.mcu.reset();
        self.ark2_mcu.reset();
    }

    fn rebuild_palette(&mut self) {
        if self.variant.uses_prom_palette() {
            for i in 0..512 {
                let hi = self.proms.get(i).copied().unwrap_or(0);
                let lo = self.proms.get(i + 512).copied().unwrap_or(0);
                let word = (u16::from(hi) << 8) | u16::from(lo);
                self.palette_rgba[i] = rgb555_to_rgba(word);
            }
        } else if self.variant == TnzsVariant::JpopNics {
            for i in 0..1024 {
                let word =
                    u16::from_be_bytes([self.palette_ram[i * 2], self.palette_ram[i * 2 + 1]]);
                self.palette_rgba[i] = decode_gbrx444(word);
            }
        } else {
            for i in 0..512 {
                let word =
                    u16::from_le_bytes([self.palette_ram[i * 2], self.palette_ram[i * 2 + 1]]);
                self.palette_rgba[i] = rgb555_to_rgba(word);
            }
        }
    }

    #[inline]
    fn write_palette_ram(&mut self, off: usize, data: u8) {
        if off >= self.palette_ram.len() {
            return;
        }
        self.palette_ram[off] = data;
        let idx = off >> 1;
        if self.variant == TnzsVariant::JpopNics {
            let word =
                u16::from_be_bytes([self.palette_ram[idx * 2], self.palette_ram[idx * 2 + 1]]);
            self.palette_rgba[idx] = decode_gbrx444(word);
        } else {
            let word =
                u16::from_le_bytes([self.palette_ram[idx * 2], self.palette_ram[idx * 2 + 1]]);
            self.palette_rgba[idx] = rgb555_to_rgba(word);
        }
    }

    fn kageki_csport_r(&self) -> u8 {
        let d1 = self.dsw_a;
        let d2 = self.dsw_b;
        match self.csport_sel & 3 {
            0 => ((d2 & 0x10) >> 1) | ((d2 & 0x01) << 2) | ((d1 & 0x10) >> 3) | (d1 & 0x01),
            1 => ((d2 & 0x40) >> 3) | (d2 & 0x04) | ((d1 & 0x40) >> 5) | ((d1 & 0x04) >> 2),
            2 => ((d2 & 0x20) >> 2) | ((d2 & 0x02) << 1) | ((d1 & 0x20) >> 4) | ((d1 & 0x02) >> 1),
            _ => ((d2 & 0x80) >> 4) | ((d2 & 0x08) >> 1) | ((d1 & 0x80) >> 6) | ((d1 & 0x08) >> 3),
        }
    }

    fn update_ym2203_inputs(&mut self) {
        match self.variant {
            TnzsVariant::Kageki => {
                let cs = self.kageki_csport_r();
                self.ym2203.set_port_a(cs);
            }
            TnzsVariant::PlumpPop
            | TnzsVariant::Extrmatn
            | TnzsVariant::Arknoid2
            | TnzsVariant::TnzsMcu
            | TnzsVariant::InsectX => {
                self.ym2203.set_port_a(self.dsw_a);
                self.ym2203.set_port_b(self.dsw_b);
            }
            _ => {}
        }
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let service = p1.has(ArcadePad::SERVICE) || input.service_active;
        let test_sw = p1.has(ArcadePad::TEST);
        let coin1 = p1.has(ArcadePad::COIN);
        let coin2 = p2.has(ArcadePad::COIN);

        // Default DIPs matching MAME factory defaults.
        let mut dsw_a: u8 = match self.shortname {
            "plumppop" | "jpopnics" | "extrmatn" | "extrmatnu" | "extrmatnur" | "extrmatnj"
            | "kageki" | "kagekiu" | "kagekih" => 0xFF,
            _ => 0xFE, // bit 0 = Upright (0)
        };
        let mut dsw_b: u8 = match self.shortname {
            "arknoid2" | "arknoid2u" | "arknoid2j" | "arknoid2b" => 0x7F, // bit 7 Continue=On(0)
            "kabukiz" | "kabukizj" => 0xFE,                               // Medium = 0x02
            _ => 0xFF,
        };

        if config.dip_a != 0 {
            dsw_a = config.dip_a;
        }
        if config.dip_b != 0 {
            dsw_b = config.dip_b;
        }
        if input.dip_a != 0 {
            dsw_a = input.dip_a;
        }
        if input.dip_b != 0 {
            dsw_b = input.dip_b;
        }

        // Difficulty override on SWB bits 0..1.
        let diff_bits = match (self.variant, config.difficulty) {
            (_, Difficulty::Default) => None,
            (TnzsVariant::KabukiZ, Difficulty::Easiest | Difficulty::Easy) => Some(0x03),
            (TnzsVariant::KabukiZ, Difficulty::Normal) => Some(0x02),
            (TnzsVariant::KabukiZ, Difficulty::Hard) => Some(0x01),
            (TnzsVariant::KabukiZ, Difficulty::Hardest) => Some(0x00),
            (TnzsVariant::InsectX, Difficulty::Easiest | Difficulty::Easy) => Some(0x01),
            (TnzsVariant::InsectX, Difficulty::Normal) => Some(0x03),
            (TnzsVariant::InsectX, Difficulty::Hard) => Some(0x02),
            (TnzsVariant::InsectX, Difficulty::Hardest) => Some(0x00),
            (_, Difficulty::Easiest | Difficulty::Easy) => Some(0x02),
            (_, Difficulty::Normal) => Some(0x03),
            (_, Difficulty::Hard) => Some(0x01),
            (_, Difficulty::Hardest) => Some(0x00),
        };
        if let Some(bits) = diff_bits {
            dsw_b = (dsw_b & !0x03) | bits;
        }
        if test_sw {
            dsw_a &= !0x04;
        }
        self.dsw_a = dsw_a;
        self.dsw_b = dsw_b;

        match self.variant {
            TnzsVariant::PlumpPop => {
                let mut in0 = 0xFFu8;
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x80;
                }
                let mut in1 = 0xFFu8;
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x80;
                }
                let mut in2 = 0xFFu8;
                if service {
                    in2 &= !0x01;
                }
                self.in0 = in0;
                self.in1 = in1;
                self.in2 = in2;
                // common_coins: IP_ACTIVE_HIGH on T0/T1.
                self.coin1_t0 = coin1;
                self.coin2_t1 = coin2;
            }
            TnzsVariant::JpopNics => {
                self.in0 = 0xFF;
                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    in1 &= !0x10;
                }
                if coin1 {
                    in1 &= !0x40;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x80;
                }
                let mut in2 = 0xFFu8;
                if p2.has(ArcadePad::BTN1) {
                    in2 &= !0x10;
                }
                if coin2 {
                    in2 &= !0x40;
                }
                if p2.has(ArcadePad::START) {
                    in2 &= !0x80;
                }
                self.in1 = in1;
                self.in2 = in2;
            }
            TnzsVariant::Arknoid2 => {
                let mut in0 = 0xFFu8;
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    in0 &= !0x80;
                }
                self.in0 = in0;
                self.in1 = 0xFF;
                let mut in2 = 0xFFu8;
                if service {
                    in2 &= !0x01;
                }
                self.in2 = in2;

                // Update uPD4701A switch lines as wired in MAME arknoid2 input ports.
                self.upd4701.set_switch(4, coin1);
                self.upd4701.set_switch(2, coin2);
                self.upd4701.set_switch(1, !service);

                // Coin bits fed to mcu_handle_coins at vblank:
                // bit 0 = coin1, bit 1 = coin2, bit 2 = service, bit 3 = tilt.
                let mut c = 0u8;
                if coin1 {
                    c |= 0x01;
                }
                if coin2 {
                    c |= 0x02;
                }
                if service {
                    c |= 0x04;
                }
                self.ark2_coin_bits = c;
            }
            _ => {
                // Standard TAITO_JOY_LRUD_2_BUTTONS_START on IN0 / IN1.
                let encode_pad = |pad: ArcadePad| -> u8 {
                    let mut v = 0xFFu8;
                    if pad.has(ArcadePad::LEFT) {
                        v &= !0x01;
                    }
                    if pad.has(ArcadePad::RIGHT) {
                        v &= !0x02;
                    }
                    if pad.has(ArcadePad::UP) {
                        v &= !0x04;
                    }
                    if pad.has(ArcadePad::DOWN) {
                        v &= !0x08;
                    }
                    if pad.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    if pad.has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                };
                self.in0 = encode_pad(p1);
                self.in1 = encode_pad(p2);

                let mut in2 = 0xFFu8;
                if service {
                    in2 &= !0x01;
                }
                match self.variant {
                    TnzsVariant::TnzsB | TnzsVariant::KabukiZ | TnzsVariant::Kageki => {
                        if coin1 {
                            in2 &= !0x10;
                        }
                        if coin2 {
                            in2 &= !0x20;
                        }
                    }
                    TnzsVariant::InsectX => {
                        if coin2 {
                            in2 &= !0x04;
                        }
                        if coin1 {
                            in2 &= !0x08;
                        }
                    }
                    TnzsVariant::TnzsMcu => {
                        let coins_active_low = matches!(
                            self.shortname,
                            "tnzso" | "tnzsjo" | "tnzsuo" | "tnzsoa" | "tnzsop"
                        );
                        if coins_active_low {
                            self.coin1_t0 = !coin1;
                            self.coin2_t1 = !coin2;
                        } else {
                            self.coin1_t0 = coin1;
                            self.coin2_t1 = coin2;
                        }
                    }
                    TnzsVariant::Extrmatn => {
                        self.coin1_t0 = coin1;
                        self.coin2_t1 = coin2;
                    }
                    _ => {}
                }
                self.in2 = in2;
            }
        }

        // Spinner/paddle delta on uPD4701A boards (`arknoid2`, `plumppop`, `jpopnics`).
        if self.variant.uses_upd4701() {
            let sens = f32::from(config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
            let turn = |p| input.axis_turn(p, 0, (12.0 * sens) as i32);
            let mut dx1 = (input.pointer.dx * 220.0 * sens).round() as i32 + turn(0);
            if p1.has(ArcadePad::LEFT) {
                dx1 -= 10;
            }
            if p1.has(ArcadePad::RIGHT) {
                dx1 += 10;
            }
            let mut dx2 = turn(1);
            if p2.has(ArcadePad::LEFT) {
                dx2 -= 10;
            }
            if p2.has(ArcadePad::RIGHT) {
                dx2 += 10;
            }
            self.upd4701.add_xy(dx1, dx2);
        }

        self.update_ym2203_inputs();
    }
}

/// Main Z80 bus adapter.
struct MainBus<'a> {
    st: &'a mut TnzsBoard,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.st.main_rom[usize::from(address) % self.st.main_rom.len()],
            0x8000..=0xBFFF => {
                let off = usize::from(address - 0x8000);
                let bank = usize::from(self.st.main_bank & 7);
                if bank < 2 {
                    self.st.main_ram_banks[bank * 0x4000 + off]
                } else {
                    let rom_off = bank * 0x4000 + off;
                    self.st.main_rom.get(rom_off).copied().unwrap_or(0xFF)
                }
            }
            0xC000..=0xCFFF => self.st.x1001.spritecodelow_r(usize::from(address - 0xC000)),
            0xD000..=0xDFFF => self.st.x1001.spritecodehigh_r(usize::from(address - 0xD000)),
            0xE000..=0xEFFF => self.st.shared_ram[usize::from(address - 0xE000)],
            0xF000..=0xF2FF => self.st.x1001.spriteylow_r(usize::from(address - 0xF000)),
            0xF600 => 0xFF,
            0xF800..=0xFBFF if self.st.variant.main_has_palette_ram() => {
                self.st.palette_ram[usize::from(address - 0xF800)]
            }
            0xFC00..=0xFFFF if self.st.variant == TnzsVariant::JpopNics => {
                self.st.palette_ram[usize::from(address - 0xF800)]
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x0000..=0x7FFF => {}
            0x8000..=0xBFFF => {
                let bank = usize::from(self.st.main_bank & 7);
                if bank < 2 {
                    self.st.main_ram_banks[bank * 0x4000 + usize::from(address - 0x8000)] = value;
                }
            }
            0xC000..=0xCFFF => self.st.x1001.spritecodelow_w(usize::from(address - 0xC000), value),
            0xD000..=0xDFFF => self.st.x1001.spritecodehigh_w(usize::from(address - 0xD000), value),
            0xE000..=0xEFFF => self.st.shared_ram[usize::from(address - 0xE000)] = value,
            0xF000..=0xF2FF => self.st.x1001.spriteylow_w(usize::from(address - 0xF000), value),
            0xF300..=0xF3FF => self.st.x1001.spritectrl_w(usize::from(address & 3), value),
            0xF400 => self.st.x1001.spritebgflag_w(value),
            0xF600 => {
                let hold_reset = (value & 0x10) == 0;
                if hold_reset && !self.st.sub_reset_held {
                    self.st.sub_reset_edge = true;
                }
                self.st.sub_reset_held = hold_reset;
                self.st.main_bank = value & 0x07;
            }
            0xF800..=0xFBFF if self.st.variant.main_has_palette_ram() => {
                self.st.write_palette_ram(usize::from(address - 0xF800), value);
            }
            0xFC00..=0xFFFF if self.st.variant == TnzsVariant::JpopNics => {
                self.st.write_palette_ram(usize::from(address - 0xF800), value);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.main_irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.main_irq_line = false;
        0xFF
    }
}

/// Sub Z80 bus adapter.
struct SubBus<'a> {
    st: &'a mut TnzsBoard,
}

impl Z80Bus for SubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.st.sub_rom[usize::from(address) % self.st.sub_rom.len()],
            0x8000..=0x9FFF => {
                let off = 0x8000
                    + (usize::from(self.st.sub_bank & 3) << 13)
                    + usize::from(address & 0x1FFF);
                self.st.sub_rom[off % self.st.sub_rom.len()]
            }
            0xB000..=0xB001 => match self.st.variant {
                TnzsVariant::JpopNics => self.st.ym2151.read_status(),
                TnzsVariant::TnzsB | TnzsVariant::KabukiZ => 0xFF,
                _ => {
                    self.st.update_ym2203_inputs();
                    self.st.ym2203.read_port((address & 1) as u8)
                }
            },
            0xB002 if matches!(self.st.variant, TnzsVariant::TnzsB | TnzsVariant::KabukiZ) => {
                self.st.dsw_a
            }
            0xB003 if matches!(self.st.variant, TnzsVariant::TnzsB | TnzsVariant::KabukiZ) => {
                self.st.dsw_b
            }
            0xC000..=0xC002 => match self.st.variant {
                TnzsVariant::PlumpPop | TnzsVariant::Extrmatn | TnzsVariant::TnzsMcu => {
                    if address <= 0xC001 { self.st.mcu.master_r((address & 1) as u8) } else { 0xFF }
                }
                TnzsVariant::Arknoid2 => {
                    if address <= 0xC001 {
                        self.st.ark2_mcu.read((address & 1) as u8, self.st.in0)
                    } else {
                        0xFF
                    }
                }
                TnzsVariant::JpopNics => match address {
                    0xC000 => self.st.in1,
                    0xC001 => self.st.in2,
                    _ => 0xFF,
                },
                _ => match address {
                    0xC000 => self.st.in0,
                    0xC001 => self.st.in1,
                    0xC002 => self.st.in2,
                    _ => 0xFF,
                },
            },
            0xC600 if self.st.variant == TnzsVariant::JpopNics => self.st.dsw_a,
            0xC601 if self.st.variant == TnzsVariant::JpopNics => self.st.dsw_b,
            0xD000..=0xDFFF => self.st.sub_ram[usize::from(address - 0xD000)],
            0xE000..=0xEFFF => self.st.shared_ram[usize::from(address - 0xE000)],
            0xF000..=0xF3FF if self.st.variant == TnzsVariant::TnzsB => {
                self.st.palette_ram[usize::from(address - 0xF000)]
            }
            0xF000..=0xF003 if self.st.variant.uses_upd4701() => {
                self.st.upd4701.read_xy((address & 3) as u8)
            }
            0xF800..=0xFBFF if self.st.variant == TnzsVariant::KabukiZ => {
                self.st.palette_ram[usize::from(address - 0xF800)]
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xA000 => {
                self.st.sub_bank = value & 0x03;
                match self.st.variant {
                    TnzsVariant::PlumpPop => {
                        if (value & 0x04) != 0 {
                            self.st.mcu.reset();
                        }
                        self.st.upd4701.set_reset_xy((value & 0x20) != 0);
                    }
                    TnzsVariant::Extrmatn | TnzsVariant::TnzsMcu => {
                        if (value & 0x04) != 0 {
                            self.st.mcu.reset();
                        }
                    }
                    TnzsVariant::Arknoid2 => {
                        if (value & 0x04) != 0 {
                            self.st.ark2_mcu.reset_mcu_only();
                        }
                        self.st.upd4701.set_reset_xy((value & 0x20) != 0);
                    }
                    TnzsVariant::JpopNics => {
                        self.st.upd4701.set_reset_xy((value & 0x20) != 0);
                    }
                    _ => {}
                }
            }
            0xB000..=0xB001 => match self.st.variant {
                TnzsVariant::JpopNics => {
                    if (address & 1) == 0 {
                        self.st.ym2151.write_address(value);
                    } else {
                        self.st.ym2151.write_data(value);
                    }
                }
                TnzsVariant::TnzsB | TnzsVariant::KabukiZ => {}
                TnzsVariant::Kageki => {
                    let prev_b = self.st.ym2203.port_b_out();
                    self.st.ym2203.write_port((address & 1) as u8, value);
                    let new_b = self.st.ym2203.port_b_out();
                    if (address & 1) == 1 && self.st.ym2203.addr == 0x0F {
                        self.st.csport_sel = new_b;
                        if (new_b & 0x40) == 0 {
                            self.st.sample_nmi_pending = true;
                        }
                    } else if new_b != prev_b {
                        self.st.csport_sel = new_b;
                    }
                }
                _ => {
                    self.st.ym2203.write_port((address & 1) as u8, value);
                }
            },
            0xB004 if matches!(self.st.variant, TnzsVariant::TnzsB | TnzsVariant::KabukiZ) => {
                self.st.sound_latch = value;
                self.st.audio_irq_line = true;
            }
            0xC000..=0xC001 => match self.st.variant {
                TnzsVariant::PlumpPop | TnzsVariant::Extrmatn | TnzsVariant::TnzsMcu => {
                    self.st.mcu.master_w((address & 1) as u8, value);
                }
                TnzsVariant::Arknoid2 => {
                    self.st.ark2_mcu.write((address & 1) as u8, value);
                }
                _ => {}
            },
            0xD000..=0xDFFF => self.st.sub_ram[usize::from(address - 0xD000)] = value,
            0xE000..=0xEFFF => self.st.shared_ram[usize::from(address - 0xE000)] = value,
            0xF000..=0xF3FF if self.st.variant == TnzsVariant::TnzsB => {
                self.st.write_palette_ram(usize::from(address - 0xF000), value);
            }
            0xF800..=0xFBFF if self.st.variant == TnzsVariant::KabukiZ => {
                self.st.write_palette_ram(usize::from(address - 0xF800), value);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.sub_irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.sub_irq_line = false;
        0xFF
    }
}

/// Audio Z80 bus adapter (`tnzs`, `tnzsj`, `kabukiz`, `kabukizj`).
struct AudioBus<'a> {
    st: &'a mut TnzsBoard,
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let len = self.st.audio_rom.len().max(1);
        match self.st.variant {
            TnzsVariant::KabukiZ => match address {
                0x0000..=0x7FFF => self.st.audio_rom[usize::from(address) % len],
                0x8000..=0xBFFF => {
                    let off =
                        (usize::from(self.st.audio_bank & 7) << 14) | usize::from(address & 0x3FFF);
                    self.st.audio_rom[off % len]
                }
                0xE000..=0xFFFF => self.st.audio_ram[usize::from(address - 0xE000)],
                _ => 0xFF,
            },
            _ => match address {
                0x0000..=0x7FFF => self.st.audio_rom[usize::from(address) % len],
                0xC000..=0xDFFF => self.st.audio_ram[usize::from(address - 0xC000)],
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.st.variant {
            TnzsVariant::KabukiZ => {
                if address >= 0xE000 {
                    self.st.audio_ram[usize::from(address - 0xE000)] = value;
                }
            }
            _ => {
                if (0xC000..=0xDFFF).contains(&address) {
                    self.st.audio_ram[usize::from(address - 0xC000)] = value;
                }
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x01 => self.st.ym2203.read_port((port & 1) as u8),
            0x02 => self.st.sound_latch,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if (port & 0xFF) <= 0x01 {
            let is_data = (port & 1) == 1;
            self.st.ym2203.write_port((port & 1) as u8, value);
            self.st.audio_prev_ym_irq = self.st.ym2203.irq();
            if self.st.variant == TnzsVariant::KabukiZ && is_data {
                match self.st.ym2203.addr {
                    0x0E => {
                        let out_a = self.st.ym2203.port_a_out();
                        if out_a != 0xFF {
                            self.st.audio_bank = out_a & 0x07;
                        }
                    }
                    0x0F => {
                        self.st.dac_level = self.st.ym2203.port_b_out();
                    }
                    _ => {}
                }
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.audio_irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.audio_irq_line = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.st.audio_nmi_pending {
            self.st.audio_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.st.audio_nmi_pending { at } else { u64::MAX }
    }
}

/// Sample Z80 bus adapter (`kageki`).
struct SampleBus<'a> {
    st: &'a mut TnzsBoard,
}

impl Z80Bus for SampleBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let len = self.st.sample_rom.len().max(1);
        self.st.sample_rom[usize::from(address) % len]
    }

    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        self.st.csport_sel
    }

    fn output(&mut self, _port: u16, value: u8, _at: u64) -> u32 {
        self.st.dac_level = value;
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.st.sample_nmi_pending {
            self.st.sample_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.st.sample_nmi_pending { at } else { u64::MAX }
    }
}

/// Complete Taito TNZS / SETA X1-001 arcade board driver.
struct TnzsDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    sample_cpu: Z80Cpu,
    board: TnzsBoard,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf_mono: Vec<i16>,
    ym2151_buf_stereo: Vec<i16>,
    dac_buf_mono: Vec<i16>,
    z80_cycle_rem: f64,
    sample_cycle_rem: f64,
    mcu_cycle_rem: f64,
    ym_sample_rem: f64,
    audio_frame_rem: f64,
}

impl TnzsDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = TnzsVariant::from_shortname(desc.shortname);

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = rom_set.require_region("sub")?.to_vec();
        let audio_rom = if variant.has_audio_cpu() {
            rom_set.require_region("audiocpu")?.to_vec()
        } else {
            Vec::new()
        };
        let sample_rom = if variant.has_sample_cpu() {
            rom_set.require_region("samples")?.to_vec()
        } else {
            Vec::new()
        };
        let proms = rom_set.region("proms").unwrap_or(&[]).to_vec();

        let gfx_raw = if let Some(g) = rom_set.region("gfx1") {
            g.to_vec()
        } else if let Some(raw) = rom_set.region("gfx_raw") {
            reconstruct_jpopnics_gfx(raw)
        } else {
            return Err(format!("ROM set '{}' is missing 'gfx1' or 'gfx_raw'", desc.shortname));
        };

        let gfx_tiles = if variant == TnzsVariant::InsectX {
            decode_insectx_tiles(&gfx_raw)
        } else {
            decode_tnzs_tiles(&gfx_raw)
        };
        let num_gfx_tiles = gfx_tiles.len() / 256;

        let pal_entries = if variant == TnzsVariant::JpopNics { 1024 } else { 512 };
        let mcu =
            if variant.uses_i8742() { I8742::new(rom_set.region("mcu")) } else { I8742::new(None) };

        let mut board = TnzsBoard {
            variant,
            shortname: desc.shortname,
            main_rom,
            sub_rom,
            audio_rom,
            sample_rom,
            proms,
            gfx_tiles,
            num_gfx_tiles,
            main_ram_banks: vec![0; 0x8000],
            shared_ram: [0; 0x1000],
            sub_ram: [0; 0x1000],
            audio_ram: [0; 0x2000],
            main_bank: 2,
            sub_bank: 0,
            audio_bank: 0,
            sub_reset_held: false,
            sub_reset_edge: false,
            x1001: X1001::new(),
            palette_ram: vec![0; pal_entries * 2],
            palette_rgba: vec![[0, 0, 0, 0xFF]; pal_entries],
            main_irq_line: false,
            sub_irq_line: false,
            audio_irq_line: false,
            audio_nmi_pending: false,
            audio_prev_ym_irq: false,
            sample_nmi_pending: false,
            sound_latch: 0,
            csport_sel: 0,
            ym2203: Ym2203::new(),
            ym2151: Ym2151::new(),
            dac_level: 0x80,
            upd4701: Upd4701::default(),
            mcu,
            ark2_mcu: Arknoid2McuSim::default(),
            dsw_a: 0xFF,
            dsw_b: 0xFF,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
            coin1_t0: false,
            coin2_t1: false,
            ark2_coin_bits: 0,
        };
        board.reset();

        Ok(Self {
            desc,
            config: *config,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            sample_cpu: crate::z80::power_on(),
            board,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf_mono: Vec::with_capacity(1200),
            ym2151_buf_stereo: Vec::with_capacity(2400),
            dac_buf_mono: Vec::with_capacity(512),
            z80_cycle_rem: 0.0,
            sample_cycle_rem: 0.0,
            mcu_cycle_rem: 0.0,
            ym_sample_rem: 0.0,
            audio_frame_rem: 0.0,
        })
    }

    fn step_sound_for_line(&mut self, line_hz: f64, render_audio: bool) {
        if self.board.variant.uses_ym2151() {
            let native_hz = SOUND_CLOCK_HZ / f64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
            self.ym_sample_rem += native_hz / line_hz;
            let count = self.ym_sample_rem.floor() as usize;
            self.ym_sample_rem -= count as f64;
            for _ in 0..count {
                let (l, r) = self.board.ym2151.step_sample();
                if render_audio {
                    self.ym2151_buf_stereo.push(l);
                    self.ym2151_buf_stereo.push(r);
                }
            }
        } else {
            let native_hz = SOUND_CLOCK_HZ / f64::from(self.board.ym2203.clocks_per_sample());
            self.ym_sample_rem += native_hz / line_hz;
            let count = self.ym_sample_rem.floor() as u32;
            self.ym_sample_rem -= f64::from(count);
            if render_audio {
                let (fm, ssg) = match self.board.variant {
                    TnzsVariant::TnzsB | TnzsVariant::KabukiZ => (2.0, 1.0),
                    TnzsVariant::Kageki => (0.35, 0.15),
                    _ => (0.30, 0.30),
                };
                let (fm, ssg) = (route(fm, YM2203_FM), route(ssg, YM2203_SSG));
                for _ in 0..count {
                    self.ym_buf_mono.push(half(self.board.ym2203.step_sample_mixed(fm, ssg)));
                }
            } else {
                self.board.ym2203.step_timers_only(count);
            }
            if self.board.variant.has_audio_cpu() {
                let irq_now = self.board.ym2203.irq();
                if irq_now && !self.board.audio_prev_ym_irq {
                    self.board.audio_nmi_pending = true;
                }
                self.board.audio_prev_ym_irq = irq_now;
            }
        }

        if render_audio && self.board.variant.uses_dac() {
            let signed = (i32::from(self.board.dac_level) - 128) * 256;
            self.dac_buf_mono.push(signed.clamp(-32768, 32767) as i16);
        }
    }
}

impl ArcadeDriver for TnzsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.variant {
            TnzsVariant::TnzsB => {
                "Taito TNZS (3x Z80, SETA X1-001, YM2203, RAM Palette)".to_owned()
            }
            TnzsVariant::KabukiZ => "Taito TNZS (3x Z80, SETA X1-001, YM2203 + R2R DAC)".to_owned(),
            TnzsVariant::Kageki => {
                "Taito TNZS (3x Z80, SETA X1-001, YM2203 + Sample DAC)".to_owned()
            }
            TnzsVariant::Arknoid2 => {
                "Taito TNZS (2x Z80, SETA X1-001, YM2203, uPD4701A Spinner)".to_owned()
            }
            TnzsVariant::JpopNics => {
                "Taito TNZS (2x Z80, SETA X1-001, YM2151, uPD4701A)".to_owned()
            }
            TnzsVariant::InsectX => {
                "Taito TNZS (2x Z80, SETA X1-001, YM2203, RAM Palette)".to_owned()
            }
            _ => "Taito TNZS (2x Z80 + i8742 MCU, SETA X1-001, YM2203)".to_owned(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);

        let refresh_hz = self.board.variant.refresh_hz();
        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = refresh_hz * f64::from(TOTAL_LINES);
        let z80_per_line = (Z80_CLOCK_HZ * speed_scale) / line_hz;
        let sample_per_line = SOUND_CLOCK_HZ / line_hz;
        let mcu_per_line = I8742_MCYCLE_HZ / line_hz;

        self.ym_buf_mono.clear();
        self.ym2151_buf_stereo.clear();
        self.dac_buf_mono.clear();

        let has_audio_cpu = self.board.variant.has_audio_cpu();
        let has_sample_cpu = self.board.variant.has_sample_cpu();
        let has_mcu = self.board.mcu.enabled;
        let sub_slices: u32 = if has_mcu || has_audio_cpu || has_sample_cpu { 16 } else { 1 };
        let slice_hz = line_hz * f64::from(sub_slices);
        let z80_per_slice = z80_per_line / f64::from(sub_slices);
        let sample_per_slice = sample_per_line / f64::from(sub_slices);
        let mcu_per_slice = mcu_per_line / f64::from(sub_slices);

        for line in 0..TOTAL_LINES {
            if line == 240 {
                // Capture active display before VBlank double-buffer copy and VBlank IRQs.
                if render_video {
                    self.board.x1001.draw_screen(
                        &self.board.gfx_tiles,
                        self.board.num_gfx_tiles,
                        &self.board.palette_rgba,
                        &mut self.fb,
                    );
                }
                // VBlank rising edge: latch sprite/bg buffer and assert vblank IRQs.
                self.board.x1001.tnzs_eof();
                if self.board.variant == TnzsVariant::Arknoid2 {
                    self.board.ark2_mcu.handle_coins(self.board.ark2_coin_bits);
                }
                self.board.main_irq_line = true;
                self.board.sub_irq_line = true;
            }

            for _ in 0..sub_slices {
                self.z80_cycle_rem += z80_per_slice;
                let z80_ticks = self.z80_cycle_rem.floor() as u64;
                self.z80_cycle_rem -= z80_ticks as f64;

                if z80_ticks > 0 {
                    // Main Z80 runs first each slice.
                    let target = self.main_cpu.cycles().saturating_add(z80_ticks);
                    let mut bus = MainBus { st: &mut self.board };
                    crate::trace::run_z80(&mut self.main_cpu, &mut bus, target);

                    // Sub Z80 (respecting /RESET controlled by main $F600 bit 4).
                    if self.board.sub_reset_edge {
                        self.board.sub_reset_edge = false;
                        self.sub_cpu.reset();
                        self.board.sub_irq_line = false;
                    }
                    if !self.board.sub_reset_held {
                        let target = self.sub_cpu.cycles().saturating_add(z80_ticks);
                        let mut bus = SubBus { st: &mut self.board };
                        crate::trace::run_z80_as("sub", &mut self.sub_cpu, &mut bus, target);
                    }

                    // Optional 3rd audio Z80 (`tnzs`/`tnzsj`/`kabukiz`).
                    if has_audio_cpu {
                        let target = self.audio_cpu.cycles().saturating_add(z80_ticks);
                        let mut bus = AudioBus { st: &mut self.board };
                        crate::trace::run_z80_as("audiocpu", &mut self.audio_cpu, &mut bus, target);
                    }
                }

                // Optional sample Z80 (`kageki`).
                if has_sample_cpu {
                    self.sample_cycle_rem += sample_per_slice;
                    let s_ticks = self.sample_cycle_rem.floor() as u64;
                    self.sample_cycle_rem -= s_ticks as f64;
                    if s_ticks > 0 {
                        let target = self.sample_cpu.cycles().saturating_add(s_ticks);
                        let mut bus = SampleBus { st: &mut self.board };
                        self.sample_cpu.run(&mut bus, target);
                    }
                }

                // Optional Intel 8742 MCU slice.
                if has_mcu {
                    self.mcu_cycle_rem += mcu_per_slice;
                    let m_ticks = self.mcu_cycle_rem.floor() as i32;
                    self.mcu_cycle_rem -= f64::from(m_ticks);
                    if m_ticks > 0 {
                        self.board.mcu.step_cycles(
                            m_ticks,
                            self.board.in0,
                            self.board.in1,
                            self.board.in2,
                            self.board.coin1_t0,
                            self.board.coin2_t1,
                        );
                    }
                }

                self.step_sound_for_line(slice_hz, render_audio);
            }
        }

        self.audio_frame_rem += f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz;
        let out_frames = self.audio_frame_rem.floor() as usize;
        self.audio_frame_rem -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            if self.board.variant.uses_ym2151() {
                self.mixer.mix_resampled_sum(&self.ym2151_buf_stereo, route(0.30, YM2151));
            } else {
                self.mixer.mix_resampled_mono(&self.ym_buf_mono, DOUBLE);
            }
            if self.board.variant.uses_dac() {
                self.mixer.mix_resampled_mono(&self.dac_buf_mono, route(0.50, DAC));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sub_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.sample_cpu = crate::z80::power_on();
        self.board.reset();
        self.mixer.reset();
        self.z80_cycle_rem = 0.0;
        self.sample_cycle_rem = 0.0;
        self.mcu_cycle_rem = 0.0;
        self.ym_sample_rem = 0.0;
        self.audio_frame_rem = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TNZS", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            self.sample_cpu.state(io);
            io.bytes(&mut self.board.main_ram_banks);
            io.bytes(&mut self.board.shared_ram);
            io.bytes(&mut self.board.sub_ram);
            io.bytes(&mut self.board.audio_ram);
            self.board.main_bank.state(io);
            self.board.sub_bank.state(io);
            self.board.audio_bank.state(io);
            self.board.sub_reset_held.state(io);
            self.board.sub_reset_edge.state(io);
            self.board.x1001.state(io);
            io.bytes(&mut self.board.palette_ram);
            self.board.main_irq_line.state(io);
            self.board.sub_irq_line.state(io);
            self.board.audio_irq_line.state(io);
            self.board.audio_nmi_pending.state(io);
            self.board.audio_prev_ym_irq.state(io);
            self.board.sample_nmi_pending.state(io);
            self.board.sound_latch.state(io);
            self.board.csport_sel.state(io);
            self.board.ym2203.state(io);
            self.board.ym2151.state(io);
            self.board.dac_level.state(io);
            self.board.upd4701.state(io);
            self.board.mcu.state(io);
            self.board.ark2_mcu.state(io);
            self.board.dsw_a.state(io);
            self.board.dsw_b.state(io);
            self.board.in0.state(io);
            self.board.in1.state(io);
            self.board.in2.state(io);
            self.board.coin1_t0.state(io);
            self.board.coin2_t1.state(io);
            self.board.ark2_coin_bits.state(io);
            self.z80_cycle_rem.state(io);
            self.sample_cycle_rem.state(io);
            self.mcu_cycle_rem.state(io);
            self.ym_sample_rem.state(io);
            self.audio_frame_rem.state(io);
            self.mixer.state(io);

            if io.loading() {
                self.board.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.shared_ram)
    }
}

/// Constructs a Taito TNZS / SETA X1-001 board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let driver = TnzsDriver::new(rom_set, config)?;
    Ok(Box::new(driver))
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::taito::classic_mod::tnzs_roms;

    static SYNTH_MAIN_PROG: [u8; 32] = [
        // LD A, 0x10 ; LD (0xF600), A  -> release sub CPU, select RAM bank 0
        0x3E, 0x10, 0x32, 0x00, 0xF6, // LD A, 0x42 ; LD (0xE000), A  -> write shared RAM
        0x3E, 0x42, 0x32, 0x00, 0xE0,
        // LD A, 0x00 ; LD (0xF300), A ; LD A, 0x20 ; LD (0xF301), A
        0x3E, 0x00, 0x32, 0x00, 0xF3, 0x3E, 0x20, 0x32, 0x01, 0xF3,
        // LD A, 0x40 ; LD (0xC200), A ; LD (0xF000), A -> place sprite 0
        0x3E, 0x40, 0x32, 0x00, 0xC2, 0x32, 0x00, 0xF0, // JR -2
        0x18, 0xFE, 0x00, 0x00,
    ];

    static SYNTH_SUB_PROG: [u8; 16] = [
        // LD A, 0xFF ; LD (0xF3E0), A ; LD (0xF3E1), A -> palette 0x1F0 white
        0x3E, 0xFF, 0x32, 0xE0, 0xF3, 0x32, 0xE1, 0xF3, // JR -2
        0x18, 0xFE, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];

    fn make_synthetic_tnzs_set() -> LoadedRomSet {
        let mut main_rom = vec![0u8; 0x20000];
        main_rom[..SYNTH_MAIN_PROG.len()].copy_from_slice(&SYNTH_MAIN_PROG);
        let mut sub_rom = vec![0u8; 0x10000];
        sub_rom[..SYNTH_SUB_PROG.len()].copy_from_slice(&SYNTH_SUB_PROG);
        let audio_rom = vec![0x76u8; 0x10000]; // HALT
        let gfx_rom = vec![0xFFu8; 0x10000];

        let desc: &'static RomSetDesc = Box::leak(Box::new(RomSetDesc {
            shortname: "tnzs",
            parent: None,
            bios: None,
            description: "Synthetic TNZS Test",
            year: "1988",
            manufacturer: "Taito",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: SCREEN_W,
                height: SCREEN_H,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: Box::leak(Box::new([
                RomRegionDesc {
                    name: "maincpu",
                    total_size: 0x20000,
                    fill_byte: 0x00,
                    entries: Box::leak(Box::new([RomEntry {
                        name: "main.bin",
                        size: 0x20000,
                        crc32: cab_rom::crc32(&main_rom),
                        offset: 0,
                        flags: RomFlags::NONE,
                    }])),
                },
                RomRegionDesc {
                    name: "sub",
                    total_size: 0x10000,
                    fill_byte: 0x00,
                    entries: Box::leak(Box::new([RomEntry {
                        name: "sub.bin",
                        size: 0x10000,
                        crc32: cab_rom::crc32(&sub_rom),
                        offset: 0,
                        flags: RomFlags::NONE,
                    }])),
                },
                RomRegionDesc {
                    name: "audiocpu",
                    total_size: 0x10000,
                    fill_byte: 0x00,
                    entries: Box::leak(Box::new([RomEntry {
                        name: "audio.bin",
                        size: 0x10000,
                        crc32: cab_rom::crc32(&audio_rom),
                        offset: 0,
                        flags: RomFlags::NONE,
                    }])),
                },
                RomRegionDesc {
                    name: "gfx1",
                    total_size: 0x10000,
                    fill_byte: 0x00,
                    entries: Box::leak(Box::new([RomEntry {
                        name: "gfx.bin",
                        size: 0x10000,
                        crc32: cab_rom::crc32(&gfx_rom),
                        offset: 0,
                        flags: RomFlags::NONE,
                    }])),
                },
            ])),
        }));

        let zip = build_stored_zip(&[
            ("main.bin", &main_rom),
            ("sub.bin", &sub_rom),
            ("audio.bin", &audio_rom),
            ("gfx.bin", &gfx_rom),
        ]);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic tnzs rom set should load")
    }

    #[test]
    fn catalog_contains_expected_tnzs_sets() {
        assert_eq!(tnzs_roms::ROM_SETS.len(), 33);
        for name in [
            "tnzs", "arknoid2", "plumppop", "extrmatn", "drtoppel", "chukatai", "kageki",
            "kabukiz", "insectx", "jpopnics",
        ] {
            assert!(
                tnzs_roms::ROM_SETS.iter().any(|s| s.shortname == name),
                "missing expected set {name}"
            );
        }
    }

    #[test]
    fn arknoid2_mcu_simulation_startup_and_credits() {
        let mut mcu = Arknoid2McuSim::default();
        assert_eq!(mcu.read(0, 0xFF), 0x55);
        assert_eq!(mcu.read(0, 0xFF), 0xAA);
        assert_eq!(mcu.read(0, 0xFF), 0x5A);
        mcu.handle_coins(0x01);
        assert_eq!(mcu.read(1, 0xFF), 0x11);
        mcu.write(1, 0xC1);
        assert_eq!(mcu.read(0, 0xFE), 1);
        assert_eq!(mcu.read(0, 0xFE), 0xFE);
    }

    #[test]
    fn synthetic_step_reset_and_savestate_determinism() {
        let rom_set = make_synthetic_tnzs_set();
        let cfg = DriverConfig::default();
        let mut drv = create_driver(&rom_set, &cfg).expect("driver creation");
        let input = FrameInput::default();

        for _ in 0..5 {
            drv.step_frame(&input, true, true);
        }
        assert!(drv.video_frame().rgba.iter().any(|&b| b != 0));
        assert!(!drv.audio_samples().is_empty());

        let mut saver = StateIo::save();
        drv.state(&mut saver);
        assert!(saver.failed().is_none());
        let snap = saver.into_bytes();

        drv.step_frame(&input, true, true);
        let expected_video = drv.video_frame().rgba.to_vec();
        let expected_audio = drv.audio_samples().to_vec();

        drv.reset();
        let mut loader = StateIo::load(snap);
        drv.state(&mut loader);
        assert!(loader.failed().is_none());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, expected_video.as_slice());
        assert_eq!(drv.audio_samples(), expected_audio.as_slice());
    }

    #[test]
    fn kabukiz_ym2203_timer_ack_rearms_nmi_edge() {
        let rom_set = make_synthetic_tnzs_set();
        let mut drv = TnzsDriver::new(&rom_set, &DriverConfig::default()).unwrap();
        drv.board.variant = TnzsVariant::KabukiZ;

        // Arm Timer A with max reload (1 tick to overflow) and enable IRQ.
        let mut bus = AudioBus { st: &mut drv.board };
        bus.output(0, 0x24, 0);
        bus.output(1, 0xFF, 0);
        bus.output(0, 0x25, 0);
        bus.output(1, 0x03, 0);
        bus.output(0, 0x27, 0);
        bus.output(1, 0x35, 0);

        // First overflow raises NMI edge.
        drv.step_sound_for_line(15_000.0, false);
        assert!(drv.board.audio_nmi_pending);
        assert!(drv.board.audio_prev_ym_irq);
        drv.board.audio_nmi_pending = false;

        // Writing Timer A reset (reg 0x27 = 0x35) clears IRQ and must drop audio_prev_ym_irq.
        let mut bus = AudioBus { st: &mut drv.board };
        bus.output(0, 0x27, 0);
        bus.output(1, 0x35, 0);
        assert!(!drv.board.audio_prev_ym_irq);

        // Next overflow re-triggers NMI.
        drv.step_sound_for_line(15_000.0, false);
        assert!(drv.board.audio_nmi_pending);
    }
}
