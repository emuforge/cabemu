//! The raster beam and the processor's frames.
//!
//! A frame starts as vertical blank starts. The processor stops at the first instruction that ends
//! at or after a line's start, rounded down to whole cycles, as MAME's does. Times are the main processor's
//! cycles; other clocks are asked for as ticks since power on.

use forge_state::{StateIo, Stateful};

/// How long vertical blank lasts.
#[derive(Clone, Copy, Debug)]
pub enum Blank {
    /// This many lines.
    Lines(u32),
    /// This many microseconds, where only that is known.
    Micros(u64),
}

/// A screen's timing on a processor's clock.
#[derive(Clone, Debug)]
pub struct Beam {
    /// The processor's clock in Hz.
    hz: u64,
    /// Frames a second, as a fraction.
    rate: (u64, u64),
    /// Lines a frame, the raster line that vertical blank starts with, and how long it lasts.
    lines: u32,
    blank_from: u32,
    blank: Blank,
    /// The processor's speed in percent.
    pub percent: u32,
    /// Frames begun since power on.
    frame: u64,
    /// The cycle this frame starts at, and its length.
    start: u64,
    len: u64,
}

impl Beam {
    /// A screen of `lines` lines at `rate` (a fraction) frames a second, on a `hz` clock, whose
    /// visible part ends before line `blank_from`, and whose vertical blank lasts `blank`.
    #[must_use]
    pub const fn new(hz: u64, rate: (u64, u64), lines: u32, blank_from: u32, blank: Blank) -> Self {
        Self { hz, rate, lines, blank_from, blank, percent: 100, frame: 0, start: 0, len: 0 }
    }

    /// Back to power on.
    pub fn reset(&mut self) {
        (self.frame, self.start, self.len) = (0, 0, 0);
    }

    /// The processor's stock cycles from power on to line `n`, counted from the first frame's start.
    fn line_at(&self, n: u64) -> u64 {
        let (num, den) =
            (u128::from(self.rate.0) * u128::from(self.lines), u128::from(self.rate.1));
        (u128::from(n) * u128::from(self.hz) * den / num) as u64
    }

    fn scaled(&self, cycles: u64) -> u64 {
        if self.percent == 100 { cycles } else { cycles * u64::from(self.percent) / 100 }
    }

    /// Cycles from this frame's start to its line `i` (0 is the first of vertical blank).
    fn line_offset(&self, i: u32) -> u64 {
        let first = (self.frame - 1) * u64::from(self.lines);
        self.scaled(self.line_at(first + u64::from(i)) - self.line_at(first))
    }

    /// Starts the next frame. False for the first, which no vertical blank interrupt begins.
    pub fn begin(&mut self) -> bool {
        self.start += self.len;
        self.frame += 1;
        self.len = self.line_offset(self.lines);
        self.frame > 1
    }

    /// The cycle this frame ends at.
    #[must_use]
    pub const fn end(&self) -> u64 {
        self.start + self.len
    }

    /// Whether sprites that flicker are hidden in this frame (MAME: the screen's frame number is odd).
    #[must_use]
    pub const fn odd(&self) -> bool {
        self.frame & 1 == 0
    }

    /// The cycle that raster line `line` of this frame starts at.
    #[must_use]
    pub fn line_start(&self, line: u32) -> u64 {
        let i = (line + self.lines - self.blank_from) % self.lines;
        self.start + self.line_offset(i)
    }

    /// The next cycle after `now` where raster line `line` starts, in this frame or the next.
    #[must_use]
    pub fn next_line_start(&self, line: u32, now: u64) -> u64 {
        let at = self.line_start(line);
        if at > now {
            return at;
        }
        let i = (line + self.lines - self.blank_from) % self.lines;
        let first = self.frame * u64::from(self.lines);
        self.end() + self.scaled(self.line_at(first + u64::from(i)) - self.line_at(first))
    }

    /// The raster line at cycle `now`, and how far along it in thousandths.
    #[must_use]
    pub fn position(&self, now: u64) -> (u32, u32) {
        let at = now.saturating_sub(self.start) * u64::from(self.lines) * 1000;
        let at = (at / self.len.max(1)) as u32;
        ((at / 1000 + self.blank_from) % self.lines, at % 1000)
    }

    /// Whether cycle `now` is in vertical blank.
    #[must_use]
    pub fn in_vblank(&self, now: u64) -> bool {
        now < self.vblank_end()
    }

    /// The cycle where this frame's vertical blank ends.
    #[must_use]
    pub fn vblank_end(&self) -> u64 {
        self.start
            + match self.blank {
                Blank::Lines(n) => self.line_offset(n),
                Blank::Micros(us) => self.scaled(self.hz * us / 1_000_000),
            }
    }

    /// Ticks of a `hz` clock from power on to cycle `now`.
    #[must_use]
    pub fn ticks(&self, now: u64, hz: u64) -> u64 {
        let len = u128::from(self.len.max(1));
        let frames = u128::from(self.frame - 1) * len + u128::from(now.saturating_sub(self.start));
        (frames * u128::from(hz) * u128::from(self.rate.1) / (len * u128::from(self.rate.0))) as u64
    }

    /// Output samples at `hz` that belong to this frame.
    #[must_use]
    pub fn samples(&self, hz: u32) -> usize {
        let at = |k: u64| k * u64::from(hz) * self.rate.1 / self.rate.0;
        (at(self.frame) - at(self.frame - 1)) as usize
    }
}

impl Stateful for Beam {
    fn state(&mut self, io: &mut StateIo) {
        self.frame.state(io);
        self.start.state(io);
        self.len.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 7 MHz, 442 clocks by 274 lines, lines 8 to 247 visible.
    fn deco32() -> Beam {
        Beam::new(7_000_000, (7_000_000, 442 * 274), 274, 248, Blank::Lines(34))
    }

    #[test]
    fn frames_and_lines_are_whole_on_the_pixel_clock() {
        let mut b = deco32();
        assert!(!b.begin());
        assert_eq!(b.end(), 442 * 274);
        assert!(b.begin());
        assert_eq!(b.line_start(248), 442 * 274);
        assert_eq!(b.line_start(8), 442 * (274 + 34));
        assert_eq!(b.position(b.line_start(100)), (100, 0));
        assert_eq!(b.position(b.line_start(100) - 1).0, 99);
        assert!(b.in_vblank(b.vblank_end() - 1) && !b.in_vblank(b.vblank_end()));
    }

    #[test]
    fn a_line_asked_for_in_the_next_frame_is_where_that_frame_has_it() {
        let mut b = Beam::new(14_000_000, (58, 1), 256, 248, Blank::Lines(16));
        for _ in 0..40 {
            b.begin();
            let now = b.line_start(247);
            let asked: Vec<u64> = (0..247).map(|l| b.next_line_start(l, now)).collect();
            let mut next = b.clone();
            next.begin();
            assert!((0..247).all(|l| next.line_start(l) == asked[l as usize]));
        }
    }

    #[test]
    fn other_clocks_and_samples_keep_their_long_run_rate() {
        for percent in [100, 150] {
            let mut b = deco32();
            b.percent = percent;
            let mut samples = 0;
            for _ in 0..7_000 {
                b.begin();
                samples += b.samples(44_100);
            }
            let seconds = 7_000.0 * 442.0 * 274.0 / 7e6;
            assert!((samples as f64 - seconds * 44_100.0).abs() < 2.0);
            assert!((b.ticks(b.end(), 32_220_000) as f64 - seconds * 32.22e6).abs() < 2.0);
        }
    }
}
