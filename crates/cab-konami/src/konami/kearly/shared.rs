//! Self-contained shared hardware helpers for early 8-bit Konami arcade boards (1982-1986).
//!
//! Includes:
//! - [`Konami1Cpu`]: Motorola MC6809E with Konami-1 opcode XOR decryption (`konami1.{h,cpp}`)
//! - [`TimepltAudio`]: Time Pilot / Pooyan / Tutankhm / Roc'n Rope Z80 + dual AY-3-8910 + RC filter
//!   sound board (`shared/timeplt_a.{h,cpp}`)
//! - [`TrackfldAudio`] and [`HyprolybAdpcm`]: Track & Field / Hyper Sports / Super Basketball Z80 +
//!   SN76489A + VLM5030 + 8-bit DAC sound board and M6802 + MSM5205 ADPCM bootleg board
//!   (`trackfld_a.{h,cpp}`, `hyprolyb.{h,cpp}`)
//! - [`K005849`]: Konami 005849 custom video and scanline interrupt controller (`k005849.{h,cpp}`)
//! - [`Sn76489Stream`], [`RcFilter3R`], [`DcBlocker`]: native-rate audio helpers
//! - Reusable Konami color PROM, tile/sprite blitting, and ROM region helpers.

use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_msm5205::{BitWidth, Msm5205};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_vlm5030::Vlm5030;
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

// ---------------------------------------------------------------------------
// Konami-1 CPU (MC6809E with opcode XOR decryption)
// ---------------------------------------------------------------------------

/// Decrypts a single Konami-1 opcode byte fetched at `addr` (BSD-3-Clause MAME `konami1.cpp`).
#[inline]
#[must_use]
pub const fn konami1_decrypt_byte(addr: u16, val: u8) -> u8 {
    match addr & 0x0A {
        0x00 => val ^ 0x22,
        0x02 => val ^ 0x82,
        0x08 => val ^ 0x28,
        0x0A => val ^ 0x88,
        _ => val,
    }
}

/// Motorola MC6809E / Konami-1 processor wrapper.
///
/// When `encrypted` is `true`, the first opcode byte fetched during each instruction at
/// `addr >= boundary` is XOR-decrypted using [`konami1_decrypt_byte`], matching the MC6809E
/// `LIC` opcode-fetch latch on Konami-1 custom modules (`konami1.cpp`).
#[derive(Clone, Debug)]
pub struct Konami1Cpu {
    /// Underlying MC6809 core.
    pub cpu: M6809Cpu,
    /// Whether Konami-1 opcode decryption is active.
    pub encrypted: bool,
    /// Minimum address at which opcode decryption is applied (usually `0x0000` or `0x8000`).
    pub boundary: u16,
}

struct Konami1Bus<'a, B: M6809Bus> {
    inner: &'a mut B,
    encrypted: bool,
    boundary: u16,
    first_fetch: bool,
}

impl<B: M6809Bus> M6809Bus for Konami1Bus<'_, B> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.inner.read(addr)
    }

    #[inline]
    fn fetch(&mut self, addr: u16) -> u8 {
        let raw = self.inner.fetch(addr);
        if self.first_fetch {
            self.first_fetch = false;
            if self.encrypted && addr >= self.boundary {
                let dec = konami1_decrypt_byte(addr, raw);
                if dec == 0x10 || dec == 0x11 {
                    self.first_fetch = true;
                }
                return dec;
            }
        }
        raw
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.inner.write(addr, val);
    }

    #[inline]
    fn idle(&mut self, cycles: u32) {
        self.inner.idle(cycles);
    }
}

impl Konami1Cpu {
    /// Creates a new MC6809E / Konami-1 CPU.
    #[must_use]
    pub const fn new(encrypted: bool, boundary: u16) -> Self {
        Self { cpu: M6809Cpu::new(), encrypted, boundary }
    }

    /// Resets the CPU from the `$FFFE..=$FFFF` reset vector (raw data read, never decrypted).
    pub fn reset(&mut self, bus: &mut impl M6809Bus) {
        self.cpu.reset(bus);
    }

    /// Executes one instruction and returns exact E-clock cycles consumed.
    #[inline]
    pub fn step(&mut self, bus: &mut impl M6809Bus) -> u32 {
        let mut wrapped = Konami1Bus {
            inner: bus,
            encrypted: self.encrypted,
            boundary: self.boundary,
            first_fetch: true,
        };
        self.cpu.step(&mut wrapped)
    }

    /// Runs at least `target_cycles` E-clock cycles, returning total cycles executed.
    pub fn run_cycles(&mut self, bus: &mut impl M6809Bus, target_cycles: u32) -> u32 {
        let mut done = 0u32;
        while done < target_cycles {
            done = done.saturating_add(self.step(bus));
        }
        done
    }

    /// Asserts or clears the IRQ line.
    #[inline]
    pub fn set_irq(&mut self, asserted: bool) {
        self.cpu.set_irq(asserted);
    }

    /// Asserts or clears the FIRQ line.
    #[inline]
    pub fn set_firq(&mut self, asserted: bool) {
        self.cpu.set_firq(asserted);
    }

    /// Asserts or clears the edge-triggered NMI line.
    #[inline]
    pub fn set_nmi(&mut self, asserted: bool) {
        self.cpu.set_nmi(asserted);
    }
}

impl Stateful for Konami1Cpu {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"K1CP", 1, |io, _| {
            self.cpu.state(io);
            self.encrypted.state(io);
            self.boundary.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Audio helpers: DC blocker, AY-3-8910 DAC table, RC filter, SN76489 stream
// ---------------------------------------------------------------------------

/// General Instrument AY-3-8910 4-bit logarithmic DAC table (3.0 dB/step, 0 = silent, 15 = 1.0).
pub const AY8910_DAC_LEVELS: [f32; 16] = [
    0.0,
    0.007943282,
    0.011220185,
    0.015848932,
    0.022_387_21,
    0.031_622_78,
    0.044_668_36,
    0.063_095_73,
    0.08912509,
    0.12589254,
    0.17782794,
    0.25118864,
    0.3548134,
    0.5011872,
    0.70794576,
    1.0,
];

/// Returns the linear amplitude (`0.0..=1.0`) of one AY-3-8910 channel (`0..3`).
#[inline]
#[must_use]
pub fn ay8910_channel_f32(ay: &Ym2149, ch: usize) -> f32 {
    let idx = usize::from(ay.channel(ch)).min(15);
    AY8910_DAC_LEVELS[idx]
}

/// First-order AC-coupling DC blocker to keep unipolar AY/DAC idle floors centered at zero.
#[derive(Clone, Debug, Default)]
pub struct DcBlocker {
    prev_in: f32,
    prev_out: f32,
}

impl DcBlocker {
    /// Creates a cleared DC blocker.
    #[must_use]
    pub const fn new() -> Self {
        Self { prev_in: 0.0, prev_out: 0.0 }
    }

    /// Resets filter memory to zero.
    pub fn reset(&mut self) {
        self.prev_in = 0.0;
        self.prev_out = 0.0;
    }

    /// Processes one sample at 44.1 kHz (`R = 0.996`, cutoff ~28 Hz).
    #[inline]
    pub fn step(&mut self, x: f32) -> f32 {
        self.step_with_r(x, 0.996)
    }

    /// Processes one sample with an explicit pole `r` (e.g. `0.9992` for ~28 Hz at ~224 kHz).
    #[inline]
    pub fn step_with_r(&mut self, x: f32, r: f32) -> f32 {
        let y = x - self.prev_in + r * self.prev_out;
        self.prev_in = x;
        // Flush subnormals to zero for strict determinism and zero idle floor.
        self.prev_out = if y.abs() < 1e-12 { 0.0 } else { y };
        self.prev_out
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DCBL", 1, |io, _| {
            self.prev_in.state(io);
            self.prev_out.state(io);
        });
    }
}

/// Single-pole RC low-pass filter matching MAME `FILTER_RC::LOWPASS_3R(1000, 5100, 0, C)`.
///
/// Used on Konami's AY-3-8910 boards (`timeplt_a`, `gyruss`, `junofrst`, `megazone`, `pandoras`).
#[derive(Clone, Debug)]
pub struct RcFilter3R {
    cap_bits: u8,
    k: f32,
    gain: f32,
    state: f32,
}

impl Default for RcFilter3R {
    fn default() -> Self {
        Self::new()
    }
}

impl RcFilter3R {
    /// Creates an unfiltered RC stage (`C = 0`).
    #[must_use]
    pub fn new() -> Self {
        let mut f = Self { cap_bits: 0, k: 1.0, gain: 1.0, state: 0.0 };
        f.set_konami_caps(0);
        f
    }

    /// Resets filter state to zero while keeping configured capacitance.
    pub fn reset(&mut self) {
        self.state = 0.0;
    }

    /// Sets the Konami 2-bit filter capacitor select (`bit 0 = 0.220 uF`, `bit 1 = 0.047 uF`,
    /// `R1 = 1000 ohm`, `R2 = 5100 ohm` from `timeplt_a.cpp`).
    pub fn set_konami_caps(&mut self, bits: u8) {
        self.set_konami_caps_at_rate(bits, f64::from(DEFAULT_SAMPLE_RATE));
    }

    /// Sets the Konami 2-bit filter capacitor select at a custom `sample_rate` Hz.
    pub fn set_konami_caps_at_rate(&mut self, bits: u8, sample_rate: f64) {
        let bits = bits & 3;
        self.cap_bits = bits;
        let mut c_pf = 0.0f64;
        if (bits & 1) != 0 {
            c_pf += 220_000.0;
        }
        if (bits & 2) != 0 {
            c_pf += 47_000.0;
        }
        let r1 = 1000.0f64;
        let r2 = 5100.0f64;
        let r_eff = (r1 * r2) / (r1 + r2);
        self.gain = (r2 / (r1 + r2)) as f32;
        if c_pf > 0.0 {
            let c_f = c_pf * 1e-12;
            let dt = 1.0 / sample_rate;
            self.k = (1.0 - (-dt / (r_eff * c_f)).exp()) as f32;
        } else {
            self.k = 1.0;
        }
    }

    /// Returns the currently selected 2-bit capacitor mask.
    #[inline]
    #[must_use]
    pub const fn cap_bits(&self) -> u8 {
        self.cap_bits
    }

    /// Processes one 44.1 kHz input sample.
    #[inline]
    pub fn step(&mut self, x: f32) -> f32 {
        let target = x * self.gain;
        self.state += self.k * (target - self.state);
        if self.state.abs() < 1e-12 {
            self.state = 0.0;
        }
        self.state
    }
}

impl Stateful for RcFilter3R {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RC3R", 1, |io, _| {
            self.cap_bits.state(io);
            self.state.state(io);
            if io.loading() {
                let b = self.cap_bits;
                self.set_konami_caps(b);
            }
        });
    }
}

/// Native-rate SN76489A / SN76496 stream adapter wrapping [`forge_sn76489::Psg`].
///
/// Tracks per-frame input clock advancement cleanly and mixes via [`AudioMixer::mix_resampled_stereo`].
#[derive(Clone, Debug)]
pub struct Sn76489Stream {
    /// Underlying TI SN76489 PSG core.
    pub psg: Sn76489,
    /// Input clock frequency in Hz.
    clock_hz: u32,
    /// Running PSG clock timestamp in input clocks.
    clock_pos: u64,
    /// Fractional clock remainder accumulator (scaled by `1000`).
    clock_frac_num: u64,
}

impl Sn76489Stream {
    /// Creates a new TI SN76489A stream clocked at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32) -> Self {
        Self { psg: Sn76489::new(SnKind::Ti), clock_hz, clock_pos: 0, clock_frac_num: 0 }
    }

    /// Resets the SN76489A to power-on silence.
    pub fn reset(&mut self) {
        self.psg = Sn76489::new(SnKind::Ti);
        self.clock_pos = 0;
        self.clock_frac_num = 0;
    }

    /// Writes a byte to the SN76489A at `frame_offset_clocks` clocks into the current frame.
    pub fn write(&mut self, val: u8, frame_offset_clocks: u64) {
        let target = self.clock_pos.saturating_add(frame_offset_clocks);
        let _ = self.psg.write(val, target);
    }

    /// Advances the SN76489A by one full video frame at `refresh_hz`, mixing into `mixer`.
    pub fn finish_frame(
        &mut self,
        refresh_hz: f64,
        mixer: &mut AudioMixer,
        gain_q8: i32,
        render_audio: bool,
    ) {
        let clocks_per_frame_milli =
            (f64::from(self.clock_hz) * 1000.0 / refresh_hz).round() as u64;
        let total_milli = self.clock_frac_num + clocks_per_frame_milli;
        let step_clocks = total_milli / 1000;
        self.clock_frac_num = total_milli % 1000;
        self.clock_pos = self.clock_pos.saturating_add(step_clocks);
        self.psg.run_to(self.clock_pos);
        if render_audio {
            mixer.mix_resampled_stereo(self.psg.samples(), gain_q8);
        }
        self.psg.clear();
    }

    /// Advances the SN76489A by an exact integer number of `step_clocks` input clocks, mixing into
    /// `mixer`.
    pub fn finish_frame_exact(
        &mut self,
        step_clocks: u64,
        mixer: &mut AudioMixer,
        gain_q8: i32,
        render_audio: bool,
    ) {
        self.clock_pos = self.clock_pos.saturating_add(step_clocks);
        self.psg.run_to(self.clock_pos);
        if render_audio {
            mixer.mix_resampled_stereo(self.psg.samples(), gain_q8);
        }
        self.psg.clear();
    }
}

impl Stateful for Sn76489Stream {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SNST", 1, |io, _| {
            self.psg.state(io);
            self.clock_hz.state(io);
            self.clock_pos.state(io);
            self.clock_frac_num.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Time Pilot Audio Board (`shared/timeplt_a.{h,cpp}`)
// ---------------------------------------------------------------------------

/// Bi-quinary 74LS90 timer clock table read through AY1 Port B (`timeplt_a.cpp`).
pub const TIMEPLT_TIMER_TABLE: [u8; 10] =
    [0x00, 0x10, 0x20, 0x30, 0x40, 0x90, 0xA0, 0xB0, 0xA0, 0xD0];

/// Time Pilot / Pooyan / Tutankhm / Roc'n Rope Z80 + dual AY-3-8910 + 6-channel RC filter audio
/// board (`src/mame/shared/timeplt_a.{h,cpp}`).
#[derive(Clone, Debug)]
pub struct TimepltAudio {
    rom: Vec<u8>,
    ram: [u8; 0x400],
    z80: Z80Cpu,
    ay: [Ym2149; 2],
    ay_addr: [u8; 2],
    filters: [[RcFilter3R; 3]; 2],
    dc: DcBlocker,
    sound_latch: u8,
    last_irq_state: bool,
    irq_pending: bool,
    muted: bool,
    locomotn_map: bool,
    clock_hz: u32,
    ay_clock_acc: u64,
    z80_cycle_acc: u64,
    sample_buf: Vec<i16>,
}

struct TimepltAudioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x400],
    ay: &'a mut [Ym2149; 2],
    ay_addr: &'a mut [u8; 2],
    filters: &'a mut [[RcFilter3R; 3]; 2],
    sound_latch: u8,
    irq_pending: &'a mut bool,
    locomotn_map: bool,
}

impl TimepltAudioBus<'_> {
    fn write_filter(&mut self, offset: u16) {
        self.filters[1][0].set_konami_caps((offset & 3) as u8);
        self.filters[1][1].set_konami_caps(((offset >> 2) & 3) as u8);
        self.filters[1][2].set_konami_caps(((offset >> 4) & 3) as u8);
        self.filters[0][0].set_konami_caps(((offset >> 6) & 3) as u8);
        self.filters[0][1].set_konami_caps(((offset >> 8) & 3) as u8);
        self.filters[0][2].set_konami_caps(((offset >> 10) & 3) as u8);
    }
}

impl Z80Bus for TimepltAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if self.locomotn_map {
            match address {
                0x0000..=0x1FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x2000..=0x2FFF => self.ram[usize::from(address & 0x3FF)],
                0x4000..=0x4FFF => {
                    let timer = TIMEPLT_TIMER_TABLE[((at / 512) % 10) as usize];
                    self.ay[0].set_port_a(self.sound_latch);
                    self.ay[0].set_port_b(timer);
                    self.ay[0].read(self.ay_addr[0])
                }
                0x6000..=0x6FFF => self.ay[1].read(self.ay_addr[1]),
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x2FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x3000..=0x3FFF => self.ram[usize::from(address & 0x3FF)],
                0x4000..=0x4FFF => {
                    let timer = TIMEPLT_TIMER_TABLE[((at / 512) % 10) as usize];
                    self.ay[0].set_port_a(self.sound_latch);
                    self.ay[0].set_port_b(timer);
                    self.ay[0].read(self.ay_addr[0])
                }
                0x6000..=0x6FFF => self.ay[1].read(self.ay_addr[1]),
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.locomotn_map {
            match address {
                0x2000..=0x2FFF => self.ram[usize::from(address & 0x3FF)] = value,
                0x3000..=0x3FFF => self.write_filter(address & 0x0FFF),
                0x4000..=0x4FFF => self.ay[0].write(self.ay_addr[0], value),
                0x5000..=0x5FFF => self.ay_addr[0] = value & 0x0F,
                0x6000..=0x6FFF => self.ay[1].write(self.ay_addr[1], value),
                0x7000..=0x7FFF => self.ay_addr[1] = value & 0x0F,
                _ => {}
            }
        } else {
            match address {
                0x3000..=0x3FFF => self.ram[usize::from(address & 0x3FF)] = value,
                0x4000..=0x4FFF => self.ay[0].write(self.ay_addr[0], value),
                0x5000..=0x5FFF => self.ay_addr[0] = value & 0x0F,
                0x6000..=0x6FFF => self.ay[1].write(self.ay_addr[1], value),
                0x7000..=0x7FFF => self.ay_addr[1] = value & 0x0F,
                0x8000..=0xFFFF => self.write_filter(address & 0x7FFF),
                _ => {}
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

impl TimepltAudio {
    /// Default sound CPU and AY-3-8910 clock (`14.318181 MHz / 8 = 1_789_772 Hz`).
    pub const DEFAULT_CLOCK_HZ: u32 = 1_789_772;

    /// Creates a new Time Pilot audio board from `rom` (`timeplt_audio:tpsound`).
    #[must_use]
    pub fn new(rom: Vec<u8>, clock_hz: u32, locomotn_map: bool) -> Self {
        Self {
            rom,
            ram: [0; 0x400],
            z80: crate::z80::power_on(),
            ay: [Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 2],
            filters: [
                [RcFilter3R::new(), RcFilter3R::new(), RcFilter3R::new()],
                [RcFilter3R::new(), RcFilter3R::new(), RcFilter3R::new()],
            ],
            dc: DcBlocker::new(),
            sound_latch: 0,
            last_irq_state: false,
            irq_pending: false,
            muted: false,
            locomotn_map,
            clock_hz: clock_hz.max(100_000),
            ay_clock_acc: 0,
            z80_cycle_acc: 0,
            sample_buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the sound CPU, AY-3-8910 chips, filters, and latches.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.z80.reset();
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 2];
        for grp in &mut self.filters {
            for f in grp {
                f.set_konami_caps(0);
                f.reset();
            }
        }
        self.dc.reset();
        self.sound_latch = 0;
        self.last_irq_state = false;
        self.irq_pending = false;
        self.muted = false;
        self.ay_clock_acc = 0;
        self.z80_cycle_acc = 0;
    }

    /// Writes the 8-bit command byte latched from the main CPU (`sound_data_w`).
    #[inline]
    pub fn write_command(&mut self, data: u8) {
        self.sound_latch = data;
    }

    /// Drives the rising-edge sound IRQ trigger pin (`sh_irqtrigger_w`).
    #[inline]
    pub fn set_irq_trigger(&mut self, high: bool) {
        if !self.last_irq_state && high {
            self.irq_pending = true;
        }
        self.last_irq_state = high;
    }

    /// Pulses the sound IRQ directly (used by drivers whose hardware pulses the latch strobe).
    #[inline]
    pub fn pulse_irq(&mut self) {
        self.irq_pending = true;
    }

    /// Controls the LA4460 DC audio mute pin (`mute_w`).
    #[inline]
    pub fn set_mute(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// Advances the sound board by `sample_count` output samples at `44.1 kHz` and mixes into
    /// `mixer`.
    pub fn step_samples(
        &mut self,
        sample_count: usize,
        mixer: &mut AudioMixer,
        gain_q8: i32,
        render_audio: bool,
    ) {
        if sample_count == 0 {
            return;
        }
        self.sample_buf.clear();
        let sr = u64::from(DEFAULT_SAMPLE_RATE);
        let clk = u64::from(self.clock_hz);

        for _ in 0..sample_count {
            self.z80_cycle_acc += clk;
            let z80_step = self.z80_cycle_acc / sr;
            self.z80_cycle_acc %= sr;
            if z80_step > 0 {
                let target = self.z80.cycles().saturating_add(z80_step);
                let mut bus = TimepltAudioBus {
                    rom: &self.rom,
                    ram: &mut self.ram,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    filters: &mut self.filters,
                    sound_latch: self.sound_latch,
                    irq_pending: &mut self.irq_pending,
                    locomotn_map: self.locomotn_map,
                };
                self.z80.run(&mut bus, target);
            }

            self.ay_clock_acc += clk;
            let ay_step = (self.ay_clock_acc / sr) as u32;
            self.ay_clock_acc %= sr;
            if ay_step > 0 {
                self.ay[0].clock_many(ay_step);
                self.ay[1].clock_many(ay_step);
            }

            if render_audio {
                let mut sum = 0.0f32;
                for chip in 0..2 {
                    for ch in 0..3 {
                        let raw = ay8910_channel_f32(&self.ay[chip], ch);
                        sum += self.filters[chip][ch].step(raw);
                    }
                }
                let ac = self.dc.step(sum);
                let sample =
                    if self.muted { 0 } else { (ac * 6_500.0).clamp(-32767.0, 32767.0) as i16 };
                self.sample_buf.push(sample);
            }
        }

        if render_audio {
            mixer.mix_mono(&self.sample_buf, gain_q8);
        }
    }
}

impl Stateful for TimepltAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPLA", 1, |io, _| {
            self.ram.state(io);
            self.z80.state(io);
            self.ay[0].state(io);
            self.ay[1].state(io);
            self.ay_addr.state(io);
            for grp in &mut self.filters {
                for f in grp {
                    f.state(io);
                }
            }
            self.dc.state(io);
            self.sound_latch.state(io);
            self.last_irq_state.state(io);
            self.irq_pending.state(io);
            self.muted.state(io);
            self.ay_clock_acc.state(io);
            self.z80_cycle_acc.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Hyper Olympics Bootleg ADPCM Sound Board (`hyprolyb.{h,cpp}`)
// ---------------------------------------------------------------------------

/// Bootleg Hyper Olympics / Hyper Sports M6802 + MSM5205 4-bit ADPCM speech board (`hyprolyb.cpp`).
#[derive(Clone, Debug)]
pub struct HyprolybAdpcm {
    rom: Vec<u8>,
    ram: [u8; 0x80],
    cpu: M6800Cpu,
    msm: Msm5205,
    latch: u8,
    adpcm_ready: u8,
    adpcm_busy: bool,
    vck_ready: u8,
    cpu_cycle_acc: u64,
    msm_clock_acc: u64,
    dc: DcBlocker,
}

struct HyprolybBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x80],
    msm: &'a mut Msm5205,
    latch: u8,
    adpcm_ready: &'a mut u8,
    adpcm_busy: &'a mut bool,
    vck_ready: &'a mut u8,
}

impl M6800Bus for HyprolybBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x007F => self.ram[usize::from(addr)],
            0x1000..=0x1003 => {
                // PIA6821 / custom latch interface used by hyprolyb (`hyprolyb.cpp`, `trackfld.cpp`)
                match addr & 3 {
                    0 => {
                        *self.adpcm_ready = 0;
                        self.latch
                    }
                    1 => *self.adpcm_ready,
                    2 => {
                        let old = *self.vck_ready;
                        *self.vck_ready = 0;
                        old
                    }
                    _ => 0xFF,
                }
            }
            0x8000..=0xFFFF => {
                if self.rom.is_empty() {
                    0xFF
                } else {
                    self.rom[usize::from(addr) % self.rom.len()]
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x007F => self.ram[usize::from(addr)] = val,
            0x1000..=0x1003 => {
                if (addr & 3) == 1 || (addr & 3) == 2 {
                    self.msm.write_data(val & 0x0F);
                    *self.adpcm_busy = (val & 0x80) == 0;
                }
            }
            0x4000 => {
                self.msm.write_data(val & 0x0F);
                *self.adpcm_busy = (val & 0x80) == 0;
            }
            _ => {}
        }
    }
}

impl HyprolybAdpcm {
    /// Creates a new `hyprolyb` ADPCM board with its 64 KiB M6802 ROM image.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_prescaler_code(0); // 384 kHz / 96 = 4 kHz (`S96_4B`)
        let mut s = Self {
            rom,
            ram: [0; 0x80],
            cpu: M6800Cpu::new(M6800Variant::M6802),
            msm,
            latch: 0,
            adpcm_ready: 0,
            adpcm_busy: false,
            vck_ready: 0,
            cpu_cycle_acc: 0,
            msm_clock_acc: 0,
            dc: DcBlocker::new(),
        };
        s.reset();
        s
    }

    /// Resets the M6802 CPU and MSM5205 ADPCM chip.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_prescaler_code(0);
        self.latch = 0;
        self.adpcm_ready = 0;
        self.adpcm_busy = false;
        self.vck_ready = 0;
        self.cpu_cycle_acc = 0;
        self.msm_clock_acc = 0;
        self.dc.reset();
        if !self.rom.is_empty() {
            let mut bus = HyprolybBus {
                rom: &self.rom,
                ram: &mut self.ram,
                msm: &mut self.msm,
                latch: self.latch,
                adpcm_ready: &mut self.adpcm_ready,
                adpcm_busy: &mut self.adpcm_busy,
                vck_ready: &mut self.vck_ready,
            };
            self.cpu.reset(&mut bus);
        }
    }

    /// Writes a phrase/command byte from the Z80 sound CPU.
    #[inline]
    pub fn write(&mut self, data: u8) {
        self.latch = data;
        self.adpcm_ready = 0x80;
    }

    /// Returns busy status bit (`0x10` if busy, `0x00` if idle).
    #[inline]
    #[must_use]
    pub const fn busy_r(&self) -> u8 {
        if self.adpcm_busy { 0x10 } else { 0x00 }
    }

    /// Advances one 44.1 kHz sample and returns the AC-coupled ADPCM PCM sample.
    pub fn step_sample(&mut self) -> i16 {
        if self.rom.is_empty() {
            return 0;
        }
        let sr = u64::from(DEFAULT_SAMPLE_RATE);
        // M6802 clocked at 14.318181 MHz / 8 / 4 (~447 kHz E-clock; MAME uses 14.318181/8 = 1.79 MHz / 4)
        self.cpu_cycle_acc += 447_443;
        let cpu_steps = (self.cpu_cycle_acc / sr) as u32;
        self.cpu_cycle_acc %= sr;
        if cpu_steps > 0 {
            let mut bus = HyprolybBus {
                rom: &self.rom,
                ram: &mut self.ram,
                msm: &mut self.msm,
                latch: self.latch,
                adpcm_ready: &mut self.adpcm_ready,
                adpcm_busy: &mut self.adpcm_busy,
                vck_ready: &mut self.vck_ready,
            };
            let mut done = 0u32;
            while done < cpu_steps {
                done = done.saturating_add(self.cpu.step(&mut bus));
            }
        }

        // MSM5205 at 384 kHz
        self.msm_clock_acc += 384_000;
        let msm_clks = (self.msm_clock_acc / sr) as u32;
        self.msm_clock_acc %= sr;
        if msm_clks > 0 {
            let edges = self.msm.step_clocks(msm_clks);
            if edges > 0 {
                self.vck_ready = 0x80;
            }
        }

        let ac = self.dc.step(f32::from(self.msm.output()));
        ac.clamp(-32767.0, 32767.0) as i16
    }
}

impl Stateful for HyprolybAdpcm {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HYPA", 1, |io, _| {
            self.ram.state(io);
            self.cpu.state(io);
            self.msm.state(io);
            self.latch.state(io);
            self.adpcm_ready.state(io);
            self.adpcm_busy.state(io);
            self.vck_ready.state(io);
            self.cpu_cycle_acc.state(io);
            self.msm_clock_acc.state(io);
            self.dc.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Track & Field / Hyper Sports Audio Board (`trackfld_a.{h,cpp}`)
// ---------------------------------------------------------------------------

/// Hardware variant of the Konami Track & Field / Hyper Sports Z80 sound board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackfldAudioMode {
    /// Track & Field standard sound map (`trackfld.cpp`: Z80 + SN76489A + VLM5030 + 8-bit DAC).
    Trackfld,
    /// Hyper Sports / Road Fighter / Super Basketball sound map (`hyperspt.cpp`, `sbasketb.cpp`).
    Hyperspt,
}

/// Konami Track & Field / Hyper Sports / Super Basketball sound board (`trackfld_a.{h,cpp}`).
///
/// Hardware:
/// - Z80 at `3.579545 MHz` (`14.318181 MHz / 4`)
/// - TI SN76489A at `1.7897725 MHz` (`14.318181 MHz / 8`)
/// - Sanyo VLM5030 speech synthesizer at `3.579545 MHz` (or bootleg [`HyprolybAdpcm`])
/// - 8-bit R2R DAC with AC-coupling DC blocker
/// - 74LS393 ripple-counter timer (`z80_cycles / 1024`)
#[derive(Clone, Debug)]
pub struct TrackfldAudio {
    mode: TrackfldAudioMode,
    rom: Vec<u8>,
    vlm_rom: Vec<u8>,
    ram: [u8; 0x800],
    z80: Z80Cpu,
    sn: Sn76489,
    sn_clock_pos: u64,
    sn_latch: u8,
    vlm: Vlm5030,
    adpcm: Option<HyprolybAdpcm>,
    dac_val: u8,
    dac_dc: DcBlocker,
    sound_latch: u8,
    last_irq_state: bool,
    irq_pending: bool,
    z80_cycle_acc: u64,
    sn_clock_acc: u64,
    dac_vlm_buf: Vec<i16>,
}

struct TrackfldAudioBus<'a> {
    mode: TrackfldAudioMode,
    rom: &'a [u8],
    vlm_rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    sn: &'a mut Sn76489,
    sn_clock_pos: u64,
    sn_latch: &'a mut u8,
    vlm: &'a mut Vlm5030,
    adpcm: &'a mut Option<HyprolybAdpcm>,
    dac_val: &'a mut u8,
    sound_latch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for TrackfldAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.mode {
            TrackfldAudioMode::Trackfld => match address {
                0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x4000..=0x5FFF => self.ram[usize::from(address & 0x3FF)],
                0x6000..=0x7FFF => self.sound_latch,
                0x8000..=0x9FFF => ((at / 1024) & 0x0F) as u8,
                0xC000..=0xDFFF => {
                    let _ = self.sn.write(*self.sn_latch, self.sn_clock_pos);
                    0xFF
                }
                0xE000..=0xFFFF if (address & 7) == 2 => {
                    if let Some(adpcm) = self.adpcm.as_ref() {
                        adpcm.busy_r()
                    } else if !self.vlm_rom.is_empty() && self.vlm.bsy() {
                        0x10
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            },
            TrackfldAudioMode::Hyperspt => match address {
                0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x4000..=0x47FF => self.ram[usize::from(address & 0x7FF)],
                0x6000..=0x7FFF => self.sound_latch,
                0x8000..=0x9FFF => {
                    let timer = ((at / 1024) & 0x03) as u8;
                    let busy = if let Some(adpcm) = self.adpcm.as_ref() {
                        if adpcm.busy_r() != 0 { 0x04 } else { 0x00 }
                    } else if !self.vlm_rom.is_empty() && self.vlm.bsy() {
                        0x04
                    } else {
                        0x00
                    };
                    timer | busy
                }
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.mode {
            TrackfldAudioMode::Trackfld => match address {
                0x4000..=0x5FFF => self.ram[usize::from(address & 0x3FF)] = value,
                0xA000..=0xBFFF => *self.sn_latch = value,
                0xC000..=0xDFFF => {
                    let _ = self.sn.write(*self.sn_latch, self.sn_clock_pos);
                }
                0xE000..=0xFFFF => match address & 7 {
                    0 => *self.dac_val = value,
                    3 => {
                        if self.adpcm.is_none() {
                            self.vlm.set_st((address & 0x0100) != 0, self.vlm_rom);
                            self.vlm.set_rst((address & 0x0200) != 0);
                        }
                    }
                    4 => {
                        if let Some(adpcm) = self.adpcm.as_mut() {
                            adpcm.write(value);
                        } else {
                            self.vlm.write_data(value);
                        }
                    }
                    _ => {}
                },
                _ => {}
            },
            TrackfldAudioMode::Hyperspt => match address {
                0x4000..=0x47FF => self.ram[usize::from(address & 0x7FF)] = value,
                0xA000..=0xBFFF => {
                    if let Some(adpcm) = self.adpcm.as_mut() {
                        adpcm.write(value);
                    } else {
                        self.vlm.write_data(value);
                    }
                }
                0xC000..=0xDFFF => {
                    if self.adpcm.is_none() {
                        self.vlm.set_st((address & 0x0010) != 0, self.vlm_rom);
                        self.vlm.set_rst((address & 0x0020) != 0);
                    }
                }
                0xE000..=0xFFFF => match address & 3 {
                    0 => *self.dac_val = value,
                    1 => *self.sn_latch = value,
                    2 => {
                        let _ = self.sn.write(*self.sn_latch, self.sn_clock_pos);
                    }
                    _ => {}
                },
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

impl TrackfldAudio {
    /// Sound Z80 clock frequency (`14.318181 MHz / 4 = 3_579_545 Hz`).
    pub const Z80_CLOCK_HZ: u32 = 3_579_545;
    /// SN76489A clock frequency (`14.318181 MHz / 8 = 1_789_772 Hz`).
    pub const SN_CLOCK_HZ: u32 = 1_789_772;

    /// Creates a new Track & Field / Hyper Sports sound board.
    #[must_use]
    pub fn new(
        mode: TrackfldAudioMode,
        rom: Vec<u8>,
        vlm_rom: Vec<u8>,
        adpcm_rom: Option<Vec<u8>>,
    ) -> Self {
        Self {
            mode,
            rom,
            vlm_rom,
            ram: [0; 0x800],
            z80: crate::z80::power_on(),
            sn: Sn76489::new(SnKind::Ti),
            sn_clock_pos: 0,
            sn_latch: 0,
            vlm: Vlm5030::new(Self::Z80_CLOCK_HZ),
            adpcm: adpcm_rom.map(HyprolybAdpcm::new),
            dac_val: 0x80,
            dac_dc: DcBlocker::new(),
            sound_latch: 0,
            last_irq_state: false,
            irq_pending: false,
            z80_cycle_acc: 0,
            sn_clock_acc: 0,
            dac_vlm_buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the sound board to power-on state.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.z80.reset();
        self.sn = Sn76489::new(SnKind::Ti);
        self.sn_clock_pos = 0;
        self.sn_latch = 0;
        self.vlm.reset();
        if let Some(a) = self.adpcm.as_mut() {
            a.reset();
        }
        self.dac_val = 0x80;
        self.dac_dc.reset();
        self.sound_latch = 0;
        self.last_irq_state = false;
        self.irq_pending = false;
        self.z80_cycle_acc = 0;
        self.sn_clock_acc = 0;
    }

    /// Writes the 8-bit command latch from the main CPU.
    #[inline]
    pub fn write_command(&mut self, data: u8) {
        self.sound_latch = data;
    }

    /// Drives the rising-edge sound IRQ trigger pin (`sh_irqtrigger_w`).
    #[inline]
    pub fn set_irq_trigger(&mut self, high: bool) {
        if !self.last_irq_state && high {
            self.irq_pending = true;
        }
        self.last_irq_state = high;
    }

    /// Writes directly to the SN76489A latch (for boards where the main CPU can also latch).
    #[inline]
    pub fn write_dac_direct(&mut self, val: u8) {
        self.dac_val = val;
    }

    /// Advances the Track & Field / Hyper Sports sound board by `sample_count` output samples at
    /// `44.1 kHz` and mixes SN76489A + VLM5030/ADPCM + 8-bit DAC into `mixer`.
    pub fn step_samples(
        &mut self,
        sample_count: usize,
        mixer: &mut AudioMixer,
        gain_q8: i32,
        render_audio: bool,
    ) {
        if sample_count == 0 {
            return;
        }
        self.dac_vlm_buf.clear();
        let sr = u64::from(DEFAULT_SAMPLE_RATE);
        let z80_clk = u64::from(Self::Z80_CLOCK_HZ);
        let sn_clk = u64::from(Self::SN_CLOCK_HZ);

        for _ in 0..sample_count {
            self.z80_cycle_acc += z80_clk;
            let z80_step = self.z80_cycle_acc / sr;
            self.z80_cycle_acc %= sr;

            self.sn_clock_acc += sn_clk;
            let sn_step = self.sn_clock_acc / sr;
            self.sn_clock_acc %= sr;
            self.sn_clock_pos = self.sn_clock_pos.saturating_add(sn_step);

            if z80_step > 0 {
                let target = self.z80.cycles().saturating_add(z80_step);
                let mut bus = TrackfldAudioBus {
                    mode: self.mode,
                    rom: &self.rom,
                    vlm_rom: &self.vlm_rom,
                    ram: &mut self.ram,
                    sn: &mut self.sn,
                    sn_clock_pos: self.sn_clock_pos,
                    sn_latch: &mut self.sn_latch,
                    vlm: &mut self.vlm,
                    adpcm: &mut self.adpcm,
                    dac_val: &mut self.dac_val,
                    sound_latch: self.sound_latch,
                    irq_pending: &mut self.irq_pending,
                };
                self.z80.run(&mut bus, target);
            }

            let vlm_or_adpcm = if let Some(adpcm) = self.adpcm.as_mut() {
                adpcm.step_sample()
            } else if !self.vlm_rom.is_empty() {
                self.vlm.step_output_sample(&self.vlm_rom, DEFAULT_SAMPLE_RATE)
            } else {
                0
            };

            if render_audio {
                let dac_centered = (f32::from(self.dac_val) - 128.0) * 140.0;
                let dac_ac = self.dac_dc.step(dac_centered);
                let mixed = (dac_ac as i32)
                    .saturating_add((i32::from(vlm_or_adpcm) * 3) >> 2)
                    .clamp(-32767, 32767) as i16;
                self.dac_vlm_buf.push(mixed);
            }
        }

        self.sn.run_to(self.sn_clock_pos);
        if render_audio {
            mixer.mix_resampled_stereo(self.sn.samples(), (gain_q8 * 3) >> 2);
            mixer.mix_mono(&self.dac_vlm_buf, gain_q8);
        }
        self.sn.clear();
    }
}

impl Stateful for TrackfldAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TRFA", 1, |io, _| {
            self.ram.state(io);
            self.z80.state(io);
            self.sn.state(io);
            self.sn_clock_pos.state(io);
            self.sn_latch.state(io);
            self.vlm.state(io);
            if let Some(a) = self.adpcm.as_mut() {
                a.state(io);
            }
            self.dac_val.state(io);
            self.dac_dc.state(io);
            self.sound_latch.state(io);
            self.last_irq_state.state(io);
            self.irq_pending.state(io);
            self.z80_cycle_acc.state(io);
            self.sn_clock_acc.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Konami 005849 Video / Interrupt Controller (`k005849.{h,cpp}`)
// ---------------------------------------------------------------------------

/// Interrupt triggers emitted by [`K005849::step_scanline`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct K005849IrqEvents {
    /// True when NMI is asserted on this scanline (`8x` per frame at `(line & 0x1F) == 0x10`).
    pub nmi: bool,
    /// True when VBlank IRQ is asserted (`line == 240`).
    pub irq: bool,
    /// True when alternating-frame FIRQ is asserted (`line == 240`, odd frames).
    pub firq: bool,
}

/// Konami 005849 custom video and scanline interrupt controller (`k005849.{h,cpp}`).
///
/// Used by Green Beret (`gberet`) and Jail Break (`jailbrek`).
#[derive(Clone, Debug)]
pub struct K005849 {
    /// 8 control registers (`$000..=$007`).
    pub ctrlram: [u8; 8],
    /// 64-byte row/column scroll RAM (`$00..=$3F`).
    pub scrollram: [u8; 0x40],
    /// Screen flip flag (`ctrlram[4] bit 3`).
    pub flipscreen: bool,
    /// Current latched IRQ pin level.
    pub irq_line: bool,
    /// Current latched FIRQ pin level.
    pub firq_line: bool,
    /// Current latched NMI pin level.
    pub nmi_line: bool,
    /// Frame counter used for alternating-frame FIRQ (`frame_number & 1`).
    pub frame_number: u64,
}

impl Default for K005849 {
    fn default() -> Self {
        Self::new()
    }
}

impl K005849 {
    /// Creates a cleared K005849 controller.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ctrlram: [0; 8],
            scrollram: [0; 0x40],
            flipscreen: false,
            irq_line: false,
            firq_line: false,
            nmi_line: false,
            frame_number: 0,
        }
    }

    /// Resets all control registers, scroll RAM, and interrupt lines.
    pub fn reset(&mut self) {
        self.ctrlram = [0; 8];
        self.scrollram = [0; 0x40];
        self.flipscreen = false;
        self.irq_line = false;
        self.firq_line = false;
        self.nmi_line = false;
        self.frame_number = 0;
    }

    /// Writes control register `offset & 7`, clearing disabled interrupt lines and updating
    /// `flipscreen` (`k005849.cpp::ctrl_w`).
    pub fn ctrl_w(&mut self, offset: u8, data: u8) {
        let reg = usize::from(offset & 7);
        if reg == 4 {
            let cleared = !data & self.ctrlram[4];
            if (cleared & 0x02) != 0 {
                self.irq_line = false;
            }
            if (cleared & 0x04) != 0 {
                self.firq_line = false;
            }
            if (cleared & 0x01) != 0 {
                self.nmi_line = false;
            }
            if ((data ^ self.ctrlram[4]) & 0x08) != 0 {
                self.flipscreen = (data & 0x08) != 0;
            }
        }
        self.ctrlram[reg] = data;
    }

    /// Reads control register `offset & 7`.
    #[inline]
    #[must_use]
    pub fn ctrl_r(&self, offset: u8) -> u8 {
        self.ctrlram[usize::from(offset & 7)]
    }

    /// Evaluates K005849 scanline interrupt triggers at `scanline` (`0..264`).
    pub fn step_scanline(&mut self, scanline: u16) -> K005849IrqEvents {
        let mut ev = K005849IrqEvents::default();
        if (scanline & 0x1F) == 0x10 && (self.ctrlram[4] & 0x01) != 0 {
            self.nmi_line = true;
            ev.nmi = true;
        }
        if scanline == 240 {
            if (self.ctrlram[4] & 0x04) != 0 && (self.frame_number & 1) != 0 {
                self.firq_line = true;
                ev.firq = true;
            }
            if (self.ctrlram[4] & 0x02) != 0 {
                self.irq_line = true;
                ev.irq = true;
            }
        }
        ev
    }

    /// Increments the internal frame counter at end of frame.
    #[inline]
    pub fn end_frame(&mut self) {
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    /// Returns sprite RAM bank byte offset (`0x000` or `0x100`, `ctrlram[3] bit 3`).
    #[inline]
    #[must_use]
    pub const fn sprite_bank_offset(&self) -> usize {
        if (self.ctrlram[3] & 0x08) != 0 { 0x100 } else { 0x000 }
    }
}

impl Stateful for K005849 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"K584", 1, |io, _| {
            self.ctrlram.state(io);
            self.scrollram.state(io);
            self.flipscreen.state(io);
            self.irq_line.state(io);
            self.firq_line.state(io);
            self.nmi_line.state(io);
            self.frame_number.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Color PROM, Tile/Sprite Blitting, and ROM Helpers
// ---------------------------------------------------------------------------

/// Decodes a standard Konami 3-bit-R / 3-bit-G / 2-bit-B resistor-network color PROM
/// (`0x21 / 0x47 / 0x97` for R/G, `0x47 / 0x97` or `0x55 / 0xAA` for B).
///
/// Format: `bits 0..=2 = R`, `bits 3..=5 = G`, `bits 6..=7 = B` (used by `pooyan`, `rocnrope`,
/// `gyruss`, `trackfld`, `hyperspt`, `circusc`, `yiear`, `pingpong`, `gberet`, `pandoras`,
/// `megazone`, `kontest`, `mogura`).
#[must_use]
pub fn decode_konami_rgb332_prom(prom: &[u8]) -> Palette {
    let mut pal = Palette::new(prom.len());
    for (i, &b) in prom.iter().enumerate() {
        let r = ((b & 1) * 0x21) + (((b >> 1) & 1) * 0x47) + (((b >> 2) & 1) * 0x97);
        let g = (((b >> 3) & 1) * 0x21) + (((b >> 4) & 1) * 0x47) + (((b >> 5) & 1) * 0x97);
        let bl = (((b >> 6) & 1) * 0x4F) + (((b >> 7) & 1) * 0xA8);
        pal.set_rgb(i, r, g, bl);
    }
    pal
}

/// Decodes a Konami 2-PROM 12-bit RGB444 palette (e.g. `timeplt`, `jailbrek`, `finalizr`)
/// where `prom_lo` has R (low nibble) and G (high nibble) or vice versa via `prom_pair`.
///
/// Standard `timeplt` layout (`prom[0..0x20]` = byte0, `prom[0x20..0x40]` = byte1):
/// `val = prom[i] + 256 * prom[i + 0x20]` with 5-bit R/G/B (`bits 0..5 = R`, `5..10 = G`,
/// `10..15 = B`).
#[must_use]
pub fn decode_timeplt_rgb555_prom(prom: &[u8]) -> Palette {
    let count = 32;
    let mut pal = Palette::new(count);
    for i in 0..count {
        let lo = u16::from(prom.get(i).copied().unwrap_or(0));
        let hi = u16::from(prom.get(i + 0x20).copied().unwrap_or(0));
        let val = lo | (hi << 8);
        let r5 = (val & 0x1F) as u8;
        let g5 = ((val >> 5) & 0x1F) as u8;
        let b5 = ((val >> 10) & 0x1F) as u8;
        let r = (r5 << 3) | (r5 >> 2);
        let g = (g5 << 3) | (g5 >> 2);
        let b = (b5 << 3) | (b5 >> 2);
        pal.set_rgb(i, r, g, b);
    }
    pal
}

/// Decodes a Konami 3-PROM 12-bit RGB444 palette (`R` at `0x000`, `G` at `0x100`, `B` at `0x200`,
/// low 4 bits per entry; used by `tp84`, `mikie`, `sbasketb`, `shaolins`, `ironhors`, `scotrsht`).
#[must_use]
pub fn decode_konami_rgb444_3prom(prom: &[u8], count: usize) -> Palette {
    let mut pal = Palette::new(count);
    for i in 0..count {
        let r4 = prom.get(i).copied().unwrap_or(0) & 0x0F;
        let g4 = prom.get(i + count).copied().unwrap_or(0) & 0x0F;
        let b4 = prom.get(i + count * 2).copied().unwrap_or(0) & 0x0F;
        pal.set_rgb(i, (r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4);
    }
    pal
}

/// Decodes a 2-PROM 12-bit RGB444 palette (`prom[0..count]` = `GGGG_RRRR`, `prom[count..2*count]`
/// = `0000_BBBB`, used by `jailbrek` and `finalizr`).
#[must_use]
pub fn decode_konami_rgb444_2prom(prom: &[u8], count: usize) -> Palette {
    let mut pal = Palette::new(count);
    for i in 0..count {
        let rg = prom.get(i).copied().unwrap_or(0);
        let b4 = prom.get(i + count).copied().unwrap_or(0) & 0x0F;
        let r4 = rg & 0x0F;
        let g4 = (rg >> 4) & 0x0F;
        pal.set_rgb(i, (r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4);
    }
    pal
}

/// Reads an optional or required ROM region into a padded `Vec<u8>` of at least `min_len` bytes.
#[must_use]
pub fn load_region_padded(rom_set: &LoadedRomSet, name: &str, min_len: usize) -> Vec<u8> {
    let mut buf = rom_set.region(name).map_or_else(Vec::new, <[u8]>::to_vec);
    if buf.len() < min_len {
        buf.resize(min_len, 0);
    }
    buf
}

/// Scales a nominal per-frame CPU cycle budget by `cpu_speed_percent` (`100` = stock speed).
#[inline]
#[must_use]
pub fn scale_cycles(base_cycles: u32, cpu_speed_percent: u32) -> u32 {
    let pct = cpu_speed_percent.clamp(25, 400);
    ((u64::from(base_cycles) * u64::from(pct)) / 100).max(1) as u32
}

/// Computes the exact number of `44.1 kHz` output sample frames for one video frame at `refresh_hz`.
#[inline]
#[must_use]
pub fn samples_for_frame(refresh_hz: f64, frac_acc: &mut f64) -> usize {
    let exact = f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz + *frac_acc;
    let whole = exact.floor();
    *frac_acc = exact - whole;
    (whole as usize).max(1)
}

/// Draws a single RGBA pixel into `fb` if `(x, y)` is inside bounds (ignoring priority).
#[inline]
pub fn plot_pixel(fb: &mut Framebuffer, x: i32, y: i32, rgba: [u8; 4]) {
    let w = fb.width() as i32;
    let h = fb.height() as i32;
    if x >= 0 && x < w && y >= 0 && y < h {
        let off = ((y as usize) * (w as usize) + (x as usize)) * 4;
        fb.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
    }
}

/// Swaps the first half and second half of a byte slice of even length.
pub fn swap_halves(buf: &mut [u8]) {
    let half = buf.len() / 2;
    if half > 0 {
        let (a, b) = buf.split_at_mut(half);
        a[..half].swap_with_slice(&mut b[..half]);
    }
}

/// Rotates every `0x8000`-byte block right by `0x2000` (for `wizzquiz`/`cashquiz` `ROM_CONTINUE`
/// question ROM layout where `[0..0x6000]` maps to `[0x2000..0x8000]` and `[0x6000..0x8000]` maps
/// to `[0..0x2000]`).
pub fn rearrange_quiz_question_roms(buf: &mut [u8]) {
    for chunk in buf.as_chunks_mut::<0x8000>().0 {
        chunk.rotate_right(0x2000);
    }
}
