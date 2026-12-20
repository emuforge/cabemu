//! What these boards share beside `cab_gaelco::gaelco::common`: sound chips that catch up with
//! their processor's clock, and the 68020's words.

use cab_sched::AudioMixer;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_ym2610::Ym2610;
use forge_ym2612::Ym2612;
use forge_ymf278b::Ymf278b;

use crate::ArcadePad;

/// A sound chip that makes a sample every so many of its clocks.
pub trait Chip: Stateful {
    /// Whether a sample is a left and a right one.
    const STEREO: bool;
    /// Makes one sample.
    fn sample(&mut self, out: &mut Vec<i16>);
    /// A write to one of its ports.
    fn write(&mut self, port: u8, val: u8);
    /// A read from one of its ports.
    fn read(&mut self, port: u8) -> u8;
    /// Whether it holds its interrupt line.
    fn irq(&self) -> bool {
        false
    }
    /// Samples until a timer next raises the interrupt line, if one will.
    fn samples_to_irq(&self) -> Option<u64> {
        None
    }
    /// Its reset pin.
    fn reset(&mut self);
}

/// Samples until the first of two timers is due: whether each runs and may interrupt, and what it
/// has left.
fn first(timers: [(bool, u64); 2]) -> Option<u64> {
    timers.iter().filter(|t| t.0).map(|t| t.1.max(1)).min()
}

impl Chip for Opl {
    const STEREO: bool = false;

    fn sample(&mut self, out: &mut Vec<i16>) {
        out.push(self.step_sample());
    }

    fn write(&mut self, port: u8, val: u8) {
        self.write_port(port, val);
    }

    fn read(&mut self, port: u8) -> u8 {
        self.read_port(port)
    }

    fn irq(&self) -> bool {
        Self::irq(self)
    }

    fn samples_to_irq(&self) -> Option<u64> {
        let left = |count: u16, sub: u8, per: u64| u64::from(count.max(1)) * per - u64::from(sub);
        let c = self.timer_ctrl;
        first([
            (c & 0x41 == 0x01, left(self.timer1_counter, self.timer1_sub, 4)),
            (c & 0x22 == 0x02, left(self.timer2_counter, self.timer2_sub, 16)),
        ])
    }

    fn reset(&mut self) {
        Self::reset(self);
    }
}

impl Chip for Ym2203 {
    const STEREO: bool = false;

    fn sample(&mut self, out: &mut Vec<i16>) {
        out.push(self.step_sample());
    }

    fn write(&mut self, port: u8, val: u8) {
        self.write_port(port, val);
    }

    fn read(&mut self, port: u8) -> u8 {
        self.read_port(port)
    }

    fn irq(&self) -> bool {
        Self::irq(self)
    }

    fn samples_to_irq(&self) -> Option<u64> {
        let c = self.timer_ctrl;
        let b = u64::from(self.timer_b_counter.max(1)) * 16 - u64::from(self.timer_b_sub);
        first([(c & 5 == 5, u64::from(self.timer_a_counter)), (c & 0xA == 0xA, b)])
    }

    fn reset(&mut self) {
        Self::reset(self);
    }
}

impl Chip for Ym2151 {
    const STEREO: bool = true;

    fn sample(&mut self, out: &mut Vec<i16>) {
        let (l, r) = self.step_sample();
        out.extend([l, r]);
    }

    fn write(&mut self, port: u8, val: u8) {
        self.write_port(port, val);
    }

    fn read(&mut self, port: u8) -> u8 {
        self.read_port(port)
    }

    fn irq(&self) -> bool {
        Self::irq(self)
    }

    fn samples_to_irq(&self) -> Option<u64> {
        match Self::samples_to_irq(self) {
            u32::MAX => None,
            n => Some(u64::from(n)),
        }
    }

    fn reset(&mut self) {
        Self::reset(self);
    }
}

/// A YMF278B with its sample ROM.
pub struct Opl4 {
    chip: Ymf278b,
    rom: Vec<u8>,
}

impl Opl4 {
    /// A chip with `rom`.
    #[must_use]
    pub fn new(rom: &[u8]) -> Self {
        Self { chip: Ymf278b::new(), rom: rom.to_vec() }
    }
}

impl Stateful for Opl4 {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
    }
}

impl Chip for Opl4 {
    const STEREO: bool = true;

    fn sample(&mut self, out: &mut Vec<i16>) {
        let (l, r) = self.chip.step_sample_slice(&self.rom);
        out.extend([l, r]);
    }

    fn write(&mut self, port: u8, val: u8) {
        self.chip.write_port_mem(port, val, &mut self.rom[..]);
    }

    fn read(&mut self, port: u8) -> u8 {
        self.chip.read_port_mem(port, &self.rom[..])
    }

    fn irq(&self) -> bool {
        self.chip.irq()
    }

    fn samples_to_irq(&self) -> Option<u64> {
        self.chip.samples_to_irq()
    }

    fn reset(&mut self) {
        self.chip.reset();
    }
}

/// A YM2610 with its sample ROM, which its ADPCM-A and ADPCM-B parts share.
pub struct Opnb {
    chip: Ym2610,
    rom: Vec<u8>,
}

impl Opnb {
    /// A chip with `rom`.
    #[must_use]
    pub fn new(rom: &[u8]) -> Self {
        let mut chip = Ym2610::new();
        // ADPCM-A against the rest as MAME 0.289 has it.
        chip.set_adpcm_a_level(489);
        Self { chip, rom: rom.to_vec() }
    }
}

impl Stateful for Opnb {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
    }
}

impl Chip for Opnb {
    const STEREO: bool = true;

    fn sample(&mut self, out: &mut Vec<i16>) {
        let (l, r) = self.chip.step_sample(&self.rom, &self.rom);
        out.extend([l, r]);
    }

    fn write(&mut self, port: u8, val: u8) {
        self.chip.write_port(port, val);
    }

    fn read(&mut self, port: u8) -> u8 {
        self.chip.read_port(port)
    }

    fn irq(&self) -> bool {
        self.chip.irq()
    }

    fn samples_to_irq(&self) -> Option<u64> {
        let c = self.chip.timer_ctrl;
        let b = u64::from(self.chip.timer_b_counter.max(1)) * 16;
        first([
            (c & 5 == 5, u64::from(self.chip.timer_a_counter)),
            (c & 0xA == 0xA, b.saturating_sub(u64::from(self.chip.timer_b_sub))),
        ])
    }

    fn reset(&mut self) {
        self.chip.reset();
    }
}

impl Chip for Ym2612 {
    const STEREO: bool = true;

    fn sample(&mut self, out: &mut Vec<i16>) {
        let (l, r) = self.step_sample_stereo();
        self.advance_busy(144);
        out.extend([l, r]);
    }

    fn write(&mut self, port: u8, val: u8) {
        self.write_port(port, val);
    }

    fn read(&mut self, port: u8) -> u8 {
        self.read_port(port)
    }

    fn irq(&self) -> bool {
        self.timer_flag()
    }

    fn samples_to_irq(&self) -> Option<u64> {
        let c = self.timer_ctrl;
        let b = u64::from(self.timer_b_counter.max(1)) * 16;
        first([
            (c & 5 == 5, u64::from(self.timer_a_counter)),
            (c & 0xA == 0xA, b.saturating_sub(u64::from(self.timer_b_sub))),
        ])
    }

    fn reset(&mut self) {
        Self::reset(self);
    }
}

/// A chip on the clock of the processor that drives it. It runs when that looks, writes, or could
/// be interrupted, and at the end of a frame.
pub struct Clocked<C> {
    /// The chip.
    pub chip: C,
    /// Its clock in Hz, and the processor's cycles a second times its clocks a sample.
    hz: u64,
    per: u64,
    made: u64,
    /// The cycle from which it may hold the interrupt line.
    due: u64,
    out: Vec<i16>,
    gain: i32,
    /// Both sides go to one speaker.
    mono: bool,
}

impl<C: Chip> Clocked<C> {
    /// `chip` at `hz`, which takes `clocks` of them for a sample, on a processor at `cpu_hz`, mixed
    /// with `gain` (256: as it is).
    #[must_use]
    pub fn new(chip: C, hz: u64, clocks: u64, cpu_hz: u64, gain: i32) -> Self {
        let out = Vec::with_capacity(4096);
        Self { chip, hz, per: clocks * cpu_hz, made: 0, due: u64::MAX, out, gain, mono: false }
    }

    /// The same chip with both its sides on one speaker, each with the gain.
    #[must_use]
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Makes the samples due at cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        let due = (u128::from(at) * u128::from(self.hz) / u128::from(self.per)) as u64;
        if self.made < due {
            while self.made < due {
                self.made += 1;
                self.chip.sample(&mut self.out);
            }
            self.look();
        }
    }

    /// Finds when the interrupt line may go low next.
    fn look(&mut self) {
        self.due = if self.chip.irq() {
            0
        } else {
            self.chip.samples_to_irq().map_or(u64::MAX, |n| {
                let sample = u128::from(self.made + n) * u128::from(self.per);
                sample.div_ceil(u128::from(self.hz)) as u64
            })
        };
    }

    /// The processor writes `val` to port `port` at cycle `at`.
    pub fn write(&mut self, port: u8, val: u8, at: u64) {
        self.run_to(at);
        self.chip.write(port, val);
        self.look();
    }

    /// The processor reads port `port` at cycle `at`.
    pub fn read(&mut self, port: u8, at: u64) -> u8 {
        self.run_to(at);
        self.chip.read(port)
    }

    /// Whether the chip holds its interrupt line at cycle `at`.
    #[inline]
    pub fn irq(&mut self, at: u64) -> bool {
        if at < self.due {
            return false;
        }
        self.run_to(at);
        self.chip.irq()
    }

    /// The first cycle from `at` on where [`Self::irq`] may be true without another write.
    #[inline]
    #[must_use]
    pub fn next_irq(&self, at: u64) -> u64 {
        self.due.max(at)
    }

    /// Adds the sound up to cycle `at` since the last call to `mixer`.
    pub fn mix(&mut self, mixer: &mut AudioMixer, at: u64) {
        self.run_to(at);
        if C::STEREO && self.mono {
            mixer.mix_resampled_sum(&self.out, self.gain);
        } else if C::STEREO {
            mixer.mix_resampled_stereo(&self.out, self.gain);
        } else {
            mixer.mix_resampled_mono(&self.out, self.gain);
        }
        self.out.clear();
    }

    /// Back to power on, its clock at the processor's cycle `at`.
    pub fn reset(&mut self, at: u64) {
        self.chip.reset();
        self.made = (u128::from(at) * u128::from(self.hz) / u128::from(self.per)) as u64;
        self.out.clear();
        self.look();
    }
}

impl<C: Chip> Stateful for Clocked<C> {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.made.state(io);
        if io.loading() {
            self.out.clear();
            self.look();
        }
    }
}

/// A level that changes at any clock, as samples that are each the mean over a number of
/// clocks.
pub struct Level {
    /// The level from now on.
    pub now: i32,
    /// The samples since they were last taken.
    pub out: Vec<i16>,
    at: u64,
    sum: i64,
    bin: u64,
}

impl Level {
    /// No sound, in samples of `bin` clocks.
    #[must_use]
    pub const fn new(bin: u64) -> Self {
        Self { now: 0, out: Vec::new(), at: 0, sum: 0, bin }
    }

    /// Holds the level up to clock `to`.
    pub fn run_to(&mut self, to: u64) {
        while self.at < to {
            let end = (self.at / self.bin + 1) * self.bin;
            let until = end.min(to);
            self.sum += i64::from(self.now) * (until - self.at) as i64;
            self.at = until;
            if until == end {
                self.out.push((self.sum / self.bin as i64) as i16);
                self.sum = 0;
            }
        }
    }
}

impl Stateful for Level {
    fn state(&mut self, io: &mut StateIo) {
        self.now.state(io);
        self.at.state(io);
        self.sum.state(io);
        if io.loading() {
            self.out.clear();
        }
    }
}

/// Saves and loads each of `rams`, whose sizes do not change; `false` when a state is bad.
pub fn rams(io: &mut StateIo, rams: &mut [&mut Vec<u16>]) -> bool {
    for words in rams.iter_mut() {
        let size = words.len();
        words.state(io);
        if io.loading() && words.len() != size {
            words.resize(size, 0);
            io.fail("a board's RAM has another size");
            return false;
        }
    }
    true
}

/// A port whose bits are low while a control is held: `keys` are the controls and their bits.
#[must_use]
pub fn low_bits(pad: ArcadePad, keys: &[(u16, u16)]) -> u16 {
    keys.iter().fold(0xFFFF, |held, &(key, bit)| if pad.has(key) { held & !bit } else { held })
}

/// The bytes of 16-bit words that a ROM has the other way round, changed back.
#[must_use]
pub fn swapped(rom: &[u8]) -> Vec<u8> {
    rom.as_chunks::<2>().0.iter().flat_map(|&[a, b]| [b, a]).collect()
}

/// The eight pixels of four packed bytes, the high half first.
#[inline(always)]
#[must_use]
pub const fn nibbles(b: [u8; 4]) -> [u8; 8] {
    let [a, b, c, d] = b;
    [a >> 4, a & 15, b >> 4, b & 15, c >> 4, c & 15, d >> 4, d & 15]
}

/// Runs the 68020 that MAME tags `tag` until `until`, with a line before each instruction while it is
/// traced: `PC SR D0-D7 A0-A7 cycles`, as MAME's 68000 family is traced.
pub fn run_020<B: forge_m68020::Bus>(
    tag: &str,
    cpu: &mut forge_m68020::Cpu,
    bus: &mut B,
    until: u64,
) {
    use std::fmt::Write as _;
    if !cab_board::trace::active_for(tag) {
        cpu.run(bus, until);
        return;
    }
    let mut lines = String::new();
    while cpu.cycles() < until {
        if !cpu.stopped {
            let _ = write!(lines, "{:06X} {:04X}", cpu.pc, cpu.sr);
            for r in cpu.d.iter().copied().chain((0..8).map(|r| cpu.a(r))) {
                let _ = write!(lines, " {r:08X}");
            }
            let _ = writeln!(lines, " {}", cpu.cycles());
        }
        cpu.step(bus);
    }
    cab_board::trace::write_lines(&lines);
}

/// A 68020's bus for a board with `rom`, `ram` (both bytes), `irqs` (a bit for each level held) and
/// `read_word` and `write_word` for all else, which it reaches in 16-bit words: where its ROM ends, where
/// its work RAM is and how large that is.
macro_rules! bus_020 {
    ($board:ty, $rom_end:expr, $ram:expr, $size:expr) => {
        impl $board {
            /// Plain memory at `addr`: ROM, or work RAM.
            #[inline(always)]
            fn memory<const N: usize>(&self, addr: u32) -> Option<&[u8; N]> {
                let a = addr as usize;
                if addr < $rom_end {
                    return self.rom.get(a..)?.first_chunk();
                }
                let a = a.wrapping_sub($ram);
                if a < $size { self.ram.get(a..)?.first_chunk() } else { None }
            }
        }

        impl forge_m68020::Bus for $board {
            #[inline(always)]
            fn read_u8(&mut self, addr: u32, at: u64) -> u8 {
                match self.memory::<1>(addr) {
                    Some(b) => b[0],
                    None => {
                        cab_gaelco::gaelco::common::byte_of(self.read_word(addr & !1, at), addr)
                    }
                }
            }

            #[inline(always)]
            fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
                match self.memory::<2>(addr) {
                    Some(b) => u16::from_be_bytes(*b),
                    None if addr & 1 == 0 => self.read_word(addr, at),
                    None => {
                        let high = self.read_word(addr - 1, at) << 8;
                        high | self.read_word(addr + 1, at) >> 8
                    }
                }
            }

            #[inline(always)]
            fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
                match self.memory::<4>(addr) {
                    Some(b) => u32::from_be_bytes(*b),
                    None => {
                        u32::from(self.read_u16(addr, at)) << 16
                            | u32::from(self.read_u16(addr.wrapping_add(2) & 0xFF_FFFF, at))
                    }
                }
            }

            #[inline(always)]
            fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
                match self.ram.get_mut((addr as usize).wrapping_sub($ram)) {
                    Some(b) => *b = val,
                    None => {
                        let (val, mask) = cab_gaelco::gaelco::common::byte_lane(addr, val);
                        self.write_word(addr & !1, val, mask, at);
                    }
                }
            }

            #[inline(always)]
            fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
                let place = (addr as usize).wrapping_sub($ram);
                if place < $size - 1 {
                    self.ram[place..place + 2].copy_from_slice(&val.to_be_bytes());
                } else if addr & 1 == 0 {
                    self.write_word(addr, val, 0xFFFF, at);
                } else {
                    self.write_word(addr - 1, val >> 8, 0x00FF, at);
                    self.write_word(addr + 1, val << 8, 0xFF00, at);
                }
            }

            #[inline(always)]
            fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
                let place = (addr as usize).wrapping_sub($ram);
                if place < $size - 3 {
                    self.ram[place..place + 4].copy_from_slice(&val.to_be_bytes());
                } else {
                    self.write_u16(addr, (val >> 16) as u16, at);
                    self.write_u16(addr.wrapping_add(2) & 0xFF_FFFF, val as u16, at);
                }
            }

            #[inline(always)]
            fn ipl(&mut self, _at: u64) -> u8 {
                7 - self.irqs.leading_zeros().min(7) as u8
            }

            fn next_interrupt(&mut self, at: u64) -> u64 {
                if self.irqs == 0 { u64::MAX } else { at }
            }

            fn acknowledge_irq(&mut self, level: u8, _at: u64) -> Option<u8> {
                self.irqs &= !(1 << level);
                None
            }

            #[inline(always)]
            fn write_may_affect_ipl(&self, _addr: u32) -> bool {
                false
            }

            #[inline(always)]
            fn read_is_pure(&self, addr: u32) -> bool {
                addr < $rom_end || addr.wrapping_sub($ram) < $size
            }

            #[inline(always)]
            fn write_is_plain(&self, addr: u32) -> bool {
                addr.wrapping_sub($ram) < $size
            }
        }
    };
}
pub(crate) use bus_020;

/// A 68000's bus for a board with `rom`, `ram` (both words), `irqs`, and `read_parts` and `write_parts` for
/// all else, which get an even address: `self`, the board, where its
/// work RAM is, and the interrupt levels whose lines the program lets go itself, a bit for each.
macro_rules! bus_68000 {
    ($self:ident, $board:ty, $ram:expr, $kept:expr) => {
        impl $board {
            #[inline(always)]
            fn read_any(&mut $self, addr: u32, at: u64) -> u16 {
                let addr = addr & 0xFF_FFFE;
                if let Some(&w) = $self.rom.get(addr as usize >> 1) {
                    return w;
                }
                match $self.ram.get((addr as usize).wrapping_sub($ram) >> 1) {
                    Some(&w) => w,
                    None => $self.read_parts(addr, at),
                }
            }

            #[inline(always)]
            fn write_any(&mut $self, addr: u32, val: u16, mask: u16, at: u64) {
                let addr = addr & 0xFF_FFFE;
                match $self.ram.get_mut((addr as usize).wrapping_sub($ram) >> 1) {
                    Some(w) => cab_gaelco::gaelco::common::merge(w, val, mask),
                    None => $self.write_parts(addr, val, mask, at),
                }
            }
        }

        impl forge_m68000::Bus for $board {
            #[inline(always)]
            fn read_byte(&mut $self, addr: u32, at: u64) -> u8 {
                cab_gaelco::gaelco::common::byte_of($self.read_any(addr, at), addr)
            }

            #[inline(always)]
            fn read_word(&mut $self, addr: u32, at: u64) -> u16 {
                $self.read_any(addr, at)
            }

            #[inline(always)]
            fn write_byte(&mut $self, addr: u32, val: u8, at: u64) {
                let (val, mask) = cab_gaelco::gaelco::common::byte_lane(addr, val);
                $self.write_any(addr, val, mask, at);
            }

            #[inline(always)]
            fn write_word(&mut $self, addr: u32, val: u16, at: u64) {
                $self.write_any(addr, val, 0xFFFF, at);
            }

            fn ipl(&mut $self, at: u64) -> u8 {
                $self.irqs.ipl(at.saturating_sub(4))
            }

            fn ipl_sampled(&mut $self, sample: u64, _at: u64) -> u8 {
                $self.irqs.ipl(sample)
            }

            fn next_interrupt(&mut $self, at: u64) -> u64 {
                $self.irqs.next(at)
            }

            fn acknowledge_interrupt(&mut $self, level: u8, _at: u64) -> Option<u8> {
                if $kept >> level & 1 == 0 {
                    $self.irqs.clear(level);
                }
                None
            }

            #[inline(always)]
            fn write_may_affect_ipl(&$self, addr: u32) -> bool {
                let ram = (addr as usize & 0xFF_FFFF).wrapping_sub($ram) >> 1;
                $kept != 0 && ram >= $self.ram.len()
            }

            #[inline(always)]
            fn read_is_pure(&$self, addr: u32) -> bool {
                let addr = addr as usize & 0xFF_FFFF;
                addr >> 1 < $self.rom.len() || addr.wrapping_sub($ram) >> 1 < $self.ram.len()
            }
        }
    };
}
pub(crate) use bus_68000;

/// Frames of a whole number of the main processor's cycles.
#[derive(Clone, Copy, Debug)]
pub struct Frames {
    /// The processor's clock in Hz, and its cycles a frame, at stock speed.
    hz: u64,
    stock: u64,
    /// The cycles a frame with the speed setting applied.
    now: u64,
    /// What is left of a frame's samples, in cycles times the sample rate.
    rem: u64,
}

impl Frames {
    /// Frames of `cycles` on a processor of `hz`.
    #[must_use]
    pub const fn new(hz: u64, cycles: u64) -> Self {
        Self { hz, stock: cycles, now: cycles, rem: 0 }
    }

    /// Applies the processor speed setting.
    pub fn set_speed(&mut self, percent: u32) {
        self.now = self.stock * u64::from(percent.clamp(25, 400)) / 100;
    }

    /// The processor's clock with the speed setting applied, in Hz.
    #[must_use]
    pub const fn clock(&self) -> u64 {
        self.hz * self.now / self.stock
    }

    /// The frame a processor at `cycles` runs next: its first cycle, `None` for the first frame, which
    /// no vertical blank begins, and its end.
    #[must_use]
    pub const fn bounds(&self, cycles: u64) -> (Option<u64>, u64) {
        let k = cycles / self.now;
        (if k > 0 { Some(k * self.now) } else { None }, (k + 1) * self.now)
    }

    /// The cycle at which line `line` of `lines` starts in a frame that starts at `first`.
    #[must_use]
    pub const fn line(&self, first: u64, line: u32, lines: u32) -> u64 {
        first + self.now * line as u64 / lines as u64
    }

    /// How many 44.1 kHz sample pairs this frame gets.
    pub fn out_samples(&mut self) -> usize {
        let due = self.stock * u64::from(cab_sched::DEFAULT_SAMPLE_RATE) + self.rem;
        self.rem = due % self.hz;
        (due / self.hz) as usize
    }

    /// Forgets the part sample left over.
    pub fn reset(&mut self) {
        self.rem = 0;
    }
}

impl Stateful for Frames {
    fn state(&mut self, io: &mut StateIo) {
        self.rem.state(io);
    }
}
