//! The digital chips of a circuit: gates, flip-flops, counters, shift registers, clocks and noise
//! registers, each change worked out at its own time within a sample.

use forge_state::{StateIo, Stateful};

use super::expr::Expr;

/// What a chip does with its inputs.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// All inputs high; inverted when true.
    And(bool),
    /// Any input high; inverted when true.
    Or(bool),
    /// Inputs that differ.
    Xor,
    /// The input.
    Buffer,
    /// The input, inverted.
    Not,
    /// 7474: clear, D, clock, preset; Q, /Q.
    D,
    /// 7475: D, enable; Q, /Q.
    Latch,
    /// 74107 and 74113: J, K, clock (falling), clear, preset; Q, /Q.
    Jk,
    /// 74163: clear, clock, A to D, enables P and T, load; QA to QD, carry.
    Count163,
    /// 74393 and 4024: clock (falling), reset; this many outputs.
    Ripple(u8),
    /// 74164: A, B, clock, clear; QA to QH.
    Shift164,
    /// 74377, one bit: enable (low), D, clock; Q.
    Store,
    /// 74259: A0 to A2, D, enable (low), clear (low); Q0 to Q7.
    Address,
    /// 4017: clock, enable (low), reset; Q0 to Q9, carry.
    Decade,
    /// A PROM of 256 nibbles: A0 to A7; four outputs. Which ROM it is.
    Prom(u8),
    /// A one-shot: trigger (a rise), clear (low); Q, /Q. How long it runs, in samples.
    OneShot(f64),
}

/// A chip, or one of the equal parts in it.
#[derive(Clone, Debug)]
pub struct Gate {
    /// What it does.
    pub kind: Kind,
    /// The signals it listens to.
    pub ins: Vec<usize>,
    /// The signals it drives.
    pub outs: Vec<usize>,
}

impl Kind {
    /// Which changes of its input `pin` matter to it.
    fn ear(&self, pin: usize) -> Ear {
        match (self, pin) {
            (Self::D | Self::Shift164 | Self::Store, 2) | (Self::Count163, 1) => Ear::Rise,
            (Self::Jk, 2) | (Self::Ripple(_), 0) => Ear::Fall,
            (Self::D | Self::Store, 1) | (Self::Jk | Self::Shift164, 0 | 1) => Ear::None,
            (Self::Store, 0) | (Self::Count163, 0 | 2..=6 | 8) => Ear::None,
            _ => Ear::Both,
        }
    }
}

/// Which changes of an input matter.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ear {
    Both,
    /// A clock's, which rises.
    Rise,
    /// A clock's, which falls.
    Fall,
    /// None: it is looked at when a clock ticks.
    None,
}

/// Where a gate's signals are in the lists of all.
#[derive(Clone, Debug)]
struct Wires {
    kind: Kind,
    ins: (u32, u32),
    outs: u32,
}

/// What makes a clock tick.
#[derive(Clone, Debug)]
pub enum Pace {
    /// Half a period, in samples.
    Fixed(f64),
    /// Half a period in seconds, from voltages, and the least it can be in samples.
    Curve(Expr, Vec<usize>, f64),
    /// MM5837: clocks a sample, of a 17-stage register whose last stage is the output.
    Noise(f64),
}

/// A part that changes by itself.
#[derive(Clone, Debug)]
pub struct Clock {
    /// What makes it tick.
    pub pace: Pace,
    /// The signal it drives.
    pub out: usize,
}

/// The state of a clock.
#[derive(Clone, Copy, Debug, Default)]
struct Tick {
    /// When it ticks next, in samples from the start of the next one.
    at: f64,
    shift: u32,
    /// Half a period in seconds, when it was worked out for this sample.
    half: f64,
}

/// A signal's level over the sample, for the analog parts it drives.
#[derive(Clone, Copy, Debug, Default)]
struct Mean {
    since: f64,
    sum: f64,
}

/// The digital half of a circuit.
#[derive(Clone, Debug, Default)]
pub struct Logic {
    /// Each signal's level.
    pub level: Vec<bool>,
    gates: Vec<Wires>,
    /// The signals into all gates, and out of them.
    ins: Vec<u32>,
    outs: Vec<u32>,
    clocks: Vec<Clock>,
    proms: Vec<Vec<u8>>,
    /// The gates that listen to each signal, and to what, and where each signal's begin.
    heard: Vec<(u32, Ear)>,
    hears: Vec<u32>,
    /// Which signals' means are kept.
    averaged: Vec<bool>,
    /// Those whose mean is not their level.
    moved: Vec<usize>,
    mean: Vec<Mean>,
    /// Each gate's register, and the level of its clock.
    regs: Vec<u32>,
    last: Vec<bool>,
    /// The bits of its register that changed and are not on its outputs yet.
    delta: Vec<u32>,
    ticks: Vec<Tick>,
    /// The end of each running one-shot.
    shots: Vec<(usize, f64)>,
    /// Changes from outside, with their times in the next sample.
    due: Vec<(f64, usize, bool)>,
    /// Gates whose inputs have changed.
    queue: Vec<u32>,
    /// Seconds in a sample.
    sample: f64,
}

/// Gates worked out for one change before the circuit is taken to chase its own tail.
const CHASE: usize = 4000;
/// The half period that MAME's curves are held above where they leave what was measured: the
/// oscillator is past anything heard, and stands still here.
const STANDS: f64 = 1.01e-6;

impl Logic {
    /// A circuit of `signals` signals at the levels given. `averaged` says whose means are wanted.
    pub fn new(
        level: Vec<bool>,
        gates: Vec<Gate>,
        clocks: Vec<Clock>,
        averaged: Vec<bool>,
        proms: Vec<Vec<u8>>,
        rate: f64,
    ) -> Self {
        let mut heard = Vec::new();
        let mut hears = vec![0];
        for s in 0..level.len() {
            for (g, gate) in gates.iter().enumerate() {
                for (pin, _) in gate.ins.iter().enumerate().filter(|i| *i.1 == s) {
                    let ear = (g as u32, gate.kind.ear(pin));
                    if ear.1 != Ear::None && !heard[hears[s] as usize..].contains(&ear) {
                        heard.push(ear);
                    }
                }
            }
            hears.push(heard.len() as u32);
        }
        let (mut ins, mut outs) = (Vec::new(), Vec::new());
        let gates: Vec<Wires> = gates
            .into_iter()
            .map(|g| {
                let from = (ins.len() as u32, g.ins.len() as u32);
                let to = outs.len() as u32;
                ins.extend(g.ins.iter().map(|s| *s as u32));
                outs.extend((0..32).map(|i| g.outs.get(i).map_or(u32::MAX, |s| *s as u32)));
                Wires { kind: g.kind, ins: from, outs: to }
            })
            .collect();
        let ticks = clocks
            .iter()
            .map(|c| Tick {
                at: if let Pace::Fixed(half) = c.pace { half } else { 0.0 },
                shift: 0x1_FFFF,
                half: 0.0,
            })
            .collect();
        let mut logic = Self {
            mean: vec![Mean::default(); level.len()],
            regs: vec![0; gates.len()],
            last: vec![false; gates.len()],
            delta: vec![u32::MAX; gates.len()],
            queue: (0..gates.len() as u32).collect(),
            level,
            gates,
            ins,
            outs,
            clocks,
            proms,
            heard,
            hears,
            averaged,
            ticks,
            sample: 1.0 / rate,
            ..Self::default()
        };
        logic.settle(0.0);
        logic.moved.clear();
        logic.mean.fill(Mean::default());
        logic
    }

    /// Changes `signal` at `at` (0 to 1) in the next sample.
    pub fn change(&mut self, at: f64, signal: usize, level: bool) {
        self.due.push((at, signal, level));
    }

    /// Holds clock `i` where it is for the next sample.
    #[inline(always)]
    pub fn pause(&mut self, i: usize) {
        self.ticks[i].at += 1.0;
    }

    /// Runs one sample with the voltages `volts`, which set the pace of some clocks.
    pub fn step(&mut self, volts: &[f64]) {
        self.moved.clear();
        loop {
            // The first of what happens in this sample.
            let mut first = 1.0;
            let mut who = None;
            for (i, t) in self.ticks.iter().enumerate() {
                if t.at < first {
                    (first, who) = (t.at, Some((0, i)));
                }
            }
            for (i, d) in self.due.iter().enumerate() {
                if d.0 < first {
                    (first, who) = (d.0, Some((1, i)));
                }
            }
            for (i, s) in self.shots.iter().enumerate() {
                if s.1 < first {
                    (first, who) = (s.1, Some((2, i)));
                }
            }
            match who {
                None => break,
                Some((0, i)) => self.tick(i, first, volts),
                Some((1, i)) => {
                    let (_, signal, level) = self.due.remove(i);
                    self.set(signal, level, first);
                }
                Some((_, i)) => {
                    let (gate, _) = self.shots.remove(i);
                    self.delta[gate] |= std::mem::take(&mut self.regs[gate]);
                    self.queue.push(gate as u32);
                }
            }
            self.settle(first);
        }
        for t in &mut self.ticks {
            t.at -= 1.0;
            t.half = 0.0;
        }
        for d in &mut self.due {
            d.0 -= 1.0;
        }
        for s in &mut self.shots {
            s.1 -= 1.0;
        }
        for &s in &self.moved {
            let m = &mut self.mean[s];
            if self.level[s] {
                m.sum += 1.0 - m.since;
            }
            m.since = 0.0;
        }
    }

    /// Whether `signal`, one whose mean is kept, changed in the last sample.
    pub fn changed(&self, signal: usize) -> bool {
        self.moved.contains(&signal)
    }

    /// The signals that changed in the last sample, and how much of it each was high.
    pub fn means(&mut self, mut to: impl FnMut(usize, f64)) {
        for &s in &self.moved {
            to(s, std::mem::take(&mut self.mean[s].sum));
        }
    }

    fn tick(&mut self, i: usize, at: f64, volts: &[f64]) {
        let out = self.clocks[i].out;
        match &self.clocks[i].pace {
            Pace::Fixed(half) => {
                self.ticks[i].at += half;
                self.set(out, !self.level[out], at);
            }
            Pace::Curve(curve, args, least) => {
                // The voltages stay for the sample.
                if self.ticks[i].half == 0.0 {
                    let mut a = [0.0; 4];
                    for (a, net) in a.iter_mut().zip(args) {
                        *a = volts[*net];
                    }
                    self.ticks[i].half = curve.eval(&a);
                }
                let half = self.ticks[i].half;
                if half <= STANDS {
                    self.ticks[i].at += 1.0;
                    return;
                }
                self.ticks[i].at += (half / self.sample).max(*least);
                self.set(out, !self.level[out], at);
            }
            Pace::Noise(clocks) => {
                let t = &mut self.ticks[i];
                t.at += 1.0 / clocks;
                let s = t.shift;
                t.shift = s >> 1 | ((s ^ s >> 3) & 1) << 16;
                let level = t.shift & 1 != 0;
                self.set(out, level, at);
            }
        }
    }

    #[inline(always)]
    fn set(&mut self, signal: usize, level: bool, at: f64) {
        if self.level[signal] == level {
            return;
        }
        self.level[signal] = level;
        if self.averaged[signal] {
            let m = &mut self.mean[signal];
            if m.since == 0.0 && m.sum == 0.0 {
                self.moved.push(signal);
            }
            if !level {
                m.sum += at - m.since;
            }
            m.since = at.max(1e-12);
        }
        let ears = self.hears[signal] as usize..self.hears[signal + 1] as usize;
        for &(g, ear) in &self.heard[ears] {
            match ear {
                Ear::Rise if !level => self.last[g as usize] = false,
                Ear::Fall if level => self.last[g as usize] = true,
                _ => self.queue.push(g),
            }
        }
    }

    /// Works out every gate whose inputs changed, until nothing changes. Gates take the same time:
    /// those that change together all see what was there before, so registers with one clock pass
    /// their bits on.
    fn settle(&mut self, at: f64) {
        let (mut n, mut until) = (0, self.queue.len());
        while n < until && n < CHASE {
            for i in n..until {
                self.gate(self.queue[i] as usize, at);
            }
            for i in n..until {
                let g = self.queue[i] as usize;
                let mut delta = std::mem::take(&mut self.delta[g]);
                while delta != 0 {
                    let bit = delta.trailing_zeros();
                    delta &= delta - 1;
                    let out = self.outs[(self.gates[g].outs + bit) as usize];
                    if out != u32::MAX {
                        self.set(out as usize, self.regs[g] >> bit & 1 != 0, at);
                    }
                }
            }
            (n, until) = (until, self.queue.len());
        }
        self.queue.clear();
    }

    fn gate(&mut self, g: usize, at: f64) {
        let gate = &self.gates[g];
        let ins = &self.ins[gate.ins.0 as usize..][..gate.ins.1 as usize];
        let pin = |i: usize| self.level[ins[i] as usize];
        let edge = |i: usize| (pin(i), self.last[g]);
        let mut clock = self.last[g];
        let old = self.regs[g];
        let reg = match &gate.kind {
            Kind::And(not) => u32::from(ins.iter().all(|&s| self.level[s as usize]) != *not),
            Kind::Or(not) => u32::from(ins.iter().any(|&s| self.level[s as usize]) != *not),
            Kind::Xor => u32::from(pin(0) != pin(1)),
            Kind::Buffer => u32::from(pin(0)),
            Kind::Not => u32::from(!pin(0)),
            Kind::D => {
                let (now, was) = edge(2);
                clock = now;
                let q = if !pin(0) {
                    false
                } else if !pin(3) {
                    true
                } else if now && !was {
                    pin(1)
                } else {
                    old & 1 != 0
                };
                if q { 1 } else { 2 }
            }
            Kind::Latch => {
                let q = if pin(1) { pin(0) } else { old & 1 != 0 };
                if q { 1 } else { 2 }
            }
            Kind::Jk => {
                let (now, was) = edge(2);
                clock = now;
                let q = old & 1 != 0;
                let q = if !pin(3) {
                    false
                } else if !pin(4) {
                    true
                } else if was && !now {
                    (pin(0) && !q) || (!pin(1) && q)
                } else {
                    q
                };
                if q { 1 } else { 2 }
            }
            Kind::Count163 => {
                let (now, was) = edge(1);
                clock = now;
                let mut n = old & 15;
                if now && !was {
                    n = if !pin(0) {
                        0
                    } else if !pin(8) {
                        (2..6).fold(0, |n, i| n | u32::from(pin(i)) << (i - 2))
                    } else if pin(6) && pin(7) {
                        (n + 1) & 15
                    } else {
                        n
                    };
                }
                n | u32::from(n == 15 && pin(7)) << 4
            }
            Kind::Ripple(bits) => {
                let (now, was) = edge(0);
                clock = now;
                if pin(1) { 0 } else { (old + u32::from(was && !now)) & ((1 << bits) - 1) }
            }
            Kind::Shift164 => {
                let (now, was) = edge(2);
                clock = now;
                if !pin(3) {
                    0
                } else if now && !was {
                    (old << 1 | u32::from(pin(0) && pin(1))) & 0xFF
                } else {
                    old
                }
            }
            Kind::Store => {
                let (now, was) = edge(2);
                clock = now;
                if now && !was && !pin(0) { u32::from(pin(1)) } else { old }
            }
            Kind::Address => {
                let bit = u32::from(pin(0)) | u32::from(pin(1)) << 1 | u32::from(pin(2)) << 2;
                let kept = if pin(5) { old } else { 0 };
                if pin(4) { kept } else { kept & !(1 << bit) | u32::from(pin(3)) << bit }
            }
            Kind::Decade => {
                let now = pin(0) && !pin(1);
                clock = now;
                // The count is kept above the decoded outputs.
                let mut n = old >> 16;
                if pin(2) {
                    n = 0;
                } else if now && !self.last[g] {
                    n = (n + 1) % 10;
                }
                n << 16 | 1 << n | u32::from(n < 5) << 10
            }
            Kind::Prom(rom) => {
                let a = (0..8).fold(0, |a, i| a | usize::from(pin(i)) << i);
                u32::from(self.proms[usize::from(*rom)].get(a).copied().unwrap_or(0) & 15)
            }
            Kind::OneShot(length) => {
                let (now, was) = edge(0);
                clock = now;
                let length = *length;
                if !pin(1) {
                    self.shots.retain(|s| s.0 != g);
                    2
                } else if now && !was {
                    self.shots.retain(|s| s.0 != g);
                    self.shots.push((g, at + length));
                    1
                } else if old == 0 {
                    2
                } else {
                    old
                }
            }
        };
        self.last[g] = clock;
        self.delta[g] |= reg ^ old;
        self.regs[g] = reg;
    }
}

impl Stateful for Logic {
    fn state(&mut self, io: &mut StateIo) {
        self.level.state(io);
        self.regs.state(io);
        self.last.state(io);
        let mut ticks: Vec<(f64, u32)> = self.ticks.iter().map(|t| (t.at, t.shift)).collect();
        ticks.state(io);
        self.shots.state(io);
        self.due.state(io);
        if io.loading() {
            for (t, (at, shift)) in self.ticks.iter_mut().zip(ticks) {
                *t = Tick { at, shift, half: 0.0 };
            }
            self.level.resize(self.mean.len(), false);
            self.regs.resize(self.gates.len(), 0);
            self.last.resize(self.gates.len(), false);
            self.shots.retain(|s| s.0 < self.gates.len());
            self.due.retain(|d| d.1 < self.level.len());
            self.mean.fill(Mean::default());
            self.moved.clear();
        }
    }
}
