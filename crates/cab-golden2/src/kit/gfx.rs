//! Graphics ROMs turned into pixels, and colours from PROMs through resistors.

use super::Rgba;

/// Decodes `count` pictures of `W` by `H` pixels, a byte a pixel. `planes` are the bit offsets of
/// the planes in `rom`, the most significant first; `xs` and `ys` those of each column and row;
/// `stride` those of each picture. Bit 0 of a byte's offset is its most significant.
pub fn decode<const N: usize>(
    rom: &[u8],
    count: usize,
    planes: &[usize],
    xs: &[usize],
    ys: &[usize],
    stride: usize,
) -> Vec<[u8; N]> {
    assert_eq!(xs.len() * ys.len(), N);
    (0..count)
        .map(|n| {
            let mut out = [0; N];
            for (p, &plane) in planes.iter().rev().enumerate() {
                for (y, &dy) in ys.iter().enumerate() {
                    for (x, &dx) in xs.iter().enumerate() {
                        let bit = n * stride + plane + dy + dx;
                        let on = rom.get(bit >> 3).is_some_and(|b| b >> (7 - (bit & 7)) & 1 != 0);
                        out[y * xs.len() + x] |= u8::from(on) << p;
                    }
                }
            }
            out
        })
        .collect()
}

/// The eight colours of three bits: bit 0 is red, 1 green and 2 blue.
pub const RGB3: [Rgba; 8] = {
    let mut out = [[0, 0, 0, 255]; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = [
            if i & 1 != 0 { 255 } else { 0 },
            if i & 2 != 0 { 255 } else { 0 },
            if i & 4 != 0 { 255 } else { 0 },
            255,
        ];
        i += 1;
    }
    out
};

/// The eight colours of three bits: bit 0 is blue, 1 green and 2 red.
pub const BGR3: [Rgba; 8] = {
    let mut out = RGB3;
    let mut i = 0;
    while i < 8 {
        let c = RGB3[i];
        out[i] = [c[2], c[1], c[0], 255];
        i += 1;
    }
    out
};

/// A colour of eight bits, red lowest, through resistors of 1000, 470 and 220 ohms; `blue` has the
/// levels of the last two bits.
pub const fn rgb332(v: u8, blue: [u8; 2]) -> Rgba {
    const fn three(v: u8) -> u8 {
        (v & 1) * 0x21 + (v >> 1 & 1) * 0x47 + (v >> 2 & 1) * 0x97
    }
    [three(v), three(v >> 3), (v >> 6 & 1) * blue[0] + (v >> 7) * blue[1], 255]
}

/// Blue through the second and the third of the resistors, and through 470 and 220 ohms alone.
pub const BLUE: [[u8; 2]; 2] = [[0x47, 0x97], [0x52, 0xAD]];

/// `n` offsets from `from`, a bit apart.
pub fn bits(from: usize, n: usize) -> Vec<usize> {
    (from..from + n).collect()
}

/// The offsets of `n` lines a byte apart from each of `blocks`, in bytes.
pub fn lines(blocks: &[usize], n: usize) -> Vec<usize> {
    blocks.iter().flat_map(|b| (0..n).map(move |y| (b + y) * 8)).collect()
}

/// The offsets of `n` dots from the start of each byte in `bytes`.
pub fn dots(bytes: &[usize], n: usize) -> Vec<usize> {
    bytes.iter().flat_map(|b| bits(b * 8, n)).collect()
}
