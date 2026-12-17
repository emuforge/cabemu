//! Namco C116 video palette, clipping window, and raster IRQ controller.
//!
//! Shared across Namco System 2 (`namcos2`) and Namco System NB-1/NB-2 (`namconb1`).
//! Manages 8,192 24-bit RGB palette pens across three 8 KiB SRAMs (R, G, B) plus
//! eight 16-bit big-endian control registers (clipping rectangle and raster POSIRQ).
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namco_c116.h` / `namco_c116.cpp`

use forge_state::{StateIo, Stateful};

/// Total number of hardware palette pens in Namco C116 (`8192`).
pub const C116_PEN_COUNT: usize = 0x2000;

/// Sentinel pen index representing forced black (clipping border / blanking).
pub const C116_BLACK_PEN: u16 = 0x2000;

/// Inclusive integer screen clipping rectangle in framebuffer coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipRect {
    /// Minimum X coordinate (inclusive).
    pub min_x: i32,
    /// Maximum X coordinate (inclusive).
    pub max_x: i32,
    /// Minimum Y coordinate (inclusive).
    pub min_y: i32,
    /// Maximum Y coordinate (inclusive).
    pub max_y: i32,
}

impl ClipRect {
    /// Creates a full-screen clip rectangle for `width x height`.
    #[inline]
    #[must_use]
    pub const fn full(width: usize, height: usize) -> Self {
        Self { min_x: 0, max_x: (width as i32) - 1, min_y: 0, max_y: (height as i32) - 1 }
    }

    /// Returns `true` when the rectangle contains zero pixels.
    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.min_x > self.max_x || self.min_y > self.max_y
    }

    /// Intersects `self` with `other`.
    #[inline]
    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.max(other.min_x),
            max_x: self.max_x.min(other.max_x),
            min_y: self.min_y.max(other.min_y),
            max_y: self.max_y.min(other.max_y),
        }
    }
}

/// Namco C116 8192-pen 24-bit RGB palette RAM, clipping, and raster IRQ controller.
#[derive(Clone, Debug)]
pub struct NamcoC116 {
    /// Red channel SRAM (8192 entries).
    pub ram_r: Vec<u8>,
    /// Green channel SRAM (8192 entries).
    pub ram_g: Vec<u8>,
    /// Blue channel SRAM (8192 entries).
    pub ram_b: Vec<u8>,
    /// Pre-packed RGBA8888 lookup table (`0..8192` live pens, `8192` = solid black).
    pub rgba_lut: Vec<[u8; 4]>,
    /// Eight 16-bit internal control registers (0..3 clip, 4 hpos, 5 posirq line, 6..7 unused).
    pub regs: [u16; 8],
    /// When `true`, reads from register offsets `> 0x180B` return `0xFF` (System 2 `finallap`).
    pub unmapped_regs_ff: bool,
}

impl Default for NamcoC116 {
    fn default() -> Self {
        Self::new()
    }
}

impl NamcoC116 {
    /// Creates a freshly cleared Namco C116 controller.
    #[must_use]
    pub fn new() -> Self {
        let mut rgba_lut = vec![[0, 0, 0, 255]; C116_PEN_COUNT + 1];
        rgba_lut[C116_PEN_COUNT] = [0, 0, 0, 255];
        Self {
            ram_r: vec![0; C116_PEN_COUNT],
            ram_g: vec![0; C116_PEN_COUNT],
            ram_b: vec![0; C116_PEN_COUNT],
            rgba_lut,
            regs: [0; 8],
            unmapped_regs_ff: false,
        }
    }

    /// Resets palette RAM and control registers to power-on zero state.
    pub fn reset(&mut self) {
        self.ram_r.fill(0);
        self.ram_g.fill(0);
        self.ram_b.fill(0);
        self.rgba_lut.fill([0, 0, 0, 255]);
        self.regs = [0; 8];
    }

    /// Rebuilds the cached RGBA8888 lookup table from `ram_r`/`ram_g`/`ram_b`.
    pub fn rebuild_lut(&mut self) {
        for i in 0..C116_PEN_COUNT {
            self.rgba_lut[i] = [self.ram_r[i], self.ram_g[i], self.ram_b[i], 255];
        }
        self.rgba_lut[C116_PEN_COUNT] = [0, 0, 0, 255];
    }

    /// Reads one byte from the C116 32 KiB address space (`offset & 0x7FFF`).
    #[inline]
    #[must_use]
    pub fn read(&self, offset: usize) -> u8 {
        let off = offset & 0x7FFF;
        match off & 0x1800 {
            0x0000 => self.ram_r[((off & 0x6000) >> 2) | (off & 0x07FF)],
            0x0800 => self.ram_g[((off & 0x6000) >> 2) | (off & 0x07FF)],
            0x1000 => self.ram_b[((off & 0x6000) >> 2) | (off & 0x07FF)],
            _ => {
                let reg_off = off & 0x0F;
                if self.unmapped_regs_ff && reg_off > 0x0B {
                    return 0xFF;
                }
                let reg = reg_off >> 1;
                if (off & 1) != 0 {
                    (self.regs[reg] & 0xFF) as u8
                } else {
                    (self.regs[reg] >> 8) as u8
                }
            }
        }
    }

    /// Writes one byte to the C116 32 KiB address space (`offset & 0x7FFF`).
    #[inline]
    pub fn write(&mut self, offset: usize, data: u8) {
        let off = offset & 0x7FFF;
        let bank = off & 0x1800;
        if bank == 0x1800 {
            let reg = (off & 0x0F) >> 1;
            if (off & 1) != 0 {
                self.regs[reg] = (self.regs[reg] & 0xFF00) | u16::from(data);
            } else {
                self.regs[reg] = (self.regs[reg] & 0x00FF) | (u16::from(data) << 8);
            }
            return;
        }
        let color = ((off & 0x6000) >> 2) | (off & 0x07FF);
        match bank {
            0x0000 => {
                self.ram_r[color] = data;
                self.rgba_lut[color][0] = data;
            }
            0x0800 => {
                self.ram_g[color] = data;
                self.rgba_lut[color][1] = data;
            }
            _ => {
                self.ram_b[color] = data;
                self.rgba_lut[color][2] = data;
            }
        }
    }

    /// Reads 16-bit big-endian pair from the C116 space (`byte_offset` aligned to even address).
    #[inline]
    #[must_use]
    pub fn read_u16(&self, byte_offset: usize) -> u16 {
        let hi = self.read(byte_offset);
        let lo = self.read(byte_offset + 1);
        u16::from_be_bytes([hi, lo])
    }

    /// Writes 16-bit big-endian pair to the C116 space (`byte_offset` aligned to even address).
    #[inline]
    pub fn write_u16(&mut self, byte_offset: usize, val: u16) {
        self.write(byte_offset, (val >> 8) as u8);
        self.write(byte_offset + 1, val as u8);
    }

    /// Returns register `idx` (`0..8`).
    #[inline]
    #[must_use]
    pub const fn get_reg(&self, idx: usize) -> u16 {
        self.regs[idx & 7]
    }

    /// Returns the programmed raster POSIRQ scanline (low 8 bits of register 5).
    #[inline]
    #[must_use]
    pub const fn pos_irq_line(&self) -> u16 {
        self.regs[5] & 0x00FF
    }

    /// Computes the hardware clipping rectangle intersected with `master`.
    ///
    /// Board-specific offsets:
    /// - System 2: `x_sub = 0x4A`, `y_sub = 0x21`
    /// - NB-1/NB-2: `x_sub = 0x4A`, `y_sub = 0x21` (with `min_x`/`min_y` clamped to `master`)
    #[inline]
    #[must_use]
    pub fn clip_rect(&self, x_sub: i32, y_sub: i32, master: ClipRect) -> ClipRect {
        let clip = ClipRect {
            min_x: i32::from(self.regs[0]) - x_sub,
            max_x: i32::from(self.regs[1]) - x_sub - 1,
            min_y: i32::from(self.regs[2]) - y_sub,
            max_y: i32::from(self.regs[3]) - y_sub - 1,
        };
        clip.intersect(master)
    }

    /// Converts an indexed 16-bit pen framebuffer into packed RGBA8888 bytes using the cached LUT.
    #[inline]
    pub fn resolve_rgba(&self, pen_buf: &[u16], rgba_out: &mut [u8]) {
        let lut = self.rgba_lut.as_slice();
        let pixels = rgba_out.as_chunks_mut::<4>().0;
        for (dst, &pen) in pixels.iter_mut().zip(pen_buf.iter()) {
            let idx = usize::from(pen);
            *dst = if idx <= C116_PEN_COUNT { lut[idx] } else { [0, 0, 0, 255] };
        }
    }
}

impl Stateful for NamcoC116 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C116", 1, |io, _| {
            io.bytes(&mut self.ram_r);
            io.bytes(&mut self.ram_g);
            io.bytes(&mut self.ram_b);
            for r in &mut self.regs {
                r.state(io);
            }
            if io.loading() {
                self.rebuild_lut();
            }
        });
    }
}
