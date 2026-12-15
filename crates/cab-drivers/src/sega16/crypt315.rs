//! Sega Z80 encryption chips (MC-8123, 315-50xx/51xx, 315-5177, 317-000x) and
//! Sega 16-bit custom support ASICs (315-5195 memory mapper, 315-5296 I/O,
//! 315-5248 multiplier, 315-5249 divider, 315-5250 compare/timer).
//!
//! Derived from audited MAME `mame0289` (`src/devices/cpu/z80/mc8123.cpp`,
//! `src/devices/machine/segacrpt_device.cpp`, `segacrp2_device.cpp`,
//! `src/mame/sega/315_5195.cpp`, `315_5296.cpp`, `segaic16_m.cpp`, BSD-3-Clause).

use forge_state::{StateIo, Stateful};

use crate::sega16::crypt315_tables::{SEGACRP2_TABLES, SEGACRPT_TABLES};

#[inline]
const fn bit(v: u8, n: u8) -> u8 {
    (v >> n) & 1
}

#[inline]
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

// ---------------------------------------------------------------------------
// NEC MC-8123 Z80 encryption
// ---------------------------------------------------------------------------

fn mc8123_type0(mut val: u8, param: u8, swap: u8) -> u8 {
    val = match swap {
        0 => bitswap8(val, 7, 5, 3, 1, 2, 0, 6, 4),
        1 => bitswap8(val, 5, 3, 7, 2, 1, 0, 4, 6),
        2 => bitswap8(val, 0, 3, 4, 6, 7, 1, 5, 2),
        _ => bitswap8(val, 0, 7, 3, 2, 6, 4, 1, 5),
    };
    if bit(param, 3) != 0 && bit(val, 7) != 0 {
        val ^= (1 << 5) | (1 << 3) | (1 << 0);
    }
    if bit(param, 2) != 0 && bit(val, 6) != 0 {
        val ^= (1 << 7) | (1 << 2) | (1 << 1);
    }
    if bit(val, 6) != 0 {
        val ^= 1 << 7;
    }
    if bit(param, 1) != 0 && bit(val, 7) != 0 {
        val ^= 1 << 6;
    }
    if bit(val, 2) != 0 {
        val ^= (1 << 5) | (1 << 0);
    }
    val ^= (1 << 4) | (1 << 3) | (1 << 1);
    if bit(param, 2) != 0 {
        val ^= (1 << 5) | (1 << 2) | (1 << 0);
    }
    if bit(param, 1) != 0 {
        val ^= (1 << 7) | (1 << 6);
    }
    if bit(param, 0) != 0 {
        val ^= (1 << 5) | (1 << 0);
        val = bitswap8(val, 7, 6, 5, 1, 4, 3, 2, 0);
    }
    val
}

fn mc8123_type1a(mut val: u8, param: u8, swap: u8) -> u8 {
    val = match swap {
        0 => bitswap8(val, 4, 2, 6, 5, 3, 7, 1, 0),
        1 => bitswap8(val, 6, 0, 5, 4, 3, 2, 1, 7),
        2 => bitswap8(val, 2, 3, 6, 1, 4, 0, 7, 5),
        _ => bitswap8(val, 6, 5, 1, 3, 2, 7, 0, 4),
    };
    if bit(param, 2) != 0 {
        val = bitswap8(val, 7, 6, 1, 5, 3, 2, 4, 0);
    }
    if bit(val, 1) != 0 {
        val ^= 1 << 0;
    }
    if bit(val, 6) != 0 {
        val ^= 1 << 3;
    }
    if bit(val, 7) != 0 {
        val ^= (1 << 6) | (1 << 3);
    }
    if bit(val, 2) != 0 {
        val ^= (1 << 6) | (1 << 3) | (1 << 1);
    }
    if bit(val, 4) != 0 {
        val ^= (1 << 7) | (1 << 6) | (1 << 2);
    }
    if (bit(val, 7) ^ bit(val, 2)) != 0 {
        val ^= 1 << 4;
    }
    val ^= (1 << 6) | (1 << 3) | (1 << 1) | (1 << 0);
    if bit(param, 3) != 0 {
        val ^= (1 << 7) | (1 << 2);
    }
    if bit(param, 1) != 0 {
        val ^= (1 << 6) | (1 << 3);
    }
    if bit(param, 0) != 0 {
        val = bitswap8(val, 7, 6, 1, 4, 3, 2, 5, 0);
    }
    val
}

fn mc8123_type1b(mut val: u8, param: u8, swap: u8) -> u8 {
    val = match swap {
        0 => bitswap8(val, 1, 0, 3, 2, 5, 6, 4, 7),
        1 => bitswap8(val, 2, 0, 5, 1, 7, 4, 6, 3),
        2 => bitswap8(val, 6, 4, 7, 2, 0, 5, 1, 3),
        _ => bitswap8(val, 7, 1, 3, 6, 0, 2, 5, 4),
    };
    if bit(val, 2) != 0 && bit(val, 0) != 0 {
        val ^= (1 << 7) | (1 << 4);
    }
    if bit(val, 7) != 0 {
        val ^= 1 << 2;
    }
    if bit(val, 5) != 0 {
        val ^= (1 << 7) | (1 << 2);
    }
    if bit(val, 1) != 0 {
        val ^= 1 << 5;
    }
    if bit(val, 6) != 0 {
        val ^= 1 << 1;
    }
    if bit(val, 4) != 0 {
        val ^= (1 << 6) | (1 << 5);
    }
    if bit(val, 0) != 0 {
        val ^= (1 << 6) | (1 << 2) | (1 << 1);
    }
    if bit(val, 3) != 0 {
        val ^= (1 << 7) | (1 << 6) | (1 << 2) | (1 << 1) | (1 << 0);
    }
    val ^= (1 << 6) | (1 << 4) | (1 << 0);
    if bit(param, 3) != 0 {
        val ^= (1 << 4) | (1 << 1);
    }
    if bit(param, 2) != 0 {
        val ^= (1 << 7) | (1 << 6) | (1 << 3) | (1 << 0);
    }
    if bit(param, 1) != 0 {
        val ^= (1 << 4) | (1 << 3);
    }
    if bit(param, 0) != 0 {
        val ^= (1 << 6) | (1 << 2) | (1 << 1) | (1 << 0);
    }
    val
}

fn mc8123_type2a(mut val: u8, param: u8, swap: u8) -> u8 {
    val = match swap {
        0 => bitswap8(val, 0, 1, 4, 3, 5, 6, 2, 7),
        1 => bitswap8(val, 6, 3, 0, 5, 7, 4, 1, 2),
        2 => bitswap8(val, 1, 6, 4, 5, 0, 3, 7, 2),
        _ => bitswap8(val, 4, 6, 7, 5, 2, 3, 1, 0),
    };
    if bit(val, 3) != 0 || (bit(param, 1) != 0 && bit(val, 2) != 0) {
        val = bitswap8(val, 6, 0, 7, 4, 3, 2, 1, 5);
    }
    if bit(val, 5) != 0 {
        val ^= 1 << 7;
    }
    if bit(val, 6) != 0 {
        val ^= 1 << 5;
    }
    if bit(val, 0) != 0 {
        val ^= 1 << 6;
    }
    if bit(val, 4) != 0 {
        val ^= (1 << 3) | (1 << 0);
    }
    if bit(val, 1) != 0 {
        val ^= 1 << 2;
    }
    val ^= (1 << 7) | (1 << 6) | (1 << 5) | (1 << 4) | (1 << 1);
    if bit(param, 2) != 0 {
        val ^= 0x1F;
    }
    if bit(param, 3) != 0 {
        if bit(param, 0) != 0 {
            val = bitswap8(val, 7, 6, 5, 3, 4, 1, 2, 0);
        } else {
            val = bitswap8(val, 7, 6, 5, 1, 2, 4, 3, 0);
        }
    } else if bit(param, 0) != 0 {
        val = bitswap8(val, 7, 6, 5, 2, 1, 3, 4, 0);
    }
    val
}

fn mc8123_type2b(mut val: u8, param: u8, swap: u8) -> u8 {
    val = match swap {
        0 => bitswap8(val, 1, 3, 4, 6, 5, 7, 0, 2),
        1 => bitswap8(val, 0, 1, 5, 4, 7, 3, 2, 6),
        2 => bitswap8(val, 3, 5, 4, 1, 6, 2, 0, 7),
        _ => bitswap8(val, 5, 2, 3, 0, 4, 7, 6, 1),
    };
    if bit(val, 7) != 0 && bit(val, 3) != 0 {
        val ^= (1 << 6) | (1 << 4) | (1 << 0);
    }
    if bit(val, 7) != 0 {
        val ^= 1 << 2;
    }
    if bit(val, 5) != 0 {
        val ^= (1 << 7) | (1 << 3);
    }
    if bit(val, 1) != 0 {
        val ^= 1 << 5;
    }
    if bit(val, 4) != 0 {
        val ^= (1 << 7) | (1 << 5) | (1 << 3) | (1 << 1);
    }
    if bit(val, 7) != 0 && bit(val, 5) != 0 {
        val ^= (1 << 4) | (1 << 0);
    }
    if bit(val, 5) != 0 && bit(val, 1) != 0 {
        val ^= (1 << 4) | (1 << 0);
    }
    if bit(val, 6) != 0 {
        val ^= (1 << 7) | (1 << 5);
    }
    if bit(val, 3) != 0 {
        val ^= (1 << 7) | (1 << 6) | (1 << 5) | (1 << 1);
    }
    if bit(val, 2) != 0 {
        val ^= (1 << 3) | (1 << 1);
    }
    val ^= (1 << 7) | (1 << 3) | (1 << 2) | (1 << 1);
    if bit(param, 3) != 0 {
        val ^= (1 << 6) | (1 << 3) | (1 << 1);
    }
    if bit(param, 2) != 0 {
        val ^= (1 << 7) | (1 << 6) | (1 << 5) | (1 << 3) | (1 << 2) | (1 << 1);
    }
    if bit(param, 1) != 0 {
        val ^= 1 << 7;
    }
    if bit(param, 0) != 0 {
        val ^= (1 << 5) | (1 << 2);
    }
    val
}

fn mc8123_type3a(mut val: u8, param: u8, swap: u8) -> u8 {
    val = match swap {
        0 => bitswap8(val, 5, 3, 1, 7, 0, 2, 6, 4),
        1 => bitswap8(val, 3, 1, 2, 5, 4, 7, 0, 6),
        2 => bitswap8(val, 5, 6, 1, 2, 7, 0, 4, 3),
        _ => bitswap8(val, 5, 6, 7, 0, 4, 2, 1, 3),
    };
    if bit(val, 2) != 0 {
        val ^= (1 << 7) | (1 << 5) | (1 << 4);
    }
    if bit(val, 3) != 0 {
        val ^= 1 << 0;
    }
    if bit(param, 0) != 0 {
        val = bitswap8(val, 7, 2, 5, 4, 3, 1, 0, 6);
    }
    if bit(val, 1) != 0 {
        val ^= (1 << 6) | (1 << 0);
    }
    if bit(val, 3) != 0 {
        val ^= (1 << 4) | (1 << 2) | (1 << 1);
    }
    if bit(param, 3) != 0 {
        val ^= (1 << 4) | (1 << 3);
    }
    if bit(val, 3) != 0 {
        val = bitswap8(val, 5, 6, 7, 4, 3, 2, 1, 0);
    }
    if bit(val, 5) != 0 {
        val ^= (1 << 2) | (1 << 1);
    }
    val ^= (1 << 6) | (1 << 5) | (1 << 4) | (1 << 3);
    if bit(param, 2) != 0 {
        val ^= 1 << 7;
    }
    if bit(param, 1) != 0 {
        val ^= 1 << 4;
    }
    if bit(param, 0) != 0 {
        val ^= 1 << 0;
    }
    val
}

fn mc8123_type3b(mut val: u8, param: u8, swap: u8) -> u8 {
    val = match swap {
        0 => bitswap8(val, 3, 7, 5, 4, 0, 6, 2, 1),
        1 => bitswap8(val, 7, 5, 4, 6, 1, 2, 0, 3),
        2 => bitswap8(val, 7, 4, 3, 0, 5, 1, 6, 2),
        _ => bitswap8(val, 2, 6, 4, 1, 3, 7, 0, 5),
    };
    if bit(val, 2) != 0 {
        val ^= 1 << 7;
    }
    if bit(val, 7) != 0 {
        val = bitswap8(val, 7, 6, 3, 4, 5, 2, 1, 0);
    }
    if bit(param, 3) != 0 {
        val ^= 1 << 7;
    }
    if bit(val, 4) != 0 {
        val ^= 1 << 6;
    }
    if bit(val, 1) != 0 {
        val ^= (1 << 6) | (1 << 4) | (1 << 2);
    }
    if bit(val, 7) != 0 && bit(val, 6) != 0 {
        val ^= 1 << 1;
    }
    if bit(val, 7) != 0 {
        val ^= 1 << 1;
    }
    if bit(param, 3) != 0 {
        val ^= 1 << 7;
    }
    if bit(param, 2) != 0 {
        val ^= 1 << 0;
    }
    if bit(param, 3) != 0 {
        val = bitswap8(val, 4, 6, 3, 2, 5, 0, 1, 7);
    }
    if bit(val, 4) != 0 {
        val ^= 1 << 1;
    }
    if bit(val, 5) != 0 {
        val ^= 1 << 4;
    }
    if bit(val, 7) != 0 {
        val ^= 1 << 2;
    }
    val ^= (1 << 5) | (1 << 3) | (1 << 2);
    if bit(param, 1) != 0 {
        val ^= 1 << 7;
    }
    if bit(param, 0) != 0 {
        val ^= 1 << 3;
    }
    val
}

/// Decrypts a single NEC MC-8123 Z80 byte at 16-bit address `addr`.
#[must_use]
pub fn mc8123_decrypt_byte(addr: u16, val: u8, key: &[u8], opcode: bool) -> u8 {
    let a = usize::from(addr);
    let tbl_num = (((a >> 15) & 1) << 11)
        | (((a >> 14) & 1) << 10)
        | (((a >> 13) & 1) << 9)
        | (((a >> 12) & 1) << 8)
        | (((a >> 11) & 1) << 7)
        | (((a >> 10) & 1) << 6)
        | (((a >> 8) & 1) << 5)
        | (((a >> 6) & 1) << 4)
        | (((a >> 4) & 1) << 3)
        | (((a >> 2) & 1) << 2)
        | (((a >> 1) & 1) << 1)
        | (a & 1);
    let k = key.get(tbl_num | if opcode { 0x0000 } else { 0x1000 }).copied().unwrap_or(0xFF) ^ 0xFF;
    if k == 0 {
        return val;
    }

    let mut kind = (bit(k, 0) ^ bit(k, 2))
        | ((bit(k, 0) ^ bit(k, 1) ^ bit(k, 2) ^ bit(k, 4)) << 1)
        | ((bit(k, 4) ^ bit(k, 5)) << 2);
    let swap = (bit(k, 0) ^ bit(k, 1)) | ((bit(k, 2) ^ bit(k, 3)) << 1);
    let mut param = bit(k, 0)
        | ((bit(k, 0) ^ bit(k, 2) ^ bit(k, 3)) << 1)
        | ((bit(k, 0) ^ bit(k, 1) ^ bit(k, 6)) << 2)
        | ((bit(k, 1) ^ bit(k, 6) ^ bit(k, 7)) << 3);

    if !opcode {
        param ^= 1;
        kind ^= 1;
    }

    match kind {
        0 | 1 => mc8123_type0(val, param, swap),
        2 => mc8123_type1a(val, param, swap),
        3 => mc8123_type1b(val, param, swap),
        4 => mc8123_type2a(val, param, swap),
        5 => mc8123_type2b(val, param, swap),
        6 => mc8123_type3a(val, param, swap),
        _ => mc8123_type3b(val, param, swap),
    }
}

/// Decodes a full MC-8123 Z80 ROM into `(opcodes, data)` vectors.
///
/// Mirrors MAME's `mc8123_device::decode` banking convention where offsets
/// `>= 0xC000` are mapped into the `0x8000..=0xBFFF` bank window.
#[must_use]
pub fn mc8123_decode_rom(raw: &[u8], key: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut opcodes = vec![0u8; raw.len()];
    let mut data = vec![0u8; raw.len()];
    for (i, &src) in raw.iter().enumerate() {
        let adr = if i >= 0xC000 { ((i & 0x3FFF) | 0x8000) as u16 } else { i as u16 };
        opcodes[i] = mc8123_decrypt_byte(adr, src, key, true);
        data[i] = mc8123_decrypt_byte(adr, src, key, false);
    }
    (opcodes, data)
}

// ---------------------------------------------------------------------------
// Sega 315-50xx / 315-51xx / 317-000x Z80 encryption
// ---------------------------------------------------------------------------

const CRP2_SWAPTABLE: [[u8; 4]; 24] = [
    [6, 4, 2, 0],
    [4, 6, 2, 0],
    [2, 4, 6, 0],
    [0, 4, 2, 6],
    [6, 2, 4, 0],
    [6, 0, 2, 4],
    [6, 4, 0, 2],
    [2, 6, 4, 0],
    [4, 2, 6, 0],
    [4, 6, 0, 2],
    [6, 0, 4, 2],
    [0, 6, 4, 2],
    [4, 0, 6, 2],
    [0, 4, 6, 2],
    [6, 2, 0, 4],
    [2, 6, 0, 4],
    [0, 6, 2, 4],
    [2, 0, 6, 4],
    [0, 2, 6, 4],
    [4, 2, 0, 6],
    [2, 4, 0, 6],
    [4, 0, 2, 6],
    [2, 0, 4, 6],
    [0, 2, 4, 6],
];

#[rustfmt::skip]
const SEGA_317_XOR: [u8; 131] = [
    0x04,0x54,0x44,0x14,0x15,0x15,0x51,0x41,0x41,0x14,0x10,0x50,0x15,0x55,0x54,0x05,
    0x04,0x41,0x51,0x01,0x05,0x10,0x55,0x51,0x05,0x05,0x54,0x11,0x45,0x05,0x04,0x14,
    0x10,0x55,0x01,0x41,0x51,0x05,0x55,0x04,0x45,0x41,0x55,0x14,0x45,0x10,0x04,0x45,
    0x55,0x50,0x40,0x00,0x11,0x45,0x15,0x00,0x01,0x00,0x40,0x00,0x01,0x45,0x11,0x00,
    0x45,0x00,0x44,0x54,0x40,0x04,0x05,0x15,0x15,0x10,0x15,0x04,0x01,0x05,0x50,0x11,
    0x00,0x44,0x44,0x04,0x04,0x01,0x50,0x05,0x51,0x00,0x45,0x44,0x50,0x15,0x54,0x40,
    0x41,0x45,0x40,0x10,0x14,0x15,0x40,0x51,0x50,0x50,0x45,0x00,0x10,0x15,0x05,0x51,
    0x50,0x44,0x01,0x15,0x40,0x04,0x01,0x44,0x50,0x44,0x50,0x50,0x50,0x10,0x44,0x04,
    0x40,0x04,0x10,
];

#[rustfmt::skip]
const SEGA_317_SWAP: [u8; 131] = [
     7, 7,12, 1,18,11, 8,23,21,17, 0,23,22, 0,21,15,
    13,19,21,20,20,12,13,10,20, 0,14,18, 6,18, 3, 5,
     5,20,20,13, 8, 0,20,18, 4,14, 8, 5,17, 6,22,10,
     0,21, 0, 1, 6,11,17, 9,17, 3, 9,21, 0, 4,16, 1,
    13,17,21, 5, 3, 7, 2,16,18,13, 6,19,11,23, 3,20,
     3, 2,18,10,18,23,19,23, 3,15, 0,10, 5,12, 0, 0,
    11,22, 8,14, 8, 6, 1,15, 7,11, 2,17,10,15, 8,21,
    10, 0, 2, 6, 1, 1, 3, 1,12,18,16, 5, 0,15,17,15,
    10,20, 1,
];

fn decode_crp2_slices(raw: &[u8], xor_table: &[u8], swap_table: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut opcodes = raw.to_vec();
    let mut data = raw.to_vec();
    let limit = raw.len().min(0x8000);
    for (a, &src) in raw.iter().enumerate().take(limit) {
        let row = (((a >> 14) & 1) << 5)
            | (((a >> 12) & 1) << 4)
            | (((a >> 9) & 1) << 3)
            | (((a >> 6) & 1) << 2)
            | (((a >> 3) & 1) << 1)
            | (a & 1);
        let t_op = CRP2_SWAPTABLE[swap_table[2 * row] as usize];
        opcodes[a] =
            bitswap8(src, 7, t_op[0], 5, t_op[1], 3, t_op[2], 1, t_op[3]) ^ xor_table[2 * row];
        let t_dt = CRP2_SWAPTABLE[swap_table[2 * row + 1] as usize];
        data[a] =
            bitswap8(src, 7, t_dt[0], 5, t_dt[1], 3, t_dt[2], 1, t_dt[3]) ^ xor_table[2 * row + 1];
    }
    (opcodes, data)
}

/// Decodes a Sega `315-50xx` / `315-51xx` / `317-000x` encrypted Z80 ROM into `(opcodes, data)`.
///
/// `chip` is the canonical MAME device tag (for example `"sega_315_5177"`, `"sega_315_5051"`,
/// `"sega_315_5135"`, `"sega_317_0006"`). Aliases (`315_5096` -> `315_5006`,
/// `315_5111` -> `315_5006`, `315_5133` -> `315_5048`, `315_5030` -> `315_5098`) are resolved
/// automatically.
#[must_use]
pub fn decode_sega_z80(
    chip: &str,
    raw: &[u8],
    decode_size: usize,
    bank_count: usize,
    bank_size: usize,
) -> (Vec<u8>, Vec<u8>) {
    let canonical = match chip {
        "sega_315_5096" | "sega_315_5111" => "sega_315_5006",
        "sega_315_5133" => "sega_315_5048",
        "sega_315_5030" => "sega_315_5098",
        "sega_317_5000" => "sega_315_5177",
        other => other,
    };

    // 317-0004..0007 shifted segacrp2 tables
    if let Some(shift) = match canonical {
        "sega_317_0004" => Some(0usize),
        "sega_317_0005" => Some(1),
        "sega_317_0006" => Some(2),
        "sega_317_0007" => Some(3),
        _ => None,
    } {
        return decode_crp2_slices(
            raw,
            &SEGA_317_XOR[shift..shift + 128],
            &SEGA_317_SWAP[shift..shift + 128],
        );
    }

    // Second-generation segacrp2 (315-5162, 5176, 5177, 5178, 5179, nec_315_5136)
    if let Some((_, xtbl, stbl)) = SEGACRP2_TABLES.iter().find(|(n, _, _)| *n == canonical) {
        return decode_crp2_slices(raw, xtbl, stbl);
    }

    // First-generation segacrpt (315-5006..5155)
    if let Some((_, conv)) = SEGACRPT_TABLES.iter().find(|(n, _)| *n == canonical) {
        let mut opcodes = raw.to_vec();
        let mut data = raw.to_vec();
        let total = (decode_size + bank_count * bank_size).min(raw.len());
        for a in 0..total {
            let src = raw[a];
            let adr = if a < decode_size || bank_count == 0 {
                a
            } else {
                decode_size + ((a - decode_size) % bank_size)
            };
            let row = (adr & 1)
                + (((adr >> 4) & 1) << 1)
                + (((adr >> 8) & 1) << 2)
                + (((adr >> 12) & 1) << 3);
            let mut col = usize::from(((src >> 3) & 1) + (((src >> 5) & 1) << 1));
            let mut xorval = 0u8;
            if (src & 0x80) != 0 {
                col = 3 - col;
                xorval = 0xA8;
            }
            let op_v = conv[2 * row * 4 + col];
            let dt_v = conv[(2 * row + 1) * 4 + col];
            opcodes[a] = if op_v == 0xFF { 0xEE } else { (src & !0xA8) | (op_v ^ xorval) };
            data[a] = if dt_v == 0xFF { 0xEE } else { (src & !0xA8) | (dt_v ^ xorval) };
        }
        return (opcodes, data);
    }

    (raw.to_vec(), raw.to_vec())
}

// ---------------------------------------------------------------------------
// Sega 315-5195 Memory Mapper (System 16B, System 18, OutRun, X-Board, etc.)
// ---------------------------------------------------------------------------

/// Decoded address window for one of the 8 programmable 315-5195 regions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapperRegion {
    /// Base 24-bit start address (aligned to `size_mask + 1`).
    pub base: u32,
    /// Size mask (`0x00FFFF`, `0x01FFFF`, `0x07FFFF`, or `0x1FFFFF`).
    pub size_mask: u32,
}

impl MapperRegion {
    /// Returns `true` if 24-bit `addr` falls within this mapped region.
    #[inline]
    #[must_use]
    pub const fn contains(self, addr: u32) -> bool {
        (addr & !self.size_mask) == self.base
    }

    /// Returns the offset within this region (`addr & size_mask`).
    #[inline]
    #[must_use]
    pub const fn offset(self, addr: u32) -> u32 {
        addr & self.size_mask
    }
}

/// Sega 315-5195 programmable memory mapper and MCU-to-68000 bridge.
#[derive(Clone, Debug)]
pub struct Mapper315_5195 {
    /// 32 internal 8-bit registers (`0x10..=0x1F` define the 8 memory regions).
    pub regs: [u8; 32],
    /// Decoded windows for regions `0..8`.
    pub regions: [MapperRegion; 8],
    /// Byte written by 68000/mapper reg `0x03` for the sound CPU.
    pub to_sound: u8,
    /// Pending sound-latch IRQ flag (`PBF`).
    pub to_sound_pending: bool,
    /// Byte written by sound CPU for the MCU/mapper reg `0x03`.
    pub from_sound: u8,
    /// Pending MCU interrupt flag from sound CPU.
    pub from_sound_pending: bool,
    /// True when reg `0x02 & 3 == 3` holds the 68000 in reset.
    pub cpu_reset_held: bool,
    /// Pending IRQ level (`1..=7`, or `0` = none) triggered via reg `0x04`.
    pub mcu_irq_level: u8,
}

impl Default for Mapper315_5195 {
    fn default() -> Self {
        Self::new()
    }
}

impl Mapper315_5195 {
    /// Creates a freshly reset 315-5195 memory mapper.
    #[must_use]
    pub fn new() -> Self {
        let mut m = Self {
            regs: [0; 32],
            regions: [MapperRegion::default(); 8],
            to_sound: 0,
            to_sound_pending: false,
            from_sound: 0,
            from_sound_pending: false,
            cpu_reset_held: false,
            mcu_irq_level: 0,
        };
        m.recompute_regions();
        m
    }

    /// Resets mapper registers and latches.
    pub fn reset(&mut self) {
        self.regs = [0; 32];
        self.to_sound = 0;
        self.to_sound_pending = false;
        self.from_sound = 0;
        self.from_sound_pending = false;
        self.cpu_reset_held = false;
        self.mcu_irq_level = 0;
        self.recompute_regions();
    }

    /// Explicitly configures the 16 region-mapping registers (`regs[0x10..0x20]`).
    pub fn configure_explicit(&mut self, map_data: &[u8; 16]) {
        self.regs[0x10..0x20].copy_from_slice(map_data);
        self.recompute_regions();
    }

    /// Recomputes all 8 region windows from `regs[0x10..0x20]`.
    pub fn recompute_regions(&mut self) {
        const SIZE_MASKS: [u32; 4] = [0x00_FFFF, 0x01_FFFF, 0x07_FFFF, 0x1F_FFFF];
        for i in 0..8 {
            let size_mask = SIZE_MASKS[usize::from(self.regs[0x10 + 2 * i] & 3)];
            let base = (u32::from(self.regs[0x11 + 2 * i]) << 16) & !size_mask;
            self.regions[i] = MapperRegion { base, size_mask };
        }
    }

    /// Finds the highest-priority region (`0` highest, `7` lowest) matching `addr`.
    ///
    /// Matches MAME's `update_mapping()` where regions are installed from `7` down to `0`
    /// so lower region indices override higher ones when overlapping.
    #[inline]
    #[must_use]
    pub fn lookup_region(&self, addr: u32) -> Option<(usize, u32)> {
        let a = addr & 0x00FF_FFFF;
        for (i, r) in self.regions.iter().enumerate() {
            if r.contains(a) {
                return Some((i, r.offset(a)));
            }
        }
        None
    }

    /// Reads a 315-5195 register (`offset & 0x1F`).
    pub fn read_reg(&mut self, offset: u32) -> u8 {
        match offset & 0x1F {
            0x00 => self.regs[0x00],
            0x01 => self.regs[0x01],
            0x02 => {
                if (self.regs[0x02] & 3) == 3 {
                    0x00
                } else {
                    0x0F
                }
            }
            0x03 => {
                self.from_sound_pending = false;
                self.from_sound
            }
            _ => 0xFF,
        }
    }

    /// Writes a 315-5195 register (`offset & 0x1F`).
    ///
    /// Returns `Some(cmd)` if the write requests an MCU-initiated 68000 bus access
    /// (`0x01` = write word at `addr_w`, `0x02` = read word at `addr_r`).
    pub fn write_reg(&mut self, offset: u32, data: u8) -> Option<MapperBusOp> {
        let reg = (offset & 0x1F) as usize;
        let old = self.regs[reg];
        self.regs[reg] = data;
        match reg {
            0x02 => {
                self.cpu_reset_held = (data & 3) == 3;
            }
            0x03 => {
                self.to_sound = data;
                self.to_sound_pending = true;
            }
            0x04 => {
                if (data & 7) != 7 {
                    self.mcu_irq_level = (!data) & 7;
                }
            }
            0x05 => {
                if data == 0x01 {
                    let addr = (u32::from(self.regs[0x0A]) << 17)
                        | (u32::from(self.regs[0x0B]) << 9)
                        | (u32::from(self.regs[0x0C]) << 1);
                    let val = u16::from_be_bytes([self.regs[0x00], self.regs[0x01]]);
                    return Some(MapperBusOp::WriteWord { addr: addr & 0x00FF_FFFE, val });
                } else if data == 0x02 {
                    let addr = (u32::from(self.regs[0x07]) << 17)
                        | (u32::from(self.regs[0x08]) << 9)
                        | (u32::from(self.regs[0x09]) << 1);
                    return Some(MapperBusOp::ReadWord { addr: addr & 0x00FF_FFFE });
                }
            }
            0x10..=0x1F if old != data => {
                self.recompute_regions();
            }
            _ => {}
        }
        None
    }

    /// Completes a [`MapperBusOp::ReadWord`] by latching the read 16-bit word into `regs[0..2]`.
    pub fn finish_read_word(&mut self, val: u16) {
        self.regs[0x00] = (val >> 8) as u8;
        self.regs[0x01] = val as u8;
    }

    /// Sound CPU reads the byte latched by mapper reg `0x03` and clears `PBF`.
    pub fn sound_read(&mut self) -> u8 {
        self.to_sound_pending = false;
        self.to_sound
    }

    /// Sound CPU writes a byte back to the MCU via mapper reg `0x03`.
    pub fn sound_write(&mut self, val: u8) {
        self.from_sound = val;
        self.from_sound_pending = true;
    }
}

/// Bus operation triggered by writing `0x01` or `0x02` to 315-5195 register `0x05`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapperBusOp {
    /// Write 16-bit `val` to 68000 bus address `addr`.
    WriteWord {
        /// Target 24-bit even 68000 address.
        addr: u32,
        /// 16-bit big-endian word to write.
        val: u16,
    },
    /// Read 16-bit word from 68000 bus address `addr` into `regs[0..2]`.
    ReadWord {
        /// Target 24-bit even 68000 address.
        addr: u32,
    },
}

impl Stateful for Mapper315_5195 {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
        self.to_sound.state(io);
        self.to_sound_pending.state(io);
        self.from_sound.state(io);
        self.from_sound_pending.state(io);
        self.cpu_reset_held.state(io);
        self.mcu_irq_level.state(io);
        if io.loading() {
            self.recompute_regions();
        }
    }
}

// ---------------------------------------------------------------------------
// Sega 315-5296 I/O chip (System 18, System 24, System C/C2, etc.)
// ---------------------------------------------------------------------------

/// Sega 315-5296 8-port bidirectional I/O controller with `'SEGA'` ID registers.
#[derive(Clone, Debug, Default)]
pub struct Io315_5296 {
    /// Latched output values for ports A..H (`0..8`).
    pub out_latch: [u8; 8],
    /// Control register (`0x0C` / `0x0E`).
    pub cnt: u8,
    /// Direction mask (`0x0D` / `0x0F`, bit `i` = 1 means output).
    pub dir: u8,
    /// Optional readback override mask (default `0xFF`).
    pub dir_override: u8,
}

impl Io315_5296 {
    /// Creates a reset 315-5296 (all ports configured as inputs).
    #[must_use]
    pub const fn new() -> Self {
        Self { out_latch: [0; 8], cnt: 0, dir: 0, dir_override: 0xFF }
    }

    /// Resets direction, latches, and control registers.
    pub fn reset(&mut self) {
        self.out_latch = [0; 8];
        self.cnt = 0;
        self.dir = 0;
    }

    /// Reads a register (`offset & 0x3F`), querying `read_in(port)` for input ports.
    pub fn read<F: FnMut(usize) -> u8>(&self, offset: u32, mut read_in: F) -> u8 {
        match offset & 0x3F {
            p @ 0x00..=0x07 => {
                let idx = p as usize;
                if ((self.dir & self.dir_override) & (1 << idx)) != 0 {
                    self.out_latch[idx]
                } else {
                    read_in(idx)
                }
            }
            0x08 => b'S',
            0x09 => b'E',
            0x0A => b'G',
            0x0B => b'A',
            0x0C | 0x0E => self.cnt,
            0x0D | 0x0F => self.dir,
            _ => 0xFF,
        }
    }

    /// Writes a register (`offset & 0x3F`), invoking `on_out(port, val)` for output ports.
    pub fn write<F: FnMut(usize, u8)>(&mut self, offset: u32, data: u8, mut on_out: F) {
        match offset & 0x3F {
            p @ 0x00..=0x07 => {
                let idx = p as usize;
                self.out_latch[idx] = data;
                if (self.dir & (1 << idx)) != 0 {
                    on_out(idx, data);
                }
            }
            0x0E => {
                self.cnt = data;
            }
            0x0F => {
                let changed = self.dir ^ data;
                self.dir = data;
                for (i, &latch) in self.out_latch.iter().enumerate() {
                    if (changed & (1 << i)) != 0 {
                        let v = if (data & (1 << i)) != 0 { latch } else { 0 };
                        on_out(i, v);
                    }
                }
            }
            _ => {}
        }
    }
}

impl Stateful for Io315_5296 {
    fn state(&mut self, io: &mut StateIo) {
        self.out_latch.state(io);
        self.cnt.state(io);
        self.dir.state(io);
        self.dir_override.state(io);
    }
}

// ---------------------------------------------------------------------------
// Sega 315-5248 Multiplier, 315-5249 Divider, 315-5250 Compare/Timer
// ---------------------------------------------------------------------------

/// Sega 315-5248 16x16 signed hardware multiplier.
#[derive(Clone, Debug, Default)]
pub struct Math315_5248 {
    /// Two 16-bit signed operand registers.
    pub regs: [u16; 2],
}

impl Math315_5248 {
    /// Resets both operand registers to zero.
    pub fn reset(&mut self) {
        self.regs = [0; 2];
    }

    /// Reads an operand (`0`/`1`) or the 32-bit signed product high/low word (`2`/`3`).
    #[must_use]
    pub fn read(&self, word_offset: u32) -> u16 {
        let prod = i32::from(self.regs[0] as i16) * i32::from(self.regs[1] as i16);
        match word_offset & 3 {
            0 => self.regs[0],
            1 => self.regs[1],
            2 => (prod >> 16) as u16,
            _ => prod as u16,
        }
    }

    /// Writes operand `0` or `1` using 16-bit byte-enable `mask`.
    pub fn write(&mut self, word_offset: u32, data: u16, mask: u16) {
        let idx = (word_offset & 1) as usize;
        self.regs[idx] = (self.regs[idx] & !mask) | (data & mask);
    }
}

impl Stateful for Math315_5248 {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
    }
}

/// Sega 315-5249 32/16 signed and unsigned hardware divider.
#[derive(Clone, Debug, Default)]
pub struct Div315_5249 {
    /// Eight 16-bit dividend, divisor, quotient, remainder, and status registers.
    pub regs: [u16; 8],
}

impl Div315_5249 {
    /// Resets all divider registers to zero.
    pub fn reset(&mut self) {
        self.regs = [0; 8];
    }

    /// Reads a divider register by word offset (`0..7`).
    #[must_use]
    pub fn read(&self, word_offset: u32) -> u16 {
        match word_offset & 7 {
            i @ (0 | 1 | 2 | 4 | 5 | 6) => self.regs[i as usize],
            _ => 0xFFFF,
        }
    }

    /// Writes a divider operand and triggers division when bit 3 of `word_offset` is set.
    pub fn write(&mut self, word_offset: u32, data: u16, mask: u16) {
        let slot = (word_offset & 3) as usize;
        if slot < 3 {
            self.regs[slot] = (self.regs[slot] & !mask) | (data & mask);
        }
        if (word_offset & 8) != 0 {
            self.execute((word_offset & 4) != 0);
        }
    }

    fn execute(&mut self, unsigned_mode: bool) {
        self.regs[6] = 0;
        let dividend_u = (u32::from(self.regs[0]) << 16) | u32::from(self.regs[1]);
        if !unsigned_mode {
            let dividend = dividend_u as i32;
            let divisor = i32::from(self.regs[2] as i16);
            let mut q = if divisor == 0 {
                self.regs[6] |= 0x4000;
                dividend
            } else if dividend == i32::MIN && divisor == -1 {
                i32::MAX
            } else {
                dividend / divisor
            };
            if q < -32768 {
                q = -32768;
                self.regs[6] |= 0x8000;
            } else if q > 32767 {
                q = 32767;
                self.regs[6] |= 0x8000;
            }
            self.regs[4] = q as i16 as u16;
            self.regs[5] = (dividend.wrapping_sub(q.wrapping_mul(divisor))) as i16 as u16;
        } else {
            let divisor = u32::from(self.regs[2]);
            let q = match dividend_u.checked_div(divisor) {
                Some(v) => v,
                None => {
                    self.regs[6] |= 0x4000;
                    dividend_u
                }
            };
            self.regs[4] = (q >> 16) as u16;
            self.regs[5] = q as u16;
        }
    }
}

impl Stateful for Div315_5249 {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
    }
}

/// Sega 315-5250 compare/timer and 68000-to-Z80 sound latch ASIC.
#[derive(Clone, Debug, Default)]
pub struct Compare315_5250 {
    /// Internal 16-word compare, timer, and sound latch registers.
    pub regs: [u16; 16],
    /// Current 12-bit timer upcounter value.
    pub counter: u16,
    /// Current bit index (`0..=15`) into the comparison history register.
    pub bit_idx: u8,
    /// Pending 68000 timer overflow interrupt flag.
    pub irq_pending: bool,
    /// Pending Z80 sound command interrupt flag.
    pub z80_irq_pending: bool,
}

impl Compare315_5250 {
    /// Resets all compare/timer registers, counters, and interrupt flags.
    pub fn reset(&mut self) {
        self.regs = [0; 16];
        self.counter = 0;
        self.bit_idx = 0;
        self.irq_pending = false;
        self.z80_irq_pending = false;
    }

    /// Clocks the 12-bit upcounter once (typically once per scanline).
    pub fn tick_exck(&mut self) {
        let old = self.counter;
        if (self.regs[10] & 1) != 0 {
            self.counter = (self.counter + 1) & 0x0FFF;
        }
        if old == 0x0FFF {
            self.irq_pending = true;
            self.counter = self.regs[8] & 0x0FFF;
        }
    }

    /// Reads a 315-5250 register by word offset (`0..15`), acknowledging IRQ on `0x9`/`0xD`.
    pub fn read(&mut self, word_offset: u32) -> u16 {
        match word_offset & 15 {
            0x0 => self.regs[0],
            0x1 | 0x5 => self.regs[1],
            0x2 | 0x6 => self.regs[2],
            0x3 => self.regs[3],
            0x4 => self.regs[4],
            0x7 => self.regs[7],
            0x9 | 0xD => {
                self.irq_pending = false;
                0xFFFF
            }
            _ => 0xFFFF,
        }
    }

    /// Writes a 315-5250 register by word offset (`0..15`) with byte-enable `mask`.
    pub fn write(&mut self, word_offset: u32, data: u16, mask: u16) {
        let combine = |r: &mut u16| *r = (*r & !mask) | (data & mask);
        match word_offset & 15 {
            0x0 => {
                combine(&mut self.regs[0]);
                self.execute(false);
            }
            0x1 => {
                combine(&mut self.regs[1]);
                self.execute(false);
            }
            0x2 => {
                combine(&mut self.regs[2]);
                self.execute(true);
            }
            0x4 => {
                self.regs[4] = 0;
                self.bit_idx = 0;
            }
            0x6 => {
                combine(&mut self.regs[2]);
                self.execute(false);
            }
            0x8 | 0xC => combine(&mut self.regs[8]),
            0x9 | 0xD => self.irq_pending = false,
            0xA | 0xE => combine(&mut self.regs[10]),
            0xB | 0xF => {
                self.regs[11] = data & 0xFF;
                self.z80_irq_pending = true;
            }
            _ => {}
        }
    }

    /// Reads the latched 8-bit sound command from the Z80 side and clears `z80_irq_pending`.
    pub fn zread(&mut self) -> u8 {
        self.z80_irq_pending = false;
        self.regs[11] as u8
    }

    fn execute(&mut self, update_history: bool) {
        let b1 = self.regs[0] as i16;
        let b2 = self.regs[1] as i16;
        let val = self.regs[2] as i16;
        let lo = b1.min(b2);
        let hi = b1.max(b2);
        if val < lo {
            self.regs[7] = lo as u16;
            self.regs[3] = 0x8000;
        } else if val > hi {
            self.regs[7] = hi as u16;
            self.regs[3] = 0x4000;
        } else {
            self.regs[7] = val as u16;
            self.regs[3] = 0x0000;
        }
        if update_history {
            if self.regs[3] == 0 && self.bit_idx < 16 {
                self.regs[4] |= 1u16 << self.bit_idx;
            }
            self.bit_idx = self.bit_idx.wrapping_add(1);
        }
    }
}

impl Stateful for Compare315_5250 {
    fn state(&mut self, io: &mut StateIo) {
        self.regs.state(io);
        self.counter.state(io);
        self.bit_idx.state(io);
        self.irq_pending.state(io);
        self.z80_irq_pending.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mc8123_all_ff_key_is_identity() {
        let key = vec![0xFFu8; 0x2000];
        let raw = [0x00, 0x3E, 0x42, 0xC9];
        let (op, dt) = mc8123_decode_rom(&raw, &key);
        assert_eq!(op, raw);
        assert_eq!(dt, raw);
    }

    #[test]
    fn io_5296_returns_sega_signature() {
        let io = Io315_5296::new();
        assert_eq!(io.read(8, |_| 0xFF), b'S');
        assert_eq!(io.read(9, |_| 0xFF), b'E');
        assert_eq!(io.read(10, |_| 0xFF), b'G');
        assert_eq!(io.read(11, |_| 0xFF), b'A');
    }

    #[test]
    fn mapper_5195_region_decode() {
        let mut m = Mapper315_5195::new();
        // Region 0: 0x07FFFF (512 KiB) at 0x000000; Region 1: 0x00FFFF (64 KiB) at 0xFF0000
        let mut cfg = [0u8; 16];
        cfg[0] = 0x02;
        cfg[1] = 0x00;
        cfg[2] = 0x00;
        cfg[3] = 0xFF;
        m.configure_explicit(&cfg);
        assert_eq!(m.lookup_region(0x00_1234), Some((0, 0x1234)));
        assert_eq!(m.lookup_region(0xFF_0042), Some((1, 0x0042)));
    }
}
