//! IGS023 PolyGame Master (PGM) video processor (`448x224`, 15-bit xRGB555).
//!
//! Derived from audited MAME `mame0289` (`src/mame/igs/igs023_video.cpp`,
//! `src/mame/igs/igs023_video.h`, BSD-3-Clause).
//!
//! Layers and hardware features:
//! - Background tilemap: `64x16` tiles of `32x32` 5bpp packed LSB-first pixels
//!   (`32` palettes x `32` colors at palette base `0x400`, pen `31` transparent),
//!   with global X/Y scroll and per-scanline row scroll;
//! - Zoomed/flipped hardware sprites: up to `256` entries DMA'd from main RAM
//!   `0x0000..=0x09FF` on VBlank rising edge when `ctrl` bit 0 is set, rendered
//!   from 16-bit LE mask (`B`) and 5bpp packed color (`A`) ROMs with 32-bit
//!   per-axis zoom/shrink masks (`32` palettes x `32` colors at base `0x000`);
//! - Text overlay tilemap: `64x32` tiles of `8x8` 4bpp packed LSB-nibble pixels
//!   (`32` palettes x `16` colors at palette base `0x800`, pen `15` transparent),
//!   with global X/Y scroll;
//! - Palette RAM: `0x1400` bytes (`2560` xRGB555 entries, clear pen `0x3FF`).

use cab_sched::rgb555_to_rgba;
use forge_state::{StateIo, Stateful};

/// Visible framebuffer width in pixels.
pub const PGM_WIDTH: usize = 448;
/// Visible framebuffer height in pixels.
pub const PGM_HEIGHT: usize = 224;
/// Total scanlines per frame (including vertical blanking).
pub const PGM_TOTAL_LINES: u16 = 264;
/// Palette entry count (`0x1400 / 2 = 2560`).
pub const PGM_PALETTE_ENTRIES: usize = 0x0A00;
/// Maximum sprites parsed per frame (`0x0A00 / 10 = 256`).
const MAX_SPRITES: usize = 256;

/// Parsed hardware sprite descriptor buffered on VBlank DMA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SpriteEntry {
    x: i32,
    y: i32,
    xgrow: bool,
    ygrow: bool,
    xzoom: u32,
    yzoom: u32,
    color: u16,
    offs: u32,
    width: usize,
    height: usize,
    flip: u8,
    pri: u8,
}

/// Complete IGS023 video processor state.
#[derive(Clone, Debug)]
pub struct Igs023Video {
    /// Background tilemap RAM (`0x1000` bytes = `2048` big-endian words).
    bg_videoram: Vec<u16>,
    /// Text tilemap RAM (`0x2000` bytes = `4096` big-endian words).
    tx_videoram: Vec<u16>,
    /// Per-scanline background horizontal row-scroll RAM (`0x1000` bytes = `2048` words).
    rowscrollram: Vec<u16>,
    /// Internal sprite buffer RAM (`0x1000` bytes = `2048` words, 8 words per slot).
    spritebuffer: Vec<u16>,
    /// Sprite zoom/shrink bitmask table (`0x40` bytes = `32` words = `16` 32-bit entries).
    zoomram: [u16; 32],
    /// Raw xRGB555 palette RAM (`0x1400` bytes = `2560` big-endian words).
    palette_raw: Vec<u16>,
    /// Cached RGBA8888 palette lookup table (`2560` entries).
    palette_rgba: Vec<[u8; 4]>,

    /// Parsed sprite list captured by VBlank DMA.
    spritelist: Vec<SpriteEntry>,

    // Video registers (`0xB02000..=0xB0E001`).
    bg_yscroll: u16,
    bg_xscroll: u16,
    bg_scale: u16,
    tx_yscroll: u16,
    tx_xscroll: u16,
    ctrl: u16,

    // Pre-allocated frame composition buffers (zero per-frame heap allocations).
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    rgba_buf: Vec<u8>,
}

impl Default for Igs023Video {
    fn default() -> Self {
        Self::new()
    }
}

impl Igs023Video {
    /// Creates a freshly initialized IGS023 video chip.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bg_videoram: vec![0; 0x0800],
            tx_videoram: vec![0; 0x1000],
            rowscrollram: vec![0; 0x0800],
            spritebuffer: vec![0; 0x0800],
            zoomram: [0; 32],
            palette_raw: vec![0; PGM_PALETTE_ENTRIES],
            palette_rgba: vec![[0, 0, 0, 0xFF]; PGM_PALETTE_ENTRIES],
            spritelist: Vec::with_capacity(MAX_SPRITES),
            bg_yscroll: 0,
            bg_xscroll: 0,
            bg_scale: 0,
            tx_yscroll: 0,
            tx_xscroll: 0,
            ctrl: 0,
            pen_buf: vec![0; PGM_WIDTH * PGM_HEIGHT],
            pri_buf: vec![0; PGM_WIDTH * PGM_HEIGHT],
            rgba_buf: vec![0; PGM_WIDTH * PGM_HEIGHT * 4],
        }
    }

    /// Resets video registers and internal buffers to power-on state.
    pub fn reset(&mut self) {
        self.bg_videoram.fill(0);
        self.tx_videoram.fill(0);
        self.rowscrollram.fill(0);
        self.spritebuffer.fill(0);
        self.zoomram = [0; 32];
        self.palette_raw.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.spritelist.clear();
        self.bg_yscroll = 0;
        self.bg_xscroll = 0;
        self.bg_scale = 0;
        self.tx_yscroll = 0;
        self.tx_xscroll = 0;
        self.ctrl = 0;
        self.pen_buf.fill(0);
        self.pri_buf.fill(0);
        self.rgba_buf.fill(0);
    }

    /// Returns the most recently rendered RGBA8888 framebuffer (`448 * 224 * 4` bytes).
    #[inline]
    #[must_use]
    pub fn rgba_frame(&self) -> &[u8] {
        &self.rgba_buf
    }

    /// Reads a 16-bit word from the VRAM space (`0x900000..=0x907FFF`, byte offset `addr & 0x7FFE`).
    #[inline]
    #[must_use]
    pub fn read_vram_word(&self, byte_offset: u32) -> u16 {
        let a = (byte_offset & 0x7FFE) as usize;
        match a {
            0x0000..=0x3FFE => self.bg_videoram[(a & 0x0FFE) >> 1],
            0x4000..=0x6FFE => self.tx_videoram[(a & 0x1FFE) >> 1],
            0x7000..=0x7FFE => self.rowscrollram[(a & 0x0FFE) >> 1],
            _ => 0,
        }
    }

    /// Writes a 16-bit word to the VRAM space with byte-enable mask (`0xFF00` / `0x00FF` / `0xFFFF`).
    #[inline]
    pub fn write_vram_word(&mut self, byte_offset: u32, data: u16, mask: u16) {
        let a = (byte_offset & 0x7FFE) as usize;
        match a {
            0x0000..=0x3FFE => {
                let slot = &mut self.bg_videoram[(a & 0x0FFE) >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x4000..=0x6FFE => {
                let slot = &mut self.tx_videoram[(a & 0x1FFE) >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x7000..=0x7FFE => {
                let slot = &mut self.rowscrollram[(a & 0x0FFE) >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            _ => {}
        }
    }

    /// Reads a 16-bit word from palette RAM (`0xA00000..=0xA013FF`, byte offset `0..=0x13FE`).
    #[inline]
    #[must_use]
    pub fn read_palette_word(&self, byte_offset: u32) -> u16 {
        let idx = ((byte_offset & 0x1FFE) >> 1) as usize;
        self.palette_raw.get(idx).copied().unwrap_or(0)
    }

    /// Writes a 16-bit word to palette RAM with byte-enable mask.
    #[inline]
    pub fn write_palette_word(&mut self, byte_offset: u32, data: u16, mask: u16) {
        let idx = ((byte_offset & 0x1FFE) >> 1) as usize;
        if idx < self.palette_raw.len() {
            let val = (self.palette_raw[idx] & !mask) | (data & mask);
            self.palette_raw[idx] = val;
            self.palette_rgba[idx] = rgb555_to_rgba(val);
        }
    }

    /// Reads a 16-bit word from video register space (`0xB00000..=0xB0FFFF`).
    #[inline]
    #[must_use]
    pub fn read_reg_word(&self, byte_offset: u32, current_vpos: u16) -> u16 {
        let a = (byte_offset & 0xFFFE) as usize;
        match a {
            0x0000..=0x0FFE => self.spritebuffer[a >> 1],
            0x1000..=0x103E => self.zoomram[(a - 0x1000) >> 1],
            0x2000 => self.bg_yscroll,
            0x3000 => self.bg_xscroll,
            0x4000 => self.bg_scale,
            0x5000 => self.tx_yscroll,
            0x6000 => self.tx_xscroll,
            0x7000 => current_vpos,
            0xE000 => self.ctrl,
            _ => 0,
        }
    }

    /// Writes a 16-bit word to video register space (`0xB00000..=0xB0FFFF`).
    #[inline]
    pub fn write_reg_word(&mut self, byte_offset: u32, data: u16, mask: u16) {
        let a = (byte_offset & 0xFFFE) as usize;
        match a {
            0x0000..=0x0FFE => {
                let slot = &mut self.spritebuffer[a >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x1000..=0x103E => {
                let slot = &mut self.zoomram[(a - 0x1000) >> 1];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x2000 => self.bg_yscroll = (self.bg_yscroll & !mask) | (data & mask),
            0x3000 => self.bg_xscroll = (self.bg_xscroll & !mask) | (data & mask),
            0x4000 => self.bg_scale = (self.bg_scale & !mask) | (data & mask),
            0x5000 => self.tx_yscroll = (self.tx_yscroll & !mask) | (data & mask),
            0x6000 => self.tx_xscroll = (self.tx_xscroll & !mask) | (data & mask),
            0xE000 => self.ctrl = (self.ctrl & !mask) | (data & mask),
            _ => {}
        }
    }

    /// Performs VBlank sprite DMA from main 68000 work RAM (`0x0000..=0x09FF`) and
    /// latches the frame's sprite list (matches `igs023_video_device::get_sprites`).
    pub fn latch_sprites_from_mainram(&mut self, main_ram: &[u8]) {
        // Hardware sprite DMA runs only when ctrl bit 0 is set.
        if (self.ctrl & 0x0001) == 0 {
            return;
        }

        // Hardware masks verified on PCB (igs023_video.cpp:sprite_dma).
        const RAM_MASK: [u16; 5] = [0xFFFF, 0xFBFF, 0x7FFF, 0xFFFF, 0xFFFF];

        let mut src_word = 0usize;
        for i in 0..MAX_SPRITES {
            let dst = i * 8;
            for (w, &rmask) in RAM_MASK.iter().enumerate() {
                let byte_off = src_word * 2;
                let raw = if byte_off + 1 < main_ram.len() {
                    u16::from_be_bytes([main_ram[byte_off], main_ram[byte_off + 1]])
                } else {
                    0
                };
                self.spritebuffer[dst + w] = raw & rmask;
                src_word += 1;
            }
            if (self.spritebuffer[dst + 4] & 0x7FFF) == 0 {
                break;
            }
        }

        self.parse_spritebuffer();
    }

    /// Parses `self.spritebuffer` into `self.spritelist`.
    fn parse_spritebuffer(&mut self) {
        self.spritelist.clear();
        let mut sprite_num = 0usize;
        while sprite_num + 4 < self.spritebuffer.len() && self.spritelist.len() < MAX_SPRITES {
            let spr4 = self.spritebuffer[sprite_num + 4];
            if (spr4 & 0x7FFF) == 0 {
                break;
            }

            let spr0 = self.spritebuffer[sprite_num];
            let xgrow = (spr0 & 0x8000) != 0;
            let mut xzom = usize::from((spr0 & 0x7800) >> 11);
            let x = sign_extend_11(spr0 & 0x07FF);

            let spr1 = self.spritebuffer[sprite_num + 1];
            let ygrow = (spr1 & 0x8000) != 0;
            let mut yzom = usize::from((spr1 & 0x7800) >> 11);
            let y = sign_extend_10(spr1 & 0x03FF);

            let spr2 = self.spritebuffer[sprite_num + 2];
            let spr3 = self.spritebuffer[sprite_num + 3];

            let flip = ((spr2 & 0x6000) >> 13) as u8;
            let color = (spr2 & 0x1F00) >> 8;
            let pri = u8::from((spr2 & 0x0080) != 0);
            let offs = (u32::from(spr2 & 0x007F) << 16) | u32::from(spr3);

            let width = usize::from((spr4 & 0x7E00) >> 9);
            let height = usize::from(spr4 & 0x01FF);

            if xgrow {
                xzom = 0x10 - xzom;
            }
            if ygrow {
                yzom = 0x10 - yzom;
            }

            let xzoom = if xzom < 0x10 {
                if xzom == 0x0F {
                    1
                } else {
                    (u32::from(self.zoomram[xzom * 2]) << 16)
                        | u32::from(self.zoomram[xzom * 2 + 1])
                }
            } else {
                0
            };

            let yzoom = if yzom < 0x10 {
                if yzom == 0x0F {
                    1
                } else {
                    (u32::from(self.zoomram[yzom * 2]) << 16)
                        | u32::from(self.zoomram[yzom * 2 + 1])
                }
            } else {
                0
            };

            self.spritelist.push(SpriteEntry {
                x,
                y,
                xgrow,
                ygrow,
                xzoom,
                yzoom,
                color,
                offs,
                width,
                height,
                flip,
                pri,
            });
            sprite_num += 8;
        }
    }

    /// Renders a complete `448x224` frame into `self.rgba_buf`.
    ///
    /// - `tile_rom`: raw `"igs023"` (`T` ROM) bytes used for both 8x8 TX and 32x32 BG tiles;
    /// - `sprcol`: 16-bit LE sprite color words (`"igs023:sprcol"`, `A` ROM), power-of-two length;
    /// - `sprmask`: 16-bit LE sprite mask words (`"igs023:sprmask"`, `B` ROM), power-of-two length.
    pub fn render_frame(&mut self, tile_rom: &[u8], sprcol: &[u16], sprmask: &[u16]) {
        // 1. Background 32x32x5bpp tilemap with per-line rowscroll (ctrl bit 12 disables BG).
        // When BG is enabled, render_bg_layer initializes every pixel of pen_buf and pri_buf
        // (writing clear pen 0x03FF / pri 0 for transparent pen 31), avoiding a redundant clear pass.
        if (self.ctrl & (1 << 12)) == 0 && tile_rom.len() >= 640 {
            self.render_bg_layer(tile_rom);
        } else {
            // Hardware background clear pen is 0x3FF (required for e.g. ddp2 IGS logo).
            self.pen_buf.fill(0x03FF);
            self.pri_buf.fill(0);
        }

        // 2. Hardware sprites (reverse order, first-writer-wins with BG priority interaction).
        if !sprcol.is_empty() && !sprmask.is_empty() {
            self.render_sprites(sprcol, sprmask);
        }

        // 3. Text overlay 8x8x4bpp tilemap (ctrl bit 11 disables TX).
        if (self.ctrl & (1 << 11)) == 0 && tile_rom.len() >= 32 {
            self.render_tx_layer(tile_rom);
        }

        // 4. Resolve palette indices to packed RGBA8888 output.
        let pal = &self.palette_rgba[..PGM_PALETTE_ENTRIES];
        for (dst, &pen) in self.rgba_buf.as_chunks_mut::<4>().0.iter_mut().zip(self.pen_buf.iter())
        {
            *dst = pal[usize::from(pen)];
        }
    }

    fn render_bg_layer(&mut self, tile_rom: &[u8]) {
        let num_tiles = tile_rom.len() / 640;
        if num_tiles == 0 {
            self.pen_buf.fill(0x03FF);
            self.pri_buf.fill(0);
            return;
        }
        let scrolly = usize::from(self.bg_yscroll);
        let scrollx_base = self.bg_xscroll;

        for y in 0..PGM_HEIGHT {
            let map_y = (y + scrolly) & 0x01FF; // 16 tiles * 32 px = 512 px
            let ty = map_y >> 5;
            let row_in_tile = map_y & 31;
            let row_scrollx = usize::from(scrollx_base.wrapping_add(self.rowscrollram[y]));
            let line_base = y * PGM_WIDTH;
            let pen_line = &mut self.pen_buf[line_base..line_base + PGM_WIDTH];
            let pri_line = &mut self.pri_buf[line_base..line_base + PGM_WIDTH];
            let vram_row = ty * 64;

            let mut x = 0usize;
            let mut map_x = row_scrollx & 0x07FF; // 64 tiles * 32 px = 2048 px
            while x < PGM_WIDTH {
                let tx = map_x >> 5;
                let col_in_tile = map_x & 31;
                let span = (32 - col_in_tile).min(PGM_WIDTH - x);

                let tile_idx = vram_row + tx;
                let raw_tileno = usize::from(self.bg_videoram[tile_idx * 2]);
                let tileno =
                    if raw_tileno < num_tiles { raw_tileno } else { raw_tileno % num_tiles };
                let attr = self.bg_videoram[tile_idx * 2 + 1];
                let flip_x = (attr & 0x0040) != 0;
                let flip_y = (attr & 0x0080) != 0;
                let py = if flip_y { 31 - row_in_tile } else { row_in_tile };

                let row_off = tileno * 640 + py * 20;
                let row_bytes: &[u8; 20] = tile_rom[row_off..row_off + 20].try_into().unwrap();
                let pen_span = &mut pen_line[x..x + span];
                let pri_span = &mut pri_line[x..x + span];

                if *row_bytes == [0xFFu8; 20] {
                    pen_span.fill(0x03FF);
                    pri_span.fill(0);
                } else {
                    let color = (attr & 0x003E) >> 1;
                    let pal_base = 0x0400 + color * 32;
                    let pixels = unpack_5bpp_row32(row_bytes);

                    if !flip_x {
                        let src_span = &pixels[col_in_tile..col_in_tile + span];
                        for ((pen_dst, pri_dst), &pix) in
                            pen_span.iter_mut().zip(pri_span.iter_mut()).zip(src_span)
                        {
                            if pix != 31 {
                                *pen_dst = pal_base + u16::from(pix);
                                *pri_dst = 2;
                            } else {
                                *pen_dst = 0x03FF;
                                *pri_dst = 0;
                            }
                        }
                    } else {
                        let end = 32 - col_in_tile;
                        let start = end - span;
                        let src_span = &pixels[start..end];
                        for ((pen_dst, pri_dst), &pix) in
                            pen_span.iter_mut().zip(pri_span.iter_mut()).zip(src_span.iter().rev())
                        {
                            if pix != 31 {
                                *pen_dst = pal_base + u16::from(pix);
                                *pri_dst = 2;
                            } else {
                                *pen_dst = 0x03FF;
                                *pri_dst = 0;
                            }
                        }
                    }
                }

                x += span;
                map_x = (map_x + span) & 0x07FF;
            }
        }
    }

    fn render_tx_layer(&mut self, tile_rom: &[u8]) {
        let num_tiles = tile_rom.len() / 32;
        if num_tiles == 0 {
            return;
        }
        let scrolly = usize::from(self.tx_yscroll);
        let scrollx = usize::from(self.tx_xscroll);

        for y in 0..PGM_HEIGHT {
            let map_y = (y + scrolly) & 0x00FF; // 32 tiles * 8 px = 256 px
            let ty = map_y >> 3;
            let row_in_tile = map_y & 7;
            let line_base = y * PGM_WIDTH;
            let pen_line = &mut self.pen_buf[line_base..line_base + PGM_WIDTH];
            let vram_row = ty * 64;

            let mut x = 0usize;
            let mut map_x = scrollx & 0x01FF; // 64 tiles * 8 px = 512 px
            while x < PGM_WIDTH {
                let tx = map_x >> 3;
                let col_in_tile = map_x & 7;
                let span = (8 - col_in_tile).min(PGM_WIDTH - x);

                let tile_idx = vram_row + tx;
                let raw_tileno = usize::from(self.tx_videoram[tile_idx * 2]);
                let tileno =
                    if raw_tileno < num_tiles { raw_tileno } else { raw_tileno % num_tiles };
                let attr = self.tx_videoram[tile_idx * 2 + 1];
                let flip_y = (attr & 0x0080) != 0;
                let py = if flip_y { 7 - row_in_tile } else { row_in_tile };

                let row_off = tileno * 32 + py * 4;
                let b0 = tile_rom[row_off];
                let b1 = tile_rom[row_off + 1];
                let b2 = tile_rom[row_off + 2];
                let b3 = tile_rom[row_off + 3];

                if (b0 & b1 & b2 & b3) != 0xFF {
                    let color = (attr & 0x003E) >> 1;
                    let pal_base = 0x0800 + color * 16;
                    let flip_x = (attr & 0x0040) != 0;
                    let pixels = [
                        b0 & 0x0F,
                        b0 >> 4,
                        b1 & 0x0F,
                        b1 >> 4,
                        b2 & 0x0F,
                        b2 >> 4,
                        b3 & 0x0F,
                        b3 >> 4,
                    ];
                    let pen_span = &mut pen_line[x..x + span];

                    if !flip_x {
                        let src_span = &pixels[col_in_tile..col_in_tile + span];
                        for (pen_dst, &pix) in pen_span.iter_mut().zip(src_span) {
                            if pix != 15 {
                                *pen_dst = pal_base + u16::from(pix);
                            }
                        }
                    } else {
                        let end = 8 - col_in_tile;
                        let start = end - span;
                        let src_span = &pixels[start..end];
                        for (pen_dst, &pix) in pen_span.iter_mut().zip(src_span.iter().rev()) {
                            if pix != 15 {
                                *pen_dst = pal_base + u16::from(pix);
                            }
                        }
                    }
                }

                x += span;
                map_x = (map_x + span) & 0x01FF;
            }
        }
    }

    fn render_sprites(&mut self, sprcol: &[u16], sprmask: &[u16]) {
        let amask = sprcol.len() - 1;
        let bmask = sprmask.len() - 1;
        let disable_high_pri = (self.ctrl & (1 << 13)) != 0;

        for idx in (0..self.spritelist.len()).rev() {
            let spr = self.spritelist[idx];
            if disable_high_pri && spr.pri == 0 {
                continue;
            }
            if spr.width == 0 || spr.height == 0 {
                continue;
            }

            if spr.xzoom == 0 && spr.yzoom == 0 {
                let realysize = (spr.height as i32) - 1;
                let realxsize = (spr.width as i32 * 16) - 1;
                if spr.x >= PGM_WIDTH as i32
                    || spr.x + realxsize < 0
                    || spr.y >= PGM_HEIGHT as i32
                    || spr.y + realysize < 0
                {
                    continue;
                }
                let mut state = init_sprite_state(spr.offs, sprmask, amask, bmask);
                self.draw_sprite_basic(&mut state, &spr, sprcol, sprmask);
            } else {
                let realysize = zoomed_dim(spr.height, spr.yzoom, spr.ygrow);
                let realxsize = zoomed_dim(spr.width * 16, spr.xzoom, spr.xgrow);
                if realysize < 0
                    || realxsize < 0
                    || spr.x >= PGM_WIDTH as i32
                    || spr.x + realxsize < 0
                    || spr.y >= PGM_HEIGHT as i32
                    || spr.y + realysize < 0
                {
                    continue;
                }
                let mut state = init_sprite_state(spr.offs, sprmask, amask, bmask);
                self.draw_sprite_zoomed(&mut state, &spr, realxsize, realysize, sprcol, sprmask);
            }
        }
    }

    fn draw_sprite_basic(
        &mut self,
        st: &mut SpriteDecodeState,
        spr: &SpriteEntry,
        sprcol: &[u16],
        sprmask: &[u16],
    ) {
        let realysize = (spr.height as i32) - 1;
        let realxsize = (spr.width as i32 * 16) - 1;
        let flipy = (spr.flip & 2) != 0;

        for ycnt in 0..spr.height {
            let ydrawpos =
                if !flipy { spr.y + (ycnt as i32) } else { spr.y + realysize - (ycnt as i32) };

            if (0..PGM_HEIGHT as i32).contains(&ydrawpos) {
                self.draw_unzoomed_line(st, spr, ydrawpos as usize, realxsize, sprcol, sprmask);
            } else {
                if (!flipy && ydrawpos >= PGM_HEIGHT as i32) || (flipy && ydrawpos < 0) {
                    return;
                }
                // Skip off-screen line while advancing compressed color/mask streams.
                st.skip_line_basic(spr.width, sprmask);
            }
        }
    }

    fn draw_unzoomed_line(
        &mut self,
        st: &mut SpriteDecodeState,
        spr: &SpriteEntry,
        ydrawpos: usize,
        realxsize: i32,
        sprcol: &[u16],
        sprmask: &[u16],
    ) {
        let row = ydrawpos * PGM_WIDTH;
        let pen_row = &mut self.pen_buf[row..row + PGM_WIDTH];
        let pri_row = &mut self.pri_buf[row..row + PGM_WIDTH];
        let flipx = (spr.flip & 1) != 0;
        let pal_base = spr.color * 32;
        let pri_mask: u8 = if spr.pri == 0 { 1 } else { 3 };
        let amask = st.amask;
        let bmask = st.bmask;

        let mut aoffset = st.aoffset;
        let mut abit = st.abit;
        let mut boffset = st.boffset;
        let mut cur_word = sprcol[(aoffset as usize) & amask];
        let mut xcntdraw = 0i32;

        for _ in 0..spr.width {
            let msk = sprmask[(boffset as usize) & bmask];
            boffset = boffset.wrapping_add(1);
            let mut opaque_bits = !msk;
            if opaque_bits == 0 {
                xcntdraw += 16;
                continue;
            }

            let word_x_min =
                if !flipx { spr.x + xcntdraw } else { spr.x + realxsize - xcntdraw - 15 };
            let word_x_max = word_x_min + 15;

            if word_x_max < 0 || word_x_min >= PGM_WIDTH as i32 {
                advance_a_stream(&mut aoffset, &mut abit, opaque_bits.count_ones());
                cur_word = sprcol[(aoffset as usize) & amask];
            } else if word_x_min >= 0 && word_x_max < PGM_WIDTH as i32 {
                if !flipx {
                    let base_x = word_x_min as usize;
                    while opaque_bits != 0 {
                        let bit = opaque_bits.trailing_zeros() as usize;
                        opaque_bits &= opaque_bits - 1;
                        let srcdat = ((cur_word >> abit) & 0x1F) + pal_base;
                        abit += 5;
                        if abit >= 15 {
                            aoffset = aoffset.wrapping_add(1);
                            abit = 0;
                            cur_word = sprcol[(aoffset as usize) & amask];
                        }
                        let px = base_x + bit;
                        let pri = &mut pri_row[px];
                        if (*pri & pri_mask) == 0 {
                            pen_row[px] = srcdat;
                        }
                        *pri |= 1;
                    }
                } else {
                    let base_x = word_x_max as usize;
                    while opaque_bits != 0 {
                        let bit = opaque_bits.trailing_zeros() as usize;
                        opaque_bits &= opaque_bits - 1;
                        let srcdat = ((cur_word >> abit) & 0x1F) + pal_base;
                        abit += 5;
                        if abit >= 15 {
                            aoffset = aoffset.wrapping_add(1);
                            abit = 0;
                            cur_word = sprcol[(aoffset as usize) & amask];
                        }
                        let px = base_x - bit;
                        let pri = &mut pri_row[px];
                        if (*pri & pri_mask) == 0 {
                            pen_row[px] = srcdat;
                        }
                        *pri |= 1;
                    }
                }
            } else {
                while opaque_bits != 0 {
                    let bit = opaque_bits.trailing_zeros() as i32;
                    opaque_bits &= opaque_bits - 1;
                    let srcdat = ((cur_word >> abit) & 0x1F) + pal_base;
                    abit += 5;
                    if abit >= 15 {
                        aoffset = aoffset.wrapping_add(1);
                        abit = 0;
                        cur_word = sprcol[(aoffset as usize) & amask];
                    }
                    let xdrawpos = if !flipx {
                        spr.x + xcntdraw + bit
                    } else {
                        spr.x + realxsize - (xcntdraw + bit)
                    };
                    if (0..PGM_WIDTH as i32).contains(&xdrawpos) {
                        let px = xdrawpos as usize;
                        let pri = &mut pri_row[px];
                        if (*pri & pri_mask) == 0 {
                            pen_row[px] = srcdat;
                        }
                        *pri |= 1;
                    }
                }
            }

            xcntdraw += 16;
        }

        st.aoffset = aoffset;
        st.abit = abit;
        st.boffset = boffset;
    }

    fn draw_sprite_zoomed(
        &mut self,
        st: &mut SpriteDecodeState,
        spr: &SpriteEntry,
        realxsize: i32,
        realysize: i32,
        sprcol: &[u16],
        sprmask: &[u16],
    ) {
        let flipy = (spr.flip & 2) != 0;
        let mut ycntdraw = 0i32;

        for ycnt in 0..spr.height {
            let yzoombit = ((spr.yzoom >> (ycnt & 0x1F)) & 1) != 0;

            if yzoombit && spr.ygrow {
                // Double this scanline: save stream state only when both lines are visible.
                let ydraw1 = if !flipy { spr.y + ycntdraw } else { spr.y + realysize - ycntdraw };
                let ydraw2 =
                    if !flipy { spr.y + ycntdraw + 1 } else { spr.y + realysize - (ycntdraw + 1) };
                let in1 = (0..PGM_HEIGHT as i32).contains(&ydraw1);
                let in2 = (0..PGM_HEIGHT as i32).contains(&ydraw2);
                if in1 && in2 {
                    let saved = *st;
                    self.draw_zoomed_line(st, spr, ydraw1 as usize, realxsize, sprcol, sprmask);
                    *st = saved;
                    self.draw_zoomed_line(st, spr, ydraw2 as usize, realxsize, sprcol, sprmask);
                } else if in1 {
                    self.draw_zoomed_line(st, spr, ydraw1 as usize, realxsize, sprcol, sprmask);
                    if (!flipy && ydraw2 >= PGM_HEIGHT as i32) || (flipy && ydraw2 < 0) {
                        return;
                    }
                } else if in2 {
                    self.draw_zoomed_line(st, spr, ydraw2 as usize, realxsize, sprcol, sprmask);
                } else {
                    if (!flipy && ydraw2 >= PGM_HEIGHT as i32) || (flipy && ydraw2 < 0) {
                        return;
                    }
                    st.skip_line_basic(spr.width, sprmask);
                }
                ycntdraw += 2;
            } else if yzoombit && !spr.ygrow {
                // Shrink: skip this scanline.
                st.skip_line_basic(spr.width, sprmask);
            } else {
                let ydraw = if !flipy { spr.y + ycntdraw } else { spr.y + realysize - ycntdraw };
                if (0..PGM_HEIGHT as i32).contains(&ydraw) {
                    self.draw_zoomed_line(st, spr, ydraw as usize, realxsize, sprcol, sprmask);
                } else {
                    if (!flipy && ydraw >= PGM_HEIGHT as i32) || (flipy && ydraw < 0) {
                        return;
                    }
                    st.skip_line_basic(spr.width, sprmask);
                }
                ycntdraw += 1;
            }
        }
    }

    fn draw_zoomed_line(
        &mut self,
        st: &mut SpriteDecodeState,
        spr: &SpriteEntry,
        ydrawpos: usize,
        realxsize: i32,
        sprcol: &[u16],
        sprmask: &[u16],
    ) {
        if spr.xzoom == 0 {
            self.draw_unzoomed_line(st, spr, ydrawpos, realxsize, sprcol, sprmask);
            return;
        }

        let row = ydrawpos * PGM_WIDTH;
        let pen_row = &mut self.pen_buf[row..row + PGM_WIDTH];
        let pri_row = &mut self.pri_buf[row..row + PGM_WIDTH];
        let flipx = (spr.flip & 1) != 0;
        let pal_base = spr.color * 32;
        let pri_mask: u8 = if spr.pri == 0 { 1 } else { 3 };
        let amask = st.amask;
        let bmask = st.bmask;

        let mut aoffset = st.aoffset;
        let mut abit = st.abit;
        let mut boffset = st.boffset;
        let mut cur_word = sprcol[(aoffset as usize) & amask];
        let mut xcntdraw = 0i32;

        for w in 0..spr.width {
            let mut msk = sprmask[(boffset as usize) & bmask];
            boffset = boffset.wrapping_add(1);
            let mut z16 =
                if (w & 1) == 0 { (spr.xzoom & 0xFFFF) as u16 } else { (spr.xzoom >> 16) as u16 };

            if msk == 0xFFFF {
                let ones = z16.count_ones() as i32;
                xcntdraw += if spr.xgrow { 16 + ones } else { 16 - ones };
                continue;
            }

            for _ in 0..16 {
                let xzoombit = (z16 & 1) != 0;
                z16 >>= 1;

                if (msk & 1) == 0 {
                    let srcdat = ((cur_word >> abit) & 0x1F) + pal_base;
                    abit += 5;
                    if abit >= 15 {
                        aoffset = aoffset.wrapping_add(1);
                        abit = 0;
                        cur_word = sprcol[(aoffset as usize) & amask];
                    }
                    if spr.xgrow || !xzoombit {
                        let cols = if xzoombit { 2 } else { 1 };
                        for _ in 0..cols {
                            let xdrawpos = if !flipx {
                                spr.x + xcntdraw
                            } else {
                                spr.x + realxsize - xcntdraw
                            };
                            if (0..PGM_WIDTH as i32).contains(&xdrawpos) {
                                let px = xdrawpos as usize;
                                let pri = &mut pri_row[px];
                                if (*pri & pri_mask) == 0 {
                                    pen_row[px] = srcdat;
                                }
                                *pri |= 1;
                            }
                            xcntdraw += 1;
                        }
                    }
                } else if spr.xgrow || !xzoombit {
                    xcntdraw += if xzoombit { 2 } else { 1 };
                }

                msk >>= 1;
            }
        }

        st.aoffset = aoffset;
        st.abit = abit;
        st.boffset = boffset;
    }
}

/// Unpacks one 32-pixel 5bpp packed LSB-first BG tile row (`20` bytes = `4 x 5` bytes).
#[inline(always)]
fn unpack_5bpp_row32(row: &[u8; 20]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut i = 0usize;
    while i < 4 {
        let s = i * 5;
        let d = i * 8;
        let v = u64::from(row[s])
            | (u64::from(row[s + 1]) << 8)
            | (u64::from(row[s + 2]) << 16)
            | (u64::from(row[s + 3]) << 24)
            | (u64::from(row[s + 4]) << 32);
        out[d] = (v & 0x1F) as u8;
        out[d + 1] = ((v >> 5) & 0x1F) as u8;
        out[d + 2] = ((v >> 10) & 0x1F) as u8;
        out[d + 3] = ((v >> 15) & 0x1F) as u8;
        out[d + 4] = ((v >> 20) & 0x1F) as u8;
        out[d + 5] = ((v >> 25) & 0x1F) as u8;
        out[d + 6] = ((v >> 30) & 0x1F) as u8;
        out[d + 7] = ((v >> 35) & 0x1F) as u8;
        i += 1;
    }
    out
}

/// Computes `final_drawn_size - 1` along one zoomed sprite axis in O(1).
#[inline]
fn zoomed_dim(count: usize, zoom_mask: u32, grow: bool) -> i32 {
    let full = (count >> 5) as u32;
    let rem = count & 31;
    let rem_mask = if rem == 0 { 0 } else { (1u32 << rem) - 1 };
    let set_bits = full * zoom_mask.count_ones() + (zoom_mask & rem_mask).count_ones();
    if grow {
        (count as i32) + (set_bits as i32) - 1
    } else {
        (count as i32) - (set_bits as i32) - 1
    }
}

/// Reads the 2-word sprite mask header and returns an initialized bitstream cursor.
#[inline]
fn init_sprite_state(offs: u32, sprmask: &[u16], amask: usize, bmask: usize) -> SpriteDecodeState {
    let b0 = u32::from(sprmask[(offs as usize) & bmask]);
    let b1 = u32::from(sprmask[((offs.wrapping_add(1)) as usize) & bmask]);
    SpriteDecodeState {
        aoffset: ((b1 << 16) | b0) >> 2,
        abit: 0,
        boffset: offs.wrapping_add(2),
        amask,
        bmask,
    }
}

/// Advances a 5-bit packed color stream (3 pixels per 16-bit word) by `opaque_count` pixels.
#[inline(always)]
fn advance_a_stream(aoffset: &mut u32, abit: &mut u8, opaque_count: u32) {
    let total_pix = u32::from(*abit / 5) + opaque_count;
    *aoffset = aoffset.wrapping_add(total_pix / 3);
    *abit = ((total_pix % 3) as u8) * 5;
}

/// Bitstream cursor for IGS023 compressed sprite color (`A`) and mask (`B`) ROMs.
#[derive(Clone, Copy)]
struct SpriteDecodeState {
    aoffset: u32,
    abit: u8,
    boffset: u32,
    amask: usize,
    bmask: usize,
}

impl SpriteDecodeState {
    #[inline]
    fn skip_line_basic(&mut self, width: usize, sprmask: &[u16]) {
        let mut opaque_total = 0u32;
        for _ in 0..width {
            let msk = sprmask[(self.boffset as usize) & self.bmask];
            opaque_total += (!msk).count_ones();
            self.boffset = self.boffset.wrapping_add(1);
        }
        advance_a_stream(&mut self.aoffset, &mut self.abit, opaque_total);
    }
}

/// Sign-extends an 11-bit unsigned integer to `i32`.
#[inline]
const fn sign_extend_11(v: u16) -> i32 {
    (((v as i32) & 0x07FF) << 21) >> 21
}

/// Sign-extends a 10-bit unsigned integer to `i32`.
#[inline]
const fn sign_extend_10(v: u16) -> i32 {
    (((v as i32) & 0x03FF) << 22) >> 22
}

impl Stateful for Igs023Video {
    /// Section `I023`, version 1.
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"I023", 1, |io, _| {
            for w in &mut self.bg_videoram {
                w.state(io);
            }
            for w in &mut self.tx_videoram {
                w.state(io);
            }
            for w in &mut self.rowscrollram {
                w.state(io);
            }
            for w in &mut self.spritebuffer {
                w.state(io);
            }
            for w in &mut self.zoomram {
                w.state(io);
            }
            for w in &mut self.palette_raw {
                w.state(io);
            }
            self.bg_yscroll.state(io);
            self.bg_xscroll.state(io);
            self.bg_scale.state(io);
            self.tx_yscroll.state(io);
            self.tx_xscroll.state(io);
            self.ctrl.state(io);

            if io.loading() {
                for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.palette_raw.iter()) {
                    *dst = rgb555_to_rgba(raw);
                }
                self.parse_spritebuffer();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tx_and_bg_tile_decode_and_priority_work() {
        let mut vid = Igs023Video::new();
        // Set clear pen 0x3FF to dark blue, BG pen 0x401 to green, TX pen 0x802 to red.
        vid.write_palette_word(0x03FF * 2, 0x001F, 0xFFFF);
        vid.write_palette_word(0x0401 * 2, 0x03E0, 0xFFFF);
        vid.write_palette_word(0x0802 * 2, 0x7C00, 0xFFFF);

        // Tile ROM: 640 bytes for one 32x32x5bpp BG tile (pixel (0,0) = 1, rest = 31 transparent)
        // and note TX tile 1 at byte offset 32 (pixel (0,0) = 2, rest = 15 transparent).
        let mut tile_rom = vec![0xFFu8; 1280];
        // BG tile 0 pixel (0,0) = 1 (bits 0..4 of byte 0 = 0b00001; pixel (1,0) bits 5..9 = 31).
        tile_rom[0] = 0xE1; // bits 4..0 = 1, bits 7..5 = 7
        tile_rom[1] = 0xFF; // bits 1..0 = 3 -> pixel 1 = 31
        // TX tile 20 at offset 640: pixel (0,0) = 2 (low nibble), pixel (1,0) = 15 (high nibble).
        tile_rom[640] = 0xF2;

        // Place BG tile 0 at (0,0), TX tile 20 at (0,0).
        vid.write_vram_word(0x0000, 0, 0xFFFF);
        vid.write_vram_word(0x0002, 0, 0xFFFF);
        vid.write_vram_word(0x4000, 20, 0xFFFF);
        vid.write_vram_word(0x4002, 0, 0xFFFF);

        // Render with both BG and TX enabled: TX pixel (0,0) overwrites BG pixel (0,0) with red.
        vid.render_frame(&tile_rom, &[], &[]);
        assert_eq!(&vid.rgba_frame()[0..4], &[0xFF, 0x00, 0x00, 0xFF]);
        // Pixel (1,0) is transparent on both TX and BG -> clear pen 0x3FF (blue).
        assert_eq!(&vid.rgba_frame()[4..8], &[0x00, 0x00, 0xFF, 0xFF]);

        // Disable TX (ctrl bit 11): pixel (0,0) reveals BG green.
        vid.write_reg_word(0xE000, 1 << 11, 0xFFFF);
        vid.render_frame(&tile_rom, &[], &[]);
        assert_eq!(&vid.rgba_frame()[0..4], &[0x00, 0xFF, 0x00, 0xFF]);
    }

    #[test]
    fn sprite_dma_and_savestate_roundtrip() {
        let mut vid = Igs023Video::new();
        vid.write_reg_word(0xE000, 0x0001, 0xFFFF); // Enable sprite DMA
        vid.write_palette_word(0x0005 * 2, 0x7FFF, 0xFFFF); // White at sprite pal 0 pen 5

        // Build one 16x1 sprite at (10, 20), mask offset 0, pal 0, pri 0.
        let mut main_ram = vec![0u8; 0x0A00];
        let words: [u16; 5] = [10, 20, 0x0000, 0x0000, (1 << 9) | 1];
        for (i, w) in words.iter().enumerate() {
            main_ram[i * 2..i * 2 + 2].copy_from_slice(&w.to_be_bytes());
        }
        vid.latch_sprites_from_mainram(&main_ram);

        // Mask ROM: header (aoffset = 0) at words 0..2, then 16-bit mask with bit 0 = 0 (opaque).
        let sprmask = [0x0000u16, 0x0000, 0xFFFE, 0xFFFF];
        let sprcol = [0x0005u16, 0, 0, 0];
        vid.render_frame(&[], &sprcol, &sprmask);
        let p = (20 * PGM_WIDTH + 10) * 4;
        assert_eq!(&vid.rgba_frame()[p..p + 4], &[0xFF, 0xFF, 0xFF, 0xFF]);

        // Savestate roundtrip preserves spritebuffer, palette, and registers.
        let mut save_io = StateIo::save();
        vid.state(&mut save_io);
        let bytes = save_io.into_bytes();

        let mut loaded = Igs023Video::new();
        let mut load_io = StateIo::load(bytes);
        loaded.state(&mut load_io);
        assert!(load_io.failed().is_none());
        loaded.render_frame(&[], &sprcol, &sprmask);
        assert_eq!(vid.rgba_frame(), loaded.rgba_frame());
    }
}
