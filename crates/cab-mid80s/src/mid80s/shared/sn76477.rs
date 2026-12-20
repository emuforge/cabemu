//! Texas Instruments' SN76477 complex sound generator, whose sounds its resistors and capacitors
//! make: ported from MAME's `src/devices/sound/sn76477.cpp` (BSD-3-Clause, Zsolt Vasvari and
//! Derrick Renaud), with its measured voltages and rates.

use forge_state::{StateIo, Stateful};

/// Samples a second.
pub const RATE: u64 = 48_000;

const ONE_SHOT_MAX: f64 = 2.5;
const SLF_MIN: f64 = 0.33;
const SLF_MAX: f64 = 2.37;
const VCO_OVER_SLF: f64 = 0.35;
const VCO_MAX: f64 = SLF_MAX + VCO_OVER_SLF;
const NOISE_MAX: f64 = 5.0;
const NOISE_HIGH: f64 = 3.35;
const NOISE_LOW: f64 = 0.74;
const ENVELOPE_MAX: f64 = 4.44;
const OUT_CENTER: f64 = 2.57;
const OUT_HIGH: f64 = 3.51;
const OUT_LOW: f64 = 0.715;

/// The output's swing up and down from its centre for each tenth of a volt on the envelope's
/// capacitor, in hundredths (measured).
const UP: [u8; 45] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 3, 11, 15, 19, 21, 23, 26, 29, 31, 33, 36, 38, 41, 43, 46, 49,
    52, 54, 57, 60, 62, 65, 68, 70, 73, 76, 80, 82, 84, 87, 90, 93, 96, 98, 100,
];
const DOWN: [u8; 45] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 9, 13, 15, 17, 19, 22, 24, 26, 28, 30, 32, 34, 37, 39, 41, 44,
    46, 48, 51, 53, 56, 58, 60, 62, 65, 67, 69, 72, 74, 76, 78, 81, 84, 85,
];

/// What is soldered to the chip: ohms, farads and volts; 0 is not connected.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parts {
    /// Pin 4.
    pub noise_clock_res: f64,
    /// Pin 5.
    pub noise_filter_res: f64,
    /// Pin 6.
    pub noise_filter_cap: f64,
    /// Pin 7.
    pub decay_res: f64,
    /// Pin 8.
    pub attack_decay_cap: f64,
    /// Pin 10.
    pub attack_res: f64,
    /// Pin 11.
    pub amplitude_res: f64,
    /// Pin 12.
    pub feedback_res: f64,
    /// Pin 16.
    pub vco_voltage: f64,
    /// Pin 17.
    pub vco_cap: f64,
    /// Pin 18.
    pub vco_res: f64,
    /// Pin 19.
    pub pitch_voltage: f64,
    /// Pin 20.
    pub slf_res: f64,
    /// Pin 21.
    pub slf_cap: f64,
    /// Pin 23.
    pub one_shot_cap: f64,
    /// Pin 24.
    pub one_shot_res: f64,
    /// Pin 22: the VCO follows the low oscillator.
    pub vco_mode: bool,
    /// Pins 26, 25 and 27 (A, B and C).
    pub mixer: u8,
    /// Pins 1 and 28.
    pub envelope: u8,
}

/// A chip with its parts.
#[derive(Clone, Debug)]
pub struct Sn76477 {
    /// The parts and the inputs that a board may change while it plays.
    pub parts: Parts,
    rates: Rates,
    inhibited: bool,
    one_shot: f64,
    one_shot_runs: bool,
    slf: f64,
    slf_falls: bool,
    vco: f64,
    vco_falls: bool,
    vco_alternate: bool,
    noise: f64,
    noise_count: i64,
    noise_bit: bool,
    noise_out: bool,
    envelope: f64,
    random: u32,
}

forge_state::state_struct!(Sn76477 {
    inhibited, one_shot, one_shot_runs, slf, slf_falls, vco, vco_falls, vco_alternate, noise,
    noise_count, noise_bit, noise_out, envelope, random
} skip { parts, rates });

/// Volts a sample, and the noise's clock in Hz.
#[derive(Clone, Copy, Debug, Default)]
struct Rates {
    one_shot_up: f64,
    one_shot_down: f64,
    slf_up: f64,
    slf_down: f64,
    vco_up: f64,
    vco_down: f64,
    noise_up: f64,
    noise_down: f64,
    noise_hz: i64,
    attack: f64,
    decay: f64,
    peak: f64,
}

/// A rate where the resistor `r` fills the capacitor `c` at `rate`: hardly at all without a
/// resistor, and at once without a capacitor.
fn rate(r: f64, c: f64, rate: impl Fn(f64) -> f64) -> f64 {
    match (r > 0.0, c > 0.0) {
        (true, true) => rate(r * c),
        (false, true) => 1e-30,
        (true, false) => 1e30,
        _ => 0.0,
    }
}

impl Rates {
    fn new(p: &Parts) -> Self {
        let hz = RATE as f64;
        let both = |r: f64, c: f64, v: f64| if r > 0.0 && c > 0.0 { v } else { 0.0 };
        let slf = SLF_MAX - SLF_MIN;
        let duty = if p.vco_voltage > 0.0 && p.pitch_voltage != 5.0 {
            (0.5 * p.pitch_voltage / p.vco_voltage).clamp(0.18, 1.0)
        } else {
            0.5
        };
        let skew = (1.0 - duty) * 2.0;
        let vco = both(p.vco_res, p.vco_cap, 1.28 * (VCO_MAX - SLF_MIN) / (p.vco_res * p.vco_cap));
        let noise_hz = if (10e3..=3.3e6).contains(&p.noise_clock_res) {
            (339_100_000.0 * p.noise_clock_res.powf(-0.8849)) as i64
        } else {
            0
        };
        let decay = match (p.decay_res > 0.0, p.attack_decay_cap > 0.0) {
            (true, true) => ENVELOPE_MAX / (p.decay_res * p.attack_decay_cap),
            (false, true) => 1e-30,
            _ if p.attack_res > 0.0 => 1e30,
            _ => 0.0,
        };
        let one_shot_down = match (p.one_shot_res > 0.0, p.one_shot_cap > 0.0) {
            (true, true) => ONE_SHOT_MAX / (854.7 * p.one_shot_cap + 0.000_017_95),
            (true, false) => 1e30,
            _ => 0.0,
        };
        Self {
            one_shot_up: rate(p.one_shot_res, p.one_shot_cap, |t| {
                ONE_SHOT_MAX / (0.8024 * t + 0.002_079)
            }) / hz,
            one_shot_down: one_shot_down / hz,
            slf_up: both(p.slf_res, p.slf_cap, slf / (0.5885 * p.slf_res * p.slf_cap + 0.001_300))
                / hz,
            slf_down: both(
                p.slf_res,
                p.slf_cap,
                slf / (0.5413 * p.slf_res * p.slf_cap + 0.001_343),
            ) / hz,
            vco_up: vco / skew / hz,
            vco_down: vco * skew / hz,
            noise_up: rate(p.noise_filter_res, p.noise_filter_cap, |t| {
                NOISE_MAX / (0.1571 * t + 0.000_014_30)
            }) / hz,
            noise_down: rate(p.noise_filter_res, p.noise_filter_cap, |t| {
                NOISE_MAX / (0.1331 * t + 0.000_017_34)
            }) / hz,
            noise_hz,
            attack: rate(p.attack_res, p.attack_decay_cap, |t| ENVELOPE_MAX / t) / hz,
            decay: decay / hz,
            peak: if p.amplitude_res > 0.0 {
                3.818 * (p.feedback_res / p.amplitude_res) + 0.03
            } else {
                0.0
            },
        }
    }
}

impl Sn76477 {
    /// A chip with `parts`, inhibited or not at power on.
    #[must_use]
    pub fn new(parts: Parts, inhibited: bool) -> Self {
        Self {
            parts,
            rates: Rates::new(&parts),
            inhibited,
            one_shot: 0.0,
            one_shot_runs: false,
            slf: SLF_MIN,
            slf_falls: false,
            vco: SLF_MIN,
            vco_falls: false,
            vco_alternate: false,
            noise: 0.0,
            noise_count: 0,
            noise_bit: false,
            noise_out: false,
            envelope: 0.0,
            random: 0,
        }
    }

    /// Pin 9: the sound is off while it is high, and its fall starts the one-shot and the attack.
    pub fn inhibit(&mut self, high: bool) {
        if self.inhibited && !high {
            self.envelope = 0.0;
            self.one_shot_runs = true;
        }
        self.inhibited = high;
    }

    /// Other parts, such as a voltage that a board changes while the chip plays.
    pub fn set_parts(&mut self, parts: Parts) {
        self.parts = parts;
        self.rates = Rates::new(&parts);
    }

    fn next_noise(&mut self) -> bool {
        let out =
            if self.random & 0x1000_001F == 0 { 1 } else { (self.random >> 28 ^ self.random) & 1 };
        self.random = self.random >> 1 | out << 30;
        out != 0
    }

    /// The next of [`RATE`] samples a second; 1.0 is the voltage from the output's centre to its
    /// lowest.
    pub fn sample(&mut self) -> f64 {
        let r = self.rates;
        if self.one_shot_runs {
            self.one_shot = (self.one_shot + r.one_shot_up).min(ONE_SHOT_MAX);
        } else {
            self.one_shot = (self.one_shot - r.one_shot_down).max(0.0);
        }
        if self.one_shot >= ONE_SHOT_MAX {
            self.one_shot_runs = false;
        }
        if self.slf_falls {
            self.slf = (self.slf - r.slf_down).max(SLF_MIN);
        } else {
            self.slf = (self.slf + r.slf_up).min(SLF_MAX);
        }
        if self.slf >= SLF_MAX {
            self.slf_falls = true;
        } else if self.slf <= SLF_MIN {
            self.slf_falls = false;
        }
        let top =
            if self.parts.vco_mode { self.slf } else { self.parts.vco_voltage } + VCO_OVER_SLF;
        if self.vco_falls {
            self.vco = (self.vco - r.vco_down).max(SLF_MIN);
        } else {
            self.vco = (self.vco + r.vco_up).min(top);
        }
        if self.vco >= top {
            if !self.vco_falls {
                self.vco_alternate = !self.vco_alternate;
            }
            self.vco_falls = true;
        } else if self.vco <= SLF_MIN {
            self.vco_falls = false;
        }
        while self.noise_count <= r.noise_hz {
            self.noise_count += RATE as i64;
            self.noise_bit = self.next_noise();
        }
        self.noise_count -= r.noise_hz;
        if self.noise_bit {
            self.noise = (self.noise + r.noise_up).min(NOISE_MAX);
        } else {
            self.noise = (self.noise - r.noise_down).max(0.0);
        }
        if self.noise >= NOISE_HIGH {
            self.noise_out = false;
        } else if self.noise <= NOISE_LOW {
            self.noise_out = true;
        }
        let attacks = match self.parts.envelope {
            0 => self.vco_falls,
            1 => self.one_shot_runs,
            3 => self.vco_falls && self.vco_alternate,
            _ => true,
        };
        if attacks {
            self.envelope = if r.attack > 0.0 {
                (self.envelope + r.attack).min(ENVELOPE_MAX)
            } else {
                ENVELOPE_MAX
            };
        } else {
            self.envelope = if r.decay > 0.0 { (self.envelope - r.decay).max(0.0) } else { 0.0 };
        }
        // With an alternating envelope nothing else ends the sound of a one-shot.
        let over = self.parts.envelope == 3 && self.parts.one_shot_cap > 0.0 && !self.one_shot_runs;
        if self.inhibited || over || self.vco > VCO_MAX {
            return 0.0;
        }
        let (vco, slf, noise) = (self.vco_falls, self.slf_falls, self.noise_out);
        let out = match self.parts.mixer {
            0 => vco,
            1 => slf,
            2 => noise,
            3 => vco && noise,
            4 => slf && noise,
            5 => vco && slf && noise,
            6 => vco && slf,
            _ => false,
        };
        let step = (self.envelope * 10.0) as usize;
        let volts = if out {
            (OUT_CENTER + r.peak * f64::from(UP[step]) / 100.0).min(OUT_HIGH)
        } else {
            (OUT_CENTER - r.peak * f64::from(DOWN[step]) / 100.0).max(OUT_LOW)
        };
        (volts - OUT_CENTER) / (OUT_CENTER - OUT_LOW)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOISE: Parts = Parts {
        noise_clock_res: 10e3,
        noise_filter_res: 30e3,
        noise_filter_cap: 0.0,
        decay_res: 0.0,
        attack_decay_cap: 0.0,
        attack_res: 0.0,
        amplitude_res: 47e3,
        feedback_res: 4.7e3,
        vco_voltage: 0.0,
        vco_cap: 0.0,
        vco_res: 0.0,
        pitch_voltage: 0.0,
        slf_res: 0.0,
        slf_cap: 0.0,
        one_shot_cap: 0.0,
        one_shot_res: 0.0,
        vco_mode: false,
        mixer: 2,
        envelope: 2,
    };

    #[test]
    fn noise_sounds_only_while_the_chip_is_not_inhibited() {
        let mut sn = Sn76477::new(NOISE, true);
        assert!((0..1000).all(|_| sn.sample() == 0.0));
        sn.inhibit(false);
        let heard: Vec<f64> = (0..1000).map(|_| sn.sample()).collect();
        assert!(heard.iter().any(|&v| v > 0.1) && heard.iter().any(|&v| v < -0.1));
    }

    #[test]
    fn a_one_shot_ends_by_itself() {
        let parts = Parts {
            one_shot_cap: 2.2e-6,
            one_shot_res: 100e3,
            attack_decay_cap: 1e-8,
            attack_res: 1e3,
            decay_res: 1e3,
            envelope: 1,
            ..NOISE
        };
        let mut sn = Sn76477::new(parts, true);
        sn.inhibit(false);
        let heard: Vec<bool> = (0..RATE).map(|_| sn.sample().abs() > 0.1).collect();
        let last = heard.iter().rposition(|&h| h).unwrap() as f64 / RATE as f64;
        // 0.8024 x 100 kohm x 2.2 uF.
        assert!((0.17..0.19).contains(&last), "{last}");
    }
}
