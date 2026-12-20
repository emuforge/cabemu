//! Cheeky Mouse's sound board: 555s, three operational amplifiers and a transistor for noise.
//!
//! Port of MAME 0.289's `src/mame/universal/nl_cheekyms.cpp` and `cheekyms_a.cpp` by Lord Nightmare
//! (the netlist is CC0-1.0, the rest BSD-3-Clause), with the circuits' equations in place of a
//! solver.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use crate::kit::discrete::{Astable, Noise, RATE, STEP, Samples, charge, k, m, u};
use crate::state_all;

/// The lines from the game board.
#[derive(Clone, Copy, Debug)]
pub enum Line {
    /// High for sound.
    Amplifier,
    Coin,
    Pest,
    Mouse,
    PestDies,
    MouseDies,
    Hammer,
    Cheese,
    Music,
}

/// The supply, and the range of an operational amplifier's output.
const V: f64 = 5.0;
const LOW: f64 = 0.2;
const HIGH: f64 = 3.0;
const SOFT: f64 = 1.2;
/// A 555's high output, and a TTL gate's.
const PULSE: f64 = 5.0;
const GATE: f64 = 5.0;
/// Two diodes and a TTL gate's low output.
const CLAMP: f64 = 1.4;

/// A hammer's or pest's tone, whose end fades as a capacitor charges.
struct Fading {
    tone: Astable,
    /// The low pass of the two resistors and the capacitor before the amplifier.
    low: f64,
    bias: f64,
    charge: f64,
}

impl Fading {
    fn new(r1: f64, r2: f64, c: f64, rc: f64) -> Self {
        Self { tone: Astable::new(V, r1, r2, c), low: 0.0, bias: V, charge: charge(rc, STEP) }
    }

    /// `pass` is the input resistor's low pass: its gain, and its share a sample.
    fn step(&mut self, on: bool, control: Option<f64>, pass: Option<(f64, f64)>) -> f64 {
        let v = self.tone.step(true, control).energy(PULSE);
        self.bias += (V - self.bias) * self.charge;
        if on {
            self.bias = CLAMP;
        }
        // The amplifier's inverting input follows the bias, so both resistors end there.
        let drive = match pass {
            Some((gain, share)) => {
                let to = v * gain + self.bias * (1.0 - gain);
                self.low += (to - self.low) * share;
                self.low
            }
            None => v,
        };
        // The output nears its upper end slowly, so that some of the tone always comes through.
        let room = (HIGH - 2.0 * self.bias + drive) / SOFT;
        (HIGH - SOFT * room.exp().ln_1p()).max(LOW)
    }
}

/// The board.
pub struct Sound {
    lines: [bool; 9],
    mouse: Astable,
    mouse_bend: f64,
    hammer: Fading,
    pest: Fading,
    warble: Astable,
    warble_bend: f64,
    mouse_dies: Astable,
    dies_bend: f64,
    pest_dies: Astable,
    coin: Astable,
    hiss: Noise,
    noise: [f64; 4],
    samples: Samples,
}

impl Sound {
    /// The board with every line low.
    pub fn new() -> Self {
        Self {
            lines: [false; 9],
            mouse: Astable::new(V, k(1.0), k(68.0), u(0.01)),
            mouse_bend: 0.0,
            hammer: Fading::new(k(1.0), k(150.0), u(0.01), m(1.0) * u(0.1)),
            pest: Fading::new(k(1.0), k(68.0), u(0.01), m(1.0) * u(0.22)),
            warble: Astable::new(V, k(20.0), k(10.0), u(2.2)),
            warble_bend: 0.0,
            mouse_dies: Astable::new(V, k(1.0), k(33.0), u(0.01)),
            dies_bend: 0.0,
            pest_dies: Astable::new(V, k(1.0), k(47.0), u(0.033)),
            coin: Astable::new(V, k(1.0), k(47.0), u(0.01)),
            hiss: Noise::new(f64::from(RATE), 17, (4, 16), true, 16),
            noise: [0.0; 4],
            samples: Samples::default(),
        }
    }

    /// Sets a line.
    pub fn set(&mut self, line: Line, on: bool) {
        self.lines[line as usize] = on;
    }

    /// Runs to the cycle `at` of `clock`.
    pub fn run_to(&mut self, at: u64, clock: u64) {
        let mut samples = std::mem::take(&mut self.samples);
        samples.run_to(at, clock, || self.step());
        self.samples = samples;
    }

    fn step(&mut self) -> f64 {
        let on = |l: Line| self.lines[l as usize];
        let level = |l: Line| if on(l) { GATE } else { 0.1 };
        // Pin 5 has 3.3k to two thirds of the supply inside the 555.
        let bend = |cap: &mut f64, v: f64, r: f64, c: f64| {
            let inside = k(10.0) / 3.0;
            let to = (v * inside + V * 2.0 / 3.0 * r) / (inside + r);
            *cap += (to - *cap) * charge(inside * r / (inside + r) * c, STEP);
            *cap
        };
        let mouse = bend(&mut self.mouse_bend, level(Line::Mouse), k(4.7), u(10.0));
        if !on(Line::Mouse) {
            self.mouse_bend = self.mouse_bend.min(0.7);
        }
        let mouse = self.mouse.step(on(Line::Mouse), Some(mouse)).energy(PULSE);

        // 0.01 uF behind 10k and 100k.
        let pass = (10.0 / 11.0, charge(k(100.0) / 11.0 * u(0.01), STEP));
        let hammer = self.hammer.step(on(Line::Hammer), None, Some(pass));

        let slow = self.warble.step(true, None).high;
        let warble = bend(&mut self.warble_bend, V, k(4.7), u(10.0));
        if !slow {
            // A diode and 220 ohms.
            let over = (self.warble_bend - 0.7).max(0.0);
            self.warble_bend -= over * charge(220.0 * u(10.0), STEP);
        }
        let pest = self.pest.step(on(Line::Pest), Some(warble), None);

        let dies = bend(&mut self.dies_bend, level(Line::MouseDies), 560.0, u(47.0));
        let dies = self.mouse_dies.step(on(Line::MouseDies), Some(dies)).energy(PULSE);
        let pest_dies = self.pest_dies.step(on(Line::PestDies), None).energy(PULSE);
        let coin = self.coin.step(on(Line::Coin), None).energy(PULSE);

        // The transistor's noise, so much amplified that it meets both rails.
        let cheese = {
            let n = if self.hiss.step(false) { 1.0 } else { -1.0 };
            let [slow, v, out, _] = &mut self.noise;
            *slow += (n - *slow) * 0.7;
            *v += (*slow - *v) * 0.7;
            let bias = if on(Line::Cheese) { 2.5 } else { 4.5 };
            let amp = (bias - *v * 2.8).clamp(LOW, HIGH);
            *out += (amp - *out) * charge(k(10.0) * u(0.1), STEP);
            amp - *out
        };

        // The resistors into the transistor that mutes, 10k on, and the potentiometer.
        let (a, b) = (1.0 / k(100.0), 1.0 / k(51.0));
        let down = 1.0 / k(10.0);
        let sum =
            a * (cheese + level(Line::Music) + mouse + dies + pest_dies) + b * (hammer + pest);
        let (all, pot) = (5.0 * a + 2.0 * b + down, 1.0 / k(1.0) + a + down);
        let v = if on(Line::Amplifier) {
            (coin * a + sum * down / all) / (pot - down * down / all)
        } else {
            coin * a / pot
        };
        // The potentiometer is in its middle.
        v / 2.0 * 300_000.0
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.samples.mix(mixer, 256);
    }
}

impl Stateful for Fading {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.tone, self.low, self.bias);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.lines, self.mouse, self.mouse_bend, self.hammer, self.pest);
        state_all!(io, self.warble, self.warble_bend, self.mouse_dies, self.dies_bend);
        state_all!(io, self.pest_dies, self.coin, self.hiss, self.noise, self.samples);
    }
}
