//! Tank Battalion's sounds: noise through two filters, two tones, and the engine, an oscillator that a
//! counter divides.
//!
//! Port of MAME 0.289's `src/mame/namco/nl_tankbatt.cpp` by Ryan Holtz (BSD-3-Clause), with the circuits'
//! equations in place of a solver.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use crate::kit::discrete::{RATE, Samples, charge, k, parallel, u};
use crate::state_all;

const STEP: f64 = 1.0 / RATE as f64;
/// A TTL gate's high output, and the range of an operational amplifier's.
const GATE: f64 = 4.0;
const LOW: f64 = 0.1;
const HIGH: f64 = 3.5;

/// The lines from the second latch.
#[derive(Clone, Copy, Debug)]
pub enum Line {
    /// The tone of 2 kHz, and the one of 4 kHz.
    Low,
    High,
    /// Stops the engine.
    Off,
    Fast,
    Shot,
    Hit,
}

/// A capacitor that a line charges and that noise lets out into a band pass with two capacitors of
/// 10 nF.
struct Burst {
    /// The resistors to the filter, to ground and across it.
    r: [f64; 3],
    held: f64,
    caps: [f64; 2],
}

impl Burst {
    const C: f64 = 1e-8;

    fn new(r: [f64; 3]) -> Self {
        Self { r, held: 0.0, caps: [0.0; 2] }
    }

    /// The change of the amplifier's output from its bias.
    fn step(&mut self, on: bool, noise: bool) -> f64 {
        if on {
            // 470 ohms and a diode.
            let over = (GATE - 0.6 - self.held).max(0.0);
            self.held += over * charge(470.0 * u(2.2), STEP);
        }
        let [r_in, r_down, r_back] = self.r;
        if noise {
            self.held -= self.held * charge((r_in + r_down) * u(2.2), STEP);
        }
        let input = if noise { self.held } else { 0.0 };
        // The capacitors join where both resistors do; one goes to the output, the other to the
        // amplifier's input, which does not move. An open switch leaves the first resistor out.
        const PARTS: usize = 8;
        let dt = STEP / PARTS as f64;
        let mut out = 0.0;
        for _ in 0..PARTS {
            // The node's voltage against the bias is the second capacitor's.
            let [across, node] = self.caps;
            out = node - across;
            let back = out / r_back;
            let into = if noise { (input - node) / r_in } else { 0.0 } - node / r_down;
            // The input's current is the feedback resistor's.
            let through = -back;
            let d_node = through / Self::C;
            let d_across = (into - through) / Self::C;
            self.caps = [across + d_across * dt, node + d_node * dt];
        }
        out.clamp(LOW - 2.0, HIGH - 2.0)
    }
}

/// The board.
pub struct Sound {
    lines: [bool; 6],
    /// The phase of the 2 kHz clock, and whether the 4 kHz one was high.
    clock: f64,
    was: bool,
    shift: u32,
    bursts: [Burst; 2],
    /// The engine's capacitor and output, and its counters.
    cap: f64,
    high: bool,
    six: u8,
    half: bool,
    /// The gate between the counter's outputs.
    mixed: bool,
    smooth: f64,
    samples: Samples,
}

impl Sound {
    /// The board at rest.
    pub fn new() -> Self {
        Self {
            // The latch's outputs start low, which lets the engine run.
            lines: [false; 6],
            clock: 0.0,
            was: false,
            shift: 0,
            bursts: [
                Burst::new([k(150.0), k(22.0), k(470.0)]),
                Burst::new([k(47.0), k(6.8), k(150.0)]),
            ],
            cap: 0.0,
            high: true,
            six: 0,
            half: false,
            mixed: false,
            smooth: 0.0,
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
        let (low, high) = (on(Line::Low), on(Line::High));
        self.clock = (self.clock + 2_000.0 * STEP).fract();
        let (two, four) = (self.clock < 0.5, self.clock % 0.5 < 0.25);
        if four && !self.was {
            // 17 stages; an amplifier puts a one in when they are all zero.
            let bit = (self.shift >> 4 ^ self.shift >> 16) & 1 | u32::from(self.shift == 0);
            self.shift = (self.shift << 1 | bit) & 0x1_FFFF;
        }
        self.was = four;
        let noise = self.shift >> 12 & 1 != 0;
        let hit = 2.0 + self.bursts[0].step(on(Line::Hit), noise);
        let shot = 2.0 + self.bursts[1].step(on(Line::Shot), noise);
        let engine = self.engine(on(Line::Fast), on(Line::Off));

        // Everything meets behind 1k resistors, the tones behind 4.7k with their switches.
        let (strong, weak) = (1.0 / k(1.0), 1.0 / k(4.7));
        let tone = |on: bool, wave: bool| match (on, wave) {
            (false, _) => (0.0, 0.0),
            (_, wave) => (if wave { 5.0 * weak } else { 0.0 }, weak),
        };
        let (a, b) = (tone(low, two), tone(high, four));
        let current = (hit + shot + engine) * strong + a.0 + b.0;
        current / (3.0 * strong + a.1 + b.1) * 10_000.0
    }

    fn engine(&mut self, fast: bool, off: bool) -> f64 {
        // The gate behind the oscillator pulls its capacitor to one side.
        let gate = self.high == fast;
        let out = if self.high { HIGH } else { LOW };
        let pull = if gate { GATE } else { 0.1 };
        let r = parallel(k(4.7), k(220.0));
        let to = (out / k(4.7) + pull / k(220.0)) * r;
        self.cap += (to - self.cap) * charge(r * u(0.1), STEP);
        let turn = (5.0 + out) / 3.0;
        if self.high && self.cap >= turn || !self.high && self.cap <= turn {
            self.high = !self.high;
            // The counter moves as the gate falls.
            if gate && self.high != fast {
                self.six = (self.six + 1) % 6;
            }
        }
        if off {
            (self.six, self.half) = (0, false);
        }
        // The counter gives 0, 1, 2 and then the same with its last output high.
        let (b, d) = (self.six % 3 == 1, self.six >= 3);
        let mixed = b != d;
        if self.mixed && !mixed && !off {
            self.half = !self.half;
        }
        self.mixed = mixed;
        let to = [b, d, self.half].iter().filter(|&&v| v).count() as f64 * GATE / 3.0;
        self.smooth += (to - self.smooth) * charge(k(1.0) / 3.0 * u(2.2), STEP);
        self.smooth
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.samples.mix(mixer, 256);
    }
}

impl Stateful for Burst {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.held, self.caps);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.lines, self.clock, self.was, self.shift, self.cap, self.high, self.six);
        self.bursts.iter_mut().for_each(|b| b.state(io));
        state_all!(io, self.half, self.mixed, self.smooth, self.samples);
        self.six %= 6;
    }
}
