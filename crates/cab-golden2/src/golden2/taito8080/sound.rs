//! The sounds of Taito's 8080 boards.
//!
//! Space Invaders Part II has Space Invaders' circuits, and so do, for what MAME plays with its
//! recordings, Balloon Bomber and Indian Battle. Space Chaser and Polaris have circuits of their own.
//! Of Lunar Rescue's and Lupin III's effects no circuit is published: they are approximations.
//! Port of MAME 0.289's `src/mame/midw8080/8080bw_a.cpp` (BSD-3-Clause).

use cab_golden::golden::invaders::InvadersAudio;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_sn76477::{Envelope, Mixer as Pick, Parts, Pins, Sn76477};
use forge_state::{StateIo, Stateful};

use super::CLOCK;
use super::polaris::Polaris;
use crate::kit::chips::Level;
use crate::kit::cues::{Cue, Cues, Wave};
use crate::kit::discrete::{Ladder, Note, RATE, Rc, STEP, Samples, Square, TTL, k, m, p, u};
use crate::state_all;

/// Noise alone, for a cue.
const NOISE: Cue = Cue { tone: (0.0, 0.0), noise: 1.0, ..Cue::BASE };

/// Lunar Rescue: the alien's end, the ship's end, the beam, the thrust, the two bonuses, the
/// shooting star, and the two footsteps.
static LUNAR_RESCUE: [Cue; 9] = [
    Cue {
        tone: (900.0, 160.0),
        noise: 0.45,
        hiss: (9_000.0, 2_500.0),
        low_pass: 4_500.0,
        envelope: (0.001, 0.06, 0.07),
        length: 0.38,
        level: 13_000.0,
        ..Cue::BASE
    },
    Cue {
        hiss: (5_000.0, 900.0),
        low_pass: 1_600.0,
        envelope: (0.004, 0.3, 0.45),
        length: 2.0,
        level: 22_000.0,
        ..NOISE
    },
    Cue {
        tone: (2_100.0, 420.0),
        noise: 0.15,
        low_pass: 6_000.0,
        envelope: (0.001, 0.08, 0.07),
        length: 0.3,
        level: 9_000.0,
        ..Cue::BASE
    },
    Cue {
        hiss: (2_600.0, 2_600.0),
        low_pass: 900.0,
        envelope: (0.004, 0.12, 0.05),
        length: 0.3,
        level: 14_000.0,
        ..NOISE
    },
    Cue {
        tone: (1_046.0, 1_568.0),
        low_pass: 5_000.0,
        envelope: (0.002, 0.08, 0.03),
        length: 0.14,
        level: 8_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (784.0, 1_175.0),
        wobble: (11.0, 0.2),
        low_pass: 5_000.0,
        envelope: (0.002, 0.6, 0.08),
        length: 0.9,
        level: 8_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (1_900.0, 900.0),
        wave: Wave::Triangle,
        wobble: (18.0, 0.12),
        low_pass: 5_000.0,
        envelope: (0.01, 0.6, 0.15),
        length: 1.0,
        level: 8_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (330.0, 330.0),
        low_pass: 2_500.0,
        envelope: (0.001, 0.02, 0.012),
        length: 0.05,
        level: 8_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (494.0, 494.0),
        low_pass: 2_500.0,
        envelope: (0.001, 0.02, 0.012),
        length: 0.05,
        level: 8_000.0,
        ..Cue::BASE
    },
];

/// Lupin III: caught by the police, the dog's bark, two steps, the warp, the extra man, a kick.
static LUPIN: [Cue; 7] = [
    Cue {
        tone: (620.0, 110.0),
        wobble: (9.0, 0.2),
        low_pass: 4_000.0,
        envelope: (0.002, 0.6, 0.15),
        length: 1.0,
        level: 11_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (520.0, 300.0),
        noise: 0.45,
        hiss: (4_000.0, 2_000.0),
        low_pass: 2_500.0,
        envelope: (0.004, 0.05, 0.04),
        length: 0.2,
        level: 14_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (210.0, 170.0),
        low_pass: 1_500.0,
        envelope: (0.001, 0.02, 0.012),
        length: 0.06,
        level: 11_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (270.0, 220.0),
        low_pass: 1_500.0,
        envelope: (0.001, 0.02, 0.012),
        length: 0.06,
        level: 11_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (260.0, 1_900.0),
        wave: Wave::Triangle,
        wobble: (15.0, 0.15),
        low_pass: 6_000.0,
        envelope: (0.01, 0.5, 0.1),
        length: 0.8,
        level: 12_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (880.0, 1_760.0),
        wobble: (8.0, 0.25),
        low_pass: 5_000.0,
        envelope: (0.002, 0.7, 0.1),
        length: 1.0,
        level: 8_000.0,
        ..Cue::BASE
    },
    Cue {
        hiss: (5_000.0, 1_200.0),
        low_pass: 1_800.0,
        envelope: (0.001, 0.02, 0.04),
        length: 0.18,
        level: 18_000.0,
        ..NOISE
    },
];

/// Space Invaders' sounds, by the place of their bits: port 3 below, port 5 above.
#[derive(Clone, Copy, Debug)]
pub enum Invader {
    /// The shot.
    Shot = 1,
    /// The base's end.
    Base = 2,
    /// An invader hit.
    Hit = 3,
    /// The extra base.
    Bonus = 4,
    /// The fleet's first step.
    Step = 8,
    /// The saucer hit.
    Saucer = 12,
}

/// Space Invaders' circuits, with inputs held for a while where a board only starts them.
pub struct Invaders {
    circuits: InvadersAudio,
    /// Samples that each bit is held for.
    held: [u32; 13],
    /// The ports as the board writes them.
    ports: [u8; 2],
    done: u64,
    out: Vec<i16>,
}

impl Default for Invaders {
    fn default() -> Self {
        Self {
            circuits: InvadersAudio::new(),
            held: [0; 13],
            ports: [0x20, 0],
            done: 0,
            out: Vec::new(),
        }
    }
}

impl Invaders {
    /// Writes port 3 (0) or 5 (1).
    pub fn write(&mut self, port: usize, value: u8) {
        self.ports[port] = value;
    }

    /// Starts a sound.
    pub fn start(&mut self, what: Invader) {
        // Each circuit has its own length; the hits last as long as they are asked for.
        let seconds = match what {
            Invader::Bonus => 0.9,
            Invader::Saucer => 0.6,
            Invader::Step => 0.1,
            _ => 0.05,
        };
        self.held[what as usize] = (seconds * f64::from(DEFAULT_SAMPLE_RATE)) as u32;
    }

    fn run_to(&mut self, at: u64) {
        let until = (u128::from(at) * u128::from(DEFAULT_SAMPLE_RATE) / u128::from(CLOCK)) as u64;
        let mut last = None;
        while self.done < until {
            let mut bits = u16::from_le_bytes(self.ports);
            for (bit, left) in self.held.iter_mut().enumerate() {
                if *left > 0 {
                    *left -= 1;
                    bits |= 1 << bit;
                }
            }
            if last != Some(bits) {
                let [one, two] = bits.to_le_bytes();
                self.circuits.write_port1(one);
                self.circuits.write_port2(two);
                last = Some(bits);
            }
            self.out.push(self.circuits.next_sample());
            self.done += 1;
        }
    }
}

impl Stateful for Invaders {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.circuits, self.held, self.ports, self.done);
    }
}

/// The music of three boards: a divider, a 7492 and two resistors.
pub struct Music {
    /// The divider's data.
    pub data: u8,
    slow: bool,
    note: Note,
    ladder: Ladder,
    out: Rc,
    samples: Samples,
}

impl Music {
    /// Music from the clock `hz`, that the 7492's first stage halves.
    pub fn new(hz: f64) -> Self {
        Self {
            data: 255,
            slow: hz < 5_000.0,
            note: Note::new(hz * 8.0, 5),
            ladder: Ladder::new(TTL, &[0.0, k(47.0), k(12.0)], (0.0, 0.0), 0.0, u(0.1)),
            out: Rc::new(k(10.0), u(0.1)),
            samples: Samples::default(),
        }
    }

    /// The slower clock, which is Balloon Bomber's.
    fn slow(&self) -> bool {
        self.slow
    }

    fn run_to(&mut self, at: u64) {
        let Self { data, note, ladder, out, samples, .. } = self;
        samples.run_to(at, CLOCK, || {
            let (count, _) = note.run(*data);
            // The 7492 counts 0, 1, 2, 4, 5, 6.
            let count = if count > 2 { count + 1 } else { count };
            out.high(ladder.step(count, 0.0)) * 21_000.0
        });
    }
}

impl Stateful for Music {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.data, self.note, self.ladder, self.out, self.samples);
    }
}

/// Space Chaser's circuits.
pub struct Chaser {
    /// The two latches: the dots, the effect's speed and the explosion, then the music and the
    /// amplifier.
    ports: [u8; 2],
    volume: [f64; 3],
    chip: Sn76477,
    /// The 555 that repeats the effect: its output is low, seconds left to its edge, and whether
    /// they stand still.
    low: bool,
    left: f64,
    dots: [Square; 2],
    dot_out: [Rc; 2],
    boom_out: [Rc; 3],
    music_out: Rc,
    samples: Samples,
}

impl Chaser {
    /// The circuits at rest, with the volume controls at `volume` percent.
    pub fn new(volume: [u8; 3]) -> Self {
        let parts = Parts {
            slf: (k(120.0), u(1.0)),
            vco: (k(39.0), u(0.1)),
            noise_clock: k(47.0),
            noise_filter: (k(330.0), p(470.0)),
            one_shot: (k(220.0), u(0.1)),
            envelope: u(1.0),
            attack: k(4.7),
            decay: m(2.2),
            amplitude: k(200.0),
            feedback: k(33.0),
        };
        let line = 19_968_000.0 / 4.0 / 272.0;
        Self {
            ports: [0; 2],
            volume: volume.map(|v| f64::from(v) / 100.0),
            chip: Sn76477::new(parts, f64::from(RATE)),
            low: false,
            left: 0.0,
            dots: [Square::new(line / 8.0, 0.5), Square::new(line / 16.0, 0.5)],
            dot_out: [Rc::new(560.0, u(0.1)), Rc::new(k(7.36), u(0.1))],
            boom_out: [Rc::new(560.0, u(0.1)), Rc::new(k(7.36), u(0.1)), Rc::new(k(59.36), u(1.0))],
            music_out: Rc::new(k(520.0), u(0.01)),
            samples: Samples::default(),
        }
    }

    /// The time that the effect's 555 charges for: three resistors that the latch chooses.
    fn rest(effect: u8) -> f64 {
        let g: f64 = [k(15.0), k(39.0), k(82.0)]
            .iter()
            .enumerate()
            .filter(|(n, _)| effect >> n & 1 != 0)
            .map(|(_, r)| 1.0 / r)
            .sum();
        0.8873 * (1.0 / g + k(20.0)) * u(1.0)
    }

    fn write(&mut self, port: usize, value: u8) {
        let old = std::mem::replace(&mut self.ports[port], value);
        let effect = value >> 2 & 7;
        if port == 0 && effect != 0 && old >> 2 & 7 == 0 && self.left <= 0.0 && !self.low {
            self.left = Self::rest(effect);
        }
    }

    fn step(&mut self) -> f64 {
        let [one, two] = self.ports;
        let (effect, boom) = (one >> 2 & 7, one & 0x20 != 0);
        if self.low || effect != 0 {
            self.left -= STEP;
            if self.left <= 0.0 {
                self.low = !self.low;
                self.left = if self.low {
                    0.5 * 0.693 * 2.0 * k(20.0) * u(1.0)
                } else if effect != 0 {
                    Self::rest(effect)
                } else {
                    0.0
                };
            }
        }
        let on = self.low || boom;
        self.chip.parts.amplitude = if boom { k(50.75) } else { k(200.0) };
        let pins = Pins {
            inhibit: !on,
            hold: false,
            mixer: if boom { Pick::Noise } else { Pick::Vco },
            envelope: Envelope::OneShot,
            ..Pins::default()
        };
        let mut v = self.chip.step(&pins);
        v = self.boom_out[0].low(v);
        v = self.boom_out[1].low(v);
        // Each volume control divides with the resistors before it.
        let vr = |n: usize, r: f64| self.volume[n] * k(50.0) / (k(50.0) + r);
        let (dot_gain, boom_gain, music_gain) = (vr(2, k(17.36)), vr(1, k(9.36)), vr(0, k(470.0)));
        let boom = self.boom_out[2].high(v) * boom_gain;
        let [fast, slow] = self.dots.each_mut().map(Square::step);
        let dot = match one & 3 {
            1 => (fast - 0.5) * TTL,
            3 => (slow - 0.5) * TTL,
            _ => 0.0,
        };
        let dot = self.dot_out[0].low(dot);
        let dot = self.dot_out[1].low(dot) * dot_gain;
        let music = if two & 1 != 0 { TTL } else { 0.0 };
        let music = self.music_out.high(music) * music_gain;
        if two & 2 != 0 { (dot + boom + music) * 33_080.0 } else { 0.0 }
    }
}

impl Stateful for Chaser {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.ports, self.chip, self.low, self.left, self.dots, self.dot_out);
        state_all!(io, self.boom_out, self.music_out, self.samples);
    }
}

/// A board's sounds.
pub enum Sound {
    /// Space Invaders' circuits.
    Invaders(Box<Invaders>),
    /// The same with music.
    Musical(Box<Invaders>, Box<Music>),
    /// Lupin III: its effects, the saucer's circuit for the electric fence, and music.
    Lupin(Cues, Box<Invaders>, Box<Music>),
    /// Lunar Rescue: its effects and a one-bit output.
    Rescue(Cues, Level),
    /// Space Chaser.
    Chaser(Box<Chaser>),
    /// Polaris.
    Polaris(Box<Polaris>, Samples),
}

impl Sound {
    /// The sounds of `game`, with its volume controls.
    pub fn new(game: super::Game, volume: [u8; 3]) -> Self {
        use super::Game;
        match game {
            Game::Invaders2 => Self::Invaders(Box::default()),
            Game::Balloon => Self::Musical(Box::default(), Box::new(Music::new(3_993.6))),
            Game::Indian => Self::Musical(Box::default(), Box::new(Music::new(7_680.0))),
            Game::Lupin => {
                let music = Box::new(Music::new(7_680.0));
                Self::Lupin(Cues::new(&LUPIN, 4), Box::default(), music)
            }
            Game::Rescue => Self::Rescue(Cues::new(&LUNAR_RESCUE, 4), Level::new(16)),
            Game::Chaser => Self::Chaser(Box::new(Chaser::new(volume))),
            Game::Polaris => Self::Polaris(Box::new(Polaris::new(volume)), Samples::default()),
        }
    }

    /// Runs to the CPU's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        match self {
            Self::Invaders(i) => i.run_to(at),
            Self::Musical(i, music) => {
                i.run_to(at);
                music.run_to(at);
            }
            Self::Lupin(cues, i, music) => {
                cues.run_to(at, CLOCK);
                i.run_to(at);
                music.run_to(at);
            }
            Self::Rescue(cues, bit) => {
                cues.run_to(at, CLOCK);
                bit.run_to(at);
            }
            Self::Chaser(c) => {
                let mut samples = std::mem::take(&mut c.samples);
                samples.run_to(at, CLOCK, || c.step());
                c.samples = samples;
            }
            Self::Polaris(p, samples) => samples.run_to(at, CLOCK, || p.step()),
        }
    }

    /// The board writes port `port`, which held `old`, at the cycle `at`.
    pub fn write(&mut self, port: u8, old: u8, value: u8, at: u64) {
        self.run_to(at);
        let rose = |bit: u8| value & !old & 1 << bit != 0;
        match self {
            Self::Invaders(i) => match port {
                3 => i.write(0, value),
                5 => i.write(1, value),
                _ => {}
            },
            Self::Musical(i, music) if music.slow() => {
                use Invader::{Base, Bonus, Hit, Saucer, Shot, Step};
                // Balloon Bomber: a balloon, the shot, the base, a bomb and the extra base; then the
                // plane that bombs, new balloons, and the bombs that fall.
                let starts = match port {
                    3 => [Some(Hit), Some(Shot), Some(Base), Some(Saucer), Some(Bonus)],
                    5 => [Some(Saucer), None, Some(Step), None, Some(Hit)],
                    1 => {
                        music.data = value | 0x80;
                        return;
                    }
                    _ => return,
                };
                for (bit, what) in (0..).zip(starts) {
                    if let Some(what) = what.filter(|_| rose(bit)) {
                        i.start(what);
                    }
                }
                if port == 3 {
                    i.write(0, value & 0x20);
                }
            }
            Self::Musical(i, music) => {
                use Invader::{Base, Hit, Saucer, Shot, Step};
                // Indian Battle: the hero's end, the shot, a step and a hit; then the egg or the
                // lasso, the egg that hatches, a catch and the lasso's whirl.
                let starts = match port {
                    3 => [Some(Saucer), Some(Base), Some(Step), Some(Hit), None],
                    5 => [Some(Shot), Some(Hit), None, Some(Shot), Some(Saucer)],
                    7 => {
                        music.data = value;
                        return;
                    }
                    _ => return,
                };
                for (bit, what) in (0..).zip(starts) {
                    if let Some(what) = what.filter(|_| rose(bit)) {
                        i.start(what);
                    }
                }
                if port == 3 {
                    i.write(0, value & 0x20);
                }
            }
            Self::Lupin(cues, fence, music) => match port {
                0 => music.data = value,
                3 => {
                    if rose(0) {
                        // The two steps take turns.
                        let step = if cues.last(0) == Some(2) { 3 } else { 2 };
                        cues.start(0, step, false);
                    }
                    fence.write(0, 0x20 | value >> 1 & 1);
                    if rose(2) {
                        cues.start(1, 4, false);
                    }
                    if rose(3) {
                        cues.start(0, 0, false);
                    }
                    if rose(4) {
                        cues.start(2, 5, false);
                    }
                }
                5 => {
                    if rose(0) {
                        cues.start(0, 6, false);
                    }
                    if rose(4) {
                        cues.start(3, 1, false);
                    }
                }
                _ => {}
            },
            Self::Rescue(cues, bit) => match port {
                3 => {
                    for (n, (channel, cue)) in
                        [(0, 3), (1, 2), (0, 1), (1, 0), (2, 5)].into_iter().enumerate()
                    {
                        if rose(n as u8) {
                            cues.start(channel, cue, false);
                        }
                    }
                    cues.mute(value & 0x20 == 0);
                }
                5 => {
                    for (n, cue) in [8, 7, 4].into_iter().enumerate() {
                        if rose(n as u8) {
                            cues.start(1, cue, false);
                        }
                    }
                    bit.set(i32::from(value >> 3 & 1) * 32_767, at);
                    if rose(4) {
                        cues.start(3, 6, false);
                    }
                    if value & 0x10 == 0 && old & 0x10 != 0 {
                        cues.stop(3);
                    }
                }
                _ => {}
            },
            Self::Chaser(c) => match port {
                3 => c.write(0, value),
                5 => c.write(1, value),
                _ => {}
            },
            Self::Polaris(p, _) => match port {
                2 => p.on.music = value,
                4 => p.on.first = value,
                6 => p.on.second = value,
                _ => {}
            },
        }
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        let circuits = |i: &mut Invaders, mixer: &mut AudioMixer| {
            mixer.mix_resampled_mono(&i.out, 256);
            i.out.clear();
        };
        match self {
            Self::Invaders(i) => circuits(i, mixer),
            Self::Musical(i, music) => {
                circuits(i, mixer);
                // Indian Battle's music is a quarter as loud.
                let gain = if music.slow() { 256 } else { 64 };
                music.samples.mix(mixer, gain);
            }
            Self::Lupin(cues, i, music) => {
                cues.mix(mixer, 256);
                circuits(i, mixer);
                music.samples.mix(mixer, 256);
            }
            Self::Rescue(cues, bit) => {
                cues.mix(mixer, 192);
                bit.mix(mixer, 64);
            }
            Self::Chaser(c) => c.samples.mix(mixer, 256),
            Self::Polaris(_, samples) => samples.mix(mixer, 256),
        }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Invaders(i) => i.state(io),
            Self::Musical(i, music) => state_all!(io, i, music),
            Self::Lupin(cues, i, music) => state_all!(io, cues, i, music),
            Self::Rescue(cues, bit) => state_all!(io, cues, bit),
            Self::Chaser(c) => c.state(io),
            Self::Polaris(p, samples) => state_all!(io, p, samples),
        }
    }
}
