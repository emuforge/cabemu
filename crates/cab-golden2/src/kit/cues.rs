//! Short sounds for effects whose circuits nobody has published: a tone that glides, noise through a
//! low pass, or both, under an envelope. A board plays them on channels, as it would recordings.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

/// Samples a second.
pub const RATE: u64 = 48_000;

/// The shape of a cue's tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    /// A square wave.
    Square,
    /// A triangle wave.
    Triangle,
}

/// A sound.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    /// The tone's frequency at the start and at the end, in Hz (0 for no tone).
    pub tone: (f32, f32),
    /// The tone's shape.
    pub wave: Wave,
    /// A wobble of the tone: its rate in Hz, and how far it goes as a share of the frequency.
    pub wobble: (f32, f32),
    /// The noise's share of the sound, 0 to 1.
    pub noise: f32,
    /// How often the noise changes at the start and at the end, in Hz.
    pub hiss: (f32, f32),
    /// The low pass behind both, in Hz.
    pub low_pass: f32,
    /// Seconds to full volume, at full volume, and of the fall to a third.
    pub envelope: (f32, f32, f32),
    /// The whole length in seconds.
    pub length: f32,
    /// The peak, of 32767.
    pub level: f32,
}

impl Cue {
    /// A cue to start from: a square wave of 440 Hz for a tenth of a second.
    pub const BASE: Self = Self {
        tone: (440.0, 440.0),
        wave: Wave::Square,
        wobble: (0.0, 0.0),
        noise: 0.0,
        hiss: (8_000.0, 8_000.0),
        low_pass: 8_000.0,
        envelope: (0.002, 0.1, 0.02),
        length: 0.12,
        level: 8_000.0,
    };
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Channel {
    /// The cue's number plus one, 0 for silence.
    cue: u8,
    /// The last one, the same way.
    last: u8,
    again: bool,
    at: u32,
    phase: f32,
    hiss: f32,
    bits: u32,
    low: f32,
}

/// Cues on channels.
pub struct Cues {
    table: &'static [Cue],
    channels: Vec<Channel>,
    samples: u64,
    /// The amplifier is off.
    muted: bool,
    out: Vec<i16>,
}

/// A wave from -1 to 1 for a phase from 0 to 1.
fn triangle(phase: f32) -> f32 {
    4.0 * (phase - 0.5).abs() - 1.0
}

impl Channel {
    fn step(&mut self, c: &Cue) -> f32 {
        const STEP: f32 = 1.0 / RATE as f32;
        let t = self.at as f32 * STEP;
        if t >= c.length {
            if self.again {
                self.at = 0;
            } else {
                self.cue = 0;
                return 0.0;
            }
        }
        self.at += 1;
        let way = (t / c.length).min(1.0);
        let glide = |(a, b): (f32, f32)| a + (b - a) * way;
        let mut v = 0.0;
        if c.tone.0 > 0.0 {
            let wobble = if c.wobble.0 > 0.0 {
                1.0 + c.wobble.1 * triangle((t * c.wobble.0).fract())
            } else {
                1.0
            };
            self.phase = (self.phase + glide(c.tone) * wobble * STEP).fract();
            let wave = match c.wave {
                Wave::Square => {
                    if self.phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => triangle(self.phase),
            };
            v += wave * (1.0 - c.noise);
        }
        if c.noise > 0.0 {
            self.hiss += glide(c.hiss) * STEP;
            while self.hiss >= 1.0 {
                self.hiss -= 1.0;
                let bit = (self.bits ^ self.bits >> 3 ^ 1) & 1;
                self.bits = self.bits >> 1 | bit << 16;
            }
            v += if self.bits & 1 != 0 { c.noise } else { -c.noise };
        }
        let (attack, hold, fall) = c.envelope;
        let gain = if self.again && c.envelope.2 == 0.0 {
            1.0
        } else if t < attack {
            t / attack
        } else if t < attack + hold {
            1.0
        } else {
            // A rational fall that is close to an exponential one and the same on every host.
            let x = (t - attack - hold) / fall.max(1e-4);
            1.0 / (1.0 + x + 0.5 * x * x + x * x * x / 6.0)
        };
        let share = (c.low_pass * std::f32::consts::TAU * STEP).min(1.0);
        self.low += (v - self.low) * share;
        self.low * gain * c.level
    }
}

impl Cues {
    /// Channels that play the sounds of `table`.
    pub fn new(table: &'static [Cue], channels: usize) -> Self {
        Self {
            table,
            channels: vec![Channel::default(); channels],
            samples: 0,
            muted: false,
            out: Vec::new(),
        }
    }

    /// Starts sound `cue` on `channel`, over and over when `again`.
    pub fn start(&mut self, channel: usize, cue: usize, again: bool) {
        let c = &mut self.channels[channel];
        let cue = cue as u8 + 1;
        *c = Channel { cue, last: cue, again, low: c.low, bits: c.bits, ..Channel::default() };
    }

    /// Stops `channel`.
    pub fn stop(&mut self, channel: usize) {
        self.channels[channel].cue = 0;
    }

    /// Turns the amplifier off; the sounds go on unheard.
    pub fn mute(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// The sound that `channel` played last.
    pub fn last(&self, channel: usize) -> Option<usize> {
        usize::from(self.channels[channel].last).checked_sub(1)
    }

    /// Whether `channel` plays.
    pub fn playing(&self, channel: usize) -> bool {
        self.channels[channel].cue != 0
    }

    /// Runs to the cycle `at` of a `clock` Hz clock.
    pub fn run_to(&mut self, at: u64, clock: u64) {
        let until = (u128::from(at) * u128::from(RATE) / u128::from(clock)) as u64;
        if self.channels.iter().all(|c| c.cue == 0) {
            let n = until.saturating_sub(self.samples) as usize;
            self.out.resize(self.out.len() + n, 0);
            self.samples = self.samples.max(until);
            return;
        }
        while self.samples < until {
            self.samples += 1;
            let mut sum = 0.0;
            for c in &mut self.channels {
                if c.cue != 0 {
                    let cue = &self.table[usize::from(c.cue) - 1];
                    sum += c.step(cue);
                }
            }
            let sum = if self.muted { 0.0 } else { sum };
            self.out.push(sum.clamp(-32_768.0, 32_767.0) as i16);
        }
    }

    /// Adds the samples since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: i32) {
        mixer.mix_resampled_mono(&self.out, gain);
        self.out.clear();
    }
}

impl Stateful for Channel {
    fn state(&mut self, io: &mut StateIo) {
        crate::state_all!(
            io, self.cue, self.last, self.again, self.at, self.phase, self.hiss, self.bits
        );
        self.low.state(io);
        if io.loading() && !(self.phase.is_finite() && self.hiss.is_finite()) {
            (self.phase, self.hiss) = (0.0, 0.0);
        }
    }
}

impl Stateful for Cues {
    fn state(&mut self, io: &mut StateIo) {
        for c in &mut self.channels {
            c.state(io);
            if usize::from(c.cue) > self.table.len() {
                io.fail("a sound that the board does not have");
            }
        }
        self.samples.state(io);
        self.muted.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cue_ends_by_itself_and_a_repeated_one_does_not() {
        static TABLE: [Cue; 1] = [Cue::BASE];
        let mut c = Cues::new(&TABLE, 2);
        c.start(0, 0, false);
        c.start(1, 0, true);
        c.run_to(1, 4);
        assert!(!c.playing(0) && c.playing(1));
        assert!(c.out.iter().any(|&s| s > 4_000));
        c.stop(1);
        assert!(!c.playing(1));
    }
}
