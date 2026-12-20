//! A 6840's three timers, in the modes that give square waves.

use forge_state::{StateIo, Stateful};

use crate::state_all;

#[derive(Clone, Copy, Debug, Default)]
struct Timer {
    control: u8,
    latch: u16,
    count: u16,
    output: bool,
    flag: bool,
    /// The external clock's level.
    pin: bool,
}

/// The chip.
#[derive(Clone, Debug, Default)]
pub struct Ptm {
    timers: [Timer; 3],
    high: u8,
    low: u8,
    /// The third timer counts every eighth clock.
    eighth: u8,
}

impl Ptm {
    /// After reset, held by bit 0 of the first control register.
    pub fn new() -> Self {
        let mut p = Self::default();
        p.reset();
        p
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        for t in &mut self.timers {
            let pin = t.pin;
            *t = Timer { latch: 0xFFFF, count: 0xFFFF, pin, ..Timer::default() };
        }
        self.timers[0].control = 1;
    }

    fn held(&self) -> bool {
        self.timers[0].control & 1 != 0
    }

    fn load(&mut self, n: usize) {
        let t = &mut self.timers[n];
        t.count = t.latch;
        t.flag = false;
        t.output = false;
    }

    /// Reads a register.
    pub fn read(&mut self, register: u16) -> u8 {
        match register & 7 {
            0 => 0,
            1 => {
                let flags = (0..3).fold(0, |v, n| v | u8::from(self.timers[n].flag) << n);
                flags | u8::from(self.irq()) << 7
            }
            n if n & 1 == 0 => {
                let t = &mut self.timers[usize::from(n / 2) - 1];
                t.flag = false;
                self.low = t.count as u8;
                (t.count >> 8) as u8
            }
            _ => self.low,
        }
    }

    /// Writes a register.
    pub fn write(&mut self, register: u16, value: u8) {
        match register & 7 {
            0 => {
                let n = if self.timers[1].control & 1 != 0 { 0 } else { 2 };
                let was = self.held();
                self.timers[n].control = value;
                if n == 0 && value & 1 != 0 && !was {
                    (0..3).for_each(|n| self.load(n));
                }
            }
            1 => self.timers[1].control = value,
            n if n & 1 == 0 => self.high = value,
            n => {
                let n = usize::from(n / 2) - 1;
                self.timers[n].latch = u16::from_be_bytes([self.high, value]);
                // Modes with bit 4 clear start with the latch's write.
                if self.timers[n].control & 0x10 == 0 || self.held() {
                    self.load(n);
                }
            }
        }
    }

    fn count(&mut self, n: usize) {
        let t = &mut self.timers[n];
        if t.count != 0 {
            t.count -= 1;
            return;
        }
        t.count = t.latch;
        t.flag = true;
        t.output = !t.output;
    }

    /// A cycle of the bus clock.
    pub fn tick(&mut self) {
        if self.held() {
            return;
        }
        for n in 0..3 {
            if self.timers[n].control & 2 == 0 {
                continue;
            }
            if n == 2 && self.timers[2].control & 1 != 0 {
                self.eighth = (self.eighth + 1) & 7;
                if self.eighth != 0 {
                    continue;
                }
            }
            self.count(n);
        }
    }

    /// The level on timer `n`'s clock pin, which counts as it falls.
    pub fn clock(&mut self, n: usize, high: bool) {
        let was = std::mem::replace(&mut self.timers[n].pin, high);
        if was && !high && self.timers[n].control & 2 == 0 && !self.held() {
            self.count(n);
        }
    }

    /// Timer `n`'s output pin.
    pub fn output(&self, n: usize) -> bool {
        self.timers[n].output && self.timers[n].control & 0x80 != 0
    }

    /// The interrupt line.
    pub fn irq(&self) -> bool {
        self.timers.iter().any(|t| t.flag && t.control & 0x40 != 0)
    }
}

impl Stateful for Ptm {
    fn state(&mut self, io: &mut StateIo) {
        for t in &mut self.timers {
            state_all!(io, t.control, t.latch, t.count, t.output, t.flag, t.pin);
        }
        state_all!(io, self.high, self.low, self.eighth);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timers_output_turns_every_n_plus_1_clocks() {
        let mut p = Ptm::new();
        p.write(1, 1);
        p.write(0, 0x82);
        p.write(2, 0);
        p.write(3, 4);
        let turns = (0..50)
            .filter(|_| {
                let was = p.output(0);
                p.tick();
                was != p.output(0)
            })
            .count();
        assert_eq!(turns, 10);
    }
}
