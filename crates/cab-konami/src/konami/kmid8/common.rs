//! Shared helpers, audio stream runners, DC blocker, input adapters, and
//! `K007121` tilemap renderer for the mid-80s Konami (`kmid8`) board drivers.

use cab_sched::levels::{DOUBLE, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_konami_snd::{K005289, K007232, K051649, SampleMemory};
use forge_opl::Opl;
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as Upd7759Mode, Upd7759};
use forge_vlm5030::Vlm5030;
use forge_ym2149::Ym2149;
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;

use crate::konami::chips::{GfxBank, K007121, KonamiPalette, KonamiSurface};
use crate::{ArcadePad, FrameInput};

/// Analog stick deadzone threshold for digital direction mapping (`~25%`).
pub const STICK_DEADZONE: i16 = 8192;

/// Combines digital D-pad bits with Left Analog Stick directions for player `player` (`0..4`).
#[inline]
#[must_use]
pub fn read_pad_with_stick(input: &FrameInput, player: usize) -> ArcadePad {
    let mut bits = input.pads.get(player).copied().unwrap_or_default().0;
    if let Some(axes) = input.axes.get(player) {
        if axes[0] < -STICK_DEADZONE {
            bits |= ArcadePad::LEFT;
        } else if axes[0] > STICK_DEADZONE {
            bits |= ArcadePad::RIGHT;
        }
        if axes[1] > STICK_DEADZONE {
            bits |= ArcadePad::UP;
        } else if axes[1] < -STICK_DEADZONE {
            bits |= ArcadePad::DOWN;
        }
    }
    ArcadePad(bits)
}

/// Computes the exact number of stereo audio samples for one frame at `refresh_hz`.
#[inline]
#[must_use]
pub fn frame_audio_samples(sample_rate: u32, refresh_hz: f64) -> usize {
    ((f64::from(sample_rate) / refresh_hz).round() as usize).max(1)
}

/// Scales a base cycle count by `cpu_speed_percent` (`100` = stock speed).
#[inline]
#[must_use]
pub fn scale_cycles(base: u64, cpu_speed_percent: u32) -> u64 {
    let pct = u64::from(cpu_speed_percent.clamp(25, 400));
    ((base.saturating_mul(pct)) / 100).max(1)
}

/// Expands a 4-bit color channel (`0..=15`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

/// Single-pole high-pass DC blocker for crisp idle audio floor on PSG / wavetable chips.
#[derive(Clone, Debug, Default)]
pub struct DcBlocker {
    prev_in: f32,
    prev_out: f32,
}

impl DcBlocker {
    /// Creates a reset DC blocker.
    #[must_use]
    pub const fn new() -> Self {
        Self { prev_in: 0.0, prev_out: 0.0 }
    }

    /// Resets filter memory.
    pub fn reset(&mut self) {
        self.prev_in = 0.0;
        self.prev_out = 0.0;
    }

    /// Filters one signed `i16` sample and returns the DC-removed sample.
    #[inline]
    pub fn process(&mut self, sample: i16) -> i16 {
        let x = f32::from(sample);
        let y = x - self.prev_in + 0.995 * self.prev_out;
        self.prev_in = x;
        self.prev_out = if y.abs() < 1e-12 { 0.0 } else { y };
        y.clamp(-32768.0, 32767.0) as i16
    }

    /// Filters a mono slice in place.
    pub fn process_slice(&mut self, buf: &mut [i16]) {
        for s in buf.iter_mut() {
            *s = self.process(*s);
        }
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        self.prev_in.state(io);
        self.prev_out.state(io);
    }
}

// ---------------------------------------------------------------------------
// Native-rate sound chip runners (all Stateful, zero per-frame allocations)
// ---------------------------------------------------------------------------

/// Native-rate stereo runner for `forge_ym2151::Ym2151`.
#[derive(Clone)]
pub struct Ym2151Runner {
    /// Underlying YM2151 OPM core.
    pub chip: Ym2151,
    /// Input clock frequency in Hz (typically `3_579_545`).
    pub clock_hz: u32,
    /// Fractional sample phase accumulator.
    frac: f64,
    /// Pre-allocated native stereo buffer for the current frame.
    buf: Vec<i16>,
}

impl Ym2151Runner {
    /// Creates a new YM2151 runner at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32) -> Self {
        Self { chip: Ym2151::new(), clock_hz, frac: 0.0, buf: Vec::with_capacity(2048) }
    }

    /// Resets chip and phase accumulator.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.buf.clear();
    }

    /// Clears the per-frame scratch buffer at frame start.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the YM2151 by `elapsed_master_clocks` clocks of `clock_hz`.
    pub fn advance(&mut self, elapsed_clocks: f64, render_audio: bool) {
        let step_clocks = f64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
        self.frac += elapsed_clocks;
        let n = (self.frac / step_clocks) as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n) * step_clocks;
        if render_audio {
            for _ in 0..n {
                let (l, r) = self.chip.step_sample();
                self.buf.push(l);
                self.buf.push(r);
            }
        } else {
            self.chip.step_timers_only(n);
        }
    }

    /// Resamples and mixes the frame's native stereo buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_stereo(&self.buf, gain_q8);
        }
    }
}

impl Stateful for Ym2151Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
    }
}

/// Native-rate mono runner for `forge_ym2203::Ym2203` (OPN + SSG).
#[derive(Clone)]
pub struct Ym2203Runner {
    /// Underlying YM2203 OPN core.
    pub chip: Ym2203,
    /// MAME's routes of the FM and of each SSG channel.
    routes: (f64, f64),
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Fractional sample phase accumulator.
    frac: f64,
    /// DC blocker for SSG idle offset removal.
    dc: DcBlocker,
    /// Pre-allocated native mono buffer.
    buf: Vec<i16>,
}

impl Ym2203Runner {
    /// Creates a new YM2203 runner at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32, fm: f64, ssg: f64) -> Self {
        Self {
            chip: Ym2203::new(),
            routes: (fm, ssg),
            clock_hz,
            frac: 0.0,
            dc: DcBlocker::new(),
            buf: Vec::with_capacity(1024),
        }
    }

    /// Resets chip, DC blocker, and phase.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.dc.reset();
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the YM2203 by `elapsed_clocks` input clocks.
    pub fn advance(&mut self, elapsed_clocks: f64, render_audio: bool) {
        let step_clocks = f64::from(self.chip.clocks_per_sample());
        self.frac += elapsed_clocks;
        let n = (self.frac / step_clocks) as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n) * step_clocks;
        if render_audio {
            let (fm, ssg) = (route(self.routes.0, YM2203_FM), route(self.routes.1, YM2203_SSG));
            for _ in 0..n {
                let s = half(self.chip.step_sample_mixed(fm, ssg));
                self.buf.push(self.dc.process(s));
            }
        } else {
            self.chip.step_timers_only(n);
        }
    }

    /// Resamples and mixes the frame's mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, DOUBLE);
        }
    }
}

impl Stateful for Ym2203Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
        self.dc.state(io);
    }
}

/// Native-rate mono runner for `forge_opl::Opl` (YM3812 / YM3526).
#[derive(Clone)]
pub struct OplRunner {
    /// Underlying OPL core.
    pub chip: Opl,
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Fractional sample phase accumulator.
    frac: f64,
    /// Pre-allocated native mono buffer.
    buf: Vec<i16>,
}

impl OplRunner {
    /// Creates a new YM3812 runner at `clock_hz`.
    #[must_use]
    pub fn ym3812(clock_hz: u32) -> Self {
        Self { chip: Opl::ym3812(), clock_hz, frac: 0.0, buf: Vec::with_capacity(1024) }
    }

    /// Creates a new YM3526 runner at `clock_hz`.
    #[must_use]
    pub fn ym3526(clock_hz: u32) -> Self {
        Self { chip: Opl::ym3526(), clock_hz, frac: 0.0, buf: Vec::with_capacity(1024) }
    }

    /// Resets chip and phase.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the OPL chip by `elapsed_clocks` input clocks.
    pub fn advance(&mut self, elapsed_clocks: f64, render_audio: bool) {
        let step_clocks = f64::from(self.chip.clocks_per_sample());
        self.frac += elapsed_clocks;
        let n = (self.frac / step_clocks) as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n) * step_clocks;
        if render_audio {
            for _ in 0..n {
                self.buf.push(self.chip.step_sample());
            }
        } else {
            self.chip.step_timers_only(n);
        }
    }

    /// Resamples and mixes the frame's mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for OplRunner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
    }
}

/// Native-rate mono runner for AY-3-8910 / YM2149 with DC removal.
#[derive(Clone)]
pub struct AyRunner {
    /// Underlying AY-3-8910 / YM2149 core.
    pub chip: Ym2149,
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Fractional clock accumulator.
    frac: f64,
    /// DC blocker removing unipolar PSG idle offset.
    dc: DcBlocker,
    /// Pre-allocated output buffer at `DEFAULT_SAMPLE_RATE`.
    buf: Vec<i16>,
}

impl AyRunner {
    /// Creates a new AY-3-8910 runner at `clock_hz`.
    #[must_use]
    pub fn ay38910(clock_hz: u32) -> Self {
        Self {
            chip: Ym2149::ay38910(),
            clock_hz,
            frac: 0.0,
            dc: DcBlocker::new(),
            buf: Vec::with_capacity(1024),
        }
    }

    /// Resets chip and filter state.
    pub fn reset(&mut self) {
        self.chip = Ym2149::ay38910();
        self.frac = 0.0;
        self.dc.reset();
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the AY chip by `elapsed_clocks` input clocks, sampling at `DEFAULT_SAMPLE_RATE`.
    pub fn advance(&mut self, elapsed_clocks: f64, render_audio: bool) {
        let clocks_per_out = f64::from(self.clock_hz) / f64::from(DEFAULT_SAMPLE_RATE);
        self.frac += elapsed_clocks;
        while self.frac >= clocks_per_out {
            self.frac -= clocks_per_out;
            let step = clocks_per_out.round().max(1.0) as u32;
            self.chip.clock_many(step);
            if render_audio {
                let raw = (self.chip.output() * 10_000.0) as i16;
                self.buf.push(self.dc.process(raw));
            }
        }
    }

    /// Resamples and mixes the frame's mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for AyRunner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
        self.dc.state(io);
    }
}

/// Native-rate stereo runner for Konami `K007232` dual-channel 7-bit PCM chip.
#[derive(Clone)]
pub struct K007232Runner {
    /// Underlying `K007232` core.
    pub chip: K007232,
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Fractional clock accumulator.
    frac: f64,
    /// Pre-allocated native stereo buffer.
    buf: Vec<i16>,
}

impl K007232Runner {
    /// Creates a new `K007232` runner at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32) -> Self {
        Self {
            chip: K007232::with_clock(clock_hz),
            clock_hz,
            frac: 0.0,
            buf: Vec::with_capacity(2048),
        }
    }

    /// Resets chip and phase.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the `K007232` by `elapsed_clocks` input clocks.
    pub fn advance<M: SampleMemory + ?Sized>(
        &mut self,
        elapsed_clocks: f64,
        rom: &M,
        render_audio: bool,
    ) {
        let step_clocks = f64::from(forge_konami_snd::k007232::CLOCKS_PER_SAMPLE);
        self.frac += elapsed_clocks;
        let n = (self.frac / step_clocks) as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n) * step_clocks;
        for _ in 0..n {
            let (l, r) = self.chip.step_sample_stereo(rom);
            if render_audio {
                self.buf.push(l);
                self.buf.push(r);
            }
        }
    }

    /// Resamples and mixes the frame's stereo buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_stereo(&self.buf, gain_q8);
        }
    }

    /// Mixes both outputs together into both sides.
    pub fn mix_sum_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_sum(&self.buf, gain_q8);
        }
    }
}

impl Stateful for K007232Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
    }
}

/// Native-rate mono runner for Konami `K051649` (SCC) 5-channel wavetable synth.
#[derive(Clone)]
pub struct K051649Runner {
    /// Underlying `K051649` core.
    pub chip: K051649,
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Fractional clock accumulator.
    frac: f64,
    /// DC blocker.
    dc: DcBlocker,
    /// Pre-allocated native mono buffer.
    buf: Vec<i16>,
}

impl K051649Runner {
    /// Creates a new `K051649` runner at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32) -> Self {
        Self {
            chip: K051649::with_clock(clock_hz),
            clock_hz,
            frac: 0.0,
            dc: DcBlocker::new(),
            buf: Vec::with_capacity(2048),
        }
    }

    /// Resets chip and phase.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.dc.reset();
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the `K051649` by `elapsed_clocks` input clocks.
    pub fn advance(&mut self, elapsed_clocks: f64, render_audio: bool) {
        let step_clocks = f64::from(forge_konami_snd::k051649::CLOCKS_PER_SAMPLE);
        self.frac += elapsed_clocks;
        let n = (self.frac / step_clocks) as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n) * step_clocks;
        for _ in 0..n {
            let s = self.chip.step_sample();
            if render_audio {
                self.buf.push(self.dc.process(s));
            }
        }
    }

    /// Resamples and mixes the frame's mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for K051649Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
        self.dc.state(io);
    }
}

/// Native-rate mono runner for Konami `K005289` dual-channel wavetable generator.
#[derive(Clone)]
pub struct K005289Runner {
    /// Underlying `K005289` core.
    pub chip: K005289,
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Fractional clock accumulator.
    frac: f64,
    /// DC blocker.
    dc: DcBlocker,
    /// Pre-allocated native mono buffer.
    buf: Vec<i16>,
}

impl K005289Runner {
    /// Creates a new `K005289` runner at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32) -> Self {
        Self {
            chip: K005289::with_clock(clock_hz),
            clock_hz,
            frac: 0.0,
            dc: DcBlocker::new(),
            buf: Vec::with_capacity(2048),
        }
    }

    /// Resets chip and phase.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.dc.reset();
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the `K005289` by `elapsed_clocks` input clocks.
    pub fn advance<M: SampleMemory + ?Sized>(
        &mut self,
        elapsed_clocks: f64,
        prom: &M,
        render_audio: bool,
    ) {
        let step_clocks = f64::from(forge_konami_snd::k005289::CLOCKS_PER_SAMPLE);
        self.frac += elapsed_clocks;
        let n = (self.frac / step_clocks) as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n) * step_clocks;
        for _ in 0..n {
            let s = self.chip.step_sample(prom);
            if render_audio {
                self.buf.push(self.dc.process(s));
            }
        }
    }

    /// Resamples and mixes the frame's mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for K005289Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
        self.dc.state(io);
    }
}

/// Native-rate mono runner for Sanyo `VLM5030` LPC speech synthesizer.
#[derive(Clone)]
pub struct Vlm5030Runner {
    /// Underlying `VLM5030` core.
    pub chip: Vlm5030,
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Fractional sample accumulator at native VLM sample rate.
    frac: f64,
    /// Pre-allocated native mono buffer.
    buf: Vec<i16>,
}

impl Vlm5030Runner {
    /// Creates a new `VLM5030` runner at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32) -> Self {
        Self { chip: Vlm5030::new(clock_hz), clock_hz, frac: 0.0, buf: Vec::with_capacity(512) }
    }

    /// Resets chip and phase.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the `VLM5030` by `elapsed_seconds` of real time.
    pub fn advance_seconds(&mut self, elapsed_seconds: f64, rom: &[u8], render_audio: bool) {
        let rate = self.chip.native_sample_rate_hz().max(1.0);
        self.frac += elapsed_seconds * rate;
        let n = self.frac as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n);
        for _ in 0..n {
            let s = self.chip.step_sample(rom);
            if render_audio {
                self.buf.push(s);
            }
        }
    }

    /// Resamples and mixes the frame's mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for Vlm5030Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
    }
}

/// Native-rate mono runner for NEC `uPD7759` ADPCM speech synthesizer.
#[derive(Clone)]
pub struct Upd7759Runner {
    /// Underlying `uPD7759` core.
    pub chip: Upd7759,
    /// Input clock frequency in Hz (typically `640_000`).
    pub clock_hz: u32,
    /// Fractional clock accumulator.
    frac: f64,
    /// Pre-allocated output buffer at `DEFAULT_SAMPLE_RATE`.
    buf: Vec<i16>,
}

impl Upd7759Runner {
    /// Creates a new `uPD7759` runner in standalone or slave mode at `clock_hz`.
    #[must_use]
    pub fn new(mode: Upd7759Mode, clock_hz: u32) -> Self {
        Self { chip: Upd7759::new(mode), clock_hz, frac: 0.0, buf: Vec::with_capacity(1024) }
    }

    /// Resets chip and phase.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.buf.clear();
    }

    /// Clears the per-frame buffer.
    pub fn begin_frame(&mut self) {
        self.buf.clear();
    }

    /// Advances the `uPD7759` by `elapsed_seconds` of real time, sampling at `DEFAULT_SAMPLE_RATE`.
    pub fn advance_seconds(&mut self, elapsed_seconds: f64, rom: &[u8], render_audio: bool) {
        let clocks_per_out = f64::from(self.clock_hz) / f64::from(DEFAULT_SAMPLE_RATE);
        self.frac += elapsed_seconds * f64::from(self.clock_hz);
        while self.frac >= clocks_per_out {
            self.frac -= clocks_per_out;
            let step = clocks_per_out.round().max(1.0) as u32;
            let s = self.chip.step_clocks(step, rom);
            if render_audio {
                self.buf.push(s);
            }
        }
    }

    /// Resamples and mixes the frame's mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for Upd7759Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
    }
}

/// Native-rate stream adapter wrapping `forge_sn76489::Psg`.
#[derive(Clone, Debug)]
pub struct Sn76489Runner {
    /// Underlying TI SN76489 PSG core.
    pub psg: Sn76489,
    /// Input clock frequency in Hz.
    pub clock_hz: u32,
    /// Running PSG clock timestamp in input clocks.
    clock_pos: u64,
    /// Fractional clock remainder accumulator (scaled by `1000`).
    clock_frac_num: u64,
}

impl Sn76489Runner {
    /// Creates a new SN76489 runner at `clock_hz`.
    #[must_use]
    pub fn new(clock_hz: u32) -> Self {
        Self { psg: Sn76489::new(SnKind::Ti), clock_hz, clock_pos: 0, clock_frac_num: 0 }
    }

    /// Resets the PSG to silence.
    pub fn reset(&mut self) {
        self.psg = Sn76489::new(SnKind::Ti);
        self.clock_pos = 0;
        self.clock_frac_num = 0;
    }

    /// Writes a byte at `frame_offset_clocks` clocks into the current frame.
    pub fn write(&mut self, val: u8, frame_offset_clocks: u64) {
        let target = self.clock_pos.saturating_add(frame_offset_clocks);
        let _ = self.psg.write(val, target);
    }

    /// Finishes one video frame at `refresh_hz`, mixing stereo samples into `mixer`.
    pub fn finish_frame(
        &mut self,
        refresh_hz: f64,
        mixer: &mut AudioMixer,
        gain_q8: i32,
        render_audio: bool,
    ) {
        let total_scaled = ((f64::from(self.clock_hz) * 1000.0) / refresh_hz).round() as u64;
        let combined = self.clock_frac_num.saturating_add(total_scaled);
        let clocks = combined / 1000;
        self.clock_frac_num = combined % 1000;
        self.clock_pos = self.clock_pos.saturating_add(clocks);
        self.psg.run_to(self.clock_pos);
        if render_audio {
            mixer.mix_resampled_stereo(self.psg.samples(), gain_q8);
        }
        self.psg.clear();
    }
}

impl Stateful for Sn76489Runner {
    fn state(&mut self, io: &mut StateIo) {
        self.psg.state(io);
        self.clock_pos.state(io);
        self.clock_frac_num.state(io);
    }
}

// ---------------------------------------------------------------------------
// Shared K007121 32x32 tilemap renderer helper
// ---------------------------------------------------------------------------

/// Draws a standard `K007121` 32x32 scrolling tilemap (`cram` 0x400 + `vram` 0x400)
/// onto `surface`, supporting row/column scroll, screen flip, optional 4-bit color
/// PROM LUT, and priority category filtering.
///
/// `tile_cb(attr, code_lo) -> (tile_code, color, flip_x, flip_y, high_prio)`.
#[allow(clippy::too_many_arguments)]
pub fn k007121_draw_tilemap<F>(
    k: &K007121,
    surface: &mut KonamiSurface,
    cram: &[u8],
    vram: &[u8],
    gfx: &GfxBank,
    palette: &KonamiPalette,
    lut_prom: Option<&[u8]>,
    pal_offset: usize,
    scrollx_bias: i32,
    opaque: bool,
    high_prio_filter: Option<bool>,
    prio_val: u8,
    mut tile_cb: F,
) where
    F: FnMut(u8, u8) -> (usize, usize, bool, bool, bool),
{
    let w = surface.width as i32;
    let h = surface.height as i32;
    let base_sx = i32::from(k.ctrlram[0]) | (i32::from(k.ctrlram[1] & 1) << 8);
    let base_sy = i32::from(k.ctrlram[2]);
    let row_scroll = (k.ctrlram[1] & 0x04) != 0;
    let col_scroll = (k.ctrlram[1] & 0x08) != 0;
    let flip = k.flipscreen;

    for sy in 0..h {
        let vy = if flip { 255 - (sy + surface.origin_y) } else { sy + surface.origin_y };
        let row_x = if row_scroll {
            let row_idx = ((vy >> 3) & 0x1F) as usize;
            i32::from(k.scrollram[row_idx * 2]) | (i32::from(k.scrollram[row_idx * 2 + 1] & 1) << 8)
        } else {
            base_sx
        };

        for sx in 0..w {
            let vx = if flip { 255 - (sx + surface.origin_x) } else { sx + surface.origin_x };
            let col_y = if col_scroll {
                let col_idx = ((vx >> 3) & 0x1F) as usize;
                i32::from(k.scrollram[col_idx])
            } else {
                base_sy
            };

            let map_x = (vx.wrapping_add(row_x).wrapping_add(scrollx_bias)) & 0xFF;
            let map_y = (vy.wrapping_add(col_y)) & 0xFF;
            let col = (map_x >> 3) as usize;
            let row = (map_y >> 3) as usize;
            let idx = (row << 5) | col;

            let attr = cram.get(idx).copied().unwrap_or(0);
            let code_lo = vram.get(idx).copied().unwrap_or(0);
            let (code, color, fx, fy, high_prio) = tile_cb(attr, code_lo);
            if let Some(want_hp) = high_prio_filter
                && high_prio != want_hp
            {
                continue;
            }
            let tile = gfx.tile(code);
            if tile.len() < 64 {
                continue;
            }
            let tx = (map_x & 7) as usize;
            let ty = (map_y & 7) as usize;
            let px = if fx { 7 - tx } else { tx };
            let py = if fy { 7 - ty } else { ty };
            let pen = tile[py * 8 + px];

            let final_idx = if let Some(prom) = lut_prom {
                let lut_idx = (color * 16 + usize::from(pen)) & (prom.len() - 1);
                let mapped = prom[lut_idx] & 0x0F;
                if mapped == 0 && !opaque {
                    continue;
                }
                pal_offset + usize::from(mapped)
            } else {
                if pen == 0 && !opaque {
                    continue;
                }
                pal_offset + color * 16 + usize::from(pen)
            };
            let rgba = palette.get(final_idx);
            surface.put_tile_pixel(sx as usize, sy as usize, rgba, prio_val, 0xFF);
        }
    }
}
