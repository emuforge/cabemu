//! Konami affine ROZ and scaled scanline background ASICs:
//! - [`K051316`]: PSAC 32x32 (16x16 tiles, 512x512) affine rotation/zoom playfield
//!   (`ajax`, `88games`, `bottom9`, `chqflag`, `rollerg`, `wecleman`, `divebomb`, `ultraman`)
//! - [`K053936`]: PSAC2 16-bit affine + per-scanline ROZ generator
//!   (`tmnt2`/`glfgreat`/`prmrsocr`, `mystwarr`/`dadandrn`/`gaiapols`, `dbz`)
//! - [`K053250`]: LVC scaled horizontal/vertical scanline background (`xexex`, `mystwarr`)
//!
//! Hardware register layouts and fixed-point coordinates are derived from audited MAME
//! `mame0289` (`k051316.cpp`, `k053936.cpp`, `k053250.cpp`, `BSD-3-Clause`).

use forge_state::{StateIo, Stateful};

use super::{ClipRect, GfxBank, KonamiPalette, KonamiSurface, state_u16_slice};

// ---------------------------------------------------------------------------
// K051316: PSAC (512x512 32x32x16x16 affine ROZ)
// ---------------------------------------------------------------------------

/// Konami `051316` PSAC rotation/zoom tilemap generator.
#[derive(Clone)]
pub struct K051316 {
    /// 2 KiB internal tilemap RAM (`0x000..0x3FF` code, `0x400..0x7FF` color/attr).
    pub ram: Vec<u8>,
    /// 14 control registers (`0x00..0x0D`).
    pub ctrlram: [u8; 14],
    /// Screen wraparound enable (`true` wraps 512x512 seamlessly, `false` clips outside 0..511).
    pub wrap: bool,
    /// ROM readback enable (active low on reg `0x0E` bit 0; reset `true`).
    pub readout_enabled: bool,
    /// Tile flip-X enable (`reg 0x0E bit 1`).
    pub flipx_enabled: bool,
    /// Tile flip-Y enable (`reg 0x0E bit 2`).
    pub flipy_enabled: bool,
    /// Pixels per ROM byte (`2` for 4bpp, `1` for 7/8bpp).
    pub pixels_per_byte: usize,
    /// Board-specific X offset (`m_dx`).
    pub dx: i32,
    /// Board-specific Y offset (`m_dy`).
    pub dy: i32,
}

impl Default for K051316 {
    fn default() -> Self {
        Self::new(4, 0, 0)
    }
}

impl K051316 {
    /// Creates a reset `K051316` configured for `bpp` (`4`, `7`, or `8`) and `(dx, dy)` offsets.
    #[must_use]
    pub fn new(bpp: u8, dx: i32, dy: i32) -> Self {
        Self {
            ram: vec![0; 0x800],
            ctrlram: [0; 14],
            wrap: false,
            readout_enabled: true,
            flipx_enabled: false,
            flipy_enabled: false,
            pixels_per_byte: if bpp == 4 { 2 } else { 1 },
            dx,
            dy,
        }
    }

    /// Resets RAM and control registers while preserving `(pixels_per_byte, dx, dy)`.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ctrlram = [0; 14];
        self.wrap = false;
        self.readout_enabled = true;
        self.flipx_enabled = false;
        self.flipy_enabled = false;
    }

    /// Reads tilemap RAM (`0..0x800`).
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        self.ram[offset & 0x7FF]
    }

    /// Writes tilemap RAM (`0..0x800`).
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        self.ram[offset & 0x7FF] = data;
    }

    /// Writes control register (`0..0x10`).
    pub fn ctrl_w(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        if idx == 0x0E {
            self.readout_enabled = (data & 0x01) == 0;
            self.flipx_enabled = (data & 0x02) != 0;
            self.flipy_enabled = (data & 0x04) != 0;
        } else if idx < 0x0E {
            self.ctrlram[idx] = data;
        }
    }

    /// Reads zoom ROM during ROM test (`offset`).
    #[must_use]
    pub fn rom_r(&self, offset: usize, zoom_rom: &[u8]) -> u8 {
        if !self.readout_enabled || zoom_rom.is_empty() {
            return 0;
        }
        let mut addr = offset
            + (usize::from(self.ctrlram[0x0C]) << 11)
            + (usize::from(self.ctrlram[0x0D]) << 19);
        addr /= self.pixels_per_byte;
        zoom_rom[addr & (zoom_rom.len() - 1)]
    }

    /// Renders the affine-transformed 512x512 ROZ layer onto `surface`.
    ///
    /// `tile_cb(code, color) -> (final_code, palette_base)`.
    #[allow(clippy::too_many_arguments)]
    pub fn zoom_draw<F>(
        &self,
        surface: &mut KonamiSurface,
        gfx: &GfxBank,
        palette: &KonamiPalette,
        opaque: bool,
        prio_val: u8,
        prio_mask: u8,
        mut tile_cb: F,
    ) where
        F: FnMut(usize, u8) -> (usize, usize),
    {
        if gfx.count == 0 {
            return;
        }
        let mut startx = i64::from(i16::from_be_bytes([self.ctrlram[0], self.ctrlram[1]])) * 256;
        let incxx = i64::from(i16::from_be_bytes([self.ctrlram[2], self.ctrlram[3]]));
        let incyx = i64::from(i16::from_be_bytes([self.ctrlram[4], self.ctrlram[5]]));
        let mut starty = i64::from(i16::from_be_bytes([self.ctrlram[6], self.ctrlram[7]])) * 256;
        let incxy = i64::from(i16::from_be_bytes([self.ctrlram[8], self.ctrlram[9]]));
        let incyy = i64::from(i16::from_be_bytes([self.ctrlram[10], self.ctrlram[11]]));

        // Shift to MAME's 16.16 fixed point (<< 5 from 11-bit fractional counters)
        startx -= i64::from(16 + self.dy) * incyx;
        starty -= i64::from(16 + self.dy) * incyy;
        startx -= i64::from(-7 + self.dx) * incxx;
        starty -= i64::from(-7 + self.dx) * incxy;

        // Adjust for surface virtual origin
        startx += i64::from(surface.origin_x) * incxx + i64::from(surface.origin_y) * incyx;
        starty += i64::from(surface.origin_x) * incxy + i64::from(surface.origin_y) * incyy;

        let w = surface.width as usize;
        let h = surface.height as usize;

        for sy in 0..h {
            let mut cx = startx + (sy as i64) * incyx;
            let mut cy = starty + (sy as i64) * incyy;
            for sx in 0..w {
                let px_raw = (cx >> 11) as i32;
                let py_raw = (cy >> 11) as i32;
                cx += incxx;
                cy += incxy;

                if !self.wrap && ((px_raw & !511) != 0 || (py_raw & !511) != 0) {
                    continue;
                }
                let mx = (px_raw & 511) as usize;
                let my = (py_raw & 511) as usize;
                let tile_idx = ((my >> 4) << 5) | (mx >> 4);
                let raw_code = usize::from(self.ram[tile_idx]);
                let raw_color = self.ram[tile_idx + 0x400];
                let fx = self.flipx_enabled && (raw_color & 0x40) != 0;
                let fy = self.flipy_enabled && (raw_color & 0x80) != 0;
                let (code, pal_base) = tile_cb(raw_code, raw_color);
                let tile = gfx.tile(code);
                if tile.len() < 256 {
                    continue;
                }
                let tx = if fx { 15 - (mx & 15) } else { mx & 15 };
                let ty = if fy { 15 - (my & 15) } else { my & 15 };
                let pen = tile[ty * 16 + tx];
                if pen == 0 && !opaque {
                    continue;
                }
                let rgba = palette.get(pal_base + usize::from(pen));
                surface.put_tile_pixel(sx, sy, rgba, prio_val, prio_mask);
            }
        }
    }
}

impl Stateful for K051316 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.ram);
        io.bytes(&mut self.ctrlram);
        self.wrap.state(io);
        self.readout_enabled.state(io);
        self.flipx_enabled.state(io);
        self.flipy_enabled.state(io);
    }
}

// ---------------------------------------------------------------------------
// K053936: PSAC2 (16-bit affine + per-scanline super ROZ)
// ---------------------------------------------------------------------------

/// Konami `053936` PSAC2 coordinate generator (simple affine + per-scanline super mode).
#[derive(Clone)]
pub struct K053936 {
    /// 16 control words (`0..0x20`).
    pub ctrl: [u16; 0x20],
    /// Per-scanline control RAM (`0x4000` words = 4096 x 4 words).
    pub linectrl: Vec<u16>,
    /// Wraparound enable.
    pub wrap: bool,
    /// Horizontal screen offset.
    pub xoff: i32,
    /// Vertical screen offset.
    pub yoff: i32,
}

impl Default for K053936 {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl K053936 {
    /// Creates a reset `K053936` with `(xoff, yoff)`.
    #[must_use]
    pub fn new(xoff: i32, yoff: i32) -> Self {
        Self { ctrl: [0; 0x20], linectrl: vec![0; 0x4000], wrap: false, xoff, yoff }
    }

    /// Resets control registers and line RAM.
    pub fn reset(&mut self) {
        self.ctrl = [0; 0x20];
        self.linectrl.fill(0);
    }

    /// Reads 16-bit control register.
    #[inline]
    #[must_use]
    pub fn ctrl_r(&self, offset: usize) -> u16 {
        self.ctrl[offset & 0x1F]
    }

    /// Writes 16-bit control register.
    #[inline]
    pub fn ctrl_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.ctrl[offset & 0x1F];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// Reads 16-bit line control RAM.
    #[inline]
    #[must_use]
    pub fn linectrl_r(&self, offset: usize) -> u16 {
        self.linectrl[offset & 0x3FFF]
    }

    /// Writes 16-bit line control RAM.
    #[inline]
    pub fn linectrl_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let slot = &mut self.linectrl[offset & 0x3FFF];
        *slot = (*slot & !mem_mask) | (data & mem_mask);
    }

    /// Renders a caller-supplied pixel source `sample_pixel(mx, my) -> Option<[u8; 4]>`
    /// of virtual dimensions `(map_w, map_h)` (powers of two) onto `surface`.
    #[allow(clippy::too_many_arguments)]
    pub fn zoom_draw<F>(
        &self,
        surface: &mut KonamiSurface,
        clip: ClipRect,
        map_w: i32,
        map_h: i32,
        prio_val: u8,
        prio_mask: u8,
        mut sample_pixel: F,
    ) where
        F: FnMut(usize, usize) -> Option<[u8; 4]>,
    {
        let clip_c = clip.intersect(surface.full_clip());
        if clip_c.is_empty() || map_w <= 0 || map_h <= 0 {
            return;
        }
        let w_mask = map_w - 1;
        let h_mask = map_h - 1;

        if (self.ctrl[7] & 0x0040) != 0 {
            // Super mode (per-scanline affine parameters from linectrl)
            for sy in clip_c.min_y..clip_c.max_y {
                let vy = sy + surface.origin_y;
                let line_idx = (((vy - self.yoff) & 0x1FF) as usize) * 4;
                let mut startx =
                    i64::from(self.linectrl[line_idx].wrapping_add(self.ctrl[0]) as i16) * 256;
                let mut starty =
                    i64::from(self.linectrl[line_idx + 1].wrapping_add(self.ctrl[1]) as i16) * 256;
                let mut incxx = i64::from(self.linectrl[line_idx + 2] as i16);
                let mut incxy = i64::from(self.linectrl[line_idx + 3] as i16);
                if (self.ctrl[6] & 0x8000) != 0 {
                    incxx *= 256;
                }
                if (self.ctrl[6] & 0x0080) != 0 {
                    incxy *= 256;
                }
                startx -= i64::from(self.xoff) * incxx;
                starty -= i64::from(self.xoff) * incxy;

                let vx0 = clip_c.min_x + surface.origin_x;
                let mut cx = startx + i64::from(vx0) * incxx;
                let mut cy = starty + i64::from(vx0) * incxy;
                for sx in clip_c.min_x..clip_c.max_x {
                    let px_raw = (cx >> 11) as i32;
                    let py_raw = (cy >> 11) as i32;
                    cx += incxx;
                    cy += incxy;
                    if !self.wrap && ((px_raw & !w_mask) != 0 || (py_raw & !h_mask) != 0) {
                        continue;
                    }
                    let mx = (px_raw & w_mask) as usize;
                    let my = (py_raw & h_mask) as usize;
                    if let Some(rgba) = sample_pixel(mx, my) {
                        surface.put_tile_pixel(sx as usize, sy as usize, rgba, prio_val, prio_mask);
                    }
                }
            }
        } else {
            // Simple mode (whole-screen affine)
            let mut startx = i64::from(self.ctrl[0] as i16) * 256;
            let mut starty = i64::from(self.ctrl[1] as i16) * 256;
            let mut incyx = i64::from(self.ctrl[2] as i16);
            let mut incyy = i64::from(self.ctrl[3] as i16);
            let mut incxx = i64::from(self.ctrl[4] as i16);
            let mut incxy = i64::from(self.ctrl[5] as i16);
            if (self.ctrl[6] & 0x4000) != 0 {
                incyx *= 256;
                incyy *= 256;
            }
            if (self.ctrl[6] & 0x0040) != 0 {
                incxx *= 256;
                incxy *= 256;
            }
            startx -= i64::from(self.yoff) * incyx + i64::from(self.xoff) * incxx;
            starty -= i64::from(self.yoff) * incyy + i64::from(self.xoff) * incxy;

            for sy in clip_c.min_y..clip_c.max_y {
                let vy = sy + surface.origin_y;
                let vx0 = clip_c.min_x + surface.origin_x;
                let mut cx = startx + i64::from(vy) * incyx + i64::from(vx0) * incxx;
                let mut cy = starty + i64::from(vy) * incyy + i64::from(vx0) * incxy;
                for sx in clip_c.min_x..clip_c.max_x {
                    let px_raw = (cx >> 11) as i32;
                    let py_raw = (cy >> 11) as i32;
                    cx += incxx;
                    cy += incxy;
                    if !self.wrap && ((px_raw & !w_mask) != 0 || (py_raw & !h_mask) != 0) {
                        continue;
                    }
                    let mx = (px_raw & w_mask) as usize;
                    let my = (py_raw & h_mask) as usize;
                    if let Some(rgba) = sample_pixel(mx, my) {
                        surface.put_tile_pixel(sx as usize, sy as usize, rgba, prio_val, prio_mask);
                    }
                }
            }
        }
    }
}

impl Stateful for K053936 {
    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(io, &mut self.ctrl);
        state_u16_slice(io, &mut self.linectrl);
        self.wrap.state(io);
    }
}

// ---------------------------------------------------------------------------
// K053250: LVC (Line Video Controller for Xexex / Mystical Warriors / Metamorphic Force)
// ---------------------------------------------------------------------------

/// Konami `053250` LVC scaled scanline road/background generator.
#[derive(Clone)]
pub struct K053250 {
    /// 24 KiB RAM (`0x3000` words).
    pub ram: Vec<u16>,
    /// 8 control registers.
    pub regs: [u8; 8],
    /// Active double-buffer page (`0` or `1`).
    pub page: usize,
    /// Horizontal screen offset.
    pub offx: i32,
    /// Vertical screen offset.
    pub offy: i32,
    /// Unpacked 4-bit nibbles from LVC ROM.
    unpacked_rom: Vec<u8>,
}

impl Default for K053250 {
    fn default() -> Self {
        Self::new(&[], 0, 0)
    }
}

impl K053250 {
    /// Creates a `K053250` unpacking `rom` into 4-bit nibbles.
    #[must_use]
    pub fn new(rom: &[u8], offx: i32, offy: i32) -> Self {
        let mut unpacked_rom = Vec::with_capacity(rom.len() * 2);
        for &b in rom {
            unpacked_rom.push(b >> 4);
            unpacked_rom.push(b & 0x0F);
        }
        Self { ram: vec![0; 0x3000], regs: [0; 8], page: 0, offx, offy, unpacked_rom }
    }

    /// Resets RAM and registers.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.regs = [0; 8];
        self.page = 0;
    }

    /// Writes register (`0..8`).
    #[inline]
    pub fn reg_w(&mut self, offset: usize, data: u8) {
        let idx = offset & 7;
        self.regs[idx] = data;
        if idx == 4 {
            self.page = usize::from((data & 0x40) != 0);
        }
    }

    /// Reads 16-bit RAM (`0..0x3000`).
    #[inline]
    #[must_use]
    pub fn ram_r(&self, offset: usize) -> u16 {
        self.ram[offset % self.ram.len()]
    }

    /// Writes 16-bit RAM (`0..0x3000`).
    #[inline]
    pub fn ram_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        let idx = offset % self.ram.len();
        self.ram[idx] = (self.ram[idx] & !mem_mask) | (data & mem_mask);
    }

    /// Renders the `K053250` LVC layer onto `surface` with palette base `colorbase` (in 16-color units).
    pub fn draw(
        &self,
        surface: &mut KonamiSurface,
        palette: &KonamiPalette,
        colorbase: usize,
        prio_val: u8,
        prio_mask: u8,
    ) {
        if self.unpacked_rom.is_empty() {
            return;
        }
        let buf_base = if self.page != 0 { 0x2800 } else { 0x2000 };
        let w = surface.width as i32;
        let h = surface.height as i32;
        let rom_len = self.unpacked_rom.len();

        for sy in 0..h {
            let line = (sy + surface.origin_y - self.offy) as usize;
            if line >= 512 {
                continue;
            }
            let entry = buf_base + line * 4;
            if entry + 3 >= self.ram.len() {
                continue;
            }
            let w0 = self.ram[entry];
            let w1 = self.ram[entry + 1];
            let w2 = self.ram[entry + 2];
            let w3 = self.ram[entry + 3];
            let zoom = i32::from(w1 & 0x0FFF);
            if zoom == 0 {
                continue;
            }
            let src_line = usize::from(w0 & 0x0FFF);
            let scroll = i32::from(w2 as i16);
            let color = colorbase + usize::from((w3 >> 8) & 0x0F);
            let src_base = (src_line * 512) % rom_len;

            for sx in 0..w {
                let vx = sx + surface.origin_x - self.offx;
                let src_x = ((vx.wrapping_add(scroll)) * zoom) >> 6;
                let tx = (src_x & 511) as usize;
                let pen = self.unpacked_rom[(src_base + tx) % rom_len];
                if pen == 0 {
                    continue;
                }
                let rgba = palette.get(color * 16 + usize::from(pen));
                surface.put_tile_pixel(sx as usize, sy as usize, rgba, prio_val, prio_mask);
            }
        }
    }
}

impl Stateful for K053250 {
    fn state(&mut self, io: &mut StateIo) {
        state_u16_slice(io, &mut self.ram);
        io.bytes(&mut self.regs);
        let mut p = self.page as u8;
        p.state(io);
        self.page = usize::from(p);
    }
}
