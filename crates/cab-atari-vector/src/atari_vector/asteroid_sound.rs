//! The discrete sounds of Asteroids, Asteroids Deluxe and Lunar Lander: 555s, RC networks, a shift
//! register and filters, mixed by resistors.
//!
//! Ported from MAME's `src/mame/atari/asteroid_a.cpp` and the Lunar Lander part of
//! `asteroid.cpp` (`BSD-3-Clause`, Keith Wilkins), and the nodes they use
//! (`src/devices/sound/disc_*.hxx`). The numbers of each circuit are MAME's, from the schematics,
//! but for the noise and the tones: the boards divide their 12.096 MHz clock by 1,024 and 4,096 for
//! them (11,812.5 and 2,953.125 Hz), which MAME rounds to 12,000 and 3,000 Hz.

use forge_state::{StateIo, Stateful};

use super::discrete::{Filter, Noise, NoiseTaps, Phase, Rc, STEP};

const MASTER: f64 = 12_096_000.0;
const NOISE_CLOCK: f64 = MASTER / 1024.0;
const TONE_3K: f64 = MASTER / 4096.0;

/// The gated noise of thrust and explosions: an RC low pass, a Sallen-Key band pass and an active
/// low pass for thrust.
#[derive(Clone, Debug)]
struct Engine {
    noise: Noise,
    rc: Rc,
    band: Filter,
    low: Filter,
}

impl Engine {
    fn new(taps: NoiseTaps, r: f64, low: f64) -> Self {
        Self {
            noise: Noise::new(NOISE_CLOCK, taps),
            rc: Rc::new(r, 1e-6),
            band: Filter::band2(89.5, 1.0 / 7.6),
            low: Filter::low1(low),
        }
    }
}

impl Stateful for Engine {
    fn state(&mut self, io: &mut StateIo) {
        self.noise.state(io);
        self.rc.state(io);
        self.band.state(io);
        self.low.state(io);
    }
}

/// The heartbeat: a 555 whose capacitor a current source charges, the current set by a 4-bit
/// resistor ladder. The source feeds the capacitor in both halves of the cycle.
#[derive(Clone, Debug)]
struct Thump {
    /// The ladder's voltage for each value, and its output's capacitor.
    ladder: [f64; 16],
    control: Rc,
    cap: f64,
    high: bool,
    out: Rc,
}

impl Thump {
    const C: f64 = 0.22e-6;
    const DISCHARGE: f64 = 18e3;
    const TOP: f64 = 5.0 * 2.0 / 3.0;
    const BOTTOM: f64 = 5.0 / 3.0;

    fn new() -> Self {
        let bits = [220e3, 100e3, 47e3, 22e3];
        let total = 1.0 / (bits.iter().map(|r| 1.0 / r).sum::<f64>() + 1.0 / 6.8e3 + 1.0 / 47e3);
        let ladder = std::array::from_fn(|v| {
            let on: f64 = bits
                .iter()
                .enumerate()
                .filter(|(b, _)| v >> b & 1 != 0)
                .map(|(_, r)| 3.5 / r)
                .sum();
            (4.3 / 6.8e3 + on) * total
        });
        Self {
            ladder,
            control: Rc::new(total, 0.01e-6),
            cap: 0.0,
            high: true,
            out: Rc::new(3.3e3, 0.1e-6),
        }
    }

    #[inline(always)]
    fn step(&mut self, on: bool, value: u8) -> f64 {
        let control = self.control.low(self.ladder[usize::from(value & 15)]);
        if !on {
            (self.cap, self.high) = (0.0, true);
            return self.out.low(0.0) * 30.0;
        }
        // The transistor charges up to one junction above the control voltage.
        let limit = control + 0.8;
        let current = ((5.0 - limit) / 22e3).max(0.0);
        let was = self.high;
        let mut flips = 0;
        let mut left = STEP;
        while left > 0.0 {
            if self.high {
                let next = (self.cap + current * left / Self::C).min(limit);
                if next < Self::TOP || current == 0.0 {
                    self.cap = next;
                    break;
                }
                left = Self::C * (next - Self::TOP) / current;
                self.cap = Self::TOP;
                self.high = false;
            } else {
                let rc = Self::DISCHARGE * Self::C;
                let toward = if self.cap < limit { current * Self::DISCHARGE } else { limit };
                let next = self.cap + (toward - self.cap) * (1.0 - (-left / rc).exp());
                if next > Self::BOTTOM {
                    self.cap = next;
                    break;
                }
                left = rc * (1.0 / (1.0 - (Self::BOTTOM - next) / self.cap)).ln();
                self.cap = Self::BOTTOM;
                self.high = true;
            }
            flips += 1;
        }
        // Two flips in one sample still show one.
        let high = if flips >= 2 { !was } else { self.high };
        self.out.low(if high { 1.9 } else { -1.9 }) * 30.0
    }
}

impl Stateful for Thump {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.cap.state(io);
        self.high.state(io);
        self.out.state(io);
    }
}

/// A shot: a square wave from a 555 whose pitch and loudness both fall.
#[derive(Clone, Debug)]
struct Shot {
    /// Where the pitch starts and ends, and how much it falls in a sample.
    start: f64,
    end: f64,
    fall: f64,
    /// The loudness that fades, and its time constant in seconds.
    loud: f64,
    fade: f64,
    on: bool,
    pitch: f64,
    time: f64,
    phase: Phase,
    out: Rc,
}

impl Shot {
    fn new(start: f64, end: f64, loud: f64, fade: f64, r: f64) -> Self {
        Self {
            start,
            end,
            fall: (start - end) / 0.28 * STEP,
            loud: loud - 7.0,
            fade,
            on: false,
            pitch: 0.0,
            time: 0.0,
            phase: Phase::default(),
            out: Rc::new(r, 1.0e-5),
        }
    }

    #[inline(always)]
    fn step(&mut self, on: bool) -> f64 {
        if !on {
            self.on = false;
            return self.out.low(0.0);
        }
        let fading = if self.on {
            let v = self.loud * (-self.time / self.fade).exp();
            self.time += STEP;
            v
        } else {
            self.on = true;
            self.time = 0.0;
            self.pitch = self.start;
            0.0
        };
        self.pitch = (self.pitch - self.fall).max(self.end);
        let duty = (4500.0 / self.pitch + 67.0) / 100.0;
        let v = self.phase.square(self.pitch, 1.0 - duty) * (fading + 7.0) / 2.0;
        self.out.low(v)
    }
}

impl Stateful for Shot {
    fn state(&mut self, io: &mut StateIo) {
        self.on.state(io);
        self.pitch.state(io);
        self.time.state(io);
        self.phase.state(io);
        self.out.state(io);
    }
}

/// What the sounds are told. Each board sets those it has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    /// The saucer is there.
    pub saucer: bool,
    /// It is the large one.
    pub large: bool,
    /// The saucer fires.
    pub saucer_fire: bool,
    /// The ship fires.
    pub ship_fire: bool,
    /// The ship thrusts.
    pub thrust: bool,
    /// The extra ship's tone.
    pub life: bool,
    /// The heartbeat, and its pitch.
    pub thump: bool,
    /// The heartbeat's 4-bit pitch.
    pub thump_pitch: u8,
    /// An explosion's loudness, `0..=15`.
    pub explode: u8,
    /// What an explosion's noise clock is divided by.
    pub explode_divider: u8,
}

/// The sound board of Asteroids, or the part of it that Asteroids Deluxe kept.
#[derive(Clone, Debug)]
pub struct AsteroidSound {
    deluxe: bool,
    /// What it plays now.
    pub controls: Controls,
    engine: Engine,
    thump: Thump,
    warble: Phase,
    saucer: Phase,
    saucer_out: Rc,
    ship_fire: Shot,
    saucer_fire: Shot,
    life: Phase,
    divided: u8,
    held: f64,
    boom: Rc,
}

/// The scale of both boards' mixers: each sound's level over their sum.
const ASTEROIDS_MIX: f64 = 131.6 + 76.1 + 49.5 + 53.0 + 1000.0 + 600.0;

impl AsteroidSound {
    /// Asteroids' sounds, or with `deluxe` only thrust and explosions.
    pub fn new(deluxe: bool) -> Self {
        Self {
            deluxe,
            controls: Controls { explode_divider: 12, ..Controls::default() },
            engine: Engine::new(NoiseTaps { taps: (6, 14), out: 16 }, 2200.0, 160.0),
            thump: Thump::new(),
            warble: Phase::default(),
            saucer: Phase::default(),
            saucer_out: Rc::new(1.0, 1.0e-5),
            ship_fire: Shot::new(820.0, 110.0, 53.0, 2700.0 * 3.0 * 1e-5, 1.0),
            saucer_fire: Shot::new(830.0, 630.0, 49.5, 10_000.0 * 3.0 * 1e-5, 2.0),
            life: Phase::default(),
            divided: 0,
            held: 0.0,
            boom: Rc::new(3042.0, 1e-6),
        }
    }

    /// Clears the noise register.
    pub fn reset_noise(&mut self) {
        self.engine.noise.clear();
    }

    /// The next sample, 1.0 for full scale.
    pub fn step(&mut self) -> f64 {
        let c = self.controls;
        let e = &mut self.engine;
        if e.noise.due() {
            e.noise.clock();
            // An explosion hears the noise at every 12th clock or fewer.
            self.divided += 1;
            if self.divided >= c.explode_divider {
                self.divided = 0;
                self.held = e.noise.level;
            }
        }
        let (thrust_level, scale) =
            if self.deluxe { (1000.0, 1600.0) } else { (600.0, ASTEROIDS_MIX) };
        let hiss = e.rc.low(e.noise.level * thrust_level * 7.6);
        let gated = if c.thrust { hiss } else { 0.0 };
        let mut sum = if c.thrust || !e.band.still() || !e.low.still() {
            e.low.step(e.band.step(gated))
        } else {
            0.0
        };
        sum += self.boom.low(self.held * f64::from(c.explode) * (1000.0 / 15.0));
        if self.deluxe {
            return sum * 2.0 / scale;
        }
        sum += self.thump.step(c.thump, c.thump_pitch);
        // The saucer: a slow triangle bends a fast one.
        let (rate, drop) = if c.large { (5.75, 250.0) } else { (8.25, 0.0) };
        let pitch = 750.0 - drop + 460.0 + 460.0 * self.warble.triangle(rate);
        let wave = self.saucer.triangle(pitch) * (76.1 / 2.0);
        sum += self.saucer_out.low(if c.saucer { wave } else { 0.0 });
        sum += self.ship_fire.step(c.ship_fire);
        sum += self.saucer_fire.step(c.saucer_fire);
        let tone = self.life.square(TONE_3K, 0.5) * 50.0;
        if c.life {
            sum += tone;
        }
        sum * 2.0 * 1.4 / scale
    }
}

impl Stateful for AsteroidSound {
    fn state(&mut self, io: &mut StateIo) {
        let c = &mut self.controls;
        c.saucer.state(io);
        c.large.state(io);
        c.saucer_fire.state(io);
        c.ship_fire.state(io);
        c.thrust.state(io);
        c.life.state(io);
        c.thump.state(io);
        c.thump_pitch.state(io);
        c.explode.state(io);
        c.explode_divider.state(io);
        self.engine.state(io);
        self.thump.state(io);
        self.warble.state(io);
        self.saucer.state(io);
        self.saucer_out.state(io);
        self.ship_fire.state(io);
        self.saucer_fire.state(io);
        self.life.state(io);
        self.divided.state(io);
        self.held.state(io);
        self.boom.state(io);
    }
}

/// Lunar Lander's sounds.
#[derive(Clone, Debug)]
pub struct LanderSound {
    /// The thrust, `0..=7`.
    pub thrust: u8,
    /// The 3 kHz tone.
    pub tone_3k: bool,
    /// The 6 kHz tone.
    pub tone_6k: bool,
    /// The crash.
    pub explode: bool,
    engine: Engine,
    tones: [Phase; 2],
}

impl LanderSound {
    /// Silence.
    pub fn new() -> Self {
        Self {
            thrust: 0,
            tone_3k: false,
            tone_6k: false,
            explode: false,
            engine: Engine::new(NoiseTaps { taps: (6, 14), out: 14 }, 2247.0, 560.0),
            tones: Default::default(),
        }
    }

    /// Clears the noise register.
    pub fn reset_noise(&mut self) {
        self.engine.noise.clear();
    }

    /// The next sample, 1.0 for full scale.
    pub fn step(&mut self) -> f64 {
        let e = &mut self.engine;
        if e.noise.due() {
            e.noise.clock();
        }
        let hiss = e.rc.low(e.noise.level) * f64::from(self.thrust) * (600.0 / 7.0 * 7.6);
        let mut v = e.band.step(hiss);
        if self.explode {
            v += hiss * (1000.0 / 600.0);
        }
        let mut sum = e.low.step(v);
        for (tone, (on, f)) in
            self.tones.iter_mut().zip([(self.tone_3k, TONE_3K), (self.tone_6k, 2.0 * TONE_3K)])
        {
            let wave = tone.square(f, 0.5) * (9.2 / 2.0);
            if on {
                sum += wave;
            }
        }
        sum * 2.0 / (9.2 + 9.2 + 600.0 + 1000.0)
    }
}

impl Stateful for LanderSound {
    fn state(&mut self, io: &mut StateIo) {
        self.thrust.state(io);
        self.tone_3k.state(io);
        self.tone_6k.state(io);
        self.explode.state(io);
        self.engine.state(io);
        self.tones.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atari_vector::discrete::RATE;

    fn crossings(mut s: impl FnMut() -> f64, seconds: u32) -> f64 {
        let mut last = 0.0;
        let mut n = 0;
        for _ in 0..RATE * seconds {
            let v = s();
            if (v > 0.0) != (last > 0.0) && v != 0.0 {
                n += 1;
            }
            last = v;
        }
        f64::from(n) / 2.0 / f64::from(seconds)
    }

    #[test]
    fn the_heartbeat_has_a_higher_and_a_lower_beat() {
        let pitch = |value: u8| {
            let mut t = Thump::new();
            crossings(|| t.step(true, value), 1)
        };
        let (low, high) = (pitch(15), pitch(0));
        assert!((40.0..200.0).contains(&low), "{low}");
        assert!(high > low * 1.3, "{low} {high}");
    }

    #[test]
    fn silence_is_silent() {
        let mut s = AsteroidSound::new(false);
        assert!((0..4800).all(|_| s.step().abs() < 1e-9));
        s.controls.ship_fire = true;
        assert!((0..4800).map(|_| s.step().abs()).fold(0.0, f64::max) > 0.02);
    }

    #[test]
    fn the_extra_ship_tone_is_the_boards_3_khz() {
        let mut s = AsteroidSound::new(false);
        s.controls.life = true;
        let f = crossings(|| s.step(), 1);
        assert!((f - 2953.0).abs() < 2.0, "{f}");
    }
}
