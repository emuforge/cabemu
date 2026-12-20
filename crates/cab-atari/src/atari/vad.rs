//! Atari's VAD, the video controller of its last tile boards: the registers of two playfields and
//! the motion objects, which hidden columns of the characters can set line by line and a copy in
//! RAM at each picture's start, and an interrupt at a line.
//!
//! Ported from MAME 0.289's `atari/atarivad.cpp` (BSD-3-Clause, Aaron Giles).

use forge_state::{StateIo, Stateful};

/// Registers, by their word addresses.
const LINE: usize = 0x03;
const OPTIONS: usize = 0x0A;
const HIGH_LATCH: usize = 0x1C;
const LOW_LATCH: usize = 0x1D;
const ACKNOWLEDGE: usize = 0x1E;
/// Options: the characters' hidden columns set registers; a write to a playfield also stores the
/// latched colours.
const BY_LINE: u16 = 0x2000;
const STORE: u16 = 0x0080;

/// Where everything is scrolled to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scroll {
    /// The first playfield's raw value, which also has the second one's fine part added.
    first: u16,
    second: u16,
    /// The first playfield's top line.
    pub first_y: u16,
    /// The second playfield's top line.
    pub second_y: u16,
    /// The motion objects'.
    pub objects: (u16, u16),
}

impl Scroll {
    /// The two playfields' first columns, on a board that moves them by `more`.
    #[must_use]
    pub const fn columns(&self, more: (u16, u16)) -> (u16, u16) {
        (self.first + (self.second & 7) + more.0, self.second + more.1)
    }

    /// Sets what the low bits of `v` name.
    fn set(&mut self, v: u16) {
        let to = v >> 7;
        match v & 15 {
            9 => self.objects.0 = to,
            10 => self.second = to,
            11 => self.first = to,
            13 => self.objects.1 = to,
            14 => self.second_y = to,
            15 => self.first_y = to,
            _ => {}
        }
    }
}

/// The chip.
#[derive(Clone, Debug, Default)]
pub struct Vad {
    control: [u16; 32],
    /// Where everything is scrolled to.
    pub scroll: Scroll,
    /// The line that interrupts next.
    armed: Option<u16>,
    /// The interrupt line.
    pub interrupt: bool,
}

impl Vad {
    /// The register at word `i`, while the beam is on line `line`.
    #[must_use]
    pub fn read(&self, i: usize, line: i32) -> u16 {
        if i == 0 {
            return line.min(255) as u16 | if line > 239 { 0x4000 } else { 0 };
        }
        self.control[i & 31]
    }

    /// The register at word `i`, as it was written.
    #[must_use]
    pub const fn register(&self, i: usize) -> u16 {
        self.control[i & 31]
    }

    /// Writes the register at word `i`. The picture has to be drawn up to the beam before.
    pub fn write(&mut self, i: usize, v: u16) {
        let old = std::mem::replace(&mut self.control[i & 31], v);
        match i & 31 {
            LINE if old != v || self.armed.is_none() => self.armed = Some(v & 0x1FF),
            0x10..=0x1B => self.scroll.set(v),
            ACKNOWLEDGE => self.interrupt = false,
            _ => {}
        }
    }

    /// The colours that a write to a playfield stores: its low and its high byte.
    #[inline]
    #[must_use]
    pub const fn latched(&self) -> Option<(u16, u16)> {
        if self.control[OPTIONS] & STORE == 0 {
            return None;
        }
        Some((self.control[LOW_LATCH] & 0xFF, self.control[HIGH_LATCH] & 0xFF00))
    }

    /// A picture starts: its registers come from the RAM.
    pub fn begin(&mut self, kept: &[u16]) {
        for (i, &v) in kept.iter().enumerate().take(0x1C) {
            if v != 0 {
                self.write(i, v);
            }
        }
    }

    /// Where everything is scrolled to from line `y` on, when the characters' hidden columns (48
    /// and on of the line's row) say so.
    #[must_use]
    pub fn steered(&self, y: i32, characters: &[u16]) -> Scroll {
        let mut scroll = self.scroll;
        if self.control[OPTIONS] & BY_LINE != 0 {
            let from = y as usize / 8 * 64 + 48 + 2 * (y as usize & 7);
            scroll.set(characters[from]);
            scroll.set(characters[from + 1]);
        }
        scroll
    }

    /// Whether line `y`, which starts now, raises the interrupt.
    pub fn line(&mut self, y: i32) -> bool {
        if self.armed != Some(y as u16) {
            return false;
        }
        self.armed = None;
        self.interrupt = true;
        true
    }
}

impl Stateful for Vad {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        let s = &mut self.scroll;
        for v in [
            &mut s.first,
            &mut s.second,
            &mut s.first_y,
            &mut s.second_y,
            &mut s.objects.0,
            &mut s.objects.1,
        ] {
            v.state(io);
        }
        self.armed.state(io);
        self.interrupt.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interrupt_comes_once_for_each_time_its_line_is_set() {
        let mut v = Vad::default();
        v.write(LINE, 0x1F0);
        assert!(!v.line(0xEF));
        assert!(v.line(0x1F0) && v.interrupt);
        assert!(!v.line(0x1F0));
        v.write(ACKNOWLEDGE, 0);
        assert!(!v.interrupt);
        v.begin(&[0, 0, 0, 0x1F0]);
        assert!(v.line(0x1F0), "the picture's start sets it again");
    }

    #[test]
    fn lines_set_the_scrolling_only_when_that_is_on() {
        let mut v = Vad::default();
        let mut characters = vec![0; 64 * 30];
        characters[64 + 48 + 6] = 5 << 7 | 11;
        assert_eq!(v.steered(11, &characters), Scroll::default());
        v.write(OPTIONS, BY_LINE);
        assert_eq!(v.steered(11, &characters).columns((2, 6)), (7, 6));
        assert_eq!(v.steered(12, &characters), Scroll::default());
    }

    #[test]
    fn the_first_playfield_moves_with_the_seconds_fine_scroll() {
        let mut v = Vad::default();
        v.write(0x14, 13 << 7 | 10);
        v.write(0x15, 16 << 7 | 11);
        assert_eq!(v.scroll.columns((0, 4)), (21, 17));
    }
}
