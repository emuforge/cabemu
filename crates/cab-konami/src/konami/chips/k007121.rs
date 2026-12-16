//! Mid-80s Konami custom video ASICs:
//! - [`K007121`]: Dual 32x32 tilemap + 264-block sprite controller (`contra`, `combatsc`, `flkatck`, `hcastle`, `fastlane`, `labyrunr`)
//! - [`K007342`]: Dual 64x32 tilemap controller with row/column scroll (`battlnts`, `bladestl`, `rockrage`)
//! - [`K007420`]: Zooming sprite generator paired with `K007342` (`battlnts`, `bladestl`, `rockrage`)
//! - [`K005885`]: Early Konami tilemap + sprite controller (`jackal`, `ddribble`)
//!
//! Hardware register maps and sprite formats are derived from audited MAME `mame0289`
//! sources (`k007121.cpp`, `k007342.cpp`, `k007420.cpp`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::{ClipRect, GfxBank, KonamiPalette, KonamiSurface};

// ---------------------------------------------------------------------------
// K007121: Tilemap + Sprite controller
// ---------------------------------------------------------------------------

/// Konami `007121` video controller (control registers, scroll RAM, and sprite renderer).
#[derive(Clone, Debug)]
pub struct K007121 {
    /// 8 control registers (`0..8`).
    pub ctrlram: [u8; 8],
    /// 64-byte row/column scroll RAM.
    pub scrollram: [u8; 0x40],
    /// Latched 2 KiB sprite buffer copied at VBlank.
    pub sprites_buffer: [u8; 0x800],
    /// Current screen flip state (`ctrlram[7] bit 3`).
    pub flipscreen: bool,
    /// Horizontal sprite offset (normal orientation).
    pub spr_dx: i32,
    /// Horizontal sprite offset (flipped orientation).
    pub spr_flip_dx: i32,
}

impl Default for K007121 {
    fn default() -> Self {
        Self::new()
    }
}

impl K007121 {
    /// Creates a reset `K007121`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ctrlram: [0; 8],
            scrollram: [0; 0x40],
            sprites_buffer: [0; 0x800],
            flipscreen: false,
            spr_dx: 0,
            spr_flip_dx: 0,
        }
    }

    /// Resets control registers and sprite buffer.
    pub fn reset(&mut self) {
        self.ctrlram = [0; 8];
        self.scrollram = [0; 0x40];
        self.sprites_buffer = [0; 0x800];
        self.flipscreen = false;
    }

    /// Writes control register `offset & 7`.
    ///
    /// Returns `(clear_nmi, clear_irq, clear_firq)` edge signals.
    pub fn ctrl_w(&mut self, offset: usize, data: u8) -> (bool, bool, bool) {
        let idx = offset & 7;
        let mut clear = (false, false, false);
        if idx == 7 {
            let cleared = !data & self.ctrlram[7];
            clear = ((cleared & 1) != 0, (cleared & 2) != 0, (cleared & 4) != 0);
            self.flipscreen = (data & 0x08) != 0;
        }
        self.ctrlram[idx] = data;
        clear
    }

    /// Reads control register `offset & 7`.
    #[inline]
    #[must_use]
    pub fn ctrl_r(&self, offset: usize) -> u8 {
        self.ctrlram[offset & 7]
    }

    /// Decodes a `K007121` tile code and color attributes from `(attr, code_lo)` using `ctrlram[3..=6]`.
    ///
    /// Returns `(tile_code, color, flip_x, flip_y, high_priority)`.
    #[must_use]
    pub fn decode_tile(&self, attr: u8, code_lo: u8) -> (usize, usize, bool, bool, bool) {
        let c3 = self.ctrlram[3];
        let c4 = self.ctrlram[4];
        let c5 = self.ctrlram[5];
        let c6 = self.ctrlram[6];

        let mut code = usize::from(code_lo) | (usize::from((attr & 0x80) >> 7) << 8);
        for bit in 0..4 {
            let mask_bit = 1u8 << (bit + 4);
            let val = if (c4 & mask_bit) != 0 {
                (c4 >> bit) & 1
            } else {
                let src_bit = ((c5 >> (bit * 2)) & 3) + 3;
                (attr >> src_bit) & 1
            };
            code |= usize::from(val) << (9 + bit);
        }
        code |= usize::from(c3 & 1) << 13;

        let color_mask = if (c6 & 0x01) != 0 { 0x0F } else { 0x07 };
        let color = usize::from(attr & color_mask) + (usize::from(c6 & 0x30) >> 1);
        let flip_x = (c6 & 0x02) != 0 && (attr & 0x10) != 0;
        let flip_y = (c6 & 0x04) != 0 && (attr & 0x20) != 0;
        let high_prio = (c6 & 0x08) != 0 && (attr & 0x40) != 0;
        (code, color, flip_x, flip_y, high_prio)
    }

    /// Buffers the active 2 KiB sprite bank from `spriteram` (`0x1000` bytes).
    pub fn buffer_sprites(&mut self, spriteram: &[u8]) {
        let base = if (self.ctrlram[3] & 0x08) != 0 { 0x800 } else { 0 };
        if base + 0x800 <= spriteram.len() {
            self.sprites_buffer.copy_from_slice(&spriteram[base..base + 0x800]);
        } else if spriteram.len() >= 0x800 {
            self.sprites_buffer.copy_from_slice(&spriteram[..0x800]);
        }
    }

    /// Renders `K007121` sprites onto `surface`.
    ///
    /// `sprite_cb` maps `(code, color_nibble, pal_bank_base) -> (final_code, color_base)`.
    /// `lut_prom` optionally remaps `(color_base + pen)` through a 256-entry 4-bit color LUT PROM
    /// (with LUT output `0` treated as transparent).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprites<F>(
        &self,
        surface: &mut KonamiSurface,
        clip: ClipRect,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        lut_prom: Option<&[u8]>,
        pal_offset: usize,
        prio_mask: u32,
        mut sprite_cb: F,
    ) where
        F: FnMut(usize, usize, usize) -> (usize, usize),
    {
        const MAX_BLOCKS: usize = 264;
        const X_OFFSET: [usize; 4] = [0x0, 0x1, 0x4, 0x5];
        const Y_OFFSET: [usize; 4] = [0x0, 0x2, 0x8, 0xA];

        let mut num_sprites = 0usize;
        let mut blocks = 0usize;
        while blocks < MAX_BLOCKS && (num_sprites + 1) * 5 <= self.sprites_buffer.len() {
            let attr = self.sprites_buffer[num_sprites * 5 + 4];
            blocks += match attr & 0x0E {
                0x02 | 0x04 => 2,
                0x00 => 4,
                0x08 => 16,
                _ => 1,
            };
            num_sprites += 1;
        }

        let use_prio = prio_mask != u32::MAX;
        let pal_bank_base = usize::from(self.ctrlram[6] & 0x30) << 1;

        for idx in 0..num_sprites {
            let s_idx = if use_prio { num_sprites - 1 - idx } else { idx };
            let off = s_idx * 5;
            let s0 = self.sprites_buffer[off];
            let s1 = self.sprites_buffer[off + 1];
            let s2 = self.sprites_buffer[off + 2];
            let s3 = self.sprites_buffer[off + 3];
            let attr = self.sprites_buffer[off + 4];

            let sprite_bank = usize::from(s1 & 0x0F);
            let mut sx = i32::from(s3);
            let mut sy = i32::from(s2);
            if (attr & 0x01) != 0 {
                sx -= 256;
            }
            if sy >= 240 {
                sy -= 256;
            }
            sx += if self.flipscreen { self.spr_flip_dx } else { self.spr_dx };

            let xflip = (attr & 0x10) != 0;
            let yflip = (attr & 0x20) != 0;
            let raw_color = usize::from((s1 & 0xF0) >> 4);

            let mut number =
                usize::from(s0) + ((sprite_bank & 0x03) << 8) + (usize::from(attr & 0xC0) << 4);
            number = (number << 2) + ((sprite_bank >> 2) & 3);

            let (mut number, color) = sprite_cb(number, raw_color, pal_bank_base);

            let (w, h) = match attr & 0x0E {
                0x06 => (1, 1),
                0x02 => {
                    number &= !1;
                    (2, 1)
                }
                0x04 => {
                    number &= !2;
                    (1, 2)
                }
                0x00 => {
                    number &= !3;
                    (2, 2)
                }
                0x08 => {
                    number &= !0x0F;
                    (4, 4)
                }
                _ => (1, 1),
            };

            let clip_c = clip.intersect(surface.full_clip());
            for ty in 0..h {
                for tx in 0..w {
                    let ex = if xflip { w - 1 - tx } else { tx };
                    let ey = if yflip { h - 1 - ty } else { ty };
                    let (fx, fy, dx, dy) = if self.flipscreen {
                        (!xflip, !yflip, 248 - (sx + (tx as i32) * 8), 248 - (sy + (ty as i32) * 8))
                    } else {
                        (xflip, yflip, sx + (tx as i32) * 8, sy + (ty as i32) * 8)
                    };
                    let screen_x = dx - surface.origin_x;
                    let screen_y = dy - surface.origin_y;
                    let tile = gfx.tile(number + X_OFFSET[ex] + Y_OFFSET[ey]);
                    if tile.len() < 64 {
                        continue;
                    }
                    for py in 0..8 {
                        let dst_y = screen_y + py as i32;
                        if dst_y < clip_c.min_y || dst_y >= clip_c.max_y {
                            continue;
                        }
                        let src_y = if fy { 7 - py } else { py };
                        for px in 0..8 {
                            let dst_x = screen_x + px as i32;
                            if dst_x < clip_c.min_x || dst_x >= clip_c.max_x {
                                continue;
                            }
                            let src_x = if fx { 7 - px } else { px };
                            let pen = tile[src_y * 8 + src_x];
                            let final_idx = if let Some(prom) = lut_prom {
                                let lut_idx = (color * 16 + usize::from(pen)) & (prom.len() - 1);
                                let mapped = prom[lut_idx] & 0x0F;
                                if mapped == 0 {
                                    continue;
                                }
                                pal_offset + usize::from(mapped)
                            } else {
                                if pen == 0 {
                                    continue;
                                }
                                pal_offset + color * 16 + usize::from(pen)
                            };
                            let rgba = palette.get(final_idx);
                            surface.put_sprite_pixel(
                                dst_x as usize,
                                dst_y as usize,
                                rgba,
                                prio_mask,
                                use_prio,
                            );
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for K007121 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ctrlram);
        io.bytes(&mut self.scrollram);
        io.bytes(&mut self.sprites_buffer);
        self.flipscreen.state(io);
    }
}

// ---------------------------------------------------------------------------
// K007342: Dual 64x32 tilemap generator
// ---------------------------------------------------------------------------

/// Konami `007342` dual 64x32 scrolling tilemap controller.
#[derive(Clone)]
pub struct K007342 {
    /// 8 KiB tilemap RAM (`0x0000` col0, `0x0800` vid0, `0x1000` col1, `0x1800` vid1).
    pub ram: Vec<u8>,
    /// 512-byte row/column scroll RAM.
    pub scroll_ram: [u8; 0x200],
    /// 8 control registers.
    pub regs: [u8; 8],
    /// Horizontal scroll per layer (`9-bit`).
    pub scrollx: [i32; 2],
    /// Vertical scroll per layer (`8-bit`).
    pub scrolly: [i32; 2],
    /// IRQ enabled (`regs[0] bit 1`).
    pub int_enabled: bool,
    /// Flip screen (`regs[0] bit 4`).
    pub flipscreen: bool,
    /// Sprite Y wraparound flag forwarded to `K007420` (`regs[2] bit 7`).
    pub sprite_wrap_y: bool,
}

impl Default for K007342 {
    fn default() -> Self {
        Self::new()
    }
}

impl K007342 {
    /// Creates a reset `K007342`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ram: vec![0; 0x2000],
            scroll_ram: [0; 0x200],
            regs: [0; 8],
            scrollx: [0; 2],
            scrolly: [0; 2],
            int_enabled: false,
            flipscreen: false,
            sprite_wrap_y: false,
        }
    }

    /// Resets RAM and registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.scroll_ram = [0; 0x200];
        self.regs = [0; 8];
        self.scrollx = [0; 2];
        self.scrolly = [0; 2];
        self.int_enabled = false;
        self.flipscreen = false;
        self.sprite_wrap_y = false;
    }

    /// Reads tilemap RAM (`0..0x2000`).
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.ram[offset & 0x1FFF]
    }

    /// Writes tilemap RAM (`0..0x2000`).
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.ram[offset & 0x1FFF] = data;
    }

    /// Reads scroll RAM (`0..0x200`).
    #[inline]
    #[must_use]
    pub fn scroll_r(&self, offset: usize) -> u8 {
        self.scroll_ram[offset & 0x1FF]
    }

    /// Writes scroll RAM (`0..0x200`).
    #[inline]
    pub fn scroll_w(&mut self, offset: usize, data: u8) {
        self.scroll_ram[offset & 0x1FF] = data;
    }

    /// Writes video control register (`0..8`).
    pub fn vreg_w(&mut self, offset: usize, data: u8) {
        let idx = offset & 7;
        match idx {
            0 => {
                self.int_enabled = (data & 0x02) != 0;
                self.flipscreen = (data & 0x10) != 0;
            }
            2 => {
                self.scrollx[0] = (self.scrollx[0] & 0xFF) | (i32::from(data & 1) << 8);
                self.scrollx[1] = (self.scrollx[1] & 0xFF) | (i32::from(data & 2) << 7);
                self.sprite_wrap_y = (data & 0x80) != 0;
            }
            3 => self.scrollx[0] = (self.scrollx[0] & 0x100) | i32::from(data),
            4 => self.scrolly[0] = i32::from(data),
            5 => self.scrollx[1] = (self.scrollx[1] & 0x100) | i32::from(data),
            6 => self.scrolly[1] = i32::from(data),
            _ => {}
        }
        self.regs[idx] = data;
    }

    /// Draws layer `layer` (`0` or `1`) onto `surface`.
    ///
    /// `tile_cb(layer, reg1, code, attr) -> (final_code, palette_base, flip_x, flip_y)`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_layer<F>(
        &self,
        surface: &mut KonamiSurface,
        layer: usize,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        opaque: bool,
        category_filter: Option<u8>,
        prio_val: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(usize, u8, usize, u8) -> (usize, usize, bool, bool),
    {
        let layer = layer & 1;
        let col_base = layer * 0x1000;
        let vid_base = col_base + 0x0800;
        let scroll_mode = if layer == 0 { self.regs[2] & 0x1C } else { 0 };
        let w = surface.width as i32;
        let h = surface.height as i32;

        for sy in 0..h {
            let vy =
                if self.flipscreen { 255 - (sy + surface.origin_y) } else { sy + surface.origin_y };
            let row_sx = if scroll_mode == 0x14 {
                let offs = (vy & 0xFF) as usize;
                i32::from(self.scroll_ram[offs * 2])
                    | (i32::from(self.scroll_ram[offs * 2 + 1]) << 8)
            } else {
                self.scrollx[layer]
            };

            for sx in 0..w {
                let vx = if self.flipscreen {
                    255 - (sx + surface.origin_x)
                } else {
                    sx + surface.origin_x
                };
                let col_sy = if scroll_mode == 0x0C {
                    let col_idx = ((vx & 0xFF) / 8) as usize;
                    i32::from(self.scroll_ram[col_idx * 2])
                        | (i32::from(self.scroll_ram[col_idx * 2 + 1]) << 8)
                } else {
                    self.scrolly[layer]
                };

                let map_x = (vx.wrapping_add(row_sx)) & 0x1FF;
                let map_y = (vy.wrapping_add(col_sy)) & 0xFF;
                let col = (map_x >> 3) as usize;
                let row = (map_y >> 3) as usize;
                let tile_idx = (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x20) << 5);

                let attr = self.ram[col_base + tile_idx];
                let cat = (attr >> 7) & 1;
                if let Some(want) = category_filter
                    && cat != want
                {
                    continue;
                }
                let raw_code = usize::from(self.ram[vid_base + tile_idx]);
                let (code, pal_base, fx, fy) = tile_cb(layer, self.regs[1], raw_code, attr);
                let tile = gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let tx = (map_x & 7) as usize;
                let ty = (map_y & 7) as usize;
                let px = if fx { 7 - tx } else { tx };
                let py = if fy { 7 - ty } else { ty };
                let pen = tile[py * 8 + px];
                if pen == 0 && !opaque {
                    continue;
                }
                let rgba = palette.get(pal_base + usize::from(pen));
                surface.put_tile_pixel(sx as usize, sy as usize, rgba, prio_val, 0xFF);
            }
        }
    }
}

impl Stateful for K007342 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        io.bytes(&mut self.scroll_ram);
        io.bytes(&mut self.regs);
        for x in &mut self.scrollx {
            x.state(io);
        }
        for y in &mut self.scrolly {
            y.state(io);
        }
        self.int_enabled.state(io);
        self.flipscreen.state(io);
        self.sprite_wrap_y.state(io);
    }
}

// ---------------------------------------------------------------------------
// K007420: Zooming Sprite Generator
// ---------------------------------------------------------------------------

/// Konami `007420` 64-sprite zooming sprite generator.
#[derive(Clone, Debug)]
pub struct K007420 {
    /// 512-byte sprite RAM (64 x 8-byte entries).
    pub ram: [u8; 0x200],
    /// Screen flip flag (from paired `K007342`).
    pub flipscreen: bool,
    /// Vertical wraparound enable (from paired `K007342`).
    pub wrap_y: bool,
    /// Code bank limit mask (e.g., `0x3FF` or `0xFFF`).
    pub banklimit: usize,
}

impl Default for K007420 {
    fn default() -> Self {
        Self::new(0x3FF)
    }
}

impl K007420 {
    /// Creates a reset `K007420` with `banklimit` tile code mask.
    #[must_use]
    pub fn new(banklimit: usize) -> Self {
        Self { ram: [0; 0x200], flipscreen: false, wrap_y: false, banklimit }
    }

    /// Resets sprite RAM.
    pub fn reset(&mut self) {
        self.ram = [0; 0x200];
        self.flipscreen = false;
        self.wrap_y = false;
    }

    /// Reads sprite RAM (`0..0x200`).
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.ram[offset & 0x1FF]
    }

    /// Writes sprite RAM (`0..0x200`).
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.ram[offset & 0x1FF] = data;
    }

    /// Draws all sprites onto `surface`.
    ///
    /// `sprite_cb(raw_code, raw_color) -> (code, palette_base)`.
    pub fn draw_sprites<F>(
        &self,
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        mut sprite_cb: F,
    ) where
        F: FnMut(usize, u8) -> (usize, usize),
    {
        const X_OFFSET: [usize; 4] = [0, 1, 4, 5];
        const Y_OFFSET: [usize; 4] = [0, 2, 8, 10];
        let codemask = self.banklimit;
        let bankmask = !self.banklimit;
        let clip = surface.full_clip();

        for idx in (0..64).rev() {
            let off = idx * 8;
            let raw_code = usize::from(self.ram[off + 1]);
            let raw_color = self.ram[off + 2];
            let attr = self.ram[off + 4];
            let mut ox = i32::from(self.ram[off + 3]) - (i32::from(attr & 0x80) << 1);
            let mut oy = 256 - i32::from(self.ram[off]);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x08) != 0;

            let zoom_raw = u32::from(self.ram[off + 5]) | (u32::from(attr & 0x03) << 8);
            if zoom_raw == 0 {
                continue;
            }
            let zoom = ((0x10000u32 * 128) / zoom_raw) as i32;

            let (mut code, pal_base) = sprite_cb(raw_code, raw_color);
            let bank = code & bankmask;
            code &= codemask;

            let (w, h) = match attr & 0x70 {
                0x30 => (1, 1),
                0x20 => {
                    code &= !1;
                    (2, 1)
                }
                0x10 => {
                    code &= !2;
                    (1, 2)
                }
                0x00 => {
                    code &= !3;
                    (2, 2)
                }
                0x40 => {
                    code &= !0x0F;
                    (4, 4)
                }
                _ => (1, 1),
            };

            if self.flipscreen {
                ox = 256 - ox - ((zoom * (w as i32) + (1 << 12)) >> 13);
                oy = 256 - oy - ((zoom * (h as i32) + (1 << 12)) >> 13);
                flipx = !flipx;
                flipy = !flipy;
            }

            let passes = if self.wrap_y { 2 } else { 1 };
            let wrap_dy = if self.flipscreen { 256 } else { -256 };

            for y in 0..h {
                let sy = oy + ((zoom * (y as i32) + (1 << 12)) >> 13);
                let zh = (oy + ((zoom * ((y + 1) as i32) + (1 << 12)) >> 13)) - sy;
                if zh <= 0 {
                    continue;
                }
                for x in 0..w {
                    let sx = ox + ((zoom * (x as i32) + (1 << 12)) >> 13);
                    let zw = (ox + ((zoom * ((x + 1) as i32) + (1 << 12)) >> 13)) - sx;
                    if zw <= 0 {
                        continue;
                    }
                    let mut c = code;
                    c += X_OFFSET[if flipx { w - 1 - x } else { x }];
                    c += Y_OFFSET[if flipy { h - 1 - y } else { y }];
                    if (c & bankmask) != 0 {
                        continue;
                    }
                    c += bank;
                    let tile = gfx.tile(c);
                    if tile.len() < 64 {
                        continue;
                    }

                    for pass in 0..passes {
                        let base_y = sy + pass * wrap_dy - surface.origin_y;
                        let base_x = sx - surface.origin_x;
                        for dy in 0..zh {
                            let py = base_y + dy;
                            if py < clip.min_y || py >= clip.max_y {
                                continue;
                            }
                            let ty = ((dy * 8) / zh).clamp(0, 7) as usize;
                            let src_y = if flipy { 7 - ty } else { ty };
                            for dx in 0..zw {
                                let px = base_x + dx;
                                if px < clip.min_x || px >= clip.max_x {
                                    continue;
                                }
                                let tx = ((dx * 8) / zw).clamp(0, 7) as usize;
                                let src_x = if flipx { 7 - tx } else { tx };
                                let pen = tile[src_y * 8 + src_x];
                                if pen == 0 {
                                    continue;
                                }
                                let rgba = palette.get(pal_base + usize::from(pen));
                                surface.put_sprite_pixel(px as usize, py as usize, rgba, 0, false);
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for K007420 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        self.flipscreen.state(io);
        self.wrap_y.state(io);
    }
}

// ---------------------------------------------------------------------------
// K005885: Precursor to K007121 (Jackal / Double Dribble)
// ---------------------------------------------------------------------------

/// Konami `005885` tilemap and sprite controller (`jackal`, `ddribble`).
#[derive(Clone, Debug)]
pub struct K005885 {
    /// 8 control registers (`0..8`).
    pub ctrl: [u8; 8],
    /// Flip screen flag (`ctrl[0] bit 7` or `ctrl[7]`).
    pub flipscreen: bool,
}

impl Default for K005885 {
    fn default() -> Self {
        Self::new()
    }
}

impl K005885 {
    /// Creates a reset `K005885`.
    #[must_use]
    pub fn new() -> Self {
        Self { ctrl: [0; 8], flipscreen: false }
    }

    /// Resets control registers.
    pub fn reset(&mut self) {
        self.ctrl = [0; 8];
        self.flipscreen = false;
    }

    /// Writes control register `offset & 7`.
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.ctrl[offset & 7] = data;
    }

    /// Reads control register `offset & 7`.
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.ctrl[offset & 7]
    }
}

impl Stateful for K005885 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ctrl);
        self.flipscreen.state(io);
    }
}
