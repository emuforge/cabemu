//! The sound of SNK's 6502 boards: music that counters play from ROMs, SN76477s, and a filtered
//! noise for explosions. From `snk/snk6502_a.cpp` (MAME 0.289, BSD-3-Clause, Nicola Salmoria and
//! Dan Boris; the bomb's circuit by Derrick Renaud).
//!
//! What MAME plays as recordings is made here by the chips whose parts it lists. Vanguard's
//! explosion and Satan of Saturn's, whose own circuits are not documented, use Fantasy's: the
//! noise chip before it has the same parts on the three boards. Sasuke's and Satan of Saturn's
//! shots are left out: nothing says what makes them. Vanguard and Fantasy speak with an HD38880.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_hd38880::{Hd38880, RATE as SPEECH_RATE};
use forge_state::{StateIo, Stateful};

use super::shared::sn76477::{Parts, RATE, Sn76477};

/// Whose audio board it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Sasuke vs. Commander's.
    Sasuke,
    /// Satan of Saturn's.
    Satan,
    /// Vanguard's.
    Vanguard,
    /// Fantasy's, Nibbler's and Pioneer Balloon's.
    Fantasy,
}

const FRACTION: i32 = 1 << 16;

/// A music channel: an address counter in the ROM, whose bytes divide the pitch clock, and a
/// 4-bit counter whose outputs the selected resistors add up.
#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    mute: bool,
    offset: u16,
    base: u16,
    mask: u16,
    step: i32,
    at: i32,
    form: [i16; 16],
}

forge_state::state_struct!(Voice { mute, offset, base, mask, step, at, form });

/// The three channels and their clocks.
struct Music {
    rom: Vec<u8>,
    voices: [Voice; 3],
    /// The pitch clock over the sample rate.
    pitch: i32,
    /// Samples between two notes, in 1 / 65536, and those gone by.
    tempo: i64,
    beat: i64,
    stop_at_end: bool,
}

forge_state::state_struct!(Music { voices, beat, stop_at_end } skip { rom, pitch, tempo });

impl Music {
    fn new(rom: Vec<u8>, pitch_hz: u32, note: f64) -> Self {
        let voices = std::array::from_fn(|i| Voice {
            mute: true,
            base: i as u16 * 0x800,
            mask: 0xFF,
            form: waveform(i, 1),
            ..Voice::default()
        });
        Self {
            rom,
            voices,
            pitch: (f64::from(pitch_hz * 8) / RATE as f64 * f64::from(FRACTION)) as i32,
            tempo: (note * RATE as f64 * f64::from(FRACTION)) as i64,
            beat: 0,
            stop_at_end: false,
        }
    }

    /// Sets the pitch that the byte at each playing channel's counter gives.
    fn read_notes(&mut self) {
        for v in self.voices.iter_mut().filter(|v| !v.mute) {
            let at = usize::from(v.base + v.offset);
            let note = self.rom.get(at).copied().unwrap_or(0xFF);
            v.step = if note == 0xFF { 0 } else { self.pitch / (256 - i32::from(note)) };
        }
    }

    fn play(&mut self, channel: usize, on: bool) {
        let v = &mut self.voices[channel];
        if v.mute || !on {
            v.offset = 0;
        }
        v.mute = !on;
    }

    fn tune(&mut self, channel: usize, base: u16) {
        self.voices[channel].base = base;
    }

    fn sample(&mut self) -> i32 {
        let mut sum = 0;
        for v in self.voices.iter_mut().filter(|v| !v.mute && v.step != 0) {
            let next = v.at.wrapping_add(v.step);
            let level = |at: i32| i32::from(v.form[(at >> 16 & 15) as usize]);
            let part = next & (FRACTION - 1);
            sum += (level(v.at) * (FRACTION - part) + level(next) * part) >> 16;
            v.at = next;
        }
        self.beat += i64::from(FRACTION);
        if self.beat >= self.tempo {
            self.beat -= self.tempo;
            for v in &mut self.voices {
                v.offset = (v.offset + 1) & v.mask;
            }
            self.read_notes();
            if self.voices[0].offset == 0 && self.stop_at_end {
                self.voices[0].mute = true;
            }
        }
        sum
    }
}

/// The wave of Vanguard's and Fantasy's counters with the resistors that `mask` selects.
fn waveform(channel: usize, mask: u8) -> [i16; 16] {
    let on = |b: u8| mask >> b & 1 != 0;
    let b3 = if on(0) || on(1) {
        8
    } else if on(2) {
        4
    } else if on(3) {
        2
    } else {
        0
    };
    let b2 = if on(2) {
        8
    } else if on(1) || on(3) {
        4
    } else {
        0
    };
    let b1 = if on(3) {
        8
    } else if on(2) {
        4
    } else if on(1) {
        2
    } else {
        0
    };
    let mut bits = [b1 >> 1, b1, b2, b3];
    if bits.iter().sum::<i16>() < 16 {
        bits = bits.map(|b| b << 1);
    }
    let base = (bits.iter().sum::<i16>() + 1) / 2;
    std::array::from_fn(|i| {
        let v = if channel == 2 {
            // Fantasy's third channel is a square.
            if i & 8 != 0 { 7 } else { -8 }
        } else {
            sum_of(bits, i) - base
        };
        v * (65_535 / 160) as i16
    })
}

/// The wave of Sasuke's and Satan of Saturn's counters, whose outputs weigh the same.
fn even_waveform(on: [bool; 4]) -> [i16; 16] {
    let bits = on.map(i16::from);
    let base = (bits.iter().sum::<i16>() + 1) / 2;
    std::array::from_fn(|i| (sum_of(bits, i) - base) * (65_535 / 16) as i16)
}

fn sum_of(bits: [i16; 4], count: usize) -> i16 {
    bits.iter().enumerate().filter(|&(b, _)| count >> b & 1 != 0).map(|(_, v)| v).sum()
}

/// Fantasy's explosion: noise whose level a capacitor lets go, through a band-pass filter and
/// three low-pass stages.
#[derive(Clone, Debug)]
struct Bomb {
    on: bool,
    level: f64,
    x: [f64; 2],
    y: [f64; 2],
    stages: [f64; 3],
    a: [f64; 2],
    b: f64,
    share: f64,
    rates: [f64; 5],
}

forge_state::state_struct!(Bomb { on, level, x, y, stages } skip { a, b, share, rates });

impl Bomb {
    fn new() -> Self {
        let hz = RATE as f64;
        let charge = |r: f64, c: f64| 1.0 - (-1.0 / (r * c * hz)).exp();
        let (r1, r3, rf, c): (f64, f64, f64, f64) = (10.5e3, 33e3, 470e3, 0.01e-6);
        let r = 1.0 / (1.0 / r1 + 1.0 / r3);
        let fc = 1.0 / (std::f64::consts::TAU * (r * rf * c * c).sqrt());
        let damping = 2.0 * c / (rf / r * c * c).sqrt();
        let gain = -rf / r / 2.0;
        let wc = hz * 2.0 * (std::f64::consts::PI * fc / hz).tan();
        let two = 2.0 * hz;
        let den = two * two + damping * wc * two + wc * wc;
        Self {
            on: false,
            level: 0.0,
            x: [0.0; 2],
            y: [0.0; 2],
            stages: [0.0; 3],
            a: [
                2.0 * (wc * wc - two * two) / den,
                (two * two - damping * wc * two + wc * wc) / den,
            ],
            b: damping * wc * two / den * gain,
            share: r / r1,
            rates: [
                charge(43e3, 1e-6),
                charge(1e3, 1e-6),
                charge(22e3, 0.01e-6),
                charge(44e3, 2200e-12),
                charge(66e3, 0.001e-6),
            ],
        }
    }

    /// The next sample for the noise bit `noise`; 1.0 is 12 V.
    fn sample(&mut self, noise: bool) -> f64 {
        let (to, rate) = if self.on { (2.9, self.rates[1]) } else { (0.0, self.rates[0]) };
        self.level += (to - self.level) * rate;
        let v = if noise { self.level * self.share } else { 0.0 };
        let out = -self.a[0] * self.y[0] - self.a[1] * self.y[1] + self.b * (v - self.x[1]);
        self.x = [v, self.x[0]];
        let out = out.clamp(-12.0, 10.5);
        self.y = [out, self.y[0]];
        let mut v = out;
        for (s, rate) in self.stages.iter_mut().zip(&self.rates[2..]) {
            *s += (v - *s) * rate;
            v = *s;
        }
        v / 12.0
    }
}

/// The SN76477 that only makes noise, on Vanguard and Fantasy.
const NOISE: Parts = Parts {
    noise_clock_res: 470e3,
    noise_filter_res: 1.5e6,
    noise_filter_cap: 220e-12,
    amplitude_res: 470e3,
    feedback_res: 4.7e3,
    mixer: 2,
    envelope: 2,
    decay_res: 0.0,
    attack_decay_cap: 0.0,
    attack_res: 0.0,
    vco_voltage: 0.0,
    vco_cap: 0.0,
    vco_res: 0.0,
    pitch_voltage: 0.0,
    slf_res: 0.0,
    slf_cap: 0.0,
    one_shot_cap: 0.0,
    one_shot_res: 0.0,
    vco_mode: false,
};

/// Vanguard's first shot, which is also the noise of its explosion.
const SHOT_A: Parts = Parts { amplitude_res: 47e3, ..NOISE };

/// Vanguard's second shot: the same chip with parts for a bright noise.
const SHOT_B: Parts = Parts {
    noise_clock_res: 10e3,
    noise_filter_res: 30e3,
    noise_filter_cap: 0.0,
    amplitude_res: 47e3,
    ..NOISE
};

/// Sasuke's IC48, the boss's attack.
const ATTACK: Parts = Parts {
    noise_clock_res: 470e3,
    noise_filter_res: 150e3,
    noise_filter_cap: 4700e-12,
    decay_res: 22e3,
    attack_decay_cap: 10e-6,
    attack_res: 10e3,
    amplitude_res: 100e3,
    feedback_res: 47e3,
    slf_res: 10e3,
    one_shot_cap: 2.2e-6,
    one_shot_res: 100e3,
    envelope: 1,
    ..NOISE
};

/// Sasuke's IC51, the boss's start.
const START: Parts = Parts {
    noise_clock_res: 340e3,
    noise_filter_res: 47e3,
    noise_filter_cap: 100e-12,
    decay_res: 470e3,
    attack_decay_cap: 4.7e-6,
    attack_res: 10e3,
    amplitude_res: 100e3,
    feedback_res: 47e3,
    vco_cap: 220e-12,
    vco_res: 1e6,
    slf_res: 220e3,
    one_shot_cap: 22e-6,
    one_shot_res: 47e3,
    vco_mode: true,
    envelope: 3,
    ..NOISE
};

/// Sasuke's IC52, the hit.
const HIT: Parts = Parts {
    noise_clock_res: 330e3,
    noise_filter_res: 47e3,
    noise_filter_cap: 100e-12,
    decay_res: 1e3,
    attack_res: 1e3,
    amplitude_res: 100e3,
    feedback_res: 47e3,
    vco_cap: 1000e-12,
    vco_res: 1e6,
    slf_cap: 1e-6,
    slf_res: 10e3,
    one_shot_cap: 2.2e-6,
    one_shot_res: 150e3,
    mixer: 3,
    envelope: 1,
    ..NOISE
};

/// The speech chip and its ROMs.
struct Speech {
    chip: Hd38880,
    /// The chip's address space.
    rom: Vec<u8>,
    made: u64,
    out: Vec<i16>,
    stream: Stream,
}

impl Speech {
    fn run_to(&mut self, at: u64) {
        while self.made < at {
            self.made += 1;
            self.out.push(self.chip.sample(&self.rom));
        }
    }
}

/// An audio board.
pub struct Sound {
    kind: Kind,
    music: Music,
    chips: Vec<Sn76477>,
    bomb: Bomb,
    last: u8,
    /// Vanguard's first shot sounds.
    shot: bool,
    made: u64,
    out: Vec<i16>,
    stream: Stream,
    speech: Option<Speech>,
}

impl Sound {
    /// `kind`'s board with its music ROMs and, where it speaks, the speech chip's address space;
    /// `note` is the time of a note in seconds.
    #[must_use]
    pub fn new(kind: Kind, rom: Vec<u8>, speech: Option<Vec<u8>>, note: f64) -> Self {
        let pitch = match kind {
            Kind::Sasuke => 35_300,
            Kind::Satan => 38_000,
            _ => 43_000,
        };
        let chip = |parts| Sn76477::new(parts, true);
        let chips = match kind {
            Kind::Sasuke => vec![chip(HIT), chip(START), chip(ATTACK)],
            Kind::Vanguard => vec![chip(SHOT_B), Sn76477::new(SHOT_A, false)],
            Kind::Satan | Kind::Fantasy => vec![Sn76477::new(NOISE, false)],
        };
        Self {
            kind,
            music: Music::new(rom, pitch, note),
            chips,
            bomb: Bomb::new(),
            last: 0,
            shot: false,
            made: 0,
            out: Vec::with_capacity(1024),
            stream: Stream::new(RATE, DEFAULT_SAMPLE_RATE),
            speech: speech.map(|rom| Speech {
                chip: Hd38880::new(),
                rom,
                made: 0,
                out: Vec::with_capacity(256),
                stream: Stream::new(u64::from(SPEECH_RATE), DEFAULT_SAMPLE_RATE),
            }),
        }
    }

    /// Whether the first tune is over: an input of the CPU.
    #[must_use]
    pub fn music_over(&self) -> bool {
        self.music.voices[0].mute
    }

    /// Makes the sound up to sample `at`, at [`RATE`] a second.
    pub fn run_to(&mut self, at: u64) {
        while self.made < at {
            self.made += 1;
            // The music's levels are over 3,768.
            let mut v = f64::from(self.music.sample()) / 3_768.0 * 0.5;
            v += match self.kind {
                Kind::Sasuke => self.chips.iter_mut().map(|c| c.sample() * 0.5).sum(),
                Kind::Vanguard => {
                    let noise = self.chips[1].sample();
                    let shot = if self.shot { noise * 0.5 } else { 0.0 };
                    self.chips[0].sample() * 0.25 + shot + self.bomb.sample(noise > 0.0) * 0.5
                }
                Kind::Satan | Kind::Fantasy => {
                    let noise = self.chips[0].sample() > 0.0;
                    self.bomb.sample(noise) * 0.5
                }
            };
            self.out.push((v * 32_767.0).clamp(-32_768.0, 32_767.0) as i16);
        }
    }

    /// A write of sound port `port` (0 to 3) at sample `at`.
    pub fn write(&mut self, port: u16, data: u8, at: u64) {
        self.run_to(at);
        let m = &mut self.music;
        let tune = u16::from(data & 7) << 8;
        match (self.kind, port) {
            (Kind::Sasuke, 0) => {
                let rose = data & !self.last;
                let fell = !data & self.last;
                // The pulses are far shorter than the sounds, whose length is the one-shots'.
                for (bit, chip) in [(0, 0), (1, 1), (3, 2)] {
                    if fell >> bit & 1 != 0 {
                        self.chips[chip].inhibit(true);
                        self.chips[chip].inhibit(false);
                    }
                }
                if rose & 0x80 != 0 {
                    m.voices[0].offset = 0;
                    m.play(0, true);
                } else if fell & 0x80 != 0 {
                    m.play(0, false);
                }
                self.last = data;
            }
            (Kind::Sasuke, 1) => {
                m.tune(0, u16::from(data & 0x70) << 4);
                m.stop_at_end = true;
                let on = |b: u8| data >> b & 1 != 0;
                m.voices[0].form = even_waveform([on(1), on(2), true, on(3)]);
            }
            (Kind::Satan, 0) => {
                if data & 0x08 != 0 {
                    m.play(0, false);
                }
                let on = |b: u8| data >> b & 1 != 0;
                m.voices[0].form = even_waveform([on(4), on(5), true, on(6)]);
                m.voices[1].form = even_waveform([true, true, true, on(7)]);
                self.bomb.on = on(2);
                self.last = data;
            }
            (Kind::Satan, 1) => {
                m.tune(0, u16::from(data & 0x0E) << 7);
                m.tune(1, 0x0800 | u16::from(data & 0x60) << 4);
                m.voices[1].mask = 0x1FF;
                m.stop_at_end = true;
                if data & 0x01 != 0 {
                    m.play(0, true);
                }
                m.play(1, data & 0x10 != 0);
            }
            (Kind::Vanguard, 0) => {
                m.tune(0, tune);
                m.stop_at_end = true;
                if data & 0x08 != 0 {
                    m.play(0, false);
                }
                if data & 0x10 != 0 {
                    m.play(0, true);
                }
                self.shot = data & 0x20 != 0;
                self.chips[0].inhibit(data & 0x40 == 0);
                self.bomb.on = data & 0x80 != 0;
                self.last = data;
            }
            (Kind::Fantasy, 0) => {
                m.tune(0, tune);
                m.stop_at_end = false;
                m.play(0, data & 0x08 != 0);
                m.play(2, data & 0x10 != 0);
                self.bomb.on = data & 0x80 != 0;
                self.last = data;
            }
            (_, 1) => {
                m.tune(1, 0x0800 | tune);
                m.play(1, data & 0x08 != 0);
            }
            (Kind::Vanguard, 2) => {
                let mask = data & 3 | (data & 4) << 1 | (data & 8) >> 1;
                m.voices[0].form = waveform(0, mask);
                m.voices[1].form = waveform(1, data >> 4);
            }
            (Kind::Fantasy, 2) => {
                let mask = data & 9 | (data & 2) << 1 | (data & 4) >> 1;
                m.voices[0].form = waveform(0, mask);
                m.voices[1].form = waveform(1, data >> 4);
            }
            (Kind::Fantasy, 3) => m.tune(2, 0x1000 | u16::from(data & 0x70) << 4),
            _ => {}
        }
        m.read_notes();
    }

    /// A write of the speech chip's port at sample `at`: its data, then `CTP` and `CMV`.
    pub fn speak(&mut self, data: u8, at: u64) {
        if let Some(s) = &mut self.speech {
            s.run_to(at * u64::from(SPEECH_RATE) / RATE);
            s.chip.write(data & 15, data & 0x10 != 0, data & 0x20 != 0);
        }
    }

    /// Ends a frame at sample `at`, and mixes it.
    pub fn finish(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.run_to(at);
        self.stream.push(self.out.drain(..));
        // The music alone fills half of the range: where the board speaks, it makes room.
        let level = if self.speech.is_some() { 32_768 } else { 65_536 };
        mixer.mix_stream(&mut self.stream, level);
        if let Some(s) = &mut self.speech {
            s.run_to(at * u64::from(SPEECH_RATE) / RATE);
            s.stream.push(s.out.drain(..));
            mixer.mix_stream(&mut s.stream, 65_536);
        }
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.music.state(io);
        for chip in &mut self.chips {
            chip.state(io);
        }
        self.bomb.state(io);
        self.last.state(io);
        self.shot.state(io);
        self.made.state(io);
        self.stream.state(io);
        if let Some(s) = &mut self.speech {
            s.chip.state(io);
            s.made.state(io);
            s.stream.state(io);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_speaks_from_the_address_that_the_program_gives() {
        // A phrase at $4001: a frame of noise of amplitude 32, then the stop code.
        let mut rom = vec![0xFF; 0x5800];
        rom[0x4001..0x4008].copy_from_slice(&[32, 0, 64, 64, 0, 0, 0xFE]);
        let mut s = Sound::new(Kind::Vanguard, vec![0xFF; 0x1000], Some(rom), 1.0 / 41.6);
        for nibble in [4, 4, 6, 15, 8, 9, 2, 1, 0, 0, 4, 0, 12, 0] {
            s.speak(0x30 | nibble, 0);
            s.speak(0x20 | nibble, 0);
        }
        s.speak(0, RATE / 10);
        let out = &s.speech.as_ref().unwrap().out;
        assert_eq!(out.len(), 800);
        assert!(out[40..160].iter().any(|v| v.abs() > 500));
        assert!(out[600..].iter().all(|&v| v == 0));
    }

    /// The loudest sample in each of `n` hundredths of a second from sample `from` on.
    fn peaks(sound: &mut Sound, from: u64, n: u64) -> Vec<i16> {
        (0..n)
            .map(|i| {
                sound.out.clear();
                sound.run_to(from + (i + 1) * 480);
                sound.out.iter().map(|s| s.saturating_abs()).max().unwrap_or(0)
            })
            .collect()
    }

    #[test]
    fn an_explosion_starts_at_once_and_fades() {
        let mut s = Sound::new(Kind::Vanguard, vec![0xFF; 0x1000], None, 1.0 / 41.6);
        assert_eq!(peaks(&mut s, 0, 3), [0, 0, 0]);
        s.write(0, 0x80, 1_440);
        s.write(0, 0x00, 1_700);
        let p = peaks(&mut s, 1_700, 30);
        assert!(p[0] > 1_000, "{p:?}");
        assert!(p[25] < p[0] / 8, "{p:?}");
    }

    #[test]
    fn a_tune_stops_at_its_end_and_the_cpu_can_see_it() {
        let mut s = Sound::new(Kind::Vanguard, vec![0x80; 0x1000], None, 1.0 / 41.6);
        assert!(s.music_over());
        s.write(0, 0x10, 0);
        assert!(!s.music_over());
        s.run_to(48_000 * 255 / 42);
        assert!(!s.music_over());
        s.run_to(48_000 * 258 / 41);
        assert!(s.music_over());
    }
}
