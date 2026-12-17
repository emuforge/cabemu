//! Taito F3 TC0630FDP Display Processor video emulation (`taito_f3_video`).
//!
//! Audited against MAME `mame0289` `src/mame/taito/taito_f3_v.cpp` and `taito_f3.h`
//! (BSD-3-Clause).
//!
//! Features:
//! - 4 scrolling playfields (512x512 or 1024x512 extended mode), 4/5/6 bpp 16x16 tiles
//!   with per-line rowscroll, column scroll, alternate tilemaps, X/Y zoom, palette add,
//!   horizontal mosaic, and 4 hardware clip planes.
//! - 1 dynamic VRAM text layer (512x512, 8x8 4bpp characters in `charram` + `textram`).
//! - 1 dynamic Pivot pixel layer (512x256, 4bpp pixels in `pivot_ram`).
//! - Double-buffered zoomed sprite engine (`spriteram` 64 KiB, sprite lag 0/1/2 frames,
//!   16x16 4/5/6 bpp sprites, block/multi/palette-lock/jump/special-command opcodes).
//! - 8192-entry palette RAM supporting 24-bit `xRGB888` and 12-bit `RGB4440` games.
//! - Priority + alpha-blending span compositor using persistent scratch buffers.

use forge_state::{StateIo, Stateful};

use super::shared::{
    pal4_to_8, read_u8_from_u16, read_u8_from_u32, read_u16_from_u16, read_u16_from_u32,
    read_u32_from_u32, write_u8_to_u16, write_u8_to_u32, write_u16_to_u16, write_u16_to_u32,
    write_u32_to_u32,
};

/// Visible display width on Taito F3 (`320` pixels, `40 * 8`).
pub const F3_VISIBLE_W: usize = 320;
/// Active visible height in 232-line mode (`f3` default).
pub const F3_HEIGHT_232: usize = 232;
/// Active visible height in 224-line mode (`f3_224a`/`b`/`c`, `bubsympb`).
pub const F3_HEIGHT_224: usize = 224;
/// Total scanlines per frame (`32 * 8`).
pub const F3_TOTAL_LINES: usize = 256;

const PALETTE_ENTRIES: usize = 0x2000;
const SPRITE_BUF_WIDTH: usize = F3_VISIBLE_W;
const SPRITE_BUF_HEIGHT: usize = F3_TOTAL_LINES;

/// Per-game TC0630FDP hardware video configuration.
#[derive(Clone, Copy, Debug)]
pub struct F3VideoConfig {
    /// Extended 1024x512 playfield mode (`true`) vs 512x512 with alt tilemaps (`false`).
    pub extend: bool,
    /// Sprite buffer lag in frames (`0`, `1`, or `2`).
    pub sprite_lag: u8,
    /// `true` for early 12-bit palette games (`ringrage`, `arabianm`, `ridingf`, `spcinvdj`).
    pub palette_12bit: bool,
    /// Visible height (`224` or `232`) and top scanline offset (`31` or `24`).
    pub vis_height: usize,
    /// Top scanline offset in the 256-line raster (`24` for 232-line, `31` for 224-line).
    pub vis_top: usize,
    /// `true` for `bubsymphb`/`bubsymphba` 6bpp planar bootleg sprite ROM layout.
    pub bootleg_sprites: bool,
}

/// Latched horizontal clip plane (`0..3`).
#[derive(Clone, Copy, Default)]
struct ClipPlane {
    left: i32,
    right: i32,
}

impl ClipPlane {
    #[inline]
    fn set_upper(&mut self, l_hi: u16, r_hi: u16) {
        self.left = (self.left & 0xFF) | (i32::from(l_hi & 1) << 8);
        self.right = (self.right & 0xFF) | (i32::from(r_hi & 1) << 8);
    }

    #[inline]
    fn set_lower(&mut self, l_lo: u16, r_lo: u16) {
        self.left = (self.left & 0x100) | i32::from(l_lo & 0xFF);
        self.right = (self.right & 0x100) | i32::from(r_lo & 0xFF);
    }
}

/// Latched per-playfield line state.
#[derive(Clone, Copy)]
struct PfLineState {
    colscroll: u16,
    alt_tilemap: bool,
    rowscroll: u16,
    xscale: u8,
    yscale: u8,
    pal_add: u16,
    prio: u8,
    enable: bool,
    blend_mode: u8,
    clip_enable: u8,
    clip_inv: u8,
    clip_inv_mode: bool,
    x_sample_enable: bool,
}

impl Default for PfLineState {
    fn default() -> Self {
        Self {
            colscroll: 0,
            alt_tilemap: false,
            rowscroll: 0,
            xscale: 0,
            yscale: 0x80,
            pal_add: 0,
            prio: 0,
            enable: false,
            blend_mode: 0,
            clip_enable: 0,
            clip_inv: 0,
            clip_inv_mode: false,
            x_sample_enable: false,
        }
    }
}

/// Latched sprite priority group line state (`0..4`).
#[derive(Clone, Copy, Default)]
struct SpGroupLineState {
    prio: u8,
    blend_mode: u8,
    blend_select: u8,
}

/// Latched per-scanline state decoded from `line_ram`.
#[derive(Clone, Copy)]
struct LineState {
    pf: [PfLineState; 4],
    clip: [ClipPlane; 4],
    blend: [u8; 4],
    x_sample: usize,
    bg_palette: u16,
    pivot_ctrl: u8,
    pivot_prio: u8,
    pivot_enable: bool,
    pivot_blend_mode: u8,
    pivot_blend_sel: u8,
    pivot_clip_en: u8,
    pivot_clip_inv: u8,
    pivot_clip_inv_mode: bool,
    sp_enable: bool,
    sp_clip_en: u8,
    sp_clip_inv: u8,
    sp_clip_inv_mode: bool,
    sp_groups: [SpGroupLineState; 4],
}

impl Default for LineState {
    fn default() -> Self {
        Self {
            pf: [PfLineState::default(); 4],
            clip: [ClipPlane::default(); 4],
            blend: [8; 4],
            x_sample: 1,
            bg_palette: 0,
            pivot_ctrl: 0,
            pivot_prio: 0,
            pivot_enable: false,
            pivot_blend_mode: 0,
            pivot_blend_sel: 0,
            pivot_clip_en: 0,
            pivot_clip_inv: 0,
            pivot_clip_inv_mode: false,
            sp_enable: true,
            sp_clip_en: 0,
            sp_clip_inv: 0,
            sp_clip_inv_mode: false,
            sp_groups: [SpGroupLineState::default(); 4],
        }
    }
}

/// Packed sprite scratch pixel: palette index (`0..8191`, `0xFFFF` = empty) + priority group (`0..3`).
#[derive(Clone, Copy, Default)]
struct SpritePix {
    /// Palette index (`0..8191`), or `0xFFFF` if transparent.
    pal: u16,
    /// Sprite priority group (`0..=3`, from color bits `7..6`).
    group: u8,
}

/// Complete TC0630FDP video hardware state.
pub struct TaitoF3Video {
    cfg: F3VideoConfig,

    // Pre-decoded 6bpp ROM graphics (1 byte per pixel, 256 bytes per 16x16 tile)
    tile_gfx: Vec<u8>,
    tile_count: usize,
    sprite_gfx: Vec<u8>,
    sprite_count: usize,

    // CPU-accessible video RAMs
    /// 32 KiB palette RAM (`0x440000..=0x447FFF`, 8192 x `u32`).
    pub palette_ram: Vec<u32>,
    /// Pre-decoded RGBA8888 palette cache (`8192` entries).
    palette_rgba: Vec<[u8; 4]>,
    /// 64 KiB sprite RAM (`0x600000..=0x60FFFF`, 32768 x `u16`).
    pub spriteram: Vec<u16>,
    /// Delayed sprite RAM snapshots for 1- or 2-frame sprite lag.
    spriteram_lag: [Vec<u16>; 2],
    /// 48 KiB playfield RAM (`0x610000..=0x61BFFF`, 24576 x `u16`).
    pub pf_ram: Vec<u16>,
    /// 8 KiB text tilemap RAM (`0x61C000..=0x61DFFF`, 4096 x `u16`).
    pub textram: Vec<u16>,
    /// 8 KiB dynamic character tile RAM (`0x61E000..=0x61FFFF`, 4096 x `u16`).
    pub charram: Vec<u16>,
    /// 64 KiB line effects RAM (`0x620000..=0x62FFFF`, 32768 x `u16`).
    pub line_ram: Vec<u16>,
    /// 64 KiB pivot pixel RAM (`0x630000..=0x63FFFF`, 32768 x `u16`).
    pub pivot_ram: Vec<u16>,
    /// Playfield scroll & control registers (`0x660000..=0x66000F`, 8 words).
    pub control_0: [u16; 8],
    /// VRAM/Pivot scroll & extended-mode control (`0x660010..=0x66001F`, 8 words).
    pub control_1: [u16; 8],

    // Dynamic runtime flags & persistent scratch buffers
    flipscreen: bool,
    sprite_bank: usize,
    sprite_extra_planes: u8,
    sprite_trails: bool,
    /// Persistent full-frame sprite buffer (`320 * 256`).
    sprite_buf: Vec<SpritePix>,
    /// Persistent per-scanline layer scratch buffers (priority, color, blend mode, blend select).
    scan_rgba: Vec<[u8; 4]>,
    scan_prio: Vec<u8>,
    scan_blend: Vec<u8>,
    /// Final visible RGBA framebuffer (`320 * vis_height * 4`).
    pub fb: Vec<u8>,
}

impl TaitoF3Video {
    /// Creates and initializes the F3 display processor, pre-decoding tile & sprite ROMs.
    #[must_use]
    pub fn new(
        cfg: F3VideoConfig,
        tile_lo: &[u8],
        tile_hi: &[u8],
        spr_lo: &[u8],
        spr_hi: &[u8],
    ) -> Self {
        let (tile_gfx, tile_count) = decode_packed_6bpp(tile_lo, tile_hi);
        let (sprite_gfx, sprite_count) = if cfg.bootleg_sprites {
            decode_bubsympb_sprites(spr_lo)
        } else {
            decode_packed_6bpp(spr_lo, spr_hi)
        };

        Self {
            cfg,
            tile_gfx,
            tile_count,
            sprite_gfx,
            sprite_count,
            palette_ram: vec![0u32; PALETTE_ENTRIES],
            palette_rgba: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            spriteram: vec![0u16; 0x8000],
            spriteram_lag: [vec![0u16; 0x8000], vec![0u16; 0x8000]],
            pf_ram: vec![0u16; 0x6000],
            textram: vec![0u16; 0x1000],
            charram: vec![0u16; 0x1000],
            line_ram: vec![0u16; 0x8000],
            pivot_ram: vec![0u16; 0x8000],
            control_0: [0; 8],
            control_1: [0; 8],
            flipscreen: false,
            sprite_bank: 0,
            sprite_extra_planes: 3,
            sprite_trails: false,
            sprite_buf: vec![
                SpritePix { pal: 0xFFFF, group: 0 };
                SPRITE_BUF_WIDTH * SPRITE_BUF_HEIGHT
            ],
            scan_rgba: vec![[0, 0, 0, 0xFF]; F3_VISIBLE_W],
            scan_prio: vec![0; F3_VISIBLE_W],
            scan_blend: vec![0; F3_VISIBLE_W],
            fb: vec![0u8; F3_VISIBLE_W * cfg.vis_height * 4],
        }
    }

    /// Resets all volatile video RAMs and registers.
    pub fn reset(&mut self) {
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.spriteram.fill(0);
        self.spriteram_lag[0].fill(0);
        self.spriteram_lag[1].fill(0);
        self.pf_ram.fill(0);
        self.textram.fill(0);
        self.charram.fill(0);
        self.line_ram.fill(0);
        self.pivot_ram.fill(0);
        self.control_0.fill(0);
        self.control_1.fill(0);
        self.flipscreen = false;
        self.sprite_bank = 0;
        self.sprite_extra_planes = 3;
        self.sprite_trails = false;
        self.sprite_buf.fill(SpritePix { pal: 0xFFFF, group: 0 });
        self.fb.fill(0);
    }

    /// Returns `(width, height)` of the visible RGBA framebuffer.
    #[inline]
    #[must_use]
    pub const fn visible_size(&self) -> (u32, u32) {
        (F3_VISIBLE_W as u32, self.cfg.vis_height as u32)
    }

    /// Updates the cached RGBA entry for palette index `idx`.
    #[inline]
    fn update_palette_entry(&mut self, idx: usize) {
        if idx >= PALETTE_ENTRIES {
            return;
        }
        let color = self.palette_ram[idx];
        let rgba = if self.cfg.palette_12bit {
            let r = pal4_to_8(((color >> 12) & 0x0F) as u8);
            let g = pal4_to_8(((color >> 8) & 0x0F) as u8);
            let b = pal4_to_8(((color >> 4) & 0x0F) as u8);
            [r, g, b, 0xFF]
        } else {
            let r = ((color >> 16) & 0xFF) as u8;
            let g = ((color >> 8) & 0xFF) as u8;
            let b = (color & 0xFF) as u8;
            [r, g, b, 0xFF]
        };
        self.palette_rgba[idx] = rgba;
    }

    // -----------------------------------------------------------------------
    // Fast CPU memory access helpers (byte, word, long)
    // -----------------------------------------------------------------------

    /// Reads a byte from palette RAM (`0x440000..=0x447FFF`).
    #[inline]
    #[must_use]
    pub fn read_palette_u8(&self, off: usize) -> u8 {
        read_u8_from_u32(&self.palette_ram, off)
    }
    /// Reads a `u16` from palette RAM.
    #[inline]
    #[must_use]
    pub fn read_palette_u16(&self, off: usize) -> u16 {
        read_u16_from_u32(&self.palette_ram, off)
    }
    /// Reads a `u32` from palette RAM.
    #[inline]
    #[must_use]
    pub fn read_palette_u32(&self, off: usize) -> u32 {
        read_u32_from_u32(&self.palette_ram, off)
    }
    /// Writes a byte to palette RAM.
    #[inline]
    pub fn write_palette_u8(&mut self, off: usize, val: u8) {
        write_u8_to_u32(&mut self.palette_ram, off, val);
        self.update_palette_entry(off >> 2);
    }
    /// Writes a `u16` to palette RAM.
    #[inline]
    pub fn write_palette_u16(&mut self, off: usize, val: u16) {
        write_u16_to_u32(&mut self.palette_ram, off, val);
        self.update_palette_entry(off >> 2);
    }
    /// Writes a `u32` to palette RAM.
    #[inline]
    pub fn write_palette_u32(&mut self, off: usize, val: u32) {
        write_u32_to_u32(&mut self.palette_ram, off, val);
        self.update_palette_entry(off >> 2);
    }

    /// Reads a byte from a video `u16` RAM region.
    #[inline]
    #[must_use]
    pub fn read_ram_u8(ram: &[u16], off: usize) -> u8 {
        read_u8_from_u16(ram, off)
    }
    /// Writes a byte to a video `u16` RAM region.
    #[inline]
    pub fn write_ram_u8(ram: &mut [u16], off: usize, val: u8) {
        write_u8_to_u16(ram, off, val);
    }
    /// Reads a `u16` from a video `u16` RAM region.
    #[inline]
    #[must_use]
    pub fn read_ram_u16(ram: &[u16], off: usize) -> u16 {
        read_u16_from_u16(ram, off)
    }
    /// Writes a `u16` to a video `u16` RAM region.
    #[inline]
    pub fn write_ram_u16(ram: &mut [u16], off: usize, val: u16) {
        write_u16_to_u16(ram, off, val);
    }

    // -----------------------------------------------------------------------
    // Line RAM decoder (audited against MAME read_line_ram)
    // -----------------------------------------------------------------------

    #[inline]
    fn latched_addr(&self, y: usize, section: usize, subsection: usize) -> Option<usize> {
        let latches = self.line_ram[section * 0x100 + y];
        let base = 0x2000 + section * 0x800 + subsection * 0x100;
        if (latches & (1 << (subsection + 4))) != 0 {
            Some(base + 0x400 + y)
        } else if (latches & (1 << subsection)) != 0 {
            Some(base + y)
        } else {
            None
        }
    }

    fn update_line_state(&self, line: &mut LineState, y: usize) {
        let extend = self.cfg.extend || (self.control_1[7] & 0x0080) != 0;

        // 0x4000: colscroll + alt tilemap + clip upper bits
        for i in 2..4 {
            if let Some(w_idx) = self.latched_addr(y, 0, i) {
                let col = self.line_ram[w_idx];
                line.pf[i].colscroll = col & 0x01FF;
                line.pf[i].alt_tilemap = !extend && (col & 0x0200) != 0;
                let c0 = 2 * (i - 2);
                line.clip[c0].set_upper((col >> 12) & 1, (col >> 13) & 1);
                line.clip[c0 + 1].set_upper((col >> 14) & 1, (col >> 15) & 1);
            }
        }

        // 0x5000: clip plane lower bits
        for (i, cp) in line.clip.iter_mut().enumerate() {
            if let Some(w_idx) = self.latched_addr(y, 1, i) {
                let v = self.line_ram[w_idx];
                cp.set_lower(v & 0xFF, v >> 8);
            }
        }

        // 0x6000: sprite blend modes + pivot control, blend weights, mosaic, bg palette
        if let Some(w_idx) = self.latched_addr(y, 2, 0) {
            let v = self.line_ram[w_idx];
            line.pivot_blend_sel = ((v >> 9) & 1) as u8;
            line.pivot_ctrl = (v >> 8) as u8;
            for (g, grp) in line.sp_groups.iter_mut().enumerate() {
                grp.blend_mode = ((v >> (g * 2)) & 3) as u8;
            }
        }
        if let Some(w_idx) = self.latched_addr(y, 2, 1) {
            let v = self.line_ram[w_idx];
            for (idx, b) in line.blend.iter_mut().enumerate() {
                let a = ((v >> (4 * idx)) & 0x0F) as u8;
                *b = (0x0F - a).min(8);
            }
        }
        if let Some(w_idx) = self.latched_addr(y, 2, 2) {
            let v = self.line_ram[w_idx];
            line.x_sample = (16 - usize::from((v >> 4) & 0x0F)).max(1);
            for (pf, p) in line.pf.iter_mut().enumerate() {
                p.x_sample_enable = (v & (1 << pf)) != 0;
            }
        }
        if let Some(w_idx) = self.latched_addr(y, 2, 3) {
            line.bg_palette = self.line_ram[w_idx] & 0x1FFF;
        }

        // 0x7000: VRAM/pivot & sprite mixing / priority
        if let Some(w_idx) = self.latched_addr(y, 3, 1) {
            let v = self.line_ram[w_idx];
            line.pivot_prio = (v & 0x0F) as u8;
            line.pivot_clip_inv = ((v >> 4) & 0x0F) as u8;
            line.pivot_clip_en = ((v >> 8) & 0x0F) as u8;
            line.pivot_clip_inv_mode = (v & 0x1000) != 0;
            line.pivot_enable = (v & 0x2000) != 0;
            line.pivot_blend_mode = ((v >> 14) & 3) as u8;
        }
        if let Some(w_idx) = self.latched_addr(y, 3, 2) {
            let v = self.line_ram[w_idx];
            line.sp_clip_inv = (v & 0x0F) as u8;
            line.sp_clip_en = ((v >> 4) & 0x0F) as u8;
            line.sp_clip_inv_mode = (v & 0x0100) != 0;
            line.sp_enable = (v & 0x0200) != 0;
            for (g, grp) in line.sp_groups.iter_mut().enumerate() {
                grp.blend_select = ((v >> (12 + g)) & 1) as u8;
            }
        }
        if let Some(w_idx) = self.latched_addr(y, 3, 3) {
            let v = self.line_ram[w_idx];
            for (g, grp) in line.sp_groups.iter_mut().enumerate() {
                grp.prio = ((v >> (g * 4)) & 0x0F) as u8;
            }
        }

        // 0x8000: Playfield X/Y scale (note PF1 and PF3 Y-scale are swapped on hardware!)
        for i in 0..4 {
            if let Some(w_idx) = self.latched_addr(y, 4, i) {
                let v = self.line_ram[w_idx];
                line.pf[i].xscale = (v >> 8) as u8;
                let y_target = match i {
                    1 => 3,
                    3 => 1,
                    _ => i,
                };
                line.pf[y_target].yscale = (v & 0xFF) as u8;
            }
        }

        // 0x9000: Playfield palette add
        for (i, pf) in line.pf.iter_mut().enumerate() {
            if let Some(w_idx) = self.latched_addr(y, 5, i) {
                pf.pal_add = self.line_ram[w_idx];
            }
        }

        // 0xA000: Playfield rowscroll
        for (i, pf) in line.pf.iter_mut().enumerate() {
            if let Some(w_idx) = self.latched_addr(y, 6, i) {
                pf.rowscroll = self.line_ram[w_idx];
            }
        }

        // 0xB000: Playfield mixing info
        for (i, pf) in line.pf.iter_mut().enumerate() {
            if let Some(w_idx) = self.latched_addr(y, 7, i) {
                let v = self.line_ram[w_idx];
                pf.prio = (v & 0x0F) as u8;
                pf.clip_inv = ((v >> 4) & 0x0F) as u8;
                pf.clip_enable = ((v >> 8) & 0x0F) as u8;
                pf.clip_inv_mode = (v & 0x1000) != 0;
                pf.enable = (v & 0x2000) != 0;
                pf.blend_mode = ((v >> 14) & 3) as u8;
            }
        }
    }

    // -----------------------------------------------------------------------
    // Clip test helper
    // -----------------------------------------------------------------------

    #[inline]
    fn is_clipped(x: i32, clip: &[ClipPlane; 4], enable: u8, inv: u8, inv_mode: bool) -> bool {
        if enable == 0 {
            return false;
        }
        let scr_x = x + 48;
        for (c, cp) in clip.iter().enumerate() {
            if (enable & (1 << c)) == 0 {
                continue;
            }
            let inside = scr_x >= cp.left && scr_x <= cp.right;
            let inverted = ((inv & (1 << c)) != 0) == inv_mode;
            let blocked = if inverted { !inside } else { inside };
            if blocked {
                return true;
            }
        }
        false
    }

    // -----------------------------------------------------------------------
    // Sprite list parser & rasterizer
    // -----------------------------------------------------------------------

    /// Captures the current sprite RAM into the lag pipeline at VBlank.
    pub fn vblank_latch_sprites(&mut self) {
        if self.cfg.sprite_lag >= 2 {
            let [lag0, lag1] = &mut self.spriteram_lag;
            lag1.copy_from_slice(lag0);
            lag0.copy_from_slice(&self.spriteram);
        } else if self.cfg.sprite_lag == 1 {
            self.spriteram_lag[0].copy_from_slice(&self.spriteram);
        }
    }

    fn render_sprites(&mut self) {
        if self.sprite_count == 0 {
            self.sprite_buf.fill(SpritePix { pal: 0xFFFF, group: 0 });
            return;
        }

        let sprite_lag = self.cfg.sprite_lag;
        let ram_len = match sprite_lag {
            2 => self.spriteram_lag[1].len(),
            1 => self.spriteram_lag[0].len(),
            _ => self.spriteram.len(),
        };

        if !self.sprite_trails {
            self.sprite_buf.fill(SpritePix { pal: 0xFFFF, group: 0 });
        }

        let mut global_x = 0i32;
        let mut global_y = 0i32;
        let mut subglobal_x = 0i32;
        let mut subglobal_y = 0i32;
        let mut block_x = 0i32;
        let mut block_y = 0i32;
        let mut block_zoom_x = 0x100i32;
        let mut block_zoom_y = 0x100i32;
        let mut locked_color = 0u16;
        let mut bank_base = self.sprite_bank * 0x4000;
        let mut idx = 0usize;
        let mut steps = 0usize;

        while idx < 1024 && steps < 1024 {
            steps += 1;
            let base = bank_base + idx * 8;
            if base + 7 >= ram_len {
                break;
            }
            let src_ram: &[u16] = match sprite_lag {
                2 => &self.spriteram_lag[1],
                1 => &self.spriteram_lag[0],
                _ => &self.spriteram,
            };
            let w0 = src_ram[base];
            let w1 = src_ram[base + 1];
            let w2 = src_ram[base + 2];
            let w3 = src_ram[base + 3];
            let w4 = src_ram[base + 4];
            let w5 = src_ram[base + 5];
            let w6 = src_ram[base + 6];

            // Jump command in word 6
            if (w6 & 0x8000) != 0 {
                let target = usize::from(w6 & 0x03FF);
                if target == idx {
                    break;
                }
                idx = target;
                continue;
            }

            // Special command in word 3 bit 15
            if (w3 & 0x8000) != 0 {
                self.flipscreen = (w5 & 0x2000) != 0;
                self.sprite_extra_planes = ((w5 >> 8) & 0x03) as u8;
                self.sprite_trails = (w5 & 0x0002) != 0;
                self.sprite_bank = usize::from(w5 & 0x0001);
                bank_base = self.sprite_bank * 0x4000;
                idx += 1;
                continue;
            }

            let raw_x = sign_extend_12(w2 & 0x0FFF);
            let raw_y = sign_extend_12(w3 & 0x0FFF);

            // Global / subglobal scroll set
            let set_scroll = (w2 >> 12) & 0x03;
            if set_scroll == 1 {
                global_x = raw_x;
                global_y = raw_y;
            } else if set_scroll == 2 {
                subglobal_x = raw_x;
                subglobal_y = raw_y;
            }

            let zoom_x = (256 - i32::from(w1 & 0x00FF)).max(1);
            let zoom_y = (256 - i32::from((w1 >> 8) & 0x00FF)).max(1);

            let multi = (w4 & 0x0800) != 0;
            let block_ctrl = (w4 >> 12) & 0x0F;
            let ignore_scroll = (w2 >> 14) & 0x03;

            let (sx, sy, eff_zx, eff_zy) = if !multi {
                let mut x = raw_x;
                let mut y = raw_y;
                if (ignore_scroll & 1) == 0 {
                    x += global_x;
                    y += global_y;
                }
                if (ignore_scroll & 2) == 0 {
                    x += subglobal_x;
                    y += subglobal_y;
                }
                block_x = x;
                block_y = y;
                block_zoom_x = zoom_x;
                block_zoom_y = zoom_y;
                (x, y, zoom_x, zoom_y)
            } else {
                let step_x = ((16 * block_zoom_x) >> 8).max(1);
                let step_y = ((16 * block_zoom_y) >> 8).max(1);
                match block_ctrl & 0x03 {
                    1 => block_x += step_x,
                    2 => block_y += step_y,
                    3 => {
                        block_x += step_x;
                        block_y += step_y;
                    }
                    _ => {
                        block_x += raw_x;
                        block_y += raw_y;
                    }
                }
                (block_x, block_y, block_zoom_x, block_zoom_y)
            };

            let color = if (w4 & 0x0400) != 0 {
                locked_color
            } else {
                locked_color = w4 & 0x00FF;
                locked_color
            };

            let tile_code = (usize::from(w5 & 0x0001) << 16) | usize::from(w0);
            if tile_code != 0 && self.sprite_count > 0 {
                let flipx = (w4 & 0x0100) != 0;
                let flipy = (w4 & 0x0200) != 0;
                let group = ((color >> 6) & 0x03) as u8;
                let pal_base = (0x1000u16 + (color << 4)) & 0x1FFF;
                let pen_mask: u8 = match self.sprite_extra_planes {
                    0 => 0x0F,
                    1 => 0x1F,
                    _ => 0x3F,
                };
                self.draw_sprite_tile(
                    tile_code % self.sprite_count,
                    sx - 46,
                    sy,
                    eff_zx,
                    eff_zy,
                    flipx,
                    flipy,
                    pal_base,
                    group,
                    pen_mask,
                );
            }

            idx += 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sprite_tile(
        &mut self,
        tile: usize,
        sx: i32,
        sy: i32,
        zoom_x: i32,
        zoom_y: i32,
        flipx: bool,
        flipy: bool,
        pal_base: u16,
        group: u8,
        pen_mask: u8,
    ) {
        let dst_w = ((16 * zoom_x) >> 8).clamp(1, 256);
        let dst_h = ((16 * zoom_y) >> 8).clamp(1, 256);

        // Offscreen culling
        if sx + dst_w <= 0
            || sx >= SPRITE_BUF_WIDTH as i32
            || sy + dst_h <= 0
            || sy >= SPRITE_BUF_HEIGHT as i32
        {
            return;
        }

        let x_start = (-sx).max(0);
        let x_end = (SPRITE_BUF_WIDTH as i32 - sx).min(dst_w);
        let y_start = (-sy).max(0);
        let y_end = (SPRITE_BUF_HEIGHT as i32 - sy).min(dst_h);

        // Stack-allocated horizontal texture LUT (zero heap allocation)
        let mut tx_lut = [0u8; 256];
        let step_x = (16 << 16) / dst_w;
        for dx in x_start..x_end {
            let mut tx = ((dx * step_x) >> 16).min(15) as u8;
            if flipx {
                tx = 15 - tx;
            }
            tx_lut[dx as usize] = tx;
        }

        let tile_off = tile * 256;
        let step_y = (16 << 16) / dst_h;
        for dy in y_start..y_end {
            let mut ty = ((dy * step_y) >> 16).min(15) as usize;
            if flipy {
                ty = 15 - ty;
            }
            let src_row = &self.sprite_gfx[tile_off + ty * 16..tile_off + ty * 16 + 16];
            let dst_y = (sy + dy) as usize;
            let dst_row =
                &mut self.sprite_buf[dst_y * SPRITE_BUF_WIDTH..(dst_y + 1) * SPRITE_BUF_WIDTH];
            for dx in x_start..x_end {
                let raw_pix = src_row[usize::from(tx_lut[dx as usize])];
                let pix = raw_pix & pen_mask;
                if pix != 0 {
                    let px = (sx + dx) as usize;
                    dst_row[px] = SpritePix { pal: (pal_base | u16::from(pix)) & 0x1FFF, group };
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Full-frame span compositor
    // -----------------------------------------------------------------------

    /// Renders a complete visible frame into `self.fb`.
    pub fn render_frame(&mut self) {
        self.render_sprites();

        let extend = self.cfg.extend || (self.control_1[7] & 0x0080) != 0;
        let pf_w_tiles: usize = if extend { 64 } else { 32 };
        let pf_w_px_mask: usize = pf_w_tiles * 16 - 1;
        let pf_h_px_mask: usize = 32 * 16 - 1;
        let pf_words_per_map: usize = pf_w_tiles * 32 * 2;

        let mut line = LineState::default();
        let vis_top = self.cfg.vis_top;
        let vis_h = self.cfg.vis_height;

        for y_scan in 0..F3_TOTAL_LINES {
            let y_line = if self.flipscreen { F3_TOTAL_LINES - 1 - y_scan } else { y_scan };
            self.update_line_state(&mut line, y_line);

            if y_scan < vis_top || y_scan >= vis_top + vis_h {
                continue;
            }
            let out_y = y_scan - vis_top;

            // Fill scanline with background color
            let bg_rgba = self.palette_rgba[usize::from(line.bg_palette) & 0x1FFF];
            self.scan_rgba.fill(bg_rgba);
            self.scan_prio.fill(0);
            self.scan_blend.fill(0);

            // Composite the 4 playfields
            for pf in 0..4 {
                let pfs = line.pf[pf];
                if !pfs.enable || self.tile_count == 0 {
                    continue;
                }
                let tmap_idx = if !extend && pfs.alt_tilemap && pf >= 2 { pf + 4 } else { pf };
                let map_base = tmap_idx * pf_words_per_map;
                if map_base + pf_words_per_map > self.pf_ram.len() {
                    continue;
                }

                let scroll_x =
                    i32::from(self.control_0[pf] as i16) + i32::from(pfs.rowscroll as i16) + 46;
                let scroll_y = i32::from(self.control_0[4 + pf] as i16) + i32::from(pfs.colscroll);
                let y_scale = if pfs.yscale == 0 { 0x80 } else { i32::from(pfs.yscale) };
                let x_step = (256 - i32::from(pfs.xscale)).max(1);
                let src_y = ((scroll_y + ((y_line as i32 * y_scale) >> 7)) as usize) & pf_h_px_mask;
                let tile_row_base = map_base + (src_y >> 4) * pf_w_tiles * 2;
                let ty_in_tile = src_y & 15;
                let mosaic = if pfs.x_sample_enable { line.x_sample } else { 1 };

                let mut src_x_fp = scroll_x << 8;
                for x in 0..F3_VISIBLE_W {
                    if Self::is_clipped(
                        x as i32,
                        &line.clip,
                        pfs.clip_enable,
                        pfs.clip_inv,
                        pfs.clip_inv_mode,
                    ) {
                        src_x_fp += x_step;
                        continue;
                    }
                    let sx = if mosaic > 1 {
                        let q = x - (x % mosaic);
                        ((scroll_x << 8) + (q as i32) * x_step) >> 8
                    } else {
                        src_x_fp >> 8
                    };
                    src_x_fp += x_step;

                    let ux = (sx as usize) & pf_w_px_mask;
                    let tx_tile = ux >> 4;
                    let entry = tile_row_base + tx_tile * 2;
                    let attr = self.pf_ram[entry];
                    let code = usize::from(self.pf_ram[entry + 1]) % self.tile_count;
                    if code == 0 {
                        continue;
                    }
                    let flipx = (attr & 0x4000) != 0;
                    let flipy = (attr & 0x8000) != 0;
                    let px_in_tile = if flipx { 15 - (ux & 15) } else { ux & 15 };
                    let py_in_tile = if flipy { 15 - ty_in_tile } else { ty_in_tile };
                    let extra_planes = ((attr >> 10) & 0x03) as u8;
                    let pen_mask = match extra_planes {
                        0 => 0x0F,
                        1 => 0x1F,
                        _ => 0x3F,
                    };
                    let pix = self.tile_gfx[code * 256 + py_in_tile * 16 + px_in_tile] & pen_mask;
                    if pix == 0 {
                        continue;
                    }

                    let pal_code = (attr & 0x01FF).wrapping_add(pfs.pal_add >> 4);
                    let pal_idx = ((pal_code << 4) | u16::from(pix)) & 0x1FFF;
                    let blend_sel = ((attr >> 9) & 1) as u8;
                    self.composite_pixel(
                        x,
                        pfs.prio,
                        pfs.blend_mode,
                        blend_sel,
                        self.palette_rgba[usize::from(pal_idx)],
                        &line.blend,
                    );
                }
            }

            // Composite VRAM text / Pivot pixel layer
            if line.pivot_enable {
                let vx_scroll = usize::from(self.control_1[4].wrapping_add(46));
                let vy_scroll = usize::from(self.control_1[5]);
                let use_pixel = (line.pivot_ctrl & 0x20) != 0;
                let src_y = (vy_scroll + y_line) & 0x1FF;

                for x in 0..F3_VISIBLE_W {
                    if Self::is_clipped(
                        x as i32,
                        &line.clip,
                        line.pivot_clip_en,
                        line.pivot_clip_inv,
                        line.pivot_clip_inv_mode,
                    ) {
                        continue;
                    }
                    let ux = (vx_scroll + x) & 0x1FF;
                    let t_entry = ((src_y >> 3) << 6) | (ux >> 3);
                    let vram_tile = self.textram[t_entry & 0x0FFF];
                    let pal_code = (vram_tile >> 9) & 0x3F;
                    let flipx = (vram_tile & 0x0100) != 0;
                    let flipy = (vram_tile & 0x8000) != 0;

                    let pix = if use_pixel {
                        let py = src_y & 0xFF;
                        let px_in = if flipx { 7 - (ux & 7) } else { ux & 7 };
                        let py_in = if flipy { 7 - (py & 7) } else { py & 7 };
                        let col_tile = ((ux >> 3) << 5) | (py >> 3);
                        let word_off = col_tile * 16 + py_in * 2 + (px_in >> 2);
                        let w = self.pivot_ram[word_off & 0x7FFF];
                        let shift = (px_in & 3) * 4;
                        ((w >> shift) & 0x0F) as u8
                    } else {
                        let ch = usize::from(vram_tile & 0xFF);
                        if ch == 0 {
                            0
                        } else {
                            let px_in = if flipx { 7 - (ux & 7) } else { ux & 7 };
                            let py_in = if flipy { 7 - (src_y & 7) } else { src_y & 7 };
                            let word_off = ch * 16 + py_in * 2 + (px_in >> 2);
                            let w = self.charram[word_off & 0x0FFF];
                            let shift = (px_in & 3) * 4;
                            ((w >> shift) & 0x0F) as u8
                        }
                    };

                    if pix != 0 {
                        let pal_idx = ((pal_code << 4) | u16::from(pix)) & 0x1FFF;
                        self.composite_pixel(
                            x,
                            line.pivot_prio,
                            line.pivot_blend_mode,
                            line.pivot_blend_sel,
                            self.palette_rgba[usize::from(pal_idx)],
                            &line.blend,
                        );
                    }
                }
            }

            // Composite sprite scanline
            if line.sp_enable {
                let sp_base = y_line * SPRITE_BUF_WIDTH;
                for x in 0..SPRITE_BUF_WIDTH {
                    let sp = self.sprite_buf[sp_base + x];
                    if sp.pal == 0xFFFF {
                        continue;
                    }
                    if Self::is_clipped(
                        x as i32,
                        &line.clip,
                        line.sp_clip_en,
                        line.sp_clip_inv,
                        line.sp_clip_inv_mode,
                    ) {
                        continue;
                    }
                    let grp = line.sp_groups[usize::from(sp.group & 3)];
                    let rgba = self.palette_rgba[usize::from(sp.pal & 0x1FFF)];
                    self.composite_pixel(
                        x,
                        grp.prio,
                        grp.blend_mode,
                        grp.blend_select,
                        rgba,
                        &line.blend,
                    );
                }
            }

            // Emit final RGBA scanline using chunked slice copy
            let dst_row = &mut self.fb[out_y * F3_VISIBLE_W * 4..(out_y + 1) * F3_VISIBLE_W * 4];
            let dst_px = dst_row.as_chunks_mut::<4>().0;
            dst_px.copy_from_slice(&self.scan_rgba);
        }
    }

    #[inline(always)]
    fn composite_pixel(
        &mut self,
        x: usize,
        prio: u8,
        blend_mode: u8,
        blend_sel: u8,
        src: [u8; 4],
        blend_vals: &[u8; 4],
    ) {
        let cur_prio = self.scan_prio[x];
        if prio < cur_prio {
            return;
        }
        if blend_mode == 1 || blend_mode == 2 {
            // Alpha blend using the selected 0..=8 F3 blend weights.
            let dst = self.scan_rgba[x];
            let (s_idx, d_idx) = if blend_mode == 1 {
                (2 + usize::from(blend_sel & 1), usize::from(blend_sel & 1))
            } else {
                (usize::from(blend_sel & 1), 2 + usize::from(blend_sel & 1))
            };
            let sw = u16::from(blend_vals[s_idx]);
            let dw = u16::from(blend_vals[d_idx]);
            let r = ((u16::from(src[0]) * sw + u16::from(dst[0]) * dw) >> 3).min(255) as u8;
            let g = ((u16::from(src[1]) * sw + u16::from(dst[1]) * dw) >> 3).min(255) as u8;
            let b = ((u16::from(src[2]) * sw + u16::from(dst[2]) * dw) >> 3).min(255) as u8;
            self.scan_rgba[x] = [r, g, b, 0xFF];
            self.scan_prio[x] = prio;
            self.scan_blend[x] = blend_mode;
        } else {
            self.scan_rgba[x] = src;
            self.scan_prio[x] = prio;
            self.scan_blend[x] = 0;
        }
    }
}

impl Stateful for TaitoF3Video {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"F3VD", 1, |io, _| {
            self.palette_ram.state(io);
            self.spriteram.state(io);
            self.spriteram_lag[0].state(io);
            self.spriteram_lag[1].state(io);
            self.pf_ram.state(io);
            self.textram.state(io);
            self.charram.state(io);
            self.line_ram.state(io);
            self.pivot_ram.state(io);
            for w in &mut self.control_0 {
                w.state(io);
            }
            for w in &mut self.control_1 {
                w.state(io);
            }
            self.flipscreen.state(io);
            let mut sbank = self.sprite_bank as u8;
            sbank.state(io);
            self.sprite_bank = usize::from(sbank & 1);
            self.sprite_extra_planes.state(io);
            self.sprite_trails.state(io);

            if io.loading() {
                for i in 0..PALETTE_ENTRIES {
                    self.update_palette_entry(i);
                }
            }
        });
    }
}

// ---------------------------------------------------------------------------
// ROM graphics decoders
// ---------------------------------------------------------------------------

#[inline]
const fn sign_extend_12(v: u16) -> i32 {
    if (v & 0x0800) != 0 { (v | 0xF000) as i16 as i32 } else { v as i32 }
}

/// Decodes standard F3 16x16 6bpp graphics from packed 4bpp low + packed 2bpp high ROMs.
fn decode_packed_6bpp(lo: &[u8], hi: &[u8]) -> (Vec<u8>, usize) {
    let tiles = lo.len() / 128;
    if tiles == 0 {
        return (Vec::new(), 0);
    }
    let mut out = vec![0u8; tiles * 256];
    let hi_tiles = hi.len() / 64;
    for t in 0..tiles {
        let lo_base = t * 128;
        let out_base = t * 256;
        for row in 0..16 {
            let r_lo = lo_base + row * 8;
            let r_out = out_base + row * 16;
            for b in 0..8 {
                let byte = lo[r_lo + b];
                out[r_out + b * 2] = byte & 0x0F;
                out[r_out + b * 2 + 1] = byte >> 4;
            }
        }
        if t < hi_tiles {
            let hi_base = t * 64;
            for row in 0..16 {
                let r_hi = hi_base + row * 4;
                let r_out = out_base + row * 16;
                for b in 0..4 {
                    let byte = hi[r_hi + b];
                    out[r_out + b * 4] |= (byte & 0x03) << 4;
                    out[r_out + b * 4 + 1] |= ((byte >> 2) & 0x03) << 4;
                    out[r_out + b * 4 + 2] |= ((byte >> 4) & 0x03) << 4;
                    out[r_out + b * 4 + 3] |= ((byte >> 6) & 0x03) << 4;
                }
            }
        }
    }
    (out, tiles)
}

/// Decodes `bubsymphb`/`bubsymphba` 16x16 6bpp planar bootleg sprite ROMs.
fn decode_bubsympb_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
    let plane_bytes = rom.len() / 6;
    let tiles = plane_bytes / 32;
    if tiles == 0 {
        return (Vec::new(), 0);
    }
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        let out_base = t * 256;
        for p in 0..6 {
            let p_base = p * plane_bytes + t * 32;
            let bit = 1u8 << p;
            for row in 0..16 {
                let w = u16::from_be_bytes([rom[p_base + row * 2], rom[p_base + row * 2 + 1]]);
                let r_out = out_base + row * 16;
                for x in 0..16 {
                    if (w & (1 << (15 - x))) != 0 {
                        out[r_out + x] |= bit;
                    }
                }
            }
        }
    }
    (out, tiles)
}
