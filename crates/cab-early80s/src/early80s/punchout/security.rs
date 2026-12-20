//! Super Punch-Out!!'s security board (CHS1-01-EXP), which sits between the Z80 and its socket:
//! a Ricoh RP5C01 clock that does not run, used for what its registers mask off, and a blank
//! RP5H01 one-time PROM behind a counter.
//!
//! From MAME 0.289's `src/mame/nintendo/punchout.cpp` (Nicola Salmoria),
//! `src/devices/machine/rp5c01.cpp` (Curt Coder) and `rp5h01.cpp` (Nicola Salmoria), all
//! BSD-3-Clause.

use forge_state::{StateIo, Stateful};

/// The bits that each clock register keeps, for the time and the alarm page.
const KEPT: [[u8; 13]; 2] = [
    [0xF, 0x7, 0xF, 0x7, 0xF, 0x3, 0x7, 0xF, 0x3, 0xF, 0x1, 0xF, 0xF],
    [0x0, 0x0, 0xF, 0x7, 0xF, 0x3, 0x7, 0xF, 0x3, 0x0, 0x1, 0x3, 0x0],
];
/// An unprogrammed PROM: ones, with the blank chip's own pattern behind them.
const BLANK: [u8; 16] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00,
];

/// The board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Security {
    /// The time and alarm pages, and the two RAM pages.
    pages: [[u8; 13]; 4],
    mode: u8,
    /// The PROM's counter, whether it counts seven bits, and its two inputs.
    counter: u8,
    long: bool,
    reset: bool,
    clock: bool,
}

impl Default for Security {
    fn default() -> Self {
        let mut pages = [[0; 13]; 4];
        // 24-hour time.
        pages[1][10] = 1;
        Self { pages, mode: 0, counter: 0, long: false, reset: false, clock: false }
    }
}

impl Security {
    /// Port 0x07, the clock's register number in the port's high four bits.
    #[must_use]
    pub fn read(&self, register: u8) -> u8 {
        let clock = match register & 15 {
            13 => self.mode,
            14 | 15 => 0,
            r => self.pages[usize::from(self.mode & 3)][usize::from(r)],
        };
        let at = self.counter & if self.long { 0x7F } else { 0x3F };
        let prom = BLANK[usize::from(at >> 3)] >> (7 - (at & 7)) & 1;
        // The alarm stays high, which reads 0.
        clock | 0x10 | (!self.counter >> 5 & 1) << 6 | (prom ^ 1) << 7
    }

    /// Port 0x07, written.
    pub fn write(&mut self, register: u8, value: u8) {
        let value = value & 15;
        match register & 15 {
            13 => self.mode = value,
            14 => {}
            15 => {
                if value & 1 != 0 {
                    self.pages[1][2..9].fill(0);
                }
            }
            r => {
                let page = usize::from(self.mode & 3);
                let kept = KEPT.get(page).map_or(15, |k| k[usize::from(r)]);
                self.pages[page][usize::from(r)] = value & kept;
            }
        }
    }

    /// Port 0x05: the PROM counter's reset.
    pub fn set_reset(&mut self, value: u8) {
        let on = value & 1 != 0;
        if on && !self.reset {
            self.counter = 0;
        }
        self.reset = on;
        if on {
            self.set_clock(0);
        }
    }

    /// Port 0x06: its clock, which is its test pin too.
    pub fn set_clock(&mut self, value: u8) {
        let on = value & 1 != 0;
        if self.clock && !on {
            self.counter = self.counter.wrapping_add(1);
        }
        self.clock = on;
        self.long = on;
    }
}

impl Stateful for Security {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SPOX", 1, |io, _| {
            self.pages.state(io);
            self.mode.state(io);
            self.counter.state(io);
            self.long.state(io);
            self.reset.state(io);
            self.clock.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_keeps_only_the_bits_that_its_registers_have() {
        let mut s = Security::default();
        for r in 0..13 {
            s.write(r, 15);
        }
        let got: Vec<u8> = (0..13).map(|r| s.read(r) & 15).collect();
        assert_eq!(got, KEPT[0]);
        s.write(13, 2);
        s.write(4, 9);
        assert_eq!(s.read(4) & 15, 9);
        s.write(13, 0);
        assert_eq!(s.read(4) & 15, 15);
    }

    #[test]
    fn the_prom_counter_shows_its_sixth_bit_inverted() {
        let mut s = Security::default();
        s.set_reset(1);
        s.set_reset(0);
        assert_eq!(s.read(0) & 0xC0, 0x40);
        for _ in 0..32 {
            s.set_clock(1);
            s.set_clock(0);
        }
        assert_eq!(s.read(0) & 0xC0, 0x00);
        s.set_reset(1);
        assert_eq!(s.read(0) & 0x40, 0x40);
    }
}
