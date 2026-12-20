//! Tile and sprite decryption, and the pixels that come out of it.
//!
//! The games write the keys to the CRTC and the sprite chip as they start; here they are tables.
//! The ciphers are those that MAME's `seibu/seibuspi_v.cpp`, `seibu/seibuspi_m.cpp` and
//! `seibu/seibu_helper.cpp` (BSD-3-Clause; Ville Linde, hap, Nicola Salmoria) describe.

use cab_rom::LoadedRomSet;

/// Which sprite chip a cartridge or board has, with its cipher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteChip {
    /// SEI252: Senkyu, Viper Phase 1, Raiden Fighters.
    Sei252,
    /// RISE10: Raiden Fighters 2.
    Rise10,
    /// RISE11: Raiden Fighters Jet.
    Rise11,
}

impl SpriteChip {
    /// Told by the size of the set's sprite ROMs, which each chip has its own of.
    #[must_use]
    pub fn of(sprite_bytes: usize) -> Self {
        match sprite_bytes {
            0x180_0000 => Self::Rise11,
            0x120_0000 => Self::Rise10,
            _ => Self::Sei252,
        }
    }

    /// The tile cipher's three numbers: added to the tile code, the carry mask, and the mask of
    /// the result.
    fn tile_keys(self) -> [u32; 3] {
        match self {
            Self::Sei252 => [0x5a_3845, 0x77_cf5b, 0x13_78df],
            Self::Rise10 => [0x82_3146, 0x4d_e2f8, 0x15_7adc],
            Self::Rise11 => [0xae_a754, 0xfe_8530, 0xcc_b666],
        }
    }
}

/// Adds two numbers of `BITS` bits, where a bit carries into the next only if its bit of `carry`
/// is set; the top bit's carry goes around to bit 0.
#[inline(always)]
fn partial_sum<const BITS: u32>(a: u32, b: u32, carry: u32) -> u32 {
    let mask = (1u64 << BITS) - 1;
    // Where no carry leaves a bit, the sum is taken without the bit's own value, so that a carry
    // into it stays there.
    let sum = u64::from(a & carry) + u64::from(b & carry);
    let around = (sum >> BITS) as u32 & 1;
    (sum & mask) as u32 ^ ((a ^ b) & !carry & mask as u32) ^ around
}

/// A bit permutation of up to 48 bits, a table for each source byte.
struct Permutation<const BYTES: usize>([[u64; 256]; BYTES]);

impl<const BYTES: usize> Permutation<BYTES> {
    /// `from[n]` is the source bit of result bit `n`.
    fn new(from: &[u8]) -> Self {
        let mut tables = [[0; 256]; BYTES];
        for (to, &bit) in from.iter().enumerate() {
            let table = &mut tables[usize::from(bit / 8)];
            for (val, slot) in table.iter_mut().enumerate() {
                *slot |= ((val as u64 >> (bit % 8)) & 1) << to;
            }
        }
        Self(tables)
    }

    #[inline(always)]
    fn apply(&self, val: u64) -> u64 {
        let mut out = 0;
        for (n, table) in self.0.iter().enumerate() {
            out |= table[(val >> (8 * n)) as usize & 0xff];
        }
        out
    }
}

/// Bit `n` of the index in byte `n`: the 8 pixels of one bit plane.
const SPREAD: [u64; 256] = {
    let mut out = [0; 256];
    let mut val = 0;
    while val < 256 {
        let mut n = 0;
        while n < 8 {
            out[val] |= (((val >> n) & 1) as u64) << (8 * n);
            n += 1;
        }
        val += 1;
    }
    out
};

/// Eight pixels from their six planes, lowest first.
#[inline(always)]
fn pixels(planes: [u8; 6]) -> [u8; 8] {
    let mut out = 0;
    for (n, plane) in planes.into_iter().enumerate() {
        out |= SPREAD[usize::from(plane)] << n;
    }
    out.to_le_bytes()
}

/// Square tiles of `SIZE` pixels, a byte a pixel, with what each tile needs drawn.
#[derive(Debug, Default)]
pub struct Sheet<const PIXELS: usize> {
    pixels: Vec<u8>,
    /// Each tile's [`Cover`].
    cover: Vec<Cover>,
}

/// How much of a tile its transparent pen leaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cover {
    /// Nothing to draw.
    Empty,
    /// Both transparent and solid pixels.
    #[default]
    Mixed,
    /// No transparent pixel.
    Solid,
}

impl<const PIXELS: usize> Sheet<PIXELS> {
    fn new(pixels: Vec<u8>, transparent: u8) -> Self {
        let cover = pixels
            .as_chunks::<PIXELS>()
            .0
            .iter()
            .map(|tile| match tile.iter().filter(|&&p| p == transparent).count() {
                0 => Cover::Solid,
                n if n == PIXELS => Cover::Empty,
                _ => Cover::Mixed,
            })
            .collect();
        Self { pixels, cover }
    }

    /// Tiles in the sheet.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cover.len()
    }

    /// Whether the sheet has no tile.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cover.is_empty()
    }

    /// A tile's pixels and cover; a code past the end is an empty tile.
    #[inline(always)]
    #[must_use]
    pub fn tile(&self, code: usize) -> Option<(&[u8; PIXELS], Cover)> {
        let cover = *self.cover.get(code)?;
        if cover == Cover::Empty {
            return None;
        }
        Some((self.pixels.as_chunks::<PIXELS>().0.get(code)?, cover))
    }
}

/// The set's decoded graphics.
#[derive(Debug, Default)]
pub struct Graphics {
    /// 8x8 characters of 5 bits a pixel; pen 31 is transparent.
    pub chars: Sheet<64>,
    /// 16x16 background tiles of 6 bits a pixel; pen 63 is transparent.
    pub tiles: Sheet<256>,
    /// 16x16 sprite tiles of 6 bits a pixel; pen 63 is transparent.
    pub sprites: Sheet<256>,
}

impl Graphics {
    /// Decrypts and decodes a set's `chars`, `tiles` and `sprites`.
    #[must_use]
    pub fn new(set: &LoadedRomSet, chip: SpriteChip) -> Self {
        let region = |name| set.region(name).unwrap_or(&[]);
        let keys = chip.tile_keys();
        let chars = words24(&char_chips(set));
        let tiles = words24(&tile_chips(set));
        let sprites = region("sprites");
        let sprites = match chip {
            SpriteChip::Sei252 => sei252(sprites),
            SpriteChip::Rise10 => rise10(sprites),
            SpriteChip::Rise11 => rise11(sprites),
        };
        Self {
            chars: Sheet::new(tile_pixels(&chars, 4, 0x1f, keys), 31),
            tiles: Sheet::new(tile_pixels(&tiles, 6, 0x3f, keys), 63),
            sprites: Sheet::new(sprites, 63),
        }
    }
}

/// A part of a region of 24-bit words: a 16-bit chip and an 8-bit one, or three 8-bit ones.
enum Chips<'a> {
    Words(&'a [u8], &'a [u8]),
    Bytes([&'a [u8]; 3]),
}

fn char_chips(set: &LoadedRomSet) -> Vec<Chips<'_>> {
    let data = set.region("chars").unwrap_or(&[]);
    if data.len() < 0x3_0000 {
        return Vec::new();
    }
    let part = |n: usize| &data[n * 0x1_0000..(n + 1) * 0x1_0000];
    let wide =
        set.desc.regions.iter().find(|r| r.name == "chars").is_some_and(|r| r.entries.len() == 2);
    vec![if wide {
        Chips::Words(&data[..0x2_0000], part(2))
    } else {
        Chips::Bytes([part(0), part(1), part(2)])
    }]
}

fn tile_chips(set: &LoadedRomSet) -> Vec<Chips<'_>> {
    let data = set.region("tiles").unwrap_or(&[]);
    let Some(region) = set.desc.regions.iter().find(|r| r.name == "tiles") else {
        return Vec::new();
    };
    let chip = |n: usize| {
        let e = &region.entries[n];
        data.get(e.offset..e.offset + e.size).unwrap_or(&[])
    };
    (0..region.entries.len() / 2).map(|n| Chips::Words(chip(2 * n), chip(2 * n + 1))).collect()
}

/// The 24-bit words of `parts`, each part from its own 3/8 of the region on.
fn words24(parts: &[Chips<'_>]) -> Vec<u32> {
    let mut out = Vec::new();
    for part in parts {
        match part {
            Chips::Words(wide, narrow) => {
                out.extend(
                    wide.as_chunks::<2>()
                        .0
                        .iter()
                        .zip(*narrow)
                        .map(|(w, &b)| u32::from(w[1]) << 16 | u32::from(w[0]) << 8 | u32::from(b)),
                );
            }
            Chips::Bytes([a, b, c]) => {
                out.extend(
                    a.iter().zip(*b).zip(*c).map(|((&a, &b), &c)| {
                        u32::from(a) << 16 | u32::from(b) << 8 | u32::from(c)
                    }),
                );
            }
        }
    }
    out
}

/// Decrypts 24-bit words of four pixels each, of tiles of `1 << tile_shift` words.
fn tile_pixels(words: &[u32], tile_shift: u32, pen_mask: u8, keys: [u32; 3]) -> Vec<u8> {
    // Result bits 23 to 0 in the order of the cipher's description.
    const ORDER: [u8; 24] =
        [18, 19, 9, 5, 10, 17, 16, 20, 21, 22, 6, 11, 15, 14, 4, 23, 0, 1, 7, 8, 13, 12, 3, 2];
    let mut from = ORDER;
    from.reverse();
    let shuffle = Permutation::<3>::new(&from);
    let mut out = Vec::with_capacity(words.len() * 4);
    for (n, &word) in words.iter().enumerate() {
        let tile = (n as u32 >> tile_shift) & 0xfff;
        let word = shuffle.apply(u64::from(word)) as u32;
        let word = partial_sum::<24>(word, tile + keys[0], keys[1]) ^ keys[2];
        // Nibbles are planes, the highest first; a nibble's lowest bit is the leftmost pixel.
        let mut four = 0;
        for plane in 0..6 {
            four |= SPREAD[(word >> (4 * plane)) as usize & 15] << plane;
        }
        let four = (four as u32).to_le_bytes();
        out.extend(four.map(|p| p & pen_mask));
    }
    out
}

/// The sprite chips' three equal ROM banks as 16-bit words side by side.
fn banks(rom: &[u8]) -> impl Iterator<Item = [u16; 3]> + '_ {
    let size = rom.len() / 3;
    let (a, rest) = rom.split_at(size);
    let (b, c) = rest.split_at(size);
    let word = u16::from_le_bytes;
    a.as_chunks::<2>()
        .0
        .iter()
        .zip(b.as_chunks::<2>().0)
        .zip(c.as_chunks::<2>().0)
        .map(move |((&a, &b), &c)| [word(a), word(b), word(c)])
}

/// The SEI252's key table as the games write it: bits 0 to 3 pick a permutation, bits 4 to 14 are
/// added to the data.
#[rustfmt::skip]
const SEI252_KEYS: [u16; 256] = [
    0x3ad7, 0x54b1, 0x2d41, 0x8ca0, 0xa69b, 0x9018, 0x9db9, 0x6559,
    0xe9a7, 0xb087, 0x8a5e, 0x821c, 0xaafc, 0x2ae7, 0x557b, 0xcd80,
    0xcfee, 0x653e, 0x9b31, 0x7ab5, 0x8b2a, 0xbda8, 0x707a, 0x3c83,
    0xcbb7, 0x7157, 0x8226, 0x5c4a, 0x8bf2, 0x6397, 0x13e2, 0x3102,
    0x8093, 0x44cd, 0x5f2d, 0x7639, 0xa7a4, 0x9974, 0x5263, 0x8318,
    0xb78c, 0xa120, 0xafb4, 0x615f, 0x6e0b, 0x1d7d, 0x8c29, 0x4466,
    0x3f35, 0x794e, 0xaea6, 0x601c, 0xe478, 0xcf6e, 0x4ee3, 0xa009,
    0x4b99, 0x51d3, 0x3474, 0x3e4d, 0xe5b7, 0x9088, 0xb5c0, 0xba9f,
    0x5646, 0xa0af, 0x970b, 0xb14f, 0x8216, 0x2386, 0x496d, 0x9245,
    0x7e4c, 0xad5f, 0x89d9, 0xb801, 0xdf64, 0x8ca8, 0xe019, 0xde9b,
    0x6836, 0x70e2, 0x7dcd, 0x7ac1, 0x98ef, 0x71aa, 0x7d6f, 0x70bd,
    0x9e14, 0x75b6, 0x8153, 0xab6c, 0x1f85, 0x79cd, 0xb2a1, 0x934a,
    0x6f74, 0x37d7, 0xa05a, 0x6563, 0x1972, 0x2dcd, 0x7e59, 0x6a60,
    0x5163, 0x84c4, 0xc451, 0x8d80, 0x4287, 0x57e8, 0xacc9, 0x539d,
    0xbe71, 0xdb7c, 0x9424, 0xb224, 0xcc0f, 0xe3dd, 0xb79c, 0x461e,
    0x96a9, 0x4c7c, 0x5443, 0x6b2b, 0x3cdc, 0xbee8, 0x2602, 0x3282,
    0x7f9c, 0x59c3, 0xc69a, 0x39f4, 0x5138, 0xb7ca, 0x6ca7, 0x62e7,
    0xc455, 0x56cf, 0x8a9a, 0x695c, 0x5af2, 0xdebf, 0x4dbb, 0xdaec,
    0xb564, 0xc89c, 0x7d2d, 0x6dc3, 0xa15a, 0x6584, 0xb8ea, 0xb7ac,
    0x88d8, 0xc5aa, 0x98c5, 0xc506, 0xc13c, 0x7f59, 0xab65, 0x8fc8,
    0x3a3c, 0xd5f6, 0x554d, 0x5682, 0x8ce7, 0x40fc, 0x8fd7, 0x535c,
    0x6aa0, 0x52fe, 0x8834, 0x5316, 0x6c27, 0x80a9, 0x9e6f, 0x2c08,
    0x4092, 0xc7c1, 0xc468, 0x9520, 0xbc4d, 0xb621, 0x3cdb, 0xdce8,
    0x481f, 0xd0bd, 0x3a57, 0x807e, 0x3025, 0x5aa0, 0x5e49, 0xa29b,
    0xd2d6, 0x7bee, 0x97f0, 0xe28e, 0x2fff, 0x48e4, 0x6367, 0x933f,
    0x57c5, 0x28d4, 0x68a0, 0xd22e, 0x39a6, 0x9d2b, 0x7a64, 0x7e72,
    0x5379, 0xe86c, 0x7554, 0x8fbb, 0xc06a, 0x9533, 0x7eec, 0x4d52,
    0xa800, 0x5d35, 0xa47d, 0xe515, 0x8d19, 0x703b, 0x5a2e, 0x627c,
    0x7cea, 0x1b2c, 0x5a05, 0x8598, 0x9e00, 0xcf01, 0x62d9, 0x7a10,
    0x1f42, 0x87ce, 0x575d, 0x6e23, 0x86ef, 0x93c2, 0x3d1a, 0x89aa,
    0xe199, 0xba1d, 0x1b72, 0x4513, 0x5131, 0xc23c, 0xba9f, 0xa069,
    0xfbfb, 0xda92, 0x42b2, 0x3a48, 0xdb96, 0x5fad, 0xba96, 0xc6eb,
];

/// The SEI252's sixteen permutations of one bank's word, bit 15 first.
#[rustfmt::skip]
const SEI252_ORDERS: [[u8; 16]; 16] = [
    [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
    [7, 6, 5, 14, 0, 15, 4, 3, 2, 8, 9, 10, 11, 12, 13, 1],
    [9, 15, 14, 13, 12, 0, 1, 2, 10, 8, 7, 6, 5, 4, 3, 11],
    [5, 4, 3, 2, 9, 14, 13, 12, 11, 6, 7, 8, 1, 15, 0, 10],
    [12, 11, 0, 7, 8, 5, 6, 15, 10, 13, 14, 1, 2, 3, 4, 9],
    [14, 0, 1, 2, 3, 9, 8, 7, 15, 5, 6, 13, 12, 11, 10, 4],
    [13, 12, 11, 10, 2, 7, 8, 9, 0, 14, 15, 3, 4, 5, 6, 1],
    [2, 9, 10, 11, 12, 7, 6, 5, 14, 3, 4, 0, 15, 1, 8, 13],
    [8, 7, 4, 3, 2, 13, 12, 11, 0, 9, 10, 14, 15, 6, 5, 1],
    [3, 2, 10, 11, 12, 5, 14, 0, 1, 4, 15, 6, 7, 8, 9, 13],
    [2, 10, 6, 5, 4, 14, 13, 12, 11, 1, 0, 15, 9, 8, 7, 3],
    [12, 11, 8, 1, 15, 3, 2, 9, 10, 13, 14, 4, 5, 6, 7, 0],
    [8, 7, 0, 11, 12, 5, 6, 15, 14, 9, 10, 1, 2, 3, 4, 13],
    [3, 2, 1, 0, 14, 9, 8, 7, 6, 4, 15, 13, 12, 11, 10, 5],
    [2, 10, 11, 12, 13, 7, 8, 9, 15, 1, 0, 3, 4, 5, 6, 14],
    [12, 11, 10, 9, 2, 7, 6, 5, 4, 13, 14, 0, 15, 1, 8, 3],
];

/// Which word's bit each bit of the SEI252's two sums comes from: 0 to 15 the first bank's, 16 to
/// 31 the second's, 32 to 47 the third's (after its permutation). 16 bits for planes 4 and 5, then
/// 32 for planes 0 to 3.
#[rustfmt::skip]
const SEI252_BITS: [u8; 48] = [
    4, 39, 38, 28, 19, 10, 1, 46, 34, 25, 16, 7, 44, 31, 22, 13,
    5, 32, 37, 29, 20, 11, 2, 41, 35, 24, 15, 6, 43, 30, 21, 12,
    3, 40, 47, 27, 18, 9, 0, 42, 33, 26, 17, 8, 45, 36, 23, 14,
];

/// What the SEI252 adds to each of the 48 bits: 0 to 10 a key bit, 20 and up that bit of the
/// address less 20.
#[rustfmt::skip]
const SEI252_ADDS: [u8; 48] = [
    31, 30, 10, 5, 4, 31, 31, 7, 6, 1, 0, 31, 9, 8, 3, 2,
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 30, 31, 31, 31, 31,
    31, 7, 31, 6, 31, 5, 31, 4, 30, 3, 10, 2, 9, 1, 8, 0,
];

fn sei252(rom: &[u8]) -> Vec<u8> {
    let gather = Permutation::<6>::new(&SEI252_BITS);
    let orders = SEI252_ORDERS.map(|mut order| {
        order.reverse();
        Permutation::<2>::new(&order)
    });
    let mut out = Vec::with_capacity(rom.len() / 3 * 4);
    let mut add = 0u64;
    let mut order = &orders[0];
    for (n, [a, b, c]) in banks(rom).enumerate() {
        let addr = (n >> 8) as u32;
        if n & 0xff == 0 {
            let entry = SEI252_KEYS[addr as usize & 0xff];
            order = &orders[usize::from(entry & 15)];
            let key = |table: u32| {
                let other = 8 + ((table & 0xc) >> 2);
                ((u32::from(entry) >> 4 >> table) ^ (addr >> other)) & 1
            };
            add = 0;
            for (bit, &from) in SEI252_ADDS.iter().enumerate() {
                let from = u32::from(from);
                let on = if from < 20 { key(from) } else { (addr >> (from - 20)) & 1 };
                add |= u64::from(on) << bit;
            }
        }
        let c = order.apply(u64::from(c));
        let all = gather.apply(u64::from(a) | u64::from(b) << 16 | c << 32);
        let high = partial_sum::<16>(all as u16 as u32, add as u16 as u32, 0x3a59) ^ 0x843a;
        let low =
            partial_sum::<32>((all >> 16) as u32, (add >> 16) as u32, 0x28d4_9cac) ^ 0xc8e2_9f84;
        for x in 0..8 {
            out.push((low >> (4 * x) & 15 | (high >> (2 * x) & 3) << 4) as u8);
        }
    }
    out
}

/// Puts a tile's 32 words of 8 pixels, the left half's 16 rows first, in row order.
fn weave(words: impl Iterator<Item = [u8; 8]>, len: usize) -> Vec<u8> {
    let mut out = vec![0; len * 8];
    let (slots, _) = out.as_chunks_mut::<8>();
    for (n, word) in words.enumerate() {
        let k = n & 31;
        let to = if k < 16 { 2 * k } else { 2 * (k - 16) + 1 };
        slots[(n & !31) + to] = word;
    }
    out
}

fn rise10(rom: &[u8]) -> Vec<u8> {
    const ORDER: [u8; 32] = [
        23, 13, 24, 4, 16, 12, 25, 30, 3, 5, 29, 17, 14, 22, 2, 11, 27, 6, 15, 21, 1, 28, 10, 20,
        7, 31, 26, 0, 18, 9, 19, 8,
    ];
    let mut from = ORDER;
    from.reverse();
    let shuffle = Permutation::<4>::new(&from);
    let words = banks(rom).map(|[a, b, c]| {
        let high = partial_sum::<16>(u32::from(a), 0xabcb, 0x55aa) ^ 0x6699;
        let low = shuffle.apply(u64::from(c) | u64::from(b) << 16) as u32;
        let low = partial_sum::<32>(low, 0x6543_21d9 ^ 0x42, 0x1d46_3748) ^ 0x0ca3_52a9;
        let [p0, p1, p2, p3] = low.to_le_bytes();
        let [p4, p5, ..] = high.to_le_bytes();
        pixels([p0, p1, p2, p3, p4, p5])
    });
    weave(words, rom.len() / 6)
}

/// Which bit of the three banks' words (as in [`SEI252_BITS`]) each bit of the RISE11's two 24-bit
/// sums comes from: planes 3 to 5, then planes 0 to 2.
#[rustfmt::skip]
const RISE11_BITS: [u8; 48] = [
    27, 6, 44, 35, 28, 46, 36, 11, 12, 2, 21, 9, 33, 18, 26, 37,
    3, 23, 15, 41, 29, 4, 34, 16, 14, 1, 13, 32, 7, 30, 20, 25,
    40, 17, 39, 22, 0, 43, 24, 45, 8, 42, 38, 10, 31, 19, 5, 47,
];

fn rise11(rom: &[u8]) -> Vec<u8> {
    let gather = Permutation::<6>::new(&RISE11_BITS);
    let words = banks(rom).enumerate().map(|(n, [a, b, c])| {
        let all = gather.apply(u64::from(a) | u64::from(b) << 16 | u64::from(c) << 32);
        let high = partial_sum::<32>(all as u32 & 0xff_ffff, 0xab_cb64, 0x55_aadd) ^ 0xab_6a4c;
        let low =
            partial_sum::<24>((all >> 24) as u32, n as u32 & 0xff_ffff, 0xd6_375b) ^ 0x8b_f23b;
        let [p0, p1, p2, _] = low.to_le_bytes();
        let [p3, p4, p5, _] = high.to_le_bytes();
        pixels([p0, p1, p2, p3, p4, p5])
    });
    weave(words, rom.len() / 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sum bit by bit, as the cipher is described.
    fn slow_sum(a: u32, b: u32, mask: u32, bits: u32) -> u32 {
        let (mut out, mut carry) = (0, 0);
        for n in 0..bits {
            let bit = (a >> n & 1) + (b >> n & 1) + carry;
            out |= (bit & 1) << n;
            carry = if mask >> n & 1 != 0 { bit >> 1 } else { 0 };
        }
        out ^ carry
    }

    #[test]
    fn the_partial_sum_is_the_bit_by_bit_one() {
        let mut x = 0x1234_5678u32;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        };
        for _ in 0..20_000 {
            let (a, b, m) = (next(), next(), next());
            let (a24, b24, m24) = (a & 0xff_ffff, b & 0xff_ffff, m & 0xff_ffff);
            assert_eq!(partial_sum::<24>(a24, b24, m24), slow_sum(a24, b24, m24, 24));
            assert_eq!(partial_sum::<32>(a, b, m), slow_sum(a, b, m, 32));
        }
    }

    #[test]
    fn the_bit_tables_use_each_rom_bit_once() {
        for table in [SEI252_BITS, RISE11_BITS] {
            let mut seen = 0u64;
            for bit in table {
                seen |= 1 << bit;
            }
            assert_eq!(seen, (1 << 48) - 1);
        }
        for order in SEI252_ORDERS {
            assert_eq!(order.iter().fold(0u32, |acc, &b| acc | 1 << b), 0xffff);
        }
    }

    #[test]
    fn weaving_puts_left_and_right_halves_side_by_side() {
        let out = weave((0..32).map(|n| [n; 8]), 32);
        assert_eq!(out[0..16], [[0; 8], [16; 8]].concat());
        assert_eq!(out[240..256], [[15; 8], [31; 8]].concat());
    }
}
