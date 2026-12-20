//! The Intel 8253 interval timer as a tone generator, from Intel's data sheet: three counters,
//! whose modes 0 (a level that rises once), 2 and 3 (a square wave) are here. The others hold their
//! output high.

use forge_state::{StateIo, Stateful};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counter {
    mode: u8,
    /// Which bytes a write gives: 1 the low one, 2 the high one, 3 both, the low one first.
    access: u8,
    second: bool,
    latch: u16,
    loaded: bool,
    high: bool,
    /// Clocks until the output changes or the count is taken again.
    left: u32,
}

impl Counter {
    fn period(self) -> u32 {
        if self.latch == 0 { 0x1_0000 } else { u32::from(self.latch) }
    }

    fn half(self) -> u32 {
        // An odd count is high for a clock more.
        let n = self.period();
        (if self.high { n.div_ceil(2) } else { n / 2 }).max(1)
    }

    fn control(&mut self, value: u8) {
        self.access = value >> 4 & 3;
        self.mode = match value >> 1 & 7 {
            m @ 6..=7 => m - 4,
            m => m,
        };
        self.second = false;
        self.loaded = false;
        self.high = self.mode != 0;
        self.left = 0;
    }

    fn write(&mut self, value: u8) {
        let value = u16::from(value);
        let whole = match (self.access, self.second) {
            (3, false) => {
                self.latch = self.latch & 0xFF00 | value;
                self.second = true;
                false
            }
            (3, true) | (2, _) => {
                let low = if self.access == 3 { self.latch & 0xFF } else { 0 };
                self.latch = low | value << 8;
                self.second = false;
                true
            }
            _ => {
                self.latch = value;
                true
            }
        };
        if !whole {
            return;
        }
        match self.mode {
            0 => {
                (self.high, self.loaded) = (false, true);
                self.left = self.period() + 1;
            }
            // A running square wave takes the new count at its next edge.
            _ if !self.loaded => {
                self.loaded = true;
                self.left = if self.mode == 3 { self.half() } else { self.period() };
            }
            _ => {}
        }
    }

    /// The clocks of `clocks` in which the output is high.
    fn run(&mut self, clocks: u32) -> u32 {
        if !self.loaded || !matches!(self.mode, 0 | 2 | 3) {
            return if self.high { clocks } else { 0 };
        }
        let (mut due, mut sum) = (clocks, 0);
        while due >= self.left {
            due -= self.left;
            sum += if self.high { self.left } else { 0 };
            match self.mode {
                0 => {
                    self.high = true;
                    self.loaded = false;
                    return sum + due;
                }
                2 => {
                    // Low for the last clock of each round.
                    self.high = !self.high;
                    self.left = if self.high { self.period().max(2) - 1 } else { 1 };
                }
                _ => {
                    self.high = !self.high;
                    self.left = self.half();
                }
            }
        }
        self.left -= due;
        sum + if self.high { due } else { 0 }
    }
}

/// The chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pit {
    counters: [Counter; 3],
}

impl Default for Pit {
    fn default() -> Self {
        Self { counters: [Counter { high: false, ..Counter::default() }; 3] }
    }
}

impl Pit {
    /// Writes register `reg`: a counter, or the control word.
    pub fn write(&mut self, reg: u16, value: u8) {
        match reg & 3 {
            3 => {
                let n = usize::from(value >> 6);
                // A count latch command changes nothing here, as nothing reads the counts.
                if n < 3 && value >> 4 & 3 != 0 {
                    self.counters[n].control(value);
                }
            }
            n => self.counters[usize::from(n)].write(value),
        }
    }

    /// Runs `clocks` clocks; for each counter, in how many of them its output was high.
    pub fn run(&mut self, clocks: u32) -> [u32; 3] {
        let mut out = [0; 3];
        for (o, c) in out.iter_mut().zip(&mut self.counters) {
            *o = c.run(clocks);
        }
        out
    }
}

impl Stateful for Counter {
    fn state(&mut self, io: &mut StateIo) {
        crate::state_all!(
            io,
            self.mode,
            self.access,
            self.second,
            self.latch,
            self.loaded,
            self.high,
            self.left
        );
        if io.loading() && self.loaded {
            self.left = self.left.max(1);
        }
    }
}

impl Stateful for Pit {
    fn state(&mut self, io: &mut StateIo) {
        self.counters.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_3_is_a_square_wave_that_keeps_its_period_and_takes_a_new_count_at_an_edge() {
        let mut p = Pit::default();
        p.write(3, 0x36);
        p.write(0, 11);
        p.write(0, 0);
        assert_eq!(p.run(11)[0], 6);
        assert_eq!(p.run(110)[0], 60);
        p.run(2);
        p.write(0, 4);
        p.write(0, 0);
        assert_eq!(p.run(4)[0], 4, "the old half goes on");
        assert_eq!(p.run(4)[0], 2);
    }

    #[test]
    fn mode_0_rises_after_its_count() {
        let mut p = Pit::default();
        p.write(3, 0x50);
        p.write(1, 9);
        assert_eq!(p.run(10)[1], 0);
        assert_eq!(p.run(10)[1], 10);
    }
}
