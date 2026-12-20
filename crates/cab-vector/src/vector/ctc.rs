//! Zilog's Z80 CTC: four counters or timers, whose interrupts the Z80 takes in a daisy chain. From its
//! data sheet; times are in cycles of its clock.

use forge_state::{StateIo, Stateful};

#[derive(Clone, Copy, Debug, Default)]
struct Channel {
    control: u8,
    /// The time constant, 1 to 256, and the count it starts from next.
    constant: u16,
    count: u16,
    /// The next byte written is the time constant.
    awaits: bool,
    running: bool,
    /// When a timer next comes to zero.
    zero: u64,
    line: bool,
    pending: bool,
    /// Its interrupt was taken and has not ended.
    serviced: bool,
}

impl Channel {
    fn counts(&self) -> bool {
        self.control & 0x40 != 0
    }

    fn period(&self) -> u64 {
        u64::from(self.constant) << if self.control & 0x20 != 0 { 8 } else { 4 }
    }
}

/// The chip.
#[derive(Clone, Debug, Default)]
pub struct Ctc {
    channels: [Channel; 4],
    vector: u8,
}

impl Ctc {
    /// The time of the next zero count of a timer, and which one's it is.
    #[inline(always)]
    pub fn next(&self) -> (u64, usize) {
        let timers = self.channels.iter().enumerate().filter(|(_, c)| c.running && !c.counts());
        timers.map(|(i, c)| (c.zero, i)).min().unwrap_or((u64::MAX, 0))
    }

    /// Passes the zero count that [`Self::next`] told.
    pub fn pass(&mut self, which: usize) {
        let c = &mut self.channels[which];
        c.zero += c.period();
        c.pending |= c.control & 0x80 != 0;
    }

    /// Writes to channel `which` at `at`.
    pub fn write(&mut self, which: usize, value: u8, at: u64) {
        let c = &mut self.channels[which];
        if c.awaits {
            c.awaits = false;
            c.constant = if value == 0 { 256 } else { u16::from(value) };
            // A channel that runs takes it at its next zero.
            if c.control & 2 != 0 || !c.running {
                c.control &= !2;
                c.count = c.constant;
                c.zero = at + c.period();
                c.running = c.counts() || c.control & 8 == 0;
            }
        } else if value & 1 != 0 {
            c.control = value;
            c.awaits = value & 4 != 0;
            if value & 2 != 0 {
                c.running = false;
            }
            if value & 0x80 == 0 {
                c.pending = false;
            }
        } else if which == 0 {
            self.vector = value & 0xF8;
        }
    }

    /// The count of channel `which` at `at`.
    pub fn read(&self, which: usize, at: u64) -> u8 {
        let c = &self.channels[which];
        if c.counts() || !c.running {
            return c.count as u8;
        }
        (c.zero.saturating_sub(at)).div_ceil(c.period() / u64::from(c.constant)) as u8
    }

    /// Sets the trigger pin of channel `which` at `at`; says whether its count came to zero.
    pub fn trigger(&mut self, which: usize, level: bool, at: u64) -> bool {
        let c = &mut self.channels[which];
        if c.line == level {
            return false;
        }
        c.line = level;
        if level != (c.control & 0x10 != 0) {
            return false;
        }
        if c.counts() {
            if c.running {
                c.count -= 1;
                if c.count == 0 {
                    c.count = c.constant;
                    c.pending |= c.control & 0x80 != 0;
                    return true;
                }
            }
        } else if !c.running && c.control & 8 != 0 && c.control & 2 == 0 && c.constant != 0 {
            c.running = true;
            c.zero = at + c.period();
        }
        false
    }

    /// Whether it asks for an interrupt: none of a higher channel is being served.
    #[inline(always)]
    pub fn interrupts(&self) -> bool {
        self.channels.iter().find(|c| c.pending || c.serviced).is_some_and(|c| !c.serviced)
    }

    /// The vector of the interrupt taken.
    pub fn acknowledge(&mut self) -> u8 {
        let Some(i) = self.channels.iter().position(|c| c.pending) else { return self.vector };
        self.channels[i].pending = false;
        self.channels[i].serviced = true;
        self.vector | (i as u8) << 1
    }

    /// The processor ran `RETI`.
    pub fn ended(&mut self) {
        if let Some(c) = self.channels.iter_mut().find(|c| c.serviced) {
            c.serviced = false;
        }
    }
}

impl Stateful for Ctc {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VCTC", 1, |io, _| {
            for c in &mut self.channels {
                c.control.state(io);
                c.constant.state(io);
                c.count.state(io);
                c.awaits.state(io);
                c.running.state(io);
                c.zero.state(io);
                c.line.state(io);
                c.pending.state(io);
                c.serviced.state(io);
                if io.loading() {
                    c.constant = c.constant.clamp(1, 256);
                    c.count = c.count.clamp(1, 256);
                }
            }
            self.vector.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timer_interrupts_every_sixteen_or_256_clocks_times_its_constant() {
        let mut c = Ctc::default();
        c.write(0, 0x40, 0);
        c.write(1, 0x87, 0);
        c.write(1, 10, 100);
        assert_eq!(c.next(), (260, 1));
        c.pass(1);
        assert_eq!(c.next(), (420, 1));
        assert!(c.interrupts());
        assert_eq!(c.acknowledge(), 0x42);
        // It is not served again before it ended.
        c.pass(1);
        assert!(!c.interrupts());
        c.ended();
        assert!(c.interrupts());
        c.write(2, 0x27, 0);
        c.write(2, 0, 0);
        assert_eq!(c.read(2, 1), 0);
        assert_eq!(c.read(2, 256), 255);
    }

    #[test]
    fn a_counter_counts_the_edges_it_was_told() {
        let mut c = Ctc::default();
        c.write(0, 0xD7, 0);
        c.write(0, 2, 0);
        for _ in 0..2 {
            assert!(!c.interrupts());
            c.trigger(0, true, 0);
            c.trigger(0, false, 0);
        }
        assert!(c.interrupts());
        assert_eq!(c.next().0, u64::MAX);
    }
}
