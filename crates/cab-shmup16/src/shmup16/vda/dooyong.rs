//! Dooyong 8/16-bit arcade board drivers (`dooyong_z80` and `dooyong_68k`).
//!
//! Covers all 10 parent families and 25 ROM sets across the Dooyong arcade
//! hardware lineup:
//! - Z80 + dual YM2203 (`lastday`/`ddaydoo`, `gulfstrm`, `pollux`)
//! - Z80 + YM2151 + OKI6295 (`flytiger`, `bluehawk`, `sadari`, `gundl94`/`primella`)
//! - M68000 + Z80 + YM2151 + OKI6295 (`superx`, `rshark`, `popbingo`)
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/dooyong/dooyong.cpp`, `src/mame/dooyong/dooyong_tilemap.cpp`,
//! `src/mame/dooyong/dooyong_tilemap.h` [BSD-3-Clause]).

#[path = "dooyong_roms.rs"]
mod dooyong_roms;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Dooyong Z80-based arcade PCBs.
pub const DRIVER_ID_Z80: &str = "dooyong_z80";

/// Board driver identifier for Dooyong M68000-based arcade PCBs.
pub const DRIVER_ID_68K: &str = "dooyong_68k";

const SCREEN_FULL_W: usize = 512;
const SCREEN_FULL_H: usize = 256;
const VIS_X: usize = 64;
const VIS_W: usize = 384;
const SCANLINES_PER_FRAME: u32 = 256;
/// VBLANK lasts 2.5 ms from its start (MAME `dooyong.cpp` `set_vblank_time`): a 400th of a second.
const VBLANK_HZ: u64 = 400;
const VBLANK_START_LINE: u32 = 248;
const RSHARK_TIMER_LINE: u32 = 120;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (DEFAULT_SAMPLE_RATE / 60) as usize;

const GFX_PMASK_2: u32 = 0xCCCC;
const GFX_PMASK_4: u32 = 0xF0F0;

const SPRITE_12BIT: u8 = 0x01;
const SPRITE_HEIGHT: u8 = 0x02;
const SPRITE_YSHIFT_BLUEHAWK: u8 = 0x04;
const SPRITE_YSHIFT_FLYTIGER: u8 = 0x08;

static DOOYONG_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: DRIVER_ID_Z80,
        family_name: "Dooyong Z80 Arcade Hardware",
        create: create_z80_driver,
    },
    DriverFactory {
        driver_id: DRIVER_ID_68K,
        family_name: "Dooyong M68000 Arcade Hardware",
        create: create_68k_driver,
    },
];

/// Returns all registered Dooyong driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DOOYONG_DRIVERS
}

/// Returns all static ROM set descriptors for Dooyong boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    dooyong_roms::ROM_SETS.iter().collect()
}

// ---------------------------------------------------------------------------
// Palette & Graphics Decoding
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PaletteFormat {
    Xbgr444,
    Xrgb555,
}

#[derive(Clone)]
struct PaletteRam {
    raw: Vec<u8>,
    rgba: Vec<[u8; 4]>,
    format: PaletteFormat,
    big_endian: bool,
}

impl PaletteRam {
    fn new(entries: usize, format: PaletteFormat, big_endian: bool) -> Self {
        Self { raw: vec![0; entries * 2], rgba: vec![[0, 0, 0, 255]; entries], format, big_endian }
    }

    fn reset(&mut self) {
        self.raw.fill(0);
        self.rgba.fill([0, 0, 0, 255]);
    }

    #[inline]
    fn read8(&self, offset: usize) -> u8 {
        self.raw.get(offset).copied().unwrap_or(0)
    }

    #[inline]
    fn write8(&mut self, offset: usize, val: u8) {
        if offset < self.raw.len() {
            self.raw[offset] = val;
            self.update_entry(offset >> 1);
        }
    }

    #[inline]
    fn read16_be(&self, offset: usize) -> u16 {
        let base = offset & !1;
        if base + 1 < self.raw.len() {
            u16::from_be_bytes([self.raw[base], self.raw[base + 1]])
        } else {
            0
        }
    }

    #[inline]
    fn write16_be(&mut self, offset: usize, val: u16) {
        let base = offset & !1;
        if base + 1 < self.raw.len() {
            let bytes = val.to_be_bytes();
            self.raw[base] = bytes[0];
            self.raw[base + 1] = bytes[1];
            self.update_entry(base >> 1);
        }
    }

    #[inline]
    fn update_entry(&mut self, index: usize) {
        let off = index * 2;
        let word = if self.big_endian {
            u16::from_be_bytes([self.raw[off], self.raw[off + 1]])
        } else {
            u16::from_le_bytes([self.raw[off], self.raw[off + 1]])
        };
        let (r, g, b) = match self.format {
            PaletteFormat::Xbgr444 => {
                let b4 = ((word >> 8) & 0x0F) as u8;
                let g4 = ((word >> 4) & 0x0F) as u8;
                let r4 = (word & 0x0F) as u8;
                ((r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4)
            }
            PaletteFormat::Xrgb555 => {
                let r5 = ((word >> 10) & 0x1F) as u8;
                let g5 = ((word >> 5) & 0x1F) as u8;
                let b5 = (word & 0x1F) as u8;
                ((r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2))
            }
        };
        self.rgba[index] = [r, g, b, 255];
    }

    fn rebuild_cache(&mut self) {
        for idx in 0..self.rgba.len() {
            self.update_entry(idx);
        }
    }

    #[inline]
    fn color(&self, index: u16) -> [u8; 4] {
        let i = usize::from(index);
        if i < self.rgba.len() { self.rgba[i] } else { [0, 0, 0, 255] }
    }
}

impl Stateful for PaletteRam {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DPAL", 1, |io, _| {
            self.raw.state(io);
            if io.loading() {
                self.rebuild_cache();
            }
        });
    }
}

#[derive(Clone)]
struct DecodedGfx {
    width: usize,
    height: usize,
    count: usize,
    count_pow2: bool,
    count_mask: usize,
    pixels: Vec<u8>,
    /// Per-tile bitmask: bit `y` is set if row `y` contains any pixel != 15.
    row_has_non_pen15: Vec<u32>,
}

impl DecodedGfx {
    fn from_pixels(width: usize, height: usize, count: usize, pixels: Vec<u8>) -> Self {
        let mut row_has_non_pen15 = vec![0u32; count];
        let tile_stride = width * height;
        for (tile, mask_slot) in row_has_non_pen15.iter_mut().enumerate() {
            let tbase = tile * tile_stride;
            let mut mask = 0u32;
            for y in 0..height {
                let row = &pixels[tbase + y * width..tbase + (y + 1) * width];
                if row.iter().any(|&p| p != 15) {
                    mask |= 1u32 << y;
                }
            }
            *mask_slot = mask;
        }
        Self {
            width,
            height,
            count,
            count_pow2: count.is_power_of_two(),
            count_mask: count.wrapping_sub(1),
            pixels,
            row_has_non_pen15,
        }
    }

    fn empty(width: usize, height: usize) -> Self {
        Self::from_pixels(width, height, 1, vec![0; width * height])
    }

    #[inline]
    fn wrap_tile(&self, code: usize) -> usize {
        if self.count_pow2 { code & self.count_mask } else { code % self.count }
    }

    #[inline]
    fn row_slice(&self, tile: usize, y: usize) -> &[u8] {
        let start = (tile * self.height + y) * self.width;
        &self.pixels[start..start + self.width]
    }
}

/// Decodes MAME `lastday_charlayout` (8x8, 4bpp split across halves of ROM).
fn decode_lastday_charlayout(rom: &[u8]) -> DecodedGfx {
    let half = rom.len() / 2;
    let count = half / 16;
    if count == 0 {
        return DecodedGfx::empty(8, 8);
    }
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let tbase = tile * 16;
        let pbase = tile * 64;
        for y in 0..8 {
            for sub in 0..2 {
                let off = tbase + y * 2 + sub;
                let lo = rom[off];
                let hi = rom[half + off];
                for k in 0..4 {
                    let p0 = (lo >> (7 - k)) & 1;
                    let p1 = (lo >> (3 - k)) & 1;
                    let p2 = (hi >> (7 - k)) & 1;
                    let p3 = (hi >> (3 - k)) & 1;
                    pixels[pbase + y * 8 + sub * 4 + k] = (p0 << 3) | (p1 << 2) | (p2 << 1) | p3;
                }
            }
        }
    }
    DecodedGfx::from_pixels(8, 8, count, pixels)
}

/// Decodes MAME `gfx_8x8x4_packed_msb` (8x8, 4bpp high nibble first).
fn decode_8x8_packed_msb(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 32;
    if count == 0 {
        return DecodedGfx::empty(8, 8);
    }
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let tbase = tile * 32;
        let pbase = tile * 64;
        for y in 0..8 {
            for bx in 0..4 {
                let b = rom[tbase + y * 4 + bx];
                pixels[pbase + y * 8 + bx * 2] = (b >> 4) & 0x0F;
                pixels[pbase + y * 8 + bx * 2 + 1] = b & 0x0F;
            }
        }
    }
    DecodedGfx::from_pixels(8, 8, count, pixels)
}

/// Decodes MAME `tilelayout` (32x32, 4bpp Dooyong planar 4-strip layout).
fn decode_tilelayout_32x32(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 512;
    if count == 0 {
        return DecodedGfx::empty(32, 32);
    }
    let mut pixels = vec![0u8; count * 1024];
    for tile in 0..count {
        let tbase = tile * 512;
        let pbase = tile * 1024;
        for strip in 0..4 {
            let sbase = tbase + strip * 128;
            let x0 = strip * 8;
            for y in 0..32 {
                let rbase = sbase + y * 4;
                let dst = pbase + y * 32 + x0;
                for sub in 0..2 {
                    let b0 = rom[rbase + sub * 2];
                    let b1 = rom[rbase + sub * 2 + 1];
                    for k in 0..4 {
                        let p0 = (b0 >> (7 - k)) & 1;
                        let p1 = (b0 >> (3 - k)) & 1;
                        let p2 = (b1 >> (7 - k)) & 1;
                        let p3 = (b1 >> (3 - k)) & 1;
                        pixels[dst + sub * 4 + k] = (p0 << 3) | (p1 << 2) | (p2 << 1) | p3;
                    }
                }
            }
        }
    }
    DecodedGfx::from_pixels(32, 32, count, pixels)
}

/// Decodes MAME `spritelayout` (16x16, 4bpp Dooyong planar 2-strip layout).
fn decode_spritelayout_16x16(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 128;
    if count == 0 {
        return DecodedGfx::empty(16, 16);
    }
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let tbase = tile * 128;
        let pbase = tile * 256;
        for strip in 0..2 {
            let sbase = tbase + strip * 64;
            let x0 = strip * 8;
            for y in 0..16 {
                let rbase = sbase + y * 4;
                let dst = pbase + y * 16 + x0;
                for sub in 0..2 {
                    let b0 = rom[rbase + sub * 2];
                    let b1 = rom[rbase + sub * 2 + 1];
                    for k in 0..4 {
                        let p0 = (b0 >> (7 - k)) & 1;
                        let p1 = (b0 >> (3 - k)) & 1;
                        let p2 = (b1 >> (7 - k)) & 1;
                        let p3 = (b1 >> (3 - k)) & 1;
                        pixels[dst + sub * 4 + k] = (p0 << 3) | (p1 << 2) | (p2 << 1) | p3;
                    }
                }
            }
        }
    }
    DecodedGfx::from_pixels(16, 16, count, pixels)
}

/// Decodes MAME `gfx_8x8x4_col_2x2_group_packed_msb` (16x16, 4bpp column-major packed MSB).
fn decode_16x16_col_2x2_packed_msb(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 128;
    if count == 0 {
        return DecodedGfx::empty(16, 16);
    }
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let tbase = tile * 128;
        let pbase = tile * 256;
        for strip in 0..2 {
            let sbase = tbase + strip * 64;
            let x0 = strip * 8;
            for y in 0..16 {
                let rbase = sbase + y * 4;
                let dst = pbase + y * 16 + x0;
                for bx in 0..4 {
                    let b = rom[rbase + bx];
                    pixels[dst + bx * 2] = (b >> 4) & 0x0F;
                    pixels[dst + bx * 2 + 1] = b & 0x0F;
                }
            }
        }
    }
    DecodedGfx::from_pixels(16, 16, count, pixels)
}

/// Extracts a slice of big-endian 16-bit words from a `ROM_REGION16_BE` byte buffer.
fn extract_tilerom_words(rom: &[u8], word_offset: usize, word_len: Option<usize>) -> Vec<u16> {
    let total_words = rom.len() / 2;
    let start = word_offset.min(total_words);
    let len = match word_len {
        Some(n) => n.min(total_words - start),
        None => total_words - start,
    };
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let off = (start + i) * 2;
        out.push(u16::from_be_bytes([rom[off], rom[off + 1]]));
    }
    out
}

// ---------------------------------------------------------------------------
// Dooyong ROM & RAM Tilemaps
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RomTilemapKind {
    /// 32x32 tiles, 8 rows; supports both legacy (`regs[6] & 0x20`) and Blue Hawk formats.
    Standard32,
    /// 32x32 tiles, 8 rows; Pop Bingo 11-bit code, color 0 (raw 4-bit pen output).
    PopBingo32,
    /// 16x16 tiles, 32 rows; R-Shark / Super-X 13-bit code + external color ROM.
    RShark16,
}

#[derive(Clone)]
struct RomTilemap {
    gfx: DecodedGfx,
    tilerom: Vec<u16>,
    colorrom: Vec<u8>,
    kind: RomTilemapKind,
    color_base: u16,
    transparent_pen: Option<u8>,
    regs: [u8; 8],
    palette_bank: u16,
}

impl RomTilemap {
    fn new(
        gfx: DecodedGfx,
        tilerom: Vec<u16>,
        colorrom: Vec<u8>,
        kind: RomTilemapKind,
        color_base: u16,
        transparent_pen: Option<u8>,
    ) -> Self {
        Self {
            gfx,
            tilerom,
            colorrom,
            kind,
            color_base,
            transparent_pen,
            regs: [0; 8],
            palette_bank: 0,
        }
    }

    fn reset(&mut self) {
        self.regs = [0; 8];
        self.palette_bank = 0;
    }

    #[inline]
    fn ctrl_w(&mut self, offset: usize, data: u8) {
        self.regs[offset & 7] = data;
    }

    #[inline]
    fn decode_tile(&self, tile_index: usize) -> (usize, u16, bool, bool) {
        let tmask = self.tilerom.len().saturating_sub(1);
        let attr = self.tilerom[tile_index & tmask];
        match self.kind {
            RomTilemapKind::Standard32 => {
                if (self.regs[6] & 0x20) != 0 {
                    let code = usize::from(((attr >> 15) << 9) | (attr & 0x01FF));
                    let color = ((attr >> 11) & 0x0F) | self.palette_bank;
                    let flipx = (attr & 0x0200) != 0;
                    let flipy = (attr & 0x0400) != 0;
                    (code, color, flipx, flipy)
                } else {
                    let code = usize::from(attr & 0x03FF);
                    let color = ((attr >> 10) & 0x0F) | self.palette_bank;
                    let flipx = (attr & 0x4000) != 0;
                    let flipy = (attr & 0x8000) != 0;
                    (code, color, flipx, flipy)
                }
            }
            RomTilemapKind::PopBingo32 => {
                let code = usize::from(attr & 0x07FF);
                let flipx = (attr & 0x4000) != 0;
                let flipy = (attr & 0x8000) != 0;
                (code, 0, flipx, flipy)
            }
            RomTilemapKind::RShark16 => {
                let code = usize::from(attr & 0x1FFF);
                let flipx = (attr & 0x4000) != 0;
                let flipy = (attr & 0x8000) != 0;
                let cmask = self.colorrom.len().saturating_sub(1);
                let raw_color =
                    if self.colorrom.is_empty() { 0 } else { self.colorrom[tile_index & cmask] };
                let color = u16::from(raw_color & 0x0F) | self.palette_bank;
                (code, color, flipx, flipy)
            }
        }
    }

    fn draw(
        &self,
        fb_idx: &mut [u16],
        prio_buf: &mut [u8],
        vis_y: usize,
        vis_h: usize,
        flip_screen: bool,
        prio_val: u8,
    ) {
        if (self.regs[6] & 0x10) != 0 || self.tilerom.is_empty() {
            return;
        }
        let tile_w = self.gfx.width;
        let tile_h = self.gfx.height;
        let tile_w_shift = tile_w.trailing_zeros();
        let tile_w_mask = tile_w - 1;
        let tile_h_shift = tile_h.trailing_zeros();
        let tile_h_mask = tile_h - 1;
        let rows = if matches!(self.kind, RomTilemapKind::RShark16) { 32 } else { 8 };
        let map_h_mask = rows * tile_h - 1;
        let scroll_x = (usize::from(self.regs[1]) << 8) | usize::from(self.regs[0]);
        let scroll_y = (usize::from(self.regs[4]) << 8) | usize::from(self.regs[3]);
        let x_base =
            if flip_screen { SCREEN_FULL_W - 1 - VIS_X + scroll_x } else { VIS_X + scroll_x };
        let transparent_pen = self.transparent_pen;
        let row_masks = &self.gfx.row_has_non_pen15;

        for vy in 0..vis_h {
            let sy_raw = vis_y + vy;
            let sy = if flip_screen { SCREEN_FULL_H - 1 - sy_raw } else { sy_raw };
            let world_y = (sy + scroll_y) & map_h_mask;
            let row = world_y >> tile_h_shift;
            let py_base = world_y & tile_h_mask;
            let dst_row = vy * VIS_W;
            let fb_line = &mut fb_idx[dst_row..dst_row + VIS_W];
            let prio_line = &mut prio_buf[dst_row..dst_row + VIS_W];

            let mut vx = 0usize;
            while vx < VIS_W {
                let world_x = if flip_screen { x_base - vx } else { x_base + vx };
                let col = world_x >> tile_w_shift;
                let px0 = world_x & tile_w_mask;
                let span = if flip_screen {
                    (px0 + 1).min(VIS_W - vx)
                } else {
                    (tile_w - px0).min(VIS_W - vx)
                };

                let (code, color, flipx, flipy) = self.decode_tile(col * rows + row);
                let tile = self.gfx.wrap_tile(code);
                let tile_py = if flipy { tile_h - 1 - py_base } else { py_base };

                if transparent_pen == Some(15) && (row_masks[tile] & (1u32 << tile_py)) == 0 {
                    vx += span;
                    continue;
                }

                let tile_pal_base = self.color_base + color * 16;
                let tile_row = self.gfx.row_slice(tile, tile_py);
                let reverse = flip_screen ^ flipx;
                let start_px = if flipx { tile_w - 1 - px0 } else { px0 };
                let fb_span = &mut fb_line[vx..vx + span];

                match transparent_pen {
                    None => {
                        if !reverse {
                            let src = &tile_row[start_px..start_px + span];
                            for (dst, &pen) in fb_span.iter_mut().zip(src.iter()) {
                                *dst = tile_pal_base + u16::from(pen);
                            }
                        } else {
                            let src = &tile_row[start_px + 1 - span..=start_px];
                            for (dst, &pen) in fb_span.iter_mut().zip(src.iter().rev()) {
                                *dst = tile_pal_base + u16::from(pen);
                            }
                        }
                        if prio_val != 0 {
                            for pri in &mut prio_line[vx..vx + span] {
                                *pri |= prio_val;
                            }
                        }
                    }
                    Some(tp) => {
                        if prio_val != 0 {
                            let prio_span = &mut prio_line[vx..vx + span];
                            if !reverse {
                                let src = &tile_row[start_px..start_px + span];
                                for ((dst, pri), &pen) in
                                    fb_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter())
                                {
                                    if pen != tp {
                                        *dst = tile_pal_base + u16::from(pen);
                                        *pri |= prio_val;
                                    }
                                }
                            } else {
                                let src = &tile_row[start_px + 1 - span..=start_px];
                                for ((dst, pri), &pen) in fb_span
                                    .iter_mut()
                                    .zip(prio_span.iter_mut())
                                    .zip(src.iter().rev())
                                {
                                    if pen != tp {
                                        *dst = tile_pal_base + u16::from(pen);
                                        *pri |= prio_val;
                                    }
                                }
                            }
                        } else if !reverse {
                            let src = &tile_row[start_px..start_px + span];
                            for (dst, &pen) in fb_span.iter_mut().zip(src.iter()) {
                                if pen != tp {
                                    *dst = tile_pal_base + u16::from(pen);
                                }
                            }
                        } else {
                            let src = &tile_row[start_px + 1 - span..=start_px];
                            for (dst, &pen) in fb_span.iter_mut().zip(src.iter().rev()) {
                                if pen != tp {
                                    *dst = tile_pal_base + u16::from(pen);
                                }
                            }
                        }
                    }
                }
                vx += span;
            }
        }
    }

    /// Renders raw 4-bit tile pens into a scratch buffer (for Pop Bingo's combined BG layer).
    fn draw_raw_pens(&self, out_pens: &mut [u8], vis_y: usize, vis_h: usize, flip_screen: bool) {
        out_pens.fill(0);
        if (self.regs[6] & 0x10) != 0 || self.tilerom.is_empty() {
            return;
        }
        let tile_w = self.gfx.width;
        let tile_h = self.gfx.height;
        let tile_w_shift = tile_w.trailing_zeros();
        let tile_w_mask = tile_w - 1;
        let tile_h_shift = tile_h.trailing_zeros();
        let tile_h_mask = tile_h - 1;
        let rows = 8usize;
        let map_h_mask = rows * tile_h - 1;
        let scroll_x = (usize::from(self.regs[1]) << 8) | usize::from(self.regs[0]);
        let scroll_y = (usize::from(self.regs[4]) << 8) | usize::from(self.regs[3]);
        let x_base =
            if flip_screen { SCREEN_FULL_W - 1 - VIS_X + scroll_x } else { VIS_X + scroll_x };

        for vy in 0..vis_h {
            let sy_raw = vis_y + vy;
            let sy = if flip_screen { SCREEN_FULL_H - 1 - sy_raw } else { sy_raw };
            let world_y = (sy + scroll_y) & map_h_mask;
            let row = world_y >> tile_h_shift;
            let py_base = world_y & tile_h_mask;
            let dst_row = vy * VIS_W;
            let out_line = &mut out_pens[dst_row..dst_row + VIS_W];

            let mut vx = 0usize;
            while vx < VIS_W {
                let world_x = if flip_screen { x_base - vx } else { x_base + vx };
                let col = world_x >> tile_w_shift;
                let px0 = world_x & tile_w_mask;
                let span = if flip_screen {
                    (px0 + 1).min(VIS_W - vx)
                } else {
                    (tile_w - px0).min(VIS_W - vx)
                };

                let (code, _color, flipx, flipy) = self.decode_tile(col * rows + row);
                let tile = self.gfx.wrap_tile(code);
                let tile_py = if flipy { tile_h - 1 - py_base } else { py_base };
                let tile_row = self.gfx.row_slice(tile, tile_py);
                let reverse = flip_screen ^ flipx;
                let start_px = if flipx { tile_w - 1 - px0 } else { px0 };
                let out_span = &mut out_line[vx..vx + span];

                if !reverse {
                    let src = &tile_row[start_px..start_px + span];
                    for (dst, &pen) in out_span.iter_mut().zip(src.iter()) {
                        *dst = pen & 0x0F;
                    }
                } else {
                    let src = &tile_row[start_px + 1 - span..=start_px];
                    for (dst, &pen) in out_span.iter_mut().zip(src.iter().rev()) {
                        *dst = pen & 0x0F;
                    }
                }
                vx += span;
            }
        }
    }
}

impl Stateful for RomTilemap {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DRTM", 1, |io, _| {
            self.regs.state(io);
            self.palette_bank.state(io);
        });
    }
}

#[derive(Clone)]
struct RamTilemap {
    gfx: DecodedGfx,
    tileram: Vec<u16>,
    palette_bank: u16,
}

impl RamTilemap {
    fn new(gfx: DecodedGfx) -> Self {
        Self { gfx, tileram: vec![0; 64 * 32], palette_bank: 0 }
    }

    fn reset(&mut self) {
        self.tileram.fill(0);
        self.palette_bank = 0;
    }

    #[inline]
    fn read_lastday(&self, offset: usize) -> u8 {
        let idx = offset & 0x07FF;
        let word = self.tileram[idx];
        if (offset & 0x0800) != 0 { (word >> 8) as u8 } else { word as u8 }
    }

    #[inline]
    fn write_lastday(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x07FF;
        if (offset & 0x0800) != 0 {
            self.tileram[idx] = (self.tileram[idx] & 0x00FF) | (u16::from(data) << 8);
        } else {
            self.tileram[idx] = (self.tileram[idx] & 0xFF00) | u16::from(data);
        }
    }

    #[inline]
    fn read_bluehawk(&self, offset: usize) -> u8 {
        let idx = (offset >> 1) & 0x07FF;
        let word = self.tileram[idx];
        if (offset & 1) != 0 { (word >> 8) as u8 } else { word as u8 }
    }

    #[inline]
    fn write_bluehawk(&mut self, offset: usize, data: u8) {
        let idx = (offset >> 1) & 0x07FF;
        if (offset & 1) != 0 {
            self.tileram[idx] = (self.tileram[idx] & 0x00FF) | (u16::from(data) << 8);
        } else {
            self.tileram[idx] = (self.tileram[idx] & 0xFF00) | u16::from(data);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(
        &self,
        fb_idx: &mut [u16],
        prio_buf: &mut [u8],
        vis_y: usize,
        vis_h: usize,
        flip_screen: bool,
        scrolly: i32,
        prio_val: u8,
    ) {
        const VIS_COLS: usize = VIS_W / 8;
        const FIRST_COL: usize = VIS_X / 8;
        const FLIP_FIRST_COL: usize = (SCREEN_FULL_W - 1 - VIS_X) / 8;

        let row_masks = &self.gfx.row_has_non_pen15;
        let pal_bank = self.palette_bank;

        for vy in 0..vis_h {
            let sy_raw = vis_y + vy;
            let sy = if flip_screen { SCREEN_FULL_H - 1 - sy_raw } else { sy_raw };
            let world_y = ((sy as i32).wrapping_add(scrolly) as usize) & 0xFF;
            let row = world_y >> 3;
            let py = world_y & 7;
            let py_bit = 1u32 << py;
            let dst_row = vy * VIS_W;
            let fb_line = &mut fb_idx[dst_row..dst_row + VIS_W];
            let prio_line = &mut prio_buf[dst_row..dst_row + VIS_W];

            for col_i in 0..VIS_COLS {
                let col = if flip_screen { FLIP_FIRST_COL - col_i } else { FIRST_COL + col_i };
                let attr = self.tileram[col * 32 + row];
                let tile = self.gfx.wrap_tile(usize::from(attr & 0x0FFF));
                if (row_masks[tile] & py_bit) == 0 {
                    continue;
                }
                let pal_base = (((attr >> 12) & 0x0F) | pal_bank) * 16;
                let tile_row = self.gfx.row_slice(tile, py);
                let vx = col_i * 8;
                let fb_span = &mut fb_line[vx..vx + 8];

                if prio_val != 0 {
                    let prio_span = &mut prio_line[vx..vx + 8];
                    if !flip_screen {
                        for ((dst, pri), &pen) in
                            fb_span.iter_mut().zip(prio_span.iter_mut()).zip(tile_row.iter())
                        {
                            if pen != 15 {
                                *dst = pal_base + u16::from(pen);
                                *pri |= prio_val;
                            }
                        }
                    } else {
                        for ((dst, pri), &pen) in
                            fb_span.iter_mut().zip(prio_span.iter_mut()).zip(tile_row.iter().rev())
                        {
                            if pen != 15 {
                                *dst = pal_base + u16::from(pen);
                                *pri |= prio_val;
                            }
                        }
                    }
                } else if !flip_screen {
                    for (dst, &pen) in fb_span.iter_mut().zip(tile_row.iter()) {
                        if pen != 15 {
                            *dst = pal_base + u16::from(pen);
                        }
                    }
                } else {
                    for (dst, &pen) in fb_span.iter_mut().zip(tile_row.iter().rev()) {
                        if pen != 15 {
                            *dst = pal_base + u16::from(pen);
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for RamTilemap {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DTXM", 1, |io, _| {
            self.tileram.state(io);
            self.palette_bank.state(io);
        });
    }
}

/// Blits a single 16x16 sprite tile into the visible indexed framebuffer with MAME priority masking.
#[allow(clippy::too_many_arguments)]
fn draw_sprite_tile(
    gfx: &DecodedGfx,
    fb_idx: &mut [u16],
    prio_buf: &mut [u8],
    vis_y: usize,
    vis_h: usize,
    code: usize,
    pal_base: u16,
    flipx: bool,
    flipy: bool,
    sx: i32,
    sy: i32,
    pmask: u32,
) {
    let min_x = VIS_X as i32;
    let max_x = (VIS_X + VIS_W) as i32;
    let min_y = vis_y as i32;
    let max_y = (vis_y + vis_h) as i32;

    if sx + 16 <= min_x || sx >= max_x || sy + 16 <= min_y || sy >= max_y {
        return;
    }

    let tile = gfx.wrap_tile(code);
    let row_mask = gfx.row_has_non_pen15[tile];
    if row_mask == 0 {
        return;
    }

    let y_start = (min_y - sy).max(0) as usize;
    let y_end = (max_y - sy).min(16) as usize;
    let x_start = (min_x - sx).max(0) as usize;
    let x_end = (max_x - sx).min(16) as usize;
    let x_span = x_end - x_start;
    let dst_x0 = (sx + x_start as i32 - min_x) as usize;

    for ty in y_start..y_end {
        let py = if flipy { 15 - ty } else { ty };
        if (row_mask & (1u32 << py)) == 0 {
            continue;
        }
        let tile_row = gfx.row_slice(tile, py);
        let vy = (sy + ty as i32 - min_y) as usize;
        let dst_start = vy * VIS_W + dst_x0;
        let fb_span = &mut fb_idx[dst_start..dst_start + x_span];
        let prio_span = &mut prio_buf[dst_start..dst_start + x_span];

        if !flipx {
            let src = &tile_row[x_start..x_end];
            for ((dst, pri), &pen) in fb_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter()) {
                if pen != 15 {
                    if ((1u32 << (*pri & 0x1F)) & pmask) == 0 {
                        *dst = pal_base + u16::from(pen);
                    }
                    *pri = 31;
                }
            }
        } else {
            let src = &tile_row[16 - x_end..16 - x_start];
            for ((dst, pri), &pen) in
                fb_span.iter_mut().zip(prio_span.iter_mut()).zip(src.iter().rev())
            {
                if pen != 15 {
                    if ((1u32 << (*pri & 0x1F)) & pmask) == 0 {
                        *dst = pal_base + u16::from(pen);
                    }
                    *pri = 31;
                }
            }
        }
    }
}

fn blit_palette_to_fb(fb_idx: &[u16], palette: &PaletteRam, fb: &mut Framebuffer) {
    let dst = fb.rgba_mut();
    for (&pal_idx, dst_px) in fb_idx.iter().zip(dst.as_chunks_mut::<4>().0.iter_mut()) {
        *dst_px = palette.color(pal_idx);
    }
}

// ---------------------------------------------------------------------------
// Shared Audio Subsystem (Z80 + Dual YM2203 OR YM2151 + OKI6295)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ym2203SoundMap {
    LastDay,
    Pollux,
}

#[derive(Clone)]
enum SoundHardware {
    DualYm2203 {
        ym1: Ym2203,
        ym2: Ym2203,
        ym_clock_hz: u64,
        map: Ym2203SoundMap,
        ym1_accum: u64,
        ym2_accum: u64,
        ym1_buf: Vec<i16>,
        ym2_buf: Vec<i16>,
    },
    Ym2151Oki {
        ym: Ym2151,
        oki: Oki6295,
        ym_clock_hz: u64,
        oki_clock_hz: u64,
        oki_rom: Vec<u8>,
        ym_accum: u64,
        oki_accum: u64,
        ym_buf: Vec<i16>,
        oki_buf: Vec<i16>,
    },
}

struct DooyongAudio {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    ram: [u8; 0x800],
    z80_clock_hz: u64,
    latch: u8,
    last_sync_cycle: u64,
    hw: SoundHardware,
    mixer: AudioMixer,
    render_audio: bool,
}

impl DooyongAudio {
    fn new_dual_ym2203(
        rom: Vec<u8>,
        z80_clock_hz: u64,
        ym_clock_hz: u64,
        map: Ym2203SoundMap,
    ) -> Self {
        let mut ym1 = Ym2203::new();
        let mut ym2 = Ym2203::new();
        ym1.set_port_a(0);
        ym2.set_port_a(0);
        Self {
            cpu: crate::z80::power_on(),
            rom,
            ram: [0; 0x800],
            z80_clock_hz,
            latch: 0,
            last_sync_cycle: 0,
            hw: SoundHardware::DualYm2203 {
                ym1,
                ym2,
                ym_clock_hz,
                map,
                ym1_accum: 0,
                ym2_accum: 0,
                ym1_buf: Vec::with_capacity(2048),
                ym2_buf: Vec::with_capacity(2048),
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            render_audio: true,
        }
    }

    fn new_ym2151_oki(
        rom: Vec<u8>,
        oki_rom: Vec<u8>,
        z80_clock_hz: u64,
        ym_clock_hz: u64,
        oki_clock_hz: u64,
    ) -> Self {
        Self {
            cpu: crate::z80::power_on(),
            rom,
            ram: [0; 0x800],
            z80_clock_hz,
            latch: 0,
            last_sync_cycle: 0,
            hw: SoundHardware::Ym2151Oki {
                ym: Ym2151::new(),
                oki: Oki6295::new(true), // PIN7_HIGH -> clock / 132
                ym_clock_hz,
                oki_clock_hz,
                oki_rom,
                ym_accum: 0,
                oki_accum: 0,
                ym_buf: Vec::with_capacity(4096),
                oki_buf: Vec::with_capacity(512),
            },
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            render_audio: true,
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.latch = 0;
        self.last_sync_cycle = 0;
        self.mixer.reset();
        match &mut self.hw {
            SoundHardware::DualYm2203 {
                ym1, ym2, ym1_accum, ym2_accum, ym1_buf, ym2_buf, ..
            } => {
                ym1.reset();
                ym2.reset();
                ym1.set_port_a(0);
                ym2.set_port_a(0);
                *ym1_accum = 0;
                *ym2_accum = 0;
                ym1_buf.clear();
                ym2_buf.clear();
            }
            SoundHardware::Ym2151Oki { ym, oki, ym_accum, oki_accum, ym_buf, oki_buf, .. } => {
                ym.reset();
                oki.reset();
                oki.set_pin7(true);
                *ym_accum = 0;
                *oki_accum = 0;
                ym_buf.clear();
                oki_buf.clear();
            }
        }
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        match &mut self.hw {
            SoundHardware::DualYm2203 { ym1_buf, ym2_buf, .. } => {
                ym1_buf.clear();
                ym2_buf.clear();
            }
            SoundHardware::Ym2151Oki { ym_buf, oki_buf, .. } => {
                ym_buf.clear();
                oki_buf.clear();
            }
        }
    }

    fn run_until(&mut self, target_cycle: u64) {
        let mut bus = AudioZ80Bus {
            rom: &self.rom,
            ram: &mut self.ram,
            z80_clock_hz: self.z80_clock_hz,
            latch: self.latch,
            last_sync_cycle: &mut self.last_sync_cycle,
            hw: &mut self.hw,
            render_audio: self.render_audio,
        };
        self.cpu.run(&mut bus, target_cycle);
        bus.sync_to(target_cycle);
    }

    fn finish_frame(&mut self) {
        if !self.render_audio {
            return;
        }
        self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
        match &self.hw {
            SoundHardware::DualYm2203 { ym1_buf, ym2_buf, .. } => {
                self.mixer.mix_resampled_mono(ym1_buf, DOUBLE);
                self.mixer.mix_resampled_mono(ym2_buf, DOUBLE);
            }
            SoundHardware::Ym2151Oki { ym_buf, oki_buf, .. } => {
                self.mixer.mix_resampled_sum(ym_buf, route(0.35, YM2151));
                self.mixer.mix_resampled_mono(oki_buf, route(0.42, MSM6295));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    #[inline]
    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for DooyongAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DAUD", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.latch.state(io);
            self.last_sync_cycle.state(io);
            match &mut self.hw {
                SoundHardware::DualYm2203 {
                    ym1,
                    ym2,
                    ym1_accum,
                    ym2_accum,
                    ym1_buf,
                    ym2_buf,
                    ..
                } => {
                    ym1.state(io);
                    ym2.state(io);
                    ym1_accum.state(io);
                    ym2_accum.state(io);
                    if io.loading() {
                        ym1.set_port_a(0);
                        ym2.set_port_a(0);
                        ym1_buf.clear();
                        ym2_buf.clear();
                    }
                }
                SoundHardware::Ym2151Oki {
                    ym, oki, ym_accum, oki_accum, ym_buf, oki_buf, ..
                } => {
                    ym.state(io);
                    oki.state(io);
                    ym_accum.state(io);
                    oki_accum.state(io);
                    if io.loading() {
                        ym_buf.clear();
                        oki_buf.clear();
                    }
                }
            }
            self.mixer.state(io);
        });
    }
}

struct AudioZ80Bus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    z80_clock_hz: u64,
    latch: u8,
    last_sync_cycle: &'a mut u64,
    hw: &'a mut SoundHardware,
    render_audio: bool,
}

impl AudioZ80Bus<'_> {
    fn sync_to(&mut self, at: u64) {
        if at <= *self.last_sync_cycle {
            return;
        }
        let dt = at - *self.last_sync_cycle;
        *self.last_sync_cycle = at;
        let z80_clk = self.z80_clock_hz;

        match self.hw {
            SoundHardware::DualYm2203 {
                ym1,
                ym2,
                ym_clock_hz,
                ym1_accum,
                ym2_accum,
                ym1_buf,
                ym2_buf,
                ..
            } => {
                let add = dt.saturating_mul(*ym_clock_hz);
                *ym1_accum = ym1_accum.saturating_add(add);
                let step1 = z80_clk * u64::from(ym1.clocks_per_sample());
                while *ym1_accum >= step1 {
                    *ym1_accum -= step1;
                    if self.render_audio {
                        ym1_buf.push(half(
                            ym1.step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                        ));
                    } else {
                        ym1.step_timers_only(1);
                    }
                }

                *ym2_accum = ym2_accum.saturating_add(add);
                let step2 = z80_clk * u64::from(ym2.clocks_per_sample());
                while *ym2_accum >= step2 {
                    *ym2_accum -= step2;
                    if self.render_audio {
                        ym2_buf.push(half(
                            ym2.step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                        ));
                    } else {
                        ym2.step_timers_only(1);
                    }
                }
            }
            SoundHardware::Ym2151Oki {
                ym,
                oki,
                ym_clock_hz,
                oki_clock_hz,
                oki_rom,
                ym_accum,
                oki_accum,
                ym_buf,
                oki_buf,
            } => {
                *ym_accum = ym_accum.saturating_add(dt.saturating_mul(*ym_clock_hz));
                let ym_step = z80_clk * u64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
                while *ym_accum >= ym_step {
                    *ym_accum -= ym_step;
                    if self.render_audio {
                        let (l, r) = ym.step_sample();
                        ym_buf.push(l);
                        ym_buf.push(r);
                    } else {
                        ym.step_timers_only(1);
                    }
                }

                *oki_accum = oki_accum.saturating_add(dt.saturating_mul(*oki_clock_hz));
                let oki_step = z80_clk * u64::from(oki.clocks_per_sample());
                while *oki_accum >= oki_step {
                    *oki_accum -= oki_step;
                    let sample = oki.step_sample(oki_rom);
                    if self.render_audio {
                        oki_buf.push(sample);
                    }
                }
            }
        }
    }

    #[inline]
    fn ym_irq(&self) -> bool {
        match &*self.hw {
            SoundHardware::DualYm2203 { ym1, ym2, .. } => ym1.irq() || ym2.irq(),
            SoundHardware::Ym2151Oki { ym, .. } => ym.irq(),
        }
    }
}

impl Z80Bus for AudioZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.hw {
            SoundHardware::DualYm2203 { map: Ym2203SoundMap::LastDay, .. } => match address {
                0x0000..=0x7FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xC000..=0xC7FF => self.ram[usize::from(address & 0x07FF)],
                0xC800 => self.latch,
                0xF000..=0xF003 => {
                    self.sync_to(at);
                    if let SoundHardware::DualYm2203 { ym1, ym2, .. } = self.hw {
                        if address < 0xF002 {
                            ym1.read_port((address & 1) as u8)
                        } else {
                            ym2.read_port((address & 1) as u8)
                        }
                    } else {
                        0xFF
                    }
                }
                _ => 0xFF,
            },
            SoundHardware::DualYm2203 { map: Ym2203SoundMap::Pollux, .. } => match address {
                0x0000..=0xEFFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xF000..=0xF7FF => self.ram[usize::from(address & 0x07FF)],
                0xF800 => self.latch,
                0xF802..=0xF805 => {
                    self.sync_to(at);
                    if let SoundHardware::DualYm2203 { ym1, ym2, .. } = self.hw {
                        if address < 0xF804 {
                            ym1.read_port((address & 1) as u8)
                        } else {
                            ym2.read_port((address & 1) as u8)
                        }
                    } else {
                        0xFF
                    }
                }
                _ => 0xFF,
            },
            SoundHardware::Ym2151Oki { .. } => match address {
                0x0000..=0xEFFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xF000..=0xF7FF => self.ram[usize::from(address & 0x07FF)],
                0xF800 => self.latch,
                0xF808..=0xF809 => {
                    self.sync_to(at);
                    if let SoundHardware::Ym2151Oki { ym, .. } = self.hw {
                        ym.read_port((address & 1) as u8)
                    } else {
                        0xFF
                    }
                }
                0xF80A => {
                    self.sync_to(at);
                    if let SoundHardware::Ym2151Oki { oki, .. } = self.hw {
                        oki.read_status()
                    } else {
                        0xFF
                    }
                }
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.hw {
            SoundHardware::DualYm2203 { map: Ym2203SoundMap::LastDay, .. } => match address {
                0xC000..=0xC7FF => self.ram[usize::from(address & 0x07FF)] = value,
                0xF000..=0xF003 => {
                    self.sync_to(at);
                    if let SoundHardware::DualYm2203 { ym1, ym2, .. } = self.hw {
                        if address < 0xF002 {
                            ym1.write_port((address & 1) as u8, value);
                        } else {
                            ym2.write_port((address & 1) as u8, value);
                        }
                    }
                }
                _ => {}
            },
            SoundHardware::DualYm2203 { map: Ym2203SoundMap::Pollux, .. } => match address {
                0xF000..=0xF7FF => self.ram[usize::from(address & 0x07FF)] = value,
                0xF802..=0xF805 => {
                    self.sync_to(at);
                    if let SoundHardware::DualYm2203 { ym1, ym2, .. } = self.hw {
                        if address < 0xF804 {
                            ym1.write_port((address & 1) as u8, value);
                        } else {
                            ym2.write_port((address & 1) as u8, value);
                        }
                    }
                }
                _ => {}
            },
            SoundHardware::Ym2151Oki { .. } => match address {
                0xF000..=0xF7FF => self.ram[usize::from(address & 0x07FF)] = value,
                0xF808..=0xF809 => {
                    self.sync_to(at);
                    if let SoundHardware::Ym2151Oki { ym, .. } = self.hw {
                        ym.write_port((address & 1) as u8, value);
                    }
                }
                0xF80A => {
                    self.sync_to(at);
                    if let SoundHardware::Ym2151Oki { oki, oki_rom, .. } = self.hw {
                        oki.write(value, oki_rom);
                    }
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_to(at);
        self.ym_irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.sync_to(at);
        if self.ym_irq() {
            return at;
        }
        let z80_clk = self.z80_clock_hz;
        match self.hw {
            SoundHardware::DualYm2203 { ym1, ym2, ym_clock_hz, ym1_accum, ym2_accum, .. } => {
                let mut soonest = u64::MAX;
                if (ym1.timer_ctrl & 0x03) != 0 {
                    let step = z80_clk * u64::from(ym1.clocks_per_sample());
                    let rem = step.saturating_sub(*ym1_accum);
                    let dt = rem.div_ceil(*ym_clock_hz).max(1);
                    soonest = soonest.min(at.saturating_add(dt));
                }
                if (ym2.timer_ctrl & 0x03) != 0 {
                    let step = z80_clk * u64::from(ym2.clocks_per_sample());
                    let rem = step.saturating_sub(*ym2_accum);
                    let dt = rem.div_ceil(*ym_clock_hz).max(1);
                    soonest = soonest.min(at.saturating_add(dt));
                }
                soonest
            }
            SoundHardware::Ym2151Oki { ym, ym_clock_hz, ym_accum, .. } => {
                if (ym.timer_ctrl & 0x03) != 0 {
                    let step = z80_clk * u64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
                    let rem = step.saturating_sub(*ym_accum);
                    let dt = rem.div_ceil(*ym_clock_hz).max(1);
                    at.saturating_add(dt)
                } else {
                    u64::MAX
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Input Helpers
// ---------------------------------------------------------------------------

#[inline]
fn encode_player_bits(pad: ArcadePad, num_buttons: u8) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if num_buttons >= 3 && pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    if num_buttons >= 4 && pad.has(ArcadePad::BTN4) {
        v &= !0x80;
    }
    v
}

#[inline]
fn apply_difficulty_dswb(mut dswb: u8, difficulty: Difficulty) -> u8 {
    let bits = match difficulty {
        Difficulty::Default => return dswb,
        Difficulty::Easiest | Difficulty::Easy => 0x08,
        Difficulty::Normal => 0x0C,
        Difficulty::Hard => 0x04,
        Difficulty::Hardest => 0x00,
    };
    dswb = (dswb & !0x0C) | bits;
    dswb
}

#[inline]
fn compute_dswa(
    default_dswa: u8,
    config: &DriverConfig,
    input: &FrameInput,
    is_superx: bool,
) -> u8 {
    let mut v = if input.dip_a != 0 {
        input.dip_a
    } else if config.dip_a != 0 {
        config.dip_a
    } else {
        default_dswa
    };
    if !is_superx && (input.service_active || input.pads[0].has(ArcadePad::TEST)) {
        v &= !0x01;
    }
    v
}

#[inline]
fn compute_dswb(default_dswb: u8, config: &DriverConfig, input: &FrameInput) -> u8 {
    if input.dip_b != 0 {
        input.dip_b
    } else if config.dip_b != 0 {
        config.dip_b
    } else {
        apply_difficulty_dswb(default_dswb, config.difficulty)
    }
}

// ---------------------------------------------------------------------------
// Dooyong Z80 Board Driver (lastday, gulfstrm, pollux, flytiger, bluehawk, primella/gundl94/sadari)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Z80Variant {
    LastDay,
    Gulfstrm,
    Pollux,
    FlyTiger,
    BlueHawk,
    Primella,
}

struct DooyongZ80Board {
    desc: &'static RomSetDesc,
    variant: Z80Variant,
    is_sadari: bool,
    config: DriverConfig,
    vis_y: usize,
    vis_h: usize,

    main_cpu: Z80Cpu,
    main_rom: Vec<u8>,
    work_ram: [u8; 0x1000],
    scratch_ram: [u8; 0x0400],
    spriteram: [u8; 0x1000],
    spriteram_buf: [u8; 0x1000],
    palette: PaletteRam,
    bg0: RomTilemap,
    fg0: RomTilemap,
    fg1: Option<RomTilemap>,
    tx: RamTilemap,
    sprite_gfx: Option<DecodedGfx>,

    rom_bank: u8,
    flip_screen: bool,
    sprites_disabled: bool,
    palette_bank: u8,
    flytiger_pri: bool,
    tx_pri: bool,
    vblank_irq_pending: bool,
    in_vblank: bool,
    frame_count: u64,

    audio: DooyongAudio,
    fb_idx: Vec<u16>,
    prio_buf: Vec<u8>,
    fb: Framebuffer,
}

fn z80_variant_for(shortname: &str) -> Z80Variant {
    if shortname.starts_with("lastday") || shortname == "ddaydoo" {
        Z80Variant::LastDay
    } else if shortname.starts_with("gulfstrm") {
        Z80Variant::Gulfstrm
    } else if shortname.starts_with("pollux") {
        Z80Variant::Pollux
    } else if shortname.starts_with("flytiger") {
        Z80Variant::FlyTiger
    } else if shortname.starts_with("bluehawk") {
        Z80Variant::BlueHawk
    } else {
        Z80Variant::Primella
    }
}

fn create_z80_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = z80_variant_for(rom_set.desc.shortname);
    let is_sadari = rom_set.desc.shortname == "sadari";

    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x20000 {
        main_rom.resize(0x20000, 0);
    }

    let raw_audio = rom_set.require_region("audiocpu")?;
    let audio_rom = if variant == Z80Variant::LastDay && raw_audio.len() >= 0x10000 {
        // MAME ROM_LOAD(0, 0x8000) + ROM_CONTINUE(0, 0x8000): active 32KB is second half.
        raw_audio[0x8000..0x10000].to_vec()
    } else {
        raw_audio.to_vec()
    };

    let audio = match variant {
        Z80Variant::LastDay => {
            DooyongAudio::new_dual_ym2203(audio_rom, 4_000_000, 4_000_000, Ym2203SoundMap::LastDay)
        }
        Z80Variant::Gulfstrm => {
            DooyongAudio::new_dual_ym2203(audio_rom, 8_000_000, 1_500_000, Ym2203SoundMap::LastDay)
        }
        Z80Variant::Pollux => {
            DooyongAudio::new_dual_ym2203(audio_rom, 4_000_000, 1_500_000, Ym2203SoundMap::Pollux)
        }
        Z80Variant::FlyTiger | Z80Variant::BlueHawk => {
            let oki_rom = rom_set.require_region("oki")?.to_vec();
            DooyongAudio::new_ym2151_oki(audio_rom, oki_rom, 4_000_000, 3_579_545, 1_000_000)
        }
        Z80Variant::Primella => {
            let oki_rom = rom_set.require_region("oki")?.to_vec();
            DooyongAudio::new_ym2151_oki(audio_rom, oki_rom, 4_000_000, 4_000_000, 1_000_000)
        }
    };

    let raw_tx = rom_set.require_region("tx")?;
    let tx_gfx = match variant {
        Z80Variant::LastDay | Z80Variant::Gulfstrm => {
            let active = if raw_tx.len() >= 0x10000 { &raw_tx[0x8000..0x10000] } else { raw_tx };
            decode_lastday_charlayout(active)
        }
        Z80Variant::Pollux | Z80Variant::FlyTiger => {
            // MAME ROM_LOAD(0x8000, 0x8000) + ROM_CONTINUE(0x0000, 0x8000): halves swapped.
            let mut swapped = vec![0u8; raw_tx.len()];
            if raw_tx.len() >= 0x10000 {
                swapped[..0x8000].copy_from_slice(&raw_tx[0x8000..0x10000]);
                swapped[0x8000..0x10000].copy_from_slice(&raw_tx[..0x8000]);
            } else {
                swapped.copy_from_slice(raw_tx);
            }
            decode_lastday_charlayout(&swapped)
        }
        Z80Variant::BlueHawk | Z80Variant::Primella => decode_8x8_packed_msb(raw_tx),
    };

    let bg0_rom = rom_set.require_region("bg0")?;
    let fg0_rom = rom_set.require_region("fg0")?;
    let bg0_gfx = decode_tilelayout_32x32(bg0_rom);
    let fg0_gfx = decode_tilelayout_32x32(fg0_rom);

    let (bg0_tilerom, fg0_tilerom, bg0_transp) = match variant {
        Z80Variant::LastDay | Z80Variant::Gulfstrm | Z80Variant::Pollux => {
            let bg_tm = rom_set.require_region("bg0_tmap")?;
            let fg_tm = rom_set.require_region("fg0_tmap")?;
            (extract_tilerom_words(bg_tm, 0, None), extract_tilerom_words(fg_tm, 0, None), None)
        }
        Z80Variant::BlueHawk => (
            extract_tilerom_words(bg0_rom, 0x3C000, Some(0x4000)),
            extract_tilerom_words(fg0_rom, 0x3C000, Some(0x4000)),
            None,
        ),
        Z80Variant::FlyTiger => (
            extract_tilerom_words(bg0_rom, 0x3C000, Some(0x4000)),
            extract_tilerom_words(fg0_rom, 0x3C000, Some(0x4000)),
            Some(15),
        ),
        Z80Variant::Primella => {
            let bg_off = (bg0_rom.len() / 2).saturating_sub(0x4000);
            let fg_off = (fg0_rom.len() / 2).saturating_sub(0x4000);
            (
                extract_tilerom_words(bg0_rom, bg_off, Some(0x4000)),
                extract_tilerom_words(fg0_rom, fg_off, Some(0x4000)),
                None,
            )
        }
    };

    let bg0 = RomTilemap::new(
        bg0_gfx,
        bg0_tilerom,
        Vec::new(),
        RomTilemapKind::Standard32,
        768,
        bg0_transp,
    );
    let fg0 = RomTilemap::new(
        fg0_gfx,
        fg0_tilerom,
        Vec::new(),
        RomTilemapKind::Standard32,
        512,
        Some(15),
    );

    let fg1 = if variant == Z80Variant::BlueHawk {
        let fg1_rom = rom_set.require_region("fg1")?;
        let fg1_gfx = decode_tilelayout_32x32(fg1_rom);
        let fg1_tilerom = extract_tilerom_words(fg1_rom, 0x1C000, Some(0x4000));
        Some(RomTilemap::new(
            fg1_gfx,
            fg1_tilerom,
            Vec::new(),
            RomTilemapKind::Standard32,
            0,
            Some(15),
        ))
    } else {
        None
    };

    let sprite_gfx = if variant != Z80Variant::Primella {
        let spr_rom = rom_set.require_region("sprite")?;
        Some(decode_spritelayout_16x16(spr_rom))
    } else {
        None
    };

    let palette = match variant {
        Z80Variant::LastDay => PaletteRam::new(1024, PaletteFormat::Xbgr444, false),
        Z80Variant::Pollux | Z80Variant::FlyTiger => {
            PaletteRam::new(2048, PaletteFormat::Xrgb555, false)
        }
        Z80Variant::Gulfstrm | Z80Variant::BlueHawk | Z80Variant::Primella => {
            PaletteRam::new(1024, PaletteFormat::Xrgb555, false)
        }
    };

    let (vis_y, vis_h) = if variant == Z80Variant::Primella { (0, 256) } else { (8, 240) };

    let mut board = DooyongZ80Board {
        desc: rom_set.desc,
        variant,
        is_sadari,
        config: *config,
        vis_y,
        vis_h,
        main_cpu: crate::z80::power_on(),
        main_rom,
        work_ram: [0; 0x1000],
        scratch_ram: [0; 0x0400],
        spriteram: [0; 0x1000],
        spriteram_buf: [0; 0x1000],
        palette,
        bg0,
        fg0,
        fg1,
        tx: RamTilemap::new(tx_gfx),
        sprite_gfx,
        rom_bank: 0,
        flip_screen: false,
        sprites_disabled: false,
        palette_bank: 0,
        flytiger_pri: false,
        tx_pri: false,
        vblank_irq_pending: false,
        in_vblank: false,
        frame_count: 0,
        audio,
        fb_idx: vec![0; VIS_W * vis_h],
        prio_buf: vec![0; VIS_W * vis_h],
        fb: Framebuffer::new(VIS_W as u32, vis_h as u32),
    };
    board.reset();
    Ok(Box::new(board))
}

impl DooyongZ80Board {
    fn sync_palette_bank_to_tilemaps(&mut self) {
        let bank = u16::from(self.palette_bank) << 6;
        self.bg0.palette_bank = bank;
        self.fg0.palette_bank = bank;
        self.tx.palette_bank = bank;
    }

    fn draw_sprites(&mut self, extensions: u8) {
        let Some(ref gfx) = self.sprite_gfx else {
            return;
        };
        let pal_bank = u16::from(self.palette_bank) << 6;
        for offs in (0..0x1000).step_by(32) {
            let mut sx = i32::from(self.spriteram_buf[offs + 3])
                | (i32::from(self.spriteram_buf[offs + 1] & 0x10) << 4);
            let mut sy = i32::from(self.spriteram_buf[offs + 2]);
            let mut code = usize::from(self.spriteram_buf[offs])
                | (usize::from(self.spriteram_buf[offs + 1] & 0xE0) << 3);
            let color_raw = self.spriteram_buf[offs + 1] & 0x0F;
            let pmask: u32 = if color_raw == 0x00 || color_raw == 0x0F { 0xFC } else { 0xF0 };

            let mut flipx = false;
            let mut flipy = false;
            let mut height = 0usize;

            if extensions != 0 {
                let ext = self.spriteram_buf[offs + 0x1C];
                if (extensions & SPRITE_12BIT) != 0 {
                    code |= usize::from(ext & 0x01) << 11;
                }
                if (extensions & SPRITE_HEIGHT) != 0 {
                    height = usize::from((ext & 0x70) >> 4);
                    code &= !height;
                    flipx = (ext & 0x08) != 0;
                    flipy = (ext & 0x04) != 0;
                }
                if (extensions & SPRITE_YSHIFT_BLUEHAWK) != 0 {
                    sy += 6 - (i32::from((!ext) & 0x02) << 7);
                }
                if (extensions & SPRITE_YSHIFT_FLYTIGER) != 0 {
                    sy -= i32::from(ext & 0x02) << 7;
                }
            }

            if self.flip_screen {
                sx = 498 - sx;
                sy = 240 - (16 * height as i32) - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_base = 256 + (u16::from(color_raw) | pal_bank) * 16;
            for y in 0..=height {
                let y_off = 16 * if flipy { height - y } else { y } as i32;
                draw_sprite_tile(
                    gfx,
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    code + y,
                    pal_base,
                    flipx,
                    flipy,
                    sx,
                    sy + y_off,
                    pmask,
                );
            }
        }
    }

    fn render_video(&mut self) {
        self.fb_idx.fill(0);
        self.prio_buf.fill(0);

        match self.variant {
            Z80Variant::LastDay => {
                let tx_scrolly = if self.flip_screen { -8 } else { 8 };
                self.bg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    1,
                );
                self.fg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    2,
                );
                self.tx.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    tx_scrolly,
                    4,
                );
                if !self.sprites_disabled {
                    self.draw_sprites(0);
                }
            }
            Z80Variant::Gulfstrm => {
                let tx_scrolly = if self.flip_screen { -8 } else { 8 };
                self.bg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    1,
                );
                self.fg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    2,
                );
                self.tx.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    tx_scrolly,
                    4,
                );
                self.draw_sprites(SPRITE_12BIT);
            }
            Z80Variant::Pollux => {
                self.bg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    1,
                );
                self.fg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    2,
                );
                self.tx.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    0,
                    4,
                );
                self.draw_sprites(SPRITE_12BIT | SPRITE_HEIGHT);
            }
            Z80Variant::FlyTiger => {
                if self.flytiger_pri {
                    self.fg0.draw(
                        &mut self.fb_idx,
                        &mut self.prio_buf,
                        self.vis_y,
                        self.vis_h,
                        self.flip_screen,
                        1,
                    );
                    self.bg0.draw(
                        &mut self.fb_idx,
                        &mut self.prio_buf,
                        self.vis_y,
                        self.vis_h,
                        self.flip_screen,
                        2,
                    );
                } else {
                    self.bg0.draw(
                        &mut self.fb_idx,
                        &mut self.prio_buf,
                        self.vis_y,
                        self.vis_h,
                        self.flip_screen,
                        1,
                    );
                    self.fg0.draw(
                        &mut self.fb_idx,
                        &mut self.prio_buf,
                        self.vis_y,
                        self.vis_h,
                        self.flip_screen,
                        2,
                    );
                }
                self.tx.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    0,
                    4,
                );
                self.draw_sprites(SPRITE_12BIT | SPRITE_HEIGHT | SPRITE_YSHIFT_FLYTIGER);
            }
            Z80Variant::BlueHawk => {
                self.bg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    1,
                );
                self.fg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    2,
                );
                if let Some(ref fg1) = self.fg1 {
                    fg1.draw(
                        &mut self.fb_idx,
                        &mut self.prio_buf,
                        self.vis_y,
                        self.vis_h,
                        self.flip_screen,
                        4,
                    );
                }
                self.tx.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    0,
                    4,
                );
                self.draw_sprites(SPRITE_12BIT | SPRITE_HEIGHT | SPRITE_YSHIFT_BLUEHAWK);
            }
            Z80Variant::Primella => {
                self.bg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    0,
                );
                if self.tx_pri {
                    self.tx.draw(
                        &mut self.fb_idx,
                        &mut self.prio_buf,
                        self.vis_y,
                        self.vis_h,
                        self.flip_screen,
                        0,
                        0,
                    );
                }
                self.fg0.draw(
                    &mut self.fb_idx,
                    &mut self.prio_buf,
                    self.vis_y,
                    self.vis_h,
                    self.flip_screen,
                    0,
                );
                if !self.tx_pri {
                    self.tx.draw(
                        &mut self.fb_idx,
                        &mut self.prio_buf,
                        self.vis_y,
                        self.vis_h,
                        self.flip_screen,
                        0,
                        0,
                    );
                }
            }
        }

        blit_palette_to_fb(&self.fb_idx, &self.palette, &mut self.fb);
    }
}

struct Z80MainBus<'a> {
    board: &'a mut DooyongZ80Board,
    input: &'a FrameInput,
    p1: u8,
    p2: u8,
    dswa: u8,
    dswb: u8,
}

impl Z80MainBus<'_> {
    #[inline]
    fn read_system(&self) -> u8 {
        let p0 = self.input.pads[0];
        let p1 = self.input.pads[1];
        match self.board.variant {
            Z80Variant::LastDay => {
                // Bit 3 is active-high tilt -> 0 idle.
                let mut v = 0xF7u8;
                if p0.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x04;
                }
                if p0.has(ArcadePad::SERVICE) {
                    v &= !0x20;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p0.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            Z80Variant::Gulfstrm | Z80Variant::Pollux => {
                let mut v = 0xFFu8;
                if p0.has(ArcadePad::COIN) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x02;
                }
                if p0.has(ArcadePad::SERVICE) {
                    v &= !0x04;
                }
                if self.board.in_vblank {
                    v &= !0x10;
                }
                if p0.has(ArcadePad::START) {
                    v &= !0x20;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x40;
                }
                v
            }
            Z80Variant::FlyTiger | Z80Variant::BlueHawk | Z80Variant::Primella => {
                let mut v = 0xFFu8;
                if p0.has(ArcadePad::COIN) {
                    v &= !0x01;
                }
                if p0.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x04;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if p0.has(ArcadePad::SERVICE) {
                    v &= !0x10;
                }
                v
            }
        }
    }

    #[inline]
    fn read_banked_rom(&self, addr: u16) -> u8 {
        let idx = usize::from(self.board.rom_bank & 0x07) * 0x4000 + usize::from(addr & 0x3FFF);
        self.board.main_rom.get(idx).copied().unwrap_or(0xFF)
    }
}

impl Z80Bus for Z80MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0x8000 {
            return self.board.main_rom[usize::from(address)];
        }
        if address < 0xC000 {
            return self.read_banked_rom(address);
        }

        match self.board.variant {
            Z80Variant::LastDay => match address {
                0xC010 => self.read_system(),
                0xC011 => self.p1,
                0xC012 => self.p2,
                0xC013 => self.dswa,
                0xC014 => self.dswb,
                0xC800..=0xCFFF => self.board.palette.read8(usize::from(address - 0xC800)),
                0xD000..=0xDFFF => self.board.tx.read_lastday(usize::from(address - 0xD000)),
                0xE000..=0xEFFF => self.board.work_ram[usize::from(address - 0xE000)],
                0xF000..=0xFFFF => self.board.spriteram[usize::from(address - 0xF000)],
                _ => 0xFF,
            },
            Z80Variant::Pollux => match address {
                0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)],
                0xD000..=0xDFFF => self.board.spriteram[usize::from(address - 0xD000)],
                0xE000..=0xEFFF => self.board.tx.read_lastday(usize::from(address - 0xE000)),
                0xF000 => self.dswa,
                0xF001 => self.dswb,
                0xF002 => self.p1,
                0xF003 => self.p2,
                0xF004 => self.read_system(),
                0xF800..=0xFFFF => {
                    let off = usize::from(address - 0xF800)
                        | (usize::from(self.board.palette_bank) << 11);
                    self.board.palette.read8(off)
                }
                _ => 0xFF,
            },
            Z80Variant::Gulfstrm => match address {
                0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)],
                0xD000..=0xDFFF => self.board.spriteram[usize::from(address - 0xD000)],
                0xE000..=0xEFFF => self.board.tx.read_lastday(usize::from(address - 0xE000)),
                0xF000 => self.dswa,
                0xF001 => self.dswb,
                0xF002 => self.p2,
                0xF003 => self.p1,
                0xF004 => self.read_system(),
                0xF800..=0xFFFF => self.board.palette.read8(usize::from(address - 0xF800)),
                _ => 0xFF,
            },
            Z80Variant::BlueHawk => match address {
                0xC000 => self.dswa,
                0xC001 => self.dswb,
                0xC002 => self.p1,
                0xC003 => self.p2,
                0xC004 => self.read_system(),
                0xC800..=0xCFFF => self.board.palette.read8(usize::from(address - 0xC800)),
                0xD000..=0xDFFF => self.board.tx.read_bluehawk(usize::from(address - 0xD000)),
                0xE000..=0xEFFF => self.board.spriteram[usize::from(address - 0xE000)],
                0xF000..=0xFFFF => self.board.work_ram[usize::from(address - 0xF000)],
                _ => 0xFF,
            },
            Z80Variant::FlyTiger => match address {
                0xC000..=0xCFFF => self.board.spriteram[usize::from(address - 0xC000)],
                0xD000..=0xDFFF => self.board.work_ram[usize::from(address - 0xD000)],
                0xE000 => self.p1,
                0xE002 => self.p2,
                0xE004 => self.read_system(),
                0xE006 => self.dswa,
                0xE008 => self.dswb,
                0xE800..=0xEFFF => {
                    let off = usize::from(address - 0xE800)
                        | (usize::from(self.board.palette_bank) << 11);
                    self.board.palette.read8(off)
                }
                0xF000..=0xFFFF => self.board.tx.read_lastday(usize::from(address - 0xF000)),
                _ => 0xFF,
            },
            Z80Variant::Primella => match address {
                0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)],
                0xD000..=0xD3FF => self.board.scratch_ram[usize::from(address - 0xD000)],
                0xE000..=0xEFFF => self.board.tx.read_bluehawk(usize::from(address - 0xE000)),
                0xF000..=0xF7FF => self.board.palette.read8(usize::from(address - 0xF000)),
                0xF800 => self.dswa,
                0xF810 => self.dswb,
                0xF820 => self.p1,
                0xF830 => self.p2,
                0xF840 => self.read_system(),
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address < 0xC000 {
            return;
        }
        match self.board.variant {
            Z80Variant::LastDay => match address {
                0xC000..=0xC007 => self.board.bg0.ctrl_w(usize::from(address - 0xC000), value),
                0xC008..=0xC00F => self.board.fg0.ctrl_w(usize::from(address - 0xC008), value),
                0xC010 => {
                    self.board.sprites_disabled = (value & 0x10) != 0;
                    self.board.flip_screen = (value & 0x40) != 0;
                }
                0xC011 => self.board.rom_bank = value & 0x07,
                0xC012 => self.board.audio.latch = value,
                0xC800..=0xCFFF => self.board.palette.write8(usize::from(address - 0xC800), value),
                0xD000..=0xDFFF => {
                    self.board.tx.write_lastday(usize::from(address - 0xD000), value)
                }
                0xE000..=0xEFFF => self.board.work_ram[usize::from(address - 0xE000)] = value,
                0xF000..=0xFFFF => self.board.spriteram[usize::from(address - 0xF000)] = value,
                _ => {}
            },
            Z80Variant::Pollux => match address {
                0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)] = value,
                0xD000..=0xDFFF => self.board.spriteram[usize::from(address - 0xD000)] = value,
                0xE000..=0xEFFF => {
                    self.board.tx.write_lastday(usize::from(address - 0xE000), value)
                }
                0xF000 => self.board.rom_bank = value & 0x07,
                0xF008 => {
                    self.board.flip_screen = (value & 0x01) != 0;
                    let new_bank = (value >> 1) & 1;
                    if new_bank != self.board.palette_bank {
                        self.board.palette_bank = new_bank;
                        self.board.sync_palette_bank_to_tilemaps();
                    }
                }
                0xF010 => self.board.audio.latch = value,
                0xF018..=0xF01F => self.board.bg0.ctrl_w(usize::from(address - 0xF018), value),
                0xF020..=0xF027 => self.board.fg0.ctrl_w(usize::from(address - 0xF020), value),
                0xF800..=0xFFFF => {
                    let off = usize::from(address - 0xF800)
                        | (usize::from(self.board.palette_bank) << 11);
                    self.board.palette.write8(off, value);
                }
                _ => {}
            },
            Z80Variant::Gulfstrm => match address {
                0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)] = value,
                0xD000..=0xDFFF => self.board.spriteram[usize::from(address - 0xD000)] = value,
                0xE000..=0xEFFF => {
                    self.board.tx.write_lastday(usize::from(address - 0xE000), value)
                }
                0xF000 => self.board.rom_bank = value & 0x07,
                0xF008 => {
                    self.board.flip_screen = (value & 0x01) != 0;
                }
                0xF010 => self.board.audio.latch = value,
                0xF018..=0xF01F => self.board.bg0.ctrl_w(usize::from(address - 0xF018), value),
                0xF020..=0xF027 => self.board.fg0.ctrl_w(usize::from(address - 0xF020), value),
                0xF800..=0xFFFF => self.board.palette.write8(usize::from(address - 0xF800), value),
                _ => {}
            },
            Z80Variant::BlueHawk => match address {
                0xC000 => self.board.flip_screen = value != 0,
                0xC008 => self.board.rom_bank = value & 0x07,
                0xC010 => self.board.audio.latch = value,
                0xC018..=0xC01F => {
                    if let Some(ref mut fg1) = self.board.fg1 {
                        fg1.ctrl_w(usize::from(address - 0xC018), value);
                    }
                }
                0xC040..=0xC047 => self.board.bg0.ctrl_w(usize::from(address - 0xC040), value),
                0xC048..=0xC04F => self.board.fg0.ctrl_w(usize::from(address - 0xC048), value),
                0xC800..=0xCFFF => self.board.palette.write8(usize::from(address - 0xC800), value),
                0xD000..=0xDFFF => {
                    self.board.tx.write_bluehawk(usize::from(address - 0xD000), value);
                }
                0xE000..=0xEFFF => self.board.spriteram[usize::from(address - 0xE000)] = value,
                0xF000..=0xFFFF => self.board.work_ram[usize::from(address - 0xF000)] = value,
                _ => {}
            },
            Z80Variant::FlyTiger => match address {
                0xC000..=0xCFFF => self.board.spriteram[usize::from(address - 0xC000)] = value,
                0xD000..=0xDFFF => self.board.work_ram[usize::from(address - 0xD000)] = value,
                0xE000 => self.board.rom_bank = value & 0x07,
                0xE010 => {
                    self.board.flip_screen = (value & 0x01) != 0;
                    let new_bank = (value >> 3) & 1;
                    if new_bank != self.board.palette_bank {
                        self.board.palette_bank = new_bank;
                        self.board.sync_palette_bank_to_tilemaps();
                    }
                    self.board.flytiger_pri = (value & 0x10) != 0;
                }
                0xE020 => self.board.audio.latch = value,
                0xE030..=0xE037 => self.board.bg0.ctrl_w(usize::from(address - 0xE030), value),
                0xE040..=0xE047 => self.board.fg0.ctrl_w(usize::from(address - 0xE040), value),
                0xE800..=0xEFFF => {
                    let off = usize::from(address - 0xE800)
                        | (usize::from(self.board.palette_bank) << 11);
                    self.board.palette.write8(off, value);
                }
                0xF000..=0xFFFF => {
                    self.board.tx.write_lastday(usize::from(address - 0xF000), value)
                }
                _ => {}
            },
            Z80Variant::Primella => match address {
                0xC000..=0xCFFF => self.board.work_ram[usize::from(address - 0xC000)] = value,
                0xD000..=0xD3FF => self.board.scratch_ram[usize::from(address - 0xD000)] = value,
                0xE000..=0xEFFF => {
                    self.board.tx.write_bluehawk(usize::from(address - 0xE000), value);
                }
                0xF000..=0xF7FF => self.board.palette.write8(usize::from(address - 0xF000), value),
                0xF800 => {
                    self.board.rom_bank = value & 0x07;
                    self.board.tx_pri = (value & 0x08) != 0;
                    self.board.flip_screen = (value & 0x10) != 0;
                }
                0xF810 => self.board.audio.latch = value,
                0xFC00..=0xFC07 => self.board.bg0.ctrl_w(usize::from(address - 0xFC00), value),
                0xFC08..=0xFC0F => self.board.fg0.ctrl_w(usize::from(address - 0xFC08), value),
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.vblank_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.vblank_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.vblank_irq_pending = false;
        0xFF
    }
}

impl ArcadeDriver for DooyongZ80Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sound = match self.variant {
            Z80Variant::LastDay => "Z80 4MHz + 2x YM2203 4MHz",
            Z80Variant::Gulfstrm => "Z80 8MHz + 2x YM2203 1.5MHz",
            Z80Variant::Pollux => "Z80 4MHz + 2x YM2203 1.5MHz",
            Z80Variant::FlyTiger | Z80Variant::BlueHawk => {
                "Z80 4MHz + YM2151 3.58MHz + OKI6295 1MHz"
            }
            Z80Variant::Primella => "Z80 4MHz + YM2151 4MHz + OKI6295 1MHz",
        };
        format!("Dooyong Z80 8MHz + {sound}")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.audio.begin_frame(render_audio);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        // The frame starts at VBLANK (line 248 of 256 at 60 Hz) on the main CPU's clock
        // (`crate::frame`).
        let main_clock = 8_000_000u64 * speed_pct / 100;
        let (start, end) = crate::frame::bounds_rate(self.main_cpu.cycles(), main_clock, 60, 1);
        let main_cycles_per_frame = (end as i64 - start) as u64;
        let vblank_cycles = main_clock / VBLANK_HZ;
        let audio_cycles_per_frame = self.audio.z80_clock_hz / 60;
        let audio_start = self.audio.cpu.cycles();

        let num_btns = if self.is_sadari { 3 } else { 2 };
        let p1 = encode_player_bits(input.pads[0], num_btns);
        let p2 = encode_player_bits(input.pads[1], num_btns);
        let default_dswb = if self.variant == Z80Variant::Primella { 0xFD } else { 0xFF };
        let dswa = compute_dswa(0xFF, &self.config, input, false);
        let dswb = compute_dswb(default_dswb, &self.config, input);

        if start >= 0 {
            self.spriteram_buf.copy_from_slice(&self.spriteram);
            self.vblank_irq_pending = true;
        }
        for line in 0..SCANLINES_PER_FRAME {
            let from = main_cycles_per_frame * u64::from(line) / u64::from(SCANLINES_PER_FRAME);
            self.in_vblank = from < vblank_cycles;
            let main_target = crate::frame::at(
                start,
                (main_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME),
            );
            let audio_target = audio_start
                + (audio_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);

            let mut main_cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
            {
                let mut bus = Z80MainBus { board: self, input, p1, p2, dswa, dswb };
                main_cpu.run(&mut bus, main_target);
            }
            self.main_cpu = main_cpu;

            self.audio.run_until(audio_target);
        }

        if render_video {
            self.render_video();
        }
        self.audio.finish_frame();
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.work_ram.fill(0);
        self.scratch_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.palette.reset();
        self.bg0.reset();
        self.fg0.reset();
        if let Some(ref mut fg1) = self.fg1 {
            fg1.reset();
        }
        self.tx.reset();
        self.rom_bank = 0;
        self.flip_screen = false;
        self.sprites_disabled = false;
        self.palette_bank = 0;
        self.flytiger_pri = false;
        self.tx_pri = false;
        self.vblank_irq_pending = false;
        self.in_vblank = false;
        self.frame_count = 0;
        self.audio.reset();
        self.fb.clear([0, 0, 0, 255]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DYZ8", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.scratch_ram.state(io);
            self.spriteram.state(io);
            self.spriteram_buf.state(io);
            self.palette.state(io);
            self.bg0.state(io);
            self.fg0.state(io);
            if let Some(ref mut fg1) = self.fg1 {
                fg1.state(io);
            }
            self.tx.state(io);
            self.rom_bank.state(io);
            self.flip_screen.state(io);
            self.sprites_disabled.state(io);
            self.palette_bank.state(io);
            self.flytiger_pri.state(io);
            self.tx_pri.state(io);
            self.vblank_irq_pending.state(io);
            self.in_vblank.state(io);
            self.frame_count.state(io);
            self.audio.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

// ---------------------------------------------------------------------------
// Dooyong M68000 Board Driver (superx, rshark, popbingo)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum M68kVariant {
    SuperX,
    RShark,
    PopBingo,
}

struct Dooyong68kBoard {
    desc: &'static RomSetDesc,
    variant: M68kVariant,
    config: DriverConfig,
    m68k_clock_hz: u64,
    ram_base: u32,
    io_base: u32,

    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>, // 0x10000 bytes; spriteram lives at 0xD000..0xE000
    spriteram_buf: [u8; 0x1000],
    popbingo_regs: [u8; 0x20],
    palette: PaletteRam,
    bg0: RomTilemap,
    bg1: RomTilemap,
    fg0: Option<RomTilemap>,
    fg1: Option<RomTilemap>,
    sprite_gfx: DecodedGfx,

    flip_screen: bool,
    bg2_priority: bool,
    irq_pending: u8,
    frame_count: u64,

    audio: DooyongAudio,
    fb_idx: Vec<u16>,
    prio_buf: Vec<u8>,
    pop_bg0_pens: Vec<u8>,
    pop_bg1_pens: Vec<u8>,
    fb: Framebuffer,
}

fn m68k_variant_for(shortname: &str) -> M68kVariant {
    if shortname.starts_with("superx") {
        M68kVariant::SuperX
    } else if shortname == "popbingo" {
        M68kVariant::PopBingo
    } else {
        M68kVariant::RShark
    }
}

fn create_68k_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = m68k_variant_for(rom_set.desc.shortname);
    let (m68k_clock_hz, ram_base, io_base) = match variant {
        M68kVariant::SuperX => (8_000_000, 0x0D_0000, 0x08_0000),
        M68kVariant::RShark => (8_000_000, 0x04_0000, 0x0C_0000),
        M68kVariant::PopBingo => (10_000_000, 0x04_0000, 0x0C_0000),
    };

    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x40000 {
        main_rom.resize(0x40000, 0);
    }

    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let oki_rom = rom_set.require_region("oki")?.to_vec();
    let audio = DooyongAudio::new_ym2151_oki(audio_rom, oki_rom, 4_000_000, 4_000_000, 1_000_000);

    let sprite_gfx = decode_16x16_col_2x2_packed_msb(rom_set.require_region("sprite")?);

    let (bg0, bg1, fg0, fg1) = if variant == M68kVariant::PopBingo {
        let bg0_rom = rom_set.require_region("bg0")?;
        let bg1_rom = rom_set.require_region("bg1")?;
        let bg0 = RomTilemap::new(
            decode_tilelayout_32x32(bg0_rom),
            extract_tilerom_words(bg0_rom, 0, Some(0x4000)),
            Vec::new(),
            RomTilemapKind::PopBingo32,
            0,
            None,
        );
        let bg1 = RomTilemap::new(
            decode_tilelayout_32x32(bg1_rom),
            extract_tilerom_words(bg1_rom, 0, Some(0x4000)),
            Vec::new(),
            RomTilemapKind::PopBingo32,
            0,
            None,
        );
        (bg0, bg1, None, None)
    } else {
        let bg0_rom = rom_set.require_region("bg0")?;
        let bg1_rom = rom_set.require_region("bg1")?;
        let fg0_rom = rom_set.require_region("fg0")?;
        let fg1_rom = rom_set.require_region("fg1")?;
        let tmap_hi = rom_set.require_region("tmap_hi")?;
        let color_slice = |off: usize| -> Vec<u8> {
            let end = (off + 0x20000).min(tmap_hi.len());
            if off < end { tmap_hi[off..end].to_vec() } else { vec![0; 0x20000] }
        };

        let bg0 = RomTilemap::new(
            decode_spritelayout_16x16(bg0_rom),
            extract_tilerom_words(bg0_rom, 0, Some(0x20000)),
            color_slice(0x60000),
            RomTilemapKind::RShark16,
            1024,
            None,
        );
        let bg1 = RomTilemap::new(
            decode_spritelayout_16x16(bg1_rom),
            extract_tilerom_words(bg1_rom, 0, Some(0x20000)),
            color_slice(0x40000),
            RomTilemapKind::RShark16,
            768,
            Some(15),
        );
        let fg0 = RomTilemap::new(
            decode_spritelayout_16x16(fg0_rom),
            extract_tilerom_words(fg0_rom, 0, Some(0x20000)),
            color_slice(0x20000),
            RomTilemapKind::RShark16,
            512,
            Some(15),
        );
        let fg1 = RomTilemap::new(
            decode_spritelayout_16x16(fg1_rom),
            extract_tilerom_words(fg1_rom, 0, Some(0x20000)),
            color_slice(0x00000),
            RomTilemapKind::RShark16,
            256,
            Some(15),
        );
        (bg0, bg1, Some(fg0), Some(fg1))
    };

    let mut board = Dooyong68kBoard {
        desc: rom_set.desc,
        variant,
        config: *config,
        m68k_clock_hz,
        ram_base,
        io_base,
        main_cpu: M68kCpu::new(),
        main_rom,
        work_ram: vec![0; 0x10000],
        spriteram_buf: [0; 0x1000],
        popbingo_regs: [0; 0x20],
        palette: PaletteRam::new(2048, PaletteFormat::Xrgb555, true),
        bg0,
        bg1,
        fg0,
        fg1,
        sprite_gfx,
        flip_screen: false,
        bg2_priority: false,
        irq_pending: 0,
        frame_count: 0,
        audio,
        fb_idx: vec![0; VIS_W * 240],
        prio_buf: vec![0; VIS_W * 240],
        pop_bg0_pens: if variant == M68kVariant::PopBingo {
            vec![0; VIS_W * 240]
        } else {
            Vec::new()
        },
        pop_bg1_pens: if variant == M68kVariant::PopBingo {
            vec![0; VIS_W * 240]
        } else {
            Vec::new()
        },
        fb: Framebuffer::new(VIS_W as u32, 240),
    };
    board.reset();
    Ok(Box::new(board))
}

impl Dooyong68kBoard {
    #[inline]
    fn read_sprite_word(&self, word_idx: usize) -> u16 {
        let off = word_idx * 2;
        u16::from_be_bytes([self.spriteram_buf[off], self.spriteram_buf[off + 1]])
    }

    fn draw_sprites(&mut self) {
        let total_words = self.spriteram_buf.len() / 2;
        let mut offs = total_words - 8;
        loop {
            if (self.read_sprite_word(offs) & 1) != 0 {
                let mut code = usize::from(self.read_sprite_word(offs + 3));
                let color = self.read_sprite_word(offs + 7) & 0x000F;
                let pmask = GFX_PMASK_4 | if color == 0 || color == 0x0F { GFX_PMASK_2 } else { 0 };
                let width = usize::from(self.read_sprite_word(offs + 1) & 0x000F);
                let height = usize::from((self.read_sprite_word(offs + 1) & 0x00F0) >> 4);

                let flip = self.flip_screen;
                let mut sx = i32::from(self.read_sprite_word(offs + 4) & 0x01FF);
                let raw_sy = i32::from(self.read_sprite_word(offs + 6) & 0x01FF);
                // Sign-extend 9-bit signed Y coordinate.
                let mut sy = if (raw_sy & 0x100) != 0 { raw_sy | !0x1FF } else { raw_sy };

                if flip {
                    sx = 498 - (16 * width as i32) - sx;
                    sy = 240 - (16 * height as i32) - sy;
                }

                let pal_base = color * 16;
                for y in 0..=height {
                    let dy = sy + 16 * if flip { height - y } else { y } as i32;
                    for x in 0..=width {
                        let dx = sx + 16 * if flip { width - x } else { x } as i32;
                        draw_sprite_tile(
                            &self.sprite_gfx,
                            &mut self.fb_idx,
                            &mut self.prio_buf,
                            8,
                            240,
                            code,
                            pal_base,
                            flip,
                            flip,
                            dx,
                            dy,
                            pmask,
                        );
                        code = code.wrapping_add(1);
                    }
                }
            }

            if offs == 0 {
                break;
            }
            offs -= 8;
        }
    }

    fn render_video(&mut self) {
        self.fb_idx.fill(0);
        self.prio_buf.fill(0);

        if self.variant == M68kVariant::PopBingo {
            self.bg0.draw_raw_pens(&mut self.pop_bg0_pens, 8, 240, self.flip_screen);
            self.bg1.draw_raw_pens(&mut self.pop_bg1_pens, 8, 240, self.flip_screen);
            for i in 0..self.fb_idx.len() {
                self.fb_idx[i] = 0x100
                    | (u16::from(self.pop_bg0_pens[i]) << 4)
                    | u16::from(self.pop_bg1_pens[i]);
            }
            self.draw_sprites();
        } else {
            let bg1_pri = if self.bg2_priority { 2 } else { 1 };
            self.bg0.draw(&mut self.fb_idx, &mut self.prio_buf, 8, 240, self.flip_screen, 1);
            self.bg1.draw(&mut self.fb_idx, &mut self.prio_buf, 8, 240, self.flip_screen, bg1_pri);
            if let Some(ref fg0) = self.fg0 {
                fg0.draw(&mut self.fb_idx, &mut self.prio_buf, 8, 240, self.flip_screen, 2);
            }
            if let Some(ref fg1) = self.fg1 {
                fg1.draw(&mut self.fb_idx, &mut self.prio_buf, 8, 240, self.flip_screen, 2);
            }
            self.draw_sprites();
        }

        blit_palette_to_fb(&self.fb_idx, &self.palette, &mut self.fb);
    }
}

struct M68kMainBus<'a> {
    board: &'a mut Dooyong68kBoard,
    dsw: u16,
    p1_p2: u16,
    system: u16,
}

impl M68kMainBus<'_> {
    #[inline]
    fn write_io_byte_odd(&mut self, io_off: u32, val: u8) {
        match io_off {
            0x0013 => self.board.audio.latch = val,
            0x0015 => {
                self.board.flip_screen = (val & 0x01) != 0;
                self.board.bg2_priority = (val & 0x10) != 0;
            }
            0x4000..=0x400F => self.board.bg0.ctrl_w(((io_off >> 1) & 7) as usize, val),
            0x4010..=0x401F => self.board.bg1.ctrl_w(((io_off >> 1) & 7) as usize, val),
            0xC000..=0xC00F => {
                if let Some(ref mut fg0) = self.board.fg0 {
                    fg0.ctrl_w(((io_off >> 1) & 7) as usize, val);
                }
            }
            0xC010..=0xC01F => {
                if let Some(ref mut fg1) = self.board.fg1 {
                    fg1.ctrl_w(((io_off >> 1) & 7) as usize, val);
                }
            }
            _ => {}
        }
    }
}

impl M68kBus for M68kMainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xF_FFFF;
        if a < 0x4_0000 {
            return self.board.main_rom[a as usize];
        }
        let ram_base = self.board.ram_base;
        if a >= ram_base && a < ram_base + 0x1_0000 {
            return self.board.work_ram[(a - ram_base) as usize];
        }
        if self.board.variant == M68kVariant::PopBingo && (0xD_C000..0xD_C020).contains(&a) {
            return self.board.popbingo_regs[(a - 0xD_C000) as usize];
        }
        let io_base = self.board.io_base;
        if a >= io_base && a < io_base + 0x1_0000 {
            let off = a - io_base;
            return match off {
                0x0002 => (self.dsw >> 8) as u8,
                0x0003 => self.dsw as u8,
                0x0004 => (self.p1_p2 >> 8) as u8,
                0x0005 => self.p1_p2 as u8,
                0x0006 => (self.system >> 8) as u8,
                0x0007 => self.system as u8,
                0x8000..=0x8FFF => self.board.palette.read8((off - 0x8000) as usize),
                _ => 0xFF,
            };
        }
        0xFF
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0xF_FFFE;
        if a < 0x4_0000 {
            let idx = a as usize;
            return u16::from_be_bytes([self.board.main_rom[idx], self.board.main_rom[idx + 1]]);
        }
        let ram_base = self.board.ram_base;
        if a >= ram_base && a < ram_base + 0x1_0000 {
            let idx = (a - ram_base) as usize;
            return u16::from_be_bytes([self.board.work_ram[idx], self.board.work_ram[idx + 1]]);
        }
        if self.board.variant == M68kVariant::PopBingo && (0xD_C000..0xD_C020).contains(&a) {
            let idx = (a - 0xD_C000) as usize;
            return u16::from_be_bytes([
                self.board.popbingo_regs[idx],
                self.board.popbingo_regs[idx + 1],
            ]);
        }
        let io_base = self.board.io_base;
        if a >= io_base && a < io_base + 0x1_0000 {
            let off = a - io_base;
            return match off {
                0x0002 => self.dsw,
                0x0004 => self.p1_p2,
                0x0006 => self.system,
                0x8000..=0x8FFE => self.board.palette.read16_be((off - 0x8000) as usize),
                _ => 0xFFFF,
            };
        }
        0xFFFF
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xF_FFFF;
        let ram_base = self.board.ram_base;
        if a >= ram_base && a < ram_base + 0x1_0000 {
            self.board.work_ram[(a - ram_base) as usize] = val;
            return;
        }
        if self.board.variant == M68kVariant::PopBingo && (0xD_C000..0xD_C020).contains(&a) {
            self.board.popbingo_regs[(a - 0xD_C000) as usize] = val;
            return;
        }
        let io_base = self.board.io_base;
        if a >= io_base && a < io_base + 0x1_0000 {
            let off = a - io_base;
            if (0x8000..=0x8FFF).contains(&off) {
                self.board.palette.write8((off - 0x8000) as usize, val);
            } else if (off & 1) != 0 {
                self.write_io_byte_odd(off, val);
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xF_FFFE;
        let ram_base = self.board.ram_base;
        if a >= ram_base && a < ram_base + 0x1_0000 {
            let idx = (a - ram_base) as usize;
            let bytes = val.to_be_bytes();
            self.board.work_ram[idx] = bytes[0];
            self.board.work_ram[idx + 1] = bytes[1];
            return;
        }
        if self.board.variant == M68kVariant::PopBingo && (0xD_C000..0xD_C020).contains(&a) {
            let idx = (a - 0xD_C000) as usize;
            let bytes = val.to_be_bytes();
            self.board.popbingo_regs[idx] = bytes[0];
            self.board.popbingo_regs[idx + 1] = bytes[1];
            return;
        }
        let io_base = self.board.io_base;
        if a >= io_base && a < io_base + 0x1_0000 {
            let off = a - io_base;
            if (0x8000..=0x8FFE).contains(&off) {
                self.board.palette.write16_be((off - 0x8000) as usize, val);
            } else {
                // `umask16(0x00ff)` routes the low byte of 16-bit writes to the odd-byte register.
                self.write_io_byte_odd(off | 1, (val & 0xFF) as u8);
            }
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        let p = self.board.irq_pending;
        if (p & (1 << 6)) != 0 {
            6
        } else if (p & (1 << 5)) != 0 {
            5
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq_pending != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.board.irq_pending &= !(1 << level);
        }
        None
    }
}

impl ArcadeDriver for Dooyong68kBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mhz = self.m68k_clock_hz / 1_000_000;
        format!("Dooyong M68000 {mhz}MHz + Z80 4MHz + YM2151 4MHz + OKI6295 1MHz")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.audio.begin_frame(render_audio);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        // The frame starts at VBLANK (line 248 of 256 at 60 Hz) on the 68000's clock
        // (`crate::frame`); the scanline timer first fires at line 0 after power on.
        let main_clock = self.m68k_clock_hz * speed_pct / 100;
        let (start, end) = crate::frame::bounds_rate(self.main_cpu.cycles(), main_clock, 60, 1);
        let main_cycles_per_frame = (end as i64 - start) as u64;
        let audio_cycles_per_frame = self.audio.z80_clock_hz / 60;
        let audio_start = self.audio.cpu.cycles();

        let default_dswa = if self.variant == M68kVariant::PopBingo { 0xFB } else { 0xFF };
        let dswa =
            compute_dswa(default_dswa, &self.config, input, self.variant == M68kVariant::SuperX);
        let dswb = compute_dswb(0xFF, &self.config, input);
        let dsw = (u16::from(dswb) << 8) | u16::from(dswa);

        let p1 = encode_player_bits(input.pads[0], 4);
        let p2 = encode_player_bits(input.pads[1], 4);
        let p1_p2 = (u16::from(p2) << 8) | u16::from(p1);

        let mut system = 0xFFFFu16;
        if input.pads[0].has(ArcadePad::COIN) {
            system &= !0x0001;
        }
        if input.pads[0].has(ArcadePad::START) {
            system &= !0x0002;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            system &= !0x0004;
        }
        if input.pads[1].has(ArcadePad::START) {
            system &= !0x0008;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            system &= !0x0010;
        }

        for i in 0..SCANLINES_PER_FRAME {
            let line = (VBLANK_START_LINE + i) % SCANLINES_PER_FRAME;
            if line == RSHARK_TIMER_LINE {
                self.irq_pending |= 1 << 6;
                self.main_cpu.invalidate_irq_cache();
            } else if line == VBLANK_START_LINE && start >= 0 {
                self.spriteram_buf.copy_from_slice(&self.work_ram[0xD000..0xE000]);
                self.irq_pending |= 1 << 5;
                self.main_cpu.invalidate_irq_cache();
            }

            let main_target = crate::frame::at(
                start,
                (main_cycles_per_frame * u64::from(i + 1)) / u64::from(SCANLINES_PER_FRAME),
            );
            let audio_target = audio_start
                + (audio_cycles_per_frame * u64::from(i + 1)) / u64::from(SCANLINES_PER_FRAME);

            let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = M68kMainBus { board: self, dsw, p1_p2, system };
                main_cpu.run(&mut bus, main_target);
            }
            self.main_cpu = main_cpu;

            self.audio.run_until(audio_target);
        }

        if render_video {
            self.render_video();
        }
        self.audio.finish_frame();
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram_buf.fill(0);
        self.popbingo_regs.fill(0);
        self.palette.reset();
        self.bg0.reset();
        self.bg1.reset();
        if let Some(ref mut fg0) = self.fg0 {
            fg0.reset();
        }
        if let Some(ref mut fg1) = self.fg1 {
            fg1.reset();
        }
        self.flip_screen = false;
        self.bg2_priority = false;
        self.irq_pending = 0;
        self.frame_count = 0;
        self.audio.reset();
        self.fb.clear([0, 0, 0, 255]);

        let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = M68kMainBus { board: self, dsw: 0xFFFF, p1_p2: 0xFFFF, system: 0xFFFF };
            main_cpu.reset(&mut bus);
        }
        self.main_cpu = main_cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DY68", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.spriteram_buf.state(io);
            self.popbingo_regs.state(io);
            self.palette.state(io);
            self.bg0.state(io);
            self.bg1.state(io);
            if let Some(ref mut fg0) = self.fg0 {
                fg0.state(io);
            }
            if let Some(ref mut fg1) = self.fg1 {
                fg1.state(io);
            }
            self.flip_screen.state(io);
            self.bg2_priority.state(io);
            self.irq_pending.state(io);
            self.frame_count.state(io);
            self.audio.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

// ---------------------------------------------------------------------------
// Synthetic Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{EmptyRomSource, Orientation, build_stored_zip, load_rom_set};
    use forge_state::StateIo;

    use super::*;

    #[test]
    fn dooyong_manifests_cover_all_25_sets_with_exact_orientations() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 25);

        let drv_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 2);
        assert!(drv_ids.contains(DRIVER_ID_Z80));
        assert!(drv_ids.contains(DRIVER_ID_68K));

        let mut seen = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname {}", s.shortname);
            assert!(drv_ids.contains(s.driver_id), "unknown driver_id {}", s.driver_id);
            if s.parent.is_some() {
                clones += 1;
            } else {
                parents += 1;
            }

            let expected_orient = match s.shortname {
                "gundl94" | "primella" | "sadari" | "popbingo" => Orientation::Horizontal,
                _ => Orientation::Rotate270,
            };
            assert_eq!(
                s.screen.orientation, expected_orient,
                "wrong orientation for {}",
                s.shortname
            );
        }
        assert_eq!(parents, 10);
        assert_eq!(clones, 15);
        for s in &sets {
            if let Some(p) = s.parent {
                assert!(seen.contains(p), "orphan clone {} -> {}", s.shortname, p);
            }
        }
    }

    fn build_synthetic_loaded(desc: &'static RomSetDesc, main_code: &[u8]) -> LoadedRomSet {
        let mut files: Vec<(&str, Vec<u8>)> = Vec::new();
        for reg in desc.regions {
            for entry in reg.entries {
                if entry.flags.contains(cab_rom::RomFlags::OPTIONAL) {
                    continue;
                }
                let mut data = vec![0u8; entry.size];
                if reg.name == "maincpu" {
                    if entry.flags.contains(cab_rom::RomFlags::SKIP_1) {
                        let start = entry.offset & 1;
                        for (i, byte) in data.iter_mut().enumerate() {
                            let src_idx = i * 2 + start;
                            if src_idx < main_code.len() {
                                *byte = main_code[src_idx];
                            }
                        }
                    } else if entry.offset == 0 {
                        let n = main_code.len().min(data.len());
                        data[..n].copy_from_slice(&main_code[..n]);
                    }
                }
                files.push((entry.name, data));
            }
        }
        let zip_refs: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
        let zip_bytes = build_stored_zip(&zip_refs);
        // Strip CRC checking by using a cloned synthetic desc with crc32 = 0? No:
        // build_stored_zip computes real CRCs, so load_rom_set falls back to filename matching
        // only when crc32 == 0. Instead, construct a synthetic desc matching exact region layout.
        let _ = zip_bytes;
        let synthetic_desc = make_synthetic_desc(desc);
        load_rom_set(synthetic_desc, &zip_bytes, &EmptyRomSource).expect("synthetic load")
    }

    fn make_synthetic_desc(orig: &'static RomSetDesc) -> &'static RomSetDesc {
        let mut regions = Vec::new();
        for r in orig.regions {
            let mut entries = Vec::new();
            for e in r.entries {
                if e.flags.contains(cab_rom::RomFlags::OPTIONAL) {
                    continue;
                }
                let mut e2 = *e;
                e2.crc32 = 0;
                entries.push(e2);
            }
            let entries_static: &'static [cab_rom::RomEntry] =
                Box::leak(entries.into_boxed_slice());
            regions.push(cab_rom::RomRegionDesc {
                name: r.name,
                total_size: r.total_size,
                fill_byte: r.fill_byte,
                entries: entries_static,
            });
        }
        let regions_static: &'static [cab_rom::RomRegionDesc] =
            Box::leak(regions.into_boxed_slice());
        Box::leak(Box::new(RomSetDesc { regions: regions_static, ..*orig }))
    }

    #[test]
    fn z80_bluehawk_savestate_roundtrip_is_deterministic() {
        let desc = rom_sets().into_iter().find(|s| s.shortname == "bluehawk").unwrap();
        // Z80 program: write a color to palette RAM (0xC800), write a tile to tx (0xD000),
        // increment work RAM (0xF000), loop forever.
        let code: &[u8] = &[
            0x3E, 0xFF, 0x32, 0x00, 0xC8, // LD A,0xFF; LD (0xC800),A
            0x3E, 0x7F, 0x32, 0x01, 0xC8, // LD A,0x7F; LD (0xC801),A
            0x21, 0x00, 0xF0, // LD HL,0xF000
            0x34, // INC (HL)
            0x18, 0xFD, // JR -3
        ];
        let loaded = build_synthetic_loaded(desc, code);
        let mut drv = create_z80_driver(&loaded, &DriverConfig::default()).expect("create z80");
        let input = FrameInput::default();

        for _ in 0..3 {
            drv.step_frame(&input, true, true);
        }
        let mut io = StateIo::save();
        drv.state(&mut io);
        assert_eq!(io.failed(), None);
        let saved = io.into_bytes();

        drv.step_frame(&input, true, true);
        let fb_a = drv.video_frame().rgba.to_vec();
        let aud_a = drv.audio_samples().to_vec();

        // Advance more frames to mutate state, then restore and re-step.
        drv.step_frame(&input, true, true);
        let mut io = StateIo::load(saved);
        drv.state(&mut io);
        assert_eq!(io.failed(), None);
        drv.step_frame(&input, true, true);
        let fb_b = drv.video_frame().rgba.to_vec();
        let aud_b = drv.audio_samples().to_vec();

        assert_eq!(fb_a, fb_b);
        assert_eq!(aud_a, aud_b);
        assert_eq!(aud_a.len(), AUDIO_FRAMES_PER_VIDEO_FRAME * 2);
    }

    #[test]
    fn m68k_rshark_savestate_roundtrip_is_deterministic() {
        let desc = rom_sets().into_iter().find(|s| s.shortname == "rshark").unwrap();
        // M68000 vectors: SP = 0x0004_FF00, PC = 0x0000_0020.
        // Code at 0x20: ADDQ.W #1, (0x00040000).L; BRA.S -8
        let mut code = vec![0u8; 0x40];
        code[0..4].copy_from_slice(&0x0004_FF00u32.to_be_bytes());
        code[4..8].copy_from_slice(&0x0000_0020u32.to_be_bytes());
        // Vectors for autovectored IPL 5 (vec 29 @ 0x74) and IPL 6 (vec 30 @ 0x78) -> RTE at 0x30
        code.resize(0x80, 0);
        code[0x74..0x78].copy_from_slice(&0x0000_0030u32.to_be_bytes());
        code[0x78..0x7C].copy_from_slice(&0x0000_0030u32.to_be_bytes());
        // 0x20: 5279 0004 0000 (ADDQ.W #1, $00040000.L), 60F8 (BRA.S 0x20)
        code[0x20..0x28].copy_from_slice(&[0x52, 0x79, 0x00, 0x04, 0x00, 0x00, 0x60, 0xF8]);
        // 0x30: 4E73 (RTE)
        code[0x30..0x32].copy_from_slice(&[0x4E, 0x73]);

        let loaded = build_synthetic_loaded(desc, &code);
        let mut drv = create_68k_driver(&loaded, &DriverConfig::default()).expect("create 68k");
        let input = FrameInput::default();

        for _ in 0..3 {
            drv.step_frame(&input, true, true);
        }
        let mut io = StateIo::save();
        drv.state(&mut io);
        assert_eq!(io.failed(), None);
        let saved = io.into_bytes();

        drv.step_frame(&input, true, true);
        let fb_a = drv.video_frame().rgba.to_vec();
        let aud_a = drv.audio_samples().to_vec();
        let ram_a = drv.system_ram().unwrap()[..4].to_vec();
        assert_ne!(ram_a, vec![0, 0, 0, 0], "68k should have incremented work RAM");

        drv.step_frame(&input, true, true);
        let mut io = StateIo::load(saved);
        drv.state(&mut io);
        assert_eq!(io.failed(), None);
        drv.step_frame(&input, true, true);
        let fb_b = drv.video_frame().rgba.to_vec();
        let aud_b = drv.audio_samples().to_vec();
        let ram_b = drv.system_ram().unwrap()[..4].to_vec();

        assert_eq!(fb_a, fb_b);
        assert_eq!(aud_a, aud_b);
        assert_eq!(ram_a, ram_b);
        assert_eq!(aud_a.len(), AUDIO_FRAMES_PER_VIDEO_FRAME * 2);
    }
}
