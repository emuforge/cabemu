//! Capcom CPS-A and CPS-B 2D video renderer (384x224 @ 59.6374 Hz).
//!
//! Hardware register layout, 12-bit + 4-bit brightness palette builder, B-board
//! GFX ROM bank mapper, priority mask occlusion, 1-frame buffered OBJ sprites,
//! SCROLL1/2/3 tilemaps with SCROLL2 per-scanline rowscroll, and dual starfield
//! layers are derived from audited MAME `mame0289` (`src/mame/capcom/cps1_v.cpp`,
//! BSD-3-Clause, copyright Paul Leaman).

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

use crate::cps1::config::{GameConfig, gfx_type};

/// Visible horizontal resolution in pixels (`448 - 64`).
pub const SCREEN_WIDTH: u32 = 384;
/// Visible vertical resolution in pixels (`240 - 16`).
pub const SCREEN_HEIGHT: u32 = 224;
/// Horizontal visible window left offset in the 512-pixel scanline.
const VIS_X0: i32 = 64;
/// Vertical visible window top offset in the 262-line frame.
const VIS_Y0: i32 = 16;
/// `prio_buf` mark of a pixel an opaque sprite pixel has claimed.
const SPRITE_DRAWN: u8 = 31;

/// CPS-A register word indices (`0x800100..=0x80013F`, 32 words).
pub mod cps_a {
    /// OBJ sprite table RAM base (`/ 256`).
    pub const OBJ_BASE: usize = 0;
    /// SCROLL1 (8x8) tilemap RAM base (`/ 256`).
    pub const SCROLL1_BASE: usize = 1;
    /// SCROLL2 (16x16) tilemap RAM base (`/ 256`).
    pub const SCROLL2_BASE: usize = 0x04 / 2;
    /// SCROLL3 (32x32) tilemap RAM base (`/ 256`).
    pub const SCROLL3_BASE: usize = 0x06 / 2;
    /// Rowscroll ("other") RAM base (`/ 256`).
    pub const OTHER_BASE: usize = 0x08 / 2;
    /// Palette source RAM base (`/ 256`); writing triggers palette RAM copy.
    pub const PALETTE_BASE: usize = 0x0A / 2;
    /// SCROLL1 X scroll.
    pub const SCROLL1_X: usize = 0x0C / 2;
    /// SCROLL1 Y scroll.
    pub const SCROLL1_Y: usize = 0x0E / 2;
    /// SCROLL2 X scroll.
    pub const SCROLL2_X: usize = 0x10 / 2;
    /// SCROLL2 Y scroll.
    pub const SCROLL2_Y: usize = 0x12 / 2;
    /// SCROLL3 X scroll.
    pub const SCROLL3_X: usize = 0x14 / 2;
    /// SCROLL3 Y scroll.
    pub const SCROLL3_Y: usize = 0x16 / 2;
    /// Starfield 1 X scroll.
    pub const STARS1_X: usize = 0x18 / 2;
    /// Starfield 1 Y scroll.
    pub const STARS1_Y: usize = 0x1A / 2;
    /// Starfield 2 X scroll.
    pub const STARS2_X: usize = 0x1C / 2;
    /// Starfield 2 Y scroll.
    pub const STARS2_Y: usize = 0x1E / 2;
    /// Start offset into rowscroll table in "other" RAM.
    pub const ROWSCROLL_OFFS: usize = 0x20 / 2;
    /// Video control (bit 0 = rowscroll enable, bit 2 = scroll2 enable, bit 3 = scroll3 enable, bit 15 = flip).
    pub const VIDEOCONTROL: usize = 0x22 / 2;
}

/// Number of 16-bit words in CPS-1 GFX RAM (`0x900000..=0x92FFFF`, 192 KiB).
pub const GFXRAM_WORDS: usize = 0x30000 / 2;
/// Number of 16-bit words in the 1-frame buffered OBJ sprite table (`0x800` bytes).
pub const OBJ_WORDS: usize = 0x0800 / 2;
/// Total palette RAM entries (6 pages x 512 entries = 3072 colors).
pub const PALETTE_ENTRIES: usize = 0x0C00;

/// Pre-decodes assembled 64-bit planar CPS-1 GFX ROM bytes into packed 4bpp chunky nibbles.
///
/// Every 4 planar bytes `[b0, b1, b2, b3]` (plane 0 in `b0`, plane 3 in `b3`, MSB-first)
/// expand to 8 chunky 4-bit pens packed two-per-byte (`low nibble = even x`, `high nibble = odd x`).
#[must_use]
pub fn decode_gfx_chunky(planar: &[u8]) -> Vec<u8> {
    let len = planar.len() & !3;
    let mut out = vec![0u8; len];
    for (src, dst) in planar[..len].as_chunks::<4>().0.iter().zip(out.as_chunks_mut::<4>().0) {
        let b0 = src[0];
        let b1 = src[1];
        let b2 = src[2];
        let b3 = src[3];
        for (pair, out_byte) in dst.iter_mut().enumerate() {
            let s0 = 7 - (pair * 2);
            let s1 = 6 - (pair * 2);
            let p0 = ((b0 >> s0) & 1)
                | (((b1 >> s0) & 1) << 1)
                | (((b2 >> s0) & 1) << 2)
                | (((b3 >> s0) & 1) << 3);
            let p1 = ((b0 >> s1) & 1)
                | (((b1 >> s1) & 1) << 1)
                | (((b2 >> s1) & 1) << 2)
                | (((b3 >> s1) & 1) << 3);
            *out_byte = p0 | (p1 << 4);
        }
    }
    out
}

/// Converts a 16-bit CPS-1 palette word (`BBBB_RRRR_GGGG_BBBB`) to RGBA8888.
#[inline]
#[must_use]
pub fn decode_cps1_color(word: u16) -> [u8; 4] {
    let bright = 0x0Fu32 + ((u32::from(word >> 12)) << 1);
    let r = (((u32::from(word >> 8) & 0x0F) * 0x11 * bright) / 0x2D) as u8;
    let g = (((u32::from(word >> 4) & 0x0F) * 0x11 * bright) / 0x2D) as u8;
    let b = (((u32::from(word) & 0x0F) * 0x11 * bright) / 0x2D) as u8;
    [r, g, b, 0xFF]
}

/// CPS-A and CPS-B video hardware state and renderer.
#[derive(Clone, Debug)]
pub struct Cps1Video {
    /// 192 KiB GFX RAM (`0x900000..=0x92FFFF`, 98,304 words).
    pub gfxram: Vec<u16>,
    /// CPS-A registers (`0x800100..=0x80013F`, 32 words).
    pub cps_a_regs: [u16; 32],
    /// CPS-B registers (`0x800140..=0x80017F`, 32 words).
    pub cps_b_regs: [u16; 32],
    /// 1-frame delayed OBJ sprite RAM buffer (`0x800` bytes = 1024 words).
    pub buffered_obj: Vec<u16>,
    /// Dedicated palette RAM (`0xC00` = 3072 RGBA8888 entries).
    pub palette: Vec<[u8; 4]>,
    /// Raw palette RAM words (saved in savestate so palette rebuilds deterministically).
    pub palette_raw: Vec<u16>,
    /// Per-pixel high-priority sprite occlusion mask (`384 * 224` bytes).
    prio_buf: Vec<u8>,
}

impl Default for Cps1Video {
    fn default() -> Self {
        Self::new()
    }
}

impl Cps1Video {
    /// Creates a freshly initialized CPS-1 video subsystem.
    #[must_use]
    pub fn new() -> Self {
        let mut v = Self {
            gfxram: vec![0; GFXRAM_WORDS],
            cps_a_regs: [0; 32],
            cps_b_regs: [0; 32],
            buffered_obj: vec![0; OBJ_WORDS],
            palette: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            palette_raw: vec![0; PALETTE_ENTRIES],
            prio_buf: vec![0; (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
        };
        v.reset();
        v
    }

    /// Resets GFX RAM, CPS-A/B registers, buffered sprites, and palette to power-on state.
    pub fn reset(&mut self) {
        self.gfxram.fill(0);
        self.cps_a_regs = [0; 32];
        self.cps_b_regs = [0; 32];
        self.cps_a_regs[cps_a::OBJ_BASE] = 0x9200;
        self.cps_a_regs[cps_a::SCROLL1_BASE] = 0x9000;
        self.cps_a_regs[cps_a::SCROLL2_BASE] = 0x9040;
        self.cps_a_regs[cps_a::SCROLL3_BASE] = 0x9080;
        self.cps_a_regs[cps_a::OTHER_BASE] = 0x9100;
        self.buffered_obj.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.palette_raw.fill(0);
        self.prio_buf.fill(0);
    }

    /// Computes a GFX RAM word offset from CPS-A base register `reg_idx` aligned to `boundary_bytes`.
    #[inline]
    #[must_use]
    pub fn base_word(&self, reg_idx: usize, boundary_bytes: usize) -> usize {
        let base = (usize::from(self.cps_a_regs[reg_idx]) * 256) & !(boundary_bytes - 1);
        (base & 0x3FFFF) / 2
    }

    /// Writes a CPS-A register word (`reg_idx in 0..32`), triggering palette copy on `PALETTE_BASE`.
    pub fn write_cps_a(&mut self, reg_idx: usize, val: u16, cfg: &GameConfig) {
        if reg_idx >= 32 {
            return;
        }
        self.cps_a_regs[reg_idx] = val;
        if reg_idx == cps_a::PALETTE_BASE {
            self.build_palette(cfg);
        }
    }

    /// Copies enabled palette pages from `gfxram` into dedicated palette RAM.
    pub fn build_palette(&mut self, cfg: &GameConfig) {
        let base_word = self.base_word(cps_a::PALETTE_BASE, 0x0400);
        let ctrl = self.cps_b_regs[usize::from(cfg.cpsb.palette_control / 2)];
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

    /// Latches the current OBJ sprite RAM into `buffered_obj` at VBlank (1-frame hardware delay).
    pub fn latch_objram(&mut self, cfg: &GameConfig) {
        let kludge = cfg.bootleg_kludge & 0x0F;
        if kludge == 0x01 || kludge == 0x02 {
            self.cps_a_regs[cps_a::OBJ_BASE] = 0x9100;
        }
        let base = self.base_word(cps_a::OBJ_BASE, 0x0800);
        for i in 0..OBJ_WORDS {
            self.buffered_obj[i] = self.gfxram.get(base + i).copied().unwrap_or(0);
        }
    }

    /// Maps a logical tile/sprite `code` through the game's B-board PAL GFX mapper.
    #[inline]
    #[must_use]
    pub fn map_gfx_code(cfg: &GameConfig, layer: u8, code: u32) -> Option<u32> {
        let shift: u32 = match layer {
            gfx_type::SPRITES | gfx_type::SCROLL2 => 1,
            gfx_type::SCROLL3 => 3,
            _ => 0,
        };
        let scaled = code << shift;
        for range in cfg.mapper.ranges {
            if scaled >= range.start && scaled <= range.end && (range.layer_mask & layer) != 0 {
                let bank = usize::from(range.bank);
                let bank_size = cfg.mapper.bank_sizes[bank];
                if bank_size == 0 {
                    return None;
                }
                let base: u32 = cfg.mapper.bank_sizes.iter().take(bank).copied().sum();
                return Some((base + (scaled & (bank_size - 1))) >> shift);
            }
        }
        None
    }

    /// Renders one complete 384x224 CPS-1 frame into `fb`.
    pub fn render_frame(
        &mut self,
        fb: &mut Framebuffer,
        gfx_chunky: &[u8],
        stars_rom: Option<&[u8]>,
        cfg: &GameConfig,
        frame_number: u64,
    ) {
        // Apply bootleg video kludges matching MAME cps1_get_video_base().
        let mut s1_xoff = 0i32;
        let mut s2_xoff = 0i32;
        let mut s3_xoff = 0i32;
        let kludge_lo = cfg.bootleg_kludge & 0x0F;
        if kludge_lo == 0x01 {
            self.cps_a_regs[cps_a::OBJ_BASE] = 0x9100;
            s1_xoff = -0x0C;
            s2_xoff = -0x0E;
            s3_xoff = -0x10;
        } else if kludge_lo == 0x0E {
            s1_xoff = -0x46;
            s2_xoff = -0x40;
            s3_xoff = -0x46;
        } else if kludge_lo == 0x0F {
            s1_xoff = -0x40;
            s2_xoff = -0x40;
            s3_xoff = -0x40;
        } else if kludge_lo == 0x02 {
            self.cps_a_regs[cps_a::OBJ_BASE] = 0x9100;
            s1_xoff = -0x10;
            s2_xoff = -0x10;
            s3_xoff = -0x10;
        } else if kludge_lo == 0x03 {
            s1_xoff = -0x08;
            s2_xoff = -0x0B;
            s3_xoff = -0x0C;
        } else if cfg.bootleg_kludge == 0x88 {
            s1_xoff = 0x04;
            s2_xoff = 0x06;
            s3_xoff = 0x0A;
            self.cps_b_regs[0x30 / 2] = 0x3F;
            self.cps_a_regs[cps_a::VIDEOCONTROL] = 0x3E;
            self.cps_a_regs[cps_a::SCROLL2_BASE] = 0x90C0;
            self.cps_a_regs[cps_a::SCROLL3_BASE] = 0x9100;
            self.cps_a_regs[cps_a::PALETTE_BASE] = 0x9140;
        }

        if (cfg.bootleg_kludge & 0x80) != 0 {
            self.build_palette(cfg);
        }

        let videocontrol = self.cps_a_regs[cps_a::VIDEOCONTROL];
        let layercontrol = self.cps_b_regs[usize::from(cfg.cpsb.layer_control / 2)];
        let flip_screen = (videocontrol & 0x8000) != 0;

        let enable_s1 = (layercontrol & cfg.cpsb.layer_enable_mask[0]) != 0;
        let enable_s2 =
            (layercontrol & cfg.cpsb.layer_enable_mask[1]) != 0 && (videocontrol & 0x0004) != 0;
        let enable_s3 =
            (layercontrol & cfg.cpsb.layer_enable_mask[2]) != 0 && (videocontrol & 0x0008) != 0;
        let enable_stars = [
            (layercontrol & cfg.cpsb.layer_enable_mask[3]) != 0,
            (layercontrol & cfg.cpsb.layer_enable_mask[4]) != 0,
        ];

        let prio_masks: [u16; 4] = [
            self.prio_reg(cfg, 0),
            self.prio_reg(cfg, 1),
            self.prio_reg(cfg, 2),
            self.prio_reg(cfg, 3),
        ];

        // Clear framebuffer with background color pen 0xBFF and reset sprite occlusion mask.
        let bg_color = self.palette[0xBFF];
        let rgba = fb.rgba_mut();
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = bg_color;
        }
        self.prio_buf.fill(0);

        // Starfield layers sit behind all tilemaps and sprites.
        if let Some(srom) = stars_rom {
            self.render_stars(rgba, srom, enable_stars, frame_number);
        }

        // Layer draw order from CPS-B layer control bits 6..13.
        let order = [
            ((layercontrol >> 6) & 3) as u8,
            ((layercontrol >> 8) & 3) as u8,
            ((layercontrol >> 10) & 3) as u8,
            ((layercontrol >> 12) & 3) as u8,
        ];

        let scroll_x = [
            i32::from(self.cps_a_regs[cps_a::SCROLL1_X]) + s1_xoff,
            i32::from(self.cps_a_regs[cps_a::SCROLL2_X]) + s2_xoff,
            i32::from(self.cps_a_regs[cps_a::SCROLL3_X]) + s3_xoff,
        ];
        let scroll_y = [
            i32::from(self.cps_a_regs[cps_a::SCROLL1_Y]),
            i32::from(self.cps_a_regs[cps_a::SCROLL2_Y]),
            i32::from(self.cps_a_regs[cps_a::SCROLL3_Y]),
        ];
        let rowscroll_en = (videocontrol & 0x0001) != 0;

        for idx in 0..4 {
            let layer = order[idx];
            if layer == 0 && idx > 0 {
                // Mark high-priority pens from the layer immediately below sprites.
                let below = order[idx - 1];
                self.mark_high_layer(
                    below,
                    gfx_chunky,
                    cfg,
                    enable_s1,
                    enable_s2,
                    enable_s3,
                    &scroll_x,
                    &scroll_y,
                    rowscroll_en,
                    &prio_masks,
                );
            }
            match layer {
                0 => self.render_sprites(rgba, gfx_chunky, cfg),
                1 if enable_s1 => {
                    self.render_scroll1(rgba, gfx_chunky, cfg, scroll_x[0], scroll_y[0], None);
                }
                2 if enable_s2 => {
                    self.render_scroll2(
                        rgba,
                        gfx_chunky,
                        cfg,
                        scroll_x[1],
                        scroll_y[1],
                        rowscroll_en,
                        None,
                    );
                }
                3 if enable_s3 => {
                    self.render_scroll3(rgba, gfx_chunky, cfg, scroll_x[2], scroll_y[2], None);
                }
                _ => {}
            }
        }

        if flip_screen {
            let pixels = rgba.as_chunks_mut::<4>().0;
            pixels.reverse();
        }
    }

    #[inline]
    fn prio_reg(&self, cfg: &GameConfig, idx: usize) -> u16 {
        let addr = cfg.cpsb.priority[idx];
        if addr < 0 { 0 } else { self.cps_b_regs[(addr as usize) / 2] }
    }

    #[allow(clippy::too_many_arguments)]
    fn mark_high_layer(
        &mut self,
        layer: u8,
        gfx_chunky: &[u8],
        cfg: &GameConfig,
        enable_s1: bool,
        enable_s2: bool,
        enable_s3: bool,
        scroll_x: &[i32; 3],
        scroll_y: &[i32; 3],
        rowscroll_en: bool,
        prio_masks: &[u16; 4],
    ) {
        let mut dummy = [];
        match layer {
            1 if enable_s1 => {
                self.render_scroll1(
                    &mut dummy,
                    gfx_chunky,
                    cfg,
                    scroll_x[0],
                    scroll_y[0],
                    Some(prio_masks),
                );
            }
            2 if enable_s2 => {
                self.render_scroll2(
                    &mut dummy,
                    gfx_chunky,
                    cfg,
                    scroll_x[1],
                    scroll_y[1],
                    rowscroll_en,
                    Some(prio_masks),
                );
            }
            3 if enable_s3 => {
                self.render_scroll3(
                    &mut dummy,
                    gfx_chunky,
                    cfg,
                    scroll_x[2],
                    scroll_y[2],
                    Some(prio_masks),
                );
            }
            _ => {}
        }
    }

    fn render_stars(&self, rgba: &mut [u8], stars_rom: &[u8], enabled: [bool; 2], frame: u64) {
        let entries = (stars_rom.len() / 8).min(0x1000);
        let stars_x = [
            i32::from(self.cps_a_regs[cps_a::STARS1_X]),
            i32::from(self.cps_a_regs[cps_a::STARS2_X]),
        ];
        let stars_y = [
            i32::from(self.cps_a_regs[cps_a::STARS1_Y]),
            i32::from(self.cps_a_regs[cps_a::STARS2_Y]),
        ];

        // Layer 0 uses offset +4 and palette 0xA00; layer 1 uses offset +0 and palette 0x800.
        let configs =
            [(enabled[0], 4usize, 1usize, 0xA00usize), (enabled[1], 0usize, 0usize, 0x800usize)];
        for (en, byte_off, sc_idx, pal_base) in configs {
            if !en {
                continue;
            }
            for offs in 0..entries {
                let raw = stars_rom[offs * 8 + byte_off];
                if (raw & 0x1F) == 0x0F {
                    continue;
                }
                let mut sx = ((offs as i32) / 256) * 32;
                let mut sy = (offs as i32) % 256;
                sx = (sx - stars_x[sc_idx] + i32::from(raw & 0x1F)) & 0x1FF;
                sy = (sy - stars_y[sc_idx]) & 0xFF;
                let vx = sx - VIS_X0;
                let vy = sy - VIS_Y0;
                if !(0..SCREEN_WIDTH as i32).contains(&vx)
                    || !(0..SCREEN_HEIGHT as i32).contains(&vy)
                {
                    continue;
                }
                let mod_cnt = if (raw & 0x80) != 0 { 15 } else { 16 };
                let cnt = ((frame / 16) % mod_cnt) as usize;
                let col = (usize::from(raw & 0xE0) >> 1) + cnt;
                let color = self.palette[pal_base + (col & 0x1FF)];
                let dst = ((vy as usize) * (SCREEN_WIDTH as usize) + (vx as usize)) * 4;
                rgba[dst..dst + 4].copy_from_slice(&color);
            }
        }
    }

    /// Draws one horizontal tile span (`span <= tile_w - fine_x`) from 4bpp nibble-packed `row_bytes`
    /// into either `prio_buf` (`mark_prio = Some`) or `rgba` (`mark_prio = None`).
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn draw_packed_span(
        palette: &[[u8; 4]],
        prio_buf: &mut [u8],
        rgba: &mut [u8],
        row_bytes: &[u8],
        tile_w: usize,
        fine_x: usize,
        span: usize,
        flip_x: bool,
        dst_start: usize,
        pal_base: usize,
        attr: u16,
        mark_prio: Option<&[u16; 4]>,
    ) {
        if let Some(masks) = mark_prio {
            let mask = masks[usize::from((attr >> 7) & 3)];
            if mask == 0 {
                return;
            }
            let out_p = &mut prio_buf[dst_start..dst_start + span];
            if !flip_x {
                for (k, slot) in out_p.iter_mut().enumerate() {
                    let px = fine_x + k;
                    let pen = (row_bytes[px >> 1] >> ((px & 1) << 2)) & 0x0F;
                    if pen != 0x0F && (mask & (1 << pen)) != 0 {
                        *slot = 1;
                    }
                }
            } else {
                let start_px = tile_w - 1 - fine_x;
                for (k, slot) in out_p.iter_mut().enumerate() {
                    let px = start_px - k;
                    let pen = (row_bytes[px >> 1] >> ((px & 1) << 2)) & 0x0F;
                    if pen != 0x0F && (mask & (1 << pen)) != 0 {
                        *slot = 1;
                    }
                }
            }
        } else {
            let pal = &palette[pal_base..pal_base + 16];
            let (fb_pixels, _) = rgba.as_chunks_mut::<4>();
            let out = &mut fb_pixels[dst_start..dst_start + span];
            if !flip_x {
                for (k, slot) in out.iter_mut().enumerate() {
                    let px = fine_x + k;
                    let pen = (row_bytes[px >> 1] >> ((px & 1) << 2)) & 0x0F;
                    if pen != 0x0F {
                        *slot = pal[usize::from(pen)];
                    }
                }
            } else {
                let start_px = tile_w - 1 - fine_x;
                for (k, slot) in out.iter_mut().enumerate() {
                    let px = start_px - k;
                    let pen = (row_bytes[px >> 1] >> ((px & 1) << 2)) & 0x0F;
                    if pen != 0x0F {
                        *slot = pal[usize::from(pen)];
                    }
                }
            }
        }
    }

    fn render_scroll1(
        &mut self,
        rgba: &mut [u8],
        gfx_chunky: &[u8],
        cfg: &GameConfig,
        scroll_x: i32,
        scroll_y: i32,
        mark_prio: Option<&[u16; 4]>,
    ) {
        let base = self.base_word(cps_a::SCROLL1_BASE, 0x4000);
        let w = SCREEN_WIDTH as usize;
        let h = SCREEN_HEIGHT as usize;
        for vy in 0..h {
            let map_y = (vy as i32 + VIS_Y0 + scroll_y) & 0x1FF;
            let tile_row = (map_y >> 3) as usize;
            let fine_y = (map_y & 7) as usize;
            let row_part = (tile_row & 0x1F) + ((tile_row & 0x20) << 6);
            let dst_row = vy * w;
            let mut vx = 0usize;
            while vx < w {
                let map_x = (vx as i32 + VIS_X0 + scroll_x) & 0x1FF;
                let tile_col = (map_x >> 3) as usize;
                let fine_x = (map_x & 7) as usize;
                let span = (8 - fine_x).min(w - vx);
                let tile_index = row_part + ((tile_col & 0x3F) << 5);
                let word_off = base + tile_index * 2;
                let raw_code = u32::from(self.gfxram.get(word_off).copied().unwrap_or(0));
                if let Some(mapped) = Self::map_gfx_code(cfg, gfx_type::SCROLL1, raw_code) {
                    let attr = self.gfxram.get(word_off + 1).copied().unwrap_or(0);
                    let flip_x = (attr & 0x20) != 0;
                    let flip_y = (attr & 0x40) != 0;
                    let py = if flip_y { 7 - fine_y } else { fine_y };
                    let gfxset = (tile_index >> 5) & 1;
                    let row_byte_off = (mapped as usize) * 64 + py * 8 + gfxset * 4;
                    if let Some(row_bytes) = gfx_chunky.get(row_byte_off..row_byte_off + 4) {
                        let pal_base = (usize::from(attr & 0x1F) + 0x20) << 4;
                        Self::draw_packed_span(
                            &self.palette,
                            &mut self.prio_buf,
                            rgba,
                            row_bytes,
                            8,
                            fine_x,
                            span,
                            flip_x,
                            dst_row + vx,
                            pal_base,
                            attr,
                            mark_prio,
                        );
                    }
                }
                vx += span;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_scroll2(
        &mut self,
        rgba: &mut [u8],
        gfx_chunky: &[u8],
        cfg: &GameConfig,
        scroll_x: i32,
        scroll_y: i32,
        rowscroll_en: bool,
        mark_prio: Option<&[u16; 4]>,
    ) {
        let base = self.base_word(cps_a::SCROLL2_BASE, 0x4000);
        let other_base = self.base_word(cps_a::OTHER_BASE, 0x0800);
        let rowscroll_offs = usize::from(self.cps_a_regs[cps_a::ROWSCROLL_OFFS]);
        let w = SCREEN_WIDTH as usize;
        let h = SCREEN_HEIGHT as usize;

        for vy in 0..h {
            let sy = vy as i32 + VIS_Y0;
            let row_sx = if rowscroll_en {
                let r_idx = ((sy as usize) + rowscroll_offs) & 0x3FF;
                let delta =
                    i32::from(self.gfxram.get(other_base + r_idx).copied().unwrap_or(0) as i16);
                scroll_x.wrapping_add(delta)
            } else {
                scroll_x
            };
            let map_y = (sy + scroll_y) & 0x3FF;
            let tile_row = (map_y >> 4) as usize;
            let fine_y = (map_y & 15) as usize;
            let row_part = (tile_row & 0x0F) + ((tile_row & 0x30) << 6);
            let dst_row = vy * w;

            let mut vx = 0usize;
            while vx < w {
                let map_x = (vx as i32 + VIS_X0 + row_sx) & 0x3FF;
                let tile_col = (map_x >> 4) as usize;
                let fine_x = (map_x & 15) as usize;
                let span = (16 - fine_x).min(w - vx);
                let tile_index = row_part + ((tile_col & 0x3F) << 4);
                let word_off = base + tile_index * 2;
                let raw_code = u32::from(self.gfxram.get(word_off).copied().unwrap_or(0));
                if let Some(mapped) = Self::map_gfx_code(cfg, gfx_type::SCROLL2, raw_code) {
                    let attr = self.gfxram.get(word_off + 1).copied().unwrap_or(0);
                    let flip_x = (attr & 0x20) != 0;
                    let flip_y = (attr & 0x40) != 0;
                    let py = if flip_y { 15 - fine_y } else { fine_y };
                    let row_byte_off = (mapped as usize) * 128 + py * 8;
                    if let Some(row_bytes) = gfx_chunky.get(row_byte_off..row_byte_off + 8) {
                        let pal_base = (usize::from(attr & 0x1F) + 0x40) << 4;
                        Self::draw_packed_span(
                            &self.palette,
                            &mut self.prio_buf,
                            rgba,
                            row_bytes,
                            16,
                            fine_x,
                            span,
                            flip_x,
                            dst_row + vx,
                            pal_base,
                            attr,
                            mark_prio,
                        );
                    }
                }
                vx += span;
            }
        }
    }

    fn render_scroll3(
        &mut self,
        rgba: &mut [u8],
        gfx_chunky: &[u8],
        cfg: &GameConfig,
        scroll_x: i32,
        scroll_y: i32,
        mark_prio: Option<&[u16; 4]>,
    ) {
        let base = self.base_word(cps_a::SCROLL3_BASE, 0x4000);
        let w = SCREEN_WIDTH as usize;
        let h = SCREEN_HEIGHT as usize;
        for vy in 0..h {
            let map_y = (vy as i32 + VIS_Y0 + scroll_y) & 0x7FF;
            let tile_row = (map_y >> 5) as usize;
            let fine_y = (map_y & 31) as usize;
            let row_part = (tile_row & 0x07) + ((tile_row & 0x38) << 6);
            let dst_row = vy * w;
            let mut vx = 0usize;
            while vx < w {
                let map_x = (vx as i32 + VIS_X0 + scroll_x) & 0x7FF;
                let tile_col = (map_x >> 5) as usize;
                let fine_x = (map_x & 31) as usize;
                let span = (32 - fine_x).min(w - vx);
                let tile_index = row_part + ((tile_col & 0x3F) << 3);
                let word_off = base + tile_index * 2;
                let raw_code = u32::from(self.gfxram.get(word_off).copied().unwrap_or(0) & 0x3FFF);
                if let Some(mapped) = Self::map_gfx_code(cfg, gfx_type::SCROLL3, raw_code) {
                    let attr = self.gfxram.get(word_off + 1).copied().unwrap_or(0);
                    let flip_x = (attr & 0x20) != 0;
                    let flip_y = (attr & 0x40) != 0;
                    let py = if flip_y { 31 - fine_y } else { fine_y };
                    let row_byte_off = (mapped as usize) * 512 + py * 16;
                    if let Some(row_bytes) = gfx_chunky.get(row_byte_off..row_byte_off + 16) {
                        let pal_base = (usize::from(attr & 0x1F) + 0x60) << 4;
                        Self::draw_packed_span(
                            &self.palette,
                            &mut self.prio_buf,
                            rgba,
                            row_bytes,
                            32,
                            fine_x,
                            span,
                            flip_x,
                            dst_row + vx,
                            pal_base,
                            attr,
                            mark_prio,
                        );
                    }
                }
                vx += span;
            }
        }
    }

    fn find_last_sprite_offset(&self, cfg: &GameConfig) -> i32 {
        let mut offset = 0usize;
        let captcommb_marker = (cfg.bootleg_kludge & 0x0F) == 3;
        while offset < OBJ_WORDS {
            if captcommb_marker {
                if self.buffered_obj[offset + 1] >= 0x8000 {
                    return (offset as i32) - 4;
                }
            } else if (self.buffered_obj[offset + 3] & 0xFF00) == 0xFF00 {
                return (offset as i32) - 4;
            }
            offset += 4;
        }
        (OBJ_WORDS as i32) - 4
    }

    fn render_sprites(&mut self, rgba: &mut [u8], gfx_chunky: &[u8], cfg: &GameConfig) {
        let last = self.find_last_sprite_offset(cfg);
        if last < 0 {
            return;
        }
        let reverse = (cfg.bootleg_kludge & 0x40) != 0;
        let mut idx: i32 = if reverse { last } else { 0 };
        let step: i32 = if reverse { -4 } else { 4 };
        let mut count = last;

        while count >= 0 {
            let base = idx as usize;
            let x = i32::from(self.buffered_obj[base]);
            let y = i32::from(self.buffered_obj[base + 1]);
            let raw_code = u32::from(self.buffered_obj[base + 2]);
            let attr = self.buffered_obj[base + 3];
            let col = usize::from(attr & 0x1F);
            let flip_x = (attr & 0x20) != 0;
            let flip_y = (attr & 0x40) != 0;

            if let Some(code) = Self::map_gfx_code(cfg, gfx_type::SPRITES, raw_code) {
                if (attr & 0xFF00) != 0 {
                    let nx = usize::from((attr >> 8) & 0x0F) + 1;
                    let ny = usize::from((attr >> 12) & 0x0F) + 1;
                    let code_hi = code & !0x0F;
                    for nys in 0..ny {
                        let sy = (y + (nys as i32) * 16) & 0x1FF;
                        let ty = if flip_y { ny - 1 - nys } else { nys };
                        for nxs in 0..nx {
                            let sx = (x + (nxs as i32) * 16) & 0x1FF;
                            let tx = if flip_x { nx - 1 - nxs } else { nxs };
                            let tile_code =
                                code_hi + ((code + tx as u32) & 0x0F) + 0x10 * (ty as u32);
                            self.draw_sprite_16x16(
                                rgba, gfx_chunky, tile_code, col, flip_x, flip_y, sx, sy,
                            );
                        }
                    }
                } else {
                    self.draw_sprite_16x16(
                        rgba,
                        gfx_chunky,
                        code,
                        col,
                        flip_x,
                        flip_y,
                        x & 0x1FF,
                        y & 0x1FF,
                    );
                }
            }

            idx += step;
            count -= 4;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprite_16x16(
        &mut self,
        rgba: &mut [u8],
        gfx_chunky: &[u8],
        code: u32,
        col: usize,
        flip_x: bool,
        flip_y: bool,
        sx: i32,
        sy: i32,
    ) {
        // Wrap around 512x512 sprite space: sprites near x=496..511 wrap onto left edge (not visible),
        // and sprites near x=48..63 partially enter the visible window x=64..447.
        let vx0 = sx - VIS_X0;
        let vy0 = sy - VIS_Y0;
        if vx0 >= SCREEN_WIDTH as i32 || vx0 <= -16 || vy0 >= SCREEN_HEIGHT as i32 || vy0 <= -16 {
            return;
        }
        let tile_base = (code as usize).saturating_mul(128);
        if tile_base + 128 > gfx_chunky.len() {
            return;
        }
        let pal_base = col << 4;
        let w = SCREEN_WIDTH as usize;

        let y_start = (-vy0).max(0) as usize;
        let y_end = (SCREEN_HEIGHT as i32 - vy0).min(16) as usize;
        let x_start = (-vx0).max(0) as usize;
        let x_end = (SCREEN_WIDTH as i32 - vx0).min(16) as usize;

        for ty in y_start..y_end {
            let py = if flip_y { 15 - ty } else { ty };
            let src_row = tile_base + py * 8;
            let dst_row = ((vy0 + ty as i32) as usize) * w;
            for tx in x_start..x_end {
                let px = if flip_x { 15 - tx } else { tx };
                let packed = gfx_chunky[src_row + (px >> 1)];
                let pen = (packed >> ((px & 1) << 2)) & 0x0F;
                if pen == 0x0F {
                    continue;
                }
                let p_idx = dst_row + (vx0 + tx as i32) as usize;
                // An opaque sprite pixel claims its place even where a high-priority layer pen
                // hides it, so earlier list entries stay in front (MAME `cps1_render_sprites`
                // with `prio_transpen`, whose mask implicitly includes the drawn mark).
                if self.prio_buf[p_idx] == 0 {
                    let color = self.palette[pal_base + usize::from(pen)];
                    let off = p_idx * 4;
                    rgba[off..off + 4].copy_from_slice(&color);
                }
                self.prio_buf[p_idx] = SPRITE_DRAWN;
            }
        }
    }
}

impl Stateful for Cps1Video {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CPSV", 1, |io, _| {
            self.gfxram.state(io);
            self.cps_a_regs.state(io);
            self.cps_b_regs.state(io);
            self.buffered_obj.state(io);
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
    use crate::cps1::config::DEFAULT_TEST_CONFIG;

    #[test]
    fn cps1_color_brightness_and_palette_page_skipping_match_hardware() {
        // Full brightness (F) + full white (FFF) -> (255, 255, 255, 255).
        assert_eq!(decode_cps1_color(0xFFFF), [255, 255, 255, 255]);
        // Zero brightness (0) + full white (FFF) -> 1/3 brightness = 85.
        assert_eq!(decode_cps1_color(0x0FFF), [85, 85, 85, 255]);

        let mut video = Cps1Video::new();
        // Put red at gfxram page 0 (word 0), green at gfxram page 2 (word 0x400).
        video.gfxram[0] = 0xFF00;
        video.gfxram[0x400] = 0xF0F0;
        // Palette control 0x0A (bits 1 and 3 set):
        // bit 0 skipped BEFORE first copy -> page 1 reads gfxram page 0;
        // bit 2 skipped AFTER first copy -> gfxram page 1 skipped, page 3 reads gfxram page 2!
        video.cps_b_regs[usize::from(DEFAULT_TEST_CONFIG.cpsb.palette_control / 2)] = 0x0A;
        video.write_cps_a(cps_a::PALETTE_BASE, 0x9000, &DEFAULT_TEST_CONFIG);

        assert_eq!(video.palette[0x200], [255, 0, 0, 255]);
        assert_eq!(video.palette[0x600], [0, 255, 0, 255]);
    }

    #[test]
    fn planar_to_chunky_decode_maps_all_four_bitplanes_msb_first() {
        // Pixel 0: all 4 planes 1 -> pen 15; Pixel 1: b0=1 only -> pen 1;
        // Pixel 2: b3=1 only -> pen 8; Pixel 7: b1=1, b2=1 -> pen 6.
        let planar = [0b1100_0000, 0b1000_0001, 0b1000_0001, 0b1010_0000];
        let chunky = decode_gfx_chunky(&planar);
        assert_eq!(chunky[0] & 0x0F, 15);
        assert_eq!(chunky[0] >> 4, 1);
        assert_eq!(chunky[1] & 0x0F, 8);
        assert_eq!(chunky[3] >> 4, 6);
    }
}
