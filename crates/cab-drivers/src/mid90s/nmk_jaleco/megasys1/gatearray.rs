//! Jaleco MegaSystem 1 gate array protection (`D65006`, `GS-88000`, `UNKARRAY`)
//! and per-game ROM/graphics unmangling routines.
//!
//! Derived from audited MAME `mame0289` (`src/mame/jaleco/ms1_gatearray.cpp`,
//! `ms1_gatearray.h`, and `megasys1.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

/// MegaSystem 1 System A security gate array variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GateArrayKind {
    /// No gate array protection or ROM encryption.
    #[default]
    None,
    /// NEC uPD65006 gate array (`tshingen`, `kazan`, `stdragon`, `phantasm`, `soldam`, etc.).
    D65006,
    /// Jaleco GS-88000 gate array (`astyanax`, `hachoo`, `jitsupro`, `plusalph`, `rodlanda`, etc.).
    Gs88000,
    /// Unknown custom gate array used by `rodland` (World, set 1).
    UnkArray,
}

/// Write handshake sequence and overlay return word for D65006.
const D65006_SEQ: [u16; 5] = [0x0000, 0x0055, 0x00AA, 0x00FF, 0x835D];
/// Write handshake sequence and overlay return word for GS-88000.
const GS88000_SEQ: [u16; 5] = [0x00FF, 0x0055, 0x00AA, 0x0000, 0x889E];

/// Permutes the 16 bits of `x` according to MAME `bitswap<16>` MSB-first bit positions.
#[inline]
const fn bitswap16(x: u16, pos: [u8; 16]) -> u16 {
    let mut out = 0u16;
    let mut k = 0;
    while k < 16 {
        let bit = (x >> pos[k]) & 1;
        out |= bit << (15 - k);
        k += 1;
    }
    out
}

/// Permutes the 8 bits of `x` according to MAME `bitswap<8>` MSB-first bit positions.
#[inline]
const fn bitswap8(x: u8, pos: [u8; 8]) -> u8 {
    let mut out = 0u8;
    let mut k = 0;
    while k < 8 {
        let bit = (x >> pos[k]) & 1;
        out |= bit << (7 - k);
        k += 1;
    }
    out
}

/// Decrypts the first 256 KiB of big-endian 68000 `maincpu` ROM in place according to `kind`.
pub fn decode_main_rom(kind: GateArrayKind, rom: &mut [u8]) {
    if kind == GateArrayKind::None {
        return;
    }
    let byte_len = rom.len().min(0x40000);
    let words = byte_len / 2;
    for i in 0..words {
        let x = u16::from_be_bytes([rom[i * 2], rom[i * 2 + 1]]);
        let y = match kind {
            GateArrayKind::None => x,
            GateArrayKind::D65006 => decode_d65006_word(i, x),
            GateArrayKind::Gs88000 => decode_gs88000_word(i, x),
            GateArrayKind::UnkArray => decode_unkarray_word(i, x),
        };
        let [hi, lo] = y.to_be_bytes();
        rom[i * 2] = hi;
        rom[i * 2 + 1] = lo;
    }
}

#[inline]
const fn decode_d65006_word(i: usize, x: u16) -> u16 {
    const B0: [u8; 16] =
        [0xD, 0xE, 0xF, 0x0, 0x1, 0x8, 0x9, 0xA, 0xB, 0xC, 0x5, 0x6, 0x7, 0x2, 0x3, 0x4];
    const B1: [u8; 16] =
        [0xF, 0xD, 0xB, 0x9, 0x7, 0x5, 0x3, 0x1, 0xE, 0xC, 0xA, 0x8, 0x6, 0x4, 0x2, 0x0];
    const B2: [u8; 16] =
        [0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xB, 0xA, 0x9, 0x8, 0xF, 0xE, 0xD, 0xC];
    if i < 0x04000 {
        if (i | 0x124) != i { bitswap16(x, B0) } else { bitswap16(x, B1) }
    } else if i < 0x08000 {
        bitswap16(x, B2)
    } else if i < 0x0C000 {
        if (i | 0x124) != i { bitswap16(x, B0) } else { bitswap16(x, B1) }
    } else if i < 0x10000 {
        bitswap16(x, B1)
    } else {
        bitswap16(x, B2)
    }
}

#[inline]
const fn decode_gs88000_word(i: usize, x: u16) -> u16 {
    const B0: [u8; 16] =
        [0xD, 0xE, 0xF, 0x0, 0xA, 0x9, 0x8, 0x1, 0x6, 0x5, 0xC, 0xB, 0x7, 0x2, 0x3, 0x4];
    const B1: [u8; 16] =
        [0xF, 0xD, 0xB, 0x9, 0x7, 0x5, 0x3, 0x1, 0x8, 0xA, 0xC, 0xE, 0x0, 0x2, 0x4, 0x6];
    const B2: [u8; 16] =
        [0x4, 0x5, 0x6, 0x7, 0x0, 0x1, 0x2, 0x3, 0xB, 0xA, 0x9, 0x8, 0xF, 0xE, 0xD, 0xC];
    if i < 0x04000 {
        if (i | 0x124) != i { bitswap16(x, B0) } else { bitswap16(x, B1) }
    } else if i < 0x08000 {
        bitswap16(x, B2)
    } else if i < 0x0C000 {
        if (i | 0x124) != i { bitswap16(x, B0) } else { bitswap16(x, B1) }
    } else if i < 0x10000 {
        bitswap16(x, B1)
    } else {
        bitswap16(x, B2)
    }
}

#[inline]
const fn decode_unkarray_word(i: usize, x: u16) -> u16 {
    const B0: [u8; 16] =
        [0xD, 0x0, 0xA, 0x9, 0x6, 0xE, 0xB, 0xF, 0x5, 0xC, 0x7, 0x2, 0x3, 0x8, 0x1, 0x4];
    const B1: [u8; 16] =
        [0x4, 0x5, 0x6, 0x7, 0x0, 0x1, 0x2, 0x3, 0xB, 0xA, 0x9, 0x8, 0xF, 0xE, 0xD, 0xC];
    const B2: [u8; 16] =
        [0xF, 0xD, 0xB, 0x9, 0xC, 0xE, 0x0, 0x7, 0x5, 0x3, 0x1, 0x8, 0xA, 0x2, 0x4, 0x6];
    const B3: [u8; 16] =
        [0x4, 0x5, 0x1, 0x2, 0xE, 0xD, 0x3, 0xB, 0xA, 0x9, 0x6, 0x7, 0x0, 0x8, 0xF, 0xC];
    if i < 0x04000 {
        if (i | 0x124) != i { bitswap16(x, B0) } else { bitswap16(x, B1) }
    } else if i < 0x08000 {
        if (i | 0x124) != i { bitswap16(x, B2) } else { bitswap16(x, B3) }
    } else if i < 0x0C000 {
        if (i | 0x124) != i { bitswap16(x, B0) } else { bitswap16(x, B1) }
    } else if i < 0x10000 {
        bitswap16(x, B1)
    } else {
        bitswap16(x, B3)
    }
}

/// Runtime handshake and 64-byte ROM overlay state for MegaSystem 1 gate arrays.
#[derive(Clone, Debug, Default)]
pub struct GateArray {
    kind: GateArrayKind,
    hs_active: bool,
    hs_ram: [u16; 8],
}

impl GateArray {
    /// Creates a new gate array instance for `kind`.
    #[must_use]
    pub const fn new(kind: GateArrayKind) -> Self {
        Self { kind, hs_active: false, hs_ram: [0; 8] }
    }

    /// Resets handshake overlay state on machine reset.
    pub fn reset(&mut self) {
        self.hs_active = false;
        self.hs_ram = [0; 8];
    }

    /// Returns the gate array unlock sequence if this variant supports a runtime overlay.
    #[inline]
    const fn sequence(&self) -> Option<&'static [u16; 5]> {
        match self.kind {
            GateArrayKind::D65006 => Some(&D65006_SEQ),
            GateArrayKind::Gs88000 => Some(&GS88000_SEQ),
            GateArrayKind::None | GateArrayKind::UnkArray => None,
        }
    }

    /// Checks whether the 4-word handshake prefix matches the chip's unlock sequence.
    #[inline]
    fn matches_seq(&self, seq: &[u16; 5]) -> bool {
        self.hs_ram[0] == seq[0]
            && self.hs_ram[1] == seq[1]
            && self.hs_ram[2] == seq[2]
            && self.hs_ram[3] == seq[3]
    }

    /// Reads a 16-bit word from `0x00000..=0x3FFFF`, returning the overlay word when active.
    #[inline]
    #[must_use]
    pub fn read_overlay_word(&self, byte_addr: u32) -> Option<u16> {
        if !self.hs_active {
            return None;
        }
        let seq = self.sequence()?;
        let base = (u32::from(self.hs_ram[4]) << 6) & 0x3FFC0;
        if base == (byte_addr & 0x3FFC0) { Some(seq[4]) } else { None }
    }

    /// Handles a 16-bit (or masked byte) write to `0x20000..=0x2FFFF`.
    pub fn write_word(&mut self, byte_addr: u32, data: u16, mask: u16) {
        let Some(seq) = self.sequence() else {
            return;
        };
        let word_off = ((byte_addr >> 1) & 0x07) as usize;
        self.hs_ram[word_off] = (self.hs_ram[word_off] & !mask) | (data & mask);
        self.hs_active = self.matches_seq(seq) && word_off == 4;
    }
}

impl Stateful for GateArray {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MSGA", 1, |io, _| {
            self.hs_active.state(io);
            self.hs_ram.state(io);
        });
    }
}

/// Unmangles `rodland`, `rodlanda`, `rodlandj`, and `rodlandjb` GFX ROMs (`scroll1`, `sprites`).
pub fn unmangle_rodland_gfx(rom: &mut [u8]) {
    for b in rom.iter_mut() {
        let v = *b;
        *b = (v & 0x27) | ((v & 0x80) >> 4) | ((v & 0x48) << 1) | ((v & 0x10) << 2);
    }
    let buf = rom.to_vec();
    let len = buf.len();
    for (i, dst) in rom.iter_mut().enumerate() {
        let a = (i & !0x2508)
            | ((i & 0x2000) >> 10)
            | ((i & 0x0400) << 3)
            | ((i & 0x0100) << 2)
            | ((i & 0x0008) << 5);
        *dst = buf[a % len];
    }
}

/// Unmangles `jitsupro` GFX ROMs (`scroll1`, `sprites`).
pub fn unmangle_jitsupro_gfx(rom: &mut [u8]) {
    const D_POS: [u8; 8] = [4, 3, 5, 7, 6, 2, 1, 0];
    const A_POS: [u8; 16] =
        [0xF, 0xE, 0x8, 0xC, 0xB, 0x3, 0x9, 0xD, 0x7, 0x6, 0x5, 0x4, 0xA, 0x2, 0x1, 0x0];
    for b in rom.iter_mut() {
        *b = bitswap8(*b, D_POS);
    }
    let buf = rom.to_vec();
    let len = buf.len();
    for (i, dst) in rom.iter_mut().enumerate() {
        let a = (i & !0xFFFF) | usize::from(bitswap16(i as u16, A_POS));
        *dst = buf[a % len];
    }
}

/// Unmangles `stdragona` and `stdragonb` GFX ROMs (`scroll1`, `sprites`).
pub fn unmangle_stdragona_gfx(rom: &mut [u8]) {
    const D_POS: [u8; 8] = [3, 7, 5, 6, 4, 2, 1, 0];
    const A_POS: [u8; 16] =
        [0xF, 0xE, 0x3, 0xC, 0xB, 0xD, 0x9, 0xA, 0x7, 0x6, 0x5, 0x4, 0x8, 0x2, 0x1, 0x0];
    for b in rom.iter_mut() {
        *b = bitswap8(*b, D_POS);
    }
    let buf = rom.to_vec();
    let len = buf.len();
    for (i, dst) in rom.iter_mut().enumerate() {
        let a = (i & !0xFFFF) | usize::from(bitswap16(i as u16, A_POS));
        *dst = buf[a % len];
    }
}

/// Decrypts the `load.dc` odd-byte ROM region (`0x20000..0x40000`) in `lordofkbp`.
pub fn decrypt_lordofkbp_rom(rom: &mut [u8]) {
    let end = rom.len().min(0x40000);
    let mut i = 0x20000;
    while i + 1 < end {
        if (i & 0x02) != 0 {
            rom[i + 1] = 0x51u8.wrapping_sub(rom[i + 1]);
        } else {
            rom[i + 1] = 0xC7u8.wrapping_sub(rom[i + 1]);
        }
        i += 2;
    }
}

/// Patches the `monkelf` bootleg main ROM check at `0x00744` (`NOP`).
pub fn patch_monkelf_rom(rom: &mut [u8]) {
    if rom.len() >= 0x00746 {
        rom[0x00744] = 0x4E;
        rom[0x00745] = 0x71;
    }
}
