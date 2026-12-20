//! Sound chips run up to a cycle of their board's clock, with the frame's samples.

use cab_sched::AudioMixer;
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
