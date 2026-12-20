//! Audio subsystems and Intel 8255 PPI for the extended Galaxian, Scramble, and
//! Super Cobra board families.
//!
//! Includes:
//! - [`GalaxianDiscreteAudio`]: exact discrete analog sound board ported from audited MAME
//!   `mame0289` BSD-3-Clause `galaxian/galaxian_a.cpp` (copyright-holders: Couriersud).
//! - [`KonamiSoundBoard`]: Z80 sound CPU + 1/2/3 AY-3-8910 PSGs + Konami hardware cascade
//!   timer (`1.789772 MHz`), ported from audited MAME BSD-3-Clause `galaxian/galaxian.cpp`,
//!   `galaxian/scramble.cpp`, and `galaxian/scobra.cpp`.
//! - [`Ppi8255`]: Intel 8255 Programmable Peripheral Interface (Mode 0 + BSR).

use cab_sched::DEFAULT_SAMPLE_RATE;
use cab_sched::levels::{SSG, half};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus, Cpu};

use crate::golden::frogger_scramble::{frogger_sound_timer, konami_sound_timer};
use crate::golden::konami_amp::KonamiAmp;

/// Konami sound Z80 and AY-3-8910 clock (`14.318181 MHz / 8 = 1,789,772 Hz`).
pub const KONAMI_SOUND_CLOCK_HZ: f64 = 1_789_772.0;
/// Konami AY-3-8910 native tick rate (`1,789,772 / 8 = 223,721.5 Hz`).
pub const KONAMI_AY_NATIVE_RATE_HZ: f64 = KONAMI_SOUND_CLOCK_HZ / 8.0;
/// Konami sound Z80 cycles per Galaxian video frame (`1,789,772 / 60.606061 = 29,531`).
pub const KONAMI_SOUND_CYCLES_PER_FRAME: u64 = 29_531;

/// Helper to serialize/deserialize an `f64` deterministically via its IEEE-754 bit pattern.
#[inline]
pub fn state_f64(val: &mut f64, io: &mut StateIo) {
    let mut bits = val.to_bits();
    bits.state(io);
    if io.loading() {
        *val = f64::from_bits(bits);
    }
}

/// Lightweight Intel 8255 Programmable Peripheral Interface (Mode 0 + BSR).
#[derive(Clone, Copy, Debug, Default)]
pub struct Ppi8255 {
    /// Control register (`0x9B` on reset = all ports input).
    pub control: u8,
    /// Latched Port A output register.
    pub port_a_out: u8,
    /// Latched Port B output register.
    pub port_b_out: u8,
    /// Latched Port C output register.
    pub port_c_out: u8,
}

impl Ppi8255 {
    /// Resets the PPI to power-on Mode 0 all-input state.
    pub fn reset(&mut self) {
        self.control = 0x9B;
        self.port_a_out = 0;
        self.port_b_out = 0;
        self.port_c_out = 0;
    }

    /// Reads register `0..=3` given external pin levels `(in_a, in_b, in_c)`.
    #[must_use]
    pub fn read(&self, reg: usize, in_a: u8, in_b: u8, in_c: u8) -> u8 {
        match reg & 3 {
            0 => {
                if (self.control & 0x10) != 0 {
                    in_a
                } else {
                    self.port_a_out
                }
            }
            1 => {
                if (self.control & 0x02) != 0 {
                    in_b
                } else {
                    self.port_b_out
                }
            }
            2 => {
                let lo =
                    if (self.control & 0x01) != 0 { in_c & 0x0F } else { self.port_c_out & 0x0F };
                let hi =
                    if (self.control & 0x08) != 0 { in_c & 0xF0 } else { self.port_c_out & 0xF0 };
                lo | hi
            }
            _ => self.control,
        }
    }

    /// Writes register `0..=3`. Returns `Some((port_idx, new_val))` when an output port changes.
    pub fn write(&mut self, reg: usize, value: u8) -> Option<(usize, u8)> {
        match reg & 3 {
            0 => {
                self.port_a_out = value;
                Some((0, value))
            }
            1 => {
                self.port_b_out = value;
                Some((1, value))
            }
            2 => {
                self.port_c_out = value;
                Some((2, value))
            }
            _ => {
                if (value & 0x80) != 0 {
                    self.control = value;
                    self.port_a_out = 0;
                    self.port_b_out = 0;
                    self.port_c_out = 0;
                    None
                } else {
                    let bit = (value >> 1) & 7;
                    if (value & 1) != 0 {
                        self.port_c_out |= 1 << bit;
                    } else {
                        self.port_c_out &= !(1 << bit);
                    }
                    Some((2, self.port_c_out))
                }
            }
        }
    }
}

impl Stateful for Ppi8255 {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.port_a_out.state(io);
        self.port_b_out.state(io);
        self.port_c_out.state(io);
    }
}

/// Exact analytical NE555 astable oscillator with external control-voltage (`v_cv`) modulation.
#[derive(Clone, Debug)]
struct Timer555AstableCv {
    r1: f64,
    r2: f64,
    c: f64,
    v_high: f64,
    v_cap: f64,
    flip_flop: bool,
}

impl Timer555AstableCv {
    const VCC: f64 = 5.0;

    const fn new(r1: f64, r2: f64, c: f64, v_high: f64) -> Self {
        Self { r1, r2, c, v_high, v_cap: 0.0, flip_flop: false }
    }

    fn reset(&mut self) {
        self.v_cap = 0.0;
        self.flip_flop = false;
    }

    #[inline]
    fn step(&mut self, enable: bool, v_cv: f64, dt: f64) -> (f64, bool) {
        if !enable {
            self.v_cap = 0.0;
            self.flip_flop = false;
            return (0.0, false);
        }

        let v_th = v_cv.clamp(0.05, Self::VCC - 0.05);
        let v_tr = 0.5 * v_th;
        let tau_c = (self.r1 + self.r2) * self.c;
        let tau_d = self.r2 * self.c;

        let mut t_rem = dt;
        let mut t_high = 0.0;
        let mut guard = 0u32;

        while t_rem > 1e-12 && guard < 32 {
            guard += 1;
            if self.flip_flop {
                if self.v_cap >= v_th {
                    self.flip_flop = false;
                    continue;
                }
                let ratio = (Self::VCC - v_th) / (Self::VCC - self.v_cap).max(1e-9);
                let t_hit = if ratio > 0.0 && ratio < 1.0 { -tau_c * ratio.ln() } else { 0.0 };
                if t_hit <= t_rem {
                    t_high += t_hit;
                    t_rem -= t_hit;
                    self.v_cap = v_th;
                    self.flip_flop = false;
                } else {
                    self.v_cap = Self::VCC - (Self::VCC - self.v_cap) * (-t_rem / tau_c).exp();
                    t_high += t_rem;
                    t_rem = 0.0;
                }
            } else {
                if self.v_cap <= v_tr {
                    self.flip_flop = true;
                    continue;
                }
                let ratio = v_tr / self.v_cap.max(1e-9);
                let t_hit = if ratio > 0.0 && ratio < 1.0 { -tau_d * ratio.ln() } else { 0.0 };
                if t_hit <= t_rem {
                    t_rem -= t_hit;
                    self.v_cap = v_tr;
                    self.flip_flop = true;
                } else {
                    self.v_cap *= (-t_rem / tau_d).exp();
                    t_rem = 0.0;
                }
            }
        }

        (self.v_high * (t_high / dt), self.flip_flop)
    }

    fn state(&mut self, io: &mut StateIo) {
        state_f64(&mut self.v_cap, io);
        self.flip_flop.state(io);
    }
}

/// Discrete analog sound synthesizer for Galaxian and Moon Cresta boards, ported from
/// audited MAME `mame0289` BSD-3-Clause `galaxian/galaxian_a.cpp`.
#[derive(Clone, Debug)]
pub struct GalaxianDiscreteAudio {
    lfo_bits: u8,
    fs_bits: u8,
    vol_bits: u8,
    pitch: u8,
    hit_enable: bool,
    fire_enable: bool,
    lfsr: u32,
    lfsr_out: bool,
    lfsr_phase: f64,
    v2_phase: f64,
    noise_latched: bool,
    lfo_cap: f64,
    fs_timers: [Timer555AstableCv; 3],
    bck_cap: f64,
    pitch_pos: f64,
    hit_cap: f64,
    bp_x1: f64,
    bp_x2: f64,
    bp_y1: f64,
    bp_y2: f64,
    fire_rc_cap: f64,
    fire_timer: Timer555AstableCv,
    fire_cap: f64,
    c26_cap: f64,
    c46_cap: f64,
}

impl GalaxianDiscreteAudio {
    const MASTER_CLOCK: f64 = 18_432_000.0;
    const SOUND_CLOCK: f64 = Self::MASTER_CLOCK / 6.0 / 2.0; // 1.536 MHz
    const RNG_RATE: f64 = (Self::MASTER_CLOCK / 3.0 * 2.0) / 100.0;
    const V2_RATE: f64 = 60.0 * 264.0 / 2.0;
    const TTL_OUT: f64 = 4.0;
    const DIODE_DROP: f64 = 0.5;

    const R15: f64 = 100_000.0;
    const R16: f64 = 220_000.0;
    const R17: f64 = 470_000.0;
    const R18: f64 = 1_000_000.0;
    const R19: f64 = 330_000.0;
    const R20: f64 = 15_000.0;
    const R21: f64 = 100_000.0;
    const C15: f64 = 1e-6;

    const R22: f64 = 100_000.0;
    const R23: f64 = 470_000.0;
    const R24: f64 = 10_000.0;
    const R25: f64 = 100_000.0;
    const R26: f64 = 330_000.0;
    const R27: f64 = 10_000.0;
    const R28: f64 = 100_000.0;
    const R29: f64 = 220_000.0;
    const R30: f64 = 10_000.0;
    const R31: f64 = 47_000.0;
    const R32: f64 = 47_000.0;
    const R33: f64 = 10_000.0;
    const C17: f64 = 0.01e-6;
    const C18: f64 = 0.01e-6;
    const C19: f64 = 0.01e-6;
    const C20: f64 = 0.1e-6;

    const R35: f64 = 150_000.0;
    const R36: f64 = 22_000.0;
    const R37: f64 = 470_000.0;
    const R38: f64 = 33_000.0;
    const R39: f64 = 22_000.0;
    const C21: f64 = 2.2e-6;
    const C22: f64 = 0.01e-6;
    const C23: f64 = 0.01e-6;
    const HIT_VREF: f64 = 5.0 * Self::R39 / (Self::R38 + Self::R39);

    const R41: f64 = 100_000.0;
    const R43: f64 = 2_200.0;
    const R44: f64 = 10_000.0;
    const R45: f64 = 22_000.0;
    const R46: f64 = 10_000.0;
    const R47: f64 = 2_200.0;
    const R48: f64 = 2_200.0;
    const C25: f64 = 1e-6;
    const C26: f64 = 0.01e-6;
    const C27: f64 = 0.01e-6;
    const C28: f64 = 47e-6;

    const R34: f64 = 5_100.0;
    const R40: f64 = 2_200.0 * 0.6;
    const R49: f64 = 10_000.0;
    const R50: f64 = 22_000.0;
    const R51: f64 = 33_000.0;
    const R52: f64 = 15_000.0;
    const R91: f64 = 10_000.0;
    const C46: f64 = 0.1e-6;
    const AMP_INPUT_R: f64 = 100_000.0;

    fn idle_mix_dc() -> f64 {
        let g_sum = 1.0 / Self::R34 + 1.0 / Self::R40 + 1.0 / Self::R43 + 1.0 / Self::R91;
        (Self::HIT_VREF / Self::R40) / g_sum
    }

    /// Creates a new initialized discrete Galaxian audio synthesizer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            lfo_bits: 0,
            fs_bits: 0,
            vol_bits: 0,
            pitch: 0xFF,
            hit_enable: false,
            fire_enable: false,
            lfsr: 0,
            lfsr_out: false,
            lfsr_phase: 0.0,
            v2_phase: 0.0,
            noise_latched: false,
            lfo_cap: 5.0 / 3.0,
            fs_timers: [
                Timer555AstableCv::new(Self::R22, Self::R23, Self::C17, 4.5),
                Timer555AstableCv::new(Self::R25, Self::R26, Self::C18, 4.5),
                Timer555AstableCv::new(Self::R28, Self::R29, Self::C19, 4.5),
            ],
            bck_cap: 0.0,
            pitch_pos: 0.0,
            hit_cap: 0.0,
            bp_x1: 0.0,
            bp_x2: 0.0,
            bp_y1: 0.0,
            bp_y2: 0.0,
            fire_rc_cap: Self::TTL_OUT,
            fire_timer: Timer555AstableCv::new(Self::R44, Self::R45, Self::C27, 1.0),
            fire_cap: 0.0,
            c26_cap: 0.0,
            c46_cap: Self::idle_mix_dc(),
        }
    }

    /// Resets the discrete sound board to power-on defaults.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Writes bit `0..=3` of the LFO frequency DAC latch (`0x6004..=0x6007` / `0xA004..=0xA007`).
    pub fn write_lfo(&mut self, bit: usize, data: u8) {
        if (data & 1) != 0 {
            self.lfo_bits |= 1 << (bit & 3);
        } else {
            self.lfo_bits &= !(1 << (bit & 3));
        }
    }

    /// Writes discrete sound control latch `0..=7` (`0x6800..=0x6807` / `0xA800..=0xA807`).
    pub fn write_sound_reg(&mut self, reg: usize, data: u8) {
        let on = (data & 1) != 0;
        match reg & 7 {
            0..=2 => {
                let idx = reg & 7;
                if on {
                    self.fs_bits |= 1 << idx;
                } else {
                    self.fs_bits &= !(1 << idx);
                    self.fs_timers[idx].reset();
                }
            }
            3 => {
                if on && !self.hit_enable {
                    self.hit_cap = self.hit_cap.max(Self::TTL_OUT - Self::DIODE_DROP);
                }
                self.hit_enable = on;
            }
            5 => {
                if on && !self.fire_enable {
                    self.fire_cap = self.fire_cap.max(Self::TTL_OUT - Self::DIODE_DROP);
                }
                self.fire_enable = on;
            }
            6 => {
                if on {
                    self.vol_bits |= 1;
                } else {
                    self.vol_bits &= !1;
                }
            }
            7 => {
                if on {
                    self.vol_bits |= 2;
                } else {
                    self.vol_bits &= !2;
                }
            }
            _ => {}
        }
    }

    /// Writes the programmable pitch divider latch (`0x7800` / `0xB800`).
    pub fn write_pitch(&mut self, data: u8) {
        self.pitch = data;
    }

    #[inline]
    fn bck_dac_voltage(&self) -> f64 {
        const G_BIAS: f64 = 1.0 / GalaxianDiscreteAudio::R20;
        const G_GND: f64 = 1.0 / GalaxianDiscreteAudio::R19;
        const G0: f64 = 1.0 / GalaxianDiscreteAudio::R18;
        const G1: f64 = 1.0 / GalaxianDiscreteAudio::R17;
        const G2: f64 = 1.0 / GalaxianDiscreteAudio::R16;
        const G3: f64 = 1.0 / GalaxianDiscreteAudio::R15;
        const G_TOTAL: f64 = G_BIAS + G_GND + G0 + G1 + G2 + G3;
        const I_BIAS: f64 = 4.4 * G_BIAS;

        let mut i = I_BIAS;
        if (self.lfo_bits & 1) != 0 {
            i += Self::TTL_OUT * G0;
        }
        if (self.lfo_bits & 2) != 0 {
            i += Self::TTL_OUT * G1;
        }
        if (self.lfo_bits & 4) != 0 {
            i += Self::TTL_OUT * G2;
        }
        if (self.lfo_bits & 8) != 0 {
            i += Self::TTL_OUT * G3;
        }
        i / G_TOTAL
    }

    #[inline]
    fn step_noise(&mut self, dt: f64) {
        self.lfsr_phase += Self::RNG_RATE * dt;
        while self.lfsr_phase >= 1.0 {
            self.lfsr_phase -= 1.0;
            let in0 = (self.lfsr >> 4) & 1;
            let in1 = ((self.lfsr >> 16) & 1) ^ 1;
            let f0 = in0 ^ in1;
            self.lfsr = ((self.lfsr << 1) | f0) & 0x1_FFFF;
            self.lfsr_out = f0 != 0;
        }

        self.v2_phase += Self::V2_RATE * dt;
        while self.v2_phase >= 1.0 {
            self.v2_phase -= 1.0;
            self.noise_latched = self.lfsr_out;
        }
    }

    #[inline]
    fn step_pitch(&mut self, dt: f64) -> (f64, f64, f64) {
        if self.pitch == 0xFF {
            let cnt = (self.pitch_pos as u8) & 0x0F;
            let qa = if (cnt & 1) != 0 { Self::TTL_OUT } else { 0.0 };
            let qc = if (cnt & 4) != 0 { Self::TTL_OUT } else { 0.0 };
            let qd = if (cnt & 8) != 0 { Self::TTL_OUT } else { 0.0 };
            return (qa, qc, qd);
        }

        let div = f64::from(256u16 - u16::from(self.pitch));
        let ticks = (Self::SOUND_CLOCK / div) * dt;
        let full_cycles = (ticks / 16.0).floor();
        let mut rem = ticks - full_cycles * 16.0;

        let mut hi_a = full_cycles * 8.0;
        let mut hi_c = full_cycles * 8.0;
        let mut hi_d = full_cycles * 8.0;

        while rem > 1e-12 {
            let state = (self.pitch_pos as u8) & 0x0F;
            let next_edge = self.pitch_pos.floor() + 1.0;
            let seg = rem.min(next_edge - self.pitch_pos);
            if (state & 1) != 0 {
                hi_a += seg;
            }
            if (state & 4) != 0 {
                hi_c += seg;
            }
            if (state & 8) != 0 {
                hi_d += seg;
            }
            self.pitch_pos += seg;
            if self.pitch_pos >= 16.0 {
                self.pitch_pos -= 16.0;
            }
            rem -= seg;
        }

        let inv = Self::TTL_OUT / ticks;
        (hi_a * inv, hi_c * inv, hi_d * inv)
    }

    /// Renders `dst.len()` mono samples at `DEFAULT_SAMPLE_RATE` (`44,100 Hz`).
    pub fn render_mono(&mut self, dst: &mut [i16]) {
        let sr = f64::from(DEFAULT_SAMPLE_RATE);
        let dt = 1.0 / sr;
        let dt_sub = dt * 0.25;

        let v_dac = self.bck_dac_voltage();
        let lfo_dv_dt = ((5.0 - 0.7) - v_dac).max(0.0) / (Self::R21 * Self::C15);

        let r_lfo_par = 1.0 / (1.0 / Self::R31 + 1.0 / Self::R32 + 1.0 / Self::R33);
        let lfo_gain = Self::R33 / r_lfo_par;
        let lfo_offset = -5.0 * Self::R33 / Self::R31;

        let r_bck = 1.0 / (1.0 / Self::R24 + 1.0 / Self::R27 + 1.0 / Self::R30);
        let alpha_bck = 1.0 - (-dt / (r_bck * Self::C20)).exp();

        let hit_decay = (-dt / ((Self::R35 + Self::R36) * Self::C21)).exp();

        let r_bp_par = (Self::R35 * Self::R36) / (Self::R35 + Self::R36);
        let bp_a = (Self::C22 + Self::C23) / (Self::R37 * Self::C22 * Self::C23);
        let bp_b = 1.0 / (r_bp_par * Self::R37 * Self::C22 * Self::C23);
        let bp_g = -1.0 / (Self::R35 * Self::C23);
        let k = 2.0 * sr;
        let d0 = k * k + bp_a * k + bp_b;
        let bp_b0 = (bp_g * k) / d0;
        let bp_a1 = (2.0 * (bp_b - k * k)) / d0;
        let bp_a2 = (k * k - bp_a * k + bp_b) / d0;

        let alpha_fire_rc = 1.0 - (-dt_sub / (Self::R47 * Self::C28)).exp();
        let fire_decay = (-dt_sub / (Self::R41 * Self::C25)).exp();
        let alpha_c26 = 1.0 - (-dt / (Self::R43 * Self::C26)).exp();
        let r_fire_cv_par = 1.0 / (1.0 / Self::R46 + 1.0 / Self::R48);

        let g_r34 = 1.0 / Self::R34;
        let g_r40 = 1.0 / Self::R40;
        let g_r43 = 1.0 / Self::R43;
        let g_r49 = 1.0 / Self::R49;
        let g_r50 = 1.0 / Self::R50;
        let g_r51 = 1.0 / Self::R51;
        let g_r52 = 1.0 / Self::R52;
        let g_r91 = 1.0 / Self::R91;

        let vol1 = (self.vol_bits & 1) != 0;
        let vol2 = (self.vol_bits & 2) != 0;
        let g_pre_sum =
            g_r51 + g_r50 + g_r34 + if vol1 { g_r49 } else { 0.0 } + if vol2 { g_r52 } else { 0.0 };
        let g_mix_sum = g_r34 + g_r40 + g_r43 + g_r91;
        let alpha_c46 = 1.0 - (-dt / (Self::AMP_INPUT_R * Self::C46)).exp();

        let v_hit_charge = if self.hit_enable { Self::TTL_OUT - Self::DIODE_DROP } else { 0.0 };
        let v_fire_charge = if self.fire_enable { Self::TTL_OUT - Self::DIODE_DROP } else { 0.0 };
        let v_172 = if self.fire_enable { 0.0 } else { Self::TTL_OUT };

        for slot in dst.iter_mut() {
            self.step_noise(dt);

            self.lfo_cap += lfo_dv_dt * dt;
            while self.lfo_cap >= 10.0 / 3.0 {
                self.lfo_cap -= 5.0 / 3.0;
            }
            let v_cv = (self.lfo_cap * lfo_gain + lfo_offset).clamp(0.0, 5.0);

            let (v_fs1, _) = self.fs_timers[0].step((self.fs_bits & 1) != 0, v_cv, dt);
            let (v_fs2, _) = self.fs_timers[1].step((self.fs_bits & 2) != 0, v_cv, dt);
            let (v_fs3, _) = self.fs_timers[2].step((self.fs_bits & 4) != 0, v_cv, dt);
            let v_bck_in = (v_fs1 + v_fs2 + v_fs3) / 3.0;
            self.bck_cap += (v_bck_in - self.bck_cap) * alpha_bck;

            let (qa, qc, qd) = self.step_pitch(dt);

            if v_hit_charge > self.hit_cap {
                self.hit_cap = v_hit_charge;
            }
            let v_hit_in = if self.noise_latched {
                let v = self.hit_cap;
                self.hit_cap *= hit_decay;
                v
            } else {
                0.0
            };
            let bp_y = bp_b0 * (v_hit_in - self.bp_x2) - bp_a1 * self.bp_y1 - bp_a2 * self.bp_y2;
            self.bp_x2 = self.bp_x1;
            self.bp_x1 = v_hit_in;
            self.bp_y2 = self.bp_y1;
            self.bp_y1 = bp_y;
            let v_hit_out = (bp_y + Self::HIT_VREF).clamp(0.0, 5.0);

            let noise_v = if self.noise_latched { Self::TTL_OUT } else { 0.0 };
            let mut v_182_sum = 0.0;
            for _ in 0..4 {
                self.fire_rc_cap += (v_172 - self.fire_rc_cap) * alpha_fire_rc;
                let v_178 = r_fire_cv_par * (noise_v / Self::R46 + self.fire_rc_cap / Self::R48);
                let (_, fire_555_hi) = self.fire_timer.step(true, v_178, dt_sub);
                if v_fire_charge > self.fire_cap {
                    self.fire_cap = v_fire_charge;
                }
                if fire_555_hi {
                    v_182_sum += self.fire_cap;
                    self.fire_cap *= fire_decay;
                }
            }
            let v_182 = v_182_sum * 0.25;
            self.c26_cap += (v_182 - self.c26_cap) * alpha_c26;
            let v_fire_ac = v_182 - self.c26_cap;

            let mut i_pre = qa * g_r51 + qc * g_r50 + self.bck_cap * g_r34;
            if vol1 {
                i_pre += qc * g_r49;
            }
            if vol2 {
                i_pre += qd * g_r52;
            }
            let v_pre = i_pre / g_pre_sum;

            let v_mix = (v_pre * g_r34 + v_hit_out * g_r40 + v_fire_ac * g_r43) / g_mix_sum;
            self.c46_cap += (v_mix - self.c46_cap) * alpha_c46;
            let v_ac = v_mix - self.c46_cap;

            let sample = (v_ac * 18_000.0).clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16;
            *slot = sample;
        }
    }
}

impl Default for GalaxianDiscreteAudio {
    fn default() -> Self {
        Self::new()
    }
}

impl Stateful for GalaxianDiscreteAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.lfo_bits.state(io);
        self.fs_bits.state(io);
        self.vol_bits.state(io);
        self.pitch.state(io);
        self.hit_enable.state(io);
        self.fire_enable.state(io);
        self.lfsr.state(io);
        self.lfsr_out.state(io);
        state_f64(&mut self.lfsr_phase, io);
        state_f64(&mut self.v2_phase, io);
        self.noise_latched.state(io);
        state_f64(&mut self.lfo_cap, io);
        for t in &mut self.fs_timers {
            t.state(io);
        }
        state_f64(&mut self.bck_cap, io);
        state_f64(&mut self.pitch_pos, io);
        state_f64(&mut self.hit_cap, io);
        state_f64(&mut self.bp_x1, io);
        state_f64(&mut self.bp_x2, io);
        state_f64(&mut self.bp_y1, io);
        state_f64(&mut self.bp_y2, io);
        state_f64(&mut self.fire_rc_cap, io);
        self.fire_timer.state(io);
        state_f64(&mut self.fire_cap, io);
        state_f64(&mut self.c26_cap, io);
        state_f64(&mut self.c46_cap, io);
    }
}

/// Konami sound board layout variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KonamiSoundKind {
    /// Standard Konami 2x AY-3-8910 (`scobra`, `turtles`, `amidar`, `theend`, `scramble`, etc.).
    DualAy,
    /// Konami 1x AY-3-8910 Frogger-style (`froggermc`, `froggers`, `hustler`).
    FroggerSingleAy,
    /// Hustler bootleg 1x AY-3-8910 (`0x8000` RAM, `0x40` addr, `0x80` data).
    HustlerBootlegSingleAy,
    /// Hot Shock 2x AY-3-8910 (`0x40` = ay2 data, `0x80` = ay2 addr).
    HotshockDualAy,
    /// A.D. 2083 2x AY-3-8910 (`0x10/0x20` = ay1 with timer on port A, `0x80/0x40` = ay2 with latch on port A).
    Ad2083DualAy,
    /// Harem 3x AY-3-8910 (`0x04`/`0x08` ay3, `0x10`/`0x20` ay1, `0x40`/`0x80` ay2).
    HaremTripleAy,
    /// Zaccaria Scorpion 3x AY-3-8910 (`konami_sound_map`, port `0x04/0x08/0x10/0x20/0x40/0x80`).
    ScorpionTripleAy,
    /// Checkman 1x AY-3-8910 (`0x2000` RAM, I/O `0x03` latch, `0x04/0x05/0x06` AY).
    CheckmanSingleAy,
    /// Checkman alt / Dingo 1x AY-3-8910 (`0x8000` RAM, MMIO `0xA000..0xA002` AY).
    CheckmajSingleAy,
    /// Monster Zero 2x AY-3-8910 + shift register at `0xD000`.
    MonsterzDualAy,
}

/// Sound bus for Konami Z80 + AY-3-8910 sub-CPU boards.
pub struct KonamiSoundBus {
    /// Sound board variant.
    pub kind: KonamiSoundKind,
    /// Sound CPU ROM bytes.
    pub rom: Vec<u8>,
    /// Sound CPU RAM (`1 KB`).
    pub ram: [u8; 0x0400],
    /// Command latch written by main CPU.
    pub soundlatch: u8,
    /// Previous sound control byte (for falling-edge IRQ detection on bit 3).
    pub prev_control: u8,
    /// Latched `/INT` request pending for sound Z80.
    pub irq_pending: bool,
    /// An NMI edge not yet taken (Checkman's sound command). Not saved: it is taken within the
    /// slice that raises it.
    pub nmi_pending: bool,
    /// Up to 3 AY-3-8910 PSGs.
    pub ay: [Ym2149; 3],
    /// Latched register addresses for the 3 AY-3-8910 PSGs.
    pub ay_addr: [u8; 3],
    /// Active AY count (`1`, `2`, or `3`).
    pub ay_count: usize,
    /// Total sound CPU cycles elapsed (for hardware cascade timer).
    pub sound_cycles: u64,
    /// Monster Zero shift register (read by main CPU at `0xD800`).
    pub monsterz_shift: u32,
    /// Monster Zero shift register 2 (written by `audio2` at `0x4000`, read here at `0xD000`).
    pub monsterz_shift2: u32,
    /// Previous AY0 Port B value (falling edge on bit 0 triggers main CPU INT on `monsterz`).
    pub monsterz_audio_portb: u8,
    /// Pending main CPU INT pulse from AY0 Port B on `monsterz`.
    pub monsterz_main_irq_pulse: bool,
    /// Latch from AY1 Port A to `audio2` PPI2 Port A (`sfx` / `monsterz`).
    pub soundlatch2: u8,
    /// Previous AY1 Port B value (falling edge on bit 0 triggers `audio2` INT).
    pub sample_control: u8,
    /// Pending `audio2` INT pulse from AY1 Port B.
    pub audio2_irq_pulse: bool,
    /// 8-bit DAC written on port bit 2 (`monsterz_ay8910_w`).
    pub dac2: u8,
    /// Whether `dac2` has been written since reset.
    pub dac2_active: bool,
    /// Simple 1-pole DC blocker state for crisp AC-coupled AY output.
    pub dc_prev_in: f64,
    amp: KonamiAmp,
    /// Previous DC blocker output.
    pub dc_prev_out: f64,
}

impl KonamiSoundBus {
    /// Creates a new Konami sound bus.
    #[must_use]
    pub fn new(kind: KonamiSoundKind, rom: Vec<u8>) -> Self {
        let ay_count = match kind {
            KonamiSoundKind::FroggerSingleAy
            | KonamiSoundKind::HustlerBootlegSingleAy
            | KonamiSoundKind::CheckmanSingleAy
            | KonamiSoundKind::CheckmajSingleAy => 1,
            KonamiSoundKind::HaremTripleAy | KonamiSoundKind::ScorpionTripleAy => 3,
            KonamiSoundKind::DualAy
            | KonamiSoundKind::HotshockDualAy
            | KonamiSoundKind::Ad2083DualAy
            | KonamiSoundKind::MonsterzDualAy => 2,
        };
        Self {
            kind,
            rom,
            ram: [0; 0x0400],
            soundlatch: 0,
            prev_control: 0,
            irq_pending: false,
            nmi_pending: false,
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            ay_count,
            sound_cycles: 0,
            monsterz_shift: 0,
            monsterz_shift2: 0,
            monsterz_audio_portb: 0xFF,
            monsterz_main_irq_pulse: false,
            soundlatch2: 0,
            sample_control: 0xFF,
            audio2_irq_pulse: false,
            dac2: 0x80,
            dac2_active: false,
            dc_prev_in: 0.0,
            amp: KonamiAmp::new(KONAMI_AY_NATIVE_RATE_HZ),
            dc_prev_out: 0.0,
        }
    }

    /// Resets sound RAM, latches, and all AY-3-8910 PSGs.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.soundlatch = 0;
        self.prev_control = 0;
        self.irq_pending = false;
        for chip in &mut self.ay {
            *chip = Ym2149::ay38910();
        }
        self.ay_addr = [0; 3];
        self.sound_cycles = 0;
        self.monsterz_shift = 0;
        self.monsterz_shift2 = 0;
        self.monsterz_audio_portb = 0xFF;
        self.monsterz_main_irq_pulse = false;
        self.soundlatch2 = 0;
        self.sample_control = 0xFF;
        self.audio2_irq_pulse = false;
        self.dac2 = 0x80;
        self.dac2_active = false;
        self.dc_prev_in = 0.0;
        self.amp.reset();
        self.dc_prev_out = 0.0;
    }

    /// Handles Konami sound control writes (bit 3 falling edge triggers sound Z80 `/INT`).
    pub fn write_control(&mut self, data: u8) {
        if (self.prev_control & 0x08) != 0 && (data & 0x08) == 0 {
            self.irq_pending = true;
        }
        self.prev_control = data;
    }

    /// Direct rising-edge IRQ trigger used by Hot Shock / AD 2083 / Checkman / Explorer.
    pub fn trigger_irq(&mut self) {
        self.irq_pending = true;
    }

    fn read_ay_data(&mut self, chip_idx: usize, at: u64) -> u8 {
        let reg = self.ay_addr[chip_idx] & 0x0F;
        match (self.kind, chip_idx, reg) {
            (
                KonamiSoundKind::DualAy
                | KonamiSoundKind::HotshockDualAy
                | KonamiSoundKind::ScorpionTripleAy
                | KonamiSoundKind::MonsterzDualAy,
                0,
                14,
            )
            | (KonamiSoundKind::FroggerSingleAy | KonamiSoundKind::HustlerBootlegSingleAy, 0, 14)
            | (KonamiSoundKind::HaremTripleAy, 1, 14) => self.soundlatch,
            (KonamiSoundKind::Ad2083DualAy, 1, 14) => konami_sound_timer(at),
            (KonamiSoundKind::Ad2083DualAy, 0, 14) => {
                self.irq_pending = false;
                self.soundlatch
            }
            (
                KonamiSoundKind::DualAy
                | KonamiSoundKind::HotshockDualAy
                | KonamiSoundKind::ScorpionTripleAy
                | KonamiSoundKind::MonsterzDualAy,
                0,
                15,
            ) => konami_sound_timer(at),
            (KonamiSoundKind::FroggerSingleAy | KonamiSoundKind::HustlerBootlegSingleAy, 0, 15) => {
                frogger_sound_timer(at)
            }
            (KonamiSoundKind::HaremTripleAy, 0, 15) => konami_sound_timer(at),
            _ => self.ay[chip_idx].read(reg),
        }
    }

    #[inline]
    fn ay_addr_w(&mut self, idx: usize, val: u8) {
        self.ay_addr[idx] = val & 0x0F;
    }

    #[inline]
    fn ay_data_w(&mut self, idx: usize, val: u8) {
        let reg = self.ay_addr[idx] & 0x0F;
        self.ay[idx].write(reg, val);
        if idx == 1 && reg == 14 {
            self.soundlatch2 = val;
        } else if idx == 1 && reg == 15 {
            if (self.sample_control & 1) != 0 && (val & 1) == 0 {
                self.audio2_irq_pulse = true;
            }
            self.sample_control = val;
        } else if self.kind == KonamiSoundKind::MonsterzDualAy && idx == 0 && reg == 15 {
            if (self.monsterz_audio_portb & 1) != 0 && (val & 1) == 0 {
                self.monsterz_main_irq_pulse = true;
            }
            self.monsterz_audio_portb = val;
        }
    }
}

impl Bus for KonamiSoundBus {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.kind {
            KonamiSoundKind::FroggerSingleAy => {
                let a = address & 0x7FFF;
                match a {
                    0x0000..=0x1FFF => self.rom.get(usize::from(a)).copied().unwrap_or(0xFF),
                    0x4000..=0x5FFF => self.ram[usize::from(a & 0x03FF)],
                    _ => 0xFF,
                }
            }
            KonamiSoundKind::CheckmanSingleAy => match address {
                0x0000..=0x0FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x2000..=0x23FF => self.ram[usize::from(address & 0x03FF)],
                _ => 0xFF,
            },
            KonamiSoundKind::CheckmajSingleAy => match address {
                0x0000..=0x0FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x8000..=0x83FF => self.ram[usize::from(address & 0x03FF)],
                0xA002 => self.read_ay_data(0, at),
                _ => 0xFF,
            },
            KonamiSoundKind::MonsterzDualAy => match address {
                0x0000..=0x4FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x8000..=0x8FFF => self.ram[usize::from(address & 0x03FF)],
                0xD000 => {
                    let s = self.monsterz_shift2 ^ 0x188;
                    let bit = |k: u32| ((s >> k) & 1) as u8;
                    (bit(14) << 7)
                        | (bit(5) << 6)
                        | (bit(8) << 5)
                        | (bit(3) << 4)
                        | (bit(7) << 3)
                        | (bit(4) << 2)
                        | (bit(2) << 1)
                        | bit(1)
                }
                _ => 0xFF,
            },
            _ => match address {
                0x0000..=0x2FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                a if (a & 0x9000) == 0x8000 => self.ram[usize::from(a & 0x03FF)],
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.kind {
            KonamiSoundKind::FroggerSingleAy => {
                let a = address & 0x7FFF;
                if (0x4000..=0x5FFF).contains(&a) {
                    self.ram[usize::from(a & 0x03FF)] = value;
                } else if a >= 0x6000 {
                    self.amp.write(a);
                }
            }
            KonamiSoundKind::CheckmanSingleAy => {
                if (0x2000..=0x23FF).contains(&address) {
                    self.ram[usize::from(address & 0x03FF)] = value;
                }
            }
            KonamiSoundKind::CheckmajSingleAy => match address {
                0x8000..=0x83FF => self.ram[usize::from(address & 0x03FF)] = value,
                0xA000 => self.ay_addr_w(0, value),
                0xA001 => self.ay_data_w(0, value),
                _ => {}
            },
            KonamiSoundKind::MonsterzDualAy => {
                if (0x8000..=0x8FFF).contains(&address) {
                    self.ram[usize::from(address & 0x03FF)] = value;
                } else if address == 0xD000 {
                    self.monsterz_shift = (self.monsterz_shift << 8) | u32::from(value);
                }
            }
            _ => {
                if (address & 0x9000) == 0x8000 {
                    self.ram[usize::from(address & 0x03FF)] = value;
                } else if address & 0x9000 == 0x9000 {
                    self.amp.write(address);
                }
            }
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.kind {
            KonamiSoundKind::DualAy | KonamiSoundKind::MonsterzDualAy => {
                let mut res = 0xFF;
                if (p & 0x20) != 0 {
                    res &= self.read_ay_data(1, at);
                }
                if (p & 0x80) != 0 {
                    res &= self.read_ay_data(0, at);
                }
                res
            }
            KonamiSoundKind::HotshockDualAy | KonamiSoundKind::Ad2083DualAy => {
                let mut res = 0xFF;
                if (p & 0x20) != 0 {
                    res &= self.read_ay_data(1, at);
                }
                if (p & 0x40) != 0 {
                    res &= self.read_ay_data(0, at);
                }
                res
            }
            KonamiSoundKind::HaremTripleAy => match p {
                0x08 => self.read_ay_data(2, at),
                0x20 => self.read_ay_data(0, at),
                0x80 => self.read_ay_data(1, at),
                _ => 0xFF,
            },
            KonamiSoundKind::ScorpionTripleAy => {
                let mut res = 0xFF;
                if (p & 0x08) != 0 {
                    res &= self.read_ay_data(2, at);
                }
                if (p & 0x20) != 0 {
                    res &= self.read_ay_data(1, at);
                }
                if (p & 0x80) != 0 {
                    res &= self.read_ay_data(0, at);
                }
                res
            }
            KonamiSoundKind::FroggerSingleAy => {
                if (p & 0x40) != 0 {
                    self.read_ay_data(0, at)
                } else {
                    0xFF
                }
            }
            KonamiSoundKind::HustlerBootlegSingleAy => {
                if (p & 0x80) != 0 {
                    self.read_ay_data(0, at)
                } else {
                    0xFF
                }
            }
            KonamiSoundKind::CheckmanSingleAy => match p {
                0x03 => self.soundlatch,
                0x06 => self.read_ay_data(0, at),
                _ => 0xFF,
            },
            KonamiSoundKind::CheckmajSingleAy => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.kind {
            KonamiSoundKind::DualAy | KonamiSoundKind::MonsterzDualAy => {
                if self.kind == KonamiSoundKind::MonsterzDualAy && (p & 0x04) != 0 {
                    self.dac2 = value;
                    self.dac2_active = true;
                }
                if (p & 0x10) != 0 {
                    self.ay_addr_w(1, value);
                } else if (p & 0x20) != 0 {
                    self.ay_data_w(1, value);
                }
                if (p & 0x40) != 0 {
                    self.ay_addr_w(0, value);
                } else if (p & 0x80) != 0 {
                    self.ay_data_w(0, value);
                }
            }
            KonamiSoundKind::HotshockDualAy | KonamiSoundKind::Ad2083DualAy => {
                if (p & 0x10) != 0 {
                    self.ay_addr_w(1, value);
                }
                if (p & 0x20) != 0 {
                    self.ay_data_w(1, value);
                }
                if (p & 0x40) != 0 {
                    self.ay_data_w(0, value);
                }
                if (p & 0x80) != 0 {
                    self.ay_addr_w(0, value);
                }
            }
            KonamiSoundKind::HaremTripleAy => match p {
                0x04 => self.ay_addr_w(2, value),
                0x08 => self.ay_data_w(2, value),
                0x10 => self.ay_addr_w(0, value),
                0x20 => self.ay_data_w(0, value),
                0x40 => self.ay_addr_w(1, value),
                0x80 => self.ay_data_w(1, value),
                _ => {}
            },
            KonamiSoundKind::ScorpionTripleAy => {
                if (p & 0x04) != 0 {
                    self.ay_addr_w(2, value);
                } else if (p & 0x08) != 0 {
                    self.ay_data_w(2, value);
                }
                if (p & 0x10) != 0 {
                    self.ay_addr_w(1, value);
                } else if (p & 0x20) != 0 {
                    self.ay_data_w(1, value);
                }
                if (p & 0x40) != 0 {
                    self.ay_addr_w(0, value);
                } else if (p & 0x80) != 0 {
                    self.ay_data_w(0, value);
                }
            }
            KonamiSoundKind::FroggerSingleAy => {
                if (p & 0x80) != 0 {
                    self.ay_addr_w(0, value);
                } else if (p & 0x40) != 0 {
                    self.ay_data_w(0, value);
                }
            }
            KonamiSoundKind::HustlerBootlegSingleAy => {
                if (p & 0x40) != 0 {
                    self.ay_addr_w(0, value);
                } else if (p & 0x80) != 0 {
                    self.ay_data_w(0, value);
                }
            }
            KonamiSoundKind::CheckmanSingleAy => match p {
                0x04 => self.ay_addr_w(0, value),
                0x05 => self.ay_data_w(0, value),
                _ => {}
            },
            KonamiSoundKind::CheckmajSingleAy => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.kind != KonamiSoundKind::Ad2083DualAy {
            self.irq_pending = false;
        }
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        std::mem::take(&mut self.nmi_pending)
    }
}

/// Complete Konami Z80 + AY-3-8910 sound sub-board.
pub struct KonamiSoundBoard {
    /// Sound Z80 CPU.
    pub cpu: Cpu,
    /// Sound bus (ROM, RAM, latches, AY-3-8910s).
    pub bus: KonamiSoundBus,
    /// Gain of the sum of the AY outputs in native samples, or none with the filters and the
    /// amplifier of Konami's boards.
    sum_gain: Option<f64>,
}

impl KonamiSoundBoard {
    /// Creates a new Konami sound board.
    #[must_use]
    pub fn new(kind: KonamiSoundKind, rom: Vec<u8>) -> Self {
        let bus = KonamiSoundBus::new(kind, rom);
        Self { cpu: crate::z80::power_on(), bus, sum_gain: None }
    }

    /// Sets the AY-3-8910s' speaker route of a board that has neither filters nor amplifier in MAME.
    pub fn set_ay_route(&mut self, route: f64) {
        self.sum_gain = Some(route * SSG);
    }

    /// Resets sound CPU and bus.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.bus.reset();
    }

    /// Runs the sound CPU for `cycles` and appends `ay_ticks` native mixed AY samples to `out`.
    pub fn step_slice(&mut self, cycles: u64, ay_ticks: usize, out: &mut Vec<i16>) {
        let target = self.cpu.cycles().saturating_add(cycles);
        self.cpu.run(&mut self.bus, target);
        self.bus.sound_cycles = self.cpu.cycles();

        let dac2_val =
            if self.bus.dac2_active { (f64::from(self.bus.dac2) - 128.0) * 256.0 } else { 0.0 };
        for _ in 0..ay_ticks {
            let chips = &mut self.bus.ay[..self.bus.ay_count];
            chips.iter_mut().for_each(|ay| ay.clock_many(8));
            let sound = if let Some(gain) = self.sum_gain {
                chips.iter().map(|ay| f64::from(ay.output())).sum::<f64>() * gain
            } else {
                let levels = chips.iter().take(2);
                f64::from(
                    self.bus.amp.mix(levels.flat_map(|ay| (0..3).map(|ch| ay.channel_output(ch)))),
                )
            };
            let x = sound + dac2_val;
            let y = x - self.bus.dc_prev_in + 0.9992 * self.bus.dc_prev_out;
            self.bus.dc_prev_in = x;
            self.bus.dc_prev_out = y;
            out.push(half(y as i32));
        }
    }
}

impl Stateful for KonamiSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.bus.ram.state(io);
        self.bus.soundlatch.state(io);
        self.bus.prev_control.state(io);
        self.bus.irq_pending.state(io);
        for chip in &mut self.bus.ay {
            chip.state(io);
        }
        self.bus.ay_addr.state(io);
        self.bus.sound_cycles.state(io);
        self.bus.monsterz_shift.state(io);
        self.bus.monsterz_shift2.state(io);
        self.bus.monsterz_audio_portb.state(io);
        self.bus.monsterz_main_irq_pulse.state(io);
        self.bus.soundlatch2.state(io);
        self.bus.sample_control.state(io);
        self.bus.audio2_irq_pulse.state(io);
        self.bus.dac2.state(io);
        self.bus.dac2_active.state(io);
        state_f64(&mut self.bus.dc_prev_in, io);
        state_f64(&mut self.bus.dc_prev_out, io);
        self.bus.amp.state(io);
    }
}

/// 3rd Z80 sample/protection CPU bus for Nihon `sfx` and `monsterz` (`galaxian.cpp`).
pub struct SfxSampleBus {
    rom: Vec<u8>,
    ram: [u8; 0x0400],
    is_monsterz: bool,
    /// Latch written by `audiocpu` AY1 Port A, read on PPI2 Port A.
    pub soundlatch2: u8,
    ppi_pc: u8,
    ppi_ctrl: u8,
    /// Pending `/INT` for `audio2`.
    pub irq_pending: bool,
    /// Monster Zero shift register 2 written at `0x4000`, read by `audiocpu` at `0xD000`.
    pub monsterz_shift2: u32,
    /// Pending `/INT` pulse back to `audiocpu` from PPI2 Port C bit 0 falling edge (`monsterz`).
    pub audiocpu_irq_pulse: bool,
    /// 8-bit sample DAC (`offset & 0x10`).
    pub dac: u8,
    /// Whether the DAC has been written since reset.
    pub dac_active: bool,
}

impl Bus for SfxSampleBus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let rom_end = if self.is_monsterz { 0x3FFF } else { 0x5FFF };
        if address <= rom_end {
            self.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
        } else if (address & 0x9000) == 0x8000 {
            self.ram[usize::from(address & 0x03FF)]
        } else {
            0xFF
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.is_monsterz && address == 0x4000 {
            self.monsterz_shift2 = (self.monsterz_shift2 << 8) | u32::from(value);
        } else if (address & 0x9000) == 0x8000 {
            self.ram[usize::from(address & 0x03FF)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0x04) != 0 {
            match port & 3 {
                0 => self.soundlatch2,
                2 => self.ppi_pc,
                _ => 0xFF,
            }
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if (port & 0x04) != 0 {
            let old_pc = self.ppi_pc;
            let mut pc_updated = false;
            match port & 3 {
                2 => {
                    self.ppi_pc = value;
                    pc_updated = true;
                }
                3 => {
                    if (value & 0x80) != 0 {
                        self.ppi_ctrl = value;
                    } else {
                        let bit = (value >> 1) & 7;
                        if (value & 1) != 0 {
                            self.ppi_pc |= 1 << bit;
                        } else {
                            self.ppi_pc &= !(1 << bit);
                        }
                        pc_updated = true;
                    }
                }
                _ => {}
            }
            if pc_updated && self.is_monsterz && (old_pc & 1) != 0 && (self.ppi_pc & 1) == 0 {
                self.audiocpu_irq_pulse = true;
            }
        }
        if (port & 0x10) != 0 {
            self.dac = value;
            self.dac_active = true;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }
}

/// 3rd Z80 sample/protection board for Nihon `sfx` and `monsterz`.
pub struct SfxSampleBoard {
    /// Sample Z80 CPU (`KONAMI_SOUND_CLOCK / 8`).
    pub cpu: Cpu,
    /// Sample bus.
    pub bus: SfxSampleBus,
    dc_in: f64,
    dc_out: f64,
}

impl SfxSampleBoard {
    /// Creates a new `sfx` / `monsterz` sample board.
    #[must_use]
    pub fn new(rom: Vec<u8>, is_monsterz: bool) -> Self {
        Self {
            cpu: crate::z80::power_on(),
            bus: SfxSampleBus {
                rom,
                ram: [0; 0x0400],
                is_monsterz,
                soundlatch2: 0,
                ppi_pc: 0xFF,
                ppi_ctrl: 0,
                irq_pending: false,
                monsterz_shift2: 0,
                audiocpu_irq_pulse: false,
                dac: 0x80,
                dac_active: false,
            },
            dc_in: 0.0,
            dc_out: 0.0,
        }
    }

    /// Resets the sample CPU and bus.
    pub fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.bus.ram.fill(0);
        self.bus.soundlatch2 = 0;
        self.bus.ppi_pc = 0xFF;
        self.bus.ppi_ctrl = 0;
        self.bus.irq_pending = false;
        self.bus.monsterz_shift2 = 0;
        self.bus.audiocpu_irq_pulse = false;
        self.bus.dac = 0x80;
        self.bus.dac_active = false;
        self.dc_in = 0.0;
        self.dc_out = 0.0;
    }

    /// Runs `cycles` and adds `out.len()` DC-blocked 8-bit DAC samples into `out`.
    pub fn step_slice(&mut self, cycles: u64, out: &mut [i16]) {
        let start = self.cpu.cycles();
        let n = out.len() as u64;
        for (i, s) in out.iter_mut().enumerate() {
            let target = start + cycles * (i as u64 + 1) / n.max(1);
            self.cpu.run(&mut self.bus, target);
            if self.bus.dac_active {
                // At half size, as the board's other samples.
                let x = (f64::from(self.bus.dac) - 128.0) * 128.0;
                let y = x - self.dc_in + 0.9992 * self.dc_out;
                self.dc_in = x;
                self.dc_out = y;
                *s = (i32::from(*s) + (y as i32)).clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                    as i16;
            }
        }
        if n == 0 {
            self.cpu.run(&mut self.bus, start + cycles);
        }
    }
}

impl Stateful for SfxSampleBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.bus.ram.state(io);
        self.bus.soundlatch2.state(io);
        self.bus.ppi_pc.state(io);
        self.bus.ppi_ctrl.state(io);
        self.bus.irq_pending.state(io);
        self.bus.monsterz_shift2.state(io);
        self.bus.audiocpu_irq_pulse.state(io);
        self.bus.dac.state(io);
        self.bus.dac_active.state(io);
        state_f64(&mut self.dc_in, io);
        state_f64(&mut self.dc_out, io);
    }
}

/// King & Balloon's speech CPU clock (`galaxian.cpp` kingball: `5000000/2`).
pub const KINGBALL_SPEECH_CLOCK_HZ: u64 = 2_500_000;
/// Speech CPU cycles per Galaxian video frame (`2,500,000 / 60.606061 = 41,250`).
pub const KINGBALL_SPEECH_CYCLES_PER_FRAME: u64 = 41_250;

/// King & Balloon's speech bus: 8 KiB of ROM, the command latch on every port, and a 4-bit
/// DAC written through the same ports (`galaxian.cpp` kingball_sound_map,
/// kingball_sound_portmap, dac_w). Its RAM sits under the ROM and cannot be read back.
pub struct KingballSpeechBus {
    rom: Vec<u8>,
    /// Command latch, written by the main CPU.
    pub latch: u8,
    dac: u8,
}

impl Bus for KingballSpeechBus {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address & 0x3FFF);
        if a < 0x2000 { self.rom.get(a).copied().unwrap_or(0xFF) } else { 0xFF }
    }

    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        self.latch
    }

    fn output(&mut self, _port: u16, value: u8, _at: u64) -> u32 {
        self.dac = value >> 4;
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

/// King & Balloon's speech board: a Z80 that plays samples through a 4-bit DAC.
pub struct KingballSpeech {
    cpu: Cpu,
    /// The board's bus.
    pub bus: KingballSpeechBus,
}

impl KingballSpeech {
    /// A speech board running `rom`.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        Self { cpu: crate::z80::power_on(), bus: KingballSpeechBus { rom, latch: 0, dac: 0 } }
    }

    /// Resets the CPU; the latch and the DAC keep their values.
    pub fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
    }

    /// Runs `cycles` and adds `samples` evenly spaced DAC levels into `out`.
    pub fn step_slice(&mut self, cycles: u64, out: &mut [i16]) {
        let start = self.cpu.cycles();
        let n = out.len() as u64;
        for (i, s) in out.iter_mut().enumerate() {
            let target = start + cycles * (i as u64 + 1) / n.max(1);
            self.cpu.run(&mut self.bus, target);
            let level = (2 * i32::from(self.bus.dac) - 15) * 580;
            *s = (i32::from(*s) + level).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        }
        if n == 0 {
            self.cpu.run(&mut self.bus, start + cycles);
        }
    }
}

impl Stateful for KingballSpeech {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.bus.latch.state(io);
        self.bus.dac.state(io);
    }
}

#[cfg(test)]
mod konami_level_tests {
    use super::{KonamiSoundBoard, KonamiSoundKind};

    #[test]
    fn a_channel_at_route_0_16_swings_by_0_16_of_an_ay_3_8910s_full_level() {
        let mut board = KonamiSoundBoard::new(KonamiSoundKind::HaremTripleAy, vec![0; 0x1000]);
        board.set_ay_route(0.16);
        for (reg, value) in [(7, 0x3E), (0, 0xFF), (1, 0x0F), (8, 15)] {
            board.bus.ay[0].write(reg, value);
        }
        let mut out = Vec::new();
        board.step_slice(0, 40_000, &mut out);
        let swing = i32::from(*out.iter().max().unwrap()) - i32::from(*out.iter().min().unwrap());
        // Half size, and the coupling adds to it.
        assert!((1_200..2_700).contains(&swing), "{swing}");
    }
}
