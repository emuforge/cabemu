//! Capcom CPS-2 2D video hardware and scanline renderer (384x224 @ 59.6374 Hz).
//!
//! Hardware register behavior, 2 MiB GFX bank unshuffling, 12-bit RGB + 4-bit
//! brightness palette copy, SCROLL1/2/3 tilemaps with SCROLL2 rowscroll,
//! double-buffered banked CPS-2 OBJ sprite RAM, and 8-level tilemap/sprite
//! priority interleaving are derived from audited MAME `mame0289`
//! (`src/mame/capcom/cps2.cpp` and `src/mame/capcom/cps1_v.cpp`, BSD-3-Clause,
//! copyright Paul Leaman).

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

use crate::cps1::video::{
    GFXRAM_WORDS, PALETTE_ENTRIES, SCREEN_HEIGHT, SCREEN_WIDTH, cps_a, decode_cps1_color,
};

/// Visible horizontal window left offset in the 512-pixel CPS scanline.
const VIS_X0: i32 = 64;
/// Visible vertical window top offset in the 262-line CPS frame.
const VIS_Y0: i32 = 16;

/// Size of each CPS-2 OBJ RAM bank in 16-bit words (`0x2000` bytes = 4096 words).
pub const CPS2_OBJ_WORDS: usize = 0x2000 / 2;

/// Fixed CPS-B-21 default register word offsets used by all CPS-2 games (`CPS_B_21_DEF`).
pub mod cps_b {
    /// 16x16 hardware multiplier factor 1 (`0x00`).
    pub const MULT_FACTOR1: usize = 0;
    /// 16x16 hardware multiplier factor 2 (`0x02`).
    pub const MULT_FACTOR2: usize = 1;
    /// 32-bit hardware multiplier low word (`0x04`).
    pub const MULT_RESULT_LO: usize = 0x04 / 2;
    /// 32-bit hardware multiplier high word (`0x06`).
    pub const MULT_RESULT_HI: usize = 0x06 / 2;
    /// Raster counter #3 horizontal X offset (`0x0E`).
    pub const RASTER_HPOS: usize = 0x0E / 2;
    /// Raster counter #1 scanline reload/read (`0x10`).
    pub const RASTER_LINE1: usize = 0x10 / 2;
    /// Raster counter #2 scanline reload/read (`0x12`).
    pub const RASTER_LINE2: usize = 0x12 / 2;
    /// Layer order & enable control (`0x26`).
    pub const LAYER_CONTROL: usize = 0x26 / 2;
    /// Palette page copy control (`0x30`).
    pub const PALETTE_CONTROL: usize = 0x30 / 2;
}

/// CPS-2 OBJ output register word indices (`0x400000..=0x40000B`, 6 words).
pub mod cps2_obj {
    /// Object RAM base selector (`0x00`).
    pub const BASE: usize = 0;
    /// Unknown control (`0x02`, typically `0x807D` or `0x808E`).
    pub const UNK1: usize = 1;
    /// Sprite-to-tilemap priority control (`0x04`, 4 nibbles for layers 0..3).
    pub const PRI: usize = 0x04 / 2;
    /// Unknown control (`0x06`).
    pub const UNK2: usize = 0x06 / 2;
    /// Global sprite X offset (`0x08`, typically `0x0040`).
    pub const XOFFS: usize = 0x08 / 2;
    /// Global sprite Y offset (`0x0A`, typically `0x0010`).
    pub const YOFFS: usize = 0x0A / 2;
}

/// Unshuffles a single 2 MiB CPS-2 GFX ROM bank in-place (8-byte units).
fn unshuffle_chunks(buf: &mut [[u8; 8]]) {
    let len = buf.len();
    if len <= 2 {
        return;
    }
    let half = len / 2;
    let (left, right) = buf.split_at_mut(half);
    unshuffle_chunks(left);
    unshuffle_chunks(right);

    let quarter = half / 2;
    for i in 0..quarter {
        std::mem::swap(&mut left[quarter + i], &mut right[i]);
    }
}

/// Applies the CPS-2 2 MiB bank unshuffle across an assembled 64-bit GFX ROM buffer.
pub fn cps2_gfx_decode(gfx: &mut [u8]) {
    const BANK_SIZE: usize = 0x20_0000;
    let mut offset = 0;
    while offset + BANK_SIZE <= gfx.len() {
        let bank = &mut gfx[offset..offset + BANK_SIZE];
        let (chunks, _) = bank.as_chunks_mut::<8>();
        unshuffle_chunks(chunks);
        offset += BANK_SIZE;
    }
    // Handle smaller synthetic/test GFX buffers whose length is a power-of-two multiple of 32.
    if offset == 0 && gfx.len() >= 32 && (gfx.len() / 8).is_power_of_two() {
        let (chunks, _) = gfx.as_chunks_mut::<8>();
        unshuffle_chunks(chunks);
    }
}

/// Reorders `gigaman2` bootleg GFX ROM words into standard CPS-2 order prior to unshuffling.
pub fn gigaman2_gfx_reorder(gfx: &mut [u8]) {
    let word_count = gfx.len() / 2;
    if word_count == 0 {
        return;
    }
    let src = gfx.to_vec();
    for i in 0..word_count {
        let src_word = ((i & !7) >> 2) | ((i & 4) << 18) | ((i & 2) >> 1) | ((i & 1) << 21);
        let s = src_word * 2;
        if s + 1 < src.len() {
            gfx[i * 2] = src[s];
            gfx[i * 2 + 1] = src[s + 1];
        }
    }
}

/// CPS-2 video hardware state and scanline-capable renderer.
#[derive(Clone, Debug)]
pub struct Cps2Video {
    /// 192 KiB GFX RAM (`0x900000..=0x92FFFF`, 98,304 words).
    pub gfxram: Vec<u16>,
    /// CPS-A registers (`0x800100..=0x80013F` / `0x804100..=0x80413F`, 32 words).
    pub cps_a_regs: [u16; 32],
    /// CPS-B registers (`0x800140..=0x80017F` / `0x804140..=0x80417F`, 32 words).
    pub cps_b_regs: [u16; 32],
    /// Two 8 KiB CPS-2 OBJ RAM banks (`0x700000..=0x701FFF` and `0x708000..=0x709FFF`).
    pub objram: [Vec<u16>; 2],
    /// Currently selected OBJ RAM bank (`0` or `1`, written via `0x8040E0` bit 0).
    pub objram_bank: u8,
    /// CPS-2 OBJ output registers (`0x400000..=0x40000B`, 6 words).
    pub output_regs: [u16; 6],
    /// VBlank-latched 8 KiB CPS-2 OBJ sprite buffer (4096 words).
    pub buffered_obj: Vec<u16>,
    /// VBlank-latched sprite priority control word (`output_regs[CPS2_OBJ_PRI]`).
    pub pri_ctrl: u16,
    /// Dedicated palette RAM (`0xC00` = 3072 RGBA8888 entries).
    pub palette: Vec<[u8; 4]>,
    /// Raw palette words saved in savestates for deterministic rebuild.
    pub palette_raw: Vec<u16>,
    /// Per-pixel tilemap priority bitmap (`384 * 224` bytes; bits 0..2 = layers `l0..l2`, `31` = sprite drawn).
    prio_buf: Vec<u8>,
    /// Per-scanline computed sprite priority masks (`primasks[0..8]` for each visible scanline `0..224`).
    line_primasks: [[u32; 8]; SCREEN_HEIGHT as usize],
}

impl Default for Cps2Video {
    fn default() -> Self {
        Self::new()
    }
}

impl Cps2Video {
    /// Creates a freshly initialized CPS-2 video subsystem.
    #[must_use]
    pub fn new() -> Self {
        let mut v = Self {
            gfxram: vec![0; GFXRAM_WORDS],
            cps_a_regs: [0; 32],
            cps_b_regs: [0; 32],
            objram: [vec![0; CPS2_OBJ_WORDS], vec![0; CPS2_OBJ_WORDS]],
            objram_bank: 0,
            output_regs: [0; 6],
            buffered_obj: vec![0; CPS2_OBJ_WORDS],
            pri_ctrl: 0,
            palette: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            palette_raw: vec![0; PALETTE_ENTRIES],
            prio_buf: vec![0; (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
            line_primasks: [[0; 8]; SCREEN_HEIGHT as usize],
        };
        v.reset();
        v
    }

    /// Resets all CPS-2 video RAM, registers, OBJ buffers, and palette to power-on state.
    pub fn reset(&mut self) {
        self.gfxram.fill(0);
        self.cps_a_regs = [0; 32];
        self.cps_b_regs = [0; 32];
        self.cps_a_regs[cps_a::OBJ_BASE] = 0x9200;
        self.cps_a_regs[cps_a::SCROLL1_BASE] = 0x9000;
        self.cps_a_regs[cps_a::SCROLL2_BASE] = 0x9040;
        self.cps_a_regs[cps_a::SCROLL3_BASE] = 0x9080;
        self.cps_a_regs[cps_a::OTHER_BASE] = 0x9100;
        self.objram[0].fill(0);
        self.objram[1].fill(0);
        self.objram_bank = 0;
        self.output_regs = [0; 6];
        self.buffered_obj.fill(0);
        self.pri_ctrl = 0;
        self.palette.fill([0, 0, 0, 0xFF]);
        self.palette_raw.fill(0);
        self.prio_buf.fill(0);
        self.line_primasks = [[0; 8]; SCREEN_HEIGHT as usize];
    }

    /// Computes a GFX RAM word offset from CPS-A base register `reg_idx` aligned to `boundary_bytes`.
    #[inline]
    #[must_use]
    pub fn base_word(&self, reg_idx: usize, boundary_bytes: usize) -> usize {
        let base = (usize::from(self.cps_a_regs[reg_idx]) * 256) & !(boundary_bytes - 1);
        (base & 0x3FFFF) / 2
    }

    /// Writes a CPS-A register word (`reg_idx in 0..32`), triggering palette copy on `PALETTE_BASE`.
    pub fn write_cps_a(&mut self, reg_idx: usize, val: u16) {
        if reg_idx >= 32 {
            return;
        }
        self.cps_a_regs[reg_idx] = val;
        if reg_idx == cps_a::PALETTE_BASE {
            self.build_palette();
        }
    }

    /// Copies enabled palette pages from `gfxram` into dedicated palette RAM.
    pub fn build_palette(&mut self) {
        let base_word = self.base_word(cps_a::PALETTE_BASE, 0x0400);
        let ctrl = self.cps_b_regs[cps_b::PALETTE_CONTROL];
        let mut ram_idx = base_word;
        let mut copied_any = false;

        for page in 0..6usize {
            if (ctrl & (1 << page)) != 0 {
                copied_any = true;
                let dst_base = page * 0x200;
                for offset in 0..0x200usize {
                    let word = self.gfxram.get(ram_idx).copied().unwrap_or(0);
                    ram_idx = ram_idx.wrapping_add(1);
                    self.palette_raw[dst_base + offset] = word;
                    self.palette[dst_base + offset] = decode_cps1_color(word);
                }
            } else if copied_any {
                ram_idx = ram_idx.wrapping_add(0x200);
            }
        }
    }

    /// Reads a word from banked CPS-2 OBJ RAM (`xor_bank` = 0 for `0x700000`, 1 for `0x708000`).
    #[inline]
    #[must_use]
    pub fn read_objram(&self, xor_bank: usize, word_off: usize) -> u16 {
        let bank = (usize::from(self.objram_bank) ^ xor_bank) & 1;
        self.objram[bank][word_off & (CPS2_OBJ_WORDS - 1)]
    }

    /// Writes a word to banked CPS-2 OBJ RAM (`xor_bank` = 0 for `0x700000`, 1 for `0x708000`).
    #[inline]
    pub fn write_objram(&mut self, xor_bank: usize, word_off: usize, val: u16) {
        let bank = (usize::from(self.objram_bank) ^ xor_bank) & 1;
        self.objram[bank][word_off & (CPS2_OBJ_WORDS - 1)] = val;
    }

    /// Latches `pri_ctrl` and the active CPS-2 OBJ RAM bank at VBlank.
    pub fn latch_objram(&mut self) {
        self.pri_ctrl = self.output_regs[cps2_obj::PRI];
        let active_bank = usize::from(self.objram_bank & 1);
        self.buffered_obj.copy_from_slice(&self.objram[active_bank]);
    }

    /// Computes CPS-2 layer draw order `(l0, l1, l2)` (excluding CPS-1 sprite layer 0)
    /// and sprite priority occlusion masks `primasks[0..8]` matching `cps2_state::render_layers()`.
    #[inline]
    fn compute_layer_order_and_primasks(&self) -> ([u8; 3], [u32; 8]) {
        let layercontrol = self.cps_b_regs[cps_b::LAYER_CONTROL];
        let mut l0 = ((layercontrol >> 6) & 3) as u8;
        let mut l1 = ((layercontrol >> 8) & 3) as u8;
        let mut l2 = ((layercontrol >> 10) & 3) as u8;
        let l3 = ((layercontrol >> 12) & 3) as u8;

        let mut l0pri = ((self.pri_ctrl >> (4 * l0)) & 0x0F) as u8;
        let mut l1pri = ((self.pri_ctrl >> (4 * l1)) & 0x0F) as u8;
        let mut l2pri = ((self.pri_ctrl >> (4 * l2)) & 0x0F) as u8;
        let l3pri = ((self.pri_ctrl >> (4 * l3)) & 0x0F) as u8;

        // Remove CPS-1 sprite layer (0) from the tilemap stack.
        if l0 == 0 {
            l0 = l1;
            l1 = 0;
            l0pri = l1pri;
        }
        if l1 == 0 {
            l1 = l2;
            l2 = 0;
            l1pri = l2pri;
        }
        if l2 == 0 {
            l2 = l3;
            l2pri = l3pri;
        }

        let mut mask0 = 0xAAu32;
        let mut mask1 = 0xCCu32;
        if l0pri > l1pri {
            mask0 &= !0x88;
        }
        if l0pri > l2pri {
            mask0 &= !0xA0;
        }
        if l1pri > l2pri {
            mask1 &= !0xC0;
        }

        let mut primasks = [0u32; 8];
        primasks[0] = 0xFF;
        for i in 1..8u8 {
            if i <= l0pri && i <= l1pri && i <= l2pri {
                primasks[usize::from(i)] = 0xFE;
                continue;
            }
            let mut m = 0u32;
            if i <= l0pri {
                m |= mask0;
            }
            if i <= l1pri {
                m |= mask1;
            }
            if i <= l2pri {
                m |= 0xF0;
            }
            primasks[usize::from(i)] = m;
        }

        ([l0, l1, l2], primasks)
    }

    /// Renders one visible scanline (`vy in 0..224`) of the background + SCROLL1/2/3 tilemaps.
    ///
    /// Called progressively as the raster beam advances so mid-frame CPS-B raster interrupts
    /// (`IPL2`) update scroll registers, rowscroll, and palette cleanly on the exact scanline.
    pub fn render_scanline(&mut self, fb: &mut Framebuffer, gfx_chunky: &[u8], vy: usize) {
        if vy >= SCREEN_HEIGHT as usize {
            return;
        }
        let w = SCREEN_WIDTH as usize;
        let dst_row = vy * w;
        let rgba = fb.rgba_mut();

        // Fill scanline with background color pen 0xBFF and clear tilemap priority bits.
        let bg_color = self.palette[0xBFF];
        let row_rgba = &mut rgba[dst_row * 4..(dst_row + w) * 4];
        for px in row_rgba.as_chunks_mut::<4>().0 {
            *px = bg_color;
        }
        self.prio_buf[dst_row..dst_row + w].fill(0);

        let videocontrol = self.cps_a_regs[cps_a::VIDEOCONTROL];
        let layercontrol = self.cps_b_regs[cps_b::LAYER_CONTROL];
        let enable_s1 = (layercontrol & 0x0002) != 0;
        let enable_s2 = (layercontrol & 0x0004) != 0 && (videocontrol & 0x0004) != 0;
        let enable_s3 = (layercontrol & 0x0008) != 0 && (videocontrol & 0x0008) != 0;
        let rowscroll_en = (videocontrol & 0x0001) != 0;

        let (layers, primasks) = self.compute_layer_order_and_primasks();
        self.line_primasks[vy] = primasks;

        let scroll_x = [
            i32::from(self.cps_a_regs[cps_a::SCROLL1_X]),
            i32::from(self.cps_a_regs[cps_a::SCROLL2_X]),
            i32::from(self.cps_a_regs[cps_a::SCROLL3_X]),
        ];
        let scroll_y = [
            i32::from(self.cps_a_regs[cps_a::SCROLL1_Y]),
            i32::from(self.cps_a_regs[cps_a::SCROLL2_Y]),
            i32::from(self.cps_a_regs[cps_a::SCROLL3_Y]),
        ];

        for (slot, &layer) in layers.iter().enumerate() {
            let pbit = 1u8 << slot;
            match layer {
                1 if enable_s1 => {
                    self.render_scroll1_line(
                        row_rgba,
                        vy,
                        gfx_chunky,
                        scroll_x[0],
                        scroll_y[0],
                        pbit,
                    );
                }
                2 if enable_s2 => {
                    self.render_scroll2_line(
                        row_rgba,
                        vy,
                        gfx_chunky,
                        scroll_x[1],
                        scroll_y[1],
                        rowscroll_en,
                        pbit,
                    );
                }
                3 if enable_s3 => {
                    self.render_scroll3_line(
                        row_rgba,
                        vy,
                        gfx_chunky,
                        scroll_x[2],
                        scroll_y[2],
                        pbit,
                    );
                }
                _ => {}
            }
        }
    }

    /// Composites CPS-2 OBJ sprites over the completed scanline tilemaps and applies flip-screen.
    pub fn finish_frame(&mut self, fb: &mut Framebuffer, gfx_chunky: &[u8]) {
        let rgba = fb.rgba_mut();
        self.render_sprites(rgba, gfx_chunky);

        if (self.cps_a_regs[cps_a::VIDEOCONTROL] & 0x8000) != 0 {
            let pixels = rgba.as_chunks_mut::<4>().0;
            pixels.reverse();
        }
    }

    fn render_scroll1_line(
        &mut self,
        row_rgba: &mut [u8],
        vy: usize,
        gfx_chunky: &[u8],
        scroll_x: i32,
        scroll_y: i32,
        pbit: u8,
    ) {
        let total_tiles = gfx_chunky.len() / 64;
        if total_tiles == 0 {
            return;
        }
        let base = self.base_word(cps_a::SCROLL1_BASE, 0x4000);
        let w = SCREEN_WIDTH as usize;
        let dst_row = vy * w;
        let map_y = (vy as i32 + VIS_Y0 + scroll_y) & 0x1FF;
        let tile_row = (map_y >> 3) as usize;
        let fine_y = (map_y & 7) as usize;
        let row_part = (tile_row & 0x1F) + ((tile_row & 0x20) << 6);

        for vx in 0..w {
            let map_x = (vx as i32 + VIS_X0 + scroll_x) & 0x1FF;
            let tile_col = (map_x >> 3) as usize;
            let fine_x = (map_x & 7) as usize;
            let tile_index = row_part + ((tile_col & 0x3F) << 5);
            let word_off = base + tile_index * 2;
            let raw_code = usize::from(self.gfxram.get(word_off).copied().unwrap_or(0));
            // CPS-2 mapper_cps2: SCROLL1 maps 0x00000..=0x1FFFF to physical bank 1 (+0x20000).
            let mapped = (0x20000 + (raw_code & 0x1FFFF)) % total_tiles;
            let attr = self.gfxram.get(word_off + 1).copied().unwrap_or(0);
            let flip_x = (attr & 0x20) != 0;
            let flip_y = (attr & 0x40) != 0;
            let px = if flip_x { 7 - fine_x } else { fine_x };
            let py = if flip_y { 7 - fine_y } else { fine_y };
            let gfxset = (tile_index >> 5) & 1;
            let byte_idx = mapped * 64 + py * 8 + gfxset * 4 + (px >> 1);
            let packed = gfx_chunky[byte_idx];
            let pen = (packed >> ((px & 1) << 2)) & 0x0F;
            if pen == 0x0F {
                continue;
            }
            let pal_idx = ((usize::from(attr & 0x1F) + 0x20) << 4) | usize::from(pen);
            let color = self.palette[pal_idx];
            let off = vx * 4;
            row_rgba[off..off + 4].copy_from_slice(&color);
            self.prio_buf[dst_row + vx] |= pbit;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_scroll2_line(
        &mut self,
        row_rgba: &mut [u8],
        vy: usize,
        gfx_chunky: &[u8],
        scroll_x: i32,
        scroll_y: i32,
        rowscroll_en: bool,
        pbit: u8,
    ) {
        let total_tiles = gfx_chunky.len() / 128;
        if total_tiles == 0 {
            return;
        }
        let base = self.base_word(cps_a::SCROLL2_BASE, 0x4000);
        let w = SCREEN_WIDTH as usize;
        let dst_row = vy * w;
        let sy = vy as i32 + VIS_Y0;
        let row_sx = if rowscroll_en {
            let other_base = self.base_word(cps_a::OTHER_BASE, 0x0800);
            let rowscroll_offs = usize::from(self.cps_a_regs[cps_a::ROWSCROLL_OFFS]);
            let r_idx = ((sy as usize) + rowscroll_offs) & 0x3FF;
            let delta = i32::from(self.gfxram.get(other_base + r_idx).copied().unwrap_or(0) as i16);
            scroll_x.wrapping_add(delta)
        } else {
            scroll_x
        };

        let map_y = (sy + scroll_y) & 0x3FF;
        let tile_row = (map_y >> 4) as usize;
        let fine_y = (map_y & 15) as usize;
        let row_part = (tile_row & 0x0F) + ((tile_row & 0x30) << 6);

        for vx in 0..w {
            let map_x = (vx as i32 + VIS_X0 + row_sx) & 0x3FF;
            let tile_col = (map_x >> 4) as usize;
            let fine_x = (map_x & 15) as usize;
            let tile_index = row_part + ((tile_col & 0x3F) << 4);
            let word_off = base + tile_index * 2;
            let raw_code = usize::from(self.gfxram.get(word_off).copied().unwrap_or(0));
            // CPS-2 mapper_cps2: SCROLL2 maps 0x0000..=0xFFFF to physical bank 1 (+0x10000).
            let mapped = (0x10000 + (raw_code & 0xFFFF)) % total_tiles;
            let attr = self.gfxram.get(word_off + 1).copied().unwrap_or(0);
            let flip_x = (attr & 0x20) != 0;
            let flip_y = (attr & 0x40) != 0;
            let px = if flip_x { 15 - fine_x } else { fine_x };
            let py = if flip_y { 15 - fine_y } else { fine_y };
            let byte_idx = mapped * 128 + py * 8 + (px >> 1);
            let packed = gfx_chunky[byte_idx];
            let pen = (packed >> ((px & 1) << 2)) & 0x0F;
            if pen == 0x0F {
                continue;
            }
            let pal_idx = ((usize::from(attr & 0x1F) + 0x40) << 4) | usize::from(pen);
            let color = self.palette[pal_idx];
            let off = vx * 4;
            row_rgba[off..off + 4].copy_from_slice(&color);
            self.prio_buf[dst_row + vx] |= pbit;
        }
    }

    fn render_scroll3_line(
        &mut self,
        row_rgba: &mut [u8],
        vy: usize,
        gfx_chunky: &[u8],
        scroll_x: i32,
        scroll_y: i32,
        pbit: u8,
    ) {
        let total_tiles = gfx_chunky.len() / 512;
        if total_tiles == 0 {
            return;
        }
        let base = self.base_word(cps_a::SCROLL3_BASE, 0x4000);
        let w = SCREEN_WIDTH as usize;
        let dst_row = vy * w;
        let map_y = (vy as i32 + VIS_Y0 + scroll_y) & 0x7FF;
        let tile_row = (map_y >> 5) as usize;
        let fine_y = (map_y & 31) as usize;
        let row_part = (tile_row & 0x07) + ((tile_row & 0x38) << 6);

        for vx in 0..w {
            let map_x = (vx as i32 + VIS_X0 + scroll_x) & 0x7FF;
            let tile_col = (map_x >> 5) as usize;
            let fine_x = (map_x & 31) as usize;
            let tile_index = row_part + ((tile_col & 0x3F) << 3);
            let word_off = base + tile_index * 2;
            let raw_code = usize::from(self.gfxram.get(word_off).copied().unwrap_or(0) & 0x3FFF);
            // CPS-2 mapper_cps2: SCROLL3 maps 0x0000..=0x3FFF to physical bank 1 (+0x4000).
            let mapped = (0x4000 + raw_code) % total_tiles;
            let attr = self.gfxram.get(word_off + 1).copied().unwrap_or(0);
            let flip_x = (attr & 0x20) != 0;
            let flip_y = (attr & 0x40) != 0;
            let px = if flip_x { 31 - fine_x } else { fine_x };
            let py = if flip_y { 31 - fine_y } else { fine_y };
            let byte_idx = mapped * 512 + py * 16 + (px >> 1);
            let packed = gfx_chunky[byte_idx];
            let pen = (packed >> ((px & 1) << 2)) & 0x0F;
            if pen == 0x0F {
                continue;
            }
            let pal_idx = ((usize::from(attr & 0x1F) + 0x60) << 4) | usize::from(pen);
            let color = self.palette[pal_idx];
            let off = vx * 4;
            row_rgba[off..off + 4].copy_from_slice(&color);
            self.prio_buf[dst_row + vx] |= pbit;
        }
    }

    fn find_last_sprite_offset(&self) -> i32 {
        let mut offset = 0usize;
        while offset < CPS2_OBJ_WORDS {
            if self.buffered_obj[offset + 1] >= 0x8000 || self.buffered_obj[offset + 3] >= 0xFF00 {
                return (offset as i32) - 4;
            }
            offset += 4;
        }
        (CPS2_OBJ_WORDS as i32) - 4
    }

    fn render_sprites(&mut self, rgba: &mut [u8], gfx_chunky: &[u8]) {
        let total_tiles = gfx_chunky.len() / 128;
        if total_tiles == 0 {
            return;
        }
        let last = self.find_last_sprite_offset();
        if last < 0 {
            return;
        }

        let reg_xoffs = i32::from(self.output_regs[cps2_obj::XOFFS]);
        let reg_yoffs = i32::from(self.output_regs[cps2_obj::YOFFS]);
        let xoffs = 64 - reg_xoffs;
        let yoffs = 16 - reg_yoffs;

        let mut i = last;
        while i >= 0 {
            let base = i as usize;
            let mut x = i32::from(self.buffered_obj[base]);
            let mut y = i32::from(self.buffered_obj[base + 1]);
            let priority = ((x >> 13) & 0x07) as usize;
            let code = u32::from(self.buffered_obj[base + 2]) + (((y as u32) & 0x6000) << 3);
            let colour = self.buffered_obj[base + 3];
            let col = usize::from(colour & 0x1F);
            let flip_x = (colour & 0x20) != 0;
            let flip_y = (colour & 0x40) != 0;

            if (colour & 0x80) != 0 {
                x += reg_xoffs;
                y += reg_yoffs;
            }

            if (colour & 0xFF00) != 0 {
                let nx = usize::from((colour >> 8) & 0x0F) + 1;
                let ny = usize::from((colour >> 12) & 0x0F) + 1;
                let code_hi = code & !0x0F;
                for nys in 0..ny {
                    let sy = (y + (nys as i32) * 16 + yoffs) & 0x3FF;
                    let ty = if flip_y { ny - 1 - nys } else { nys };
                    for nxs in 0..nx {
                        let sx = (x + (nxs as i32) * 16 + xoffs) & 0x3FF;
                        let tx = if flip_x { nx - 1 - nxs } else { nxs };
                        let tile_code = if !flip_x && !flip_y {
                            code_hi + ((code + tx as u32) & 0x0F) + 0x10 * (ty as u32)
                        } else {
                            code.wrapping_add(tx as u32).wrapping_add(0x10 * (ty as u32))
                        };
                        self.draw_sprite_16x16(
                            rgba,
                            gfx_chunky,
                            total_tiles,
                            tile_code,
                            col,
                            flip_x,
                            flip_y,
                            sx,
                            sy,
                            priority,
                        );
                    }
                }
            } else {
                let sx = (x + xoffs) & 0x3FF;
                let sy = (y + yoffs) & 0x3FF;
                self.draw_sprite_16x16(
                    rgba,
                    gfx_chunky,
                    total_tiles,
                    code,
                    col,
                    flip_x,
                    flip_y,
                    sx,
                    sy,
                    priority,
                );
            }

            i -= 4;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprite_16x16(
        &mut self,
        rgba: &mut [u8],
        gfx_chunky: &[u8],
        total_tiles: usize,
        code: u32,
        col: usize,
        flip_x: bool,
        flip_y: bool,
        sx: i32,
        sy: i32,
        priority: usize,
    ) {
        // 10-bit CPS-2 sprite space (0..1023): sprites near 1008..1023 wrap into 0..15,
        // and visible coordinates are x in [64, 448), y in [16, 240).
        let mut sx_adj = sx;
        if sx_adj >= 1024 - 16 {
            sx_adj -= 1024;
        }
        let mut sy_adj = sy;
        if sy_adj >= 1024 - 16 {
            sy_adj -= 1024;
        }
        let vx0 = sx_adj - VIS_X0;
        let vy0 = sy_adj - VIS_Y0;
        if vx0 >= SCREEN_WIDTH as i32 || vx0 <= -16 || vy0 >= SCREEN_HEIGHT as i32 || vy0 <= -16 {
            return;
        }

        let tile_idx = (code as usize) % total_tiles;
        let tile_base = tile_idx * 128;
        let pal_base = col << 4;
        let w = SCREEN_WIDTH as usize;

        let y_start = (-vy0).max(0) as usize;
        let y_end = (SCREEN_HEIGHT as i32 - vy0).min(16) as usize;
        let x_start = (-vx0).max(0) as usize;
        let x_end = (SCREEN_WIDTH as i32 - vx0).min(16) as usize;

        for ty in y_start..y_end {
            let vy = (vy0 + ty as i32) as usize;
            let pmask = self.line_primasks[vy][priority] | (1u32 << 31);
            let py = if flip_y { 15 - ty } else { ty };
            let src_row = tile_base + py * 8;
            let dst_row = vy * w;

            for tx in x_start..x_end {
                let px = if flip_x { 15 - tx } else { tx };
                let packed = gfx_chunky[src_row + (px >> 1)];
                let pen = (packed >> ((px & 1) << 2)) & 0x0F;
                if pen == 0x0F {
                    continue;
                }
                let p_idx = dst_row + (vx0 + tx as i32) as usize;
                let pri = self.prio_buf[p_idx];
                if ((1u32 << (pri & 0x1F)) & pmask) == 0 {
                    let color = self.palette[pal_base + usize::from(pen)];
                    let off = p_idx * 4;
                    rgba[off..off + 4].copy_from_slice(&color);
                }
                // Lock pixel so lower-index sprites drawn after this one cannot overwrite it.
                self.prio_buf[p_idx] = 31;
            }
        }
    }
}

impl Stateful for Cps2Video {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CP2V", 1, |io, _| {
            self.gfxram.state(io);
            self.cps_a_regs.state(io);
            self.cps_b_regs.state(io);
            self.objram[0].state(io);
            self.objram[1].state(io);
            self.objram_bank.state(io);
            self.output_regs.state(io);
            self.buffered_obj.state(io);
            self.pri_ctrl.state(io);
            self.palette_raw.state(io);
            if io.loading() {
                for (dst, &raw) in self.palette.iter_mut().zip(self.palette_raw.iter()) {
                    *dst = decode_cps1_color(raw);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cps2_unshuffle_is_well_defined_and_preserves_length() {
        let mut buf: Vec<u8> = (0..64u8).collect();
        let copy = buf.clone();
        cps2_gfx_decode(&mut buf);
        assert_eq!(buf.len(), 64);
        // 8-byte chunks are permuted (chunks 2 and 4 swap in 8-chunk unshuffle).
        assert_ne!(buf, copy);
        // For 8 chunks (2^3), unshuffle rotates the 3-bit chunk index, so 3 applications restore it.
        cps2_gfx_decode(&mut buf);
        cps2_gfx_decode(&mut buf);
        assert_eq!(buf, copy);
    }

    #[test]
    fn cps2_primask_matches_mame_priority_ordering() {
        let mut v = Cps2Video::new();
        // Layer order: l0=3, l1=2, l2=1, l3=0 -> 0b00_01_10_11 << 6
        v.cps_b_regs[cps_b::LAYER_CONTROL] = (3 << 6) | (2 << 8) | (1 << 10);
        // Priorities: layer 3=1, layer 2=3, layer 1=5
        v.pri_ctrl = (5 << 4) | (3 << 8) | (1 << 12);
        let (layers, masks) = v.compute_layer_order_and_primasks();
        assert_eq!(layers, [3, 2, 1]);
        assert_eq!(masks[0], 0xFF); // priority 0 masked by all
        assert_eq!(masks[1], 0xFE); // <= all three layers
        assert_eq!(masks[7], 0x00); // above all three layers
    }
}
