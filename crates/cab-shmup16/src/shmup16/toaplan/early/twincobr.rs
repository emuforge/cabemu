//! Early Toaplan Twin Cobra / Flying Shark / Gulf War II (`twincobr`) and Wardner (`wardner`)
//! arcade board drivers.
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause sources
//! `src/mame/toaplan/twincobr.cpp`, `twincobr.h`, `twincobr_m.cpp`, `twincobr_v.cpp`,
//! `toaplan_dsp.cpp`, `toaplan_scu.cpp`, `toaplipt.h`, and `wardner.cpp`):
//! - `twincobr` / `fshark` / `gulfwar2`:
//!   - Main CPU: Motorola 68000 @ 10 MHz (`twincobr`, `twincobru`) or 7 MHz (`ktiger*`,
//!     `gulfwar2*`, `fshark*`, `skyshark*`, `hishouza*`, `fnshark`).
//!   - Sound CPU: Zilog Z80 @ 3.5 MHz sharing 2 KiB RAM (`$7A000..=$7AFFF` low bytes on 68k,
//!     `$8000..=$87FF` on Z80).
//!   - Sound chip: Yamaha YM3812 (OPL2) @ 3.5 MHz (YM3526 OPL1 on `fnshark`), driving Sound Z80 IRQ.
//!   - Coprocessor: Texas Instruments TMS320C10 DSP @ 14 MHz (3.5 MHz instruction clock) accessing
//!     68000 RAM/sprites/palette through I/O ports 0..=3 (plus i8741 stub on port 2 for `fsharkbt`).
//! - `wardner` / `pyros`:
//!   - Main CPU: Zilog Z80 @ 6 MHz (`24 MHz / 4`) with bankable `$8000..=$FFFF` ROM/RAM view.
//!   - Sound CPU: Zilog Z80 @ 3.5 MHz (`14 MHz / 4`) sharing 2 KiB RAM at `$C000..=$C7FF`.
//!   - Sound chip: Yamaha YM3812 (OPL2) @ 3.5 MHz driving Sound Z80 IRQ.
//!   - Coprocessor: Texas Instruments TMS320C10 DSP @ 14 MHz accessing Z80 work/sprite/palette RAM.
//! - Shared Video (`TwincobrVideo` + Toaplan SCU):
//!   - 320x240 visible (`446x286` @ 7 MHz pixel clock = `54.8786 Hz`).
//!   - 3 port-addressed scrolling tilemaps: BG (64x64 4bpp, 2 RAM banks), FG (64x64 4bpp, 2 ROM
//!     banks), TX (64x32 3bpp), plus 512 buffered 16x16 4bpp SCU sprites with 4 priority levels.
//!   - 1792-entry (2048 on Wardner) `xBGR_555` palette RAM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::tms32010::{ToaplanDsp, ToaplanDspHost};
use crate::shmup16::toaplan::{pal5bit, state_u16_slice};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Twin Cobra / Flying Shark / Gulf War II hardware.
pub const TWINCOBR_DRIVER_ID: &str = "twincobr";
/// Board driver identifier for Wardner / Pyros hardware.
pub const WARDNER_DRIVER_ID: &str = "wardner";

/// Native unrotated framebuffer width in pixels.
const SCREEN_WIDTH: usize = 320;
/// Native unrotated framebuffer height in pixels.
const SCREEN_HEIGHT: usize = 240;
/// Pixel clock in Hz (`28 MHz / 4` on `twincobr`, `14 MHz / 2` on `wardner`).
const PIXEL_CLOCK_HZ: u64 = 7_000_000;
/// Total horizontal pixels per scanline.
const HTOTAL: u64 = 446;
/// Total scanlines per frame (`0..240` visible, `240..286` VBlank).
const VTOTAL: u32 = 286;
/// Visible scanlines per frame.
const VVISIBLE: u32 = 240;
/// Audio Z80 and OPL input cycles per scanline (`3.5 MHz / (7 MHz / 446) = 223` exact).
const AUDIO_CYCLES_PER_LINE: u64 = 223;
/// TMS320C10 instruction cycles per scanline (`(14 MHz / 4) / (7 MHz / 446) = 223` exact).
const DSP_CYCLES_PER_LINE: u64 = 223;
/// Sub-slices per scanline for responsive CPU / DSP / Audio synchronization.
const SLICES_PER_LINE: u64 = 4;

/// Decodes planar 8x8 tiles (MSB plane first) into 1-byte-per-pixel slices.
fn decode_planar_8x8(rom: &[u8], planes: usize) -> Vec<u8> {
    if rom.is_empty() || planes == 0 {
        return Vec::new();
    }
    let plane_size = rom.len() / planes;
    let num_tiles = plane_size / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        let dst = tile * 64;
        for row in 0..8 {
            let row_off = tile * 8 + row;
            for col in 0..8 {
                let bit = 7 - col;
                let mut pen = 0u8;
                for p in 0..planes {
                    let b = rom[p * plane_size + row_off];
                    pen = (pen << 1) | ((b >> bit) & 1);
                }
                out[dst + row * 8 + col] = pen;
            }
        }
    }
    out
}

/// Decodes planar 16x16 SCU sprites (4bpp, MSB plane first, 32 bytes/plane) into 1-byte/pixel.
fn decode_scu_16x16(rom: &[u8]) -> Vec<u8> {
    if rom.is_empty() {
        return Vec::new();
    }
    let plane_size = rom.len() / 4;
    let num_sprites = plane_size / 32;
    let mut out = vec![0u8; num_sprites * 256];
    for spr in 0..num_sprites {
        let dst = spr * 256;
        for row in 0..16 {
            let row_off = spr * 32 + row * 2;
            for col in 0..16 {
                let byte_idx = col >> 3;
                let bit = 7 - (col & 7);
                let mut pen = 0u8;
                for p in 0..4 {
                    let b = rom[p * plane_size + row_off + byte_idx];
                    pen = (pen << 1) | ((b >> bit) & 1);
                }
                out[dst + row * 16 + col] = pen;
            }
        }
    }
    out
}

/// Loads TMS320C10 DSP program ROM bytes from either `"dsp:dsp"` or nibble-split `"dsp_nibble"`.
fn load_dsp_rom(rom_set: &LoadedRomSet) -> Vec<u8> {
    if let Some(nib) = rom_set.region("dsp_nibble")
        && nib.len() >= 0x2000
    {
        let mut out = vec![0u8; 0x1000];
        for i in 0..0x400 {
            out[i * 2] = ((nib[i] & 0x0F) << 4) | (nib[0x400 + i] & 0x0F);
            out[i * 2 + 1] = ((nib[0x800 + i] & 0x0F) << 4) | (nib[0xC00 + i] & 0x0F);
            out[0x800 + i * 2] = ((nib[0x1000 + i] & 0x0F) << 4) | (nib[0x1400 + i] & 0x0F);
            out[0x800 + i * 2 + 1] = ((nib[0x1800 + i] & 0x0F) << 4) | (nib[0x1C00 + i] & 0x0F);
        }
        return out;
    }
    if let Some(dsp) = rom_set.region("dsp:dsp") {
        let len = dsp.len().min(0x1000);
        return dsp[..len].to_vec();
    }
    Vec::new()
}

/// Loads 3-plane 8x8 character ROM bytes from either `"chars"` or `"chars_raw"` (`fnshark`/`wardnerjb`).
fn load_chars_rom(rom_set: &LoadedRomSet) -> Result<Vec<u8>, String> {
    if let Some(raw) = rom_set.region("chars_raw")
        && raw.len() >= 0x18000
    {
        let mut out = vec![0u8; 0xC000];
        out[0x0000..0x4000].copy_from_slice(&raw[0x04000..0x08000]);
        out[0x4000..0x8000].copy_from_slice(&raw[0x0C000..0x10000]);
        out[0x8000..0xC000].copy_from_slice(&raw[0x14000..0x18000]);
        return Ok(out);
    }
    rom_set.region("chars").map(<[u8]>::to_vec).ok_or_else(|| {
        format!("twincobr/wardner: missing 'chars' region for {}", rom_set.desc.shortname)
    })
}

#[inline]
fn xbgr555_to_rgb(word: u16) -> (u8, u8, u8) {
    let r = pal5bit((word & 0x1F) as u8);
    let g = pal5bit(((word >> 5) & 0x1F) as u8);
    let b = pal5bit(((word >> 10) & 0x1F) as u8);
    (r, g, b)
}

#[inline]
fn combine_u16(cur: u16, data: u16, mask: u16) -> u16 {
    (cur & !mask) | (data & mask)
}

/// Shared Twin Cobra / Flying Shark / Wardner tilemap + Toaplan SCU video subsystem.
struct TwincobrVideo {
    chars_gfx: Vec<u8>,
    chars_count: usize,
    fg_gfx: Vec<u8>,
    fg_count: usize,
    bg_gfx: Vec<u8>,
    bg_count: usize,
    scu_gfx: Vec<u8>,
    scu_count: usize,

    tx_vram: [u16; 0x800],
    fg_vram: [u16; 0x1000],
    bg_vram: [u16; 0x2000],
    spriteram: [u16; 0x800],
    spriteram_buf: [u16; 0x800],
    palette_ram: [u16; 0x800],

    tx_offs: u16,
    fg_offs: u16,
    bg_offs: u16,
    tx_scrollx: u16,
    tx_scrolly: u16,
    fg_scrollx: u16,
    fg_scrolly: u16,
    bg_scrollx: u16,
    bg_scrolly: u16,

    bg_ram_bank: u16,
    fg_rom_bank: u16,
    flip_screen: bool,
    display_on: bool,
    scu_xoffs: i32,
    scu_xoffs_flipped: i32,

    palette: Palette,
    pri_buf: Vec<u8>,
    framebuffer: Framebuffer,
}

impl TwincobrVideo {
    fn new(rom_set: &LoadedRomSet, scu_xoffs: i32, scu_xoffs_flipped: i32) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let chars_raw = load_chars_rom(rom_set)?;
        let fg_raw = rom_set.region("fg_tiles").ok_or_else(|| {
            format!("twincobr/wardner: missing 'fg_tiles' region for {shortname}")
        })?;
        let bg_raw = rom_set.region("bg_tiles").ok_or_else(|| {
            format!("twincobr/wardner: missing 'bg_tiles' region for {shortname}")
        })?;
        let scu_raw = rom_set
            .region("scu")
            .ok_or_else(|| format!("twincobr/wardner: missing 'scu' region for {shortname}"))?;

        let chars_gfx = decode_planar_8x8(&chars_raw, 3);
        let fg_gfx = decode_planar_8x8(fg_raw, 4);
        let bg_gfx = decode_planar_8x8(bg_raw, 4);
        let scu_gfx = decode_scu_16x16(scu_raw);

        let chars_count = chars_gfx.len() / 64;
        let fg_count = fg_gfx.len() / 64;
        let bg_count = bg_gfx.len() / 64;
        let scu_count = scu_gfx.len() / 256;

        Ok(Self {
            chars_gfx,
            chars_count,
            fg_gfx,
            fg_count,
            bg_gfx,
            bg_count,
            scu_gfx,
            scu_count,
            tx_vram: [0; 0x800],
            fg_vram: [0; 0x1000],
            bg_vram: [0; 0x2000],
            spriteram: [0; 0x800],
            spriteram_buf: [0; 0x800],
            palette_ram: [0; 0x800],
            tx_offs: 0,
            fg_offs: 0,
            bg_offs: 0,
            tx_scrollx: 0,
            tx_scrolly: 0,
            fg_scrollx: 0,
            fg_scrolly: 0,
            bg_scrollx: 0,
            bg_scrolly: 0,
            bg_ram_bank: 0,
            fg_rom_bank: 0,
            flip_screen: false,
            display_on: false,
            scu_xoffs,
            scu_xoffs_flipped,
            palette: Palette::new(2048),
            pri_buf: vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT],
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        })
    }

    fn reset(&mut self) {
        self.tx_vram.fill(0);
        self.fg_vram.fill(0);
        self.bg_vram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.palette_ram.fill(0);
        for i in 0..2048 {
            self.palette.set_rgb(i, 0, 0, 0);
        }
        self.tx_offs = 0;
        self.fg_offs = 0;
        self.bg_offs = 0;
        self.tx_scrollx = 0;
        self.tx_scrolly = 0;
        self.fg_scrollx = 0;
        self.fg_scrolly = 0;
        self.bg_scrollx = 0;
        self.bg_scrolly = 0;
        self.bg_ram_bank = 0;
        self.fg_rom_bank = 0;
        self.flip_screen = false;
        self.display_on = false;
        self.pri_buf.fill(0);
        self.framebuffer.clear([0, 0, 0, 0xFF]);
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.palette_ram.iter().enumerate() {
            let (r, g, b) = xbgr555_to_rgb(w);
            self.palette.set_rgb(i, r, g, b);
        }
    }

    #[inline]
    fn write_palette_word(&mut self, index: usize, word: u16) {
        if index < self.palette_ram.len() {
            self.palette_ram[index] = word;
            let (r, g, b) = xbgr555_to_rgb(word);
            self.palette.set_rgb(index, r, g, b);
        }
    }

    #[inline]
    fn tx_offs_w(&mut self, data: u16, mask: u16) {
        self.tx_offs = combine_u16(self.tx_offs, data, mask) & 0x07FF;
    }

    #[inline]
    fn bg_offs_w(&mut self, data: u16, mask: u16) {
        self.bg_offs = combine_u16(self.bg_offs, data, mask) & 0x0FFF;
    }

    #[inline]
    fn fg_offs_w(&mut self, data: u16, mask: u16) {
        self.fg_offs = combine_u16(self.fg_offs, data, mask) & 0x0FFF;
    }

    #[inline]
    fn tx_ram_r(&self) -> u16 {
        self.tx_vram[usize::from(self.tx_offs & 0x07FF)]
    }

    #[inline]
    fn tx_ram_w(&mut self, data: u16, mask: u16) {
        let idx = usize::from(self.tx_offs & 0x07FF);
        self.tx_vram[idx] = combine_u16(self.tx_vram[idx], data, mask);
    }

    #[inline]
    fn bg_ram_r(&self) -> u16 {
        let idx = usize::from((self.bg_offs & 0x0FFF) + self.bg_ram_bank);
        self.bg_vram[idx]
    }

    #[inline]
    fn bg_ram_w(&mut self, data: u16, mask: u16) {
        let idx = usize::from((self.bg_offs & 0x0FFF) + self.bg_ram_bank);
        self.bg_vram[idx] = combine_u16(self.bg_vram[idx], data, mask);
    }

    #[inline]
    fn fg_ram_r(&self) -> u16 {
        self.fg_vram[usize::from(self.fg_offs & 0x0FFF)]
    }

    #[inline]
    fn fg_ram_w(&mut self, data: u16, mask: u16) {
        let idx = usize::from(self.fg_offs & 0x0FFF);
        self.fg_vram[idx] = combine_u16(self.fg_vram[idx], data, mask);
    }

    #[inline]
    fn tx_scroll_w(&mut self, axis: usize, data: u16, mask: u16) {
        if axis == 0 {
            self.tx_scrollx = combine_u16(self.tx_scrollx, data, mask);
        } else {
            self.tx_scrolly = combine_u16(self.tx_scrolly, data, mask);
        }
    }

    #[inline]
    fn bg_scroll_w(&mut self, axis: usize, data: u16, mask: u16) {
        if axis == 0 {
            self.bg_scrollx = combine_u16(self.bg_scrollx, data, mask);
        } else {
            self.bg_scrolly = combine_u16(self.bg_scrolly, data, mask);
        }
    }

    #[inline]
    fn fg_scroll_w(&mut self, axis: usize, data: u16, mask: u16) {
        if axis == 0 {
            self.fg_scrollx = combine_u16(self.fg_scrollx, data, mask);
        } else {
            self.fg_scrolly = combine_u16(self.fg_scrolly, data, mask);
        }
    }

    #[inline]
    fn copy_spriteram(&mut self) {
        self.spriteram_buf.copy_from_slice(&self.spriteram);
    }

    fn render(&mut self) {
        if !self.display_on {
            self.framebuffer.clear([0, 0, 0, 0xFF]);
            return;
        }

        self.pri_buf.fill(0);
        let flip = self.flip_screen;

        // MAME `twincobr_v.cpp`:
        // scrolldx(-55, -134), scrolldy(-30, -243) on 320x240 screen.
        // Normal:  map_x = (sx + scrollx + 55) & mask,  map_y = (sy + scrolly + 30) & mask
        // Flipped: map_x = (319 - sx + 134 + scrollx) & mask, map_y = (239 - sy + 243 + scrolly) & mask

        // 1. BG tilemap (64x64 = 512x512, 4bpp, opaque, color base 1024, priority bit 1).
        if self.bg_count > 0 {
            let bank = usize::from(self.bg_ram_bank);
            let scrollx = i32::from(self.bg_scrollx);
            let scrolly = i32::from(self.bg_scrolly);
            for sy in 0..SCREEN_HEIGHT {
                let map_y = if !flip {
                    (sy as i32 + scrolly + 30) & 511
                } else {
                    (SCREEN_HEIGHT as i32 - 1 - sy as i32 + 243 + scrolly) & 511
                } as usize;
                let tile_row = (map_y >> 3) * 64 + bank;
                let py = map_y & 7;
                let row_off = sy * SCREEN_WIDTH;
                for sx in 0..SCREEN_WIDTH {
                    let map_x = if !flip {
                        (sx as i32 + scrollx + 55) & 511
                    } else {
                        (SCREEN_WIDTH as i32 - 1 - sx as i32 + 134 + scrollx) & 511
                    } as usize;
                    let code = self.bg_vram[tile_row + (map_x >> 3)];
                    let tile = usize::from(code & 0x0FFF) % self.bg_count;
                    let color = usize::from((code >> 12) & 0x0F);
                    let pen = self.bg_gfx[tile * 64 + py * 8 + (map_x & 7)];
                    let rgba = self.palette.get(1024 + color * 16 + usize::from(pen));
                    let off = (row_off + sx) * 4;
                    self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                    self.pri_buf[row_off + sx] = 1;
                }
            }
        }

        // 2. FG tilemap (64x64 = 512x512, 4bpp, pen 0 transparent, color base 1280, priority bit 2).
        if self.fg_count > 0 {
            let rom_bank = usize::from(self.fg_rom_bank);
            let scrollx = i32::from(self.fg_scrollx);
            let scrolly = i32::from(self.fg_scrolly);
            for sy in 0..SCREEN_HEIGHT {
                let map_y = if !flip {
                    (sy as i32 + scrolly + 30) & 511
                } else {
                    (SCREEN_HEIGHT as i32 - 1 - sy as i32 + 243 + scrolly) & 511
                } as usize;
                let tile_row = (map_y >> 3) * 64;
                let py = map_y & 7;
                let row_off = sy * SCREEN_WIDTH;
                for sx in 0..SCREEN_WIDTH {
                    let map_x = if !flip {
                        (sx as i32 + scrollx + 55) & 511
                    } else {
                        (SCREEN_WIDTH as i32 - 1 - sx as i32 + 134 + scrollx) & 511
                    } as usize;
                    let code = self.fg_vram[tile_row + (map_x >> 3)];
                    let tile = (usize::from(code & 0x0FFF) | rom_bank) % self.fg_count;
                    let color = usize::from((code >> 12) & 0x0F);
                    let pen = self.fg_gfx[tile * 64 + py * 8 + (map_x & 7)];
                    if pen != 0 {
                        let rgba = self.palette.get(1280 + color * 16 + usize::from(pen));
                        let off = (row_off + sx) * 4;
                        self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                        self.pri_buf[row_off + sx] |= 2;
                    }
                }
            }
        }

        // 3. TX tilemap (64x32 = 512x256, 3bpp, pen 0 transparent, color base 1536, priority bit 4).
        if self.chars_count > 0 {
            let scrollx = i32::from(self.tx_scrollx);
            let scrolly = i32::from(self.tx_scrolly);
            for sy in 0..SCREEN_HEIGHT {
                let map_y = if !flip {
                    (sy as i32 + scrolly + 30) & 255
                } else {
                    (SCREEN_HEIGHT as i32 - 1 - sy as i32 + 243 + scrolly) & 255
                } as usize;
                let tile_row = (map_y >> 3) * 64;
                let py = map_y & 7;
                let row_off = sy * SCREEN_WIDTH;
                for sx in 0..SCREEN_WIDTH {
                    let map_x = if !flip {
                        (sx as i32 + scrollx + 55) & 511
                    } else {
                        (SCREEN_WIDTH as i32 - 1 - sx as i32 + 134 + scrollx) & 511
                    } as usize;
                    let code = self.tx_vram[tile_row + (map_x >> 3)];
                    let tile = usize::from(code & 0x07FF) % self.chars_count;
                    let color = usize::from((code >> 11) & 0x1F);
                    let pen = self.chars_gfx[tile * 64 + py * 8 + (map_x & 7)];
                    if pen != 0 {
                        let rgba = self.palette.get(1536 + color * 8 + usize::from(pen));
                        let off = (row_off + sx) * 4;
                        self.framebuffer.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
                        self.pri_buf[row_off + sx] |= 4;
                    }
                }
            }
        }

        // 4. Toaplan SCU sprites (512 entries, 16x16 4bpp, color base 0, backwards order).
        if self.scu_count > 0 {
            let wi = SCREEN_WIDTH as i32;
            let hi = SCREEN_HEIGHT as i32;
            let mut offs = self.spriteram_buf.len() - 4;
            loop {
                let attr = self.spriteram_buf[offs + 1];
                let priority = (attr >> 10) & 3;
                if priority != 0 {
                    let sy_raw = i32::from(self.spriteram_buf[offs + 3] >> 7);
                    if sy_raw != 0x0100 {
                        let sprite =
                            usize::from(self.spriteram_buf[offs] & 0x07FF) % self.scu_count;
                        let color = usize::from(attr & 0x3F);
                        let flipx = (attr & 0x0100) != 0;
                        let flipy = (attr & 0x0200) != 0;
                        let mut sx = i32::from(self.spriteram_buf[offs + 2] >> 7);
                        if flipx {
                            sx -= self.scu_xoffs_flipped;
                        }
                        sx -= self.scu_xoffs;
                        let sy = sy_raw - 16;

                        let block_mask: u8 = match priority {
                            1 => 2 | 4, // under FG and TX
                            2 => 4,     // under TX
                            _ => 0,     // over everything
                        };

                        let base = sprite * 256;
                        for py in 0..16i32 {
                            let dy = sy + py;
                            if dy < 0 || dy >= hi {
                                continue;
                            }
                            let ty = if flipy { 15 - py } else { py } as usize;
                            let row_off = (dy as usize) * SCREEN_WIDTH;
                            for px in 0..16i32 {
                                let dx = sx + px;
                                if dx < 0 || dx >= wi {
                                    continue;
                                }
                                if (self.pri_buf[row_off + (dx as usize)] & block_mask) != 0 {
                                    continue;
                                }
                                let tx = if flipx { 15 - px } else { px } as usize;
                                let pen = self.scu_gfx[base + ty * 16 + tx];
                                if pen != 0 {
                                    let rgba = self.palette.get(color * 16 + usize::from(pen));
                                    let off = (row_off + (dx as usize)) * 4;
                                    self.framebuffer.rgba_mut()[off..off + 4]
                                        .copy_from_slice(&rgba);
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
    }
}

impl Stateful for TwincobrVideo {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TCVD", 1, |io, _| {
            state_u16_slice(io, &mut self.tx_vram);
            state_u16_slice(io, &mut self.fg_vram);
            state_u16_slice(io, &mut self.bg_vram);
            state_u16_slice(io, &mut self.spriteram);
            state_u16_slice(io, &mut self.spriteram_buf);
            state_u16_slice(io, &mut self.palette_ram);
            self.tx_offs.state(io);
            self.fg_offs.state(io);
            self.bg_offs.state(io);
            self.tx_scrollx.state(io);
            self.tx_scrolly.state(io);
            self.fg_scrollx.state(io);
            self.fg_scrolly.state(io);
            self.bg_scrollx.state(io);
            self.bg_scrolly.state(io);
            self.bg_ram_bank.state(io);
            self.fg_rom_bank.state(io);
            self.flip_screen.state(io);
            self.display_on.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }
}

/// Encodes player joystick and buttons in standard Toaplan active-high format (`toaplipt.h`).
#[inline]
fn encode_toaplan_pad(pad: ArcadePad, include_btn3: bool) -> u8 {
    let mut v = 0u8;
    if pad.has(ArcadePad::UP) {
        v |= 0x01;
    }
    if pad.has(ArcadePad::DOWN) {
        v |= 0x02;
    }
    if pad.has(ArcadePad::LEFT) {
        v |= 0x04;
    }
    if pad.has(ArcadePad::RIGHT) {
        v |= 0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v |= 0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v |= 0x20;
    }
    if include_btn3 && pad.has(ArcadePad::BTN3) {
        v |= 0x40;
    }
    v
}

/// Encodes active-high cabinet system inputs (coins, starts, service, test).
#[inline]
fn encode_toaplan_system(input: &FrameInput) -> u8 {
    let p1 = input.pads[0];
    let p2 = input.pads[1];
    let mut v = 0u8;
    if p1.has(ArcadePad::SERVICE) {
        v |= 0x01;
    }
    if input.service_active || p1.has(ArcadePad::TEST) {
        v |= 0x04;
    }
    if p1.has(ArcadePad::COIN) {
        v |= 0x08;
    }
    if p2.has(ArcadePad::COIN) {
        v |= 0x10;
    }
    if p1.has(ArcadePad::START) {
        v |= 0x20;
    }
    if p2.has(ArcadePad::START) {
        v |= 0x40;
    }
    v
}

/// Hardware sub-variant within the `twincobr` 68k driver family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum TwincobrVariant {
    /// Twin Cobra (World / US): 10 MHz 68000, DSP on mainlatch Q6, YM3812, SCU xoffs (31, 15).
    TwincobrW = 0,
    /// Kyukyoku Tiger (Japan): 7 MHz 68000, DSP on mainlatch Q6, YM3812, SCU xoffs (31, 15).
    Ktiger = 1,
    /// Gulf War II: 7 MHz 68000, DSP on mainlatch Q6, inverted VBlank bit 7, SCU xoffs (31, 15).
    GulfWar2 = 2,
    /// Flying Shark / Sky Shark / Hishou Zame: 7 MHz 68000, DSP on coinlatch Q0, SCU xoffs (32, 14).
    Fshark = 3,
    /// Flying Shark bootleg with 8741 stub on DSP port 2.
    FsharkBt = 4,
    /// Flyin' Shark bootleg with YM3526 (OPL1).
    Fnshark = 5,
}

impl TwincobrVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "twincobr" | "twincobru" => Self::TwincobrW,
            "ktiger" | "ktigera" => Self::Ktiger,
            "gulfwar2" | "gulfwar2a" => Self::GulfWar2,
            "fsharkbt" => Self::FsharkBt,
            "fnshark" => Self::Fnshark,
            _ => Self::Fshark,
        }
    }

    #[inline]
    const fn is_fshark(self) -> bool {
        matches!(self, Self::Fshark | Self::FsharkBt | Self::Fnshark)
    }

    #[inline]
    const fn main_clock_hz(self) -> u64 {
        if matches!(self, Self::TwincobrW) { 10_000_000 } else { 7_000_000 }
    }

    #[inline]
    const fn scu_xoffsets(self) -> (i32, i32) {
        if self.is_fshark() { (32, 14) } else { (31, 15) }
    }
}

/// Early Toaplan `twincobr` / `fshark` / `gulfwar2` 68k + Z80 + TMS320C10 board driver.
pub struct TwincobrDriver {
    rom_set: &'static RomSetDesc,
    variant: TwincobrVariant,
    shortname: &'static str,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,

    main_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    dsp: ToaplanDsp,
    opl: Opl,
    video: TwincobrVideo,

    /// Main 68000 work RAM shared with TMS320C10 (`$30000..=$33FFF`, 16 KiB).
    main_ram: [u8; 0x4000],
    /// 68000 / Z80 shared communication RAM (2 KiB).
    shared_ram: [u8; 0x800],

    int_enable: bool,
    vblank_irq_pending: bool,
    in_vblank: bool,
    main_halted: bool,

    p1_port: u8,
    p2_port: u8,
    system_port: u8,
    dswa: u8,
    dswb: u8,
    config: DriverConfig,

    main_cyc_accum: u64,
    opl_clock_accum: u64,
    audio_sample_accum: u64,
    opl_mono_buf: Vec<i16>,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl TwincobrDriver {
    /// Creates a new `twincobr` / `fshark` / `gulfwar2` board driver instance.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = TwincobrVariant::from_shortname(shortname);

        let main_src = rom_set
            .region("maincpu")
            .ok_or_else(|| format!("twincobr: missing 'maincpu' region for {shortname}"))?;
        let mut main_rom = vec![0u8; 0x30000];
        let copy_len = main_src.len().min(main_rom.len());
        main_rom[..copy_len].copy_from_slice(&main_src[..copy_len]);

        let audio_src = rom_set
            .region("audiocpu")
            .ok_or_else(|| format!("twincobr: missing 'audiocpu' region for {shortname}"))?;
        let mut audio_rom = vec![0u8; 0x8000];
        let acopy = audio_src.len().min(audio_rom.len());
        audio_rom[..acopy].copy_from_slice(&audio_src[..acopy]);

        let dsp_bytes = load_dsp_rom(rom_set);
        let dsp = ToaplanDsp::new(&dsp_bytes, variant == TwincobrVariant::FsharkBt);
        let opl = if variant == TwincobrVariant::Fnshark { Opl::ym3526() } else { Opl::ym3812() };
        let (xoffs, xoffs_flipped) = variant.scu_xoffsets();
        let video = TwincobrVideo::new(rom_set, xoffs, xoffs_flipped)?;

        let mut driver = Self {
            rom_set: rom_set.desc,
            variant,
            shortname,
            main_rom,
            audio_rom,
            main_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            dsp,
            opl,
            video,
            main_ram: [0; 0x4000],
            shared_ram: [0; 0x800],
            int_enable: false,
            vblank_irq_pending: false,
            in_vblank: false,
            main_halted: false,
            p1_port: 0,
            p2_port: 0,
            system_port: 0,
            dswa: 0,
            dswb: 0,
            config: *config,
            main_cyc_accum: 0,
            opl_clock_accum: 0,
            audio_sample_accum: 0,
            opl_mono_buf: Vec::with_capacity(1024),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        driver.refresh_dips(false);
        driver.reset();
        Ok(driver)
    }

    fn refresh_dips(&mut self, service_active: bool) {
        // Active-high DIPs; Demo Sounds ON = bit 3 clear (0x00).
        let mut dswa = if self.variant.is_fshark() || self.shortname == "ktigera" {
            0x01 // Upright cabinet
        } else {
            0x00
        };
        let mut dswb = match self.shortname {
            "ktigera" | "fshark" | "skyshark" | "skysharka" | "fsharkb" | "fsharkbt" => 0x80,
            _ => 0x00,
        };

        if self.config.difficulty != Difficulty::Default {
            let bits = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x01,
                Difficulty::Normal | Difficulty::Default => 0x00,
                Difficulty::Hard => 0x02,
                Difficulty::Hardest => 0x03,
            };
            dswb = (dswb & !0x03) | bits;
        }
        if service_active {
            dswa |= 0x04;
        }
        self.dswa = dswa;
        self.dswb = dswb;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.p1_port = encode_toaplan_pad(input.pads[0], false);
        self.p2_port = encode_toaplan_pad(input.pads[1], false);
        self.system_port = encode_toaplan_system(input);
        self.refresh_dips(input.service_active);
    }

    #[inline]
    fn vblank_port_byte(&self) -> u8 {
        if self.variant == TwincobrVariant::GulfWar2 {
            // Gulf War II has active-low VBlank bit 7 and active-low unused bits 0..6 (all 1 when idle).
            if self.in_vblank { 0x7F } else { 0xFF }
        } else if self.variant.is_fshark() {
            (self.system_port & 0x7F) | if self.in_vblank { 0x80 } else { 0x00 }
        } else if self.in_vblank {
            0x80
        } else {
            0x00
        }
    }

    fn write_mainlatch(&mut self, data: u8) {
        let bit = (data >> 1) & 7;
        let state = (data & 1) != 0;
        match bit {
            2 => {
                self.int_enable = state;
                if !state {
                    self.vblank_irq_pending = false;
                }
            }
            3 => self.video.flip_screen = state,
            4 => self.video.bg_ram_bank = if state { 0x1000 } else { 0x0000 },
            5 => self.video.fg_rom_bank = if state { 0x1000 } else { 0x0000 },
            6 => {
                if !self.variant.is_fshark() {
                    let mut dsp = std::mem::replace(&mut self.dsp, ToaplanDsp::new(&[], false));
                    dsp.dsp_int_w(state, self);
                    self.dsp = dsp;
                }
            }
            7 => self.video.display_on = state,
            _ => {}
        }
    }

    fn write_coinlatch(&mut self, data: u8) {
        let bit = (data >> 1) & 7;
        let state = (data & 1) != 0;
        if bit == 0 && self.variant.is_fshark() {
            let mut dsp = std::mem::replace(&mut self.dsp, ToaplanDsp::new(&[], false));
            dsp.dsp_int_w(state, self);
            self.dsp = dsp;
        }
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x02_FFFE => {
                let i = a as usize;
                u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
            }
            0x03_0000..=0x03_3FFE => {
                let i = (a - 0x03_0000) as usize;
                u16::from_be_bytes([self.main_ram[i], self.main_ram[i + 1]])
            }
            0x04_0000..=0x04_0FFE => self.video.spriteram[((a - 0x04_0000) >> 1) as usize],
            0x05_0000..=0x05_0DFE => self.video.palette_ram[((a - 0x05_0000) >> 1) as usize],
            0x07_8000 => u16::from(self.dswa),
            0x07_8002 => u16::from(self.dswb),
            0x07_8004 => u16::from(self.p1_port),
            0x07_8006 => u16::from(self.p2_port),
            0x07_8008 => u16::from(self.vblank_port_byte()),
            0x07_A000..=0x07_AFFE => u16::from(self.shared_ram[((a - 0x07_A000) >> 1) as usize]),
            0x07_E000 => self.video.tx_ram_r(),
            0x07_E002 => self.video.bg_ram_r(),
            0x07_E004 => self.video.fg_ram_r(),
            _ => 0,
        }
    }

    fn write_m68k_word_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x03_0000..=0x03_3FFE => {
                let i = (a - 0x03_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.main_ram[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.main_ram[i + 1] = data as u8;
                }
            }
            0x04_0000..=0x04_0FFE => {
                let idx = ((a - 0x04_0000) >> 1) as usize;
                self.video.spriteram[idx] = combine_u16(self.video.spriteram[idx], data, mask);
            }
            0x05_0000..=0x05_0DFE => {
                let idx = ((a - 0x05_0000) >> 1) as usize;
                let next = combine_u16(self.video.palette_ram[idx], data, mask);
                self.video.write_palette_word(idx, next);
            }
            0x07_0000 => self.video.tx_scroll_w(0, data, mask),
            0x07_0002 => self.video.tx_scroll_w(1, data, mask),
            0x07_0004 => self.video.tx_offs_w(data, mask),
            0x07_2000 => self.video.bg_scroll_w(0, data, mask),
            0x07_2002 => self.video.bg_scroll_w(1, data, mask),
            0x07_2004 => self.video.bg_offs_w(data, mask),
            0x07_4000 => self.video.fg_scroll_w(0, data, mask),
            0x07_4002 => self.video.fg_scroll_w(1, data, mask),
            0x07_4004 => self.video.fg_offs_w(data, mask),
            0x07_800A => {
                if (mask & 0x00FF) != 0 {
                    self.write_coinlatch(data as u8);
                }
            }
            0x07_800C => {
                if (mask & 0x00FF) != 0 {
                    self.write_mainlatch(data as u8);
                }
            }
            0x07_A000..=0x07_AFFE => {
                if (mask & 0x00FF) != 0 {
                    self.shared_ram[((a - 0x07_A000) >> 1) as usize] = data as u8;
                }
            }
            0x07_E000 => self.video.tx_ram_w(data, mask),
            0x07_E002 => self.video.bg_ram_w(data, mask),
            0x07_E004 => self.video.fg_ram_w(data, mask),
            _ => {}
        }
    }

    fn step_opl_clocks(&mut self, clocks: u64, render_audio: bool) {
        self.opl_clock_accum += clocks;
        let cps = u64::from(self.opl.clocks_per_sample());
        if render_audio {
            while self.opl_clock_accum >= cps {
                self.opl_clock_accum -= cps;
                let s = self.opl.step_sample();
                self.opl_mono_buf.push(s);
            }
        } else {
            let samples = (self.opl_clock_accum / cps) as u32;
            self.opl_clock_accum %= cps;
            if samples > 0 {
                self.opl.step_timers_only(samples);
            }
        }
    }
}

impl ToaplanDspHost for TwincobrDriver {
    fn dsp_decode_addr(&self, data: u16) -> (u32, u32) {
        let seg = u32::from(data & 0xE000) << 3;
        let addr = u32::from(data & 0x1FFF) << 1;
        (seg, addr)
    }

    fn dsp_host_read(&mut self, seg: u32, addr: u32) -> u16 {
        match seg {
            0x30000 | 0x40000 | 0x50000 => self.read_m68k_word(seg + addr),
            _ => 0,
        }
    }

    fn dsp_host_write(&mut self, seg: u32, addr: u32, data: u16) -> bool {
        match seg {
            0x30000 => {
                self.write_m68k_word_masked(seg + addr, data, 0xFFFF);
                addr < 3 && data == 0
            }
            0x40000 | 0x50000 => {
                self.write_m68k_word_masked(seg + addr, data, 0xFFFF);
                false
            }
            _ => false,
        }
    }

    fn dsp_set_host_halt(&mut self, halted: bool) {
        self.main_halted = halted;
    }
}

struct TwincobrM68kBus<'a> {
    drv: &'a mut TwincobrDriver,
}

impl M68kBus for TwincobrM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.drv.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.drv.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.drv.write_m68k_word_masked(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.drv.write_m68k_word_masked(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.drv.write_m68k_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.drv.vblank_irq_pending && self.drv.int_enable { 4 } else { 0 }
    }
}

struct TwincobrAudioBus<'a> {
    drv: &'a mut TwincobrDriver,
}

impl Z80Bus for TwincobrAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.drv.audio_rom[usize::from(address)],
            0x8000..=0x87FF => self.drv.shared_ram[usize::from(address - 0x8000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x8000..=0x87FF).contains(&address) {
            self.drv.shared_ram[usize::from(address - 0x8000)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x00 => self.drv.opl.read_port(0),
            0x01 => self.drv.opl.read_port(1),
            0x10 => {
                if self.drv.variant.is_fshark() {
                    0x00
                } else {
                    self.drv.system_port & 0x7F
                }
            }
            0x40 => self.drv.dswa,
            0x50 => self.drv.dswb,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => self.drv.opl.write_port(0, value),
            0x01 => self.drv.opl.write_port(1, value),
            0x20 => self.drv.write_coinlatch(value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.opl.irq()
    }
}

impl ArcadeDriver for TwincobrDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let mhz = self.variant.main_clock_hz() / 1_000_000;
        let fm = if self.variant == TwincobrVariant::Fnshark { "YM3526" } else { "YM3812" };
        format!(
            "M68000 ({mhz} MHz), Z80 (3.5 MHz), TMS320C10 DSP (14 MHz), {fm}, Toaplan SCU 320x240"
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_clk = (self.variant.main_clock_hz() * speed_pct) / 100;

        let frame_pixels = HTOTAL * u64::from(VTOTAL);
        let sr = u64::from(self.audio_mixer.sample_rate());
        self.audio_sample_accum += sr * frame_pixels;
        let out_frames = (self.audio_sample_accum / PIXEL_CLOCK_HZ) as usize;
        self.audio_sample_accum %= PIXEL_CLOCK_HZ;

        self.opl_mono_buf.clear();

        // The frame starts at VBLANK (line 240) on the 68000's clock (`crate::frame`).
        let frame_main = main_clk * frame_pixels / PIXEL_CLOCK_HZ;
        let (start, _) = crate::frame::bounds(self.main_cpu.cycles(), frame_main);
        let slices = u64::from(VTOTAL) * SLICES_PER_LINE;
        for i in 0..VTOTAL {
            let line = (VVISIBLE + i) % VTOTAL;
            if line == 0 {
                self.in_vblank = false;
            } else if line == VVISIBLE {
                self.in_vblank = true;
                if start >= 0 {
                    self.video.copy_spriteram();
                    if self.int_enable {
                        self.vblank_irq_pending = true;
                        self.main_cpu.invalidate_irq_cache();
                    }
                }
            }

            for slice in 0..SLICES_PER_LINE {
                let k = u64::from(i) * SLICES_PER_LINE + slice + 1;
                let main_target = crate::frame::at(start, frame_main * k / slices);
                let audio_slice = ((AUDIO_CYCLES_PER_LINE * (slice + 1)) / SLICES_PER_LINE)
                    - ((AUDIO_CYCLES_PER_LINE * slice) / SLICES_PER_LINE);
                let dsp_slice = ((DSP_CYCLES_PER_LINE * (slice + 1)) / SLICES_PER_LINE)
                    - ((DSP_CYCLES_PER_LINE * slice) / SLICES_PER_LINE);

                // Run M68000 (stops immediately if DSP halts host mid-slice; time goes on).
                {
                    let mut cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
                    while !self.main_halted && cpu.cycles() < main_target {
                        let mut bus = TwincobrM68kBus { drv: self };
                        cpu.step(&mut bus);
                    }
                    if self.main_halted && cpu.cycles() < main_target {
                        cpu.set_cycles(main_target);
                    }
                    self.main_cpu = cpu;
                }

                // Run TMS320C10 DSP when enabled.
                if self.dsp.is_on() && dsp_slice > 0 {
                    let mut dsp = std::mem::replace(&mut self.dsp, ToaplanDsp::new(&[], false));
                    dsp.run_cycles(dsp_slice, self);
                    self.dsp = dsp;
                }

                // Run Audio Z80 + OPL in lockstep.
                if audio_slice > 0 {
                    let target = self.audio_cpu.cycles() + audio_slice;
                    let mut cpu = std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
                    {
                        let mut bus = TwincobrAudioBus { drv: self };
                        cpu.run(&mut bus, target);
                    }
                    self.audio_cpu = cpu;
                    self.step_opl_clocks(audio_slice, render_audio);
                }
            }
        }

        if render_video {
            self.video.render();
        }

        if render_audio {
            self.audio_mixer.begin_frame(out_frames);
            self.audio_mixer.mix_resampled_mono(&self.opl_mono_buf, 256);
            self.audio_mixer.finish_frame(false);
        } else {
            self.audio_mixer.begin_frame(0);
            self.audio_mixer.finish_frame(false);
        }

        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.shared_ram.fill(0);
        self.video.reset();
        self.dsp.reset();
        self.opl.reset();
        self.int_enable = false;
        self.vblank_irq_pending = false;
        self.in_vblank = false;
        self.main_halted = false;
        self.main_cyc_accum = 0;
        self.opl_clock_accum = 0;
        self.audio_sample_accum = 0;
        self.audio_mixer.reset();
        self.frame_count = 0;

        let mut cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = TwincobrM68kBus { drv: self };
            cpu.reset(&mut bus);
        }
        self.main_cpu = cpu;
        self.audio_cpu.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.video.framebuffer.width(),
            height: self.video.framebuffer.height(),
            rgba: self.video.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.refresh_dips(false);
    }

    fn fast_boot_frames(&self) -> usize {
        320
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TWCB", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.dsp.state(io);
            self.opl.state(io);
            self.video.state(io);
            io.bytes(&mut self.main_ram);
            io.bytes(&mut self.shared_ram);
            self.int_enable.state(io);
            self.vblank_irq_pending.state(io);
            self.in_vblank.state(io);
            self.main_halted.state(io);
            self.main_cyc_accum.state(io);
            self.opl_clock_accum.state(io);
            self.audio_sample_accum.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}

/// Factory constructor for `twincobr` / `fshark` / `gulfwar2` arcade boards.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_twincobr_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TwincobrDriver::new(rom_set, config)?))
}

/// Early Toaplan `wardner` / `pyros` Dual-Z80 + TMS320C10 + YM3812 board driver.
pub struct WardnerDriver {
    rom_set: &'static RomSetDesc,
    shortname: &'static str,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    dsp: ToaplanDsp,
    opl: Opl,
    video: TwincobrVideo,

    /// Main Z80 work RAM (`$7000..=$7FFF`, 4 KiB, shared with TMS320C10).
    work_ram: [u8; 0x1000],
    /// Main / Audio Z80 shared RAM (`$C000..=$C7FF`, 2 KiB).
    shared_ram: [u8; 0x800],
    /// Audio Z80 extra RAM (`$8000..=$807F`, 128 B) and `$C800..=$CFFF` (2 KiB).
    audio_low_ram: [u8; 0x80],
    audio_high_ram: [u8; 0x800],

    rom_bank: u8,
    int_enable: bool,
    vblank_irq_pending: bool,
    in_vblank: bool,
    main_halted: bool,

    p1_port: u8,
    p2_port: u8,
    system_port: u8,
    dswa: u8,
    dswb: u8,
    config: DriverConfig,

    main_cyc_accum: u64,
    opl_clock_accum: u64,
    audio_sample_accum: u64,
    opl_mono_buf: Vec<i16>,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl WardnerDriver {
    /// Creates a new `wardner` / `pyros` board driver instance.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;

        let main_src = rom_set
            .region("maincpu")
            .ok_or_else(|| format!("wardner: missing 'maincpu' region for {shortname}"))?;
        let mut main_rom = vec![0xFFu8; main_src.len().max(0x40000)];
        main_rom[..main_src.len()].copy_from_slice(main_src);

        let audio_src = rom_set
            .region("audiocpu")
            .ok_or_else(|| format!("wardner: missing 'audiocpu' region for {shortname}"))?;
        let mut audio_rom = vec![0u8; 0x8000];
        let acopy = audio_src.len().min(audio_rom.len());
        audio_rom[..acopy].copy_from_slice(&audio_src[..acopy]);

        let dsp_bytes = load_dsp_rom(rom_set);
        let dsp = ToaplanDsp::new(&dsp_bytes, false);
        let video = TwincobrVideo::new(rom_set, 32, 14)?;

        let mut driver = Self {
            rom_set: rom_set.desc,
            shortname,
            main_rom,
            audio_rom,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            dsp,
            opl: Opl::ym3812(),
            video,
            work_ram: [0; 0x1000],
            shared_ram: [0; 0x800],
            audio_low_ram: [0; 0x80],
            audio_high_ram: [0; 0x800],
            rom_bank: 0,
            int_enable: false,
            vblank_irq_pending: false,
            in_vblank: false,
            main_halted: false,
            p1_port: 0,
            p2_port: 0,
            system_port: 0,
            dswa: 0x01,
            dswb: 0x00,
            config: *config,
            main_cyc_accum: 0,
            opl_clock_accum: 0,
            audio_sample_accum: 0,
            opl_mono_buf: Vec::with_capacity(1024),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        driver.refresh_dips(false);
        driver.reset();
        Ok(driver)
    }

    fn refresh_dips(&mut self, service_active: bool) {
        let mut dswa = 0x01u8; // Upright, Demo Sounds ON (bit 3 clear)
        let mut dswb = if self.shortname == "wardnerjb" { 0x20 } else { 0x00 }; // 3 lives default
        if self.config.difficulty != Difficulty::Default {
            let bits = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x01,
                Difficulty::Normal | Difficulty::Default => 0x00,
                Difficulty::Hard => 0x02,
                Difficulty::Hardest => 0x03,
            };
            dswb = (dswb & !0x03) | bits;
        }
        if service_active {
            dswa |= 0x04;
        }
        self.dswa = dswa;
        self.dswb = dswb;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.p1_port = encode_toaplan_pad(input.pads[0], true);
        self.p2_port = encode_toaplan_pad(input.pads[1], false);
        self.system_port = encode_toaplan_system(input);
        self.refresh_dips(input.service_active);
    }

    fn write_mainlatch(&mut self, data: u8) {
        let bit = (data >> 1) & 7;
        let state = (data & 1) != 0;
        match bit {
            2 => {
                self.int_enable = state;
                if !state {
                    self.vblank_irq_pending = false;
                }
            }
            3 => self.video.flip_screen = state,
            4 => self.video.bg_ram_bank = if state { 0x1000 } else { 0x0000 },
            5 => self.video.fg_rom_bank = if state { 0x1000 } else { 0x0000 },
            6 => self.video.display_on = state,
            _ => {}
        }
    }

    fn write_coinlatch(&mut self, data: u8) {
        let bit = (data >> 1) & 7;
        let state = (data & 1) != 0;
        if bit == 0 {
            let mut dsp = std::mem::replace(&mut self.dsp, ToaplanDsp::new(&[], false));
            dsp.dsp_int_w(state, self);
            self.dsp = dsp;
        }
    }

    fn main_read_byte(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x6FFF => self.main_rom[usize::from(addr)],
            0x7000..=0x7FFF => self.work_ram[usize::from(addr - 0x7000)],
            0x8000..=0xFFFF => {
                if self.rom_bank == 0 {
                    match addr {
                        0x8000..=0x8FFF => {
                            let off = usize::from(addr - 0x8000);
                            let w = self.video.spriteram[off >> 1];
                            if (off & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
                        }
                        0xA000..=0xAFFF => {
                            let off = usize::from(addr - 0xA000);
                            let w = self.video.palette_ram[off >> 1];
                            if (off & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
                        }
                        0xC000..=0xC7FF => self.shared_ram[usize::from(addr - 0xC000)],
                        _ => 0xFF,
                    }
                } else {
                    let bank = usize::from(self.rom_bank & 7);
                    let off = bank * 0x8000 + usize::from(addr - 0x8000);
                    self.main_rom.get(off).copied().unwrap_or(0xFF)
                }
            }
        }
    }

    fn main_write_byte(&mut self, addr: u16, value: u8) {
        match addr {
            0x7000..=0x7FFF => self.work_ram[usize::from(addr - 0x7000)] = value,
            0x8000..=0x8FFF => {
                let off = usize::from(addr - 0x8000);
                let idx = off >> 1;
                let shift = (off & 1) * 8;
                let mask = 0x00FFu16 << shift;
                self.video.spriteram[idx] =
                    combine_u16(self.video.spriteram[idx], u16::from(value) << shift, mask);
            }
            0xA000..=0xAFFF => {
                let off = usize::from(addr - 0xA000);
                let idx = off >> 1;
                let shift = (off & 1) * 8;
                let mask = 0x00FFu16 << shift;
                let next =
                    combine_u16(self.video.palette_ram[idx], u16::from(value) << shift, mask);
                self.video.write_palette_word(idx, next);
            }
            0xC000..=0xC7FF => self.shared_ram[usize::from(addr - 0xC000)] = value,
            _ => {}
        }
    }

    fn step_opl_clocks(&mut self, clocks: u64, render_audio: bool) {
        self.opl_clock_accum += clocks;
        let cps = u64::from(self.opl.clocks_per_sample());
        if render_audio {
            while self.opl_clock_accum >= cps {
                self.opl_clock_accum -= cps;
                let s = self.opl.step_sample();
                self.opl_mono_buf.push(s);
            }
        } else {
            let samples = (self.opl_clock_accum / cps) as u32;
            self.opl_clock_accum %= cps;
            if samples > 0 {
                self.opl.step_timers_only(samples);
            }
        }
    }
}

impl ToaplanDspHost for WardnerDriver {
    fn dsp_decode_addr(&self, data: u16) -> (u32, u32) {
        let mut seg = u32::from(data & 0xE000);
        let addr = u32::from(data & 0x07FF) << 1;
        if seg == 0x6000 {
            seg = 0x7000;
        }
        (seg, addr)
    }

    fn dsp_host_read(&mut self, seg: u32, addr: u32) -> u16 {
        match seg {
            0x7000 | 0x8000 | 0xA000 => {
                let a = (seg + addr) as u16;
                let lo = self.main_read_byte(a);
                let hi = self.main_read_byte(a.wrapping_add(1));
                u16::from_le_bytes([lo, hi])
            }
            _ => 0,
        }
    }

    fn dsp_host_write(&mut self, seg: u32, addr: u32, data: u16) -> bool {
        match seg {
            0x7000 | 0x8000 | 0xA000 => {
                let a = (seg + addr) as u16;
                self.main_write_byte(a, data as u8);
                self.main_write_byte(a.wrapping_add(1), (data >> 8) as u8);
                seg == 0x7000 && addr < 3 && data == 0
            }
            _ => false,
        }
    }

    fn dsp_set_host_halt(&mut self, halted: bool) {
        self.main_halted = halted;
    }
}

struct WardnerMainBus<'a> {
    drv: &'a mut WardnerDriver,
}

impl Z80Bus for WardnerMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.drv.main_read_byte(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.drv.main_write_byte(address, value);
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x50 => self.drv.dswa,
            0x52 => self.drv.dswb,
            0x54 => self.drv.p1_port,
            0x56 => self.drv.p2_port,
            0x58 => (self.drv.system_port & 0x7F) | if self.drv.in_vblank { 0x80 } else { 0x00 },
            p @ 0x60..=0x65 => {
                let off = p - 0x60;
                let shift = (off & 1) * 8;
                let word = match off >> 1 {
                    0 => self.drv.video.tx_ram_r(),
                    1 => self.drv.video.bg_ram_r(),
                    2 => self.drv.video.fg_ram_r(),
                    _ => 0,
                };
                (word >> shift) as u8
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        let shift = (p & 1) * 8;
        let mask = 0x00FFu16 << shift;
        let data = u16::from(value) << shift;
        match p {
            0x10..=0x13 => self.drv.video.tx_scroll_w(usize::from((p - 0x10) >> 1), data, mask),
            0x14..=0x15 => self.drv.video.tx_offs_w(data, mask),
            0x20..=0x23 => self.drv.video.bg_scroll_w(usize::from((p - 0x20) >> 1), data, mask),
            0x24..=0x25 => self.drv.video.bg_offs_w(data, mask),
            0x30..=0x33 => self.drv.video.fg_scroll_w(usize::from((p - 0x30) >> 1), data, mask),
            0x34..=0x35 => self.drv.video.fg_offs_w(data, mask),
            0x5A => self.drv.write_coinlatch(value),
            0x5C => self.drv.write_mainlatch(value),
            0x60..=0x65 => {
                let off = p - 0x60;
                match off >> 1 {
                    0 => self.drv.video.tx_ram_w(data, mask),
                    1 => self.drv.video.bg_ram_w(data, mask),
                    2 => self.drv.video.fg_ram_w(data, mask),
                    _ => {}
                }
            }
            0x70 => self.drv.rom_bank = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.vblank_irq_pending && self.drv.int_enable
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.vblank_irq_pending = false;
        0xFF
    }
}

struct WardnerAudioBus<'a> {
    drv: &'a mut WardnerDriver,
}

impl Z80Bus for WardnerAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.drv.audio_rom[usize::from(address)],
            0x8000..=0x807F => self.drv.audio_low_ram[usize::from(address - 0x8000)],
            0xC000..=0xC7FF => self.drv.shared_ram[usize::from(address - 0xC000)],
            0xC800..=0xCFFF => self.drv.audio_high_ram[usize::from(address - 0xC800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x807F => self.drv.audio_low_ram[usize::from(address - 0x8000)] = value,
            0xC000..=0xC7FF => self.drv.shared_ram[usize::from(address - 0xC000)] = value,
            0xC800..=0xCFFF => self.drv.audio_high_ram[usize::from(address - 0xC800)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x00 => self.drv.opl.read_port(0),
            0x01 => self.drv.opl.read_port(1),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => self.drv.opl.write_port(0, value),
            0x01 => self.drv.opl.write_port(1, value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.opl.irq()
    }
}

impl ArcadeDriver for WardnerDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Dual Z80 (6 MHz / 3.5 MHz), TMS320C10 DSP (14 MHz), YM3812, Toaplan SCU 320x240"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_clk = (6_000_000 * speed_pct) / 100;

        let frame_pixels = HTOTAL * u64::from(VTOTAL);
        let sr = u64::from(self.audio_mixer.sample_rate());
        self.audio_sample_accum += sr * frame_pixels;
        let out_frames = (self.audio_sample_accum / PIXEL_CLOCK_HZ) as usize;
        self.audio_sample_accum %= PIXEL_CLOCK_HZ;

        self.opl_mono_buf.clear();

        for line in 0..VTOTAL {
            if line == 0 {
                self.in_vblank = false;
            } else if line == VVISIBLE {
                if render_video {
                    self.video.render();
                }
                self.in_vblank = true;
                self.video.copy_spriteram();
                if self.int_enable {
                    self.vblank_irq_pending = true;
                }
            }

            self.main_cyc_accum += main_clk * HTOTAL;
            let line_main = self.main_cyc_accum / PIXEL_CLOCK_HZ;
            self.main_cyc_accum %= PIXEL_CLOCK_HZ;

            for slice in 0..SLICES_PER_LINE {
                let main_slice = ((line_main * (slice + 1)) / SLICES_PER_LINE)
                    - ((line_main * slice) / SLICES_PER_LINE);
                let audio_slice = ((AUDIO_CYCLES_PER_LINE * (slice + 1)) / SLICES_PER_LINE)
                    - ((AUDIO_CYCLES_PER_LINE * slice) / SLICES_PER_LINE);
                let dsp_slice = ((DSP_CYCLES_PER_LINE * (slice + 1)) / SLICES_PER_LINE)
                    - ((DSP_CYCLES_PER_LINE * slice) / SLICES_PER_LINE);

                if !self.main_halted && main_slice > 0 {
                    let target = self.main_cpu.cycles() + main_slice;
                    let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
                    while !self.main_halted && cpu.cycles() < target {
                        let mut bus = WardnerMainBus { drv: self };
                        cpu.step(&mut bus);
                    }
                    self.main_cpu = cpu;
                }

                if self.dsp.is_on() && dsp_slice > 0 {
                    let mut dsp = std::mem::replace(&mut self.dsp, ToaplanDsp::new(&[], false));
                    dsp.run_cycles(dsp_slice, self);
                    self.dsp = dsp;
                }

                if audio_slice > 0 {
                    let target = self.audio_cpu.cycles() + audio_slice;
                    let mut cpu = std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
                    {
                        let mut bus = WardnerAudioBus { drv: self };
                        cpu.run(&mut bus, target);
                    }
                    self.audio_cpu = cpu;
                    self.step_opl_clocks(audio_slice, render_audio);
                }
            }
        }

        if render_audio {
            self.audio_mixer.begin_frame(out_frames);
            self.audio_mixer.mix_resampled_mono(&self.opl_mono_buf, 256);
            self.audio_mixer.finish_frame(false);
        } else {
            self.audio_mixer.begin_frame(0);
            self.audio_mixer.finish_frame(false);
        }

        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.dsp.reset();
        self.opl.reset();
        self.video.reset();
        self.work_ram.fill(0);
        self.shared_ram.fill(0);
        self.audio_low_ram.fill(0);
        self.audio_high_ram.fill(0);
        self.rom_bank = 0;
        self.int_enable = false;
        self.vblank_irq_pending = false;
        self.in_vblank = false;
        self.main_halted = false;
        self.main_cyc_accum = 0;
        self.opl_clock_accum = 0;
        self.audio_sample_accum = 0;
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.video.framebuffer.width(),
            height: self.video.framebuffer.height(),
            rgba: self.video.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.refresh_dips(false);
    }

    fn fast_boot_frames(&self) -> usize {
        1650
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WARD", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.dsp.state(io);
            self.opl.state(io);
            self.video.state(io);
            io.bytes(&mut self.work_ram);
            io.bytes(&mut self.shared_ram);
            io.bytes(&mut self.audio_low_ram);
            io.bytes(&mut self.audio_high_ram);
            self.rom_bank.state(io);
            self.int_enable.state(io);
            self.vblank_irq_pending.state(io);
            self.in_vblank.state(io);
            self.main_halted.state(io);
            self.main_cyc_accum.state(io);
            self.opl_clock_accum.state(io);
            self.audio_sample_accum.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Factory constructor for `wardner` / `pyros` arcade boards.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_wardner_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(WardnerDriver::new(rom_set, config)?))
}
