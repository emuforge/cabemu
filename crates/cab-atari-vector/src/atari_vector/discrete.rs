//! The analog parts that the boards' sounds are made of, stepped at [`RATE`].
//!
//! Ported from MAME's discrete sound nodes, `src/devices/sound/disc_wav.hxx`, `disc_flt.hxx`,
//! `disc_mth.hxx` and `disc_dev.hxx` (`BSD-3-Clause`, Keith Wilkins, Derrick Renaud and
//! Couriersud). Where MAME's oscillators take a wave's value at each sample, these give its mean over
//! the sample, so high notes do not fold back into the sound.

use forge_state::{StateIo, Stateful};

/// Samples a second.
pub const RATE: u32 = 48_000;
/// Seconds in a sample.
pub const STEP: f64 = 1.0 / RATE as f64;

/// Two resistors in parallel.
#[must_use]
pub const fn parallel(a: f64, b: f64) -> f64 {
    a * b / (a + b)
}

/// The share of the way that an RC circuit goes in `t` seconds.
fn charge(rc: f64, t: f64) -> f64 {
    1.0 - (-t / rc).exp()
}

/// A resistor into a capacitor.
#[derive(Clone, Debug, Default)]
pub struct Rc {
    share: f64,
    /// The capacitor's voltage.
    pub v: f64,
}

impl Rc {
    /// For a resistance of `r` ohms and `c` farads.
    pub fn new(r: f64, c: f64) -> Self {
        Self::at(r, c, STEP)
    }

    /// The same for samples of `step` seconds.
    pub fn at(r: f64, c: f64, step: f64) -> Self {
        Self { share: charge(r * c, step), v: 0.0 }
    }

    /// The low-passed input.
    #[inline(always)]
    pub fn low(&mut self, input: f64) -> f64 {
        self.v += (input - self.v) * self.share;
        self.v
    }

    /// What is left of the input past the capacitor.
    #[inline(always)]
    pub fn high(&mut self, input: f64) -> f64 {
        self.v += (input - self.v) * self.share;
        input - self.v
    }
}

impl Stateful for Rc {
    fn state(&mut self, io: &mut StateIo) {
        self.v.state(io);
    }
}

/// The capacitor between a POKEY's output and the amplifier, which takes its resting level out of
/// the sound: 10 Hz, as low as keeps every note whole.
#[derive(Clone, Debug, Default)]
pub struct Coupling {
    rest: f64,
    out: Vec<i16>,
}

impl Coupling {
    /// `sound`, of `rate` samples a second, without its resting level.
    pub fn pass(&mut self, sound: &[i16], rate: f64) -> &[i16] {
        let share = std::f64::consts::TAU * 10.0 / rate;
        self.out.clear();
        self.out.extend(sound.iter().map(|&s| {
            let s = f64::from(s);
            self.rest += (s - self.rest) * share;
            (s - self.rest) as i16
        }));
        &self.out
    }
}

impl Stateful for Coupling {
    fn state(&mut self, io: &mut StateIo) {
        self.rest.state(io);
    }
}

/// A first or second order filter (a bilinear transform of the analog one).
#[derive(Clone, Debug, Default)]
pub struct Filter {
    a: [f64; 2],
    b: [f64; 3],
    x: [f64; 2],
    y: [f64; 2],
}

impl Filter {
    /// First order, low pass at `f` Hz.
    pub fn low1(f: f64) -> Self {
        let rate = f64::from(RATE);
        let wc = 2.0 * rate * (std::f64::consts::PI * f / rate).tan();
        let den = wc + 2.0 * rate;
        let b = wc / den;
        Self { a: [(wc - 2.0 * rate) / den, 0.0], b: [b, b, 0.0], ..Self::default() }
    }

    /// Second order, band pass around `f` Hz with the damping `d`.
    pub fn band2(f: f64, d: f64) -> Self {
        let rate = f64::from(RATE);
        let t = 2.0 * rate;
        let wc = t * (std::f64::consts::PI * f / rate).tan();
        let den = t * t + d * wc * t + wc * wc;
        let b = d * wc * t / den;
        Self {
            a: [2.0 * (wc * wc - t * t) / den, (t * t - d * wc * t + wc * wc) / den],
            b: [b, 0.0, -b],
            ..Self::default()
        }
    }

    /// The next output.
    #[inline(always)]
    pub fn step(&mut self, input: f64) -> f64 {
        let y = self.b[0] * input + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [input, self.x[0]];
        self.y = [y, self.y[0]];
        // Rings down to nothing rather than to numbers too small to compute quickly.
        if y.abs() < 1e-12 {
            self.y[0] = 0.0;
        }
        y
    }

    /// Whether it has nothing left to give with no input.
    pub fn still(&self) -> bool {
        self.x == [0.0; 2] && self.y == [0.0; 2]
    }
}

impl Stateful for Filter {
    fn state(&mut self, io: &mut StateIo) {
        self.x.state(io);
        self.y.state(io);
    }
}

/// An oscillator's place in its cycle, `0.0..1.0`.
#[derive(Clone, Debug, Default)]
pub struct Phase(f64);

impl Phase {
    /// Moves on by a sample at `f` Hz; gives where it was and how far it went.
    #[inline(always)]
    fn go(&mut self, f: f64) -> (f64, f64) {
        let (from, by) = (self.0, f * STEP);
        let to = from + by;
        self.0 = to - to.floor();
        (from, by)
    }

    /// A square wave of -1 and 1, low for the first `low` of its cycle: its mean over a sample.
    #[inline(always)]
    pub fn square(&mut self, f: f64, low: f64) -> f64 {
        let (from, by) = self.go(f);
        let low = low.clamp(0.0, 1.0);
        if by <= 0.0 {
            return if from > low { 1.0 } else { -1.0 };
        }
        // The time low from the start of a cycle to `p`.
        let until = |p: f64| p.floor() * low + (p - p.floor()).min(low);
        1.0 - 2.0 * (until(from + by) - until(from)) / by
    }

    /// A triangle wave from -1 up to 1 and back.
    #[inline(always)]
    pub fn triangle(&mut self, f: f64) -> f64 {
        let (p, _) = self.go(f);
        if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p }
    }
}

impl Stateful for Phase {
    fn state(&mut self, io: &mut StateIo) {
        self.0.state(io);
    }
}

/// How a shift register makes noise.
#[derive(Clone, Copy, Debug)]
pub struct NoiseTaps {
    /// The two stages whose XNOR goes in.
    pub taps: (u32, u32),
    /// The stage that is heard: 16 is the bit that goes in next.
    pub out: u32,
}

/// A 16-stage shift register fed with the XNOR of two of its stages.
#[derive(Clone, Debug)]
pub struct Noise {
    taps: NoiseTaps,
    /// Clocks a sample.
    clocks: f64,
    due: f64,
    /// The register, stage 0 lowest.
    pub register: u32,
    /// The level heard: -0.5 or 0.5.
    pub level: f64,
}

impl Noise {
    /// A register clocked at `clock` Hz.
    pub fn new(clock: f64, taps: NoiseTaps) -> Self {
        let mut n = Self { taps, clocks: clock * STEP, due: 0.0, register: 0, level: 0.0 };
        n.clear();
        n
    }

    /// Clears the register.
    pub fn clear(&mut self) {
        self.register = 0;
        self.due = 0.0;
        self.listen();
    }

    fn listen(&mut self) {
        let (a, b) = self.taps.taps;
        let next = !((self.register >> a) ^ (self.register >> b)) & 1;
        let bits = self.register | next << 16;
        self.level = f64::from((bits >> self.taps.out) & 1) - 0.5;
    }

    /// One clock.
    #[inline(always)]
    pub fn clock(&mut self) {
        let (a, b) = self.taps.taps;
        let next = !((self.register >> a) ^ (self.register >> b)) & 1;
        self.register = ((self.register << 1) | next) & 0xFFFF;
        self.listen();
    }

    /// Whether a clock falls in this sample (the clock is slower than the samples).
    #[inline(always)]
    pub fn due(&mut self) -> bool {
        self.due += self.clocks;
        let now = self.due >= 1.0;
        if now {
            self.due -= 1.0;
        }
        now
    }
}

impl Stateful for Noise {
    fn state(&mut self, io: &mut StateIo) {
        self.due.state(io);
        self.register.state(io);
        if io.loading() {
            self.listen();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_wave_has_the_mean_its_duty_gives() {
        for (f, low) in [(3000.0, 0.5), (820.0, 0.275), (11_111.0, 0.25)] {
            let mut p = Phase::default();
            let mean = (0..RATE).map(|_| p.square(f, low)).sum::<f64>() / f64::from(RATE);
            assert!((mean - (1.0 - 2.0 * low)).abs() < 1e-3, "{f} {mean}");
        }
    }

    #[test]
    fn filters_pass_what_they_are_for() {
        let level = |mut filter: Filter, f: f64| {
            let mut peak = 0.0f64;
            for i in 0..RATE {
                let v = filter.step((f64::from(i) * STEP * f * std::f64::consts::TAU).sin());
                if i > RATE / 2 {
                    peak = peak.max(v.abs());
                }
            }
            peak
        };
        assert!((level(Filter::band2(89.5, 1.0 / 7.6), 89.5) - 1.0).abs() < 0.01);
        assert!(level(Filter::band2(89.5, 1.0 / 7.6), 400.0) < 0.05);
        assert!((level(Filter::low1(160.0), 160.0) - std::f64::consts::FRAC_1_SQRT_2).abs() < 0.01);
    }

    #[test]
    fn the_shift_register_goes_through_its_whole_sequence() {
        let mut n = Noise::new(12_000.0, NoiseTaps { taps: (6, 14), out: 16 });
        let start = n.register & 0x7FFF;
        let mut period = 0;
        loop {
            n.clock();
            period += 1;
            if n.register & 0x7FFF == start {
                break;
            }
        }
        assert_eq!(period, 32_767);
    }
}
