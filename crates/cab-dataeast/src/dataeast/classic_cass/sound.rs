//! Shared Data East dual AY-3-8910 / 6502 sound synthesis helpers for classic
//! Data East and DECO Cassette boards.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, Ym2149};

/// Dual GI AY-3-8910 sound synthesizer with native-rate box-averaged downsampling
/// and DC-blocking high-pass filter, feeding into [`AudioMixer`].
#[derive(Clone, Debug)]
pub struct DualAySynth {
    /// Two GI AY-3-8910 PSG chips.
    pub ay: [Ym2149; 2],
    /// Currently latched register index for each AY chip.
    pub addr: [u8; 2],
    /// Input clock rate of both AY-3-8910 chips in Hz.
    ay_clock_hz: u64,
    /// Per-chip mixing gains (default `[0.5, 0.5]`, or `[0.30, 0.50]` on Liberate).
    gains: [f32; 2],
    /// Number of 8-clock AY half-steps averaged per native mono sample.
    steps_per_sample: u8,
    /// Fractional remainder for converting source CPU cycles to AY clocks.
    clock_rem: u64,
    /// Residual AY clocks not yet forming a full 8-clock step.
    sub_clocks: u8,
    /// Running sum of dual-AY outputs within the current box-filter window.
    step_acc: f32,
    /// Number of AY steps accumulated in `step_acc`.
    step_count: u8,
    /// DC-blocking high-pass filter previous input sample.
    dc_prev_x: f32,
    /// DC-blocking high-pass filter previous output sample.
    dc_prev_y: f32,
    /// Fractional output sample remainder for frame-accurate `44.1 kHz` sample counts.
    frame_sample_rem: u64,
    /// Pre-allocated native-rate mono sample buffer for the current frame.
    mono_buf: Vec<i16>,
    /// Shared stereo resampler and output mixer.
    mixer: AudioMixer,
}

impl DualAySynth {
    /// Creates a new dual AY-3-8910 synthesizer clocked at `ay_clock_hz` Hz.
    #[must_use]
    pub fn new(ay_clock_hz: u64, gains: [f32; 2]) -> Self {
        // Choose box-average factor so the native stream lands near 41-48 kHz.
        let steps_per_sec = ay_clock_hz / u64::from(AY_CLOCKS_PER_STEP);
        let steps_per_sample = ((steps_per_sec / 46_000).clamp(1, 16)) as u8;
        Self {
            ay: [Ym2149::ay38910(), Ym2149::ay38910()],
            addr: [0; 2],
            ay_clock_hz: ay_clock_hz.max(1),
            gains,
            steps_per_sample,
            clock_rem: 0,
            sub_clocks: 0,
            step_acc: 0.0,
            step_count: 0,
            dc_prev_x: 0.0,
            dc_prev_y: 0.0,
            frame_sample_rem: 0,
            mono_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        }
    }

    /// Resets both AY chips and filter/resampler state to power-on defaults.
    pub fn reset(&mut self) {
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910()];
        self.addr = [0; 2];
        self.clock_rem = 0;
        self.sub_clocks = 0;
        self.step_acc = 0.0;
        self.step_count = 0;
        self.dc_prev_x = 0.0;
        self.dc_prev_y = 0.0;
        self.frame_sample_rem = 0;
        self.mono_buf.clear();
        self.mixer.reset();
    }

    /// Clears the per-frame native mono buffer at the start of a video frame.
    pub fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    /// Latches the active register index for chip `chip` (`0` or `1`).
    #[inline]
    pub fn write_address(&mut self, chip: usize, reg: u8) {
        self.addr[chip & 1] = reg & 0x0F;
    }

    /// Writes `data` to the currently latched register of chip `chip` (`0` or `1`).
    #[inline]
    pub fn write_data(&mut self, chip: usize, data: u8) {
        let idx = chip & 1;
        let reg = self.addr[idx];
        self.ay[idx].write(reg, data);
    }

    /// Reads the currently latched register of chip `chip` (`0` or `1`).
    #[inline]
    #[must_use]
    pub fn read_data(&self, chip: usize) -> u8 {
        let idx = chip & 1;
        self.ay[idx].read(self.addr[idx])
    }

    /// Returns the latched Port A output byte of chip `chip` (`0` or `1`).
    #[inline]
    #[must_use]
    pub fn port_a_out(&self, chip: usize) -> u8 {
        self.ay[chip & 1].port_a_out()
    }

    /// Advances both AY-3-8910 chips for `cpu_cycles` elapsed on a clock domain running at
    /// `cpu_clock_hz` Hz, appending native-rate samples when `render_audio` is `true`.
    pub fn advance_for_cycles(&mut self, cpu_cycles: u64, cpu_clock_hz: u64, render_audio: bool) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        let num = cpu_cycles * self.ay_clock_hz + self.clock_rem;
        let ay_clocks = num / cpu_clock_hz;
        self.clock_rem = num % cpu_clock_hz;
        self.advance_ay_clocks(ay_clocks, render_audio);
    }

    /// Advances both AY-3-8910 chips by `ay_clocks` input clocks.
    pub fn advance_ay_clocks(&mut self, ay_clocks: u64, render_audio: bool) {
        if ay_clocks == 0 {
            return;
        }
        if !render_audio {
            // Fast O(1) advancement when audio rendering is disabled.
            let total = u64::from(self.sub_clocks) + ay_clocks;
            let steps = total / u64::from(AY_CLOCKS_PER_STEP);
            self.sub_clocks = (total % u64::from(AY_CLOCKS_PER_STEP)) as u8;
            let step_clocks = (steps * u64::from(AY_CLOCKS_PER_STEP)) as u32;
            if step_clocks > 0 {
                self.ay[0].clock_many(step_clocks);
                self.ay[1].clock_many(step_clocks);
            }
            return;
        }

        let total = u64::from(self.sub_clocks) + ay_clocks;
        let steps = total / u64::from(AY_CLOCKS_PER_STEP);
        self.sub_clocks = (total % u64::from(AY_CLOCKS_PER_STEP)) as u8;

        let step_clks = u32::from(AY_CLOCKS_PER_STEP);
        let inv_count = 1.0 / f32::from(self.steps_per_sample);
        for _ in 0..steps {
            self.ay[0].clock_many(step_clks);
            self.ay[1].clock_many(step_clks);
            let sample = self.ay[0].output() * self.gains[0] + self.ay[1].output() * self.gains[1];
            self.step_acc += sample;
            self.step_count += 1;
            if self.step_count >= self.steps_per_sample {
                let avg = self.step_acc * inv_count;
                self.step_acc = 0.0;
                self.step_count = 0;
                // DC-blocking high-pass filter (centers unipolar 0..3 AY levels around 0).
                let hp = avg - self.dc_prev_x + 0.995 * self.dc_prev_y;
                self.dc_prev_x = avg;
                self.dc_prev_y = hp;
                // Scale into signed 16-bit PCM with comfortable headroom.
                let pcm = (hp * 11_000.0).clamp(-32_768.0, 32_767.0) as i16;
                self.mono_buf.push(pcm);
            }
        }
    }

    /// Resamples the frame's accumulated native mono buffer to `44.1 kHz` stereo PCM
    /// for a display running at `refresh_hz_milli` (milli-Hz, e.g. `57_436` for `57.436 Hz`).
    pub fn finish_frame(&mut self, refresh_hz_milli: u64, render_audio: bool) {
        let rate_milli = u64::from(DEFAULT_SAMPLE_RATE) * 1_000;
        let num = rate_milli + self.frame_sample_rem;
        let stereo_frames = (num / refresh_hz_milli.max(1)) as usize;
        self.frame_sample_rem = num % refresh_hz_milli.max(1);

        if !render_audio {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
            return;
        }

        self.mixer.begin_frame(stereo_frames);
        self.mixer.mix_resampled_mono(&self.mono_buf, 256);
        let _ = self.mixer.finish_frame(false);
    }

    /// Returns the finalized interleaved stereo `i16` PCM samples for the last frame.
    #[inline]
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for DualAySynth {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DEAY", 1, |io, _| {
            self.ay[0].state(io);
            self.ay[1].state(io);
            self.addr.state(io);
            self.clock_rem.state(io);
            self.sub_clocks.state(io);
            self.step_acc.state(io);
            self.step_count.state(io);
            self.dc_prev_x.state(io);
            self.dc_prev_y.state(io);
            self.frame_sample_rem.state(io);
            self.mixer.state(io);
        });
    }
}

/// Decodes a Data East `BBGGGRRR` resistor-weighted color byte (uninverted) into RGBA8888.
#[inline]
#[must_use]
pub const fn decode_bbgggrrr(byte: u8) -> [u8; 4] {
    let r = 0x21 * (byte & 1) + 0x47 * ((byte >> 1) & 1) + 0x97 * ((byte >> 2) & 1);
    let g = 0x21 * ((byte >> 3) & 1) + 0x47 * ((byte >> 4) & 1) + 0x97 * ((byte >> 5) & 1);
    let b = 0x52 * ((byte >> 6) & 1) + 0xAD * ((byte >> 7) & 1);
    [r, g, b, 0xFF]
}

/// Decodes an inverted Data East `BBGGGRRR` palette RAM byte (`BGR_233_inverted`) into RGBA8888.
#[inline]
#[must_use]
pub const fn decode_bgr233_inverted(byte: u8) -> [u8; 4] {
    let inv = !byte;
    let r = 0x21 * (inv & 1) + 0x47 * ((inv >> 1) & 1) + 0x97 * ((inv >> 2) & 1);
    let g = 0x21 * ((inv >> 3) & 1) + 0x47 * ((inv >> 4) & 1) + 0x97 * ((inv >> 5) & 1);
    let b = 0x52 * ((inv >> 6) & 1) + 0xAD * ((inv >> 7) & 1);
    [r, g, b, 0xFF]
}

/// Decodes a Lock'n'Chase reversed-bit `RRRGGGBB` PROM byte into RGBA8888.
#[inline]
#[must_use]
pub const fn decode_lnc_prom(byte: u8) -> [u8; 4] {
    let r = 0x21 * ((byte >> 7) & 1) + 0x47 * ((byte >> 6) & 1) + 0x97 * ((byte >> 5) & 1);
    let g = 0x21 * ((byte >> 4) & 1) + 0x47 * ((byte >> 3) & 1) + 0x97 * ((byte >> 2) & 1);
    let b = 0x52 * ((byte >> 1) & 1) + 0xAD * (byte & 1);
    [r, g, b, 0xFF]
}

/// Decodes a 3-bit channel (`0..=7`) using MAME's `pal3bit` linear expansion.
#[inline]
#[must_use]
pub const fn pal3bit(v: u8) -> u8 {
    let c = v & 0x07;
    (c << 5) | (c << 2) | (c >> 1)
}

/// Decodes a 2-bit channel (`0..=3`) using MAME's `pal2bit` linear expansion.
#[inline]
#[must_use]
pub const fn pal2bit(v: u8) -> u8 {
    let c = v & 0x03;
    (c << 6) | (c << 4) | (c << 2) | c
}
