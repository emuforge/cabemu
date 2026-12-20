//! Sound chips run up to a cycle of their board's clock, with the frame's samples.

use cab_sched::AudioMixer;
use forge_pokey::{Load, Pokey};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

/// An AY-3-8910 or a YM2149, a sample for each 16 of its clocks.
pub struct Ay {
    /// The chip.
    pub chip: Ym2149,
    address: u8,
    samples: u64,
    out: Vec<i16>,
}

impl Ay {
    /// Full scale of one channel.
    const ONE: f32 = 11_400.0;

    /// An AY-3-8910.
    pub fn ay38910() -> Self {
        Self { chip: Ym2149::ay38910(), address: 0, samples: 0, out: Vec::new() }
    }

    /// Runs to the chip's clock `at`.
    pub fn run_to(&mut self, at: u64) {
        while self.samples < at / 16 {
            self.chip.clock_many(8);
            let a = self.chip.output();
            self.chip.clock_many(8);
            self.out.push(((a + self.chip.output()) * (Self::ONE / 2.0)) as i16);
            self.samples += 1;
        }
    }

    /// Latches a register's number.
    pub fn address(&mut self, value: u8) {
        self.address = value;
    }

    /// Writes the latched register at the chip's clock `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        // The upper four address bits select the chip, whose mask wants zeros.
        if self.address < 16 {
            self.chip.write(self.address, value);
        }
    }

    /// Reads the latched register.
    pub fn read(&self) -> u8 {
        if self.address < 16 { self.chip.read(self.address) } else { 0xFF }
    }

    /// The latched register's number.
    pub fn latched(&self) -> u8 {
        self.address
    }

    /// Adds the samples since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: i32) {
        mixer.mix_resampled_mono(&self.out, gain);
        self.out.clear();
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.chip = Ym2149::with_chip(self.chip.chip());
        self.address = 0;
    }
}

impl Stateful for Ay {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.address.state(io);
        self.samples.state(io);
    }
}

/// A POKEY that runs when it is used, with eight switches on its pot pins.
pub struct PokeyChip {
    chip: Pokey,
    at: u64,
    /// The switches.
    pub pins: u8,
}

impl PokeyChip {
    /// Cycles in a sample.
    const STEP: u32 = 28;

    /// A chip with `clock` Hz whose output goes into `load`.
    pub fn new(clock: u32, load: Load) -> Self {
        let mut chip = Pokey::new();
        chip.set_output(clock, Self::STEP, load);
        Self { chip, at: 0, pins: 0xFF }
    }

    /// Runs to the chip's cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        self.chip.tick(at.saturating_sub(self.at) as u32);
        self.at = self.at.max(at);
    }

    /// Whether `SKCTL` holds the chip in init mode.
    #[must_use]
    pub fn held(&self) -> bool {
        self.chip.init_mode()
    }

    /// Reads a register in the cycle `at`.
    pub fn read(&mut self, register: u16, at: u64) -> u8 {
        self.run_to(at);
        match register & 15 {
            8 => self.chip.read_pins(self.pins),
            n => self.chip.read(n),
        }
    }

    /// Writes a register in the cycle `at`.
    pub fn write(&mut self, register: u16, value: u8, at: u64) {
        self.run_to(at);
        self.chip.write(register, value);
    }

    /// Adds the samples since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: i32) {
        mixer.mix_resampled_mono(self.chip.audio(), gain);
        self.chip.clear_audio();
    }

    /// The board's reset.
    pub fn reset(&mut self) {
        self.chip.reset();
    }
}

impl Stateful for PokeyChip {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.at.state(io);
        self.pins.state(io);
    }
}

/// A level that a CPU sets, such as a DAC's or a speaker's, with the mean of some clocks a sample.
pub struct Level {
    value: i32,
    bin: u32,
    at: u64,
    sum: i64,
    summed: u32,
    out: Vec<i16>,
}

impl Level {
    /// A level of 0 with `bin` clocks a sample.
    pub fn new(bin: u32) -> Self {
        Self { value: 0, bin, at: 0, sum: 0, summed: 0, out: Vec::new() }
    }

    /// Runs to the clock `at`.
    pub fn run_to(&mut self, at: u64) {
        while self.at < at {
            let n = (at - self.at).min(u64::from(self.bin - self.summed)) as u32;
            self.sum += i64::from(self.value) * i64::from(n);
            self.summed += n;
            self.at += u64::from(n);
            if self.summed == self.bin {
                self.out.push((self.sum / i64::from(self.bin)) as i16);
                (self.sum, self.summed) = (0, 0);
            }
        }
    }

    /// Sets the level at the clock `at`.
    pub fn set(&mut self, value: i32, at: u64) {
        if value != self.value {
            self.run_to(at);
            self.value = value;
        }
    }

    /// The level.
    pub fn value(&self) -> i32 {
        self.value
    }

    /// The samples since the last call, for a filter.
    pub fn samples(&mut self) -> &mut Vec<i16> {
        &mut self.out
    }

    /// Adds the samples since the last call.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: i32) {
        mixer.mix_resampled_mono(&self.out, gain);
        self.out.clear();
    }
}

impl Stateful for Level {
    fn state(&mut self, io: &mut StateIo) {
        self.value.state(io);
        self.at.state(io);
        self.sum.state(io);
        self.summed.state(io);
        if io.loading() {
            self.value = self.value.clamp(-32_768, 32_767);
            self.summed %= self.bin;
            self.sum = self.sum.clamp(-(1 << 40), 1 << 40);
        }
    }
}
