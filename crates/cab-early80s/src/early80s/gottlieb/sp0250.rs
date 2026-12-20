//! GI SP0250 speech chip: twelve-pole digital filter fed from a 15-byte FIFO.
//!
//! Port of MAME 0.289's `src/devices/sound/sp0250.cpp` by Olivier Galibert (BSD-3-Clause).

use forge_state::{StateIo, Stateful};

/// Input clocks for one output sample: two for a ROM clock, four pulse-width periods of 39.
pub const CLOCKS_PER_SAMPLE: u32 = 2 * 4 * 39;

/// The chip's internal coefficient table, as its manual lists it.
const COEFS: [i16; 128] = [
    0, 9, 17, 25, 33, 41, 49, 57, 65, 73, 81, 89, 97, 105, 113, 121, 129, 137, 145, 153, 161, 169,
    177, 185, 193, 201, 209, 217, 225, 233, 241, 249, 257, 265, 273, 281, 289, 297, 301, 305, 309,
    313, 317, 321, 325, 329, 333, 337, 341, 345, 349, 353, 357, 361, 365, 369, 373, 377, 381, 385,
    389, 393, 397, 401, 405, 409, 413, 417, 421, 425, 427, 429, 431, 433, 435, 437, 439, 441, 443,
    445, 447, 449, 451, 453, 455, 457, 459, 461, 463, 465, 467, 469, 471, 473, 475, 477, 479, 481,
    482, 483, 484, 485, 486, 487, 488, 489, 490, 491, 492, 493, 494, 495, 496, 497, 498, 499, 500,
    501, 502, 503, 504, 505, 506, 507, 508, 509, 510, 511,
];

/// Where each stage's `B` and `F` are in the FIFO.
const STAGES: [(usize, usize); 6] = [(0, 1), (3, 4), (6, 7), (9, 10), (11, 12), (13, 14)];

/// The chip.
#[derive(Clone, Debug, Default)]
pub struct Sp0250 {
    fifo: [u8; 15],
    fill: u8,
    voiced: bool,
    amp: i16,
    lfsr: u16,
    pitch: u8,
    pcount: u8,
    repeat: u8,
    rcount: u8,
    /// Each stage's `F`, `B` and its last two outputs.
    stages: [[i16; 4]; 6],
}

fn coef(v: u8) -> i16 {
    let c = COEFS[usize::from(v & 0x7F)];
    if v & 0x80 == 0 { -c } else { c }
}

impl Sp0250 {
    /// The chip at power on.
    #[must_use]
    pub fn new() -> Self {
        let mut s = Self { lfsr: 0x7FFF, ..Self::default() };
        s.reset();
        s
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.load();
    }

    /// Whether the FIFO takes a byte.
    #[must_use]
    pub fn wants_data(&self) -> bool {
        self.fill < 15
    }

    /// A byte for the FIFO.
    pub fn write(&mut self, value: u8) {
        if self.fill < 15 {
            self.fifo[usize::from(self.fill)] = value;
            self.fill += 1;
        }
    }

    fn load(&mut self) {
        let f = &self.fifo;
        for (s, (b, a)) in self.stages.iter_mut().zip(STAGES) {
            *s = [coef(f[a]), coef(f[b]), 0, 0];
        }
        self.amp = i16::from(f[2] & 0x1F) << (f[2] >> 5);
        self.pitch = f[5];
        self.repeat = f[8] & 0x3F;
        self.voiced = f[8] & 0x40 != 0;
        self.fill = 0;
        self.pcount = 0;
        self.rcount = 0;
    }

    /// The next sample, -64 to 63.
    pub fn sample(&mut self) -> i32 {
        if self.rcount >= self.repeat {
            if self.fill == 15 {
                self.load();
            } else {
                self.repeat = 1;
                self.pcount = 0;
                self.rcount = 0;
            }
        }
        let bit = (self.lfsr ^ (self.lfsr >> 1)) & 1;
        self.lfsr = (self.lfsr >> 1) | (bit << 14);
        let mut z = if self.voiced {
            if self.pcount == 0 { self.amp } else { 0 }
        } else if self.lfsr & 1 != 0 {
            self.amp
        } else {
            -self.amp
        };
        for [f, b, z1, z2] in &mut self.stages {
            let v = i32::from(z)
                + ((i32::from(*z1) * i32::from(*f)) >> 8)
                + ((i32::from(*z2) * i32::from(*b)) >> 9);
            z = v as i16;
            *z2 = *z1;
            *z1 = z;
        }
        if self.pcount == self.pitch {
            self.pcount = 0;
            self.rcount = self.rcount.wrapping_add(1);
        } else {
            self.pcount = self.pcount.wrapping_add(1);
        }
        i32::from(z >> 6).clamp(-64, 63)
    }
}

impl Stateful for Sp0250 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S250", 1, |io, _| {
            self.fifo.state(io);
            self.fill.state(io);
            self.voiced.state(io);
            self.amp.state(io);
            self.lfsr.state(io);
            self.pitch.state(io);
            self.pcount.state(io);
            self.repeat.state(io);
            self.rcount.state(io);
            self.stages.state(io);
        });
        self.fill = self.fill.min(15);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_of_fifteen_bytes_is_taken_when_the_last_one_ends() {
        let mut s = Sp0250::new();
        for b in [0, 0, 0x9F, 0, 0, 9, 0, 0, 0x42, 0, 0, 0, 0, 0, 0] {
            assert!(s.wants_data());
            s.write(b);
        }
        assert!(!s.wants_data());
        let first = s.sample();
        assert!(s.wants_data());
        // Voiced: an impulse of 31 << 4 at each pitch period of ten samples, nothing between.
        assert_eq!(first, (31 << 4) >> 6);
        for _ in 0..9 {
            assert_eq!(s.sample(), 0);
        }
        assert_eq!(s.sample(), (31 << 4) >> 6);
    }
}
