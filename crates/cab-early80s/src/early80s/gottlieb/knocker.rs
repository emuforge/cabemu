//! The knocker: a pinball solenoid in Q*bert's cabinet that raps on the wood when something
//! falls off the pyramid.
//!
//! The cabinet has no circuit to copy here, only a plunger and a panel, so the rap is built from
//! those: a metal click as the plunger lands, and the wood's low modes dying away after it. The
//! plunger's return, when the latch lets go, is a much quieter click.

use forge_state::{StateIo, Stateful};

use cab_sched::DEFAULT_SAMPLE_RATE;

/// The panel's modes: frequency in Hz, level, and time in seconds to fall to 1/e.
const MODES: [(f32, f32, f32); 5] = [
    (92.0, 0.55, 0.045),
    (171.0, 0.50, 0.030),
    (318.0, 0.30, 0.018),
    (742.0, 0.16, 0.008),
    (1_630.0, 0.10, 0.004),
];
/// Samples until a rap has died away.
const LENGTH: u32 = DEFAULT_SAMPLE_RATE / 3;
/// Full level of a rap.
const LEVEL: f32 = 22_000.0;

/// The solenoid and its panel.
#[derive(Clone, Debug)]
pub struct Knocker {
    on: bool,
    /// Samples since the last hit, and how hard it was of 255.
    age: u32,
    force: u8,
    noise: u32,
    out: Vec<i16>,
}

impl Default for Knocker {
    fn default() -> Self {
        Self { on: false, age: LENGTH, force: 0, noise: 1, out: Vec::new() }
    }
}

impl Knocker {
    /// The latch's output to the solenoid.
    pub fn drive(&mut self, on: bool) {
        if on != self.on {
            self.on = on;
            if on {
                (self.age, self.force) = (0, 255);
            } else if self.age > DEFAULT_SAMPLE_RATE / 30 {
                (self.age, self.force) = (0, 28);
            }
        }
    }

    /// The next `n` output samples, or none while it is quiet.
    pub fn render(&mut self, n: usize) -> &[i16] {
        self.out.clear();
        if self.age >= LENGTH {
            return &self.out;
        }
        let rate = DEFAULT_SAMPLE_RATE as f32;
        let force = f32::from(self.force) / 255.0 * LEVEL;
        for _ in 0..n {
            let t = self.age as f32 / rate;
            let mut v = 0.0;
            for (hz, level, fall) in MODES {
                v += level * (-t / fall).exp() * (std::f32::consts::TAU * hz * t).sin();
            }
            // The click: two milliseconds of noise.
            self.noise = self.noise >> 1 ^ (0xB400 & 0u32.wrapping_sub(self.noise & 1));
            let grit = if self.noise & 1 != 0 { 1.0 } else { -1.0 };
            v += 0.30 * grit * (-t / 0.0012).exp();
            self.out.push((v * force).clamp(-32768.0, 32767.0) as i16);
            self.age += 1;
        }
        &self.out
    }
}

impl Stateful for Knocker {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KNOK", 1, |io, _| {
            self.on.state(io);
            self.age.state(io);
            self.force.state(io);
            self.noise.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_raps_once_as_the_solenoid_is_driven_and_dies_away() {
        let mut k = Knocker::default();
        assert!(k.render(700).is_empty());
        k.drive(true);
        let first = k.render(700).iter().map(|v| v.unsigned_abs()).max();
        assert!(first > Some(8_000));
        for _ in 0..40 {
            k.drive(true);
            k.render(700);
        }
        assert!(k.render(700).is_empty());
    }
}
