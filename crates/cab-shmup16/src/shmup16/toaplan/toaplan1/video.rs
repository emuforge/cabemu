//! Toaplan 1 video ASICs: BCU tilemap generator, FCU variable-size sprite generator,
//! SCU 16x16 sprite generator (`rallybik`), Toaplan Video Controller (palette + timing),
//! and single-VDP GP9001 renderer (`pipibibs`).
//!
//! Hardware register layouts and priority rules follow audited MAME `mame0289`
//! BSD-3-Clause sources (`toaplan_bcu.cpp`, `toaplan_fcu.cpp`, `toaplan_scu.cpp`,
//! `toaplan_video_controller.cpp`, and `gp9001.cpp`).

use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};

use crate::shmup16::toaplan::{pal5bit, state_u16_slice};

/// Native visible width shared by Toaplan 1 and Pipi & Bibis boards.
pub const SCREEN_WIDTH: usize = 320;
/// Native visible height shared by Toaplan 1 and Pipi & Bibis boards.
pub const SCREEN_HEIGHT: usize = 240;

/// Decodes a Toaplan 4bpp planar 8x8 tile ROM (`{ half+8, half, 8, 0 }`, 16 bytes/tile per half)
/// into a flat 8-bit pen-per-pixel cache (`64` bytes per 8x8 tile).
#[must_use]
pub fn decode_toaplan_8x8_tiles(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let num_tiles = half / 16;
    if num_tiles == 0 {
        return vec![0; 64];
    }
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        let base_lo = t * 16;
        let base_hi = half + base_lo;
        let dst = t * 64;
        for y in 0..8 {
            let p0 = rom[base_lo + y * 2];
            let p1 = rom[base_lo + y * 2 + 1];
            let p2 = rom[base_hi + y * 2];
            let p3 = rom[base_hi + y * 2 + 1];
            for x in 0..8 {
                let bit = 7 - x;
                let pen = ((p0 >> bit) & 1)
                    | (((p1 >> bit) & 1) << 1)
                    | (((p2 >> bit) & 1) << 2)
                    | (((p3 >> bit) & 1) << 3);
                out[dst + y * 8 + x] = pen;
            }
        }
    }
    out
}

/// Decodes a Toaplan SCU 4bpp planar 16x16 sprite ROM (4 quarters, 32 bytes/sprite per quarter)
/// into a flat 8-bit pen-per-pixel cache (`256` bytes per 16x16 sprite).
#[must_use]
pub fn decode_toaplan_scu_16x16(rom: &[u8]) -> Vec<u8> {
    let quarter = rom.len() / 4;
    let num_sprites = quarter / 32;
    if num_sprites == 0 {
        return vec![0; 256];
    }
    let mut out = vec![0u8; num_sprites * 256];
    for s in 0..num_sprites {
        let off = s * 32;
        let dst = s * 256;
        for y in 0..16 {
            for col in 0..2 {
                let p3 = rom[off + y * 2 + col];
                let p2 = rom[quarter + off + y * 2 + col];
                let p1 = rom[quarter * 2 + off + y * 2 + col];
                let p0 = rom[quarter * 3 + off + y * 2 + col];
                for bx in 0..8 {
                    let bit = 7 - bx;
                    let pen = ((p0 >> bit) & 1)
                        | (((p1 >> bit) & 1) << 1)
                        | (((p2 >> bit) & 1) << 2)
                        | (((p3 >> bit) & 1) << 3);
                    out[dst + y * 16 + col * 8 + bx] = pen;
                }
            }
        }
    }
    out
}

/// Converts a Toaplan `xBGR_555` palette word into RGBA8888.
#[inline]
#[must_use]
pub const fn xbgr555_to_rgba(word: u16) -> [u8; 4] {
    let r = pal5bit((word & 0x1F) as u8);
    let g = pal5bit(((word >> 5) & 0x1F) as u8);
    let b = pal5bit(((word >> 10) & 0x1F) as u8);
    [r, g, b, 0xFF]
}

/// Toaplan Video Controller: dual 1024-entry `xBGR_555` palette RAM, VBLANK IRQ enable,
/// and CRTC video timing registers.
#[derive(Clone, Debug)]
pub struct ToaplanVctrl {
    /// Background (bank 0) and foreground/sprite (bank 1) palette RAM (1024 words each).
    pub paletteram: [[u16; 0x400]; 2],
    /// Pre-converted RGBA8888 lookup tables for both palette banks.
    pub palette_rgba: [[[u8; 4]; 0x400]; 2],
    /// VBLANK interrupt enable register (non-zero enables 68000 IPL 4).
    pub intenable: u8,
    /// CRTC horizontal/vertical timing registers.
    pub vtiming: [u16; 4],
}

impl Default for ToaplanVctrl {
    fn default() -> Self {
        Self::new()
    }
}

impl ToaplanVctrl {
    /// Creates a reset video controller with black palettes and IRQ disabled.
    #[must_use]
    pub fn new() -> Self {
        Self {
            paletteram: [[0; 0x400]; 2],
            palette_rgba: [[[0, 0, 0, 0xFF]; 0x400]; 2],
            intenable: 0,
            vtiming: [0; 4],
        }
    }

    /// Resets volatile video controller registers while preserving palette RAM.
    pub fn reset(&mut self) {
        self.intenable = 0;
        self.vtiming = [0; 4];
    }

    /// Rebuilds both RGBA lookup tables from raw palette RAM words.
    pub fn rebuild_palettes(&mut self) {
        for bank in 0..2 {
            for i in 0..0x400 {
                self.palette_rgba[bank][i] = xbgr555_to_rgba(self.paletteram[bank][i]);
            }
        }
    }

    /// Reads a 16-bit word from the `0x0000..=0x7FFF` video controller space.
    #[must_use]
    pub fn read_word(&self, offset: u32, in_vblank: bool) -> u16 {
        let off = offset & 0x7FFE;
        match off {
            0x0000 => u16::from(in_vblank),
            0x4000..=0x5FFE => {
                let idx = ((off - 0x4000) >> 1) as usize & 0x3FF;
                self.paletteram[0][idx]
            }
            0x6000..=0x7FFE => {
                let idx = ((off - 0x6000) >> 1) as usize & 0x3FF;
                self.paletteram[1][idx]
            }
            _ => 0,
        }
    }

    /// Writes a 16-bit word (with byte mask) to the `0x0000..=0x7FFF` video controller space.
    pub fn write_word(&mut self, offset: u32, data: u16, mask: u16) {
        let off = offset & 0x7FFE;
        match off {
            0x0002 => {
                if (mask & 0x00FF) != 0 {
                    self.intenable = (data & 0xFF) as u8;
                }
            }
            0x0008..=0x000E => {
                let idx = ((off - 0x0008) >> 1) as usize;
                self.vtiming[idx] = (self.vtiming[idx] & !mask) | (data & mask);
            }
            0x4000..=0x5FFE => {
                let idx = ((off - 0x4000) >> 1) as usize & 0x3FF;
                let next = (self.paletteram[0][idx] & !mask) | (data & mask);
                self.paletteram[0][idx] = next;
                self.palette_rgba[0][idx] = xbgr555_to_rgba(next);
            }
            0x6000..=0x7FFE => {
                let idx = ((off - 0x6000) >> 1) as usize & 0x3FF;
                let next = (self.paletteram[1][idx] & !mask) | (data & mask);
                self.paletteram[1][idx] = next;
                self.palette_rgba[1][idx] = xbgr555_to_rgba(next);
            }
            _ => {}
        }
    }
}

impl Stateful for ToaplanVctrl {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TVCT", 1, |io, _| {
            for bank in &mut self.paletteram {
                state_u16_slice(io, bank);
            }
            self.intenable.state(io);
            state_u16_slice(io, &mut self.vtiming);
            if io.loading() {
                self.rebuild_palettes();
            }
        });
    }
}

/// Toaplan BCU four-layer 64x64 8x8 tilemap generator.
#[derive(Clone, Debug)]
pub struct ToaplanBcu {
    /// Four 64x64 tilemaps (32 bits per tile: `[31:28]` priority, `[21:16]` color,
    /// `[15]` invisible flag, `[14:0]` tile index).
    pub vram: Vec<u32>,
    /// Pre-decoded 8x8 4bpp tile graphics (64 bytes per tile).
    pub tiles: Vec<u8>,
    /// Total number of decoded 8x8 tiles.
    pub num_tiles: usize,
    /// Current VRAM address pointer (`[13:12]` layer, `[11:0]` tile index).
    pub ram_offs: u16,
    /// Per-layer horizontal scroll registers (shifted `>> 7` when rendering).
    pub scrollx: [u16; 4],
    /// Per-layer vertical scroll registers (shifted `>> 7` when rendering).
    pub scrolly: [u16; 4],
    /// Global tile horizontal offset register.
    pub offsetx: u16,
    /// Global tile vertical offset register.
    pub offsety: u16,
    /// Screen flip bit (`0x01` written to BCU port `0x01`).
    pub flipscreen: bool,
    /// Board-specific scroll X fine adjustment (normal).
    pub dx: i32,
    /// Board-specific scroll Y fine adjustment (normal).
    pub dy: i32,
    /// Board-specific scroll X fine adjustment (flipped).
    pub dx_flipped: i32,
    /// Board-specific scroll Y fine adjustment (flipped).
    pub dy_flipped: i32,
    /// Enables Rally Bike's stuck-bit `tileram_r` quirk on word 0.
    pub rallybik_read_quirk: bool,
}

impl ToaplanBcu {
    /// Creates a BCU instance from decoded 8x8 tile data and board scroll offsets.
    #[must_use]
    pub fn new(
        tiles: Vec<u8>,
        dx: i32,
        dy: i32,
        dx_flipped: i32,
        dy_flipped: i32,
        rallybik_read_quirk: bool,
    ) -> Self {
        let num_tiles = (tiles.len() / 64).max(1);
        Self {
            vram: vec![0; 4 * 0x1000],
            tiles,
            num_tiles,
            ram_offs: 0,
            scrollx: [0; 4],
            scrolly: [0; 4],
            offsetx: 0,
            offsety: 0,
            flipscreen: false,
            dx,
            dy,
            dx_flipped,
            dy_flipped,
            rallybik_read_quirk,
        }
    }

    /// Resets BCU registers and clears tilemap VRAM.
    pub fn reset(&mut self) {
        self.vram.fill(0);
        self.ram_offs = 0;
        self.scrollx = [0; 4];
        self.scrolly = [0; 4];
        self.offsetx = 0;
        self.offsety = 0;
        self.flipscreen = false;
    }

    /// Reads a 16-bit word from the `0x00..=0x1F` BCU host register space.
    #[must_use]
    pub fn read_word(&self, offset: u32) -> u16 {
        match offset & 0x1E {
            0x02 => self.ram_offs,
            0x04 => {
                let layer = usize::from(self.ram_offs >> 12);
                let offs = usize::from(self.ram_offs & 0x0FFF);
                if layer < 4 {
                    let mut data = (self.vram[layer * 0x1000 + offs] >> 16) as u16;
                    if self.rallybik_read_quirk {
                        data |= (data & 0xF000) >> 4;
                        data |= (data & 0x0030) << 2;
                    }
                    data
                } else {
                    0
                }
            }
            0x06 => {
                let layer = usize::from(self.ram_offs >> 12);
                let offs = usize::from(self.ram_offs & 0x0FFF);
                if layer < 4 { (self.vram[layer * 0x1000 + offs] & 0xFFFF) as u16 } else { 0 }
            }
            0x10..=0x1E => {
                let reg = ((offset - 0x10) >> 1) as usize;
                let layer = reg >> 1;
                if (reg & 1) == 0 { self.scrollx[layer] } else { self.scrolly[layer] }
            }
            _ => 0,
        }
    }

    /// Writes a 16-bit word (with byte mask) to the `0x00..=0x1F` BCU host register space.
    pub fn write_word(&mut self, offset: u32, data: u16, mask: u16) {
        match offset & 0x1E {
            0x00 => {
                if (mask & 0x00FF) != 0 {
                    self.flipscreen = (data & 0x01) != 0;
                }
            }
            0x02 => {
                self.ram_offs = (self.ram_offs & !mask) | (data & mask);
            }
            0x04 => {
                let layer = usize::from(self.ram_offs >> 12);
                let offs = usize::from(self.ram_offs & 0x0FFF);
                if layer < 4 {
                    let idx = layer * 0x1000 + offs;
                    let m32 = u32::from(mask) << 16;
                    let d32 = u32::from(data & mask) << 16;
                    self.vram[idx] = (self.vram[idx] & !m32) | d32;
                }
            }
            0x06 => {
                let layer = usize::from(self.ram_offs >> 12);
                let offs = usize::from(self.ram_offs & 0x0FFF);
                if layer < 4 {
                    let idx = layer * 0x1000 + offs;
                    let m32 = u32::from(mask);
                    let d32 = u32::from(data & mask);
                    self.vram[idx] = (self.vram[idx] & !m32) | d32;
                }
            }
            0x10..=0x1E => {
                let reg = ((offset - 0x10) >> 1) as usize;
                let layer = reg >> 1;
                if (reg & 1) == 0 {
                    self.scrollx[layer] = (self.scrollx[layer] & !mask) | (data & mask);
                } else {
                    self.scrolly[layer] = (self.scrolly[layer] & !mask) | (data & mask);
                }
            }
            _ => {}
        }
    }

    /// Writes the global tile offset registers (`offset = 0` for X, `2` for Y).
    pub fn write_tile_offsets(&mut self, offset: u32, data: u16, mask: u16) {
        if (offset & 2) == 0 {
            self.offsetx = (self.offsetx & !mask) | (data & mask);
        } else {
            self.offsety = (self.offsety & !mask) | (data & mask);
        }
    }

    /// Renders all 4 BCU tilemaps into `fb` and records per-pixel tile priority (`0..=15`)
    /// into `pri_buf` (`SCREEN_WIDTH * SCREEN_HEIGHT`).
    pub fn render(
        &self,
        fb: &mut Framebuffer,
        pri_buf: &mut [u8],
        palette: &[[u8; 4]; 0x400],
        vis_y: i32,
    ) {
        let fb_pixels = fb.rgba_mut();
        pri_buf.fill(0);

        let mut base_x = [0i32; 4];
        let mut base_y = [0i32; 4];
        for layer in 0..4 {
            let sx = i32::from(self.scrollx[layer] >> 7) - i32::from(self.offsetx);
            let sy = i32::from(self.scrolly[layer] >> 7) - i32::from(self.offsety);
            let layer_shift = 6 - (layer as i32) * 2;
            let scrolldx =
                if self.flipscreen { self.dx_flipped + layer_shift } else { self.dx - layer_shift };
            let scrolldy = if self.flipscreen { self.dy_flipped } else { self.dy };
            base_x[layer] = sx - scrolldx;
            base_y[layer] = sy - scrolldy;
        }

        // First draw layer 0 opaquely (including invisible / priority 0 tiles).
        {
            let vram0 = &self.vram[0..0x1000];
            let bx = base_x[0];
            let by = base_y[0];
            for y in 0..SCREEN_HEIGHT {
                let sy = y as i32 + vis_y;
                let ty = if self.flipscreen {
                    (vis_y + SCREEN_HEIGHT as i32 - 1 - sy + by) & 511
                } else {
                    (sy + by) & 511
                } as usize;
                let tile_row = (ty >> 3) * 64;
                let py = ty & 7;
                let row_off = y * SCREEN_WIDTH;
                for x in 0..SCREEN_WIDTH {
                    let tx = if self.flipscreen {
                        (SCREEN_WIDTH as i32 - 1 - x as i32 + bx) & 511
                    } else {
                        (x as i32 + bx) & 511
                    } as usize;
                    let entry = vram0[tile_row + (tx >> 3)];
                    let tile = ((entry & 0x7FFF) as usize) % self.num_tiles;
                    let color = (((entry >> 16) & 0x3F) as usize) << 4;
                    let pen = self.tiles[tile * 64 + py * 8 + (tx & 7)] as usize;
                    let rgba = palette[(color | pen) & 0x3FF];
                    let dst = (row_off + x) * 4;
                    fb_pixels[dst..dst + 4].copy_from_slice(&rgba);
                }
            }
        }

        // Then composite layers 3, 2, 1, 0 in priority order 1..=15.
        // Because priorities strictly increase and layers within a priority draw 3 -> 2 -> 1 -> 0,
        // drawing in single pass per layer (3, 2, 1, 0) while checking `entry_pri >= pri_buf[px]`
        // (and `entry_pri > 0`) produces the exact same pixel and priority as 15 nested passes!
        for layer in (0..4).rev() {
            let vram = &self.vram[layer * 0x1000..(layer + 1) * 0x1000];
            let bx = base_x[layer];
            let by = base_y[layer];
            for y in 0..SCREEN_HEIGHT {
                let sy = y as i32 + vis_y;
                let ty = if self.flipscreen {
                    (vis_y + SCREEN_HEIGHT as i32 - 1 - sy + by) & 511
                } else {
                    (sy + by) & 511
                } as usize;
                let tile_row = (ty >> 3) * 64;
                let py = ty & 7;
                let row_off = y * SCREEN_WIDTH;
                for x in 0..SCREEN_WIDTH {
                    let tx = if self.flipscreen {
                        (SCREEN_WIDTH as i32 - 1 - x as i32 + bx) & 511
                    } else {
                        (x as i32 + bx) & 511
                    } as usize;
                    let entry = vram[tile_row + (tx >> 3)];
                    if (entry & 0x8000) != 0 {
                        continue;
                    }
                    let pri = (entry >> 28) as u8;
                    if pri == 0 {
                        continue;
                    }
                    let px_idx = row_off + x;
                    if pri < pri_buf[px_idx] {
                        continue;
                    }
                    let tile = ((entry & 0x7FFF) as usize) % self.num_tiles;
                    let pen = self.tiles[tile * 64 + py * 8 + (tx & 7)] as usize;
                    if pen == 0 {
                        continue;
                    }
                    let color = (((entry >> 16) & 0x3F) as usize) << 4;
                    let rgba = palette[(color | pen) & 0x3FF];
                    let dst = px_idx * 4;
                    fb_pixels[dst..dst + 4].copy_from_slice(&rgba);
                    pri_buf[px_idx] = pri;
                }
            }
        }
    }
}

impl Stateful for ToaplanBcu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TBCU", 1, |io, _| {
            for w in &mut self.vram {
                w.state(io);
            }
            self.ram_offs.state(io);
            state_u16_slice(io, &mut self.scrollx);
            state_u16_slice(io, &mut self.scrolly);
            self.offsetx.state(io);
            self.offsety.state(io);
            self.flipscreen.state(io);
        });
    }
}

/// Toaplan FCU variable-size buffered sprite generator (up to 256 sprites, 8x8..128x128).
#[derive(Clone, Debug)]
pub struct ToaplanFcu {
    /// Live sprite RAM (1024 x 16-bit words = 256 sprites).
    pub spriteram: [u16; 0x400],
    /// Live sprite size LUT RAM (64 x 16-bit words).
    pub spritesizeram: [u16; 0x40],
    /// VBLANK-latched sprite RAM rendered to screen.
    pub buffered_spriteram: [u16; 0x400],
    /// VBLANK-latched sprite size LUT RAM rendered to screen.
    pub buffered_spritesizeram: [u16; 0x40],
    /// Pre-decoded 8x8 4bpp sprite tiles (64 bytes per tile).
    pub tiles: Vec<u8>,
    /// Total number of decoded 8x8 sprite tiles.
    pub num_tiles: usize,
    /// Auto-incrementing sprite RAM word pointer.
    pub spriteram_offs: u16,
    /// Sprite layer flip flag (`bit 7` of flip port).
    pub flipscreen: bool,
}

impl ToaplanFcu {
    /// Creates an FCU sprite generator from decoded 8x8 sprite tile data.
    #[must_use]
    pub fn new(tiles: Vec<u8>) -> Self {
        let num_tiles = (tiles.len() / 64).max(1);
        Self {
            spriteram: [0; 0x400],
            spritesizeram: [0; 0x40],
            buffered_spriteram: [0; 0x400],
            buffered_spritesizeram: [0; 0x40],
            tiles,
            num_tiles,
            spriteram_offs: 0,
            flipscreen: false,
        }
    }

    /// Resets sprite RAM, buffers, and pointer.
    pub fn reset(&mut self) {
        self.spriteram.fill(0);
        self.spritesizeram.fill(0);
        self.buffered_spriteram.fill(0);
        self.buffered_spritesizeram.fill(0);
        self.spriteram_offs = 0;
        self.flipscreen = false;
    }

    /// Latches live sprite and size LUT RAM into the display buffer at VBLANK start.
    pub fn vblank_latch(&mut self) {
        self.buffered_spriteram.copy_from_slice(&self.spriteram);
        self.buffered_spritesizeram.copy_from_slice(&self.spritesizeram);
    }

    /// Writes the FCU flipscreen register (bit 7 enables 180-degree sprite flip).
    pub fn write_flipscreen(&mut self, data: u8) {
        self.flipscreen = (data & 0x80) != 0;
    }

    /// Reads a 16-bit word from the `0x0..=0x7` FCU host register space.
    #[must_use]
    pub fn read_word(&self, offset: u32, in_vblank: bool) -> u16 {
        match offset & 6 {
            0 => u16::from(in_vblank),
            2 => self.spriteram_offs,
            4 => self.spriteram[usize::from(self.spriteram_offs) & 0x3FF],
            6 => self.spritesizeram[usize::from(self.spriteram_offs) & 0x3F],
            _ => 0,
        }
    }

    /// Writes a 16-bit word (with byte mask) to the `0x0..=0x7` FCU host register space.
    pub fn write_word(&mut self, offset: u32, data: u16, mask: u16) {
        match offset & 6 {
            2 => {
                self.spriteram_offs = (self.spriteram_offs & !mask) | (data & mask);
            }
            4 => {
                let idx = usize::from(self.spriteram_offs) & 0x3FF;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
                if usize::from(self.spriteram_offs) < self.spriteram.len() {
                    self.spriteram_offs = self.spriteram_offs.wrapping_add(1);
                }
            }
            6 => {
                let idx = usize::from(self.spriteram_offs) & 0x3F;
                self.spritesizeram[idx] = (self.spritesizeram[idx] & !mask) | (data & mask);
                if usize::from(self.spriteram_offs) < self.spritesizeram.len() {
                    self.spriteram_offs = self.spriteram_offs.wrapping_add(1);
                }
            }
            _ => {}
        }
    }

    /// Renders buffered FCU sprites into `fb` respecting per-pixel tile priorities in `pri_buf`.
    pub fn render(
        &self,
        fb: &mut Framebuffer,
        pri_buf: &[u8],
        palette: &[[u8; 4]; 0x400],
        vis_y: i32,
    ) {
        let fb_pixels = fb.rgba_mut();
        let src = &self.buffered_spriteram;
        let size = &self.buffered_spritesizeram;

        let mut offs = src.len() - 4;
        loop {
            let word0 = src[offs];
            if (word0 & 0x8000) == 0 {
                let attrib = src[offs + 1];
                let pri = ((attrib >> 12) & 0x0F) as u8;
                // Sprite priority 0 is hidden behind priority 0 background (pri_mask = ~0).
                if pri > 0 {
                    let mut sprite = usize::from(word0 & 0x7FFF);
                    let color = usize::from(attrib & 0x3F) << 4;
                    let sizeram_ptr = usize::from((attrib >> 6) & 0x3F);
                    let size_word = size[sizeram_ptr];
                    let sizex = i32::from(size_word & 0x0F) * 8;
                    let sizey = i32::from((size_word >> 4) & 0x0F) * 8;

                    let mut sx_base = i32::from((src[offs + 2] >> 7) & 0x1FF);
                    let mut sy_base = i32::from((src[offs + 3] >> 7) & 0x1FF);
                    if sx_base >= 0x180 {
                        sx_base -= 0x200;
                    }
                    if sy_base >= 0x180 {
                        sy_base -= 0x200;
                    }

                    if self.flipscreen {
                        sx_base = SCREEN_WIDTH as i32 - (sx_base + 8);
                        sy_base = SCREEN_HEIGHT as i32 - (sy_base + 8) + vis_y * 2;
                    }

                    let mut dim_y = 0;
                    while dim_y < sizey {
                        let sy =
                            if self.flipscreen { sy_base - dim_y } else { sy_base + dim_y } - vis_y;
                        let mut dim_x = 0;
                        while dim_x < sizex {
                            let sx =
                                if self.flipscreen { sx_base - dim_x } else { sx_base + dim_x };
                            let tile_idx = sprite % self.num_tiles;
                            let tile = &self.tiles[tile_idx * 64..(tile_idx + 1) * 64];

                            if sx > -8
                                && sx < SCREEN_WIDTH as i32
                                && sy > -8
                                && sy < SCREEN_HEIGHT as i32
                            {
                                for py in 0..8 {
                                    let dy = sy + py;
                                    if dy < 0 || dy >= SCREEN_HEIGHT as i32 {
                                        continue;
                                    }
                                    let ty = if self.flipscreen { 7 - py } else { py } as usize;
                                    let row_off = dy as usize * SCREEN_WIDTH;
                                    for px in 0..8 {
                                        let dx = sx + px;
                                        if dx < 0 || dx >= SCREEN_WIDTH as i32 {
                                            continue;
                                        }
                                        let tx = if self.flipscreen { 7 - px } else { px } as usize;
                                        let pen = tile[ty * 8 + tx] as usize;
                                        if pen == 0 {
                                            continue;
                                        }
                                        let px_idx = row_off + dx as usize;
                                        if pri > pri_buf[px_idx] {
                                            let rgba = palette[(color | pen) & 0x3FF];
                                            let dst = px_idx * 4;
                                            fb_pixels[dst..dst + 4].copy_from_slice(&rgba);
                                        }
                                    }
                                }
                            }

                            sprite += 1;
                            dim_x += 8;
                        }
                        dim_y += 8;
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

impl Stateful for ToaplanFcu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TFCU", 1, |io, _| {
            state_u16_slice(io, &mut self.spriteram);
            state_u16_slice(io, &mut self.spritesizeram);
            state_u16_slice(io, &mut self.buffered_spriteram);
            state_u16_slice(io, &mut self.buffered_spritesizeram);
            self.spriteram_offs.state(io);
            self.flipscreen.state(io);
        });
    }
}

/// Toaplan SCU 16x16 buffered sprite generator (`rallybik`).
#[derive(Clone, Debug)]
pub struct ToaplanScu {
    /// Live sprite RAM (2048 x 16-bit words = 512 sprites).
    pub spriteram: Vec<u16>,
    /// VBLANK-latched sprite RAM.
    pub buffered_spriteram: Vec<u16>,
    /// Pre-decoded 16x16 4bpp sprite tiles (256 bytes per sprite).
    pub sprites: Vec<u8>,
    /// Total number of decoded 16x16 sprites.
    pub num_sprites: usize,
    /// Horizontal base offset.
    pub xoffs: i32,
    /// Extra horizontal offset when `flipx` is set.
    pub xoffs_flipped: i32,
}

impl ToaplanScu {
    /// Creates an SCU sprite generator from decoded 16x16 sprite tiles.
    #[must_use]
    pub fn new(sprites: Vec<u8>, xoffs: i32, xoffs_flipped: i32) -> Self {
        let num_sprites = (sprites.len() / 256).max(1);
        Self {
            spriteram: vec![0; 0x800],
            buffered_spriteram: vec![0; 0x800],
            sprites,
            num_sprites,
            xoffs,
            xoffs_flipped,
        }
    }

    /// Clears live and buffered sprite RAM.
    pub fn reset(&mut self) {
        self.spriteram.fill(0);
        self.buffered_spriteram.fill(0);
    }

    /// Latches live sprite RAM into the display buffer at VBLANK start.
    pub fn vblank_latch(&mut self) {
        self.buffered_spriteram.copy_from_slice(&self.spriteram);
    }

    /// Renders buffered 16x16 SCU sprites with Rally Bike's 4-band priority comparison.
    pub fn render(&self, fb: &mut Framebuffer, pri_buf: &[u8], palette: &[[u8; 4]; 0x400]) {
        let fb_pixels = fb.rgba_mut();
        let src = &self.buffered_spriteram;
        let mut offs = src.len() - 4;
        loop {
            let attrib = src[offs + 1];
            let pri = ((attrib >> 10) & 3) as u8;
            if pri != 0 {
                let sy_raw = i32::from(src[offs + 3] >> 7);
                if sy_raw != 0x0100 {
                    let sprite = usize::from(src[offs] & 0x7FF) % self.num_sprites;
                    let color = usize::from(attrib & 0x3F) << 4;
                    let flipx = (attrib & 0x0100) != 0;
                    let flipy = (attrib & 0x0200) != 0;
                    let mut sx = i32::from(src[offs + 2] >> 7);
                    if flipx {
                        sx -= self.xoffs_flipped;
                    }
                    sx -= self.xoffs;
                    let sy = sy_raw - 16;
                    // Rally Bike maps tile pri 0..4 -> band 0, 5..8 -> band 1, 9..12 -> band 2, 13..15 -> band 3.
                    // Sprite pri 1..3 draws over tile pri <= pri * 4.
                    let max_tile_pri = pri * 4;
                    let tile = &self.sprites[sprite * 256..(sprite + 1) * 256];
                    for py in 0..16 {
                        let dy = sy + py;
                        if dy < 0 || dy >= SCREEN_HEIGHT as i32 {
                            continue;
                        }
                        let ty = if flipy { 15 - py } else { py } as usize;
                        let row_off = dy as usize * SCREEN_WIDTH;
                        for px in 0..16 {
                            let dx = sx + px;
                            if dx < 0 || dx >= SCREEN_WIDTH as i32 {
                                continue;
                            }
                            let tx = if flipx { 15 - px } else { px } as usize;
                            let pen = tile[ty * 16 + tx] as usize;
                            if pen == 0 {
                                continue;
                            }
                            let px_idx = row_off + dx as usize;
                            if pri_buf[px_idx] <= max_tile_pri {
                                let rgba = palette[(color | pen) & 0x3FF];
                                let dst = px_idx * 4;
                                fb_pixels[dst..dst + 4].copy_from_slice(&rgba);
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

impl Stateful for ToaplanScu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSCU", 1, |io, _| {
            state_u16_slice(io, &mut self.spriteram);
            state_u16_slice(io, &mut self.buffered_spriteram);
        });
    }
}

/// Single-VDP Toaplan L7A0498 GP9001 graphics controller (used by `pipibibs`).
#[derive(Clone, Debug)]
pub struct Gp9001Single {
    /// Three 32x32 16x16-tile layers (`BG`, `FG`, `TOP`), `0x800` u16 words each (`0x1800` total).
    pub tmap_ram: Vec<u16>,
    /// Live sprite RAM (`0x400` u16 words = 256 sprites).
    pub spriteram: [u16; 0x400],
    /// VBLANK-latched sprite RAM.
    pub buffered_spriteram: [u16; 0x400],
    /// Pre-decoded 8x8 4bpp tiles (64 bytes per 8x8 tile; each 16x16 tile uses 4 consecutive 8x8 tiles).
    pub tiles_8x8: Vec<u8>,
    /// Number of decoded 8x8 tiles.
    pub num_tiles_8x8: usize,
    /// Auto-incrementing VRAM word offset (`0x0000..=0x1FFF`).
    pub voffs: u16,
    /// Selected scroll/control register (`0x00..=0x8F`).
    pub scroll_reg: u8,
    /// Tilemap scroll X registers (BG, FG, TOP).
    pub tm_scrollx: [u16; 3],
    /// Tilemap scroll Y registers (BG, FG, TOP).
    pub tm_scrolly: [u16; 3],
    /// Tilemap flip X/Y flags (`bit 0 = flipx, bit 1 = flipy`).
    pub tm_flip: [u8; 3],
    /// Sprite scroll X (signed 9-bit stored in i16).
    pub sp_scrollx: i16,
    /// Sprite scroll Y (signed 9-bit stored in i16).
    pub sp_scrolly: i16,
    /// Sprite flip X/Y flags (`bit 0 = flipx, bit 1 = flipy`).
    pub sp_flip: u8,
    /// Latched VINT output line (cleared by writing scroll register `0x0F`).
    pub vint_asserted: bool,
}

impl Gp9001Single {
    const TM_DX_NORM: [i32; 3] = [-0x1D6, -0x1D8, -0x1DA];
    const TM_DX_FLIP: [i32; 3] = [-0x229, -0x227, -0x225];
    const TM_DY_NORM: i32 = -0x1EF;
    const TM_DY_FLIP: i32 = -0x210;
    const SP_DX_NORM: i32 = -0x1CC;
    const SP_DX_FLIP: i32 = -0x17B;
    const SP_DY_NORM: i32 = -0x1EF;
    const SP_DY_FLIP: i32 = -0x108;

    /// Creates a GP9001 VDP from raw `gp9001` ROM bytes.
    #[must_use]
    pub fn new(gfx_rom: &[u8]) -> Self {
        let tiles_8x8 = decode_toaplan_8x8_tiles(gfx_rom);
        let num_tiles_8x8 = (tiles_8x8.len() / 64).max(1);
        let mut vdp = Self {
            tmap_ram: vec![0; 0x1800],
            spriteram: [0; 0x400],
            buffered_spriteram: [0; 0x400],
            tiles_8x8,
            num_tiles_8x8,
            voffs: 0,
            scroll_reg: 0,
            tm_scrollx: [0; 3],
            tm_scrolly: [0; 3],
            tm_flip: [0; 3],
            sp_scrollx: 0,
            sp_scrolly: 0,
            sp_flip: 0,
            vint_asserted: false,
        };
        vdp.reset();
        vdp
    }

    /// Resets GP9001 registers and clears VRAM/sprite RAM.
    pub fn reset(&mut self) {
        self.tmap_ram.fill(0);
        self.spriteram.fill(0);
        self.buffered_spriteram.fill(0);
        self.voffs = 0;
        self.scroll_reg = 0;
        self.tm_scrollx = [0; 3];
        self.tm_scrolly = [0; 3];
        self.tm_flip = [0; 3];
        self.sp_scrollx = Self::mask_sp_scroll(Self::SP_DX_NORM);
        self.sp_scrolly = Self::mask_sp_scroll(Self::SP_DY_NORM);
        self.sp_flip = 0;
        self.vint_asserted = false;
    }

    #[inline]
    fn mask_sp_scroll(val: i32) -> i16 {
        let raw = (val as u16) as i16;
        if (raw as u16 & 0x8000) != 0 { (raw as u16 | 0xFE00) as i16 } else { raw & 0x01FF }
    }

    /// Latches sprite RAM at VBLANK start.
    pub fn vblank_latch(&mut self) {
        self.buffered_spriteram.copy_from_slice(&self.spriteram);
    }

    /// Reads a 16-bit word from the `0x00..=0x0D` GP9001 host interface.
    pub fn read_word(&mut self, offset: u32, vpos: u32) -> u16 {
        match offset & 0x0C {
            0x04 => {
                let offs = usize::from(self.voffs & 0x1FFF);
                self.voffs = self.voffs.wrapping_add(1);
                if offs < 0x1800 { self.tmap_ram[offs] } else { self.spriteram[offs & 0x3FF] }
            }
            0x0C => {
                let adj = (vpos + 15) % 262;
                u16::from(adj >= 245)
            }
            _ => 0xFFFF,
        }
    }

    /// Writes a 16-bit word (with byte mask) to the `0x00..=0x0D` GP9001 host interface.
    pub fn write_word(&mut self, offset: u32, data: u16, mask: u16) {
        match offset & 0x0C {
            0x00 => {
                self.voffs = (self.voffs & !mask) | (data & mask);
            }
            0x04 => {
                let offs = usize::from(self.voffs & 0x1FFF);
                self.voffs = self.voffs.wrapping_add(1);
                if offs < 0x1800 {
                    self.tmap_ram[offs] = (self.tmap_ram[offs] & !mask) | (data & mask);
                } else {
                    let sidx = offs & 0x3FF;
                    self.spriteram[sidx] = (self.spriteram[sidx] & !mask) | (data & mask);
                }
            }
            0x08 => {
                if (mask & 0x00FF) != 0 {
                    self.scroll_reg = (data & 0x8F) as u8;
                }
            }
            0x0C => {
                let flip = (self.scroll_reg & 0x80) != 0;
                match self.scroll_reg & 0x7F {
                    0x00 | 0x02 | 0x04 => {
                        let layer = usize::from((self.scroll_reg & 0x06) >> 1);
                        self.tm_scrollx[layer] = (self.tm_scrollx[layer] & !mask) | (data & mask);
                        if flip {
                            self.tm_flip[layer] |= 1;
                        } else {
                            self.tm_flip[layer] &= !1;
                        }
                    }
                    0x01 | 0x03 | 0x05 => {
                        let layer = usize::from((self.scroll_reg & 0x06) >> 1);
                        self.tm_scrolly[layer] = (self.tm_scrolly[layer] & !mask) | (data & mask);
                        if flip {
                            self.tm_flip[layer] |= 2;
                        } else {
                            self.tm_flip[layer] &= !2;
                        }
                    }
                    0x06 => {
                        let adj = data.wrapping_add(if flip {
                            Self::SP_DX_FLIP as u16
                        } else {
                            Self::SP_DX_NORM as u16
                        });
                        let merged = ((self.sp_scrollx as u16) & !mask) | (adj & mask);
                        self.sp_scrollx = Self::mask_sp_scroll(i32::from(merged));
                        if flip {
                            self.sp_flip |= 1;
                        } else {
                            self.sp_flip &= !1;
                        }
                    }
                    0x07 => {
                        let adj = data.wrapping_add(if flip {
                            Self::SP_DY_FLIP as u16
                        } else {
                            Self::SP_DY_NORM as u16
                        });
                        let merged = ((self.sp_scrolly as u16) & !mask) | (adj & mask);
                        self.sp_scrolly = Self::mask_sp_scroll(i32::from(merged));
                        if flip {
                            self.sp_flip |= 2;
                        } else {
                            self.sp_flip &= !2;
                        }
                    }
                    0x0E | 0x0F => {
                        self.vint_asserted = false;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn wrap_tile(&self, idx: usize) -> usize {
        let n = self.num_tiles_8x8;
        if n.is_power_of_two() { idx & (n - 1) } else { idx % n }
    }

    /// Renders all 3 GP9001 tilemaps and buffered sprites into `fb`.
    pub fn render(&self, fb: &mut Framebuffer, palette: &[[u8; 4]; 0x800]) {
        let fb_pixels = fb.rgba_mut();
        let bg = palette[0];
        for chunk in fb_pixels.as_chunks_mut::<4>().0 {
            chunk.copy_from_slice(&bg);
        }

        let mut pri_buf = vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT];
        self.draw_tilemap::<true>(fb_pixels, &mut pri_buf, palette, 0);
        self.draw_tilemap::<false>(fb_pixels, &mut pri_buf, palette, 1);
        self.draw_tilemap::<false>(fb_pixels, &mut pri_buf, palette, 2);
        self.draw_sprites(fb_pixels, &mut pri_buf, palette);
    }

    fn draw_tilemap<const FIRST_LAYER: bool>(
        &self,
        fb_pixels: &mut [u8],
        pri_buf: &mut [u8],
        palette: &[[u8; 4]; 0x800],
        layer: usize,
    ) {
        let vram = &self.tmap_ram[layer * 0x800..(layer + 1) * 0x800];
        let flipx = (self.tm_flip[layer] & 1) != 0;
        let flipy = (self.tm_flip[layer] & 2) != 0;
        let scrollx = if flipx {
            -(i32::from(self.tm_scrollx[layer]) + Self::TM_DX_FLIP[layer])
        } else {
            i32::from(self.tm_scrollx[layer]) + Self::TM_DX_NORM[layer]
        };
        let scrolly = if flipy {
            -(i32::from(self.tm_scrolly[layer]) + Self::TM_DY_FLIP)
        } else {
            i32::from(self.tm_scrolly[layer]) + Self::TM_DY_NORM
        };

        for y in 0..SCREEN_HEIGHT {
            let ty = if flipy {
                (SCREEN_HEIGHT as i32 - 1 - y as i32 + scrolly) & 511
            } else {
                (y as i32 + scrolly) & 511
            } as usize;
            let row_tile = (ty >> 4) * 32;
            let sub_y = (ty >> 3) & 1;
            let py = ty & 7;
            let dst_row = y * SCREEN_WIDTH;
            let pri_row = &mut pri_buf[dst_row..dst_row + SCREEN_WIDTH];
            let fb_row = &mut fb_pixels[dst_row * 4..(dst_row + SCREEN_WIDTH) * 4];

            let mut x = 0usize;
            if !flipx {
                while x < SCREEN_WIDTH {
                    let tx = ((x as i32 + scrollx) & 511) as usize;
                    let fine_x = tx & 7;
                    let span = (8 - fine_x).min(SCREEN_WIDTH - x);
                    let cell = row_tile + (tx >> 4);
                    let attrib = vram[cell * 2];
                    let tile16 = usize::from(vram[cell * 2 + 1]);
                    let sub_x = (tx >> 3) & 1;
                    let tile8 = self.wrap_tile(tile16 * 4 + sub_y * 2 + sub_x);
                    let tile_row = &self.tiles_8x8[tile8 * 64 + py * 8..tile8 * 64 + py * 8 + 8];
                    let pri = ((attrib >> 8) & 0x0E) as u8;
                    let color = usize::from(attrib & 0x7F) << 4;
                    for k in 0..span {
                        let pen = tile_row[fine_x + k] as usize;
                        if pen != 0 && (FIRST_LAYER || pri >= pri_row[x + k]) {
                            let rgba = palette[(color | pen) & 0x7FF];
                            let dst = (x + k) * 4;
                            fb_row[dst..dst + 4].copy_from_slice(&rgba);
                            pri_row[x + k] = pri;
                        }
                    }
                    x += span;
                }
            } else {
                while x < SCREEN_WIDTH {
                    let tx = ((SCREEN_WIDTH as i32 - 1 - x as i32 + scrollx) & 511) as usize;
                    let fine_x = tx & 7;
                    let span = (fine_x + 1).min(SCREEN_WIDTH - x);
                    let cell = row_tile + (tx >> 4);
                    let attrib = vram[cell * 2];
                    let tile16 = usize::from(vram[cell * 2 + 1]);
                    let sub_x = (tx >> 3) & 1;
                    let tile8 = self.wrap_tile(tile16 * 4 + sub_y * 2 + sub_x);
                    let tile_row = &self.tiles_8x8[tile8 * 64 + py * 8..tile8 * 64 + py * 8 + 8];
                    let pri = ((attrib >> 8) & 0x0E) as u8;
                    let color = usize::from(attrib & 0x7F) << 4;
                    for k in 0..span {
                        let pen = tile_row[fine_x - k] as usize;
                        if pen != 0 && (FIRST_LAYER || pri >= pri_row[x + k]) {
                            let rgba = palette[(color | pen) & 0x7FF];
                            let dst = (x + k) * 4;
                            fb_row[dst..dst + 4].copy_from_slice(&rgba);
                            pri_row[x + k] = pri;
                        }
                    }
                    x += span;
                }
            }
        }
    }

    fn draw_sprites(&self, fb_pixels: &mut [u8], pri_buf: &mut [u8], palette: &[[u8; 4]; 0x800]) {
        let src = &self.buffered_spriteram;
        let sp_flipx = (self.sp_flip & 1) != 0;
        let sp_flipy = (self.sp_flip & 2) != 0;
        let mut sx_prev = 0i32;
        let mut sy_prev = 0i32;

        for idx in 0..256 {
            let offs = idx * 4;
            let attrib = src[offs];
            let sprite_raw = ((usize::from(attrib & 0x03)) << 16) | usize::from(src[offs + 1]);
            let x_word = src[offs + 2];
            let y_word = src[offs + 3];
            let multi = (attrib & 0x4000) != 0;

            let mut sx = i32::from(x_word >> 7);
            let mut sy = i32::from(y_word >> 7);
            if multi {
                sx = (sx + sx_prev) & 0x1FF;
                sy = (sy + sy_prev) & 0x1FF;
            }
            sx_prev = sx;
            sy_prev = sy;

            if (attrib & 0x8000) == 0 {
                continue;
            }
            let pri = ((attrib >> 8) & 0x0F) as u8;

            let color = (usize::from((attrib >> 2) & 0x3F) << 4) + 0x400;
            let flipx = ((attrib & 0x1000) != 0) ^ sp_flipx;
            let flipy = ((attrib & 0x2000) != 0) ^ sp_flipy;
            let sizex = i32::from(x_word & 0x0F) + 1;
            let sizey = i32::from(y_word & 0x0F) + 1;

            let mut draw_x = sx - i32::from(self.sp_scrollx);
            let mut draw_y = sy - i32::from(self.sp_scrolly);
            if draw_x >= 0x180 {
                draw_x -= 0x200;
            } else if draw_x < -0x80 {
                draw_x += 0x200;
            }
            if draw_y >= 0x180 {
                draw_y -= 0x200;
            } else if draw_y < -0x80 {
                draw_y += 0x200;
            }
            if sp_flipx {
                draw_x = SCREEN_WIDTH as i32 - draw_x - sizex * 8;
            }
            if sp_flipy {
                draw_y = SCREEN_HEIGHT as i32 - draw_y - sizey * 8;
            }

            let mut sprite = sprite_raw;
            for ty in 0..sizey {
                let row_y = if flipy { draw_y + (sizey - 1 - ty) * 8 } else { draw_y + ty * 8 };
                if row_y <= -8 || row_y >= SCREEN_HEIGHT as i32 {
                    sprite += sizex as usize;
                    continue;
                }
                let dy_start = row_y.max(0);
                let dy_end = (row_y + 8).min(SCREEN_HEIGHT as i32);
                for tx in 0..sizex {
                    let col_x = if flipx { draw_x + (sizex - 1 - tx) * 8 } else { draw_x + tx * 8 };
                    if col_x > -8 && col_x < SCREEN_WIDTH as i32 {
                        let tile_idx = self.wrap_tile(sprite);
                        let tile = &self.tiles_8x8[tile_idx * 64..(tile_idx + 1) * 64];
                        let dx_start = col_x.max(0);
                        let dx_end = (col_x + 8).min(SCREEN_WIDTH as i32);
                        for dy in dy_start..dy_end {
                            let py = dy - row_y;
                            let sy_p = if flipy { 7 - py } else { py } as usize;
                            let tile_row = &tile[sy_p * 8..sy_p * 8 + 8];
                            let dst_row = dy as usize * SCREEN_WIDTH;
                            let pri_row = &mut pri_buf[dst_row..dst_row + SCREEN_WIDTH];
                            let fb_row = &mut fb_pixels[dst_row * 4..(dst_row + SCREEN_WIDTH) * 4];
                            for dx in dx_start..dx_end {
                                let px = dx - col_x;
                                let sx_p = if flipx { 7 - px } else { px } as usize;
                                let pen = tile_row[sx_p] as usize;
                                if pen != 0 && pri >= pri_row[dx as usize] {
                                    let rgba = palette[(color | pen) & 0x7FF];
                                    let dst = (dx as usize) * 4;
                                    fb_row[dst..dst + 4].copy_from_slice(&rgba);
                                    pri_row[dx as usize] = pri;
                                }
                            }
                        }
                    }
                    sprite += 1;
                }
            }
        }
    }
}

impl Stateful for Gp9001Single {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GP91", 1, |io, _| {
            state_u16_slice(io, &mut self.tmap_ram);
            state_u16_slice(io, &mut self.spriteram);
            state_u16_slice(io, &mut self.buffered_spriteram);
            self.voffs.state(io);
            self.scroll_reg.state(io);
            state_u16_slice(io, &mut self.tm_scrollx);
            state_u16_slice(io, &mut self.tm_scrolly);
            self.tm_flip.state(io);
            self.sp_scrollx.state(io);
            self.sp_scrolly.state(io);
            self.sp_flip.state(io);
            self.vint_asserted.state(io);
        });
    }
}
