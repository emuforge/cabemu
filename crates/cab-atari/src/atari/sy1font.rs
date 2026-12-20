//! The characters of our own System 1 motherboard: small ones of 8 by 8 pixels, drawn for cabemu in
//! `sy1font.txt`, and large ones of 16 by 16 made from them.
//!
//! The tile of a small character is its ASCII code; tile 0 is empty. `@` is the copyright sign and
//! a backquote is one half, as the games' texts use them. A large character is two tiles high, and
//! two wide but for some punctuation.

/// Eight characters a line of blocks, from the space on.
const SMALL: &str = include_str!("sy1font.txt");

/// The large characters, in the order of their tiles; those after [`WIDE`] are one tile wide.
const LARGE: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ? \"$%&()*+-/<=>;!#:.,_'";
const WIDE: usize = 50;
/// The first tile of the large ones.
const FIRST: u16 = 0x100;
/// The tile that Peter Pack Rat puts up for each life, and what stands there: the last character.
/// The large ones leave it out.
const LIFE: usize = 0x175;
const BEFORE_LIFE: usize = (LIFE - FIRST as usize) / 4;
/// Pieces of a frame that Road Runner puts around its seed meter: the left and the right side, the
/// two lower corners, and the lower side.
const FRAME: [(u8, u8, u8); 5] =
    [(0x5B, 0x0F, 8), (0x5D, 0xF0, 8), (0xFE, 0x0F, 4), (0x7E, 0xF0, 4), (0xDD, 0xFF, 4)];
/// What Marble Madness puts above and below its score and time: more of the ground they stand on.
const ABOVE: u8 = b'_';
const BELOW: u8 = b'^';

/// The character ROM's bytes.
pub const SIZE: usize = 0x2000;

/// The pen that the cartridges' colours make the brightest, and the one that stands against it (light
/// on the dark ones, dark on the others): a large character's edge.
const INK: u8 = 3;
const EDGE: u8 = 1;

/// The 8 by 8 bits of character `c`.
fn small(c: u8) -> [u8; 8] {
    let n = usize::from(c.clamp(b' ', 0x7F) - b' ');
    let mut lines = SMALL.lines().skip(n / 8 * 8);
    std::array::from_fn(|_| {
        let line = lines.next().unwrap_or("").as_bytes();
        (0..8).fold(0, |v, x| v << 1 | u8::from(line.get(n % 8 * 8 + x) == Some(&b'#')))
    })
}

/// A small character at twice its size: corners between two strokes are filled, so that slopes stay
/// slopes.
fn double(s: [u8; 8]) -> [u16; 16] {
    let on = |x: i32, y: i32| {
        (0..8).contains(&x) && (0..8).contains(&y) && s[y as usize] >> (7 - x) & 1 != 0
    };
    std::array::from_fn(|row| {
        let (y, dy) = (row as i32 / 2, row as i32 % 2 * 2 - 1);
        (0..16).fold(0, |v, column: i32| {
            let (x, dx) = (column / 2, column % 2 * 2 - 1);
            let (side, above) = (on(x + dx, y), on(x, y + dy));
            let slope = side == above && side != on(x - dx, y) && above != on(x, y - dy);
            v << 1 | u16::from(if slope { side } else { on(x, y) })
        })
    })
}

/// Where a large character's tiles are, and whether it is two tiles wide.
#[must_use]
pub fn large(c: u8) -> (u16, bool) {
    let n = LARGE.iter().position(|&l| l == c.to_ascii_uppercase()).unwrap_or(37);
    if n < WIDE {
        (FIRST + (n + usize::from(n >= BEFORE_LIFE)) as u16 * 4, true)
    } else {
        (FIRST + (WIDE as u16 + 1) * 4 + (n - WIDE) as u16 * 2, false)
    }
}

/// Adds 8 rows of pen `pen` to tile `tile` of the ROM, whose two planes are halves of its bytes.
fn put(rom: &mut [u8], tile: usize, rows: impl Iterator<Item = u8>, pen: u8) {
    for (y, bits) in rows.enumerate() {
        for (half, b) in [(0, bits >> 4), (1, bits & 15)] {
            let high = if pen & 2 != 0 { b << 4 } else { 0 };
            rom[tile * 16 + y * 2 + half] |= high | if pen & 1 != 0 { b } else { 0 };
        }
    }
}

/// What is next to the body of a large character, on any side, and not in it.
fn edge(body: &[u16; 16]) -> [u16; 16] {
    let wide = body.map(|r| r | r << 1 | r >> 1);
    std::array::from_fn(|y| {
        let above = if y > 0 { wide[y - 1] } else { 0 };
        (above | wide[y] | wide.get(y + 1).copied().unwrap_or(0)) & !body[y]
    })
}

/// The character ROM.
#[must_use]
pub fn rom() -> Vec<u8> {
    let mut rom = vec![0; SIZE];
    for c in b'!'..0x7F {
        if FRAME.iter().all(|f| f.0 != c) && c != ABOVE && c != BELOW {
            put(&mut rom, usize::from(c), small(c).into_iter(), INK);
        }
    }
    for (c, bits, rows) in FRAME {
        put(&mut rom, usize::from(c), (0..rows).map(|_| bits), INK);
    }
    put(&mut rom, LIFE, small(0x7F).into_iter(), INK);
    put(&mut rom, usize::from(ABOVE), [0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF].into_iter(), EDGE);
    put(&mut rom, usize::from(BELOW), [0xFF; 4].into_iter(), EDGE);
    for &c in LARGE {
        let (tile, wide) = large(c);
        // Among them the line is a narrow space.
        let s = if c == b'_' { [0; 8] } else { small(c) };
        // A pixel from the corner, so that the edge has room.
        let body: [u16; 16] = if wide {
            let d = double(s);
            std::array::from_fn(|y| if y > 0 { d[y - 1] >> 1 } else { 0 })
        } else {
            std::array::from_fn(|y| if y > 0 { u16::from(s[(y - 1) / 2]) << 8 } else { 0 })
        };
        let width = 1 + usize::from(wide);
        for (rows, pen) in [(body, INK), (edge(&body), EDGE)] {
            for (n, rows) in rows.chunks(8).enumerate() {
                for x in 0..width {
                    let part = rows.iter().map(|r| (r >> (8 - x * 8)) as u8);
                    put(&mut rom, usize::from(tile) + n * width + x, part, pen);
                }
            }
        }
    }
    rom
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_is_there_and_no_two_are_the_same() {
        assert_eq!(SMALL.lines().count(), 96);
        assert!(SMALL.lines().all(|l| l.len() == 64));
        let all: std::collections::BTreeSet<_> = (b' '..=0x7F).map(small).collect();
        assert_eq!(all.len(), 96);
        assert_eq!(small(b' '), [0; 8]);
    }

    #[test]
    fn large_characters_do_not_share_their_tiles() {
        let mut used = std::collections::BTreeSet::new();
        for &c in LARGE {
            let (tile, wide) = large(c);
            for t in tile..tile + if wide { 4 } else { 2 } {
                assert!((FIRST..0x200).contains(&t) && usize::from(t) != LIFE && used.insert(t));
            }
        }
        assert_eq!(large(b'a'), large(b'A'));
        assert_eq!(large(b'!').1, false);
    }

    #[test]
    fn a_doubled_slope_stays_a_slope() {
        let d = double([0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01]);
        assert!((1..15).all(|y| d[y].count_ones() >= 2 && d[y] & d[y + 1] != 0));
    }
}
