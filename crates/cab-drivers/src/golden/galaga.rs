//! Galaga (`galaga`) arcade board driver with Namco 06xx / 51xx / 54xx HLE.
//!
//! Hardware architecture:
//! - CPUs: Three Zilog Z80 processors (Main, Sub/Motion, and Sound) all clocked at
//!   `3.072 MHz` (`18.432 MHz / 6`), sharing common RAM (`0x8000..=0x9BFF`),
//!   `~60.606061 Hz` frame rate (`264` scanlines x `192` T-states = `50,688` T-states/frame).
//! - Custom ICs (built-in HLE, no external `namco50`-`namco54` MCU ROM archives required):
//!   - Namco 06xx: bus controller clocking Main CPU `/NMI` transfers to 51xx and 54xx.
//!   - Namco 51xx: input, credit counter, and 8-way joystick remapping controller.
//!   - Namco 54xx: 3-channel explosion and noise sound synthesizer.
//!   - Namco 05xx: 16-bit Fibonacci LFSR scrolling starfield generator.
//! - Video: `288 x 224` native (`36 x 28` 8x8 tiles, `Orientation::Rotate90`),
//!   64 hardware 16x16 sprites with 2x width/height expansion, 32-byte color PROM,
//!   256-byte character LUT PROM, and 256-byte sprite LUT PROM.
//! - Audio: 3-voice Namco WSG wavetable synthesizer (`96,000 Hz`) mixed with
//!   Namco 54xx explosion synthesis.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::namco_wsg::{NamcoWsg, decode_namco_32_color_prom};
use super::pacman::pacman_scan_rows;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Galaga hardware.
pub const DRIVER_ID: &str = "galaga";

/// Z80 T-states per scanline (`50,688 / 264 = 192`).
const CYCLES_PER_LINE: u64 = 192;
/// Total scanlines per frame.
const TOTAL_LINES: u64 = 264;
/// Visible scanlines before VBLANK.
const VBLANK_LINE: u64 = 224;
/// Stereo audio frames per video frame at `44,100 Hz`.
const SAMPLES_PER_FRAME: usize = 728;

// Namco 05xx starfield constants (MAME `starfield_05xx.cpp`)
const LFSR_SEED: u16 = 0x7FFF;
const LFSR_HIT_MASK: u16 = 0xFA14;
const LFSR_HIT_VALUE: u16 = 0x7800;
const STARFIELD_X_OFFSET: usize = 16;
const STARFIELD_X_LIMIT: usize = 256 + STARFIELD_X_OFFSET;
const SPEED_X_OFFSET: [i32; 8] = [0, 1, 2, 3, -4, -3, -2, -1];

/// Namco 05xx 16-bit Fibonacci LFSR starfield generator.
#[derive(Clone, Debug)]
struct Starfield05xx {
    enabled: bool,
    lfsr: u16,
    speed_x: u8,
    set_a: u8,
    set_b: u8,
    star_palette: [[u8; 4]; 64],
}

impl Starfield05xx {
    fn new() -> Self {
        // 2-bit R/G with 1000-ohm pulldown, 2-bit B
        const RG_MAP: [u8; 4] = [0, 77, 165, 242];
        const B_MAP: [u8; 4] = [0, 81, 174, 255];
        let mut star_palette = [[0, 0, 0, 0xFF]; 64];
        for (i, slot) in star_palette.iter_mut().enumerate() {
            let r = RG_MAP[i & 3];
            let g = RG_MAP[(i >> 2) & 3];
            let b = B_MAP[(i >> 4) & 3];
            *slot = [r, g, b, 0xFF];
        }
        Self { enabled: false, lfsr: LFSR_SEED, speed_x: 0, set_a: 0, set_b: 2, star_palette }
    }

    fn reset(&mut self) {
        self.enabled = false;
        self.lfsr = LFSR_SEED;
        self.speed_x = 0;
        self.set_a = 0;
        self.set_b = 2;
    }

    #[inline]
    fn next_lfsr(lfsr: u16) -> u16 {
        let bit = (lfsr ^ (lfsr >> 3) ^ (lfsr >> 5) ^ (lfsr >> 10)) & 1;
        (lfsr >> 1) | (bit << 15)
    }

    fn latch_vblank(&mut self, videolatch: u8) {
        self.speed_x = videolatch & 0x07;
        self.set_a = (videolatch >> 3) & 1;
        self.set_b = ((videolatch >> 4) & 1) | 2;
        let on = (videolatch & 0x20) != 0;
        if !on {
            self.lfsr = LFSR_SEED;
        }
        self.enabled = on;
    }

    fn draw(&mut self, rgba: &mut [u8], flip: bool) {
        if !self.enabled {
            return;
        }
        let pre_vis = (22 * 256 + SPEED_X_OFFSET[usize::from(self.speed_x & 7)]) as u32;
        for _ in 0..pre_vis {
            self.lfsr = Self::next_lfsr(self.lfsr);
        }

        for y in 0..224usize {
            let row_ptr = y * 288 * 4;
            for x in STARFIELD_X_OFFSET..(STARFIELD_X_OFFSET + 256) {
                if (self.lfsr & LFSR_HIT_MASK) == LFSR_HIT_VALUE {
                    let star_set = ((((self.lfsr >> 10) & 1) << 1) | ((self.lfsr >> 8) & 1)) as u8;
                    if star_set == self.set_a || star_set == self.set_b {
                        let dx = if flip { x + 64 } else { x };
                        if x < STARFIELD_X_LIMIT && dx < 288 {
                            let mut c = ((self.lfsr >> 5) & 0x07) as u8;
                            c |= ((self.lfsr << 3) & 0x18) as u8;
                            c |= ((self.lfsr << 2) & 0x20) as u8;
                            c = (!c) & 0x3F;
                            let off = row_ptr + dx * 4;
                            rgba[off..off + 4].copy_from_slice(&self.star_palette[usize::from(c)]);
                        }
                    }
                }
                self.lfsr = Self::next_lfsr(self.lfsr);
            }
        }

        let post_vis = 10 * 256;
        for _ in 0..post_vis {
            self.lfsr = Self::next_lfsr(self.lfsr);
        }
    }
}

impl Stateful for Starfield05xx {
    fn state(&mut self, io: &mut StateIo) {
        self.enabled.state(io);
        self.lfsr.state(io);
        self.speed_x.state(io);
        self.set_a.state(io);
        self.set_b.state(io);
    }
}

/// High-level emulation of the Namco 51xx input / credit management MCU.
#[derive(Clone, Debug)]
pub struct Namco51xxHle {
    /// `false` = switch mode (`0x05`), `true` = credit mode (`0x02`).
    credit_mode: bool,
    /// Whether 4-bit raw joystick bits are remapped to 0..=8 direction codes (`0x04`).
    remap_joy: bool,
    /// Remaining parameter bytes expected for command `0x01` (4 coinage bytes).
    coin_args_left: u8,
    /// Coinage table `[c1_per_cred, cred_per_c1, c2_per_cred, cred_per_c2]`.
    coinage: [u8; 4],
    /// Current credit count (`0..=99`).
    credits: u8,
    /// Accumulated coins for chute 1 and chute 2.
    coins: [u8; 2],
    /// Previous `IN1` raw byte for edge detection (active-LOW).
    prev_in1: u8,
    /// Read index within the 3-byte transfer (`0..=2`).
    read_idx: u8,
    /// Cached 3-byte reply prepared at the start of a read sequence.
    reply: [u8; 3],
}

impl Default for Namco51xxHle {
    fn default() -> Self {
        Self::new()
    }
}

impl Namco51xxHle {
    /// Creates a freshly reset Namco 51xx HLE instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            credit_mode: false,
            remap_joy: false,
            coin_args_left: 0,
            coinage: [1, 1, 1, 1],
            credits: 0,
            coins: [0; 2],
            prev_in1: 0xFF,
            read_idx: 0,
            reply: [0xFF, 0xFF, 0xFF],
        }
    }

    /// Resets the 51xx MCU state (triggered by `misclatch` Q3 low).
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Remaps an active-LOW 4-bit joystick nibble (`bit0=U, bit1=R, bit2=D, bit3=L`)
    /// to the Namco 51xx direction code (`0..=7` clockwise from Up, `8` = centered).
    #[must_use]
    pub const fn remap_joystick(raw_active_low: u8) -> u8 {
        let active = (!raw_active_low) & 0x0F;
        match active {
            0x01 => 0, // Up
            0x03 => 1, // Up-Right
            0x02 => 2, // Right
            0x06 => 3, // Down-Right
            0x04 => 4, // Down
            0x0C => 5, // Down-Left
            0x08 => 6, // Left
            0x09 => 7, // Up-Left
            _ => 8,    // Centered / invalid opposing
        }
    }

    /// Receives one command or argument byte written through Namco 06xx.
    pub fn write(&mut self, data: u8) {
        if self.coin_args_left > 0 {
            let idx = (4 - self.coin_args_left) as usize;
            self.coinage[idx] = data;
            self.coin_args_left -= 1;
            return;
        }
        match data & 0x07 {
            0x01 => {
                self.coin_args_left = 4;
            }
            0x02 => {
                self.credit_mode = true;
            }
            0x03 => {
                self.remap_joy = false;
            }
            0x04 => {
                self.remap_joy = true;
            }
            0x05 => {
                self.credit_mode = false;
            }
            _ => {}
        }
    }

    /// Begins a 3-byte read transaction from the 51xx using current active-LOW `in0` and `in1`.
    pub fn begin_read(&mut self, in0: u8, in1: u8) {
        self.read_idx = 0;

        if !self.credit_mode {
            self.reply = [in0, in1, 0x00];
            self.prev_in1 = in1;
            return;
        }

        // Credit mode (`0x02`)
        let falling = self.prev_in1 & !in1; // active-LOW press edges
        self.prev_in1 = in1;

        let free_play = self.coinage[0] == 0;

        // Test switch overrides byte 0 with 0xBB
        if (in1 & 0x80) == 0 {
            self.reply = [0xBB, 0xFF, 0xFF];
            return;
        }

        if !free_play {
            // Coin 1 (IN1 bit 4)
            if (falling & 0x10) != 0 {
                self.coins[0] = self.coins[0].saturating_add(1);
                let needed = self.coinage[0].max(1);
                if self.coins[0] >= needed {
                    self.coins[0] -= needed;
                    let add = self.coinage[1].max(1);
                    self.credits = self.credits.saturating_add(add).min(99);
                }
            }
            // Coin 2 (IN1 bit 5)
            if (falling & 0x20) != 0 {
                self.coins[1] = self.coins[1].saturating_add(1);
                let needed = self.coinage[2].max(1);
                if self.coins[1] >= needed {
                    self.coins[1] -= needed;
                    let add = self.coinage[3].max(1);
                    self.credits = self.credits.saturating_add(add).min(99);
                }
            }
            // Service credit (IN1 bit 6)
            if (falling & 0x40) != 0 {
                self.credits = self.credits.saturating_add(1).min(99);
            }
        } else {
            self.credits = 99;
        }

        // Start 1 (IN1 bit 2) / Start 2 (IN1 bit 3) decrement credits
        if (falling & 0x04) != 0 && self.credits >= 1 {
            self.credits -= 1;
        } else if (falling & 0x08) != 0 && self.credits >= 2 {
            self.credits -= 2;
        }

        let bcd_credits = if free_play && (falling & 0x0C) == 0 {
            0xA0
        } else {
            ((self.credits / 10) << 4) | (self.credits % 10)
        };

        let p1_dir = if self.remap_joy { Self::remap_joystick(in0 & 0x0F) } else { in0 & 0x0F };
        let p2_dir = if self.remap_joy { Self::remap_joystick(in0 >> 4) } else { in0 >> 4 };

        // Bits 4 (held) and 5 (press edge) are active-LOW for fire buttons
        let p1_fire_held = if (in1 & 0x01) == 0 { 0 } else { 0x10 };
        let p1_fire_edge = if (falling & 0x01) != 0 { 0 } else { 0x20 };
        let p2_fire_held = if (in1 & 0x02) == 0 { 0 } else { 0x10 };
        let p2_fire_edge = if (falling & 0x02) != 0 { 0 } else { 0x20 };

        let b1 = 0xC0 | p1_fire_edge | p1_fire_held | (p1_dir & 0x0F);
        let b2 = 0xC0 | p2_fire_edge | p2_fire_held | (p2_dir & 0x0F);
        self.reply = [bcd_credits, b1, b2];
    }

    /// Reads the next byte in the current 3-byte transfer.
    #[must_use]
    pub fn read_next(&mut self) -> u8 {
        let idx = usize::from(self.read_idx.min(2));
        let val = self.reply[idx];
        self.read_idx = (self.read_idx + 1).min(2);
        val
    }
}

impl Stateful for Namco51xxHle {
    fn state(&mut self, io: &mut StateIo) {
        self.credit_mode.state(io);
        self.remap_joy.state(io);
        self.coin_args_left.state(io);
        self.coinage.state(io);
        self.credits.state(io);
        self.coins.state(io);
        self.prev_in1.state(io);
        self.read_idx.state(io);
        self.reply.state(io);
    }
}

/// Galaga 54xx analog constants ported from audited BSD-3-Clause MAME
/// `src/mame/namco/galaga_a.cpp` and `src/devices/sound/disc_flt.hxx`.
const GALAGA_54XX_SAMPLE_RATE: f64 = DEFAULT_SAMPLE_RATE as f64;
const GALAGA_54XX_VREF: f64 = 5.0 * (2_200.0 / (3_300.0 + 2_200.0)); // 2.0 V
const GALAGA_54XX_VP: f64 = 5.0 - 1.5; // OP_AMP_VP_RAIL_OFFSET = 1.5 V
const GALAGA_54XX_VN: f64 = 0.0;
const GALAGA_54XX_DAC_VDATA: f64 = 4.0;
const GALAGA_54XX_DAC_RES: [f64; 4] = [47_000.0, 22_000.0, 10_000.0, 4_700.0];
const GALAGA_54XX_DAC_R: f64 =
    1.0 / (1.0 / 47_000.0 + 1.0 / 22_000.0 + 1.0 / 10_000.0 + 1.0 / 4_700.0);

/// 2nd-order Multiple-Feedback Bandpass Op-Amp Filter (`DISC_OP_AMP_FILTER_IS_BAND_PASS_1M`).
#[derive(Clone, Debug)]
struct GalagaBandpassFilter {
    r1: f64,
    r_total: f64,
    a1: f64,
    a2: f64,
    b0: f64,
    b1: f64,
    b2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl GalagaBandpassFilter {
    fn new(r1_ext: f64, r3: f64, rf: f64, c1: f64, c2: f64) -> Self {
        let r1 = GALAGA_54XX_DAC_R + r1_ext;
        let r_total = 1.0 / (1.0 / r1 + 1.0 / r3);
        let fc = 1.0 / (2.0 * std::f64::consts::PI * (r_total * rf * c1 * c2).sqrt());
        let d = (c1 + c2) / ((rf / r_total) * c1 * c2).sqrt();
        let gain = -(rf / r_total) * (c2 / (c1 + c2));

        let two_over_t = 2.0 * GALAGA_54XX_SAMPLE_RATE;
        let two_over_t2 = two_over_t * two_over_t;
        let wc = two_over_t * (std::f64::consts::PI * fc / GALAGA_54XX_SAMPLE_RATE).tan();
        let wc2 = wc * wc;
        let den = two_over_t2 + d * wc * two_over_t + wc2;

        let a1 = 2.0 * (-two_over_t2 + wc2) / den;
        let a2 = (two_over_t2 - d * wc * two_over_t + wc2) / den;
        let b0_raw = d * wc * two_over_t / den;
        let b0 = b0_raw * gain;
        let b1 = 0.0;
        let b2 = -b0;

        // Idle Millman input when 4-bit DAC outputs 0 V: pre-settled so bandpass
        // has zero startup transient and exact 0 AC output in attract mode.
        let v_idle = ((0.0 - GALAGA_54XX_VREF) / r1) * r_total;
        Self { r1, r_total, a1, a2, b0, b1, b2, x1: v_idle, x2: v_idle, y1: 0.0, y2: 0.0 }
    }

    fn reset(&mut self) {
        let v_idle = ((0.0 - GALAGA_54XX_VREF) / self.r1) * self.r_total;
        self.x1 = v_idle;
        self.x2 = v_idle;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }

    #[inline]
    fn step(&mut self, v_dac: f64) -> f64 {
        let v = ((v_dac - GALAGA_54XX_VREF) / self.r1) * self.r_total;
        let mut v_out = -self.a1 * self.y1 - self.a2 * self.y2
            + self.b0 * v
            + self.b1 * self.x1
            + self.b2 * self.x2
            + GALAGA_54XX_VREF;
        self.x2 = self.x1;
        self.x1 = v;
        self.y2 = self.y1;
        v_out = v_out.clamp(GALAGA_54XX_VN, GALAGA_54XX_VP);
        self.y1 = v_out - GALAGA_54XX_VREF;
        v_out
    }

    #[inline]
    fn is_settled(&self) -> bool {
        let v_idle = ((0.0 - GALAGA_54XX_VREF) / self.r1) * self.r_total;
        (self.x1 - v_idle).abs() < 1e-12
            && (self.x2 - v_idle).abs() < 1e-12
            && self.y1.abs() < 1e-12
            && self.y2.abs() < 1e-12
    }
}

impl Stateful for GalagaBandpassFilter {
    fn state(&mut self, io: &mut StateIo) {
        self.x1.state(io);
        self.x2.state(io);
        self.y1.state(io);
        self.y2.state(io);
    }
}

/// Evaluates the 4-bit R1 ladder DAC (`47k`, `22k`, `10k`, `4.7k` at `4.0 V`).
#[inline]
fn galaga_dac_r1(nibble: u8) -> f64 {
    let mut g_active = 0.0;
    for (bit, &r) in GALAGA_54XX_DAC_RES.iter().enumerate() {
        if ((nibble >> bit) & 1) != 0 {
            g_active += 1.0 / r;
        }
    }
    GALAGA_54XX_DAC_VDATA * GALAGA_54XX_DAC_R * g_active
}

/// High-level emulation of the Namco 54xx 3-channel noise/explosion sound MCU
/// coupled to Galaga's exact 3-channel R1 DAC, 2nd-order MFB bandpass op-amp
/// filters (`167.4 Hz`, `450.5 Hz`, `2521.4 Hz`), and op-amp summing mixer.
#[derive(Clone, Debug)]
pub struct Namco54xxHle {
    /// Active multi-byte parameter command (`0` = none, `3` = Type A, `4` = Type B, `6` = Type C).
    param_cmd: u8,
    param_idx: u8,
    args_left: u8,
    /// Latched command parameters (`3x` -> 4 bytes, `4x` -> 4 bytes, `6x` -> 5 bytes).
    params_a: [u8; 4],
    params_b: [u8; 4],
    params_c: [u8; 5],
    /// Remaining sample countdown per channel (`0` = Type A / OUT0, `1` = Type B / OUT1, `2` = Type C / OUT2).
    ch_timer: [u32; 3],
    ch_dur: [u32; 3],
    ch_vol: [u8; 3],
    /// Per-channel LFSR clock accumulators so each channel steps its noise DAC at its configured rate.
    ch_phase: [u32; 3],
    ch_step: [u32; 3],
    ch_dac: [u8; 3],
    lfsr: u32,
    /// Three PCB bandpass filters:
    /// - `filters[0]`: OUT0 (Type A) -> `GALAGA_CHANL3_SND` (`167.4 Hz`, `R37 = 10k`, deep explosion)
    /// - `filters[1]`: OUT1 (Type B) -> `GALAGA_CHANL2_SND` (`450.5 Hz`, `R36 = 33k`, mid explosion)
    /// - `filters[2]`: OUT2 (Type C) -> `GALAGA_CHANL1_SND` (`2521.4 Hz`, `R21 = 33k`, high hit/noise)
    filters: [GalagaBandpassFilter; 3],
    /// Output coupling capacitor (`C_amp = 0.1 uF` into `100k` load, `tau = 10 ms`).
    v_cap_amp: f64,
}

impl Default for Namco54xxHle {
    fn default() -> Self {
        Self::new()
    }
}

impl Namco54xxHle {
    /// Creates a freshly reset Namco 54xx HLE synthesizer with exact Galaga PCB filters.
    #[must_use]
    pub fn new() -> Self {
        Self {
            param_cmd: 0,
            param_idx: 0,
            args_left: 0,
            params_a: [0x10, 0x0F, 0x20, 0x08],
            params_b: [0x0C, 0x0F, 0x18, 0x0C],
            params_c: [0x06, 0x0F, 0x10, 0x08, 0x04],
            ch_timer: [0; 3],
            ch_dur: [
                DEFAULT_SAMPLE_RATE / 2,
                (DEFAULT_SAMPLE_RATE * 2) / 3,
                DEFAULT_SAMPLE_RATE / 4,
            ],
            ch_vol: [15, 15, 12],
            ch_phase: [0; 3],
            // Default LFSR step rates in 16.16 fixed point (steps per 44.1 kHz sample).
            // Type A ~4 kHz, Type B ~6 kHz, Type C ~12 kHz for crisp energy across each filter band.
            ch_step: [6_000, 9_000, 18_000],
            ch_dac: [0; 3],
            lfsr: 0x1_FFFF,
            filters: [
                // OUT0 -> GALAGA_CHANL3_SND: r1 = R_dac + 150k, r3 = 22k, rF = 470k, c1 = c2 = 0.01uF
                GalagaBandpassFilter::new(150_000.0, 22_000.0, 470_000.0, 0.01e-6, 0.01e-6),
                // OUT1 -> GALAGA_CHANL2_SND: r1 = R_dac + 47k, r3 = 10k, rF = 150k, c1 = c2 = 0.01uF
                GalagaBandpassFilter::new(47_000.0, 10_000.0, 150_000.0, 0.01e-6, 0.01e-6),
                // OUT2 -> GALAGA_CHANL1_SND: r1 = R_dac + 100k, r3 = 22k, rF = 220k, c1 = c2 = 0.001uF
                GalagaBandpassFilter::new(100_000.0, 22_000.0, 220_000.0, 0.001e-6, 0.001e-6),
            ],
            v_cap_amp: 0.0,
        }
    }

    /// Resets the 54xx sound state and analog filter capacitors.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn apply_type_a_params(&mut self) {
        // Use latched 4-byte command 0x3x parameters to shape rate and decay within valid bounds.
        let p0 = u32::from(self.params_a[0].max(1));
        let p2 = u32::from(self.params_a[2].max(1));
        self.ch_step[0] = (48_000 / p0.clamp(2, 24)).clamp(2_000, 24_000);
        self.ch_dur[0] = ((DEFAULT_SAMPLE_RATE / 4) + p2 * 420)
            .clamp(DEFAULT_SAMPLE_RATE / 5, DEFAULT_SAMPLE_RATE);
    }

    fn apply_type_b_params(&mut self) {
        let p0 = u32::from(self.params_b[0].max(1));
        let p2 = u32::from(self.params_b[2].max(1));
        self.ch_step[1] = (64_000 / p0.clamp(2, 24)).clamp(3_000, 32_000);
        self.ch_dur[1] = ((DEFAULT_SAMPLE_RATE / 3) + p2 * 520)
            .clamp(DEFAULT_SAMPLE_RATE / 4, (DEFAULT_SAMPLE_RATE * 5) / 4);
    }

    fn apply_type_c_params(&mut self) {
        let p0 = u32::from(self.params_c[0].max(1));
        let p2 = u32::from(self.params_c[2].max(1));
        self.ch_step[2] = (96_000 / p0.clamp(1, 20)).clamp(6_000, 48_000);
        self.ch_dur[2] = ((DEFAULT_SAMPLE_RATE / 8) + p2 * 260)
            .clamp(DEFAULT_SAMPLE_RATE / 10, (DEFAULT_SAMPLE_RATE * 3) / 4);
    }

    /// Processes a command or parameter byte written through Namco 06xx.
    pub fn write(&mut self, data: u8) {
        if self.args_left > 0 {
            let idx = usize::from(self.param_idx);
            match self.param_cmd {
                0x3 if idx < self.params_a.len() => self.params_a[idx] = data,
                0x4 if idx < self.params_b.len() => self.params_b[idx] = data,
                0x6 if idx < self.params_c.len() => self.params_c[idx] = data,
                _ => {}
            }
            self.param_idx = self.param_idx.saturating_add(1);
            self.args_left -= 1;
            if self.args_left == 0 {
                match self.param_cmd {
                    0x3 => self.apply_type_a_params(),
                    0x4 => self.apply_type_b_params(),
                    0x6 => self.apply_type_c_params(),
                    _ => {}
                }
                self.param_cmd = 0;
                self.param_idx = 0;
            }
            return;
        }
        match data >> 4 {
            0x1 => {
                // Trigger sound type A (OUT0 -> 167.4 Hz deep explosion)
                let vol_hint = data & 0x0F;
                self.ch_vol[0] = if vol_hint == 0 { 15 } else { vol_hint.max(6) };
                self.ch_timer[0] = self.ch_dur[0];
            }
            0x2 => {
                // Trigger sound type B (OUT1 -> 450.5 Hz mid explosion)
                let vol_hint = data & 0x0F;
                self.ch_vol[1] = if vol_hint == 0 { 15 } else { vol_hint.max(6) };
                self.ch_timer[1] = self.ch_dur[1];
            }
            0x3 => {
                self.param_cmd = 0x3;
                self.param_idx = 0;
                self.args_left = 4;
            }
            0x4 => {
                self.param_cmd = 0x4;
                self.param_idx = 0;
                self.args_left = 4;
            }
            0x5 => {
                // Trigger sound type C (OUT2 -> 2521.4 Hz high noise/hit burst)
                if self.ch_vol[2] == 0 {
                    self.ch_vol[2] = 12;
                }
                self.ch_timer[2] = self.ch_dur[2];
            }
            0x6 => {
                self.param_cmd = 0x6;
                self.param_idx = 0;
                self.args_left = 5;
            }
            0x7 => {
                self.ch_vol[2] = data & 0x0F;
                if self.ch_vol[2] == 0 {
                    self.ch_timer[2] = 0;
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn clock_lfsr(&mut self) -> u8 {
        let fb = ((self.lfsr ^ (self.lfsr >> 3)) & 1) << 16;
        self.lfsr = (self.lfsr >> 1) | fb;
        if self.lfsr == 0 {
            self.lfsr = 1;
        }
        (self.lfsr & 1) as u8
    }

    /// Adds synthesized 54xx explosion/noise samples into `dst`.
    pub fn mix_mono(&mut self, dst: &mut [i16]) {
        // Fast path: when all 3 channels are idle and analog filters + coupling cap
        // are completely settled, produce exact zero with zero attract-mode noise.
        if self.ch_timer == [0, 0, 0]
            && self.v_cap_amp.abs() < 1e-12
            && self.filters.iter().all(GalagaBandpassFilter::is_settled)
        {
            return;
        }

        // `cAmp = 0.1 uF` into `100k` load (`dst_mixer` in MAME `disc_mth.hxx`).
        let exp_c_amp = 1.0 - (-1.0 / (100_000.0 * 0.1e-6 * GALAGA_54XX_SAMPLE_RATE)).exp();
        // MAME `galaga_final_mixer`: gain = 40800, routed at 0.90 to speaker (`galaga.cpp`).
        let out_gain = 40_800.0 * 0.90;

        for slot in dst.iter_mut() {
            for ch in 0..3 {
                if self.ch_timer[ch] > 0 {
                    self.ch_phase[ch] = self.ch_phase[ch].wrapping_add(self.ch_step[ch]);
                    if self.ch_phase[ch] >= 65_536 {
                        self.ch_phase[ch] &= 0xFFFF;
                        let bit = self.clock_lfsr();
                        let dur = self.ch_dur[ch].max(1) as f64;
                        let rem = self.ch_timer[ch] as f64 / dur;
                        // Smooth exponential-like amplitude decay across the 4-bit DAC (`0..=15`)
                        let env = rem * rem;
                        let level =
                            ((f64::from(self.ch_vol[ch]) * env).round() as i32).clamp(0, 15) as u8;
                        self.ch_dac[ch] = if bit != 0 { level } else { 0 };
                    }
                    self.ch_timer[ch] -= 1;
                    if self.ch_timer[ch] == 0 {
                        self.ch_dac[ch] = 0;
                    }
                } else {
                    self.ch_dac[ch] = 0;
                }
            }

            // Drive the three exact 4-bit R1 ladder DACs into the three MFB bandpass filters:
            // filters[0] = GALAGA_CHANL3_SND (OUT0, R37 = 10k)
            // filters[1] = GALAGA_CHANL2_SND (OUT1, R36 = 33k)
            // filters[2] = GALAGA_CHANL1_SND (OUT2, R21 = 33k)
            let v_ch3 = self.filters[0].step(galaga_dac_r1(self.ch_dac[0]));
            let v_ch2 = self.filters[1].step(galaga_dac_r1(self.ch_dac[1]));
            let v_ch1 = self.filters[2].step(galaga_dac_r1(self.ch_dac[2]));

            // `galaga_final_mixer`: DISC_MIXER_IS_OP_AMP (`r = {33k, 33k, 10k}`, `rF = 3.3k`)
            let i_sum = (GALAGA_54XX_VREF - v_ch1) / 33_000.0
                + (GALAGA_54XX_VREF - v_ch2) / 33_000.0
                + (GALAGA_54XX_VREF - v_ch3) / 10_000.0;
            let mut v = i_sum * 3_300.0;
            self.v_cap_amp += (v - self.v_cap_amp) * exp_c_amp;
            v -= self.v_cap_amp;

            let sample = (v * out_gain).round().clamp(-32_768.0, 32_767.0) as i32;
            let mixed = (i32::from(*slot) + sample).clamp(-32_768, 32_767) as i16;
            *slot = mixed;
        }

        if self.ch_timer == [0, 0, 0]
            && self.v_cap_amp.abs() < 1e-12
            && self.filters.iter().all(GalagaBandpassFilter::is_settled)
        {
            self.v_cap_amp = 0.0;
            for f in &mut self.filters {
                f.reset();
            }
        }
    }
}

impl Stateful for Namco54xxHle {
    fn state(&mut self, io: &mut StateIo) {
        self.param_cmd.state(io);
        self.param_idx.state(io);
        self.args_left.state(io);
        self.params_a.state(io);
        self.params_b.state(io);
        self.params_c.state(io);
        self.ch_timer.state(io);
        self.ch_dur.state(io);
        self.ch_vol.state(io);
        self.ch_phase.state(io);
        self.ch_step.state(io);
        self.ch_dac.state(io);
        self.lfsr.state(io);
        self.filters[0].state(io);
        self.filters[1].state(io);
        self.filters[2].state(io);
        self.v_cap_amp.state(io);
    }
}

/// Namco 06xx bus controller bridging Main Z80 and the 51xx/54xx custom chips.
#[derive(Clone, Debug)]
struct Namco06xx {
    control: u8,
    nmi_countdown: u32,
    nmi_period: u32,
    nmi_active: bool,
}

impl Namco06xx {
    fn new() -> Self {
        Self { control: 0x10, nmi_countdown: 0, nmi_period: 0, nmi_active: false }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn write_ctrl(&mut self, data: u8, n51: &mut Namco51xxHle, in0: u8, in1: u8) {
        self.control = data;
        let shifts = (data & 0xE0) >> 5;
        if shifts == 0 {
            self.nmi_active = false;
            self.nmi_countdown = 0;
            self.nmi_period = 0;
        } else {
            let period = 64u32 << shifts;
            self.nmi_period = period;
            // For reads, start the 51xx 3-byte reply and give a 2-period stretch before first NMI.
            if (data & 0x10) != 0 {
                if (data & 0x01) != 0 {
                    n51.begin_read(in0, in1);
                }
                self.nmi_countdown = period * 2;
            } else {
                self.nmi_countdown = period;
            }
            self.nmi_active = true;
        }
    }

    fn read_data(&self, n51: &mut Namco51xxHle) -> u8 {
        if (self.control & 0x10) == 0 {
            return 0x00;
        }
        let mut res = 0xFF;
        if (self.control & 0x01) != 0 {
            res &= n51.read_next();
        }
        res
    }

    fn write_data(&self, data: u8, n51: &mut Namco51xxHle, n54: &mut Namco54xxHle) {
        if (self.control & 0x10) != 0 {
            return;
        }
        if (self.control & 0x01) != 0 {
            n51.write(data);
        }
        if (self.control & 0x08) != 0 {
            n54.write(data);
        }
    }

    /// Advances the 06xx timer by `cycles` Z80 T-states and returns `true` if a Main CPU NMI fires.
    fn tick(&mut self, cycles: u32) -> bool {
        if !self.nmi_active || self.nmi_period == 0 {
            return false;
        }
        if cycles >= self.nmi_countdown {
            let rem = cycles - self.nmi_countdown;
            self.nmi_countdown = self.nmi_period - (rem % self.nmi_period);
            true
        } else {
            self.nmi_countdown -= cycles;
            false
        }
    }
}

impl Stateful for Namco06xx {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.nmi_countdown.state(io);
        self.nmi_period.state(io);
        self.nmi_active.state(io);
    }
}

/// Decodes Galaga's `gfx1` (8x8 characters) and `gfx2` (16x16 sprites).
fn decode_galaga_gfx(gfx1: &[u8], gfx2: &[u8]) -> (Vec<[u8; 64]>, Vec<[u8; 256]>) {
    let tile_count = (gfx1.len() / 16).max(256);
    let mut tiles = vec![[0u8; 64]; tile_count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 16;
        if base + 16 > gfx1.len() {
            break;
        }
        for y in 0..8usize {
            let b_left = gfx1[base + 8 + y];
            let b_right = gfx1[base + y];
            for bx in 0..4usize {
                let p0 = (b_left >> (7 - bx)) & 1;
                let p1 = (b_left >> (3 - bx)) & 1;
                tile[y * 8 + bx] = (p0 << 1) | p1;

                let q0 = (b_right >> (7 - bx)) & 1;
                let q1 = (b_right >> (3 - bx)) & 1;
                tile[y * 8 + 4 + bx] = (q0 << 1) | q1;
            }
        }
    }

    let spr_count = (gfx2.len() / 64).max(128);
    let mut sprites = vec![[0u8; 256]; spr_count];
    const X_OFF: [usize; 4] = [0, 8, 16, 24];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 64;
        if base + 64 > gfx2.len() {
            break;
        }
        for y in 0..16usize {
            let row_off = if y < 8 { y } else { 32 + (y - 8) };
            for (chunk, &xo) in X_OFF.iter().enumerate() {
                let byte = gfx2[base + row_off + xo];
                for bx in 0..4usize {
                    let p0 = (byte >> (7 - bx)) & 1;
                    let p1 = (byte >> (3 - bx)) & 1;
                    sprite[y * 16 + chunk * 4 + bx] = (p0 << 1) | p1;
                }
            }
        }
    }

    (tiles, sprites)
}

/// Shared memory and custom-chip state accessed by all three Galaga Z80 CPUs.
struct GalagaShared {
    videoram: [u8; 0x0800],
    ram1: [u8; 0x0400],
    ram2: [u8; 0x0400],
    ram3: [u8; 0x0400],
    wsg: NamcoWsg,
    n06: Namco06xx,
    n51: Namco51xxHle,
    n54: Namco54xxHle,
    main_irq_mask: bool,
    main_irq_pending: bool,
    sub_irq_mask: bool,
    sub_irq_pending: bool,
    sub2_nmi_mask: bool,
    sub_reset_n: bool,
    sub_reset_edge: bool,
    videolatch: u8,
    flip_screen: bool,
    in0: u8,
    in1: u8,
    dswa: u8,
    dswb: u8,
}

impl Stateful for GalagaShared {
    fn state(&mut self, io: &mut StateIo) {
        self.videoram.state(io);
        self.ram1.state(io);
        self.ram2.state(io);
        self.ram3.state(io);
        self.wsg.state(io);
        self.n06.state(io);
        self.n51.state(io);
        self.n54.state(io);
        self.main_irq_mask.state(io);
        self.main_irq_pending.state(io);
        self.sub_irq_mask.state(io);
        self.sub_irq_pending.state(io);
        self.sub2_nmi_mask.state(io);
        self.sub_reset_n.state(io);
        self.sub_reset_edge.state(io);
        self.videolatch.state(io);
        self.flip_screen.state(io);
    }
}

struct GalagaCpuBus<'a> {
    cpu_idx: usize,
    rom: &'a [u8],
    shared: &'a mut GalagaShared,
}

impl Bus for GalagaCpuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6800..=0x6807 => {
                let off = address & 7;
                let bit0 = (self.shared.dswb >> off) & 1;
                let bit1 = (self.shared.dswa >> off) & 1;
                bit0 | (bit1 << 1)
            }
            0x7000..=0x70FF => self.shared.n06.read_data(&mut self.shared.n51),
            0x7100 => self.shared.n06.control,
            0x8000..=0x87FF => self.shared.videoram[usize::from(address - 0x8000)],
            0x8800..=0x8BFF => self.shared.ram1[usize::from(address - 0x8800)],
            0x9000..=0x93FF => self.shared.ram2[usize::from(address - 0x9000)],
            0x9800..=0x9BFF => self.shared.ram3[usize::from(address - 0x9800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x6800..=0x681F => {
                self.shared.wsg.write_reg(usize::from(address - 0x6800), value);
            }
            0x6820..=0x6827 => {
                let bit = (value & 1) != 0;
                match address & 7 {
                    0 => {
                        self.shared.main_irq_mask = bit;
                        if !bit {
                            self.shared.main_irq_pending = false;
                        }
                    }
                    1 => {
                        self.shared.sub_irq_mask = bit;
                        if !bit {
                            self.shared.sub_irq_pending = false;
                        }
                    }
                    2 => {
                        // Active-LOW NMI mask (0 enables sound CPU NMI)
                        self.shared.sub2_nmi_mask = !bit;
                    }
                    3 => {
                        let prev = self.shared.sub_reset_n;
                        self.shared.sub_reset_n = bit;
                        if !bit {
                            self.shared.n51.reset();
                            self.shared.n54.reset();
                        } else if !prev {
                            self.shared.sub_reset_edge = true;
                        }
                    }
                    _ => {}
                }
            }
            0x6830 => {} // watchdog
            0x7000..=0x70FF => {
                self.shared.n06.write_data(value, &mut self.shared.n51, &mut self.shared.n54);
            }
            0x7100 => {
                self.shared.n06.write_ctrl(
                    value,
                    &mut self.shared.n51,
                    self.shared.in0,
                    self.shared.in1,
                );
            }
            0x8000..=0x87FF => self.shared.videoram[usize::from(address - 0x8000)] = value,
            0x8800..=0x8BFF => self.shared.ram1[usize::from(address - 0x8800)] = value,
            0x9000..=0x93FF => self.shared.ram2[usize::from(address - 0x9000)] = value,
            0x9800..=0x9BFF => self.shared.ram3[usize::from(address - 0x9800)] = value,
            0xA000..=0xA007 => {
                let bit_idx = (address & 7) as u8;
                if (value & 1) != 0 {
                    self.shared.videolatch |= 1 << bit_idx;
                } else {
                    self.shared.videolatch &= !(1 << bit_idx);
                }
                if bit_idx == 7 {
                    self.shared.flip_screen = (value & 1) != 0;
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        match self.cpu_idx {
            0 => self.shared.main_irq_pending,
            1 => self.shared.sub_irq_pending,
            _ => false,
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        match self.cpu_idx {
            0 => self.shared.main_irq_pending = false,
            1 => self.shared.sub_irq_pending = false,
            _ => {}
        }
        0xFF
    }
}

/// Galaga (`galaga`) 3-CPU arcade board driver.
pub struct GalagaDriver {
    desc: &'static RomSetDesc,
    rom_main: Vec<u8>,
    rom_sub: Vec<u8>,
    rom_sub2: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette_32: [[u8; 4]; 32],
    char_lut: [u8; 256],
    sprite_lut: [u8; 256],
    main_cpu: Cpu,
    sub_cpu: Cpu,
    sub2_cpu: Cpu,
    shared: GalagaShared,
    starfield: Starfield05xx,
    fb: Framebuffer,
    mixer: AudioMixer,
    scratch_mono: Vec<i16>,
    config: DriverConfig,
}

impl GalagaDriver {
    /// Creates a new Galaga driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_main = rom_set.require_region("maincpu")?.to_vec();
        let rom_sub = rom_set.require_region("sub")?.to_vec();
        let rom_sub2 = rom_set.require_region("sub2")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let proms = rom_set.require_region("proms")?;
        let namco = rom_set.require_region("namco")?;

        let (tiles, sprites) = decode_galaga_gfx(gfx1, gfx2);
        let palette_32 = decode_namco_32_color_prom(proms);
        let mut char_lut = [0x1Fu8; 256];
        let mut sprite_lut = [0x0Fu8; 256];
        if proms.len() >= 32 + 256 {
            for (dst, &src) in char_lut.iter_mut().zip(&proms[32..32 + 256]) {
                *dst = (src & 0x0F) | 0x10;
            }
        }
        if proms.len() >= 32 + 512 {
            for (dst, &src) in sprite_lut.iter_mut().zip(&proms[288..288 + 256]) {
                *dst = src & 0x0F;
            }
        }

        let shared = GalagaShared {
            videoram: [0; 0x0800],
            ram1: [0; 0x0400],
            ram2: [0; 0x0400],
            ram3: [0; 0x0400],
            wsg: NamcoWsg::new(namco),
            n06: Namco06xx::new(),
            n51: Namco51xxHle::new(),
            n54: Namco54xxHle::new(),
            main_irq_mask: false,
            main_irq_pending: false,
            sub_irq_mask: false,
            sub_irq_pending: false,
            sub2_nmi_mask: false,
            sub_reset_n: false,
            sub_reset_edge: false,
            videolatch: 0,
            flip_screen: false,
            in0: 0xFF,
            in1: 0xFF,
            dswa: 0xF7,
            dswb: 0x97,
        };

        Ok(Self {
            desc: rom_set.desc,
            rom_main,
            rom_sub,
            rom_sub2,
            tiles,
            sprites,
            palette_32,
            char_lut,
            sprite_lut,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            sub2_cpu: crate::z80::power_on(),
            shared,
            starfield: Starfield05xx::new(),
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            scratch_mono: vec![0; SAMPLES_PER_FRAME],
            config: *config,
        })
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // Active-LOW IN0: bit1=P1 RIGHT, bit3=P1 LEFT, bit5=P2 RIGHT, bit7=P2 LEFT
        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x08;
        }
        if p2.has(ArcadePad::UP) {
            in0 &= !0x10;
        }
        if p2.has(ArcadePad::RIGHT) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::DOWN) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::LEFT) {
            in0 &= !0x80;
        }

        // Active-LOW IN1: 0=P1 BTN1, 1=P2 BTN1, 2=START1, 3=START2, 4=COIN1, 5=COIN2, 6=SVC, 7=TEST
        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x40;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x80;
        }

        // Factory defaults:
        // DSWA: Easy (0x03), Demo sounds ON (0x00), Freeze OFF (0x10), Rack Test OFF (0x20), Upright (0x80) => 0xF7
        // DSWB: 1C/1C (0x07), Bonus 20K/70K (0x10), 3 fighters (0x80) => 0x97
        let dswa = if self.config.dip_a != 0 { self.config.dip_a } else { 0xF7 };
        let mut dswb = if self.config.dip_b != 0 { self.config.dip_b } else { 0x97 };
        if self.config.free_play {
            dswb &= !0x07;
        }

        self.shared.in0 = in0;
        self.shared.in1 = in1;
        self.shared.dswa = dswa;
        self.shared.dswb = dswb;
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        // 1. Clear to opaque black
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }

        // 2. Namco 05xx starfield
        self.starfield.draw(rgba, self.shared.flip_screen);

        // 3. Hardware sprites (64 entries at ram1/ram2/ram3[0x380..0x400])
        let spr1 = &self.shared.ram1[0x380..0x400];
        let spr2 = &self.shared.ram2[0x380..0x400];
        let spr3 = &self.shared.ram3[0x380..0x400];
        let flip = self.shared.flip_screen;

        const GFX_OFFS: [[usize; 2]; 2] = [[0, 1], [2, 3]];

        for offs in (0..0x80usize).step_by(2) {
            let sprite_base = usize::from(spr1[offs] & 0x7F);
            let color = usize::from(spr1[offs + 1] & 0x3F);
            let sx = i32::from(spr2[offs + 1]) - 40 + 0x100 * i32::from(spr3[offs + 1] & 3);
            let mut sy = 256 - i32::from(spr2[offs]) + 1;
            let mut fx = (spr3[offs] & 0x01) != 0;
            let mut fy = (spr3[offs] & 0x02) != 0;
            let sizex = usize::from((spr3[offs] & 0x04) >> 2);
            let sizey = usize::from((spr3[offs] & 0x08) >> 3);

            sy -= 16 * (sizey as i32);
            sy = (sy & 0xFF) - 32;

            if flip {
                fx = !fx;
                fy = !fy;
            }

            let lut_base = color * 4;
            for ty_tile in 0..=sizey {
                for tx_tile in 0..=sizex {
                    let sub_y = ty_tile ^ (sizey * usize::from(fy));
                    let sub_x = tx_tile ^ (sizex * usize::from(fx));
                    let code = (sprite_base + GFX_OFFS[sub_y][sub_x]) % self.sprites.len();
                    let spr = &self.sprites[code];
                    let base_x = sx + 16 * (tx_tile as i32);
                    let base_y = sy + 16 * (ty_tile as i32);

                    for py in 0..16usize {
                        let dy = base_y + py as i32;
                        if !(0..224).contains(&dy) {
                            continue;
                        }
                        let src_y = if fy { 15 - py } else { py };
                        let row_ptr = (dy as usize) * 288 * 4;
                        for px_i in 0..16usize {
                            let dx = base_x + px_i as i32;
                            if !(0..288).contains(&dx) {
                                continue;
                            }
                            let src_x = if fx { 15 - px_i } else { px_i };
                            let pen = usize::from(spr[src_y * 16 + src_x]);
                            let pal_idx = usize::from(self.sprite_lut[lut_base + pen]);
                            if pal_idx == 0x0F {
                                continue;
                            }
                            let off = row_ptr + (dx as usize) * 4;
                            rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                        }
                    }
                }
            }
        }

        // 4. Foreground 36x28 tilemap (color pen 0x1F is transparent)
        for row in 0..28usize {
            for col in 0..36usize {
                let offs = pacman_scan_rows(col, row);
                let code =
                    usize::from(self.shared.videoram[offs] & 0x7F) | if flip { 0x80 } else { 0 };
                let color = usize::from(self.shared.videoram[offs + 0x400] & 0x3F);
                let tile = &self.tiles[code % self.tiles.len()];
                let lut_base = color * 4;

                let dst_col = if flip { 35 - col } else { col };
                let dst_row = if flip { 27 - row } else { row };

                for ty in 0..8usize {
                    let sy = dst_row * 8 + if flip { 7 - ty } else { ty };
                    let row_ptr = sy * 288 * 4;
                    for tx in 0..8usize {
                        let sx = dst_col * 8 + tx;
                        let pen = usize::from(tile[ty * 8 + tx]);
                        let pal_idx = usize::from(self.char_lut[lut_base + pen]);
                        if pal_idx == 0x1F {
                            continue;
                        }
                        let off = row_ptr + sx * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette_32[pal_idx]);
                    }
                }
            }
        }
    }
}

/// Registry constructor for [`GalagaDriver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GalagaDriver::new(rom_set, config)?))
}

impl ArcadeDriver for GalagaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Galaga (3x Z80 @ 3.072 MHz, Namco WSG + 06xx/51xx/54xx HLE, 288x224 Rotate90)"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let slice_cycles = (CYCLES_PER_LINE * speed) / 100;

        for line in 0..TOTAL_LINES {
            // 1. Main CPU slice
            // Targets fall on the board's clock (see `pacman`), not where the CPU's last run ended.
            let main_target = (self.main_cpu.cycles() / slice_cycles + 1) * slice_cycles;
            {
                let mut bus =
                    GalagaCpuBus { cpu_idx: 0, rom: &self.rom_main, shared: &mut self.shared };
                self.main_cpu.run(&mut bus, main_target);
            }

            // Handle sub/sound CPU reset release edge from `0x6823`
            if self.shared.sub_reset_edge {
                self.shared.sub_reset_edge = false;
                self.sub_cpu.reset();
                self.sub2_cpu.reset();
            }

            // Advance Namco 06xx timer -> pulse Main CPU NMI when active
            if self.shared.n06.tick(slice_cycles as u32) {
                self.main_cpu.nmi();
            }

            // 2. Sub CPU and Sound CPU slices (only while released from reset)
            if self.shared.sub_reset_n {
                let sub_target = (self.sub_cpu.cycles() / slice_cycles + 1) * slice_cycles;
                {
                    let mut bus =
                        GalagaCpuBus { cpu_idx: 1, rom: &self.rom_sub, shared: &mut self.shared };
                    self.sub_cpu.run(&mut bus, sub_target);
                }

                let sub2_target = (self.sub2_cpu.cycles() / slice_cycles + 1) * slice_cycles;
                {
                    let mut bus =
                        GalagaCpuBus { cpu_idx: 2, rom: &self.rom_sub2, shared: &mut self.shared };
                    self.sub2_cpu.run(&mut bus, sub2_target);
                }
            }

            // Sound CPU NMI at scanlines 64 and 192 when unmasked
            if (line == 64 || line == 192) && self.shared.sub_reset_n && self.shared.sub2_nmi_mask {
                self.sub2_cpu.nmi();
            }

            // VBLANK at scanline 224
            if line == VBLANK_LINE {
                self.starfield.latch_vblank(self.shared.videolatch);
                if self.shared.main_irq_mask {
                    self.shared.main_irq_pending = true;
                }
                if self.shared.sub_reset_n && self.shared.sub_irq_mask {
                    self.shared.sub_irq_pending = true;
                }
            }
        }

        if render_video {
            self.render_video();
        }

        if render_audio {
            self.shared.wsg.render_mono(DEFAULT_SAMPLE_RATE, &mut self.scratch_mono);
            self.shared.n54.mix_mono(&mut self.scratch_mono);
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.mixer.mix_mono(&self.scratch_mono, 256);
            let _ = self.mixer.finish_frame(true);
        } else {
            self.shared.wsg.render_mono(DEFAULT_SAMPLE_RATE, &mut self.scratch_mono);
            self.shared.n54.mix_mono(&mut self.scratch_mono);
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.sub_cpu = crate::z80::power_on();
        self.sub2_cpu = crate::z80::power_on();
        self.shared.videoram.fill(0);
        self.shared.ram1.fill(0);
        self.shared.ram2.fill(0);
        self.shared.ram3.fill(0);
        self.shared.wsg.reset(true);
        self.shared.n06.reset();
        self.shared.n51.reset();
        self.shared.n54.reset();
        self.shared.main_irq_mask = false;
        self.shared.main_irq_pending = false;
        self.shared.sub_irq_mask = false;
        self.shared.sub_irq_pending = false;
        self.shared.sub2_nmi_mask = false;
        self.shared.sub_reset_n = false;
        self.shared.sub_reset_edge = false;
        self.shared.videolatch = 0;
        self.shared.flip_screen = false;
        self.starfield.reset();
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

    fn fast_boot_frames(&self) -> usize {
        1020
    }

    fn state(&mut self, io: &mut StateIo) {
        self.main_cpu.state(io);
        self.sub_cpu.state(io);
        self.sub2_cpu.state(io);
        self.shared.state(io);
        self.starfield.state(io);
        self.mixer.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.ram1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namco_54xx_bandpass_filters_are_silent_at_idle_and_active_per_channel() {
        let mut n54 = Namco54xxHle::new();
        let mut idle = [0i16; 1024];
        n54.mix_mono(&mut idle);
        assert!(idle.iter().all(|&s| s == 0), "idle 54xx must produce exact silence");

        for (cmd, label) in
            [(0x10u8, "type A (167 Hz)"), (0x20, "type B (450 Hz)"), (0x50, "type C (2521 Hz)")]
        {
            let mut ch = Namco54xxHle::new();
            ch.write(cmd);
            let mut buf = [0i16; 4096];
            ch.mix_mono(&mut buf);
            let peak = buf.iter().map(|&s| s.unsigned_abs()).max().unwrap_or(0);
            assert!(peak > 500, "54xx {label} expected audible bandpass output, got peak {peak}");
        }

        // Verify deterministic savestate roundtrip mid-explosion
        let mut a = Namco54xxHle::new();
        a.write(0x30);
        for b in [0x08, 0x0F, 0x18, 0x08] {
            a.write(b);
        }
        a.write(0x10);
        let mut warmup = [0i16; 512];
        a.mix_mono(&mut warmup);

        let mut writer = StateIo::save();
        a.state(&mut writer);
        let snap = writer.into_bytes();

        let mut b = Namco54xxHle::new();
        let mut reader = StateIo::load(snap);
        b.state(&mut reader);

        let mut out_a = [0i16; 1024];
        let mut out_b = [0i16; 1024];
        a.mix_mono(&mut out_a);
        b.mix_mono(&mut out_b);
        assert_eq!(out_a, out_b, "54xx savestate reload must reproduce bit-exact samples");
    }
}
