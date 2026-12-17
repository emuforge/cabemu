//! ROM decryption and address/data descrambling routines for extended Galaxian,
//! Scramble, and Super Cobra boards.
//!
//! Ported directly from audited MAME `mame0289` BSD-3-Clause `galaxian/galaxian.cpp`
//! and `galaxian/scramble_m.cpp`.

use super::meta::bitswap8;
use crate::golden::frogger_scramble::swap_d0_d1;

/// Moon Cresta / Moon Quasar / Jungle Sub ROM decryption (`decode_mooncrst`).
pub fn decode_mooncrst(src: &[u8], dst: &mut [u8], len: usize) {
    let n = len.min(src.len()).min(dst.len());
    for offs in 0..n {
        let data = src[offs];
        let mut res = data;
        if (data & 0x02) != 0 {
            res ^= 0x40;
        }
        if (data & 0x20) != 0 {
            res ^= 0x04;
        }
        if (offs & 1) == 0 {
            res = bitswap8(res, 7, 2, 5, 4, 3, 6, 1, 0);
        }
        dst[offs] = res;
    }
}

/// Super Cobra encrypted set (`init_scobrae`).
pub fn decode_scobrae(rom: &mut [u8]) {
    let n = 0x6000usize.min(rom.len());
    for (offs, byte) in rom.iter_mut().take(n).enumerate() {
        let mut i = offs & 0x7F;
        let mut x = *byte;
        if (offs & 0x80) != 0 {
            i ^= 0x7F;
        }
        if (i & 0x01) != 0 {
            x ^= 0x49;
        }
        if (i & 0x02) != 0 {
            x ^= 0x21;
        }
        if (i & 0x04) != 0 {
            x ^= 0x18;
        }
        if (i & 0x08) != 0 {
            x ^= 0x12;
        }
        if (i & 0x10) != 0 {
            x ^= 0x84;
        }
        if (i & 0x20) != 0 {
            x ^= 0x24;
        }
        if (i & 0x40) != 0 {
            x ^= 0x40;
        }
        *byte = x ^ 0xFF;
    }
}

/// Moon Shuttle opcode decryption (`init_mshuttle` / `init_mshuttlj`).
pub fn decode_mshuttle(rom: &[u8], japan: bool) -> Vec<u8> {
    const TABLE_WORLD: [[u8; 16]; 8] = [
        [
            0x40, 0x41, 0x44, 0x15, 0x05, 0x51, 0x54, 0x55, 0x50, 0x00, 0x01, 0x04, 0xFF, 0x10,
            0x11, 0x14,
        ],
        [
            0x45, 0x51, 0x55, 0x44, 0x40, 0x11, 0x05, 0x41, 0x10, 0x14, 0x54, 0x50, 0x15, 0x04,
            0x00, 0x01,
        ],
        [
            0x11, 0x14, 0x10, 0x00, 0x44, 0x05, 0xFF, 0x04, 0x45, 0x15, 0x55, 0x50, 0xFF, 0x01,
            0x54, 0x51,
        ],
        [
            0x14, 0x01, 0x11, 0x10, 0x50, 0x15, 0x00, 0x40, 0x04, 0x51, 0x45, 0x05, 0x55, 0x54,
            0xFF, 0x44,
        ],
        [
            0x04, 0x10, 0xFF, 0x40, 0x15, 0x41, 0x50, 0x50, 0x11, 0xFF, 0x14, 0x00, 0x51, 0x45,
            0x55, 0x01,
        ],
        [
            0x44, 0x45, 0x00, 0x51, 0xFF, 0xFF, 0x15, 0x11, 0x01, 0x10, 0x04, 0x55, 0x05, 0x40,
            0x50, 0x41,
        ],
        [
            0x51, 0x00, 0x01, 0x05, 0x04, 0x55, 0x54, 0x50, 0x41, 0xFF, 0x11, 0x15, 0x14, 0x10,
            0x44, 0x40,
        ],
        [
            0x05, 0x04, 0x51, 0x01, 0xFF, 0xFF, 0x55, 0xFF, 0x00, 0x50, 0x15, 0x14, 0x44, 0x41,
            0x40, 0x54,
        ],
    ];
    const TABLE_JAPAN: [[u8; 16]; 8] = [
        [
            0x41, 0x54, 0x51, 0x14, 0x05, 0x10, 0x01, 0x55, 0x44, 0x11, 0x00, 0x50, 0x15, 0x40,
            0x04, 0x45,
        ],
        [
            0x50, 0x11, 0x40, 0x55, 0x51, 0x14, 0x45, 0x04, 0x54, 0x15, 0x10, 0x05, 0x44, 0x01,
            0x00, 0x41,
        ],
        [
            0x44, 0x11, 0x00, 0x50, 0x41, 0x54, 0x04, 0x14, 0x15, 0x40, 0x51, 0x55, 0x05, 0x10,
            0x01, 0x45,
        ],
        [
            0x10, 0x50, 0x54, 0x55, 0x01, 0x44, 0x40, 0x04, 0x14, 0x11, 0x00, 0x41, 0x45, 0x15,
            0x51, 0x05,
        ],
        [
            0x14, 0x41, 0x01, 0x44, 0x04, 0x50, 0x51, 0x45, 0x11, 0x40, 0x54, 0x15, 0x10, 0x00,
            0x55, 0x05,
        ],
        [
            0x01, 0x05, 0x41, 0x45, 0x54, 0x50, 0x55, 0x10, 0x11, 0x15, 0x51, 0x14, 0x44, 0x40,
            0x04, 0x00,
        ],
        [
            0x05, 0x55, 0x00, 0x50, 0x11, 0x40, 0x54, 0x14, 0x45, 0x51, 0x10, 0x04, 0x44, 0x01,
            0x41, 0x15,
        ],
        [
            0x55, 0x50, 0x15, 0x10, 0x01, 0x04, 0x41, 0x44, 0x45, 0x40, 0x05, 0x00, 0x11, 0x14,
            0x51, 0x54,
        ],
    ];
    let table = if japan { &TABLE_JAPAN } else { &TABLE_WORLD };
    let mut out = rom.to_vec();
    let n = 0x8000usize.min(rom.len());
    for addr in 0..n {
        let src = rom[addr];
        let i = (addr & 1) | usize::from(src & 0x02) | usize::from((src & 0x80) >> 5);
        let j = usize::from(
            (src & 0x01) | ((src & 0x04) >> 1) | ((src & 0x10) >> 2) | ((src & 0x40) >> 3),
        );
        out[addr] = (src & 0xAA) | table[i][j];
    }
    out
}

/// Lost Tomb GFX descrambling (`decode_losttomb_gfx`).
pub fn decode_losttomb_gfx(gfx: &mut [u8]) {
    let scratch = gfx.to_vec();
    let len = gfx.len();
    for (i, dst) in gfx.iter_mut().enumerate() {
        let b = |n: u32| (i >> n) & 1;
        let mut j = i & 0xA7F;
        j |= ((b(1) & b(8)) | ((1 ^ b(1)) & b(10))) << 7;
        j |= (b(7) ^ (b(1) & (b(7) ^ b(10)))) << 8;
        j |= ((b(1) & b(7)) | ((1 ^ b(1)) & b(8))) << 10;
        if j < len {
            *dst = scratch[j];
        }
    }
}

/// Anteater GFX descrambling (`decode_anteater_gfx`).
pub fn decode_anteater_gfx(gfx: &mut [u8]) {
    let scratch = gfx.to_vec();
    let len = gfx.len();
    for (i, dst) in gfx.iter_mut().enumerate() {
        let b = |n: u32| (i >> n) & 1;
        let mut j = i & 0x9BF;
        j |= (b(4) ^ b(9) ^ (b(2) & b(10))) << 6;
        j |= (b(2) ^ b(10)) << 9;
        j |= (b(0) ^ b(6) ^ 1) << 10;
        if j < len {
            *dst = scratch[j];
        }
    }
}

/// Rescue GFX descrambling (`init_rescue`).
pub fn decode_rescue_gfx(gfx: &mut [u8]) {
    let scratch = gfx.to_vec();
    let len = gfx.len();
    for (i, dst) in gfx.iter_mut().enumerate() {
        let b = |n: u32| (i >> n) & 1;
        let mut j = i & 0xA7F;
        j |= (b(3) ^ b(10)) << 7;
        j |= (b(1) ^ b(7)) << 8;
        j |= (b(0) ^ b(8)) << 10;
        if j < len {
            *dst = scratch[j];
        }
    }
}

/// Minefield GFX descrambling (`init_minefld`).
pub fn decode_minefld_gfx(gfx: &mut [u8]) {
    let scratch = gfx.to_vec();
    let len = gfx.len();
    for (i, dst) in gfx.iter_mut().enumerate() {
        let b = |n: u32| (i >> n) & 1;
        let mut j = i & 0xD5F;
        j |= (b(3) ^ b(7)) << 5;
        j |= (b(2) ^ b(9) ^ (b(0) & b(5)) ^ (b(3) & b(7) & (b(0) ^ b(5)))) << 7;
        j |= (b(0) ^ b(5) ^ (b(3) & b(7))) << 9;
        if j < len {
            *dst = scratch[j];
        }
    }
}

/// Devil Fish / Mars / Mr. Kougar address-line descrambling (`init_devilfsh`).
pub fn decode_devilfsh_addr(rom: &mut [u8]) {
    let mut i = 0;
    while i + 16 <= rom.len() {
        let mut buf = [0u8; 16];
        for (j, slot) in buf.iter_mut().enumerate() {
            let newval = usize::from(bitswap8(j as u8, 7, 6, 5, 4, 2, 0, 3, 1));
            *slot = rom[i + newval];
        }
        rom[i..i + 16].copy_from_slice(&buf);
        i += 16;
    }
}

/// A.D. 2083 ROM decryption (`init_ad2083`).
pub fn decode_ad2083(rom: &mut [u8]) {
    for b in rom.iter_mut() {
        let c = *b ^ 0x35;
        *b = bitswap8(c, 6, 2, 5, 1, 7, 3, 4, 0);
    }
}

/// Video Hustler ROM decryption (`init_hustler`).
pub fn decode_hustler(main_rom: &mut [u8], sound_rom: &mut [u8]) {
    let n = 0x4000usize.min(main_rom.len());
    for (a, byte) in main_rom.iter_mut().take(n).enumerate() {
        let bit = |k: u32| ((a >> k) & 1) != 0;
        let mut xormask = 0xFFu8;
        if bit(0) ^ bit(1) {
            xormask ^= 0x01;
        }
        if bit(3) ^ bit(6) {
            xormask ^= 0x02;
        }
        if bit(4) ^ bit(5) {
            xormask ^= 0x04;
        }
        if bit(0) ^ bit(2) {
            xormask ^= 0x08;
        }
        if bit(2) ^ bit(3) {
            xormask ^= 0x10;
        }
        if bit(1) ^ bit(5) {
            xormask ^= 0x20;
        }
        if bit(0) ^ bit(7) {
            xormask ^= 0x40;
        }
        if bit(4) ^ bit(6) {
            xormask ^= 0x80;
        }
        *byte ^= xormask;
    }
    decode_frogger_sound(sound_rom, 0x0800);
}

/// The Billiards ROM decryption (`init_billiard`).
pub fn decode_billiard(main_rom: &mut [u8], sound_rom: &mut [u8]) {
    let n = 0x4000usize.min(main_rom.len());
    for (a, byte) in main_rom.iter_mut().take(n).enumerate() {
        let bit = |k: u32| ((a >> k) & 1) != 0;
        let mut xormask = 0x55u8;
        if bit(2) ^ (bit(3) & bit(6)) {
            xormask ^= 0x01;
        }
        if bit(4) ^ (bit(5) & bit(7)) {
            xormask ^= 0x02;
        }
        if bit(0) ^ (bit(7) & !bit(3)) {
            xormask ^= 0x04;
        }
        if bit(3) ^ (!bit(0) & bit(2)) {
            xormask ^= 0x08;
        }
        if bit(5) ^ (!bit(4) & bit(1)) {
            xormask ^= 0x10;
        }
        if bit(6) ^ (!bit(2) & !bit(5)) {
            xormask ^= 0x20;
        }
        if bit(1) ^ (!bit(6) & !bit(4)) {
            xormask ^= 0x40;
        }
        if bit(7) ^ (!bit(1) & bit(0)) {
            xormask ^= 0x80;
        }
        let v = *byte ^ xormask;
        *byte = bitswap8(v, 6, 1, 2, 5, 4, 3, 0, 7);
    }
    decode_frogger_sound(sound_rom, 0x0800);
}

/// Victory / Victorious Nine ROM decryption (`decode_victoryc`).
pub fn decode_victoryc(rom: &mut [u8]) {
    for (i, b) in rom.iter_mut().enumerate() {
        if (i & 0x80) != 0 {
            *b ^= 0x80;
        }
        if (i & 0x20) != 0 {
            *b ^= 0x04;
        }
        if (i & 0x04) != 0 {
            *b ^= 0x40;
        }
        if (i & 0x01) != 0 {
            *b ^= 0x08;
        }
        *b = bitswap8(*b, 6, 3, 5, 4, 2, 7, 1, 0);
    }
}

/// Check Man ROM decryption (`decode_checkman`).
pub fn decode_checkman(rom: &mut [u8]) {
    const XORTABLE: [[u8; 4]; 8] = [
        [6, 0, 6, 0],
        [5, 1, 5, 1],
        [4, 2, 6, 1],
        [2, 4, 5, 0],
        [4, 6, 1, 5],
        [0, 6, 2, 5],
        [0, 2, 0, 2],
        [1, 4, 1, 4],
    ];
    for (offs, b) in rom.iter_mut().enumerate() {
        let mut data = *b;
        let line = offs & 7;
        data ^= (((data >> XORTABLE[line][0]) & 1) << XORTABLE[line][1])
            | (((data >> XORTABLE[line][2]) & 1) << XORTABLE[line][3]);
        *b = data;
    }
}

/// Dingo encrypted ROM decryption (`decode_dingoe`).
pub fn decode_dingoe(rom: &mut [u8]) {
    for (offs, b) in rom.iter_mut().enumerate() {
        let mut data = *b;
        data ^= ((data >> 2) & 1) << 4;
        data ^= (data >> 5) & 1;
        data ^= 0x02;
        if (offs & 2) != 0 {
            data = bitswap8(data, 7, 6, 5, 0, 3, 2, 1, 4);
        }
        *b = data;
    }
}

/// Super Bond ROM decryption (`decode_superbon`).
pub fn decode_superbon(rom: &mut [u8]) {
    let n = 0x1000usize.min(rom.len());
    for (i, b) in rom.iter_mut().take(n).enumerate() {
        let mask = match i & 0x0280 {
            0x0000 => 0x92,
            0x0080 => 0x82,
            0x0200 => 0x12,
            _ => 0x10,
        };
        *b ^= mask;
    }
}

/// Mighty Monkey ROM decryption (`init_mimonkey`).
pub fn decode_mimonkey(rom: &mut [u8]) {
    const XORTABLE: [[u8; 16]; 8] = [
        [
            0x03, 0x03, 0x05, 0x07, 0x85, 0x00, 0x85, 0x85, 0x80, 0x80, 0x06, 0x03, 0x03, 0x00,
            0x00, 0x81,
        ],
        [
            0x83, 0x87, 0x03, 0x87, 0x06, 0x00, 0x06, 0x04, 0x02, 0x00, 0x84, 0x84, 0x04, 0x00,
            0x01, 0x83,
        ],
        [
            0x82, 0x82, 0x84, 0x02, 0x04, 0x00, 0x00, 0x03, 0x82, 0x00, 0x06, 0x80, 0x03, 0x00,
            0x81, 0x07,
        ],
        [
            0x06, 0x06, 0x82, 0x81, 0x85, 0x00, 0x04, 0x07, 0x81, 0x05, 0x04, 0x00, 0x03, 0x00,
            0x82, 0x84,
        ],
        [
            0x07, 0x07, 0x80, 0x07, 0x07, 0x00, 0x85, 0x86, 0x00, 0x07, 0x06, 0x04, 0x85, 0x00,
            0x86, 0x85,
        ],
        [
            0x81, 0x83, 0x02, 0x02, 0x87, 0x00, 0x86, 0x03, 0x04, 0x06, 0x80, 0x05, 0x87, 0x00,
            0x81, 0x81,
        ],
        [
            0x01, 0x01, 0x00, 0x07, 0x07, 0x00, 0x01, 0x01, 0x07, 0x07, 0x06, 0x00, 0x06, 0x00,
            0x07, 0x07,
        ],
        [
            0x80, 0x87, 0x81, 0x87, 0x83, 0x00, 0x84, 0x01, 0x01, 0x86, 0x86, 0x80, 0x86, 0x00,
            0x86, 0x86,
        ],
    ];
    let n = 0x4000usize.min(rom.len());
    for (a, b) in rom.iter_mut().take(n).enumerate() {
        let line = a & 7;
        let col = usize::from(((*b & 0x80) >> 4) | (*b & 0x07));
        *b ^= XORTABLE[line][col];
    }
}

/// Crazy Monkey ROM decryption (`init_crazym`).
pub fn decode_crazym(rom: &mut [u8]) {
    let n = 0x4000usize.min(rom.len());
    for (i, b) in rom.iter_mut().take(n).enumerate() {
        let odd = (i & 1) != 0;
        let mask = match *b & 0x38 {
            0x00 | 0x28 | 0x38 => {
                if odd {
                    0x30
                } else {
                    0x20
                }
            }
            0x08 => {
                if odd {
                    0x30
                } else {
                    0x08
                }
            }
            0x10 => {
                if odd {
                    0x30
                } else {
                    0x28
                }
            }
            0x18 => {
                if odd {
                    0x18
                } else {
                    0x08
                }
            }
            0x20 => {
                if odd {
                    0x30
                } else {
                    0x10
                }
            }
            _ => 0x18,
        };
        *b ^= mask;
    }
}

/// Reverses every 256-byte page (`init_warofbugg`, `init_ladybugg2`, `init_bigkonggx`, etc.).
pub fn decode_reverse_256(rom: &mut [u8], limit: usize) {
    let n = limit.min(rom.len());
    let mut i = 0;
    while i + 256 <= n {
        rom[i..i + 256].reverse();
        i += 256;
    }
}

/// Devil Fish on Galaxian PCB address-line descrambling (`init_devilfshg`).
pub fn decode_devilfshg(rom: &mut [u8]) {
    let buf = rom.to_vec();
    for (i, dst) in rom.iter_mut().enumerate() {
        let lo = usize::from(bitswap8((i & 0x1F) as u8, 7, 6, 5, 1, 0, 3, 4, 2)) & 0x1F;
        let src = (i & !0x1F) | lo;
        if src < buf.len() {
            *dst = buf[src];
        }
    }
}

/// Fantastic (Galaga conversion) block descrambling (`init_fantastc`).
pub fn decode_fantastc(rom: &mut [u8]) {
    const LUT: [usize; 32] = [
        0, 2, 4, 6, 7, 3, 5, 1, 6, 0, 2, 4, 1, 5, 3, 0, 2, 4, 6, 3, 5, 6, 0, 2, 4, 1, 1, 5, 3, 7,
        7, 7,
    ];
    if rom.len() < 0x8000 {
        return;
    }
    let buf = rom[..0x8000].to_vec();
    for (i, &slot) in LUT.iter().enumerate() {
        let src = slot * 0x1000 + (i & 3) * 0x400;
        let dst = i * 0x400;
        rom[dst..dst + 0x400].copy_from_slice(&buf[src..src + 0x400]);
    }
}

/// High Roller opcode + data decryption (`init_highroll`).
pub fn decode_highroll(rom: &mut [u8]) -> Vec<u8> {
    let mut opcodes = rom.to_vec();
    let n = 0x4000usize.min(rom.len());
    for i in 0..n {
        let x = rom[i];
        opcodes[i] = match i & 3 {
            0 => bitswap8(x, 1, 6, 7, 4, 5, 2, 3, 0),
            1 => bitswap8(x, 5, 6, 3, 4, 1, 2, 7, 0),
            2 => bitswap8(x, 3, 6, 1, 4, 7, 2, 5, 0),
            _ => bitswap8(x, 1, 6, 3, 4, 5, 2, 7, 0),
        };
        rom[i] = match i & 1 {
            0 => bitswap8(x, 3, 6, 1, 4, 5, 2, 7, 0),
            _ => bitswap8(x, 1, 6, 7, 4, 3, 2, 5, 0),
        };
    }
    opcodes
}

/// Tazmania (encrypted) address XOR descrambling (`init_tazmaniet`).
pub fn decode_tazmaniet(rom: &mut [u8]) {
    if rom.len() < 0x6000 {
        return;
    }
    let buf = rom[..0x6000].to_vec();
    for base in [0x0000usize, 0x2000, 0x4000] {
        for i in 0..0x1000usize {
            rom[base + i] = buf[base + (i ^ 0x3FF)];
        }
    }
}

/// Swaps D0/D1 in the first `len` bytes of Frogger/Hustler sound ROM.
pub fn decode_frogger_sound(sound_rom: &mut [u8], len: usize) {
    let n = len.min(sound_rom.len());
    for b in sound_rom.iter_mut().take(n) {
        *b = swap_d0_d1(*b);
    }
}

/// Swaps D0/D1 in the 2nd GFX ROM (`0x0800..0x1000`) for Frogger sets.
pub fn decode_frogger_gfx(gfx: &mut [u8]) {
    if gfx.len() >= 0x1000 {
        for b in &mut gfx[0x0800..0x1000] {
            *b = swap_d0_d1(*b);
        }
    }
}

/// Pre-decodes the 3 runtime decryption banks (data + opcodes) for Harem (`init_harem`).
#[must_use]
pub fn decode_harem_banks(rom: &[u8]) -> ([Vec<u8>; 3], [Vec<u8>; 3]) {
    let mut data_banks = [vec![0u8; 0x2000], vec![0u8; 0x2000], vec![0u8; 0x2000]];
    let mut op_banks = [vec![0u8; 0x2000], vec![0u8; 0x2000], vec![0u8; 0x2000]];
    for i in 0..0x2000usize {
        let x = rom.get(0x8000 + i).copied().unwrap_or(0);
        op_banks[0][i] = bitswap8(x, 7, 0, 5, 2, 3, 4, 1, 6);
        data_banks[0][i] = bitswap8(x, 7, 6, 5, 0, 3, 4, 1, 2);

        op_banks[1][i] = bitswap8(x, 7, 0, 5, 6, 3, 2, 1, 4);
        data_banks[1][i] = bitswap8(x, 7, 4, 5, 0, 3, 6, 1, 2);

        op_banks[2][i] = bitswap8(x, 7, 2, 5, 6, 3, 0, 1, 4);
        data_banks[2][i] = bitswap8(x, 7, 2, 5, 4, 3, 0, 1, 6);
    }
    (data_banks, op_banks)
}

/// New Sinbad 7's three-plane graphics: 256 characters from offset 0 and 64 sprites from 0x800 of
/// each 0x1000-byte plane, the planes at 0x2000 (most significant), 0 and 0x1000
/// (`scramble.cpp` newsin7_charlayout, newsin7_spritelayout).
#[must_use]
pub fn decode_newsin7_gfx(gfx: &[u8]) -> (Vec<[u8; 64]>, Vec<[u8; 256]>) {
    let px = |off: usize, bit: usize| {
        let b = |p: usize| (gfx.get(p + off).copied().unwrap_or(0) >> bit) & 1;
        (b(0x2000) << 2) | (b(0) << 1) | b(0x1000)
    };
    let mut tiles = vec![[0u8; 64]; 256];
    for (t, tile) in tiles.iter_mut().enumerate() {
        for y in 0..8 {
            for x in 0..8 {
                tile[y * 8 + x] = px(t * 8 + y, 7 - x);
            }
        }
    }
    let mut sprites = vec![[0u8; 256]; 64];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        for y in 0..16usize {
            let y_off = if y < 8 { y } else { 16 + (y - 8) };
            for x in 0..16usize {
                sprite[y * 16 + x] = px(0x800 + s * 32 + y_off + (x / 8) * 8, 7 - (x % 8));
            }
        }
    }
    (tiles, sprites)
}

/// Mr. Kougar's nibble-packed 2bpp graphics (`scramble.cpp` `mrkougar_charlayout` /
/// `mrkougar_spritelayout`): planes at bit offsets `{0, 4}`, 16 bytes per 8x8 tile
/// (`x=0..4` in bytes `+8..+15`, `x=4..8` in bytes `+0..+7`), 64 bytes per 16x16 sprite.
#[must_use]
pub fn decode_mrkougar_gfx(gfx: &[u8]) -> (Vec<[u8; 64]>, Vec<[u8; 256]>) {
    let pixel = |byte: u8, bx: usize| {
        let p0 = (byte >> (7 - bx)) & 1;
        let p1 = (byte >> (3 - bx)) & 1;
        (p0 << 1) | p1
    };
    let mut tiles = vec![[0u8; 64]; 256];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 16;
        for y in 0..8usize {
            let hi = gfx.get(base + 8 + y).copied().unwrap_or(0);
            let lo = gfx.get(base + y).copied().unwrap_or(0);
            for bx in 0..4usize {
                tile[y * 8 + bx] = pixel(hi, bx);
                tile[y * 8 + 4 + bx] = pixel(lo, bx);
            }
        }
    }
    let mut sprites = vec![[0u8; 256]; 64];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 64;
        for y in 0..16usize {
            let y_off = if y < 8 { y } else { 32 + (y - 8) };
            for quad in 0..4usize {
                let q_off = match quad {
                    0 => 8,
                    1 => 0,
                    2 => 24,
                    _ => 16,
                };
                let byte = gfx.get(base + y_off + q_off).copied().unwrap_or(0);
                for bx in 0..4usize {
                    sprite[y * 16 + quad * 4 + bx] = pixel(byte, bx);
                }
            }
        }
    }
    (tiles, sprites)
}
