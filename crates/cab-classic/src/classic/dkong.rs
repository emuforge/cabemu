//! Nintendo Donkey Kong (TKG-04 / `dkong2b`) arcade board driver.
//!
//! Hardware summary (based on Nintendo TKG-04 schematics and audited MAME `mame0289`
//! `src/mame/nintendo/dkong.cpp`, `dkong_v.cpp`, `dkong_a.cpp`):
//! - Main CPU: Zilog Z80 at 3.072 MHz (`61.44 MHz / 20`, 50,688 T-states/frame).
//! - Sound CPU: Intel 8035 / MB8884 MCS-48 MCU at 6.0 MHz (`400,000` machine
//!   cycles/s, 6,600 machine cycles/frame), driving an 8-bit DAC (with P2.7 RC
//!   decay and Sallen-Key low-pass filter) plus discrete Walk, Jump, and Stomp SFX.
//! - DMA: Intel 8257 DMA controller (`$7800-$780F`, triggered by `$7D85`) copying
//!   OAM data from work RAM (`$6900`) into sprite RAM (`$7000-$73FF`).
//! - Video: 256x224 native raster (`384x264` total @ `60.606 Hz`, `Rotate270`),
//!   32x32 2bpp planar tilemap (`gfx1`) with column-band color PROM (`v-5e.bpr`),
//!   128 16x16 2bpp planar sprites (`gfx2`, 16 sprites/scanline limit, horizontal
//!   wraparound), and dual 256x4 inverted resistor-network palette PROMs
//!   (`c-2k.bpr`, `c-2j.bpr`).

use std::sync::OnceLock;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Donkey Kong hardware.
pub const DRIVER_ID: &str = "dkong";

/// Visible native framebuffer width (unrotated).
const SCREEN_W: u32 = 256;
/// Visible native framebuffer height (unrotated).
const SCREEN_H: u32 = 224;
/// Total scanlines per frame (`248..=511` on hardware counter).
const VTOTAL: usize = 264;
/// First visible scanline (`VBEND`).
const VBEND: usize = 16;
/// Z80 T-states per scanline (`3_072_000 / (6_144_000 / 384) = 192`).
const Z80_CYCLES_PER_LINE: u64 = 192;
/// I8035 machine cycles per scanline (`400_000 / 16_000 = 25`, exact `6_600` per frame).
const MCU_CYCLES_PER_LINE: u64 = 25;
/// Exact pixel clocks per frame (`384 * 264`).
const FRAME_PIXELS: u64 = 101_376;
/// Pixel clock frequency in Hz (`61.44 MHz / 10`).
const PIXEL_CLOCK_HZ: u64 = 6_144_000;
/// Audio sample rate as `f64` for discrete circuit equations.
const AUDIO_SR: f64 = DEFAULT_SAMPLE_RATE as f64;
/// Audio sample period `dt = 1 / 44_100` in seconds.
const AUDIO_DT: f64 = 1.0 / AUDIO_SR;
/// TKG-04 discrete sound supply voltage (`+5V`).
const DK_SUP_V: f64 = 5.0;
/// 1N5553 diode forward voltage drop (`dkong_a.cpp`).
const DK_1N5553_V: f64 = 0.4;
/// TKG-04 `VR2` DAC volume pot default (`90%` in MAME `dkong.cpp`).
const DK_VR2_GAIN: f64 = 0.90;
/// `2VF` noise clock frequency (`61.44 MHz / 5 / 4 / 16 / 12 / 2 / 2 = 4000 Hz`).
const CLOCK_2VF_HZ: f64 = 4_000.0;

#[inline]
fn res_parallel(r1: f64, r2: f64) -> f64 {
    (r1 * r2) / (r1 + r2)
}

#[inline]
fn res_divider(r1: f64, r2: f64) -> f64 {
    r2 / (r1 + r2)
}

#[inline]
fn rc_charge_exp(rc: f64) -> f64 {
    1.0 - (-AUDIO_DT / rc).exp()
}

#[inline]
fn rc_charge_exp_dt(rc: f64, dt: f64) -> f64 {
    1.0 - (-dt / rc).exp()
}

#[inline]
fn rc_discharge_exp(rc: f64) -> f64 {
    (-AUDIO_DT / rc).exp()
}

/// Precomputed 500-entry CD4049UB inverter transfer lookup table for `vB = 5.0V`
/// (ported from audited BSD-3-Clause MAME `mame0289` `disc_wav.hxx` `dss_inverter_osc`).
fn cd40xx_5v_table() -> &'static [f64; 500] {
    static TAB: OnceLock<[f64; 500]> = OnceLock::new();
    TAB.get_or_init(|| {
        let v_b = DK_SUP_V;
        let v_out_low = v_b * 0.02;
        let v_out_high = v_b * 0.98;
        let v_in_fall = v_b / 5.0 * 1.5;
        let v_in_rise = v_b / 5.0 * 3.5;
        let tf_b = ((-(v_out_low / v_b).ln()).ln() - (-(v_out_high / v_b).ln()).ln())
            / (v_in_rise / v_in_fall).ln();
        let tf_a = ((-(v_out_low / v_b).ln()).ln() - tf_b * (v_in_rise / v_b).ln()).exp();
        let mut tab = [0.0f64; 500];
        for (i, slot) in tab.iter_mut().enumerate() {
            let x = (i as f64) / 499.0;
            *slot = if x > 0.0 { v_b * (-tf_a * x.powf(tf_b)).exp() } else { v_b };
        }
        tab
    })
}

#[inline]
fn cd40xx_5v_tf(x: f64) -> f64 {
    let tab = cd40xx_5v_table();
    if x < 0.0 {
        DK_SUP_V
    } else if x <= DK_SUP_V {
        let idx = ((499.0 * x / DK_SUP_V) as usize).min(499);
        tab[idx]
    } else {
        tab[499]
    }
}

/// 24-bit LFSR noise generator (`3x 74LS164`, clocked at `2VF = 4 kHz`, taps at bits 10 and 23,
/// inverted feedback, output taken after XOR) plus `74LS161` divide-by-8 counter (`dkong_a.cpp`).
#[derive(Clone, Debug, Default)]
struct DkongNoiseGen {
    lfsr_reg: u32,
    t_left: f64,
    lfsr_out: bool,
    last_clk: bool,
    counter: u8,
}

impl DkongNoiseGen {
    fn new() -> Self {
        Self { lfsr_reg: 0, t_left: 0.0, lfsr_out: false, last_clk: false, counter: 0 }
    }

    /// Steps one 44.1 kHz sample and returns `NODE_13` (`0.0V` or `5.0V`).
    fn step(&mut self) -> f64 {
        let cycles = (self.t_left + AUDIO_DT) * CLOCK_2VF_HZ;
        let inc = cycles as u32;
        self.t_left = (cycles - f64::from(inc)) / CLOCK_2VF_HZ;
        if inc > 0 {
            let mut fb_new = 0u32;
            for _ in 0..inc {
                let fb_prev = (self.lfsr_reg >> 24) & 1;
                let f1 = fb_prev ^ 1; // DISC_LFSR_NOT_IN0
                self.lfsr_reg = ((self.lfsr_reg << 1) & 0x00FF_FFFF) | f1;
                fb_new = ((self.lfsr_reg >> 10) ^ (self.lfsr_reg >> 23)) & 1;
                self.lfsr_reg |= fb_new << 24;
            }
            self.lfsr_out = fb_new != 0;
        }
        // LS161 3-bit up counter (`0..=7`) clocked on rising edge of NODE_11.
        if self.lfsr_out && !self.last_clk {
            self.counter = (self.counter + 1) & 7;
        }
        self.last_clk = self.lfsr_out;
        if self.counter > 3 { DK_SUP_V } else { 0.0 }
    }
}

impl Stateful for DkongNoiseGen {
    fn state(&mut self, io: &mut StateIo) {
        self.lfsr_reg.state(io);
        self.t_left.state(io);
        self.lfsr_out.state(io);
        self.last_clk.state(io);
        self.counter.state(io);
    }
}

/// CD4049UB CMOS inverter RC oscillator (`dss_inverter_osc` `IS_TYPE1` / `IS_TYPE2`).
#[derive(Clone, Debug, Default)]
struct DkongInverterOsc {
    v_cap: f64,
    v_g2_old: f64,
}

impl DkongInverterOsc {
    fn step(&mut self, is_type2: bool, r1: f64, rp: f64, c: f64) -> f64 {
        let mut v_i = self.v_cap + self.v_g2_old;
        let (v_g2, v_g3) = if is_type2 {
            let g3 = cd40xx_5v_tf(v_i);
            let g2 = cd40xx_5v_tf(g3);
            (g2, g3)
        } else {
            let g1 = cd40xx_5v_tf(v_i);
            let g2 = cd40xx_5v_tf(g1);
            let g3 = cd40xx_5v_tf(g2);
            (g2, g3)
        };

        let clamp = 0.1;
        let mut clamped = false;
        if v_i < -clamp {
            v_i = -clamp;
            clamped = true;
        } else if v_i > DK_SUP_V + clamp {
            v_i = DK_SUP_V + clamp;
            clamped = true;
        }

        let w = (-AUDIO_DT / (r1 * c)).exp();
        let wc = (-AUDIO_DT / (res_parallel(r1, rp) * c)).exp();
        let diff = if clamped {
            let ratio = rp / (rp + r1);
            let d = v_g3 * ratio - (self.v_cap + v_g2) + v_i * (1.0 - ratio);
            d - d * wc
        } else {
            let d = v_g3 - (self.v_cap + v_g2);
            d - d * w
        };

        self.v_cap += diff;
        self.v_g2_old = v_g2;
        v_g3
    }
}

impl Stateful for DkongInverterOsc {
    fn state(&mut self, io: &mut StateIo) {
        self.v_cap.state(io);
        self.v_g2_old.state(io);
    }
}

/// Custom Donkey Kong NE555 CV mixing & RC charging network (`dkong_custom_mixer`).
#[derive(Clone, Debug, Default)]
struct DkongCvMixer {
    out_v: f64,
}

impl DkongCvMixer {
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, in1_hi: bool, in2: f64, r1: f64, r2: f64, r3: f64, r4: f64, c: f64) -> f64 {
        let ne555_cv_r = res_parallel(5_000.0, 10_000.0);
        let (i_in1, r_in) = if in1_hi {
            (0.0, res_parallel(r2, r3))
        } else {
            (DK_SUP_V / (r1 + r2), res_parallel(r1 + r2, r3))
        };
        let r_total = res_parallel(r_in + r4, ne555_cv_r);
        let i_total = (DK_SUP_V / 5_000.0) + i_in1 + (in2 / r3);
        self.out_v += (i_total * r_total - self.out_v) * rc_charge_exp(r_total * c);
        self.out_v
    }
}

impl Stateful for DkongCvMixer {
    fn state(&mut self, io: &mut StateIo) {
        self.out_v.state(io);
    }
}

/// Voltage-controlled NE555 astable oscillator (`dsd_555_astbl`, `OUT_ENERGY | OUT_DC`).
#[derive(Clone, Debug)]
struct Dkong555Vco {
    cap_v: f64,
    flip_flop: bool,
    last_out: f64,
}

impl Dkong555Vco {
    fn new() -> Self {
        Self { cap_v: 0.0, flip_flop: true, last_out: 0.0 }
    }

    fn step(&mut self, r1: f64, r2: f64, c: f64, ctrl_v: f64) -> f64 {
        if ctrl_v < 0.25 {
            return self.last_out;
        }
        let v_charge = DK_SUP_V;
        let v_out_high = DK_SUP_V - 0.5;
        let threshold = ctrl_v;
        let trigger = ctrl_v * 0.5;
        let t_rc_charge = (r1 + r2) * c;
        let t_rc_discharge = r2 * c;

        let mut v_cap = self.cap_v;
        let mut flip_flop = self.flip_flop;
        if v_cap >= threshold {
            flip_flop = false;
        } else if v_cap <= trigger {
            flip_flop = true;
        }

        let mut dt = AUDIO_DT;
        let mut x_time = 0.0;
        for _ in 0..32 {
            if dt <= 0.0 {
                break;
            }
            if flip_flop {
                let exp = rc_charge_exp_dt(t_rc_charge, dt);
                let mut v_next = v_cap + (v_charge - v_cap) * exp;
                dt = 0.0;
                if v_next >= threshold {
                    if v_charge > v_cap {
                        let ratio =
                            ((v_next - threshold) / (v_charge - v_cap)).clamp(0.0, 0.999999);
                        dt = t_rc_charge * (1.0 / (1.0 - ratio)).ln();
                    }
                    x_time = dt;
                    v_next = threshold;
                    flip_flop = false;
                }
                v_cap = v_next;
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
                }
                v_cap = v_next;
            }
        }

        self.cap_v = v_cap;
        self.flip_flop = flip_flop;
        let mut xr = (x_time / AUDIO_DT).clamp(0.0, 1.0);
        if xr == 0.0 {
            xr = 1.0;
        }
        self.last_out = v_out_high * if flip_flop { xr } else { 1.0 - xr };
        self.last_out
    }
}

impl Stateful for Dkong555Vco {
    fn state(&mut self, io: &mut StateIo) {
        self.cap_v.state(io);
        self.flip_flop.state(io);
        self.last_out.state(io);
    }
}

/// Modulated RC discharge trigger (`dst_rcdisc_mod` from `disc_flt.hxx`).
#[derive(Clone, Debug, Default)]
struct RcDiscMod {
    v_cap: f64,
}

impl RcDiscMod {
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, in1_hi: bool, in2: f64, r1: f64, r2: f64, r3: f64, r4: f64, c: f64) -> f64 {
        let mod2_hi = in2 > 0.6;
        let rc_in = if in1_hi { r2.max(1.0) } else { (r1 + r2).max(1.0) };
        let rc2 = if mod2_hi { if r3 > 0.0 { res_parallel(r3, r4) } else { 0.0 } } else { r4 };
        let u = if in1_hi { 0.0 } else { DK_SUP_V };
        let mut diff = u - self.v_cap;
        let vd_gain = res_divider(rc_in, rc2);
        let v_d = diff * vd_gain;
        if v_d < -0.6 {
            let mut d = u + 0.6 - self.v_cap;
            d -= d * rc_discharge_exp(c * rc_in);
            self.v_cap += d;
            if mod2_hi { 0.0 } else { -0.6 }
        } else {
            let exp_h = rc_discharge_exp(c * (rc_in + rc2));
            diff -= diff * exp_h;
            self.v_cap += diff;
            if mod2_hi { 0.0 } else { (u - self.v_cap) * res_divider(rc_in, r4) }
        }
    }
}

impl Stateful for RcDiscMod {
    fn state(&mut self, io: &mut StateIo) {
        self.v_cap.state(io);
    }
}

/// NPN Ebers-Moll RC integrator / class-A amplifier (`dst_rcintegrate` from `disc_flt.hxx`).
#[derive(Clone, Debug, Default)]
struct RcIntegrate {
    v_cap: f64,
    v_ce: f64,
}

impl RcIntegrate {
    const IES: f64 = 7.0e-15;
    const ALPHAT: f64 = 0.99;
    const KT: f64 = 0.026;

    #[inline]
    fn em_ic(v_be: f64) -> f64 {
        Self::ALPHAT * Self::IES * ((v_be / Self::KT) - 1.0).exp()
    }

    fn step(&mut self, u: f64, r1: f64, r2: f64, r3: f64, c: f64, is_type3: bool) -> f64 {
        let v_p = DK_SUP_V;
        let gain_r1_r2 = res_divider(r1, r2);
        let r_eff = (r1 / r2) * r3 + r1 + r3;
        let f = res_divider(r3, r2);
        let exponent0 = -r_eff * f * c;
        let exponent1 = -(r1 + r2) * c;
        let exp0 = (AUDIO_DT / exponent0).exp();
        let exp1 = (AUDIO_DT / exponent1).exp();
        let c_exp0 = c / exponent0 * exp0;
        let c_exp1 = c / exponent1 * exp1;

        let (i_q, rg, mut v_e) = if u - 0.7 < self.v_cap * gain_r1_r2 {
            // Discharging
            let mut diff = -self.v_cap;
            let i_c = c_exp1 * diff;
            diff -= diff * exp1;
            self.v_cap += diff;
            let v_e = self.v_cap * gain_r1_r2;
            let rg = if i_c.abs() > 1.0e-18 { v_e / i_c } else { 1.0e12 };
            (0.0, rg, v_e)
        } else {
            // Charging
            let mut diff = (v_p - self.v_ce) * f - self.v_cap;
            let i_c = -c_exp0 * diff;
            diff -= diff * exp0;
            self.v_cap += diff;
            let i_q = i_c + (i_c * r1 + self.v_cap) / r2;
            let rg = if i_q.abs() > 1.0e-18 { (v_p - self.v_ce) / i_q } else { 1.0e12 };
            let v_e = ((rg - r3) / rg) * (v_p - self.v_ce);
            (i_q, rg, v_e)
        };

        let i_qc = if u > 0.7 + v_e {
            v_e = u - 0.7;
            Self::em_ic(0.7)
        } else {
            Self::em_ic((u - v_e).clamp(-2.0, 0.7))
        };

        self.v_ce = (v_p - 0.1).min(v_p - rg * i_qc).max(0.1);
        self.v_ce = 0.1 * self.v_ce + 0.9 * (v_p - v_e - i_q * r3);

        if is_type3 { (v_p - i_q * r3).max(0.0) } else { self.v_cap }
    }
}

impl Stateful for RcIntegrate {
    fn state(&mut self, io: &mut StateIo) {
        self.v_cap.state(io);
        self.v_ce.state(io);
    }
}

/// 2nd-order pre-warped bilinear Sallen-Key low-pass filter for the Donkey Kong
/// MC1408 DAC (`R1=R2=5.6k`, `C1=22nF`, `C2=10nF` -> `fc = 1916.2 Hz`, `Q = 0.7416`).
#[derive(Clone, Debug, Default)]
struct SallenKeyLp {
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl SallenKeyLp {
    fn coeffs() -> (f64, f64, f64, f64, f64) {
        let r1: f64 = 5_600.0;
        let r2: f64 = 5_600.0;
        let c1: f64 = 22.0e-9;
        let c2: f64 = 10.0e-9;
        let rc_prod = (c1 * c2 * r1 * r2).sqrt();
        let fc = 1.0 / (2.0 * std::f64::consts::PI * rc_prod);
        let q = rc_prod / (c2 * (r1 + r2));
        let d = 1.0 / q;

        let two_over_t = 2.0 * AUDIO_SR;
        let two_over_t2 = two_over_t * two_over_t;
        let wc = two_over_t * (std::f64::consts::PI * fc / AUDIO_SR).tan();
        let wc2 = wc * wc;
        let den = two_over_t2 + d * wc * two_over_t + wc2;
        let a1 = 2.0 * (-two_over_t2 + wc2) / den;
        let a2 = (two_over_t2 - d * wc * two_over_t + wc2) / den;
        let b0 = wc2 / den;
        let b1 = 2.0 * b0;
        let b2 = b0;
        (a1, a2, b0, b1, b2)
    }

    fn step(&mut self, x: f64) -> f64 {
        let (a1, a2, b0, b1, b2) = Self::coeffs();
        let y = -a1 * self.y1 - a2 * self.y2 + b0 * x + b1 * self.x1 + b2 * self.x2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

impl Stateful for SallenKeyLp {
    fn state(&mut self, io: &mut StateIo) {
        self.x1.state(io);
        self.x2.state(io);
        self.y1.state(io);
        self.y2.state(io);
    }
}

/// Intel 8257 DMA controller state (minimal deterministic model for DK sprite DMA).
#[derive(Clone, Debug, Default)]
struct Dma8257 {
    addr: [u16; 4],
    count: [u16; 4],
    mode: u8,
    status: u8,
    flip_flop: bool,
}

impl Dma8257 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn read(&mut self, reg: u8) -> u8 {
        match reg & 0x0F {
            8 => {
                let s = self.status;
                self.status &= 0xF0;
                s
            }
            r @ 0..=7 => {
                let ch = usize::from(r >> 1);
                let val = if (r & 1) == 0 { self.addr[ch] } else { self.count[ch] };
                let byte = if self.flip_flop { (val >> 8) as u8 } else { val as u8 };
                self.flip_flop = !self.flip_flop;
                byte
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, reg: u8, val: u8) {
        match reg & 0x0F {
            8 => {
                self.mode = val;
                self.flip_flop = false;
            }
            r @ 0..=7 => {
                let ch = usize::from(r >> 1);
                let target = if (r & 1) == 0 { &mut self.addr[ch] } else { &mut self.count[ch] };
                if self.flip_flop {
                    *target = (*target & 0x00FF) | (u16::from(val) << 8);
                } else {
                    *target = (*target & 0xFF00) | u16::from(val);
                }
                self.flip_flop = !self.flip_flop;
            }
            _ => {}
        }
    }
}

impl Stateful for Dma8257 {
    fn state(&mut self, io: &mut StateIo) {
        self.addr.state(io);
        self.count.state(io);
        self.mode.state(io);
        self.status.state(io);
        self.flip_flop.state(io);
    }
}

/// Discrete analog SFX + I8035 DAC filter state, ported from audited BSD-3-Clause
/// MAME `mame0289` (`src/mame/nintendo/dkong_a.cpp`, `disc_flt.hxx`, `disc_wav.hxx`,
/// `disc_dev.hxx`, `disc_mth.hxx`).
#[derive(Clone, Debug)]
struct DkongAudioState {
    /// Last 8-bit unsigned sample written to I8035 Port 1.
    dac_value: u8,
    /// Inverted `vp2.7` discharge enable (`true` when `vp2.7 == 0` -> decay active).
    discharge_inv: bool,
    /// `dst_rcdisc` state and elapsed decay time for `Q7 / R20 (10k) / C32 (10uF)`.
    dac_disc_active: bool,
    dac_disc_t: f64,
    /// 2nd-order Sallen-Key low-pass filter (`1916 Hz`, `Q = 0.74`) on DAC output.
    dac_sk: SallenKeyLp,
    /// Inverted `ls259.6h` discrete SFX triggers (`true` = idle / inactive).
    sound0_inv: bool, // Walk
    sound1_inv: bool, // Jump
    sound2_inv: bool, // Stomp
    /// Shared 24-bit LFSR + LS161 /8 noise source for Stomp (`CLOCK_2VF = 4 kHz`).
    noise: DkongNoiseGen,
    /// Stomp discrete stages (`NODE_15`, `NODE_17`, `NODE_22`).
    stomp_mod: RcDiscMod,
    stomp_env_v: f64,
    stomp_int: RcIntegrate,
    /// Jump discrete stages (`NODE_25`, `NODE_28`, `NODE_29`, `NODE_33`, `NODE_35`, `NODE_39`).
    jump_osc: DkongInverterOsc,
    jump_cv: DkongCvMixer,
    jump_vco: Dkong555Vco,
    jump_mod: RcDiscMod,
    jump_env_v: f64,
    jump_int: RcIntegrate,
    /// Walk discrete stages (`NODE_51`, `NODE_54`, `NODE_55`, `NODE_60`, `NODE_61`).
    walk_osc: DkongInverterOsc,
    walk_cv: DkongCvMixer,
    walk_vco: Dkong555Vco,
    walk_mod: RcDiscMod,
    walk_cr_v: f64,
    /// Final 4-channel resistor mixer (`C159 = 100nF` LP, `C12 = 1uF` HP).
    mix_cap_f: f64,
    mix_cap_amp: f64,
    /// Internal NPN amplifier + output EZV20 coupling filters (`NODE_294`, `NODE_295`, `NODE_296`).
    amp_int: RcIntegrate,
    amp_cr1_v: f64,
    amp_cr2_v: f64,
    /// Fractional sample rate accumulator (exact `44_100 / 60.606` samples per frame).
    sample_frac: u64,
}

impl Default for DkongAudioState {
    fn default() -> Self {
        let mut s = Self {
            dac_value: 0x00,
            discharge_inv: false,
            dac_disc_active: false,
            dac_disc_t: 0.0,
            dac_sk: SallenKeyLp::default(),
            sound0_inv: true,
            sound1_inv: true,
            sound2_inv: true,
            noise: DkongNoiseGen::new(),
            stomp_mod: RcDiscMod::default(),
            stomp_env_v: DK_SUP_V,
            stomp_int: RcIntegrate { v_cap: 3.9, v_ce: 1.1 },
            jump_osc: DkongInverterOsc::default(),
            jump_cv: DkongCvMixer { out_v: 2.8 },
            jump_vco: Dkong555Vco::new(),
            jump_mod: RcDiscMod::default(),
            jump_env_v: DK_SUP_V,
            jump_int: RcIntegrate { v_cap: 3.9, v_ce: 1.1 },
            walk_osc: DkongInverterOsc::default(),
            walk_cv: DkongCvMixer { out_v: 2.8 },
            walk_vco: Dkong555Vco::new(),
            walk_mod: RcDiscMod::default(),
            walk_cr_v: 0.0,
            mix_cap_f: 0.0,
            mix_cap_amp: 0.0,
            amp_int: RcIntegrate { v_cap: 0.8, v_ce: 0.5 },
            amp_cr1_v: 0.0,
            amp_cr2_v: 0.0,
            sample_frac: 0,
        };
        // Settle the quiescent DC operating point of the Stomp/Jump integrators,
        // resistor mixer, and class-A NPN amplifier so attract mode starts cleanly
        // at zero without a power-on thump or slow 1.65s CR settling tail.
        for _ in 0..4_096 {
            let _ = s.step_analog_core();
        }
        s.mix_cap_amp = s.mix_cap_f;
        let mut q_amp = 0.0;
        for _ in 0..8_192 {
            let node288 = s.step_analog_core();
            q_amp = s.step_amp_stage(node288);
        }
        s.mix_cap_amp = s.mix_cap_f;
        s.amp_cr1_v = q_amp;
        s.amp_cr2_v = 0.0;
        for _ in 0..512 {
            let _ = s.next_sample();
        }
        s
    }
}

impl DkongAudioState {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn update_triggers(&mut self, latch_6h: u8) {
        // `ls259.6h` bits 0, 1, 2 feed `DISCRETE_INPUT_NOT` nodes `DS_SOUND0/1/2_INV`.
        self.sound0_inv = (latch_6h & 0x01) == 0; // Walk
        self.sound1_inv = (latch_6h & 0x02) == 0; // Jump
        self.sound2_inv = (latch_6h & 0x04) == 0; // Stomp
    }

    /// Steps the 4 sound sources and resistor mixer (`NODE_288`) without the output CR filters.
    fn step_analog_core(&mut self) -> f64 {
        // 1. Stomp (`DS_SOUND2_INV` -> `DS_OUT_SOUND0`).
        let node13 = self.noise.step();
        let node15 =
            self.stomp_mod.step(self.sound2_inv, 0.0, 10_000.0, 0.0, 0.0, 10_000.0, 1.0e-6);
        let node16 = node15 > 0.6;
        let (st_target, st_exp) = if node16 {
            (0.0, rc_discharge_exp(10_000.0 * 3.3e-6))
        } else {
            (DK_SUP_V, rc_discharge_exp(110_000.0 * 3.3e-6))
        };
        let st_diff = st_target - self.stomp_env_v;
        self.stomp_env_v += st_diff - st_diff * st_exp;
        let node20 = (self.stomp_env_v - DK_1N5553_V).max(node13 - 2.0 * DK_1N5553_V).max(0.0);
        let node22 =
            self.stomp_int.step(node20, 750.0, res_parallel(7_100.0, 4_700.0), 0.0, 1.0e-6, false);
        let out_sound0 = node22 * (5_100.0 / 7_100.0);

        // 2. Jump (`DS_SOUND1_INV` -> `DS_OUT_SOUND1`).
        let node25 = self.jump_osc.step(false, 18_000.0, 3_300_000.0, 3.3e-6);
        let node28 = self.jump_cv.step(
            self.sound1_inv,
            node25,
            10_000.0,
            10_000.0,
            10_000.0,
            1_200.0,
            10.0e-6,
        );
        let node29 = self.jump_vco.step(47_000.0, 27_000.0, 47.0e-9, node28);
        let node33 = self.jump_mod.step(self.sound1_inv, 0.0, 10_000.0, 0.0, 0.0, 10_000.0, 1.0e-6);
        let node34 = node33 > 0.6;
        let (jp_target, jp_exp) = if node34 {
            (0.0, rc_discharge_exp(10_000.0 * 4.7e-6))
        } else {
            (DK_SUP_V, rc_discharge_exp(110_000.0 * 4.7e-6))
        };
        let jp_diff = jp_target - self.jump_env_v;
        self.jump_env_v += jp_diff - jp_diff * jp_exp;
        let node38 = (self.jump_env_v - DK_1N5553_V).max(node29 - 2.0 * DK_1N5553_V).max(0.0);
        let node39 =
            self.jump_int.step(node38, 150.0, res_parallel(4_700.0, 7_100.0), 0.0, 1.0e-6, false);
        let out_sound1 = node39 * (5_100.0 / 7_100.0);

        // 3. Walk (`DS_SOUND0_INV` -> `DS_OUT_SOUND2`).
        let node51 = self.walk_osc.step(true, 4_300.0, 43_000.0, 10.0e-6);
        let node54 = self.walk_cv.step(
            self.sound0_inv,
            node51,
            1_000.0,
            10_000.0,
            12_000.0,
            1_200.0,
            3.3e-6,
        );
        let node55 = self.walk_vco.step(47_000.0, 27_000.0, 33.0e-9, node54);
        let node60 = self.walk_mod.step(
            self.sound0_inv,
            node55,
            1_000.0,
            4_700.0,
            1_000.0,
            10_000.0,
            3.3e-6,
        );
        let node61 = node60 - self.walk_cr_v;
        self.walk_cr_v += node61 * rc_charge_exp(11_200.0 * 4.7e-6);
        let out_sound2 = node61 * 0.5;

        // 4. I8035 8-bit DAC + Q7/R20/C32 decay + 2nd-order Sallen-Key low-pass + VR2.
        let dac_env = if self.discharge_inv {
            if !self.dac_disc_active {
                self.dac_disc_active = true;
                self.dac_disc_t = 0.0;
                0.0
            } else {
                let env = (-self.dac_disc_t / (10_000.0 * 10.0e-6)).exp();
                self.dac_disc_t += AUDIO_DT;
                env
            }
        } else {
            self.dac_disc_active = false;
            1.0
        };
        let node71 = f64::from(self.dac_value) * (DK_SUP_V / 256.0) * dac_env;
        let out_dac = self.dac_sk.step(node71) * DK_VR2_GAIN;

        // 5. 4-channel resistor mixer (`R2=R24=R1=R14=47k`, `rF=10k`, `C159=100nF`, `C12=1uF`).
        let r_total = 1.0 / (4.0 / 47_000.0 + 1.0 / 10_000.0);
        let mix_v = ((out_sound0 + out_sound1 + out_dac + out_sound2) / 47_000.0) * r_total;
        self.mix_cap_f += (mix_v - self.mix_cap_f) * rc_charge_exp(r_total * 100.0e-9);
        self.mix_cap_amp += (self.mix_cap_f - self.mix_cap_amp) * rc_charge_exp(100_000.0 * 1.0e-6);
        self.mix_cap_f - self.mix_cap_amp
    }

    fn step_amp_stage(&mut self, node288: f64) -> f64 {
        let node289 = node288 + DK_SUP_V * (43.0 / 143.0);
        self.amp_int.step(node289, 0.0, 150.0, 1_000.0, 33.0e-6, true)
    }

    /// Generates one mono 16-bit sample at `44_100` Hz.
    fn next_sample(&mut self) -> i16 {
        let node288 = self.step_analog_core();
        let node294 = self.step_amp_stage(node288);
        // Coupling CR filters (`R=50k, C13=33uF` and EZV20 `R=1k, C=4.7uF`).
        let node295 = node294 - self.amp_cr1_v;
        self.amp_cr1_v += node295 * rc_charge_exp(50_000.0 * 33.0e-6);
        let node296 = node295 - self.amp_cr2_v;
        self.amp_cr2_v += node296 * rc_charge_exp(1_000.0 * 4.7e-6);

        let scaled = node296 * (32_767.0 / DK_SUP_V * 3.41 * 0.9);
        scaled.round().clamp(-32_768.0, 32_767.0) as i16
    }
}

impl Stateful for DkongAudioState {
    fn state(&mut self, io: &mut StateIo) {
        self.dac_value.state(io);
        self.discharge_inv.state(io);
        self.dac_disc_active.state(io);
        self.dac_disc_t.state(io);
        self.dac_sk.state(io);
        self.sound0_inv.state(io);
        self.sound1_inv.state(io);
        self.sound2_inv.state(io);
        self.noise.state(io);
        self.stomp_mod.state(io);
        self.stomp_env_v.state(io);
        self.stomp_int.state(io);
        self.jump_osc.state(io);
        self.jump_cv.state(io);
        self.jump_vco.state(io);
        self.jump_mod.state(io);
        self.jump_env_v.state(io);
        self.jump_int.state(io);
        self.walk_osc.state(io);
        self.walk_cv.state(io);
        self.walk_vco.state(io);
        self.walk_mod.state(io);
        self.walk_cr_v.state(io);
        self.mix_cap_f.state(io);
        self.mix_cap_amp.state(io);
        self.amp_int.state(io);
        self.amp_cr1_v.state(io);
        self.amp_cr2_v.state(io);
        self.sample_frac.state(io);
    }
}

/// Shared hardware bus state accessed by both the main Z80 and sound I8035 CPUs.
struct DkongHw {
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    work_ram: [u8; 0x0C00],
    sprite_ram: [u8; 0x0400],
    video_ram: [u8; 0x0400],
    dma: Dma8257,
    /// Cycles for which the 8257 holds the Z80 off the bus (`/BUSREQ`).
    dma_hold: u64,
    /// `ls175.3d` sound command latch written by Z80 at `$7C00`.
    sound_cmd: u8,
    /// `ls259.6h` 8-bit addressable sound/trigger latch (`$7D00-$7D07`).
    latch_6h: u8,
    /// Virtual Port 2 latch written by I8035 (`OUTL P2, A`).
    vp2: u8,
    /// External interrupt line to I8035 (`$7D80` write).
    sound_irq: bool,
    /// VBlank NMI enable mask (`$7D84` write).
    nmi_mask: bool,
    /// Screen flip (`$7D82` write).
    flip_screen: bool,
    /// Active 512-byte sprite RAM bank (`$7D83` write).
    sprite_bank: u8,
    /// 2-bit palette bank (`$7D86-$7D87` writes).
    palette_bank: u8,
    /// Active input snapshot for the current frame.
    in0: u8,
    in1: u8,
    in2_base: u8,
    dsw0: u8,
    audio: DkongAudioState,
}

impl DkongHw {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.sprite_ram.fill(0);
        self.video_ram.fill(0);
        self.dma.reset();
        self.sound_cmd = 0;
        self.latch_6h = 0;
        self.vp2 = 0xFF;
        self.sound_irq = false;
        self.nmi_mask = false;
        self.flip_screen = false;
        self.sprite_bank = 0;
        self.palette_bank = 0;
        self.audio.reset();
    }

    fn read_mem(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x4FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x6000..=0x6BFF => self.work_ram[usize::from(addr - 0x6000)],
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)],
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)],
            0x7800..=0x780F => self.dma.read((addr & 0x0F) as u8),
            0x7C00 => self.in0,
            0x7C80 => self.in1,
            0x7D00 => {
                // Bit 6 is inverted P2.4 from the I8035 sound MCU.
                let mcu_status = if (self.vp2 & 0x10) == 0 { 0x40 } else { 0x00 };
                (self.in2_base & !0x40) | mcu_status
            }
            0x7D80 => self.dsw0,
            _ => 0xFF,
        }
    }

    fn write_mem(&mut self, addr: u16, val: u8) {
        match addr {
            0x6000..=0x6BFF => self.work_ram[usize::from(addr - 0x6000)] = val,
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)] = val,
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)] = val,
            0x7800..=0x780F => self.dma.write((addr & 0x0F) as u8, val),
            0x7C00 => {
                self.sound_cmd = val & 0x0F;
            }
            0x7D00..=0x7D07 => {
                let bit = (addr & 0x07) as u8;
                if (val & 1) != 0 {
                    self.latch_6h |= 1 << bit;
                } else {
                    self.latch_6h &= !(1 << bit);
                }
                self.audio.update_triggers(self.latch_6h);
            }
            0x7D80 => {
                self.sound_irq = val != 0;
            }
            0x7D82 => {
                self.flip_screen = (val & 1) != 0;
            }
            0x7D83 => {
                self.sprite_bank = val & 1;
            }
            0x7D84 => {
                self.nmi_mask = (val & 1) != 0;
            }
            0x7D85 => {
                if (val & 1) != 0 && (self.dma.mode & 0x03) == 0x03 {
                    self.run_sprite_dma();
                }
            }
            0x7D86 => {
                if (val & 1) != 0 {
                    self.palette_bank |= 1;
                } else {
                    self.palette_bank &= !1;
                }
            }
            0x7D87 => {
                if (val & 1) != 0 {
                    self.palette_bank |= 2;
                } else {
                    self.palette_bank &= !2;
                }
            }
            _ => {}
        }
    }

    fn run_sprite_dma(&mut self) {
        let count = usize::from(self.dma.count[0] & 0x3FFF)
            .min(usize::from(self.dma.count[1] & 0x3FFF))
            .saturating_add(1)
            .min(0x0400);
        let mut src = self.dma.addr[0];
        let mut dst = self.dma.addr[1];
        for _ in 0..count {
            let byte = self.read_mem(src);
            self.write_mem(dst, byte);
            src = src.wrapping_add(1);
            dst = dst.wrapping_add(1);
        }
        self.dma.addr[0] = src;
        self.dma.addr[1] = dst;
        self.dma.status |= 0x03;
        // Two transfers a byte (channel 0 reads, channel 1 writes), four 1H clocks each.
        self.dma_hold = count as u64 * 2 * 4;
    }

    fn dkong_tune_r(&self, offset: u8) -> u8 {
        let page = self.vp2 & 0x47;
        if (page & 0x40) != 0 {
            // `ls175.3d` has xorvalue 0x0F and maskout 0xF0.
            (self.sound_cmd ^ 0x0F) & 0x0F
        } else {
            let idx = 0x1000 + usize::from(page & 7) * 256 + usize::from(offset);
            self.sound_rom.get(idx).copied().unwrap_or(0xFF)
        }
    }
}

impl Z80Bus for DkongHw {
    fn bus_request(&mut self, _at: u64) -> u64 {
        std::mem::take(&mut self.dma_hold)
    }
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.read_mem(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.write_mem(address, value);
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

impl Mcs48Bus for DkongHw {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.sound_rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0x00)
    }

    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        self.dkong_tune_r(address)
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.dkong_tune_r(0)
    }

    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 2 {
            // Bit 5 is inverted `latch_6h` bit 3 (`vp2` xorvalue 0x20).
            let bit5 = if (self.latch_6h & 0x08) == 0 { 0x20 } else { 0x00 };
            (self.vp2 & !0x20) | bit5
        } else {
            latch
        }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            self.audio.dac_value = value;
        } else if port == 2 {
            self.vp2 = value;
            self.audio.discharge_inv = (value & 0x80) == 0;
        }
    }

    fn t0(&mut self, _at: u64) -> bool {
        // Inverted `latch_6h` bit 5 (`bit5_q_r`).
        (self.latch_6h & 0x20) == 0
    }

    fn t1(&mut self, _at: u64) -> bool {
        // Inverted `latch_6h` bit 4 (`bit4_q_r`).
        (self.latch_6h & 0x10) == 0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.sound_irq
    }
}

/// Nintendo Donkey Kong (TKG-04) arcade board driver.
pub struct DkongBoard {
    desc: &'static RomSetDesc,
    z80: Z80Cpu,
    mcu: Mcs48Cpu,
    hw: DkongHw,
    /// Pre-decoded 8x8 2bpp tiles (`256 * 64` bytes).
    tiles: Vec<u8>,
    /// Pre-decoded 16x16 2bpp sprites (`128 * 256` bytes).
    sprites: Vec<u8>,
    /// 256-byte character color-band PROM (`v-5e.bpr`).
    color_codes: [u8; 256],
    palette: Palette,
    fb: Framebuffer,
    mixer: AudioMixer,
    mono_buf: Vec<i16>,
    config: DriverConfig,
}

impl DkongBoard {
    /// Creates a new Donkey Kong board instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `soundcpu`, `gfx1`,
    /// `gfx2`, `proms`) are absent or too small.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let proms = rom_set.require_region("proms")?;
        if gfx1.len() < 0x1000 || gfx2.len() < 0x2000 || proms.len() < 0x0300 {
            return Err(format!(
                "ROM set '{}' has truncated graphics or PROM regions",
                rom_set.desc.shortname
            ));
        }

        // Decode 256 8x8 2bpp planar tiles (`gfx_8x8x2_planar`: plane1 = 0x800, plane0 = 0x000).
        let mut tiles = vec![0u8; 256 * 64];
        for code in 0..256usize {
            let dst = code * 64;
            for row in 0..8usize {
                let b0 = gfx1[code * 8 + row];
                let b1 = gfx1[0x0800 + code * 8 + row];
                for col in 0..8usize {
                    let shift = 7 - col;
                    let pen = (((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1);
                    tiles[dst + row * 8 + col] = pen;
                }
            }
        }

        // Decode 128 16x16 2bpp planar sprites (`planes = {0x1000, 0x0000}`, right half at +0x800).
        let mut sprites = vec![0u8; 128 * 256];
        for code in 0..128usize {
            let dst = code * 256;
            for row in 0..16usize {
                let l0 = gfx2[code * 16 + row];
                let r0 = gfx2[0x0800 + code * 16 + row];
                let l1 = gfx2[0x1000 + code * 16 + row];
                let r1 = gfx2[0x1800 + code * 16 + row];
                for col in 0..8usize {
                    let shift = 7 - col;
                    sprites[dst + row * 16 + col] =
                        (((l1 >> shift) & 1) << 1) | ((l0 >> shift) & 1);
                    sprites[dst + row * 16 + 8 + col] =
                        (((r1 >> shift) & 1) << 1) | ((r0 >> shift) & 1);
                }
            }
        }

        // TKG-04 colour network (MAME `dkong_v.cpp`, `dkong2b_palette`): PROM outputs (MB7052)
        // through resistors to Darlington (R, G) and emitter-follower (B) stages, into a
        // Sanyo EZV20 monitor. Pens whose low two bits are 0 tri-state the PROMs.
        use crate::resnet::{Amp, Channel, Input, Monitor, Net};
        let rg = |r: [f64; 3]| Channel { amp: Amp::Darlington, r_bias: 470.0, r_gnd: 0.0, r };
        let blue = |r: [f64; 3]| Channel { amp: Amp::Emitter, r_bias: 680.0, r_gnd: 0.0, r };
        let net = |r: [f64; 3], b: [f64; 3]| Net {
            input: Input::Ttl,
            v_bias: 5.0,
            monitor: Monitor::SanyoEzv20,
            channels: [rg(r), rg(r), blue(b)],
        };
        let colour = net([1000.0, 470.0, 220.0], [470.0, 220.0, 0.0]);
        let background = net([0.0; 3], [0.0; 3]);
        let mut rgb = [[0u8; 3]; 256];
        for (i, c) in rgb.iter_mut().enumerate() {
            let (n, bits) = if (i & 0x03) == 0 {
                (&background, [1, 1, 1])
            } else {
                let (lo, hi) = (proms[i], proms[256 + i]);
                (&colour, [(hi >> 1) & 0x07, ((hi << 2) & 0x04) | ((lo >> 2) & 0x03), lo & 0x03])
            };
            *c = [
                crate::resnet::level(n, 0, bits[0]),
                crate::resnet::level(n, 1, bits[1]),
                crate::resnet::level(n, 2, bits[2]),
            ];
        }
        crate::resnet::normalize(&mut rgb);
        let mut palette = Palette::new(256);
        for (i, c) in rgb.iter().enumerate() {
            palette.set_rgb(i, c[0], c[1], c[2]);
        }

        let mut color_codes = [0u8; 256];
        color_codes.copy_from_slice(&proms[0x200..0x300]);

        let mut board = Self {
            desc: rom_set.desc,
            z80: crate::z80::power_on(),
            mcu: Mcs48Cpu::new(Mcs48Model::I8048),
            hw: DkongHw {
                main_rom,
                sound_rom,
                work_ram: [0; 0x0C00],
                sprite_ram: [0; 0x0400],
                video_ram: [0; 0x0400],
                dma: Dma8257::default(),
                dma_hold: 0,
                sound_cmd: 0,
                latch_6h: 0,
                vp2: 0xFF,
                sound_irq: false,
                nmi_mask: false,
                flip_screen: false,
                sprite_bank: 0,
                palette_bank: 0,
                in0: 0,
                in1: 0,
                in2_base: 0,
                dsw0: 0x80,
                audio: DkongAudioState::default(),
            },
            tiles,
            sprites,
            color_codes,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            mono_buf: Vec::with_capacity(800),
            config: *config,
        };
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut in0 = 0u8;
        if p1.has(ArcadePad::RIGHT) {
            in0 |= 0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 |= 0x02;
        }
        if p1.has(ArcadePad::UP) {
            in0 |= 0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 |= 0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 |= 0x10;
        }
        self.hw.in0 = in0;

        let mut in1 = 0u8;
        if p2.has(ArcadePad::RIGHT) {
            in1 |= 0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 |= 0x02;
        }
        if p2.has(ArcadePad::UP) {
            in1 |= 0x04;
        }
        if p2.has(ArcadePad::DOWN) {
            in1 |= 0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 |= 0x10;
        }
        self.hw.in1 = in1;

        let mut in2 = 0u8;
        if p1.has(ArcadePad::START) {
            in2 |= 0x04;
        }
        if p2.has(ArcadePad::START) {
            in2 |= 0x08;
        }
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) || input.service_active {
            in2 |= 0x80;
        }
        self.hw.in2_base = in2;

        // DSW0 default = 0x80 (Upright cabinet, 3 lives, 7000 bonus, 1C/1C).
        let mut dsw = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0x80
        };
        if self.config.free_play && self.desc.shortname == "dkongf" {
            dsw = (dsw & !0x70) | 0x70;
        }
        self.hw.dsw0 = dsw;
    }

    fn render_frame(&mut self) {
        let flip = self.hw.flip_screen;
        let pal_bank = usize::from(self.hw.palette_bank & 0x03) * 16;
        let spr_base = usize::from(self.hw.sprite_bank & 1) << 9;
        let rgba = self.fb.rgba_mut();

        for vis_y in 0..SCREEN_H as usize {
            let scanline = vis_y + VBEND;
            let row_out = vis_y * (SCREEN_W as usize) * 4;

            // 1. Background 32x32 tilemap row.
            let tile_y_src = if flip { 255 - scanline } else { scanline };
            let ty = tile_y_src >> 3;
            let py = tile_y_src & 7;
            for tx in 0..32usize {
                let col_src = if flip { 31 - tx } else { tx };
                let tile_idx = ty * 32 + col_src;
                let code = usize::from(self.hw.video_ram[tile_idx]);
                let color =
                    usize::from(self.color_codes[(tile_idx % 32) + 32 * (tile_idx / 128)] & 0x0F)
                        + pal_bank;
                let tile_row = code * 64 + py * 8;
                let base_x = tx * 8;
                for px in 0..8usize {
                    let sx = if flip { 7 - px } else { px };
                    let pen = usize::from(self.tiles[tile_row + sx]);
                    let c = self.palette.get(color * 4 + pen);
                    let off = row_out + (base_x + px) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }

            // 2. Sprites on this scanline (up to 16 active sprites, wrapping horizontally).
            let scanline_vf =
                if flip { ((scanline - 1) & 0xFF) ^ 0xFF } else { (scanline - 1) & 0xFF };
            let add_y: usize = if flip { 0xF7 } else { 0xF9 };
            let add_x: usize = 0xF7;
            let mut count = 0usize;

            for i in 0..128usize {
                if count >= 16 {
                    break;
                }
                let offs = spr_base + i * 4;
                let spr_y = usize::from(self.hw.sprite_ram[offs]);
                let sum_y = spr_y.wrapping_add(add_y).wrapping_add(1).wrapping_add(scanline_vf);
                if (sum_y & 0xF0) != 0xF0 {
                    continue;
                }

                let attr1 = self.hw.sprite_ram[offs + 1];
                let attr2 = self.hw.sprite_ram[offs + 2];
                let raw_x = usize::from(self.hw.sprite_ram[offs + 3]);

                let code = usize::from(attr1 & 0x7F);
                let color = usize::from(attr2 & 0x0F) + pal_bank;
                let mut flipx = (attr2 & 0x80) != 0;
                let flipy = (attr1 & 0x80) != 0;

                let mut x = (raw_x.wrapping_add(add_x).wrapping_add(1) & 0xFF) as i32;
                if flip {
                    x = (x ^ 0xFF) - 15;
                    flipx = !flipx;
                }

                let mut spr_row = sum_y & 0x0F;
                if flipy {
                    spr_row = 15 - spr_row;
                }
                let spr_off = code * 256 + spr_row * 16;

                for px in 0..16i32 {
                    let sx = if flipx { 15 - px } else { px } as usize;
                    let pen = usize::from(self.sprites[spr_off + sx]);
                    if pen == 0 {
                        continue;
                    }
                    let dst_x = (x + px).rem_euclid(256) as usize;
                    let c = self.palette.get(color * 4 + pen);
                    let off = row_out + dst_x * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
                count += 1;
            }
        }
    }
}

/// Registry constructor for [`DkongBoard`].
///
/// # Errors
/// Returns an error if the Donkey Kong ROM regions are missing or invalid.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DkongBoard::new(rom_set, config)?))
}

impl ArcadeDriver for DkongBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Nintendo TKG-04: Z80 @ 3.072 MHz + I8035 MCU @ 6 MHz + Discrete SFX (256x224 Rotate270)"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        // Compute exact number of 44.1 kHz audio samples for this frame (~727.65).
        self.hw.audio.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * FRAME_PIXELS;
        let samples_this_frame = (self.hw.audio.sample_frac / PIXEL_CLOCK_HZ) as usize;
        self.hw.audio.sample_frac %= PIXEL_CLOCK_HZ;

        self.mono_buf.clear();
        if render_audio {
            self.mono_buf.reserve(samples_this_frame);
        }

        let z80_speed = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        let mut samples_emitted = 0usize;

        // Step scanline-by-scanline (264 lines) so Z80 <-> I8035 communication and DAC
        // audio timing stay tightly synchronized.
        let z80_due = (Z80_CYCLES_PER_LINE * z80_speed) / 100;
        let (start, end) = crate::frame::bounds(self.z80.cycles(), z80_due * VTOTAL as u64);
        if start >= 0 && self.hw.nmi_mask {
            self.z80.nmi();
        }
        for line in 0..VTOTAL {
            let z80_target = if line + 1 == VTOTAL {
                end
            } else {
                crate::frame::at(start, (line as u64 + 1) * z80_due)
            };
            crate::trace::run_z80(&mut self.z80, &mut self.hw, z80_target);

            let mcu_start = self.mcu.cycles() / MCU_CYCLES_PER_LINE * MCU_CYCLES_PER_LINE;
            let target_samples = ((line + 1) * samples_this_frame) / VTOTAL;
            let samples_now = target_samples.saturating_sub(samples_emitted);

            if samples_now == 0 {
                self.mcu.run(&mut self.hw, mcu_start + MCU_CYCLES_PER_LINE);
            } else {
                for s in 0..samples_now {
                    let sub_end =
                        mcu_start + ((s as u64 + 1) * MCU_CYCLES_PER_LINE) / (samples_now as u64);
                    self.mcu.run(&mut self.hw, sub_end);
                    let sample = self.hw.audio.next_sample();
                    if render_audio {
                        self.mono_buf.push(sample);
                    }
                }
                samples_emitted = target_samples;
            }
        }

        if render_video {
            self.render_frame();
        }

        if render_audio {
            self.mixer.begin_frame(self.mono_buf.len());
            self.mixer.mix_mono(&self.mono_buf, 256);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.z80.reset();
        self.mcu.reset();
        self.hw.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 255]);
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

    fn fast_boot_frames(&self) -> usize {
        36
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DKNG", 2, |io, ver| {
            self.z80.state(io);
            self.mcu.state(io);
            self.hw.work_ram.state(io);
            self.hw.sprite_ram.state(io);
            self.hw.video_ram.state(io);
            self.hw.dma.state(io);
            self.hw.sound_cmd.state(io);
            self.hw.latch_6h.state(io);
            self.hw.vp2.state(io);
            self.hw.sound_irq.state(io);
            self.hw.nmi_mask.state(io);
            self.hw.flip_screen.state(io);
            self.hw.sprite_bank.state(io);
            self.hw.palette_bank.state(io);
            if ver >= 2 {
                self.hw.audio.state(io);
            } else {
                // Legacy v1 fixed-point audio state: consume bytes and re-sync latches cleanly.
                let mut skip = [0u8; 66];
                io.bytes(&mut skip);
                self.hw.audio.reset();
                self.hw.audio.update_triggers(self.hw.latch_6h);
                self.hw.audio.discharge_inv = (self.hw.vp2 & 0x80) == 0;
            }
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.work_ram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dkong_discrete_audio_is_quiet_at_idle_and_active_for_walk_jump_stomp_and_dac() {
        let mut audio = DkongAudioState::default();
        let idle_peak = (0..2048).map(|_| audio.next_sample().unsigned_abs()).max().unwrap_or(0);
        assert!(idle_peak < 32, "expected silent idle in attract, got peak={idle_peak}");

        for &(name, latch) in &[("walk", 0x01u8), ("jump", 0x02u8), ("stomp", 0x04u8)] {
            audio.reset();
            audio.update_triggers(latch);
            let mut peak = 0u16;
            for i in 0..8_820 {
                if i == 2_205 {
                    audio.update_triggers(0);
                }
                peak = peak.max(audio.next_sample().unsigned_abs());
            }
            assert!(peak > 500, "discrete SFX {name} produced too little audio: peak={peak}");
        }

        // DAC tone + Sallen-Key low-pass + decay check.
        audio.reset();
        let mut dac_peak = 0u16;
        for i in 0..2_048 {
            audio.dac_value = if (i / 20) % 2 == 0 { 0xE0 } else { 0x20 };
            dac_peak = dac_peak.max(audio.next_sample().unsigned_abs());
        }
        assert!(dac_peak > 2_000, "DAC path produced too little audio: peak={dac_peak}");
    }
}
