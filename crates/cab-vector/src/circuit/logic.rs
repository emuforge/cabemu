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
    /// Whether it changes only at its clock's edge, from its other inputs and its register.
    fn edges(&self) -> bool {
        matches!(
            self,
            Self::D | Self::Jk | Self::Count163 | Self::Ripple(_) | Self::Shift164 | Self::Store
        )
    }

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

/// A gate as it runs: where its signals are in the lists of all, its inputs a bit each, its
/// register and the bits of it that changed and are not on its outputs yet, and whether its clock
/// has ticked (or the level of the clock of those that listen to both edges).
#[derive(Clone, Debug)]
struct Chip {
    kind: Kind,
    /// A bit for each input.
    all: u16,
    ins: u16,
    outs: u32,
    reg: u32,
    delta: u32,
    /// The bits of the register whose signals are heard: by gates, or as a mean.
    heard: u32,
    last: bool,
    /// Whether its clock's edge left it as it was, and nothing else of it changed since: the next
    /// edge does the same.
    idle: bool,
}

/// Which gates listen to a signal: from and to in the list of listeners; and whether its mean is
/// kept.
#[derive(Clone, Copy, Debug, Default)]
struct Ears {
    from: u32,
    to: u32,
    averaged: bool,
}

/// A gate that listens to a signal: with which of its inputs, and to what.
#[derive(Clone, Copy, Debug)]
struct Listener {
    gate: u32,
    bit: u16,
    ear: Ear,
}

/// What makes a clock tick.
#[derive(Clone, Debug)]
pub enum Pace {
    /// Half a period, in samples.
    Fixed(f64),
    /// Half a period in seconds, from voltages; the least it can be in samples; and whether it stands
    /// still at the top of its range.
    Curve(Expr, Vec<usize>, f64, bool),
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
}

/// A signal's level over the sample, for the analog parts it drives.
#[derive(Clone, Copy, Debug, Default)]
struct Mean {
    since: f64,
    sum: f64,
    /// Whether it changed in the last sample.
    moved: bool,
}

/// The digital half of a circuit.
#[derive(Clone, Debug, Default)]
pub struct Logic {
    /// Each signal's level.
    pub level: Vec<bool>,
    chips: Vec<Chip>,
    /// The signals out of all gates, 32 places for each.
    outs: Vec<u32>,
    clocks: Vec<Clock>,
    proms: Vec<Vec<u8>>,
    /// The gates that listen to each signal, and where each signal's are.
    heard: Vec<Listener>,
    ears: Vec<Ears>,
    /// Those whose mean is not their level.
    moved: Vec<usize>,
    mean: Vec<Mean>,
    ticks: Vec<Tick>,
    /// The voltages each clock's curve was last worked out for, and what came out.
    paces: Vec<([f64; 4], f64)>,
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
        let mut ears = Vec::with_capacity(level.len());
        for (s, &averaged) in averaged.iter().enumerate().take(level.len()) {
            let from = heard.len() as u32;
            for (g, gate) in gates.iter().enumerate() {
                for (pin, _) in gate.ins.iter().enumerate().filter(|i| *i.1 == s) {
                    heard.push(Listener { gate: g as u32, bit: 1 << pin, ear: gate.kind.ear(pin) });
                }
            }
            ears.push(Ears { from, to: heard.len() as u32, averaged });
        }
        let word = |ins: &[usize]| {
            ins.iter().enumerate().fold(0, |w, (i, s)| w | u16::from(level[*s]) << i)
        };
        let mut outs = Vec::new();
        let chips: Vec<Chip> = gates
            .into_iter()
            .map(|g| {
                let to = outs.len() as u32;
                outs.extend((0..32).map(|i| g.outs.get(i).map_or(u32::MAX, |s| *s as u32)));
                Chip {
                    ins: word(&g.ins),
                    kind: g.kind,
                    all: ((1u32 << g.ins.len()) - 1) as u16,
                    outs: to,
                    reg: 0,
                    delta: u32::MAX,
                    heard: u32::MAX,
                    last: false,
                    idle: false,
                }
            })
            .collect();
        let ticks = clocks
            .iter()
            .map(|c| Tick {
                at: if let Pace::Fixed(half) = c.pace { half } else { 0.0 },
                shift: 0x1_FFFF,
            })
            .collect();
        let mut logic = Self {
            mean: vec![Mean::default(); level.len()],
            queue: (0..chips.len() as u32).collect(),
            level,
            chips,
            outs,
            paces: vec![([f64::NAN; 4], 0.0); clocks.len()],
            clocks,
            proms,
            heard,
            ears,
            ticks,
            sample: 1.0 / rate,
            ..Self::default()
        };
        for c in &mut logic.chips {
            c.heard = (0..32).fold(0, |m, b| {
                let out = logic.outs[(c.outs + b) as usize];
                let e = logic.ears.get(out as usize).copied().unwrap_or_default();
                m | u32::from(out != u32::MAX && (e.averaged || e.from != e.to)) << b
            });
        }
        logic.settle(0.0);
        logic.moved.clear();
        logic.mean.fill(Mean::default());
        logic
    }

    /// Makes every gate's inputs from the levels.
    fn hear(&mut self) {
        for c in &mut self.chips {
            c.ins = 0;
            c.idle = false;
        }
        for (s, _) in self.level.iter().enumerate().filter(|l| *l.1) {
            let e = self.ears[s];
            for l in &self.heard[e.from as usize..e.to as usize] {
                self.chips[l.gate as usize].ins |= l.bit;
            }
        }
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
        for &s in &self.moved {
            self.mean[s].moved = false;
        }
        self.moved.clear();
        loop {
            // The first of what happens in this sample.
            let (mut first, mut second) = (1.0, 1.0);
            let mut who = None;
            for (i, t) in self.ticks.iter().enumerate() {
                if t.at < first {
                    second = first;
                    (first, who) = (t.at, Some((0, i)));
                } else if t.at < second {
                    second = t.at;
                }
            }
            for (i, d) in self.due.iter().enumerate() {
                if d.0 < first {
                    second = first;
                    (first, who) = (d.0, Some((1, i)));
                } else if d.0 < second {
                    second = d.0;
                }
            }
            for (i, s) in self.shots.iter().enumerate() {
                if s.1 < first {
                    second = first;
                    (first, who) = (s.1, Some((2, i)));
                } else if s.1 < second {
                    second = s.1;
                }
            }
            match who {
                None => break,
                Some((0, i)) => {
                    // A fast clock ticks on up to what else happens.
                    let shots = self.shots.len();
                    self.tick(i, first, volts);
                    while self.ticks[i].at < second && self.shots.len() == shots {
                        self.settle(first);
                        if self.coast(i, second) {
                            break;
                        }
                        first = self.ticks[i].at;
                        self.tick(i, first, volts);
                    }
                }
                Some((1, i)) => {
                    let (_, signal, level) = self.due.remove(i);
                    self.set(signal, level, first);
                }
                Some((_, i)) => {
                    let (gate, _) = self.shots.remove(i);
                    let c = &mut self.chips[gate];
                    c.idle = false;
                    c.delta |= std::mem::take(&mut c.reg);
                    self.queue.push(gate as u32);
                }
            }
            self.settle(first);
        }
        for t in &mut self.ticks {
            t.at -= 1.0;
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
        self.mean[signal].moved
    }

    /// The signals that changed in the last sample, and how much of it each was high.
    pub fn means(&mut self, mut to: impl FnMut(usize, f64)) {
        for &s in &self.moved {
            to(s, std::mem::take(&mut self.mean[s].sum));
        }
    }

    /// Runs a clock of fixed pace on up to `until` when none of what it drives does anything at its
    /// edges and its mean is not kept; gives whether it did.
    fn coast(&mut self, i: usize, until: f64) -> bool {
        let Pace::Fixed(half) = self.clocks[i].pace else { return false };
        let out = self.clocks[i].out;
        let e = self.ears[out];
        let listeners = &self.heard[e.from as usize..e.to as usize];
        let edges = |l: &Listener| matches!(l.ear, Ear::Rise | Ear::Fall);
        if e.averaged || !listeners.iter().all(|l| edges(l) && self.chips[l.gate as usize].idle) {
            return false;
        }
        let mut odd = false;
        while self.ticks[i].at < until {
            self.ticks[i].at += half;
            odd = !odd;
        }
        if odd {
            let level = !self.level[out];
            self.level[out] = level;
            for l in listeners {
                let c = &mut self.chips[l.gate as usize];
                c.ins = if level { c.ins | l.bit } else { c.ins & !l.bit };
            }
        }
        true
    }

    fn tick(&mut self, i: usize, at: f64, volts: &[f64]) {
        let out = self.clocks[i].out;
        match &self.clocks[i].pace {
            Pace::Fixed(half) => {
                self.ticks[i].at += half;
                self.set(out, !self.level[out], at);
            }
            Pace::Curve(curve, args, least, stands) => {
                let mut a = [0.0; 4];
                for (a, net) in a.iter_mut().zip(args) {
                    *a = volts[*net];
                }
                let was = &self.paces[i].0;
                let same = a.iter().zip(was).all(|(a, w)| (a - w).abs() < 1e-5);
                if !same {
                    self.paces[i] = (a, curve.eval(&a));
                }
                let half = self.paces[i].1;
                if *stands && half <= STANDS {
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
        let e = self.ears[signal];
        if e.averaged {
            let m = &mut self.mean[signal];
            if m.since == 0.0 && m.sum == 0.0 {
                self.moved.push(signal);
                m.moved = true;
            }
            if !level {
                m.sum += at - m.since;
            }
            m.since = at.max(1e-12);
        }
        for l in &self.heard[e.from as usize..e.to as usize] {
            let c = &mut self.chips[l.gate as usize];
            c.ins = if level { c.ins | l.bit } else { c.ins & !l.bit };
            let tick = match l.ear {
                Ear::Both => {
                    c.idle = false;
                    self.queue.push(l.gate);
                    continue;
                }
                Ear::Rise => level,
                Ear::Fall => !level,
                Ear::None => {
                    c.idle = false;
                    false
                }
            };
            if tick && !c.idle {
                c.last = true;
                self.queue.push(l.gate);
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
                let c = &mut self.chips[self.queue[i] as usize];
                let (mut delta, reg, outs) = (std::mem::take(&mut c.delta), c.reg, c.outs);
                // Signals that nothing hears only take their level.
                let mut quiet = delta & !c.heard;
                delta &= c.heard;
                while quiet != 0 {
                    let bit = quiet.trailing_zeros();
                    quiet &= quiet - 1;
                    let out = self.outs[(outs + bit) as usize];
                    if out != u32::MAX {
                        self.level[out as usize] = reg >> bit & 1 != 0;
                    }
                }
                while delta != 0 {
                    let bit = delta.trailing_zeros();
                    delta &= delta - 1;
                    let out = self.outs[(outs + bit) as usize];
                    if out != u32::MAX {
                        self.set(out as usize, reg >> bit & 1 != 0, at);
                    }
                }
            }
            (n, until) = (until, self.queue.len());
        }
        self.queue.clear();
    }

    fn gate(&mut self, g: usize, at: f64) {
        let gate = &mut self.chips[g];
        let ins = gate.ins;
        let pin = |i: u32| ins >> i & 1 != 0;
        let last = std::mem::take(&mut gate.last);
        // A clock's edge, for those that hear only that one.
        let ticked = last;
        let old = gate.reg;
        let reg = match gate.kind {
            Kind::And(not) => u32::from((ins == gate.all) != not),
            Kind::Or(not) => u32::from((ins != 0) != not),
            Kind::Xor => u32::from(ins == 1 || ins == 2),
            Kind::Buffer => u32::from(ins),
            Kind::Not => u32::from(ins ^ 1),
            Kind::D => {
                let q = if !pin(0) {
                    false
                } else if !pin(3) {
                    true
                } else if ticked {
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
                let q = old & 1 != 0;
                let q = if !pin(3) {
                    false
                } else if !pin(4) {
                    true
                } else if ticked {
                    (pin(0) && !q) || (!pin(1) && q)
                } else {
                    q
                };
                if q { 1 } else { 2 }
            }
            Kind::Count163 => {
                let mut n = old & 15;
                if ticked {
                    n = if !pin(0) {
                        0
                    } else if !pin(8) {
                        u32::from(ins >> 2 & 15)
                    } else if pin(6) && pin(7) {
                        (n + 1) & 15
                    } else {
                        n
                    };
                }
                n | u32::from(n == 15 && pin(7)) << 4
            }
            Kind::Ripple(bits) => {
                if pin(1) {
                    0
                } else {
                    (old + u32::from(ticked)) & ((1 << bits) - 1)
                }
            }
            Kind::Shift164 => {
                if !pin(3) {
                    0
                } else if ticked {
                    (old << 1 | u32::from(pin(0) && pin(1))) & 0xFF
                } else {
                    old
                }
            }
            Kind::Store => {
                if ticked && !pin(0) {
                    u32::from(pin(1))
                } else {
                    old
                }
            }
            Kind::Address => {
                let bit = ins & 7;
                let kept = if pin(5) { old } else { 0 };
                if pin(4) { kept } else { kept & !(1 << bit) | u32::from(pin(3)) << bit }
            }
            Kind::Decade => {
                let now = pin(0) && !pin(1);
                gate.last = now;
                // The count is kept above the decoded outputs.
                let mut n = old >> 16;
                if pin(2) {
                    n = 0;
                } else if now && !last {
                    n = (n + 1) % 10;
                }
                n << 16 | 1 << n | u32::from(n < 5) << 10
            }
            Kind::Prom(rom) => {
                let rom = &self.proms[usize::from(rom)];
                u32::from(rom.get(usize::from(ins & 0xFF)).copied().unwrap_or(0) & 15)
            }
            Kind::OneShot(length) => {
                let now = pin(0);
                gate.last = now;
                if !pin(1) {
                    self.shots.retain(|s| s.0 != g);
                    2
                } else if now && !last {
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
        let gate = &mut self.chips[g];
        gate.delta |= reg ^ old;
        gate.reg = reg;
        // Only gates that hear their clock's edge alone are evaluated with `ticked` by it.
        gate.idle = ticked && reg == old && gate.kind.edges();
    }
}

impl Stateful for Logic {
    fn state(&mut self, io: &mut StateIo) {
        self.level.state(io);
        let mut regs: Vec<u32> = self.chips.iter().map(|c| c.reg).collect();
        let mut last: Vec<bool> = self.chips.iter().map(|c| c.last).collect();
        regs.state(io);
        last.state(io);
        let mut ticks: Vec<(f64, u32)> = self.ticks.iter().map(|t| (t.at, t.shift)).collect();
        ticks.state(io);
        self.shots.state(io);
        self.due.state(io);
        self.paces.state(io);
        self.moved.state(io);
        if io.loading() {
            for (t, (at, shift)) in self.ticks.iter_mut().zip(ticks) {
                *t = Tick { at, shift };
            }
            self.level.resize(self.mean.len(), false);
            for (c, (reg, last)) in self.chips.iter_mut().zip(regs.into_iter().zip(last)) {
                (c.reg, c.last) = (reg, last);
            }
            self.hear();
            self.shots.retain(|s| s.0 < self.chips.len());
            self.due.retain(|d| d.1 < self.level.len());
            self.mean.fill(Mean::default());
            self.paces.resize(self.clocks.len(), ([f64::NAN; 4], 0.0));
            self.moved.retain(|s| *s < self.mean.len());
            for &s in &self.moved {
                self.mean[s].moved = true;
            }
        }
    }
}
