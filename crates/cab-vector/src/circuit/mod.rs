//! Circuits of analog and digital parts, for the boards whose sounds are made of them: op amps,
//! transistors, timers and counters, read from a netlist and stepped a sample at a time.
//!
//! The netlists are MAME's (`CC0-1.0`, Aaron Giles and others), made into plain lines: a part a
//! line, then its pins' connections. The models of the parts follow MAME's netlist library
//! (`src/lib/netlist`, `BSD-3-Clause` and `CC0-1.0`, Couriersud) and their data sheets; how they are
//! worked out is this module's own: digital chips at the time of each change ([`logic`]), analog
//! parts in groups that depend on each other ([`island`]), in the order in which they follow.

mod expr;
mod island;
mod logic;
mod math;
mod net;

use expr::Expr;
use forge_state::{StateIo, Stateful};
use island::Island;
use logic::Logic;

/// Samples a second.
pub const RATE: u32 = 48_000;

/// What closes a switch.
#[derive(Clone, Debug)]
enum Closer {
    /// A signal at this level.
    Signal(usize, bool),
    /// A net above this voltage.
    Above(usize, f64),
    /// A timer's output low.
    Timer(usize),
}

/// A voltage that a signal sets.
#[derive(Clone, Copy, Debug)]
struct Driver {
    signal: usize,
    net: usize,
    low: f64,
    high: f64,
}

/// A logic input on an analog net.
#[derive(Clone, Copy, Debug)]
struct Sense {
    net: usize,
    signal: usize,
    /// Below the first it is low, above the second high.
    at: (f64, f64),
}

/// A 555: its comparators and flip-flop.
#[derive(Clone, Debug)]
struct Timer {
    threshold: usize,
    trigger: usize,
    control: usize,
    reset: usize,
    out: usize,
    /// The voltages at its last look.
    was: (f64, f64),
    set: bool,
}

/// What a transconductance amplifier's bias current is made of.
#[derive(Clone, Debug, Default)]
struct Bias {
    /// The voltage of the pin that takes it.
    pin: f64,
    /// Nets with a conductance into it.
    through: Vec<(usize, f64)>,
    /// Meters of islands.
    meters: Vec<(usize, usize)>,
}

/// One thing to work out, in order.
#[derive(Clone, Debug)]
enum Stage {
    Island(usize),
    Formula(Formula),
    Bias(usize),
}

/// A voltage worked out from others.
#[derive(Clone, Debug)]
struct Formula {
    curve: Expr,
    args: Vec<usize>,
    out: usize,
    /// The argument that a signal sets, and its two voltages: between them, as it changes within a
    /// sample, the result is between its two values.
    swings: Option<(usize, f64, f64)>,
}

/// A source of random voltages, and the signal whose changes give a new one.
#[derive(Clone, Debug)]
struct Random {
    net: usize,
    signal: usize,
    /// The greatest voltage of an even spread, or 0 and the deviation of a normal one.
    even: f64,
    deviation: f64,
    seed: u32,
}

/// A circuit.
#[derive(Clone, Debug)]
pub struct Circuit {
    logic: Logic,
    islands: Vec<Island>,
    stages: Vec<Stage>,
    drivers: Vec<Driver>,
    /// The drivers of each signal.
    driven: Vec<Vec<usize>>,
    /// Signals whose drivers hold a mean, to be put right in the next sample.
    mixed: Vec<usize>,
    switches: Vec<Closer>,
    closed: Vec<bool>,
    senses: Vec<Sense>,
    timers: Vec<Timer>,
    /// The timers that each island steps.
    timed: Vec<Vec<usize>>,
    biases: Vec<Bias>,
    bias: Vec<f64>,
    randoms: Vec<Random>,
    /// Each net's voltage, and those that never change.
    volts: Vec<f64>,
    fixed: Vec<Option<f64>>,
    inputs: Vec<(String, usize)>,
    /// When each logic input can change again, in samples from now.
    free: Vec<(usize, f64)>,
    voltages: Vec<(String, usize)>,
    output: usize,
    /// Every pin's net.
    nets: std::collections::BTreeMap<String, usize>,
}

impl Circuit {
    /// The circuit that `text` describes, at `rate` samples a second, with the contents of its
    /// PROMs. Its output is the net `OUTPUT`.
    ///
    /// # Errors
    /// When the text names a part that is not known, or has no output.
    pub fn new(text: &str, rate: u32, proms: &[&[u8]]) -> Result<Self, String> {
        net::build(text, f64::from(rate), proms)
    }

    /// The number of the logic input `name`, for [`Self::set`].
    #[must_use]
    pub fn input(&self, name: &str) -> Option<usize> {
        self.inputs.iter().find(|i| i.0 == name).map(|i| i.1)
    }

    /// The number of the input voltage `name`, for [`Self::set_volts`].
    #[must_use]
    pub fn voltage(&self, name: &str) -> Option<usize> {
        self.voltages.iter().find(|i| i.0 == name).map(|i| i.1)
    }

    /// The voltage on the net of the pin `name` after the last sample, for looking into a circuit:
    /// a net that nothing outside its group needs is kept up to date only with a line `probe PIN`.
    #[must_use]
    pub fn look(&self, name: &str) -> Option<f64> {
        self.nets.get(name).map(|n| self.volts[*n])
    }

    /// Sets a logic input from the next sample on. Each level lasts at least two samples: a
    /// one-shot that a shorter pulse starts holds itself through its capacitor, which is looked at
    /// once a sample.
    pub fn set(&mut self, input: usize, level: bool) {
        let Some(free) = self.free.iter_mut().find(|f| f.0 == input) else { return };
        self.logic.change(free.1, input, level);
        free.1 += 2.0;
    }

    /// Sets an input voltage from the next sample on.
    #[inline(always)]
    pub fn set_volts(&mut self, input: usize, volts: f64) {
        self.volts[input] = volts;
    }

    /// The next sample: the output's voltage.
    pub fn step(&mut self) -> f64 {
        let Self { logic, volts, drivers, driven, mixed, .. } = self;
        logic.step(volts);
        for f in &mut self.free {
            f.1 = (f.1 - 1.0).max(0.0);
        }
        for s in mixed.drain(..) {
            for &d in &driven[s] {
                let d = &drivers[d];
                volts[d.net] = if logic.level[s] { d.high } else { d.low };
            }
        }
        logic.means(|s, high| {
            for &d in &driven[s] {
                let d = &drivers[d];
                volts[d.net] = d.low + (d.high - d.low) * high;
            }
            mixed.push(s);
        });
        for r in &mut self.randoms {
            if logic.changed(r.signal) {
                volts[r.net] = r.next();
            }
        }
        for (c, s) in self.closed.iter_mut().zip(&self.switches) {
            match *s {
                Closer::Signal(s, level) => *c = logic.level[s] == level,
                Closer::Above(net, v) => *c = volts[net] > v,
                Closer::Timer(_) => {}
            }
        }
        let fixed = &self.fixed;
        let fixed = |n: usize| fixed[n];
        for stage in &self.stages {
            match stage {
                Stage::Island(i) => {
                    let island = &mut self.islands[*i];
                    let timed = &self.timed[*i];
                    let steps = island.steps();
                    for step in 0..steps {
                        island.step(&fixed, volts, &self.closed, &self.bias);
                        for (n, v) in island.parts().wanted.iter().zip(island.wanted()) {
                            volts[*n] = *v;
                        }
                        for &t in timed {
                            let at = f64::from(step) / f64::from(steps);
                            let timer = &mut self.timers[t];
                            if let Some(high) = timer.look(volts, logic.level[timer.reset]) {
                                logic.change(at, timer.out, high);
                                for (c, s) in self.closed.iter_mut().zip(&self.switches) {
                                    if matches!(s, Closer::Timer(n) if *n == t) {
                                        *c = !high;
                                    }
                                }
                            }
                        }
                        if timed.is_empty() && island.still() {
                            break;
                        }
                    }
                }
                Stage::Formula(f) => {
                    let mut a = [0.0; 4];
                    for (a, n) in a.iter_mut().zip(&f.args) {
                        *a = volts[*n];
                    }
                    volts[f.out] = match f.swings {
                        Some((i, low, high)) if a[i] != low && a[i] != high => {
                            let share = (a[i] - low) / (high - low);
                            a[i] = low;
                            let v = f.curve.eval(&a);
                            a[i] = high;
                            v + (f.curve.eval(&a) - v) * share
                        }
                        _ => f.curve.eval(&a),
                    };
                }
                Stage::Bias(b) => {
                    let from = &self.biases[*b];
                    let mut i: f64 =
                        from.through.iter().map(|&(n, g)| (volts[n] - from.pin) * g).sum();
                    i += from.meters.iter().map(|&(i, m)| self.islands[i].meter(m)).sum::<f64>();
                    self.bias[*b] = i.max(0.0);
                }
            }
        }
        for s in &self.senses {
            let v = volts[s.net];
            let level = logic.level[s.signal];
            if (v > s.at.1 && !level) || (v < s.at.0 && level) {
                logic.change(0.0, s.signal, !level);
            }
        }
        volts[self.output]
    }
}

impl Timer {
    /// Looks at its inputs; gives the new level of its output when that changes.
    fn look(&mut self, volts: &[f64], reset: bool) -> Option<bool> {
        let control = volts[self.control];
        let (t, g) = (volts[self.threshold], volts[self.trigger]);
        // Half of the last change on, so that the crossing is neither early nor late on average.
        let (up, down) = (t + (t - self.was.0) * 0.5, g + (g - self.was.1) * 0.5);
        self.was = (t, g);
        let was = self.set;
        if !reset {
            self.set = false;
        } else if down < control * 0.5 {
            self.set = true;
        } else if up > control {
            self.set = false;
        }
        (self.set != was).then_some(self.set)
    }
}

impl Random {
    fn next(&mut self) -> f64 {
        let mut bits = || {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            f64::from(self.seed) / f64::from(u32::MAX) * 2.0 - 1.0
        };
        if self.even > 0.0 {
            return bits() * self.even;
        }
        // Twelve even ones added up are close to a normal one.
        (0..12).map(|_| bits()).sum::<f64>() * 0.5 * self.deviation
    }
}

impl Stateful for Circuit {
    fn state(&mut self, io: &mut StateIo) {
        self.logic.state(io);
        for i in &mut self.islands {
            i.state(io);
        }
        let (nets, switches, biases) = (self.volts.len(), self.closed.len(), self.bias.len());
        self.volts.state(io);
        self.mixed.state(io);
        for f in &mut self.free {
            f.1.state(io);
        }
        self.closed.state(io);
        self.bias.state(io);
        for t in &mut self.timers {
            t.was.state(io);
            t.set.state(io);
        }
        for r in &mut self.randoms {
            r.seed.state(io);
        }
        if io.loading() {
            self.volts.resize(nets, 0.0);
            self.closed.resize(switches, false);
            self.bias.resize(biases, 0.0);
            let signals = self.driven.len();
            self.mixed.retain(|s| *s < signals);
        }
    }
}
