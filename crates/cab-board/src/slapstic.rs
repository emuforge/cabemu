//! Atari's slapstic (137412-101 to -118): a chip on the address bus that chooses which of four
//! banks of the protected ROM the processor sees, switched by secret sequences of accesses.
//!
//! Ported from MAME 0.289's `atari/slapstic.cpp` (BSD-3-Clause, Aaron Giles): the sequences of
//! each chip and the states they go through.

use forge_state::{StateIo, Stateful, state_enum};

/// A test of the chip's address lines: the bits that count, and their values.
type Test = (u16, u16);

/// No address passes it.
const NEVER: Test = (0, 1);

/// What makes one chip different from the next.
#[derive(Debug)]
struct Chip {
    start: u8,
    bank: [u16; 4],
    /// The alternate sequence, and how far the bank number is above the address's lowest bit.
    alt: [Test; 4],
    alt_shift: u8,
    /// Chips 101 to 110: start and load, the four one-bit changes, and the end.
    bit: [Test; 7],
    /// Chips 111 to 118: start, load, add 1, add 2 and the end.
    add: [Test; 5],
}

const NO_BIT: [Test; 7] = [NEVER; 7];
const NO_ADD: [Test; 5] = [NEVER; 5];

/// The chips cabemu's boards have.
static CHIPS: &[(u8, Chip)] = &[
    (
        101,
        Chip {
            start: 3,
            bank: [0x0080, 0x0090, 0x00A0, 0x00B0],
            alt: [(0x1F00, 0x1E00), (0x1FFF, 0x1FFF), (0x1FFC, 0x1B5C), (0x1FCF, 0x0080)],
            alt_shift: 0,
            bit: [
                (0x1FF0, 0x1540),
                (0x1FCF, 0x0080),
                (0x1FF3, 0x1540),
                (0x1FF3, 0x1541),
                (0x1FF3, 0x1542),
                (0x1FF3, 0x1543),
                (0x1FF8, 0x1550),
            ],
            add: NO_ADD,
        },
    ),
    (
        103,
        Chip {
            start: 3,
            bank: [0x0040, 0x0050, 0x0060, 0x0070],
            alt: [(0x007F, 0x002D), (0x3FFF, 0x3D14), (0x3FFC, 0x3D24), (0x3FCF, 0x0040)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x34C0),
                (0x3FCF, 0x0040),
                (0x3FF3, 0x34C0),
                (0x3FF3, 0x34C1),
                (0x3FF3, 0x34C2),
                (0x3FF3, 0x34C3),
                (0x3FF8, 0x34D0),
            ],
            add: NO_ADD,
        },
    ),
    (
        104,
        Chip {
            start: 3,
            bank: [0x0020, 0x0028, 0x0030, 0x0038],
            alt: [(0x007F, 0x0069), (0x3FFF, 0x3735), (0x3FFC, 0x3764), (0x3FE7, 0x0020)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x3D90),
                (0x3FE7, 0x0020),
                (0x3FF3, 0x3D90),
                (0x3FF3, 0x3D91),
                (0x3FF3, 0x3D92),
                (0x3FF3, 0x3D93),
                (0x3FF8, 0x3DA0),
            ],
            add: NO_ADD,
        },
    ),
    (
        105,
        Chip {
            start: 3,
            bank: [0x0010, 0x0014, 0x0018, 0x001C],
            alt: [(0x007F, 0x003D), (0x3FFF, 0x0092), (0x3FFC, 0x00A4), (0x3FF3, 0x0010)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x35B0),
                (0x3FF3, 0x0010),
                (0x3FF3, 0x35B0),
                (0x3FF3, 0x35B1),
                (0x3FF3, 0x35B2),
                (0x3FF3, 0x35B3),
                (0x3FF8, 0x35C0),
            ],
            add: NO_ADD,
        },
    ),
    (
        106,
        Chip {
            start: 3,
            bank: [0x0008, 0x000A, 0x000C, 0x000E],
            alt: [(0x007F, 0x002B), (0x3FFF, 0x0052), (0x3FFC, 0x0064), (0x3FF9, 0x0008)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x3DA0),
                (0x3FF9, 0x0008),
                (0x3FF3, 0x3DA0),
                (0x3FF3, 0x3DA1),
                (0x3FF3, 0x3DA2),
                (0x3FF3, 0x3DA3),
                (0x3FF8, 0x3DB0),
            ],
            add: NO_ADD,
        },
    ),
    (
        107,
        Chip {
            start: 3,
            bank: [0x0018, 0x001A, 0x001C, 0x001E],
            alt: [(0x007F, 0x006B), (0x3FFF, 0x3D52), (0x3FFC, 0x3D64), (0x3FF9, 0x0018)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x00A0),
                (0x3FF9, 0x0018),
                (0x3FF3, 0x00A0),
                (0x3FF3, 0x00A1),
                (0x3FF3, 0x00A2),
                (0x3FF3, 0x00A3),
                (0x3FF8, 0x00B0),
            ],
            add: NO_ADD,
        },
    ),
    (
        108,
        Chip {
            start: 3,
            bank: [0x0028, 0x002A, 0x002C, 0x002E],
            alt: [(0x007F, 0x001F), (0x3FFF, 0x3772), (0x3FFC, 0x3764), (0x3FF9, 0x0028)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x0060),
                (0x3FF9, 0x0028),
                (0x3FF3, 0x0060),
                (0x3FF3, 0x0061),
                (0x3FF3, 0x0062),
                (0x3FF3, 0x0063),
                (0x3FF8, 0x0070),
            ],
            add: NO_ADD,
        },
    ),
    (
        109,
        Chip {
            start: 3,
            bank: [0x0008, 0x000A, 0x000C, 0x000E],
            alt: [(0x007F, 0x002B), (0x3FFF, 0x0052), (0x3FFC, 0x0064), (0x3FF9, 0x0008)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x3DA0),
                (0x3FF9, 0x0008),
                (0x3FF3, 0x3DA0),
                (0x3FF3, 0x3DA1),
                (0x3FF3, 0x3DA2),
                (0x3FF3, 0x3DA3),
                (0x3FF8, 0x3DB0),
            ],
            add: NO_ADD,
        },
    ),
    (
        110,
        Chip {
            start: 3,
            bank: [0x0040, 0x0050, 0x0060, 0x0070],
            alt: [(0x007F, 0x002D), (0x3FFF, 0x3D14), (0x3FFC, 0x3D24), (0x3FCF, 0x0040)],
            alt_shift: 0,
            bit: [
                (0x3FF0, 0x34C0),
                (0x3FCF, 0x0040),
                (0x3FF3, 0x34C0),
                (0x3FF3, 0x34C1),
                (0x3FF3, 0x34C2),
                (0x3FF3, 0x34C3),
                (0x3FF8, 0x34D0),
            ],
            add: NO_ADD,
        },
    ),
    (
        111,
        Chip {
            start: 0,
            bank: [0x0042, 0x0052, 0x0062, 0x0072],
            alt: [(0x007F, 0x000A), (0x3FFF, 0x28A4), (0x0784, 0x0080), (0x3FCF, 0x0042)],
            alt_shift: 0,
            bit: NO_BIT,
            add: [
                (0x3FFF, 0x00A1),
                (0x3FFF, 0x00A2),
                (0x3C4F, 0x284D),
                (0x3A5F, 0x285D),
                (0x3FF8, 0x2800),
            ],
        },
    ),
    (
        112,
        Chip {
            start: 0,
            bank: [0x002C, 0x003C, 0x006C, 0x007C],
            alt: [(0x007F, 0x0014), (0x3FFF, 0x29A0), (0x0073, 0x0010), (0x3FAF, 0x002C)],
            alt_shift: 2,
            bit: NO_BIT,
            add: [
                (0x3FFF, 0x2DCE),
                (0x3FFF, 0x2DCF),
                (0x3DEF, 0x15E2),
                (0x3FBF, 0x15A2),
                (0x3FFC, 0x1450),
            ],
        },
    ),
    (
        113,
        Chip {
            start: 0,
            bank: [0x0008, 0x0018, 0x0028, 0x0038],
            alt: [(0x007F, 0x0059), (0x3FFF, 0x11A5), (0x0860, 0x0800), (0x3FCF, 0x0008)],
            alt_shift: 3,
            bit: NO_BIT,
            add: [
                (0x3FFF, 0x049B),
                (0x3FFF, 0x049C),
                (0x3FCF, 0x3EC7),
                (0x3EDF, 0x3ED7),
                (0x3FFF, 0x3FB2),
            ],
        },
    ),
    (
        114,
        Chip {
            start: 0,
            bank: [0x0040, 0x0048, 0x0050, 0x0058],
            alt: [(0x007F, 0x0016), (0x3FFF, 0x24DE), (0x3871, 0x0000), (0x3FE7, 0x0040)],
            alt_shift: 1,
            bit: NO_BIT,
            add: [
                (0x3FFF, 0x0AB7),
                (0x3FFF, 0x0AB8),
                (0x3F63, 0x0D40),
                (0x3FD9, 0x0DC8),
                (0x3FFF, 0x0AB0),
            ],
        },
    ),
    (
        116,
        Chip {
            start: 0,
            bank: [0x0044, 0x004C, 0x0054, 0x005C],
            alt: [(0x007F, 0x0069), (0x3FFF, 0x2BAB), (0x387C, 0x0808), (0x3FE7, 0x0044)],
            alt_shift: 0,
            bit: NO_BIT,
            add: [
                (0x3FFF, 0x3F7C),
                (0x3FFF, 0x3F7D),
                (0x3DB2, 0x3C12),
                (0x3FE3, 0x3E43),
                (0x3FFF, 0x2BA8),
            ],
        },
    ),
    (
        118,
        Chip {
            start: 0,
            bank: [0x0014, 0x0034, 0x0054, 0x0074],
            alt: [(0x007F, 0x0002), (0x3FFF, 0x1950), (0x0067, 0x0020), (0x3F9F, 0x0014)],
            alt_shift: 3,
            bit: NO_BIT,
            add: [
                (0x3FFF, 0x1958),
                (0x3FFF, 0x1959),
                (0x3F73, 0x3052),
                (0x3F67, 0x3042),
                (0x3FF8, 0x30E0),
            ],
        },
    ),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Idle,
    Active,
    AltValid,
    AltSelect,
    AltCommit,
    BitLoad,
    BitOdd,
    BitEven,
    AddLoad,
    AddSet,
}

state_enum!(State {
    Idle,
    Active,
    AltValid,
    AltSelect,
    AltCommit,
    BitLoad,
    BitOdd,
    BitEven,
    AddLoad,
    AddSet
});

/// A slapstic and the bank it shows.
#[derive(Clone, Debug)]
pub struct Slapstic {
    number: u8,
    chip: &'static Chip,
    state: State,
    bank: u8,
    loaded: u8,
}

impl Slapstic {
    /// Chip 137412-`number` after power on.
    ///
    /// # Panics
    /// For a chip that no board here has.
    #[must_use]
    pub fn new(number: u8) -> Self {
        let chip = &CHIPS.iter().find(|c| c.0 == number).expect("a slapstic of the table").1;
        Self { number, chip, state: State::Idle, bank: chip.start, loaded: 0 }
    }

    /// Back to the state after power on.
    pub fn reset(&mut self) {
        self.state = State::Idle;
        self.bank = self.chip.start;
    }

    /// The bank (0 to 3) the processor sees.
    #[inline]
    #[must_use]
    pub const fn bank(&self) -> usize {
        self.bank as usize
    }

    /// Whether an access outside the protected ROM can matter now.
    #[inline(always)]
    #[must_use]
    pub const fn listens(&self) -> bool {
        !matches!(self.state, State::Idle)
    }

    /// The processor's access to `addr`, counted in what the chip's address lines count (words on
    /// a 16-bit bus); `inside`: in the protected ROM.
    pub fn access(&mut self, addr: u32, inside: bool) {
        let c = self.chip;
        let lines = if self.number <= 102 { 0x1FFF } else { 0x3FFF };
        let a = addr as u16 & lines;
        let any = |t: Test| a & t.0 == t.1;
        let within = |t: Test| inside && a & t.0 == t.1;
        let late = self.number >= 111;
        if self.state == State::Idle {
            if inside && a == 0 {
                self.state = State::Active;
            }
            return;
        }
        if self.state != State::Active && inside && a == 0 {
            self.state = State::Active;
            return;
        }
        match self.state {
            State::Idle => {}
            State::Active => {
                if inside && let Some(b) = c.bank.iter().position(|&b| b == a) {
                    self.bank = b as u8;
                    self.state = State::Idle;
                } else if if self.number <= 102 { within(c.alt[0]) } else { any(c.alt[0]) } {
                    self.state = State::AltValid;
                } else if !late && within(c.bit[0]) {
                    self.state = State::BitLoad;
                } else if late && within(c.add[0]) {
                    self.state = State::AddLoad;
                }
            }
            State::AltValid => {
                let valid =
                    if self.number <= 102 { !inside && any(c.alt[1]) } else { within(c.alt[1]) };
                self.state = if valid {
                    State::AltSelect
                } else if late && within(c.add[0]) {
                    State::AddLoad
                } else {
                    State::Active
                };
            }
            State::AltSelect => {
                if if late { any(c.alt[2]) } else { within(c.alt[2]) } {
                    self.loaded = (a >> c.alt_shift) as u8 & 3;
                    self.state = State::AltCommit;
                } else {
                    self.state = State::Active;
                }
            }
            State::AltCommit => {
                if within(c.alt[3]) {
                    self.commit();
                }
            }
            State::BitLoad => {
                if within(c.bit[1]) {
                    self.loaded = self.bank;
                    self.state = State::BitOdd;
                }
            }
            State::BitOdd | State::BitEven => {
                let odd = self.state == State::BitOdd;
                // The same four addresses change the other bit, the other way, on even steps.
                let pick = |o: usize, e: usize| c.bit[if odd { o } else { e }];
                let next = if odd { State::BitEven } else { State::BitOdd };
                if within(pick(2, 5)) {
                    self.loaded &= !1;
                    self.state = next;
                } else if within(pick(3, 4)) {
                    self.loaded |= 1;
                    self.state = next;
                } else if within(pick(4, 3)) {
                    self.loaded &= !2;
                    self.state = next;
                } else if within(pick(5, 2)) {
                    self.loaded |= 2;
                    self.state = next;
                } else if within(c.bit[6]) {
                    self.commit();
                }
            }
            State::AddLoad => {
                if within(c.add[1]) {
                    self.loaded = self.bank;
                    self.state = State::AddSet;
                } else {
                    self.state = State::Active;
                }
            }
            State::AddSet => {
                if within(c.add[2]) {
                    self.loaded = (self.loaded + 1) & 3;
                } else if within(c.add[3]) {
                    self.loaded = (self.loaded + 2) & 3;
                } else if within(c.add[4]) {
                    self.state = State::AltCommit;
                }
            }
        }
    }

    fn commit(&mut self) {
        self.bank = self.loaded;
        self.state = State::Idle;
    }
}

impl Stateful for Slapstic {
    fn state(&mut self, io: &mut StateIo) {
        self.state.state(io);
        self.bank.state(io);
        self.loaded.state(io);
        if io.loading() {
            self.bank &= 3;
            self.loaded &= 3;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(number: u8, inside: &[u32]) -> usize {
        let mut s = Slapstic::new(number);
        for &a in inside {
            s.access(a, true);
        }
        s.bank()
    }

    #[test]
    fn zero_then_a_bank_address_chooses_the_bank() {
        assert_eq!(Slapstic::new(104).bank(), 3);
        for (i, a) in [0x20, 0x28, 0x30, 0x38].into_iter().enumerate() {
            assert_eq!(run(104, &[0, 0x1234, a]), i);
            assert_eq!(run(104, &[a]), 3, "without the zero");
        }
    }

    #[test]
    fn the_alternate_sequence_needs_its_accesses_one_after_the_other() {
        assert_eq!(run(104, &[0, 0x69, 0x3735, 0x3765, 0x20]), 1);
        assert_eq!(run(104, &[0, 0x69, 0x1111, 0x3735, 0x3765, 0x100]), 3);
        let mut s = Slapstic::new(104);
        s.access(0, true);
        s.access(0x2069, false);
        s.access(0x3735, true);
        s.access(0x3766, true);
        assert!(s.listens());
        s.access(0x28, true);
        assert_eq!(s.bank(), 2);
        assert!(!s.listens());
    }

    #[test]
    fn bits_of_the_bank_change_one_at_a_time() {
        // Clear bit 0 on the odd step, then set bit 0 with the even step's address for it.
        assert_eq!(run(104, &[0, 0x3D90, 0x20, 0x3D90, 0x3DA0]), 2);
        assert_eq!(run(104, &[0, 0x3D90, 0x20, 0x3D90, 0x3D92, 0x3DA0]), 3);
    }

    #[test]
    fn later_chips_add_to_the_bank() {
        assert_eq!(run(118, &[0, 0x34]), 1);
        assert_eq!(run(118, &[0, 0x1958, 0x1959, 0x3052, 0x30E0, 0x14]), 1);
        assert_eq!(run(118, &[0, 0x1958, 0x1959, 0x3052, 0x3042, 0x30E0, 0x14]), 3);
    }
}
