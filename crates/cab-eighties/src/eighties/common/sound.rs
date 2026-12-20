//! Sound chips as streams: each is brought up to a cycle of its own clock before it is written or
//! read, and gives the samples it made to the mixer at the end of the frame.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_msm5205::Msm5205;
use forge_msm5232::{CLOCKS_PER_SAMPLE, Msm5232};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;

/// A stream of a chip on a `clock` Hz clock with a sample every `clocks`.
pub fn stream(clock: u64, clocks: u64) -> Stream {
    Stream::new(clock / clocks, DEFAULT_SAMPLE_RATE)
}

/// Adds a stream's part of the frame at `gain` (1.0 = unity).
pub fn mix(mixer: &mut AudioMixer, out: &mut Stream, gain: f32) {
    mixer.mix_stream(out, (gain * 65_536.0) as i32);
}

/// The clocks of one sample of a [`Psg`]: two steps of the AY-3-8910's generators, averaged.
const PSG_SAMPLE: u64 = 16;
/// What one PSG channel at full volume gives, a third of full scale.
const PSG_LEVEL: f32 = 32_767.0 / 3.0;
/// How far a PSG channel at full volume swings in MAME, of the full scale that its route names.
const PSG_SWING: f32 = 0.5;

/// The level of each of the AY-3-8910's 16 volumes, as measured on one (the table of Peter
/// Sovietov's `ayumi`): its steps are not the even 3 dB that the data manual draws.
const AY_LEVELS: [f32; 16] = [
    0.0, 0.009_995, 0.014_450, 0.021_057, 0.030_701, 0.045_548, 0.064_500, 0.107_362, 0.126_589,
    0.204_990, 0.292_210, 0.372_839, 0.492_531, 0.635_325, 0.805_585, 1.0,
];

/// An AY-3-8910 or YM2149.
#[derive(Clone, Debug)]
pub struct Psg {
    /// The chip.
    pub chip: Ym2149,
    /// What an amplifier after it makes of its level.
    pub gain: f32,
    /// The chip's clocks for half a sample.
    half: u32,
    /// Whether it is an AY-3-8910.
    ay: bool,
    /// The latched register.
    address: u8,
    /// Register 7, whose highest bits make ports A and B outputs, and what those registers hold.
    enable: u8,
    ports: [u8; 2],
    done: u64,
    out: Stream,
}

impl Psg {
    /// An AY-3-8910 at `clock` Hz.
    #[must_use]
    pub fn ay(clock: u64) -> Self {
        Self::with(Ym2149::ay38910(), PSG_SAMPLE as u32 / 2, clock, true)
    }

    /// A YM2149 whose SEL pin is high: the same tones from the same clock.
    #[must_use]
    pub fn ym2149(clock: u64) -> Self {
        Self::with(Ym2149::new(), PSG_SAMPLE as u32, clock, false)
    }

    fn with(chip: Ym2149, half: u32, clock: u64, ay: bool) -> Self {
        Self {
            chip,
            gain: 1.0,
            half,
            ay,
            address: 0,
            enable: 0,
            ports: [0; 2],
            done: 0,
            out: stream(clock, PSG_SAMPLE),
        }
    }

    /// Runs it to clock `at`.
    #[inline]
    pub fn run_to(&mut self, at: u64) {
        while self.done + PSG_SAMPLE <= at {
            let mut level = 0.0;
            for _ in 0..2 {
                self.chip.clock_many(self.half);
                level += if self.ay {
                    (0..3).map(|c| AY_LEVELS[usize::from(self.chip.channel(c) & 15)]).sum()
                } else {
                    self.chip.output()
                };
            }
            level *= 0.5 * PSG_LEVEL * self.gain;
            self.out.push([level as i16]);
            self.done += PSG_SAMPLE;
        }
    }

    /// The reset line at clock `at`: every register 0.
    pub fn reset(&mut self, at: u64) {
        for register in 0..14 {
            self.address(register);
            self.write(0, at);
        }
        (self.enable, self.ports) = (0, [0; 2]);
    }

    /// Latches a register's number.
    pub fn address(&mut self, value: u8) {
        self.address = value;
    }

    /// The latched register's number.
    #[must_use]
    pub const fn latched(&self) -> u8 {
        self.address
    }

    /// Writes the latched register at clock `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        if self.address < 16 {
            self.chip.write(self.address, value);
        }
    }

    /// As [`Psg::write`], and returns what ports A and B give anew: `$FF` when one turns to an input.
    pub fn write_ports(&mut self, value: u8, at: u64) -> [Option<u8>; 2] {
        self.write(value, at);
        let mut changed = 0;
        match self.address {
            7 => {
                changed = self.enable ^ value;
                self.enable = value;
            }
            r @ (14 | 15) => {
                self.ports[usize::from(r - 14)] = value;
                changed = self.enable & 0x40 << (r - 14);
            }
            _ => {}
        }
        std::array::from_fn(|n| {
            let bit = 0x40 << n;
            let now = if self.enable & bit != 0 { self.ports[n] } else { 0xFF };
            (changed & bit != 0).then_some(now)
        })
    }

    /// Reads the latched register.
    #[must_use]
    pub fn read(&self) -> u8 {
        if self.address < 16 { self.chip.read(self.address) } else { 0xFF }
    }

    /// Adds the samples; `gain` is MAME's for each channel's route.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: f32) {
        mix(mixer, &mut self.out, gain * PSG_SWING * 3.0);
    }
}

impl Stateful for Psg {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.gain.state(io);
        self.address.state(io);
        self.enable.state(io);
        self.ports.state(io);
        self.done.state(io);
        self.out.state(io);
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
    /// The master clock.
    clock: u64,
    /// The FM divider that the streams' rate is for.
    divider: u8,
    fm: Stream,
    ssg: Stream,
}

/// How long a byte written takes, in cycles of the FM half: as long as on the YM3438, whose die
/// has been read (Nuke.YKT).
const BUSY: u64 = 32;
/// What [`Ym2203::step_sample_parts`] gives for one SSG channel at full volume.
const SSG_LEVEL: f32 = 3500.0;

impl Opn {
    /// A chip at `clock` Hz.
    #[must_use]
    pub fn new(clock: u64) -> Self {
        let chip = Ym2203::new();
        let clocks = u64::from(chip.clocks_per_sample());
        Self {
            divider: chip.prescaler().fm_divider(),
            chip,
            done: 0,
            busy: 0,
            clock,
            fm: stream(clock, clocks),
            ssg: stream(clock, clocks),
        }
    }

    /// Gives the streams the rate that the divider asks for.
    fn set_rate(&mut self) {
        let clocks = u64::from(self.divider) * 12;
        if clocks != 0 && self.fm.rate() != self.clock / clocks {
            self.fm = stream(self.clock, clocks);
            self.ssg = stream(self.clock, clocks);
        }
    }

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
            self.fm.push([fm]);
            self.ssg.push([ssg]);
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
        if self.chip.prescaler().fm_divider() != self.divider {
            self.divider = self.chip.prescaler().fm_divider();
            self.set_rate();
        }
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
        mix(mixer, &mut self.fm, fm * 2.0);
        mix(mixer, &mut self.ssg, ssg * PSG_SWING * 32_768.0 / SSG_LEVEL);
    }
}

impl Stateful for Opn {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.done.state(io);
        self.busy.state(io);
        self.divider.state(io);
        self.set_rate();
        self.fm.state(io);
        self.ssg.state(io);
    }
}

/// An SN76489 of either kind.
#[derive(Clone, Debug)]
pub struct Sn {
    /// The chip.
    pub chip: forge_sn76489::Psg,
    out: Stream,
}

/// What MAME's chip gives for one channel at its loudest over [`forge_sn76489::SWING`].
const SN_LEVEL: f32 = 1.0;

impl Sn {
    /// TI's chip at `clock` Hz.
    #[must_use]
    pub fn new(clock: u64) -> Self {
        Self {
            chip: forge_sn76489::Psg::new(forge_sn76489::Kind::Ti),
            out: stream(clock, forge_sn76489::DIVIDER),
        }
    }

    /// Writes a byte at clock `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        self.run_to(at);
        self.chip.write(value, at);
    }

    /// Runs it to clock `at`.
    pub fn run_to(&mut self, at: u64) {
        self.chip.run_to(at);
        self.out.push(self.chip.samples().iter().step_by(2).copied());
        self.chip.clear();
    }

    /// Adds the samples.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: f32) {
        mix(mixer, &mut self.out, gain * SN_LEVEL);
    }
}

impl Stateful for Sn {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.out.state(io);
    }
}

/// A YM2151.
#[derive(Clone, Debug)]
pub struct Opm {
    /// The chip.
    pub chip: Ym2151,
    done: u64,
    sides: [Stream; 2],
}

/// The clocks of one of its samples, and what its samples are of MAME's at a route of 1.0.
const OPM_SAMPLE: u64 = 64;
const OPM_LEVEL: f32 = 4.0;

impl Opm {
    /// A chip at `clock` Hz.
    #[must_use]
    pub fn new(clock: u64) -> Self {
        let side = || stream(clock, OPM_SAMPLE);
        Self { chip: Ym2151::new(), done: 0, sides: [side(), side()] }
    }

    /// Runs it to clock `at`.
    #[inline]
    pub fn run_to(&mut self, at: u64) {
        while self.done + OPM_SAMPLE <= at {
            self.done += OPM_SAMPLE;
            let (l, r) = self.chip.step_sample();
            self.sides[0].push([l]);
            self.sides[1].push([r]);
        }
    }

    /// Its status at clock `at`.
    pub fn status(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chip.read_status()
    }

    /// Writes its port 0 (address) or 1 (data) at clock `at`.
    pub fn write(&mut self, port: u8, value: u8, at: u64) {
        self.run_to(at);
        self.chip.write_port(port, value);
    }

    /// Its interrupt line at clock `at`.
    pub fn irq(&mut self, at: u64) -> bool {
        self.run_to(at);
        self.chip.irq()
    }

    /// The clock at which the line may next change by itself.
    #[must_use]
    pub const fn next(&self) -> u64 {
        self.done + OPM_SAMPLE
    }

    /// Adds both sides to both, as a board with one loudspeaker does.
    pub fn mix_mono(&mut self, mixer: &mut AudioMixer, gain: f32) {
        for s in &mut self.sides {
            mix(mixer, s, gain * OPM_LEVEL);
        }
    }
}

impl Stateful for Opm {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.done.state(io);
        for s in &mut self.sides {
            s.state(io);
        }
    }
}

/// A YM3812.
pub struct Opl {
    /// The chip.
    pub chip: forge_opl::Opl,
    done: u64,
    out: Stream,
}

/// The clocks of one of its samples.
const OPL_SAMPLE: u64 = 72;

impl Opl {
    /// A YM3812 at `clock` Hz.
    #[must_use]
    pub fn ym3812(clock: u64) -> Self {
        Self { chip: forge_opl::Opl::ym3812(), done: 0, out: stream(clock, OPL_SAMPLE) }
    }

    /// Runs it to clock `at`.
    pub fn run_to(&mut self, at: u64) {
        while self.done + OPL_SAMPLE <= at {
            self.out.push([self.chip.step_sample()]);
            self.done += OPL_SAMPLE;
        }
    }

    /// Writes its port 0 (address) or 1 (data) at clock `at`.
    pub fn write(&mut self, port: u8, value: u8, at: u64) {
        self.run_to(at);
        self.chip.write_port(port, value);
    }

    /// Reads its status at clock `at`.
    pub fn status(&mut self, at: u64) -> u8 {
        self.run_to(at);
        self.chip.read_status()
    }

    /// Its interrupt line at clock `at`.
    pub fn irq(&mut self, at: u64) -> bool {
        self.run_to(at);
        self.chip.irq()
    }

    /// The clock at which the line may next change by itself.
    #[must_use]
    pub const fn next(&self) -> u64 {
        self.done + OPL_SAMPLE
    }

    /// Adds the samples.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: f32) {
        mix(mixer, &mut self.out, gain);
    }
}

impl Stateful for Opl {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.done.state(io);
        self.out.state(io);
    }
}

/// An MSM5232 with a volume on each output.
#[derive(Clone, Debug)]
pub struct Tones {
    /// The chip.
    pub chip: Msm5232,
    /// The volumes of the 16, 8, 4 and 2 foot outputs of the first group, and of the second.
    pub volumes: [f32; 8],
    done: u64,
    out: Stream,
}

/// One voice at full level on one output, of a 16-bit sample's 32,768.
const VOICE_LEVEL: f32 = 1024.0;

impl Tones {
    /// A chip at `clock` Hz whose capacitors are all `farads`.
    #[must_use]
    pub fn new(clock: u32, farads: f32) -> Self {
        Self {
            chip: Msm5232::new(clock, [farads; 8]),
            volumes: [1.0; 8],
            done: 0,
            out: stream(u64::from(clock), u64::from(CLOCKS_PER_SAMPLE)),
        }
    }

    /// Runs it to clock `at`.
    pub fn run_to(&mut self, at: u64) {
        while self.done + u64::from(CLOCKS_PER_SAMPLE) <= at {
            self.done += u64::from(CLOCKS_PER_SAMPLE);
            let s = self.chip.step();
            let sum: f32 = s.iter().zip(&self.volumes).map(|(a, b)| a * b).sum();
            self.out.push([(sum * VOICE_LEVEL) as i16]);
        }
    }

    /// Writes a register at clock `at`.
    pub fn write(&mut self, register: u8, value: u8, at: u64) {
        self.run_to(at);
        self.chip.write(register, value);
    }

    /// Sets the volume of group `group` at clock `at`.
    pub fn volume(&mut self, group: usize, volume: f32, at: u64) {
        self.run_to(at);
        self.volumes[group * 4..group * 4 + 4].fill(volume);
    }

    /// Adds the samples.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: f32) {
        mix(mixer, &mut self.out, gain);
    }
}

impl Stateful for Tones {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.volumes.state(io);
        self.done.state(io);
        self.out.state(io);
    }
}

/// A level that a program sets, such as a DAC's: averaged over bins of its clock.
#[derive(Clone, Debug)]
pub struct Level {
    bin: u64,
    now: i32,
    done: u64,
    sum: i64,
    out: Stream,
}

impl Level {
    /// A level of 0 set on a `clock` Hz clock, with a sample every `bin` clocks.
    #[must_use]
    pub fn new(clock: u64, bin: u64) -> Self {
        Self { bin, now: 0, done: 0, sum: 0, out: stream(clock, bin) }
    }

    /// Runs it to clock `at`.
    pub fn run_to(&mut self, at: u64) {
        while self.done < at {
            let edge = (self.done / self.bin + 1) * self.bin;
            let to = edge.min(at);
            self.sum += i64::from(self.now) * (to - self.done) as i64;
            self.done = to;
            if to == edge {
                self.out.push([(self.sum / self.bin as i64) as i16]);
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
        mix(mixer, &mut self.out, gain);
    }
}

impl Stateful for Level {
    fn state(&mut self, io: &mut StateIo) {
        self.now.state(io);
        self.done.state(io);
        self.sum.state(io);
        self.out.state(io);
    }
}

/// An MSM5205 whose samples a processor hands it one by one: bits 0 to 3 of what it writes are the
/// sample, bit 4 the strobe, at whose fall the chip takes it, and bit 5 the reset.
#[derive(Clone, Debug)]
pub struct Speech {
    msm: Msm5205,
    strobe: bool,
    /// Its level on the processor's clock.
    pub level: Level,
}

impl Speech {
    /// A chip written to by a processor at `clock` Hz.
    #[must_use]
    pub fn new(clock: u64) -> Self {
        Self { msm: Msm5205::new(), strobe: false, level: Level::new(clock, clock / 47_000) }
    }

    /// The processor's write at its cycle `at`.
    pub fn write(&mut self, value: u8, at: u64) {
        self.msm.write_data(value & 15);
        self.msm.set_reset(value & 0x20 != 0);
        let strobe = value & 0x10 != 0;
        if self.strobe && !strobe {
            self.msm.step_vck();
        }
        self.strobe = strobe;
        self.level.set(i32::from(self.msm.output()), at);
    }

    /// Adds the samples; `gain` is MAME's for its route.
    pub fn mix(&mut self, mixer: &mut AudioMixer, gain: f32) {
        self.level.mix(mixer, gain * 0.5);
    }
}

impl Stateful for Speech {
    fn state(&mut self, io: &mut StateIo) {
        self.msm.state(io);
        self.strobe.state(io);
        self.level.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_averaged_over_its_bins_and_comes_out_as_loud() {
        let mut l = Level::new(4_410_000, 10);
        let mut mixer = AudioMixer::new(DEFAULT_SAMPLE_RATE);
        l.set(1000, 5);
        l.run_to(4_410_000 / 50);
        mixer.begin_frame(882);
        l.mix(&mut mixer, 0.5);
        let out = mixer.finish_frame(false);
        assert_eq!(out[0], 0);
        assert!(out[1500].abs_diff(500) <= 1);
    }

    #[test]
    fn a_psgs_ports_tell_what_they_give_anew() {
        let mut p = Psg::ay(1_500_000);
        let mut write = |register, value| {
            p.address(register);
            p.write_ports(value, 0)
        };
        assert_eq!(write(14, 5), [None, None]);
        assert_eq!(write(7, 0x7F), [Some(5), None]);
        assert_eq!(write(14, 6), [Some(6), None]);
        assert_eq!(write(7, 0x80), [Some(0xFF), Some(0)]);
    }

    #[test]
    fn a_ym2203s_streams_follow_its_prescaler() {
        let mut y = Opn::new(3_000_000);
        assert_eq!(y.fm.rate(), 41_666);
        y.write(0, 0x2F, 100);
        assert_eq!(y.fm.rate(), 125_000);
    }
}
