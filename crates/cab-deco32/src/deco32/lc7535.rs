//! Sanyo's LC7535 volume control, with its serial input.
//!
//! From MAME 0.289's `lc7535.cpp` and `lc7535.h` (BSD-3-Clause, Dirk Best).

use forge_state::{StateIo, Stateful};

/// The chip. Its two channels are always set alike on these boards: only the left one is kept.
#[derive(Clone, Debug, Default)]
pub struct Lc7535 {
    /// The address that it answers to: 8 or 9, by its select pin.
    pub address: u8,
    addr: u8,
    data: u16,
    count: u8,
    clock: bool,
    /// What the left channel was last set to.
    left: Option<u8>,
}

impl Lc7535 {
    /// The chip at `address`, silent until it is set.
    #[must_use]
    pub fn new(address: u8) -> Self {
        Self { address, ..Self::default() }
    }

    /// Its enable, clock and data inputs. Returns `true` when the volume is set.
    pub fn wire(&mut self, enable: bool, clock: bool, data: bool) -> bool {
        let rises = clock && !self.clock;
        self.clock = clock;
        if !rises {
            return false;
        }
        if !enable {
            if self.count == 0 {
                self.addr = 0;
            }
            self.addr = self.addr >> 1 | u8::from(data) << 3;
            self.count = (self.count + 1) & 3;
        } else if self.addr == self.address {
            self.data = self.data >> 1 | u16::from(data) << 15;
            self.count += 1;
            if self.count == 16 {
                (self.addr, self.count) = (0, 0);
                self.left = Some((self.data >> 8) as u8);
                return true;
            }
        }
        false
    }

    /// The volume in decibels, or `None` for silence: steps of 5 in the low half of the byte and
    /// of 1 in the high one.
    #[must_use]
    pub fn decibels(&self) -> Option<i32> {
        let set = self.left?;
        let fine = match set >> 4 & 7 {
            n @ 2..=6 => i32::from(n) - 6,
            _ => return None,
        };
        Some(fine - 75 + 5 * i32::from(set & 15))
    }
}

impl Stateful for Lc7535 {
    fn state(&mut self, io: &mut StateIo) {
        self.addr.state(io);
        self.data.state(io);
        self.count.state(io);
        self.clock.state(io);
        self.left.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sends `address` with the chip disabled, then `data` with it enabled, lowest bits first.
    fn send(chip: &mut Lc7535, address: u8, data: u16) -> bool {
        let mut set = false;
        let mut bits = |enable: bool, val: u16, n: u32| {
            for k in 0..n {
                let bit = val >> k & 1 != 0;
                chip.wire(enable, false, bit);
                set |= chip.wire(enable, true, bit);
            }
        };
        bits(false, address.into(), 4);
        bits(true, data, 16);
        set
    }

    #[test]
    fn it_takes_only_what_is_sent_to_its_address() {
        let mut chip = Lc7535::new(8);
        assert_eq!(chip.decibels(), None);
        assert!(send(&mut chip, 8, 0x6A6A));
        assert_eq!(chip.decibels(), Some(-25));
        let mut other = Lc7535::new(9);
        assert!(!send(&mut other, 8, 0x6A6A));
        assert_eq!(other.decibels(), None);
    }

    #[test]
    fn its_volume_goes_from_silence_to_0_decibels() {
        let mut chip = Lc7535::new(9);
        for (data, db) in [(0x0F00, None), (0x2000, Some(-79)), (0x6F00, Some(0))] {
            send(&mut chip, 9, data);
            assert_eq!(chip.decibels(), db);
        }
    }
}
