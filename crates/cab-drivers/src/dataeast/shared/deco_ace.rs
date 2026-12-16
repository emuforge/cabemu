//! Data East 99 "ACE" double-buffered 24-bit palette, alpha-blending, and fade ASIC (`deco_ace`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `deco_ace.cpp`, `deco_ace.h`.

use cab_sched::Palette;
use forge_state::{StateIo, Stateful};

/// Emulated Data East 99 ACE palette and alpha-control chip (used by `boogwing`).
#[derive(Clone, Debug)]
pub struct DecoAce {
    /// CPU-writable 24-bit palette RAM (`2048` entries, `0x00BBGGRR`).
    pub paletteram: Vec<u32>,
    /// DMA-latched palette buffer (`2048` entries).
    pub paletteram_buffered: Vec<u32>,
    /// ACE alpha & fade control registers (`0x28` 16-bit words).
    pub ace_ram: [u16; 0x28],
    /// Resolved 4096-entry RGBA palette (`0..2048` faded, `2048..4096` raw).
    pub palette: Palette,
}

impl Default for DecoAce {
    fn default() -> Self {
        Self::new()
    }
}

impl DecoAce {
    /// Creates a new DECO 99 ACE palette controller.
    #[must_use]
    pub fn new() -> Self {
        Self {
            paletteram: vec![0u32; 2048],
            paletteram_buffered: vec![0u32; 2048],
            ace_ram: [0u16; 0x28],
            palette: Palette::new(4096),
        }
    }

    /// Resets ACE control registers and palette RAM.
    pub fn reset(&mut self) {
        self.paletteram.fill(0);
        self.paletteram_buffered.fill(0);
        self.ace_ram = [0u16; 0x28];
        self.palette_update();
    }

    /// Reads 16-bit half of buffered palette RAM (`offset` is 16-bit word index `0..4096`).
    #[inline]
    #[must_use]
    pub fn buffered_palette16_r(&self, word_offset: usize) -> u16 {
        let entry = self.paletteram[(word_offset >> 1) & 0x7FF];
        if (word_offset & 1) == 0 {
            ((entry >> 16) & 0xFFFF) as u16
        } else {
            (entry & 0xFFFF) as u16
        }
    }

    /// Writes 16-bit half of buffered palette RAM (`offset` is 16-bit word index `0..4096`).
    pub fn buffered_palette16_w(&mut self, word_offset: usize, data: u16, mem_mask: u16) {
        let idx = (word_offset >> 1) & 0x7FF;
        if (word_offset & 1) == 0 {
            let mask32 = u32::from(mem_mask) << 16;
            self.paletteram[idx] =
                (self.paletteram[idx] & !mask32) | (u32::from(data & mem_mask) << 16);
        } else {
            let mask32 = u32::from(mem_mask);
            self.paletteram[idx] = (self.paletteram[idx] & !mask32) | u32::from(data & mem_mask);
        }
    }

    /// Reads an ACE control register (`0..0x28`).
    #[inline]
    #[must_use]
    pub fn ace_r(&self, offset: usize) -> u16 {
        if offset < 0x28 { self.ace_ram[offset] } else { 0 }
    }

    /// Writes an ACE control register (`0..0x28`), updating the faded palette when fade regs change.
    pub fn ace_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        if offset >= 0x28 {
            return;
        }
        self.ace_ram[offset] = (self.ace_ram[offset] & !mem_mask) | (data & mem_mask);
        if (0x20..=0x26).contains(&offset) {
            self.palette_update();
        }
    }

    /// Triggers palette DMA from CPU palette RAM into the active display buffer.
    pub fn palette_dma_w(&mut self) {
        self.paletteram_buffered.copy_from_slice(&self.paletteram);
        self.palette_update();
    }

    /// Recomputes all 2048 faded and 2048 raw RGBA palette entries.
    pub fn palette_update(&mut self) {
        let fadeptr = i32::from(self.ace_ram[0x20] & 0xFF);
        let fadeptg = i32::from(self.ace_ram[0x21] & 0xFF);
        let fadeptb = i32::from(self.ace_ram[0x22] & 0xFF);
        let fadepsr = i32::from(self.ace_ram[0x23] & 0xFF);
        let fadepsg = i32::from(self.ace_ram[0x24] & 0xFF);
        let fadepsb = i32::from(self.ace_ram[0x25] & 0xFF);
        let mode = self.ace_ram[0x26];

        for i in 0..2048 {
            let raw = self.paletteram_buffered[i];
            let mut r = (raw & 0xFF) as i32;
            let mut g = ((raw >> 8) & 0xFF) as i32;
            let mut b = ((raw >> 16) & 0xFF) as i32;
            self.palette.set_rgb(i + 2048, r as u8, g as u8, b as u8);

            match mode {
                0x1000 => {
                    r = (r + fadepsr).min(255);
                    g = (g + fadepsg).min(255);
                    b = (b + fadepsb).min(255);
                }
                _ => {
                    r = (r + (((fadeptr - r) * fadepsr) / 255)).clamp(0, 255);
                    g = (g + (((fadeptg - g) * fadepsg) / 255)).clamp(0, 255);
                    b = (b + (((fadeptb - b) * fadepsb) / 255)).clamp(0, 255);
                }
            }
            self.palette.set_rgb(i, r as u8, g as u8, b as u8);
        }
    }

    /// Returns the 8-bit alpha value (`0..=255`) for ACE alpha register `val & 0x1F`.
    #[inline]
    #[must_use]
    pub fn get_alpha(&self, val: u8) -> u8 {
        let alpha = i32::from(self.ace_ram[usize::from(val & 0x1F)] & 0xFF);
        if alpha > 0x20 { 0x80 } else { (255 - (alpha << 3)).max(0) as u8 }
    }
}

impl Stateful for DecoAce {
    fn state(&mut self, io: &mut StateIo) {
        self.paletteram.state(io);
        self.paletteram_buffered.state(io);
        self.ace_ram.state(io);
        if io.loading() {
            self.palette_update();
        }
    }
}
