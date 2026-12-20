//! Space Invaders (`mw8080bw`) arcade board driver.
//!
//! Hardware architecture:
//! - CPU: Intel 8080A at `1.9968 MHz` (`19.968 MHz / 10`), `~59.541985 Hz` frame rate
//!   (`262` scanlines x `128` cycles/line = `33,536` cycles/frame).
//! - Interrupts: Mid-screen `RST 1` (`0x0008`) at scanline 96 and vertical blank `RST 2`
//!   (`0x0010`) at scanline 224.
//! - Hardware assistant: Fujitsu MB14241 16-bit barrel shifter on I/O ports 2, 3, and 4.
//! - Video: `256 x 224` 1-bit-per-pixel raster framebuffer at `0x2400..=0x3FFF`
//!   (`Orientation::Rotate270`) rendered with the classic Taito/Midway red and green
//!   cellophane color overlay bands.
//! - Audio: Synthesized analog discrete sound channels driven by output ports 3 and 5
//!   (UFO warble, missile shot, player explosion, invader hit, 4-note fleet march, UFO hit,
//!   and extra-life tone).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_i8080::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Space Invaders (`mw8080bw`).
pub const DRIVER_ID: &str = "mw8080bw";

/// CPU T-states per scanline (`1.9968 MHz / (262 * 59.541985 Hz) = 128`).
const CYCLES_PER_LINE: u64 = 128;
/// Mid-screen interrupt (`RST 1`) scanline.
const MID_IRQ_LINE: u64 = 96;
/// Vertical blank interrupt (`RST 2`) scanline.
const VBLANK_IRQ_LINE: u64 = 224;
/// Total scanlines per frame.
const TOTAL_LINES: u64 = 262;
/// Total CPU T-states per frame (`33,536`).
const CYCLES_PER_FRAME: u64 = TOTAL_LINES * CYCLES_PER_LINE;
/// Exact Intel 8080A CPU clock in Hz (`19.968 MHz / 10`).
const CPU_CLOCK_HZ: u64 = 1_996_800;
/// Audio sample rate as `f64` for discrete circuit equations.
const AUDIO_SR: f64 = DEFAULT_SAMPLE_RATE as f64;
/// Sample period `dt = 1 / 44_100` in seconds.
const AUDIO_DT: f64 = 1.0 / AUDIO_SR;
/// Norton LM3900 input Vbe drop used by MAME discrete models.
const OP_AMP_NORTON_VBE: f64 = 0.5;
/// Standard TTL logic-high output voltage (V).
const DEFAULT_TTL_V_LOGIC_1: f64 = 3.4;

#[inline]
fn rc_charge_exp(rc: f64) -> f64 {
    1.0 - (-AUDIO_DT / rc).exp()
}

#[inline]
fn rc_charge_exp_dt(rc: f64, dt: f64) -> f64 {
    1.0 - (-dt / rc).exp()
}

/// Fujitsu MB14241 16-bit hardware barrel shifter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mb14241 {
    /// 15-bit internal shift register (`shift_data`).
    pub shift_data: u16,
    /// Inverted 3-bit shift count (`!val & 7`).
    pub shift_count: u8,
}

impl Mb14241 {
    /// Resets the shifter registers to zero.
    pub fn reset(&mut self) {
        self.shift_data = 0;
        self.shift_count = 0;
    }

    /// Writes the shift count port (`OUT 2`).
    #[inline]
    pub fn write_count(&mut self, data: u8) {
        self.shift_count = !data & 0x07;
    }

    /// Shifts a new byte into the high side of the register (`OUT 4`).
    #[inline]
    pub fn write_data(&mut self, data: u8) {
        self.shift_data = (self.shift_data >> 8) | (u16::from(data) << 7);
    }

    /// Reads the shifted 8-bit result (`IN 3`).
    #[inline]
    #[must_use]
    pub fn read_result(&self) -> u8 {
        ((self.shift_data >> self.shift_count) & 0xFF) as u8
    }
}

impl Stateful for Mb14241 {
    fn state(&mut self, io: &mut StateIo) {
        self.shift_data.state(io);
        self.shift_count.state(io);
    }
}

/// TI SN76477 complex sound generator configured for the Space Invaders saucer
/// loop (ported from audited BSD-3-Clause MAME `mame0289` `sn76477.cpp` and
/// `mw8080bw_a.cpp`: SLF `1uF`/`120k`, VCO `0.1uF`/`8.2k`, SLF-controlled VCO
/// mixer mode 0, `Ra=56k`, `Rf=10k`, pitch `5.0V`).
#[derive(Clone, Debug)]
struct Sn76477Saucer {
    /// Active-LOW pin 9 enable (`true` = inhibited/silent, `false` = enabled).
    inhibit: bool,
    slf_cap_v: f64,
    slf_out_ff: bool,
    vco_cap_v: f64,
    vco_out_ff: bool,
}

impl Sn76477Saucer {
    const SLF_CAP_MIN: f64 = 0.33;
    const SLF_CAP_MAX: f64 = 2.37;
    const SLF_CAP_RANGE: f64 = Self::SLF_CAP_MAX - Self::SLF_CAP_MIN;
    const VCO_TO_SLF_DIFF: f64 = 0.35;
    const VCO_CAP_MIN: f64 = Self::SLF_CAP_MIN;
    const VCO_CAP_MAX: f64 = Self::SLF_CAP_MAX + Self::VCO_TO_SLF_DIFF;
    const VCO_CAP_RANGE: f64 = Self::VCO_CAP_MAX - Self::VCO_CAP_MIN;
    const OUT_CENTER_V: f64 = 2.57;
    const OUT_HIGH_CLIP_V: f64 = 3.51;
    const OUT_LOW_CLIP_V: f64 = 0.715;
    // Measured SN76477 charge/discharge rates for SLF (120k, 1uF) and VCO (8.2k, 0.1uF).
    const SLF_CHARGE_STEP: f64 =
        (Self::SLF_CAP_RANGE / (0.5885 * 120_000.0 * 1.0e-6 + 0.001300)) / AUDIO_SR;
    const SLF_DISCHARGE_STEP: f64 =
        (Self::SLF_CAP_RANGE / (0.5413 * 120_000.0 * 1.0e-6 + 0.001343)) / AUDIO_SR;
    const VCO_STEP: f64 = (0.64 * 2.0 * Self::VCO_CAP_RANGE / (8_200.0 * 0.1e-6)) / AUDIO_SR;
    // Ra = 56k, Rf = 10k, full envelope (AD_CAP = 0 -> instant 4.44V: pos=1.00, neg=-0.85).
    const CENTER_TO_PEAK_V: f64 = 3.818 * (10_000.0 / 56_000.0) + 0.03;

    fn new() -> Self {
        Self {
            inhibit: true,
            slf_cap_v: Self::SLF_CAP_MIN,
            slf_out_ff: false,
            vco_cap_v: Self::VCO_CAP_MIN,
            vco_out_ff: false,
        }
    }

    fn set_inhibit(&mut self, inhibit: bool) {
        self.inhibit = inhibit;
    }

    /// Steps one 44.1 kHz sample and returns the normalized `[-1.0, 1.0]` output.
    fn step(&mut self) -> f64 {
        // 1. Update SLF triangle wave (~7.23 Hz).
        if !self.slf_out_ff {
            self.slf_cap_v = (self.slf_cap_v + Self::SLF_CHARGE_STEP).min(Self::SLF_CAP_MAX);
        } else {
            self.slf_cap_v = (self.slf_cap_v - Self::SLF_DISCHARGE_STEP).max(Self::SLF_CAP_MIN);
        }
        if self.slf_cap_v >= Self::SLF_CAP_MAX {
            self.slf_out_ff = true;
        } else if self.slf_cap_v <= Self::SLF_CAP_MIN {
            self.slf_out_ff = false;
        }

        // 2. Update SLF-modulated VCO (~780 Hz to ~5.33 kHz, 50% duty cycle at 5V pitch).
        let vco_max = self.slf_cap_v + Self::VCO_TO_SLF_DIFF;
        if !self.vco_out_ff {
            self.vco_cap_v = (self.vco_cap_v + Self::VCO_STEP).min(vco_max);
        } else {
            self.vco_cap_v = (self.vco_cap_v - Self::VCO_STEP).max(Self::VCO_CAP_MIN);
        }
        if self.vco_cap_v >= vco_max {
            self.vco_out_ff = true;
        } else if self.vco_cap_v <= Self::VCO_CAP_MIN {
            self.vco_out_ff = false;
        }

        // 3. Output stage (mixer mode 0 = VCO, active-LOW enable).
        let voltage_out = if !self.inhibit && self.vco_cap_v <= Self::VCO_CAP_MAX {
            if self.vco_out_ff {
                (Self::OUT_CENTER_V + Self::CENTER_TO_PEAK_V).min(Self::OUT_HIGH_CLIP_V)
            } else {
                (Self::OUT_CENTER_V - Self::CENTER_TO_PEAK_V * 0.85).max(Self::OUT_LOW_CLIP_V)
            }
        } else {
            Self::OUT_CENTER_V
        };

        ((voltage_out - Self::OUT_LOW_CLIP_V) / (Self::OUT_CENTER_V - Self::OUT_LOW_CLIP_V)) - 1.0
    }
}

impl Stateful for Sn76477Saucer {
    fn state(&mut self, io: &mut StateIo) {
        self.inhibit.state(io);
        self.slf_cap_v.state(io);
        self.slf_out_ff.state(io);
        self.vco_cap_v.state(io);
        self.vco_out_ff.state(io);
    }
}

/// Midway 17-bit LFSR noise generator (`IC N5`, clocked at breadboarded `7515 Hz`,
/// XOR taps at bits 4 and 16, output taken from bit 12, 0..12V swing).
#[derive(Clone, Debug)]
struct MidwayLfsr17 {
    reg: u32,
    t_left: f64,
    out: f64,
}

impl MidwayLfsr17 {
    const CLOCK_HZ: f64 = 7515.0;

    fn new() -> Self {
        let mut reg = 0x1_FFFFu32;
        let fb = ((reg >> 4) ^ (reg >> 16)) & 1;
        reg |= fb << 17;
        let out = if ((reg >> 12) & 1) != 0 { 12.0 } else { 0.0 };
        Self { reg, t_left: 0.0, out }
    }

    fn step(&mut self) -> f64 {
        let cycles = (self.t_left + AUDIO_DT) * Self::CLOCK_HZ;
        let inc = cycles as u32;
        self.t_left = (cycles - f64::from(inc)) / Self::CLOCK_HZ;
        if inc > 0 {
            for _ in 0..inc {
                let fb_prev = (self.reg >> 17) & 1;
                self.reg = ((self.reg << 1) & 0x1_FFFF) | fb_prev;
                let fb = ((self.reg >> 4) ^ (self.reg >> 16)) & 1;
                self.reg |= fb << 17;
            }
            self.out = if ((self.reg >> 12) & 1) != 0 { 12.0 } else { 0.0 };
        }
        self.out
    }
}

impl Stateful for MidwayLfsr17 {
    fn state(&mut self, io: &mut StateIo) {
        self.reg.state(io);
        self.t_left.state(io);
        self.out.state(io);
    }
}

/// LM3900 Norton op-amp one-shot (`DISC_OP_AMP_1SHT_1 | DISC_OP_AMP_IS_NORTON`).
#[derive(Clone, Debug, Default)]
struct NortonOneShot {
    v_cap1: f64,
    v_cap2: f64,
    v_out: f64,
}

impl NortonOneShot {
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        trig: f64,
        r1: f64,
        r2: f64,
        r3: f64,
        r4: f64,
        r5: f64,
        c1: f64,
        c2: f64,
        v_p: f64,
    ) -> f64 {
        let v_max = v_p - OP_AMP_NORTON_VBE;
        let r34 = (r3 * r4) / (r3 + r4);
        let exp1c = rc_charge_exp(r34 * c1);
        let exp1d = rc_charge_exp(r4 * c1);
        let exp2 = rc_charge_exp(r2 * c2);
        let r34ratio = r3 / (r3 + r4);

        let i_pos = (trig - self.v_cap2) / r2 + self.v_out / r5;
        self.v_cap2 += (trig - self.v_cap2) * exp2;

        let i_neg = ((self.v_cap1 - OP_AMP_NORTON_VBE) / r3).max(0.0) + v_max / r1;
        self.v_out = if i_pos > i_neg { v_max } else { 0.0 };

        let v_diode = self.v_out + 0.6;
        if self.v_cap1 > self.v_out {
            if self.v_cap1 > v_diode {
                self.v_cap1 = v_diode;
            } else {
                self.v_cap1 += (self.v_out - self.v_cap1) * exp1d;
            }
        } else {
            let target = (self.v_out - OP_AMP_NORTON_VBE) * r34ratio + OP_AMP_NORTON_VBE;
            self.v_cap1 += (target - self.v_cap1) * exp1c;
        }
        self.v_out
    }
}

impl Stateful for NortonOneShot {
    fn state(&mut self, io: &mut StateIo) {
        self.v_cap1.state(io);
        self.v_cap2.state(io);
        self.v_out.state(io);
    }
}

/// LM3900 Norton op-amp linear ramp oscillator / VCO (`dss_op_amp_osc`).
#[derive(Clone, Debug)]
struct NortonOsc {
    v_cap: f64,
    flip_flop: bool,
}

impl NortonOsc {
    fn new(init_ff: bool) -> Self {
        Self { v_cap: 0.0, flip_flop: init_ff }
    }

    /// Steps a linear-charging Norton op-amp oscillator (`OSCILLATOR_1`, `VCO_1`, or `VCO_3`).
    #[allow(clippy::too_many_arguments)]
    fn step_linear(
        &mut self,
        charge0: f64,
        charge1: f64,
        c: f64,
        th_low: f64,
        th_high: f64,
        v_out_high: f64,
        ff_xor: bool,
        out_sqw: bool,
    ) -> f64 {
        let mut dt = AUDIO_DT;
        let mut v_cap = self.v_cap;
        let mut flip_flop = self.flip_flop;
        let mut count_toggles = 0u32;

        for _ in 0..64 {
            if dt <= 0.0 {
                break;
            }
            if flip_flop ^ ff_xor {
                // Charging
                if charge1 <= 0.0 {
                    break;
                }
                let mut v_next = v_cap + (charge1 * dt / c);
                dt = 0.0;
                if v_next > th_high {
                    flip_flop = ff_xor;
                    count_toggles += 1;
                    dt = c * (v_next - th_high) / charge1;
                    v_next = th_high;
                }
                v_cap = v_next;
            } else {
                // Discharging
                if charge0 <= 0.0 {
                    break;
                }
                let mut v_next = v_cap - (charge0 * dt / c);
                dt = 0.0;
                if v_next < th_low {
                    flip_flop = !ff_xor;
                    count_toggles += 1;
                    dt = c * (th_low - v_next) / charge0;
                    v_next = th_low;
                }
                v_cap = v_next;
            }
        }

        v_cap = v_cap.clamp(0.0, v_out_high);
        self.v_cap = v_cap;

        let out = if out_sqw {
            if count_toggles >= 2 {
                if self.flip_flop { 0.0 } else { v_out_high }
            } else if flip_flop {
                v_out_high
            } else {
                0.0
            }
        } else {
            v_cap
        };
        self.flip_flop = flip_flop;
        out
    }
}

impl Stateful for NortonOsc {
    fn state(&mut self, io: &mut StateIo) {
        self.v_cap.state(io);
        self.flip_flop.state(io);
    }
}

/// Triggered Norton op-amp VCA (`dst_tvca_op_amp`, single trigger `f2 = TRG0`, `r6 = 0`).
#[derive(Clone, Debug, Default)]
struct NortonTvca {
    v_cap1: f64,
}

impl NortonTvca {
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        trig: bool,
        in0: f64,
        r1: f64,
        r2: f64,
        r4: f64,
        r5: f64,
        r7: f64,
        c1: f64,
        v1: f64,
        v_p: f64,
    ) -> f64 {
        let v_out_max = v_p - OP_AMP_NORTON_VBE;
        let i_fixed = v_out_max / r1;
        let i2 = ((in0 - OP_AMP_NORTON_VBE) / r2).max(0.0);
        let i_neg = i_fixed + i2;

        if trig {
            let v_trig = (v1 - 0.6 - OP_AMP_NORTON_VBE) * (r7 / (r5 + r7)) + OP_AMP_NORTON_VBE;
            let r_par = (r5 * r7) / (r5 + r7);
            self.v_cap1 += (v_trig - self.v_cap1) * rc_charge_exp(r_par * c1);
        } else {
            self.v_cap1 += (OP_AMP_NORTON_VBE - self.v_cap1) * rc_charge_exp(r7 * c1);
        }

        let i_pos = ((self.v_cap1 - OP_AMP_NORTON_VBE) / r7).max(0.0);
        let i_out = (i_pos - i_neg).max(0.0);
        (i_out * r4).min(v_out_max)
    }
}

impl Stateful for NortonTvca {
    fn state(&mut self, io: &mut StateIo) {
        self.v_cap1.state(io);
    }
}

/// NE555 astable oscillator (`dsd_555_astbl`, supporting `OUT_ENERGY` and `OUT_SQW`).
#[derive(Clone, Debug)]
struct Ne555Astable {
    cap_v: f64,
    flip_flop: bool,
}

impl Ne555Astable {
    fn new() -> Self {
        Self { cap_v: 0.0, flip_flop: true }
    }

    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        reset_high: bool,
        r1: f64,
        r2: f64,
        c: f64,
        v_pos: f64,
        v_charge: f64,
        v_out_high: f64,
        out_energy: bool,
    ) -> f64 {
        if !reset_high {
            self.flip_flop = true;
            self.cap_v = 0.0;
            return 0.0;
        }
        let threshold = v_pos * (2.0 / 3.0);
        let trigger = v_pos / 3.0;
        let t_rc_bleed = 10.0e6 * c;
        let t_rc_charge = (r1 + r2) * c;
        let t_rc_discharge = r2 * c;

        let mut dt = AUDIO_DT;
        let mut x_time = 0.0;
        let mut v_cap = self.cap_v;
        let mut flip_flop = self.flip_flop;
        let mut toggles = 0u32;

        for _ in 0..32 {
            if dt <= 0.0 {
                break;
            }
            if flip_flop {
                if r1 <= 0.0 {
                    let exp = rc_charge_exp_dt(t_rc_bleed, dt);
                    v_cap -= v_cap * exp;
                    dt = 0.0;
                } else {
                    let exp = rc_charge_exp_dt(t_rc_charge, dt);
                    let mut v_next = v_cap + (v_charge - v_cap) * exp;
                    dt = 0.0;
                    if v_next >= threshold {
                        let ratio =
                            ((v_next - threshold) / (v_charge - v_cap)).clamp(0.0, 0.999999);
                        dt = t_rc_charge * (1.0 / (1.0 - ratio)).ln();
                        x_time = dt;
                        v_next = threshold;
                        flip_flop = false;
                        toggles += 1;
                    }
                    v_cap = v_next;
                }
            } else {
                let exp = rc_charge_exp_dt(t_rc_discharge, dt);
                let mut v_next = v_cap - v_cap * exp;
                dt = 0.0;
                if v_next <= trigger {
                    if v_next < trigger && v_cap > 0.0 {
                        let ratio = ((trigger - v_next) / v_cap).clamp(0.0, 0.999999);
                        dt = t_rc_discharge * (1.0 / (1.0 - ratio)).ln();
                    }
                    x_time = dt;
                    v_next = trigger;
                    flip_flop = true;
                    toggles += 1;
                }
                v_cap = v_next;
            }
        }

        self.cap_v = v_cap;
        let x_ratio = (x_time / AUDIO_DT).clamp(0.0, 1.0);
        let out = if out_energy {
            let xr = if x_ratio == 0.0 { 1.0 } else { x_ratio };
            v_out_high * if flip_flop { xr } else { 1.0 - xr }
        } else if toggles >= 2 {
            if self.flip_flop { 0.0 } else { v_out_high }
        } else if flip_flop {
            v_out_high
        } else {
            0.0
        };
        self.flip_flop = flip_flop;
        out
    }
}

impl Stateful for Ne555Astable {
    fn state(&mut self, io: &mut StateIo) {
        self.cap_v.state(io);
        self.flip_flop.state(io);
    }
}

/// Deterministic discrete sound synthesizer for the Space Invaders analog sound board,
/// ported from audited BSD-3-Clause MAME `mame0289` (`mw8080bw_a.cpp`, `sn76477.cpp`,
/// `disc_dev.hxx`, `disc_flt.hxx`, `disc_mth.hxx`, `disc_wav.hxx`).
#[derive(Clone, Debug)]
pub struct InvadersAudio {
    port1: u8,
    port2: u8,
    amp_enable: bool,
    /// Fractional sample accumulator (`44_100 / 59.541985` Hz exact cadence).
    sample_frac: u64,
    /// SN76477 saucer loop generator.
    saucer_sn: Sn76477Saucer,
    /// Shared 17-bit Midway LFSR noise generator (`7515 Hz`).
    noise: MidwayLfsr17,
    /// Saucer hit: B3 pin 9 integrator, A4 LFO, A4 VCO.
    saucer_hit_env_v: f64,
    saucer_hit_lfo: NortonOsc,
    saucer_hit_vco: NortonOsc,
    /// Fleet march: NE555 astable + 2-stage RC low-pass filter (`R132/C31`, `R132+R133/C32`).
    fleet_555: Ne555Astable,
    fleet_rc1_v: f64,
    fleet_rc2_v: f64,
    /// Bonus missile base: NE555 gating osc + 480 Hz square wave.
    bonus_555: Ne555Astable,
    bonus_sq_t: f64,
    bonus_sq_ff: bool,
    /// Invader hit: D3 one-shot, D3 integrator, B4 LFO, B4 VCO.
    inv_hit_1sht: NortonOneShot,
    inv_hit_env_v: f64,
    inv_hit_lfo: NortonOsc,
    inv_hit_vco: NortonOsc,
    /// Player explosion: D2 one-shot, D2 TVCA, 2-stage RC low-pass (`R84/C27`, `R84+R85/C28`).
    expl_1sht: NortonOneShot,
    expl_tvca: NortonTvca,
    expl_rc1_v: f64,
    expl_rc2_v: f64,
    /// Player missile shot: B3 one-shot, B3 integrator, noise CR filter, C1 VCO, A3 TVCA.
    missile_1sht: NortonOneShot,
    missile_env_v: f64,
    missile_noise_cr_v: f64,
    missile_vco: NortonOsc,
    missile_tvca: NortonTvca,
    /// Op-amp final mixer input HP cap (`C11 = 0.001uF`) and output AC-coupling cap (`C45 = 0.1uF`).
    mixer_missile_cap_v: f64,
    mixer_amp_cap_v: f64,
}

impl InvadersAudio {
    /// The circuits at rest.
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut s = Self {
            port1: 0,
            port2: 0,
            amp_enable: false,
            sample_frac: 0,
            saucer_sn: Sn76477Saucer::new(),
            noise: MidwayLfsr17::new(),
            saucer_hit_env_v: 0.0,
            saucer_hit_lfo: NortonOsc::new(true),
            saucer_hit_vco: NortonOsc::new(false),
            fleet_555: Ne555Astable::new(),
            fleet_rc1_v: 0.0,
            fleet_rc2_v: 0.0,
            bonus_555: Ne555Astable::new(),
            bonus_sq_t: 0.0,
            bonus_sq_ff: false,
            inv_hit_1sht: NortonOneShot::default(),
            inv_hit_env_v: 0.0,
            inv_hit_lfo: NortonOsc::new(true),
            inv_hit_vco: NortonOsc::new(false),
            expl_1sht: NortonOneShot::default(),
            expl_tvca: NortonTvca::default(),
            expl_rc1_v: 0.0,
            expl_rc2_v: 0.0,
            missile_1sht: NortonOneShot::default(),
            missile_env_v: 0.0,
            missile_noise_cr_v: 0.0,
            missile_vco: NortonOsc::new(true),
            missile_tvca: NortonTvca::default(),
            mixer_missile_cap_v: 0.0,
            mixer_amp_cap_v: 0.0,
        };
        // Pre-settle steady-state DC operating point of fleet/mixer RC caps so
        // enabling the amplifier never causes a startup DC thump.
        for _ in 0..4_410 {
            let _ = s.next_sample();
        }
        s
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Port 3: the saucer, the shot, the base hit, the invader hit, the bonus base and the
    /// amplifier.
    pub fn write_port1(&mut self, data: u8) {
        self.port1 = data;
        self.saucer_sn.set_inhibit((data & 0x01) == 0);
        self.amp_enable = (data & 0x20) != 0;
    }

    /// Port 5: the fleet's four steps and the saucer hit.
    pub fn write_port2(&mut self, data: u8) {
        self.port2 = data;
    }

    /// Parallel resistance of the 4 fleet thump resistors (`R126+R127=40k`, `R128=68k`,
    /// `R129=82k`, `R130=100k`) selected by `port2 & 0x0F`.
    #[inline]
    fn fleet_parallel_r(bits: u8) -> f64 {
        const R_TABLE: [f64; 4] = [40_000.0, 68_000.0, 82_000.0, 100_000.0];
        let mut inv_r = 0.0;
        for (i, &r) in R_TABLE.iter().enumerate() {
            if (bits & (1 << i)) != 0 {
                inv_r += 1.0 / r;
            }
        }
        if inv_r > 0.0 { 1.0 / inv_r } else { 0.0 }
    }

    /// Advances all discrete circuits and the SN76477 by one 44.1 kHz sample.
    pub fn next_sample(&mut self) -> i16 {
        let v_noise = self.noise.step();
        let sn_out = self.saucer_sn.step();

        // 1. Saucer hit (`port2 bit 4`, 12V logic).
        let saucer_hit_en = if (self.port2 & 0x10) != 0 { 12.0 } else { 0.0 };
        let sh_i_pos = ((saucer_hit_en - OP_AMP_NORTON_VBE) / 100_000.0).max(0.0);
        let sh_i_neg = 11.5 / 1_000_000.0;
        self.saucer_hit_env_v =
            (self.saucer_hit_env_v + (sh_i_pos - sh_i_neg) / (AUDIO_SR * 1.0e-6)).clamp(0.0, 11.5);
        // A4 pin 5 LFO (OSCILLATOR_1 | NORTON | OUT_CAP).
        let sh_lfo_c0 = 11.5 / 1_000_000.0;
        let sh_lfo_c1 = 11.0 / 470_000.0 - sh_lfo_c0;
        let sh_lfo_th_lo = (11.5 / 1.0e6 - 0.5 / 120_000.0) * 100_000.0 + 0.5;
        let sh_lfo_th_hi = (11.5 / 1.0e6 + 11.0 / 120_000.0) * 100_000.0 + 0.5;
        let sh_lfo_v = self.saucer_hit_lfo.step_linear(
            sh_lfo_c0,
            sh_lfo_c1,
            0.1e-6,
            sh_lfo_th_lo,
            sh_lfo_th_hi,
            11.5,
            false,
            false,
        );
        // A4 pin 9 VCO (VCO_1 | NORTON | OUT_SQW).
        let sh_vmod = (sh_lfo_v - OP_AMP_NORTON_VBE).max(0.0);
        let sh_vco_c0 = sh_vmod / 1_000_000.0;
        let sh_vco_c1 = sh_vmod / 470_000.0 - sh_vco_c0;
        let sh_vco_th_lo = (11.5 / 1.0e6 - 11.0 / 1.0e6) * 680_000.0 + 0.5;
        let sh_vco_th_hi = (11.5 / 1.0e6 + 0.5 / 1.0e6) * 680_000.0 + 0.5;
        let sh_vco_v = self.saucer_hit_vco.step_linear(
            sh_vco_c0,
            sh_vco_c1,
            470.0e-12,
            sh_vco_th_lo,
            sh_vco_th_hi,
            11.5,
            true,
            true,
        );
        // B3 pin 10 VCA op-amp.
        let sh_out = {
            let i_neg = ((sh_vco_v - OP_AMP_NORTON_VBE) / 680_000.0).max(0.0) + 11.5 / 2_700_000.0;
            let i_pos = ((self.saucer_hit_env_v - OP_AMP_NORTON_VBE) / 680_000.0).max(0.0);
            ((i_pos - i_neg) * 680_000.0).clamp(0.0, 11.5)
        };

        // 2. Fleet movement (`port2 bits 0..3`, NE555 + dual RC low-pass).
        let fleet_r1 = Self::fleet_parallel_r(self.port2 & 0x0F);
        let fleet_555_v = self.fleet_555.step(
            true,
            fleet_r1,
            75_000.0,
            0.1e-6,
            5.0,
            4.4,
            DEFAULT_TTL_V_LOGIC_1,
            true,
        );
        self.fleet_rc1_v += (fleet_555_v - self.fleet_rc1_v) * rc_charge_exp(100.0 * 4.7e-6);
        self.fleet_rc2_v += (self.fleet_rc1_v - self.fleet_rc2_v) * rc_charge_exp(200.0 * 10.0e-6);
        let fleet_out = self.fleet_rc2_v;

        // 3. Bonus missile base (`port1 bit 4`, NE555 ~7.4 Hz gating 480 Hz square wave).
        let bonus_en = (self.port1 & 0x10) != 0;
        let bonus_gate =
            self.bonus_555.step(bonus_en, 100_000.0, 47_000.0, 1.0e-6, 5.0, 5.0, 3.8, false);
        self.bonus_sq_t -= AUDIO_DT;
        while self.bonus_sq_t <= 0.0 {
            self.bonus_sq_ff = !self.bonus_sq_ff;
            self.bonus_sq_t += 0.5 / 480.0;
        }
        let bonus_out = if bonus_en && self.bonus_sq_ff && bonus_gate > 0.0 {
            DEFAULT_TTL_V_LOGIC_1
        } else {
            0.0
        };

        // 4. Invader hit (`port1 bit 3`, 5V logic).
        let inv_en = if (self.port1 & 0x08) != 0 { 5.0 } else { 0.0 };
        let inv_1sht_v = self.inv_hit_1sht.step(
            inv_en,
            4_700_000.0,
            100_000.0,
            1_000_000.0,
            1_000_000.0,
            2_200_000.0,
            0.1e-6,
            470.0e-12,
            12.0,
        );
        let inv_i_pos = ((inv_1sht_v - OP_AMP_NORTON_VBE) / 10_000.0).max(0.0);
        let inv_i_neg = 11.5 / 1_000_000.0;
        self.inv_hit_env_v =
            (self.inv_hit_env_v + (inv_i_pos - inv_i_neg) / (AUDIO_SR * 0.47e-6)).clamp(0.0, 11.5);
        // B4 pin 5 ramp oscillator (R41 = 10k -> fast rise, slow fall).
        let ih_lfo_c0 = 11.5 / 1_000_000.0;
        let ih_lfo_c1 = 11.0 / 10_000.0 - ih_lfo_c0;
        let ih_lfo_v = self.inv_hit_lfo.step_linear(
            ih_lfo_c0,
            ih_lfo_c1,
            0.1e-6,
            sh_lfo_th_lo,
            sh_lfo_th_hi,
            11.5,
            false,
            false,
        );
        // B4 pin 4 VCO (VCO_1 | NORTON | OUT_CAP, C16 = 330pF).
        let ih_vmod = (ih_lfo_v - OP_AMP_NORTON_VBE).max(0.0);
        let ih_vco_c0 = ih_vmod / 1_000_000.0;
        let ih_vco_c1 = ih_vmod / 470_000.0 - ih_vco_c0;
        let ih_vco_v = self.inv_hit_vco.step_linear(
            ih_vco_c0,
            ih_vco_c1,
            330.0e-12,
            sh_vco_th_lo,
            sh_vco_th_hi,
            11.5,
            true,
            false,
        );
        // D3 pin 4 VCA op-amp.
        let inv_hit_out = {
            let i_neg = ((ih_vco_v - OP_AMP_NORTON_VBE) / 470_000.0).max(0.0) + 11.5 / 2_700_000.0;
            let i_pos = ((self.inv_hit_env_v - OP_AMP_NORTON_VBE) / 680_000.0).max(0.0);
            ((i_pos - i_neg) * 680_000.0).clamp(0.0, 11.5)
        };

        // 5. Player explosion (`port1 bit 2`, 5V logic).
        let expl_en = if (self.port1 & 0x04) != 0 { 5.0 } else { 0.0 };
        let expl_1sht_v = self.expl_1sht.step(
            expl_en,
            4_700_000.0,
            100_000.0,
            1_000_000.0,
            1_000_000.0,
            2_200_000.0,
            2.2e-6,
            470.0e-12,
            12.0,
        );
        let expl_tvca_v = self.expl_tvca.step(
            expl_1sht_v > 0.0,
            v_noise,
            2_700_000.0,
            680_000.0,
            680_000.0,
            10_000.0,
            680_000.0,
            1.0e-6,
            12.0 - OP_AMP_NORTON_VBE,
            12.0,
        );
        self.expl_rc1_v += (expl_tvca_v - self.expl_rc1_v) * rc_charge_exp(5_600.0 * 0.1e-6);
        self.expl_rc2_v += (self.expl_rc1_v - self.expl_rc2_v) * rc_charge_exp(12_400.0 * 0.1e-6);
        let expl_out = self.expl_rc2_v;

        // 6. Player missile shot (`port1 bit 1`, 5V logic).
        let missile_en_b = (self.port1 & 0x02) != 0;
        let missile_en = if missile_en_b { 5.0 } else { 0.0 };
        let m_1sht_v = self.missile_1sht.step(
            missile_en,
            4_700_000.0,
            100_000.0,
            1_000_000.0,
            1_000_000.0,
            2_200_000.0,
            1.0e-6,
            470.0e-12,
            12.0,
        );
        let m_i_pos = ((m_1sht_v - OP_AMP_NORTON_VBE) / 10_000.0).max(0.0);
        let m_i_neg = 11.5 / 1_500_000.0;
        self.missile_env_v =
            (self.missile_env_v + (m_i_pos - m_i_neg) / (AUDIO_SR * 0.22e-6)).clamp(0.0, 11.5);
        let m_vmod2 = (self.missile_env_v - 0.5).clamp(0.0, 12.0);
        // Noise CR filter (`R29 + R11 = 1.33M`, `C57 = 0.1uF`) and divider (`R11 / (R29 + R11)`).
        let m_cr_out = v_noise - self.missile_noise_cr_v;
        self.missile_noise_cr_v += m_cr_out * rc_charge_exp(1_330_000.0 * 0.1e-6);
        let m_vmod1 = m_cr_out * (330_000.0 / 1_330_000.0);
        // C1 pin 4 VCO (VCO_3 | NORTON | OUT_SQW).
        let m_r1 = 1.0 / (1.0 / 1_000_000.0 + 1.0 / 330_000.0) + 1_500_000.0;
        let m_c0 = (11.5 / 3_300_000.0)
            + ((m_vmod1 - OP_AMP_NORTON_VBE).max(0.0) / m_r1)
            + ((m_vmod2 - OP_AMP_NORTON_VBE) / 4_700_000.0);
        let m_c1 = (11.0 / 1_000_000.0) - m_c0;
        let m_th_lo = (11.5 / 1.0e6 - 0.5 / 2_200_000.0) * 560_000.0 + 0.5;
        let m_th_hi = (11.5 / 1.0e6 + 11.0 / 2_200_000.0) * 560_000.0 + 0.5;
        let m_vco_v = self.missile_vco.step_linear(
            m_c0.max(1.0e-9),
            m_c1.max(1.0e-9),
            330.0e-12,
            m_th_lo,
            m_th_hi,
            11.5,
            false,
            true,
        );
        // A3 pin 9 op-amp + A3 pin 10 TVCA.
        let m_a3_v = {
            let i_neg = ((m_vco_v - OP_AMP_NORTON_VBE) / 560_000.0).max(0.0) + 11.5 / 2_700_000.0;
            let i_pos = ((m_vmod2 - OP_AMP_NORTON_VBE) / 470_000.0).max(0.0);
            ((i_pos - i_neg) * 560_000.0).clamp(0.0, 11.5)
        };
        let missile_out = self.missile_tvca.step(
            missile_en_b,
            m_a3_v,
            2_700_000.0,
            560_000.0,
            560_000.0,
            1_000.0,
            560_000.0,
            0.1e-6,
            5.0,
            12.0,
        );

        // 7. Final op-amp mixer (`invaders_mixer`: rF = 100k, C11 = 0.001uF on missile,
        // C45 = 0.1uF output coupling, DISCRETE_OUTPUT gain 2500, route 0.5).
        self.mixer_missile_cap_v +=
            (missile_out - self.mixer_missile_cap_v) * rc_charge_exp(150_000.0 * 0.001e-6);
        let missile_hp = missile_out - self.mixer_missile_cap_v;

        let mix_i = -(sh_out / 200_000.0)
            - (fleet_out / 10_200.0)
            - (bonus_out / 150_000.0)
            - (inv_hit_out / 200_000.0)
            - (expl_out / 14_400.0)
            - (missile_hp / 150_000.0);
        let mix_v = mix_i * 100_000.0;
        self.mixer_amp_cap_v += (mix_v - self.mixer_amp_cap_v) * rc_charge_exp(100_000.0 * 0.1e-6);
        let mix_ac = mix_v - self.mixer_amp_cap_v;

        // Combine discrete mixer (gain 2500 * route 0.5) + SN76477 (full-scale * route 0.5).
        if !self.amp_enable {
            return 0;
        }
        let combined = mix_ac * 1250.0 + sn_out * 16_384.0;
        combined.round().clamp(-32_768.0, 32_767.0) as i16
    }
}

impl Stateful for InvadersAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.port1.state(io);
        self.port2.state(io);
        self.amp_enable.state(io);
        self.sample_frac.state(io);
        self.saucer_sn.state(io);
        self.noise.state(io);
        self.saucer_hit_env_v.state(io);
        self.saucer_hit_lfo.state(io);
        self.saucer_hit_vco.state(io);
        self.fleet_555.state(io);
        self.fleet_rc1_v.state(io);
        self.fleet_rc2_v.state(io);
        self.bonus_555.state(io);
        self.bonus_sq_t.state(io);
        self.bonus_sq_ff.state(io);
        self.inv_hit_1sht.state(io);
        self.inv_hit_env_v.state(io);
        self.inv_hit_lfo.state(io);
        self.inv_hit_vco.state(io);
        self.expl_1sht.state(io);
        self.expl_tvca.state(io);
        self.expl_rc1_v.state(io);
        self.expl_rc2_v.state(io);
        self.missile_1sht.state(io);
        self.missile_env_v.state(io);
        self.missile_noise_cr_v.state(io);
        self.missile_vco.state(io);
        self.missile_tvca.state(io);
        self.mixer_missile_cap_v.state(io);
        self.mixer_amp_cap_v.state(io);
    }
}

/// Bus state exposed to the Intel 8080A CPU.
struct InvadersBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x2000],
    shifter: &'a mut Mb14241,
    audio: &'a mut InvadersAudio,
    scratch_mono: &'a mut Vec<i16>,
    render_audio: bool,
    frame_start: u64,
    frame_cycles: u64,
    samples_this_frame: usize,
    samples_emitted: usize,
    in0: u8,
    in1: u8,
    in2: u8,
    flip_screen: &'a mut bool,
}

impl InvadersBus<'_> {
    fn sync_audio_to(&mut self, target: usize) {
        let clamped = target.min(self.samples_this_frame);
        while self.samples_emitted < clamped {
            let sample = self.audio.next_sample();
            if self.render_audio {
                self.scratch_mono.push(sample);
            }
            self.samples_emitted += 1;
        }
    }

    fn sync_audio_at_cycle(&mut self, at: u64) {
        let elapsed = at.saturating_sub(self.frame_start).min(self.frame_cycles);
        let target =
            ((elapsed * self.samples_this_frame as u64) / self.frame_cycles.max(1)) as usize;
        self.sync_audio_to(target);
    }
}

impl Bus for InvadersBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let addr = usize::from(address & 0x7FFF);
        match addr {
            0x0000..=0x1FFF => self.rom.get(addr).copied().unwrap_or(0xFF),
            0x2000..=0x3FFF => self.ram[addr - 0x2000],
            0x4000..=0x5FFF => self.rom.get(addr).copied().unwrap_or(0xFF),
            0x6000..=0x7FFF => self.ram[addr - 0x6000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let addr = usize::from(address & 0x7FFF);
        if (0x2000..=0x3FFF).contains(&addr) {
            self.ram[addr - 0x2000] = value;
        } else if (0x6000..=0x7FFF).contains(&addr) {
            self.ram[addr - 0x6000] = value;
        }
    }

    fn input(&mut self, port: u8, _at: u64) -> u8 {
        match port & 0x07 {
            0 => self.in0,
            1 => self.in1,
            2 => self.in2,
            3 => self.shifter.read_result(),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        match port & 0x07 {
            2 => self.shifter.write_count(value),
            3 => {
                self.sync_audio_at_cycle(at);
                self.audio.write_port1(value);
            }
            4 => self.shifter.write_data(value),
            5 => {
                self.sync_audio_at_cycle(at);
                self.audio.write_port2(value);
                *self.flip_screen = (value & 0x20) != 0;
            }
            _ => {}
        }
    }
}

/// Space Invaders (`mw8080bw`) arcade board driver.
pub struct Mw8080bwDriver {
    desc: &'static RomSetDesc,
    rom: Vec<u8>,
    cpu: Cpu,
    ram: [u8; 0x2000],
    shifter: Mb14241,
    audio: InvadersAudio,
    flip_screen: bool,
    fb: Framebuffer,
    mixer: AudioMixer,
    scratch_mono: Vec<i16>,
    config: DriverConfig,
}

impl Mw8080bwDriver {
    /// Constructs a new Space Invaders driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the `"maincpu"` region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main = rom_set.require_region("maincpu")?;
        Ok(Self {
            desc: rom_set.desc,
            rom: main.to_vec(),
            cpu: Cpu::new(),
            ram: [0; 0x2000],
            shifter: Mb14241::default(),
            audio: InvadersAudio::new(),
            flip_screen: false,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            scratch_mono: Vec::with_capacity(800),
            config: *config,
        })
    }

    /// Evaluates active cabinet inputs for ports `IN0`, `IN1`, and `IN2`.
    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1_ctrl = 0u8;
        if p1.has(ArcadePad::BTN1) {
            p1_ctrl |= 0x10;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_ctrl |= 0x20;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1_ctrl |= 0x40;
        }

        let mut p2_ctrl = 0u8;
        if p2.has(ArcadePad::BTN1) {
            p2_ctrl |= 0x10;
        }
        if p2.has(ArcadePad::LEFT) {
            p2_ctrl |= 0x20;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2_ctrl |= 0x40;
        }

        // IN0: bit 3 = 1 (active low unused), bits 4..6 = P1 controls in upright mode
        let in0 = 0x08 | p1_ctrl;

        // IN1: bit 0 = COIN1 (active LOW), bit 1 = START2, bit 2 = START1, bit 3 = 1, bits 4..6 = P1 controls
        let mut in1 = 0x09 | p1_ctrl;
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in1 |= 0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 |= 0x04;
        }

        // IN2: bits 0..1 = lives DIP (0=3), bit 3 = bonus (0=1500), bits 4..6 = P2/P1 controls
        let dip_lives = self.config.dip_a & 0x03;
        let dip_bonus = self.config.dip_a & 0x08;
        let in2 = dip_lives | dip_bonus | (p1_ctrl | p2_ctrl);

        (in0, in1, in2)
    }

    /// Renders the 256x224 1bpp VRAM (`0x2400..=0x3FFF`) with the classic cellophane color overlay.
    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        for y in 0..224usize {
            let row_base = 0x0400 + y * 32;
            let dst_row = y * 256 * 4;
            for byte_idx in 0..32usize {
                let byte = self.ram[row_base + byte_idx];
                let base_x = byte_idx * 8;
                for bit in 0..8usize {
                    let x = base_x + bit;
                    let on = ((byte >> bit) & 1) != 0;
                    let color = if on { cellophane_color(x, y) } else { [0, 0, 0, 0xFF] };
                    let off = dst_row + x * 4;
                    rgba[off..off + 4].copy_from_slice(&color);
                }
            }
        }
    }
}

/// Returns the authentic Taito/Midway cellophane color overlay pixel for native unrotated
/// coordinates `(x in 0..256, y in 0..224)` (displayed `Rotate270` as `ux = y`, `uy = 255 - x`).
#[inline]
#[must_use]
fn cellophane_color(x: usize, y: usize) -> [u8; 4] {
    let ux = y;
    let uy = 255 - x;
    if (32..62).contains(&uy) {
        [0xFF, 0x20, 0x20, 0xFF] // Red UFO band
    } else if (184..240).contains(&uy) || ((240..256).contains(&uy) && (16..134).contains(&ux)) {
        [0x20, 0xFF, 0x20, 0xFF] // Green shields, cannon, and credits/lives
    } else {
        [0xFF, 0xFF, 0xFF, 0xFF] // White score and invader rows
    }
}

/// Registry constructor for [`Mw8080bwDriver`].
///
/// # Errors
/// Returns an error if the ROM set cannot be instantiated.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Mw8080bwDriver::new(rom_set, config)?))
}

impl ArcadeDriver for Mw8080bwDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Midway 8080 B&W (Intel 8080A @ 1.9968 MHz, MB14241 shifter, 256x224 Rotate270)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, in2) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = (CYCLES_PER_FRAME * speed) / 100;
        // RST 2 at VBLANK (line 224, the frame's start); RST 1 at line 96, 134 lines later.
        let mid_cycles =
            ((TOTAL_LINES - VBLANK_IRQ_LINE + MID_IRQ_LINE) * CYCLES_PER_LINE * speed) / 100;

        // Exact fractional audio samples per frame (`44_100 * 33_536 / 1_996_800 ~= 740.65`).
        self.audio.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * CYCLES_PER_FRAME;
        let samples_this_frame = (self.audio.sample_frac / CPU_CLOCK_HZ) as usize;
        self.audio.sample_frac %= CPU_CLOCK_HZ;

        self.scratch_mono.clear();
        if render_audio {
            self.scratch_mono.reserve(samples_this_frame);
        }

        let (start, end) = crate::frame::bounds(self.cpu.cycles(), frame_cycles);
        let mut bus = InvadersBus {
            rom: &self.rom,
            ram: &mut self.ram,
            shifter: &mut self.shifter,
            audio: &mut self.audio,
            scratch_mono: &mut self.scratch_mono,
            render_audio,
            frame_start: crate::frame::at(start, 0),
            frame_cycles,
            samples_this_frame,
            samples_emitted: 0,
            in0,
            in1,
            in2,
            flip_screen: &mut self.flip_screen,
        };

        // The interrupt flip-flop is held clear while INTE is low (MAME `mw8080bw.cpp`).
        let raise = |cpu: &mut Cpu, vector: u8| {
            if cpu.inte {
                cpu.rst(vector);
            } else {
                cpu.clear_interrupt();
            }
        };
        if start >= 0 {
            raise(&mut self.cpu, 2);
        }
        self.cpu.run(&mut bus, crate::frame::at(start, mid_cycles));
        raise(&mut self.cpu, 1);

        // Finish remaining scanlines to end of frame and catch up audio deterministically.
        self.cpu.run(&mut bus, end);
        bus.sync_audio_to(samples_this_frame);

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(self.scratch_mono.len());
            self.mixer.mix_mono(&self.scratch_mono, 256);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = Cpu::new();
        self.ram.fill(0);
        self.shifter.reset();
        self.audio.reset();
        self.flip_screen = false;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.shifter.state(io);
        self.audio.state(io);
        self.flip_screen.state(io);
        self.mixer.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn space_invaders_discrete_audio_is_silent_when_amp_disabled_and_active_per_channel() {
        let mut audio = InvadersAudio::new();
        // With port 3 bit 5 clear (attract mode), output must be exact zero even if triggers fire.
        audio.write_port1(0x01 | 0x02 | 0x04 | 0x08 | 0x10);
        audio.write_port2(0x11);
        for _ in 0..2048 {
            assert_eq!(audio.next_sample(), 0);
        }

        // Reset and enable amp (port 3 bit 5) with no triggers: steady-state idle must stay silent.
        audio.reset();
        audio.write_port1(0x20);
        let idle_peak = (0..2048).map(|_| audio.next_sample().unsigned_abs()).max().unwrap_or(0);
        assert!(idle_peak < 32, "expected silent idle with amp enabled, got peak={idle_peak}");

        // Verify every discrete channel + SN76477 saucer produces active audio when triggered.
        let cases: &[(&str, u8, u8)] = &[
            ("saucer_sn76477", 0x21, 0x00),
            ("missile_shot", 0x22, 0x00),
            ("player_explosion", 0x24, 0x00),
            ("invader_hit", 0x28, 0x00),
            ("bonus_life", 0x30, 0x00),
            ("fleet_step0", 0x20, 0x01),
            ("fleet_step3", 0x20, 0x08),
            ("saucer_hit", 0x20, 0x10),
        ];
        for &(name, p1, p2) in cases {
            audio.reset();
            audio.write_port1(p1);
            audio.write_port2(p2);
            let peak = (0..4410).map(|_| audio.next_sample().unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 500, "channel {name} produced too little audio: peak={peak}");
        }
    }
}
