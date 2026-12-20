//! An MC6845 or HD6845S: the counters that place a board's interrupts and the end of its
//! picture, line by line as in MAME's `src/devices/video/mc6845.cpp` (BSD-3-Clause, Wilbert Pol
//! and Nigel Barnes).

use std::collections::VecDeque;

/// The controller's registers and counters.
#[derive(Clone, Debug)]
pub struct Crtc {
    regs: [u8; 16],
    latch: u8,
    /// When the next line starts; none before the registers hold a picture.
    next: Option<u64>,
    row: u8,
    raster: u8,
    adjust: u8,
    adjusting: bool,
    address: u16,
    sync: bool,
    sync_lines: u8,
    /// MA6 at the last horizontal sync.
    ma6: bool,
    /// The CPUs' speed in percent, as time is counted on their clock.
    speed: u64,
    /// A CPU cycle and, at a speed of 1 percent, a character, in the same parts of a second.
    cycle: u64,
    char: u64,
    /// Lines a vertical sync lasts are in register 3 (an HD6845S); 16 otherwise.
    sync_width: bool,
}

forge_state::state_struct!(Crtc {
    regs,
    latch,
    next,
    row,
    raster,
    adjust,
    adjusting,
    address,
    sync,
    sync_lines,
    ma6,
    speed
} skip { cycle, char, sync_width });

/// What the controller does from a moment on, in CPU cycles.
#[derive(Clone, Debug, Default)]
pub struct Events {
    /// Each vertical sync's first cycle and the one after its last: the main CPU's interrupt.
    pub syncs: VecDeque<(u64, u64)>,
    /// MA6 rises at a horizontal sync: the second CPU's interrupt.
    pub ticks: VecDeque<u64>,
    /// The picture ends.
    pub ends: VecDeque<u64>,
}

/// What a line brings.
#[derive(Default)]
struct Line {
    sync_on: bool,
    sync_off: bool,
    end: bool,
    tick: Option<u64>,
}

impl Crtc {
    /// The chip at power on, with `chars` characters in the time of `cycles` CPU cycles.
    #[must_use]
    pub fn new(cycles: u64, chars: u64, sync_width: bool) -> Self {
        let mut regs = [0; 16];
        (regs[0], regs[2], regs[3], regs[4], regs[9]) = (0xFF, 1, 1, 0x7F, 0x1F);
        Self {
            regs,
            latch: 0,
            next: None,
            row: 0,
            raster: 0,
            adjust: 0,
            adjusting: false,
            address: 0,
            sync: false,
            sync_lines: 0,
            ma6: false,
            speed: 100,
            cycle: chars * 100,
            char: cycles,
            sync_width,
        }
    }

    /// Chooses a register.
    pub fn select(&mut self, value: u8) {
        self.latch = value & 0x1F;
    }

    /// Writes the chosen register in the bus cycle that starts at CPU cycle `at`. The lines before it are run; what
    /// [`Crtc::events`] gave for later is out of date then.
    pub fn write(&mut self, value: u8, at: u64) {
        self.advance(at);
        let mask = match self.latch {
            4 | 6 | 7 | 10 => 0x7F,
            5 | 9 | 11 => 0x1F,
            12 | 14 => 0x3F,
            0..=15 => 0xFF,
            _ => return,
        };
        self.regs[usize::from(self.latch)] = value & mask;
        let r = self.regs.map(u32::from);
        let (wide, high) = ((r[0] + 1) * 8, (r[4] + 1) * (r[9] + 1) + r[5]);
        let shows = r[1] != 0 && r[6] != 0 && r[1] * 8 <= wide && r[6] * (r[9] + 1) <= high;
        if self.next.is_none() && shows && r[2] * 8 < wide {
            self.next = Some(at * self.cycle + self.line_time());
        }
    }

    /// Sets the CPUs' speed at CPU cycle `at`, and gives the cycle that becomes.
    pub fn set_speed(&mut self, speed: u64, at: u64) -> u64 {
        self.advance(at);
        let scale = |v: u64| (u128::from(v) * u128::from(speed) / u128::from(self.speed)) as u64;
        let now = scale(at);
        self.next = self.next.map(scale);
        self.speed = speed;
        now
    }

    fn line_time(&self) -> u64 {
        (u64::from(self.regs[0]) + 1) * self.char * self.speed
    }

    /// Starts the line that begins at `now`.
    fn line(&mut self, now: u64) -> Line {
        let r = self.regs;
        let mut out = Line::default();
        if self.sync {
            self.sync_lines = (self.sync_lines + 1) & 15;
            if self.sync_lines == if self.sync_width { r[3] >> 4 } else { 0 } {
                self.sync = false;
                out.sync_off = true;
            }
        }
        let mut row_starts = false;
        if self.raster == r[9] {
            if self.row == r[4] {
                self.adjust = 0;
                self.adjusting = true;
            }
            self.raster = 0;
            self.row = (self.row + 1) & 0x7F;
            self.address = (self.address + u16::from(r[1])) & 0x3FFF;
            row_starts = true;
        } else {
            self.raster = (self.raster + 1) & 0x1F;
        }
        if self.adjusting {
            if self.adjust == r[5] {
                self.adjusting = false;
                self.raster = 0;
                self.row = 0;
                self.address = u16::from(r[12]) << 8 | u16::from(r[13]);
                row_starts = true;
            } else {
                self.adjust = (self.adjust + 1) & 0x1F;
            }
        }
        if row_starts {
            out.end = self.row == r[6];
            if self.row == r[7] {
                self.sync = true;
                self.sync_lines = 0;
                out.sync_on = true;
            }
        }
        let ma6 = (self.address + u16::from(r[2])) & 0x40 != 0;
        if ma6 && !self.ma6 {
            out.tick = Some(now + u64::from(r[2]) * self.char * self.speed);
        }
        self.ma6 = ma6;
        out
    }

    /// Runs the lines that start before CPU cycle `at`.
    pub fn advance(&mut self, at: u64) {
        while let Some(now) = self.next
            && now < at * self.cycle
        {
            self.line(now);
            self.next = Some(now + self.line_time());
        }
    }

    /// The first cycle where a CPU that samples its interrupt lines sees a change at `time`: one
    /// before the last whole cycle, as MAME's CPUs end their slices there and look at the lines of
    /// the instruction that ends on it.
    fn seen(&self, time: u64) -> u64 {
        time.div_ceil(self.cycle) - 2
    }

    /// Where the picture that a frame from CPU cycle `from` draws ends: the first end after half of
    /// `length`, or `from + length` while the chip shows none.
    #[must_use]
    pub fn frame_end(events: &Events, from: u64, length: u64) -> u64 {
        let after = from + length / 2;
        events.ends.iter().copied().find(|&e| e > after).unwrap_or(from + length)
    }

    /// What happens from here to CPU cycle `until`, on a copy of the counters.
    pub fn events(&self, until: u64, out: &mut Events) {
        let mut c = self.clone();
        out.syncs.clear();
        out.ticks.clear();
        out.ends.clear();
        if c.sync {
            out.syncs.push_back((0, u64::MAX));
        }
        while let Some(now) = c.next
            && now < until * self.cycle
        {
            let at = self.seen(now);
            let line = c.line(now);
            if line.sync_off
                && let Some(s) = out.syncs.back_mut()
            {
                s.1 = at;
            }
            if line.sync_on {
                out.syncs.push_back((at, u64::MAX));
            }
            if line.end {
                out.ends.push_back(now.div_ceil(self.cycle) - 1);
            }
            if let Some(t) = line.tick {
                out.ticks.push_back(self.seen(t));
            }
            c.next = Some(now + c.line_time());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_ends_once_a_frame_and_syncs_once() {
        let mut c = Crtc::new(16_000, 2_457, true);
        // 39 characters by 33 rows of 8 lines, of which 32 by 24 are shown.
        for (r, v) in [0x26, 0x20, 0x21, 0x34, 0x20, 0, 0x18, 0x1A, 0, 7].into_iter().enumerate() {
            c.select(r as u8);
            c.write(v, 100 + r as u64);
        }
        let mut e = Events::default();
        let frame = 264 * 39 * 16_000 / 2_457;
        c.events(100 + frame * 3, &mut e);
        assert_eq!(e.ends.len(), 3);
        assert!((e.ends[2] - e.ends[1]).abs_diff(frame) <= 1);
        // Three lines, both ends rounded to whole cycles.
        let sync = 3 * 39 * 16_000 / 2_457;
        assert!((e.syncs[1].1 - e.syncs[1].0).abs_diff(sync) <= 1);
        // MA6 rises every fourth row of 32 characters.
        assert!((e.ticks[1] - e.ticks[0]).abs_diff(32 * 39 * 16_000 / 2_457) <= 1);
    }
}
