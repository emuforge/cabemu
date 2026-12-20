//! The SYS386I's sound: two OKI MSM6295 that the 386 plays itself.

use cab_sched::AudioMixer;
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

/// The chips' clock is a twentieth of the video crystal, and they make a sample every 132 clocks.
const CRYSTAL_HZ: u64 = 28_636_363;
const CRYSTAL_PER_SAMPLE: u64 = 20 * 132;
/// Bytes that a chip addresses.
const BANK: usize = 0x4_0000;

/// The two chips with their sample ROMs.
pub struct Okis {
    chips: [Oki6295; 2],
    roms: [Vec<u8>; 2],
    /// The upper half of the second ROM is in view.
    bank: bool,
    clock: u64,
    /// Processor cycles towards the next sample, times the crystal.
    phase: u64,
    made: [Vec<i16>; 2],
}

impl Okis {
    /// The chips at power on, beside a processor of `clock` Hz.
    #[must_use]
    pub fn new(mut roms: [Vec<u8>; 2], clock: u64) -> Self {
        for rom in &mut roms {
            rom.resize(2 * BANK, 0);
        }
        Self {
            chips: [Oki6295::new(true), Oki6295::new(true)],
            roms,
            bank: false,
            clock,
            phase: 0,
            made: [Vec::with_capacity(512), Vec::with_capacity(512)],
        }
    }

    /// The part of chip `n`'s ROM that it sees.
    fn rom(roms: &[Vec<u8>; 2], bank: bool, n: usize) -> &[u8] {
        let at = if n == 1 && bank { BANK } else { 0 };
        &roms[n][at..at + BANK]
    }

    /// Resets the chips.
    pub fn reset(&mut self) {
        for chip in &mut self.chips {
            chip.reset();
        }
        self.bank = false;
    }

    /// Chip `n`'s status.
    #[must_use]
    pub fn status(&self, n: usize) -> u8 {
        self.chips[n & 1].read_status()
    }

    /// Writes chip `n`'s command register.
    pub fn write(&mut self, n: usize, val: u8) {
        let n = n & 1;
        self.chips[n].write(val, Self::rom(&self.roms, self.bank, n));
    }

    /// The second chip's bank.
    pub fn set_bank(&mut self, bank: u32) {
        self.bank = bank != 0;
    }

    /// The processor's `cycles` have passed.
    pub fn run(&mut self, cycles: u64) {
        self.phase += cycles * CRYSTAL_HZ;
        while self.phase >= self.clock * CRYSTAL_PER_SAMPLE {
            self.phase -= self.clock * CRYSTAL_PER_SAMPLE;
            for (n, chip) in self.chips.iter_mut().enumerate() {
                let sample = chip.step_sample(Self::rom(&self.roms, self.bank, n));
                self.made[n].push(sample);
            }
        }
    }

    /// Mixes what was made since the last frame, each chip at 5/8: as loud as the same games on the
    /// boards with a YMF271. MAME is 10 dB louder, and clips.
    pub fn mix(&mut self, mixer: &mut AudioMixer, render: bool) {
        for made in &mut self.made {
            if render {
                mixer.mix_resampled_mono(made, 160);
            }
            made.clear();
        }
    }
}

impl Stateful for Okis {
    fn state(&mut self, io: &mut StateIo) {
        for chip in &mut self.chips {
            chip.state(io);
        }
        self.bank.state(io);
        self.phase.state(io);
    }
}
