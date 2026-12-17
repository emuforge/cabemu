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
    pow2_mask: usize,
    lut_normal: [u8; 32],
    lut_shadow: [u8; 32],
    lut_hilight: [u8; 32],
}

impl SegaPalette {
    /// Creates a zeroed Sega palette of `entries` 16-bit words (typically 2048, 4096, or 8192).
    #[must_use]
    pub fn new(entries: usize, mode: PaletteMode) -> Self {
        let (lut_normal, lut_shadow, lut_hilight) = build_resistor_tables();
        let pow2_mask = if entries.is_power_of_two() { entries - 1 } else { 0 };
        Self {
            raw: vec![0; entries],
            normal: vec![[0, 0, 0, 255]; entries],
            effect: vec![[0, 0, 0, 255]; entries],
            shadow: vec![[0, 0, 0, 255]; entries],
            hilight: vec![[0, 0, 0, 255]; entries],
            mode,
            pow2_mask,
            lut_normal,
            lut_shadow,
            lut_hilight,
        }
    }

    #[inline(always)]
    fn wrap_idx(&self, idx: usize) -> usize {
        if self.pow2_mask != 0 { idx & self.pow2_mask } else { idx % self.raw.len() }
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
        self.raw[self.wrap_idx(word_offset)]
    }

    /// Writes a 16-bit word (with byte-enable `mask`) and updates RGBA lookup entries.
    #[inline]
    pub fn write_word(&mut self, word_offset: usize, data: u16, mask: u16) {
        let idx = self.wrap_idx(word_offset);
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
        self.normal[self.wrap_idx(pen)]
    }

    /// Looks up a shadow/highlight effect RGBA color by pen index.
    #[inline]
    #[must_use]
    pub fn color_effect(&self, pen: usize) -> [u8; 4] {
        self.effect[self.wrap_idx(pen)]
    }

    /// Looks up a forced-shadow RGBA color by pen index.
    #[inline]
    #[must_use]
    pub fn color_shadow(&self, pen: usize) -> [u8; 4] {
        self.shadow[self.wrap_idx(pen)]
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
        self.draw_layer_mode(
            tiles_chunky,
            width,
            height,
            layer,
            TilePriMode::Single { filter: pri_filter, opaque, mark: pri_mark },
            dst_pen,
            dst_pri,
        );
    }

    /// Draws both low-priority (`pri == 0`, marked with `pri_mark_lo`) and high-priority
    /// (`pri == 1`, marked with `pri_mark_hi`) non-transparent pixels of `layer` in one pass.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer_dual_pri(
        &self,
        tiles_chunky: &[u8],
        width: usize,
        height: usize,
        layer: TileLayer,
        pri_mark_lo: u8,
        pri_mark_hi: u8,
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        self.draw_layer_mode(
            tiles_chunky,
            width,
            height,
            layer,
            TilePriMode::Dual { mark_lo: pri_mark_lo, mark_hi: pri_mark_hi },
            dst_pen,
            dst_pri,
        );
    }

    /// Draws the Background layer opaque (`pix == 0` gets priority `0x00`) while marking
    /// non-transparent pixels with `pri_mark_lo` (`pri == 0`) or `pri_mark_hi` (`pri == 1`)
    /// in a single pass.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_bg_opaque_and_pri(
        &self,
        tiles_chunky: &[u8],
        width: usize,
        height: usize,
        pri_mark_lo: u8,
        pri_mark_hi: u8,
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        self.draw_layer_mode(
            tiles_chunky,
            width,
            height,
            TileLayer::Background,
            TilePriMode::OpaqueDual { mark_lo: pri_mark_lo, mark_hi: pri_mark_hi },
            dst_pen,
            dst_pri,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_layer_mode(
        &self,
        tiles_chunky: &[u8],
        width: usize,
        height: usize,
        layer: TileLayer,
        mode: TilePriMode,
        dst_pen: &mut [u16],
        dst_pri: &mut [u8],
    ) {
        let num_tiles = tiles_chunky.len() / 64;
        if num_tiles == 0 || !self.display_enable {
            return;
        }

        if layer == TileLayer::Text {
            self.draw_text(tiles_chunky, num_tiles, width, height, mode, dst_pen, dst_pri);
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
                    mode,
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
                    mode,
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
        mode: TilePriMode,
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
        let kind = self.kind;
        let text_bank_base = usize::from(self.banks[0]) * self.bank_size;

        for sy in 0..height {
            let map_y = if flip { (height - 1 - sy) % 224 } else { sy % 224 };
            let tile_y = map_y >> 3;
            let py = map_y & 7;
            let row_base = sy * width;
            let dst_pen_row = &mut dst_pen[row_base..row_base + width];
            let dst_pri_row = &mut dst_pri[row_base..row_base + width];
            let text_row: &[u16; 64] =
                self.textram[tile_y * 64..tile_y * 64 + 64].try_into().unwrap();

            let mut sx = 0usize;
            while sx < width {
                let eff_x = if flip { width - 1 - sx } else { sx };
                let map_x = (eff_x + xscroll) & 0x1FF;
                let tile_x = map_x >> 3;
                let px = map_x & 7;
                let span = if flip { (px + 1).min(width - sx) } else { (8 - px).min(width - sx) };

                let data = text_row[tile_x];
                let (code, color, pri) = match kind {
                    TilemapType::HangOn | TilemapType::Sys16A => {
                        (usize::from(data & 0xFF), (data >> 8) & 0x07, ((data >> 11) & 1) as u8)
                    }
                    TilemapType::Sys16B => (
                        text_bank_base + usize::from(data & 0x1FF),
                        (data >> 9) & 0x07,
                        ((data >> 15) & 1) as u8,
                    ),
                    TilemapType::Sys16BAlt => (
                        text_bank_base + usize::from(data & 0xFF),
                        (data >> 8) & 0x07,
                        ((data >> 15) & 1) as u8,
                    ),
                };
                let pri_mark = match mode {
                    TilePriMode::Single { filter, mark, .. } => {
                        if let Some(want) = filter
                            && pri != want
                        {
                            sx += span;
                            continue;
                        }
                        mark
                    }
                    TilePriMode::Dual { mark_lo, mark_hi }
                    | TilePriMode::OpaqueDual { mark_lo, mark_hi } => {
                        if pri == 0 {
                            mark_lo
                        } else {
                            mark_hi
                        }
                    }
                };
                let tile_idx = if num_tiles_pow2 { code & tile_mask } else { code % num_tiles };
                let tile_off = tile_idx * 64 + py * 8;
                let tile_row: [u8; 8] = tiles_chunky[tile_off..tile_off + 8].try_into().unwrap();
                if u64::from_ne_bytes(tile_row) == 0 {
                    sx += span;
                    continue;
                }
                let pen_base = colorbase + (color << color_shift);
                let dst_p = &mut dst_pen_row[sx..sx + span];
                let dst_r = &mut dst_pri_row[sx..sx + span];

                if !flip {
                    for ((dp, dr), &pix) in
                        dst_p.iter_mut().zip(dst_r.iter_mut()).zip(&tile_row[px..px + span])
                    {
                        if pix != 0 {
                            *dp = pen_base + u16::from(pix);
                            *dr = pri_mark;
                        }
                    }
                } else {
                    for ((dp, dr), &pix) in dst_p
                        .iter_mut()
                        .zip(dst_r.iter_mut())
                        .zip(tile_row[px + 1 - span..=px].iter().rev())
                    {
                        if pix != 0 {
                            *dp = pen_base + u16::from(pix);
                            *dr = pri_mark;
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
        mode: TilePriMode,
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
                    mode,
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
                        mode,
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
        mode: TilePriMode,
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
                    mode,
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
                        mode,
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
        mode: TilePriMode,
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
        let kind = self.kind;
        let bank_size = self.bank_size;
        let bank_pow2 = bank_size.is_power_of_two();
        let bank_shift = bank_size.trailing_zeros();
        let bank_mask = bank_size.wrapping_sub(1);
        let max_bank = self.num_banks - 1;

        // Precompute the two horizontal page bases for this scanline (`vx >> 9` is 0 or 1).
        let raw_p0 = usize::from((pages >> (page_y * 4)) & 0x0F);
        let raw_p1 = usize::from((pages >> ((page_y | 1) * 4)) & 0x0F);
        let p0 = if num_pages_pow2 { raw_p0 & page_mask } else { raw_p0 % self.num_pages };
        let p1 = if num_pages_pow2 { raw_p1 & page_mask } else { raw_p1 % self.num_pages };
        let row0: &[u16; 64] =
            self.tileram[(p0 << 11) + ty_row..(p0 << 11) + ty_row + 64].try_into().unwrap();
        let row1: &[u16; 64] =
            self.tileram[(p1 << 11) + ty_row..(p1 << 11) + ty_row + 64].try_into().unwrap();

        let mut sx = sx_start;
        while sx < sx_end {
            let vx = if flip { (width - 1 - sx + xscroll) & 0x3FF } else { (sx + xscroll) & 0x3FF };
            let px = vx & 7;
            let span = if flip { (px + 1).min(sx_end - sx) } else { (8 - px).min(sx_end - sx) };

            let tile_row_ram = if (vx & 0x200) == 0 { row0 } else { row1 };
            let data = tile_row_ram[(vx & 0x1FF) >> 3];
            let (code, color, pri) = match kind {
                TilemapType::HangOn | TilemapType::Sys16A => (
                    usize::from(((data >> 1) & 0x1000) | (data & 0x0FFF)),
                    (data >> 5) & 0x7F,
                    ((data >> 12) & 1) as u8,
                ),
                TilemapType::Sys16B => {
                    let raw_code = usize::from(data & 0x1FFF);
                    let code = if bank_pow2 {
                        let bank_idx = (raw_code >> bank_shift).min(max_bank);
                        (usize::from(self.banks[bank_idx]) << bank_shift) | (raw_code & bank_mask)
                    } else {
                        let bank_idx = (raw_code / bank_size).min(max_bank);
                        usize::from(self.banks[bank_idx]) * bank_size + (raw_code % bank_size)
                    };
                    (code, (data >> 6) & 0x7F, ((data >> 15) & 1) as u8)
                }
                TilemapType::Sys16BAlt => {
                    let raw_code = usize::from(data & 0x1FFF);
                    let code = if bank_pow2 {
                        let bank_idx = (raw_code >> bank_shift).min(max_bank);
                        (usize::from(self.banks[bank_idx]) << bank_shift) | (raw_code & bank_mask)
                    } else {
                        let bank_idx = (raw_code / bank_size).min(max_bank);
                        usize::from(self.banks[bank_idx]) * bank_size + (raw_code % bank_size)
                    };
                    (code, (data >> 5) & 0x7F, ((data >> 15) & 1) as u8)
                }
            };

            let (opaque, opaque_dual, pri_mark) = match mode {
                TilePriMode::Single { filter, opaque, mark } => {
                    if let Some(want) = filter
                        && pri != want
                    {
                        sx += span;
                        continue;
                    }
                    (opaque, false, mark)
                }
                TilePriMode::Dual { mark_lo, mark_hi } => {
                    (false, false, if pri == 0 { mark_lo } else { mark_hi })
                }
                TilePriMode::OpaqueDual { mark_lo, mark_hi } => {
                    (true, true, if pri == 0 { mark_lo } else { mark_hi })
                }
            };

            let tile_idx = if num_tiles_pow2 { code & tile_mask } else { code % num_tiles };
            let tile_off = tile_idx * 64 + py_off;
            let tile_row: [u8; 8] = tiles_chunky[tile_off..tile_off + 8].try_into().unwrap();
            let row_zero = u64::from_ne_bytes(tile_row) == 0;
            if row_zero {
                if opaque {
                    let pen_base = colorbase + (color << color_shift);
                    dst_pen_row[sx..sx + span].fill(pen_base);
                    dst_pri_row[sx..sx + span].fill(if opaque_dual { 0 } else { pri_mark });
                }
                sx += span;
                continue;
            }

            let pen_base = colorbase + (color << color_shift);
            let dst_p = &mut dst_pen_row[sx..sx + span];
            let dst_r = &mut dst_pri_row[sx..sx + span];

            if !flip {
                let src = &tile_row[px..px + span];
                if opaque_dual {
                    for ((dp, dr), &pix) in dst_p.iter_mut().zip(dst_r.iter_mut()).zip(src) {
                        *dp = pen_base + u16::from(pix);
                        *dr = if pix != 0 { pri_mark } else { 0 };
                    }
                } else if opaque {
                    for (dp, &pix) in dst_p.iter_mut().zip(src) {
                        *dp = pen_base + u16::from(pix);
                    }
                    dst_r.fill(pri_mark);
                } else {
                    for ((dp, dr), &pix) in dst_p.iter_mut().zip(dst_r.iter_mut()).zip(src) {
                        if pix != 0 {
                            *dp = pen_base + u16::from(pix);
                            *dr = pri_mark;
                        }
                    }
                }
            } else {
                let src_rev = tile_row[px + 1 - span..=px].iter().rev();
                if opaque_dual {
                    for ((dp, dr), &pix) in dst_p.iter_mut().zip(dst_r.iter_mut()).zip(src_rev) {
                        *dp = pen_base + u16::from(pix);
                        *dr = if pix != 0 { pri_mark } else { 0 };
                    }
                } else if opaque {
                    for (dp, &pix) in dst_p.iter_mut().zip(src_rev) {
                        *dp = pen_base + u16::from(pix);
                    }
                    dst_r.fill(pri_mark);
                } else {
                    for ((dp, dr), &pix) in dst_p.iter_mut().zip(dst_r.iter_mut()).zip(src_rev) {
                        if pix != 0 {
                            *dp = pen_base + u16::from(pix);
                            *dr = pri_mark;
                        }
                    }
                }
            }
            sx += span;
        }
    }
}

#[derive(Clone, Copy)]
enum TilePriMode {
    Single { filter: Option<u8>, opaque: bool, mark: u8 },
    Dual { mark_lo: u8, mark_hi: u8 },
    OpaqueDual { mark_lo: u8, mark_hi: u8 },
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

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn draw_s16a_line<const REV: bool>(
    mut cur: u16,
    mut x: i32,
    xdelta: i32,
    colpri: u16,
    dst_row: &mut [u16],
    mut read_word: impl FnMut(u16) -> u16,
) -> u16 {
    let width = dst_row.len();
    let w_i32 = width as i32;
    let x_pos = xdelta > 0;
    for iter in 0..512 {
        if (x_pos && x >= w_i32) || (!x_pos && x < 0) {
            for _ in iter..512 {
                cur = if REV { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
                let pixels = read_word(cur);
                let last_pix = if REV { pixels >> 12 } else { pixels & 0xF };
                if last_pix == 15 {
                    break;
                }
            }
            break;
        }
        cur = if REV { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
        let pixels = read_word(cur);
        if pixels == 0 {
            x += 4 * xdelta;
            continue;
        }
        let shifts = if REV { [0u32, 4, 8, 12] } else { [12u32, 8, 4, 0] };
        let mut last_pix = 0u16;
        for shift in shifts {
            let pix = (pixels >> shift) & 0xF;
            last_pix = pix;
            if (x as u32) < (width as u32) && pix != 0 && pix != 15 {
                dst_row[x as usize] = colpri | pix;
            }
            x += xdelta;
        }
        if last_pix == 15 {
            break;
        }
    }
    cur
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
    if width == 0 || height == 0 {
        return;
    }
    let num_banks = (sprite_rom.len() / 0x10000).max(1);
    let count = spriteram.len() / 8;
    let h_i32 = height as i32;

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
        let (mut y_top, mut y_bot, xpos, xdelta) = if cfg.flip {
            (224 - bottom, 224 - top, 320 - xpos_raw + cfg.xorigin, -1i32)
        } else {
            (top, bottom, xpos_raw - cfg.xorigin, 1i32)
        };
        y_top -= cfg.yorigin;
        y_bot -= cfg.yorigin;
        if y_bot <= 0 || y_top >= h_i32 {
            continue;
        }

        let bank = usize::from(bank_mapped) % num_banks;
        let rom_word_base = bank * 0x8000;
        let bank_words: Option<&[[u8; 2]; 0x8000]> = sprite_rom
            .get(bank * 0x10000..(bank + 1) * 0x10000)
            .and_then(|s| s.as_chunks::<2>().0.try_into().ok());

        for y in y_top..y_bot {
            addr = addr.wrapping_add(pitch as u16);
            if y < 0 {
                continue;
            }
            if y >= h_i32 {
                break;
            }
            let row = (y as usize) * width;
            let dst_row = &mut dst[row..row + width];
            let cur = if (addr & 0x8000) == 0 {
                let start = addr.wrapping_sub(1);
                if let Some(bw) = bank_words {
                    draw_s16a_line::<false>(start, xpos, xdelta, colpri, dst_row, |c| {
                        u16::from_be_bytes(bw[usize::from(c & 0x7FFF)])
                    })
                } else {
                    draw_s16a_line::<false>(start, xpos, xdelta, colpri, dst_row, |c| {
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(c & 0x7FFF))
                    })
                }
            } else {
                let start = addr.wrapping_add(1);
                if let Some(bw) = bank_words {
                    draw_s16a_line::<true>(start, xpos, xdelta, colpri, dst_row, |c| {
                        u16::from_be_bytes(bw[usize::from(c & 0x7FFF)])
                    })
                } else {
                    draw_s16a_line::<true>(start, xpos, xdelta, colpri, dst_row, |c| {
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(c & 0x7FFF))
                    })
                }
            };
            spriteram[base + 7] = cur;
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn draw_s16b_line<const FLIP: bool>(
    mut cur: u16,
    mut x: i32,
    xdelta: i32,
    hzoom: i32,
    colpri: u16,
    dst_row: &mut [u16],
    mut read_word: impl FnMut(u16) -> u16,
) -> u16 {
    let width = dst_row.len();
    let w_i32 = width as i32;
    let x_pos = xdelta > 0;
    let shifts = if FLIP { [0u32, 4, 8, 12] } else { [12u32, 8, 4, 0] };

    if hzoom == 0 {
        for iter in 0..512 {
            if (x_pos && x >= w_i32) || (!x_pos && x < 0) {
                for _ in iter..512 {
                    cur = if FLIP { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
                    let pixels = read_word(cur);
                    let last_pix = if FLIP { pixels >> 12 } else { pixels & 0xF };
                    if last_pix == 15 {
                        break;
                    }
                }
                break;
            }
            cur = if FLIP { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
            let pixels = read_word(cur);
            if pixels == 0 {
                x += 4 * xdelta;
                continue;
            }
            let mut last_pix = 0u16;
            for shift in shifts {
                let pix = (pixels >> shift) & 0xF;
                last_pix = pix;
                if (x as u32) < (width as u32) && pix != 0 && pix != 15 {
                    dst_row[x as usize] = colpri | pix;
                }
                x += xdelta;
            }
            if last_pix == 15 {
                break;
            }
        }
        return cur;
    }

    let mut xacc = 4 * hzoom;
    for iter in 0..512 {
        if (x_pos && x >= w_i32) || (!x_pos && x < 0) {
            for _ in iter..512 {
                cur = if FLIP { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
                let pixels = read_word(cur);
                let last_pix = if FLIP { pixels >> 12 } else { pixels & 0xF };
                if last_pix == 15 {
                    break;
                }
            }
            break;
        }
        cur = if FLIP { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
        let pixels = read_word(cur);
        if pixels == 0 {
            let total = (xacc & 0x3F) + 4 * hzoom;
            x += xdelta * (4 - (total >> 6));
            xacc = total;
            continue;
        }
        let mut last_pix = 0u16;
        for shift in shifts {
            let pix = (pixels >> shift) & 0xF;
            last_pix = pix;
            xacc = (xacc & 0x3F) + hzoom;
            if xacc < 0x40 {
                if (x as u32) < (width as u32) && pix != 0 && pix != 15 {
                    dst_row[x as usize] = colpri | pix;
                }
                x += xdelta;
            }
        }
        if last_pix == 15 {
            break;
        }
    }
    cur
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
    if width == 0 || height == 0 {
        return;
    }
    let num_banks = (sprite_rom.len() / 0x20000).max(1);
    let count = spriteram.len() / 8;
    let h_i32 = height as i32;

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
        let bank_words: Option<&[[u8; 2]; 0x10000]> = sprite_rom
            .get(bank * 0x20000..(bank + 1) * 0x20000)
            .and_then(|s| s.as_chunks::<2>().0.try_into().ok());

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
            if y < 0 || y >= h_i32 {
                continue;
            }
            let row = (y as usize) * width;
            let dst_row = &mut dst[row..row + width];
            let cur = if !flip {
                let start = addr.wrapping_sub(1);
                if let Some(bw) = bank_words {
                    draw_s16b_line::<false>(start, xpos, xdelta, hzoom, colpri, dst_row, |c| {
                        u16::from_be_bytes(bw[usize::from(c)])
                    })
                } else {
                    draw_s16b_line::<false>(start, xpos, xdelta, hzoom, colpri, dst_row, |c| {
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(c))
                    })
                }
            } else {
                let start = addr.wrapping_add(1);
                if let Some(bw) = bank_words {
                    draw_s16b_line::<true>(start, xpos, xdelta, hzoom, colpri, dst_row, |c| {
                        u16::from_be_bytes(bw[usize::from(c)])
                    })
                } else {
                    draw_s16b_line::<true>(start, xpos, xdelta, hzoom, colpri, dst_row, |c| {
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(c))
                    })
                }
            };
            spriteram[base + 7] = cur;
        }
        spriteram[base + 5] = yzoom_acc;
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn draw_hangon_line<const REV: bool>(
    mut cur: u16,
    mut x: i32,
    hzoom: i32,
    colpri: u16,
    dst_row: &mut [u16],
    mut read_word: impl FnMut(u16) -> u16,
) -> u16 {
    let width = dst_row.len();
    let w_i32 = width as i32;
    let shifts = if REV { [0u32, 4, 8, 12] } else { [12u32, 8, 4, 0] };
    let mut xacc = 0i32;

    while x < w_i32 {
        cur = if REV { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
        let pixels = read_word(cur);
        if pixels == 0 {
            let total = (xacc & 0xFF) + 4 * hzoom;
            x += 4 - (total >> 8);
            xacc = total;
            continue;
        }
        if x + 4 <= 0 {
            let total = (xacc & 0xFF) + 4 * hzoom;
            x += 4 - (total >> 8);
            xacc = total;
            let last_pix = if REV { pixels >> 12 } else { pixels & 0xF };
            if last_pix == 15 {
                break;
            }
            continue;
        }
        let mut last_pix = 0u16;
        for shift in shifts {
            let pix = (pixels >> shift) & 0xF;
            last_pix = pix;
            xacc = (xacc & 0xFF) + hzoom;
            if xacc < 0x100 {
                if (x as u32) < (width as u32) && pix != 0 && pix != 15 {
                    dst_row[x as usize] = colpri | pix;
                }
                x += 1;
            }
        }
        if last_pix == 15 {
            break;
        }
    }
    cur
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
    if width == 0 || height == 0 {
        return;
    }
    let num_banks = (sprite_rom.len() / 0x10000).max(1);
    let count = spriteram.len() / 8;
    let h_i32 = height as i32;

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

        let y_start = top - cfg.yorigin;
        let y_end = bottom - cfg.yorigin;
        if top >= bottom || bank_mapped == 255 || y_end <= 0 || y_start >= h_i32 {
            continue;
        }
        let bank = usize::from(bank_mapped) % num_banks;
        let rom_word_base = bank * 0x8000;
        let bank_words: Option<&[[u8; 2]; 0x8000]> = sprite_rom
            .get(bank * 0x10000..(bank + 1) * 0x10000)
            .and_then(|s| s.as_chunks::<2>().0.try_into().ok());
        let mut zaddr = (vzoom & 0x38) << 5;
        let zmask = 1u8 << (vzoom & 7);

        for y in y_start..y_end {
            addr = addr.wrapping_add(pitch as u16);
            let zb = zoom_rom.get(zaddr).copied().unwrap_or(0);
            zaddr = zaddr.wrapping_add(1);
            if (zb & zmask) != 0 {
                addr = addr.wrapping_add(pitch as u16);
            }
            if y < 0 {
                continue;
            }
            if y >= h_i32 {
                break;
            }
            let row = (y as usize) * width;
            let dst_row = &mut dst[row..row + width];
            let cur = if (addr & 0x8000) == 0 {
                let start = addr.wrapping_sub(1);
                if let Some(bw) = bank_words {
                    draw_hangon_line::<false>(start, xpos, hzoom, colpri, dst_row, |c| {
                        u16::from_be_bytes(bw[usize::from(c & 0x7FFF)])
                    })
                } else {
                    draw_hangon_line::<false>(start, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(c & 0x7FFF))
                    })
                }
            } else {
                let start = addr.wrapping_add(1);
                if let Some(bw) = bank_words {
                    draw_hangon_line::<true>(start, xpos, hzoom, colpri, dst_row, |c| {
                        u16::from_be_bytes(bw[usize::from(c & 0x7FFF)])
                    })
                } else {
                    draw_hangon_line::<true>(start, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u16_be(sprite_rom, rom_word_base + usize::from(c & 0x7FFF))
                    })
                }
            };
            spriteram[base + 7] = cur;
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn draw_sharrier_line<const REV: bool>(
    mut cur: u16,
    mut x: i32,
    hzoom: i32,
    colpri: u16,
    dst_row: &mut [u16],
    mut read_dword: impl FnMut(u16) -> u32,
) -> u16 {
    let width = dst_row.len();
    let w_i32 = width as i32;
    let shifts =
        if REV { [0u32, 4, 8, 12, 16, 20, 24, 28] } else { [28u32, 24, 20, 16, 12, 8, 4, 0] };
    let mut xacc = 0i32;

    while x < w_i32 {
        cur = if REV { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
        let pixels = read_dword(cur);
        if pixels == 0 {
            let total = (xacc & 0xFF) + 8 * hzoom;
            x += 8 - (total >> 8);
            xacc = total;
            continue;
        }
        if x + 8 <= 0 {
            let total = (xacc & 0xFF) + 8 * hzoom;
            x += 8 - (total >> 8);
            xacc = total;
            let last_pix = if REV { pixels >> 28 } else { pixels & 0xF };
            if last_pix == 15 {
                break;
            }
            continue;
        }
        let mut last_pix = 0u16;
        for shift in shifts {
            let pix = ((pixels >> shift) & 0xF) as u16;
            last_pix = pix;
            xacc = (xacc & 0xFF) + hzoom;
            if xacc < 0x100 {
                if (x as u32) < (width as u32) && pix != 0 && pix != 15 {
                    dst_row[x as usize] = colpri | pix;
                }
                x += 1;
            }
        }
        if last_pix == 15 {
            break;
        }
    }
    cur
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
    if width == 0 || height == 0 {
        return;
    }
    let num_banks = (sprite_rom.len() / 0x20000).max(1);
    let count = spriteram.len() / 8;
    let h_i32 = height as i32;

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

        let y_start = top - cfg.yorigin;
        let y_end = bottom - cfg.yorigin;
        if top >= bottom || bank_mapped == 255 || y_end <= 0 || y_start >= h_i32 {
            continue;
        }
        let bank = usize::from(bank_mapped) % num_banks;
        let rom_dw_base = bank * 0x8000;
        let bank_dwords: Option<&[[u8; 4]; 0x8000]> = sprite_rom
            .get(bank * 0x20000..(bank + 1) * 0x20000)
            .and_then(|s| s.as_chunks::<4>().0.try_into().ok());
        let mut zaddr = (vzoom & 0x38) << 5;
        let zmask = 1u8 << (vzoom & 7);

        for y in y_start..y_end {
            addr = addr.wrapping_add(pitch as u16);
            let zb = zoom_rom.get(zaddr).copied().unwrap_or(0);
            zaddr = zaddr.wrapping_add(1);
            if (zb & zmask) != 0 {
                addr = addr.wrapping_add(pitch as u16);
            }
            if y < 0 {
                continue;
            }
            if y >= h_i32 {
                break;
            }
            let row = (y as usize) * width;
            let dst_row = &mut dst[row..row + width];
            let cur = if (addr & 0x8000) == 0 {
                let start = addr.wrapping_sub(1);
                if let Some(bd) = bank_dwords {
                    draw_sharrier_line::<false>(start, xpos, hzoom, colpri, dst_row, |c| {
                        u32::from_le_bytes(bd[usize::from(c & 0x7FFF)])
                    })
                } else {
                    draw_sharrier_line::<false>(start, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(c & 0x7FFF))
                    })
                }
            } else {
                let start = addr.wrapping_add(1);
                if let Some(bd) = bank_dwords {
                    draw_sharrier_line::<true>(start, xpos, hzoom, colpri, dst_row, |c| {
                        u32::from_le_bytes(bd[usize::from(c & 0x7FFF)])
                    })
                } else {
                    draw_sharrier_line::<true>(start, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(c & 0x7FFF))
                    })
                }
            };
            spriteram[base + 7] = cur;
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn draw_outrun_line<const FLIP: bool, const X_POS: bool>(
    mut cur: u16,
    mut x: i32,
    hzoom: i32,
    colpri: u16,
    dst_row: &mut [u16],
    mut read_dword: impl FnMut(u16) -> u32,
) -> u16 {
    let width = dst_row.len();
    let w_i32 = width as i32;
    let mut xacc = 0i32;

    while if X_POS { x < w_i32 } else { x >= 0 } {
        let pixels = read_dword(cur);
        cur = if FLIP { cur.wrapping_sub(1) } else { cur.wrapping_add(1) };
        if pixels == 0 {
            if xacc < 0x1000 {
                let steps = (0xFFF - xacc) / hzoom + 1;
                if X_POS {
                    x += steps;
                } else {
                    x -= steps;
                }
                xacc += steps * hzoom - 0x1000;
            } else {
                xacc -= 0x1000;
            }
            continue;
        }
        let last_data = if FLIP {
            (pixels & 0x0F00_0000) == 0x0F00_0000
        } else {
            (pixels & 0x0000_00F0) == 0x0000_00F0
        };
        let mut p = pixels;
        for _ in 0..8 {
            let pix = if FLIP {
                let v = (p & 0xF) as u16;
                p >>= 4;
                v
            } else {
                let v = (p >> 28) as u16;
                p <<= 4;
                v
            };
            if xacc < 0x200 {
                if xacc + hzoom >= 0x200 {
                    if pix != 0 && pix != 15 && (x as u32) < (width as u32) {
                        dst_row[x as usize] = colpri | pix;
                    }
                    if X_POS {
                        x += 1;
                    } else {
                        x -= 1;
                    }
                    xacc += hzoom - 0x200;
                } else {
                    let steps = (0x1FF - xacc) / hzoom + 1;
                    if pix != 0 && pix != 15 {
                        let val = colpri | pix;
                        let (lo, hi) = if X_POS {
                            (x.max(0), (x + steps - 1).min(w_i32 - 1))
                        } else {
                            ((x - steps + 1).max(0), x.min(w_i32 - 1))
                        };
                        if lo <= hi {
                            dst_row[lo as usize..=hi as usize].fill(val);
                        }
                    }
                    if X_POS {
                        x += steps;
                    } else {
                        x -= steps;
                    }
                    xacc += steps * hzoom - 0x200;
                }
            } else {
                xacc -= 0x200;
            }
        }
        if last_data {
            break;
        }
    }
    cur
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
    if width == 0 || height == 0 {
        return;
    }
    let num_banks = (sprite_rom.len() / 0x40000).max(1);
    let count = buffer.len() / 8;
    let h_i32 = height as i32;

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
        let x_pos = (d4 & 0x2000) != 0;
        let hzoom = i32::from(d4 & 0x7FF).max(0x40);
        let spr_h = if is_xboard { i32::from(d5 & 0xFFF) + 1 } else { i32::from(d5 >> 8) + 1 };
        let col = if is_xboard { d6 & 0xFF } else { d5 & 0x7F };
        let colpri = (col << 4) | (((d3 >> 12) & 7) << 12);

        if xpos < 0x80 && !x_pos {
            xpos += 0x200;
        }
        xpos -= cfg.xorigin;

        buffer[base + 7] = addr;
        if hide {
            continue;
        }

        let (mut y, yend, skip) = if ydelta > 0 {
            if top >= h_i32 || top + spr_h <= 0 {
                continue;
            }
            let s = (-top).max(0);
            (top + s, (top + spr_h).min(h_i32), s)
        } else {
            if top < 0 || top - spr_h + 1 >= h_i32 {
                continue;
            }
            let s = (top - (h_i32 - 1)).max(0);
            (top - s, (top - spr_h).max(-1), s)
        };

        let mut yacc = 0i32;
        if skip > 0 {
            let total = skip * vzoom;
            addr = addr.wrapping_add((i32::from(pitch) * (total >> 9)) as u16);
            yacc = total & 0x1FF;
        }

        let rom_dw_base = bank * 0x10000;
        let bank_dwords: Option<&[[u8; 4]; 0x10000]> = sprite_rom
            .get(bank * 0x40000..(bank + 1) * 0x40000)
            .and_then(|s| s.as_chunks::<4>().0.try_into().ok());

        while y != yend {
            let row = (y as usize) * width;
            let dst_row = &mut dst[row..row + width];
            let cur = match (flip, x_pos, bank_dwords) {
                (false, true, Some(bd)) => {
                    draw_outrun_line::<false, true>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        u32::from_le_bytes(bd[usize::from(c)])
                    })
                }
                (false, false, Some(bd)) => {
                    draw_outrun_line::<false, false>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        u32::from_le_bytes(bd[usize::from(c)])
                    })
                }
                (true, true, Some(bd)) => {
                    draw_outrun_line::<true, true>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        u32::from_le_bytes(bd[usize::from(c)])
                    })
                }
                (true, false, Some(bd)) => {
                    draw_outrun_line::<true, false>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        u32::from_le_bytes(bd[usize::from(c)])
                    })
                }
                (false, true, None) => {
                    draw_outrun_line::<false, true>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(c))
                    })
                }
                (false, false, None) => {
                    draw_outrun_line::<false, false>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(c))
                    })
                }
                (true, true, None) => {
                    draw_outrun_line::<true, true>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(c))
                    })
                }
                (true, false, None) => {
                    draw_outrun_line::<true, false>(addr, xpos, hzoom, colpri, dst_row, |c| {
                        read_rom_u32_le(sprite_rom, rom_dw_base + usize::from(c))
                    })
                }
            };
            buffer[base + 7] = cur;

            yacc += vzoom;
            addr = addr.wrapping_add((i32::from(pitch) * (yacc >> 9)) as u16);
            yacc &= 0x1FF;
            y += ydelta;
        }
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn draw_yboard_line<const FLIP: bool, const X_POS: bool>(
    mut offs: u16,
    mut x: i32,
    minx: i32,
    maxx: i32,
    zoom: i32,
    pix_lut: &[u16; 16],
    dst_row: &mut [u16; 512],
    mut read_qword: impl FnMut(u16) -> u64,
) {
    let mut xacc = 0i32;
    let zero_trans = pix_lut[0] == 0xFFFF;

    while if X_POS { x <= maxx } else { x >= minx } {
        offs = if FLIP { offs.wrapping_sub(1) } else { offs.wrapping_add(1) };
        let pixels = read_qword(offs);
        if pixels == 0 && zero_trans {
            if xacc < 0x2000 {
                let steps = (0x1FFF - xacc) / zoom + 1;
                if X_POS {
                    x += steps;
                } else {
                    x -= steps;
                }
                xacc += steps * zoom - 0x2000;
            } else {
                xacc -= 0x2000;
            }
            continue;
        }
        let last_pix = if FLIP { (pixels >> 60) as usize } else { (pixels & 0xF) as usize };
        let mut p = pixels;
        for _ in 0..16 {
            let pix = if FLIP {
                let v = (p & 0xF) as usize;
                p >>= 4;
                v
            } else {
                let v = (p >> 60) as usize;
                p <<= 4;
                v
            };
            let val = pix_lut[pix];
            if xacc < 0x200 {
                if xacc + zoom >= 0x200 {
                    if val != 0xFFFF && x >= minx && x <= maxx {
                        dst_row[x as usize] = val;
                    }
                    if X_POS {
                        x += 1;
                    } else {
                        x -= 1;
                    }
                    xacc += zoom - 0x200;
                } else {
                    let steps = (0x1FF - xacc) / zoom + 1;
                    if val != 0xFFFF {
                        let (lo, hi) = if X_POS {
                            (x.max(minx), (x + steps - 1).min(maxx))
                        } else {
                            ((x - steps + 1).max(minx), x.min(maxx))
                        };
                        if lo <= hi {
                            dst_row[lo as usize..=hi as usize].fill(val);
                        }
                    }
                    if X_POS {
                        x += steps;
                    } else {
                        x -= steps;
                    }
                    xacc += steps * zoom - 0x200;
                }
            } else {
                xacc -= 0x200;
            }
        }
        if last_pix == 0x0F {
            break;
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
        let x_pos = (d5 & 0x1000) != 0;
        let zoom = i32::from(d5 & 0x7FF).max(1);
        let colpri = (d6 << 1) & 0xFE00;
        let pitch = (d6 & 0xFF) as u8 as i8;

        let (mut y, yend, skip) = if ydelta > 0 {
            if top >= 512 || top + height <= 0 {
                continue;
            }
            let s = (-top).max(0);
            (top + s, (top + height).min(512), s)
        } else {
            if top < 0 || top - height + 1 >= 512 {
                continue;
            }
            let s = (top - 511).max(0);
            (top - s, (top - height).max(-1), s)
        };

        let mut pix_lut = [0xFFFFu16; 16];
        for (p, entry) in pix_lut.iter_mut().enumerate() {
            let ind = spriteram.get(ind_base + p).copied().unwrap_or(0x1FF);
            if ind < 0x1FE {
                *entry = colpri | ind;
            }
        }

        let mut yacc = 0i32;
        if skip > 0 {
            let total = skip * zoom;
            addr = addr.wrapping_add((i32::from(pitch) * (total >> 9)) as u16);
            yacc = total & 0x1FF;
        }

        let rom_qw_base = bank * 0x10000;
        let bank_qwords: Option<&[[u8; 8]; 0x10000]> = sprite_rom
            .get(bank * 0x80000..(bank + 1) * 0x80000)
            .and_then(|s| s.as_chunks::<8>().0.try_into().ok());

        while y != yend {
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
                let dst_row: &mut [u16; 512] = (&mut dst_512[row..row + 512]).try_into().unwrap();
                let start = if !flip { addr.wrapping_sub(1) } else { addr.wrapping_add(1) };

                match (flip, x_pos, bank_qwords) {
                    (false, true, Some(bq)) => {
                        draw_yboard_line::<false, true>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| u64::from_be_bytes(bq[usize::from(o)]),
                        );
                    }
                    (false, false, Some(bq)) => {
                        draw_yboard_line::<false, false>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| u64::from_be_bytes(bq[usize::from(o)]),
                        );
                    }
                    (true, true, Some(bq)) => {
                        draw_yboard_line::<true, true>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| u64::from_be_bytes(bq[usize::from(o)]),
                        );
                    }
                    (true, false, Some(bq)) => {
                        draw_yboard_line::<true, false>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| u64::from_be_bytes(bq[usize::from(o)]),
                        );
                    }
                    (false, true, None) => {
                        draw_yboard_line::<false, true>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                        );
                    }
                    (false, false, None) => {
                        draw_yboard_line::<false, false>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                        );
                    }
                    (true, true, None) => {
                        draw_yboard_line::<true, true>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                        );
                    }
                    (true, false, None) => {
                        draw_yboard_line::<true, false>(
                            start,
                            xpos,
                            minx,
                            maxx,
                            zoom,
                            &pix_lut,
                            dst_row,
                            |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                        );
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
        let is_hangon = self.kind == RoadKind::HangOn;
        let is_sharrier = self.kind == RoadKind::SpaceHarrier;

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
            let src: &[u8; 512] = self.gfx[idx * 512..(idx + 1) * 512].try_into().unwrap();

            let force_ff9j1 = (control & 0x100) == 0;
            let force_ff9j2 = is_hangon && (control & 0x200) == 0;
            let sample_src = !is_sharrier || (control & 0x200) == 0;

            let mut lut = [0u16; 16];
            let c1_hi = (color1 & 0x80) != 0;
            for sel in 0..2u16 {
                for md_raw in 0..4u16 {
                    let md_eff = if c1_hi && md_raw == 3 { 0 } else { md_raw };
                    let c = (color1 >> ((md_eff << 1) | sel)) & 1;
                    let fg = c | (sel << 3) | (md_eff << 1) | self.colorbase1;
                    lut[((sel << 2) | md_raw) as usize] = fg;
                    lut[(8 | (sel << 2) | md_raw) as usize] = if md_raw == 3 {
                        let c0 = (color0 >> if sel != 0 { 0 } else { 8 }) & 0x3F;
                        c0 | self.colorbase2
                    } else {
                        fg
                    };
                }
            }

            let mut ctr9m = usize::from(hpos & 7);
            let mut ctr9n9p = ((hpos >> 3) & 0xFF) as u8;
            let mut ff9j1 = ((hpos >> 11) & 1) != 0;
            let mut ff9j2 = true;
            let mut ss8j = 0u32;

            // 24-pixel horizontal warmup (-24..0) before visible screen edge.
            for _ in 0..24 {
                let ctr_ena = ctr9m == 7;
                ff9j1 = (ff9j1 & (ctr9n9p != 0xFF)) | force_ff9j1;
                ctr9m = (ctr9m + 1) & 7;
                if ctr_ena {
                    ctr9n9p = if ff9j1 { ctr9n9p.wrapping_add(1) } else { ctr9n9p.wrapping_sub(1) };
                }
                ff9j2 = !(!ff9j1 && (ss8j & 0x80) != 0);
                ss8j = (ss8j << 1) | u32::from(ff9j1);
            }

            let row = y * width;
            let dst_row = &mut dst_pen[row..row + width];
            if sample_src {
                for dst in dst_row.iter_mut() {
                    let ctr_ena = ctr9m == 7;
                    ff9j1 = (ff9j1 & (ctr9n9p != 0xFF)) | force_ff9j1;
                    let eff_ff9j2 = ff9j2 | force_ff9j2;

                    let md = if ctr9n9p >= 0xC0 {
                        let bit_x = if (ss8j & 1) != 0 { ctr9m } else { ctr9m ^ 7 };
                        usize::from(src[(usize::from(ctr9n9p & 0x3F) << 3) | bit_x]) & 3
                    } else {
                        3
                    };
                    let select = ((ss8j >> 3) & 1) as usize;
                    *dst = lut[(usize::from(eff_ff9j2) << 3) | (select << 2) | md];

                    ctr9m = (ctr9m + 1) & 7;
                    if ctr_ena {
                        ctr9n9p =
                            if ff9j1 { ctr9n9p.wrapping_add(1) } else { ctr9n9p.wrapping_sub(1) };
                    }
                    ff9j2 = !(!ff9j1 && (ss8j & 0x80) != 0);
                    ss8j = (ss8j << 1) | u32::from(ff9j1);
                }
            } else {
                for dst in dst_row.iter_mut() {
                    let ctr_ena = ctr9m == 7;
                    ff9j1 = (ff9j1 & (ctr9n9p != 0xFF)) | force_ff9j1;
                    let eff_ff9j2 = ff9j2 | force_ff9j2;
                    let select = ((ss8j >> 3) & 1) as usize;
                    *dst = lut[(usize::from(eff_ff9j2) << 3) | (select << 2) | 3];

                    ctr9m = (ctr9m + 1) & 7;
                    if ctr_ena {
                        ctr9n9p =
                            if ff9j1 { ctr9n9p.wrapping_add(1) } else { ctr9n9p.wrapping_sub(1) };
                    }
                    ff9j2 = !(!ff9j1 && (ss8j & 0x80) != 0);
                    ss8j = (ss8j << 1) | u32::from(ff9j1);
                }
            }
        }
    }

    fn draw_outrun(&self, width: usize, height: usize, foreground: bool, dst_pen: &mut [u16]) {
        const PRIORITY_MAP: [[u8; 8]; 2] =
            [[0x80, 0x81, 0x81, 0x87, 0, 0, 0, 0x00], [0x81, 0x81, 0x81, 0x8F, 0, 0, 0, 0x80]];
        let ram = &self.buffer;
        let dummy_off = 256 * 2 * 512;
        let mode = self.control & 3;
        let direct = (self.control & 4) != 0;

        for y in 0..height.min(256) {
            let data0 = ram[y];
            let data1 = ram[0x100 + y];
            let row = y * width;

            if !foreground {
                let solid = match mode {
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

            let road0_off = (data0 & 0x800) != 0;
            let road1_off = (data1 & 0x800) != 0;
            if road0_off && road1_off {
                continue;
            }
            if mode == 0 && road0_off {
                continue;
            }
            if mode == 3 && road1_off {
                continue;
            }

            let idx0 = if direct { y } else { usize::from(data0 & 0x1FF) };
            let idx1 = if direct { 0x100 + y } else { usize::from(data1 & 0x1FF) };
            let src0_off =
                if road0_off { dummy_off } else { usize::from((data0 >> 1) & 0xFF) * 512 };
            let src1_off = if road1_off {
                dummy_off
            } else {
                (0x100 + usize::from((data1 >> 1) & 0xFF)) * 512
            };
            let src0: &[u8; 512] = self.gfx[src0_off..src0_off + 512].try_into().unwrap();
            let src1: &[u8; 512] = self.gfx[src1_off..src1_off + 512].try_into().unwrap();

            let mut h0 =
                ((i32::from(ram[0x200 + idx0] & 0xFFF) - (0x5F8 + self.xoffs)) & 0xFFF) as usize;
            let mut h1 =
                ((i32::from(ram[0x400 + idx1] & 0xFFF) - (0x5F8 + self.xoffs)) & 0xFFF) as usize;
            let color0 = ram[0x600 + idx0];
            let color1 = ram[0x600 + idx1];

            let mut ct0 = [0u16; 8];
            ct0[0] = self.colorbase1 ^ (color0 & 1);
            ct0[1] = self.colorbase1 ^ 0x02 ^ ((color0 >> 1) & 1);
            ct0[2] = self.colorbase1 ^ 0x04 ^ ((color0 >> 2) & 1);
            let bg0 = (color0 >> 8) & 0xF;
            ct0[3] = if (data0 & 0x200) != 0 { ct0[0] } else { self.colorbase2 ^ bg0 };
            ct0[7] = self.colorbase1 ^ 0x06 ^ ((color0 >> 3) & 1);

            let mut ct1 = [0u16; 8];
            ct1[0] = self.colorbase1 ^ 0x08 ^ ((color1 >> 4) & 1);
            ct1[1] = self.colorbase1 ^ 0x0A ^ ((color1 >> 5) & 1);
            ct1[2] = self.colorbase1 ^ 0x0C ^ ((color1 >> 6) & 1);
            let bg1 = (color1 >> 8) & 0xF;
            ct1[3] = if (data1 & 0x200) != 0 { ct1[0] } else { self.colorbase2 ^ 0x10 ^ bg1 };
            ct1[7] = self.colorbase1 ^ 0x0E ^ ((color1 >> 7) & 1);

            let dst_row = &mut dst_pen[row..row + width];
            match mode {
                0 => {
                    let mut x = 0usize;
                    while x < width {
                        let rem = width - x;
                        if h0 < 0x200 {
                            let span = (0x200 - h0).min(rem);
                            for (d, &p0) in
                                dst_row[x..x + span].iter_mut().zip(&src0[h0..h0 + span])
                            {
                                *d = ct0[usize::from(p0 & 7)];
                            }
                            x += span;
                            h0 = (h0 + span) & 0xFFF;
                        } else {
                            let span = (0x1000 - h0).min(rem);
                            dst_row[x..x + span].fill(ct0[3]);
                            x += span;
                            h0 = (h0 + span) & 0xFFF;
                        }
                    }
                }
                1 | 2 => {
                    let pm = &PRIORITY_MAP[usize::from(mode == 2)];
                    let mut c0_for_p1_3 = [0u16; 8];
                    let mut c1_for_p0_3 = [0u16; 8];
                    for p in 0..8 {
                        c0_for_p1_3[p] = if ((pm[p] >> 3) & 1) != 0 { ct1[3] } else { ct0[p] };
                        c1_for_p0_3[p] = if ((pm[3] >> p) & 1) != 0 { ct1[p] } else { ct0[3] };
                    }
                    let c33 = c1_for_p0_3[3];

                    let mut x = 0usize;
                    while x < width {
                        let rem = width - x;
                        let in0 = !road0_off && h0 < 0x200;
                        let in1 = !road1_off && h1 < 0x200;
                        let len0 = if road0_off {
                            rem
                        } else if h0 < 0x200 {
                            (0x200 - h0).min(rem)
                        } else {
                            (0x1000 - h0).min(rem)
                        };
                        let len1 = if road1_off {
                            rem
                        } else if h1 < 0x200 {
                            (0x200 - h1).min(rem)
                        } else {
                            (0x1000 - h1).min(rem)
                        };
                        let span = len0.min(len1);
                        let dst_span = &mut dst_row[x..x + span];

                        match (in0, in1) {
                            (false, false) => dst_span.fill(c33),
                            (true, false) => {
                                for (d, &p0) in dst_span.iter_mut().zip(&src0[h0..h0 + span]) {
                                    *d = c0_for_p1_3[usize::from(p0 & 7)];
                                }
                            }
                            (false, true) => {
                                for (d, &p1) in dst_span.iter_mut().zip(&src1[h1..h1 + span]) {
                                    *d = c1_for_p0_3[usize::from(p1 & 7)];
                                }
                            }
                            (true, true) => {
                                for ((d, &p0), &p1) in dst_span
                                    .iter_mut()
                                    .zip(&src0[h0..h0 + span])
                                    .zip(&src1[h1..h1 + span])
                                {
                                    let i0 = usize::from(p0 & 7);
                                    let i1 = usize::from(p1 & 7);
                                    *d = if ((pm[i0] >> i1) & 1) != 0 { ct1[i1] } else { ct0[i0] };
                                }
                            }
                        }

                        x += span;
                        h0 = (h0 + span) & 0xFFF;
                        h1 = (h1 + span) & 0xFFF;
                    }
                }
                _ => {
                    let mut x = 0usize;
                    while x < width {
                        let rem = width - x;
                        if h1 < 0x200 {
                            let span = (0x200 - h1).min(rem);
                            for (d, &p1) in
                                dst_row[x..x + span].iter_mut().zip(&src1[h1..h1 + span])
                            {
                                *d = ct1[usize::from(p1 & 7)];
                            }
                            x += span;
                            h1 = (h1 + span) & 0xFFF;
                        } else {
                            let span = (0x1000 - h1).min(rem);
                            dst_row[x..x + span].fill(ct1[3]);
                            x += span;
                            h1 = (h1 + span) & 0xFFF;
                        }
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
        if src_512.len() < 512 * 512 {
            return;
        }
        let src: &[u16; 512 * 512] = src_512[..512 * 512].try_into().unwrap();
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
        let colorbase = self.colorbase;

        for y in 0..height {
            let mut tx = currx;
            let mut ty = curry;
            let row = y * width;
            let dst_pen_row = &mut dst_pen[row..row + width];
            let dst_pri_row = &mut dst_pri[row..row + width];
            for (dp, dr) in dst_pen_row.iter_mut().zip(dst_pri_row.iter_mut()) {
                let sx = ((tx >> 14) & 0x1FF) as usize;
                let sy = ((ty >> 14) & 0x1FF) as usize;
                let pix = src[(sy << 9) | sx];
                if pix != 0xFFFF {
                    *dp = (pix & 0x1FF) | ((pix >> 6) & 0x200) | ((pix >> 3) & 0xC00) | 0x1000;
                    *dr = ((pix >> 8) as u8) | 1;
                } else {
                    *dp = colorbase + sy as u16;
                    *dr = 0xFF;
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
