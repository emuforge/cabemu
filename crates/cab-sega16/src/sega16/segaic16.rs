//! Shared Sega 16-bit video ASICs (`segaic16` palette/tilemap/rotate, `sega16sp`
//! sprite engines, and `segaic16_road` road generator).
//!
//! Derived from audited MAME `mame0289` (`src/mame/sega/segaic16.cpp`,
//! `sega16sp.cpp`, `segaic16_road.cpp`, BSD-3-Clause, Aaron Giles).

use forge_state::{StateIo, Stateful};

// ---------------------------------------------------------------------------
// Sega 15-bit resistor-weighted palette with shadow & highlight
// ---------------------------------------------------------------------------

/// Palette encoding variant for Sega 16-bit boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteMode {
    /// Standard Sega `sBGR BBBB GGGG RRRR` (bit 15 selects highlight vs shadow).
    Standard,
    /// Hang-On `xBGR BBBB GGGG RRRR` (separate normal/shadow/highlight tables).
    HangOn,
    /// Linear `sRRR RRGG GGGB BBBB` (Philko / Korean System 16B).
    Philko,
}

/// Computes the 5-bit normal, shadow, and highlight RGB channel tables using Sega's
/// resistor ladder (`3900, 2000, 1000, 500, 250` ohms + `470` ohm shadow/highlight).
fn build_resistor_tables() -> ([u8; 32], [u8; 32], [u8; 32]) {
    const RES_NORM: [f64; 5] = [3900.0, 2000.0, 1000.0, 500.0, 250.0];
    const RES_SH: f64 = 470.0;

    let inv_norm: [f64; 5] = [
        1.0 / RES_NORM[0],
        1.0 / RES_NORM[1],
        1.0 / RES_NORM[2],
        1.0 / RES_NORM[3],
        1.0 / RES_NORM[4],
    ];
    let sum_norm: f64 = inv_norm.iter().sum();
    let inv_sh = 1.0 / RES_SH;
    let sum_sh = sum_norm + inv_sh;

    let mut normal = [0u8; 32];
    let mut shadow = [0u8; 32];
    let mut hilight = [0u8; 32];

    for v in 0..32usize {
        let mut num = 0.0f64;
        for (bit, &w) in inv_norm.iter().enumerate() {
            if (v & (1 << bit)) != 0 {
                num += w;
            }
        }
        normal[v] = ((num / sum_norm) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        shadow[v] = ((num / sum_sh) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        hilight[v] = (((num + inv_sh) / sum_sh) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    }

    (normal, shadow, hilight)
}

/// Sega 16-bit palette RAM and precomputed RGBA8888 lookup tables.
#[derive(Clone, Debug)]
pub struct SegaPalette {
    /// Raw 16-bit palette RAM words.
    pub raw: Vec<u16>,
    /// Precomputed normal RGBA8888 entries.
    pub normal: Vec<[u8; 4]>,
    /// Precomputed shadow/highlight effect entries (controlled by bit 15 in Standard mode).
    pub effect: Vec<[u8; 4]>,
    /// Precomputed always-shadow RGBA8888 entries.
    pub shadow: Vec<[u8; 4]>,
    /// Precomputed always-highlight RGBA8888 entries.
    pub hilight: Vec<[u8; 4]>,
    mode: PaletteMode,
    lut_normal: [u8; 32],
    lut_shadow: [u8; 32],
    lut_hilight: [u8; 32],
}

impl SegaPalette {
    /// Creates a zeroed Sega palette of `entries` 16-bit words (typically 2048, 4096, or 8192).
    #[must_use]
    pub fn new(entries: usize, mode: PaletteMode) -> Self {
        let (lut_normal, lut_shadow, lut_hilight) = build_resistor_tables();
        Self {
            raw: vec![0; entries],
            normal: vec![[0, 0, 0, 255]; entries],
            effect: vec![[0, 0, 0, 255]; entries],
            shadow: vec![[0, 0, 0, 255]; entries],
            hilight: vec![[0, 0, 0, 255]; entries],
            mode,
            lut_normal,
            lut_shadow,
            lut_hilight,
        }
    }

    /// Clears all palette entries to black.
    pub fn reset(&mut self) {
        self.raw.fill(0);
        self.rebuild_all();
    }

    /// Reads a 16-bit word from palette RAM.
    #[inline]
    #[must_use]
    pub fn read_word(&self, word_offset: usize) -> u16 {
        self.raw[word_offset % self.raw.len()]
    }

    /// Writes a 16-bit word (with byte-enable `mask`) and updates RGBA lookup entries.
    #[inline]
    pub fn write_word(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset % self.raw.len();
        let val = (self.raw[idx] & !mask) | (data & mask);
        self.raw[idx] = val;
        self.update_entry(idx, val);
    }

    /// Rebuilds all RGBA lookup entries from `self.raw` (for example after savestate restore).
    pub fn rebuild_all(&mut self) {
        for i in 0..self.raw.len() {
            let val = self.raw[i];
            self.update_entry(i, val);
        }
    }

    #[inline]
    fn update_entry(&mut self, idx: usize, val: u16) {
        let (r, g, b) = match self.mode {
            PaletteMode::Standard | PaletteMode::HangOn => {
                let r = (((val >> 12) & 0x01) | ((val << 1) & 0x1E)) as usize;
                let g = (((val >> 13) & 0x01) | ((val >> 3) & 0x1E)) as usize;
                let b = (((val >> 14) & 0x01) | ((val >> 7) & 0x1E)) as usize;
                (r, g, b)
            }
            PaletteMode::Philko => {
                let b = (val & 0x1F) as usize;
                let g = ((val >> 5) & 0x1F) as usize;
                let r = ((val >> 10) & 0x1F) as usize;
                (r, g, b)
            }
        };
        self.normal[idx] = [self.lut_normal[r], self.lut_normal[g], self.lut_normal[b], 255];
        self.shadow[idx] = [self.lut_shadow[r], self.lut_shadow[g], self.lut_shadow[b], 255];
        self.hilight[idx] = [self.lut_hilight[r], self.lut_hilight[g], self.lut_hilight[b], 255];
        self.effect[idx] = if (val & 0x8000) != 0 { self.hilight[idx] } else { self.shadow[idx] };
    }

    /// Looks up a normal RGBA color by pen index (masked to palette length).
    #[inline]
    #[must_use]
    pub fn color_normal(&self, pen: usize) -> [u8; 4] {
        self.normal[pen % self.normal.len()]
    }

    /// Looks up a shadow/highlight effect RGBA color by pen index.
    #[inline]
    #[must_use]
    pub fn color_effect(&self, pen: usize) -> [u8; 4] {
        self.effect[pen % self.effect.len()]
    }

    /// Looks up a forced-shadow RGBA color by pen index.
    #[inline]
    #[must_use]
    pub fn color_shadow(&self, pen: usize) -> [u8; 4] {
        self.shadow[pen % self.shadow.len()]
    }
}

impl Stateful for SegaPalette {
    fn state(&mut self, io: &mut StateIo) {
        self.raw.state(io);
        if io.loading() {
            self.rebuild_all();
        }
    }
}

// ---------------------------------------------------------------------------
// 3bpp planar tile ROM decoder (8x8 tiles, 3 equal bitplane regions)
// ---------------------------------------------------------------------------

/// Decodes a Sega 3bpp planar tile ROM (`tiles` / `gfx1`, 3 equal bitplanes) into
/// chunky 8x8 tile data (64 bytes per tile, pixel values `0..=7`); the last third of the ROM
/// is each pixel's top bit, as on the 16-bit boards.
#[must_use]
pub fn decode_tiles_3bpp(rom: &[u8]) -> Vec<u8> {
    let plane_size = rom.len() / 3;
    let num_tiles = plane_size / 8;
    let mut out = vec![0u8; num_tiles * 64];
    let p0 = &rom[0..plane_size];
    let p1 = &rom[plane_size..plane_size * 2];
    let p2 = &rom[plane_size * 2..plane_size * 3];

    for tile in 0..num_tiles {
        let base_in = tile * 8;
        let base_out = tile * 64;
        for row in 0..8 {
            let b0 = p0[base_in + row];
            let b1 = p1[base_in + row];
            let b2 = p2[base_in + row];
            let row_out = base_out + row * 8;
            for col in 0..8 {
                let shift = 7 - col;
                let pix =
                    (((b2 >> shift) & 1) << 2) | (((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1);
                out[row_out + col] = pix;
            }
        }
    }
    out
}

/// Decodes a 4bpp planar tile ROM (4 equal bitplanes; the last quarter is each pixel's top bit,
/// as MAME's `gfx_8x8x4_planar`) into chunky 8x8 tiles (pixel values `0..=15`).
#[must_use]
pub fn decode_tiles_4bpp(rom: &[u8]) -> Vec<u8> {
    let plane_size = rom.len() / 4;
    let num_tiles = plane_size / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        for row in 0..8 {
            let at = tile * 8 + row;
            let b =
                [rom[at], rom[plane_size + at], rom[plane_size * 2 + at], rom[plane_size * 3 + at]];
            for col in 0..8 {
                let shift = 7 - col;
                out[tile * 64 + row * 8 + col] =
                    (0..4).fold(0, |p, n| p | (((b[n] >> shift) & 1) << n));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Sega 16-bit Tilemap Generator (315-5049 / 315-5197 / 315-5362)
// ---------------------------------------------------------------------------

/// Sega tilemap hardware variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TilemapType {
    /// Hang-On / Space Harrier (4 pages, 315-5049).
    HangOn,
    /// System 16A (8 pages, 315-5049).
    Sys16A,
    /// System 16B / System 18 / OutRun / X-Board (16 pages, 315-5197).
    Sys16B,
    /// System 16B alternate bit layout (used by some System 16B ROM boards).
    Sys16BAlt,
}

/// Sega 16-bit tilemap layer selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileLayer {
    /// Foreground scrolling tilemap (`which = 0`).
    Foreground,
    /// Background scrolling tilemap (`which = 1`).
    Background,
    /// Fixed text overlay (`64x28` tiles).
    Text,
}

/// Shared Sega 16-bit tilemap controller state (tile RAM + text RAM + scroll latches).
#[derive(Clone, Debug)]
pub struct SegaTilemap {
    /// Hardware tilemap generation variant (`HangOn`, `Sys16A`, `Sys16B`, or `Sys16BAlt`).
    pub kind: TilemapType,
    /// Number of 64x32 tile pages in `tileram` (`4`, `8`, or `16`).
    pub num_pages: usize,
    /// Base palette pen index added to tile colors.
    pub colorbase: u16,
    /// Bits per tile pixel: a tile color is `1 << color_shift` pens (3, or 4 on the 4bpp
    /// `lockonph` bootleg).
    pub color_shift: u16,
    /// Horizontal screen alignment offset in pixels.
    pub xoffs: i32,
    /// Number of selectable tile ROM banks (`1`, `2`, or `8`).
    pub num_banks: usize,
    /// Number of 8x8 tiles per ROM bank.
    pub bank_size: usize,
    /// Active ROM bank numbers indexed by bank slot.
    pub banks: [u8; 16],
    /// Screen flip (180-degree cocktail flip) flag.
    pub flip: bool,
    /// Row-scroll enable flag (used on Hang-On / System 16A).
    pub rowscroll: bool,
    /// Column-scroll enable flag (used on Hang-On / System 16A).
    pub colscroll: bool,
    /// Global display blanking enable (`false` outputs black).
    pub display_enable: bool,
    /// Main tilemap RAM words (`64x32` tiles per page).
    pub tileram: Vec<u16>,
    /// Fixed text layer RAM and scroll/page control words (`2048` words).
    pub textram: Vec<u16>,
    /// Frame-latched page selection words for FG, BG, and alternate FG/BG layers.
    pub latched_pages: [u16; 4],
    /// Frame-latched horizontal scroll words for FG, BG, and alternate FG/BG layers.
    pub latched_xscroll: [u16; 4],
    /// Frame-latched vertical scroll words for FG, BG, and alternate FG/BG layers.
    pub latched_yscroll: [u16; 4],
}

impl SegaTilemap {
    /// Creates a new Sega 16-bit tilemap controller.
    #[must_use]
    pub fn new(kind: TilemapType, colorbase: u16, xoffs: i32, num_banks: usize) -> Self {
        let num_pages = match kind {
            TilemapType::HangOn => 4,
            TilemapType::Sys16A => 8,
            TilemapType::Sys16B | TilemapType::Sys16BAlt => 16,
        };
        let nb = num_banks.clamp(1, 16);
        let mut banks = [0u8; 16];
        for (i, b) in banks.iter_mut().enumerate().take(nb) {
            *b = i as u8;
        }
        Self {
            kind,
            num_pages,
            colorbase,
            color_shift: 3,
            xoffs,
            num_banks: nb,
            bank_size: 0x2000 / nb,
            banks,
            flip: false,
            rowscroll: false,
            colscroll: false,
            display_enable: true,
            tileram: vec![0; num_pages * 64 * 32],
            textram: vec![0; 0x800],
            latched_pages: [0; 4],
            latched_xscroll: [0; 4],
            latched_yscroll: [0; 4],
        }
    }

    /// Resets tilemap RAM, banks, and scroll latches.
    pub fn reset(&mut self) {
        self.tileram.fill(0);
        self.textram.fill(0);
        for (i, b) in self.banks.iter_mut().enumerate().take(self.num_banks) {
            *b = i as u8;
        }
        self.flip = false;
        self.rowscroll = false;
        self.colscroll = false;
        self.display_enable = true;
        self.latched_pages = [0; 4];
        self.latched_xscroll = [0; 4];
        self.latched_yscroll = [0; 4];
    }

    /// Sets tile bank `slot` to ROM bank `value`.
    #[inline]
    pub fn set_bank(&mut self, slot: usize, value: u8) {
        if slot < self.banks.len() {
            self.banks[slot] = value;
        }
    }

    /// Latches System 16B page-select and scroll registers from text RAM (hardware scanline 261).
    pub fn latch_16b_values(&mut self) {
        for i in 0..4 {
            self.latched_pages[i] = self.textram[0xE80 / 2 + i];
            self.latched_yscroll[i] = self.textram[0xE90 / 2 + i];
            self.latched_xscroll[i] = self.textram[0xE98 / 2 + i];
        }
    }

    /// Reads a 16-bit word from tile RAM.
    #[inline]
    #[must_use]
    pub fn read_tileram(&self, word_offset: usize) -> u16 {
        self.tileram[word_offset % self.tileram.len()]
    }

    /// Writes a 16-bit word to tile RAM.
    #[inline]
    pub fn write_tileram(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset % self.tileram.len();
        self.tileram[idx] = (self.tileram[idx] & !mask) | (data & mask);
    }

    /// Reads a 16-bit word from text RAM.
    #[inline]
    #[must_use]
    pub fn read_textram(&self, word_offset: usize) -> u16 {
        self.textram[word_offset % self.textram.len()]
    }

    /// Writes a 16-bit word to text RAM.
    #[inline]
    pub fn write_textram(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset % self.textram.len();
        self.textram[idx] = (self.textram[idx] & !mask) | (data & mask);
    }

    #[inline(always)]
    fn decode_bg_tile(&self, data: u16) -> (usize, u16, u8) {
        match self.kind {
            TilemapType::HangOn | TilemapType::Sys16A => {
                let code = usize::from(((data >> 1) & 0x1000) | (data & 0x0FFF));
                let color = (data >> 5) & 0x7F;
                let pri = ((data >> 12) & 1) as u8;
                (code, color, pri)
            }
            TilemapType::Sys16B => {
                let raw_code = usize::from(data & 0x1FFF);
                let code = if self.bank_size.is_power_of_two() {
                    let shift = self.bank_size.trailing_zeros();
                    let bank_idx = (raw_code >> shift).min(self.num_banks - 1);
                    (usize::from(self.banks[bank_idx]) << shift) | (raw_code & (self.bank_size - 1))
                } else {
                    let bank_idx = (raw_code / self.bank_size).min(self.num_banks - 1);
                    usize::from(self.banks[bank_idx]) * self.bank_size + (raw_code % self.bank_size)
                };
                let color = (data >> 6) & 0x7F;
                let pri = ((data >> 15) & 1) as u8;
                (code, color, pri)
            }
            TilemapType::Sys16BAlt => {
                let raw_code = usize::from(data & 0x1FFF);
                let code = if self.bank_size.is_power_of_two() {
                    let shift = self.bank_size.trailing_zeros();
                    let bank_idx = (raw_code >> shift).min(self.num_banks - 1);
                    (usize::from(self.banks[bank_idx]) << shift) | (raw_code & (self.bank_size - 1))
                } else {
                    let bank_idx = (raw_code / self.bank_size).min(self.num_banks - 1);
                    usize::from(self.banks[bank_idx]) * self.bank_size + (raw_code % self.bank_size)
                };
                let color = (data >> 5) & 0x7F;
                let pri = ((data >> 15) & 1) as u8;
                (code, color, pri)
            }
        }
    }

    #[inline]
    fn decode_text_tile(&self, data: u16) -> (usize, u16, u8) {
        match self.kind {
            TilemapType::HangOn | TilemapType::Sys16A => {
                let code = usize::from(data & 0xFF);
                let color = (data >> 8) & 0x07;
                let pri = ((data >> 11) & 1) as u8;
                (code, color, pri)
            }
            TilemapType::Sys16B => {
                let code = usize::from(self.banks[0]) * self.bank_size + usize::from(data & 0x1FF);
                let color = (data >> 9) & 0x07;
                let pri = ((data >> 15) & 1) as u8;
                (code, color, pri)
            }
            TilemapType::Sys16BAlt => {
                let code = usize::from(self.banks[0]) * self.bank_size + usize::from(data & 0xFF);
                let color = (data >> 8) & 0x07;
                let pri = ((data >> 15) & 1) as u8;
                (code, color, pri)
            }
        }
    }

    /// Draws one tilemap layer (`Foreground`, `Background`, or `Text`) into `dst_pen` and `dst_pri`.
    ///
    /// - `pri_filter`: `Some(0)` draws only low-priority tiles, `Some(1)` draws only high-priority
    ///   tiles, `None` draws both.
    /// - `opaque`: if `true`, transparent pixels (`pix == 0`) still write their background pen.
    /// - `pri_mark`: priority value written to `dst_pri` for every drawn pixel.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer(
        &self,
        tiles_chunky: &[u8],
        width: usize,
        height: usize,
        layer: TileLayer,
        pri_filter: Option<u8>,
        opaque: bool,
        pri_mark: u8,
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        let num_tiles = tiles_chunky.len() / 64;
        if num_tiles == 0 || !self.display_enable {
            return;
        }

        if layer == TileLayer::Text {
            self.draw_text(
                tiles_chunky,
                num_tiles,
                width,
                height,
                pri_filter,
                pri_mark,
                dst_pen,
                dst_pri,
            );
            return;
        }

        let which = if layer == TileLayer::Foreground { 0usize } else { 1usize };
        match self.kind {
            TilemapType::HangOn | TilemapType::Sys16A => {
                self.draw_16a(
                    tiles_chunky,
                    num_tiles,
                    width,
                    height,
                    which,
                    pri_filter,
                    opaque,
                    pri_mark,
                    dst_pen,
                    dst_pri,
                );
            }
            TilemapType::Sys16B | TilemapType::Sys16BAlt => {
                self.draw_16b(
                    tiles_chunky,
                    num_tiles,
                    width,
                    height,
                    which,
                    pri_filter,
                    opaque,
                    pri_mark,
                    dst_pen,
                    dst_pri,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &self,
        tiles_chunky: &[u8],
        num_tiles: usize,
        width: usize,
        height: usize,
        pri_filter: Option<u8>,
        pri_mark: u8,
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        // Text layer is 64x28 tiles with scrolldx = -192 + xoffs (i.e. screen x=0 is tile x=192-xoffs).
        let xscroll = (192 - self.xoffs).rem_euclid(512) as usize;
        let num_tiles_pow2 = num_tiles.is_power_of_two();
        let tile_mask = num_tiles.wrapping_sub(1);
        let colorbase = self.colorbase;
        let color_shift = self.color_shift;
        let flip = self.flip;

        for sy in 0..height {
            let map_y = if flip { (height - 1 - sy) % 224 } else { sy % 224 };
            let tile_y = map_y >> 3;
            let py = map_y & 7;
            let row_base = sy * width;
            let dst_pen_row = &mut dst_pen[row_base..row_base + width];
            let dst_pri_row = &mut dst_pri[row_base..row_base + width];
            let text_row = &self.textram[tile_y * 64..tile_y * 64 + 64];

            let mut sx = 0usize;
            while sx < width {
                let eff_x = if flip { width - 1 - sx } else { sx };
                let map_x = (eff_x + xscroll) & 0x1FF;
                let tile_x = map_x >> 3;
                let px = map_x & 7;
                let span = if flip { (px + 1).min(width - sx) } else { (8 - px).min(width - sx) };

                let data = text_row[tile_x];
                let (code, color, pri) = self.decode_text_tile(data);
                if let Some(want) = pri_filter
                    && pri != want
                {
                    sx += span;
                    continue;
                }
                let tile_idx = if num_tiles_pow2 { code & tile_mask } else { code % num_tiles };
                let tile_off = tile_idx * 64 + py * 8;
                let tile_row = &tiles_chunky[tile_off..tile_off + 8];
                let pen_base = colorbase + (color << color_shift);

                if !flip {
                    let src = &tile_row[px..px + span];
                    for k in 0..span {
                        let pix = src[k];
                        if pix != 0 {
                            dst_pen_row[sx + k] = pen_base + u16::from(pix);
                            dst_pri_row[sx + k] = pri_mark;
                        }
                    }
                } else {
                    for k in 0..span {
                        let pix = tile_row[px - k];
                        if pix != 0 {
                            dst_pen_row[sx + k] = pen_base + u16::from(pix);
                            dst_pri_row[sx + k] = pri_mark;
                        }
                    }
                }
                sx += span;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_16a(
        &self,
        tiles_chunky: &[u8],
        num_tiles: usize,
        width: usize,
        height: usize,
        which: usize,
        pri_filter: Option<u8>,
        opaque: bool,
        pri_mark: u8,
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        let base_xscroll = self.textram[0xFF8 / 2 + which] & 0x1FF;
        let base_yscroll = usize::from(self.textram[0xF24 / 2 + which] & 0x0FF);
        let raw_pages = self.textram[(if self.flip { 0xE8E / 2 } else { 0xE9E / 2 }) - which];
        let mut pages = ((raw_pages >> 4) & 0x0707) | ((raw_pages << 4) & 0x7070);
        if self.num_pages == 4 {
            pages &= 0x3333;
        }

        for sy in 0..height {
            let row_idx = (if self.flip { 216usize.saturating_sub(sy & !7) } else { sy }) / 8;
            let row_x = if self.rowscroll {
                self.textram[(0xF80 / 2 + row_idx * 2 + which).min(0x7FF)] & 0x1FF
            } else {
                base_xscroll
            };
            let eff_xscroll_raw = if self.flip { row_x.wrapping_add(17) } else { row_x };
            let eff_xscroll =
                ((0xC8i32 - i32::from(eff_xscroll_raw) + self.xoffs) & 0x3FF) as usize;
            let row_base = sy * width;
            let dst_pen_row = &mut dst_pen[row_base..row_base + width];
            let dst_pri_row = &mut dst_pri[row_base..row_base + width];

            if !self.colscroll {
                self.draw_virtual_span(
                    tiles_chunky,
                    num_tiles,
                    width,
                    height,
                    0,
                    width,
                    sy,
                    pages,
                    eff_xscroll,
                    base_yscroll,
                    pri_filter,
                    opaque,
                    pri_mark,
                    dst_pen_row,
                    dst_pri_row,
                );
            } else {
                let mut col_x = 0usize;
                while col_x < width {
                    let seg_end = (col_x + 16).min(width);
                    let eff_yscroll = usize::from(
                        self.textram[(0xF30 / 2 + (col_x / 16) * 2 + which).min(0x7FF)] & 0xFF,
                    );
                    self.draw_virtual_span(
                        tiles_chunky,
                        num_tiles,
                        width,
                        height,
                        col_x,
                        seg_end,
                        sy,
                        pages,
                        eff_xscroll,
                        eff_yscroll,
                        pri_filter,
                        opaque,
                        pri_mark,
                        dst_pen_row,
                        dst_pri_row,
                    );
                    col_x = seg_end;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_16b(
        &self,
        tiles_chunky: &[u8],
        num_tiles: usize,
        width: usize,
        height: usize,
        which: usize,
        pri_filter: Option<u8>,
        opaque: bool,
        pri_mark: u8,
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        let g_xscroll = self.latched_xscroll[which];
        let g_yscroll = self.latched_yscroll[which];
        let g_pages = self.latched_pages[which];
        let use_colscroll = (g_yscroll & 0x8000) != 0;
        let use_rowscroll = (g_xscroll & 0x8000) != 0;

        for sy in 0..height {
            let row_idx = (if self.flip { 216usize.saturating_sub(sy & !7) } else { sy }) / 8;
            let rowscroll = self.textram[(0xF80 / 2 + 0x20 * which + row_idx).min(0x7FF)];
            let use_alt = (rowscroll & 0x8000) != 0;
            let eff_pages = if use_alt { self.latched_pages[which + 2] } else { g_pages };
            let eff_x_raw = if use_alt {
                self.latched_xscroll[which + 2]
            } else if use_rowscroll {
                rowscroll
            } else {
                g_xscroll
            };
            let eff_xscroll = ((0xC0i32 - i32::from(eff_x_raw) + self.xoffs) & 0x3FF) as usize;
            let row_base = sy * width;
            let dst_pen_row = &mut dst_pen[row_base..row_base + width];
            let dst_pri_row = &mut dst_pri[row_base..row_base + width];

            if use_alt || !use_colscroll {
                let eff_y_raw = if use_alt { self.latched_yscroll[which + 2] } else { g_yscroll };
                self.draw_virtual_span(
                    tiles_chunky,
                    num_tiles,
                    width,
                    height,
                    0,
                    width,
                    sy,
                    eff_pages,
                    eff_xscroll,
                    usize::from(eff_y_raw & 0x1FF),
                    pri_filter,
                    opaque,
                    pri_mark,
                    dst_pen_row,
                    dst_pri_row,
                );
            } else {
                let mut sx_seg = 0usize;
                while sx_seg < width {
                    let col_idx = (sx_seg + 8) / 16;
                    let seg_end = ((col_idx + 1) * 16 - 8).min(width);
                    let eff_y_raw = self.textram[(0xF16 / 2 + 0x20 * which + col_idx).min(0x7FF)];
                    self.draw_virtual_span(
                        tiles_chunky,
                        num_tiles,
                        width,
                        height,
                        sx_seg,
                        seg_end,
                        sy,
                        eff_pages,
                        eff_xscroll,
                        usize::from(eff_y_raw & 0x1FF),
                        pri_filter,
                        opaque,
                        pri_mark,
                        dst_pen_row,
                        dst_pri_row,
                    );
                    sx_seg = seg_end;
                }
            }
        }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn draw_virtual_span(
        &self,
        tiles_chunky: &[u8],
        num_tiles: usize,
        width: usize,
        height: usize,
        sx_start: usize,
        sx_end: usize,
        sy: usize,
        pages: u16,
        xscroll: usize,
        yscroll: usize,
        pri_filter: Option<u8>,
        opaque: bool,
        pri_mark: u8,
        dst_pen_row: &mut [u16],
        dst_pri_row: &mut [u8],
    ) {
        let flip = self.flip;
        let vy = if flip { (height - 1 - sy + yscroll) & 0x1FF } else { (sy + yscroll) & 0x1FF };
        let page_y = (vy >> 8) << 1;
        let ty_row = ((vy & 0x0FF) >> 3) * 64;
        let py_off = (vy & 7) * 8;
        let num_pages_pow2 = self.num_pages.is_power_of_two();
        let page_mask = self.num_pages.wrapping_sub(1);
        let num_tiles_pow2 = num_tiles.is_power_of_two();
        let tile_mask = num_tiles.wrapping_sub(1);
        let colorbase = self.colorbase;
        let color_shift = self.color_shift;

        // Precompute the two horizontal page bases for this scanline (`vx >> 9` is 0 or 1).
        let raw_p0 = usize::from((pages >> (page_y * 4)) & 0x0F);
        let raw_p1 = usize::from((pages >> ((page_y | 1) * 4)) & 0x0F);
        let p0 = if num_pages_pow2 { raw_p0 & page_mask } else { raw_p0 % self.num_pages };
        let p1 = if num_pages_pow2 { raw_p1 & page_mask } else { raw_p1 % self.num_pages };
        let page_bases = [(p0 << 11) + ty_row, (p1 << 11) + ty_row];

        let mut sx = sx_start;
        while sx < sx_end {
            let vx = if flip { (width - 1 - sx + xscroll) & 0x3FF } else { (sx + xscroll) & 0x3FF };
            let px = vx & 7;
            let span = if flip { (px + 1).min(sx_end - sx) } else { (8 - px).min(sx_end - sx) };

            let data = self.tileram[page_bases[vx >> 9] + ((vx & 0x1FF) >> 3)];
            let (code, color, pri) = self.decode_bg_tile(data);
            if let Some(want) = pri_filter
                && pri != want
            {
                sx += span;
                continue;
            }
            let tile_idx = if num_tiles_pow2 { code & tile_mask } else { code % num_tiles };
            let tile_off = tile_idx * 64 + py_off;
            let tile_row = &tiles_chunky[tile_off..tile_off + 8];
            let pen_base = colorbase + (color << color_shift);

            if !flip {
                let src = &tile_row[px..px + span];
                if opaque {
                    let dst_p = &mut dst_pen_row[sx..sx + span];
                    for k in 0..span {
                        dst_p[k] = pen_base + u16::from(src[k]);
                    }
                    dst_pri_row[sx..sx + span].fill(pri_mark);
                } else {
                    let dst_p = &mut dst_pen_row[sx..sx + span];
                    let dst_r = &mut dst_pri_row[sx..sx + span];
                    for k in 0..span {
                        let pix = src[k];
                        if pix != 0 {
                            dst_p[k] = pen_base + u16::from(pix);
                            dst_r[k] = pri_mark;
                        }
                    }
                }
            } else if opaque {
                let dst_p = &mut dst_pen_row[sx..sx + span];
                for k in 0..span {
                    dst_p[k] = pen_base + u16::from(tile_row[px - k]);
                }
                dst_pri_row[sx..sx + span].fill(pri_mark);
            } else {
                let dst_p = &mut dst_pen_row[sx..sx + span];
                let dst_r = &mut dst_pri_row[sx..sx + span];
                for k in 0..span {
                    let pix = tile_row[px - k];
                    if pix != 0 {
                        dst_p[k] = pen_base + u16::from(pix);
                        dst_r[k] = pri_mark;
                    }
                }
            }
            sx += span;
        }
    }
}

impl Stateful for SegaTilemap {
    fn state(&mut self, io: &mut StateIo) {
        self.banks.state(io);
        self.flip.state(io);
        self.rowscroll.state(io);
        self.colscroll.state(io);
        self.display_enable.state(io);
        self.tileram.state(io);
        self.textram.state(io);
        self.latched_pages.state(io);
        self.latched_xscroll.state(io);
        self.latched_yscroll.state(io);
    }
}

// ---------------------------------------------------------------------------
// Sega 16-bit Sprite Generators (sega16sp.cpp)
// ---------------------------------------------------------------------------

/// Sprite rendering parameters shared across Sega 16-bit sprite ASICs.
#[derive(Clone, Debug)]
pub struct SpriteConfig {
    /// Bank remapping table (`255` = invalid/unmapped bank).
    pub banks: [u8; 16],
    /// Global horizontal origin offset (`x_screen = x_raw - xorigin`).
    pub xorigin: i32,
    /// Global vertical origin offset (`y_screen = y_raw - yorigin`).
    pub yorigin: i32,
    /// Screen flip flag.
    pub flip: bool,
}

impl Default for SpriteConfig {
    fn default() -> Self {
        let mut banks = [0u8; 16];
        for (i, b) in banks.iter_mut().enumerate() {
            *b = i as u8;
        }
        Self { banks, xorigin: 184, yorigin: 0, flip: false }
    }
}

impl Stateful for SpriteConfig {
    fn state(&mut self, io: &mut StateIo) {
        self.banks.state(io);
        self.xorigin.state(io);
        self.yorigin.state(io);
        self.flip.state(io);
    }
}

#[inline]
fn read_rom_u16_be(rom: &[u8], word_idx: usize) -> u16 {
    let off = word_idx * 2;
    if off + 1 < rom.len() { u16::from_be_bytes([rom[off], rom[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn read_rom_u32_le(rom: &[u8], dword_idx: usize) -> u32 {
    let off = dword_idx * 4;
    if off + 3 < rom.len() {
        u32::from_le_bytes([rom[off], rom[off + 1], rom[off + 2], rom[off + 3]])
    } else {
        0xFFFF_FFFF
    }
}

#[inline]
fn read_rom_u64_be(rom: &[u8], qword_idx: usize) -> u64 {
    let off = qword_idx * 8;
    if off + 7 < rom.len() {
        u64::from_be_bytes([
            rom[off],
            rom[off + 1],
            rom[off + 2],
            rom[off + 3],
            rom[off + 4],
            rom[off + 5],
            rom[off + 6],
            rom[off + 7],
        ])
    } else {
        u64::MAX
    }
}

/// Renders System 16A sprites (`315-5011` / `315-5012`) into `dst` (0xFFFF = transparent).
///
/// Output format per pixel: `----ppcc cccc llll` (bits 10..11 = pri, 4..9 = color, 0..3 = pixel).
pub fn render_sprites_s16a(
    spriteram: &mut [u16],
    sprite_rom: &[u8],
    cfg: &SpriteConfig,
    width: usize,
    height: usize,
    dst: &mut [u16],
) {
    dst.fill(0xFFFF);
    let num_banks = (sprite_rom.len() / 0x10000).max(1);
    let count = spriteram.len() / 8;

    for i in 0..count {
        let base = i * 8;
        let d0 = spriteram[base];
        let bottom = i32::from(d0 >> 8);
        if bottom > 0xF0 {
            break;
        }
        let top = i32::from(d0 & 0xFF);
        let xpos_raw = i32::from(spriteram[base + 1] & 0x1FF);
        let pitch = spriteram[base + 2] as i16;
        let mut addr = spriteram[base + 3];
        let d4 = spriteram[base + 4];
        let colpri = (((d4 >> 8) & 0x3F) << 4) | ((d4 & 0x03) << 10);
        let bank_mapped = cfg.banks[usize::from((d4 >> 4) & 0x07)];
        spriteram[base + 7] = addr;

        if top >= bottom || bank_mapped == 255 {
            continue;
        }
        let bank = usize::from(bank_mapped) % num_banks;
        let rom_word_base = bank * 0x8000;

        let (mut y_top, mut y_bot, mut xpos, xdelta) = if cfg.flip {
            (224 - bottom, 224 - top, 320 - xpos_raw + cfg.xorigin, -1i32)
        } else {
            (top, bottom, xpos_raw - cfg.xorigin, 1i32)
        };
        y_top -= cfg.yorigin;
        y_bot -= cfg.yorigin;
        let _ = &mut xpos;

        for y in y_top..y_bot {
            addr = addr.wrapping_add(pitch as u16);
            if y < 0 || y >= height as i32 {
                continue;
            }
            let row = (y as usize) * width;
            let mut x = xpos;
            if (addr & 0x8000) == 0 {
                let mut cur = addr.wrapping_sub(1);
                for _ in 0..512 {
                    cur = cur.wrapping_add(1);
                    let pixels =
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(cur & 0x7FFF));
                    let mut last_pix = 0u16;
                    for shift in [12, 8, 4, 0] {
                        let pix = (pixels >> shift) & 0xF;
                        last_pix = pix;
                        if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                            dst[row + x as usize] = colpri | pix;
                        }
                        x += xdelta;
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            } else {
                let mut cur = addr.wrapping_add(1);
                for _ in 0..512 {
                    cur = cur.wrapping_sub(1);
                    let pixels =
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(cur & 0x7FFF));
                    let mut last_pix = 0u16;
                    for shift in [0, 4, 8, 12] {
                        let pix = (pixels >> shift) & 0xF;
                        last_pix = pix;
                        if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                            dst[row + x as usize] = colpri | pix;
                        }
                        x += xdelta;
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            }
        }
    }
}

/// Renders System 16B / System 18 / Super Hang-On / Y-Board foreground sprites (`315-5196`)
/// into `dst` (0xFFFF = transparent).
///
/// Output format per pixel: `iiii pp cc cccc llll` (bits 12..15 = Y-board pri, 10..11 = pri,
/// 4..9 = color, 0..3 = pixel).
pub fn render_sprites_s16b(
    spriteram: &mut [u16],
    sprite_rom: &[u8],
    cfg: &SpriteConfig,
    width: usize,
    height: usize,
    dst: &mut [u16],
) {
    dst.fill(0xFFFF);
    let num_banks = (sprite_rom.len() / 0x20000).max(1);
    let count = spriteram.len() / 8;

    for i in 0..count {
        let base = i * 8;
        let d2 = spriteram[base + 2];
        if (d2 & 0x8000) != 0 {
            break;
        }
        let d0 = spriteram[base];
        let d1 = spriteram[base + 1];
        let d3 = spriteram[base + 3];
        let d4 = spriteram[base + 4];
        let d5 = spriteram[base + 5];

        let bottom = i32::from(d0 >> 8);
        let top = i32::from(d0 & 0xFF);
        let xpos_raw = i32::from(d1 & 0x1FF);
        let hide = (d2 & 0x4000) != 0;
        let flip = (d2 & 0x0100) != 0;
        let pitch = (d2 & 0xFF) as u8 as i8 as i16;
        let mut addr = d3;
        let bank_mapped = cfg.banks[usize::from((d4 >> 8) & 0x0F)];
        let colpri = ((d4 & 0xFF) << 4) | (((d1 >> 9) & 0x0F) << 12);
        let vzoom = (d5 >> 5) & 0x1F;
        let hzoom = i32::from(d5 & 0x1F);

        spriteram[base + 7] = addr;
        if hide || top >= bottom || bank_mapped == 255 {
            continue;
        }
        let bank = usize::from(bank_mapped) % num_banks;
        let rom_word_base = bank * 0x10000;

        let mut yzoom_acc = d5 & 0x03FF;
        let (y_top, y_bot, xpos, xdelta) = if cfg.flip {
            (
                224 - bottom - cfg.yorigin,
                224 - top - cfg.yorigin,
                320 - xpos_raw + cfg.xorigin,
                -1i32,
            )
        } else {
            (top - cfg.yorigin, bottom - cfg.yorigin, xpos_raw - cfg.xorigin, 1i32)
        };

        for y in y_top..y_bot {
            addr = addr.wrapping_add(pitch as u16);
            yzoom_acc = yzoom_acc.wrapping_add(vzoom << 10);
            if (yzoom_acc & 0x8000) != 0 {
                addr = addr.wrapping_add(pitch as u16);
                yzoom_acc &= !0x8000;
            }
            if y < 0 || y >= height as i32 {
                continue;
            }
            let row = (y as usize) * width;
            let mut x = xpos;
            let mut xacc = 4 * hzoom;

            if !flip {
                let mut cur = addr.wrapping_sub(1);
                for _ in 0..512 {
                    cur = cur.wrapping_add(1);
                    let pixels = read_rom_u16_be(sprite_rom, rom_word_base + usize::from(cur));
                    let mut last_pix = 0u16;
                    for shift in [12, 8, 4, 0] {
                        let pix = (pixels >> shift) & 0xF;
                        last_pix = pix;
                        xacc = (xacc & 0x3F) + hzoom;
                        if xacc < 0x40 {
                            if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                                dst[row + x as usize] = colpri | pix;
                            }
                            x += xdelta;
                        }
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            } else {
                let mut cur = addr.wrapping_add(1);
                for _ in 0..512 {
                    cur = cur.wrapping_sub(1);
                    let pixels = read_rom_u16_be(sprite_rom, rom_word_base + usize::from(cur));
                    let mut last_pix = 0u16;
                    for shift in [0, 4, 8, 12] {
                        let pix = (pixels >> shift) & 0xF;
                        last_pix = pix;
                        xacc = (xacc & 0x3F) + hzoom;
                        if xacc < 0x40 {
                            if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                                dst[row + x as usize] = colpri | pix;
                            }
                            x += xdelta;
                        }
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            }
        }
        spriteram[base + 5] = yzoom_acc;
    }
}

/// Renders Hang-On sprites (`315-5011` / `315-5012` with zoom ROM) into `dst`.
pub fn render_sprites_hangon(
    spriteram: &mut [u16],
    sprite_rom: &[u8],
    zoom_rom: &[u8],
    cfg: &SpriteConfig,
    width: usize,
    height: usize,
    dst: &mut [u16],
) {
    dst.fill(0xFFFF);
    let num_banks = (sprite_rom.len() / 0x10000).max(1);
    let count = spriteram.len() / 8;

    for i in 0..count {
        let base = i * 8;
        let d0 = spriteram[base];
        let bottom = i32::from(d0 >> 8);
        if bottom > 0xF0 {
            break;
        }
        let top = i32::from(d0 & 0xFF);
        let d1 = spriteram[base + 1];
        let bank_mapped = cfg.banks[usize::from((d1 >> 12) & 0x0F)];
        let xpos = i32::from(d1 & 0x1FF) - cfg.xorigin;
        let pitch = spriteram[base + 2] as i16;
        let mut addr = spriteram[base + 3];
        let d4 = spriteram[base + 4];
        let colpri = (((d4 >> 8) & 0x3F) << 4) | ((d4 & 0x03) << 10);
        let vzoom = usize::from((d4 >> 2) & 0x3F);
        let hzoom = (vzoom << 1) as i32;
        spriteram[base + 7] = addr;

        if top >= bottom || bank_mapped == 255 {
            continue;
        }
        let bank = usize::from(bank_mapped) % num_banks;
        let rom_word_base = bank * 0x8000;
        let mut zaddr = (vzoom & 0x38) << 5;
        let zmask = 1u8 << (vzoom & 7);

        for y in (top - cfg.yorigin)..(bottom - cfg.yorigin) {
            addr = addr.wrapping_add(pitch as u16);
            let zb = zoom_rom.get(zaddr).copied().unwrap_or(0);
            zaddr = zaddr.wrapping_add(1);
            if (zb & zmask) != 0 {
                addr = addr.wrapping_add(pitch as u16);
            }
            if y < 0 || y >= height as i32 {
                continue;
            }
            let row = (y as usize) * width;
            let mut x = xpos;
            let mut xacc = 0i32;

            if (addr & 0x8000) == 0 {
                let mut cur = addr.wrapping_sub(1);
                while x < width as i32 {
                    cur = cur.wrapping_add(1);
                    let pixels =
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(cur & 0x7FFF));
                    let mut last_pix = 0u16;
                    for shift in [12, 8, 4, 0] {
                        let pix = (pixels >> shift) & 0xF;
                        last_pix = pix;
                        xacc = (xacc & 0xFF) + hzoom;
                        if xacc < 0x100 {
                            if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                                dst[row + x as usize] = colpri | pix;
                            }
                            x += 1;
                        }
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            } else {
                let mut cur = addr.wrapping_add(1);
                while x < width as i32 {
                    cur = cur.wrapping_sub(1);
                    let pixels =
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(cur & 0x7FFF));
                    let mut last_pix = 0u16;
                    for shift in [0, 4, 8, 12] {
                        let pix = (pixels >> shift) & 0xF;
                        last_pix = pix;
                        xacc = (xacc & 0xFF) + hzoom;
                        if xacc < 0x100 {
                            if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                                dst[row + x as usize] = colpri | pix;
                            }
                            x += 1;
                        }
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            }
        }
    }
}

/// Renders Space Harrier / Enduro Racer 32-bit sprites into `dst`.
pub fn render_sprites_sharrier(
    spriteram: &mut [u16],
    sprite_rom: &[u8],
    zoom_rom: &[u8],
    cfg: &SpriteConfig,
    width: usize,
    height: usize,
    dst: &mut [u16],
) {
    dst.fill(0xFFFF);
    let num_banks = (sprite_rom.len() / 0x20000).max(1);
    let count = spriteram.len() / 8;

    for i in 0..count {
        let base = i * 8;
        let d0 = spriteram[base];
        let bottom = i32::from(d0 >> 8);
        if bottom > 0xF0 {
            break;
        }
        let top = i32::from(d0 & 0xFF);
        let d1 = spriteram[base + 1];
        let bank_mapped = cfg.banks[usize::from((d1 >> 12) & 0x07)];
        let xpos = i32::from(d1 & 0x1FF) - cfg.xorigin;
        let d2 = spriteram[base + 2];
        let colpri = ((d2 >> 8) & 0xFF) << 4;
        // 7-bit signed pitch
        let pitch = (((d2 & 0x7F) as i16) << 9) >> 9;
        let mut addr = spriteram[base + 3];
        let d4 = spriteram[base + 4];
        let hzoom = i32::from(((d4 >> 8) & 0x3F) << 1);
        let vzoom = usize::from(d4 & 0x3F);
        spriteram[base + 7] = addr;

        if top >= bottom || bank_mapped == 255 {
            continue;
        }
        let bank = usize::from(bank_mapped) % num_banks;
        let rom_dw_base = bank * 0x8000;
        let mut zaddr = (vzoom & 0x38) << 5;
        let zmask = 1u8 << (vzoom & 7);

        for y in (top - cfg.yorigin)..(bottom - cfg.yorigin) {
            addr = addr.wrapping_add(pitch as u16);
            let zb = zoom_rom.get(zaddr).copied().unwrap_or(0);
            zaddr = zaddr.wrapping_add(1);
            if (zb & zmask) != 0 {
                addr = addr.wrapping_add(pitch as u16);
            }
            if y < 0 || y >= height as i32 {
                continue;
            }
            let row = (y as usize) * width;
            let mut x = xpos;
            let mut xacc = 0i32;

            if (addr & 0x8000) == 0 {
                let mut cur = addr.wrapping_sub(1);
                while x < width as i32 {
                    cur = cur.wrapping_add(1);
                    let pixels =
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(cur & 0x7FFF));
                    let mut last_pix = 0u16;
                    for shift in [28, 24, 20, 16, 12, 8, 4, 0] {
                        let pix = ((pixels >> shift) & 0xF) as u16;
                        last_pix = pix;
                        xacc = (xacc & 0xFF) + hzoom;
                        if xacc < 0x100 {
                            if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                                dst[row + x as usize] = colpri | pix;
                            }
                            x += 1;
                        }
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            } else {
                let mut cur = addr.wrapping_add(1);
                while x < width as i32 {
                    cur = cur.wrapping_sub(1);
                    let pixels =
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(cur & 0x7FFF));
                    let mut last_pix = 0u16;
                    for shift in [0, 4, 8, 12, 16, 20, 24, 28] {
                        let pix = ((pixels >> shift) & 0xF) as u16;
                        last_pix = pix;
                        xacc = (xacc & 0xFF) + hzoom;
                        if xacc < 0x100 {
                            if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                                dst[row + x as usize] = colpri | pix;
                            }
                            x += 1;
                        }
                    }
                    if last_pix == 15 {
                        break;
                    }
                }
                spriteram[base + 7] = cur;
            }
        }
    }
}

/// Renders OutRun (`is_xboard = false`, `315-5211`) or X-Board (`is_xboard = true`, `315-5211A`)
/// sprites into `dst`.
///
/// Output format: `-s pp cccc cccc llll` (bit 14 = shadow, 12..13 = pri, 4..11 = color, 0..3 = pix).
#[allow(clippy::too_many_arguments)]
pub fn render_sprites_outrun_xboard(
    buffer: &mut [u16],
    sprite_rom: &[u8],
    cfg: &SpriteConfig,
    is_xboard: bool,
    width: usize,
    height: usize,
    dst: &mut [u16],
) {
    dst.fill(0xFFFF);
    let num_banks = (sprite_rom.len() / 0x40000).max(1);
    let count = buffer.len() / 8;

    for i in 0..count {
        let base = i * 8;
        let d0 = buffer[base];
        if (d0 & 0x8000) != 0 {
            break;
        }
        let hide = (d0 & 0x5000) != 0;
        let bank = usize::from((d0 >> 9) & 7) % num_banks;
        let top = i32::from(d0 & 0x1FF) - 0x100 - cfg.yorigin;
        let mut addr = buffer[base + 1];
        let d2 = buffer[base + 2];
        let d3 = buffer[base + 3];
        let d4 = buffer[base + 4];
        let d5 = buffer[base + 5];
        let d6 = buffer[base + 6];

        let pitch = (((d2 >> 1) | ((d4 & 0x1000) << 3)) as i16) >> 8;
        let mut xpos = i32::from(d2 & 0x1FF);
        let vzoom = i32::from(d3 & 0x7FF).max(0x40);
        let ydelta = if (d4 & 0x8000) != 0 { 1i32 } else { -1i32 };
        let flip = ((!d4) >> 14) & 1 != 0;
        let xdelta = if (d4 & 0x2000) != 0 { 1i32 } else { -1i32 };
        let hzoom = i32::from(d4 & 0x7FF).max(0x40);
        let spr_h = if is_xboard { i32::from(d5 & 0xFFF) + 1 } else { i32::from(d5 >> 8) + 1 };
        let col = if is_xboard { d6 & 0xFF } else { d5 & 0x7F };
        let colpri = (col << 4) | (((d3 >> 12) & 7) << 12);

        if xpos < 0x80 && xdelta < 0 {
            xpos += 0x200;
        }
        xpos -= cfg.xorigin;

        buffer[base + 7] = addr;
        if hide {
            continue;
        }
        let rom_dw_base = bank * 0x10000;
        let mut yacc = 0i32;
        let ytarget = top + ydelta * spr_h;
        let mut y = top;
        while y != ytarget {
            if y >= 0 && y < height as i32 {
                let row = (y as usize) * width;
                let mut x = xpos;
                let mut xacc = 0i32;
                let mut cur = addr;

                while (xdelta > 0 && x < width as i32) || (xdelta < 0 && x >= 0) {
                    let mut pixels = read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(cur));
                    if flip {
                        cur = cur.wrapping_sub(1);
                    } else {
                        cur = cur.wrapping_add(1);
                        pixels = ((pixels << 28) & 0xF000_0000)
                            | ((pixels << 20) & 0x0F00_0000)
                            | ((pixels << 12) & 0x00F0_0000)
                            | ((pixels << 4) & 0x000F_0000)
                            | ((pixels >> 4) & 0x0000_F000)
                            | ((pixels >> 12) & 0x0000_0F00)
                            | ((pixels >> 20) & 0x0000_00F0)
                            | ((pixels >> 28) & 0x0000_000F);
                    }
                    let last_data = (pixels & 0x0F00_0000) == 0x0F00_0000;
                    for _ in 0..8 {
                        let pix = (pixels & 0xF) as u16;
                        while xacc < 0x200 {
                            if x >= 0 && x < width as i32 && pix != 0 && pix != 15 {
                                dst[row + x as usize] = colpri | pix;
                            }
                            x += xdelta;
                            xacc += hzoom;
                        }
                        xacc -= 0x200;
                        pixels >>= 4;
                    }
                    if last_data {
                        break;
                    }
                }
                buffer[base + 7] = cur;
            }
            yacc += vzoom;
            addr = addr.wrapping_add((i32::from(pitch) * (yacc >> 9)) as u16);
            yacc &= 0x1FF;
            y += ydelta;
        }
    }
}

/// Renders Y-Board 64-bit rotated background sprites (`315-5305`) into a 512x512 indirect bitmap.
pub fn render_sprites_yboard(
    spriteram: &[u16],
    sprite_rom: &[u8],
    rotate_buf: &[u16; 0x400],
    dst_512: &mut [u16],
) {
    // Clear active scanlines in the 512x512 sprite framebuffer.
    for y in 0..512usize {
        if (rotate_buf[y & !1] & 0xC000) == 0 {
            let row = y * 512;
            dst_512[row..row + 512].fill(0xFFFF);
        }
    }

    let num_banks = (sprite_rom.len() / 0x80000).max(1);
    let max_entries = spriteram.len() / 8;
    if max_entries == 0 {
        return;
    }

    let mut visited = [false; 0x1000];
    let mut next = 0usize;

    while next < max_entries && !visited[next & 0xFFF] {
        let base = next * 8;
        let d0 = spriteram[base];
        if (d0 & 0x8000) != 0 {
            break;
        }
        visited[next & 0xFFF] = true;
        next = usize::from(spriteram[base + 7] & 0xFFF);

        let hide = (d0 & 0x5000) != 0;
        let ind_base = usize::from(d0 & 0x7FF) << 4;
        let d1 = spriteram[base + 1];
        let d2 = spriteram[base + 2];
        let mut addr = spriteram[base + 3];
        let height = i32::from(spriteram[base + 4]);
        let d5 = spriteram[base + 5];
        let d6 = spriteram[base + 6];

        if hide || height == 0 {
            continue;
        }
        let bank = usize::from(((d1 >> 8) & 0x10) | ((d2 >> 12) & 0x0F)) % num_banks;
        let xpos = i32::from(d1 & 0xFFF) - 0x600;
        let top = i32::from(d2 & 0xFFF) - 0x600;
        let ydelta = if (d5 & 0x4000) != 0 { 1i32 } else { -1i32 };
        let flip = ((!d5) >> 13) & 1 != 0;
        let xdelta = if (d5 & 0x1000) != 0 { 1i32 } else { -1i32 };
        let zoom = i32::from(d5 & 0x7FF).max(1);
        let colpri = (d6 << 1) & 0xFE00;
        let pitch = (d6 & 0xFF) as u8 as i8;
        let rom_qw_base = bank * 0x10000;

        let mut yacc = 0i32;
        let ytarget = top + ydelta * height;
        let mut y = top;
        while y != ytarget {
            if (0..512).contains(&y) {
                let yu = y as usize;
                let minx_raw = rotate_buf[yu & !1];
                if (minx_raw & 0x8000) != 0 && ydelta < 0 {
                    break;
                }
                if (minx_raw & 0x4000) != 0 && ydelta > 0 {
                    break;
                }
                if (minx_raw & 0xC000) == 0 {
                    let minx = i32::from(minx_raw).clamp(0, 511);
                    let maxx = i32::from(rotate_buf[yu | 1]).clamp(0, 511);
                    let row = yu * 512;
                    let mut x = xpos;
                    let mut xacc = 0i32;
                    let mut offs = if !flip { addr.wrapping_sub(1) } else { addr.wrapping_add(1) };

                    while (xdelta > 0 && x <= maxx) || (xdelta < 0 && x >= minx) {
                        offs = if !flip { offs.wrapping_add(1) } else { offs.wrapping_sub(1) };
                        let pixels = read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(offs));
                        let mut last_pix = 0usize;
                        for step in 0..16 {
                            let shift = if !flip { 60 - step * 4 } else { step * 4 };
                            let pix = ((pixels >> shift) & 0xF) as usize;
                            last_pix = pix;
                            let ind = spriteram.get(ind_base + pix).copied().unwrap_or(0x1FF);
                            while xacc < 0x200 {
                                if x >= minx && x <= maxx && ind < 0x1FE {
                                    dst_512[row + x as usize] = colpri | ind;
                                }
                                x += xdelta;
                                xacc += zoom;
                            }
                            xacc -= 0x200;
                        }
                        if last_pix == 0x0F {
                            break;
                        }
                    }
                }
            }
            yacc += zoom;
            addr = addr.wrapping_add((i32::from(pitch) * (yacc >> 9)) as u16);
            yacc &= 0x1FF;
            y += ydelta;
        }
    }
}

// ---------------------------------------------------------------------------
// Sega 16-bit Road Generator (segaic16_road.cpp)
// ---------------------------------------------------------------------------

/// Road generator hardware variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoadKind {
    /// Hang-On / Super Hang-On single-layer road.
    HangOn,
    /// Space Harrier / Enduro Racer road.
    SpaceHarrier,
    /// OutRun dual-road generator.
    OutRun,
    /// X-Board dual-road generator with direct scanline mode.
    XBoard,
}

/// Sega 16-bit road generator state and pre-decoded road ROM graphics.
#[derive(Clone, Debug)]
pub struct SegaRoad {
    /// Road hardware generation (`HangOn`, `SpaceHarrier`, `OutRun`, or `XBoard`).
    pub kind: RoadKind,
    /// Primary road palette pen base.
    pub colorbase1: u16,
    /// Secondary road/stripe palette pen base.
    pub colorbase2: u16,
    /// Horizon / solid-fill palette pen base.
    pub colorbase3: u16,
    /// Horizontal screen alignment offset in pixels.
    pub xoffs: i32,
    /// Road priority and road-enable control register.
    pub control: u8,
    /// CPU-writable road RAM (`2048` words).
    pub roadram: Vec<u16>,
    /// Display-side double-buffered road RAM (`2048` words).
    pub buffer: Vec<u16>,
    gfx: Vec<u8>,
}

impl SegaRoad {
    /// Creates and decodes a Sega road generator from its raw road ROM region.
    #[must_use]
    pub fn new(
        kind: RoadKind,
        road_rom: &[u8],
        colorbase1: u16,
        colorbase2: u16,
        colorbase3: u16,
        xoffs: i32,
    ) -> Self {
        let gfx = match kind {
            RoadKind::HangOn | RoadKind::SpaceHarrier => decode_road_hangon(road_rom),
            RoadKind::OutRun | RoadKind::XBoard => decode_road_outrun(road_rom),
        };
        Self {
            kind,
            colorbase1,
            colorbase2,
            colorbase3,
            xoffs,
            control: 0,
            roadram: vec![0; 0x800],
            buffer: vec![0; 0x800],
            gfx,
        }
    }

    /// Resets road control register and clears both road RAM buffers.
    pub fn reset(&mut self) {
        self.control = 0;
        self.roadram.fill(0);
        self.buffer.fill(0);
    }

    /// Swaps the active and display road RAM buffers (OutRun / X-Board control read).
    pub fn swap_buffer(&mut self) {
        if matches!(self.kind, RoadKind::OutRun | RoadKind::XBoard) {
            std::mem::swap(&mut self.roadram, &mut self.buffer);
        }
    }

    /// Writes the road control register (`0..3` OutRun, `0..7` X-Board).
    pub fn write_control(&mut self, data: u8) {
        self.control = data & if self.kind == RoadKind::OutRun { 3 } else { 7 };
    }

    /// Reads a 16-bit word from CPU-side road RAM.
    #[inline]
    #[must_use]
    pub fn read_ram(&self, word_offset: usize) -> u16 {
        self.roadram[word_offset & 0x7FF]
    }

    /// Writes a 16-bit word to CPU-side road RAM using byte-enable `mask`.
    #[inline]
    pub fn write_ram(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = word_offset & 0x7FF;
        self.roadram[idx] = (self.roadram[idx] & !mask) | (data & mask);
    }

    /// Draws either the road background (`foreground = false`) or foreground (`foreground = true`).
    pub fn draw(&self, width: usize, height: usize, foreground: bool, dst_pen: &mut [u16]) {
        match self.kind {
            RoadKind::HangOn | RoadKind::SpaceHarrier => {
                self.draw_hangon(width, height, foreground, dst_pen);
            }
            RoadKind::OutRun | RoadKind::XBoard => {
                self.draw_outrun(width, height, foreground, dst_pen);
            }
        }
    }

    fn draw_hangon(&self, width: usize, height: usize, foreground: bool, dst_pen: &mut [u16]) {
        let ram = &self.roadram;
        for y in 0..height.min(256) {
            let control = ram[y];
            let plycont = (control >> 10) & 3;
            if (plycont == 0 && foreground) || (plycont != 0 && !foreground) {
                continue;
            }
            let idx = usize::from(control & 0xFF);
            let hpos = ram[0x100 + idx];
            let color0 = ram[0x200 + idx];
            let color1 = ram[0x300 + idx];
            let src = &self.gfx[idx * 512..(idx + 1) * 512];

            let mut ctr9m = usize::from(hpos & 7);
            let mut ctr9n9p = usize::from((hpos >> 3) & 0xFF);
            let mut ff9j1 = ((hpos >> 11) & 1) != 0;
            let mut ff9j2 = true;
            let mut ss8j = 0u32;
            let row = y * width;

            for x in -24..(width as i32) {
                let ctr_ena = ctr9m == 7;
                if (ctr9n9p & 0xFF) == 0xFF {
                    ff9j1 = false;
                }
                if (control & 0x100) == 0 {
                    ff9j1 = true;
                }
                if self.kind == RoadKind::HangOn && (control & 0x200) == 0 {
                    ff9j2 = true;
                }

                let mut md = 3u16;
                if (self.kind != RoadKind::SpaceHarrier || (control & 0x200) == 0)
                    && (ctr9n9p & 0xC0) == 0xC0
                {
                    let bit_x = if (ss8j & 1) != 0 { ctr9m } else { ctr9m ^ 7 };
                    md = u16::from(src[((ctr9n9p & 0x3F) << 3) | bit_x]);
                }

                let select = ((ss8j >> 3) & 1) as u16;
                let color = if ff9j2 && md == 3 {
                    let c = (color0 >> if select != 0 { 0 } else { 8 }) & 0x3F;
                    c | self.colorbase2
                } else {
                    if (color1 & 0x80) != 0 && md == 3 {
                        md = 0;
                    }
                    let c = (color1 >> ((md << 1) | select)) & 1;
                    c | (select << 3) | (md << 1) | self.colorbase1
                };

                if x >= 0 {
                    dst_pen[row + x as usize] = color;
                }

                ctr9m = (ctr9m + 1) & 7;
                if ctr_ena {
                    ctr9n9p = if ff9j1 { ctr9n9p.wrapping_add(1) } else { ctr9n9p.wrapping_sub(1) };
                }
                ff9j2 = !(!ff9j1 && (ss8j & 0x80) != 0);
                ss8j = (ss8j << 1) | u32::from(ff9j1);
            }
        }
    }

    fn draw_outrun(&self, width: usize, height: usize, foreground: bool, dst_pen: &mut [u16]) {
        const PRIORITY_MAP: [[u8; 8]; 2] =
            [[0x80, 0x81, 0x81, 0x87, 0, 0, 0, 0x00], [0x81, 0x81, 0x81, 0x8F, 0, 0, 0, 0x80]];
        let ram = &self.buffer;
        let dummy_off = 256 * 2 * 512;

        for y in 0..height.min(256) {
            let data0 = ram[y];
            let data1 = ram[0x100 + y];
            let row = y * width;

            if !foreground {
                let solid = match self.control & 3 {
                    0 => ((data0 & 0x800) != 0).then_some(data0 & 0x7F),
                    1 => {
                        if (data0 & 0x800) != 0 {
                            Some(data0 & 0x7F)
                        } else if (data1 & 0x800) != 0 {
                            Some(data1 & 0x7F)
                        } else {
                            None
                        }
                    }
                    2 => {
                        if (data1 & 0x800) != 0 {
                            Some(data1 & 0x7F)
                        } else if (data0 & 0x800) != 0 {
                            Some(data0 & 0x7F)
                        } else {
                            None
                        }
                    }
                    _ => ((data1 & 0x800) != 0).then_some(data1 & 0x7F),
                };
                if let Some(c) = solid {
                    dst_pen[row..row + width].fill(c | self.colorbase3);
                }
                continue;
            }

            if (data0 & 0x800) != 0 && (data1 & 0x800) != 0 {
                continue;
            }

            let direct = (self.control & 4) != 0;
            let idx0 = if direct { y } else { usize::from(data0 & 0x1FF) };
            let idx1 = if direct { 0x100 + y } else { usize::from(data1 & 0x1FF) };
            let src0_off = if (data0 & 0x800) != 0 {
                dummy_off
            } else {
                usize::from((data0 >> 1) & 0xFF) * 512
            };
            let src1_off = if (data1 & 0x800) != 0 {
                dummy_off
            } else {
                (0x100 + usize::from((data1 >> 1) & 0xFF)) * 512
            };
            let src0 = &self.gfx[src0_off..src0_off + 512];
            let src1 = &self.gfx[src1_off..src1_off + 512];

            let mut hpos0 = (i32::from(ram[0x200 + idx0] & 0xFFF) - (0x5F8 + self.xoffs)) & 0xFFF;
            let mut hpos1 = (i32::from(ram[0x400 + idx1] & 0xFFF) - (0x5F8 + self.xoffs)) & 0xFFF;
            let color0 = ram[0x600 + idx0];
            let color1 = ram[0x600 + idx1];

            let mut ct = [0u16; 32];
            ct[0x00] = self.colorbase1 ^ (color0 & 1);
            ct[0x01] = self.colorbase1 ^ 0x02 ^ ((color0 >> 1) & 1);
            ct[0x02] = self.colorbase1 ^ 0x04 ^ ((color0 >> 2) & 1);
            let bg0 = (color0 >> 8) & 0xF;
            ct[0x03] = if (data0 & 0x200) != 0 { ct[0x00] } else { self.colorbase2 ^ bg0 };
            ct[0x07] = self.colorbase1 ^ 0x06 ^ ((color0 >> 3) & 1);

            ct[0x10] = self.colorbase1 ^ 0x08 ^ ((color1 >> 4) & 1);
            ct[0x11] = self.colorbase1 ^ 0x0A ^ ((color1 >> 5) & 1);
            ct[0x12] = self.colorbase1 ^ 0x0C ^ ((color1 >> 6) & 1);
            let bg1 = (color1 >> 8) & 0xF;
            ct[0x13] = if (data1 & 0x200) != 0 { ct[0x10] } else { self.colorbase2 ^ 0x10 ^ bg1 };
            ct[0x17] = self.colorbase1 ^ 0x0E ^ ((color1 >> 7) & 1);

            match self.control & 3 {
                0 => {
                    if (data0 & 0x800) != 0 {
                        continue;
                    }
                    for x in 0..width {
                        let p0 = if hpos0 < 0x200 { usize::from(src0[hpos0 as usize]) } else { 3 };
                        dst_pen[row + x] = ct[p0];
                        hpos0 = (hpos0 + 1) & 0xFFF;
                    }
                }
                1 | 2 => {
                    let pm = &PRIORITY_MAP[usize::from((self.control & 3) == 2)];
                    for x in 0..width {
                        let p0 = if hpos0 < 0x200 { usize::from(src0[hpos0 as usize]) } else { 3 };
                        let p1 = if hpos1 < 0x200 { usize::from(src1[hpos1 as usize]) } else { 3 };
                        dst_pen[row + x] =
                            if ((pm[p0] >> p1) & 1) != 0 { ct[0x10 + p1] } else { ct[p0] };
                        hpos0 = (hpos0 + 1) & 0xFFF;
                        hpos1 = (hpos1 + 1) & 0xFFF;
                    }
                }
                _ => {
                    if (data1 & 0x800) != 0 {
                        continue;
                    }
                    for x in 0..width {
                        let p1 = if hpos1 < 0x200 { usize::from(src1[hpos1 as usize]) } else { 3 };
                        dst_pen[row + x] = ct[0x10 + p1];
                        hpos1 = (hpos1 + 1) & 0xFFF;
                    }
                }
            }
        }
    }
}

fn decode_road_hangon(rom: &[u8]) -> Vec<u8> {
    let mut gfx = vec![3u8; 256 * 512];
    if rom.is_empty() {
        return gfx;
    }
    let len = rom.len();
    for y in 0..256usize {
        let base = (y * 0x40) % len;
        let dst = &mut gfx[y * 512..(y + 1) * 512];
        for (x, pixel) in dst.iter_mut().enumerate() {
            let b0 = rom[(base + (x >> 3)) % len];
            let b1 = rom[(base + (x >> 3) + 0x4000) % len];
            let sh = (!x) & 7;
            *pixel = ((b0 >> sh) & 1) | (((b1 >> sh) & 1) << 1);
        }
    }
    gfx
}

fn decode_road_outrun(rom: &[u8]) -> Vec<u8> {
    let mut gfx = vec![3u8; (256 * 2 + 1) * 512];
    if rom.is_empty() {
        return gfx;
    }
    let len = rom.len();
    for y in 0..(256 * 2) {
        let base = ((y & 0xFF) * 0x40 + (y >> 8) * 0x8000) % len;
        let dst = &mut gfx[y * 512..(y + 1) * 512];
        for (x, pixel) in dst.iter_mut().enumerate() {
            let b0 = rom[(base + (x >> 3)) % len];
            let b1 = rom[(base + (x >> 3) + 0x4000) % len];
            let sh = (!x) & 7;
            let mut v = ((b0 >> sh) & 1) | (((b1 >> sh) & 1) << 1);
            if (248..256).contains(&x) && v == 3 {
                v |= 4;
            }
            *pixel = v;
        }
    }
    gfx
}

impl Stateful for SegaRoad {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.roadram.state(io);
        self.buffer.state(io);
    }
}

// ---------------------------------------------------------------------------
// Y-Board Rotate / Affine Sampler (segaic16.cpp rotate_draw)
// ---------------------------------------------------------------------------

/// Y-Board `315-5306` rotation RAM and affine sprite framebuffer sampler.
#[derive(Clone, Debug)]
pub struct YBoardRotate {
    /// CPU-writable rotation parameter RAM (`1024` words).
    pub rotateram: [u16; 0x400],
    /// Display-side double-buffered rotation parameter RAM (`1024` words).
    pub buffer: [u16; 0x400],
    /// Base palette pen index added to sampled Y-Board sprite pixels.
    pub colorbase: u16,
}

impl YBoardRotate {
    /// Creates a zeroed Y-Board rotation unit with palette base `colorbase`.
    #[must_use]
    pub const fn new(colorbase: u16) -> Self {
        Self { rotateram: [0; 0x400], buffer: [0; 0x400], colorbase }
    }

    /// Clears both CPU and display rotation RAM buffers.
    pub fn reset(&mut self) {
        self.rotateram = [0; 0x400];
        self.buffer = [0; 0x400];
    }

    /// Swaps CPU-side and display-side rotation parameter buffers.
    pub fn swap_buffer(&mut self) {
        std::mem::swap(&mut self.rotateram, &mut self.buffer);
    }

    /// Samples the 512x512 Y-Board sprite bitmap onto the 320x224 display using affine parameters.
    pub fn draw(
        &self,
        width: usize,
        height: usize,
        src_512: &[u16],
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        let mut currx =
            ((u32::from(self.buffer[0x3F0]) << 16) | u32::from(self.buffer[0x3F1])) as i32;
        let mut curry =
            ((u32::from(self.buffer[0x3F2]) << 16) | u32::from(self.buffer[0x3F3])) as i32;
        let dyy = ((u32::from(self.buffer[0x3F4]) << 16) | u32::from(self.buffer[0x3F5])) as i32;
        let dxx = ((u32::from(self.buffer[0x3F6]) << 16) | u32::from(self.buffer[0x3F7])) as i32;
        let dxy = ((u32::from(self.buffer[0x3F8]) << 16) | u32::from(self.buffer[0x3F9])) as i32;
        let dyx = ((u32::from(self.buffer[0x3FA]) << 16) | u32::from(self.buffer[0x3FB])) as i32;

        currx = currx.wrapping_add(dxx.wrapping_mul(27));
        curry = curry.wrapping_add(dyx.wrapping_mul(27));

        for y in 0..height {
            let mut tx = currx;
            let mut ty = curry;
            let row = y * width;
            for x in 0..width {
                let sx = ((tx >> 14) & 0x1FF) as usize;
                let sy = ((ty >> 14) & 0x1FF) as usize;
                let pix = src_512[sy * 512 + sx];
                if pix != 0xFFFF {
                    dst_pen[row + x] =
                        (pix & 0x1FF) | ((pix >> 6) & 0x200) | ((pix >> 3) & 0xC00) | 0x1000;
                    dst_pri[row + x] = ((pix >> 8) as u8) | 1;
                } else {
                    dst_pen[row + x] = self.colorbase + sy as u16;
                    dst_pri[row + x] = 0xFF;
                }
                tx = tx.wrapping_add(dxx);
                ty = ty.wrapping_add(dyx);
            }
            currx = currx.wrapping_add(dxy);
            curry = curry.wrapping_add(dyy);
        }
    }
}

impl Stateful for YBoardRotate {
    fn state(&mut self, io: &mut StateIo) {
        self.rotateram.state(io);
        self.buffer.state(io);
    }
}
