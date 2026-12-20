//! Turns a level that changes at any clock into evenly spaced samples, each the mean over its
//! clocks, for the mixer to resample.

use forge_state::{StateIo, Stateful};

/// Clocks in one sample.
const BIN: u32 = 16;

/// Samples of [`BIN`] clocks each.
#[derive(Clone, Debug, Default)]
pub struct Bins {
    phase: u32,
    sum: i64,
    out: Vec<i16>,
}

impl Bins {
    /// Forgets the last frame's samples.
    pub fn begin_frame(&mut self) {
        self.out.clear();
    }

    /// This frame's samples.
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        &self.out
    }

    /// Holds `level` for `clocks`.
    pub fn hold(&mut self, level: i32, mut clocks: u32) {
        while clocks > 0 {
            let n = clocks.min(BIN - self.phase);
            self.add(i64::from(level) * i64::from(n), n);
            clocks -= n;
        }
    }

    /// Clocks left in the sample.
    #[must_use]
    pub fn left(&self) -> u32 {
        BIN - self.phase
    }

    /// Adds `sum`, the level times the clocks, over `clocks` that are no more than [`Self::left`].
    pub fn add(&mut self, sum: i64, clocks: u32) {
        self.sum += sum;
        self.phase += clocks;
        if self.phase == BIN {
            self.phase = 0;
            let mean = self.sum / i64::from(BIN);
            self.out.push(mean.clamp(-32768, 32767) as i16);
            self.sum = 0;
        }
    }
}

impl Stateful for Bins {
    fn state(&mut self, io: &mut StateIo) {
        self.phase.state(io);
        self.sum.state(io);
        if io.loading() {
            self.phase %= BIN;
            self.out.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sample_is_the_mean_of_its_clocks() {
        let mut b = Bins::default();
        b.hold(1600, 4);
        b.hold(0, 12);
        b.hold(-100, 40);
        assert_eq!(b.samples(), [400, -100, -100]);
    }
}
