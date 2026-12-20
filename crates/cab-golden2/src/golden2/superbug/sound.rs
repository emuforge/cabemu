//! Super Bug's motor, crash, skid and extended play tone.
//!
//! Port of MAME 0.289's `src/mame/atari/firetrk_a.cpp` by K. Wilkins and Derrick Renaud
//! (BSD-3-Clause).

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use crate::kit::discrete::{
    CurrentAstable, CurrentParts, Ladder, Mixer, MixerParts, Noise, Samples, Schmitt, Square, TTL,
    k, m, u,
};
use crate::state_all;

/// The horizontal clock, from which the noise and the tone come.
const LINES: f64 = 15_750.0;

/// The circuits, and the latches that drive them.
pub struct Sound {
    /// The speed and the crash's volume, inverted.
    pub speed: u8,
    pub crash: u8,
    pub skid: bool,
    /// The game plays by itself, in silence.
    pub quiet: bool,
    pub extended: bool,
    throttle: Ladder,
    motor: CurrentAstable,
    /// The counter behind it: six states, and a halver.
    six: u8,
    half: bool,
    engine: Ladder,
    noise: Noise,
    bang: Ladder,
    tyres: Schmitt,
    tone: Square,
    mixer: Mixer,
    samples: Samples,
}

impl Sound {
    /// The circuits at rest.
    pub fn new() -> Self {
        Self {
            speed: 0,
            crash: 0,
            skid: false,
            quiet: false,
            extended: false,
            throttle: Ladder::new(
                TTL,
                &[m(2.2), m(1.0), k(470.0), k(220.0)],
                (k(68.0), 4.4),
                0.0,
                u(10.0),
            ),
            motor: CurrentAstable::new(CurrentParts {
                v: (5.0, 5.0),
                junction: 0.7,
                // The control at 20 of 100, with its fixed resistor.
                r: k(135.5),
                c: u(0.01),
                r_bias: m(3.3),
                r_gnd: 0.0,
                r_dis: 0.0,
            }),
            six: 0,
            half: false,
            engine: Ladder::new(TTL, &[k(10.0), 0.0, 0.0, k(10.0)], (0.0, 0.0), 0.0, u(0.1)),
            noise: Noise::new(LINES / 4.0, 16, (0, 14), true, 15),
            bang: Ladder::new(TTL, &[k(8.2), k(3.9), k(2.2), k(1.0)], (0.0, 0.0), 0.0, u(0.1)),
            tyres: Schmitt::new(k(2.2), 330.0, u(2.2), (0.9, 1.7, TTL)),
            tone: Square::new(LINES / 16.0, 0.5),
            mixer: Mixer::new(&MixerParts {
                inputs: &[(k(15.0), 0.0), (k(10.5456), 0.0), (k(33.0), 0.0), (k(4.7), 0.0)],
                r_f: k(5.0),
                c_amp: u(0.1),
                gain: 33_000.0,
                ..MixerParts::NONE
            }),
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
        let base = self.throttle.step(usize::from(15 - self.speed), 0.0);
        let wave = self.motor.step(true, base);
        for _ in 0..wave.falls().0 {
            let mixed = |six: u8| (six % 3 == 1) != (six >= 3);
            let was = mixed(self.six);
            self.six = (self.six + 1) % 6;
            self.half ^= was && !mixed(self.six);
        }
        if self.quiet {
            (self.six, self.half) = (0, false);
        }
        let engine = usize::from(self.half) | usize::from(self.six >= 3) << 3;
        let engine = self.engine.step(engine, 0.0);
        let noise = self.noise.step(false) && !self.quiet;
        let bang = self.bang.step(if noise { usize::from(15 - self.crash) } else { 0 }, 0.0);
        let squeal = self.tyres.step(noise);
        let squeal = if self.skid && !squeal { TTL } else { 0.0 };
        let tone = self.tone.step();
        let tone = if self.extended { tone * TTL } else { 0.0 };
        self.mixer.step(&[engine, bang, squeal, tone])
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.samples.mix(mixer, 256);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.speed, self.crash, self.skid, self.quiet, self.extended);
        state_all!(io, self.throttle, self.motor, self.six, self.half, self.engine, self.noise);
        state_all!(io, self.bang, self.tyres, self.tone, self.mixer, self.samples);
        (self.speed, self.crash, self.six) = (self.speed & 15, self.crash & 15, self.six % 6);
    }
}
