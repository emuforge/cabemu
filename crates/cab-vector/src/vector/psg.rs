//! AY-3-8910s and AY-3-8912s beside a processor, at the levels that MAME gives them.
//!
//! The levels follow MAME 0.289's `src/devices/sound/ay8910.cpp` (`BSD-3-Clause`, Couriersud).

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

/// What each of its sixteen levels is as a resistance to its supply, in ohms, as measured.
const OHMS: [f64; 16] = [
    15950.0, 15350.0, 15090.0, 14760.0, 14275.0, 13620.0, 12890.0, 11370.0, 10600.0, 8590.0,
    7190.0, 5985.0, 4820.0, 3945.0, 3017.0, 2345.0,
];

/// A chip.
pub struct Psg {
    chip: Ym2149,
    address: u8,
    /// Its clock and the processor's, in cycles in the same time.
    clocks: (u64, u64),
    /// Eighths of its clock so far.
    at: u64,
    levels: [i32; 16],
    out: Vec<i16>,
}

impl Psg {
    /// A chip clocked `clocks.0` times while the processor runs `clocks.1` cycles, mixed at `gain`.
    pub fn new(clocks: (u64, u64), gain: f64) -> Self {
        // Each output has a resistor of 1,000 ohms to ground.
        let share = OHMS.map(|r| 1.0 / (1.0 + r / 1_000.0));
        let levels = share.map(|s| {
            ((s - share[0]) / (share[15] - share[0]) * 0.5 * gain * 32_768.0).round() as i32
        });
        Self { chip: Ym2149::ay38910(), address: 0, clocks, at: 0, levels, out: Vec::new() }
    }

    /// Power on again.
    pub fn reset(&mut self) {
        self.chip = Ym2149::ay38910();
        (self.address, self.at) = (0, 0);
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.out.clear();
    }

    /// Runs up to the processor's cycle `cycle`.
    pub fn run_to(&mut self, cycle: u64) {
        let due = u128::from(cycle) * u128::from(self.clocks.0) / u128::from(self.clocks.1 * 8);
        while self.at < due as u64 {
            self.chip.clock_many(8);
            self.at += 1;
            let level = |c: usize| self.levels[usize::from(self.chip.channel(c) & 15)];
            self.out.push((level(0) + level(1) + level(2)) as i16);
        }
    }

    /// Writes its address register.
    pub fn select(&mut self, value: u8) {
        self.address = value;
    }

    /// Writes the register selected, at the processor's cycle `cycle`.
    pub fn write(&mut self, value: u8, cycle: u64) {
        self.run_to(cycle);
        if self.address < 16 {
            self.chip.write(self.address, value);
        }
    }

    /// Reads the register selected.
    pub fn read(&self) -> u8 {
        if self.address < 16 { self.chip.read(self.address) } else { 0 }
    }

    /// Adds the frame's sound up to the cycle `cycle` to `mixer`.
    pub fn mix(&mut self, cycle: u64, mixer: &mut AudioMixer) {
        self.run_to(cycle);
        mixer.mix_resampled_mono(&self.out, 256);
    }
}

impl Stateful for Psg {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VPSG", 1, |io, _| {
            self.chip.state(io);
            self.address.state(io);
            self.at.state(io);
        });
    }
}
