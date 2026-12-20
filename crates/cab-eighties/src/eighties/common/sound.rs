//! Sound chips as streams: each is brought up to a cycle of its own clock before it is written or
//! read, and gives the samples it made to the mixer at the end of the frame.

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2203::Ym2203;

/// The clocks of one sample of a [`Psg`]: two steps of the AY-3-8910's generators, averaged.
const PSG_SAMPLE: u64 = 16;
/// What one PSG channel at full volume gives, a third of full scale.
const PSG_LEVEL: f32 = 32_767.0 / 3.0;

/// An AY-3-8910 or YM2149.
#[derive(Clone, Debug)]
pub struct Psg {
    /// The chip.
    pub chip: Ym2149,
    /// The latched register.
    address: u8,
    done: u64,
    /// The level of the sample before, held when nothing changes.
    out: Vec<i16>,
}

impl Psg {
    /// An AY-3-8910 family chip, whose clock is the AY's (a YM2149's is half its pin's when its
    /// SEL is low).
    #[must_use]
    pub fn new(chip: Ym2149) -> Self {
        Self { chip, address: 0, done: 0, out: Vec::with_capacity(4096) }
    }

    /// Runs it to clock `at`.
    #[inline]
    pub fn run_to(&mut self, at: u64) {
        while self.done + PSG_SAMPLE <= at {
            self.chip.clock_many(PSG_SAMPLE as u32 / 2);
            let a = self.chip.output();
            self.chip.clock_many(PSG_SAMPLE as u32 / 2);
            self.out.push(((a + self.chip.output()) * 0.5 * PSG_LEVEL) as i16);
            self.done += PSG_SAMPLE;
        }
    }

    /// Latches a register's number.
    pub fn address(&mut self, value: u8) {
        self.address = value;
    }

    /// Writes the latched register at clock `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        if self.address < 16 {
            self.chip.write(self.address, value);
        }
    }

    /// Reads the latched register.
    #[must_use]
    pub fn read(&self) -> u8 {
        if self.address < 16 { self.chip.read(self.address) } else { 0xFF }
    }

    /// Adds the samples up to clock `at`; `gain` is one channel's share of full scale.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: f32) {
        mixer.mix_resampled_mono(&self.out, (gain * 768.0) as i32);
        self.out.clear();
    }

    /// The samples since the last frame, a third of full scale a channel.
    pub fn take(&mut self, to: &mut Vec<i16>) {
        to.clear();
        to.append(&mut self.out);
    }
}

impl Stateful for Psg {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.address.state(io);
        self.done.state(io);
        if io.loading() {
            self.out.clear();
        }
    }
}

/// A YM2203.
#[derive(Clone, Debug)]
pub struct Opn {
    /// The chip.
    pub chip: Ym2203,
    done: u64,
    /// The clock at which it has taken the last byte written: until then its status says busy.
    busy: u64,
    fm: Vec<i16>,
    ssg: Vec<i16>,
}

/// How long a byte written takes, in cycles of the FM half: as long as on the YM3438, whose die
/// has been read (Nuke.YKT).
const BUSY: u64 = 32;
/// What [`Ym2203::step_sample_parts`] gives for one SSG channel at full volume.
const SSG_LEVEL: f32 = 3500.0;

impl Default for Opn {
    fn default() -> Self {
        Self {
            chip: Ym2203::new(),
            done: 0,
            busy: 0,
            fm: Vec::with_capacity(2048),
            ssg: Vec::with_capacity(2048),
        }
    }
}

impl Opn {
    /// Runs it to clock `at`.
    #[inline]
    pub fn run_to(&mut self, at: u64) {
        loop {
            let n = u64::from(self.chip.clocks_per_sample());
            if self.done + n > at {
                return;
            }
            self.done += n;
            let (fm, ssg) = self.chip.step_sample_parts();
            self.fm.push(fm);
            self.ssg.push(ssg);
        }
    }

    /// Reads its port 0 (status) or 1 (data) at clock `at`.
    pub fn read(&mut self, port: u8, at: u64) -> u8 {
        self.run_to(at);
        let busy = if port == 0 && at < self.busy { 0x80 } else { 0 };
        self.chip.read_port(port) | busy
    }

    /// Writes its port 0 (address) or 1 (data) at clock `at`.
    pub fn write(&mut self, port: u8, value: u8, at: u64) {
        self.run_to(at);
        self.chip.write_port(port, value);
        if port == 1 {
            self.busy = at + BUSY * u64::from(self.chip.prescaler().fm_divider());
        }
    }

    /// Its interrupt line at clock `at`.
    pub fn irq(&mut self, at: u64) -> bool {
        self.run_to(at);
        self.chip.irq()
    }

    /// The first clock after `at` at which the line may change by itself: the next sample's.
    #[must_use]
    pub fn next(&self) -> u64 {
        self.done + u64::from(self.chip.clocks_per_sample())
    }

    /// Adds the samples: the FM's share of full scale (three channels at their loudest are 1.5 times
    /// the 16 bits), and one SSG channel's.
    pub fn mix(&mut self, mixer: &mut AudioMixer, fm: f32, ssg: f32) {
        mixer.mix_resampled_mono(&self.fm, (fm * 512.0) as i32);
        mixer.mix_resampled_mono(&self.ssg, (ssg * 16_384.0 / SSG_LEVEL * 256.0) as i32);
        self.fm.clear();
        self.ssg.clear();
    }
}

impl Stateful for Opn {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.done.state(io);
        self.busy.state(io);
        if io.loading() {
            self.fm.clear();
            self.ssg.clear();
        }
    }
}

/// A level that a program sets, such as a DAC's: averaged over bins of its clock.
#[derive(Clone, Debug)]
pub struct Level {
    bin: u64,
    now: i32,
    done: u64,
    sum: i64,
    out: Vec<i16>,
}

impl Level {
    /// A level of `0` with a sample every `bin` clocks.
    #[must_use]
    pub fn new(bin: u64) -> Self {
        Self { bin, now: 0, done: 0, sum: 0, out: Vec::with_capacity(2048) }
    }

    /// Runs it to clock `at`.
    pub fn run_to(&mut self, at: u64) {
        while self.done < at {
            let edge = (self.done / self.bin + 1) * self.bin;
            let to = edge.min(at);
            self.sum += i64::from(self.now) * (to - self.done) as i64;
            self.done = to;
            if to == edge {
                self.out.push((self.sum / self.bin as i64) as i16);
                self.sum = 0;
            }
        }
    }

    /// Sets the level at clock `at`.
    pub fn set(&mut self, level: i32, at: u64) {
        self.run_to(at);
        self.now = level;
    }

    /// Adds the samples.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: f32) {
        mixer.mix_resampled_mono(&self.out, (gain * 256.0) as i32);
        self.out.clear();
    }
}

impl Stateful for Level {
    fn state(&mut self, io: &mut StateIo) {
        self.now.state(io);
        self.done.state(io);
        self.sum.state(io);
        if io.loading() {
            self.out.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_averaged_over_its_bin() {
        let mut l = Level::new(10);
        l.set(100, 5);
        l.run_to(25);
        assert_eq!(l.out, [50, 100]);
        l.run_to(30);
        assert_eq!(l.out, [50, 100, 100]);
    }
}
