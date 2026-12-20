//! The effects half of Stern's sound board: a 6840 timer whose three square waves have a volume
//! each, and a 128-stage shift register that clocks them with noise.
//!
//! Port of the 6840 part of MAME 0.289's `src/mame/shared/exidysound.cpp` by Aaron Giles
//! (BSD-3-Clause), moved from event to event instead of sample by sample.

use forge_state::{StateIo, Stateful};

/// The 6840's E clock, in quarter Hz.
pub const E_CLOCK_X4: u64 = 3_579_545;
/// E clocks averaged into one sample.
const BIN: u32 = 8;
/// One timer at full volume.
const FULL: i32 = 32_767 / 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Timer {
    control: u8,
    high: bool,
    /// Clocks towards the next one of timer 3's divider by eight.
    divided: u8,
    latch: u16,
    count: u16,
}

impl Timer {
    /// Two 8-bit counters, the high one counting the low one's rounds, or one of 16 bits.
    fn dual(&self) -> bool {
        self.control & 4 != 0
    }

    /// Counted by the E clock, not by noise.
    fn internal(&self) -> bool {
        self.control & 2 != 0
    }

    /// Clocks that change only the count.
    fn quiet(&self) -> u32 {
        u32::from(if self.dual() { self.count & 0xFF } else { self.count })
    }

    /// One clock; true if the output went high.
    fn clock(&mut self) -> bool {
        if self.quiet() > 0 {
            self.count -= 1;
            return false;
        }
        if !self.dual() {
            self.count = self.latch;
            self.high = !self.high;
            return self.high;
        }
        let [rounds, _] = self.count.to_be_bytes();
        if rounds == 0 {
            self.high = false;
            self.count = self.latch;
            return false;
        }
        self.count = u16::from_be_bytes([rounds - 1, self.latch as u8]);
        if rounds == 1 {
            self.high = true;
        }
        rounds == 1
    }
}

/// The effects generators.
#[derive(Clone, Debug)]
pub struct Effects {
    timers: [Timer; 3],
    high_latch: u8,
    low_latch: u8,
    volumes: [i32; 3],
    /// Bit 0: timer 1 clocks the noise, not E. Bit 1: timer 1 is not heard.
    control: u8,
    noise: u128,
    last_feed: bool,
    /// E clocks passed since power on.
    now: u64,
    sum: i32,
    summed: u32,
    out: Vec<i16>,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            timers: Default::default(),
            high_latch: 0,
            low_latch: 0,
            volumes: [0; 3],
            control: 0,
            noise: u128::MAX,
            last_feed: false,
            now: 0,
            sum: 0,
            summed: 0,
            out: Vec::with_capacity(2048),
        }
    }
}

impl Effects {
    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.out.clear();
    }

    /// The samples so far, each the mean of eight E clocks.
    #[must_use]
    pub fn output(&self) -> &[i16] {
        &self.out
    }

    /// Back to power on, with the sound's clock going on.
    pub fn reset(&mut self) {
        *self = Self {
            now: self.now,
            sum: self.sum,
            summed: self.summed,
            out: std::mem::take(&mut self.out),
            ..Self::default()
        };
    }

    /// One clock of the shift register; true if its 65th stage went high.
    fn shift(&mut self) -> bool {
        let feed = (self.noise >> 127 ^ self.noise >> 95) & 1 != 0;
        self.noise = self.noise << 1 | u128::from(feed ^ self.last_feed);
        self.last_feed = feed;
        self.noise >> 64 & 3 == 1
    }

    fn level(&self) -> i32 {
        let heard = |i: usize| {
            let t = &self.timers[i];
            t.high && t.control & 0x80 != 0 && !(i == 0 && self.control & 2 != 0)
        };
        (0..3).map(|i| if heard(i) { self.volumes[i] } else { 0 }).sum()
    }

    fn hold(&mut self, level: i32, mut clocks: u32) {
        while clocks > 0 {
            let n = clocks.min(BIN - self.summed);
            self.sum += level * n as i32;
            self.summed += n;
            clocks -= n;
            if self.summed == BIN {
                self.out.push((self.sum / BIN as i32) as i16);
                (self.sum, self.summed) = (0, 0);
            }
        }
    }

    /// E clocks in which nothing but counts changes.
    fn quiet(&self) -> u32 {
        let divider = self.timers[2];
        let last = if divider.control & 1 != 0 {
            divider.quiet() * 8 + 7 - u32::from(divider.divided)
        } else {
            divider.quiet()
        };
        self.timers[0].quiet().min(self.timers[1].quiet()).min(last)
    }

    fn pass(&mut self, clocks: u32) {
        self.timers[0].count -= clocks as u16;
        self.timers[1].count -= clocks as u16;
        let t = &mut self.timers[2];
        if t.control & 1 != 0 {
            let n = u32::from(t.divided) + clocks;
            t.divided = (n % 8) as u8;
            t.count -= (n / 8) as u16;
        } else {
            t.count -= clocks as u16;
        }
    }

    /// One E clock: timer 1, the noise, then timers 2 and 3.
    fn clock(&mut self, noisy: bool) {
        let by_timer = self.control & 1 != 0;
        let mut hiss = noisy && !by_timer && self.shift();
        let rose = (self.timers[0].internal() || hiss) && self.timers[0].clock();
        if noisy && by_timer {
            hiss = rose && self.shift();
        }
        if self.timers[1].internal() || hiss {
            self.timers[1].clock();
        }
        let t = &mut self.timers[2];
        if t.internal() || hiss {
            if t.control & 1 != 0 {
                t.divided = (t.divided + 1) % 8;
                if t.divided != 0 {
                    return;
                }
            }
            t.clock();
        }
    }

    /// Runs to `target` E clocks since power on.
    pub fn run_to(&mut self, target: u64) {
        let mut left = target.saturating_sub(self.now) as u32;
        self.now = self.now.max(target);
        if self.timers[0].control & 1 != 0 {
            // The 6840's own reset.
            self.hold(0, left);
            return;
        }
        let noisy = !self.timers.iter().all(Timer::internal);
        let mut level = self.level();
        while left > 0 {
            if !noisy {
                let n = self.quiet().min(left);
                if n > 0 {
                    self.pass(n);
                    self.hold(level, n);
                    left -= n;
                    continue;
                }
            }
            self.clock(noisy);
            level = self.level();
            self.hold(level, 1);
            left -= 1;
        }
    }

    /// The 6840's registers, read.
    pub fn read(&mut self, register: u8) -> u8 {
        match register & 7 {
            0 | 1 => 0,
            r if r & 1 == 0 => {
                let [high, low] = self.timers[usize::from(r / 2 - 1)].count.to_be_bytes();
                self.low_latch = low;
                high
            }
            _ => self.low_latch,
        }
    }

    /// The 6840's registers, written.
    pub fn write(&mut self, register: u8, value: u8) {
        match register & 7 {
            0 if self.timers[1].control & 1 != 0 => self.timers[0].control = value,
            0 => self.timers[2].control = value,
            1 => self.timers[1].control = value,
            r if r & 1 == 0 => self.high_latch = value,
            r => {
                let t = &mut self.timers[usize::from(r / 2 - 1)];
                t.latch = u16::from_be_bytes([self.high_latch, value]);
                if t.control & 0x10 == 0 {
                    t.count = t.latch;
                }
            }
        }
    }

    /// The board's latch: the high two bits choose the noise control or a timer's volume.
    pub fn write_latch(&mut self, value: u8) {
        match value >> 6 {
            0 => self.control = value,
            n => self.volumes[usize::from(n) - 1] = i32::from(value & 7) * FULL / 7,
        }
    }
}

impl Stateful for Timer {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.high.state(io);
        self.divided.state(io);
        self.latch.state(io);
        self.count.state(io);
    }
}

impl Stateful for Effects {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BZFX", 1, |io, _| {
            self.timers.state(io);
            self.high_latch.state(io);
            self.low_latch.state(io);
            self.volumes.state(io);
            self.control.state(io);
            let (mut high, mut low) = ((self.noise >> 64) as u64, self.noise as u64);
            high.state(io);
            low.state(io);
            self.noise = u128::from(high) << 64 | u128::from(low);
            self.last_feed.state(io);
            self.now.state(io);
            self.sum.state(io);
            self.summed.state(io);
        });
        if io.loading() {
            self.summed %= BIN;
            self.timers[2].divided %= 8;
            self.volumes = self.volumes.map(|v| v.clamp(0, FULL));
            self.sum = self.sum.clamp(0, 3 * FULL * BIN as i32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(e: &mut Effects, timer: u8, latch: u16) {
        let [h, l] = latch.to_be_bytes();
        e.write(2 + timer * 2, h);
        e.write(3 + timer * 2, l);
    }

    /// Timer 1 on, out of reset, at full volume; the others stand.
    fn square(latch: u16) -> Effects {
        let mut e = Effects::default();
        e.write(1, 0x03);
        set(&mut e, 0, latch);
        e.write(0, 0x82);
        e.write(1, 0x02);
        e.write(0, 0x02);
        e.write_latch(0x47);
        e
    }

    #[test]
    fn a_timer_is_high_for_its_latch_and_one_clock_and_low_as_long() {
        let mut e = square(79);
        e.run_to(1600);
        // The 80th clock is the first high one, the last of the tenth sample.
        let eighth = |n: i32| (FULL * n / 8) as i16;
        let o = e.output();
        assert_eq!(o[..9], [0; 9]);
        assert_eq!(o[9], eighth(1));
        assert_eq!(o[10..19], [eighth(8); 9]);
        assert_eq!(o[19], eighth(7));
        assert_eq!(o[20..29], [0; 9]);
        assert_eq!(e.output().len(), 200);
    }

    #[test]
    fn running_in_one_go_and_clock_by_clock_is_the_same() {
        for control in [0x82, 0x86, 0x80, 0x84] {
            for sfx in [0, 1, 2] {
                let make = || {
                    let mut e = square(0x0312);
                    set(&mut e, 1, 0x0107);
                    set(&mut e, 2, 0x0005);
                    e.write(1, control);
                    e.write(0, control | 1);
                    e.write_latch(sfx);
                    e.write_latch(0x85);
                    e.write_latch(0xC3);
                    e
                };
                let (mut a, mut b) = (make(), make());
                a.run_to(20_000);
                for t in 1..=20_000 {
                    b.run_to(t);
                }
                assert_eq!(a.output(), b.output(), "{control:02X} {sfx}");
                assert_eq!(a.timers, b.timers);
            }
        }
    }

    #[test]
    fn noise_is_rougher_than_a_square_and_stops_when_the_timers_stand_in_reset() {
        let mut e = square(0);
        e.write(1, 0x03);
        e.write(0, 0x80);
        e.write(1, 0x02);
        e.run_to(8000);
        let o = e.output().to_vec();
        assert!(o.contains(&0) && o.iter().any(|&v| v > 3000));
        e.begin_frame();
        e.write(1, 0x03);
        e.write(0, 0x81);
        e.run_to(16_000);
        assert!(e.output().iter().all(|&v| v == 0));
    }
}
