//! Night Driver's motor, skids and crash.
//!
//! Port of MAME 0.289's `src/mame/atari/nitedrvr_a.cpp` by Derrick Renaud (BSD-3-Clause).

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use crate::kit::discrete::{Noise, RATE, Rc, Samples, k, u};
use crate::state_all;

/// The circuits, and the latches that drive them.
pub struct Sound {
    /// The speed, inverted.
    pub motor: u8,
    pub skids: [bool; 2],
    pub crash: bool,
    /// The crash's volume.
    pub bang: u8,
    /// The game plays by itself, without the motor.
    pub quiet: bool,
    slow: Rc,
    phases: [f64; 5],
    motors: [Rc; 3],
    noise: Noise,
    bend: Rc,
    boom: Rc,
    samples: Samples,
}

/// The motor's volume control, at 60 of 100.
const TUNE: f64 = 3.340;

impl Sound {
    /// The circuits at rest.
    pub fn new() -> Self {
        Self {
            motor: 0,
            skids: [false; 2],
            crash: false,
            bang: 0,
            quiet: false,
            slow: Rc::new(123_037.0, u(2.2)),
            phases: [0.0; 5],
            motors: std::array::from_fn(|_| Rc::new(k(10.0), u(0.1))),
            noise: Noise::new(15_750.0 / 8.0, 16, (0, 14), true, 15),
            bend: Rc::new(k(1.0), u(10.0)),
            boom: Rc::new(545.6, u(0.33)),
            samples: Samples::default(),
        }
    }

    /// Runs to the cycle `at` of `clock`.
    pub fn run_to(&mut self, at: u64, clock: u64) {
        let mut samples = std::mem::take(&mut self.samples);
        samples.run_to(at, clock, || self.step());
        self.samples = samples;
    }

    fn step(&mut self) -> f64 {
        let mut wave = |n: usize, hz: f64, duty: f64| {
            let p = &mut self.phases[n];
            *p = (*p + hz / f64::from(RATE)).fract();
            if *p < duty { 0.5 } else { -0.5 }
        };
        let speed = self.slow.low(f64::from(15 - self.motor)) * TUNE;
        // A counter divides one oscillator by six, four and three.
        let parts = [
            wave(0, speed * 2.0 + 27.0 / 6.0, 0.5),
            wave(1, speed * 3.0 + 27.0 / 4.0, 0.5),
            wave(2, speed * 4.0 + 27.0 / 3.0, 1.0 / 3.0),
        ];
        let noise = if self.noise.step(false) && self.crash { 0.5 } else { -0.5 };
        let bend = self.bend.low(-noise);
        let skids = [
            wave(3, bend * 310.0 + 785.0, 0.315),
            wave(4, bend * 754.0 + 1_003.0, (bend * 19.0 + 22.5) / 100.0),
        ];
        let mut sum = 0.0;
        for (rc, v) in self.motors.iter_mut().zip(parts) {
            let v = rc.low(v * 786.7 / 3.0);
            sum += if self.quiet { 0.0 } else { v };
        }
        sum += self.boom.low(noise * f64::from(self.bang) * 1_000.0 / 15.0);
        for (on, v) in self.skids.into_iter().zip(skids) {
            sum += if on { v * 226.9 } else { 0.0 };
        }
        sum * 65_534.0 / (786.7 + 1_000.0 + 226.9)
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.samples.mix(mixer, 256);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.motor, self.skids, self.crash, self.bang, self.quiet, self.slow);
        self.motors.iter_mut().for_each(|m| m.state(io));
        state_all!(io, self.phases, self.noise, self.bend, self.boom, self.samples);
        self.motor &= 15;
    }
}
