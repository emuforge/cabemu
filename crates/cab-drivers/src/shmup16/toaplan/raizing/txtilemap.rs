//! Common Toaplan 64x32 8x8 text tilemap generator paired with GP9001.
//!
//! Supports per-line X scroll (`linescroll`), per-line Y select and X flip
//! (`lineselect`), and all three character ROM/RAM pixel layouts used across
//! Raizing (`sstriker`, `kingdmgp`, `bgaregga`), Batrider/Battle Bakraid
//! (32 KiB DMA-loaded character RAM), and Truxton II (64 KiB character RAM).
//!
//! Hardware details derived from audited MAME `mame0289`
//! (`src/mame/toaplan/toaplan_txtilemap.h`, `toaplan_txtilemap.cpp`,
//! `raizing_batrider.cpp`, `truxton2.cpp`, BSD-3-Clause).

use forge_state::{StateIo, Stateful};

use super::gp9001::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::shmup16::toaplan::state_u16_slice;

/// Character graphics source format for [`ToaplanTxTilemap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TxGfxMode {
    /// Static 32 KiB 4bpp packed MSB ROM (`sstriker`, `kingdmgp`, `bgaregga`).
    StaticRom,
    /// Dynamic 32 KiB word-oriented character RAM (`batrider`, `bbakraid`).
    BatriderRam,
    /// Dynamic 64 KiB low-byte-per-word character RAM (`truxton2`).
    Truxton2Ram,
}

/// Toaplan 64x32 8x8 text tilemap layer.
#[derive(Clone, Debug)]
pub struct ToaplanTxTilemap {
    /// Text tilemap VRAM (`0x1000` 16-bit words; visible 64x32 uses `0..2048`).
    pub videoram: Vec<u16>,
    /// Per-scanline source row select and X-flip flag (`0x800` 16-bit words).
    pub lineselect: Vec<u16>,
    /// Per-scanline horizontal scroll (`0x100` 16-bit words).
    pub linescroll: Vec<u16>,
    /// Dynamic character pattern RAM (used by `BatriderRam` and `Truxton2Ram`).
    pub tx_gfxram: Vec<u16>,
    /// Character graphics storage format.
    pub gfx_mode: TxGfxMode,
    /// Horizontal offset when unflipped.
    pub dx: i32,
    /// Vertical offset when unflipped.
    pub dy: i32,
    /// Horizontal offset when X-flipped.
    pub dx_flipped: i32,
    /// Vertical offset when Y-flipped.
    pub dy_flipped: i32,
    /// Bootleg text hardware without scroll/line-select RAM (`bgareggabl*`).
    pub bootleg: bool,
}

impl ToaplanTxTilemap {
    /// Creates a freshly reset text tilemap layer with the given format and offsets.
    #[must_use]
    pub fn new(
        gfx_mode: TxGfxMode,
        dx: i32,
        dy: i32,
        dx_flipped: i32,
        dy_flipped: i32,
        bootleg: bool,
    ) -> Self {
        let gfxram_words = match gfx_mode {
            TxGfxMode::StaticRom => 0,
            TxGfxMode::BatriderRam => 0x4000,
            TxGfxMode::Truxton2Ram => 0x8000,
        };
        Self {
            videoram: vec![0; 0x1000],
            lineselect: vec![0; 0x800],
            linescroll: vec![0; 0x100],
            tx_gfxram: vec![0; gfxram_words],
            gfx_mode,
            dx,
            dy,
            dx_flipped,
            dy_flipped,
            bootleg,
        }
    }

    /// Clears tilemap, line-scroll, line-select, and dynamic character RAM.
    pub fn reset(&mut self) {
        self.videoram.fill(0);
        self.lineselect.fill(0);
        self.linescroll.fill(0);
        self.tx_gfxram.fill(0);
    }

    /// Reads one 16-bit word from text tilemap VRAM (`offset` in words).
    #[inline]
    #[must_use]
    pub fn read_videoram(&self, word_offs: usize) -> u16 {
        self.videoram.get(word_offs).copied().unwrap_or(0)
    }

    /// Writes one 16-bit word to text tilemap VRAM with byte mask `mask`.
    #[inline]
    pub fn write_videoram(&mut self, word_offs: usize, data: u16, mask: u16) {
        if let Some(cell) = self.videoram.get_mut(word_offs) {
            *cell = (*cell & !mask) | (data & mask);
        }
    }

    /// Reads one 16-bit word from line-select RAM (`offset` in words).
    #[inline]
    #[must_use]
    pub fn read_lineselect(&self, word_offs: usize) -> u16 {
        self.lineselect.get(word_offs).copied().unwrap_or(0)
    }

    /// Writes one 16-bit word to line-select RAM with byte mask `mask`.
    #[inline]
    pub fn write_lineselect(&mut self, word_offs: usize, data: u16, mask: u16) {
        if let Some(cell) = self.lineselect.get_mut(word_offs) {
            *cell = (*cell & !mask) | (data & mask);
        }
    }

    /// Reads one 16-bit word from line-scroll RAM (`offset` in words).
    #[inline]
    #[must_use]
    pub fn read_linescroll(&self, word_offs: usize) -> u16 {
        self.linescroll.get(word_offs).copied().unwrap_or(0)
    }

    /// Writes one 16-bit word to line-scroll RAM with byte mask `mask`.
    #[inline]
    pub fn write_linescroll(&mut self, word_offs: usize, data: u16, mask: u16) {
        if let Some(cell) = self.linescroll.get_mut(word_offs) {
            *cell = (*cell & !mask) | (data & mask);
        }
    }

    /// Reads one 16-bit word from dynamic character pattern RAM (`offset` in words).
    #[inline]
    #[must_use]
    pub fn read_gfxram(&self, word_offs: usize) -> u16 {
        self.tx_gfxram.get(word_offs).copied().unwrap_or(0)
    }

    /// Writes one 16-bit word to dynamic character pattern RAM with byte mask `mask`.
    #[inline]
    pub fn write_gfxram(&mut self, word_offs: usize, data: u16, mask: u16) {
        if let Some(cell) = self.tx_gfxram.get_mut(word_offs) {
            *cell = (*cell & !mask) | (data & mask);
        }
    }

    #[inline(always)]
    fn fetch_pixel(&self, static_rom: &[u8], tile: usize, fine_x: usize, fine_y: usize) -> u8 {
        match self.gfx_mode {
            TxGfxMode::StaticRom => {
                let idx = tile * 32 + fine_y * 4 + (fine_x >> 1);
                let byte = static_rom.get(idx).copied().unwrap_or(0);
                if (fine_x & 1) == 0 { byte >> 4 } else { byte & 0x0F }
            }
            TxGfxMode::BatriderRam => {
                // MAME WORD_XOR_LE layout over big-endian 16-bit RAM:
                // 2 u16 words per row; each u16 holds 4 pixels ordered
                // [lo_hi_nib, lo_lo_nib, hi_hi_nib, hi_lo_nib].
                let word = self.tx_gfxram[tile * 16 + fine_y * 2 + (fine_x >> 2)];
                match fine_x & 3 {
                    0 => ((word >> 4) & 0x0F) as u8,
                    1 => (word & 0x0F) as u8,
                    2 => ((word >> 12) & 0x0F) as u8,
                    _ => ((word >> 8) & 0x0F) as u8,
                }
            }
            TxGfxMode::Truxton2Ram => {
                // 4 u16 words per row; low byte of each word holds 2 pixels (MSB first).
                let word = self.tx_gfxram[tile * 32 + fine_y * 4 + (fine_x >> 1)];
                if (fine_x & 1) == 0 { ((word >> 4) & 0x0F) as u8 } else { (word & 0x0F) as u8 }
            }
        }
    }

    /// Draws the text tilemap on top of the GP9001 320x240 indexed-color framebuffer.
    pub fn draw(&self, static_rom: &[u8], pen_buf: &mut [u16]) {
        if self.bootleg {
            for y in 0..SCREEN_HEIGHT {
                let ty = ((y as i32 - self.dy) & 0xFF) as usize;
                let tile_y = ty >> 3;
                let fine_y = ty & 7;
                let row_off = y * SCREEN_WIDTH;
                let vram_row = tile_y * 64;
                for x in 0..SCREEN_WIDTH {
                    let tx = ((x as i32 - self.dx) & 0x1FF) as usize;
                    let attrib = self.videoram[vram_row + (tx >> 3)];
                    let tile = usize::from(attrib & 0x03FF);
                    let pix = self.fetch_pixel(static_rom, tile, tx & 7, fine_y);
                    if pix != 0 {
                        let color = (attrib >> 10) & 0x3F;
                        pen_buf[row_off + x] = 0x0400 | (color << 4) | u16::from(pix);
                    }
                }
            }
            return;
        }

        let flipx = (self.lineselect[0] & 0x8000) == 0;

        for y in 0..SCREEN_HEIGHT {
            let ty = usize::from(self.lineselect[y] & 0x00FF);
            let row_scroll = i32::from(self.linescroll[ty]);
            let tile_y = ty >> 3;
            let fine_y = ty & 7;
            let row_off = y * SCREEN_WIDTH;
            let vram_row = tile_y * 64;

            for x in 0..SCREEN_WIDTH {
                let tx = if !flipx {
                    ((x as i32 + row_scroll - self.dx) & 0x1FF) as usize
                } else {
                    ((319 - x as i32 + row_scroll - self.dx_flipped) & 0x1FF) as usize
                };
                let attrib = self.videoram[vram_row + (tx >> 3)];
                let tile = usize::from(attrib & 0x03FF);
                let pix = self.fetch_pixel(static_rom, tile, tx & 7, fine_y);
                if pix != 0 {
                    let color = (attrib >> 10) & 0x3F;
                    pen_buf[row_off + x] = 0x0400 | (color << 4) | u16::from(pix);
                }
            }
        }
    }
}

impl Stateful for ToaplanTxTilemap {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPTX", 1, |io, _| {
            state_u16_slice(io, &mut self.videoram);
            state_u16_slice(io, &mut self.lineselect);
            state_u16_slice(io, &mut self.linescroll);
            state_u16_slice(io, &mut self.tx_gfxram);
        });
    }
}
