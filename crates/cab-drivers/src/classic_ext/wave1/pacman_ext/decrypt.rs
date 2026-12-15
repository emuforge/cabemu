//! Audited ROM and graphics decryption / descramble routines for extended Pac-Man,
//! Pengo, and Jr. Pac-Man arcade PCBs.
//!
//! All algorithms are derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/pacman/pacman.cpp` (`init_eyes`, `init_woodpek`, `init_ponpoko`, `init_alibaba`,
//!   `init_8bpm`, `init_porky`, `init_rocktrv2`, `init_mspacmbe`, `init_superabc`,
//!   `init_pengomc1`, `init_clubpacma`, `init_mspactwin`, `init_mspackpls`, `init_sprglobp2`)
//! - `src/mame/pacman/pacman_m.cpp` (`theglobp`, `acitya`, `eeekkp` Epos daughterboards)
//! - `src/mame/pacman/pacplus.cpp` (`pacplus_decrypt`)
//! - `src/mame/pacman/jumpshot.cpp` (`jumpshot_decrypt`)
//! - `src/mame/pacman/pengo.cpp` (`decode_pengo6`, Sega 315-5007)
//! - `src/devices/machine/segacrpt_device.cpp` (Sega 315-5010 via `crate::sega16::crypt315`)
//! - `src/mame/pacman/jrpacman.cpp` (`init_jrpacman` RLE XOR table)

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

/// Decodes one 8-byte graphics slice with Eyes / Woodpecker bit/address swap
/// (`D4`/`D6` swapped and `A0`/`A2` swapped; `pacman_state::eyes_decode` in `pacman.cpp`).
pub fn eyes_decode_block(block: &mut [u8]) {
    let mut tmp = [0u8; 8];
    for (j, slot) in tmp.iter_mut().enumerate() {
        let src_j = (j & !0x05) | ((j & 1) << 2) | ((j >> 2) & 1);
        *slot = block[src_j];
    }
    for (j, &b) in tmp.iter().enumerate() {
        block[j] = bitswap8(b, 7, 4, 5, 6, 3, 2, 1, 0);
    }
}

/// Applies `init_eyes`: CPU `D3`/`D5` swap on `0x0000..0xC000` and GFX `eyes_decode`.
pub fn init_eyes(maincpu: &mut [u8], gfx1: &mut [u8]) {
    let lim = maincpu.len().min(0xC000);
    for b in &mut maincpu[..lim] {
        *b = bitswap8(*b, 7, 6, 3, 4, 5, 2, 1, 0);
    }
    init_woodpek(gfx1);
}

/// Applies `init_woodpek`: GFX `eyes_decode` only.
pub fn init_woodpek(gfx1: &mut [u8]) {
    for chunk in gfx1.as_chunks_mut::<8>().0 {
        eyes_decode_block(chunk);
    }
}

/// Applies `init_ponpoko`: swaps character and sprite byte layout in `gfx1`
/// (`pacman_state::init_ponpoko` in `pacman.cpp`).
pub fn init_ponpoko(gfx1: &mut [u8]) {
    let half = gfx1.len() / 2;
    let mut i = 0;
    while i + 0x10 <= half {
        for j in 0..8 {
            gfx1.swap(i + j, i + j + 8);
        }
        i += 0x10;
    }
    let mut i = half;
    while i + 0x20 <= gfx1.len() {
        for j in 0..8 {
            let tmp = gfx1[i + j + 0x18];
            gfx1[i + j + 0x18] = gfx1[i + j + 0x10];
            gfx1[i + j + 0x10] = gfx1[i + j + 0x08];
            gfx1[i + j + 0x08] = gfx1[i + j];
            gfx1[i + j] = tmp;
        }
        i += 0x20;
    }
}

/// Decrypts a single Pac-Man Plus ROM byte (`pacplus.cpp`).
#[must_use]
pub fn pacplus_decrypt_byte(addr: usize, e: u8) -> u8 {
    const SWAP_XOR: [[u8; 9]; 6] = [
        [7, 6, 5, 4, 3, 2, 1, 0, 0x00],
        [7, 6, 5, 4, 3, 2, 1, 0, 0x28],
        [6, 1, 3, 2, 5, 7, 0, 4, 0x96],
        [6, 1, 5, 2, 3, 7, 0, 4, 0xBE],
        [0, 3, 7, 6, 4, 2, 1, 5, 0xD5],
        [0, 3, 4, 6, 7, 2, 1, 5, 0xDD],
    ];
    const PICK: [usize; 32] = [
        0, 2, 4, 2, 4, 0, 4, 2, 2, 0, 2, 2, 4, 0, 4, 2, 2, 2, 4, 0, 4, 2, 4, 0, 0, 4, 0, 4, 4, 2,
        4, 2,
    ];
    let idx = (addr & 0x001)
        | ((addr & 0x004) >> 1)
        | ((addr & 0x020) >> 3)
        | ((addr & 0x080) >> 4)
        | ((addr & 0x200) >> 5);
    let mut method = PICK[idx];
    if (addr & 0x800) != 0 {
        method ^= 1;
    }
    let t = SWAP_XOR[method];
    bitswap8(e, t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]) ^ t[8]
}

/// Applies `init_pacplus` to `maincpu[0..0x4000]`.
pub fn init_pacplus(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0x4000);
    for (addr, b) in maincpu[..lim].iter_mut().enumerate() {
        *b = pacplus_decrypt_byte(addr, *b);
    }
}

/// Decrypts a single Jump Shot / Shoot the Bull ROM byte (`jumpshot.cpp`).
#[must_use]
pub fn jumpshot_decrypt_byte(addr: usize, e: u8) -> u8 {
    const SWAP_XOR: [[u8; 9]; 6] = [
        [7, 6, 5, 4, 3, 2, 1, 0, 0x00],
        [7, 6, 3, 4, 5, 2, 1, 0, 0x20],
        [5, 0, 4, 3, 7, 1, 2, 6, 0xA4],
        [5, 0, 4, 3, 7, 1, 2, 6, 0x8C],
        [2, 3, 1, 7, 4, 6, 0, 5, 0x6E],
        [2, 3, 4, 7, 1, 6, 0, 5, 0x4E],
    ];
    const PICK: [usize; 32] = [
        0, 2, 4, 4, 4, 2, 0, 2, 2, 0, 2, 4, 4, 2, 0, 2, 5, 3, 5, 1, 5, 3, 5, 3, 1, 5, 1, 5, 5, 3,
        5, 3,
    ];
    let idx = (addr & 0x001)
        | ((addr & 0x004) >> 1)
        | ((addr & 0x020) >> 3)
        | ((addr & 0x080) >> 4)
        | ((addr & 0x200) >> 5);
    let mut method = PICK[idx];
    if (addr & 0x800) != 0 {
        method ^= 1;
    }
    let t = SWAP_XOR[method];
    bitswap8(e, t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]) ^ t[8]
}

/// Applies `init_jumpshot` to `maincpu[0..0x4000]`.
pub fn init_jumpshot(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0x4000);
    for (addr, b) in maincpu[..lim].iter_mut().enumerate() {
        *b = jumpshot_decrypt_byte(addr, *b);
    }
}

/// Applies `init_jrpacman` RLE XOR decryption table (`jrpacman.cpp`).
pub fn init_jrpacman(maincpu: &mut [u8]) {
    #[rustfmt::skip]
    const TABLE: &[(usize, u8)] = &[
        (0x00C1, 0x00), (0x0002, 0x80), (0x0004, 0x00), (0x0006, 0x80),
        (0x0003, 0x00), (0x0002, 0x80), (0x0009, 0x00), (0x0004, 0x80),
        (0x9968, 0x00), (0x0001, 0x80), (0x0002, 0x00), (0x0001, 0x80),
        (0x0009, 0x00), (0x0002, 0x80), (0x0009, 0x00), (0x0001, 0x80),
        (0x00AF, 0x00), (0x000E, 0x04), (0x0002, 0x00), (0x0004, 0x04),
        (0x001E, 0x00), (0x0001, 0x80), (0x0002, 0x00), (0x0001, 0x80),
        (0x0002, 0x00), (0x0002, 0x80), (0x0009, 0x00), (0x0002, 0x80),
        (0x0009, 0x00), (0x0002, 0x80), (0x0083, 0x00), (0x0001, 0x04),
        (0x0001, 0x01), (0x0001, 0x00), (0x0002, 0x05), (0x0001, 0x00),
        (0x0003, 0x04), (0x0003, 0x01), (0x0002, 0x00), (0x0001, 0x04),
        (0x0003, 0x01), (0x0003, 0x00), (0x0003, 0x04), (0x0001, 0x01),
        (0x002E, 0x00), (0x0078, 0x01), (0x0001, 0x04), (0x0001, 0x05),
        (0x0001, 0x00), (0x0001, 0x01), (0x0001, 0x04), (0x0002, 0x00),
        (0x0001, 0x01), (0x0001, 0x04), (0x0002, 0x00), (0x0001, 0x01),
        (0x0001, 0x04), (0x0002, 0x00), (0x0001, 0x01), (0x0001, 0x04),
        (0x0001, 0x05), (0x0001, 0x00), (0x0001, 0x01), (0x0001, 0x04),
        (0x0002, 0x00), (0x0001, 0x01), (0x0001, 0x04), (0x0002, 0x00),
        (0x0001, 0x01), (0x0001, 0x04), (0x0001, 0x05), (0x0001, 0x00),
        (0x01B0, 0x01), (0x0001, 0x00), (0x0002, 0x01), (0x00AD, 0x00),
        (0x0031, 0x01), (0x005C, 0x00), (0x0005, 0x01), (0x604E, 0x00),
    ];
    let mut addr = 0usize;
    for &(count, xor_val) in TABLE {
        let end = (addr + count).min(maincpu.len());
        if xor_val != 0 {
            for b in &mut maincpu[addr..end] {
                *b ^= xor_val;
            }
        }
        addr += count;
    }
}

/// Decodes Sega 315-5007 encrypted Pengo ROM (`pengojb`, `pengojbl`, `penta`) into
/// `(opcodes, data)` (`pengo_state::decode_pengo6` in `pengo.cpp`).
#[must_use]
pub fn decode_pengo_315_5007(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    const DATA_XOR: [[u8; 8]; 2] = [
        [0xA0, 0x82, 0x28, 0x0A, 0x82, 0xA0, 0x0A, 0x28],
        [0x88, 0x0A, 0x82, 0x00, 0x88, 0x0A, 0x82, 0x00],
    ];
    const OPCODE_XOR: [[u8; 8]; 8] = [
        [0x02, 0x08, 0x2A, 0x20, 0x20, 0x2A, 0x08, 0x02],
        [0x88, 0x88, 0x00, 0x00, 0x88, 0x88, 0x00, 0x00],
        [0x88, 0x0A, 0x82, 0x00, 0xA0, 0x22, 0xAA, 0x28],
        [0x88, 0x0A, 0x82, 0x00, 0xA0, 0x22, 0xAA, 0x28],
        [0x2A, 0x08, 0x2A, 0x08, 0x8A, 0xA8, 0x8A, 0xA8],
        [0x2A, 0x08, 0x2A, 0x08, 0x8A, 0xA8, 0x8A, 0xA8],
        [0x88, 0x0A, 0x82, 0x00, 0xA0, 0x22, 0xAA, 0x28],
        [0x88, 0x0A, 0x82, 0x00, 0xA0, 0x22, 0xAA, 0x28],
    ];
    let len = raw.len().max(0x8000);
    let mut opcodes = vec![0xFFu8; len];
    let mut data = vec![0xFFu8; len];
    let end = raw.len().min(0x8000);
    for a in 0..end {
        let src = raw[a];
        let mut j =
            usize::from(((src >> 1) & 1) + (((src >> 3) & 1) << 1) + (((src >> 5) & 1) << 2));
        if (src & 0x80) != 0 {
            j = 7 - j;
        }
        data[a] = src ^ DATA_XOR[a & 1][j];
        let op_i = ((a >> 4) & 1) + (((a >> 8) & 1) << 1) + (((a >> 12) & 1) << 2);
        opcodes[a] = src ^ OPCODE_XOR[op_i][j];
    }
    (opcodes, data)
}

/// Decodes Sega 315-5010 encrypted Pengo ROM (`pengoa`, `pengob`, `pengoc`, `pengoja`) into
/// `(opcodes, data)` using `crate::sega16::crypt315::decode_sega_z80`.
#[must_use]
pub fn decode_pengo_315_5010(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    crate::sega16::crypt315::decode_sega_z80("sega_315_5010", raw, 0x8000, 0, 0)
}

/// Epos Pac-Man daughterboard variant (`pacman_m.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EposVariant {
    /// The Glob / Super Glob / Beastie Feastie (initial counter `0x0A`).
    TheGlobp,
    /// Boardwalk Casino / Atlantic City Action (initial counter `0x0B`).
    Acitya,
    /// Eeekk! Pac-Man conversion (initial counter `0x09`).
    Eeekkp,
}

impl EposVariant {
    /// Returns the power-on/reset counter value for this Epos daughterboard.
    #[must_use]
    pub const fn reset_counter(self) -> u8 {
        match self {
            Self::TheGlobp => 0x0A,
            Self::Acitya => 0x0B,
            Self::Eeekkp => 0x09,
        }
    }
}

/// Pre-decrypts the four 16 KB banks for an Epos daughterboard (`pacman_m.cpp`).
#[must_use]
pub fn build_epos_banks(raw: &[u8], variant: EposVariant) -> [[u8; 0x4000]; 4] {
    let (inverts, swaps): ([u8; 4], [[u8; 8]; 4]) = match variant {
        EposVariant::TheGlobp => (
            [0xFC, 0xF6, 0x7D, 0x77],
            [
                [3, 7, 0, 6, 4, 1, 2, 5],
                [1, 7, 0, 3, 4, 6, 2, 5],
                [3, 0, 4, 6, 7, 1, 2, 5],
                [1, 0, 4, 3, 7, 6, 2, 5],
            ],
        ),
        EposVariant::Acitya => (
            [0xB5, 0xA7, 0xFC, 0xEE],
            [
                [1, 6, 7, 3, 4, 0, 2, 5],
                [7, 6, 1, 3, 4, 0, 2, 5],
                [1, 0, 7, 6, 4, 3, 2, 5],
                [7, 0, 1, 6, 4, 3, 2, 5],
            ],
        ),
        EposVariant::Eeekkp => (
            [0xFD, 0xBF, 0x75, 0x37],
            [
                [7, 6, 1, 3, 0, 4, 2, 5],
                [7, 1, 4, 3, 0, 6, 2, 5],
                [7, 6, 1, 0, 3, 4, 2, 5],
                [7, 1, 4, 0, 3, 6, 2, 5],
            ],
        ),
    };
    let mut banks = [[0xFFu8; 0x4000]; 4];
    let lim = raw.len().min(0x4000);
    for bank_i in 0..4 {
        let inv = inverts[bank_i];
        let bs = swaps[bank_i];
        for addr in 0..lim {
            banks[bank_i][addr] =
                bitswap8(raw[addr] ^ inv, bs[0], bs[1], bs[2], bs[3], bs[4], bs[5], bs[6], bs[7]);
        }
    }
    banks
}

/// Applies `init_sprglobp2` ROM decryption (`pacman.cpp`).
pub fn init_sprglobp2(maincpu: &mut [u8]) {
    #[rustfmt::skip]
    const DATA_XOR: [[u8; 8]; 16] = [
        [0xA8, 0xA8, 0xA8, 0xA8, 0xA8, 0xA8, 0xA8, 0xA8],
        [0xA0, 0xA0, 0x88, 0x88, 0x88, 0x88, 0xA0, 0xA0],
        [0x00, 0x00, 0x88, 0x88, 0x00, 0x00, 0x88, 0x88],
        [0xA0, 0xA0, 0x88, 0x88, 0x88, 0x88, 0xA0, 0xA0],
        [0x88, 0x88, 0xA0, 0xA0, 0x28, 0x28, 0x00, 0x00],
        [0xA0, 0xA0, 0x88, 0x88, 0x88, 0x88, 0xA0, 0xA0],
        [0x20, 0x20, 0x20, 0x20, 0x80, 0x80, 0x80, 0x80],
        [0xA0, 0xA0, 0x88, 0x88, 0x88, 0x88, 0xA0, 0xA0],
        [0xA8, 0xA8, 0xA8, 0xA8, 0xA8, 0xA8, 0xA8, 0xA8],
        [0x28, 0x28, 0xA0, 0xA0, 0x00, 0x00, 0x88, 0x88],
        [0x00, 0x00, 0x88, 0x88, 0x00, 0x00, 0x88, 0x88],
        [0x28, 0x28, 0xA0, 0xA0, 0x00, 0x00, 0x88, 0x88],
        [0x88, 0x88, 0xA0, 0xA0, 0x28, 0x28, 0x00, 0x00],
        [0x28, 0x28, 0xA0, 0xA0, 0x00, 0x00, 0x88, 0x88],
        [0x20, 0x20, 0x20, 0x20, 0x80, 0x80, 0x80, 0x80],
        [0x28, 0x28, 0xA0, 0xA0, 0x00, 0x00, 0x88, 0x88],
    ];
    let lim = maincpu.len().min(0x4000);
    for (a, b) in maincpu[..lim].iter_mut().enumerate() {
        let src = *b;
        let i = (a & 1) + (((a >> 4) & 1) << 1) + (((a >> 8) & 1) << 2) + (((a >> 12) & 1) << 3);
        let mut j =
            usize::from(((src >> 1) & 1) + (((src >> 3) & 1) << 1) + (((src >> 5) & 1) << 2));
        if (src & 0x80) != 0 {
            j = 7 - j;
        }
        *b = src ^ DATA_XOR[i][j];
    }
}

/// Applies `init_mspacmbe`: swaps A0/A1 on `0x1000..0x2000` when `(addr & 8) == 0`.
pub fn init_mspacmbe(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0x2000);
    let mut i = 0x1000;
    while i + 4 <= lim {
        if (i & 8) == 0 {
            maincpu.swap(i + 1, i + 2);
        }
        i += 4;
    }
}

/// Applies `init_mspackpls`: swaps D3 and D4 on `0x0000..0xA000`.
pub fn init_mspackpls(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0xA000);
    for b in &mut maincpu[..lim] {
        *b = bitswap8(*b, 7, 6, 5, 3, 4, 2, 1, 0);
    }
}

/// Applies `init_pengomc1`: reverses each 256-byte page in `0x0000..0xC000`.
pub fn init_pengomc1(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0xC000);
    let mut i = 0;
    while i + 0x100 <= lim {
        for j in 0..0x80 {
            maincpu.swap(i | j, i | (j ^ 0xFF));
        }
        i += 0x100;
    }
}

/// Applies `init_clubpacma`: swaps D6 and D7 on `0x0000..0xC000`.
pub fn init_clubpacma(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0xC000);
    for b in &mut maincpu[..lim] {
        *b = bitswap8(*b, 6, 7, 5, 4, 3, 2, 1, 0);
    }
}

/// Decodes `mspactwin` / `mspactwina` into `(opcodes, operands)` (`pacman.cpp`).
#[must_use]
pub fn decode_mspactwin(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut opcodes = vec![0xFFu8; 0x10000];
    let mut operands = vec![0xFFu8; 0x10000];
    let get = |idx: usize| -> u8 { raw.get(idx).copied().unwrap_or(0xFF) };
    let mut a = 0usize;
    while a < 0x4000 {
        let b0 = get(a);
        let b1 = get(a + 1);
        let h0 = get(0x8000 + a);
        let h1 = get(0x8000 + a + 1);

        opcodes[a] = bitswap8(b0, 4, 5, 6, 7, 0, 1, 2, 3);
        opcodes[a + 1] = bitswap8(b1 ^ 0x9A, 6, 4, 5, 7, 2, 0, 3, 1);
        opcodes[0x8000 + a] = bitswap8(h0, 4, 5, 6, 7, 0, 1, 2, 3);
        opcodes[0x8000 + a + 1] = bitswap8(h1 ^ 0x9A, 6, 4, 5, 7, 2, 0, 3, 1);

        operands[a] = bitswap8(b0, 0, 1, 2, 3, 4, 5, 6, 7);
        operands[a + 1] = bitswap8(b1 ^ 0xA3, 2, 4, 6, 3, 7, 0, 5, 1);
        operands[0x8000 + a] = bitswap8(h0, 0, 1, 2, 3, 4, 5, 6, 7);
        operands[0x8000 + a + 1] = bitswap8(h1 ^ 0xA3, 2, 4, 6, 3, 7, 0, 5, 1);
        a += 2;
    }
    (opcodes, operands)
}

/// Applies `init_superabc`: descrambles `user1` (64 KB) into `gfx1` (64 KB).
#[must_use]
pub fn descramble_superabc_gfx(user1: &[u8]) -> Vec<u8> {
    let mut dest = vec![0u8; 0x10000];
    for (i, slot) in dest.iter_mut().enumerate() {
        // bitswap<24>(i, 23..17, 12,13,14,16,15, 11..0)
        let src_i = (i & !0x1F000)
            | (((i >> 12) & 1) << 16)
            | (((i >> 13) & 1) << 15)
            | (((i >> 14) & 1) << 14)
            | (((i >> 16) & 1) << 13)
            | (((i >> 15) & 1) << 12);
        *slot = user1.get(src_i).copied().unwrap_or(0);
    }
    dest
}

/// Applies `init_alibaba`: reorders Ali Baba mystery clock graphics in `gfx2`.
pub fn init_alibaba_gfx2(gfx2: &mut [u8]) {
    let len = gfx2.len();
    for i in 0..len {
        if (i & 0x3F) < 0x18 && i + 8 < len {
            gfx2[i] = gfx2[i + 8];
            gfx2[i + 8] = 0;
        }
    }
}

/// Applies `init_8bpm`: swaps D0 and D6 on `0x0000..0x8000`.
pub fn init_8bpm(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0x8000);
    for b in &mut maincpu[..lim] {
        *b = bitswap8(*b, 7, 0, 5, 4, 3, 2, 1, 6);
    }
}

/// Applies `init_porky`: swaps D0 and D4 on `0x0000..0x10000`.
pub fn init_porky(maincpu: &mut [u8]) {
    let lim = maincpu.len().min(0x10000);
    for b in &mut maincpu[..lim] {
        *b = bitswap8(*b, 7, 6, 5, 0, 3, 2, 1, 4);
    }
}

/// Applies `init_rocktrv2`: patches the two bad-dump checksum bytes at `0x7FFE` and `0x7FEE`.
pub fn init_rocktrv2(maincpu: &mut [u8]) {
    if maincpu.len() > 0x7FFE {
        maincpu[0x7FFE] = 0xA7;
        maincpu[0x7FEE] = 0x6D;
    }
}
