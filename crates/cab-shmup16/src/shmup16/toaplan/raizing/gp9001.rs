//! Toaplan L7A0498 GP9001 Video Display Processor (VDP).
//!
//! Emulates three 32x32 16x16-tile scrolling layers (BG, FG, TOP), a 256-entry
//! double-buffered multi-size sprite engine (8x8 up to 128x128), per-pixel
//! priority mixing, independent layer X/Y flips, and VINT/scanline status
//! registers.
//!
//! Hardware details derived from audited MAME `mame0289`
//! (`src/mame/toaplan/gp9001.h`, `gp9001.cpp`, BSD-3-Clause).

use forge_state::{StateIo, Stateful};

use crate::shmup16::toaplan::state_u16_slice;

/// Visible framebuffer width in pixels.
pub const SCREEN_WIDTH: usize = 320;
/// Visible framebuffer height in pixels.
pub const SCREEN_HEIGHT: usize = 240;
/// Total horizontal pixels per scanline (`27 MHz / 4 / 432`).
pub const TOTAL_HTOTAL: u32 = 432;
/// Total scanlines per video frame.
pub const TOTAL_VTOTAL: u32 = 262;
/// Scanline where GP9001 asserts vertical interrupt (`0xE6`).
pub const VINT_LINE: u32 = 0xE6;
/// Scanline where active display ends and VBlank starts.
pub const VBLANK_LINE: u32 = 240;

const TM_EXTRA_X_NORMAL: [i32; 3] = [-0x1D6, -0x1D8, -0x1DA];
const TM_EXTRA_X_FLIPPED: [i32; 3] = [-0x229, -0x227, -0x225];
const TM_EXTRA_Y_NORMAL: [i32; 3] = [-0x1EF, -0x1EF, -0x1EF];
const TM_EXTRA_Y_FLIPPED: [i32; 3] = [-0x210, -0x210, -0x210];

const SP_EXTRA_X_NORMAL: i32 = -0x1CC;
const SP_EXTRA_X_FLIPPED: i32 = -0x17B;
const SP_EXTRA_Y_NORMAL: i32 = -0x1EF;
const SP_EXTRA_Y_FLIPPED: i32 = -0x108;

const GP9001_PRIMASK_SPRITES: u8 = 0x0F;
const GP9001_PRIMASK_TMAPS: u8 = 0x0E;
const SPRITE_CLK_MAX: i32 = (TOTAL_HTOTAL as i32) * (TOTAL_VTOTAL as i32);

/// Pre-decoded 4bpp 8x8 tile ROM for a GP9001 VDP.
///
/// Each 8x8 tile is stored as 32 packed bytes (2 pixels per byte, high nibble
/// = even X, low nibble = odd X). Every 16x16 tilemap entry `T` consists of
/// four consecutive 8x8 tiles: `T*4 + 0` (TL), `+ 1` (TR), `+ 2` (BL), `+ 3` (BR).
#[derive(Clone, Debug)]
pub struct Gp9001Gfx {
    tiles_8x8: Vec<u8>,
    num_tiles_8x8: u32,
}

impl Gp9001Gfx {
    /// Decodes a raw GP9001 planar graphics ROM region into packed 4bpp 8x8 tiles.
    #[must_use]
    pub fn decode(rom: &[u8]) -> Self {
        let half = rom.len() / 2;
        let num_tiles = half / 16;
        if num_tiles == 0 {
            return Self { tiles_8x8: vec![0; 32], num_tiles_8x8: 1 };
        }
        let mut tiles = vec![0u8; num_tiles * 32];
        for t in 0..num_tiles {
            let src_lo = t * 16;
            let src_hi = half + src_lo;
            let dst_base = t * 32;
            for y in 0..8 {
                let b0 = rom[src_lo + y * 2];
                let b1 = rom[src_lo + y * 2 + 1];
                let b2 = rom[src_hi + y * 2];
                let b3 = rom[src_hi + y * 2 + 1];
                let row_dst = dst_base + y * 4;
                for pair in 0..4 {
                    let s_hi = 7 - (pair * 2);
                    let s_lo = 6 - (pair * 2);
                    let p_hi = (((b3 >> s_hi) & 1) << 3)
                        | (((b2 >> s_hi) & 1) << 2)
                        | (((b1 >> s_hi) & 1) << 1)
                        | ((b0 >> s_hi) & 1);
                    let p_lo = (((b3 >> s_lo) & 1) << 3)
                        | (((b2 >> s_lo) & 1) << 2)
                        | (((b1 >> s_lo) & 1) << 1)
                        | ((b0 >> s_lo) & 1);
                    tiles[row_dst + pair] = (p_hi << 4) | p_lo;
                }
            }
        }
        Self { tiles_8x8: tiles, num_tiles_8x8: num_tiles as u32 }
    }

    /// Returns the packed 32-byte slice for 8x8 tile `index` (wrapped modulo tile count).
    #[inline(always)]
    fn tile_data(&self, index: u32) -> &[u8] {
        let idx = (index % self.num_tiles_8x8) as usize;
        let base = idx * 32;
        &self.tiles_8x8[base..base + 32]
    }
}

/// Mutable state of one Toaplan GP9001 video controller.
#[derive(Clone, Debug)]
pub struct Gp9001 {
    /// Three tilemap VRAM banks (BG = 0, FG = 1, TOP = 2), 2048 16-bit words each.
    pub tm_vram: [[u16; 0x800]; 3],
    /// Live sprite RAM (1024 16-bit words = 256 sprites x 4 words).
    pub spriteram: [u16; 0x400],
    /// Latched end-of-frame sprite buffer (used when `use_sprite_buffer` is true).
    pub spriteram_buf: [u16; 0x400],
    /// Whether sprite double buffering is active (false on Batrider / Battle Bakraid).
    pub use_sprite_buffer: bool,
    /// Auto-incrementing VRAM word pointer (`0x0000..0x1FFF`).
    pub voffs: u16,
    /// Currently selected scroll/control register (`data & 0x8F`).
    pub scroll_reg: u8,
    /// Raw scroll X registers for BG/FG/TOP tilemaps.
    pub tm_scrollx: [u16; 3],
    /// Raw scroll Y registers for BG/FG/TOP tilemaps.
    pub tm_scrolly: [u16; 3],
    /// Horizontal flip flags for BG/FG/TOP tilemaps.
    pub tm_flipx: [bool; 3],
    /// Vertical flip flags for BG/FG/TOP tilemaps.
    pub tm_flipy: [bool; 3],
    /// Effective sprite scroll X (with hardware offset applied).
    pub sp_scrollx: u16,
    /// Effective sprite scroll Y (with hardware offset applied).
    pub sp_scrolly: u16,
    /// Sprite layer horizontal flip flag.
    pub sp_flipx: bool,
    /// Sprite layer vertical flip flag.
    pub sp_flipy: bool,
    /// Active VINT output line (asserted at scanline `0xE6`, cleared by scroll reg `0x0E`/`0x0F`).
    pub vint_irq: bool,
    /// 8-slot object/tile ROM bank table (used by Batrider and Battle Bakraid).
    pub gfxrom_bank: [u8; 8],
    /// Enables 8-slot ROM bank remapping for tiles and sprites.
    pub use_bank_cb: bool,
}

impl Gp9001 {
    /// Creates a freshly reset GP9001 controller.
    #[must_use]
    pub fn new(use_sprite_buffer: bool, use_bank_cb: bool) -> Self {
        let mut vdp = Self {
            tm_vram: [[0; 0x800]; 3],
            spriteram: [0; 0x400],
            spriteram_buf: [0; 0x400],
            use_sprite_buffer,
            voffs: 0,
            scroll_reg: 0,
            tm_scrollx: [0; 3],
            tm_scrolly: [0; 3],
            tm_flipx: [false; 3],
            tm_flipy: [false; 3],
            sp_scrollx: 0,
            sp_scrolly: 0,
            sp_flipx: false,
            sp_flipy: false,
            vint_irq: false,
            gfxrom_bank: [0, 1, 2, 3, 4, 5, 6, 7],
            use_bank_cb,
        };
        vdp.reset();
        vdp
    }

    /// Resets VDP registers, VRAM, and interrupt output to power-on state.
    pub fn reset(&mut self) {
        for bank in &mut self.tm_vram {
            bank.fill(0);
        }
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.voffs = 0;
        self.scroll_reg = 0;
        self.tm_scrollx = [0; 3];
        self.tm_scrolly = [0; 3];
        self.tm_flipx = [false; 3];
        self.tm_flipy = [false; 3];
        self.sp_flipx = false;
        self.sp_flipy = false;
        self.sp_scrollx = 0;
        self.sp_scrolly = 0;
        self.set_sp_scrollx(0, 0xFFFF, false);
        self.set_sp_scrolly(0, 0xFFFF, false);
        self.vint_irq = false;
        self.gfxrom_bank = [0, 1, 2, 3, 4, 5, 6, 7];
    }

    /// Reads a 16-bit VDP register at byte offset `byte_offset & 0x0C`.
    pub fn read(&mut self, byte_offset: u32, vpos: u32) -> u16 {
        match byte_offset & 0x0C {
            0x04 => self.videoram16_r(),
            0x0C => Self::vdpstatus_r(vpos),
            _ => 0xFFFF,
        }
    }

    /// Writes a 16-bit VDP register at byte offset `byte_offset & 0x0C` with byte mask `mask`.
    pub fn write(&mut self, byte_offset: u32, data: u16, mask: u16) {
        match byte_offset & 0x0C {
            0x00 => {
                self.voffs = (self.voffs & !mask) | (data & mask);
            }
            0x04 => {
                self.videoram16_w(data, mask);
            }
            0x08 => {
                if (mask & 0x00FF) != 0 {
                    self.scroll_reg = (data & 0x008F) as u8;
                }
            }
            0x0C => {
                self.scroll_reg_data_w(data, mask);
            }
            _ => {}
        }
    }

    /// Reads VDP blanking status (`1` during VBlank window).
    #[inline]
    #[must_use]
    pub const fn vdpstatus_r(vpos: u32) -> u16 {
        if ((vpos + 15) % TOTAL_VTOTAL) >= 245 { 1 } else { 0 }
    }

    /// Reads the GP9001 combined sync/blanking/scanline counter register.
    #[must_use]
    pub const fn vdpcount_r(vpos_raw: u32, hpos: u32) -> u16 {
        let hsync_low = hpos > 325 && hpos < 380;
        let vsync_low = vpos_raw >= 232 && vpos_raw <= 245;
        let fblank_low = hsync_low || vsync_low;

        let vpos = (vpos_raw + 15) % TOTAL_VTOTAL;
        let mut status: u16 = 0xFF00;
        if hsync_low {
            status &= !0x8000;
        }
        if vsync_low {
            status &= !0x4000;
        }
        if fblank_low {
            status &= !0x0100;
        }
        if vpos < 256 {
            status |= (vpos & 0xFF) as u16;
        } else {
            status |= 0xFF;
        }
        status
    }

    /// Latches live sprite RAM into the double buffer at end-of-frame.
    pub fn screen_eof(&mut self) {
        if self.use_sprite_buffer {
            self.spriteram_buf.copy_from_slice(&self.spriteram);
        }
    }

    /// Asserts the VDP VINT line (triggered at scanline `0xE6`).
    pub fn raise_vint(&mut self) {
        self.vint_irq = true;
    }

    /// Updates one of the 8 object/tile ROM banks (used by Batrider / Battle Bakraid).
    pub fn set_object_bank(&mut self, slot: usize, bank: u8) {
        if slot < 8 {
            self.gfxrom_bank[slot] = bank & 0x0F;
        }
    }

    fn videoram16_r(&mut self) -> u16 {
        let offs = usize::from(self.voffs & 0x1FFF);
        self.voffs = self.voffs.wrapping_add(1);
        match offs {
            0x0000..=0x07FF => self.tm_vram[0][offs],
            0x0800..=0x0FFF => self.tm_vram[1][offs - 0x0800],
            0x1000..=0x17FF => self.tm_vram[2][offs - 0x1000],
            _ => self.spriteram[offs & 0x03FF],
        }
    }

    fn videoram16_w(&mut self, data: u16, mask: u16) {
        let offs = usize::from(self.voffs & 0x1FFF);
        self.voffs = self.voffs.wrapping_add(1);
        let dst = match offs {
            0x0000..=0x07FF => &mut self.tm_vram[0][offs],
            0x0800..=0x0FFF => &mut self.tm_vram[1][offs - 0x0800],
            0x1000..=0x17FF => &mut self.tm_vram[2][offs - 0x1000],
            _ => &mut self.spriteram[offs & 0x03FF],
        };
        *dst = (*dst & !mask) | (data & mask);
    }

    fn set_sp_scrollx(&mut self, data: u16, mask: u16, flip: bool) {
        let extra = if flip { SP_EXTRA_X_FLIPPED } else { SP_EXTRA_X_NORMAL };
        let adj = (i32::from(data) + extra) as u16;
        let mut s = (self.sp_scrollx & !mask) | (adj & mask);
        if (s & 0x8000) != 0 {
            s |= 0xFE00;
        } else {
            s &= 0x01FF;
        }
        self.sp_scrollx = s;
        self.sp_flipx = flip;
    }

    fn set_sp_scrolly(&mut self, data: u16, mask: u16, flip: bool) {
        let extra = if flip { SP_EXTRA_Y_FLIPPED } else { SP_EXTRA_Y_NORMAL };
        let adj = (i32::from(data) + extra) as u16;
        let mut s = (self.sp_scrolly & !mask) | (adj & mask);
        if (s & 0x8000) != 0 {
            s |= 0xFE00;
        } else {
            s &= 0x01FF;
        }
        self.sp_scrolly = s;
        self.sp_flipy = flip;
    }

    fn scroll_reg_data_w(&mut self, data: u16, mask: u16) {
        let flip = (self.scroll_reg & 0x80) != 0;
        match self.scroll_reg & 0x7F {
            0x00 => {
                self.tm_scrollx[0] = (self.tm_scrollx[0] & !mask) | (data & mask);
                self.tm_flipx[0] = flip;
            }
            0x01 => {
                self.tm_scrolly[0] = (self.tm_scrolly[0] & !mask) | (data & mask);
                self.tm_flipy[0] = flip;
            }
            0x02 => {
                self.tm_scrollx[1] = (self.tm_scrollx[1] & !mask) | (data & mask);
                self.tm_flipx[1] = flip;
            }
            0x03 => {
                self.tm_scrolly[1] = (self.tm_scrolly[1] & !mask) | (data & mask);
                self.tm_flipy[1] = flip;
            }
            0x04 => {
                self.tm_scrollx[2] = (self.tm_scrollx[2] & !mask) | (data & mask);
                self.tm_flipx[2] = flip;
            }
            0x05 => {
                self.tm_scrolly[2] = (self.tm_scrolly[2] & !mask) | (data & mask);
                self.tm_flipy[2] = flip;
            }
            0x06 => self.set_sp_scrollx(data, mask, flip),
            0x07 => self.set_sp_scrolly(data, mask, flip),
            0x0E | 0x0F => {
                self.vint_irq = false;
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn map_code(&self, code: u32) -> u32 {
        if self.use_bank_cb {
            let slot = ((code >> 15) & 7) as usize;
            (u32::from(self.gfxrom_bank[slot]) << 15) | (code & 0x7FFF)
        } else {
            code
        }
    }

    /// Renders all three GP9001 tilemaps and the sprite layer into the 320x240
    /// indexed-color bitmap (`pen_buf`, palette index `0..2047`) and priority
    /// buffer (`pri_buf`).
    pub fn render(&self, gfx: &Gp9001Gfx, pen_buf: &mut [u16], pri_buf: &mut [u8]) {
        pen_buf.fill(0);
        pri_buf.fill(0);

        for layer in 0..3 {
            self.draw_tilemap(gfx, pen_buf, pri_buf, layer);
        }
        self.draw_sprites(gfx, pen_buf, pri_buf);
    }

    fn draw_tilemap(&self, gfx: &Gp9001Gfx, pen_buf: &mut [u16], pri_buf: &mut [u8], layer: usize) {
        let vram = &self.tm_vram[layer];
        let flipx = self.tm_flipx[layer];
        let flipy = self.tm_flipy[layer];

        let scrollx = if flipx {
            -(i32::from(self.tm_scrollx[layer]) + TM_EXTRA_X_FLIPPED[layer])
        } else {
            i32::from(self.tm_scrollx[layer]) + TM_EXTRA_X_NORMAL[layer]
        };
        let scrolly = if flipy {
            -(i32::from(self.tm_scrolly[layer]) + TM_EXTRA_Y_FLIPPED[layer])
        } else {
            i32::from(self.tm_scrolly[layer]) + TM_EXTRA_Y_NORMAL[layer]
        };

        for y in 0..SCREEN_HEIGHT {
            let mut realy = (y as i32 + scrolly) & 0x1FF;
            if flipy {
                realy = 511 - realy;
            }
            let tile_y = (realy >> 4) as usize;
            let py = (realy & 15) as usize;
            let sub_y = (py >> 3) as u32; // 0 = top 8x8, 1 = bottom 8x8
            let fine_y = py & 7;

            let row_off = y * SCREEN_WIDTH;
            let vram_row = tile_y * 32;

            for x in 0..SCREEN_WIDTH {
                let mut realx = (x as i32 + scrollx) & 0x1FF;
                if flipx {
                    realx = 511 - realx;
                }
                let tile_x = (realx >> 4) as usize;
                let px = (realx & 15) as usize;
                let sub_x = (px >> 3) as u32; // 0 = left 8x8, 1 = right 8x8
                let fine_x = px & 7;

                let tile_idx = vram_row + tile_x;
                let attrib = vram[tile_idx * 2];
                let tile_num = u32::from(vram[tile_idx * 2 + 1]);
                let base_8x8 = self.map_code(tile_num << 2);
                let code_8x8 = base_8x8 + (sub_y << 1) + sub_x;
                let tile_bytes = gfx.tile_data(code_8x8);
                let packed = tile_bytes[fine_y * 4 + (fine_x >> 1)];
                let pix = if (fine_x & 1) == 0 { packed >> 4 } else { packed & 0x0F };

                if pix != 0 {
                    let pri = ((attrib >> 8) as u8) & GP9001_PRIMASK_TMAPS;
                    let dst = row_off + x;
                    if pri >= pri_buf[dst] {
                        let color = attrib & 0x007F;
                        pen_buf[dst] = (color << 4) | u16::from(pix);
                        pri_buf[dst] = pri;
                    }
                }
            }
        }
    }

    fn draw_sprites(&self, gfx: &Gp9001Gfx, pen_buf: &mut [u16], pri_buf: &mut [u8]) {
        let source = if self.use_sprite_buffer { &self.spriteram_buf } else { &self.spriteram };
        let sp_sx = i32::from(self.sp_scrollx as i16);
        let sp_sy = i32::from(self.sp_scrolly as i16);

        let mut old_x = (-sp_sx) & 0x1FF;
        let mut old_y = (-sp_sy) & 0x1FF;
        let mut clk: i32 = 0;

        for offs in (0..source.len()).step_by(4) {
            clk += 8;
            if clk > SPRITE_CLK_MAX {
                return;
            }

            let attrib = source[offs];
            if (attrib & 0x8000) == 0 {
                continue;
            }

            let priority = ((attrib >> 8) as u8) & GP9001_PRIMASK_SPRITES;
            let raw_code = (u32::from(attrib & 3) << 16) | u32::from(source[offs + 1]);
            let mut sprite = self.map_code(raw_code);
            let color_base = ((attrib >> 2) & 0x3F) << 4;

            let w2 = source[offs + 2];
            let w3 = source[offs + 3];
            let size_x = (i32::from(w2 & 0x0F) + 1) * 8;
            let size_y = (i32::from(w3 & 0x0F) + 1) * 8;

            let (mut sx_base, mut sy_base) = if (attrib & 0x4000) == 0 {
                ((i32::from(w2 >> 7) - sp_sx) & 0x1FF, (i32::from(w3 >> 7) - sp_sy) & 0x1FF)
            } else {
                ((old_x + i32::from(w2 >> 7)) & 0x1FF, (old_y + i32::from(w3 >> 7)) & 0x1FF)
            };

            old_x = sx_base;
            old_y = sy_base;

            let mut flipx = (attrib & 0x1000) != 0;
            let mut flipy = (attrib & 0x2000) != 0;

            if flipx {
                sx_base -= 7;
                if sx_base >= 0x1C0 {
                    sx_base -= 0x200;
                }
            } else if sx_base >= 0x180 {
                sx_base -= 0x200;
            }

            if flipy {
                sy_base -= 7;
                if sy_base >= 0x1C0 {
                    sy_base -= 0x200;
                }
            } else if sy_base >= 0x180 {
                sy_base -= 0x200;
            }

            if self.sp_flipx {
                sx_base = (SCREEN_WIDTH as i32) - sx_base;
            }
            if self.sp_flipy {
                sy_base = (SCREEN_HEIGHT as i32) - sy_base;
            }

            flipx ^= self.sp_flipx;
            flipy ^= self.sp_flipy;

            let mut dim_y = 0;
            while dim_y < size_y {
                let sy = if flipy { sy_base - dim_y } else { sy_base + dim_y };
                let mut dim_x = 0;
                while dim_x < size_x {
                    clk += 32;
                    if clk > SPRITE_CLK_MAX {
                        return;
                    }

                    let sx = if flipx { sx_base - dim_x } else { sx_base + dim_x };
                    if sx > -8
                        && sx < (SCREEN_WIDTH as i32)
                        && sy > -8
                        && sy < (SCREEN_HEIGHT as i32)
                    {
                        let tile_bytes = gfx.tile_data(sprite);
                        for ty in 0..8usize {
                            let draw_y = sy + if flipy { 7 - ty as i32 } else { ty as i32 };
                            if !(0..SCREEN_HEIGHT as i32).contains(&draw_y) {
                                continue;
                            }
                            let row_off = (draw_y as usize) * SCREEN_WIDTH;
                            let t_row = ty * 4;
                            for tx in 0..8usize {
                                let draw_x = sx + if flipx { 7 - tx as i32 } else { tx as i32 };
                                if !(0..SCREEN_WIDTH as i32).contains(&draw_x) {
                                    continue;
                                }
                                let packed = tile_bytes[t_row + (tx >> 1)];
                                let pix = if (tx & 1) == 0 { packed >> 4 } else { packed & 0x0F };
                                if pix != 0 {
                                    let dst = row_off + (draw_x as usize);
                                    if priority >= pri_buf[dst] {
                                        pen_buf[dst] = color_base | u16::from(pix);
                                        pri_buf[dst] = priority;
                                    }
                                }
                            }
                        }
                    }

                    sprite = sprite.wrapping_add(1);
                    dim_x += 8;
                }
                dim_y += 8;
            }
        }
    }
}

impl Stateful for Gp9001 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GP90", 1, |io, _| {
            for bank in &mut self.tm_vram {
                state_u16_slice(io, bank);
            }
            state_u16_slice(io, &mut self.spriteram);
            state_u16_slice(io, &mut self.spriteram_buf);
            self.use_sprite_buffer.state(io);
            self.voffs.state(io);
            self.scroll_reg.state(io);
            state_u16_slice(io, &mut self.tm_scrollx);
            state_u16_slice(io, &mut self.tm_scrolly);
            self.tm_flipx.state(io);
            self.tm_flipy.state(io);
            self.sp_scrollx.state(io);
            self.sp_scrolly.state(io);
            self.sp_flipx.state(io);
            self.sp_flipy.state(io);
            self.vint_irq.state(io);
            self.gfxrom_bank.state(io);
            self.use_bank_cb.state(io);
        });
    }
}
