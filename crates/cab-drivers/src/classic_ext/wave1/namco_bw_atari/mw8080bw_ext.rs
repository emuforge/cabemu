//! Extended Midway / Taito / SNK 8080 B&W arcade board driver
//! (`ozmawars`, `ozmawars2`, `ozmawars3`).
//!
//! Hardware architecture (audited BSD-3-Clause MAME `mame0289` `src/mame/midw8080/8080bw.cpp`,
//! `src/mame/midw8080/8080bw_v.cpp`, `src/mame/midw8080/8080bw_a.cpp`,
//! `src/mame/midw8080/mw8080bw.cpp`, `src/mame/midw8080/mw8080bw_a.cpp`):
//! - CPU: Intel 8080A at `1.9968 MHz` (`19.968 MHz / 10`), `~59.541985 Hz` frame rate
//!   (`262` scanlines x `128` cycles/line = `33,536` cycles/frame).
//! - Interrupts: Mid-screen `RST 1` (`0xCF`) at scanline 96 and VBLANK `RST 2` (`0xD7`)
//!   at scanline 224.
//! - Memory map (`addr & 0x7FFF`): `0x0000..=0x1FFF` ROM, `0x2000..=0x3FFF` RAM (mirrored
//!   at `0x6000..=0x7FFF`), `0x4000..=0x5FFF` extended ROM.
//! - Video: `256 x 224` 1bpp raster framebuffer (`0x2400..=0x3FFF`, `Orientation::Rotate270`)
//!   colorized by dual 1 KiB color map PROMs (`01.1` / `02.2`, 3-bit RBG palette) with
//!   `screen_red` flash override on player death.
//! - Audio: Discrete Space Invaders / Ozma Wars analog sound circuits (SN76477 SLF/VCO,
//!   17-bit LFSR noise, LM3900 Norton op-amp one-shots/VCOs/TVCAs, and NE555 astable
//!   oscillators) driven by I/O ports 3, 4, and 5 and gated by `port03` bit 5.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_i8080::{Bus, Cpu};
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for extended Midway / SNK 8080 B&W hardware (`ozmawars`).
pub const DRIVER_ID: &str = "mw8080bw_ext";

const CYCLES_PER_LINE: u64 = 128;
const MID_IRQ_LINE: u64 = 96;
const VBLANK_IRQ_LINE: u64 = 224;
const TOTAL_LINES: u64 = 262;
const CYCLES_PER_FRAME: u64 = TOTAL_LINES * CYCLES_PER_LINE;
const CPU_CLOCK_HZ: u64 = 1_996_800;
const AUDIO_SR: f64 = DEFAULT_SAMPLE_RATE as f64;
const AUDIO_DT: f64 = 1.0 / AUDIO_SR;
const OP_AMP_NORTON_VBE: f64 = 0.5;
const DEFAULT_TTL_V_LOGIC_1: f64 = 3.4;

#[inline]
fn rc_charge_exp(rc: f64) -> f64 {
    1.0 - (-AUDIO_DT / rc).exp()
}

#[inline]
fn rc_charge_exp_dt(rc: f64, dt: f64) -> f64 {
    1.0 - (-dt / rc).exp()
}

/// TI SN76477 SLF-modulated VCO stage (`mw8080bw_a.cpp`, `sn76477.cpp`).
#[derive(Clone, Debug)]
struct Sn76477Stage {
    inhibit: bool,
    slf_cap_v: f64,
    slf_out_ff: bool,
    vco_cap_v: f64,
    vco_out_ff: bool,
    pitch_scale: f64,
}

impl Sn76477Stage {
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
    const SLF_CHARGE_STEP: f64 =
        (Self::SLF_CAP_RANGE / (0.5885 * 120_000.0 * 1.0e-6 + 0.001300)) / AUDIO_SR;
    const SLF_DISCHARGE_STEP: f64 =
        (Self::SLF_CAP_RANGE / (0.5413 * 120_000.0 * 1.0e-6 + 0.001343)) / AUDIO_SR;
    const VCO_STEP: f64 = (0.64 * 2.0 * Self::VCO_CAP_RANGE / (8_200.0 * 0.1e-6)) / AUDIO_SR;
    const CENTER_TO_PEAK_V: f64 = 3.818 * (10_000.0 / 56_000.0) + 0.03;

    fn new() -> Self {
        Self {
            inhibit: true,
            slf_cap_v: Self::SLF_CAP_MIN,
            slf_out_ff: false,
            vco_cap_v: Self::VCO_CAP_MIN,
            vco_out_ff: false,
            pitch_scale: 1.0,
        }
    }

    fn step(&mut self) -> f64 {
        let scale = self.pitch_scale;
        if !self.slf_out_ff {
            self.slf_cap_v =
                (self.slf_cap_v + Self::SLF_CHARGE_STEP * scale).min(Self::SLF_CAP_MAX);
        } else {
            self.slf_cap_v =
                (self.slf_cap_v - Self::SLF_DISCHARGE_STEP * scale).max(Self::SLF_CAP_MIN);
        }
        if self.slf_cap_v >= Self::SLF_CAP_MAX {
            self.slf_out_ff = true;
        } else if self.slf_cap_v <= Self::SLF_CAP_MIN {
            self.slf_out_ff = false;
        }

        let vco_max = self.slf_cap_v + Self::VCO_TO_SLF_DIFF;
        let vco_step = Self::VCO_STEP * scale;
        if !self.vco_out_ff {
            self.vco_cap_v = (self.vco_cap_v + vco_step).min(vco_max);
        } else {
            self.vco_cap_v = (self.vco_cap_v - vco_step).max(Self::VCO_CAP_MIN);
        }
        if self.vco_cap_v >= vco_max {
            self.vco_out_ff = true;
        } else if self.vco_cap_v <= Self::VCO_CAP_MIN {
            self.vco_out_ff = false;
        }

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

impl Stateful for Sn76477Stage {
    fn state(&mut self, io: &mut StateIo) {
        self.inhibit.state(io);
        self.slf_cap_v.state(io);
        self.slf_out_ff.state(io);
        self.vco_cap_v.state(io);
        self.vco_out_ff.state(io);
        self.pitch_scale.state(io);
    }
}

/// Midway 17-bit LFSR noise generator (`IC N5`, `7515 Hz`).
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

#[derive(Clone, Debug)]
struct NortonOsc {
    v_cap: f64,
    flip_flop: bool,
}

impl NortonOsc {
    fn new(init_ff: bool) -> Self {
        Self { v_cap: 0.0, flip_flop: init_ff }
    }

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

/// Discrete analog sound synthesizer for Ozma Wars (`mw8080bw_a.cpp` + `8080bw_a.cpp`).
#[derive(Clone, Debug)]
struct OzmaWarsAudio {
    port03: u8,
    port04: u8,
    port05: u8,
    sound_enable: bool,
    meteor_hit_timer: u32,
    sample_frac: u64,
    saucer_sn: Sn76477Stage,
    noise: MidwayLfsr17,
    comet_env_v: f64,
    comet_lfo: NortonOsc,
    comet_vco: NortonOsc,
    docking_555: Ne555Astable,
    docking_rc1_v: f64,
    docking_rc2_v: f64,
    refuel_555: Ne555Astable,
    refuel_sq_t: f64,
    refuel_sq_ff: bool,
    inv_hit_1sht: NortonOneShot,
    inv_hit_env_v: f64,
    inv_hit_lfo: NortonOsc,
    inv_hit_vco: NortonOsc,
    expl_1sht: NortonOneShot,
    expl_tvca: NortonTvca,
    expl_rc1_v: f64,
    expl_rc2_v: f64,
    missile_1sht: NortonOneShot,
    missile_env_v: f64,
    missile_noise_cr_v: f64,
    missile_vco: NortonOsc,
    missile_tvca: NortonTvca,
    mixer_missile_cap_v: f64,
    mixer_amp_cap_v: f64,
}

impl OzmaWarsAudio {
    fn new() -> Self {
        let mut s = Self {
            port03: 0,
            port04: 0,
            port05: 0,
            sound_enable: false,
            meteor_hit_timer: 0,
            sample_frac: 0,
            saucer_sn: Sn76477Stage::new(),
            noise: MidwayLfsr17::new(),
            comet_env_v: 0.0,
            comet_lfo: NortonOsc::new(false),
            comet_vco: NortonOsc::new(true),
            docking_555: Ne555Astable::new(),
            docking_rc1_v: 0.0,
            docking_rc2_v: 0.0,
            refuel_555: Ne555Astable::new(),
            refuel_sq_t: 0.0,
            refuel_sq_ff: false,
            inv_hit_1sht: NortonOneShot::default(),
            inv_hit_env_v: 0.0,
            inv_hit_lfo: NortonOsc::new(false),
            inv_hit_vco: NortonOsc::new(true),
            expl_1sht: NortonOneShot::default(),
            expl_tvca: NortonTvca::default(),
            expl_rc1_v: 0.0,
            expl_rc2_v: 0.0,
            missile_1sht: NortonOneShot::default(),
            missile_env_v: 0.0,
            missile_noise_cr_v: 0.0,
            missile_vco: NortonOsc::new(false),
            missile_tvca: NortonTvca::default(),
            mixer_missile_cap_v: 0.0,
            mixer_amp_cap_v: 0.0,
        };
        for _ in 0..8_000 {
            let _ = s.next_sample();
        }
        s.sample_frac = 0;
        s
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn update_sn76477(&mut self) {
        let globe = (self.port03 & 0x01) != 0;
        let stage_on = matches!(self.port04, 0x01 | 0x15 | 0x1F | 0x35 | 0x3F);
        self.saucer_sn.inhibit = !(self.sound_enable && (globe || stage_on));
        self.saucer_sn.pitch_scale = match self.port04 {
            0x01 => 0.72,
            0x15 => 0.90,
            0x1F => 1.25,
            _ => 1.0,
        };
    }

    fn write_port03(&mut self, data: u8) {
        self.port03 = data;
        self.sound_enable = (data & 0x20) != 0;
        self.update_sn76477();
    }

    fn write_port04(&mut self, data: u8) {
        self.port04 = data;
        if self.sound_enable && data == 0x17 {
            self.meteor_hit_timer = 9_000;
        }
        self.update_sn76477();
    }

    fn write_port05(&mut self, data: u8) {
        self.port05 = data;
    }

    fn samples_for_frame(&mut self) -> usize {
        let num = u64::from(DEFAULT_SAMPLE_RATE) * CYCLES_PER_FRAME + self.sample_frac;
        let count = (num / CPU_CLOCK_HZ) as usize;
        self.sample_frac = num % CPU_CLOCK_HZ;
        count
    }

    fn next_sample(&mut self) -> i16 {
        let sn_out = self.saucer_sn.step();
        let v_noise = self.noise.step();

        // Comet / meteor hit sweep (`port05 bit 4` or `port04 == 0x17`).
        let comet_en = if (self.port05 & 0x10) != 0 || self.meteor_hit_timer > 0 {
            if self.meteor_hit_timer > 0 {
                self.meteor_hit_timer -= 1;
            }
            1.0
        } else {
            0.0
        };
        let sh_i_pos = if comet_en > 0.0 {
            ((DEFAULT_TTL_V_LOGIC_1 - OP_AMP_NORTON_VBE) / 100_000.0).max(0.0)
        } else {
            0.0
        };
        let sh_i_neg = 11.5 / 1_500_000.0;
        self.comet_env_v =
            (self.comet_env_v + (sh_i_pos - sh_i_neg) / (AUDIO_SR * 1.0e-6)).clamp(0.0, 11.5);
        let sh_lfo_th_lo = (11.5 / 1.0e6 - 0.5 / 1_000_000.0) * 1_000_000.0 + 0.5;
        let sh_lfo_th_hi = (11.5 / 1.0e6 + 11.0 / 1_000_000.0) * 1_000_000.0 + 0.5;
        let sh_lfo_c0 = 11.5 / 1_000_000.0;
        let sh_lfo_c1 = 11.0 / 270_000.0 - sh_lfo_c0;
        let sh_lfo_v = self.comet_lfo.step_linear(
            sh_lfo_c0,
            sh_lfo_c1,
            0.1e-6,
            sh_lfo_th_lo,
            sh_lfo_th_hi,
            11.5,
            false,
            false,
        );
        let sh_vco_th_lo = (11.5 / 1.0e6 - 0.5 / 2_200_000.0) * 560_000.0 + 0.5;
        let sh_vco_th_hi = (11.5 / 1.0e6 + 11.0 / 2_200_000.0) * 560_000.0 + 0.5;
        let sh_vmod = (sh_lfo_v - OP_AMP_NORTON_VBE).max(0.0);
        let sh_vco_c0 = sh_vmod / 1_000_000.0;
        let sh_vco_c1 = sh_vmod / 470_000.0 - sh_vco_c0;
        let sh_vco_v = self.comet_vco.step_linear(
            sh_vco_c0,
            sh_vco_c1,
            330.0e-12,
            sh_vco_th_lo,
            sh_vco_th_hi,
            11.5,
            true,
            false,
        );
        let comet_out = {
            let i_neg = ((sh_vco_v - OP_AMP_NORTON_VBE) / 470_000.0).max(0.0) + 11.5 / 2_700_000.0;
            let i_pos = ((self.comet_env_v - OP_AMP_NORTON_VBE) / 680_000.0).max(0.0);
            ((i_pos - i_neg) * 680_000.0).clamp(0.0, 11.5)
        };

        // 4-note docking / fleet tones (`port05 bits 0..3`).
        let mut r1_inv = 0.0;
        if (self.port05 & 0x01) != 0 {
            r1_inv += 1.0 / 68_000.0;
        }
        if (self.port05 & 0x02) != 0 {
            r1_inv += 1.0 / 47_000.0;
        }
        if (self.port05 & 0x04) != 0 {
            r1_inv += 1.0 / 33_000.0;
        }
        if (self.port05 & 0x08) != 0 {
            r1_inv += 1.0 / 22_000.0;
        }
        let fleet_r1 = if r1_inv > 0.0 { 1.0 / r1_inv } else { 0.0 };
        let fleet_raw =
            self.docking_555.step(true, fleet_r1, 56_000.0, 0.1e-6, 5.0, 5.0, 3.8, true);
        let fleet_rc_in = fleet_raw * (100_000.0 / (100_000.0 + 47_000.0));
        self.docking_rc1_v +=
            (fleet_rc_in - self.docking_rc1_v) * rc_charge_exp(31_972.79 * 0.1e-6);
        self.docking_rc2_v +=
            (self.docking_rc1_v - self.docking_rc2_v) * rc_charge_exp(42_172.79 * 0.1e-6);
        let fleet_out = self.docking_rc2_v;

        // Refuel tone (`port03 bit 4`).
        let refuel_en = (self.port03 & 0x10) != 0;
        let refuel_gate =
            self.refuel_555.step(refuel_en, 100_000.0, 47_000.0, 1.0e-6, 5.0, 5.0, 5.0, false);
        self.refuel_sq_t += AUDIO_DT;
        let half_p = 0.5 / 480.0;
        while self.refuel_sq_t >= half_p {
            self.refuel_sq_t -= half_p;
            self.refuel_sq_ff = !self.refuel_sq_ff;
        }
        let refuel_out = if refuel_gate > 2.5 && self.refuel_sq_ff { 5.0 } else { 0.0 };

        // Invader hit (`port03 bit 3`).
        let inv_en = if (self.port03 & 0x08) != 0 { 5.0 } else { 0.0 };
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
        let inv_i_neg = 11.5 / 1_500_000.0;
        self.inv_hit_env_v =
            (self.inv_hit_env_v + (inv_i_pos - inv_i_neg) / (AUDIO_SR * 0.47e-6)).clamp(0.0, 11.5);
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
        let inv_hit_out = {
            let i_neg = ((ih_vco_v - OP_AMP_NORTON_VBE) / 470_000.0).max(0.0) + 11.5 / 2_700_000.0;
            let i_pos = ((self.inv_hit_env_v - OP_AMP_NORTON_VBE) / 680_000.0).max(0.0);
            ((i_pos - i_neg) * 680_000.0).clamp(0.0, 11.5)
        };

        // Player death explosion (`port03 bit 2`).
        let expl_en = if (self.port03 & 0x04) != 0 { 5.0 } else { 0.0 };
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

        // Player fire shot (`port03 bit 1`).
        let missile_en_b = (self.port03 & 0x02) != 0;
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
        let m_cr_out = v_noise - self.missile_noise_cr_v;
        self.missile_noise_cr_v += m_cr_out * rc_charge_exp(1_330_000.0 * 0.1e-6);
        let m_vmod1 = m_cr_out * (330_000.0 / 1_330_000.0);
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

        // Final op-amp mixer
        self.mixer_missile_cap_v +=
            (missile_out - self.mixer_missile_cap_v) * rc_charge_exp(150_000.0 * 0.001e-6);
        let missile_hp = missile_out - self.mixer_missile_cap_v;

        let mix_i = -(comet_out / 200_000.0)
            - (fleet_out / 10_200.0)
            - (refuel_out / 150_000.0)
            - (inv_hit_out / 200_000.0)
            - (expl_out / 14_400.0)
            - (missile_hp / 150_000.0);
        let mix_v = mix_i * 100_000.0;
        self.mixer_amp_cap_v += (mix_v - self.mixer_amp_cap_v) * rc_charge_exp(100_000.0 * 0.1e-6);
        let mix_ac = mix_v - self.mixer_amp_cap_v;

        if !self.sound_enable {
            return 0;
        }
        let disc_s = mix_ac * 1_250.0;
        let sn_s = sn_out * 14_000.0;
        (disc_s + sn_s).round().clamp(-32_768.0, 32_767.0) as i16
    }
}

impl Stateful for OzmaWarsAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.port03.state(io);
        self.port04.state(io);
        self.port05.state(io);
        self.sound_enable.state(io);
        self.meteor_hit_timer.state(io);
        self.sample_frac.state(io);
        self.saucer_sn.state(io);
        self.noise.state(io);
        self.comet_env_v.state(io);
        self.comet_lfo.state(io);
        self.comet_vco.state(io);
        self.docking_555.state(io);
        self.docking_rc1_v.state(io);
        self.docking_rc2_v.state(io);
        self.refuel_555.state(io);
        self.refuel_sq_t.state(io);
        self.refuel_sq_ff.state(io);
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

struct OzmaWarsBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x2000],
    audio: &'a mut OzmaWarsAudio,
    scratch_mono: &'a mut Vec<i16>,
    render_audio: bool,
    frame_start: u64,
    frame_cycles: u64,
    samples_this_frame: usize,
    samples_emitted: usize,
    in0: u8,
    in1: u8,
    in2: u8,
    screen_red: &'a mut bool,
    color_map: &'a mut bool,
    flip_screen: &'a mut bool,
}

impl OzmaWarsBus<'_> {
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

impl Bus for OzmaWarsBus<'_> {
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
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        match port & 0x07 {
            3 => {
                self.sync_audio_at_cycle(at);
                *self.screen_red = (value & 0x04) != 0;
                self.audio.write_port03(value);
            }
            4 => {
                self.sync_audio_at_cycle(at);
                self.audio.write_port04(value);
            }
            5 => {
                self.sync_audio_at_cycle(at);
                *self.color_map = (value & 0x20) != 0;
                *self.flip_screen = false; // upright cabinet default
                self.audio.write_port05(value);
            }
            _ => {}
        }
    }
}

/// Extended Midway / SNK 8080 B&W board driver (`ozmawars` and clones).
pub struct Mw8080bwExtDriver {
    desc: &'static RomSetDesc,
    rom: Vec<u8>,
    proms: Vec<u8>,
    cpu: Cpu,
    ram: [u8; 0x2000],
    audio: OzmaWarsAudio,
    screen_red: bool,
    color_map: bool,
    flip_screen: bool,
    fb: Framebuffer,
    mixer: AudioMixer,
    scratch_mono: Vec<i16>,
    config: DriverConfig,
}

impl Mw8080bwExtDriver {
    /// Creates a new extended Midway 8080 B&W driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error string if the `"maincpu"` ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main = rom_set.require_region("maincpu")?.to_vec();
        let proms = rom_set.region("proms").unwrap_or(&[]).to_vec();
        Ok(Self {
            desc: rom_set.desc,
            rom: main,
            proms,
            cpu: Cpu::new(),
            ram: [0; 0x2000],
            audio: OzmaWarsAudio::new(),
            screen_red: false,
            color_map: false,
            flip_screen: false,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            scratch_mono: Vec::with_capacity(800),
            config: *config,
        })
    }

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

        // IN0: all unused active-low bits high
        let in0 = 0xFFu8;

        // IN1: bit 0 = COIN1 (ACTIVE HIGH on Ozma Wars!), bit 1 = START2, bit 2 = START1,
        // bit 3 = 1, bits 4..6 = P1 controls, bit 7 = 1.
        let mut in1 = 0x88 | p1_ctrl;
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            in1 |= 0x01;
        }
        if p2.has(ArcadePad::START) {
            in1 |= 0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 |= 0x04;
        }

        // IN2: bits 0..1 = Energy DIP (0=15000), bit 3 = Bonus Energy (0=15000),
        // bits 4..6 = controls, bit 7 = Coinage (0=1C/1C).
        let dip_energy = self.config.dip_a & 0x03;
        let dip_bonus = self.config.dip_a & 0x08;
        let in2 = dip_energy | dip_bonus | (p1_ctrl | p2_ctrl);

        (in0, in1, in2)
    }

    #[inline]
    fn rbg_3bit(idx: u8) -> [u8; 4] {
        let r = if (idx & 1) != 0 { 0xFF } else { 0x00 };
        let b = if (idx & 2) != 0 { 0xFF } else { 0x00 };
        let g = if (idx & 4) != 0 { 0xFF } else { 0x00 };
        [r, g, b, 0xFF]
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        let prom_base = if self.color_map && self.proms.len() >= 0x800 { 0x400 } else { 0x000 };

        for y in 0..224usize {
            let row_base = 0x0400 + y * 32;
            let dst_row = y * 256 * 4;
            for byte_idx in 0..32usize {
                let ram_offs = row_base + byte_idx;
                let byte = self.ram[ram_offs];
                let color_addr = ((ram_offs >> 8) << 5) | (ram_offs & 0x1F);
                let fore_idx = if self.screen_red {
                    1
                } else if prom_base + color_addr < self.proms.len() {
                    self.proms[prom_base + color_addr] & 0x07
                } else {
                    0x07
                };
                let fore = Self::rbg_3bit(fore_idx);
                let base_x = byte_idx * 8;
                for bit in 0..8usize {
                    let on = ((byte >> bit) & 1) != 0;
                    let color = if on { fore } else { [0, 0, 0, 0xFF] };
                    let off = dst_row + (base_x + bit) * 4;
                    rgba[off..off + 4].copy_from_slice(&color);
                }
            }
        }
    }
}

/// Registry constructor for [`Mw8080bwExtDriver`].
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Mw8080bwExtDriver::new(rom_set, config)?))
}

impl ArcadeDriver for Mw8080bwExtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Midway/SNK 8080 B&W Extended (Intel 8080A @ 1.9968 MHz, Color PROM, 256x224 Rotate270)"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, in2) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = (CYCLES_PER_FRAME * speed) / 100;
        let mid_cycles = (MID_IRQ_LINE * CYCLES_PER_LINE * speed) / 100;
        let vblank_cycles = (VBLANK_IRQ_LINE * CYCLES_PER_LINE * speed) / 100;
        let samples_this_frame = self.audio.samples_for_frame();
        // Frames start on the board's clock (see `pacman`): not where the CPU's last run ended.
        let frame_start = self.cpu.cycles() / frame_cycles * frame_cycles;

        self.scratch_mono.clear();
        {
            let mut bus = OzmaWarsBus {
                rom: &self.rom,
                ram: &mut self.ram,
                audio: &mut self.audio,
                scratch_mono: &mut self.scratch_mono,
                render_audio,
                frame_start,
                frame_cycles,
                samples_this_frame,
                samples_emitted: 0,
                in0,
                in1,
                in2,
                screen_red: &mut self.screen_red,
                color_map: &mut self.color_map,
                flip_screen: &mut self.flip_screen,
            };

            self.cpu.run(&mut bus, frame_start + mid_cycles);
            self.cpu.interrupt(0xCF); // RST 1
            self.cpu.run(&mut bus, frame_start + vblank_cycles);
            self.cpu.interrupt(0xD7); // RST 2
            self.cpu.run(&mut bus, frame_start + frame_cycles);
            bus.sync_audio_to(samples_this_frame);
        }

        if render_video {
            self.render_video();
        }

        if render_audio {
            self.mixer.begin_frame(samples_this_frame);
            self.mixer.mix_mono(&self.scratch_mono, 256);
            let _ = self.mixer.finish_frame(true);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = Cpu::new();
        self.ram.fill(0);
        self.audio.reset();
        self.screen_red = false;
        self.color_map = false;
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
        io.section(*b"OZMA", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.audio.state(io);
            self.screen_red.state(io);
            self.color_map.state(io);
            self.flip_screen.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.render_video();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram[..0x0400])
    }
}
