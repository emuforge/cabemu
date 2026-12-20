//! Motorola's MC6840: three timers of 16 bits, with one interrupt, as far as timers that run on and on
//! need it. Times are in cycles of its clock, and all gates are open.
//!
//! From its data sheet, with what starts a count as MAME 0.289's `src/devices/machine/6840ptm.cpp`
//! has it (`BSD-3-Clause`, James Wallace).

use forge_state::{StateIo, Stateful};

#[derive(Clone, Copy, Debug)]
struct Timer {
    control: u8,
    latch: u16,
    /// When it next passes zero, while it runs.
    zero: u64,
    flag: bool,
}

impl Timer {
    /// Clocks from one time-out to the next.
    fn period(&self) -> u64 {
        let n = u64::from(self.latch);
        // Two counters of 8 bits, or one of 16.
        if self.control & 4 != 0 { ((n >> 8) + 1) * ((n & 0xFF) + 1) } else { n + 1 }
    }
}

/// The chip.
#[derive(Clone, Debug)]
pub struct Ptm {
    timers: [Timer; 3],
    /// Whether each timer's outside clock ticks with the chip's own.
    outside: [bool; 3],
    high: u8,
    low: u8,
    /// Flags that were seen in the status: reading their counters clears them.
    seen: u8,
}

impl Ptm {
    /// A chip at reset, with a clock at the pins of the timers that `outside` says.
    pub fn new(outside: [bool; 3]) -> Self {
        let timer = Timer { control: 0, latch: 0xFFFF, zero: 0, flag: false };
        let mut timers = [timer; 3];
        timers[0].control = 1;
        Self { timers, outside, high: 0, low: 0, seen: 0 }
    }

    fn runs(&self, i: usize) -> bool {
        let t = &self.timers[i];
        self.timers[0].control & 1 == 0 && (t.control & 2 != 0 || self.outside[i])
    }

    fn scale(&self, i: usize) -> u64 {
        if i == 2 && self.timers[2].control & 1 != 0 { 8 } else { 1 }
    }

    /// Sets flags up to `at`.
    #[inline(always)]
    pub fn run_to(&mut self, at: u64) {
        for i in 0..3 {
            if self.runs(i) && self.timers[i].zero <= at {
                let every = self.timers[i].period() * self.scale(i);
                let t = &mut self.timers[i];
                t.zero += ((at - t.zero) / every + 1) * every;
                t.flag = true;
                self.seen &= !(1 << i);
            }
        }
    }

    /// When the next timer that interrupts times out.
    #[inline(always)]
    pub fn next(&self) -> u64 {
        let asks = |i: &usize| self.runs(*i) && self.timers[*i].control & 0x40 != 0;
        (0..3).filter(asks).map(|i| self.timers[i].zero).min().unwrap_or(u64::MAX)
    }

    /// Whether it interrupts.
    #[inline(always)]
    pub fn interrupts(&self) -> bool {
        self.timers.iter().any(|t| t.flag && t.control & 0x40 != 0)
    }

    fn start(&mut self, i: usize, at: u64) {
        self.timers[i].zero = at + self.timers[i].period() * self.scale(i);
        self.timers[i].flag = false;
    }

    /// Writes register `r` at `at`.
    pub fn write(&mut self, r: u16, value: u8, at: u64) {
        self.run_to(at);
        match r & 7 {
            0 | 1 => {
                let i = match r & 7 {
                    1 => 1,
                    _ if self.timers[1].control & 1 != 0 => 0,
                    _ => 2,
                };
                let was = std::mem::replace(&mut self.timers[i].control, value);
                if i == 0 && (was ^ value) & 1 != 0 {
                    // Leaving reset starts all from their latches; reset clears the flags.
                    (0..3).for_each(|i| self.start(i, at));
                }
            }
            r if r & 1 == 0 => self.high = value,
            r => {
                let i = usize::from(r / 2 - 1);
                self.timers[i].latch = u16::from_be_bytes([self.high, value]);
                self.timers[i].flag = false;
                // In the modes where a write starts the count.
                if self.timers[i].control & 0x10 == 0 || self.timers[0].control & 1 != 0 {
                    self.start(i, at);
                }
            }
        }
    }

    /// Reads register `r` at `at`.
    pub fn read(&mut self, r: u16, at: u64) -> u8 {
        self.run_to(at);
        match r & 7 {
            0 => 0,
            1 => {
                let flags = (0..3).fold(0, |f, i| f | u8::from(self.timers[i].flag) << i);
                self.seen |= flags;
                flags | u8::from(self.interrupts()) << 7
            }
            r if r & 1 == 0 => {
                let i = usize::from(r / 2 - 1);
                if self.seen & 1 << i != 0 {
                    self.seen &= !(1 << i);
                    self.timers[i].flag = false;
                }
                let t = &self.timers[i];
                let left = if self.runs(i) { (t.zero - at).div_ceil(self.scale(i)) } else { 0 };
                let count = if t.control & 4 != 0 {
                    let low = u64::from(t.latch & 0xFF) + 1;
                    (left.saturating_sub(1) / low) << 8 | (left.saturating_sub(1) % low)
                } else {
                    left.saturating_sub(1)
                };
                self.low = count as u8;
                (count >> 8) as u8
            }
            _ => self.low,
        }
    }
}

impl Stateful for Ptm {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VPTM", 1, |io, _| {
            for t in &mut self.timers {
                t.control.state(io);
                t.latch.state(io);
                t.zero.state(io);
                t.flag.state(io);
            }
            self.high.state(io);
            self.low.state(io);
            self.seen.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timer_interrupts_until_its_flag_and_its_counter_are_read() {
        let mut p = Ptm::new([false; 3]);
        // Timer 3 first, then timer 1's control register at the same place.
        p.write(1, 0x00, 0);
        p.write(0, 0x42, 0);
        p.write(6, 0x01, 0);
        p.write(7, 0x00, 0);
        p.write(1, 0x01, 0);
        p.write(0, 0x00, 1_000);
        assert_eq!(p.next(), 1_257);
        p.run_to(1_256);
        assert!(!p.interrupts());
        p.run_to(1_257);
        assert!(p.interrupts());
        assert_eq!(p.next(), 1_514);
        assert_eq!(p.read(1, 1_260), 0x84);
        assert_eq!((p.read(6, 1_260), p.read(7, 1_260)), (0, 253));
        assert!(!p.interrupts());
    }
}
