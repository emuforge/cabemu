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
    tile_count_mask: Option<usize>,
    sprite_gfx: Vec<u8>,
    sprite_count: usize,
    sprite_count_mask: Option<usize>,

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
    /// Per-scanline 4-bit bitmask of sprite priority groups present in `sprite_buf`.
    sprite_line_mask: [u8; SPRITE_BUF_HEIGHT],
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
        let (tile_gfx, tile_count) = decode_tile_6bpp(tile_lo, tile_hi, cfg.bootleg_sprites);
        let (sprite_gfx, sprite_count) = if cfg.bootleg_sprites {
            decode_bubsympb_sprites(spr_lo)
        } else {
            decode_sprite_6bpp(spr_lo, spr_hi)
        };

        let tile_count_mask = tile_count.is_power_of_two().then(|| tile_count - 1);
        let sprite_count_mask = sprite_count.is_power_of_two().then(|| sprite_count - 1);

        Self {
            cfg,
            tile_gfx,
            tile_count,
            tile_count_mask,
            sprite_gfx,
            sprite_count,
            sprite_count_mask,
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
            sprite_line_mask: [0; SPRITE_BUF_HEIGHT],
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
        self.sprite_line_mask.fill(0);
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
                pf.pal_add = self.line_ram[w_idx].wrapping_mul(16);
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
        // Audited from MAME taito_f3_v.cpp calc_clip:
        // Screen X starts at H_START (46), clip bounds are [l - 1, r - 2).
        // Normal planes keep pixels INSIDE [clip_l, clip_r); inverted planes keep OUTSIDE.
        let scr_x = x + 46;
        for (c, cp) in clip.iter().enumerate() {
            if (enable & (1 << c)) == 0 {
                continue;
            }
            let clip_l = cp.left - 1;
            let clip_r = cp.right - 2;
            let is_inv_bit = (inv & (1 << c)) != 0;
            let is_inverted = if inv_mode { is_inv_bit } else { !is_inv_bit };
            if !is_inverted {
                // Normal plane: visible only if clip_l <= clip_r and scr_x in [clip_l, clip_r).
                if clip_l > clip_r || scr_x < clip_l || scr_x >= clip_r {
                    return true;
                }
            } else if clip_l <= clip_r && scr_x >= clip_l && scr_x < clip_r {
                // Inverted plane: blocks pixels inside [clip_l, clip_r).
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

        // Audited from MAME taito_f3_v.cpp get_sprite_info + draw_sprites + f3_drawgfx.
        #[derive(Clone, Copy)]
        struct SpriteAxis {
            block_scale: i32,
            pos: i32,
            block_pos: i32,
            global: i32,
            subglobal: i32,
        }

        impl SpriteAxis {
            const fn new() -> Self {
                Self { block_scale: 1 << 8, pos: 0, block_pos: 0, global: 0, subglobal: 0 }
            }

            #[inline]
            fn update(
                &mut self,
                scroll_mode: u8,
                posw: u16,
                multi: bool,
                block_ctrl: u8,
                new_zoom: u8,
            ) {
                let mut new_pos = sign_extend_12(posw);
                if (scroll_mode & 0x01) != 0 {
                    self.subglobal = new_pos;
                }
                if (scroll_mode & 0x02) != 0 {
                    self.global = new_pos;
                }
                if (scroll_mode & 0x08) == 0 {
                    new_pos += self.global;
                    if (scroll_mode & 0x04) == 0 {
                        new_pos += self.subglobal;
                    }
                }
                match block_ctrl {
                    0b00 => {
                        if !multi {
                            self.block_pos = new_pos << 8;
                            self.block_scale = 0x100 - i32::from(new_zoom);
                        }
                        self.pos = self.block_pos;
                    }
                    0b10 => {
                        self.pos = self.block_pos;
                    }
                    0b11 => {
                        self.pos += self.block_scale * 16;
                    }
                    _ => {}
                }
            }
        }

        #[derive(Clone, Copy)]
        struct TempSprite {
            code: usize,
            color: u16,
            flip_x: bool,
            flip_y: bool,
            x: i32,
            y: i32,
            scale_x: i32,
            scale_y: i32,
            group: u8,
        }

        let sprite_lag = self.cfg.sprite_lag;
        let vis_min_x = 46i32;
        let vis_max_x = 46i32 + F3_VISIBLE_W as i32 - 1;
        let vis_min_y = self.cfg.vis_top as i32;
        let vis_max_y = vis_min_y + self.cfg.vis_height as i32 - 1;

        let mut list = [TempSprite {
            code: 0,
            color: 0,
            flip_x: false,
            flip_y: false,
            x: 0,
            y: 0,
            scale_x: 0,
            scale_y: 0,
            group: 0,
        }; 1024];
        let mut count = 0usize;

        let mut ax_x = SpriteAxis::new();
        let mut ax_y = SpriteAxis::new();
        let mut color = 0u16;
        let mut multi = false;
        let mut offs = 0usize;
        let mut total_sprites = 0usize;

        while offs < 0x400 && total_sprites < 0x400 {
            total_sprites += 1;
            let bank = if self.sprite_bank != 0 { 0x4000 } else { 0 };
            let base = bank + offs * 8;
            let src_ram: &[u16] = match sprite_lag {
                2 => &self.spriteram_lag[1],
                1 => &self.spriteram_lag[0],
                _ => &self.spriteram,
            };
            if base + 7 >= src_ram.len() {
                break;
            }
            let w0 = src_ram[base];
            let w1 = src_ram[base + 1];
            let w2 = src_ram[base + 2];
            let w3 = src_ram[base + 3];
            let w4 = src_ram[base + 4];
            let w5 = src_ram[base + 5];
            let w6 = src_ram[base + 6];

            // Special command in word 3 bit 15 (falls through to jump & sprite decode).
            if (w3 & 0x8000) != 0 {
                self.flipscreen = (w5 & 0x2000) != 0;
                self.sprite_extra_planes = ((w5 >> 8) & 0x03) as u8;
                self.sprite_trails = (w5 & 0x0002) != 0;
                self.sprite_bank = usize::from(w5 & 0x0001);
            }

            // Jump command in word 6 bit 15 (checked AFTER special command).
            let next_offs = if (w6 & 0x8000) != 0 {
                let target = usize::from(w6 & 0x03FF);
                if target == offs {
                    break;
                }
                target
            } else {
                offs + 1
            };

            let spritecont = (w4 >> 8) as u8;
            if (spritecont & 0x04) == 0 {
                color = w4 & 0x00FF;
            }
            let scroll_mode = ((w2 >> 12) & 0x0F) as u8;
            ax_x.update(
                scroll_mode,
                w2 & 0x0FFF,
                multi,
                (spritecont >> 6) & 0x03,
                (w1 & 0xFF) as u8,
            );
            ax_y.update(scroll_mode, w3 & 0x0FFF, multi, (spritecont >> 4) & 0x03, (w1 >> 8) as u8);
            multi = (spritecont & 0x08) != 0;

            let tile = (usize::from(w5 & 0x0001) << 16) | usize::from(w0);
            if tile != 0 {
                let tx = if self.flipscreen {
                    (512 << 8) - ax_x.block_scale * 16 - ax_x.pos
                } else {
                    ax_x.pos
                };
                let ty = if self.flipscreen {
                    (256 << 8) - ax_y.block_scale * 16 - ax_y.pos
                } else {
                    ax_y.pos
                };
                if tx + ax_x.block_scale * 16 > (vis_min_x << 8)
                    && tx <= (vis_max_x << 8)
                    && ty + ax_y.block_scale * 16 > (vis_min_y << 8)
                    && ty <= (vis_max_y << 8)
                {
                    let flip_x = (spritecont & 0x01) != 0;
                    let flip_y = (spritecont & 0x02) != 0;
                    let code = match self.sprite_count_mask {
                        Some(mask) => tile & mask,
                        None => tile % self.sprite_count,
                    };
                    list[count] = TempSprite {
                        code,
                        color,
                        flip_x: if self.flipscreen { !flip_x } else { flip_x },
                        flip_y: if self.flipscreen { !flip_y } else { flip_y },
                        x: tx,
                        y: ty,
                        scale_x: ax_x.block_scale,
                        scale_y: ax_y.block_scale,
                        group: ((color >> 6) & 0x03) as u8,
                    };
                    count += 1;
                }
            }

            offs = next_offs;
        }

        if !self.sprite_trails {
            self.sprite_buf.fill(SpritePix { pal: 0xFFFF, group: 0 });
            self.sprite_line_mask.fill(0);
        }

        let pen_mask = (self.sprite_extra_planes << 4) | 0x0F;
        let flipscreen = self.flipscreen;

        // Draw in reverse order with first-write-wins, matching MAME draw_sprites / f3_drawgfx.
        for spr in list[..count].iter().rev() {
            let flipx_mask = if spr.flip_x { 15usize } else { 0usize };
            let flipy_mask = if spr.flip_y { 15usize } else { 0usize };
            let pal_base = (0x1000u16 + (spr.color << 4)) & 0x1FFF;
            let tile_off = spr.code * 256;

            let mut dy8 = spr.y + if !flipscreen { 255 } else { 0 };
            let grp_bit = 1u8 << (spr.group & 3);
            for y in 0..16usize {
                let dy = dy8 >> 8;
                dy8 += spr.scale_y;
                if dy < 0 || dy >= SPRITE_BUF_HEIGHT as i32 {
                    continue;
                }
                let src_row = &self.sprite_gfx
                    [tile_off + (y ^ flipy_mask) * 16..tile_off + (y ^ flipy_mask) * 16 + 16];
                let dst_row = &mut self.sprite_buf
                    [(dy as usize) * SPRITE_BUF_WIDTH..(dy as usize + 1) * SPRITE_BUF_WIDTH];

                let mut wrote_any = false;
                let mut dx8 = spr.x + 128;
                for x in 0..16usize {
                    let dx = dx8 >> 8;
                    dx8 += spr.scale_x;
                    if dx < vis_min_x || dx > vis_max_x {
                        continue;
                    }
                    if dx == (dx8 >> 8) {
                        continue;
                    }
                    let c = src_row[x ^ flipx_mask] & pen_mask;
                    if c != 0 {
                        let dst_x = (dx - vis_min_x) as usize;
                        if dst_row[dst_x].pal == 0xFFFF {
                            dst_row[dst_x] = SpritePix {
                                pal: (pal_base | u16::from(c)) & 0x1FFF,
                                group: spr.group,
                            };
                            wrote_any = true;
                        }
                    }
                }
                if wrote_any {
                    self.sprite_line_mask[dy as usize] |= grp_bit;
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Full-frame span compositor (audited against MAME scanline_draw / mix_line)
    // -----------------------------------------------------------------------

    /// Renders a complete visible frame into `self.fb`.
    pub fn render_frame(&mut self) {
        self.render_sprites();

        let extend = self.cfg.extend || (self.control_1[7] & 0x0080) != 0;
        let pf_w_tiles: usize = if extend { 64 } else { 32 };
        let pf_w_px_mask: usize = pf_w_tiles * 16 - 1;
        let pf_h_px_mask: usize = 32 * 16 - 1;
        let pf_words_per_map: usize = pf_w_tiles * 32 * 2;

        // Precompute playfield base scroll offsets (fixed 24.8, MAME get_pf_scroll).
        let mut pf_reg_sx = [0i32; 4];
        let mut pf_reg_fx_y = [0i32; 4];
        for pf in 0..4 {
            let mut sx_raw = i32::from(self.control_0[pf] as i16);
            let mut sy_raw = i32::from(self.control_0[4 + pf] as i16) + (1 << 7);
            if self.flipscreen {
                sx_raw += (320 + 512 + 192) << 6;
                sy_raw = -sy_raw;
            }
            sx_raw += (40 - 4 * (pf as i32)) << 6;
            pf_reg_sx[pf] = ((sx_raw << 2) ^ 0xFC) - (46 << 8);
            pf_reg_fx_y[pf] = if self.flipscreen { -(sy_raw << 1) } else { sy_raw << 1 };
        }

        let (piv_reg_sx, piv_reg_sy) = if self.flipscreen {
            (i32::from(self.control_1[4] as i16) - 12, i32::from(self.control_1[5] as i16))
        } else {
            (-i32::from(self.control_1[4] as i16) - 5, -i32::from(self.control_1[5] as i16))
        };

        let mut line = LineState::default();
        let vis_top = self.cfg.vis_top;
        let vis_h = self.cfg.vis_height;

        // Per-scanline two-layer mixer buffers (MAME mix_pix + pri_mode).
        let mut src_pal = [0u16; F3_VISIBLE_W];
        let mut dst_pal = [0u16; F3_VISIBLE_W];
        let mut src_blend = [0u8; F3_VISIBLE_W];
        let mut dst_blend = [0u8; F3_VISIBLE_W];
        let mut src_prio = [0u8; F3_VISIBLE_W];
        let mut dst_prio = [0u8; F3_VISIBLE_W];
        let mut src_bm = [0xFFu8; F3_VISIBLE_W];

        #[derive(Clone, Copy)]
        enum LayerId {
            Pivot,
            Sp(usize),
            Pf(usize),
        }

        let layer_prio = |id: LayerId, l: &LineState| -> u8 {
            match id {
                LayerId::Pivot => l.pivot_prio,
                LayerId::Sp(g) => l.sp_groups[g].prio,
                LayerId::Pf(p) => l.pf[p].prio,
            }
        };

        #[inline(always)]
        #[allow(clippy::too_many_arguments)]
        fn mix_pixel(
            x: usize,
            color: u16,
            prio: u8,
            blend_mode: u8,
            blend_sel: usize,
            blend_vals: &[u8; 4],
            src_pal: &mut [u16; F3_VISIBLE_W],
            dst_pal: &mut [u16; F3_VISIBLE_W],
            src_blend: &mut [u8; F3_VISIBLE_W],
            dst_blend: &mut [u8; F3_VISIBLE_W],
            src_prio: &mut [u8; F3_VISIBLE_W],
            dst_prio: &mut [u8; F3_VISIBLE_W],
            src_bm: &mut [u8; F3_VISIBLE_W],
        ) {
            if blend_mode == src_bm[x] {
                return;
            }
            if prio > src_prio[x] {
                match blend_mode {
                    1 => {
                        let w = blend_vals[2 + blend_sel];
                        if w == 0 {
                            return;
                        }
                        src_blend[x] = w;
                    }
                    2 => {
                        let w = blend_vals[blend_sel];
                        if w == 0 {
                            return;
                        }
                        src_blend[x] = w;
                    }
                    _ => {
                        let sw = blend_vals[2 + blend_sel];
                        let dw = blend_vals[blend_sel];
                        if sw + dw == 0 {
                            return;
                        }
                        src_blend[x] = sw;
                        dst_blend[x] = dw;
                        dst_prio[x] = prio;
                        dst_pal[x] = color;
                    }
                }
                src_pal[x] = color;
                src_bm[x] = blend_mode;
                src_prio[x] = prio;
            } else if prio >= dst_prio[x] {
                if prio != dst_prio[x] {
                    dst_pal[x] = color;
                } else {
                    dst_pal[x] = 0;
                }
                dst_prio[x] = prio;
                dst_blend[x] =
                    if src_bm[x] == 1 { blend_vals[blend_sel] } else { blend_vals[2 + blend_sel] };
            }
        }

        for y_scan in 0..F3_TOTAL_LINES {
            let y_line = if self.flipscreen { F3_TOTAL_LINES - 1 - y_scan } else { y_scan };
            self.update_line_state(&mut line, y_line);

            if y_scan >= vis_top && y_scan < vis_top + vis_h {
                let out_y = y_scan - vis_top;

                src_pal.fill(0);
                dst_pal.fill(line.bg_palette & 0x1FFF);
                src_blend.fill(0);
                dst_blend.fill(8);
                src_prio.fill(0);
                dst_prio.fill(0);
                src_bm.fill(0xFF);

                // Fixed base order matching MAME scanline_draw, stable insertion-sorted top-to-bottom.
                let mut order = [
                    LayerId::Pivot,
                    LayerId::Sp(0),
                    LayerId::Pf(0),
                    LayerId::Sp(3),
                    LayerId::Pf(3),
                    LayerId::Sp(2),
                    LayerId::Pf(2),
                    LayerId::Sp(1),
                    LayerId::Pf(1),
                ];
                let mut prios = [
                    layer_prio(order[0], &line),
                    layer_prio(order[1], &line),
                    layer_prio(order[2], &line),
                    layer_prio(order[3], &line),
                    layer_prio(order[4], &line),
                    layer_prio(order[5], &line),
                    layer_prio(order[6], &line),
                    layer_prio(order[7], &line),
                    layer_prio(order[8], &line),
                ];
                for i in 1..9 {
                    let key_id = order[i];
                    let key_p = prios[i];
                    let mut j = i;
                    while j > 0 && prios[j - 1] < key_p {
                        order[j] = order[j - 1];
                        prios[j] = prios[j - 1];
                        j -= 1;
                    }
                    order[j] = key_id;
                    prios[j] = key_p;
                }

                for id in order {
                    match id {
                        LayerId::Pf(pf) => {
                            let pfs = line.pf[pf];
                            if !pfs.enable || pfs.blend_mode == 3 || self.tile_count == 0 {
                                continue;
                            }
                            let tmap_idx =
                                if !extend && pfs.alt_tilemap && pf >= 2 { pf + 2 } else { pf };
                            let map_base = tmap_idx * pf_words_per_map;
                            if map_base + pf_words_per_map > self.pf_ram.len() {
                                continue;
                            }

                            let rs_raw = i32::from(pfs.rowscroll as i16) << 2;
                            let rowscroll_fp = (rs_raw & !0xFF) - (rs_raw & 0xFF);
                            let x_step = 256 - i32::from(pfs.xscale);
                            let base_x_fp = pf_reg_sx[pf] + rowscroll_fp + 10 * (x_step - 256);

                            let mut src_y = (((pf_reg_fx_y[pf] >> 8) + i32::from(pfs.colscroll))
                                as usize)
                                & pf_h_px_mask;
                            if self.flipscreen {
                                src_y = pf_h_px_mask - src_y;
                            }
                            let tile_row_base = map_base + (src_y >> 4) * pf_w_tiles * 2;
                            let ty_in_tile = src_y & 15;
                            let mosaic = if pfs.x_sample_enable { line.x_sample } else { 1 };
                            let tile_mask = self.tile_count_mask;
                            let tile_count = self.tile_count;

                            if x_step == 256
                                && mosaic <= 1
                                && !self.flipscreen
                                && pfs.clip_enable == 0
                            {
                                // Fast 16-pixel horizontal tile-span path for 1:1 unclipped scanlines.
                                let mut ux = (((base_x_fp >> 8) + 46) as usize) & pf_w_px_mask;
                                let mut x = 0usize;
                                while x < F3_VISIBLE_W {
                                    let sub = ux & 15;
                                    let span = (16 - sub).min(F3_VISIBLE_W - x);
                                    let entry = tile_row_base + (ux >> 4) * 2;
                                    let raw_code = usize::from(self.pf_ram[entry + 1]);
                                    let code = match tile_mask {
                                        Some(mask) => raw_code & mask,
                                        None => raw_code % tile_count,
                                    };
                                    if code != 0 {
                                        let attr = self.pf_ram[entry];
                                        let flipx = (attr & 0x4000) != 0;
                                        let flipy = (attr & 0x8000) != 0;
                                        let py_in_tile =
                                            if flipy { 15 - ty_in_tile } else { ty_in_tile };
                                        let row_off = code * 256 + py_in_tile * 16;
                                        let tile_row = &self.tile_gfx[row_off..row_off + 16];
                                        if tile_row != [0u8; 16] {
                                            let extra_planes = ((attr >> 10) & 0x03) as u8;
                                            let pen_mask = (extra_planes << 4) | 0x0F;
                                            let pal_base = (attr & 0x01FF) << 4;
                                            let blend_sel = usize::from((attr >> 9) & 1);
                                            if !flipx {
                                                for i in 0..span {
                                                    let pix = tile_row[sub + i] & pen_mask;
                                                    if pix != 0 {
                                                        let pal_idx = (pal_base | u16::from(pix))
                                                            .wrapping_add(pfs.pal_add)
                                                            & 0x1FFF;
                                                        mix_pixel(
                                                            x + i,
                                                            pal_idx,
                                                            pfs.prio,
                                                            pfs.blend_mode,
                                                            blend_sel,
                                                            &line.blend,
                                                            &mut src_pal,
                                                            &mut dst_pal,
                                                            &mut src_blend,
                                                            &mut dst_blend,
                                                            &mut src_prio,
                                                            &mut dst_prio,
                                                            &mut src_bm,
                                                        );
                                                    }
                                                }
                                            } else {
                                                for i in 0..span {
                                                    let pix = tile_row[15 - (sub + i)] & pen_mask;
                                                    if pix != 0 {
                                                        let pal_idx = (pal_base | u16::from(pix))
                                                            .wrapping_add(pfs.pal_add)
                                                            & 0x1FFF;
                                                        mix_pixel(
                                                            x + i,
                                                            pal_idx,
                                                            pfs.prio,
                                                            pfs.blend_mode,
                                                            blend_sel,
                                                            &line.blend,
                                                            &mut src_pal,
                                                            &mut dst_pal,
                                                            &mut src_blend,
                                                            &mut dst_blend,
                                                            &mut src_prio,
                                                            &mut dst_prio,
                                                            &mut src_bm,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    x += span;
                                    ux = (ux + span) & pf_w_px_mask;
                                }
                            } else {
                                for x in 0..F3_VISIBLE_W {
                                    if pfs.clip_enable != 0
                                        && Self::is_clipped(
                                            x as i32,
                                            &line.clip,
                                            pfs.clip_enable,
                                            pfs.clip_inv,
                                            pfs.clip_inv_mode,
                                        )
                                    {
                                        continue;
                                    }
                                    let real_x = if mosaic > 1 {
                                        let mut xc = x + 114;
                                        if xc >= 432 {
                                            xc -= 432;
                                        }
                                        x.saturating_sub(xc % mosaic)
                                    } else {
                                        x
                                    };
                                    let mut ux = ((((base_x_fp + (real_x as i32) * x_step) >> 8)
                                        + 46)
                                        as usize)
                                        & pf_w_px_mask;
                                    if self.flipscreen {
                                        ux = pf_w_px_mask - ux;
                                    }
                                    let tx_tile = ux >> 4;
                                    let entry = tile_row_base + tx_tile * 2;
                                    let attr = self.pf_ram[entry];
                                    let raw_code = usize::from(self.pf_ram[entry + 1]);
                                    let code = match tile_mask {
                                        Some(mask) => raw_code & mask,
                                        None => raw_code % tile_count,
                                    };
                                    if code == 0 {
                                        continue;
                                    }
                                    let flipx = (attr & 0x4000) != 0;
                                    let flipy = (attr & 0x8000) != 0;
                                    let px_in_tile = if flipx { 15 - (ux & 15) } else { ux & 15 };
                                    let py_in_tile =
                                        if flipy { 15 - ty_in_tile } else { ty_in_tile };
                                    let extra_planes = ((attr >> 10) & 0x03) as u8;
                                    let pen_mask = (extra_planes << 4) | 0x0F;
                                    let pix = self.tile_gfx
                                        [code * 256 + py_in_tile * 16 + px_in_tile]
                                        & pen_mask;
                                    if pix == 0 {
                                        continue;
                                    }

                                    let pal_base = (attr & 0x01FF) << 4;
                                    let pal_idx = (pal_base | u16::from(pix))
                                        .wrapping_add(pfs.pal_add)
                                        & 0x1FFF;
                                    let blend_sel = usize::from((attr >> 9) & 1);
                                    mix_pixel(
                                        x,
                                        pal_idx,
                                        pfs.prio,
                                        pfs.blend_mode,
                                        blend_sel,
                                        &line.blend,
                                        &mut src_pal,
                                        &mut dst_pal,
                                        &mut src_blend,
                                        &mut dst_blend,
                                        &mut src_prio,
                                        &mut dst_prio,
                                        &mut src_bm,
                                    );
                                }
                            }
                        }
                        LayerId::Pivot => {
                            if !line.pivot_enable || line.pivot_blend_mode == 3 {
                                continue;
                            }
                            let use_pixel = (line.pivot_ctrl & 0xA0) != 0;
                            let mut src_y = ((piv_reg_sy + y_scan as i32) as usize) & 0x1FF;
                            if self.flipscreen {
                                src_y = 0x1FF - src_y;
                            }
                            let blend_sel = usize::from(line.pivot_blend_sel & 1);

                            // MAME charlayout / pivotlayout on u16 big-endian RAM:
                            // px 0..3 -> w1 nibbles [0, 4, 8, 12]; px 4..7 -> w0 nibbles [0, 4, 8, 12].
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
                                let mut ux = ((piv_reg_sx + 46 + x as i32) as usize) & 0x1FF;
                                if self.flipscreen {
                                    ux = 0x1FF - ux;
                                }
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
                                    let word_off =
                                        col_tile * 16 + py_in * 2 + usize::from(px_in < 4);
                                    let w = self.pivot_ram[word_off & 0x7FFF];
                                    ((w >> ((px_in & 3) * 4)) & 0x0F) as u8
                                } else {
                                    let ch = usize::from(vram_tile & 0xFF);
                                    if ch == 0 {
                                        0
                                    } else {
                                        let px_in = if flipx { 7 - (ux & 7) } else { ux & 7 };
                                        let py_in = if flipy { 7 - (src_y & 7) } else { src_y & 7 };
                                        let word_off = ch * 16 + py_in * 2 + usize::from(px_in < 4);
                                        let w = self.charram[word_off & 0x0FFF];
                                        ((w >> ((px_in & 3) * 4)) & 0x0F) as u8
                                    }
                                };

                                if pix != 0 {
                                    let pal_idx = ((pal_code << 4) | u16::from(pix)) & 0x1FFF;
                                    mix_pixel(
                                        x,
                                        pal_idx,
                                        line.pivot_prio,
                                        line.pivot_blend_mode,
                                        blend_sel,
                                        &line.blend,
                                        &mut src_pal,
                                        &mut dst_pal,
                                        &mut src_blend,
                                        &mut dst_blend,
                                        &mut src_prio,
                                        &mut dst_prio,
                                        &mut src_bm,
                                    );
                                }
                            }
                        }
                        LayerId::Sp(g) => {
                            let grp = line.sp_groups[g];
                            if !line.sp_enable
                                || grp.blend_mode == 0
                                || (self.sprite_line_mask[y_scan] & (1 << g)) == 0
                            {
                                continue;
                            }
                            let sp_base = y_scan * SPRITE_BUF_WIDTH;
                            let sp_row = &self.sprite_buf[sp_base..sp_base + SPRITE_BUF_WIDTH];
                            let blend_sel = usize::from(grp.blend_select & 1);
                            let clip_en = line.sp_clip_en;
                            for (x, sp) in sp_row.iter().enumerate() {
                                if sp.pal == 0xFFFF || usize::from(sp.group & 3) != g {
                                    continue;
                                }
                                if clip_en != 0
                                    && Self::is_clipped(
                                        x as i32,
                                        &line.clip,
                                        clip_en,
                                        line.sp_clip_inv,
                                        line.sp_clip_inv_mode,
                                    )
                                {
                                    continue;
                                }
                                mix_pixel(
                                    x,
                                    sp.pal & 0x1FFF,
                                    grp.prio,
                                    grp.blend_mode,
                                    blend_sel,
                                    &line.blend,
                                    &mut src_pal,
                                    &mut dst_pal,
                                    &mut src_blend,
                                    &mut dst_blend,
                                    &mut src_prio,
                                    &mut dst_prio,
                                    &mut src_bm,
                                );
                            }
                        }
                    }
                }

                // Finalize blended scanline (MAME render_line).
                let dst_row =
                    &mut self.fb[out_y * F3_VISIBLE_W * 4..(out_y + 1) * F3_VISIBLE_W * 4];
                let dst_px = dst_row.as_chunks_mut::<4>().0;
                for (x, out) in dst_px.iter_mut().enumerate() {
                    let sb = src_blend[x];
                    let db = dst_blend[x];
                    if sb == 8 && db == 0 {
                        *out = self.palette_rgba[usize::from(src_pal[x] & 0x1FFF)];
                    } else if sb == 0 && db == 8 {
                        *out = self.palette_rgba[usize::from(dst_pal[x] & 0x1FFF)];
                    } else {
                        let s = self.palette_rgba[usize::from(src_pal[x] & 0x1FFF)];
                        let d = self.palette_rgba[usize::from(dst_pal[x] & 0x1FFF)];
                        let sb16 = u16::from(sb);
                        let db16 = u16::from(db);
                        let r =
                            ((u16::from(s[0]) * sb16 + u16::from(d[0]) * db16) >> 3).min(255) as u8;
                        let g =
                            ((u16::from(s[1]) * sb16 + u16::from(d[1]) * db16) >> 3).min(255) as u8;
                        let b =
                            ((u16::from(s[2]) * sb16 + u16::from(d[2]) * db16) >> 3).min(255) as u8;
                        *out = [r, g, b, 0xFF];
                    }
                }
            }

            if y_scan != 0 {
                for pf in 0..4 {
                    pf_reg_fx_y[pf] += i32::from(line.pf[pf].yscale) << 1;
                }
            }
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
                self.sprite_line_mask.fill(if self.sprite_trails { 0x0F } else { 0 });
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

/// Decodes standard F3 16x16 6bpp sprite ROMs (`gfx_16x16x4_packed_lsb` + `layout_6bpp_sprite_hi`).
fn decode_sprite_6bpp(lo: &[u8], hi: &[u8]) -> (Vec<u8>, usize) {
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

/// Decodes F3 16x16 6bpp playfield tile ROMs (`gfx_16x16x4_packed_lsb` + `layout_6bpp_tile_hi`),
/// or 5bpp bootleg tile ROMs (`bubsympb_layout_5bpp_tile_hi`).
fn decode_tile_6bpp(lo: &[u8], hi: &[u8], bootleg_5bpp: bool) -> (Vec<u8>, usize) {
    let tiles = lo.len() / 128;
    if tiles == 0 {
        return (Vec::new(), 0);
    }
    let mut out = vec![0u8; tiles * 256];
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
    }
    if bootleg_5bpp {
        let hi_tiles = (hi.len() / 32).min(tiles);
        for t in 0..hi_tiles {
            let hi_base = t * 32;
            let out_base = t * 256;
            for row in 0..16 {
                let b0 = hi[hi_base + row * 2];
                let b1 = hi[hi_base + row * 2 + 1];
                let r_out = out_base + row * 16;
                for x in 0..8 {
                    out[r_out + x] |= ((b0 >> x) & 1) << 4;
                    out[r_out + 8 + x] |= ((b1 >> x) & 1) << 4;
                }
            }
        }
    } else {
        // MAME layout_6bpp_tile_hi: plane 0 (bit 5, 0x20) at +8 (odd byte),
        // plane 1 (bit 4, 0x10) at +0 (even byte), LSB-first per 8-pixel half-row.
        let hi_tiles = (hi.len() / 64).min(tiles);
        for t in 0..hi_tiles {
            let hi_base = t * 64;
            let out_base = t * 256;
            for row in 0..16 {
                let r_hi = hi_base + row * 4;
                let r_out = out_base + row * 16;
                let b0 = hi[r_hi];
                let b1 = hi[r_hi + 1];
                let b2 = hi[r_hi + 2];
                let b3 = hi[r_hi + 3];
                for x in 0..8 {
                    out[r_out + x] |= (((b0 >> x) & 1) << 4) | (((b1 >> x) & 1) << 5);
                    out[r_out + 8 + x] |= (((b2 >> x) & 1) << 4) | (((b3 >> x) & 1) << 5);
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
