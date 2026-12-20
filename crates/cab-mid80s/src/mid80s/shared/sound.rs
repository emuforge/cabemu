//! Sound chips that run late on their own clock and hand their samples on at their own rate.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_sn76489::{DIVIDER, Kind, Psg};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

/// A level of 1.0 as a mixer gain.
const UNITY: f64 = 65_536.0;

/// The capacitor between a chip that only ever pulls one way and the amplifier: it passes what
/// changes and lets a steady level fade, at about 10 Hz (a guess; no board here documents its
/// value).
#[derive(Clone, Debug)]
pub struct Coupling {
    /// The level it has settled on, in 1 / 65536.
    mean: i64,
    /// How far it moves to each sample, in 1 / 65536.
    rate: i64,
}

impl Coupling {
    /// For a source of `hz` samples a second.
    #[must_use]
    pub fn new(hz: u64) -> Self {
        Self { mean: 0, rate: (std::f64::consts::TAU * 10.0 / hz as f64 * UNITY) as i64 }
    }

    /// What passes of `sample`.
    #[inline]
    pub fn pass(&mut self, sample: i32) -> i16 {
        let out = i64::from(sample) - (self.mean >> 16);
        self.mean += out * self.rate;
        out.clamp(-32_768, 32_767) as i16
    }
}

forge_state::state_struct!(Coupling { mean } skip { rate });

/// An SN76489 and its samples.
pub struct Sn {
    psg: Psg,
    coupling: Coupling,
    stream: Stream,
    gain: i32,
    /// The tones' level at rest for the volumes since the last write: the crate centres its
    /// tones on zero, while the chip's outputs only pull one way.
    rest: i32,
    /// The frame's samples that passed the coupling.
    done: usize,
}

impl Sn {
    /// A chip on a `clock` Hz input, mixed at `level` (1.0: a channel fills a quarter of the
    /// output's range).
    #[must_use]
    pub fn new(clock: u64, level: f64) -> Self {
        let hz = clock / DIVIDER;
        Self {
            psg: Psg::new(Kind::Ti),
            coupling: Coupling::new(hz),
            stream: Stream::new(hz, DEFAULT_SAMPLE_RATE),
            gain: (level * UNITY) as i32,
            rest: 0,
            done: 0,
        }
    }

    /// Makes the sound up to chip clock `at`.
    fn run_to(&mut self, at: u64) {
        self.psg.run_to(at);
        let new = &self.psg.samples().as_chunks::<2>().0[self.done..];
        self.done += new.len();
        let (coupling, rest) = (&mut self.coupling, self.rest);
        self.stream.push(new.iter().map(|s| coupling.pass(i32::from(s[0]) + rest)));
    }

    /// Writes `value` at chip clock `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        let _ = self.psg.write(value, at);
        // 2 dB a step from half a channel's swing, and nothing at 15.
        const HALF: [i32; 16] =
            [4096, 3254, 2584, 2053, 1631, 1295, 1029, 817, 649, 516, 410, 325, 258, 205, 163, 0];
        self.rest = self.psg.registers().volume[..3].iter().map(|&v| HALF[usize::from(v)]).sum();
    }

    /// Ends a frame at chip clock `at`, and mixes it.
    pub fn finish(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.run_to(at);
        self.psg.clear();
        self.done = 0;
        mixer.mix_stream(&mut self.stream, self.gain);
    }
}

impl Stateful for Sn {
    fn state(&mut self, io: &mut StateIo) {
        self.psg.state(io);
        self.coupling.state(io);
        self.stream.state(io);
        self.rest.state(io);
    }
}

/// Input clocks of an AY-3-8910 for each of its samples here: two of its steps.
const AY_CLOCKS: u64 = 16;
/// One channel at full volume in a sample, so that three fit.
const AY_FULL: f64 = 10_000.0;
/// The level of each of the chip's 16 volumes, as measured on an AY-3-8910 (the table of Peter
/// Sovietov's `ayumi`): its steps are not the even 3 dB that the data manual draws.
const AY_LEVELS: [f64; 16] = [
    0.0, 0.009_995, 0.014_450, 0.021_057, 0.030_701, 0.045_548, 0.064_500, 0.107_362, 0.126_589,
    0.204_990, 0.292_210, 0.372_839, 0.492_531, 0.635_325, 0.805_585, 1.0,
];
/// [`AY_LEVELS`] in the samples' units, halved for the two steps of a sample.
const AY_STEP: [i32; 16] = {
    let mut out = [0; 16];
    let mut i = 0;
    while i < 16 {
        out[i] = (AY_LEVELS[i] * AY_FULL / 2.0 + 0.5) as i32;
        i += 1;
    }
    out
};

/// An AY-3-8910, its latched register and its samples.
pub struct Ay {
    /// The chip.
    pub chip: Ym2149,
    /// The register the next data byte goes to.
    pub latch: u8,
    /// Samples made since power on.
    made: u64,
    out: Vec<i16>,
    coupling: Coupling,
    stream: Stream,
    gain: i32,
}

impl Ay {
    /// A chip on a `clock` Hz input, mixed at `level` (1.0: a channel fills half of the output's
    /// range).
    #[must_use]
    pub fn new(clock: u64, level: f64) -> Self {
        Self {
            chip: Ym2149::ay38910(),
            latch: 0,
            made: 0,
            out: Vec::with_capacity(4096),
            coupling: Coupling::new(clock / AY_CLOCKS),
            stream: Stream::new(clock / AY_CLOCKS, DEFAULT_SAMPLE_RATE),
            gain: (level * 16_384.0 / AY_FULL * UNITY) as i32,
        }
    }

    /// Makes the sound up to chip clock `at`.
    pub fn run_to(&mut self, at: u64) {
        let until = at / AY_CLOCKS;
        while self.made < until {
            let mut sum = 0;
            for _ in 0..2 {
                self.chip.clock_many(8);
                sum += (0..3).map(|c| AY_STEP[usize::from(self.chip.channel(c) & 15)]).sum::<i32>();
            }
            self.out.push(self.coupling.pass(sum));
            self.made += 1;
        }
    }

    /// Writes the latched register at chip clock `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        self.chip.write(self.latch & 15, value);
    }

    /// Reads the latched register.
    #[must_use]
    pub fn read(&self) -> u8 {
        self.chip.read(self.latch & 15)
    }

    /// Ends a frame at chip clock `at`, and mixes it.
    pub fn finish(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.run_to(at);
        self.stream.push(self.out.drain(..));
        mixer.mix_stream(&mut self.stream, self.gain);
    }
}

impl Stateful for Ay {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.latch.state(io);
        self.made.state(io);
        self.coupling.state(io);
        self.stream.state(io);
    }
}
