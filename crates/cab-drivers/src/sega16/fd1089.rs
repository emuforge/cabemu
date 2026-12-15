//! Hitachi FD1089A / FD1089B encrypted Motorola 68000 decryption.
//!
//! Derived from audited MAME `mame0289` (`src/mame/sega/fd1089.cpp`, BSD-3-Clause,
//! Nicola Salmoria, Andreas Naive, and Charles MacDonald).

/// FD1089 silicon variant (A vs B decryption table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fd1089Variant {
    /// Hitachi FD1089A.
    A,
    /// Hitachi FD1089B.
    B,
}

#[derive(Clone, Copy)]
struct DecryptParams {
    xorval: u8,
    s: [u8; 8],
}

#[rustfmt::skip]
const BASETABLE_FD1089: [u8; 256] = [
    0x00,0x1C,0x76,0x6A,0x5E,0x42,0x24,0x38,0x4B,0x67,0xAD,0x81,0xE9,0xC5,0x03,0x2F,
    0x45,0x69,0xAF,0x83,0xE7,0xCB,0x01,0x2D,0x02,0x1E,0x78,0x64,0x5C,0x40,0x2A,0x36,
    0x32,0x2E,0x44,0x58,0xE4,0xF8,0x9E,0x82,0x29,0x05,0xCF,0xE3,0x93,0xBF,0x79,0x55,
    0x3F,0x13,0xD5,0xF9,0x85,0xA9,0x63,0x4F,0xB8,0xA4,0xC2,0xDE,0x6E,0x72,0x18,0x04,
    0x0C,0x10,0x7A,0x66,0xFC,0xE0,0x86,0x9A,0x47,0x6B,0xA1,0x8D,0xBB,0x97,0x51,0x7D,
    0x17,0x3B,0xFD,0xD1,0xEB,0xC7,0x0D,0x21,0xA0,0xBC,0xDA,0xC6,0x50,0x4C,0x26,0x3A,
    0x3E,0x22,0x48,0x54,0x46,0x5A,0x3C,0x20,0x25,0x09,0xC3,0xEF,0xC1,0xED,0x2B,0x07,
    0x6D,0x41,0x87,0xAB,0x89,0xA5,0x6F,0x43,0x1A,0x06,0x60,0x7C,0x62,0x7E,0x14,0x08,
    0x0A,0x16,0x70,0x6C,0xDC,0xC0,0xAA,0xB6,0x4D,0x61,0xA7,0x8B,0xF7,0xDB,0x11,0x3D,
    0x5B,0x77,0xBD,0x91,0xE1,0xCD,0x0B,0x27,0x80,0x9C,0xF6,0xEA,0x56,0x4A,0x2C,0x30,
    0xB0,0xAC,0xCA,0xD6,0xEE,0xF2,0x98,0x84,0x37,0x1B,0xDD,0xF1,0x95,0xB9,0x73,0x5F,
    0x39,0x15,0xDF,0xF3,0x9B,0xB7,0x71,0x5D,0xB2,0xAE,0xC4,0xD8,0xEC,0xF0,0x96,0x8A,
    0xA8,0xB4,0xD2,0xCE,0xD0,0xCC,0xA6,0xBA,0x1F,0x33,0xF5,0xD9,0xFB,0xD7,0x1D,0x31,
    0x57,0x7B,0xB1,0x9D,0xB3,0x9F,0x59,0x75,0x8C,0x90,0xFA,0xE6,0xF4,0xE8,0x8E,0x92,
    0x12,0x0E,0x68,0x74,0xE2,0xFE,0x94,0x88,0x65,0x49,0x8F,0xA3,0x99,0xB5,0x7F,0x53,
    0x35,0x19,0xD3,0xFF,0xC9,0xE5,0x23,0x0F,0xBE,0xA2,0xC8,0xD4,0x4E,0x52,0x34,0x28,
];

const ADDR_PARAMS: [DecryptParams; 16] = [
    DecryptParams { xorval: 0x23, s: [6, 4, 5, 7, 3, 0, 1, 2] },
    DecryptParams { xorval: 0x92, s: [2, 5, 3, 6, 7, 1, 0, 4] },
    DecryptParams { xorval: 0xB8, s: [6, 7, 4, 2, 0, 5, 1, 3] },
    DecryptParams { xorval: 0x74, s: [5, 3, 7, 1, 4, 6, 0, 2] },
    DecryptParams { xorval: 0xCF, s: [7, 4, 1, 0, 6, 2, 3, 5] },
    DecryptParams { xorval: 0xC4, s: [3, 1, 6, 4, 5, 0, 2, 7] },
    DecryptParams { xorval: 0x51, s: [5, 7, 2, 4, 3, 1, 6, 0] },
    DecryptParams { xorval: 0x14, s: [7, 2, 0, 6, 1, 3, 4, 5] },
    DecryptParams { xorval: 0x7F, s: [3, 5, 6, 0, 2, 1, 7, 4] },
    DecryptParams { xorval: 0x03, s: [2, 3, 4, 0, 6, 7, 5, 1] },
    DecryptParams { xorval: 0x96, s: [3, 1, 7, 5, 2, 4, 6, 0] },
    DecryptParams { xorval: 0x30, s: [7, 6, 2, 3, 0, 4, 5, 1] },
    DecryptParams { xorval: 0xE2, s: [1, 0, 3, 7, 4, 5, 2, 6] },
    DecryptParams { xorval: 0x72, s: [1, 6, 0, 5, 7, 2, 4, 3] },
    DecryptParams { xorval: 0xF5, s: [0, 4, 1, 2, 6, 5, 7, 3] },
    DecryptParams { xorval: 0x5B, s: [0, 7, 5, 3, 1, 4, 2, 6] },
];

const DATA_PARAMS_A: [DecryptParams; 16] = [
    DecryptParams { xorval: 0x55, s: [6, 5, 1, 0, 7, 4, 2, 3] },
    DecryptParams { xorval: 0x94, s: [7, 6, 4, 2, 0, 5, 1, 3] },
    DecryptParams { xorval: 0x8D, s: [1, 4, 2, 3, 0, 6, 7, 5] },
    DecryptParams { xorval: 0x9A, s: [4, 3, 5, 6, 0, 2, 1, 7] },
    DecryptParams { xorval: 0x72, s: [4, 3, 7, 0, 5, 6, 1, 2] },
    DecryptParams { xorval: 0xFF, s: [1, 7, 2, 3, 6, 4, 5, 0] },
    DecryptParams { xorval: 0x06, s: [6, 5, 3, 2, 4, 1, 0, 7] },
    DecryptParams { xorval: 0xC5, s: [3, 5, 1, 4, 2, 7, 0, 6] },
    DecryptParams { xorval: 0xEC, s: [4, 7, 5, 1, 6, 0, 2, 3] },
    DecryptParams { xorval: 0x89, s: [3, 5, 0, 6, 1, 2, 7, 4] },
    DecryptParams { xorval: 0x5C, s: [1, 3, 0, 7, 5, 2, 4, 6] },
    DecryptParams { xorval: 0x3F, s: [7, 3, 0, 2, 4, 6, 1, 5] },
    DecryptParams { xorval: 0x57, s: [6, 4, 7, 2, 1, 5, 3, 0] },
    DecryptParams { xorval: 0xF7, s: [6, 3, 7, 0, 5, 4, 2, 1] },
    DecryptParams { xorval: 0x3A, s: [6, 1, 3, 2, 7, 4, 5, 0] },
    DecryptParams { xorval: 0xAC, s: [1, 6, 3, 5, 0, 7, 4, 2] },
];

#[inline]
const fn bitswap8(v: u8, s: [u8; 8]) -> u8 {
    (((v >> s[0]) & 1) << 7)
        | (((v >> s[1]) & 1) << 6)
        | (((v >> s[2]) & 1) << 5)
        | (((v >> s[3]) & 1) << 4)
        | (((v >> s[4]) & 1) << 3)
        | (((v >> s[5]) & 1) << 2)
        | (((v >> s[6]) & 1) << 1)
        | ((v >> s[7]) & 1)
}

#[inline]
const fn bit(v: u8, n: u8) -> u8 {
    (v >> n) & 1
}

fn rearrange_key(mut table: u8, opcode: bool) -> u8 {
    if !opcode {
        table ^= (1 << 4) | (1 << 5);
        if bit(!table, 3) != 0 {
            table ^= 1 << 1;
        }
        table = bitswap8(table, [1, 0, 6, 4, 3, 5, 2, 7]);
        if bit(table, 6) != 0 {
            table = bitswap8(table, [7, 6, 2, 4, 5, 3, 1, 0]);
        }
    } else {
        table ^= (1 << 2) | (1 << 3) | (1 << 4);
        if bit(!table, 3) != 0 {
            table ^= 1 << 5;
        }
        if bit(table, 7) != 0 {
            table ^= 1 << 6;
        }
        table = bitswap8(table, [5, 7, 6, 4, 2, 3, 1, 0]);
        if bit(table, 6) != 0 {
            table = bitswap8(table, [7, 6, 5, 3, 2, 4, 1, 0]);
        }
    }

    if bit(table, 6) != 0 {
        if bit(table, 5) != 0 {
            table ^= 1 << 4;
        }
    } else if bit(!table, 4) != 0 {
        table ^= 1 << 5;
    }

    table
}

fn decode_a(mut val: u8, key: u8, opcode: bool) -> u8 {
    if key == 0 {
        return val;
    }
    let table = rearrange_key(key, opcode);
    let p = ADDR_PARAMS[(table >> 4) as usize];
    val = bitswap8(val, p.s) ^ p.xorval;

    if bit(table, 3) != 0 {
        val ^= 0x01;
    }
    if bit(table, 0) != 0 {
        val ^= 0xB1;
    }
    if opcode {
        val ^= 0x34;
    } else if bit(table, 6) != 0 {
        val ^= 0x01;
    }

    val = BASETABLE_FD1089[val as usize];

    let mut family = table & 0x07;
    if !opcode {
        if (bit(!table, 6) & bit(table, 2)) != 0 {
            family ^= 8;
        }
        if bit(table, 4) != 0 {
            family ^= 8;
        }
    } else {
        if (bit(table, 6) & bit(table, 2)) != 0 {
            family ^= 8;
        }
        if bit(table, 5) != 0 {
            family ^= 8;
        }
    }

    if bit(table, 0) != 0 {
        if bit(val, 0) != 0 {
            val ^= 0xC0;
        }
        if (bit(!val, 6) ^ bit(val, 4)) != 0 {
            val = bitswap8(val, [7, 6, 5, 4, 1, 0, 2, 3]);
        }
    } else if (bit(!val, 6) ^ bit(val, 4)) != 0 {
        val = bitswap8(val, [7, 6, 5, 4, 0, 1, 3, 2]);
    }
    if bit(!val, 6) != 0 {
        val = bitswap8(val, [7, 6, 5, 4, 2, 3, 0, 1]);
    }

    let q = DATA_PARAMS_A[family as usize];
    val ^= q.xorval;
    bitswap8(val, q.s)
}

fn decode_b(mut val: u8, key: u8, opcode: bool) -> u8 {
    if key == 0 {
        return val;
    }
    let table = rearrange_key(key, opcode);
    let p = ADDR_PARAMS[(table >> 4) as usize];
    val = bitswap8(val, p.s) ^ p.xorval;

    if bit(table, 3) != 0 {
        val ^= 0x01;
    }
    if bit(table, 0) != 0 {
        val ^= 0xB1;
    }
    if opcode {
        val ^= 0x34;
    } else if bit(table, 6) != 0 {
        val ^= 0x01;
    }

    val = BASETABLE_FD1089[val as usize];

    let mut xorval = 0u8;
    if !opcode {
        if (bit(!table, 6) & bit(table, 2)) != 0 {
            xorval ^= 0x01;
        }
        if bit(table, 4) != 0 {
            xorval ^= 0x01;
        }
    } else {
        if (bit(table, 6) & bit(table, 2)) != 0 {
            xorval ^= 0x01;
        }
        if bit(table, 5) != 0 {
            xorval ^= 0x01;
        }
    }
    val ^= xorval;

    if bit(table, 2) != 0 {
        val = bitswap8(val, [7, 6, 5, 4, 1, 0, 3, 2]);
        if (bit(table, 0) ^ bit(table, 1)) != 0 {
            val = bitswap8(val, [7, 6, 5, 4, 0, 1, 3, 2]);
        }
    } else {
        val = bitswap8(val, [7, 6, 5, 4, 3, 2, 0, 1]);
        if (bit(table, 0) ^ bit(table, 1)) != 0 {
            val = bitswap8(val, [7, 6, 5, 4, 1, 0, 2, 3]);
        }
    }

    val
}

/// Decrypts a single 16-bit big-endian word at 24-bit byte address `addr`.
#[must_use]
pub fn decrypt_word(variant: Fd1089Variant, addr: u32, val: u16, key: &[u8], opcode: bool) -> u16 {
    let tbl_num = (((addr & 0x00_0002) >> 1)
        | ((addr & 0x00_0008) >> 2)
        | ((addr & 0x00_0020) >> 3)
        | ((addr & 0x00_0200) >> 6)
        | ((addr & 0xFF_0000) >> 12)) as usize;
    let key_idx = tbl_num + if opcode { 0 } else { 0x1000 };
    let key_byte = key.get(key_idx).copied().unwrap_or(0);
    if key_byte == 0 {
        return val;
    }

    let src = (((val & 0x0008) >> 3) | ((val & 0x0040) >> 5) | ((val & 0xFC00) >> 8)) as u8;
    let dec = match variant {
        Fd1089Variant::A => decode_a(src, key_byte, opcode),
        Fd1089Variant::B => decode_b(src, key_byte, opcode),
    };
    let dec16 = u16::from(dec);
    let out = ((dec16 & 0x01) << 3) | ((dec16 & 0x02) << 5) | ((dec16 & 0xFC) << 8);
    (val & !0xFC48) | out
}

/// Decrypts an entire big-endian 68000 ROM buffer mapped at `base_addr` into
/// separate `(opcodes, data)` byte vectors.
#[must_use]
pub fn decrypt_region(
    variant: Fd1089Variant,
    base_addr: u32,
    raw_rom: &[u8],
    key: &[u8],
) -> (Vec<u8>, Vec<u8>) {
    let len = raw_rom.len() & !1;
    let mut opcodes = vec![0u8; raw_rom.len()];
    let mut data = vec![0u8; raw_rom.len()];
    for off in (0..len).step_by(2) {
        let word = u16::from_be_bytes([raw_rom[off], raw_rom[off + 1]]);
        let addr = base_addr.wrapping_add(off as u32);
        let op = decrypt_word(variant, addr, word, key, true);
        let dt = decrypt_word(variant, addr, word, key, false);
        opcodes[off..off + 2].copy_from_slice(&op.to_be_bytes());
        data[off..off + 2].copy_from_slice(&dt.to_be_bytes());
    }
    (opcodes, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_key_is_identity() {
        let key = vec![0u8; 0x2000];
        assert_eq!(decrypt_word(Fd1089Variant::A, 0x0400, 0x4E75, &key, true), 0x4E75);
        assert_eq!(decrypt_word(Fd1089Variant::B, 0x0400, 0x4E75, &key, false), 0x4E75);
    }

    #[test]
    fn non_encrypted_bits_preserved() {
        let key = vec![0x5A; 0x2000];
        let raw = 0x1234u16;
        let a = decrypt_word(Fd1089Variant::A, 0x0102, raw, &key, true);
        let b = decrypt_word(Fd1089Variant::B, 0x0102, raw, &key, true);
        assert_eq!(a & !0xFC48, raw & !0xFC48);
        assert_eq!(b & !0xFC48, raw & !0xFC48);
    }
}
