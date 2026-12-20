//! The analog parts that the boards' sounds are made of, stepped at [`RATE`]: each board wires them
//! together in code.
//!
//! Ported from MAME's discrete sound nodes, `src/devices/sound/disc_wav.hxx`, `disc_flt.hxx`,
//! `disc_mth.hxx` and `disc_dev.hxx` (`BSD-3-Clause`, Keith Wilkins, Derrick Renaud, Frank Palazzolo
//! and Couriersud).

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

/// Samples a second.
pub const RATE: u32 = 48_000;
/// Seconds in a sample.
pub const STEP: f64 = 1.0 / RATE as f64;
/// A TTL output's high level.
pub const TTL: f64 = 3.4;
/// A Norton op amp's input junction.
pub const VBE: f64 = 0.5;

/// Kilohms.
pub const fn k(v: f64) -> f64 {
    v * 1e3
}
/// Megohms.
pub const fn m(v: f64) -> f64 {
    v * 1e6
}
/// Microfarads.
pub const fn u(v: f64) -> f64 {
    v * 1e-6
}
/// Picofarads.
pub const fn p(v: f64) -> f64 {
    v * 1e-12
}

/// Two resistors in parallel.
pub const fn parallel(a: f64, b: f64) -> f64 {
    a * b / (a + b)
}

/// The share of the way that an RC circuit goes in `t` seconds.
pub fn charge(rc: f64, t: f64) -> f64 {
    if rc == 0.0 { 1.0 } else { 1.0 - (-t / rc).exp() }
}

macro_rules! stateful {
    ($t:ident: $($f:ident),+) => {
        impl Stateful for $t {
            fn state(&mut self, io: &mut StateIo) { $( self.$f.state(io); )+ }
        }
    };
}

/// A resistor and a capacitor.
#[derive(Clone, Debug, Default)]
pub struct Rc {
    share: f64,
    /// The capacitor's voltage.
    pub v: f64,
}
stateful!(Rc: v);

impl Rc {
    /// `r` ohms and `c` farads.
    pub fn new(r: f64, c: f64) -> Self {
        Self { share: charge(r * c, STEP), v: 0.0 }
    }

    /// The low-passed input.
    #[inline(always)]
    pub fn low(&mut self, input: f64) -> f64 {
        self.v += (input - self.v) * self.share;
        self.v
    }

    /// The input past the capacitor.
    #[inline(always)]
    pub fn high(&mut self, input: f64) -> f64 {
        let out = input - self.v;
        self.v += out * self.share;
        out
    }
}

/// A ladder of resistors on logic outputs, with a capacitor behind it.
#[derive(Clone, Debug)]
pub struct Ladder {
    levels: Vec<f64>,
    filter: Option<Rc>,
    last: f64,
}

impl Ladder {
    /// Resistors for the bits from the lowest (0 for none), the bias as resistance and voltage, the
    /// resistor to ground and the capacitor; a lit bit gives `on` volts.
    pub fn new(on: f64, r: &[f64], bias: (f64, f64), r_gnd: f64, c: f64) -> Self {
        let g = |r: f64| if r > 0.0 { 1.0 / r } else { 0.0 };
        let total = 1.0 / (r.iter().copied().map(g).sum::<f64>() + g(bias.0) + g(r_gnd));
        let levels = (0..1usize << r.len())
            .map(|n| {
                let bits = r.iter().enumerate().filter(|(i, _)| n >> i & 1 != 0);
                (bits.map(|(_, &r)| on * g(r)).sum::<f64>() + bias.1 * g(bias.0)) * total
            })
            .collect();
        Self { levels, filter: (c > 0.0).then(|| Rc::new(total, c)), last: 0.0 }
    }

    /// The voltage for `data`, reached `x` of a sample ago (0 for before this sample).
    #[inline(always)]
    pub fn step(&mut self, data: usize, x: f64) -> f64 {
        let to = self.levels[data];
        let v = if x > 0.0 { x * (to - self.last) + self.last } else { to };
        self.last = to;
        match &mut self.filter {
            Some(f) => f.low(v),
            None => v,
        }
    }
}

impl Stateful for Ladder {
    fn state(&mut self, io: &mut StateIo) {
        self.last.state(io);
        if let Some(f) = &mut self.filter {
            f.state(io);
        }
    }
}

/// How inputs are mixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    /// Resistors that meet.
    Resistors,
    /// An inverting op amp.
    OpAmp,
}

/// The parts of a mixer.
#[derive(Clone, Copy, Debug)]
pub struct MixerParts<'a> {
    /// How the inputs are mixed.
    pub kind: Mix,
    /// Each input's resistor and capacitor (0 for none).
    pub inputs: &'a [(f64, f64)],
    /// The op amp's own input resistor.
    pub r_in: f64,
    /// The resistor across the op amp, or to ground.
    pub r_f: f64,
    /// The capacitor across the op amp, or to ground.
    pub c_f: f64,
    /// The capacitor to the amplifier.
    pub c_amp: f64,
    /// The reference voltage.
    pub v_ref: f64,
    /// The scale of the output.
    pub gain: f64,
}

impl MixerParts<'_> {
    /// Resistors with nothing else.
    pub const NONE: Self = MixerParts {
        kind: Mix::Resistors,
        inputs: &[],
        r_in: 0.0,
        r_f: 0.0,
        c_f: 0.0,
        c_amp: 0.0,
        v_ref: 0.0,
        gain: 1.0,
    };
}

/// A mixer.
#[derive(Clone, Debug)]
pub struct Mixer {
    r: Vec<f64>,
    caps: Vec<Option<Rc>>,
    /// What turns the current into a voltage.
    r_out: f64,
    /// The op amp with a resistor of its own: that resistor and the gain.
    own: Option<(f64, f64)>,
    inverts: bool,
    smooth: Option<Rc>,
    amp: Option<Rc>,
    v_ref: f64,
    gain: f64,
}

impl Mixer {
    /// A mixer of `parts`.
    pub fn new(parts: &MixerParts<'_>) -> Self {
        let MixerParts { kind, inputs, r_in, r_f, c_f, c_amp, v_ref, gain } = *parts;
        let own = kind == Mix::OpAmp && r_in != 0.0;
        let caps = inputs.iter().map(|&(r, c)| {
            let r = match kind {
                Mix::Resistors if r_f != 0.0 => parallel(r, r_f),
                Mix::OpAmp if own => r + r_in,
                _ => r,
            };
            (c != 0.0).then(|| Rc::new(r, c))
        });
        let mut sum: f64 = inputs.iter().map(|i| 1.0 / i.0).sum();
        if r_f != 0.0 && kind == Mix::Resistors {
            sum += 1.0 / r_f;
        }
        if own {
            sum += 1.0 / r_in;
        }
        let r_smooth = if kind == Mix::OpAmp { r_f } else { 1.0 / sum };
        let inverts = kind == Mix::OpAmp && !own;
        Self {
            r: inputs.iter().map(|i| i.0).collect(),
            caps: caps.collect(),
            r_out: if inverts { r_f } else { 1.0 / sum },
            own: own.then_some((r_in, r_f / r_in)),
            inverts,
            smooth: (c_f != 0.0).then(|| Rc::new(r_smooth, c_f)),
            amp: (c_amp != 0.0).then(|| Rc::new(k(100.0), c_amp)),
            v_ref,
            gain,
        }
    }

    /// The mix of `inputs`.
    #[inline]
    pub fn step(&mut self, inputs: &[f64]) -> f64 {
        let mut i = 0.0;
        for ((&input, &r), cap) in inputs.iter().zip(&self.r).zip(&mut self.caps) {
            let mut v = input;
            if let Some(c) = cap {
                c.low(v - self.v_ref);
                v -= c.v;
            }
            i += if self.inverts { self.v_ref - v } else { v } / r;
        }
        if let Some((r, _)) = self.own {
            i += self.v_ref / r;
        }
        let mut v = i * self.r_out;
        if let Some((_, gain)) = self.own {
            v = self.v_ref + gain * (self.v_ref - v);
        }
        if let Some(f) = &mut self.smooth {
            v = f.low(v - self.v_ref);
        }
        if let Some(a) = &mut self.amp {
            a.low(v);
            v -= a.v;
        }
        v * self.gain
    }
}

impl Stateful for Mixer {
    fn state(&mut self, io: &mut StateIo) {
        for c in self.caps.iter_mut().chain([&mut self.smooth, &mut self.amp]).flatten() {
            c.state(io);
        }
    }
}

/// What an oscillator did in a sample.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wave {
    /// The output after the sample.
    pub high: bool,
    before: bool,
    falls: u32,
    rises: u32,
    /// The share of the sample that came after the last edge.
    pub x: f64,
    /// The capacitor's voltage.
    pub cap: f64,
}

impl Wave {
    /// A square wave of `v` volts; two edges within a sample are shown as the other half.
    pub fn square(&self, v: f64) -> f64 {
        let on = if self.falls + self.rises >= 2 { !self.before } else { self.high };
        if on { v } else { 0.0 }
    }

    /// The same with an edge in the middle of a sample.
    pub fn energy(&self, v: f64) -> f64 {
        let x = if self.x == 0.0 { 1.0 } else { self.x };
        v * if self.high { x } else { 1.0 - x }
    }

    /// How many falling edges there were, and the share of the sample after the last.
    pub fn falls(&self) -> (u32, f64) {
        (self.falls, if self.falls != 0 { self.x } else { 0.0 })
    }

    /// How many rising edges there were, and the share of the sample after the last.
    pub fn rises(&self) -> (u32, f64) {
        (self.rises, if self.rises != 0 { self.x } else { 0.0 })
    }
}

/// The most edges of an oscillator in a sample.
const EDGES: u32 = 64;

/// A 555 as an oscillator: charged through both resistors, discharged through the second.
#[derive(Clone, Debug)]
pub struct Astable {
    v: f64,
    parts: [f64; 3],
    rc: [f64; 2],
    share: [f64; 2],
    cap: f64,
    high: bool,
}

impl Astable {
    /// For a supply of `v` volts.
    pub fn new(v: f64, r1: f64, r2: f64, c: f64) -> Self {
        let mut a =
            Self { v, parts: [0.0; 3], rc: [0.0; 2], share: [0.0; 2], cap: 0.0, high: true };
        a.set(r1, r2, c);
        a
    }

    /// Changes the parts.
    pub fn set(&mut self, r1: f64, r2: f64, c: f64) {
        if self.parts != [r1, r2, c] {
            self.parts = [r1, r2, c];
            self.rc = [r2 * c, (r1 + r2) * c];
            self.share = self.rc.map(|rc| charge(rc, STEP));
        }
    }

    /// The output's high level.
    pub fn v_high(&self) -> f64 {
        self.v - 1.2
    }

    /// A sample; `on` is the reset pin, `control` the voltage at pin 5 when something drives it.
    pub fn step(&mut self, on: bool, control: Option<f64>) -> Wave {
        if !on {
            (self.high, self.cap) = (true, 0.0);
            return Wave::default();
        }
        let mut w = Wave { before: self.high, ..Wave::default() };
        let (top, bottom) = match control {
            Some(c) if c < 0.25 => return w,
            Some(c) => (c, c / 2.0),
            None => (self.v * 2.0 / 3.0, self.v / 3.0),
        };
        if control.is_some() {
            if self.cap >= top {
                self.high = false;
                w.falls += 1;
            } else if self.cap <= bottom {
                self.high = true;
                w.rises += 1;
            }
        }
        let (mut dt, mut last) = (STEP, 0.0);
        for edge in 0..EDGES {
            let n = usize::from(self.high);
            let share = if edge == 0 { self.share[n] } else { charge(self.rc[n], dt) };
            let to = if self.high { self.v } else { 0.0 };
            let from = self.cap;
            self.cap += (to - from) * share;
            let limit = if self.high { top } else { bottom };
            if self.high && self.cap < limit || !self.high && self.cap > limit {
                break;
            }
            dt = self.rc[n] * (1.0 / (1.0 - (self.cap - limit) / (to - from))).ln();
            last = dt;
            self.cap = limit;
            self.high = !self.high;
            w.falls += u32::from(!self.high);
            w.rises += u32::from(self.high);
            if !dt.is_finite() || dt <= 0.0 {
                break;
            }
        }
        (w.high, w.x, w.cap) = (self.high, last / STEP, self.cap);
        w
    }
}

impl Stateful for Astable {
    fn state(&mut self, io: &mut StateIo) {
        self.parts.state(io);
        self.cap.state(io);
        self.high.state(io);
        if io.loading() {
            let [r1, r2, c] = std::mem::take(&mut self.parts);
            self.set(r1, r2, c);
        }
    }
}

/// A 555 as a one-shot, started by its low trigger.
#[derive(Clone, Debug)]
pub struct Monostable {
    v: f64,
    rc: f64,
    share: f64,
    cap: f64,
    high: bool,
}
stateful!(Monostable: cap, high);

impl Monostable {
    /// For a supply of `v` volts.
    pub fn new(v: f64, r: f64, c: f64) -> Self {
        Self { v, rc: r * c, share: charge(r * c, STEP), cap: 0.0, high: false }
    }

    /// A sample; true while the output is high.
    pub fn step(&mut self, on: bool, trigger: bool) -> bool {
        if !on {
            (self.high, self.cap) = (false, 0.0);
            return false;
        }
        self.high |= trigger;
        if self.high {
            self.cap += (self.v - self.cap) * self.share;
            if self.cap >= self.v * 2.0 / 3.0 && !trigger {
                (self.high, self.cap) = (false, 0.0);
            }
        }
        self.high
    }

    /// The seconds that a pulse lasts.
    pub fn length(&self) -> f64 {
        self.rc * 3f64.ln()
    }
}

/// A 555 whose capacitor a transistor charges with a current that a voltage sets.
#[derive(Clone, Copy, Debug)]
pub struct CurrentParts {
    /// The 555's supply and the transistor's.
    pub v: (f64, f64),
    /// The transistor's junction.
    pub junction: f64,
    /// The transistor's resistor.
    pub r: f64,
    /// The capacitor.
    pub c: f64,
    /// From the capacitor to the supply (0 for none, as below).
    pub r_bias: f64,
    /// From the capacitor to ground.
    pub r_gnd: f64,
    /// From the capacitor to the discharge pin.
    pub r_dis: f64,
}

/// The oscillator of [`CurrentParts`].
#[derive(Clone, Debug)]
pub struct CurrentAstable {
    parts: CurrentParts,
    kind: u8,
    cap: f64,
    high: bool,
}
stateful!(CurrentAstable: cap, high);

impl CurrentAstable {
    /// An oscillator of `parts`.
    pub fn new(parts: CurrentParts) -> Self {
        let on = |r: f64, bit: u8| if r > 0.0 { bit } else { 0 };
        let kind = on(parts.r_dis, 1) | on(parts.r_gnd, 2) | on(parts.r_bias, 4);
        Self { parts, kind, cap: 0.0, high: true }
    }

    /// A sample with `v_in` at the transistor's base.
    pub fn step(&mut self, on: bool, v_in: f64) -> Wave {
        if !on {
            (self.high, self.cap) = (true, 0.0);
            return Wave::default();
        }
        let q = self.parts;
        let mut w = Wave { before: self.high, ..Wave::default() };
        let (top, bottom) = (q.v.0 * 2.0 / 3.0, q.v.0 / 3.0);
        let limit = v_in + q.junction;
        let i = ((q.v.1 - limit) / q.r).max(0.0);
        // The resistance that charges, what the current adds, what the bias gives, and the
        // resistance that discharges.
        let (r_charge, vi, v_bias, r_discharge) = match self.kind {
            0 | 1 => (0.0, 0.0, 0.0, q.r_dis),
            2 => (q.r_gnd, i * q.r_gnd, 0.0, 0.0),
            3 => (q.r_gnd, i * q.r_gnd, 0.0, parallel(q.r_dis, q.r_gnd)),
            4 => (q.r_bias, i * q.r_bias, q.v.0, 0.0),
            5 => (q.r_bias + q.r_dis, i * q.r_bias, q.v.0, q.r_dis),
            6 => {
                let r = parallel(q.r_bias, q.r_gnd);
                (r, i * r, q.v.0 * q.r_gnd / (q.r_gnd + q.r_bias), 0.0)
            }
            _ => {
                let both = q.r_bias + q.r_dis;
                let share = q.r_gnd / (both + q.r_gnd);
                let r = parallel(both, q.r_gnd);
                (r, i * q.r_bias * share, q.v.0 * share, parallel(q.r_gnd, q.r_dis))
            }
        };
        let (mut dt, mut last) = (STEP, 0.0);
        for _ in 0..EDGES {
            let from = self.cap;
            if self.high {
                if self.kind <= 1 {
                    if i == 0.0 {
                        // The chip's own leak.
                        self.cap -= from * charge(m(10.0) * q.c, dt);
                        break;
                    }
                    self.cap = (from + i * dt / q.c).min(limit);
                    if self.cap < top {
                        break;
                    }
                    dt = q.c * (self.cap - top) / i;
                } else if i == 0.0 && q.r_bias == 0.0 {
                    self.cap -= from * charge(q.r_gnd * q.c, dt);
                    break;
                } else {
                    let mut to = v_bias;
                    if from < limit {
                        to += vi;
                    } else if self.kind <= 3 {
                        to = limit;
                    }
                    let rc = r_charge * q.c;
                    self.cap += (to - from) * charge(rc, dt);
                    if self.cap < top {
                        break;
                    }
                    dt = rc * (1.0 / (1.0 - (self.cap - top) / (to - from))).ln();
                }
                (self.cap, self.high) = (top, false);
                w.falls += 1;
            } else {
                if r_discharge > 0.0 {
                    let rc = r_discharge * q.c;
                    self.cap -= from * charge(rc, dt);
                    if self.cap > bottom {
                        break;
                    }
                    dt = rc * (1.0 / (1.0 - (bottom - self.cap) / from)).ln();
                }
                (self.cap, self.high) = (bottom, true);
                w.rises += 1;
            }
            last = dt;
            if !dt.is_finite() || dt <= 0.0 {
                break;
            }
        }
        (w.high, w.x, w.cap) = (self.high, last / STEP, self.cap);
        w
    }
}

/// A clock of a fixed frequency: whole ticks a sample and the share of the sample after the last.
#[derive(Clone, Debug, Default)]
pub struct Clock {
    per: f64,
    left: f64,
}
stateful!(Clock: left);

impl Clock {
    /// A clock of `hz` Hz.
    pub fn new(hz: f64) -> Self {
        Self { per: hz * STEP, left: 0.0 }
    }

    /// Changes the frequency.
    pub fn set(&mut self, hz: f64) {
        self.per = hz * STEP;
    }

    /// The ticks of a sample.
    #[inline(always)]
    pub fn step(&mut self) -> (u32, f64) {
        let t = self.left + self.per;
        let n = t.floor();
        self.left = t - n;
        (n as u32, if n > 0.0 { self.left / self.per } else { 0.0 })
    }
}

/// A presettable counter that makes a note: it counts from the data to 255 and steps a small
/// counter each time. Data of 255 stops it.
#[derive(Clone, Debug)]
pub struct Note {
    clock: Clock,
    count: u32,
    top: u32,
    step: u32,
}
stateful!(Note: clock, count, step);

impl Note {
    /// Clocked at `hz` Hz, with a small counter from 0 to `top`.
    pub fn new(hz: f64, top: u32) -> Self {
        Self { clock: Clock::new(hz), count: 0, top, step: 0 }
    }

    /// A sample: the small counter, and the share of the sample since it moved (0 for not).
    pub fn run(&mut self, data: u8) -> (usize, f64) {
        let (ticks, x) = self.clock.step();
        let before = self.step;
        if data != 255 {
            for _ in 0..ticks {
                self.count += 1;
                if self.count > 255 {
                    self.count = u32::from(data);
                    self.step = if self.step >= self.top { 0 } else { self.step + 1 };
                }
            }
        }
        (self.step as usize, if self.step != before { x } else { 0.0 })
    }
}

/// A shift register with an XOR of two stages fed back.
#[derive(Clone, Debug)]
pub struct Noise {
    clock: Clock,
    bits: u32,
    taps: (u32, u32),
    length: u32,
    out: u32,
    xnor: bool,
}
stateful!(Noise: clock, bits);

impl Noise {
    /// A register of `length` stages, clocked at `hz` Hz, with its `taps` and its output; `xnor`
    /// inverts what is fed back.
    pub fn new(hz: f64, length: u32, taps: (u32, u32), xnor: bool, out: u32) -> Self {
        Self { clock: Clock::new(hz), bits: 0, taps, length, out, xnor }
    }

    /// One shift; `feed` is ORed into what goes in.
    pub fn shift(&mut self, feed: bool) {
        let fed = (self.bits >> self.taps.0 ^ self.bits >> self.taps.1) & 1 ^ u32::from(self.xnor);
        self.bits = (self.bits << 1 | fed | u32::from(feed)) & ((1 << self.length) - 1);
    }

    /// The output stage.
    pub fn high(&self) -> bool {
        self.bits >> self.out & 1 != 0
    }

    /// A sample on the register's own clock.
    pub fn step(&mut self, feed: bool) -> bool {
        for _ in 0..self.clock.step().0 {
            self.shift(feed);
        }
        self.high()
    }

    /// The register's stages.
    pub fn stages(&self) -> u32 {
        self.bits
    }
}

/// A Schmitt trigger gate with a resistor back to its input.
#[derive(Clone, Debug)]
pub struct Schmitt {
    share_in: f64,
    back: f64,
    rc: f64,
    share: f64,
    /// The thresholds of a falling and a rising input, and the gate's high level.
    v: (f64, f64, f64),
    cap: f64,
    high: bool,
}
stateful!(Schmitt: cap, high);

impl Schmitt {
    /// The resistor in, the one back, the capacitor, and the gate's falling and rising thresholds
    /// and its level.
    pub fn new(r_in: f64, r_back: f64, c: f64, v: (f64, f64, f64)) -> Self {
        let rc = parallel(r_in, r_back) * c;
        Self {
            share_in: r_back / (r_in + r_back) * v.2,
            back: r_in / (r_in + r_back) * v.2,
            rc,
            share: charge(rc, STEP),
            v,
            cap: 0.0,
            high: true,
        }
    }

    /// A sample with the logic input `on`; the gate's output.
    pub fn step(&mut self, on: bool) -> bool {
        let (fall, rise, top) = self.v;
        let mut share = self.share;
        for _ in 0..EDGES {
            let to = if on { self.share_in } else { 0.0 } + if self.high { self.back } else { 0.0 };
            let next = self.cap + (to - self.cap) * share;
            let t = if self.high && next > rise {
                let t = (1.0 / (1.0 - (next - rise) / (top - self.cap))).ln();
                (self.cap, self.high) = (rise, false);
                t
            } else if !self.high && next < fall {
                let t = (1.0 / (1.0 - (fall - next) / self.cap)).ln();
                (self.cap, self.high) = (fall, true);
                t
            } else {
                self.cap = next;
                break;
            } * self.rc;
            if !t.is_finite() || t <= 0.0 {
                break;
            }
            share = charge(self.rc, t);
        }
        self.high
    }
}

/// A one-shot of a fixed length that an edge starts and no other restarts.
#[derive(Clone, Debug)]
pub struct OneShot {
    length: f64,
    left: f64,
    last: bool,
}
stateful!(OneShot: left, last);

impl OneShot {
    /// A pulse of `length` seconds for each rising edge.
    pub fn new(length: f64) -> Self {
        Self { length, left: 0.0, last: false }
    }

    /// A sample; true while the pulse lasts.
    pub fn step(&mut self, trigger: bool) -> bool {
        let was = self.left > 0.0;
        if was {
            self.left = (self.left - STEP).max(0.0);
        } else if trigger && !self.last {
            self.left = self.length;
        }
        self.last = trigger;
        self.left > 0.0
    }
}

/// A square wave.
#[derive(Clone, Debug)]
pub struct Square {
    phase: f64,
    per: f64,
    duty: f64,
}
stateful!(Square: phase);

impl Square {
    /// `hz` Hz, high for the share `duty`.
    pub fn new(hz: f64, duty: f64) -> Self {
        Self { phase: 0.0, per: hz * STEP, duty }
    }

    /// Changes the frequency.
    pub fn set(&mut self, hz: f64) {
        self.per = hz * STEP;
    }

    /// The share of a sample in which the wave is high.
    pub fn step(&mut self) -> f64 {
        let from = self.phase;
        let to = from + self.per;
        let high = |t: f64| t.floor() * self.duty + t.fract().min(self.duty);
        let mean = if self.per > 0.0 { (high(to) - high(from)) / self.per } else { 0.0 };
        self.phase = to.fract();
        mean
    }

    /// Whether the wave is high now.
    pub fn high(&self) -> bool {
        self.phase < self.duty
    }
}

/// The wiring of a Norton op amp's triangle oscillators, named as in MAME's drawings.
#[derive(Clone, Copy, Debug)]
pub struct NortonParts {
    /// Down.
    pub r1: f64,
    /// Up.
    pub r2: f64,
    /// Threshold: from the capacitor.
    pub r3: f64,
    /// Threshold: from the output.
    pub r4: f64,
    /// Threshold: from the supply.
    pub r5: f64,
    /// The bias of the control voltage (0 for none).
    pub r6: f64,
    /// The first control voltage's (0 for a direct wire).
    pub r7: f64,
    /// The second's (0 for none).
    pub r8: f64,
    /// The capacitor.
    pub c: f64,
    /// The supply.
    pub v: f64,
}

/// A triangle oscillator of two Norton op amps, free or controlled by voltages.
#[derive(Clone, Debug)]
pub struct Norton {
    parts: NortonParts,
    controlled: bool,
    low: f64,
    high: f64,
    fixed: f64,
    total: f64,
    cap: f64,
    rising: bool,
}
stateful!(Norton: cap, rising);

impl Norton {
    /// A free one (MAME's `DISC_OP_AMP_OSCILLATOR_1`).
    pub fn free(parts: NortonParts) -> Self {
        let q = parts;
        let i1 = (q.v - VBE) / q.r5;
        let low = (i1 - VBE / q.r4) * q.r3 + VBE;
        let high = (i1 + (q.v - 2.0 * VBE) / q.r4) * q.r3 + VBE;
        let (fixed, total) = (0.0, 0.0);
        Self { parts, controlled: false, low, high, fixed, total, cap: 0.0, rising: true }
    }

    /// One that voltages control (MAME's `DISC_OP_AMP_OSCILLATOR_VCO_1`).
    pub fn controlled(parts: NortonParts) -> Self {
        let q = parts;
        let g = |r: f64| if r != 0.0 { 1.0 / r } else { 0.0 };
        let fixed = q.v * g(q.r6) + VBE / q.r1 + VBE / q.r2;
        let total = 1.0 / (1.0 / q.r1 + 1.0 / q.r2 + g(q.r7) + g(q.r6) + g(q.r8));
        let i1 = (q.v - VBE) / q.r5;
        let low = (i1 - (q.v - 2.0 * VBE) / q.r4) * q.r3 + VBE;
        let high = (i1 + VBE / q.r4) * q.r3 + VBE;
        Self { parts, controlled: true, low, high, fixed, total, cap: 0.0, rising: true }
    }

    /// A sample: the capacitor's voltage. `control` are the two control voltages.
    pub fn step(&mut self, on: bool, control: [f64; 2]) -> f64 {
        let q = &self.parts;
        let top = q.v - VBE;
        let (down, up) = if self.controlled {
            let v = if q.r7 == 0.0 {
                control[0]
            } else {
                let more = if q.r8 != 0.0 { control[1] / q.r8 } else { 0.0 };
                (self.fixed + control[0] / q.r7 + more) * self.total
            } - VBE;
            (v / q.r1, v / q.r2 - v / q.r1)
        } else {
            let down = top / q.r1;
            (down, (top - VBE) / q.r2 - down)
        };
        // Held off, a controlled one charges to the supply.
        let forced = self.controlled && !on;
        let mut dt = STEP;
        for _ in 0..EDGES {
            if self.rising || forced {
                let next = self.cap + up * dt / q.c;
                if next <= self.high {
                    self.cap = next;
                    break;
                }
                self.rising = false;
                if forced {
                    self.cap = next.min(top);
                    break;
                }
                dt = q.c * (next - self.high) / up;
                self.cap = self.high;
            } else {
                let next = self.cap - down * dt / q.c;
                if next >= self.low {
                    self.cap = next;
                    break;
                }
                self.rising = true;
                dt = q.c * (self.low - next) / down;
                self.cap = self.low;
            }
            if !dt.is_finite() || dt <= 0.0 {
                break;
            }
        }
        self.cap = self.cap.clamp(0.0, top);
        self.cap
    }
}

/// When a switch of a [`Vca`] is closed, for the levels of its triggers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// Always.
    Always,
    /// The first trigger is high.
    T0,
    /// The first trigger is low.
    Not0,
    /// The second trigger is high.
    T1,
    /// Not both triggers are high.
    Nand,
}

impl When {
    fn now(self, t: [bool; 2]) -> bool {
        match self {
            Self::Always => true,
            Self::T0 => t[0],
            Self::Not0 => !t[0],
            Self::T1 => t[1],
            Self::Nand => !(t[0] && t[1]),
        }
    }
}

/// The parts of a [`Vca`], named as in MAME's drawing.
#[derive(Clone, Copy, Debug)]
pub struct VcaParts {
    /// The fixed bias.
    pub r1: f64,
    /// The first input's.
    pub r2: f64,
    /// The second input's (0 for none).
    pub r3: f64,
    /// Across the op amp.
    pub r4: f64,
    /// The envelope's charge.
    pub r5: f64,
    /// The envelope's discharge, with `r7`.
    pub r6: f64,
    /// Into the op amp.
    pub r7: f64,
    /// The envelope's capacitor.
    pub c1: f64,
    /// The supply, for the trigger too.
    pub v: f64,
    /// When the two inputs are heard, when the capacitor is charged, and when it is heard.
    pub when: [When; 4],
}

/// A Norton op amp that a triggered envelope opens for two inputs.
#[derive(Clone, Debug)]
pub struct Vca {
    parts: VcaParts,
    fixed: f64,
    trigger: [f64; 2],
    up: [f64; 2],
    down: [f64; 2],
    cap: f64,
}
stateful!(Vca: cap);

impl Vca {
    /// An amplifier of `parts`.
    pub fn new(parts: VcaParts) -> Self {
        let q = parts;
        let both = q.r6 + q.r7;
        let divide = |r: f64| r / (q.r5 + r);
        let up = |r: f64| charge(parallel(q.r5, r) * q.c1, STEP);
        Self {
            parts,
            fixed: (q.v - VBE) / q.r1,
            trigger: [(q.v - 0.6) * divide(q.r6), (q.v - 0.6 - VBE) * divide(both) + VBE],
            up: [up(q.r6), up(both)],
            down: [
                if q.r6 != 0.0 { charge(q.r6 * q.c1, STEP) } else { 0.0 },
                charge(both * q.c1, STEP),
            ],
            cap: 0.0,
        }
    }

    /// A sample for the `triggers` and the inputs.
    pub fn step(&mut self, triggers: [bool; 2], input: [f64; 2]) -> f64 {
        let q = &self.parts;
        let [first, second, charged, heard] = q.when.map(|w| w.now(triggers));
        let current = |on: bool, v: f64, r: f64| {
            if on && r != 0.0 { ((v - VBE) / r).max(0.0) } else { 0.0 }
        };
        let against = self.fixed + current(first, input[0], q.r2) + current(second, input[1], q.r3);
        let n = usize::from(heard);
        self.cap += if charged {
            (self.trigger[n] - self.cap) * self.up[n]
        } else {
            (if heard { VBE } else { 0.0 } - self.cap) * self.down[n]
        };
        let open = if heard { ((self.cap - VBE) / (q.r6 + q.r7)).max(0.0) } else { 0.0 };
        ((open - against).max(0.0) * q.r4).min(q.v - VBE)
    }
}

/// A Norton op amp as a filter: a high pass of one part, or a band pass of three.
#[derive(Clone, Debug)]
pub struct NortonFilter {
    caps: Vec<Rc>,
    total: f64,
    fixed: f64,
    back: f64,
    top: f64,
}

impl NortonFilter {
    /// A high pass: the input's resistor and capacitor, the bias and the resistor across.
    pub fn high(r1: f64, c1: f64, r_bias: f64, r_back: f64, v: f64) -> Self {
        let caps = vec![Rc::new(r1, c1)];
        Self { caps, total: r1, fixed: (v - VBE) / r_bias, back: r_back, top: v - VBE }
    }

    /// A band pass: two low passes and a capacitor in line.
    pub fn band(r: [f64; 3], c: [f64; 3], r_bias: f64, r_back: f64, v: f64) -> Self {
        let [r1, r2, r3] = r;
        let caps = vec![
            Rc::new(parallel(r1, r2 + r3 + r_bias), c[0]),
            Rc::new(parallel(r1 + r2, r3 + r_bias), c[1]),
            Rc::new(r1 + r2 + r3 + r_bias, c[2]),
        ];
        Self { caps, total: r1 + r2 + r3, fixed: (v - VBE) / r_bias, back: r_back, top: v - VBE }
    }

    /// A sample.
    pub fn step(&mut self, input: f64) -> f64 {
        let mut v = (input - VBE).max(0.0);
        let last = self.caps.len() - 1;
        for c in &mut self.caps[..last] {
            v = c.low(v);
        }
        let v = self.caps[last].high(v);
        ((self.fixed - v / self.total) * self.back).clamp(0.0, self.top)
    }
}

impl Stateful for NortonFilter {
    fn state(&mut self, io: &mut StateIo) {
        self.caps.iter_mut().for_each(|c| c.state(io));
    }
}

/// A second order filter, through the bilinear transform.
#[derive(Clone, Debug, Default)]
pub struct Filter2 {
    a: [f64; 2],
    b: [f64; 3],
    x: [f64; 2],
    y: [f64; 2],
}
stateful!(Filter2: x, y);

impl Filter2 {
    fn make(f: f64, d: f64, b: impl Fn(f64, f64, f64) -> [f64; 3]) -> Self {
        let t = 2.0 * f64::from(RATE);
        let w = t * (std::f64::consts::PI * f * STEP).tan();
        let den = t * t + d * w * t + w * w;
        Self {
            a: [2.0 * (w * w - t * t) / den, (t * t - d * w * t + w * w) / den],
            b: b(w, t, den),
            ..Self::default()
        }
    }

    /// A low pass at `f` Hz with the damping `d`.
    pub fn low(f: f64, d: f64) -> Self {
        Self::make(f, d, |w, _, den| [w * w / den, 2.0 * w * w / den, w * w / den])
    }

    /// A high pass at `f` Hz with the damping `d`.
    pub fn high(f: f64, d: f64) -> Self {
        Self::make(f, d, |_, t, den| [t * t / den, -2.0 * t * t / den, t * t / den])
    }

    /// A band pass around `f` Hz with the damping `d`.
    pub fn band(f: f64, d: f64) -> Self {
        Self::make(f, d, |w, t, den| [d * w * t / den, 0.0, -d * w * t / den])
    }

    /// An op amp with two capacitors, as an inverting band pass: the input's resistor, the one to
    /// ground (0 for none), the one across, and the capacitors.
    pub fn op_amp_band(r1: f64, r2: f64, r_back: f64, c1: f64, c2: f64) -> Self {
        let r = if r2 == 0.0 { r1 } else { parallel(r1, r2) };
        let f = 1.0 / (std::f64::consts::TAU * (r * r_back * c1 * c2).sqrt());
        let d = (c1 + c2) / (r_back / r * c1 * c2).sqrt();
        let gain = -r_back / r * c2 / (c1 + c2);
        let mut s = Self::band(f, d);
        s.b = s.b.map(|b| b * gain);
        s
    }

    /// A sample.
    pub fn step(&mut self, v: f64) -> f64 {
        let [a1, a2] = self.a;
        let [b0, b1, b2] = self.b;
        let y = b0 * v + b1 * self.x[0] + b2 * self.x[1] - a1 * self.y[0] - a2 * self.y[1];
        self.x = [v, self.x[0]];
        self.y = [if y.abs() < 1e-12 { 0.0 } else { y }, self.y[0]];
        y
    }
}

/// A circuit's samples, made as its board's clock goes on.
#[derive(Debug, Default)]
pub struct Samples {
    done: u64,
    out: Vec<i16>,
}
stateful!(Samples: done);

impl Samples {
    /// Makes the samples up to the cycle `at` of a `clock` Hz clock.
    pub fn run_to(&mut self, at: u64, clock: u64, mut step: impl FnMut() -> f64) {
        let until = (u128::from(at) * u128::from(RATE) / u128::from(clock)) as u64;
        while self.done < until {
            self.out.push(step().clamp(-32_768.0, 32_767.0) as i16);
            self.done += 1;
        }
    }

    /// Adds the samples since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: i32) {
        mixer.mix_resampled_mono(&self.out, gain);
        self.out.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_555_oscillates_at_the_data_sheets_frequency() {
        let mut a = Astable::new(5.0, k(4.7), k(4.7), u(0.1));
        let falls: u32 = (0..RATE).map(|_| a.step(true, None).falls().0).sum();
        // 1.44 / ((R1 + 2 R2) C)
        assert!((falls as i32 - 1021).abs() < 10, "{falls}");
    }

    #[test]
    fn a_one_shot_of_a_555_lasts_1_1_rc() {
        let mut o = Monostable::new(5.0, k(22.0), u(0.47));
        assert!(o.step(true, true));
        let n = (0..RATE).take_while(|_| o.step(true, false)).count();
        assert!((n as f64 * STEP - o.length()).abs() < 2.0 * STEP);
    }

    #[test]
    fn a_note_divides_its_clock_by_what_is_left_to_255_and_stops_at_255() {
        let mut n = Note::new(48_000.0 * 1.001, 1);
        let mut last = n.run(156).0;
        let mut steps = 0;
        for _ in 0..48_000 {
            let now = n.run(156).0;
            steps += u32::from(now != last);
            last = now;
        }
        assert!((477..=481).contains(&steps), "{steps}");
        assert_eq!(n.run(255).1, 0.0);
    }

    #[test]
    fn a_ladder_gives_what_its_resistors_divide() {
        let mut l = Ladder::new(4.0, &[k(10.0), k(10.0)], (0.0, 0.0), 0.0, 0.0);
        assert!((l.step(1, 0.0) - 2.0).abs() < 1e-9);
        assert!((l.step(3, 0.0) - 4.0).abs() < 1e-9);
    }
}
