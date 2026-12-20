//! The security chips 315-0062 to 315-0082 on the G80's CPU board: they change the low byte of the
//! address that `LD (nn),A` writes to, by two address lines of the instruction.
//!
//! Ported from MAME 0.289's `src/mame/sega/segag80_m.cpp` (`BSD-3-Clause`, Aaron Giles and Mike
//! Balfour).

/// Which chip a game's CPU board has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip {
    /// 315-0062.
    S62,
    /// 315-0063.
    S63,
    /// 315-0064.
    S64,
    /// 315-0070.
    S70,
    /// 315-0076.
    S76,
    /// 315-0082.
    S82,
    /// None.
    Open,
}

/// The four ways a chip turns the low byte of an address around.
const fn a(b: u8) -> u8 {
    b
}

const fn b(b: u8) -> u8 {
    (b & 0x03) | (b & 0x80) >> 1 | (b & 0x60) >> 3 | (!b & 0x10) | (b & 0x08) << 2 | (b & 0x04) << 5
}

const fn c(b: u8) -> u8 {
    (b & 0x03)
        | (b & 0x80) >> 4
        | (!b & 0x40) >> 1
        | (b & 0x20) >> 1
        | (b & 0x10) >> 2
        | (b & 0x08) << 3
        | (b & 0x04) << 5
}

const fn d(b: u8) -> u8 {
    (b & 0x23) | (b & 0xC0) >> 4 | (b & 0x10) << 2 | (b & 0x08) << 1 | (!b & 0x04) << 5
}

impl Chip {
    /// The low byte that a write by the instruction at `pc` goes to, when it names `low`.
    #[must_use]
    pub fn low(self, pc: u16, low: u8) -> u8 {
        type Ways = [fn(u8) -> u8; 4];
        let (first, second, ways): (_, _, Ways) = match self {
            Self::S62 => (1, 0, [d, c, b, a]),
            Self::S63 => (3, 0, [d, c, b, a]),
            Self::S64 => (1, 0, [a, b, c, d]),
            Self::S70 => (3, 0, [b, a, d, c]),
            Self::S76 => (3, 0, [a, b, c, d]),
            Self::S82 => (4, 0, [a, b, c, d]),
            Self::Open => return low,
        };
        ways[usize::from((pc >> first & 1) << 1 | (pc >> second & 1))](low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_around_keeps_all_addresses_apart() {
        for chip in [Chip::S62, Chip::S63, Chip::S64, Chip::S70, Chip::S76, Chip::S82] {
            for pc in 0..32 {
                let mut seen = [false; 256];
                for low in 0..=255u8 {
                    seen[usize::from(chip.low(pc, low))] = true;
                }
                assert!(seen.iter().all(|s| *s), "{chip:?} {pc:X}");
            }
        }
    }

    #[test]
    fn each_chip_leaves_the_address_alone_at_its_own_place() {
        for (chip, pc) in [
            (Chip::S62, 3),
            (Chip::S63, 9),
            (Chip::S64, 0),
            (Chip::S70, 1),
            (Chip::S76, 0),
            (Chip::S82, 0),
        ] {
            assert!((0..=255).all(|l| chip.low(pc, l) == l));
        }
        assert_eq!(Chip::S64.low(1, 0x00), 0x10);
        assert_eq!(Chip::S64.low(2, 0x00), 0x20);
        assert_eq!(Chip::S64.low(3, 0x00), 0x80);
    }
}
