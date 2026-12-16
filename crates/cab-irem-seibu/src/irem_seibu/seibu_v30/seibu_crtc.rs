//! Seibu Custom CRT Controller (CRTC) register block.
//!
//! Used by `raidenb`, `raiden2`, `raidendx`, `zeroteam`, `xsedae`, `r2dx_v33`,
//! and all `legionna` hardware games.
//!
//! Reference: MAME `seibu/seibu_crtc.cpp` (LGPL-2.1+).

use forge_state::{StateIo, Stateful};

/// Seibu custom CRTC register file (0x28 16-bit registers covering byte offsets `0x00..=0x4F`).
#[derive(Clone, Debug)]
pub struct SeibuCrtc {
    /// Raw 16-bit register storage (`regs[word_offset]`, byte offset `word_offset * 2`).
    pub regs: [u16; 0x28],
    /// Register `0x1A` (bit 0 = flip screen, bit 1 = dynamic layer size).
    pub reg_1a: u16,
    /// Register `0x1C` (layer disable mask: bit 0=BG, 1=MID, 2=FG, 3=TX, 4=SPR).
    pub layer_en: u16,
    /// Registers `0x20..=0x2B`: 6 scroll values `[bg_x, bg_y, mid_x, mid_y, fg_x, fg_y]`.
    pub scroll: [u16; 6],
    /// Registers `0x2C..=0x3B`: 8 base scroll values (used by Godzilla text scroll Y base).
    pub scroll_base: [u16; 8],
    /// Register `0x14`: optional decryption key latch.
    pub decrypt_key: u16,
}

impl Default for SeibuCrtc {
    fn default() -> Self {
        Self::new()
    }
}

impl SeibuCrtc {
    /// Creates a freshly reset [`SeibuCrtc`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            regs: [0; 0x28],
            reg_1a: 0,
            layer_en: 0,
            scroll: [0; 6],
            scroll_base: [0; 8],
            decrypt_key: 0,
        }
    }

    /// Resets all CRTC registers to power-on state.
    pub fn reset(&mut self) {
        self.regs.fill(0);
        self.reg_1a = 0;
        self.layer_en = 0;
        self.scroll = [0; 6];
        self.scroll_base = [0; 8];
        self.decrypt_key = 0;
    }

    /// Reads a 16-bit CRTC register at word offset `word_off` (`0x00..0x28`).
    #[inline]
    #[must_use]
    pub fn read_word(&self, word_off: usize) -> u16 {
        let idx = word_off & 0x3F;
        if idx == 0x0D {
            return self.reg_1a;
        }
        self.regs.get(idx).copied().unwrap_or(0)
    }

    /// Writes a 16-bit CRTC register at word offset `word_off` with byte write mask `mask`.
    #[inline]
    pub fn write_word(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0x3F;
        if idx < self.regs.len() {
            self.regs[idx] = (self.regs[idx] & !mask) | (data & mask);
        }
        match idx {
            0x0A => {
                // Byte offset 0x14..0x15
                self.decrypt_key = (self.decrypt_key & !mask) | (data & mask);
            }
            0x0D => {
                // Byte offset 0x1A..0x1B
                self.reg_1a = (self.reg_1a & !mask) | (data & mask);
            }
            0x0E => {
                // Byte offset 0x1C..0x1D
                self.layer_en = (self.layer_en & !mask) | (data & mask);
            }
            0x10..=0x15 => {
                // Byte offset 0x20..0x2B
                let s = idx - 0x10;
                self.scroll[s] = (self.scroll[s] & !mask) | (data & mask);
            }
            0x16..=0x1D => {
                // Byte offset 0x2C..0x3B
                let s = idx - 0x16;
                self.scroll_base[s] = (self.scroll_base[s] & !mask) | (data & mask);
            }
            _ => {}
        }
    }

    /// Swaps bits 3 and 4 of `word_off` (used by Raiden DX `read_alt` / `write_alt`).
    #[inline]
    #[must_use]
    pub const fn swap_alt_word_offset(word_off: usize) -> usize {
        let b3 = (word_off >> 3) & 1;
        let b4 = (word_off >> 4) & 1;
        (word_off & !0x18) | (b3 << 4) | (b4 << 3)
    }

    /// Reads a 16-bit register using the alternate Raiden DX address mapping.
    #[inline]
    #[must_use]
    pub fn read_word_alt(&self, word_off: usize) -> u16 {
        self.read_word(Self::swap_alt_word_offset(word_off))
    }

    /// Writes a 16-bit register using the alternate Raiden DX address mapping.
    #[inline]
    pub fn write_word_alt(&mut self, word_off: usize, data: u16, mask: u16) {
        self.write_word(Self::swap_alt_word_offset(word_off), data, mask);
    }

    /// Reads a single byte at CRTC byte offset `byte_off` (little-endian).
    #[inline]
    #[must_use]
    pub fn read_byte_le(&self, byte_off: usize, alt: bool) -> u8 {
        let word =
            if alt { self.read_word_alt(byte_off >> 1) } else { self.read_word(byte_off >> 1) };
        if (byte_off & 1) == 0 { word as u8 } else { (word >> 8) as u8 }
    }

    /// Writes a single byte at CRTC byte offset `byte_off` (little-endian).
    #[inline]
    pub fn write_byte_le(&mut self, byte_off: usize, val: u8, alt: bool) {
        let (data, mask) = if (byte_off & 1) == 0 {
            (u16::from(val), 0x00FF)
        } else {
            (u16::from(val) << 8, 0xFF00)
        };
        if alt {
            self.write_word_alt(byte_off >> 1, data, mask);
        } else {
            self.write_word(byte_off >> 1, data, mask);
        }
    }
}

impl Stateful for SeibuCrtc {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SCRT", 1, |io, _| {
            for r in &mut self.regs {
                r.state(io);
            }
            self.reg_1a.state(io);
            self.layer_en.state(io);
            self.scroll.state(io);
            self.scroll_base.state(io);
            self.decrypt_key.state(io);
        });
    }
}
