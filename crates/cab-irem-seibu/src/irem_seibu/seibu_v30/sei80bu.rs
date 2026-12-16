//! SEI80BU Z80 sound ROM decryption and Raiden V30 program ROM decryption.
//!
//! Reference: MAME `seibu/sei80bu.cpp` and `seibu/raiden.cpp` (BSD-3-Clause).

/// Swaps bits of an 8-bit value according to `[b7, b6, b5, b4, b3, b2, b1, b0]`.
#[inline]
#[must_use]
#[allow(clippy::too_many_arguments)]
const fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

/// Swaps bits of a 16-bit value according to `order` (MSB first).
#[inline]
#[must_use]
const fn bitswap16(v: u16, order: [u8; 16]) -> u16 {
    let mut out = 0u16;
    let mut i = 0;
    while i < 16 {
        out |= ((v >> order[i]) & 1) << (15 - i);
        i += 1;
    }
    out
}

/// Returns whether bit `n` of `a` is set.
#[inline]
#[must_use]
const fn bit16(a: u16, n: u32) -> bool {
    ((a >> n) & 1) != 0
}

/// Decrypts a Z80 data read from an SEI80BU encrypted ROM at address `offset`.
#[inline]
#[must_use]
pub const fn sei80bu_decrypt_data(offset: u16, mut src: u8) -> u8 {
    let a = offset;

    if bit16(a, 9) && bit16(a, 8) {
        src ^= 0x80;
    }
    if bit16(a, 11) && bit16(a, 4) && bit16(a, 1) {
        src ^= 0x40;
    }
    if bit16(a, 11) && !bit16(a, 8) && bit16(a, 1) {
        src ^= 0x04;
    }
    if bit16(a, 13) && !bit16(a, 6) && bit16(a, 4) {
        src ^= 0x02;
    }
    if !bit16(a, 11) && bit16(a, 9) && bit16(a, 2) {
        src ^= 0x01;
    }

    if bit16(a, 13) && bit16(a, 4) {
        src = bitswap8(src, 7, 6, 5, 4, 3, 2, 0, 1);
    }
    if bit16(a, 8) && bit16(a, 4) {
        src = bitswap8(src, 7, 6, 5, 4, 2, 3, 1, 0);
    }

    src
}

/// Decrypts a Z80 M1 opcode fetch from an SEI80BU encrypted ROM at address `offset`.
#[inline]
#[must_use]
pub const fn sei80bu_decrypt_opcode(offset: u16, mut src: u8) -> u8 {
    let a = offset;

    if bit16(a, 9) && bit16(a, 8) {
        src ^= 0x80;
    }
    if bit16(a, 11) && bit16(a, 4) && bit16(a, 1) {
        src ^= 0x40;
    }
    if !bit16(a, 13) && bit16(a, 12) {
        src ^= 0x20;
    }
    if !bit16(a, 6) && bit16(a, 1) {
        src ^= 0x10;
    }
    if !bit16(a, 12) && bit16(a, 2) {
        src ^= 0x08;
    }
    if bit16(a, 11) && !bit16(a, 8) && bit16(a, 1) {
        src ^= 0x04;
    }
    if bit16(a, 13) && !bit16(a, 6) && bit16(a, 4) {
        src ^= 0x02;
    }
    if !bit16(a, 11) && bit16(a, 9) && bit16(a, 2) {
        src ^= 0x01;
    }

    if bit16(a, 13) && bit16(a, 4) {
        src = bitswap8(src, 7, 6, 5, 4, 3, 2, 0, 1);
    }
    if bit16(a, 8) && bit16(a, 4) {
        src = bitswap8(src, 7, 6, 5, 4, 2, 3, 1, 0);
    }
    if bit16(a, 12) && bit16(a, 9) {
        src = bitswap8(src, 7, 6, 4, 5, 3, 2, 1, 0);
    }
    if bit16(a, 11) && !bit16(a, 6) {
        src = bitswap8(src, 6, 7, 5, 4, 3, 2, 1, 0);
    }

    src
}

/// Decrypts the upper 256 KiB of the Raiden main V30 ROM (`0x20000..0x60000`) in place.
pub fn decrypt_raiden_main_v30(rom: &mut [u8]) {
    const XOR_TABLE: [u16; 16] = [
        0x200E, 0x0006, 0x000A, 0x0002, 0x240E, 0x000E, 0x04C2, 0x00C2, 0x008C, 0x0004, 0x0088,
        0x0000, 0x048C, 0x000C, 0x04C0, 0x00C0,
    ];
    const ORDER: [u8; 16] = [15, 14, 10, 12, 11, 13, 9, 8, 3, 2, 5, 4, 7, 1, 6, 0];

    let start = 0x20000;
    let words = 0x20000;
    if rom.len() < start + words * 2 {
        return;
    }
    for i in 0..words {
        let off = start + i * 2;
        let mut data = u16::from_le_bytes([rom[off], rom[off + 1]]);
        data ^= XOR_TABLE[i & 0x0F];
        data = bitswap16(data, ORDER);
        let [lo, hi] = data.to_le_bytes();
        rom[off] = lo;
        rom[off + 1] = hi;
    }
}

/// Decrypts the 256 KiB Raiden sub V30 ROM (`0x00000..0x40000`) in place.
pub fn decrypt_raiden_sub_v30(rom: &mut [u8]) {
    const XOR_TABLE: [u16; 8] = [0x0080, 0x0080, 0x0244, 0x0288, 0x0288, 0x0288, 0x1041, 0x1009];
    const ORDER: [u8; 16] = [15, 14, 13, 9, 11, 10, 12, 8, 2, 0, 5, 4, 7, 3, 1, 6];

    let words = 0x20000;
    if rom.len() < words * 2 {
        return;
    }
    for i in 0..words {
        let off = i * 2;
        let mut data = u16::from_le_bytes([rom[off], rom[off + 1]]);
        data ^= XOR_TABLE[i & 0x07];
        data = bitswap16(data, ORDER);
        let [lo, hi] = data.to_le_bytes();
        rom[off] = lo;
        rom[off + 1] = hi;
    }
}
