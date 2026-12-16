//! Shared NMK custom chips and video/audio building blocks:
//!
//! - [`Nmk112`]: dual OKI6295 4-bank sample + phrase-table bank switcher (`nmk112.cpp`)
//! - [`Nmk214`]: dynamic address-dependent GFX ROM descrambler (`nmk214.cpp`)
//! - [`NmkIrq`]: PROM-driven vertical scanline IRQ and sprite DMA generator (`nmk_irq.cpp`)
//! - [`Nmk004`]: Toshiba TMP90840 (`forge-tlcs90`) sound MCU + YM2203 + dual OKI6295 (`nmk004.cpp`)
//! - [`NmkProtMcu`]: Toshiba TMP90840 / TMP91640 (`forge-tlcs90`) protection MCU + NMK214 init
//! - [`SeibuAudio`]: Seibu Sound System v1.02 (Z80 + YM3812 + OKI6295) for NMK16 bootlegs
//! - [`OkiBanked`]: unified 256 KiB view helper for banked OKI6295 sample ROMs
//! - NMK palette (`RRRRGGGGBBBBRGBx`), tile decoding, and 16-bit sprite renderer (`nmk16spr.cpp`)
#![forbid(unsafe_code)]

use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_tlcs90::{Bank as TlcsBank, Bus as TlcsBus, Cpu as TlcsCpu, Model as TlcsModel};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

/// Converts an NMK 16-bit big-endian palette entry (`RRRRGGGGBBBBRGBx`) into RGBA8888 (`0xAABBGGRR`
/// little-endian bytes `[R, G, B, 0xFF]`).
#[inline]
#[must_use]
pub const fn nmk_palette_rgba(raw: u16) -> [u8; 4] {
    let r5 = (((raw >> 11) & 0x1E) | ((raw >> 3) & 0x01)) as u8;
    let g5 = (((raw >> 7) & 0x1E) | ((raw >> 2) & 0x01)) as u8;
    let b5 = (((raw >> 3) & 0x1E) | ((raw >> 1) & 0x01)) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2), 0xFF]
}

/// Converts a 5-bit color component (`0..=31`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5(v: u8) -> u8 {
    (v << 3) | (v >> 2)
}

/// Returns a single 4bpp pixel from an `8x8` packed-MSB tile ROM (`32` bytes per tile).
#[inline]
#[must_use]
pub fn tile_8x8_4bpp_msb(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
    let tile_count = rom.len() >> 5;
    if tile_count == 0 {
        return 0;
    }
    let off = (code % tile_count) * 32 + py * 4 + (px >> 1);
    let b = rom[off];
    if (px & 1) == 0 { b >> 4 } else { b & 0x0F }
}

/// Returns a single 4bpp pixel from an `8x8` packed-LSB tile ROM (`32` bytes per tile).
#[inline]
#[must_use]
pub fn tile_8x8_4bpp_lsb(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
    let tile_count = rom.len() >> 5;
    if tile_count == 0 {
        return 0;
    }
    let off = (code % tile_count) * 32 + py * 4 + (px >> 1);
    let b = rom[off];
    if (px & 1) == 0 { b & 0x0F } else { b >> 4 }
}

/// Returns a single 4bpp pixel from a `16x16` column-major 2x2 group packed-MSB tile ROM
/// (`128` bytes per tile: sub-tiles `[TL, BL, TR, BR]`).
#[inline]
#[must_use]
pub fn tile_16x16_4bpp_msb(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
    let tile_count = rom.len() >> 7;
    if tile_count == 0 {
        return 0;
    }
    let sub = ((px >> 3) << 1) | (py >> 3);
    let off = (code % tile_count) * 128 + sub * 32 + (py & 7) * 4 + ((px & 7) >> 1);
    let b = rom[off];
    if (px & 1) == 0 { b >> 4 } else { b & 0x0F }
}

/// Returns a single 4bpp pixel from a `16x16` column-major 2x2 group packed-LSB tile ROM.
#[inline]
#[must_use]
pub fn tile_16x16_4bpp_lsb(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
    let tile_count = rom.len() >> 7;
    if tile_count == 0 {
        return 0;
    }
    let sub = ((px >> 3) << 1) | (py >> 3);
    let off = (code % tile_count) * 128 + sub * 32 + (py & 7) * 4 + ((px & 7) >> 1);
    let b = rom[off];
    if (px & 1) == 0 { b & 0x0F } else { b >> 4 }
}

/// Returns a single 8bpp pixel from an Afega split-half `16x16` 8bpp tile ROM (`tilelayout_8bpp`).
#[inline]
#[must_use]
pub fn tile_16x16_8bpp_afega(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
    let half = rom.len() >> 1;
    let tile_count = half >> 7;
    if tile_count == 0 {
        return 0;
    }
    let sub = ((px >> 3) << 1) | (py >> 3);
    let off = (code % tile_count) * 128 + sub * 32 + (py & 7) * 4 + ((px & 7) >> 1);
    let b_hi = rom[off];
    let b_lo = rom[half + off];
    let hi = if (px & 1) == 0 { b_hi >> 4 } else { b_hi & 0x0F };
    let lo = if (px & 1) == 0 { b_lo >> 4 } else { b_lo & 0x0F };
    (hi << 4) | lo
}

/// Decodes a `16x16` packed-MSB tile where rows are contiguous (`16` pixels = `8` bytes per row,
/// `128` bytes per tile, as used by `quizdna` sprites).
#[inline]
#[must_use]
pub fn tile_16x16_4bpp_row_msb(rom: &[u8], code: usize, px: usize, py: usize) -> u8 {
    let tile_count = rom.len() >> 7;
    if tile_count == 0 {
        return 0;
    }
    let off = (code % tile_count) * 128 + py * 8 + (px >> 1);
    let b = rom[off];
    if (px & 1) == 0 { b >> 4 } else { b & 0x0F }
}

/// NMK112 custom IC for 4-bank OKI6295 sample and phrase-table bank switching
/// (derived from audited MAME `devices/machine/nmk112.cpp`, `BSD-3-Clause`).
#[derive(Clone, Debug)]
pub struct Nmk112 {
    /// Four 64 KiB bank indices per chip (`[chip][slot]`).
    pub banks: [[u8; 4]; 2],
    /// Bitmask of chips that have phrase-table paging enabled (`0xFF` = both chips paged).
    pub page_mask: u8,
}

impl Default for Nmk112 {
    fn default() -> Self {
        Self::new(0xFF)
    }
}

impl Nmk112 {
    /// Creates a new [`Nmk112`] with `page_mask` (`0xFF` enables phrase-table paging on both chips).
    #[must_use]
    pub const fn new(page_mask: u8) -> Self {
        Self { banks: [[0; 4]; 2], page_mask }
    }

    /// Resets all 8 bank slots to `0`.
    pub fn reset(&mut self) {
        self.banks = [[0; 4]; 2];
    }

    /// Returns whether phrase-table paging is active for `chip` (`0` or `1`).
    #[inline]
    #[must_use]
    pub const fn is_paged(&self, chip: usize) -> bool {
        (self.page_mask & (1 << chip)) != 0
    }

    /// Writes a bank register (`offset & 4` selects chip `0..=1`, `offset & 3` selects slot `0..=3`).
    pub fn write(&mut self, offset: usize, data: u8) -> usize {
        let chip = (offset >> 2) & 1;
        let slot = offset & 3;
        self.banks[chip][slot] = data;
        chip
    }

    /// Rebuilds the 256 KiB flat OKI6295 address view for `chip` from its raw ROM slice.
    pub fn rebuild_view(&self, chip: usize, raw: &[u8], view: &mut [u8]) {
        if view.len() < 0x4_0000 {
            return;
        }
        if raw.is_empty() {
            view[..0x4_0000].fill(0);
            return;
        }
        let num_pages = (raw.len() / 0x1_0000).clamp(1, 256);
        let mask = num_pages.next_power_of_two() - 1;
        for (slot, &bank) in self.banks[chip].iter().enumerate() {
            let entry = usize::from(bank) & mask;
            let page = map_non_pow2(entry, num_pages);
            let src_base = page * 0x1_0000;
            let dst_base = slot * 0x1_0000;
            let avail = raw.len().saturating_sub(src_base).min(0x1_0000);
            view[dst_base..dst_base + avail].copy_from_slice(&raw[src_base..src_base + avail]);
            if avail < 0x1_0000 {
                view[dst_base + avail..dst_base + 0x1_0000].fill(0);
            }
        }
        if self.is_paged(chip) {
            for (slot, &bank) in self.banks[chip].iter().enumerate() {
                let entry = usize::from(bank) & mask;
                let page = map_non_pow2(entry, num_pages);
                let src_base = (page * 0x1_0000) | (slot * 0x100);
                let dst_base = slot * 0x100;
                if src_base + 0x100 <= raw.len() {
                    view[dst_base..dst_base + 0x100]
                        .copy_from_slice(&raw[src_base..src_base + 0x100]);
                }
            }
        }
    }
}

/// Maps a power-of-two masked bank index into a non-power-of-two ROM page count, matching
/// MAME's `device_generic_cart_interface::map_non_power_of_two`.
#[inline]
fn map_non_pow2(entry: usize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    if entry < count {
        return entry;
    }
    // Mirror upper bits into valid range.
    let mut e = entry;
    let mut bit = count.next_power_of_two() >> 1;
    while e >= count && bit > 0 {
        if (e & bit) != 0 {
            e -= bit;
        }
        bit >>= 1;
    }
    e % count
}

impl Stateful for Nmk112 {
    fn state(&mut self, io: &mut StateIo) {
        self.banks.state(io);
        self.page_mask.state(io);
    }
}

/// Banking mode for [`OkiBanked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OkiBankMode {
    /// Fixed 256 KiB linear mapping (`0x00000..=0x3FFFF`).
    Fixed,
    /// Fixed lower 128 KiB (`0x00000..=0x1FFFF`) + banked upper 128 KiB starting at `base_offset`.
    Upper128k {
        /// Byte offset of bank 0 in raw ROM (`0x20000` for NMK004/tharrier, `0x80000` for ssmissin,
        /// `0x00000` for twinactn/tdragonb2/cultures).
        base_offset: usize,
        /// Bank index mask (`0x03` for 4 banks, `0x0F` for 16 banks).
        bank_mask: u8,
    },
    /// Fixed lower 192 KiB (`0x00000..=0x2FFFF`) + banked upper 64 KiB starting at `0x30000` (`powerinsa`).
    Upper64kPowerins,
    /// Full 256 KiB bank switch (`spec2k` oki2).
    Full256k,
    /// NMK112 4x 64 KiB + optional 4x 256 B phrase-table banking.
    Nmk112 {
        /// Which NMK112 channel (`0` or `1`).
        chip: usize,
    },
}

/// Materialized 256 KiB sample ROM view for a single OKI6295 chip.
#[derive(Clone, Debug)]
pub struct OkiBanked {
    /// Raw ROM bytes from the loaded archive.
    pub raw: Vec<u8>,
    /// Active 256 KiB window passed to `forge_oki6295::Oki6295`.
    pub view: Vec<u8>,
    /// Banking mode.
    pub mode: OkiBankMode,
    /// Active single-bank register (used by `Upper128k`, `Upper64kPowerins`, `Full256k`).
    pub bank: u8,
}

impl OkiBanked {
    /// Creates a new [`OkiBanked`] from raw ROM bytes and mode.
    #[must_use]
    pub fn new(raw: Vec<u8>, mode: OkiBankMode, nmk112: Option<&Nmk112>) -> Self {
        let mut s = Self { raw, view: vec![0u8; 0x4_0000], mode, bank: 0 };
        s.rebuild(nmk112);
        s
    }

    /// Resets bank index to `0` and refreshes the 256 KiB view.
    pub fn reset(&mut self, nmk112: Option<&Nmk112>) {
        self.bank = 0;
        self.rebuild(nmk112);
    }

    /// Updates the simple bank register and refreshes the view if changed.
    pub fn set_bank(&mut self, bank: u8, nmk112: Option<&Nmk112>) {
        if self.bank != bank {
            self.bank = bank;
            self.rebuild(nmk112);
        }
    }

    /// Rebuilds the 256 KiB flat view from `self.raw` and active bank state.
    pub fn rebuild(&mut self, nmk112: Option<&Nmk112>) {
        if self.raw.is_empty() {
            self.view.fill(0);
            return;
        }
        match self.mode {
            OkiBankMode::Fixed => {
                let n = self.raw.len().min(0x4_0000);
                self.view[..n].copy_from_slice(&self.raw[..n]);
                if n < 0x4_0000 {
                    self.view[n..].fill(0);
                }
            }
            OkiBankMode::Upper128k { base_offset, bank_mask } => {
                let lo = self.raw.len().min(0x2_0000);
                self.view[..lo].copy_from_slice(&self.raw[..lo]);
                if lo < 0x2_0000 {
                    self.view[lo..0x2_0000].fill(0);
                }
                let b = usize::from(self.bank & bank_mask);
                let src = base_offset + b * 0x2_0000;
                if src < self.raw.len() {
                    let hi = (self.raw.len() - src).min(0x2_0000);
                    self.view[0x2_0000..0x2_0000 + hi].copy_from_slice(&self.raw[src..src + hi]);
                    if hi < 0x2_0000 {
                        self.view[0x2_0000 + hi..0x4_0000].fill(0);
                    }
                } else {
                    self.view[0x2_0000..0x4_0000].fill(0);
                }
            }
            OkiBankMode::Upper64kPowerins => {
                let lo = self.raw.len().min(0x3_0000);
                self.view[..lo].copy_from_slice(&self.raw[..lo]);
                if lo < 0x3_0000 {
                    self.view[lo..0x3_0000].fill(0);
                }
                let b = usize::from(self.bank & 0x07) % 5;
                let src = 0x3_0000 + b * 0x1_0000;
                if src < self.raw.len() {
                    let hi = (self.raw.len() - src).min(0x1_0000);
                    self.view[0x3_0000..0x3_0000 + hi].copy_from_slice(&self.raw[src..src + hi]);
                    if hi < 0x1_0000 {
                        self.view[0x3_0000 + hi..0x4_0000].fill(0);
                    }
                } else {
                    self.view[0x3_0000..0x4_0000].fill(0);
                }
            }
            OkiBankMode::Full256k => {
                let pages = (self.raw.len() / 0x4_0000).max(1);
                let b = usize::from(self.bank) % pages;
                let src = b * 0x4_0000;
                let n = self.raw.len().saturating_sub(src).min(0x4_0000);
                self.view[..n].copy_from_slice(&self.raw[src..src + n]);
                if n < 0x4_0000 {
                    self.view[n..].fill(0);
                }
            }
            OkiBankMode::Nmk112 { chip } => {
                if let Some(m) = nmk112 {
                    m.rebuild_view(chip, &self.raw, &mut self.view);
                }
            }
        }
    }
}

/// NMK214 graphics descrambler (derived from audited MAME `mame/nmk/nmk214.cpp`, `BSD-3-Clause`).
#[derive(Clone, Debug)]
pub struct Nmk214 {
    /// Operation mode (`0` = word mode for sprites, `1` = byte mode for backgrounds).
    pub mode: u8,
    /// Input address bus bit positions (LSB first, 13 bits).
    pub input_address_bitswap: [u8; 13],
    /// Selected hardwired internal configuration (`0..=7`).
    pub init_config: u8,
    /// Whether the NMK215 MCU has initialized this device.
    pub initialized: bool,
}

/// Sprite ROM address-bus wiring into NMK214 (word address bits).
pub const NMK214_SPRITE_ADDR_SWAP: [u8; 13] = [0, 1, 2, 3, 10, 12, 13, 14, 15, 16, 17, 18, 19];

/// Background ROM address-bus wiring into NMK214 (byte address bits).
pub const NMK214_BG_ADDR_SWAP: [u8; 13] = [0, 1, 2, 3, 11, 13, 14, 15, 16, 17, 18, 19, 20];

const NMK214_INIT_CONFIGS: [[u8; 3]; 8] = [
    [0xAA, 0xCC, 0xF0],
    [0x55, 0x39, 0x1E],
    [0xC5, 0x69, 0x5C],
    [0x35, 0x5C, 0xC5],
    [0x78, 0x1D, 0x2E],
    [0x55, 0x33, 0x0F],
    [0xA5, 0xB8, 0x36],
    [0x8B, 0x69, 0x2E],
];

const NMK214_SEL_ADDR_BITS: [[u8; 3]; 8] = [
    [0x8, 0x9, 0xA],
    [0x6, 0x8, 0xB],
    [0x3, 0x9, 0xC],
    [0x3, 0x7, 0xA],
    [0x2, 0x5, 0xB],
    [0x1, 0x4, 0xA],
    [0x2, 0x4, 0xA],
    [0x0, 0x4, 0xC],
];

const NMK214_WORD_SWAPS: [[u8; 16]; 8] = [
    [0x2, 0x3, 0x7, 0x8, 0xC, 0x4, 0xB, 0x9, 0x1, 0xF, 0xA, 0x5, 0xE, 0x6, 0xD, 0x0],
    [0x0, 0x3, 0x8, 0x7, 0xA, 0xC, 0x4, 0x1, 0xF, 0x9, 0x6, 0xD, 0xE, 0xB, 0x5, 0x2],
    [0x9, 0x8, 0x2, 0x3, 0x6, 0x5, 0xD, 0xF, 0x7, 0x0, 0xC, 0xB, 0xA, 0x4, 0xE, 0x1],
    [0x0, 0x3, 0x9, 0xF, 0xD, 0xC, 0xB, 0x1, 0x2, 0x7, 0xE, 0x6, 0x4, 0xA, 0x5, 0x8],
    [0x1, 0x3, 0xF, 0x7, 0xD, 0xA, 0xE, 0x9, 0x0, 0x8, 0xC, 0x4, 0x6, 0x5, 0xB, 0x2],
    [0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x8, 0x9, 0xA, 0xB, 0xC, 0xD, 0xE, 0xF],
    [0x0, 0xF, 0x3, 0x2, 0xE, 0x4, 0x6, 0x7, 0x8, 0x9, 0x5, 0xD, 0xC, 0xB, 0xA, 0x1],
    [0xF, 0x2, 0x3, 0x1, 0xB, 0xE, 0xD, 0x8, 0x7, 0x0, 0x4, 0xC, 0x6, 0xA, 0x5, 0x9],
];

const NMK214_BYTE_SWAPS: [[u8; 8]; 8] = [
    [0x4, 0x1, 0x3, 0x5, 0x6, 0x0, 0x7, 0x2],
    [0x6, 0x4, 0x1, 0x5, 0x2, 0x7, 0x0, 0x3],
    [0x2, 0x3, 0x4, 0x1, 0x0, 0x5, 0x6, 0x7],
    [0x1, 0x5, 0x0, 0x2, 0x6, 0x7, 0x4, 0x3],
    [0x7, 0x3, 0x0, 0x4, 0x5, 0x6, 0x2, 0x1],
    [0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7],
    [0x6, 0x7, 0x5, 0x3, 0x4, 0x1, 0x0, 0x2],
    [0x1, 0x2, 0x6, 0x4, 0x0, 0x7, 0x3, 0x5],
];

impl Nmk214 {
    /// Creates an uninitialized [`Nmk214`] descrambler.
    #[must_use]
    pub const fn new(mode: u8, input_address_bitswap: [u8; 13]) -> Self {
        Self { mode, input_address_bitswap, init_config: 0, initialized: false }
    }

    /// Resets initialization state.
    pub fn reset(&mut self) {
        self.init_config = 0;
        self.initialized = false;
    }

    /// Latches the configuration nibble if bit 3 matches `self.mode`.
    pub fn set_init_config(&mut self, val: u8) {
        if ((val >> 3) & 1) == self.mode {
            self.init_config = val & 7;
            self.initialized = true;
        }
    }

    #[inline]
    fn bitswap_select(&self, addr: u32) -> usize {
        let mut eff = 0u32;
        for (i, &bit_pos) in self.input_address_bitswap.iter().enumerate() {
            eff |= ((addr >> bit_pos) & 1) << i;
        }
        let cfg = usize::from(self.init_config & 7);
        let sel_bits = NMK214_SEL_ADDR_BITS[cfg];
        let sel_addr = (((eff >> sel_bits[0]) & 1)
            | (((eff >> sel_bits[1]) & 1) << 1)
            | (((eff >> sel_bits[2]) & 1) << 2)) as usize;
        let row = NMK214_INIT_CONFIGS[cfg];
        let b0 = (row[0] >> sel_addr) & 1;
        let b1 = (row[1] >> sel_addr) & 1;
        let b2 = (row[2] >> sel_addr) & 1;
        usize::from(b0 | (b1 << 1) | (b2 << 2))
    }

    /// Descrambles one 16-bit big-endian word at word address `word_addr` (sprite ROM).
    #[inline]
    #[must_use]
    pub fn decode_word(&self, word_addr: u32, data: u16) -> u16 {
        let map = NMK214_WORD_SWAPS[self.bitswap_select(word_addr)];
        let mut out = 0u16;
        for (i, &src_bit) in map.iter().enumerate() {
            out |= ((data >> src_bit) & 1) << i;
        }
        out
    }

    /// Descrambles one byte at byte address `addr` (background tile ROM).
    #[inline]
    #[must_use]
    pub fn decode_byte(&self, addr: u32, data: u8) -> u8 {
        let map = NMK214_BYTE_SWAPS[self.bitswap_select(addr)];
        let mut out = 0u8;
        for (i, &src_bit) in map.iter().enumerate() {
            out |= ((data >> src_bit) & 1) << i;
        }
        out
    }
}

impl Stateful for Nmk214 {
    fn state(&mut self, io: &mut StateIo) {
        self.init_config.state(io);
        self.initialized.state(io);
    }
}

/// NMK vertical timing PROM IRQ & Sprite DMA generator
/// (derived from audited MAME `mame/nmk/nmk_irq.cpp`, `BSD-3-Clause`).
#[derive(Clone, Debug)]
pub struct NmkIrq {
    /// Vertical timing PROM bytes (`256` bytes; empty means fallback hacky scanline timing).
    pub vtiming_prom: Vec<u8>,
    /// Starting PROM offset (`0x75` for NMK16 / Double Dealer).
    pub prom_start_offset: u32,
    /// Active PROM usage limit (`0x100`).
    pub vtiming_prom_usage: u32,
    /// Previous sampled PROM byte for edge detection.
    pub vtiming_val: u8,
}

impl NmkIrq {
    /// Creates a new [`NmkIrq`] using `vtiming_prom` (or empty slice for fallback scanline timing).
    #[must_use]
    pub fn new(vtiming_prom: Vec<u8>) -> Self {
        Self { vtiming_prom, prom_start_offset: 0x75, vtiming_prom_usage: 0x100, vtiming_val: 0xFF }
    }

    /// Resets edge-detection latch.
    pub fn reset(&mut self) {
        self.vtiming_val = 0xFF;
    }

    /// Advances one scanline `y` (`0..278`), returning `(irq_level_0_if_none, sprite_dma_trigger)`.
    pub fn step_scanline(&mut self, y: u32) -> (u8, bool) {
        if !self.vtiming_prom.is_empty() {
            if (y & 1) != 0 {
                return (0, false);
            }
            let len = self.vtiming_prom.len() as u32;
            let span = self.vtiming_prom_usage.saturating_sub(self.prom_start_offset).max(1);
            let addr = ((((y / 2) + self.prom_start_offset) % span) + self.prom_start_offset) % len;
            let val = self.vtiming_prom[addr as usize];
            let rising = val & !self.vtiming_val;
            self.vtiming_val = val;
            let irq = if (rising & 0x80) != 0 { (val >> 4) & 0x07 } else { 0 };
            let dma = (rising & 0x01) != 0;
            (irq, dma)
        } else {
            // Fallback hacky scanline timing from nmk16.cpp:
            // VBIN = 16 (IRQ2), IRQ1 = 68 & 196, VBOUT = 240 (IRQ4), SPRDMA = 242.
            let irq = match y {
                16 => 2,
                68 | 196 => 1,
                240 => 4,
                _ => 0,
            };
            let dma = y == 242;
            (irq, dma)
        }
    }
}

impl Stateful for NmkIrq {
    fn state(&mut self, io: &mut StateIo) {
        self.vtiming_val.state(io);
    }
}

/// Real Toshiba TMP90840 (`forge-tlcs90`) NMK004 sound microcontroller + YM2203 + dual OKI6295
/// (derived from audited MAME `mame/nmk/nmk004.cpp`, `BSD-3-Clause`).
#[derive(Clone)]
pub struct Nmk004 {
    /// Toshiba TMP90840 MCU core.
    pub cpu: TlcsCpu,
    /// 8 KiB internal mask ROM (`nmk004.bin`, mapped `0x0000..=0x1FFF`).
    pub internal_rom: Vec<u8>,
    /// External sound program ROM (`0x0000..=0xFFFF`, mapped at `0x2000..=0xEFFF`).
    pub ext_rom: Vec<u8>,
    /// 2 KiB external RAM (`0xF000..=0xF7FF`).
    pub ram: Vec<u8>,
    /// Yamaha YM2203 FM + SSG synthesizer.
    pub ym2203: Ym2203,
    /// Dual OKI MSM6295 ADPCM voice chips.
    pub oki: [Oki6295; 2],
    /// Banked sample ROM views for the two OKI chips.
    pub oki_rom: [OkiBanked; 2],
    /// Byte written by 68000 (`0xFB00` read by MCU).
    pub to_nmk004: u8,
    /// Byte written by MCU (`0xFC00`, read by 68000).
    pub to_main: u8,
    /// 68000 reset line driven by MCU Port 4 bit 0 (`true` = 68000 held in reset).
    pub main_reset_line: bool,
    /// Latched 68000 reset edge (set when `main_reset_line` transitions from `true` to `false`).
    pub main_reset_pulse: bool,
    /// MCU oscillator clock in Hz (`8_000_000`).
    pub clock_hz: u32,
    /// YM2203 clock in Hz (`1_500_000`).
    pub ym_clock_hz: u32,
    /// OKI6295 clock in Hz (`4_000_000`, Pin 7 low).
    pub oki_clock_hz: u32,
    /// Residual TLCS-90 state accumulator across scanline steps.
    pub state_rem: f64,
    /// YM2203 sample phase accumulator.
    pub ym_phase: f64,
    /// OKI6295 sample phase accumulators.
    pub oki_phase: [f64; 2],
    /// Temporary per-frame YM2203 stereo audio buffer.
    pub ym_buf: Vec<i16>,
    /// Temporary per-frame OKI6295 mono audio buffers.
    pub oki_buf: [Vec<i16>; 2],
}

impl Nmk004 {
    /// Creates a new [`Nmk004`] sound subsystem.
    #[must_use]
    pub fn new(
        internal_rom: Vec<u8>,
        ext_rom: Vec<u8>,
        oki1_raw: Vec<u8>,
        oki2_raw: Vec<u8>,
        clock_hz: u32,
        ym_clock_hz: u32,
        oki_clock_hz: u32,
    ) -> Self {
        let mut cpu = TlcsCpu::with_model(TlcsModel::Tmp90840);
        cpu.set_int0_level_triggered(true);
        let oki0 = Oki6295::new(false);
        let oki1 = Oki6295::new(false);
        let mode = OkiBankMode::Upper128k { base_offset: 0x2_0000, bank_mask: 0x03 };
        Self {
            cpu,
            internal_rom,
            ext_rom,
            ram: vec![0u8; 0x800],
            ym2203: Ym2203::new(),
            oki: [oki0, oki1],
            oki_rom: [OkiBanked::new(oki1_raw, mode, None), OkiBanked::new(oki2_raw, mode, None)],
            to_nmk004: 0xFF,
            to_main: 0xFF,
            main_reset_line: false,
            main_reset_pulse: false,
            clock_hz,
            ym_clock_hz,
            oki_clock_hz,
            state_rem: 0.0,
            ym_phase: 0.0,
            oki_phase: [0.0; 2],
            ym_buf: Vec::with_capacity(1024),
            oki_buf: [Vec::with_capacity(512), Vec::with_capacity(512)],
        }
    }

    /// Resets the NMK004 MCU and all sound chips.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.cpu.set_int0_level_triggered(true);
        self.ram.fill(0);
        self.ym2203.reset();
        self.oki[0].reset();
        self.oki[1].reset();
        self.oki[0].set_pin7(false);
        self.oki[1].set_pin7(false);
        self.oki_rom[0].reset(None);
        self.oki_rom[1].reset(None);
        self.to_nmk004 = 0xFF;
        self.to_main = 0xFF;
        self.main_reset_line = false;
        self.main_reset_pulse = false;
        self.state_rem = 0.0;
        self.ym_phase = 0.0;
        self.oki_phase = [0.0; 2];
    }

    /// Clears per-frame audio scratch buffers.
    pub fn begin_frame(&mut self) {
        self.ym_buf.clear();
        self.oki_buf[0].clear();
        self.oki_buf[1].clear();
    }

    /// Writes command byte from 68000 (`0xFB00` read by MCU).
    #[inline]
    pub fn write_from_main(&mut self, data: u8) {
        self.to_nmk004 = data;
    }

    /// Reads response byte written by MCU (`0xFC00`).
    #[inline]
    #[must_use]
    pub const fn read_to_main(&self) -> u8 {
        self.to_main
    }

    /// Drives the NMK004 NMI watchdog line from 68000 (`x0016` write).
    #[inline]
    pub fn set_nmi(&mut self, asserted: bool) {
        self.cpu.set_nmi(asserted);
    }

    /// Advances the NMK004 MCU, YM2203, and dual OKI6295 by `duration_secs`.
    pub fn step_time(&mut self, duration_secs: f64, render_audio: bool) {
        // 1 TLCS-90 state = 2 oscillator clocks.
        let states_f = duration_secs * (f64::from(self.clock_hz) * 0.5) + self.state_rem;
        let states = states_f as u32;
        self.state_rem = states_f - f64::from(states);

        // Advance YM2203 timers/audio and update INT0 line before running MCU.
        let ym_rate =
            f64::from(self.ym_clock_hz) / f64::from(self.ym2203.prescaler.clocks_per_sample());
        self.ym_phase += duration_secs * ym_rate;
        let ym_samples = self.ym_phase as u32;
        self.ym_phase -= f64::from(ym_samples);
        if render_audio {
            for _ in 0..ym_samples {
                let (fm, ssg) = self.ym2203.step_sample_parts();
                // MAME routes SSG at 0.50 each and FM at 1.20 -> balanced mono mix.
                let mix = ((i32::from(fm) * 6) / 5 + (i32::from(ssg) * 5) / 8).clamp(-32768, 32767)
                    as i16;
                self.ym_buf.push(mix);
            }
        } else if ym_samples > 0 {
            self.ym2203.step_timers_only(ym_samples);
        }
        self.cpu.set_int0(self.ym2203.irq());

        if states > 0 && !self.internal_rom.is_empty() {
            let mut bus = Nmk004Bus {
                internal_rom: &self.internal_rom,
                ext_rom: &self.ext_rom,
                ram: &mut self.ram,
                ym2203: &mut self.ym2203,
                oki: &mut self.oki,
                oki_rom: &mut self.oki_rom,
                to_nmk004: self.to_nmk004,
                to_main: &mut self.to_main,
                main_reset_line: &mut self.main_reset_line,
                main_reset_pulse: &mut self.main_reset_pulse,
                ym_irq_changed: false,
            };
            let mut ran = 0u32;
            while ran < states {
                ran = ran.saturating_add(self.cpu.step(&mut bus));
                if bus.ym_irq_changed {
                    bus.ym_irq_changed = false;
                    self.cpu.set_int0(bus.ym2203.irq());
                }
            }
            let ym_irq = self.ym2203.irq();
            self.cpu.set_int0(ym_irq);
        }

        // Advance dual OKI6295 chips (Pin 7 low -> divider 165).
        let oki_rate = f64::from(self.oki_clock_hz) / 165.0;
        for ch in 0..2 {
            self.oki_phase[ch] += duration_secs * oki_rate;
            let n = self.oki_phase[ch] as u32;
            self.oki_phase[ch] -= f64::from(n);
            for _ in 0..n {
                let s = self.oki[ch].step_sample(&self.oki_rom[ch].view);
                if render_audio {
                    self.oki_buf[ch].push(s);
                }
            }
        }
    }

    /// Rebuilds both OKI ROM views after loading a savestate.
    pub fn rebuild_views(&mut self) {
        self.oki_rom[0].rebuild(None);
        self.oki_rom[1].rebuild(None);
    }
}

struct Nmk004Bus<'a> {
    internal_rom: &'a [u8],
    ext_rom: &'a [u8],
    ram: &'a mut [u8],
    ym2203: &'a mut Ym2203,
    oki: &'a mut [Oki6295; 2],
    oki_rom: &'a mut [OkiBanked; 2],
    to_nmk004: u8,
    to_main: &'a mut u8,
    main_reset_line: &'a mut bool,
    main_reset_pulse: &'a mut bool,
    ym_irq_changed: bool,
}

impl TlcsBus for Nmk004Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.internal_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x2000..=0xEFFF => self.ext_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.ram[usize::from(addr - 0xF000)],
            0xF800..=0xF801 => self.ym2203.read_port((addr & 1) as u8),
            0xF900 => self.oki[0].read_status(),
            0xFA00 => self.oki[1].read_status(),
            0xFB00 => self.to_nmk004,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0xF000..=0xF7FF => self.ram[usize::from(addr - 0xF000)] = val,
            0xF800..=0xF801 => {
                self.ym2203.write_port((addr & 1) as u8, val);
                self.ym_irq_changed = true;
            }
            0xF900 => self.oki[0].write(val, &self.oki_rom[0].view),
            0xFA00 => self.oki[1].write(val, &self.oki_rom[1].view),
            0xFC00 => *self.to_main = val,
            0xFC01 => self.oki_rom[0].set_bank(val & 3, None),
            0xFC02 => self.oki_rom[1].set_bank(val & 3, None),
            _ => {}
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        if port == 4 {
            let assert_reset = (val & 1) != 0;
            if *self.main_reset_line && !assert_reset {
                *self.main_reset_pulse = true;
            }
            *self.main_reset_line = assert_reset;
        }
    }
}

impl Stateful for Nmk004 {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.ym2203.state(io);
        self.oki[0].state(io);
        self.oki[1].state(io);
        self.oki_rom[0].bank.state(io);
        self.oki_rom[1].bank.state(io);
        self.to_nmk004.state(io);
        self.to_main.state(io);
        self.main_reset_line.state(io);
        self.main_reset_pulse.state(io);
        self.state_rem.state(io);
        self.ym_phase.state(io);
        self.oki_phase.state(io);
        if io.loading() {
            self.rebuild_views();
        }
    }
}

/// Protection MCU variant for NMK16 and Double Dealer boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtMcuKind {
    /// No protection MCU.
    None,
    /// Toshiba TMP91640 (`NMK-110` / `NMK-113`): 16 KiB internal ROM, 512 B internal RAM
    /// (`0xFDC0..=0xFFBF`), optional fixed Port 7 strap value (`0x0C` for `hachamf`).
    Tmp91640 {
        /// Fixed value read on Port 7 (`0xFF` when unconnected, `0x0C` for `hachamf`).
        port7_val: u8,
    },
    /// Toshiba TMP90840 (`NMK-215`): 8 KiB internal ROM, 256 B internal RAM (`0xFEC0..=0xFFBF`),
    /// drives dual NMK214 GFX descramblers via Port 3 (clock bit 2) and Port 7 (data).
    Nmk215,
}

/// Real Toshiba TLCS-90 protection MCU (`TMP91640` NMK-110/113 or `TMP90840` NMK-215)
/// sharing the 68000 20-bit address space via `BX`/`BY` bank registers.
#[derive(Clone, Debug)]
pub struct NmkProtMcu {
    /// MCU variant.
    pub kind: ProtMcuKind,
    /// TLCS-90 CPU core.
    pub cpu: TlcsCpu,
    /// Internal mask ROM (`8 KiB` for NMK-215, `16 KiB` for TMP91640).
    pub rom: Vec<u8>,
    /// Extended 512 B internal RAM (`0xFDC0..=0xFFBF`) used when `kind == Tmp91640`.
    pub ram512: Vec<u8>,
    /// Current `BX` bank register (`0x8000..=0xBFFF` -> `A19..A16`).
    pub bx: u8,
    /// Current `BY` bank register (`0xC000..=0xFEBF` -> `A19..A16`).
    pub by: u8,
    /// Bus grant status toggle read on Port 6.
    pub bus_status: u8,
    /// Whether the MCU currently holds the 68000 `HALT` line asserted.
    pub main_halted: bool,
    /// Dual NMK214 descramblers (`[0]` = sprites word mode, `[1]` = BG byte mode).
    pub nmk214: [Nmk214; 2],
    /// Latched NMK214 init byte from Port 7.
    pub init_data_nmk214: u8,
    /// Previous NMK214 clock bit (Port 3 bit 2) for rising-edge detection.
    pub init_clock_nmk214: u8,
    /// Set to `true` once both NMK214 chips have received their init config.
    pub gfx_unscramble_enabled: bool,
    /// Whether the board's working GFX ROM copies have already been descrambled (not serialized).
    pub gfx_decoded_local: bool,
    /// Residual TLCS-90 state accumulator.
    pub state_rem: f64,
}

/// Host 68000 bus interface exposed to [`NmkProtMcu`] during stepping.
pub trait ProtHost {
    /// Reads one byte from the host 68000 20-bit address space.
    fn read_main(&mut self, addr: u32) -> u8;
    /// Writes one byte to the host 68000 20-bit address space.
    fn write_main(&mut self, addr: u32, val: u8);
}

impl NmkProtMcu {
    /// Creates a new [`NmkProtMcu`].
    #[must_use]
    pub fn new(kind: ProtMcuKind, rom: Vec<u8>) -> Self {
        let mut cpu = TlcsCpu::with_model(TlcsModel::Tmp90840);
        if matches!(kind, ProtMcuKind::Tmp91640 { .. }) {
            // TMP91640 has 512 bytes internal RAM at 0xFDC0..=0xFFBF handled by our bus.
            cpu.set_internal_ram_enabled(false);
        }
        Self {
            kind,
            cpu,
            rom,
            ram512: vec![0u8; 512],
            bx: 0,
            by: 0,
            bus_status: 0x04,
            main_halted: false,
            nmk214: [Nmk214::new(0, NMK214_SPRITE_ADDR_SWAP), Nmk214::new(1, NMK214_BG_ADDR_SWAP)],
            init_data_nmk214: 0,
            init_clock_nmk214: 0,
            gfx_unscramble_enabled: false,
            gfx_decoded_local: false,
            state_rem: 0.0,
        }
    }

    /// Returns `true` if a protection MCU is installed.
    #[inline]
    #[must_use]
    pub const fn is_present(&self) -> bool {
        !matches!(self.kind, ProtMcuKind::None)
    }

    /// Resets the protection MCU and NMK214 descramblers.
    pub fn reset(&mut self) {
        self.cpu.reset();
        if matches!(self.kind, ProtMcuKind::Tmp91640 { .. }) {
            self.cpu.set_internal_ram_enabled(false);
        }
        self.ram512.fill(0);
        self.bx = 0;
        self.by = 0;
        self.bus_status = 0x04;
        self.main_halted = false;
        self.nmk214[0].reset();
        self.nmk214[1].reset();
        self.init_data_nmk214 = 0;
        self.init_clock_nmk214 = 0;
        self.gfx_unscramble_enabled = false;
        self.gfx_decoded_local = false;
        self.state_rem = 0.0;
    }

    /// Steps the protection MCU by `states` TLCS-90 states, routing external memory accesses
    /// through `host` on the 68000 20-bit address space.
    pub fn step<H: ProtHost>(&mut self, states: u32, vpos: u32, host: &mut H) {
        if !self.is_present() || self.rom.is_empty() || states == 0 {
            return;
        }
        let rom_len = match self.kind {
            ProtMcuKind::Tmp91640 { .. } => 0x4000u16,
            ProtMcuKind::Nmk215 => 0x2000u16,
            ProtMcuKind::None => return,
        };
        let port7_in = match self.kind {
            ProtMcuKind::Tmp91640 { port7_val } => port7_val,
            ProtMcuKind::Nmk215 | ProtMcuKind::None => 0xFF,
        };
        let is_tmp91640 = matches!(self.kind, ProtMcuKind::Tmp91640 { .. });
        let is_nmk215 = matches!(self.kind, ProtMcuKind::Nmk215);

        let mut bus = ProtBus {
            rom: &self.rom,
            rom_len,
            ram512: &mut self.ram512,
            is_tmp91640,
            is_nmk215,
            port7_in,
            vpos,
            bx: &mut self.bx,
            by: &mut self.by,
            bus_status: &mut self.bus_status,
            main_halted: &mut self.main_halted,
            nmk214: &mut self.nmk214,
            init_data_nmk214: &mut self.init_data_nmk214,
            init_clock_nmk214: &mut self.init_clock_nmk214,
            gfx_unscramble_enabled: &mut self.gfx_unscramble_enabled,
            host,
        };
        self.cpu.run(&mut bus, states);
    }
}

struct ProtBus<'a, H: ProtHost> {
    rom: &'a [u8],
    rom_len: u16,
    ram512: &'a mut [u8],
    is_tmp91640: bool,
    is_nmk215: bool,
    port7_in: u8,
    vpos: u32,
    bx: &'a mut u8,
    by: &'a mut u8,
    bus_status: &'a mut u8,
    main_halted: &'a mut bool,
    nmk214: &'a mut [Nmk214; 2],
    init_data_nmk214: &'a mut u8,
    init_clock_nmk214: &'a mut u8,
    gfx_unscramble_enabled: &'a mut bool,
    host: &'a mut H,
}

impl<H: ProtHost> ProtBus<'_, H> {
    /// Translates a 16-bit TLCS-90 address into the 20-bit external bus address using `BX`/`BY`.
    ///
    /// On Toshiba TMP90840/TMP91640:
    /// - `0x0000..=0x7FFF`: bank 0 (`0x00000..=0x07FFF`)
    /// - `0x8000..=0xBFFF`: `(BX << 16) | addr` (wait: MAME tlcs90 uses `(BX << 16) | addr` for
    ///   `0x8000..=0xBFFF`? Let's note: on TMP90840/TMP91640, `BX` maps `0x8000..=0xBFFF` in 16 KiB
    ///   windows? No: `BX` is 4-bit `A19..A16` on `0x8000..=0xBFFF` or 4-bit `A19..A16` on
    ///   `0x0000..=0xFFFF`? In MAME `tlcs90.cpp`: `0x8000..=0xBFFF` -> `0x8000 + (addr & 0x3FFF) +
    ///   (bx << 16)` when 4-bit, wait: `0x0000..=0x7FFF` is bank 0, `0x8000..=0xBFFF` uses `BX` as
    ///   `A19..A16` and `0xC000..=0xFEBF` uses `BY` as `A19..A16`.)
    #[inline]
    fn ext_addr(&self, addr: u16) -> u32 {
        if addr < 0x8000 {
            u32::from(addr)
        } else if addr < 0xC000 {
            (u32::from(*self.bx & 0x0F) << 16) | u32::from(addr)
        } else {
            (u32::from(*self.by & 0x0F) << 16) | u32::from(addr)
        }
    }
}

impl<H: ProtHost> TlcsBus for ProtBus<'_, H> {
    fn read(&mut self, addr: u16) -> u8 {
        if addr < self.rom_len {
            return self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF);
        }
        if self.is_tmp91640 && (0xFDC0..=0xFFBF).contains(&addr) {
            return self.ram512[usize::from(addr - 0xFDC0)];
        }
        let a20 = self.ext_addr(addr);
        self.host.read_main(a20)
    }

    fn write(&mut self, addr: u16, val: u8) {
        if addr < self.rom_len {
            return;
        }
        if self.is_tmp91640 && (0xFDC0..=0xFFBF).contains(&addr) {
            self.ram512[usize::from(addr - 0xFDC0)] = val;
            return;
        }
        let a20 = self.ext_addr(addr);
        self.host.write_main(a20, val);
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            5 => (self.vpos >> 2) as u8,
            6 => {
                *self.bus_status ^= 0x04;
                *self.bus_status
            }
            7 => self.port7_in,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        match port {
            3 if self.is_nmk215 => {
                let clk = (val >> 2) & 1;
                if *self.init_clock_nmk214 == 0 && clk == 1 {
                    let data = *self.init_data_nmk214;
                    self.nmk214[0].set_init_config(data);
                    self.nmk214[1].set_init_config(data);
                    if !*self.gfx_unscramble_enabled
                        && self.nmk214[0].initialized
                        && self.nmk214[1].initialized
                    {
                        *self.gfx_unscramble_enabled = true;
                    }
                }
                *self.init_clock_nmk214 = clk;
            }
            6 => {
                if val == 0x08 {
                    *self.main_halted = true;
                } else if val == 0x0B {
                    *self.main_halted = false;
                }
            }
            7 if self.is_nmk215 => {
                *self.init_data_nmk214 = val;
            }
            _ => {}
        }
    }

    fn write_bank(&mut self, bank: TlcsBank, val: u8) {
        match bank {
            TlcsBank::Bx => *self.bx = val & 0x0F,
            TlcsBank::By => *self.by = val & 0x0F,
        }
    }
}

impl Stateful for NmkProtMcu {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram512.state(io);
        self.bx.state(io);
        self.by.state(io);
        self.bus_status.state(io);
        self.main_halted.state(io);
        self.nmk214[0].state(io);
        self.nmk214[1].state(io);
        self.init_data_nmk214.state(io);
        self.init_clock_nmk214.state(io);
        self.gfx_unscramble_enabled.state(io);
        self.state_rem.state(io);
    }
}

/// Seibu Sound System v1.02 (Z80 + YM3812 + OKI6295) used on NMK16 bootlegs
/// (`mustangb`, `tdragonb`, `tdragonb3`, `acrobatmbl`, `hachamfb2`, `macrossbl`, `strahljbl`),
/// derived from audited MAME `mame/shared/seibusound.cpp` (`BSD-3-Clause`).
#[derive(Clone)]
pub struct SeibuAudio {
    /// Z80 sound CPU.
    pub cpu: Z80,
    /// Sound program ROM (banked: `0x0000..=0x1FFF` fixed, `0x8000..=0xFFFF` switched).
    pub rom: Vec<u8>,
    /// 2 KiB Z80 RAM (`0x2000..=0x27FF`).
    pub ram: Vec<u8>,
    /// Yamaha YM3812 (OPL2) FM synthesizer.
    pub ym3812: Opl,
    /// OKI MSM6295 ADPCM voice chip.
    pub oki: Oki6295,
    /// OKI6295 sample ROM.
    pub oki_rom: Vec<u8>,
    /// Selected 32 KiB upper ROM bank (`0` or `1`).
    pub rom_bank: u8,
    /// Main-to-sub latch bytes.
    pub main2sub: [u8; 2],
    /// Sub-to-main latch bytes.
    pub sub2main: [u8; 2],
    /// Pending flag main -> sub.
    pub main2sub_pending: bool,
    /// Pending flag sub -> main.
    pub sub2main_pending: bool,
    /// YM3812 RST10 interrupt request.
    pub rst10_irq: bool,
    /// Main CPU RST18 interrupt request.
    pub rst18_irq: bool,
    /// RST10 in-service flag.
    pub rst10_service: bool,
    /// RST18 in-service flag.
    pub rst18_service: bool,
    /// Z80 clock in Hz.
    pub cpu_hz: u32,
    /// YM3812 clock in Hz.
    pub ym_hz: u32,
    /// OKI6295 clock in Hz (Pin 7 low -> /165).
    pub oki_hz: u32,
    /// Z80 cycle remainder.
    pub cpu_rem: f64,
    /// YM3812 sample phase.
    pub ym_phase: f64,
    /// OKI6295 sample phase.
    pub oki_phase: f64,
    /// Per-frame YM3812 mono buffer.
    pub ym_buf: Vec<i16>,
    /// Per-frame OKI6295 mono buffer.
    pub oki_buf: Vec<i16>,
}

impl SeibuAudio {
    /// Creates a new [`SeibuAudio`] subsystem.
    #[must_use]
    pub fn new(rom: Vec<u8>, oki_rom: Vec<u8>, cpu_hz: u32, ym_hz: u32, oki_hz: u32) -> Self {
        let oki = Oki6295::new(false);
        Self {
            cpu: crate::z80::power_on(),
            rom,
            ram: vec![0u8; 0x800],
            ym3812: Opl::ym3812(),
            oki,
            oki_rom,
            rom_bank: 0,
            main2sub: [0; 2],
            sub2main: [0; 2],
            main2sub_pending: false,
            sub2main_pending: false,
            rst10_irq: false,
            rst18_irq: false,
            rst10_service: false,
            rst18_service: false,
            cpu_hz,
            ym_hz,
            oki_hz,
            cpu_rem: 0.0,
            ym_phase: 0.0,
            oki_phase: 0.0,
            ym_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(512),
        }
    }

    /// Resets the Seibu sound subsystem.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.ym3812.reset();
        self.oki.reset();
        self.oki.set_pin7(false);
        self.rom_bank = 0;
        self.main2sub = [0; 2];
        self.sub2main = [0; 2];
        self.main2sub_pending = false;
        self.sub2main_pending = false;
        self.rst10_irq = false;
        self.rst18_irq = false;
        self.rst10_service = false;
        self.rst18_service = false;
        self.cpu_rem = 0.0;
        self.ym_phase = 0.0;
        self.oki_phase = 0.0;
    }

    /// Clears per-frame audio buffers.
    pub fn begin_frame(&mut self) {
        self.ym_buf.clear();
        self.oki_buf.clear();
    }

    /// Main-CPU NMK16 bootleg write (`seibu_sound_device::main_mustb_w`).
    pub fn main_mustb_w(&mut self, data: u16, lo: bool, hi: bool) {
        if lo {
            self.main2sub[0] = (data & 0xFF) as u8;
        }
        if hi {
            self.main2sub[1] = (data >> 8) as u8;
        }
        self.rst18_irq = true;
    }

    /// Steps the Seibu sound subsystem by `duration_secs`.
    pub fn step_time(&mut self, duration_secs: f64, render_audio: bool) {
        let ym_rate = f64::from(self.ym_hz) / 72.0;
        self.ym_phase += duration_secs * ym_rate;
        let ym_n = self.ym_phase as u32;
        self.ym_phase -= f64::from(ym_n);
        if render_audio {
            for _ in 0..ym_n {
                self.ym_buf.push(self.ym3812.step_sample());
            }
        } else if ym_n > 0 {
            self.ym3812.step_timers_only(ym_n);
        }
        self.rst10_irq = self.ym3812.irq();

        let cyc_f = duration_secs * f64::from(self.cpu_hz) + self.cpu_rem;
        let cyc = cyc_f as u64;
        self.cpu_rem = cyc_f - (cyc as f64);
        if cyc > 0 && !self.rom.is_empty() {
            let until = self.cpu.cycles().wrapping_add(cyc);
            let mut bus = SeibuBus {
                rom: &self.rom,
                ram: &mut self.ram,
                ym3812: &mut self.ym3812,
                oki: &mut self.oki,
                oki_rom: &self.oki_rom,
                rom_bank: &mut self.rom_bank,
                main2sub: &self.main2sub,
                sub2main: &mut self.sub2main,
                main2sub_pending: &mut self.main2sub_pending,
                sub2main_pending: &mut self.sub2main_pending,
                rst10_irq: &mut self.rst10_irq,
                rst18_irq: &mut self.rst18_irq,
                rst10_service: &mut self.rst10_service,
                rst18_service: &mut self.rst18_service,
            };
            self.cpu.run(&mut bus, until);
        }

        let oki_rate = f64::from(self.oki_hz) / 165.0;
        self.oki_phase += duration_secs * oki_rate;
        let oki_n = self.oki_phase as u32;
        self.oki_phase -= f64::from(oki_n);
        for _ in 0..oki_n {
            let s = self.oki.step_sample(&self.oki_rom);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
    }
}

struct SeibuBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8],
    ym3812: &'a mut Opl,
    oki: &'a mut Oki6295,
    oki_rom: &'a [u8],
    rom_bank: &'a mut u8,
    main2sub: &'a [u8; 2],
    sub2main: &'a mut [u8; 2],
    main2sub_pending: &'a mut bool,
    sub2main_pending: &'a mut bool,
    rst10_irq: &'a mut bool,
    rst18_irq: &'a mut bool,
    rst10_service: &'a mut bool,
    rst18_service: &'a mut bool,
}

impl Z80Bus for SeibuBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x2000..=0x27FF => self.ram[usize::from(addr - 0x2000)],
            0x4008..=0x4009 => {
                if (addr & 1) == 0 {
                    self.ym3812.read_status()
                } else {
                    0xFF
                }
            }
            0x4010 => self.main2sub[0],
            0x4011 => self.main2sub[1],
            0x4012 => u8::from(*self.sub2main_pending),
            0x4013 => 0xFF,
            0x6000 => self.oki.read_status(),
            0x8000..=0xFFFF => {
                let off = if self.rom.len() > 0x1_0000 {
                    0x1_0000 + usize::from(*self.rom_bank & 1) * 0x8000 + usize::from(addr - 0x8000)
                } else {
                    usize::from(addr)
                };
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x2000..=0x27FF => self.ram[usize::from(addr - 0x2000)] = val,
            0x4000 => {
                *self.main2sub_pending = false;
                *self.sub2main_pending = true;
            }
            0x4001 | 0x4003 => *self.rst18_service = false,
            0x4002 => *self.rst10_service = false,
            0x4007 => *self.rom_bank = val & 1,
            0x4008..=0x4009 => {
                self.ym3812.write_port((addr & 1) as u8, val);
                *self.rst10_irq = self.ym3812.irq();
            }
            0x4018 => self.sub2main[0] = val,
            0x4019 => self.sub2main[1] = val,
            0x6000 => self.oki.write(val, self.oki_rom),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        (*self.rst10_irq && !*self.rst10_service) || (*self.rst18_irq && !*self.rst18_service)
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if *self.rst18_irq && !*self.rst18_service {
            *self.rst18_service = true;
            *self.rst18_irq = false;
            0xDF
        } else if *self.rst10_irq && !*self.rst10_service {
            *self.rst10_service = true;
            0xD7
        } else {
            0x00
        }
    }
}

impl Stateful for SeibuAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.ym3812.state(io);
        self.oki.state(io);
        self.rom_bank.state(io);
        self.main2sub.state(io);
        self.sub2main.state(io);
        self.main2sub_pending.state(io);
        self.sub2main_pending.state(io);
        self.rst10_irq.state(io);
        self.rst18_irq.state(io);
        self.rst10_service.state(io);
        self.rst18_service.state(io);
        self.cpu_rem.state(io);
        self.ym_phase.state(io);
        self.oki_phase.state(io);
    }
}

/// Sprite extension attribute decoding mode for NMK16 sprite hardware (`nmk16spr.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteExtMode {
    /// Standard NMK16 (no sprite flip bits; prevents broken flipping in `tdragon2`, etc.).
    None,
    /// Flip X (bit 8) and Flip Y (bit 9) in attribute word (`manybloc`, `tharrier`, Afega).
    FlipXY,
    /// Power Instinct: Flip X (bit 12) + extended code bit 15 from attr bit 8.
    Powerins,
}

/// Configuration for [`draw_nmk_sprites`].
#[derive(Clone, Copy, Debug)]
pub struct NmkSpriteConfig {
    /// Visible screen `min_x` in raw screen coordinates (`92` lowres, `60` midres, `28` hires, `0` manybloc).
    pub vis_min_x: i32,
    /// Visible screen `min_y` (`16` standard, `8` manybloc).
    pub vis_min_y: i32,
    /// Visible width in pixels (`256`, `320`, or `384`).
    pub vis_width: i32,
    /// Visible height in pixels (`224`, or `240` for manybloc).
    pub vis_height: i32,
    /// Total screen width used when flipping (`vis_min_x + vis_max_x`, e.g. `92 + 348`).
    pub flip_screen_w: i32,
    /// Total screen height used when flipping (`vis_min_y + vis_max_y`, e.g. `16 + 240`).
    pub flip_screen_h: i32,
    /// Horizontal sprite shift (`92` for lowres/midres/hires, `0` for manybloc).
    pub videoshift: i32,
    /// X coordinate wrap mask (`0x1FF` standard, `0x3FF` powerins).
    pub xmask: i32,
    /// Y coordinate wrap mask (`0x1FF` standard, `0x3FF` powerins).
    pub ymask: i32,
    /// Maximum sprite clock budget per frame (`384*263`, `448*263`, or `512*263`).
    pub max_clock: u32,
    /// Palette colour mask (`0x0F` = 4-bit, `0x1F` = 5-bit, `0x3F` = 6-bit).
    pub color_mask: usize,
    /// Base palette entry index for sprites (`0x100`, `0x200`, or `0x400`).
    pub color_base: usize,
    /// Extended attribute mode (flip / extended code).
    pub ext_mode: SpriteExtMode,
    /// Whether sprite ROM uses LSB-first nibbles (`redhawkb`, `powerinsc`).
    pub lsb_nibbles: bool,
    /// Global horizontal screen flip.
    pub flip_x: bool,
    /// Global vertical screen flip.
    pub flip_y: bool,
}

#[derive(Clone, Copy)]
struct QueuedSprite {
    code: usize,
    pal_base: usize,
    flipx: bool,
    flipy: bool,
    x: i32,
    y: i32,
}

/// Renders NMK 16-bit sprites into an RGBA framebuffer (`vis_width * vis_height * 4`)
/// matching `nmk16spr.cpp` back-to-front priority order (earlier entries on top).
pub fn draw_nmk_sprites(
    fb: &mut [u8],
    spriteram: &[u16],
    sprite_rom: &[u8],
    palette_rgba: &[[u8; 4]],
    cfg: &NmkSpriteConfig,
) {
    if sprite_rom.is_empty() || spriteram.is_empty() {
        return;
    }
    let clip_min_x = cfg.vis_min_x;
    let clip_max_x = cfg.vis_min_x + cfg.vis_width - 1;
    let clip_min_y = cfg.vis_min_y;
    let clip_max_y = cfg.vis_min_y + cfg.vis_height - 1;
    let xpos_max = cfg.xmask + 1;
    let ypos_max = cfg.ymask + 1;

    let mut queue: Vec<QueuedSprite> = Vec::with_capacity(512);
    let mut clk: u32 = 0;

    let count = spriteram.len() & !7;
    let mut offs = 0usize;
    while offs < count {
        clk = clk.saturating_add(16);
        if clk >= cfg.max_clock {
            break;
        }
        if (spriteram[offs] & 1) == 0 {
            offs += 8;
            continue;
        }
        let attr = spriteram[offs + 1];
        let mut sx = (i32::from(spriteram[offs + 4]) & cfg.xmask) + cfg.videoshift;
        let mut sy = i32::from(spriteram[offs + 6]) & cfg.ymask;
        let mut code = i32::from(spriteram[offs + 3]);
        let colour = usize::from(spriteram[offs + 7]) & cfg.color_mask;
        let pal_base = cfg.color_base + colour * 16;

        let w = i32::from(attr & 0x000F);
        let h = i32::from((attr & 0x00F0) >> 4);
        let (flipx, flipy) = match cfg.ext_mode {
            SpriteExtMode::None => (false, false),
            SpriteExtMode::FlipXY => ((attr & 0x0100) != 0, (attr & 0x0200) != 0),
            SpriteExtMode::Powerins => {
                code = (code & 0x7FFF) | ((i32::from(attr) & 0x0100) << 7);
                ((attr & 0x1000) != 0, false)
            }
        };

        clk = clk.saturating_add(128 * (w as u32) * (h as u32));
        if clk >= cfg.max_clock {
            break;
        }

        let delta_x = if cfg.flip_x {
            sx = cfg.flip_screen_w - 16 - sx;
            -16
        } else {
            16
        };
        let delta_y = if cfg.flip_y {
            sy = cfg.flip_screen_h - 16 - sy;
            -16
        } else {
            16
        };

        let flipx_global = flipx ^ cfg.flip_x;
        let flipy_global = flipy ^ cfg.flip_y;
        let xinc = if flipx { -delta_x } else { delta_x };
        let yinc = if flipy { -delta_y } else { delta_y };

        if flipx {
            sx += delta_x * w;
        }
        if flipy {
            sy += delta_y * h;
        }

        let mut xx_base = w;
        let mut yy = h;

        if cfg.flip_x {
            if sx < clip_min_x - 0x0F {
                sx += xpos_max;
            }
            if sx > clip_max_x {
                let pixels = (sx - clip_max_x) / 16;
                code += pixels;
                sx += pixels * xinc;
                xx_base -= pixels;
            }
        } else {
            if sx > clip_max_x {
                sx -= xpos_max;
            }
            if sx < clip_min_x - 0x0F {
                let pixels = ((clip_min_x - 0x0F) - sx) / 16;
                code += pixels;
                sx += pixels * xinc;
                xx_base -= pixels;
            }
        }

        if cfg.flip_y {
            if sy < clip_min_y - 0x0F {
                sy += ypos_max;
            }
            if sy > clip_max_y {
                let pixels = (sy - clip_max_y) / 16;
                code += pixels * (w + 1);
                sy += pixels * yinc;
                yy -= pixels;
            }
        } else {
            if sy > clip_max_y {
                sy -= ypos_max;
            }
            if sy < clip_min_y - 0x0F {
                let pixels = ((clip_min_y - 0x0F) - sy) / 16;
                code += pixels * (w + 1);
                sy += pixels * yinc;
                yy -= pixels;
            }
        }

        if xx_base >= 0 && yy >= 0 {
            while yy >= 0 {
                if yinc > 0 {
                    if sy > clip_max_y {
                        sy -= ypos_max;
                    }
                    if sy < clip_min_y - 0x0F {
                        let pixels = ((clip_min_y - 0x0F) - sy) / 16;
                        code += pixels * (w + 1);
                        sy += pixels * yinc;
                        yy -= pixels;
                    }
                } else if yinc < 0 {
                    if sy < clip_min_y - 0x0F {
                        sy += ypos_max;
                    }
                    if sy > clip_max_y {
                        let pixels = (sy - clip_max_y) / 16;
                        code += pixels * (w + 1);
                        sy += pixels * yinc;
                        yy -= pixels;
                    }
                }
                if yy < 0 {
                    break;
                }

                let mut x = sx;
                let mut xx = xx_base;
                let mut codecol = code;
                while xx >= 0 {
                    if xinc > 0 {
                        if x > clip_max_x {
                            x -= xpos_max;
                        }
                        if x < clip_min_x - 0x0F {
                            let pixels = ((clip_min_x - 0x0F) - x) / 16;
                            codecol += pixels;
                            x += pixels * xinc;
                            xx -= pixels;
                        }
                    } else if xinc < 0 {
                        if x < clip_min_x - 0x0F {
                            x += xpos_max;
                        }
                        if x > clip_max_x {
                            let pixels = (x - clip_max_x) / 16;
                            codecol += pixels;
                            x += pixels * xinc;
                            xx -= pixels;
                        }
                    }
                    if xx < 0 {
                        break;
                    }
                    queue.push(QueuedSprite {
                        code: (codecol & 0xFFFF) as usize,
                        pal_base,
                        flipx: flipx_global,
                        flipy: flipy_global,
                        x,
                        y: sy,
                    });
                    codecol += 1;
                    x += xinc;
                    xx -= 1;
                }
                code += w + 1;
                sy += yinc;
                yy -= 1;
            }
        }
        offs += 8;
    }

    // Draw queued sprites in forward order (matching MAME nmk16spr.cpp transpen order)
    // so later spriteram entries appear on top of earlier entries.
    let fb_w = cfg.vis_width as usize;
    let fb_h = cfg.vis_height as usize;
    let pal_len = palette_rgba.len();
    for sp in &queue {
        let base_fx = sp.x - cfg.vis_min_x;
        let base_fy = sp.y - cfg.vis_min_y;
        if base_fx >= cfg.vis_width
            || base_fy >= cfg.vis_height
            || base_fx + 16 <= 0
            || base_fy + 16 <= 0
        {
            continue;
        }
        let y_start = (-base_fy).max(0) as usize;
        let y_end = (cfg.vis_height - base_fy).min(16) as usize;
        let x_start = (-base_fx).max(0) as usize;
        let x_end = (cfg.vis_width - base_fx).min(16) as usize;

        for dy in y_start..y_end {
            let py = if sp.flipy { 15 - dy } else { dy };
            let fb_y = (base_fy as usize).wrapping_add(dy);
            if fb_y >= fb_h {
                continue;
            }
            let row_off = fb_y * fb_w;
            for dx in x_start..x_end {
                let px = if sp.flipx { 15 - dx } else { dx };
                let pen = if cfg.lsb_nibbles {
                    tile_16x16_4bpp_lsb(sprite_rom, sp.code, px, py)
                } else {
                    tile_16x16_4bpp_msb(sprite_rom, sp.code, px, py)
                };
                if pen == 15 {
                    continue;
                }
                let fb_x = (base_fx as usize).wrapping_add(dx);
                let p_idx = sp.pal_base + usize::from(pen);
                if p_idx < pal_len {
                    let dst = (row_off + fb_x) * 4;
                    fb[dst..dst + 4].copy_from_slice(&palette_rgba[p_idx]);
                }
            }
        }
    }
}
