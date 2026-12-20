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
pub mod player;

use expr::Expr;
use forge_state::{StateIo, Stateful};
use island::{Charge, Island};
use logic::Logic;

/// Samples a second.
pub const RATE: u32 = 48_000;

/// A bias current at which an amplifier is off, 110 dB under its greatest.
const OFF: f64 = 1e-9;
/// How many samples a clock at rest runs for a call.
const CALL: u32 = 24;
/// Changes of a timer within a sample before it is taken to be stuck.
const MOST_TURNS: usize = 64;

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

/// Of an island: whether it can sleep (no timer, no amplifier among its junctions and no junction
/// outside it), and whether it is still.
#[derive(Clone, Copy, Debug, Default)]
struct Quick {
    sleeps: bool,
    still: bool,
}

/// One thing to work out, in order.
#[derive(Clone, Debug)]
enum Stage {
    Island(usize),
    Formula(usize),
    Bias(usize),
}

/// A clock that stops while nothing is heard of it: what it drives then comes to rest.
#[derive(Clone, Debug)]
struct Rest {
    clock: usize,
    /// Signals, and the level of each while nothing is heard.
    inputs: Vec<(usize, bool)>,
    /// Signals whose changes it has to pass on, for which it runs a moment.
    calls: Vec<usize>,
    /// Samples that it goes on after one was low, and how many are left.
    hold: u32,
    left: u32,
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
    /// The last arguments and what came of them.
    last: ([f64; 4], f64),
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
    rests: Vec<Rest>,
    islands: Vec<Island>,
    stages: Vec<Stage>,
    formulas: Vec<Formula>,
    drivers: Vec<Driver>,
    /// The drivers of each signal.
    driven: Vec<Vec<usize>>,
    /// Signals whose drivers hold a mean, to be put right in the next sample.
    mixed: Vec<usize>,
    switches: Vec<Closer>,
    closed: Vec<bool>,
    senses: Vec<Sense>,
    timers: Vec<Timer>,
    /// The last capacitor looked at, kept for its storage.
    charge: Charge,
    /// The timers that each island steps.
    timed: Vec<Vec<usize>>,
    /// The amplifiers that each island is heard through, when it is only through some: while they
    /// are all off it rests.
    gates: Vec<Vec<usize>>,
    /// What the stages need to know of each island without looking into it.
    quick: Vec<Quick>,
    biases: Vec<Bias>,
    bias: Vec<f64>,
    randoms: Vec<Random>,
    /// Each net's voltage, and those that never change.
    volts: Vec<f64>,
    /// The islands that each net drives, and those that each switch is in; whether an island has
    /// anything new since its last step.
    listen: Vec<Vec<u32>>,
    switched: Vec<Vec<u32>>,
    awake: Vec<bool>,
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

    /// Sets a logic input at a part (0 to 1) of the next sample, however short its level lasts: for
    /// inputs that only logic listens to.
    pub fn set_at(&mut self, at: f64, input: usize, level: bool) {
        self.logic.change(at, input, level);
    }

    /// Sets an input voltage from the next sample on.
    #[inline(always)]
    pub fn set_volts(&mut self, input: usize, volts: f64) {
        if self.volts[input] != volts {
            self.volts[input] = volts;
            for &i in &self.listen[input] {
                self.awake[i as usize] = true;
            }
        }
    }

    /// The next sample: the output's voltage.
    pub fn step(&mut self) -> f64 {
        let Self { logic, volts, drivers, driven, mixed, timers, listen, awake, .. } = self;
        // A net that changes wakes the islands that it drives.
        macro_rules! put {
            ($n:expr, $v:expr) => {{
                let (n, v): (usize, f64) = ($n, $v);
                if volts[n] != v {
                    volts[n] = v;
                    for &i in &listen[n] {
                        awake[i as usize] = true;
                    }
                }
            }};
        }
        for r in &mut self.rests {
            let quiet = |i: &(usize, bool)| logic.level[i.0] == i.1 && !logic.changed(i.0);
            r.left = if r.inputs.iter().all(quiet) { r.left.saturating_sub(1) } else { r.hold };
            if r.calls.iter().any(|s| logic.changed(*s)) {
                r.left = r.left.max(CALL);
            }
            if r.left == 0 {
                logic.pause(r.clock);
            }
        }
        logic.step(volts);
        for f in &mut self.free {
            f.1 = (f.1 - 1.0).max(0.0);
        }
        for s in mixed.drain(..) {
            for &d in &driven[s] {
                let d = &drivers[d];
                put!(d.net, if logic.level[s] { d.high } else { d.low });
            }
        }
        logic.means(|s, high| {
            for &d in &driven[s] {
                let d = &drivers[d];
                let was = volts[d.net];
                let mut v = d.low + (d.high - d.low) * high;
                // A timer hears a low pulse on its trigger, however short it is.
                if was == d.high && high > 0.0 && timers.iter().any(|t| t.trigger == d.net) {
                    v = d.low;
                }
                put!(d.net, v);
            }
            mixed.push(s);
        });
        for r in &mut self.randoms {
            if logic.changed(r.signal) {
                put!(r.net, r.next());
            }
        }
        for (k, (c, s)) in self.closed.iter_mut().zip(&self.switches).enumerate() {
            let now = match *s {
                Closer::Signal(s, level) => logic.level[s] == level,
                Closer::Above(net, v) => volts[net] > v,
                Closer::Timer(_) => *c,
            };
            if *c != now {
                *c = now;
                for &i in &self.switched[k] {
                    awake[i as usize] = true;
                }
            }
        }
        let fixed = &self.fixed;
        let fixed = |n: usize| fixed[n];
        for stage in &self.stages {
            match stage {
                Stage::Island(i) => {
                    let q = &mut self.quick[*i];
                    if q.sleeps && q.still && !awake[*i] {
                        continue;
                    }
                    let gates = &self.gates[*i];
                    if !gates.is_empty() && gates.iter().all(|g| self.bias[*g] == 0.0) {
                        continue;
                    }
                    awake[*i] = false;
                    let island = &mut self.islands[*i];
                    let timed = &self.timed[*i];
                    if !timed.is_empty() && island.charges() {
                        let charge = &mut self.charge;
                        let (mut v, mut at) = (*island.charged(), 0.0);
                        island.charge(&fixed, volts, &self.closed, charge);
                        for _ in 0..MOST_TURNS {
                            let wanted = &island.parts().wanted;
                            let mut next = (1.0 - at, None);
                            for &t in timed {
                                let timer = &self.timers[t];
                                let time = timer.next(
                                    volts,
                                    logic.level[timer.reset],
                                    |net| wanted.iter().position(|w| *w == net),
                                    charge,
                                    v,
                                );
                                if time < next.0 {
                                    next = (time, Some(t));
                                }
                            }
                            v = charge.after(v, next.0);
                            at += next.0;
                            let Some(t) = next.1 else { break };
                            let timer = &mut self.timers[t];
                            timer.set = !timer.set;
                            logic.change(at, timer.out, timer.set);
                            for (k, (c, s)) in
                                self.closed.iter_mut().zip(&self.switches).enumerate()
                            {
                                if matches!(s, Closer::Timer(n) if *n == t) && *c != !timer.set {
                                    *c = !timer.set;
                                    for &i in &self.switched[k] {
                                        awake[i as usize] = true;
                                    }
                                }
                            }
                            island.charge(&fixed, volts, &self.closed, charge);
                        }
                        *island.charged() = v;
                        for (i, n) in island.parts().wanted.iter().enumerate() {
                            put!(*n, charge.net(v, i));
                        }
                        continue;
                    }
                    let steps = island.steps();
                    let whole = if steps > 1 {
                        island.whole(&fixed, volts, &self.closed, &self.bias)
                    } else {
                        None
                    };
                    if whole == Some(false) {
                        island.undo();
                    } else if whole == Some(true) {
                        // Taken whole when no op amp swings and no timer turns in it.
                        let mut turns = false;
                        for (n, v) in island.parts().wanted.iter().zip(island.wanted()) {
                            put!(*n, *v);
                        }
                        for &t in timed {
                            let timer = &self.timers[t];
                            turns |= timer.clone().look(volts, logic.level[timer.reset]).is_some();
                        }
                        if !turns {
                            for &t in timed {
                                let timer = &mut self.timers[t];
                                timer.look(volts, logic.level[timer.reset]);
                            }
                            q.still = island.still();
                            continue;
                        }
                        island.undo();
                    }
                    for step in 0..steps {
                        island.step(&fixed, volts, &self.closed, &self.bias);
                        for (n, v) in island.parts().wanted.iter().zip(island.wanted()) {
                            put!(*n, *v);
                        }
                        for &t in timed {
                            let at = f64::from(step) / f64::from(steps);
                            let timer = &mut self.timers[t];
                            if let Some(high) = timer.look(volts, logic.level[timer.reset]) {
                                logic.change(at, timer.out, high);
                                for (k, (c, s)) in
                                    self.closed.iter_mut().zip(&self.switches).enumerate()
                                {
                                    if matches!(s, Closer::Timer(n) if *n == t) && *c != !high {
                                        *c = !high;
                                        for &i in &self.switched[k] {
                                            awake[i as usize] = true;
                                        }
                                    }
                                }
                            }
                        }
                        if island.still() {
                            break;
                        }
                    }
                    q.still = island.still();
                }
                Stage::Formula(f) => {
                    let f = &mut self.formulas[*f];
                    let mut a = [0.0; 4];
                    for (a, n) in a.iter_mut().zip(&f.args) {
                        *a = volts[*n];
                    }
                    if a.map(f64::to_bits) == f.last.0.map(f64::to_bits) {
                        put!(f.out, f.last.1);
                        continue;
                    }
                    let args = a;
                    let v = match f.swings {
                        Some((i, low, high)) if a[i] != low && a[i] != high => {
                            let share = (a[i] - low) / (high - low);
                            a[i] = low;
                            let v = f.curve.eval(&a);
                            a[i] = high;
                            v + (f.curve.eval(&a) - v) * share
                        }
                        _ => f.curve.eval(&a),
                    };
                    put!(f.out, v);
                    f.last = (args, v);
                }
                Stage::Bias(b) => {
                    let from = &self.biases[*b];
                    let mut i: f64 =
                        from.through.iter().map(|&(n, g)| (volts[n] - from.pin) * g).sum();
                    i += from.meters.iter().map(|&(i, m)| self.islands[i].meter(m)).sum::<f64>();
                    self.bias[*b] = if i < OFF { 0.0 } else { i };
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
    /// In how many samples its output changes, with a capacitor at `v` that goes as `charge` says;
    /// `wanted` is the number of a net that follows it.
    #[inline(always)]
    fn next(
        &self,
        volts: &[f64],
        reset: bool,
        wanted: impl Fn(usize) -> Option<usize>,
        charge: &Charge,
        v: f64,
    ) -> f64 {
        let control = volts[self.control];
        let (threshold, trigger) = (wanted(self.threshold), wanted(self.trigger));
        let now = |at: Option<usize>, net: usize| at.map_or(volts[net], |n| charge.net(v, n));
        let end = charge.after(v, 1.0);
        let end = |at: Option<usize>, net: usize| at.map_or(volts[net], |n| charge.net(end, n));
        if !reset {
            return if self.set { 0.0 } else { f64::INFINITY };
        }
        if self.set {
            // The trigger keeps it on.
            if now(trigger, self.trigger) < control * 0.5 {
                return match trigger {
                    Some(n) if n != threshold.unwrap_or(n) => charge.when(v, n, control * 0.5),
                    Some(n) if end(threshold, self.threshold) > control => {
                        charge.when(v, n, control)
                    }
                    _ => f64::INFINITY,
                };
            }
            if now(threshold, self.threshold) >= control {
                0.0
            } else if end(threshold, self.threshold) > control {
                threshold.map_or(0.0, |n| charge.when(v, n, control))
            } else {
                f64::INFINITY
            }
        } else if now(trigger, self.trigger) <= control * 0.5 {
            0.0
        } else if end(trigger, self.trigger) < control * 0.5 {
            trigger.map_or(0.0, |n| charge.when(v, n, control * 0.5))
        } else {
            f64::INFINITY
        }
    }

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
        for r in &mut self.rests {
            r.left.state(io);
        }
        for t in &mut self.timers {
            t.was.state(io);
            t.set.state(io);
        }
        for r in &mut self.randoms {
            r.seed.state(io);
        }
        if io.loading() {
            self.awake.fill(true);
            for (q, island) in self.quick.iter_mut().zip(&self.islands) {
                q.still = island.still();
            }
            self.volts.resize(nets, 0.0);
            self.closed.resize(switches, false);
            self.bias.resize(biases, 0.0);
            let signals = self.driven.len();
            self.mixed.retain(|s| *s < signals);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAILS: &str = "volts V12 12\nvolts VM12 -12\nvolts V5 5\n";

    fn circuit(text: &str) -> Circuit {
        Circuit::new(&format!("{RAILS}{text}"), RATE, &[]).unwrap()
    }

    /// The output's mean over the last tenth of `seconds`, and how often it rises over `level`.
    fn run(c: &mut Circuit, seconds: f64, level: f64) -> (f64, usize) {
        let n = (seconds * f64::from(RATE)) as usize;
        let (mut sum, mut rises, mut was) = (0.0, 0, 0.0);
        for i in 0..n {
            let v = c.step();
            rises += usize::from(was <= level && v > level);
            was = v;
            if i >= n * 9 / 10 {
                sum += v;
            }
        }
        (sum / (n - n * 9 / 10) as f64, rises)
    }

    #[test]
    fn a_capacitor_charges_as_fast_as_its_resistor_lets_it() {
        for farads in [1e-9, 1e-8, 1e-6] {
            let mut c = circuit(&format!(
                "res R 10000\ncap C {farads}\nnet V5 R.1\nnet R.2 C.1 OUTPUT\nnet C.2 GND"
            ));
            let mut v = c.step();
            for _ in 0..5 {
                let exact = 5.0 - (5.0 - v) * (-1.0 / (f64::from(RATE) * 1e4 * farads)).exp();
                v = c.step();
                assert!((v - exact).abs() < 1e-4, "{farads} {v} {exact}");
            }
        }
    }

    #[test]
    fn an_op_amp_amplifies_up_to_its_limits() {
        for (resistor, out) in [(20_000, -10.0), (100_000, -11.25)] {
            let mut c = circuit(&format!(
                "chip U TL081\nnet U.7 V12\nnet U.4 VM12\nres A 10000\nres B {resistor}\n\
                 net V5 A.1\nnet A.2 B.1 U.2\nnet U.3 GND\nnet B.2 U.6 OUTPUT"
            ));
            let (v, _) = run(&mut c, 0.01, 0.0);
            assert!((v - out).abs() < 0.001, "{v}");
        }
    }

    #[test]
    fn an_op_amp_whose_feedback_pushes_it_on_oscillates() {
        // A capacitor charged through R, between half of each limit: the period is 2 RC ln 3.
        let mut c = circuit(
            "chip U TL081\nnet U.7 V12\nnet U.4 VM12\nres R 100000\ncap C 1e-8\nres A 10000\n\
             res B 10000\nnet U.6 R.1 A.1 OUTPUT\nnet R.2 C.1 U.2\nnet C.2 B.2 GND\nnet A.2 B.1 U.3",
        );
        let (_, rises) = run(&mut c, 1.0, 0.0);
        let exact = 1.0 / (2.0 * 1e-3 * 3f64.ln());
        assert!((rises as f64 - exact).abs() < exact * 0.01, "{rises} {exact}");
    }

    #[test]
    fn a_timer_has_the_frequency_of_its_parts() {
        let mut c = circuit(
            "chip U NE555\nnet U.8 U.4 V5\nnet U.1 GND\nres A 10000\nres B 47000\ncap C 1e-8\n\
             net V5 A.1\nnet A.2 U.7 B.1\nnet B.2 U.2 U.6 C.1\nnet C.2 GND\nnet U.3 R.1\n\
             res R 1000\nres S 1000\nnet R.2 S.1 OUTPUT\nnet S.2 GND",
        );
        let (_, rises) = run(&mut c, 1.0, 1.0);
        let exact = 1.0 / (2f64.ln() * 104_000.0 * 1e-8);
        assert!((rises as f64 - exact).abs() < exact * 0.01, "{rises} {exact}");
    }

    #[test]
    fn junctions_take_their_voltage() {
        // A diode leaves about half a volt at 100 uA; a transistor with its base at ground gives
        // its collector what its emitter's resistor lets in.
        let mut c =
            circuit("diode D 1N914\nres R 43000\nnet V5 R.1\nnet R.2 D.A OUTPUT\nnet D.K GND");
        let (v, _) = run(&mut c, 0.01, 0.0);
        assert!((0.45..0.55).contains(&v), "{v}");
        let mut c = circuit(
            "bjt Q 2N3906\nres R 10000\nres S 10000\nnet V5 R.1\nnet R.2 Q.E\nnet Q.B GND\n\
             net Q.C S.1 OUTPUT\nnet S.2 VM12",
        );
        let (v, _) = run(&mut c, 0.01, 0.0);
        assert!((v - (-12.0 + 4.35)).abs() < 0.08, "{v}");
    }

    #[test]
    fn a_transistor_pair_divides_its_current() {
        // The tail's current is given by a transistor too, so nothing holds the emitters but the
        // pair's own junctions.
        let mut c = circuit(
            "res T 10000\nnet V12 T.1\nbjt Q0 2N3906\nnet T.2 Q0.E\nres B 10000\nres C 10000\n\
             net V12 B.1\nnet B.2 C.1 Q0.B\nnet C.2 GND\nbjt Q1 2N3906\nbjt Q2 2N3906\n\
             net Q0.C Q1.E Q2.E\nnet Q1.B Q2.B GND\nres X 10000\nres Y 10000\n\
             net Q1.C X.1 OUTPUT\nnet Q2.C Y.1\nnet X.2 Y.2 VM12",
        );
        let (v, _) = run(&mut c, 0.01, 0.0);
        assert!((-9.6..-9.1).contains(&v), "{v}");
    }

    const SHOT: &str = "logic IN 1\nnet IN.VCC V5\nnet IN.GND GND\nchip U CD4011\nnet U.14 V12\n\
         net U.7 GND\nchip O 7407\nnet O.14 V5\nnet O.7 GND\nres P 100000\nnet V12 P.1 R.1\n\
         net IN O.1\nnet O.2 P.2 U.1\nres R 1000000\ncap C 5e-8\nnet R.2 C.1 U.2\n\
         net U.3 U.5 U.6\nnet U.4 C.2\nres A 100000\nres B 100000\nnet U.4 A.1\nnet A.2 B.1 OUTPUT\n\
         net B.2 GND";

    #[test]
    fn a_short_pulse_starts_a_one_shot() {
        let mut c = circuit(SHOT);
        let (rest, _) = run(&mut c, 1.0, 0.0);
        let input = c.input("IN").unwrap();
        c.set(input, false);
        c.set(input, true);
        let mut low = 0;
        for _ in 0..RATE {
            low += u32::from(c.step() < rest / 2.0);
        }
        // The capacitor charges to 70% of the supply through 1 M.
        let exact = 0.05 * -(0.3f64.ln()) * f64::from(RATE);
        assert!((f64::from(low) - exact).abs() < exact * 0.03, "{low} {exact}");
    }

    #[test]
    fn a_circuit_at_rest_follows_an_input_that_changes() {
        // Two filters one after the other: the second rests once the first does.
        let mut c = circuit(
            "input IN\nres A 10000\ncap C 1e-7\nres B 10000\ncap D 1e-7\nnet IN A.1\n\
             net A.2 C.1 B.1\nnet B.2 D.1 OUTPUT\nnet C.2 D.2 GND",
        );
        let input = c.voltage("IN").unwrap();
        c.set_volts(input, 1.0);
        let (v, _) = run(&mut c, 0.5, 0.0);
        assert!((v - 1.0).abs() < 1e-6, "{v}");
        c.set_volts(input, 3.0);
        let (v, _) = run(&mut c, 0.5, 0.0);
        assert!((v - 3.0).abs() < 1e-6, "{v}");
    }

    #[test]
    fn a_loaded_circuit_goes_on_as_the_saved_one() {
        let text = include_str!("../netlists/spacfury.net");
        let mut a = Circuit::new(text, RATE, &[]).unwrap();
        for bit in [1, 3] {
            let input = a.input(&format!("I_HI_D{bit}")).unwrap();
            a.set(input, true);
        }
        for _ in 0..5000 {
            a.step();
        }
        let mut io = StateIo::save();
        a.state(&mut io);
        let mut b = Circuit::new(text, RATE, &[]).unwrap();
        let mut io = StateIo::load(io.into_bytes());
        b.state(&mut io);
        assert_eq!(io.failed(), None);
        for i in 0..5000 {
            assert_eq!(a.step().to_bits(), b.step().to_bits(), "sample {i}");
        }
    }
}
