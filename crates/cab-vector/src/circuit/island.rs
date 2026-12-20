//! A group of analog parts whose voltages depend on each other, worked out together a sample at a
//! time.
//!
//! The equations are the nodes' currents (nodal analysis). Capacitors are stepped so that a single
//! one with its resistance is exact. All that is linear is solved once for each position of the
//! switches and each op amp at its limits, so that a sample takes one product of a small matrix; what
//! is left for junctions is as many unknowns as there are junctions that conduct (Newton's method).

use super::math::{exp, quick, solve, tanh};

/// The most fours of rows, and the most bends that depend on each other, in one island.
const MOST_GROUPS: usize = 7;
const MOST_BENDS: usize = 16;

/// The voltage kT/q at 27 degrees.
pub const VT: f64 = 0.02586;
/// Gain of an op amp without feedback.
const GAIN: f64 = 2e5;
/// Conductance from every node to ground, so that none floats.
const LEAK: f64 = 1e-12;

/// Where a net is, seen from the island.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Loc {
    /// One of its own.
    Own(usize),
    /// One that something else drives.
    Out(usize),
    /// One that never changes.
    Fixed(f64),
}

/// How a current depends on a voltage.
#[derive(Clone, Copy, Debug)]
pub enum Law {
    /// `is * (exp(v / vt) - 1)`.
    Junction {
        /// Saturation current.
        is: f64,
        /// The voltage that multiplies the current by e.
        vt: f64,
    },
    /// A transconductance amplifier: its bias current times `tanh(v / 2 VT)`. Which amplifier it is.
    Ota(usize),
}

impl Law {
    /// The current at `v` volts, and how it grows with them.
    #[inline(always)]
    fn current(self, v: f64, bias: &[f64]) -> (f64, f64) {
        match self {
            Self::Junction { is, vt } => {
                let e = is * exp(v / vt);
                (e - is, e / vt)
            }
            Self::Ota(which) => {
                let (t, s) = tanh(v / (2.0 * VT));
                (bias[which] * t, bias[which] * s / (2.0 * VT))
            }
        }
    }
}

/// A part whose current depends on a voltage other than in proportion.
#[derive(Clone, Debug)]
pub struct Bend {
    /// The current's dependence.
    pub law: Law,
    /// The nets whose difference it depends on.
    pub on: (usize, usize),
    /// Where the current goes: the share of it that comes into each net.
    pub into: Vec<(usize, f64)>,
}

/// An op amp.
#[derive(Clone, Copy, Debug)]
pub struct OpAmp {
    /// The input that is not inverted.
    pub plus: usize,
    /// The inverted input.
    pub minus: usize,
    /// The output.
    pub out: usize,
    /// How low and how high the output goes.
    pub range: (f64, f64),
    /// How fast the output moves for a volt between the inputs, in volts a second; 0 for at once.
    pub pace: f64,
}

/// The parts of an island.
#[derive(Clone, Debug, Default)]
pub struct Parts {
    /// Nets worked out here.
    pub nets: Vec<usize>,
    /// Resistors, as conductances.
    pub resistors: Vec<(usize, usize, f64)>,
    /// Capacitors.
    pub caps: Vec<(usize, usize, f64)>,
    /// Switches: between two nets, the conductance when closed, and which of the circuit's switches.
    pub switches: Vec<(usize, usize, f64, usize)>,
    /// Op amps whose output is here.
    pub amps: Vec<OpAmp>,
    /// Junctions and amplifiers.
    pub bends: Vec<Bend>,
    /// The nets that something outside wants to know.
    pub wanted: Vec<usize>,
    /// Currents that something outside wants to know: shares of the bends' currents.
    pub meters: Vec<(usize, Vec<(usize, f64)>)>,
}

/// Where an op amp's output is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    Low,
    Free,
    High,
}

/// The equations solved for one position of the switches and op amps.
#[derive(Clone, Debug)]
struct Solved {
    mask: u64,
    /// What each of what drives the island (a column) adds to what is wanted, column after column of
    /// [`groups`] fours.
    h: Vec<[f64; 4]>,
    /// The same of the tight bends to themselves, a row after another.
    bent: Vec<f64>,
    /// For each capacitor, its conductance in the step, and how much of its last current it keeps.
    caps: Vec<(f64, f64)>,
    /// How an op amp's inputs follow its output while it is held at a limit.
    loops: Vec<f64>,
    /// How fast each capacitor alone loses its voltage, per sample.
    rates: Vec<f64>,
}

/// One capacitor charging: its voltage `v` goes to `to` at `rate` a sample, and each net wanted is at
/// its `at.0 + at.1 * v`.
#[derive(Clone, Debug, Default)]
pub struct Charge {
    to: f64,
    rate: f64,
    /// What is left of the way after a whole sample.
    left: f64,
    at: Vec<(f64, f64)>,
}

impl Charge {
    /// Where `v` is after `time` samples.
    #[inline(always)]
    pub fn after(&self, v: f64, time: f64) -> f64 {
        let left = if time == 1.0 { self.left } else { exp(-self.rate * time) };
        self.to + (v - self.to) * left
    }

    /// When the net wanted as number `net` comes to `volts`, from a capacitor at `v`.
    #[inline(always)]
    pub fn when(&self, v: f64, net: usize, volts: f64) -> f64 {
        let (base, by) = self.at[net];
        let ratio = ((volts - base) / by - self.to) / (v - self.to);
        if ratio > 0.0 && ratio < 1.0 { -ratio.ln() / self.rate } else { f64::INFINITY }
    }

    /// The voltage of the net wanted as number `net` with the capacitor at `v`.
    #[inline(always)]
    pub fn net(&self, v: f64, net: usize) -> f64 {
        self.at[net].0 + self.at[net].1 * v
    }
}

/// A group of analog parts.
#[derive(Clone, Debug)]
pub struct Island {
    parts: Parts,
    /// Nets outside that drive it.
    outs: Vec<usize>,
    /// Samples a second, and steps taken for each.
    steps: u32,
    dt: f64,
    /// The length of a sample, and whether a step is that long now.
    sample: f64,
    coarse: bool,
    /// Samples to go before it tries a whole one again, after one in which an op amp swung.
    wait: u8,
    /// What it was before a long step, to go back to.
    spare: Box<Spare>,
    solved: Vec<Solved>,
    now: usize,
    at: Vec<At>,
    /// Each capacitor's voltage and current.
    cap: Vec<(f64, f64)>,
    /// What drives it now: 1, the nets outside, the loose bends' currents, the capacitors, the tight
    /// bends' currents.
    drive: Vec<f64>,
    /// How many bends are tight, the first ones: their voltage depends on this island. The others'
    /// voltages are outside.
    tight: usize,
    /// Whether an amplifier is among them.
    ota: bool,
    /// The voltage under which each tight bend does not conduct.
    offs: Vec<f64>,
    /// The tight bends' voltages, and those at which each conducted last.
    volts: Vec<f64>,
    held: Vec<f64>,
    /// Where each tight bend's current was last worked out.
    seen: Vec<Seen>,
    /// The rows worked out, in fours.
    rows: Vec<[f64; 4]>,
    /// Nothing moves until something outside does.
    still: bool,
    /// The switches' positions in the last step.
    switched: u64,
}

/// What a step changes in an island.
#[derive(Clone, Debug, Default)]
struct Spare {
    at: Vec<At>,
    cap: Vec<(f64, f64)>,
    drive: Vec<f64>,
    volts: Vec<f64>,
    held: Vec<f64>,
    seen: Vec<Seen>,
    rows: Vec<[f64; 4]>,
    still: bool,
    switched: u64,
}

/// From here on, the nets outside are the last outputs of the island's own op amps that take their
/// time.
const LAST: usize = usize::MAX / 2;

/// What the rows of the matrix are, in order.
struct Rows {
    bends: usize,
    amps: usize,
    wanted: usize,
}

/// The fours in a column of so many rows.
const fn groups(rows: usize) -> usize {
    rows.div_ceil(4)
}

/// Adds to `rows` each column of `columns` times its `by`.
#[inline(always)]
fn add<const G: usize>(rows: &mut [[f64; 4]; G], columns: &[[f64; 4]], by: &[f64]) {
    let mut sum = *rows;
    for (column, by) in columns.as_chunks::<G>().0.iter().zip(by) {
        for (r, c) in sum.iter_mut().zip(column) {
            for i in 0..4 {
                r[i] += c[i] * by;
            }
        }
    }
    *rows = sum;
}

impl Island {
    /// An island of `parts`, stepped `steps` times a sample at `rate` samples a second. `fixed`
    /// gives the voltage of nets that never change.
    pub fn new(
        mut parts: Parts,
        fixed: &dyn Fn(usize) -> Option<f64>,
        rate: f64,
        steps: u32,
    ) -> Self {
        parts.nets.sort_unstable();
        let mut order: Vec<usize> = (0..parts.bends.len()).collect();
        let own = |n: usize| parts.nets.binary_search(&n).is_ok();
        order.sort_by_key(|&i| !(own(parts.bends[i].on.0) || own(parts.bends[i].on.1)));
        parts.bends = order.iter().map(|&i| parts.bends[i].clone()).collect();
        for (_, shares) in &mut parts.meters {
            for (b, _) in shares {
                *b = order.iter().position(|o| o == b).unwrap_or(0);
            }
        }
        let own = |n: usize| parts.nets.binary_search(&n).is_ok();
        let tight = parts.bends.iter().filter(|b| own(b.on.0) || own(b.on.1)).count();
        assert!(tight <= MOST_BENDS, "{tight} junctions in one island");
        let offs = parts.bends[..tight]
            .iter()
            .map(|b| match b.law {
                Law::Junction { is, vt } => vt * (1.0 + OFF / is).ln(),
                Law::Ota(_) => f64::NEG_INFINITY,
            })
            .collect();
        let slow = parts.amps.iter().enumerate().filter(|a| a.1.pace > 0.0);
        let mut outs: Vec<usize> = slow.map(|(k, _)| LAST + k).collect();
        {
            let mut see = |n: usize| {
                if fixed(n).is_none() && !parts.nets.contains(&n) && !outs.contains(&n) {
                    outs.push(n);
                }
            };
            for &(a, b, _) in parts.resistors.iter().chain(&parts.caps) {
                see(a);
                see(b);
            }
            for &(a, b, ..) in &parts.switches {
                see(a);
                see(b);
            }
            for a in &parts.amps {
                see(a.plus);
                see(a.minus);
            }
            for b in &parts.bends[..tight] {
                see(b.on.0);
                see(b.on.1);
            }
        }
        let n = 1 + outs.len() + parts.caps.len() + parts.bends.len();
        let rows = parts.caps.len() + tight + 2 * parts.amps.len() + parts.wanted.len();
        assert!(groups(rows) <= MOST_GROUPS, "{rows} rows in one island");
        let mut drive = vec![0.0; n];
        drive[0] = 1.0;
        Self {
            outs,
            steps,
            dt: 1.0 / (rate * f64::from(steps)),
            sample: 1.0 / rate,
            coarse: false,
            wait: 0,
            spare: Box::default(),
            solved: Vec::new(),
            now: 0,
            at: vec![At::Free; parts.amps.len()],
            cap: vec![(0.0, 0.0); parts.caps.len()],
            drive,
            tight,
            ota: parts.bends[..tight].iter().any(|b| matches!(b.law, Law::Ota(_))),
            offs,
            volts: vec![0.0; tight],
            held: vec![0.0; tight],
            seen: vec![UNSEEN; tight],
            rows: vec![[0.0; 4]; groups(rows)],
            still: false,
            switched: 0,
            parts,
        }
    }

    /// The island with its comparators (op amps whose feedback pushes them on) at a limit, and in
    /// `steps` a sample when it has any that can swing.
    pub fn swinging(mut self, fixed: &dyn Fn(usize) -> Option<f64>, rate: f64, steps: u32) -> Self {
        if self.at.is_empty() {
            return self;
        }
        self.at.fill(At::Low);
        let loops = self.solve(fixed, 0, 0).loops;
        self.at = loops.iter().map(|l| if *l < -1e-6 { At::Free } else { At::Low }).collect();
        if loops.iter().any(|l| *l > 1e-3) && self.steps == 1 {
            self.steps = steps;
            self.dt = 1.0 / (rate * f64::from(steps));
        }
        self
    }

    /// Takes the whole sample in one step, as one that takes several does while none of its op amps
    /// comes to or leaves a limit: gives whether none did, and nothing when it waits. When one did,
    /// [`Self::undo`] goes back.
    #[inline(never)]
    pub fn whole(
        &mut self,
        fixed: &dyn Fn(usize) -> Option<f64>,
        volts: &[f64],
        closed: &[bool],
        bias: &[f64],
    ) -> Option<bool> {
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        let spare = &mut *self.spare;
        spare.at.clone_from(&self.at);
        spare.cap.clone_from(&self.cap);
        spare.drive.clone_from(&self.drive);
        spare.volts.clone_from(&self.volts);
        spare.held.clone_from(&self.held);
        spare.seen.clone_from(&self.seen);
        spare.rows.clone_from(&self.rows);
        (spare.still, spare.switched) = (self.still, self.switched);
        let fine = self.dt;
        (self.coarse, self.dt) = (true, self.sample);
        self.step(fixed, volts, closed, bias);
        (self.coarse, self.dt) = (false, fine);
        Some(self.at == self.spare.at)
    }

    /// Goes back to where it was before [`Self::whole`], which then waits a few samples.
    #[inline(never)]
    pub fn undo(&mut self) {
        self.wait = 4;
        let spare = &mut *self.spare;
        std::mem::swap(&mut self.at, &mut spare.at);
        std::mem::swap(&mut self.cap, &mut spare.cap);
        std::mem::swap(&mut self.drive, &mut spare.drive);
        std::mem::swap(&mut self.volts, &mut spare.volts);
        std::mem::swap(&mut self.held, &mut spare.held);
        std::mem::swap(&mut self.seen, &mut spare.seen);
        std::mem::swap(&mut self.rows, &mut spare.rows);
        (self.still, self.switched) = (spare.still, spare.switched);
    }

    /// The steps it takes for a sample.
    pub fn steps(&self) -> u32 {
        self.steps
    }

    /// What it is made of.
    pub fn parts(&self) -> &Parts {
        &self.parts
    }

    fn rows(&self) -> Rows {
        let bends = self.parts.caps.len();
        let amps = bends + self.tight;
        Rows { bends, amps, wanted: amps + 2 * self.parts.amps.len() }
    }

    /// The equations for the switches as `closed` says and the op amps as they are.
    fn solved(&mut self, fixed: &dyn Fn(usize) -> Option<f64>, switches: u64) {
        let mut mask = switches;
        for a in &self.at {
            mask = mask << 2 | *a as u64;
        }
        mask = mask << 1 | u64::from(self.coarse);
        if self.solved.get(self.now).is_some_and(|s| s.mask == mask) {
            return;
        }
        if let Some(i) = self.solved.iter().position(|s| s.mask == mask) {
            self.now = i;
            return;
        }
        let s = self.solve(fixed, switches, mask);
        self.now = self.solved.len();
        self.solved.push(s);
    }

    #[cold]
    fn solve(&self, fixed: &dyn Fn(usize) -> Option<f64>, switches: u64, mask: u64) -> Solved {
        let p = &self.parts;
        let n = p.nets.len();
        let loc = |net: usize| match p.nets.binary_search(&net) {
            Ok(i) => Loc::Own(i),
            Err(_) => fixed(net).map_or_else(
                || Loc::Out(self.outs.iter().position(|o| *o == net).unwrap_or(0)),
                Loc::Fixed,
            ),
        };
        let out = 1;
        let loose = out + self.outs.len();
        let cap = loose + p.bends.len() - self.tight;
        let bend = cap + p.caps.len();
        let amp = bend + self.tight;
        // The last columns move one op amp's output by a volt.
        let m = amp + p.amps.len();
        let mut a = vec![0.0; n * n];
        let mut b = vec![0.0; n * m];
        for i in 0..n {
            a[i * n + i] = LEAK;
        }
        let join = |a: &mut [f64], b: &mut [f64], x: usize, y: usize, g: f64| {
            for (x, y) in [(x, y), (y, x)] {
                if let Loc::Own(i) = loc(x) {
                    a[i * n + i] += g;
                    match loc(y) {
                        Loc::Own(j) => a[i * n + j] -= g,
                        Loc::Out(k) => b[i * m + out + k] += g,
                        Loc::Fixed(v) => b[i * m] += g * v,
                    }
                }
            }
        };
        for &(x, y, g) in &p.resistors {
            join(&mut a, &mut b, x, y, g);
        }
        for (i, &(x, y, g, _)) in p.switches.iter().enumerate() {
            join(&mut a, &mut b, x, y, if switches >> i & 1 != 0 { g } else { 1e-11 });
        }
        for (k, part) in p.bends.iter().enumerate() {
            let at = if k < self.tight { bend + k } else { loose + k - self.tight };
            for &(net, share) in &part.into {
                if let Loc::Own(i) = loc(net) {
                    b[i * m + at] += share;
                }
            }
        }
        let amps = |a: &mut [f64], b: &mut [f64]| {
            for (k, (o, at)) in p.amps.iter().zip(&self.at).enumerate() {
                let Loc::Own(i) = loc(o.out) else { continue };
                a[i * n..(i + 1) * n].fill(0.0);
                b[i * m..(i + 1) * m].fill(0.0);
                if *at != At::Free {
                    a[i * n + i] = 1.0;
                    b[i * m] = if *at == At::Low { o.range.0 } else { o.range.1 };
                    b[i * m + amp + k] = 1.0;
                    continue;
                }
                a[i * n + i] = -1.0 / GAIN;
                if let Some(last) = self.outs.iter().position(|o| *o == LAST + k) {
                    let by = -1.0 / (o.pace * self.dt);
                    a[i * n + i] += by;
                    b[i * m + out + last] += by;
                }
                for (net, sign) in [(o.plus, 1.0), (o.minus, -1.0)] {
                    match loc(net) {
                        Loc::Own(j) => a[i * n + j] += sign,
                        Loc::Out(k) => b[i * m + out + k] -= sign,
                        Loc::Fixed(v) => b[i * m] -= sign * v,
                    }
                }
            }
        };
        // What resistance each capacitor sees, the others open.
        let mut open = a.clone();
        let mut seen = vec![0.0; n * m];
        for (k, &(x, y, _)) in p.caps.iter().enumerate() {
            for (net, sign) in [(x, 1.0), (y, -1.0)] {
                if let Loc::Own(i) = loc(net) {
                    seen[i * m + cap + k] += sign;
                }
            }
        }
        let keep = b.clone();
        amps(&mut open, &mut seen);
        solve(&mut open, &mut seen, n, m);
        b.copy_from_slice(&keep);
        let mut caps = Vec::with_capacity(p.caps.len());
        let mut rates = Vec::with_capacity(p.caps.len());
        for (k, &(x, y, farads)) in p.caps.iter().enumerate() {
            let at = |net: usize| match loc(net) {
                Loc::Own(i) => seen[i * m + cap + k],
                _ => 0.0,
            };
            let ohms = (at(x) - at(y)).abs().max(1e-3);
            let h = self.dt / (ohms * farads);
            // The share of the step's end that makes one step of a resistor and a capacitor exact.
            let share =
                if h < 1e-4 { 0.5 } else { (1.0 / (1.0 - exp(-h)) - 1.0 / h).clamp(0.5, 1.0) };
            let g = farads / (share * self.dt);
            join(&mut a, &mut b, x, y, g);
            for (net, sign) in [(x, 1.0), (y, -1.0)] {
                if let Loc::Own(i) = loc(net) {
                    b[i * m + cap + k] += sign;
                }
            }
            caps.push((g, (1.0 - share) / share));
            rates.push(h * f64::from(self.steps));
        }
        amps(&mut a, &mut b);
        solve(&mut a, &mut b, n, m);
        let cols = amp;
        let mut h = Vec::with_capacity(self.rows.len() * 4 * cols);
        let mut row = |terms: &[(usize, f64)]| {
            let from = h.len();
            h.resize(from + cols, 0.0);
            for &(net, sign) in terms {
                match loc(net) {
                    Loc::Own(i) => {
                        for c in 0..cols {
                            h[from + c] += sign * b[i * m + c];
                        }
                    }
                    Loc::Out(k) => h[from + out + k] += sign,
                    Loc::Fixed(v) => h[from] += sign * v,
                }
            }
        };
        for &(x, y, _) in &p.caps {
            row(&[(x, 1.0), (y, -1.0)]);
        }
        for b in &p.bends[..self.tight] {
            row(&[(b.on.0, 1.0), (b.on.1, -1.0)]);
        }
        for o in &p.amps {
            row(&[(o.out, 1.0)]);
            row(&[(o.plus, 1.0), (o.minus, -1.0)]);
        }
        for &net in &p.wanted {
            row(&[(net, 1.0)]);
        }
        let loops = p
            .amps
            .iter()
            .enumerate()
            .map(|(k, o)| {
                let at = |net: usize| match loc(net) {
                    Loc::Own(i) => b[i * m + amp + k],
                    _ => 0.0,
                };
                at(o.plus) - at(o.minus)
            })
            .collect();
        // Columns lie together, as each is added as a whole.
        let rows = h.len() / cols;
        let wide = groups(rows);
        let mut by_column = vec![[0.0; 4]; wide * cols];
        for (i, v) in h.iter().enumerate() {
            by_column[(i % cols) * wide + i / cols / 4][i / cols % 4] = *v;
        }
        let first = p.caps.len();
        let bent = (0..self.tight)
            .flat_map(|i| h[(first + i) * cols + bend..][..self.tight].iter().copied())
            .collect();
        Solved { mask, h: by_column, bent, caps, loops, rates }
    }

    /// Whether it is one capacitor with resistors and switches: it can then be worked out for any
    /// time with [`Self::charge`].
    pub fn charges(&self) -> bool {
        self.rows.len() == 1
            && self.parts.caps.len() == 1
            && self.parts.amps.is_empty()
            && self.parts.bends.is_empty()
    }

    /// The capacitor's voltage, in an island that [`Self::charges`].
    #[inline(always)]
    pub fn charged(&mut self) -> &mut f64 {
        &mut self.cap[0].0
    }

    /// How its one capacitor charges with the nets outside and the switches as they are.
    #[inline(always)]
    pub fn charge(
        &mut self,
        fixed: &dyn Fn(usize) -> Option<f64>,
        volts: &[f64],
        closed: &[bool],
        to: &mut Charge,
    ) {
        let mut switches = 0;
        for (i, s) in self.parts.switches.iter().enumerate() {
            switches |= u64::from(closed[s.3]) << i;
        }
        self.solved(fixed, switches);
        for (d, net) in self.drive[1..].iter_mut().zip(&self.outs) {
            *d = volts[*net];
        }
        let s = &self.solved[self.now];
        let wide = self.rows.len();
        let cap = 1 + self.outs.len();
        let mut rows = [s.h[0]];
        add(&mut rows, &s.h[wide..], &self.drive[1..cap]);
        let rows = rows[0];
        // What a step makes of the capacitor says where it would stay, and the other nets lie in
        // proportion to it.
        let own = s.h[cap * wide];
        let moves = 1.0 - own[0] * s.caps[0].0;
        to.to = if moves > 1e-12 { rows[0] / moves } else { self.cap[0].0 };
        if to.rate != s.rates[0] {
            to.rate = s.rates[0];
            to.left = exp(-to.rate);
        }
        to.at.clear();
        to.at.extend(rows[1..].iter().zip(&own[1..]).take(self.parts.wanted.len()).map(
            |(base, by)| {
                let by = by / own[0];
                (base - by * rows[0], by)
            },
        ));
    }

    /// One step. `volts` are all nets' voltages, `closed` the circuit's switches and `bias` the
    /// transconductance amplifiers' currents.
    #[inline(always)]
    pub fn step(
        &mut self,
        fixed: &dyn Fn(usize) -> Option<f64>,
        volts: &[f64],
        closed: &[bool],
        bias: &[f64],
    ) {
        match self.rows.len() {
            1 => self.step_of::<1>(fixed, volts, closed, bias),
            2 => self.step_of::<2>(fixed, volts, closed, bias),
            3 => self.step_of::<3>(fixed, volts, closed, bias),
            4 => self.step_of::<4>(fixed, volts, closed, bias),
            5 => self.step_of::<5>(fixed, volts, closed, bias),
            6 => self.step_of::<6>(fixed, volts, closed, bias),
            _ => self.step_of::<MOST_GROUPS>(fixed, volts, closed, bias),
        }
    }

    /// [`Self::step`] with rows in `G` fours.
    fn step_of<const G: usize>(
        &mut self,
        fixed: &dyn Fn(usize) -> Option<f64>,
        volts: &[f64],
        closed: &[bool],
        bias: &[f64],
    ) {
        if self.tight == self.parts.bends.len() {
            self.step_linear::<G>(fixed, volts, closed, bias);
            return;
        }
        // Whether anything outside changed: while its capacitors still move it steps anyway.
        let mut moved = false;
        let amps = self.rows().amps;
        for (d, net) in self.drive[1..].iter_mut().zip(&self.outs) {
            let v = if *net >= LAST {
                self.rows.as_flattened()[amps + 2 * (*net - LAST)]
            } else {
                volts[*net]
            };
            moved |= *d != v;
            *d = v;
        }
        let loose = 1 + self.outs.len();
        let cap = loose + self.parts.bends.len() - self.tight;
        for (d, b) in self.drive[loose..cap].iter_mut().zip(&self.parts.bends[self.tight..]) {
            let i = match b.law {
                Law::Ota(which) if bias[which] == 0.0 => 0.0,
                law => law.current(volts[b.on.0] - volts[b.on.1], bias).0,
            };
            moved |= *d != i;
            *d = i;
        }
        let mut switches = 0;
        for (i, s) in self.parts.switches.iter().enumerate() {
            switches |= u64::from(closed[s.3]) << i;
        }
        moved |= self.switched != switches;
        self.switched = switches;
        // A bias that changes is not looked for.
        let ota = self.ota;
        if self.still && !moved && !ota {
            return;
        }
        let rows = self.rows();
        let bend = cap + self.parts.caps.len();
        let mut sum = [[0.0; 4]; G];
        for tries in 0..6 {
            self.solved(fixed, switches);
            let s = &self.solved[self.now];
            for (i, &(v, c)) in self.cap.iter().enumerate() {
                let (g, keep) = s.caps[i];
                self.drive[cap + i] = g * v + keep * c;
            }
            sum.copy_from_slice(&s.h[..G]);
            add(&mut sum, &s.h[G..], &self.drive[1..bend]);
            if self.tight > 0 {
                let any = bends(
                    &self.parts.bends[..self.tight],
                    &self.offs,
                    &s.bent,
                    &sum.as_flattened()[rows.bends..rows.amps],
                    &mut self.volts,
                    &mut self.held,
                    &mut self.drive[bend..],
                    bias,
                    &mut self.seen,
                );
                if any {
                    add(&mut sum, &s.h[bend * G..], &self.drive[bend..]);
                }
            }
            // An op amp past its limit is held there; one held there is let go when its inputs
            // turn, or goes all the way when its feedback pushes it on. Feedback through junctions
            // is not seen in `loops`: an op amp that neither limit suits is held by it.
            let mut again = false;
            for (k, (o, at)) in self.parts.amps.iter().zip(&mut self.at).enumerate() {
                let sum = sum.as_flattened();
                let (v, d) = (sum[rows.amps + 2 * k], sum[rows.amps + 2 * k + 1]);
                let next = match *at {
                    At::Free if v > o.range.1 => At::High,
                    At::Free if v < o.range.0 => At::Low,
                    At::High if d < 0.0 => {
                        if s.loops[k] > 1e-6 && tries < 2 {
                            At::Low
                        } else {
                            At::Free
                        }
                    }
                    At::Low if d > 0.0 => {
                        if s.loops[k] > 1e-6 && tries < 2 {
                            At::High
                        } else {
                            At::Free
                        }
                    }
                    same => same,
                };
                again |= next != *at;
                *at = next;
            }
            if !again || tries == 5 {
                break;
            }
        }
        self.rows.copy_from_slice(&sum);
        let sum = sum.as_flattened();
        let s = &self.solved[self.now];
        let mut most = 0.0f64;
        for (i, c) in self.cap.iter_mut().enumerate() {
            let v = sum[i];
            let current = s.caps[i].0 * v - self.drive[cap + i];
            most = most.max((v - c.0).abs());
            *c = (v, current);
        }
        self.still = !moved && most < 1e-9 || most == 0.0 && !ota;
    }

    /// [`Self::step`] of an island whose junctions are all its own: the same steps without those
    /// for the others.
    #[inline(always)]
    fn step_linear<const G: usize>(
        &mut self,
        fixed: &dyn Fn(usize) -> Option<f64>,
        volts: &[f64],
        closed: &[bool],
        bias: &[f64],
    ) {
        let n = self.outs.len();
        let rows = self.rows();
        let amps = rows.amps;
        let mut moved = false;
        {
            let rows = self.rows.as_flattened();
            for (d, &net) in self.drive[1..=n].iter_mut().zip(&self.outs) {
                let v = if net >= LAST { rows[amps + 2 * (net - LAST)] } else { volts[net] };
                moved |= *d != v;
                *d = v;
            }
        }
        let mut switches = 0;
        for (i, s) in self.parts.switches.iter().enumerate() {
            switches |= u64::from(closed[s.3]) << i;
        }
        moved |= self.switched != switches;
        self.switched = switches;
        let ota = self.ota;
        if self.still && !moved && !ota {
            return;
        }
        let cap = 1 + n;
        let bend = cap + self.parts.caps.len();
        let mut sum = [[0.0; 4]; G];
        for tries in 0..6 {
            self.solved(fixed, switches);
            let s = &self.solved[self.now];
            for ((d, &(v, c)), &(g, keep)) in
                self.drive[cap..].iter_mut().zip(&self.cap).zip(&s.caps)
            {
                *d = g * v + keep * c;
            }
            sum.copy_from_slice(&s.h[..G]);
            add(&mut sum, &s.h[G..], &self.drive[1..bend]);
            if self.tight > 0 {
                let any = bends(
                    &self.parts.bends,
                    &self.offs,
                    &s.bent,
                    &sum.as_flattened()[rows.bends..rows.amps],
                    &mut self.volts,
                    &mut self.held,
                    &mut self.drive[bend..],
                    bias,
                    &mut self.seen,
                );
                if any {
                    add(&mut sum, &s.h[bend * G..], &self.drive[bend..]);
                }
            }
            let mut again = false;
            let flat = sum.as_flattened();
            for (k, (o, at)) in self.parts.amps.iter().zip(&mut self.at).enumerate() {
                let (v, d) = (flat[amps + 2 * k], flat[amps + 2 * k + 1]);
                let next = match *at {
                    At::Free if v > o.range.1 => At::High,
                    At::Free if v < o.range.0 => At::Low,
                    At::High if d < 0.0 => {
                        if s.loops[k] > 1e-6 && tries < 2 {
                            At::Low
                        } else {
                            At::Free
                        }
                    }
                    At::Low if d > 0.0 => {
                        if s.loops[k] > 1e-6 && tries < 2 {
                            At::High
                        } else {
                            At::Free
                        }
                    }
                    same => same,
                };
                again |= next != *at;
                *at = next;
            }
            if !again || tries == 5 {
                break;
            }
        }
        self.rows.copy_from_slice(&sum);
        let sum = sum.as_flattened();
        let s = &self.solved[self.now];
        let mut most = 0.0f64;
        for (i, c) in self.cap.iter_mut().enumerate() {
            let v = sum[i];
            let current = s.caps[i].0 * v - self.drive[cap + i];
            most = most.max((v - c.0).abs());
            *c = (v, current);
        }
        self.still = !moved && most < 1e-9 || most == 0.0 && !ota;
    }

    /// Whether a step can change nothing while nothing outside it does, once it is still: no
    /// amplifier is among its junctions, and no junction is outside it.
    pub fn can_sleep(&self) -> bool {
        !self.ota && self.tight == self.parts.bends.len()
    }

    /// The nets outside that drive it.
    pub fn inputs(&self) -> impl Iterator<Item = usize> + '_ {
        self.outs.iter().copied().filter(|n| *n < LAST)
    }

    /// Whether the last steps moved nothing.
    pub fn still(&self) -> bool {
        self.still
    }

    /// The voltages of the nets wanted, in [`Parts::wanted`]'s order.
    #[inline(always)]
    pub fn wanted(&self) -> &[f64] {
        &self.rows.as_flattened()[self.rows().wanted..][..self.parts.wanted.len()]
    }

    /// The current of meter `m`.
    pub fn meter(&self, m: usize) -> f64 {
        let loose = 1 + self.outs.len();
        let bend = loose + self.parts.bends.len() - self.tight + self.parts.caps.len();
        let at = |b: usize| if b < self.tight { bend + b } else { loose + b - self.tight };
        self.parts.meters[m].1.iter().map(|&(b, share)| share * self.drive[at(b)]).sum()
    }
}

/// A junction below this current does not conduct, in amperes.
const OFF: f64 = 1e-9;

/// Finds the bends' voltages and currents: `v = base + h * i(v)`. Gives whether any conducts.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn bends(
    parts: &[Bend],
    offs: &[f64],
    h: &[f64],
    base: &[f64],
    volts: &mut [f64],
    held: &mut [f64],
    currents: &mut [f64],
    bias: &[f64],
    seen: &mut [Seen],
) -> bool {
    let n = parts.len();
    // The ones that conduct: the others' voltages only follow.
    let mut on = 0u32;
    for k in 0..n {
        currents[k] = 0.0;
        let was = volts[k] > offs[k];
        on |= u32::from(base[k] > offs[k] || was) << k;
        if !was && base[k] > offs[k] {
            // One that starts to conduct will do so about as it did before.
            volts[k] = held[k].max(offs[k]).min(base[k]);
        }
    }
    let mut list = [0usize; MOST_BENDS];
    for _ in 0..4 {
        let mut m = 0;
        let mut left = on;
        while left != 0 {
            list[m] = left.trailing_zeros() as usize;
            left &= left - 1;
            m += 1;
        }
        let list = &list[..m];
        if m > 0 {
            let mut a = Newton { parts, list, h, base, volts, currents, bias, seen };
            match m {
                1 => a.search::<1>(),
                2 => a.search::<2>(),
                3 => a.search::<3>(),
                4 => a.search::<4>(),
                5 => a.search::<5>(),
                6 => a.search::<6>(),
                7 | 8 => a.search::<8>(),
                _ => a.search::<MOST_BENDS>(),
            }
        }
        // Those that do not conduct: do they, with the others' currents?
        let mut more = 0;
        for k in 0..n {
            if on >> k & 1 == 0 {
                let row = &h[k * n..(k + 1) * n];
                let v = base[k] + list.iter().map(|&j| row[j] * currents[j]).sum::<f64>();
                volts[k] = if v > offs[k] { held[k].max(offs[k]).min(v) } else { v };
                more |= u32::from(v > offs[k]) << k;
            }
        }
        if more == 0 {
            break;
        }
        on |= more;
    }
    for k in 0..n {
        if volts[k] > offs[k] {
            held[k] = volts[k];
        }
    }
    on != 0
}

/// Newton's method for the bends in `list`.
struct Newton<'a> {
    parts: &'a [Bend],
    list: &'a [usize],
    h: &'a [f64],
    base: &'a [f64],
    volts: &'a mut [f64],
    currents: &'a mut [f64],
    bias: &'a [f64],
    seen: &'a mut [Seen],
}

/// Where a bend's current was last worked out, the current and its slope there; an amplifier's for a
/// bias of one ampere. A voltage that is not a number: never.
pub type Seen = [f64; 3];

/// A bend not worked out yet.
pub const UNSEEN: Seen = [f64::NAN, 0.0, 0.0];

impl Newton<'_> {
    /// Finds the voltages and currents of the list's bends, of which there are up to `N`.
    fn search<const N: usize>(&mut self) {
        let Self { parts, list, h, base, volts, currents, bias, seen } = self;
        let all = parts.len();
        let m = list.len();
        // What is past the list's end has no current and no effect.
        let (mut v, mut b) = ([0.0; N], [0.0; N]);
        let (mut vt, mut is, mut ota) = ([1.0; N], [0.0; N], [f64::NAN; N]);
        let mut by = [[0.0; N]; N];
        for (i, &k) in list.iter().enumerate() {
            (v[i], b[i]) = (volts[k], base[k]);
            match parts[k].law {
                Law::Junction { is: i0, vt: v0 } => (is[i], vt[i]) = (i0, v0),
                Law::Ota(which) => (vt[i], ota[i]) = (VT, bias[which]),
            }
            for (j, &to) in list.iter().enumerate() {
                by[i][j] = h[k * all + to];
            }
        }
        let (mut i, mut s) = ([0.0; N], [0.0; N]);
        // The first round may start where each current was last worked out, from what it was there:
        // when the answer is near enough to that, it is the one that round would give.
        let known = list.iter().all(|&k| !seen[k][0].is_nan());
        // A junction that pushes its own voltage on has no answer to settle on while its op amp is
        // free: the rounds are few, and the one that came nearest is kept.
        let pushed = (0..m).any(|k| by[k][k] > 0.0);
        let rounds = if pushed { 8 } else { 40 };
        let mut best = (f64::INFINITY, [0.0; N], [0.0; N]);
        for round in 0..rounds {
            if round == 0 && known {
                for (x, &k) in list.iter().enumerate() {
                    let [at, current, slope] = seen[k];
                    let by = if ota[x].is_nan() { 1.0 } else { ota[x] };
                    (v[x], i[x], s[x]) = (at, current * by, slope * by);
                }
            } else {
                let mut e = [0.0; N];
                for k in 0..N {
                    e[k] = exp(v[k] / vt[k]);
                }
                for k in 0..N {
                    if ota[k].is_nan() {
                        let x = is[k] * e[k];
                        (i[k], s[k]) = (x - is[k], x / vt[k]);
                    } else {
                        let (t, slope) = tanh(v[k] / (2.0 * VT));
                        (i[k], s[k]) = (ota[k] * t, ota[k] * slope / (2.0 * VT));
                    }
                }
                for (x, &k) in list.iter().enumerate() {
                    seen[k] = match ota[x] {
                        o if o.is_nan() => [v[x], i[x], s[x]],
                        o if o > 0.0 => [v[x], i[x] / o, s[x] / o],
                        _ => UNSEEN,
                    };
                }
            }
            let mut f = [0.0; N];
            let mut a = [[0.0; N]; N];
            for x in 0..N {
                f[x] = b[x] - v[x];
                for y in 0..N {
                    f[x] += by[x][y] * i[y];
                    a[x][y] = -by[x][y] * s[y];
                }
                a[x][x] += 1.0;
            }
            if pushed {
                let miss = f.iter().map(|f| f.abs()).fold(0.0, f64::max);
                if miss < best.0 {
                    best = (miss, v, i);
                }
            }
            quick(&mut a, &mut f);
            let mut most = 0.0f64;
            for k in 0..m {
                let mut d = f[k];
                if ota[k].is_nan() && d > vt[k] {
                    // No junction's current is more than all the voltages there are would send
                    // through the resistances of them all, which bounds its voltage.
                    let most: f64 = 1.0 + b.iter().map(|b| b.abs()).sum::<f64>();
                    let into: f64 = (0..m).map(|k| 1.0 / (-by[k][k]).max(1e-3)).sum();
                    d = d.min((vt[k] * ln(1.0 + most * into / is[k]) - v[k]).max(vt[k]));
                }
                // Coming down a junction's curve, Newton's method takes a step of about its `vt` a
                // round. The current that the rest would carry at this voltage gives a voltage near
                // the answer at once.
                if ota[k].is_nan() && d < -0.5 * vt[k] && by[k][k] != 0.0 {
                    let mut rest = v[k] - b[k];
                    for j in 0..m {
                        if j != k {
                            rest -= by[k][j] * (i[j] + s[j] * f[j]);
                        }
                    }
                    let current = rest / by[k][k];
                    if current > 0.0 {
                        d = d.min(vt[k] * ln(1.0 + current / is[k]) - v[k]);
                    }
                }
                v[k] += d;
                most = most.max(d.abs());
            }
            if pushed && round == rounds - 1 && most >= 2e-3 {
                for (k, &to) in list.iter().enumerate() {
                    volts[to] = best.1[k];
                    currents[to] = best.2[k];
                }
                return;
            }
            if most < 2e-3 || round == rounds - 1 {
                // Another step would change less than a ten-thousandth of a volt: the currents at
                // the line.
                for (k, &to) in list.iter().enumerate() {
                    volts[to] = v[k];
                    currents[to] = i[k] + s[k] * f[k];
                }
                return;
            }
        }
    }
}

/// A logarithm, to about 1 part in 10,000.
#[inline(always)]
fn ln(x: f64) -> f64 {
    let bits = x.to_bits();
    let e = (bits >> 52) as i64 - 1023;
    let m = f64::from_bits(bits & 0x000F_FFFF_FFFF_FFFF | 1023 << 52);
    let s = (m - 1.0) / (m + 1.0);
    let t = s * s;
    e as f64 * std::f64::consts::LN_2 + 2.0 * s * (1.0 + t * (1.0 / 3.0 + t * (0.2 + t / 7.0)))
}

impl forge_state::Stateful for Island {
    fn state(&mut self, io: &mut forge_state::StateIo) {
        let mut at: Vec<u8> = self.at.iter().map(|a| *a as u8).collect();
        at.state(io);
        self.cap.state(io);
        self.volts.state(io);
        self.held.state(io);
        let mut seen: Vec<(f64, f64, f64)> = self.seen.iter().map(|s| (s[0], s[1], s[2])).collect();
        seen.state(io);
        self.drive.state(io);
        self.rows.state(io);
        self.still.state(io);
        self.switched.state(io);
        self.wait.state(io);
        if io.loading() {
            for (a, v) in self.at.iter_mut().zip(at) {
                *a = [At::Low, At::Free, At::High][usize::from(v.min(2))];
            }
            self.cap.resize(self.parts.caps.len(), (0.0, 0.0));
            self.volts.resize(self.tight, 0.0);
            self.held.resize(self.tight, 0.0);
            self.seen = seen.into_iter().map(|(a, b, c)| [a, b, c]).collect();
            self.seen.resize(self.tight, UNSEEN);
            let n = 1 + self.outs.len() + self.cap.len() + self.parts.bends.len();
            self.drive.resize(n, 0.0);
            let r = self.rows();
            self.rows.resize(groups(r.wanted + self.parts.wanted.len()), [0.0; 4]);
        }
    }
}
