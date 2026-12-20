//! The sound boards of Nintendo's 8080 games: an 8035 with a one-bit output beside an SN76477 that
//! one-shots switch, and on HeliFire an 8035 with a DAC whose volume a capacitor holds.
//!
//! Port of MAME 0.289's `src/mame/nintendo/n8080_a.cpp` by Pierpaolo Prazzoli (BSD-3-Clause).

use cab_sched::AudioMixer;
use forge_mcs48::{Bus, Cpu, Model};
use forge_sn76477::{Envelope, Mixer as Pick, Parts, Pins, REST, Sn76477};
use forge_state::{StateIo, Stateful};

use super::Game;
use crate::kit::chips::Level;
use crate::kit::discrete::{RATE, STEP, Samples, k, m, u};
use crate::state_all;

/// The 8035's machine cycles a second: 6 MHz over 15, or 5 MHz on HeliFire.
const CLOCK: u64 = 400_000;
const CLOCK_HELIFIRE: u64 = 1_000_000;
/// HeliFire's clock is a third of a MHz: cycles are counted in thirds.
const THIRDS: u64 = 3;

/// What is on the 8035's bus.
struct Side {
    game: Game,
    rom: Box<[u8; 0x400]>,
    /// The 13 lines from the game board, as MAME counts them.
    lines: u16,
    int: bool,
    dac: Level,
    /// HeliFire: the DAC's data, whether its volume rises, and the volume.
    data: u8,
    rises: bool,
    volume: f64,
    at: u64,
}

impl Side {
    fn line(&self, n: u32) -> bool {
        self.lines >> n & 1 != 0
    }

    fn lines(&self, of: [u32; 8]) -> u8 {
        of.into_iter().fold(0, |v, n| v << 1 | u8::from(self.line(n)))
    }

    /// HeliFire's volume follows a capacitor, a step a millisecond as the DAC is heard.
    fn volume_to(&mut self, at: u64) {
        const STEP: u64 = 333;
        while self.at + STEP <= at {
            self.at += STEP;
            let t = STEP as f64 / (CLOCK_HELIFIRE as f64 / THIRDS as f64);
            if self.rises {
                self.volume += (1.0 - self.volume) * (t / 0.005).min(1.0);
            } else {
                self.volume -= self.volume * (t / 0.16);
            }
            let level = (f64::from(self.data) - 128.0) * 256.0 * self.volume;
            self.dac.set(level as i32, self.at);
        }
    }
}

impl Bus for Side {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address & 0x3FF)]
    }

    fn read_external(&mut self, _address: u8, _at: u64) -> u8 {
        0xF0 | self.lines([0, 0, 0, 0, 1, 9, 8, 7]) & 15
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match (self.game, port) {
            (Game::HeliFire, 2) => latch & if self.line(12) { 0x10 } else { 0 },
            (Game::HeliFire, _) => latch,
            (_, 1) => latch & self.lines([1, 2, 3, 5, 8, 9, 10, 11]),
            _ => latch,
        }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        match (self.game, port) {
            (Game::HeliFire, 1) => {
                self.volume_to(at);
                self.data = value;
                let level = (f64::from(value) - 128.0) * 256.0 * self.volume;
                self.dac.set(level as i32, at);
            }
            (Game::HeliFire, _) => {
                self.volume_to(at);
                self.rises = value & 0x80 != 0;
            }
            (_, 2) => self.dac.set(i32::from(value >> 7) * 32_767, at),
            _ => {}
        }
    }

    fn t0(&mut self, _at: u64) -> bool {
        self.line(if self.game == Game::HeliFire { 3 } else { 7 })
    }

    fn t1(&mut self, _at: u64) -> bool {
        self.line(if self.game == Game::HeliFire { 4 } else { 12 })
    }

    fn int(&mut self, _at: u64) -> bool {
        self.int
    }
}

/// The SN76477 and the one-shots that switch it.
struct Effects {
    chip: Sn76477,
    /// Seconds that each one-shot still lasts, and since the third one started.
    left: [f64; 3],
    since: f64,
    /// The chip's one-shot starts with the next sample.
    starts: bool,
    samples: Samples,
}

impl Effects {
    fn new(game: Game) -> Self {
        let sheriff = game == Game::Sheriff;
        let nano = 1e-9;
        let parts = Parts {
            slf: (if sheriff { m(1.5) } else { m(1.0) }, 47.0 * nano),
            vco: (m(1.5), nano),
            noise_clock: k(36.0),
            noise_filter: (if sheriff { k(100.0) } else { k(150.0) }, nano),
            one_shot: (if sheriff { k(560.0) } else { k(820.0) }, 47.0 * nano),
            envelope: u(1.0),
            attack: k(20.0),
            decay: if sheriff { k(620.0) } else { m(1.0) },
            amplitude: k(150.0),
            feedback: k(47.0),
        };
        let chip = Sn76477::new(parts, f64::from(RATE));
        Self { chip, left: [0.0; 3], since: 0.0, starts: false, samples: Samples::default() }
    }

    /// Starts one-shot `n` for `seconds`. When no other one was on, the chip's own starts again.
    fn fire(&mut self, n: usize, seconds: f64) {
        self.starts |= self.left == [0.0; 3];
        self.left[n] = seconds;
    }

    /// Lines 3, 4 and 6 fell.
    fn start(&mut self, game: Game, [three, four, six]: [bool; 3]) {
        // 0.55 R C of each one-shot.
        if game == Game::Sheriff {
            if six {
                self.left[1] = 0.0;
                self.fire(0, 0.55 * k(33.0) * u(33.0));
            }
            if four {
                self.fire(1, 0.55 * k(33.0) * u(33.0));
            }
            return;
        }
        if three {
            self.left[1] = 0.0;
        }
        if three || six {
            self.left[2] = 0.0;
        }
        if three {
            self.fire(0, 0.55 * k(36.0) * u(100.0));
        }
        if six {
            self.fire(1, 0.55 * k(22.0) * u(33.0));
        }
        if four {
            self.fire(2, 0.55 * k(22.0) * u(33.0));
            self.since = 0.0;
        }
    }

    fn step(&mut self, game: Game) -> f64 {
        let on = self.left.map(|l| l > 0.0);
        self.left = self.left.map(|l| (l - STEP).max(0.0));
        self.since += STEP;
        let pins = if game == Game::Sheriff {
            Pins {
                inhibit: !on[0] && !on[1],
                vco_by_slf: on[0],
                vco_voltage: if on[1] { 5.0 } else { 0.0 },
                mixer: if on[0] { Pick::Vco } else { Pick::Noise },
                envelope: Envelope::OneShot,
                ..Pins::default()
            }
        } else {
            let with = |r: f64, by: f64| r * by / (r + by);
            self.chip.parts.decay = if on[0] { m(1.0) } else { with(m(1.0), k(150.0)) };
            self.chip.parts.vco.0 = if on[1] { m(1.5) } else { with(m(1.5), k(620.0)) };
            let voltage = if on[2] { 5.0 * (1.0 - (-self.since / 0.22).exp()) } else { 0.0 };
            Pins {
                inhibit: !on.contains(&true),
                vco_by_slf: on[1],
                vco_voltage: voltage,
                mixer: if on[0] { Pick::Noise } else { Pick::Vco },
                envelope: Envelope::OneShot,
                ..Pins::default()
            }
        };
        if std::mem::take(&mut self.starts) {
            self.chip.step(&Pins { inhibit: true, ..pins });
        }
        (self.chip.step(&pins) - REST) * 13_107.0
    }
}

/// The board.
pub struct Sound {
    cpu: Cpu,
    side: Side,
    effects: Option<Box<Effects>>,
}

impl Sound {
    /// The board of `game` with its program.
    pub fn new(game: Game, rom: Box<[u8; 0x400]>) -> Self {
        let mut s = Self {
            cpu: Cpu::new(Model::I8048),
            side: Side {
                game,
                rom,
                lines: 0,
                int: false,
                dac: Level::new(4),
                data: 128,
                rises: false,
                volume: 1.0,
                at: 0,
            },
            effects: (game != Game::HeliFire).then(|| Box::new(Effects::new(game))),
        };
        s.write(0, 0);
        s.write(1, 0);
        s
    }

    /// The 8035's cycle at the cycle `at` of the game board's clock.
    fn cycle(&self, at: u64) -> u64 {
        let of = |clock: u64| u128::from(at) * u128::from(clock) / u128::from(super::CLOCK);
        if self.side.game == Game::HeliFire {
            (of(CLOCK_HELIFIRE) / u128::from(THIRDS)) as u64
        } else {
            of(CLOCK) as u64
        }
    }

    /// Runs to the cycle `at` of the game board's clock.
    pub fn run_to(&mut self, at: u64) {
        let until = self.cycle(at);
        self.cpu.run(&mut self.side, until);
        if self.side.game == Game::HeliFire {
            self.side.volume_to(until);
        }
        self.side.dac.run_to(until);
        if let Some(e) = &mut self.effects {
            let game = self.side.game;
            let mut samples = std::mem::take(&mut e.samples);
            samples.run_to(at, super::CLOCK, || e.step(game));
            e.samples = samples;
        }
    }

    /// The game board writes latch 0 or 1; the lines are the inverted bits.
    pub fn write(&mut self, latch: usize, value: u8) {
        let places: [[u32; 6]; 2] = [[7, 5, 6, 3, 4, 1], [8, 9, 10, 11, 2, 12]];
        let before = self.side.lines;
        for (bit, line) in places[latch].into_iter().enumerate() {
            let on = u16::from(!value >> bit & 1);
            self.side.lines = self.side.lines & !(1 << line) | on << line;
        }
        let low = |n: u32| !self.side.line(n);
        self.side.int = match self.side.game {
            Game::HeliFire => low(6),
            _ => low(2) || low(3) || low(5),
        };
        let fell = before & !self.side.lines;
        if let Some(e) = &mut self.effects {
            e.start(self.side.game, [3, 4, 6].map(|n: u32| fell >> n & 1 != 0));
        }
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        self.side.dac.mix(mixer, 38);
        if let Some(e) = &mut self.effects {
            e.samples.mix(mixer, 90);
        }
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.cpu.reset();
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let s = &mut self.side;
        state_all!(io, self.cpu, s.lines, s.int, s.dac, s.data, s.rises, s.volume, s.at);
        if let Some(e) = &mut self.effects {
            state_all!(io, e.chip, e.left, e.since, e.starts, e.samples);
        }
    }
}
