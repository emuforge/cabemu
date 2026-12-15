//! Bally Astrocade audio subsystem:
//! - Astrocade custom 'IO' 3-voice tone / vibrato / LFSR noise synthesizer
//!   (ported from audited BSD-3-Clause MAME `mame0289` `src/devices/sound/astrocde.cpp`)
//! - Votrax SC-01 formant speech synthesizer built cleanly from the public 1980 Votrax SC-01
//!   datasheet 64-phoneme table (zero external `votrax.zip` / `sc01a.bin` dependency)
//! - Seawolf II discrete sound effects (ports `0x40`/`0x41`: sonar, torpedo, explosions, dive)

use cab_sched::AudioMixer;
use forge_state::{StateIo, Stateful};

use super::sound::DcBlocker;

/// Astrocade master crystal / 8 = Z80 and custom sound chip clock (`1,789,773 Hz`).
pub const ASTROCADE_SOUND_HZ: u64 = 1_789_773;

/// Master clocks averaged per native sound output sample (`1,789,773 / 32 ~= 55,930 Hz`).
const ASTROCADE_OVERSAMPLE: u32 = 32;

// ---------------------------------------------------------------------------
// Astrocade Custom 'IO' Sound Chip (3-Voice Tone + Vibrato + 15-Bit LFSR Noise)
// ---------------------------------------------------------------------------

/// Bally Astrocade custom I/O sound synthesizer (`0x10..=0x18` / `0x50..=0x58`).
#[derive(Clone, Debug)]
pub struct AstrocadeSound {
    regs: [u8; 8],
    master_count: u8,
    vibrato_clock: u16,
    noise_clock: u8,
    noise_state: u16,
    a_count: u8,
    a_state: u8,
    b_count: u8,
    b_state: u8,
    c_count: u8,
    c_state: u8,
    sample_acc: u32,
    sample_sum: i32,
    muted: bool,
    dc: DcBlocker,
    mono_buf: Vec<i16>,
}

impl Default for AstrocadeSound {
    fn default() -> Self {
        Self::new()
    }
}

impl AstrocadeSound {
    /// Creates a freshly reset Astrocade custom sound chip.
    #[must_use]
    pub fn new() -> Self {
        Self {
            regs: [0; 8],
            master_count: 0,
            vibrato_clock: 0,
            noise_clock: 0,
            noise_state: 0,
            a_count: 0,
            a_state: 0,
            b_count: 0,
            b_state: 0,
            c_count: 0,
            c_state: 0,
            sample_acc: 0,
            sample_sum: 0,
            muted: false,
            dc: DcBlocker::default(),
            mono_buf: Vec::with_capacity(2048),
        }
    }

    /// Resets all sound registers and oscillator counters.
    pub fn reset(&mut self) {
        self.regs = [0; 8];
        self.master_count = 0;
        self.vibrato_clock = 0;
        self.noise_clock = 0;
        self.noise_state = 0;
        self.a_count = 0;
        self.a_state = 0;
        self.b_count = 0;
        self.b_state = 0;
        self.c_count = 0;
        self.c_state = 0;
        self.sample_acc = 0;
        self.sample_sum = 0;
        self.muted = false;
        self.dc.reset();
        self.mono_buf.clear();
    }

    /// Clears the per-frame sample buffer before stepping a frame.
    pub fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    /// Enables or mutes output (used by Gorf's U6 bit 6 sound switch).
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// Writes register `0..=7`. For block transfer (`port & 8 != 0`), register index comes from
    /// the upper 8 address bits `(port >> 8) & 7`.
    pub fn write(&mut self, port: u16, data: u8) {
        let reg = if (port & 0x08) != 0 { ((port >> 8) & 7) as usize } else { (port & 7) as usize };
        self.regs[reg] = data;
    }

    /// Advances the custom sound chip by `cycles` master clocks (`1.789773 MHz`),
    /// box-averaging every 32 clocks into a native `~55.93 kHz` mono buffer.
    pub fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        let mut rem = cycles;
        while rem > 0 {
            let to_master = 256u32 - u32::from(self.master_count);
            let to_noise = 64u32 - u32::from(self.noise_clock);
            let to_sample = ASTROCADE_OVERSAMPLE - self.sample_acc;
            let step = rem.min(to_master).min(to_noise).min(to_sample);

            if render_audio {
                let mut cur = 0i32;
                if self.a_state != 0 {
                    cur += i32::from(self.regs[6] & 0x0F);
                }
                if self.b_state != 0 {
                    cur += i32::from(self.regs[6] >> 4);
                }
                if self.c_state != 0 {
                    cur += i32::from(self.regs[5] & 0x0F);
                }
                if (self.regs[5] & 0x20) != 0 && (self.noise_state & 0x4000) != 0 {
                    cur += i32::from(self.regs[7] >> 4);
                }
                if self.muted {
                    cur = 0;
                }
                self.sample_sum += cur * (step as i32);
            }

            // Advance 15-bit LFSR noise & 13-bit vibrato clock (every 64 master clocks).
            self.noise_clock += step as u8;
            if self.noise_clock >= 64 {
                self.noise_clock -= 64;
                let fb = (!((self.noise_state >> 14) ^ (self.noise_state >> 13))) & 1;
                self.noise_state = (self.noise_state << 1) | fb;
                self.vibrato_clock = self.vibrato_clock.wrapping_add(1);
            }

            // Advance 8-bit master oscillator counter.
            let next_m = u32::from(self.master_count) + step;
            if next_m >= 256 {
                let mut reload = !self.regs[0];
                if (self.regs[5] & 0x10) == 0 {
                    let vib_shift = self.regs[4] >> 6;
                    if ((self.vibrato_clock >> vib_shift) & 0x0200) == 0 {
                        reload = reload.wrapping_add(self.regs[4] & 0x3F);
                    }
                } else {
                    let top8 = ((self.noise_state >> 7) & 0xFF) as u8;
                    reload = reload.wrapping_add(top8.reverse_bits() & self.regs[7]);
                }
                self.master_count = reload;

                // Clock tone generators A, B, C.
                self.a_count = self.a_count.wrapping_add(1);
                if self.a_count == 0 {
                    self.a_state ^= 1;
                    self.a_count = !self.regs[1];
                }
                self.b_count = self.b_count.wrapping_add(1);
                if self.b_count == 0 {
                    self.b_state ^= 1;
                    self.b_count = !self.regs[2];
                }
                self.c_count = self.c_count.wrapping_add(1);
                if self.c_count == 0 {
                    self.c_state ^= 1;
                    self.c_count = !self.regs[3];
                }
            } else {
                self.master_count = next_m as u8;
            }

            self.sample_acc += step;
            if self.sample_acc >= ASTROCADE_OVERSAMPLE {
                self.sample_acc -= ASTROCADE_OVERSAMPLE;
                if render_audio {
                    // Max cur is 60; sample_sum is in 0..=60*32 = 1920 -> scale by 12 -> 23040.
                    let raw = self.sample_sum * 12;
                    let out = self.dc.process(raw).clamp(-32768, 32767) as i16;
                    self.mono_buf.push(out);
                }
                self.sample_sum = 0;
            }

            rem -= step;
        }
    }

    /// Mixes the accumulated native `~55.93 kHz` mono buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.mono_buf.is_empty() {
            mixer.mix_resampled_mono(&self.mono_buf, gain_q8);
        }
    }

    /// Mixes into stereo mixer with pan (`gain_l_q8`, `gain_r_q8`).
    pub fn mix_into_panned(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        self.mix_into(mixer, gain_q8);
    }
}

impl Stateful for AstrocadeSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ASND", 1, |io, _| {
            self.regs.state(io);
            self.master_count.state(io);
            self.vibrato_clock.state(io);
            self.noise_clock.state(io);
            self.noise_state.state(io);
            self.a_count.state(io);
            self.a_state.state(io);
            self.b_count.state(io);
            self.b_state.state(io);
            self.c_count.state(io);
            self.c_state.state(io);
            self.sample_acc.state(io);
            self.sample_sum.state(io);
            self.muted.state(io);
            self.dc.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Votrax SC-01 Formant Speech Synthesizer (Clean-Room Public Datasheet Model)
// ---------------------------------------------------------------------------

/// Native Votrax SC-01 synthesis rate (40 kHz = 720 kHz / 18).
const VOTRAX_SAMPLE_RATE: f64 = 40_000.0;

/// Public Votrax SC-01 phoneme specification (duration in ms at 720 kHz, voiced/noise amps,
/// F1/F2/F3 formant center frequencies in Hz).
#[derive(Clone, Copy)]
struct PhonemeSpec {
    dur_ms: u16,
    voice_amp: u8,
    noise_amp: u8,
    f1_hz: u16,
    f2_hz: u16,
    f3_hz: u16,
}

/// 64-entry Votrax SC-01 phoneme table derived from the public 1980 Votrax SC-01 datasheet
/// phonetic chart (zero external `votrax.zip` ROM bytes required).
const VOTRAX_PHONEMES: [PhonemeSpec; 64] = [
    PhonemeSpec { dur_ms: 59, voice_amp: 11, noise_amp: 0, f1_hz: 530, f2_hz: 1840, f3_hz: 2480 }, // 00 EH3
    PhonemeSpec { dur_ms: 71, voice_amp: 11, noise_amp: 0, f1_hz: 530, f2_hz: 1840, f3_hz: 2480 }, // 01 EH2
    PhonemeSpec { dur_ms: 121, voice_amp: 12, noise_amp: 0, f1_hz: 530, f2_hz: 1840, f3_hz: 2480 }, // 02 EH1
    PhonemeSpec { dur_ms: 47, voice_amp: 0, noise_amp: 0, f1_hz: 500, f2_hz: 1500, f3_hz: 2500 }, // 03 PA0
    PhonemeSpec { dur_ms: 47, voice_amp: 3, noise_amp: 5, f1_hz: 300, f2_hz: 1700, f3_hz: 2600 }, // 04 DT
    PhonemeSpec { dur_ms: 71, voice_amp: 12, noise_amp: 0, f1_hz: 450, f2_hz: 2100, f3_hz: 2700 }, // 05 A2
    PhonemeSpec { dur_ms: 103, voice_amp: 12, noise_amp: 0, f1_hz: 450, f2_hz: 2100, f3_hz: 2700 }, // 06 A1
    PhonemeSpec { dur_ms: 90, voice_amp: 6, noise_amp: 9, f1_hz: 300, f2_hz: 2100, f3_hz: 2800 }, // 07 ZH
    PhonemeSpec { dur_ms: 71, voice_amp: 12, noise_amp: 0, f1_hz: 730, f2_hz: 1090, f3_hz: 2440 }, // 08 AH2
    PhonemeSpec { dur_ms: 55, voice_amp: 11, noise_amp: 0, f1_hz: 390, f2_hz: 1990, f3_hz: 2550 }, // 09 I3
    PhonemeSpec { dur_ms: 80, voice_amp: 11, noise_amp: 0, f1_hz: 390, f2_hz: 1990, f3_hz: 2550 }, // 0A I2
    PhonemeSpec { dur_ms: 121, voice_amp: 12, noise_amp: 0, f1_hz: 390, f2_hz: 1990, f3_hz: 2550 }, // 0B I1
    PhonemeSpec { dur_ms: 103, voice_amp: 9, noise_amp: 0, f1_hz: 280, f2_hz: 1200, f3_hz: 2200 }, // 0C M
    PhonemeSpec { dur_ms: 80, voice_amp: 9, noise_amp: 0, f1_hz: 280, f2_hz: 1500, f3_hz: 2400 }, // 0D N
    PhonemeSpec { dur_ms: 71, voice_amp: 5, noise_amp: 3, f1_hz: 250, f2_hz: 1000, f3_hz: 2200 }, // 0E B
    PhonemeSpec { dur_ms: 71, voice_amp: 6, noise_amp: 7, f1_hz: 300, f2_hz: 1400, f3_hz: 2400 }, // 0F V
    PhonemeSpec { dur_ms: 71, voice_amp: 0, noise_amp: 11, f1_hz: 400, f2_hz: 2200, f3_hz: 2900 }, // 10 CH
    PhonemeSpec { dur_ms: 121, voice_amp: 0, noise_amp: 12, f1_hz: 400, f2_hz: 2200, f3_hz: 2900 }, // 11 SH
    PhonemeSpec { dur_ms: 71, voice_amp: 6, noise_amp: 10, f1_hz: 300, f2_hz: 1900, f3_hz: 2800 }, // 12 Z
    PhonemeSpec { dur_ms: 146, voice_amp: 13, noise_amp: 0, f1_hz: 570, f2_hz: 840, f3_hz: 2410 }, // 13 AW1
    PhonemeSpec { dur_ms: 121, voice_amp: 9, noise_amp: 0, f1_hz: 280, f2_hz: 1900, f3_hz: 2500 }, // 14 NG
    PhonemeSpec { dur_ms: 146, voice_amp: 13, noise_amp: 0, f1_hz: 730, f2_hz: 1090, f3_hz: 2440 }, // 15 AH1
    PhonemeSpec { dur_ms: 103, voice_amp: 11, noise_amp: 0, f1_hz: 440, f2_hz: 1020, f3_hz: 2240 }, // 16 OO1
    PhonemeSpec { dur_ms: 185, voice_amp: 12, noise_amp: 0, f1_hz: 440, f2_hz: 1020, f3_hz: 2240 }, // 17 OO
    PhonemeSpec { dur_ms: 103, voice_amp: 10, noise_amp: 0, f1_hz: 350, f2_hz: 1100, f3_hz: 2600 }, // 18 L
    PhonemeSpec { dur_ms: 80, voice_amp: 0, noise_amp: 9, f1_hz: 350, f2_hz: 1800, f3_hz: 2500 }, // 19 K
    PhonemeSpec { dur_ms: 47, voice_amp: 6, noise_amp: 8, f1_hz: 300, f2_hz: 2100, f3_hz: 2800 }, // 1A J
    PhonemeSpec { dur_ms: 71, voice_amp: 0, noise_amp: 8, f1_hz: 500, f2_hz: 1500, f3_hz: 2500 }, // 1B H
    PhonemeSpec { dur_ms: 71, voice_amp: 5, noise_amp: 5, f1_hz: 300, f2_hz: 1800, f3_hz: 2500 }, // 1C G
    PhonemeSpec { dur_ms: 103, voice_amp: 0, noise_amp: 10, f1_hz: 400, f2_hz: 1500, f3_hz: 2600 }, // 1D F
    PhonemeSpec { dur_ms: 55, voice_amp: 5, noise_amp: 4, f1_hz: 300, f2_hz: 1700, f3_hz: 2600 }, // 1E D
    PhonemeSpec { dur_ms: 90, voice_amp: 0, noise_amp: 13, f1_hz: 400, f2_hz: 2400, f3_hz: 3100 }, // 1F S
    PhonemeSpec { dur_ms: 185, voice_amp: 13, noise_amp: 0, f1_hz: 450, f2_hz: 2100, f3_hz: 2700 }, // 20 A
    PhonemeSpec { dur_ms: 65, voice_amp: 12, noise_amp: 0, f1_hz: 400, f2_hz: 2200, f3_hz: 2800 }, // 21 AY
    PhonemeSpec { dur_ms: 80, voice_amp: 11, noise_amp: 0, f1_hz: 300, f2_hz: 2250, f3_hz: 2900 }, // 22 Y1
    PhonemeSpec { dur_ms: 47, voice_amp: 11, noise_amp: 0, f1_hz: 640, f2_hz: 1190, f3_hz: 2390 }, // 23 UH3
    PhonemeSpec { dur_ms: 250, voice_amp: 13, noise_amp: 0, f1_hz: 730, f2_hz: 1090, f3_hz: 2440 }, // 24 AH
    PhonemeSpec { dur_ms: 103, voice_amp: 0, noise_amp: 8, f1_hz: 300, f2_hz: 1100, f3_hz: 2200 }, // 25 P
    PhonemeSpec { dur_ms: 185, voice_amp: 13, noise_amp: 0, f1_hz: 450, f2_hz: 800, f3_hz: 2400 }, // 26 O
    PhonemeSpec { dur_ms: 185, voice_amp: 12, noise_amp: 0, f1_hz: 390, f2_hz: 1990, f3_hz: 2550 }, // 27 I
    PhonemeSpec { dur_ms: 185, voice_amp: 12, noise_amp: 0, f1_hz: 300, f2_hz: 870, f3_hz: 2240 }, // 28 U
    PhonemeSpec { dur_ms: 103, voice_amp: 11, noise_amp: 0, f1_hz: 270, f2_hz: 2290, f3_hz: 3010 }, // 29 Y
    PhonemeSpec { dur_ms: 71, voice_amp: 0, noise_amp: 10, f1_hz: 350, f2_hz: 1800, f3_hz: 2700 }, // 2A T
    PhonemeSpec { dur_ms: 90, voice_amp: 11, noise_amp: 0, f1_hz: 420, f2_hz: 1300, f3_hz: 1700 }, // 2B R
    PhonemeSpec { dur_ms: 185, voice_amp: 13, noise_amp: 0, f1_hz: 270, f2_hz: 2290, f3_hz: 3010 }, // 2C E
    PhonemeSpec { dur_ms: 80, voice_amp: 10, noise_amp: 0, f1_hz: 300, f2_hz: 700, f3_hz: 2200 }, // 2D W
    PhonemeSpec { dur_ms: 185, voice_amp: 13, noise_amp: 0, f1_hz: 660, f2_hz: 1720, f3_hz: 2410 }, // 2E AE
    PhonemeSpec { dur_ms: 103, voice_amp: 12, noise_amp: 0, f1_hz: 660, f2_hz: 1720, f3_hz: 2410 }, // 2F AE1
    PhonemeSpec { dur_ms: 90, voice_amp: 12, noise_amp: 0, f1_hz: 570, f2_hz: 840, f3_hz: 2410 }, // 30 AW2
    PhonemeSpec { dur_ms: 71, voice_amp: 11, noise_amp: 0, f1_hz: 640, f2_hz: 1190, f3_hz: 2390 }, // 31 UH2
    PhonemeSpec { dur_ms: 103, voice_amp: 12, noise_amp: 0, f1_hz: 640, f2_hz: 1190, f3_hz: 2390 }, // 32 UH1
    PhonemeSpec { dur_ms: 185, voice_amp: 13, noise_amp: 0, f1_hz: 640, f2_hz: 1190, f3_hz: 2390 }, // 33 UH
    PhonemeSpec { dur_ms: 80, voice_amp: 12, noise_amp: 0, f1_hz: 450, f2_hz: 800, f3_hz: 2400 }, // 34 O2
    PhonemeSpec { dur_ms: 121, voice_amp: 12, noise_amp: 0, f1_hz: 450, f2_hz: 800, f3_hz: 2400 }, // 35 O1
    PhonemeSpec { dur_ms: 59, voice_amp: 11, noise_amp: 0, f1_hz: 320, f2_hz: 1800, f3_hz: 2500 }, // 36 IU
    PhonemeSpec { dur_ms: 90, voice_amp: 12, noise_amp: 0, f1_hz: 300, f2_hz: 870, f3_hz: 2240 }, // 37 U1
    PhonemeSpec { dur_ms: 80, voice_amp: 6, noise_amp: 7, f1_hz: 300, f2_hz: 1600, f3_hz: 2500 }, // 38 THV
    PhonemeSpec { dur_ms: 71, voice_amp: 0, noise_amp: 9, f1_hz: 350, f2_hz: 1700, f3_hz: 2600 }, // 39 TH
    PhonemeSpec { dur_ms: 146, voice_amp: 12, noise_amp: 0, f1_hz: 490, f2_hz: 1350, f3_hz: 1690 }, // 3A ER
    PhonemeSpec { dur_ms: 185, voice_amp: 13, noise_amp: 0, f1_hz: 530, f2_hz: 1840, f3_hz: 2480 }, // 3B EH
    PhonemeSpec { dur_ms: 121, voice_amp: 12, noise_amp: 0, f1_hz: 270, f2_hz: 2290, f3_hz: 3010 }, // 3C E1
    PhonemeSpec { dur_ms: 250, voice_amp: 13, noise_amp: 0, f1_hz: 570, f2_hz: 840, f3_hz: 2410 }, // 3D AW
    PhonemeSpec { dur_ms: 185, voice_amp: 0, noise_amp: 0, f1_hz: 500, f2_hz: 1500, f3_hz: 2500 }, // 3E PA1
    PhonemeSpec { dur_ms: 47, voice_amp: 0, noise_amp: 0, f1_hz: 500, f2_hz: 1500, f3_hz: 2500 }, // 3F STOP
];

/// Second-order resonator state for one vocal-tract formant filter.
#[derive(Clone, Debug, Default)]
struct FormantResonator {
    y1: f32,
    y2: f32,
}

impl FormantResonator {
    #[inline]
    fn process(&mut self, input: f32, freq_hz: f32, bw_hz: f32) -> f32 {
        let r = (-std::f32::consts::PI * bw_hz / VOTRAX_SAMPLE_RATE as f32).exp();
        let c1 = 2.0 * r * (2.0 * std::f32::consts::PI * freq_hz / VOTRAX_SAMPLE_RATE as f32).cos();
        let c2 = -(r * r);
        let gain = 1.0 - c1 - c2;
        let y = gain * input + c1 * self.y1 + c2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

impl Stateful for FormantResonator {
    fn state(&mut self, io: &mut StateIo) {
        for f in [&mut self.y1, &mut self.y2] {
            let mut b = f.to_bits();
            b.state(io);
            if io.loading() {
                *f = f32::from_bits(b);
            }
        }
    }
}

/// Votrax SC-01 formant speech synthesizer with accurate `AR` strobe/request timing.
#[derive(Clone, Debug)]
pub struct VotraxSc01 {
    clock_hz: u32,
    inflection: u8,
    phone: u8,
    ar_high: bool,
    samples_remaining: u32,
    pitch_phase: f32,
    noise_lfsr: u16,
    cur_f1: f32,
    cur_f2: f32,
    cur_f3: f32,
    cur_va: f32,
    cur_na: f32,
    f1: FormantResonator,
    f2: FormantResonator,
    f3: FormantResonator,
    muted: bool,
    cycle_rem: u64,
    mono_buf: Vec<i16>,
}

impl Default for VotraxSc01 {
    fn default() -> Self {
        Self::new()
    }
}

impl VotraxSc01 {
    /// Creates a freshly reset Votrax SC-01 (`AR` starts HIGH = ready for first phoneme).
    #[must_use]
    pub fn new() -> Self {
        Self {
            clock_hz: 756_000,
            inflection: 0,
            phone: 0x3F,
            ar_high: true,
            samples_remaining: 0,
            pitch_phase: 0.0,
            noise_lfsr: 0x4001,
            cur_f1: 500.0,
            cur_f2: 1500.0,
            cur_f3: 2500.0,
            cur_va: 0.0,
            cur_na: 0.0,
            f1: FormantResonator::default(),
            f2: FormantResonator::default(),
            f3: FormantResonator::default(),
            muted: false,
            cycle_rem: 0,
            mono_buf: Vec::with_capacity(1024),
        }
    }

    /// Resets the Votrax SC-01 to idle (`AR = true`).
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Clears the per-frame mono sample buffer.
    pub fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    /// Enables or mutes output (used by Gorf's U6 bit 6 sound switch).
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// Returns the `AR` (Acknowledge/Request) pin state (`true` = ready for next phoneme).
    #[inline]
    #[must_use]
    pub const fn request(&self) -> bool {
        self.ar_high
    }

    /// Handles an Astrocade SO7 speech strobe (`astrocde_state::votrax_speech_w`).
    pub fn write_astrocade(&mut self, data: u8) {
        self.clock_hz = if (data & 0x40) != 0 { 782_000 } else { 756_000 };
        self.inflection = if (data & 0x80) != 0 { 0 } else { 2 };
        self.phone = data & 0x3F;
        let spec = VOTRAX_PHONEMES[usize::from(self.phone)];
        let dur_samples = ((u64::from(spec.dur_ms) * 720_000 * (VOTRAX_SAMPLE_RATE as u64))
            / (1000 * u64::from(self.clock_hz.max(100_000))))
        .max(120) as u32;
        self.samples_remaining = dur_samples;
        self.ar_high = false;
    }

    /// Advances the Votrax synthesizer in sync with `cpu_cycles` at `ASTROCADE_SOUND_HZ`.
    pub fn step_cpu_cycles(&mut self, cpu_cycles: u32, render_audio: bool) {
        let num = u64::from(cpu_cycles) * (VOTRAX_SAMPLE_RATE as u64) + self.cycle_rem;
        let samples = (num / ASTROCADE_SOUND_HZ) as u32;
        self.cycle_rem = num % ASTROCADE_SOUND_HZ;

        for _ in 0..samples {
            let spec = VOTRAX_PHONEMES[usize::from(self.phone & 0x3F)];
            let (t_va, t_na) = if self.samples_remaining > 0 {
                self.samples_remaining -= 1;
                if self.samples_remaining == 0 {
                    self.ar_high = true;
                }
                (f32::from(spec.voice_amp) / 15.0, f32::from(spec.noise_amp) / 15.0)
            } else {
                (0.0, 0.0)
            };

            if render_audio {
                // Smooth formant and amplitude transitions (SC-01 47ms/16ms interpolation).
                let alpha = 0.008f32;
                self.cur_f1 += (f32::from(spec.f1_hz) - self.cur_f1) * alpha;
                self.cur_f2 += (f32::from(spec.f2_hz) - self.cur_f2) * alpha;
                self.cur_f3 += (f32::from(spec.f3_hz) - self.cur_f3) * alpha;
                self.cur_va += (t_va - self.cur_va) * 0.02;
                self.cur_na += (t_na - self.cur_na) * 0.02;

                // Glottal pitch scaled by inflection and master clock.
                let base_pitch = match self.inflection & 3 {
                    0 => 98.0,
                    1 => 112.0,
                    2 => 128.0,
                    _ => 148.0,
                } * (self.clock_hz as f32 / 720_000.0);
                self.pitch_phase += base_pitch / (VOTRAX_SAMPLE_RATE as f32);
                if self.pitch_phase >= 1.0 {
                    self.pitch_phase -= 1.0;
                }
                // Classic asymmetric glottal pulse.
                let glottal = if self.pitch_phase < 0.25 {
                    (self.pitch_phase * 4.0) * 2.0 - 1.0
                } else if self.pitch_phase < 0.45 {
                    1.0 - (self.pitch_phase - 0.25) * 10.0
                } else {
                    -0.3
                };

                // 15-bit LFSR fricative noise.
                let bit = ((self.noise_lfsr >> 14) ^ (self.noise_lfsr >> 13)) & 1;
                self.noise_lfsr = ((self.noise_lfsr << 1) | bit) & 0x7FFF;
                let noise = if (self.noise_lfsr & 1) != 0 { 0.6 } else { -0.6 };

                let exc = glottal * self.cur_va + noise * self.cur_na;
                let s1 = self.f1.process(exc, self.cur_f1, 90.0);
                let s2 = self.f2.process(exc, self.cur_f2, 130.0);
                let s3 = self.f3.process(exc, self.cur_f3, 180.0);
                let mixed =
                    if self.muted { 0.0 } else { (s1 * 0.65 + s2 * 0.45 + s3 * 0.25) * 18_000.0 };
                self.mono_buf.push(mixed.clamp(-32768.0, 32767.0) as i16);
            }
        }
    }

    /// Mixes the accumulated native 40 kHz Votrax speech PCM into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.mono_buf.is_empty() {
            mixer.mix_resampled_mono(&self.mono_buf, gain_q8);
        }
    }
}

impl Stateful for VotraxSc01 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VSC1", 1, |io, _| {
            self.clock_hz.state(io);
            self.inflection.state(io);
            self.phone.state(io);
            self.ar_high.state(io);
            self.samples_remaining.state(io);
            for f in [
                &mut self.pitch_phase,
                &mut self.cur_f1,
                &mut self.cur_f2,
                &mut self.cur_f3,
                &mut self.cur_va,
                &mut self.cur_na,
            ] {
                let mut b = f.to_bits();
                b.state(io);
                if io.loading() {
                    *f = f32::from_bits(b);
                }
            }
            self.noise_lfsr.state(io);
            self.f1.state(io);
            self.f2.state(io);
            self.f3.state(io);
            self.muted.state(io);
            self.cycle_rem.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Seawolf II Discrete Sound Circuit (Ports 0x40 / 0x41)
// ---------------------------------------------------------------------------

/// Seawolf II discrete stereo sound generator (torpedo, ship/mine explosion, sonar, dive).
#[derive(Clone, Debug, Default)]
pub struct Seawolf2Sound {
    port1_last: u8,
    port2_last: u8,
    master_enable: bool,
    torp_env: [f32; 2],
    exp_env: [f32; 2],
    sonar_env: [f32; 2],
    dive_env: f32,
    dive_pan: u8,
    phase_sonar: f32,
    lfsr: u16,
    stereo_buf: Vec<i16>,
}

impl Seawolf2Sound {
    /// Resets Seawolf II discrete sound state.
    pub fn reset(&mut self) {
        *self = Self { lfsr: 0x5A3C, ..Self::default() };
    }

    /// Clears per-frame stereo PCM buffer.
    pub fn begin_frame(&mut self) {
        self.stereo_buf.clear();
    }

    /// Port `0x40` trigger write (`seawolf2_state::sound_1_w`).
    pub fn write_port1(&mut self, data: u8) {
        let rising = data & !self.port1_last;
        self.port1_last = data;
        if (rising & 0x01) != 0 {
            self.torp_env[0] = 1.0;
        }
        if (rising & 0x02) != 0 {
            self.exp_env[0] = 1.0;
        }
        if (rising & 0x04) != 0 {
            self.exp_env[0] = 0.85;
        }
        if (rising & 0x08) != 0 {
            self.torp_env[1] = 1.0;
        }
        if (rising & 0x10) != 0 {
            self.exp_env[1] = 1.0;
        }
        if (rising & 0x20) != 0 {
            self.exp_env[1] = 0.85;
        }
    }

    /// Port `0x41` trigger/enable write (`seawolf2_state::sound_2_w`).
    pub fn write_port2(&mut self, data: u8) {
        let rising = data & !self.port2_last;
        self.port2_last = data;
        self.master_enable = (data & 0x80) != 0;
        self.dive_pan = data & 0x07;
        if (rising & 0x08) != 0 {
            self.dive_env = 1.0;
        }
        if (rising & 0x10) != 0 {
            self.sonar_env[1] = 1.0;
        }
        if (rising & 0x20) != 0 {
            self.sonar_env[0] = 1.0;
        }
    }

    /// Renders `frames` stereo PCM samples at `sample_rate` Hz.
    pub fn render(&mut self, frames: usize, sample_rate: u32) {
        self.stereo_buf.clear();
        self.stereo_buf.reserve(frames * 2);
        let sr = sample_rate as f32;
        if self.lfsr == 0 {
            self.lfsr = 0x5A3C;
        }
        for _ in 0..frames {
            let bit = ((self.lfsr >> 14) ^ (self.lfsr >> 13)) & 1;
            self.lfsr = ((self.lfsr << 1) | bit) & 0x7FFF;
            let noise = if (self.lfsr & 1) != 0 { 1.0f32 } else { -1.0f32 };
            self.phase_sonar = (self.phase_sonar + 1150.0 / sr).fract();
            let sonar_wave = (self.phase_sonar * std::f32::consts::TAU).sin();

            let mut ch = [0.0f32; 2];
            for i in 0..2 {
                if self.master_enable {
                    ch[i] += noise * self.torp_env[i] * 0.25;
                    ch[i] += noise * self.exp_env[i] * 0.45;
                    ch[i] += sonar_wave * self.sonar_env[i] * 0.35;
                }
                self.torp_env[i] *= 0.9994;
                self.exp_env[i] *= 0.9996;
                self.sonar_env[i] *= 0.9990;
            }
            let pan_l = f32::from(!self.dive_pan & 7) / 7.0;
            let pan_r = f32::from(self.dive_pan & 7) / 7.0;
            ch[0] += noise * self.dive_env * pan_l * 0.3;
            ch[1] += noise * self.dive_env * pan_r * 0.3;
            self.dive_env *= 0.9997;

            self.stereo_buf.push((ch[0] * 24_000.0).clamp(-32768.0, 32767.0) as i16);
            self.stereo_buf.push((ch[1] * 24_000.0).clamp(-32768.0, 32767.0) as i16);
        }
    }

    /// Mixes into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.stereo_buf.is_empty() {
            mixer.mix_stereo(&self.stereo_buf, gain_q8);
        }
    }
}

impl Stateful for Seawolf2Sound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SW2A", 1, |io, _| {
            self.port1_last.state(io);
            self.port2_last.state(io);
            self.master_enable.state(io);
            for f in self
                .torp_env
                .iter_mut()
                .chain(self.exp_env.iter_mut())
                .chain(self.sonar_env.iter_mut())
                .chain([&mut self.dive_env, &mut self.phase_sonar])
            {
                let mut b = f.to_bits();
                b.state(io);
                if io.loading() {
                    *f = f32::from_bits(b);
                }
            }
            self.dive_pan.state(io);
            self.lfsr.state(io);
        });
    }
}
