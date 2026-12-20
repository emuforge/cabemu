//! Star Fire's sound board, part for part after MAME 0.289's netlist
//! `src/mame/exidy/nl_starfire.cpp` by Ryan Holtz (BSD-3-Clause): a shift register makes the enemy's
//! roar, the rumble and the explosion, an ICL8038 the laser, and 555s the computer's tones.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use crate::kit::discrete::{Astable, Filter2, Noise, Rc, STEP, Samples, charge, k, m, u};
use crate::state_all;

/// What the sound latch asks for.
const SIZE: u8 = 0x01;
const EXPLOSION: u8 = 0x02;
const ENEMY: u8 = 0x04;
const LASER: u8 = 0x08;
const TRACK: u8 = 0x10;
const LOCK: u8 = 0x20;
const SCANNER: u8 = 0x40;
const OVERHEAT: u8 = 0x80;

/// An op amp's output on 12 V, and the voltage on a ramp's capacitor at which it reaches a 555's
/// threshold through 2.7k and 10k.
const fn lifted(v: f64) -> f64 {
    v * (1.0 + 27.0 / 10.0 + 27.0 / 82.0) + 12.0 * 27.0 / 82.0
}

/// A one-shot whose capacitor a transistor charges evenly.
#[derive(Clone, Debug, Default)]
struct Ramp {
    on: bool,
    armed: bool,
    cap: f64,
}

impl Ramp {
    /// A sample; `rise` is the ramp's volts a second. The lifted voltage.
    fn step(&mut self, trigger: bool, rise: f64) -> f64 {
        if !trigger {
            (self.on, self.armed) = (false, true);
        } else if self.armed {
            (self.on, self.armed) = (true, false);
        }
        self.cap = if self.on { self.cap + rise * STEP } else { 0.0 };
        let v = lifted(self.cap);
        if v * 10.0 / 12.7 >= 8.0 {
            self.on = false;
        }
        v
    }
}

impl Stateful for Ramp {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.on, self.armed, self.cap);
    }
}

/// An MC3340 with `v` volts in and the voltage at its control pin, after Motorola's chart; its
/// output stays within what MAME's transistors give.
fn attenuator(v: f64, control: f64) -> f64 {
    const MOST: f64 = 1.5;
    let over = (control - 3.5).max(0.0);
    let db = 8.0 - over * (20.0 + 25.0 * over);
    let v = v * 10f64.powf(db / 20.0);
    v / (1.0 + v.abs() / MOST)
}

/// The board.
pub struct Sound {
    latch: u8,
    enemy: Ramp,
    noise_phase: f64,
    noise: Noise,
    noise_out: Rc,
    laser: Ramp,
    laser_phase: f64,
    /// The rumble's Sallen-Key filter, at 99.5 Hz with a gain of 2.6, and what follows it.
    rumble: Filter2,
    rumble_out: Rc,
    explosion: Rc,
    explosion_out: Rc,
    /// The capacitors at the attenuators' control pins, and the one that holds the rumble on.
    fade: [f64; 2],
    hold: f64,
    warble: Astable,
    beeper: Astable,
    beep_in: Rc,
    computer: Astable,
    computer_out: Rc,
    out: Rc,
    samples: Samples,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            latch: 0,
            enemy: Ramp::default(),
            noise_phase: 0.0,
            noise: Noise::new(0.0, 17, (4, 16), true, 12),
            noise_out: Rc::new(k(102.0), u(0.1)),
            laser: Ramp::default(),
            laser_phase: 0.0,
            rumble: Filter2::low(99.5, 0.4),
            rumble_out: Rc::new(k(16.0), u(0.1)),
            explosion: Rc::new(k(60.0), u(1.0)),
            explosion_out: Rc::new(k(7.0), u(0.1)),
            fade: [5.0; 2],
            hold: 0.0,
            warble: Astable::new(5.0, k(470.0), k(470.0), u(0.1)),
            beeper: Astable::new(5.0, 470.0, k(47.0), u(0.01)),
            beep_in: Rc::new(k(16.0), u(0.1)),
            computer: Astable::new(5.0, k(30.0), k(30.0), u(0.01)),
            computer_out: Rc::new(k(5.7), u(1.0)),
            out: Rc::new(m(1.0), u(0.1)),
            samples: Samples::default(),
        }
    }
}

impl Sound {
    /// Runs to the cycle `at` of the CPU's clock.
    pub fn run_to(&mut self, at: u64, clock: u64) {
        let mut samples = std::mem::take(&mut self.samples);
        samples.run_to(at, clock, || self.step());
        self.samples = samples;
    }

    /// Writes the latch.
    pub fn write(&mut self, value: u8) {
        self.latch = value;
    }

    /// Bits 3 and 4 as the CPU reads them: low while the enemy roars and while the laser sounds.
    pub fn busy(&self) -> u8 {
        u8::from(!self.enemy.on) << 3 | u8::from(!self.laser.on) << 4
    }

    fn step(&mut self) -> f64 {
        let on = |bit: u8| self.latch & bit != 0;
        let (size, exploding, enemy, laser) = (on(SIZE), on(EXPLOSION), on(ENEMY), on(LASER));
        let (track, lock, scanner, hot) = (on(TRACK), on(LOCK), on(SCANNER), on(OVERHEAT));

        // The enemy's ramp is the control voltage of the 555 that clocks the noise.
        let v = self.enemy.step(enemy, 0.68).min(10.4);
        let high = k(3.0) * u(0.1) * ((12.0 - v / 2.0) / (12.0 - v)).ln();
        let low = k(2.0) * u(0.1) * std::f64::consts::LN_2;
        self.noise_phase += STEP / (high + low);
        let mut mean = 0.0;
        let before = self.noise.high();
        while self.noise_phase >= 1.0 {
            self.noise_phase -= 1.0;
            self.noise.shift(false);
            mean = self.noise_phase * (high + low) / STEP;
        }
        let now = if self.noise.high() { 1.0 } else { 0.0 };
        let was = if before { 1.0 } else { 0.0 };
        let level = if mean > 0.0 { was + (now - was) * mean.min(1.0) } else { now };
        // The large ship halves it.
        let swing = if size { 6.0 } else { 12.0 };
        let noise = -self.noise_out.high(level * swing) * 0.265;

        let rumble = self.rumble.step(noise) * 2.6;
        let rumble_out = self.rumble_out.low(rumble);
        self.hold = if size { 4.4 } else { self.hold * (1.0 - STEP) };
        let fall = charge(k(2.7) * u(1.0), STEP);
        let fade = |cap: &mut f64, pulled: bool, rc: f64| {
            *cap += if pulled { -*cap * fall } else { (5.0 - *cap) * (STEP / rc) };
            (5.0 + *cap) / 2.0
        };
        let control = fade(&mut self.fade[0], exploding, 2.0);
        let boom = attenuator(self.explosion.high(rumble / 2.0), control);
        let boom = self.explosion_out.high(boom);

        // The large ship's laser falls more slowly.
        let v = self.laser.step(laser, if size { 15.7 } else { 6.8 });
        // The 8038: a triangle of 8 V.
        self.laser_phase = (self.laser_phase + (12.0 - v).max(0.0) * 284.0 * STEP).fract();
        let triangle = (4.0 * (self.laser_phase - 0.5).abs() - 1.0) * 4.0;
        let shot = if self.laser.on { triangle * 0.303 } else { 0.0 };

        // The lock's slow 555 bends the computer's tone and opens the scanner's.
        let lit = self.warble.step(lock, None).square(1.0) > 0.0;
        let beep = self.beeper.step(scanner && lit, None).energy(3.8);
        let control = fade(&mut self.fade[1], hot, 0.94);
        let beep = attenuator(self.beep_in.high(beep / 11.0), control);
        let bend = if lit { 3.75 } else { 2.5 };
        let tone = self.computer.step(track, Some(bend));
        let tone = self.computer_out.high(tone.energy(3.8)) * 0.175;

        let mut mix = tone * if track { 0.094 } else { 0.0 } + beep * 0.094 + shot * 0.094;
        mix += boom * 0.94;
        if self.enemy.on {
            mix += noise * 0.094;
        }
        if self.hold > 2.0 {
            mix += rumble_out * 0.18;
        }
        self.out.high(mix * 0.5) * 8_192.0
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.samples.mix(mixer, 128);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.latch, self.enemy, self.noise_phase, self.noise, self.noise_out);
        state_all!(io, self.laser, self.laser_phase, self.rumble, self.rumble_out, self.explosion);
        state_all!(io, self.explosion_out, self.fade, self.hold, self.warble, self.beeper);
        state_all!(io, self.beep_in, self.computer, self.computer_out, self.out, self.samples);
    }
}
