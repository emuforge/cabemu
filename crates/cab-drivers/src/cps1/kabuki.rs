//! Capcom Kabuki custom encrypted Z80 module decryption.
//!
//! Ported from audited MAME `mame0289` (`src/mame/capcom/kabuki.cpp`, BSD-3-Clause,
//! copyright Nicola Salmoria).
//!
//! The Kabuki module decrypts the lower 32 KiB (`0x0000..=0x7FFF`) of the QSound
//! Z80 program ROM using separate address-dependent bit-swap and XOR schedules
//! for M1 opcode fetches (`opcodes`) versus operand/data reads (`data`).

use crate::cps1::config::KabukiKey;

/// Decrypted 32 KiB opcode and data views for a Kabuki-encrypted CPS-1 Z80 ROM.
#[derive(Clone, Debug)]
pub struct KabukiTables {
    /// Decrypted bytes returned on Z80 M1 opcode fetch cycles (`0x0000..=0x7FFF`).
    pub opcodes: Vec<u8>,
    /// Decrypted bytes returned on Z80 memory data/operand reads (`0x0000..=0x7FFF`).
    pub data: Vec<u8>,
}

#[inline]
fn bitswap1(mut src: u8, key: u16, select: u8) -> u8 {
    if (select & (1 << (key & 7))) != 0 {
        src = (src & 0xFC) | ((src & 0x01) << 1) | ((src & 0x02) >> 1);
    }
    if (select & (1 << ((key >> 4) & 7))) != 0 {
        src = (src & 0xF3) | ((src & 0x04) << 1) | ((src & 0x08) >> 1);
    }
    if (select & (1 << ((key >> 8) & 7))) != 0 {
        src = (src & 0xCF) | ((src & 0x10) << 1) | ((src & 0x20) >> 1);
    }
    if (select & (1 << ((key >> 12) & 7))) != 0 {
        src = (src & 0x3F) | ((src & 0x40) << 1) | ((src & 0x80) >> 1);
    }
    src
}

#[inline]
fn bitswap2(mut src: u8, key: u16, select: u8) -> u8 {
    if (select & (1 << ((key >> 12) & 7))) != 0 {
        src = (src & 0xFC) | ((src & 0x01) << 1) | ((src & 0x02) >> 1);
    }
    if (select & (1 << ((key >> 8) & 7))) != 0 {
        src = (src & 0xF3) | ((src & 0x04) << 1) | ((src & 0x08) >> 1);
    }
    if (select & (1 << ((key >> 4) & 7))) != 0 {
        src = (src & 0xCF) | ((src & 0x10) << 1) | ((src & 0x20) >> 1);
    }
    if (select & (1 << (key & 7))) != 0 {
        src = (src & 0x3F) | ((src & 0x40) << 1) | ((src & 0x80) >> 1);
    }
    src
}

#[inline]
fn bytedecode(src: u8, swap_key1: u32, swap_key2: u32, xor_key: u8, select: u16) -> u8 {
    let sel_lo = (select & 0xFF) as u8;
    let sel_hi = (select >> 8) as u8;
    let mut v = bitswap1(src, (swap_key1 & 0xFFFF) as u16, sel_lo);
    v = v.rotate_left(1);
    v = bitswap2(v, (swap_key1 >> 16) as u16, sel_lo);
    v ^= xor_key;
    v = v.rotate_left(1);
    v = bitswap2(v, (swap_key2 & 0xFFFF) as u16, sel_hi);
    v = v.rotate_left(1);
    bitswap1(v, (swap_key2 >> 16) as u16, sel_hi)
}

/// Returns the `(swap_key1, swap_key2, addr_key, xor_key)` tuple for a CPS-1 Kabuki game.
#[must_use]
pub const fn key_params(key: KabukiKey) -> Option<(u32, u32, u16, u8)> {
    match key {
        KabukiKey::None => None,
        KabukiKey::Wof => Some((0x0123_4567, 0x5416_3072, 0x5151, 0x51)),
        KabukiKey::Dino => Some((0x7654_3210, 0x2460_1357, 0x4343, 0x43)),
        KabukiKey::Punisher => Some((0x6745_2103, 0x7531_6024, 0x2222, 0x22)),
        KabukiKey::Slammast => Some((0x5432_1076, 0x6543_2107, 0x3131, 0x19)),
    }
}

/// Decrypts the lower 32 KiB of a CPS-1 QSound Z80 ROM into separate opcode and data tables.
///
/// Returns `None` when `key == KabukiKey::None`.
#[must_use]
pub fn decode_cps1(raw: &[u8], key: KabukiKey) -> Option<KabukiTables> {
    let (swap_key1, swap_key2, addr_key, xor_key) = key_params(key)?;
    let len = raw.len().min(0x8000);
    let mut opcodes = vec![0u8; 0x8000];
    let mut data = vec![0u8; 0x8000];
    for (a, &byte) in raw.iter().take(len).enumerate() {
        let addr = a as u16;
        let sel_op = addr.wrapping_add(addr_key);
        opcodes[a] = bytedecode(byte, swap_key1, swap_key2, xor_key, sel_op);

        let sel_data = (addr ^ 0x1FC0).wrapping_add(addr_key).wrapping_add(1);
        data[a] = bytedecode(byte, swap_key1, swap_key2, xor_key, sel_data);
    }
    Some(KabukiTables { opcodes, data })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kabuki_decryption_is_deterministic_and_separates_opcode_from_data() {
        let raw = vec![0x00u8; 0x8000];
        let tables = decode_cps1(&raw, KabukiKey::Wof).expect("wof key must decode");
        assert_eq!(tables.opcodes.len(), 0x8000);
        assert_eq!(tables.data.len(), 0x8000);
        // Decoding all-zeros produces bytes with popcount equal to popcount(xor_key = 0x51 = 3 bits).
        for &b in &tables.opcodes[..64] {
            assert_eq!(b.count_ones(), 0x51u8.count_ones());
        }
        for &b in &tables.data[..64] {
            assert_eq!(b.count_ones(), 0x51u8.count_ones());
        }
        // Opcode and data spaces differ for non-trivial input bytes.
        let pattern: Vec<u8> = (0..0x100).map(|i| i as u8).collect();
        let t = decode_cps1(&pattern, KabukiKey::Dino).expect("dino key must decode");
        assert_ne!(t.opcodes[..0x100], t.data[..0x100]);
        assert!(decode_cps1(&pattern, KabukiKey::None).is_none());
    }
}
