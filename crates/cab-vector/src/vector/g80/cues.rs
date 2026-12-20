//! Sounds of the raster boards' discrete circuits that no schematic at hand shows: each is a guess from
//! its name on the board, a tone or noise that slides and fades.

use forge_state::{StateIo, Stateful};

const RATE: f64 = 48_000.0;

/// A sound.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    /// The share of noise in it; the rest is a square wave.
    pub noise: f64,
    /// The wave's pitch at first and at the end, or how high the noise reaches, in Hz.
    pub pitch: (f64, f64),
    /// How often it wavers a second, and by what share of its pitch.
    pub waver: (f64, f64),
    /// How often it is cut up a second.
    pub chop: f64,
    /// How long it lasts in seconds; 0 for as long as its line is low.
    pub length: f64,
    /// Its greatest level, of full scale.
    pub level: f64,
}

/// What [`Cue`]s have in common.
pub const CUE: Cue = Cue {
    noise: 0.0,
    pitch: (440.0, 440.0),
    waver: (0.0, 0.0),
    chop: 0.0,
    length: 0.5,
    level: 0.12,
};

#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    on: bool,
    time: f64,
    phase: f64,
    low: f64,
}

/// The sounds of a board, each on its line.
pub struct Cues {
    cues: &'static [(u8, Cue)],
    voices: Vec<Voice>,
    lines: u16,
    noise: u32,
    at: u64,
    clock: u64,
    out: Vec<i16>,
}

impl Cues {
    /// `cues` with the number of each one's line, beside a processor at `clock`.
    pub fn new(cues: &'static [(u8, Cue)], clock: u64) -> Self {
        Self {
            cues,
            voices: vec![Voice::default(); cues.len()],
            lines: 0xFFFF,
            noise: 1,
            at: 0,
            clock,
            out: Vec::new(),
        }
    }

    /// Power on again.
    pub fn reset(&mut self) {
        self.voices.fill(Voice::default());
        (self.lines, self.noise, self.at) = (0xFFFF, 1, 0);
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.out.clear();
    }

    /// Sets the eight lines of `port` at the processor's cycle `at`: one that falls starts its sound.
    pub fn write(&mut self, port: usize, value: u8, at: u64) {
        self.run_to(at);
        let shift = port * 8;
        let lines = self.lines & !(0xFF << shift) | u16::from(value) << shift;
        let fell = self.lines & !lines;
        self.lines = lines;
        for ((line, cue), v) in self.cues.iter().zip(&mut self.voices) {
            if fell >> line & 1 != 0 {
                *v = Voice { on: true, ..Voice::default() };
            } else if cue.length == 0.0 && lines >> line & 1 != 0 {
                v.on = false;
            }
        }
    }

    /// Runs up to the processor's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        let due = (u128::from(at) * 48_000 / u128::from(self.clock)) as u64;
        while self.at < due {
            self.at += 1;
            self.noise ^= self.noise << 13;
            self.noise ^= self.noise >> 17;
            self.noise ^= self.noise << 5;
            let hiss = f64::from(self.noise >> 16) / 32_768.0 - 1.0;
            let mut sum = 0.0;
            for ((_, cue), v) in self.cues.iter().zip(&mut self.voices) {
                if v.on {
                    sum += v.step(cue, hiss);
                }
            }
            self.out.push((sum * 32_767.0) as i16);
        }
    }

    /// The frame's samples so far.
    pub fn samples(&self) -> &[i16] {
        &self.out
    }
}

impl Voice {
    fn step(&mut self, cue: &Cue, hiss: f64) -> f64 {
        self.time += 1.0 / RATE;
        let part = if cue.length == 0.0 { 0.0 } else { self.time / cue.length };
        if part >= 1.0 {
            self.on = false;
            return 0.0;
        }
        let wave = |often: f64| {
            let turn = (self.time * often).fract();
            // A triangle, so that it is the same on every host.
            1.0 - 4.0 * (turn - 0.5).abs()
        };
        let pitch = cue.pitch.0 + (cue.pitch.1 - cue.pitch.0) * part;
        let pitch = pitch * (1.0 + cue.waver.1 * wave(cue.waver.0));
        self.phase = (self.phase + pitch / RATE).fract();
        let square = if self.phase < 0.5 { 1.0 } else { -1.0 };
        self.low += (hiss - self.low) * (pitch / RATE * std::f64::consts::TAU).min(1.0);
        // What a filter takes from the noise, its gain gives back.
        let rush = self.low * (RATE / (pitch * 8.0)).sqrt().clamp(1.0, 6.0);
        let open = if cue.chop > 0.0 && wave(cue.chop) < 0.0 { 0.2 } else { 1.0 };
        let fade = (1.0 - part) * (1.0 - part) * (self.time * 400.0).min(1.0);
        (rush * cue.noise + square * (1.0 - cue.noise)) * open * fade * cue.level
    }
}

impl Stateful for Cues {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SGCU", 1, |io, _| {
            for v in &mut self.voices {
                v.on.state(io);
                v.time.state(io);
                v.phase.state(io);
                v.low.state(io);
            }
            self.lines.state(io);
            self.noise.state(io);
            self.at.state(io);
        });
    }
}

/// The lines of 005's sound board.
pub static SEGA_005: &[(u8, Cue)] = &[
    // A large and a small explosion.
    (0, Cue { noise: 1.0, pitch: (700.0, 150.0), length: 1.4, level: 0.2, ..CUE }),
    (1, Cue { noise: 1.0, pitch: (1_500.0, 400.0), length: 0.6, level: 0.16, ..CUE }),
    // A bomb that drops, a pistol and a missile.
    (2, Cue { pitch: (1_400.0, 300.0), length: 0.9, level: 0.06, ..CUE }),
    (3, Cue { noise: 1.0, pitch: (5_000.0, 1_000.0), length: 0.18, level: 0.16, ..CUE }),
    (4, Cue { noise: 0.8, pitch: (900.0, 2_500.0), length: 0.8, level: 0.12, ..CUE }),
    // A helicopter and a whistle, while their lines are low.
    (5, Cue { noise: 1.0, pitch: (350.0, 350.0), chop: 11.0, length: 0.0, level: 0.14, ..CUE }),
    (6, Cue { pitch: (2_300.0, 2_300.0), waver: (28.0, 0.06), length: 0.0, level: 0.04, ..CUE }),
];

/// The lines of Space Odyssey's, the second port's from 8.
pub static ODYSSEY: &[(u8, Cue)] = &[
    // The sound behind the game.
    (0, Cue { pitch: (62.0, 62.0), waver: (1.5, 0.12), length: 0.0, level: 0.05, ..CUE }),
    // A short explosion, the engine, a battle star, a bomb, and a long explosion.
    (2, Cue { noise: 1.0, pitch: (1_800.0, 400.0), length: 0.5, level: 0.16, ..CUE }),
    (4, Cue { noise: 0.9, pitch: (400.0, 1_600.0), length: 0.9, level: 0.1, ..CUE }),
    (5, Cue { noise: 0.5, pitch: (500.0, 250.0), waver: (16.0, 0.3), length: 1.0, ..CUE }),
    (6, Cue { pitch: (1_000.0, 160.0), length: 0.6, level: 0.06, ..CUE }),
    (7, Cue { noise: 1.0, pitch: (800.0, 120.0), length: 1.6, level: 0.2, ..CUE }),
    // A shot, a bonus, the warp, a saucer that comes, and the black hole.
    (8, Cue { pitch: (2_200.0, 400.0), length: 0.22, level: 0.07, ..CUE }),
    (9, Cue { pitch: (880.0, 1_760.0), chop: 12.0, length: 0.6, level: 0.06, ..CUE }),
    (11, Cue { pitch: (180.0, 1_700.0), waver: (9.0, 0.2), length: 1.8, level: 0.07, ..CUE }),
    (14, Cue { pitch: (420.0, 900.0), waver: (14.0, 0.25), length: 0.8, level: 0.06, ..CUE }),
    (15, Cue { pitch: (700.0, 70.0), waver: (6.0, 0.3), length: 1.8, level: 0.08, ..CUE }),
];

/// The two of Monster Bash's: a shot and a dive.
pub static MONSTER: &[(u8, Cue)] = &[
    (0, Cue { pitch: (1_800.0, 250.0), waver: (40.0, 0.2), length: 0.35, level: 0.06, ..CUE }),
    (1, Cue { pitch: (900.0, 150.0), length: 0.7, level: 0.06, ..CUE }),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_starts_as_its_line_falls_and_ends_by_itself_or_with_its_line() {
        let mut c = Cues::new(SEGA_005, 48_000);
        let loud = |c: &mut Cues, until: u64| {
            c.begin_frame();
            c.run_to(until);
            c.samples().iter().any(|s| s.unsigned_abs() > 100)
        };
        assert!(!loud(&mut c, 4_800));
        c.write(0, !8, 4_800);
        assert!(loud(&mut c, 9_600));
        assert!(!loud(&mut c, 48_000) || !loud(&mut c, 52_800));
        c.write(0, !32, 52_800);
        assert!(loud(&mut c, 100_000) && loud(&mut c, 148_000));
        c.write(0, 0xFF, 148_000);
        assert!(!loud(&mut c, 160_000));
    }
}
