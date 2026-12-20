//! Sound chips that run late on their own clock and hand their samples on at their own rate.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_sn76489::{DIVIDER, Kind, Psg};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

/// A level of 1.0 as a mixer gain.
const UNITY: f64 = 65_536.0;

/// An SN76489 and its samples.
pub struct Sn {
    psg: Psg,
    stream: Stream,
    gain: i32,
}

impl Sn {
    /// A chip on a `clock` Hz input, mixed at `level` (1.0: a channel fills a quarter of the
    /// output's range).
    #[must_use]
    pub fn new(clock: u64, level: f64) -> Self {
        Self {
            psg: Psg::new(Kind::Ti),
            stream: Stream::new(clock / DIVIDER, DEFAULT_SAMPLE_RATE),
            gain: (level * UNITY) as i32,
        }
    }

    /// Writes `value` at chip clock `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        let _ = self.psg.write(value, at);
    }

    /// Ends a frame at chip clock `at`, and mixes it.
    pub fn finish(&mut self, at: u64, mixer: &mut AudioMixer) {
        self.psg.run_to(at);
        self.stream.push(self.psg.samples().as_chunks::<2>().0.iter().map(|s| s[0]));
        self.psg.clear();
        mixer.mix_stream(&mut self.stream, self.gain);
    }
}

impl Stateful for Sn {
    fn state(&mut self, io: &mut StateIo) {
        self.psg.state(io);
        self.stream.state(io);
    }
}

/// Input clocks of an AY-3-8910 for each of its samples here: two of its steps.
const AY_CLOCKS: u64 = 16;
/// One channel at full volume in a sample, so that three fit.
const AY_FULL: f32 = 10_000.0;

/// An AY-3-8910, its latched register and its samples.
pub struct Ay {
    /// The chip.
    pub chip: Ym2149,
    /// The register the next data byte goes to.
    pub latch: u8,
    /// Samples made since power on.
    made: u64,
    out: Vec<i16>,
    stream: Stream,
    gain: i32,
}

impl Ay {
    /// A chip on a `clock` Hz input, whose channel at full volume moves by `level` of the
    /// output's range.
    #[must_use]
    pub fn new(clock: u64, level: f64) -> Self {
        Self {
            chip: Ym2149::ay38910(),
            latch: 0,
            made: 0,
            out: Vec::with_capacity(4096),
            stream: Stream::new(clock / AY_CLOCKS, DEFAULT_SAMPLE_RATE),
            gain: (level * 32_768.0 / f64::from(AY_FULL) * UNITY) as i32,
        }
    }

    /// Makes the sound up to chip clock `at`.
    pub fn run_to(&mut self, at: u64) {
        let until = at / AY_CLOCKS;
        while self.made < until {
            self.chip.clock_many(8);
            let a = self.chip.output();
            self.chip.clock_many(8);
            self.out.push(((a + self.chip.output()) * (AY_FULL / 2.0)) as i16);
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
        self.stream.state(io);
    }
}
