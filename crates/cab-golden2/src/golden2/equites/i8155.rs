//! Intel's 8155: 256 bytes of RAM, three ports and a timer.
//!
//! Port of the output ports and the timer of MAME 0.289's `src/devices/machine/i8155.cpp` by Curt
//! Coder and AJR (BSD-3-Clause).

use forge_state::{StateIo, Stateful};

use crate::state_all;

/// The chip.
pub struct I8155 {
    ram: [u8; 256],
    command: u8,
    ports: [u8; 3],
    /// The count as written, with the mode in its two highest bits, and as the timer has it.
    length: u16,
    count: u16,
    runs: bool,
    /// When the count began, and whether its pin fell since.
    began: u64,
    fell: bool,
}

impl I8155 {
    /// The chip after reset.
    pub const fn new() -> Self {
        Self {
            ram: [0; 256],
            command: 0,
            ports: [0; 3],
            length: 0,
            count: 0,
            runs: false,
            began: 0,
            fell: false,
        }
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        (self.command, self.runs) = (0, false);
    }

    /// Reads the RAM.
    pub fn read(&self, address: u16) -> u8 {
        self.ram[usize::from(address & 0xFF)]
    }

    /// Writes the RAM.
    pub fn write(&mut self, address: u16, value: u8) {
        self.ram[usize::from(address & 0xFF)] = value;
    }

    /// What port A, B or C gives, if it is an output.
    pub fn port(&self, n: usize) -> Option<u8> {
        let out = match n {
            0 => self.command & 1 != 0,
            1 => self.command & 2 != 0,
            _ => self.command & 0xC == 0xC,
        };
        out.then_some(self.ports[n])
    }

    /// Reads a register at the cycle `at`.
    pub fn input(&self, register: u8, at: u64) -> u8 {
        let left = if self.runs {
            (u64::from(self.count & 0x3FFF) + self.began).saturating_sub(at) as u16 & 0x3FFE
        } else {
            self.count & 0x3FFF
        };
        match register & 7 {
            n @ 1..=3 => self.port(usize::from(n) - 1).unwrap_or(0),
            4 => left as u8,
            5 => (left | self.count & 0xC000).to_be_bytes()[0],
            _ => 0,
        }
    }

    fn start(&mut self, at: u64) {
        self.count = self.length;
        (self.runs, self.began, self.fell) = (self.length & 0x3FFF >= 2, at, false);
    }

    /// Writes a register at the cycle `at`.
    pub fn output(&mut self, register: u8, value: u8, at: u64) {
        match register & 7 {
            0 => {
                self.command = value;
                match value >> 6 {
                    1 => self.runs = false,
                    3 if !self.runs => self.start(at),
                    _ => {}
                }
            }
            n @ 1..=3 => self.ports[usize::from(n) - 1] = value,
            4 => self.length = self.length & 0xFF00 | u16::from(value),
            5 => self.length = self.length & 0xFF | u16::from(value) << 8,
            _ => {}
        }
    }

    /// When the timer does something next.
    pub fn next(&self) -> u64 {
        if !self.runs {
            return u64::MAX;
        }
        let count = u64::from(self.count & 0x3FFF);
        let first = (count >> 1) + (count & 1);
        self.began
            + match (self.fell, self.count & 0x8000 == 0) {
                (true, _) => count,
                (_, true) => first,
                _ => first + (count >> 1) - 1,
            }
    }

    /// Does what is due at [`Self::next`]; whether the timer's pin falls.
    pub fn turn(&mut self) -> bool {
        if !self.fell {
            self.fell = true;
            return true;
        }
        let again = self.count & 0x4000 != 0 && self.command >> 6 != 2;
        let end = self.next();
        self.runs = false;
        if again {
            self.start(end);
        }
        false
    }
}

impl Stateful for I8155 {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.ram, self.command, self.ports, self.length, self.count, self.runs);
        state_all!(io, self.began, self.fell);
        self.runs &= self.count & 0x3FFF >= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timer_falls_in_the_middle_of_each_count_or_at_its_end() {
        for (mode, want) in [(0x40, [105, 115, 125]), (0xC0, [109, 119, 129])] {
            let mut c = I8155::new();
            c.output(4, 10, 0);
            c.output(5, mode, 0);
            c.output(0, 0xC0, 100);
            let mut seen = Vec::new();
            while seen.len() < 3 {
                let at = c.next();
                if c.turn() {
                    seen.push(at);
                }
            }
            assert_eq!(seen, want);
        }
    }
}
