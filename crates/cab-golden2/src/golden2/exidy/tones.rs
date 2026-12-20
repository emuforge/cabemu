//! The sound half of Exidy's first boards: a one-bit output, a tone generator and the analog
//! effects of Targ, Spectar and Side Trak.
//!
//! Port of the sound part of MAME 0.289's `src/mame/exidy/exidy.cpp` by Aaron Giles (BSD-3-Clause),
//! which has recordings for the effects. No circuit of them is published, so they are
//! approximations here.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use super::CLOCK;
use crate::kit::cues::{Cue, Cues};
use crate::state_all;

/// One of the tone generator's 32 steps. The wave is as MAME has it from a recording.
const WAVE: [i16; 32] = [
    0x0F0F, 0x0F0F, 0x0F0F, 0x0606, 0x0606, 0x0909, 0x0909, 0x0606, 0x0606, 0x0909, 0x0606, 0x0D0D,
    0x0F0F, 0x0F0F, 0x0D0D, 0x0000, -0x191A, -0x2122, -0x1E1F, -0x191A, -0x1314, -0x191A, -0x1819,
    -0x1819, -0x1819, -0x1314, -0x1314, -0x1314, -0x1819, -0x1E1F, -0x1E1F, -0x1819,
];

/// The crash, the shot, the short crash and the enemy's slow and fast hum.
static EFFECTS: [Cue; 5] = [
    Cue {
        tone: (0.0, 0.0),
        noise: 1.0,
        hiss: (6_000.0, 1_500.0),
        low_pass: 1_800.0,
        envelope: (0.004, 0.15, 0.45),
        length: 1.8,
        level: 22_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (1_900.0, 260.0),
        noise: 0.25,
        hiss: (9_000.0, 3_000.0),
        envelope: (0.002, 0.05, 0.09),
        length: 0.32,
        level: 12_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (0.0, 0.0),
        noise: 1.0,
        hiss: (8_000.0, 2_500.0),
        low_pass: 2_500.0,
        envelope: (0.003, 0.05, 0.16),
        length: 0.6,
        level: 18_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (95.0, 95.0),
        wobble: (3.0, 0.22),
        low_pass: 900.0,
        envelope: (0.0, 0.0, 0.0),
        length: 1.0,
        level: 6_000.0,
        ..Cue::BASE
    },
    Cue {
        tone: (150.0, 150.0),
        wobble: (6.0, 0.22),
        low_pass: 900.0,
        envelope: (0.0, 0.0, 0.0),
        length: 1.0,
        level: 6_000.0,
        ..Cue::BASE
    },
];

/// CPU cycles averaged into a sample of the two tones.
const BIN: u64 = 8;

/// The board's sounds.
pub struct Tones {
    /// The tone generator's steps a second with the smallest divider.
    fastest: u64,
    /// Targ's melodies, a divider for each note.
    notes: Option<Vec<u8>>,
    note: u8,
    last: [u8; 2],
    divider: u8,
    on: bool,
    /// The tone generator's place in its wave, and cycles in eighths of a MHz-step left to it.
    step: u8,
    part: u64,
    level: bool,
    at: u64,
    sum: i32,
    summed: u32,
    out: Vec<i16>,
    cues: Cues,
}

impl Tones {
    /// The sounds of `game`.
    pub fn new(game: &str, notes: Option<&[u8]>) -> Self {
        Self {
            fastest: if game == "targ" { 125_000 } else { 525_000 },
            notes: notes.map(<[u8]>::to_vec),
            note: 0,
            last: [0; 2],
            divider: 0,
            on: false,
            step: 0,
            part: 0,
            level: false,
            at: 0,
            sum: 0,
            summed: 0,
            out: Vec::new(),
            cues: Cues::new(&EFFECTS, 3),
        }
    }

    /// Runs to the CPU's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        self.cues.run_to(at, CLOCK);
        let sounds = self.on && !matches!(self.divider, 0 | 0xFF);
        let steps = self.fastest;
        let whole = CLOCK * u64::from(0xFF - self.divider).max(1);
        while self.at < at {
            let n = (at - self.at).min(BIN - u64::from(self.summed));
            let mut level = if self.level { 16_220 } else { 0 };
            if sounds {
                self.part += n * steps;
                let passed = self.part / whole;
                self.part %= whole;
                self.step = (u64::from(self.step) + passed) as u8 & 31;
                level += i32::from(WAVE[usize::from(self.step)]) / 4;
            }
            self.sum += level * n as i32;
            self.summed += n as u32;
            self.at += n;
            if u64::from(self.summed) == BIN {
                self.out.push((self.sum / BIN as i32) as i16);
                (self.sum, self.summed) = (0, 0);
            }
        }
    }

    /// Writes one of the two latches.
    pub fn write(&mut self, reg: u16, value: u8) {
        match reg {
            0 => self.effects(value),
            1 => match &self.notes {
                // Each rising edge of bit 0 takes the next note of the melody that bit 1 chooses.
                Some(notes) => {
                    if value & 1 != 0 && self.last[1] & 1 == 0 {
                        self.note = (self.note + 1) & 15;
                        let at = usize::from((value & 2) << 3 | self.note);
                        self.divider = notes.get(at).copied().unwrap_or(0);
                    }
                    self.last[1] = value;
                }
                None => self.divider = value,
            },
            _ => {}
        }
    }

    fn effects(&mut self, value: u8) {
        let rose = value & !self.last[0];
        let fell = !value & self.last[0];
        self.level = value & 1 != 0;
        if fell & 2 != 0 && !self.cues.playing(0) || rose & 2 != 0 {
            self.cues.start(0, 1, false);
        }
        if rose & 0x20 != 0 {
            self.cues.start(1, if value & 0x40 != 0 { 0 } else { 2 }, false);
        }
        if value & 0x10 != 0 {
            self.cues.stop(2);
        } else if (rose | fell) & 8 != 0 {
            self.cues.start(2, if value & 8 != 0 { 3 } else { 4 }, true);
        }
        if fell & 0x80 != 0 {
            self.on = false;
            self.note = 0;
        }
        if rose & 0x80 != 0 {
            self.on = true;
        }
        self.last[0] = value;
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        mixer.mix_resampled_mono(&self.out, 256);
        self.out.clear();
        self.cues.mix(mixer, 64);
    }
}

impl Stateful for Tones {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.note, self.last, self.divider, self.on, self.step, self.part);
        state_all!(io, self.level, self.at, self.sum, self.summed, self.cues);
        if io.loading() {
            self.note &= 15;
            self.step &= 31;
            self.summed %= BIN as u32;
        }
    }
}
