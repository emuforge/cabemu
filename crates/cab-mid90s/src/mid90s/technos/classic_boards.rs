//! Early Technos Japan arcade board family drivers (Wave 3B Track 3E):
//!
//! 1. `technos_battlane` (`battlane.cpp`): Battle Lane! Vol. 5 (3 sets) -
//!    Dual MC6809E @ `1.5 MHz`, YM3526 (OPL) @ `3 MHz`, `240 x 256` Rotate90 @ 60 Hz.
//! 2. `technos_bogeyman` (`bogeyman.cpp`): Bogey Manor (1 set) -
//!    MOS 6502 @ `1.5 MHz`, Dual YM2149 @ `1.5 MHz`, `256 x 240` Rotate180 @ ~57.44 Hz.
//! 3. `technos_tagteam` (`tagteam.cpp`): The Big Pro Wrestling! / Tag Team Wrestling (3 sets) -
//!    Dual MOS 6502 (`1.5 MHz` / `1 MHz`), Dual AY-3-8910 + 8-bit DAC, `256 x 240` Rotate270 @ ~57.44 Hz.
//! 4. `technos_mystston` (`mystston.cpp`): Mysterious Stones (3 sets) -
//!    MOS 6502 @ `1.5 MHz`, Dual AY-3-8910 @ `1.5 MHz`, `256 x 240` Rotate270 @ ~57.44 Hz.
//! 5. `technos_dogfgt` (`dogfgt.cpp`): Acrobatic Dog-Fight (3 sets) -
//!    Dual MOS 6502 @ `1.5 MHz`, Dual YM2149 @ `1.5 MHz`, 3bpp bitmap + BG + sprites, `256 x 240` Horizontal.
//! 6. `technos_ssozumo` (`ssozumo.cpp`): Syusse Oozumou (1 set) -
//!    Dual MOS 6502 (`1.5 MHz` / `975 kHz`), Dual YM2149 + 8-bit DAC, `256 x 240` Rotate270 @ ~57.44 Hz.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::SSG;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant, flag as flag6502};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809, cc as cc6809};
use forge_opl::{OPL_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, CLOCKS_PER_STEP, Chip as PsgChip, Ym2149};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::classic_roms::{
    DRIVER_BATTLANE, DRIVER_BOGEYMAN, DRIVER_DOGFGT, DRIVER_MYSTSTON, DRIVER_SSOZUMO,
    DRIVER_TAGTEAM, ROM_SETS,
};
use super::common::{
    GfxLayout, SoundLatch, blit_tile, decode_gfx_count, pal3bit, player_dirs, state_palette,
};

/// 12 MHz / 8 CPU and PSG clock used by classic Technos/DECO 6502 boards.
const CLOCK_1_5_MHZ: u64 = 1_500_000;
/// DECO/Technos video CRTC total scanlines per frame (`384 x 272` at `6 MHz` pixel clock).
const DECO_VTOTAL: u32 = 272;
/// DECO/Technos exact CPU cycles per scanline (`1.5 MHz / 6 MHz * 384`).
const DECO_CPU_CYCLES_PER_LINE: u64 = 96;
/// DECO/Technos refresh rate in milli-Hz (`6_000_000 / (384 * 272) * 1000 = 57445`).
const DECO_REFRESH_MILLI_HZ: u64 = 57_445;

// =============================================================================
// Public registry exports
// =============================================================================

static CLASSIC_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: DRIVER_BATTLANE,
        family_name: "Technos Battle Lane! Vol. 5 (Dual 6809 + YM3526)",
        create: create_battlane,
    },
    DriverFactory {
        driver_id: DRIVER_BOGEYMAN,
        family_name: "Technos Bogey Manor (6502 + Dual YM2149)",
        create: create_bogeyman,
    },
    DriverFactory {
        driver_id: DRIVER_TAGTEAM,
        family_name: "Technos Tag Team Wrestling (Dual 6502 + Dual AY8910 + DAC)",
        create: create_tagteam,
    },
    DriverFactory {
        driver_id: DRIVER_MYSTSTON,
        family_name: "Technos Mysterious Stones (6502 + Dual AY8910)",
        create: create_mystston,
    },
    DriverFactory {
        driver_id: DRIVER_DOGFGT,
        family_name: "Technos Acrobatic Dog-Fight (Dual 6502 + Dual YM2149)",
        create: create_dogfgt,
    },
    DriverFactory {
        driver_id: DRIVER_SSOZUMO,
        family_name: "Technos Syusse Oozumou (Dual 6502 + Dual YM2149 + DAC)",
        create: create_ssozumo,
    },
];

/// Returns all 6 early Technos Japan classic board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    CLASSIC_DRIVERS
}

/// Returns all 14 static ROM set descriptors for early Technos Japan classic boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ROM_SETS.to_vec()
}

// =============================================================================
// Shared palette, GFX, CPU stepping, and audio synthesis helpers
// =============================================================================

/// Expands a 2-bit channel (`0..=3`) linearly to 8-bit (`0..=255`).
#[inline]
const fn pal2bit(v: u8) -> u8 {
    (v & 0x03) * 0x55
}

/// Decodes MAME `BGR_233` (`BBGGGRRR`) byte into RGBA8888.
#[inline]
const fn decode_bgr233(byte: u8) -> [u8; 4] {
    [pal3bit(byte & 0x07), pal3bit((byte >> 3) & 0x07), pal2bit((byte >> 6) & 0x03), 0xFF]
}

/// Decodes MAME `BGR_233_inverted` byte into RGBA8888.
#[inline]
const fn decode_bgr233_inverted(byte: u8) -> [u8; 4] {
    decode_bgr233(!byte)
}

/// Decodes a 4-bit resistor-weighted channel (`0x0e, 0x1f, 0x43, 0x8f`).
#[inline]
const fn decode_4bit_res(nib: u8) -> u8 {
    0x0e * (nib & 1) + 0x1f * ((nib >> 1) & 1) + 0x43 * ((nib >> 2) & 1) + 0x8f * ((nib >> 3) & 1)
}

/// Decodes a 3bpp planar `8x8` ROM region matching MAME's `gfx_8x8x3_planar`.
fn decode_8x8x3_planar(rom: &[u8]) -> (Vec<u8>, usize) {
    let plane_bytes = rom.len() / 3;
    let tile_count = plane_bytes / 8;
    if tile_count == 0 {
        return (Vec::new(), 0);
    }
    let plane_bits = plane_bytes * 8;
    let planes = [plane_bits * 2, plane_bits, 0];
    let x_offsets = [0, 1, 2, 3, 4, 5, 6, 7];
    let y_offsets = [0, 8, 16, 24, 32, 40, 48, 56];
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &planes,
        x_offsets: &x_offsets,
        y_offsets: &y_offsets,
        char_increment: 64,
    };
    (decode_gfx_count(rom, &layout, tile_count), tile_count)
}

/// Evaluates MAME's `compute_res_net` for `tagteam.cpp` (`RES_NET_VCC_5V | RES_NET_VIN_TTL_OUT`,
/// `RES_NET_AMP_NONE`, `rBias = 0`, `rGnd = 0`).
fn compute_tagteam_channel(inputs: u8, resistors: &[f64]) -> u8 {
    const VCC: f64 = 5.0;
    const TTL_VOL: f64 = 0.05;
    const TTL_VOH: f64 = 4.0;
    const TTL_HRES: f64 = 50.0;

    let mut r_total = 0.0f64;
    let mut v = 0.0f64;

    // Pass 1: low inputs
    for (i, &r) in resistors.iter().enumerate() {
        if r != 0.0 && ((inputs >> i) & 1) == 0 {
            r_total += 1.0 / r;
            v += TTL_VOL / r;
        }
    }

    let open_col = r_total > 0.0 && (v / r_total > TTL_VOH);

    // Pass 2: high inputs
    for (i, &r) in resistors.iter().enumerate() {
        if r != 0.0 && ((inputs >> i) & 1) != 0 && !open_col {
            r_total += 1.0 / (r + TTL_HRES);
            v += TTL_VOH / (r + TTL_HRES);
        }
    }

    if r_total == 0.0 {
        return 0;
    }
    let v_out = (v / r_total).max(0.0);
    (v_out * 255.0 / VCC + 0.4).clamp(0.0, 255.0) as u8
}

/// Decodes the 32-entry `tagteam.cpp` color PROM with MAME's exact resistor network
/// and `palette.normalize_range(0, 31)`.
fn decode_tagteam_palette(proms: &[u8]) -> [[u8; 4]; 32] {
    const RG_RES: [f64; 3] = [4700.0, 3300.0, 1500.0];
    const B_RES: [f64; 2] = [3300.0, 1500.0];

    let mut raw = [[0u8; 3]; 32];
    let mut min_c = 255u8;
    let mut max_c = 0u8;

    for (i, entry) in raw.iter_mut().enumerate() {
        let p = proms.get(i).copied().unwrap_or(0);
        let r = compute_tagteam_channel(p & 0x07, &RG_RES);
        let g = compute_tagteam_channel((p >> 3) & 0x07, &RG_RES);
        let b = compute_tagteam_channel((p >> 6) & 0x03, &B_RES);
        *entry = [r, g, b];
        min_c = min_c.min(r).min(g).min(b);
        max_c = max_c.max(r).max(g).max(b);
    }

    let mut pal = [[0, 0, 0, 0xFF]; 32];
    let span = i32::from(max_c) - i32::from(min_c);
    for (i, &[r, g, b]) in raw.iter().enumerate() {
        if span > 0 {
            let norm = |c: u8| -> u8 { (((i32::from(c) - i32::from(min_c)) * 255) / span) as u8 };
            pal[i] = [norm(r), norm(g), norm(b), 0xFF];
        } else {
            pal[i] = [r, g, b, 0xFF];
        }
    }
    pal
}

/// Computes MAME `compute_resistor_weights` for `mystston.cpp`
/// (`R/G = [4700, 3300, 1500]`, `B = [3300, 1500]`, `pullup = 4700`).
fn compute_mystston_weights() -> ([f64; 3], [f64; 2]) {
    let calc = |res: &[f64], pullup: f64| -> Vec<f64> {
        let mut w = Vec::with_capacity(res.len());
        for n in 0..res.len() {
            let mut r0 = 1.0 / 1e12;
            let mut r1 = 1.0 / pullup;
            for (j, &rj) in res.iter().enumerate() {
                if j == n {
                    r1 += 1.0 / rj;
                } else {
                    r0 += 1.0 / rj;
                }
            }
            let r0 = 1.0 / r0;
            let r1 = 1.0 / r1;
            let vout = (255.0 * r0 / (r1 + r0)).clamp(0.0, 255.0);
            w.push(vout);
        }
        w
    };

    let w_rg = calc(&[4700.0, 3300.0, 1500.0], 4700.0);
    let w_b = calc(&[3300.0, 1500.0], 4700.0);
    let max_rg: f64 = w_rg.iter().sum();
    let max_b: f64 = w_b.iter().sum();
    let scale = 255.0 / max_rg.max(max_b);
    ([w_rg[0] * scale, w_rg[1] * scale, w_rg[2] * scale], [w_b[0] * scale, w_b[1] * scale])
}

/// Decodes one `mystston.cpp` color byte using precomputed resistor weights.
#[inline]
fn decode_mystston_color(data: u8, w_rg: &[f64; 3], w_b: &[f64; 2]) -> [u8; 4] {
    let r = (w_rg[0] * f64::from(data & 1)
        + w_rg[1] * f64::from((data >> 1) & 1)
        + w_rg[2] * f64::from((data >> 2) & 1)
        + 0.5)
        .clamp(0.0, 255.0) as u8;
    let g = (w_rg[0] * f64::from((data >> 3) & 1)
        + w_rg[1] * f64::from((data >> 4) & 1)
        + w_rg[2] * f64::from((data >> 5) & 1)
        + 0.5)
        .clamp(0.0, 255.0) as u8;
    let b = (w_b[0] * f64::from((data >> 6) & 1) + w_b[1] * f64::from((data >> 7) & 1) + 0.5)
        .clamp(0.0, 255.0) as u8;
    [r, g, b, 0xFF]
}

/// Scales a nominal per-slice cycle count by `cpu_speed_percent` (`100` = stock).
#[inline]
fn scale_cycles(cycles: u64, pct: u32) -> u64 {
    let clamped = u64::from(pct.clamp(25, 400));
    ((cycles * clamped) / 100).max(1)
}

/// Dual AY-3-8910 / YM2149 + optional 8-bit R2R DAC synthesizer with native-rate
/// box-averaged downsampling, DC-blocking filter, and `AudioMixer` resampling.
#[derive(Clone, Debug)]
struct ClassicPsgDacSynth {
    ay: [Ym2149; 2],
    addr: [u8; 2],
    chip: PsgChip,
    ay_clock_hz: u64,
    clocks_per_step: u8,
    steps_per_sample: u8,
    psg_gain: f32,
    has_dac: bool,
    dac_level: u8,
    dac_gain: f32,
    clock_rem: u64,
    sub_clocks: u8,
    step_acc: f32,
    step_count: u8,
    dc_prev_x: f32,
    dc_prev_y: f32,
    frame_sample_rem: u64,
    mono_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl ClassicPsgDacSynth {
    fn new(chip: PsgChip, ay_clock_hz: u64, psg_gain: f32, has_dac: bool, dac_gain: f32) -> Self {
        let clocks_per_step = match chip {
            PsgChip::Ym2149 => CLOCKS_PER_STEP,
            PsgChip::Ay38910 | PsgChip::Ay38914 => AY_CLOCKS_PER_STEP,
        };
        let steps_per_sec = ay_clock_hz / u64::from(clocks_per_step);
        let steps_per_sample = (steps_per_sec / 46_000).clamp(1, 16) as u8;
        Self {
            ay: [Ym2149::with_chip(chip), Ym2149::with_chip(chip)],
            addr: [0; 2],
            chip,
            ay_clock_hz: ay_clock_hz.max(1),
            clocks_per_step,
            steps_per_sample,
            psg_gain,
            has_dac,
            dac_level: 0x80,
            dac_gain,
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

    fn reset(&mut self) {
        self.ay = [Ym2149::with_chip(self.chip), Ym2149::with_chip(self.chip)];
        self.addr = [0; 2];
        self.dac_level = 0x80;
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

    fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    /// MAME `ay8910_device::data_address_w(offset, data)`:
    /// `offset & 1 == 1` latches register address, `offset & 1 == 0` writes register data.
    #[inline]
    fn data_address_w(&mut self, chip: usize, offset: u8, data: u8) {
        let idx = chip & 1;
        if (offset & 1) != 0 {
            self.addr[idx] = data & 0x0F;
        } else {
            let reg = self.addr[idx];
            self.ay[idx].write(reg, data);
        }
    }

    #[inline]
    fn write_dac(&mut self, val: u8) {
        self.dac_level = val;
    }

    #[inline]
    fn port_a_out(&self, chip: usize) -> u8 {
        self.ay[chip & 1].port_a_out()
    }

    fn advance_for_cycles(&mut self, cpu_cycles: u64, cpu_clock_hz: u64, render_audio: bool) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        let num = cpu_cycles * self.ay_clock_hz + self.clock_rem;
        let ay_clocks = num / cpu_clock_hz;
        self.clock_rem = num % cpu_clock_hz;
        self.advance_ay_clocks(ay_clocks, render_audio);
    }

    fn advance_ay_clocks(&mut self, ay_clocks: u64, render_audio: bool) {
        if ay_clocks == 0 {
            return;
        }
        let step_clks_u64 = u64::from(self.clocks_per_step);
        let total = u64::from(self.sub_clocks) + ay_clocks;
        let steps = total / step_clks_u64;
        self.sub_clocks = (total % step_clks_u64) as u8;

        if !render_audio {
            let clocks = (steps * step_clks_u64) as u32;
            if clocks > 0 {
                self.ay[0].clock_many(clocks);
                self.ay[1].clock_many(clocks);
            }
            return;
        }

        let step_clks = u32::from(self.clocks_per_step);
        let inv_count = 1.0 / f32::from(self.steps_per_sample);
        let dac_sample = if self.has_dac {
            (f32::from(self.dac_level) - 128.0) * 256.0 * self.dac_gain
        } else {
            0.0
        };

        for _ in 0..steps {
            self.ay[0].clock_many(step_clks);
            self.ay[1].clock_many(step_clks);
            let psg = (self.ay[0].output() + self.ay[1].output()) * SSG as f32 * self.psg_gain;
            self.step_acc += psg + dac_sample;
            self.step_count += 1;
            if self.step_count >= self.steps_per_sample {
                let avg = self.step_acc * inv_count;
                self.step_acc = 0.0;
                self.step_count = 0;
                let hp = avg - self.dc_prev_x + 0.995 * self.dc_prev_y;
                self.dc_prev_x = avg;
                self.dc_prev_y = hp;
                let pcm = hp.clamp(-32_768.0, 32_767.0) as i16;
                self.mono_buf.push(pcm);
            }
        }
    }

    fn finish_frame(&mut self, refresh_hz_milli: u64, render_audio: bool) {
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

    #[inline]
    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for ClassicPsgDacSynth {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPSG", 1, |io, _| {
            self.ay[0].state(io);
            self.ay[1].state(io);
            self.addr.state(io);
            self.dac_level.state(io);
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

/// YM3526 (OPL) synthesizer clocked at `opl_clock_hz` Hz feeding `AudioMixer`.
#[derive(Clone, Debug)]
struct OplSynth {
    opl: Opl,
    opl_clock_hz: u64,
    clock_rem: u64,
    sample_clocks: u32,
    frame_sample_rem: u64,
    mono_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl OplSynth {
    fn ym3526(opl_clock_hz: u64) -> Self {
        Self {
            opl: Opl::ym3526(),
            opl_clock_hz: opl_clock_hz.max(1),
            clock_rem: 0,
            sample_clocks: 0,
            frame_sample_rem: 0,
            mono_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        }
    }

    fn reset(&mut self) {
        self.opl.reset();
        self.clock_rem = 0;
        self.sample_clocks = 0;
        self.frame_sample_rem = 0;
        self.mono_buf.clear();
        self.mixer.reset();
    }

    fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    #[inline]
    fn irq(&self) -> bool {
        self.opl.irq()
    }

    #[inline]
    fn read_port(&self, port: u8) -> u8 {
        self.opl.read_port(port)
    }

    #[inline]
    fn write_port(&mut self, port: u8, val: u8) {
        self.opl.write_port(port, val);
    }

    fn advance_for_cycles(&mut self, cpu_cycles: u64, cpu_clock_hz: u64, render_audio: bool) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        let num = cpu_cycles * self.opl_clock_hz + self.clock_rem;
        let opl_clocks = num / cpu_clock_hz;
        self.clock_rem = num % cpu_clock_hz;

        let total = u64::from(self.sample_clocks) + opl_clocks;
        let samples = (total / u64::from(OPL_CLOCKS_PER_SAMPLE)) as u32;
        self.sample_clocks = (total % u64::from(OPL_CLOCKS_PER_SAMPLE)) as u32;

        if samples == 0 {
            return;
        }
        if render_audio {
            for _ in 0..samples {
                let s = self.opl.step_sample();
                self.mono_buf.push(s);
            }
        } else {
            self.opl.step_timers_only(samples);
        }
    }

    fn finish_frame(&mut self, refresh_hz_milli: u64, render_audio: bool) {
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

    #[inline]
    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for OplSynth {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TOPL", 1, |io, _| {
            self.opl.state(io);
            self.clock_rem.state(io);
            self.sample_clocks.state(io);
            self.frame_sample_rem.state(io);
            self.mixer.state(io);
        });
    }
}

/// Steps a MOS 6502 CPU for `cycles` bus cycles. When `hold_irq_clear` is `Some`,
/// accurately implements MAME's `HOLD_LINE` by clearing the flag once the CPU vectors
/// through `$FFFE..$FFFF`.
fn step_6502_hold<B: Bus6502>(
    cpu: &mut Cpu6502,
    bus: &mut B,
    cycles: u64,
    irq_vec: u16,
    on_irq_taken: impl Fn(&mut B),
) {
    let target = cpu.cycles().saturating_add(cycles);
    while cpu.cycles() < target {
        let prev_p = cpu.p;
        let prev_s = cpu.s;
        cpu.step(bus);
        if (prev_p & flag6502::I) == 0
            && (cpu.p & flag6502::I) != 0
            && cpu.s == prev_s.wrapping_sub(3)
            && cpu.pc == irq_vec
        {
            on_irq_taken(bus);
        }
    }
}

/// Reads the 6502 little-endian IRQ vector (`$FFFE..$FFFF`) from a 64 KiB ROM buffer.
#[inline]
fn rom_irq_vec_6502(rom: &[u8]) -> u16 {
    let lo = rom.get(0xFFFE).copied().unwrap_or(0xFF);
    let hi = rom.get(0xFFFF).copied().unwrap_or(0xFF);
    u16::from_le_bytes([lo, hi])
}

// =============================================================================
// 1. Battle Lane! Vol. 5 (battlane.cpp)
// =============================================================================

const BATTLANE_W: u32 = 240;
const BATTLANE_H: u32 = 256;
const BATTLANE_VIS_X0: usize = 8;
const BATTLANE_CPU_HZ: u64 = 1_500_000;
const BATTLANE_SLICES: u32 = 100;
const BATTLANE_CYCLES_PER_SLICE: u64 = 250; // 1_500_000 / 60 / 100

struct BattlaneBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    gfx_sprites: Vec<u8>,
    gfx_sprites_count: usize,
    gfx_tiles1: Vec<u8>,
    gfx_tiles2: Vec<u8>,
    maincpu: Cpu6809,
    subcpu: Cpu6809,
    work_ram: Vec<u8>,
    tileram: Vec<u8>,
    spriteram: Vec<u8>,
    bitmap_ram: Vec<u8>,
    screen_bitmap: Vec<u8>,
    palette: [[u8; 4]; 64],
    video_ctrl: u8,
    cpu_control: u8,
    scrollx: u16,
    scrolly: u16,
    flip_screen: bool,
    main_irq_hold: bool,
    sub_irq_hold: bool,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    opl: OplSynth,
    fb: Framebuffer,
}

fn create_battlane(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let user1 = rom_set.require_region("user1")?;
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    let mut sub_rom = rom_set.require_region("sub")?.to_vec();
    main_rom.resize(0x10000, 0xFF);
    sub_rom.resize(0x10000, 0xFF);

    // MAME ROM_COPY: first half of user1 -> maincpu[0x4000..0x8000],
    // second half of user1 -> sub[0x4000..0x8000].
    if user1.len() >= 0x8000 {
        main_rom[0x4000..0x8000].copy_from_slice(&user1[0x0000..0x4000]);
        sub_rom[0x4000..0x8000].copy_from_slice(&user1[0x4000..0x8000]);
    }

    let spr_rom = rom_set.require_region("sprites")?;
    let tile_rom = rom_set.require_region("tiles")?;

    let spr_plane_bits = (spr_rom.len() / 3) * 8;
    let spr_count = (spr_rom.len() / 3) / 32;
    let spr_planes = [0, spr_plane_bits, spr_plane_bits * 2];
    let spr_x = [7, 6, 5, 4, 3, 2, 1, 0, 135, 134, 133, 132, 131, 130, 129, 128];
    let spr_y = [120, 112, 104, 96, 88, 80, 72, 64, 56, 48, 40, 32, 24, 16, 8, 0];
    let spr_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &spr_planes,
        x_offsets: &spr_x,
        y_offsets: &spr_y,
        char_increment: 256,
    };
    let gfx_sprites = decode_gfx_count(spr_rom, &spr_layout, spr_count);

    let tile_x = [3, 2, 1, 0, 11, 10, 9, 8, 19, 18, 17, 16, 27, 26, 25, 24];
    let tile_y = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
    let tile1_planes = [0x8000 * 8 + 4, 4, 0];
    let tile1_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &tile1_planes,
        x_offsets: &tile_x,
        y_offsets: &tile_y,
        char_increment: 512,
    };
    let gfx_tiles1 = decode_gfx_count(tile_rom, &tile1_layout, 256);

    let tile2_planes = [0x8000 * 8, 0x4000 * 8 + 4, 0x4000 * 8];
    let tile2_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &tile2_planes,
        x_offsets: &tile_x,
        y_offsets: &tile_y,
        char_increment: 512,
    };
    let gfx_tiles2 = decode_gfx_count(tile_rom, &tile2_layout, 256);

    let mut board = BattlaneBoard {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        sub_rom,
        gfx_sprites,
        gfx_sprites_count: spr_count,
        gfx_tiles1,
        gfx_tiles2,
        maincpu: Cpu6809::new(),
        subcpu: Cpu6809::new(),
        work_ram: vec![0; 0x1000],
        tileram: vec![0; 0x0800],
        spriteram: vec![0; 0x0100],
        bitmap_ram: vec![0; 0x2000],
        screen_bitmap: vec![0; 256 * 256],
        palette: [[0, 0, 0, 0xFF]; 64],
        video_ctrl: 0,
        cpu_control: 0,
        scrollx: 0,
        scrolly: 0,
        flip_screen: false,
        main_irq_hold: false,
        sub_irq_hold: false,
        vblank: false,
        p1_in: 0xFF,
        p2_in: 0xFF,
        dsw1: 0xDF,
        dsw2: 0xFF,
        opl: OplSynth::ym3526(3_000_000),
        fb: Framebuffer::new(BATTLANE_W, BATTLANE_H),
    };
    board.reset();
    Ok(Box::new(board))
}

struct BattlaneBus<'a> {
    rom: &'a [u8],
    work_ram: &'a mut [u8],
    tileram: &'a mut [u8],
    spriteram: &'a mut [u8],
    bitmap_ram: &'a mut [u8],
    screen_bitmap: &'a mut [u8],
    palette: &'a mut [[u8; 4]; 64],
    video_ctrl: &'a mut u8,
    cpu_control: &'a mut u8,
    scrollx: &'a mut u16,
    scrolly: &'a mut u16,
    flip_screen: &'a mut bool,
    main_irq_hold: &'a mut bool,
    sub_irq_hold: &'a mut bool,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    opl: &'a mut OplSynth,
}

impl Bus6809 for BattlaneBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.work_ram[usize::from(addr)],
            0x1000..=0x17FF => self.tileram[usize::from(addr - 0x1000)],
            0x1800..=0x18FF => self.spriteram[usize::from(addr - 0x1800)],
            0x1C00 => self.p1_in,
            0x1C01 => {
                // Bit 7: active-low VBlank
                let mut v = self.p2_in | 0x80;
                if self.vblank {
                    v &= !0x80;
                }
                v
            }
            0x1C02 => self.dsw1,
            0x1C03 => self.dsw2,
            0x1C04..=0x1C05 => self.opl.read_port((addr & 1) as u8),
            0x2000..=0x3FFF => self.bitmap_ram[usize::from(addr - 0x2000)],
            0x4000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.work_ram[usize::from(addr)] = val,
            0x1000..=0x17FF => self.tileram[usize::from(addr - 0x1000)] = val,
            0x1800..=0x18FF => self.spriteram[usize::from(addr - 0x1800)] = val,
            0x1C00 => {
                *self.video_ctrl = val;
            }
            0x1C01 => {
                *self.scrollx = (u16::from(*self.video_ctrl & 0x01) << 8) | u16::from(val);
            }
            0x1C02 => {
                *self.scrolly = (u16::from(*self.cpu_control & 0x01) << 8) | u16::from(val);
            }
            0x1C03 => {
                *self.cpu_control = val;
                *self.flip_screen = (val & 0x80) != 0;
                *self.main_irq_hold = (val & 0x04) == 0;
                *self.sub_irq_hold = (val & 0x02) == 0;
            }
            0x1C04..=0x1C05 => self.opl.write_port((addr & 1) as u8, val),
            0x1E00..=0x1E3F => {
                let idx = usize::from(addr - 0x1E00);
                let inv = !val;
                let r = 0x21 * (inv & 1) + 0x47 * ((inv >> 1) & 1) + 0x97 * ((inv >> 2) & 1);
                let g = 0x21 * ((inv >> 3) & 1) + 0x47 * ((inv >> 4) & 1) + 0x97 * ((inv >> 5) & 1);
                let b0 = (!*self.video_ctrl >> 7) & 1;
                let b = 0x21 * b0 + 0x47 * ((inv >> 6) & 1) + 0x97 * ((inv >> 7) & 1);
                self.palette[idx] = [r, g, b, 0xFF];
            }
            0x2000..=0x3FFF => {
                let off = usize::from(addr - 0x2000);
                self.bitmap_ram[off] = val;
                let mut orval = (!*self.video_ctrl >> 1) & 0x07;
                if orval == 0 {
                    orval = 7;
                }
                let y = off & 0xFF;
                let x_base = (off >> 8) * 8;
                let row = y * 256;
                for (i, dst) in
                    self.screen_bitmap[row + x_base..row + x_base + 8].iter_mut().enumerate()
                {
                    if (val & (1 << i)) != 0 {
                        *dst |= orval;
                    } else {
                        *dst &= !orval;
                    }
                }
            }
            _ => {}
        }
    }
}

impl BattlaneBoard {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let (u2, d2, l2, r2) = player_dirs(input, 1);

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x02;
        }
        if d1 {
            in0 &= !0x04;
        }
        if u1 {
            in0 &= !0x08;
        }
        if l1 {
            in0 &= !0x10;
        }
        if r1 {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x80;
        }
        self.p1_in = in0;

        let mut in1 = 0xFFu8;
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::BTN2) {
            in1 &= !0x02;
        }
        if d2 {
            in1 &= !0x04;
        }
        if u2 {
            in1 &= !0x08;
        }
        if l2 {
            in1 &= !0x10;
        }
        if r2 {
            in1 &= !0x20;
        }
        self.p2_in = in1;

        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else {
            // 1C/1C Coin A/B, Demo Sounds On, Upright, Normal difficulty default
            0x9F
        };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw1 = (dsw1 & !0xC0) | 0xC0,
            Difficulty::Normal => dsw1 = (dsw1 & !0xC0) | 0x80,
            Difficulty::Hard => dsw1 = (dsw1 & !0xC0) | 0x40,
            Difficulty::Hardest => dsw1 &= !0xC0,
        }
        self.dsw1 = dsw1;

        let mut dsw2 = if input.dip_b != 0 {
            (input.dip_b & 0x0F) | 0xF0
        } else {
            // 3 lives, 20K/50K+ bonus, coins/service inactive
            0xFF
        };
        if self.config.free_play {
            dsw2 &= !0x03;
        }
        if p1.has(ArcadePad::COIN) {
            dsw2 &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            dsw2 &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            dsw2 &= !0x80;
        }
        self.dsw2 = dsw2;
    }

    fn step_6809_slice(&mut self, is_main: bool, budget: u64) {
        let mut ran = 0u64;
        while ran < budget {
            let irq_hold = if is_main { self.main_irq_hold } else { self.sub_irq_hold };
            let firq_asserted = is_main && self.opl.irq();
            if is_main {
                self.maincpu.set_irq(irq_hold);
                self.maincpu.set_firq(firq_asserted);
            } else {
                self.subcpu.set_irq(irq_hold);
            }

            let will_take_irq = if is_main {
                irq_hold && !firq_asserted && (self.maincpu.cc & cc6809::I) == 0
            } else {
                irq_hold && (self.subcpu.cc & cc6809::I) == 0
            };

            let mut bus = BattlaneBus {
                rom: if is_main { &self.main_rom } else { &self.sub_rom },
                work_ram: &mut self.work_ram,
                tileram: &mut self.tileram,
                spriteram: &mut self.spriteram,
                bitmap_ram: &mut self.bitmap_ram,
                screen_bitmap: &mut self.screen_bitmap,
                palette: &mut self.palette,
                video_ctrl: &mut self.video_ctrl,
                cpu_control: &mut self.cpu_control,
                scrollx: &mut self.scrollx,
                scrolly: &mut self.scrolly,
                flip_screen: &mut self.flip_screen,
                main_irq_hold: &mut self.main_irq_hold,
                sub_irq_hold: &mut self.sub_irq_hold,
                vblank: self.vblank,
                p1_in: self.p1_in,
                p2_in: self.p2_in,
                dsw1: self.dsw1,
                dsw2: self.dsw2,
                opl: &mut self.opl,
            };

            let cyc =
                if is_main { self.maincpu.step(&mut bus) } else { self.subcpu.step(&mut bus) };
            ran += u64::from(cyc.max(1));

            if will_take_irq {
                if is_main {
                    self.main_irq_hold = false;
                    self.maincpu.set_irq(false);
                } else {
                    self.sub_irq_hold = false;
                    self.subcpu.set_irq(false);
                }
            }
        }
    }

    fn render(&mut self) {
        let fb_w = BATTLANE_W as usize;
        let fb_h = BATTLANE_H as usize;
        let rgba = self.fb.rgba_mut();
        let scrollx = usize::from(self.scrollx);
        let scrolly = usize::from(self.scrolly);
        let flip = self.flip_screen;

        // 1. Background 32x32 16x16 scrolling tilemap (2x2 screen mapper)
        for fy in 0..fb_h {
            let uy = if flip { 255 - fy } else { fy };
            let my = (uy + scrolly) & 511;
            let row = my >> 4;
            let ty = my & 15;
            let dst_row = fy * fb_w;
            for fx in 0..fb_w {
                let sx = fx + BATTLANE_VIS_X0;
                let ux = if flip { 255 - sx } else { sx };
                let mx = (ux + scrollx) & 511;
                let col = mx >> 4;
                let tx = mx & 15;
                let tile_idx =
                    (row & 0x0F) * 16 + (col & 0x0F) + (row & 0x10) * 32 + (col & 0x10) * 16;
                let code = usize::from(self.tileram[tile_idx]);
                let attr = self.tileram[tile_idx + 0x400];
                let gfx = if (attr & 0x01) == 0 { &self.gfx_tiles1 } else { &self.gfx_tiles2 };
                let color = usize::from((attr >> 1) & 0x03);
                let pen = gfx[code * 256 + ty * 16 + tx];
                let cidx = 32 + color * 8 + usize::from(pen);
                let col_rgba = self.palette[cidx & 63];
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4].copy_from_slice(&col_rgba);
            }
        }

        // 2. Sprites (64 entries, 4 bytes each)
        for offs in (0..0x100).step_by(4) {
            let attr = self.spriteram[offs + 1];
            if (attr & 0x01) == 0 {
                continue;
            }
            let mut code = usize::from(self.spriteram[offs + 3]);
            code += 256 * usize::from((attr >> 6) & 0x02);
            code += 256 * usize::from((attr >> 5) & 0x01);
            let color = usize::from((attr >> 3) & 0x01);

            let mut sx = i32::from(self.spriteram[offs + 2]);
            let mut sy = i32::from(self.spriteram[offs]);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x02) != 0;

            if !flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            if (attr & 0x10) != 0 {
                if flip {
                    sy += 16;
                }
                let flipy_i = i32::from(flipy);
                for i in 0..2i32 {
                    blit_tile(
                        &mut self.fb,
                        &self.gfx_sprites,
                        self.gfx_sprites_count,
                        16,
                        16,
                        code + i as usize,
                        &self.palette,
                        color * 8,
                        sx - BATTLANE_VIS_X0 as i32,
                        sy - 16 * (i ^ flipy_i),
                        flipx,
                        flipy,
                        Some(0),
                    );
                }
            } else {
                blit_tile(
                    &mut self.fb,
                    &self.gfx_sprites,
                    self.gfx_sprites_count,
                    16,
                    16,
                    code,
                    &self.palette,
                    color * 8,
                    sx - BATTLANE_VIS_X0 as i32,
                    sy,
                    flipx,
                    flipy,
                    Some(0),
                );
            }
        }

        // 3. Foreground 256x256 3-bit bitmap (pen 0 transparent, pens 1..=7 map to palette 1..=7)
        let rgba = self.fb.rgba_mut();
        for y in 0..256usize {
            let py = if flip { 255 - y } else { y };
            let src_row = y * 256;
            let dst_row = py * fb_w;
            for x in 0..256usize {
                let data = self.screen_bitmap[src_row + x];
                if data == 0 {
                    continue;
                }
                let px = if flip { 255 - x } else { x };
                if (BATTLANE_VIS_X0..BATTLANE_VIS_X0 + fb_w).contains(&px) {
                    let off = (dst_row + (px - BATTLANE_VIS_X0)) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[usize::from(data & 7)]);
                }
            }
        }
    }
}

impl ArcadeDriver for BattlaneBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual MC6809E @ 1.5 MHz, YM3526 (OPL) @ 3 MHz, 240x256 Rotate90 @ 60 Hz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.opl.begin_frame();

        let slice_cycles = scale_cycles(BATTLANE_CYCLES_PER_SLICE, self.config.cpu_speed_percent);
        for slice in 0..BATTLANE_SLICES {
            // VBlank covers roughly the last 15% of the frame (~2.5 ms at 60 Hz)
            self.vblank = slice >= 85;
            if slice == 85 && (!self.cpu_control & 0x08) != 0 {
                self.maincpu.set_nmi(true);
                self.maincpu.set_nmi(false);
                self.subcpu.set_nmi(true);
                self.subcpu.set_nmi(false);
            }

            self.step_6809_slice(true, slice_cycles);
            self.step_6809_slice(false, slice_cycles);
            self.opl.advance_for_cycles(BATTLANE_CYCLES_PER_SLICE, BATTLANE_CPU_HZ, render_audio);
        }

        self.opl.finish_frame(60_000, render_audio);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.tileram.fill(0);
        self.spriteram.fill(0);
        self.bitmap_ram.fill(0);
        self.screen_bitmap.fill(0);
        self.palette = [[0, 0, 0, 0xFF]; 64];
        self.video_ctrl = 0;
        self.cpu_control = 0;
        self.scrollx = 0;
        self.scrolly = 0;
        self.flip_screen = false;
        self.main_irq_hold = false;
        self.sub_irq_hold = false;
        self.vblank = false;
        self.opl.reset();
        self.fb.clear([0, 0, 0, 0xFF]);

        self.maincpu = Cpu6809::new();
        self.subcpu = Cpu6809::new();
        {
            let mut bus = BattlaneBus {
                rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                tileram: &mut self.tileram,
                spriteram: &mut self.spriteram,
                bitmap_ram: &mut self.bitmap_ram,
                screen_bitmap: &mut self.screen_bitmap,
                palette: &mut self.palette,
                video_ctrl: &mut self.video_ctrl,
                cpu_control: &mut self.cpu_control,
                scrollx: &mut self.scrollx,
                scrolly: &mut self.scrolly,
                flip_screen: &mut self.flip_screen,
                main_irq_hold: &mut self.main_irq_hold,
                sub_irq_hold: &mut self.sub_irq_hold,
                vblank: false,
                p1_in: 0xFF,
                p2_in: 0xFF,
                dsw1: self.dsw1,
                dsw2: self.dsw2,
                opl: &mut self.opl,
            };
            self.maincpu.reset(&mut bus);
        }
        {
            let mut bus = BattlaneBus {
                rom: &self.sub_rom,
                work_ram: &mut self.work_ram,
                tileram: &mut self.tileram,
                spriteram: &mut self.spriteram,
                bitmap_ram: &mut self.bitmap_ram,
                screen_bitmap: &mut self.screen_bitmap,
                palette: &mut self.palette,
                video_ctrl: &mut self.video_ctrl,
                cpu_control: &mut self.cpu_control,
                scrollx: &mut self.scrollx,
                scrolly: &mut self.scrolly,
                flip_screen: &mut self.flip_screen,
                main_irq_hold: &mut self.main_irq_hold,
                sub_irq_hold: &mut self.sub_irq_hold,
                vblank: false,
                p1_in: 0xFF,
                p2_in: 0xFF,
                dsw1: self.dsw1,
                dsw2: self.dsw2,
                opl: &mut self.opl,
            };
            self.subcpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: BATTLANE_W, height: BATTLANE_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.opl.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BTLN", 1, |io, _| {
            self.maincpu.state(io);
            self.subcpu.state(io);
            io.bytes(&mut self.work_ram);
            io.bytes(&mut self.tileram);
            io.bytes(&mut self.spriteram);
            io.bytes(&mut self.bitmap_ram);
            io.bytes(&mut self.screen_bitmap);
            state_palette(&mut self.palette, io);
            self.video_ctrl.state(io);
            self.cpu_control.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.flip_screen.state(io);
            self.main_irq_hold.state(io);
            self.sub_irq_hold.state(io);
            self.vblank.state(io);
            self.opl.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

// =============================================================================
// 2. Bogey Manor (bogeyman.cpp)
// =============================================================================

struct BogeymanBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    irq_vec: u16,
    gfx_chars: [Vec<u8>; 2],
    gfx_sprites: Vec<u8>,
    gfx_tiles: [Vec<u8>; 4],
    prom_palette: [[u8; 4]; 256],
    cpu: Cpu6502,
    ram: Vec<u8>,
    videoram0: Vec<u8>,
    colorram0: Vec<u8>,
    videoram1: Vec<u8>,
    colorram1: Vec<u8>,
    spriteram: Vec<u8>,
    paletteram: [u8; 16],
    palette: [[u8; 4]; 272],
    psg_latch: u8,
    last_write: u8,
    colbank: u8,
    flip_screen: bool,
    irq_hold: bool,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    synth: ClassicPsgDacSynth,
    fb: Framebuffer,
}

fn create_bogeyman(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    main_rom.resize(0x10000, 0xFF);
    let irq_vec = rom_irq_vec_6502(&main_rom);

    // Unpack j60.c17 ROM_CONTINUE in "chars": 0x8000..0x9000 stays, 0x9000..0xA000 -> 0xA000..0xB000
    let mut chars_rom = rom_set.require_region("chars")?.to_vec();
    chars_rom.resize(0x10000, 0);
    let j60_hi = chars_rom[0x9000..0xA000].to_vec();
    chars_rom[0xA000..0xB000].copy_from_slice(&j60_hi);
    chars_rom[0x9000..0xA000].fill(0);

    // Unpack ja0.h10 ROM_CONTINUE in "tiles": 4x 0x1000 chunks -> 0x8000, 0xA000, 0xC000, 0xE000
    let mut tiles_rom = rom_set.require_region("tiles")?.to_vec();
    tiles_rom.resize(0x10000, 0);
    let ja0 = tiles_rom[0x8000..0xC000].to_vec();
    tiles_rom[0x8000..0x10000].fill(0);
    tiles_rom[0x8000..0x9000].copy_from_slice(&ja0[0x0000..0x1000]);
    tiles_rom[0xA000..0xB000].copy_from_slice(&ja0[0x1000..0x2000]);
    tiles_rom[0xC000..0xD000].copy_from_slice(&ja0[0x2000..0x3000]);
    tiles_rom[0xE000..0xF000].copy_from_slice(&ja0[0x3000..0x4000]);

    let spr_rom = rom_set.require_region("sprites")?;
    let proms = rom_set.require_region("proms")?;

    let char_x = [0x2000 * 8 + 3, 0x2000 * 8 + 2, 0x2000 * 8 + 1, 0x2000 * 8, 3, 2, 1, 0];
    let char_y = [0, 8, 16, 24, 32, 40, 48, 56];
    let c1_planes = [0x8000 * 8 + 4, 0, 4];
    let c2_planes = [0x8000 * 8, 0x1000 * 8, 0x1000 * 8 + 4];
    let gfx_chars0 = decode_gfx_count(
        &chars_rom,
        &GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &c1_planes,
            x_offsets: &char_x,
            y_offsets: &char_y,
            char_increment: 64,
        },
        512,
    );
    let gfx_chars1 = decode_gfx_count(
        &chars_rom,
        &GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &c2_planes,
            x_offsets: &char_x,
            y_offsets: &char_y,
            char_increment: 64,
        },
        512,
    );

    let spr_planes = [0x8000 * 8, 0x4000 * 8, 0];
    let spr_x = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let spr_y = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let gfx_sprites = decode_gfx_count(
        spr_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &spr_x,
            y_offsets: &spr_y,
            char_increment: 256,
        },
        512,
    );

    const T_HALF: usize = 1024 * 8 * 8;
    let tile_x = [
        T_HALF + 3,
        T_HALF + 2,
        T_HALF + 1,
        T_HALF,
        3,
        2,
        1,
        0,
        T_HALF + 67,
        T_HALF + 66,
        T_HALF + 65,
        T_HALF + 64,
        67,
        66,
        65,
        64,
    ];
    let tile_y = [0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184];
    let t1a_planes = [0x8000 * 8 + 4, 0, 4];
    let t1b_planes = [0x8000 * 8, 0x1000 * 8, 0x1000 * 8 + 4];
    let t1a_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &t1a_planes,
        x_offsets: &tile_x,
        y_offsets: &tile_y,
        char_increment: 256,
    };
    let t1b_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &t1b_planes,
        x_offsets: &tile_x,
        y_offsets: &tile_y,
        char_increment: 256,
    };
    let gfx_tiles = [
        decode_gfx_count(&tiles_rom, &t1a_layout, 128),
        decode_gfx_count(&tiles_rom, &t1b_layout, 128),
        decode_gfx_count(&tiles_rom[0x4000..], &t1a_layout, 128),
        decode_gfx_count(&tiles_rom[0x4000..], &t1b_layout, 128),
    ];

    let mut prom_palette = [[0, 0, 0, 0xFF]; 256];
    for (i, entry) in prom_palette.iter_mut().enumerate() {
        let p0 = proms.get(i).copied().unwrap_or(0);
        let p1 = proms.get(256 + i).copied().unwrap_or(0);
        let r = 0x21 * (p0 & 1) + 0x47 * ((p0 >> 1) & 1) + 0x97 * ((p0 >> 2) & 1);
        let g = 0x21 * ((p0 >> 3) & 1) + 0x47 * (p1 & 1) + 0x97 * ((p1 >> 1) & 1);
        let b = 0x47 * ((p1 >> 2) & 1) + 0x97 * ((p1 >> 3) & 1);
        *entry = [r, g, b, 0xFF];
    }

    let mut board = BogeymanBoard {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        irq_vec,
        gfx_chars: [gfx_chars0, gfx_chars1],
        gfx_sprites,
        gfx_tiles,
        prom_palette,
        cpu: Cpu6502::new(Cpu6502Variant::Nmos),
        ram: vec![0; 0x1800],
        videoram0: vec![0; 0x0100],
        colorram0: vec![0; 0x0100],
        videoram1: vec![0; 0x0400],
        colorram1: vec![0; 0x0400],
        spriteram: vec![0; 0x0400],
        paletteram: [0; 16],
        palette: [[0, 0, 0, 0xFF]; 272],
        psg_latch: 0,
        last_write: 0,
        colbank: 0,
        flip_screen: false,
        irq_hold: false,
        vblank: false,
        p1_in: 0xFF,
        p2_in: 0x7F,
        dsw1: 0xDF,
        dsw2: 0xFF,
        synth: ClassicPsgDacSynth::new(PsgChip::Ym2149, CLOCK_1_5_MHZ, 0.30, false, 0.0),
        fb: Framebuffer::new(256, 240),
    };
    board.reset();
    Ok(Box::new(board))
}

struct BogeymanBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8],
    videoram0: &'a mut [u8],
    colorram0: &'a mut [u8],
    videoram1: &'a mut [u8],
    colorram1: &'a mut [u8],
    spriteram: &'a mut [u8],
    paletteram: &'a mut [u8; 16],
    palette: &'a mut [[u8; 4]; 272],
    psg_latch: &'a mut u8,
    last_write: &'a mut u8,
    colbank: &'a mut u8,
    flip_screen: &'a mut bool,
    irq_hold: &'a mut bool,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    synth: &'a mut ClassicPsgDacSynth,
}

impl Bus6502 for BogeymanBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x17FF => self.ram[usize::from(addr)],
            0x1800..=0x1BFF => self.videoram1[usize::from(addr - 0x1800)],
            0x1C00..=0x1FFF => self.colorram1[usize::from(addr - 0x1C00)],
            0x2000..=0x20FF => self.videoram0[usize::from(addr - 0x2000)],
            0x2100..=0x21FF => self.colorram0[usize::from(addr - 0x2100)],
            0x2800..=0x2BFF => self.spriteram[usize::from(addr - 0x2800)],
            0x3000..=0x300F => self.paletteram[usize::from(addr - 0x3000)],
            0x3800 => self.p1_in,
            0x3801 => {
                // Bit 7: active-HIGH VBlank in bogeyman.cpp
                let mut v = self.p2_in & 0x7F;
                if self.vblank {
                    v |= 0x80;
                }
                v
            }
            0x3802 => self.dsw1,
            0x3803 => self.dsw2,
            0x4000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x17FF => self.ram[usize::from(addr)] = val,
            0x1800..=0x1BFF => self.videoram1[usize::from(addr - 0x1800)] = val,
            0x1C00..=0x1FFF => self.colorram1[usize::from(addr - 0x1C00)] = val,
            0x2000..=0x20FF => self.videoram0[usize::from(addr - 0x2000)] = val,
            0x2100..=0x21FF => self.colorram0[usize::from(addr - 0x2100)] = val,
            0x2800..=0x2BFF => self.spriteram[usize::from(addr - 0x2800)] = val,
            0x3000..=0x300F => {
                let idx = usize::from(addr - 0x3000);
                self.paletteram[idx] = val;
                self.palette[idx] = decode_bgr233_inverted(val);
            }
            0x3800 => {
                *self.flip_screen = (!val & 0x01) != 0;
                if (*self.last_write & 0x20) != 0 && (val & 0x20) == 0 {
                    self.synth.data_address_w(0, *self.last_write >> 4, *self.psg_latch);
                    *self.colbank = self.synth.port_a_out(0) & 1;
                }
                if (*self.last_write & 0x80) != 0 && (val & 0x80) == 0 {
                    self.synth.data_address_w(1, *self.last_write >> 6, *self.psg_latch);
                }
                *self.last_write = val;
            }
            0x3801 => {
                *self.psg_latch = val;
            }
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        *self.irq_hold
    }
}

impl BogeymanBoard {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let (u2, d2, l2, r2) = player_dirs(input, 1);

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x02;
        }
        if d1 {
            in0 &= !0x04;
        }
        if u1 {
            in0 &= !0x08;
        }
        if l1 {
            in0 &= !0x10;
        }
        if r1 {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x80;
        }
        self.p1_in = in0;

        let mut in1 = 0x7Fu8;
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::BTN2) {
            in1 &= !0x02;
        }
        if d2 {
            in1 &= !0x04;
        }
        if u2 {
            in1 &= !0x08;
        }
        if l2 {
            in1 &= !0x10;
        }
        if r2 {
            in1 &= !0x20;
        }
        self.p2_in = in1;

        let mut dsw1 = if input.dip_a != 0 { input.dip_a } else { 0xDF };
        if p1.has(ArcadePad::TEST) || input.service_active {
            dsw1 &= !0x40;
        }
        self.dsw1 = dsw1;

        let mut dsw2 = if input.dip_b != 0 { (input.dip_b & 0x0F) | 0xF0 } else { 0xFF };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw2 = (dsw2 & !0x0C) | 0x08,
            Difficulty::Normal => dsw2 = (dsw2 & !0x0C) | 0x0C,
            Difficulty::Hard => dsw2 = (dsw2 & !0x0C) | 0x04,
            Difficulty::Hardest => dsw2 &= !0x0C,
        }
        if p1.has(ArcadePad::COIN) {
            dsw2 &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            dsw2 &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            dsw2 &= !0x80;
        }
        self.dsw2 = dsw2;
    }

    fn render(&mut self) {
        let flip = self.flip_screen;
        let rgba = self.fb.rgba_mut();

        // 1. Background 16x16 tilemap of 16x16 tiles (TILEMAP_SCAN_ROWS)
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let row = uy >> 4;
            let ty = uy & 15;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let col = ux >> 4;
                let tx = ux & 15;
                let tile_idx = row * 16 + col;
                let attr = self.colorram0[tile_idx];
                let v = self.videoram0[tile_idx];
                let gfxbank = ((((usize::from(attr) & 0x01) << 8) + usize::from(v)) / 0x80) & 3;
                let code = usize::from(v & 0x7F);
                let color = usize::from((attr >> 1) & 0x07);
                let pen = self.gfx_tiles[gfxbank][code * 256 + ty * 16 + tx];
                let cidx = 16 + 128 + color * 8 + usize::from(pen);
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[cidx]);
            }
        }

        // 2. Sprites (256 entries, 4 bytes each)
        for offs in (0..0x400).step_by(4) {
            let attr = self.spriteram[offs];
            if (attr & 0x01) == 0 {
                continue;
            }
            let code = usize::from(self.spriteram[offs + 1]) + (usize::from(attr & 0x40) << 2);
            let color = usize::from((attr & 0x08) >> 3);
            let mut flipx = (attr & 0x04) == 0;
            let mut flipy = (attr & 0x02) != 0;
            let mut sx = i32::from(self.spriteram[offs + 3]);
            let mut sy = i32::from(240u8.wrapping_sub(self.spriteram[offs + 2]));
            let multi = (attr & 0x10) != 0;

            if multi {
                sy -= 16;
            }
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            blit_tile(
                &mut self.fb,
                &self.gfx_sprites,
                512,
                16,
                16,
                code,
                &self.palette,
                color * 8,
                sx,
                sy - 8,
                flipx,
                flipy,
                Some(0),
            );
            if multi {
                blit_tile(
                    &mut self.fb,
                    &self.gfx_sprites,
                    512,
                    16,
                    16,
                    code + 1,
                    &self.palette,
                    color * 8,
                    sx,
                    sy + if flip { -16 } else { 16 } - 8,
                    flipx,
                    flipy,
                    Some(0),
                );
            }
        }

        // 3. Foreground 32x32 tilemap of 8x8 tiles (TILEMAP_SCAN_ROWS, pen 0 transparent)
        let rgba = self.fb.rgba_mut();
        let fg_color_base = 16 + usize::from(self.colbank & 1) * 8;
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let row = uy >> 3;
            let ty = uy & 7;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let col = ux >> 3;
                let tx = ux & 7;
                let tile_idx = row * 32 + col;
                let attr = self.colorram1[tile_idx];
                let tile = usize::from(self.videoram1[tile_idx]) | ((usize::from(attr) & 3) << 8);
                let gfxbank = (tile >> 9) & 1;
                let code = tile & 0x1FF;
                let pen = self.gfx_chars[gfxbank][code * 64 + ty * 8 + tx];
                if pen == 0 {
                    continue;
                }
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[fg_color_base + usize::from(pen)]);
            }
        }
    }
}

impl ArcadeDriver for BogeymanBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MOS 6502 @ 1.5 MHz, Dual YM2149 @ 1.5 MHz, 256x240 Rotate180 @ 57.44 Hz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.synth.begin_frame();
        let line_cycles = scale_cycles(DECO_CPU_CYCLES_PER_LINE, self.config.cpu_speed_percent);

        for scanline in 0..DECO_VTOTAL {
            self.vblank = !(8..248).contains(&scanline);
            if (8..256).contains(&scanline) && (scanline - 8).is_multiple_of(16) {
                self.irq_hold = true;
            }
            {
                let mut bus = BogeymanBus {
                    rom: &self.main_rom,
                    ram: &mut self.ram,
                    videoram0: &mut self.videoram0,
                    colorram0: &mut self.colorram0,
                    videoram1: &mut self.videoram1,
                    colorram1: &mut self.colorram1,
                    spriteram: &mut self.spriteram,
                    paletteram: &mut self.paletteram,
                    palette: &mut self.palette,
                    psg_latch: &mut self.psg_latch,
                    last_write: &mut self.last_write,
                    colbank: &mut self.colbank,
                    flip_screen: &mut self.flip_screen,
                    irq_hold: &mut self.irq_hold,
                    vblank: self.vblank,
                    p1_in: self.p1_in,
                    p2_in: self.p2_in,
                    dsw1: self.dsw1,
                    dsw2: self.dsw2,
                    synth: &mut self.synth,
                };
                step_6502_hold(&mut self.cpu, &mut bus, line_cycles, self.irq_vec, |b| {
                    *b.irq_hold = false;
                });
            }
            self.synth.advance_for_cycles(DECO_CPU_CYCLES_PER_LINE, CLOCK_1_5_MHZ, render_audio);
        }

        self.synth.finish_frame(DECO_REFRESH_MILLI_HZ, render_audio);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        self.cpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.ram.fill(0);
        self.videoram0.fill(0);
        self.colorram0.fill(0);
        self.videoram1.fill(0);
        self.colorram1.fill(0);
        self.spriteram.fill(0);
        self.paletteram = [0; 16];
        self.palette[..16].fill(decode_bgr233_inverted(0));
        self.palette[16..272].copy_from_slice(&self.prom_palette);
        self.psg_latch = 0;
        self.last_write = 0;
        self.colbank = 0;
        self.flip_screen = false;
        self.irq_hold = false;
        self.vblank = false;
        self.synth.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 240, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BGYM", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.ram);
            io.bytes(&mut self.videoram0);
            io.bytes(&mut self.colorram0);
            io.bytes(&mut self.videoram1);
            io.bytes(&mut self.colorram1);
            io.bytes(&mut self.spriteram);
            io.bytes(&mut self.paletteram);
            state_palette(&mut self.palette, io);
            self.psg_latch.state(io);
            self.last_write.state(io);
            self.colbank.state(io);
            self.flip_screen.state(io);
            self.irq_hold.state(io);
            self.vblank.state(io);
            self.synth.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// =============================================================================
// 3. The Big Pro Wrestling! / Tag Team Wrestling (tagteam.cpp)
// =============================================================================

const TAGTEAM_AUDIO_CYCLES_PER_LINE: u64 = 64; // 1_000_000 / 6_000_000 * 384

struct TagteamBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx_chars: Vec<u8>,
    gfx_chars_count: usize,
    gfx_sprites: Vec<u8>,
    palette: [[u8; 4]; 32],
    maincpu: Cpu6502,
    audiocpu: Cpu6502,
    main_ram: Vec<u8>,
    audio_ram: Vec<u8>,
    videoram: Vec<u8>,
    colorram: Vec<u8>,
    palettebank: u8,
    flip_screen: bool,
    main_irq: bool,
    coin_nmi: bool,
    sound_nmi_mask: u8,
    audio_nmi_pulse: u8,
    soundlatch: SoundLatch,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    synth: ClassicPsgDacSynth,
    fb: Framebuffer,
}

fn create_tagteam(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    main_rom.resize(0x10000, 0xFF);
    let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    audio_rom.resize(0x10000, 0xFF);
    let gfx_rom = rom_set.require_region("gfx")?;
    let proms = rom_set.require_region("proms")?;

    let (gfx_chars, gfx_chars_count) = decode_8x8x3_planar(gfx_rom);
    let spr_planes = [2 * 768 * 16 * 16, 768 * 16 * 16, 0];
    let spr_x = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let spr_y = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let gfx_sprites = decode_gfx_count(
        gfx_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &spr_x,
            y_offsets: &spr_y,
            char_increment: 256,
        },
        768,
    );
    let palette = decode_tagteam_palette(proms);

    let mut board = TagteamBoard {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        audio_rom,
        gfx_chars,
        gfx_chars_count,
        gfx_sprites,
        palette,
        maincpu: Cpu6502::new(Cpu6502Variant::Nmos),
        audiocpu: Cpu6502::new(Cpu6502Variant::Nmos),
        main_ram: vec![0; 0x0800],
        audio_ram: vec![0; 0x0400],
        videoram: vec![0; 0x0400],
        colorram: vec![0; 0x0400],
        palettebank: 0,
        flip_screen: false,
        main_irq: false,
        coin_nmi: false,
        sound_nmi_mask: 0,
        audio_nmi_pulse: 0,
        soundlatch: SoundLatch::default(),
        vblank: false,
        p1_in: 0xFF,
        p2_in: 0xFF,
        dsw1: 0x0F,
        dsw2: 0x01,
        synth: ClassicPsgDacSynth::new(PsgChip::Ay38910, CLOCK_1_5_MHZ, 0.25, true, 0.25),
        fb: Framebuffer::new(256, 240),
    };
    board.reset();
    Ok(Box::new(board))
}

#[inline]
const fn tagteam_mirror_offset(off: usize) -> usize {
    let x = off / 32;
    let y = off % 32;
    32 * y + x
}

struct TagteamMainBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8],
    videoram: &'a mut [u8],
    colorram: &'a mut [u8],
    palettebank: &'a mut u8,
    flip_screen: &'a mut bool,
    main_irq: &'a mut bool,
    coin_nmi: bool,
    soundlatch: &'a mut SoundLatch,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Bus6502 for TagteamMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)],
            0x2000 => self.p2_in,
            0x2001 => self.p1_in,
            0x2002 => {
                // Bit 7: active-low VBlank
                let mut v = self.dsw1 | 0x80;
                if self.vblank {
                    v &= !0x80;
                }
                v
            }
            0x2003 => self.dsw2,
            0x4000..=0x43FF => self.videoram[tagteam_mirror_offset(usize::from(addr - 0x4000))],
            0x4400..=0x47FF => self.colorram[tagteam_mirror_offset(usize::from(addr - 0x4400))],
            0x4800..=0x4BFF => self.videoram[usize::from(addr - 0x4800)],
            0x4C00..=0x4FFF => self.colorram[usize::from(addr - 0x4C00)],
            0x8000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)] = val,
            0x2000 => *self.flip_screen = (val & 0x01) != 0,
            0x2001 => *self.palettebank = (val & 0x80) >> 7,
            0x2002 => self.soundlatch.write(val),
            0x2003 => *self.main_irq = false,
            0x4000..=0x43FF => {
                self.videoram[tagteam_mirror_offset(usize::from(addr - 0x4000))] = val;
            }
            0x4400..=0x47FF => {
                self.colorram[tagteam_mirror_offset(usize::from(addr - 0x4400))] = val;
            }
            0x4800..=0x4BFF => self.videoram[usize::from(addr - 0x4800)] = val,
            0x4C00..=0x4FFF => self.colorram[usize::from(addr - 0x4C00)] = val,
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        *self.main_irq
    }

    fn nmi(&mut self) -> bool {
        self.coin_nmi
    }
}

struct TagteamAudioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8],
    sound_nmi_mask: &'a mut u8,
    audio_nmi_pulse: &'a mut u8,
    soundlatch: &'a mut SoundLatch,
    synth: &'a mut ClassicPsgDacSynth,
}

impl Bus6502 for TagteamAudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x03FF => self.ram[usize::from(addr)],
            0x2007 => self.soundlatch.read(),
            0x4000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x03FF => self.ram[usize::from(addr)] = val,
            0x2000..=0x2001 => self.synth.data_address_w(0, (addr & 1) as u8, val),
            0x2002..=0x2003 => self.synth.data_address_w(1, (addr & 1) as u8, val),
            0x2004 => self.synth.write_dac(val),
            0x2005 => *self.sound_nmi_mask = val & 1,
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        self.soundlatch.pending
    }

    fn nmi(&mut self) -> bool {
        if *self.audio_nmi_pulse > 0 {
            *self.audio_nmi_pulse -= 1;
            true
        } else {
            false
        }
    }
}

impl TagteamBoard {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let (u2, d2, l2, r2) = player_dirs(input, 1);

        let coin1 = p1.has(ArcadePad::COIN);
        let coin2 = p2.has(ArcadePad::COIN);
        self.coin_nmi = coin1 || coin2;

        let mut in1 = 0xFFu8;
        if r1 {
            in1 &= !0x01;
        }
        if l1 {
            in1 &= !0x02;
        }
        if u1 {
            in1 &= !0x04;
        }
        if d1 {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if coin1 {
            in1 &= !0x40;
        }
        if coin2 {
            in1 &= !0x80;
        }
        self.p1_in = in1;

        let mut in2 = 0xFFu8;
        if r2 {
            in2 &= !0x01;
        }
        if l2 {
            in2 &= !0x02;
        }
        if u2 {
            in2 &= !0x04;
        }
        if d2 {
            in2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in2 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in2 &= !0x80;
        }
        self.p2_in = in2;

        self.dsw1 = if input.dip_a != 0 { input.dip_a & 0x7F } else { 0x0F };
        let mut dsw2 = if input.dip_b != 0 { input.dip_b } else { 0x01 };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw2 |= 0x01,
            Difficulty::Hard | Difficulty::Hardest => dsw2 &= !0x01,
        }
        self.dsw2 = dsw2;
    }

    fn render(&mut self) {
        let flip = self.flip_screen;
        let bg_color_base = usize::from(self.palettebank << 1) * 8;
        let char_count = self.gfx_chars_count.max(1);

        // 1. Background 32x32 8x8 tilemap (TILEMAP_SCAN_ROWS_FLIP_X)
        let rgba = self.fb.rgba_mut();
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let row = uy >> 3;
            let ty = uy & 7;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let col = ux >> 3;
                let tx = ux & 7;
                let tile_idx = row * 32 + (31 - col);
                let code = (usize::from(self.videoram[tile_idx])
                    + 256 * usize::from(self.colorram[tile_idx]))
                    % char_count;
                let pen = self.gfx_chars[code * 64 + ty * 8 + tx];
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4]
                    .copy_from_slice(&self.palette[(bg_color_base + usize::from(pen)) & 31]);
            }
        }

        // 2. Sprites (first 0x20 bytes of videoram, plus wrap-around at +0x20)
        for offs in (0..0x20).step_by(4) {
            let attr = self.videoram[offs];
            if (attr & 0x01) == 0 {
                continue;
            }
            let spritebank = usize::from(attr & 0x30) << 4;
            let code = usize::from(self.videoram[offs + 1]) + 256 * spritebank;
            let color = usize::from((self.palettebank << 1) | 1);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x02) != 0;
            let mut sx = 240 - i32::from(self.videoram[offs + 3]);
            let mut sy = 240 - i32::from(self.videoram[offs + 2]);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            blit_tile(
                &mut self.fb,
                &self.gfx_sprites,
                768,
                16,
                16,
                code,
                &self.palette,
                color * 8,
                sx,
                sy - 8,
                flipx,
                flipy,
                Some(0),
            );

            // Vertical wrap-around sprite
            let wrap_code = usize::from(self.videoram[offs + 0x20]) + 256 * spritebank;
            let wrap_color = usize::from(self.palettebank);
            let wrap_sy = sy + if flip { -256 } else { 256 };
            blit_tile(
                &mut self.fb,
                &self.gfx_sprites,
                768,
                16,
                16,
                wrap_code,
                &self.palette,
                wrap_color * 8,
                sx,
                wrap_sy - 8,
                flipx,
                flipy,
                Some(0),
            );
        }
    }
}

impl ArcadeDriver for TagteamBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual MOS 6502 (1.5 MHz / 1 MHz), Dual AY-3-8910 + 8-bit DAC, 256x240 Rotate270 @ 57.44 Hz"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.synth.begin_frame();
        let main_line = scale_cycles(DECO_CPU_CYCLES_PER_LINE, self.config.cpu_speed_percent);

        for scanline in 0..DECO_VTOTAL {
            self.vblank = !(8..248).contains(&scanline);
            if (8..=256).contains(&scanline) && (scanline - 8).is_multiple_of(16) {
                self.main_irq = true;
                if (self.sound_nmi_mask & 1) != 0 {
                    self.audio_nmi_pulse = 2;
                }
            }

            {
                let mut main_bus = TagteamMainBus {
                    rom: &self.main_rom,
                    ram: &mut self.main_ram,
                    videoram: &mut self.videoram,
                    colorram: &mut self.colorram,
                    palettebank: &mut self.palettebank,
                    flip_screen: &mut self.flip_screen,
                    main_irq: &mut self.main_irq,
                    coin_nmi: self.coin_nmi,
                    soundlatch: &mut self.soundlatch,
                    vblank: self.vblank,
                    p1_in: self.p1_in,
                    p2_in: self.p2_in,
                    dsw1: self.dsw1,
                    dsw2: self.dsw2,
                };
                let target = self.maincpu.cycles().saturating_add(main_line);
                while self.maincpu.cycles() < target {
                    self.maincpu.step(&mut main_bus);
                }
            }

            {
                let mut audio_bus = TagteamAudioBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    sound_nmi_mask: &mut self.sound_nmi_mask,
                    audio_nmi_pulse: &mut self.audio_nmi_pulse,
                    soundlatch: &mut self.soundlatch,
                    synth: &mut self.synth,
                };
                let target = self.audiocpu.cycles().saturating_add(TAGTEAM_AUDIO_CYCLES_PER_LINE);
                while self.audiocpu.cycles() < target {
                    self.audiocpu.step(&mut audio_bus);
                }
            }

            self.synth.advance_for_cycles(DECO_CPU_CYCLES_PER_LINE, CLOCK_1_5_MHZ, render_audio);
        }

        self.synth.finish_frame(DECO_REFRESH_MILLI_HZ, render_audio);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        self.maincpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.audiocpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.main_ram.fill(0);
        self.audio_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.palettebank = 0;
        self.flip_screen = false;
        self.main_irq = false;
        self.coin_nmi = false;
        self.sound_nmi_mask = 0;
        self.audio_nmi_pulse = 0;
        self.soundlatch.reset();
        self.vblank = false;
        self.synth.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 240, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TAGT", 1, |io, _| {
            self.maincpu.state(io);
            self.audiocpu.state(io);
            io.bytes(&mut self.main_ram);
            io.bytes(&mut self.audio_ram);
            io.bytes(&mut self.videoram);
            io.bytes(&mut self.colorram);
            self.palettebank.state(io);
            self.flip_screen.state(io);
            self.main_irq.state(io);
            self.coin_nmi.state(io);
            self.sound_nmi_mask.state(io);
            self.audio_nmi_pulse.state(io);
            self.soundlatch.state(io);
            self.vblank.state(io);
            self.synth.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}

// =============================================================================
// 4. Mysterious Stones (mystston.cpp)
// =============================================================================

struct MyststonBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    gfx_fg: Vec<u8>,
    gfx_fg_count: usize,
    gfx_bg: Vec<u8>,
    gfx_bg_count: usize,
    gfx_spr: Vec<u8>,
    gfx_spr_count: usize,
    weights_rg: [f64; 3],
    weights_b: [f64; 2],
    prom_colors: [[u8; 4]; 32],
    cpu: Cpu6502,
    ram: Vec<u8>, // 0x1000 bytes; spriteram is 0x0780..0x07E0
    fg_videoram: Vec<u8>,
    bg_videoram: Vec<u8>,
    paletteram: [u8; 32],
    palette: [[u8; 4]; 64],
    scroll: u8,
    video_control: u8,
    ay_data: u8,
    ay_select: u8,
    main_irq: bool,
    coin_nmi: bool,
    vblank: bool,
    in0: u8,
    in1: u8,
    dsw0: u8,
    dsw1: u8,
    synth: ClassicPsgDacSynth,
    fb: Framebuffer,
}

fn create_mystston(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    main_rom.resize(0x10000, 0xFF);
    let fg_spr_rom = rom_set.require_region("fgtiles_sprites")?;
    let bg_rom = rom_set.require_region("bgtiles")?;
    let proms = rom_set.require_region("proms")?;

    let (gfx_fg, gfx_fg_count) = decode_8x8x3_planar(fg_spr_rom);

    let decode_16x16 = |rom: &[u8]| -> (Vec<u8>, usize) {
        let plane_bytes = rom.len() / 3;
        let count = plane_bytes / 32;
        let plane_bits = plane_bytes * 8;
        let planes = [plane_bits * 2, plane_bits, 0];
        let x = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
        let y = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
        let layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &planes,
            x_offsets: &x,
            y_offsets: &y,
            char_increment: 256,
        };
        (decode_gfx_count(rom, &layout, count), count)
    };

    let (gfx_bg, gfx_bg_count) = decode_16x16(bg_rom);
    let (gfx_spr, gfx_spr_count) = decode_16x16(fg_spr_rom);

    let (weights_rg, weights_b) = compute_mystston_weights();
    let mut prom_colors = [[0, 0, 0, 0xFF]; 32];
    for (i, entry) in prom_colors.iter_mut().enumerate() {
        *entry = decode_mystston_color(proms.get(i).copied().unwrap_or(0), &weights_rg, &weights_b);
    }

    let mut board = MyststonBoard {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        gfx_fg,
        gfx_fg_count,
        gfx_bg,
        gfx_bg_count,
        gfx_spr,
        gfx_spr_count,
        weights_rg,
        weights_b,
        prom_colors,
        cpu: Cpu6502::new(Cpu6502Variant::Nmos),
        ram: vec![0; 0x1000],
        fg_videoram: vec![0; 0x0800],
        bg_videoram: vec![0; 0x0800],
        paletteram: [0; 32],
        palette: [[0, 0, 0, 0xFF]; 64],
        scroll: 0,
        video_control: 0,
        ay_data: 0,
        ay_select: 0,
        main_irq: false,
        coin_nmi: false,
        vblank: false,
        in0: 0xFF,
        in1: 0xFF,
        dsw0: 0xFB,
        dsw1: 0x1F,
        synth: ClassicPsgDacSynth::new(PsgChip::Ay38910, CLOCK_1_5_MHZ, 0.30, false, 0.0),
        fb: Framebuffer::new(256, 240),
    };
    board.reset();
    Ok(Box::new(board))
}

struct MyststonBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8],
    fg_videoram: &'a mut [u8],
    bg_videoram: &'a mut [u8],
    paletteram: &'a mut [u8; 32],
    palette: &'a mut [[u8; 4]; 64],
    weights_rg: &'a [f64; 3],
    weights_b: &'a [f64; 2],
    scroll: &'a mut u8,
    video_control: &'a mut u8,
    ay_data: &'a mut u8,
    ay_select: &'a mut u8,
    main_irq: &'a mut bool,
    coin_nmi: bool,
    vblank: bool,
    in0: u8,
    in1: u8,
    dsw0: u8,
    dsw1: u8,
    synth: &'a mut ClassicPsgDacSynth,
}

impl Bus6502 for MyststonBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)],
            0x1000..=0x17FF => self.fg_videoram[usize::from(addr - 0x1000)],
            0x1800..=0x1FFF => self.bg_videoram[usize::from(addr - 0x1800)],
            0x2000..=0x3FFF => match addr & 0x0070 {
                0x00 => self.in0,
                0x10 => self.in1,
                0x20 => self.dsw0,
                0x30 => {
                    // Bit 7: active-low VBlank
                    let mut v = self.dsw1 | 0x80;
                    if self.vblank {
                        v &= !0x80;
                    }
                    v
                }
                0x60 | 0x70 => self.paletteram[usize::from(addr & 0x1F)],
                _ => 0xFF,
            },
            0x4000..=0xFFFF => self.rom[usize::from(addr)],
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
            0x1000..=0x17FF => self.fg_videoram[usize::from(addr - 0x1000)] = val,
            0x1800..=0x1FFF => self.bg_videoram[usize::from(addr - 0x1800)] = val,
            0x2000..=0x3FFF => match addr & 0x0070 {
                0x00 => *self.video_control = val,
                0x10 => *self.main_irq = false,
                0x20 => *self.scroll = val,
                0x30 => *self.ay_data = val,
                0x40 => {
                    if (*self.ay_select & 0x20) != 0 && (val & 0x20) == 0 {
                        self.synth.data_address_w(0, *self.ay_select >> 4, *self.ay_data);
                    }
                    if (*self.ay_select & 0x80) != 0 && (val & 0x80) == 0 {
                        self.synth.data_address_w(1, *self.ay_select >> 6, *self.ay_data);
                    }
                    *self.ay_select = val;
                }
                0x60 | 0x70 => {
                    let idx = usize::from(addr & 0x1F);
                    self.paletteram[idx] = val;
                    self.palette[idx] = decode_mystston_color(val, self.weights_rg, self.weights_b);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        *self.main_irq
    }

    fn nmi(&mut self) -> bool {
        self.coin_nmi
    }
}

impl MyststonBoard {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let (u2, d2, l2, r2) = player_dirs(input, 1);

        let coin1 = p1.has(ArcadePad::COIN);
        let coin2 = p2.has(ArcadePad::COIN);
        self.coin_nmi = coin1 || coin2;

        let mut in0 = 0xFFu8;
        if r1 {
            in0 &= !0x01;
        }
        if l1 {
            in0 &= !0x02;
        }
        if u1 {
            in0 &= !0x04;
        }
        if d1 {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x20;
        }
        if coin1 {
            in0 &= !0x40;
        }
        if coin2 {
            in0 &= !0x80;
        }
        self.in0 = in0;

        let mut in1 = 0xFFu8;
        if r2 {
            in1 &= !0x01;
        }
        if l2 {
            in1 &= !0x02;
        }
        if u2 {
            in1 &= !0x04;
        }
        if d2 {
            in1 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x80;
        }
        self.in1 = in1;

        let mut dsw0 = if input.dip_a != 0 { input.dip_a } else { 0xFB };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw0 |= 0x02,
            Difficulty::Hard | Difficulty::Hardest => dsw0 &= !0x02,
        }
        self.dsw0 = dsw0;
        self.dsw1 = if input.dip_b != 0 { input.dip_b & 0x7F } else { 0x1F };
    }

    fn render(&mut self) {
        let flip = ((self.video_control & 0x80) != 0) ^ ((self.dsw1 & 0x20) != 0);
        let page = usize::from(self.video_control & 0x04) << 8;
        let scrolly = usize::from(self.scroll);
        let bg_count = self.gfx_bg_count.max(1);
        let fg_count = self.gfx_fg_count.max(1);

        // 1. Background 16x32 tilemap of 16x16 tiles (TILEMAP_SCAN_COLS_FLIP_X, 256x512)
        let rgba = self.fb.rgba_mut();
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let my = (uy + scrolly) & 511;
            let row = my >> 4;
            let raw_ty = my & 15;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let col = ux >> 4;
                let tx = ux & 15;
                let tile_idx = (15 - col) * 32 + row;
                let code = (((usize::from(self.bg_videoram[page | 0x200 | tile_idx]) & 1) << 8)
                    | usize::from(self.bg_videoram[page | tile_idx]))
                    % bg_count;
                let ty = if (tile_idx & 0x10) != 0 { 15 - raw_ty } else { raw_ty };
                let pen = self.gfx_bg[code * 256 + ty * 16 + tx];
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[16 + usize::from(pen)]);
            }
        }

        // 2. Sprites (0x0780..0x07E0 -> 24 entries of 4 bytes)
        for offs in (0..0x60).step_by(4) {
            let base = 0x0780 + offs;
            let attr = self.ram[base];
            if (attr & 0x01) == 0 {
                continue;
            }
            let code = (usize::from(attr & 0x10) << 4) | usize::from(self.ram[base + 1]);
            let color = usize::from((attr & 0x08) >> 3);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x02) != 0;
            let mut sx = 240 - i32::from(self.ram[base + 3]);
            let mut sy = i32::from(240u8.wrapping_sub(self.ram[base + 2]));

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            blit_tile(
                &mut self.fb,
                &self.gfx_spr,
                self.gfx_spr_count,
                16,
                16,
                code,
                &self.palette,
                color * 8,
                sx,
                sy - 8,
                flipx,
                flipy,
                Some(0),
            );
        }

        // 3. Foreground 32x32 tilemap of 8x8 tiles (TILEMAP_SCAN_COLS_FLIP_X, pen 0 transparent)
        let fg_color =
            usize::from(((self.video_control & 0x01) << 1) | ((self.video_control & 0x02) >> 1));
        let fg_color_base = 32 + fg_color * 8;
        let rgba = self.fb.rgba_mut();
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let row = uy >> 3;
            let ty = uy & 7;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let col = ux >> 3;
                let tx = ux & 7;
                let tile_idx = (31 - col) * 32 + row;
                let code = (((usize::from(self.fg_videoram[0x400 | tile_idx]) & 0x07) << 8)
                    | usize::from(self.fg_videoram[tile_idx]))
                    % fg_count;
                let pen = self.gfx_fg[code * 64 + ty * 8 + tx];
                if pen == 0 {
                    continue;
                }
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4]
                    .copy_from_slice(&self.palette[(fg_color_base + usize::from(pen)) & 63]);
            }
        }
    }
}

impl ArcadeDriver for MyststonBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MOS 6502 @ 1.5 MHz, Dual AY-3-8910 @ 1.5 MHz, 256x240 Rotate270 @ 57.44 Hz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.synth.begin_frame();
        let line_cycles = scale_cycles(DECO_CPU_CYCLES_PER_LINE, self.config.cpu_speed_percent);

        for scanline in 0..DECO_VTOTAL {
            self.vblank = !(8..248).contains(&scanline);
            if (8..=248).contains(&scanline) && (scanline - 8).is_multiple_of(16) {
                self.main_irq = true;
            }
            {
                let mut bus = MyststonBus {
                    rom: &self.main_rom,
                    ram: &mut self.ram,
                    fg_videoram: &mut self.fg_videoram,
                    bg_videoram: &mut self.bg_videoram,
                    paletteram: &mut self.paletteram,
                    palette: &mut self.palette,
                    weights_rg: &self.weights_rg,
                    weights_b: &self.weights_b,
                    scroll: &mut self.scroll,
                    video_control: &mut self.video_control,
                    ay_data: &mut self.ay_data,
                    ay_select: &mut self.ay_select,
                    main_irq: &mut self.main_irq,
                    coin_nmi: self.coin_nmi,
                    vblank: self.vblank,
                    in0: self.in0,
                    in1: self.in1,
                    dsw0: self.dsw0,
                    dsw1: self.dsw1,
                    synth: &mut self.synth,
                };
                let target = self.cpu.cycles().saturating_add(line_cycles);
                while self.cpu.cycles() < target {
                    self.cpu.step(&mut bus);
                }
            }
            self.synth.advance_for_cycles(DECO_CPU_CYCLES_PER_LINE, CLOCK_1_5_MHZ, render_audio);
        }

        self.synth.finish_frame(DECO_REFRESH_MILLI_HZ, render_audio);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        self.cpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.ram.fill(0);
        self.fg_videoram.fill(0);
        self.bg_videoram.fill(0);
        self.paletteram = [0; 32];
        self.palette[..32].fill([0, 0, 0, 0xFF]);
        self.palette[32..64].copy_from_slice(&self.prom_colors);
        self.scroll = 0;
        self.video_control = 0;
        self.ay_data = 0;
        self.ay_select = 0;
        self.main_irq = false;
        self.coin_nmi = false;
        self.vblank = false;
        self.synth.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 240, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MYST", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.ram);
            io.bytes(&mut self.fg_videoram);
            io.bytes(&mut self.bg_videoram);
            io.bytes(&mut self.paletteram);
            state_palette(&mut self.palette, io);
            self.scroll.state(io);
            self.video_control.state(io);
            self.ay_data.state(io);
            self.ay_select.state(io);
            self.main_irq.state(io);
            self.coin_nmi.state(io);
            self.vblank.state(io);
            self.synth.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// =============================================================================
// 5. Acrobatic Dog-Fight (dogfgt.cpp)
// =============================================================================

struct DogfgtBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    main_irq_vec: u16,
    gfx_tiles: Vec<u8>,
    gfx_tiles_count: usize,
    gfx_sprites: Vec<u8>,
    gfx_sprites_count: usize,
    prom_colors: [[u8; 4]; 64],
    maincpu: Cpu6502,
    subcpu: Cpu6502,
    sharedram: Vec<u8>,
    sub_ram: Vec<u8>,
    bgvideoram: Vec<u8>,
    spriteram: Vec<u8>,
    bitmapram: Vec<u8>,
    paletteram: [u8; 16],
    palette: [[u8; 4]; 80],
    bm_plane: u8,
    pixcolor: u8,
    scroll: [u8; 4],
    control: u8,
    soundcontrol: u8,
    flip_screen: bool,
    main_irq_hold: bool,
    sub_irq: bool,
    soundlatch: SoundLatch,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    synth: ClassicPsgDacSynth,
    fb: Framebuffer,
}

fn create_dogfgt(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    main_rom.resize(0x10000, 0xFF);
    let mut sub_rom = rom_set.require_region("subcpu")?.to_vec();
    sub_rom.resize(0x10000, 0xFF);
    let main_irq_vec = rom_irq_vec_6502(&main_rom);

    let tile_rom = rom_set.require_region("tiles")?;
    let spr_rom = rom_set.require_region("sprites")?;
    let proms = rom_set.require_region("proms")?;

    let tile_plane_bytes = tile_rom.len() / 3;
    let gfx_tiles_count = tile_plane_bytes / 32;
    let tile_plane_bits = tile_plane_bytes * 8;
    let tile_planes = [tile_plane_bits * 2, tile_plane_bits, 0];
    let tile_x = [135, 134, 133, 132, 131, 130, 129, 128, 7, 6, 5, 4, 3, 2, 1, 0];
    let tile_y = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let gfx_tiles = decode_gfx_count(
        tile_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &tile_planes,
            x_offsets: &tile_x,
            y_offsets: &tile_y,
            char_increment: 256,
        },
        gfx_tiles_count,
    );

    let spr_plane_bytes = spr_rom.len() / 3;
    let gfx_sprites_count = spr_plane_bytes / 32;
    let spr_plane_bits = spr_plane_bytes * 8;
    let spr_planes = [spr_plane_bits * 2, spr_plane_bits, 0];
    let spr_x = [7, 6, 5, 4, 3, 2, 1, 0, 135, 134, 133, 132, 131, 130, 129, 128];
    let gfx_sprites = decode_gfx_count(
        spr_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &spr_x,
            y_offsets: &tile_y,
            char_increment: 256,
        },
        gfx_sprites_count,
    );

    let mut prom_colors = [[0, 0, 0, 0xFF]; 64];
    for (i, entry) in prom_colors.iter_mut().enumerate() {
        let p = proms.get(i).copied().unwrap_or(0);
        let r = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
        let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
        let b = 0x47 * ((p >> 6) & 1) + 0x97 * ((p >> 7) & 1);
        *entry = [r, g, b, 0xFF];
    }

    let mut board = DogfgtBoard {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        sub_rom,
        main_irq_vec,
        gfx_tiles,
        gfx_tiles_count,
        gfx_sprites,
        gfx_sprites_count,
        prom_colors,
        maincpu: Cpu6502::new(Cpu6502Variant::Nmos),
        subcpu: Cpu6502::new(Cpu6502Variant::Nmos),
        sharedram: vec![0; 0x0800],
        sub_ram: vec![0; 0x0800],
        bgvideoram: vec![0; 0x0800],
        spriteram: vec![0; 0x0060],
        bitmapram: vec![0; 0x6000],
        paletteram: [0; 16],
        palette: [[0, 0, 0, 0xFF]; 80],
        bm_plane: 0,
        pixcolor: 0,
        scroll: [0; 4],
        control: 0,
        soundcontrol: 0,
        flip_screen: false,
        main_irq_hold: false,
        sub_irq: false,
        soundlatch: SoundLatch::default(),
        vblank: false,
        p1_in: 0xFF,
        p2_in: 0xFF,
        dsw1: 0x3B,
        dsw2: 0x7F,
        dsw3: 0x01,
        synth: ClassicPsgDacSynth::new(PsgChip::Ym2149, CLOCK_1_5_MHZ, 0.30, false, 0.0),
        fb: Framebuffer::new(256, 240),
    };
    board.reset();
    Ok(Box::new(board))
}

struct DogfgtMainBus<'a> {
    rom: &'a [u8],
    sharedram: &'a mut [u8],
    bgvideoram: &'a mut [u8],
    spriteram: &'a mut [u8],
    bitmapram: &'a mut [u8],
    paletteram: &'a mut [u8; 16],
    palette: &'a mut [[u8; 4]; 80],
    bm_plane: &'a mut u8,
    pixcolor: &'a mut u8,
    scroll: &'a mut [u8; 4],
    control: &'a mut u8,
    soundcontrol: &'a mut u8,
    flip_screen: &'a mut bool,
    main_irq_hold: &'a mut bool,
    sub_irq: &'a mut bool,
    soundlatch: &'a mut SoundLatch,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    synth: &'a mut ClassicPsgDacSynth,
}

impl Bus6502 for DogfgtMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.sharedram[usize::from(addr)],
            0x1800 => self.p1_in,
            0x1810 => self.p2_in,
            0x1820 => self.dsw1,
            0x1830 => {
                // Bit 7: active-low VBlank
                let mut v = self.dsw2 | 0x80;
                if self.vblank {
                    v &= !0x80;
                }
                v
            }
            0x2000..=0x3FFF => {
                if *self.bm_plane <= 2 {
                    self.bitmapram
                        [usize::from(addr - 0x2000) + 0x2000 * usize::from(*self.bm_plane)]
                } else {
                    0
                }
            }
            0x8000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.sharedram[usize::from(addr)] = val,
            0x0F80..=0x0FDF => self.spriteram[usize::from(addr - 0x0F80)] = val,
            0x1000..=0x17FF => self.bgvideoram[usize::from(addr - 0x1000)] = val,
            0x1800 => {
                *self.pixcolor = ((val & 0x01) << 1) | ((val & 0x02) >> 1);
                *self.flip_screen = ((val & 0x80) != 0) ^ ((!self.dsw3 & 0x01) != 0);
                *self.control = val;
            }
            0x1810 => {
                if (val & 0x04) != 0 {
                    *self.sub_irq = true;
                }
            }
            0x1820..=0x1823 => self.scroll[usize::from(addr - 0x1820)] = val,
            0x1824 => *self.bm_plane = val,
            0x1830 => self.soundlatch.write(val),
            0x1840 => {
                if (*self.soundcontrol & 0x20) != 0 && (val & 0x20) == 0 {
                    let data = self.soundlatch.read();
                    self.synth.data_address_w(0, *self.soundcontrol >> 4, data);
                }
                if (*self.soundcontrol & 0x80) != 0 && (val & 0x80) == 0 {
                    let data = self.soundlatch.read();
                    self.synth.data_address_w(1, *self.soundcontrol >> 6, data);
                }
                *self.soundcontrol = val;
            }
            0x1870..=0x187F => {
                let idx = usize::from(addr - 0x1870);
                self.paletteram[idx] = val;
                self.palette[idx] = decode_bgr233(val);
            }
            0x2000..=0x3FFF if *self.bm_plane <= 2 => {
                self.bitmapram[usize::from(addr - 0x2000) + 0x2000 * usize::from(*self.bm_plane)] =
                    val;
            }
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        *self.main_irq_hold
    }
}

struct DogfgtSubBus<'a> {
    rom: &'a [u8],
    sub_ram: &'a mut [u8],
    sharedram: &'a mut [u8],
    sub_irq: &'a mut bool,
}

impl Bus6502 for DogfgtSubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.sub_ram[usize::from(addr)],
            0x2000..=0x27FF => self.sharedram[usize::from(addr - 0x2000)],
            0x8000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.sub_ram[usize::from(addr)] = val,
            0x2000..=0x27FF => self.sharedram[usize::from(addr - 0x2000)] = val,
            0x4000 => *self.sub_irq = false,
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        *self.sub_irq
    }
}

impl DogfgtBoard {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let (u2, d2, l2, r2) = player_dirs(input, 1);

        let mut in1 = 0xFFu8;
        if r1 {
            in1 &= !0x01;
        }
        if l1 {
            in1 &= !0x02;
        }
        if u1 {
            in1 &= !0x04;
        }
        if d1 {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN3) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x80;
        }
        self.p1_in = in1;

        let mut in2 = 0xFFu8;
        if r2 {
            in2 &= !0x01;
        }
        if l2 {
            in2 &= !0x02;
        }
        if u2 {
            in2 &= !0x04;
        }
        if d2 {
            in2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN3) {
            in2 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in2 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in2 &= !0x80;
        }
        self.p2_in = in2;

        let mut dsw1 = if input.dip_a != 0 { input.dip_a } else { 0x3B };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw1 |= 0x02,
            Difficulty::Hard | Difficulty::Hardest => dsw1 &= !0x02,
        }
        self.dsw1 = dsw1;

        let mut dsw2 = if input.dip_b != 0 { (input.dip_b & 0x3C) | 0x43 } else { 0x7F };
        if p1.has(ArcadePad::BTN1) {
            dsw2 &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            dsw2 &= !0x02;
        }
        self.dsw2 = dsw2;
        self.dsw3 = 0x01; // Flip screen off
    }

    fn render(&mut self) {
        let flip = self.flip_screen;
        let scrollx = (usize::from(self.scroll[0]) + 256 * usize::from(self.scroll[1]) + 256) & 511;
        let scrolly = (usize::from(self.scroll[2]) + 256 * usize::from(self.scroll[3])) & 511;
        let tile_count = self.gfx_tiles_count.max(1);

        // 1. Background 32x32 16x16 scrolling tilemap (TILEMAP_SCAN_ROWS, 512x512)
        let rgba = self.fb.rgba_mut();
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let my = (uy + scrolly) & 511;
            let row = my >> 4;
            let ty = my & 15;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let mx = (ux + scrollx) & 511;
                let col = mx >> 4;
                let tx = mx & 15;
                let tile_idx = row * 32 + col;
                let code = usize::from(self.bgvideoram[tile_idx]) % tile_count;
                let color = usize::from(self.bgvideoram[tile_idx + 0x400] & 0x03);
                let pen = self.gfx_tiles[code * 256 + ty * 16 + tx];
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4]
                    .copy_from_slice(&self.palette[16 + color * 8 + usize::from(pen)]);
            }
        }

        // 2. Sprites (24 entries, 4 bytes each)
        for offs in (0..0x60).step_by(4) {
            let attr = self.spriteram[offs];
            if (attr & 0x01) == 0 {
                continue;
            }
            let mut sx = i32::from(self.spriteram[offs + 3]);
            let mut sy = i32::from(241u8.wrapping_sub(self.spriteram[offs + 2]));
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x02) != 0;
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            let code = usize::from(self.spriteram[offs + 1]) + (usize::from(attr & 0x30) << 4);
            let color = usize::from((attr & 0x08) >> 3);
            blit_tile(
                &mut self.fb,
                &self.gfx_sprites,
                self.gfx_sprites_count,
                16,
                16,
                code,
                &self.palette,
                color * 8,
                sx,
                sy - 8,
                flipx,
                flipy,
                Some(0),
            );
        }

        // 3. Foreground 256x256 3bpp planar bitmap (color 0 transparent)
        let pix_base = 48 + 8 * usize::from(self.pixcolor & 3);
        let rgba = self.fb.rgba_mut();
        for offset in 0..0x2000usize {
            let b0 = self.bitmapram[offset];
            let b1 = self.bitmapram[offset + 0x2000];
            let b2 = self.bitmapram[offset + 0x4000];
            if (b0 | b1 | b2) == 0 {
                continue;
            }
            let x = 8 * (offset >> 8);
            let y = offset & 0xFF;
            let py = if flip { y ^ 0xFF } else { y };
            if !(8..248).contains(&py) {
                continue;
            }
            let dst_row = (py - 8) * 256;
            for subx in 0..8usize {
                let c = ((b0 >> subx) & 1) | (((b1 >> subx) & 1) << 1) | (((b2 >> subx) & 1) << 2);
                if c == 0 {
                    continue;
                }
                let px = if flip { (x + subx) ^ 0xFF } else { x + subx };
                let off = (dst_row + px) * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[pix_base + usize::from(c)]);
            }
        }
    }
}

impl ArcadeDriver for DogfgtBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual MOS 6502 @ 1.5 MHz, Dual YM2149 @ 1.5 MHz, 3bpp Bitmap + BG + Sprites, 256x240 Horizontal"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.synth.begin_frame();
        let line_cycles = scale_cycles(DECO_CPU_CYCLES_PER_LINE, self.config.cpu_speed_percent);

        for scanline in 0..DECO_VTOTAL {
            self.vblank = !(8..248).contains(&scanline);
            if (8..256).contains(&scanline) && (scanline - 8).is_multiple_of(16) {
                self.main_irq_hold = true;
            }

            {
                let mut main_bus = DogfgtMainBus {
                    rom: &self.main_rom,
                    sharedram: &mut self.sharedram,
                    bgvideoram: &mut self.bgvideoram,
                    spriteram: &mut self.spriteram,
                    bitmapram: &mut self.bitmapram,
                    paletteram: &mut self.paletteram,
                    palette: &mut self.palette,
                    bm_plane: &mut self.bm_plane,
                    pixcolor: &mut self.pixcolor,
                    scroll: &mut self.scroll,
                    control: &mut self.control,
                    soundcontrol: &mut self.soundcontrol,
                    flip_screen: &mut self.flip_screen,
                    main_irq_hold: &mut self.main_irq_hold,
                    sub_irq: &mut self.sub_irq,
                    soundlatch: &mut self.soundlatch,
                    vblank: self.vblank,
                    p1_in: self.p1_in,
                    p2_in: self.p2_in,
                    dsw1: self.dsw1,
                    dsw2: self.dsw2,
                    dsw3: self.dsw3,
                    synth: &mut self.synth,
                };
                step_6502_hold(
                    &mut self.maincpu,
                    &mut main_bus,
                    line_cycles,
                    self.main_irq_vec,
                    |b| *b.main_irq_hold = false,
                );
            }

            {
                let mut sub_bus = DogfgtSubBus {
                    rom: &self.sub_rom,
                    sub_ram: &mut self.sub_ram,
                    sharedram: &mut self.sharedram,
                    sub_irq: &mut self.sub_irq,
                };
                let target = self.subcpu.cycles().saturating_add(line_cycles);
                while self.subcpu.cycles() < target {
                    self.subcpu.step(&mut sub_bus);
                }
            }

            self.synth.advance_for_cycles(DECO_CPU_CYCLES_PER_LINE, CLOCK_1_5_MHZ, render_audio);
        }

        self.synth.finish_frame(DECO_REFRESH_MILLI_HZ, render_audio);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        self.maincpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.subcpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.sharedram.fill(0);
        self.sub_ram.fill(0);
        self.bgvideoram.fill(0);
        self.spriteram.fill(0);
        self.bitmapram.fill(0);
        self.paletteram = [0; 16];
        self.palette[..16].fill(decode_bgr233(0));
        self.palette[16..80].copy_from_slice(&self.prom_colors);
        self.bm_plane = 0;
        self.pixcolor = 0;
        self.scroll = [0; 4];
        self.control = 0;
        self.soundcontrol = 0;
        self.flip_screen = false;
        self.main_irq_hold = false;
        self.sub_irq = false;
        self.soundlatch.reset();
        self.vblank = false;
        self.synth.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 240, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DFGT", 1, |io, _| {
            self.maincpu.state(io);
            self.subcpu.state(io);
            io.bytes(&mut self.sharedram);
            io.bytes(&mut self.sub_ram);
            io.bytes(&mut self.bgvideoram);
            io.bytes(&mut self.spriteram);
            io.bytes(&mut self.bitmapram);
            io.bytes(&mut self.paletteram);
            state_palette(&mut self.palette, io);
            self.bm_plane.state(io);
            self.pixcolor.state(io);
            io.bytes(&mut self.scroll);
            self.control.state(io);
            self.soundcontrol.state(io);
            self.flip_screen.state(io);
            self.main_irq_hold.state(io);
            self.sub_irq.state(io);
            self.soundlatch.state(io);
            self.vblank.state(io);
            self.synth.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.sharedram)
    }
}

// =============================================================================
// 6. Syusse Oozumou (ssozumo.cpp)
// =============================================================================

const SSOZUMO_AUDIO_HZ: u64 = 975_000;

struct SsozumoBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    main_irq_vec: u16,
    gfx_fg: Vec<u8>,
    gfx_fg_count: usize,
    gfx_bg: Vec<u8>,
    gfx_sprites: Vec<u8>,
    prom_colors: [[u8; 4]; 64],
    maincpu: Cpu6502,
    audiocpu: Cpu6502,
    main_ram: Vec<u8>,  // 0x0800 bytes; spriteram is 0x0780..0x0800
    extra_ram: Vec<u8>, // 0x3400..0x37FF
    audio_ram: Vec<u8>, // 0x0200 bytes
    videoram0: Vec<u8>, // BG 0x200
    colorram0: Vec<u8>, // BG 0x200
    videoram1: Vec<u8>, // FG 0x400
    colorram1: Vec<u8>, // FG 0x400
    paletteram: [u8; 48],
    palette: [[u8; 4]; 80],
    scroll: u8,
    color_bank: u8,
    flip_screen: bool,
    main_irq_hold: bool,
    coin_nmi: bool,
    sound_nmi_mask: u8,
    audio_nmi_pulse: u8,
    audio_cyc_rem: u64,
    soundlatch: SoundLatch,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
    synth: ClassicPsgDacSynth,
    fb: Framebuffer,
}

fn create_ssozumo(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    main_rom.resize(0x10000, 0xFF);
    let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    audio_rom.resize(0x10000, 0xFF);
    let main_irq_vec = rom_irq_vec_6502(&main_rom);

    let fg_rom = rom_set.require_region("fgtiles")?;
    let bg_rom = rom_set.require_region("bgtiles")?;
    let spr_rom = rom_set.require_region("sprites")?;
    let proms = rom_set.require_region("proms")?;

    let (gfx_fg, gfx_fg_count) = decode_8x8x3_planar(fg_rom);

    let tile_x = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let tile_y = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let bg_planes = [2 * 256 * 16 * 16, 256 * 16 * 16, 0];
    let gfx_bg = decode_gfx_count(
        bg_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &bg_planes,
            x_offsets: &tile_x,
            y_offsets: &tile_y,
            char_increment: 256,
        },
        256,
    );

    let spr_planes = [2 * 1280 * 16 * 16, 1280 * 16 * 16, 0];
    let gfx_sprites = decode_gfx_count(
        spr_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &tile_x,
            y_offsets: &tile_y,
            char_increment: 256,
        },
        1280,
    );

    let mut prom_colors = [[0, 0, 0, 0xFF]; 64];
    for (i, entry) in prom_colors.iter_mut().enumerate() {
        let rg = proms.get(i).copied().unwrap_or(0);
        let b = proms.get(64 + i).copied().unwrap_or(0);
        *entry = [decode_4bit_res(rg & 0x0F), decode_4bit_res(rg >> 4), decode_4bit_res(b), 0xFF];
    }

    let mut board = SsozumoBoard {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        audio_rom,
        main_irq_vec,
        gfx_fg,
        gfx_fg_count,
        gfx_bg,
        gfx_sprites,
        prom_colors,
        maincpu: Cpu6502::new(Cpu6502Variant::Nmos),
        audiocpu: Cpu6502::new(Cpu6502Variant::Nmos),
        main_ram: vec![0; 0x0800],
        extra_ram: vec![0; 0x0400],
        audio_ram: vec![0; 0x0200],
        videoram0: vec![0; 0x0200],
        colorram0: vec![0; 0x0200],
        videoram1: vec![0; 0x0400],
        colorram1: vec![0; 0x0400],
        paletteram: [0; 48],
        palette: [[0, 0, 0, 0xFF]; 80],
        scroll: 0,
        color_bank: 0,
        flip_screen: false,
        main_irq_hold: false,
        coin_nmi: false,
        sound_nmi_mask: 0,
        audio_nmi_pulse: 0,
        audio_cyc_rem: 0,
        soundlatch: SoundLatch::default(),
        vblank: false,
        p1_in: 0xFF,
        p2_in: 0xFF,
        dsw1: 0x1F,
        dsw2: 0xFD,
        synth: ClassicPsgDacSynth::new(PsgChip::Ym2149, CLOCK_1_5_MHZ, 0.30, true, 0.30),
        fb: Framebuffer::new(256, 240),
    };
    board.reset();
    Ok(Box::new(board))
}

struct SsozumoMainBus<'a> {
    rom: &'a [u8],
    main_ram: &'a mut [u8],
    extra_ram: &'a mut [u8],
    videoram0: &'a mut [u8],
    colorram0: &'a mut [u8],
    videoram1: &'a mut [u8],
    colorram1: &'a mut [u8],
    paletteram: &'a mut [u8; 48],
    palette: &'a mut [[u8; 4]; 80],
    scroll: &'a mut u8,
    color_bank: &'a mut u8,
    flip_screen: &'a mut bool,
    main_irq_hold: &'a mut bool,
    coin_nmi: bool,
    soundlatch: &'a mut SoundLatch,
    vblank: bool,
    p1_in: u8,
    p2_in: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Bus6502 for SsozumoMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.main_ram[usize::from(addr)],
            0x2000..=0x23FF => self.videoram1[usize::from(addr - 0x2000)],
            0x2400..=0x27FF => self.colorram1[usize::from(addr - 0x2400)],
            0x3000..=0x31FF => self.videoram0[usize::from(addr - 0x3000)],
            0x3200..=0x33FF => self.colorram0[usize::from(addr - 0x3200)],
            0x3400..=0x37FF => self.extra_ram[usize::from(addr - 0x3400)],
            0x4000 => self.p1_in,
            0x4010 => self.p2_in,
            0x4020 => self.dsw2,
            0x4030 => {
                // Bit 7: active-low VBlank
                let mut v = self.dsw1 | 0x80;
                if self.vblank {
                    v &= !0x80;
                }
                v
            }
            0x4050..=0x407F => self.paletteram[usize::from(addr - 0x4050)],
            0x6000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.main_ram[usize::from(addr)] = val,
            0x2000..=0x23FF => self.videoram1[usize::from(addr - 0x2000)] = val,
            0x2400..=0x27FF => self.colorram1[usize::from(addr - 0x2400)] = val,
            0x3000..=0x31FF => self.videoram0[usize::from(addr - 0x3000)] = val,
            0x3200..=0x33FF => self.colorram0[usize::from(addr - 0x3200)] = val,
            0x3400..=0x37FF => self.extra_ram[usize::from(addr - 0x3400)] = val,
            0x4000 => {
                *self.flip_screen = (val & 0x80) != 0;
                *self.color_bank = val & 0x03;
            }
            0x4010 => self.soundlatch.write(val),
            0x4020 => *self.scroll = val,
            0x4050..=0x407F => {
                let off = usize::from(addr - 0x4050);
                self.paletteram[off] = val;
                let idx = off & 0x0F;
                let r = decode_4bit_res(self.paletteram[idx]);
                let g = decode_4bit_res(self.paletteram[idx | 0x10]);
                let b = decode_4bit_res(self.paletteram[idx | 0x20]);
                self.palette[64 + idx] = [r, g, b, 0xFF];
            }
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        *self.main_irq_hold
    }

    fn nmi(&mut self) -> bool {
        self.coin_nmi
    }
}

struct SsozumoAudioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8],
    sound_nmi_mask: &'a mut u8,
    audio_nmi_pulse: &'a mut u8,
    soundlatch: &'a mut SoundLatch,
    synth: &'a mut ClassicPsgDacSynth,
}

impl Bus6502 for SsozumoAudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x01FF => self.ram[usize::from(addr)],
            0x2007 => self.soundlatch.read(),
            0x4000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x01FF => self.ram[usize::from(addr)] = val,
            0x2000..=0x2001 => self.synth.data_address_w(0, (addr & 1) as u8, val),
            0x2002..=0x2003 => self.synth.data_address_w(1, (addr & 1) as u8, val),
            0x2004 => self.synth.write_dac(val),
            0x2005 => *self.sound_nmi_mask = val & 1,
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        self.soundlatch.pending
    }

    fn nmi(&mut self) -> bool {
        if *self.audio_nmi_pulse > 0 {
            *self.audio_nmi_pulse -= 1;
            true
        } else {
            false
        }
    }
}

impl SsozumoBoard {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let (u2, d2, l2, r2) = player_dirs(input, 1);

        let coin1 = p1.has(ArcadePad::COIN);
        let coin2 = p2.has(ArcadePad::COIN);
        self.coin_nmi = coin1 || coin2;

        let mut in1 = 0xFFu8;
        if r1 {
            in1 &= !0x01;
        }
        if l1 {
            in1 &= !0x02;
        }
        if u1 {
            in1 &= !0x04;
        }
        if d1 {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if coin2 {
            in1 &= !0x40;
        }
        if coin1 {
            in1 &= !0x80;
        }
        self.p1_in = in1;

        let mut in2 = 0xFFu8;
        if r2 {
            in2 &= !0x01;
        }
        if l2 {
            in2 &= !0x02;
        }
        if u2 {
            in2 &= !0x04;
        }
        if d2 {
            in2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in2 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in2 &= !0x80;
        }
        self.p2_in = in2;

        self.dsw1 = if input.dip_a != 0 { input.dip_a & 0x7F } else { 0x1F };
        let mut dsw2 = if input.dip_b != 0 { input.dip_b } else { 0xFD };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw2 |= 0x01,
            Difficulty::Hard | Difficulty::Hardest => dsw2 &= !0x01,
        }
        self.dsw2 = dsw2;
    }

    fn render(&mut self) {
        let flip = self.flip_screen;
        let scrolly = usize::from(self.scroll);
        let fg_count = self.gfx_fg_count.max(1);

        // 1. Background 16x32 16x16 tilemap (TILEMAP_SCAN_COLS_FLIP_X, 256x512)
        let rgba = self.fb.rgba_mut();
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let my = (uy + scrolly) & 511;
            let row = my >> 4;
            let raw_ty = my & 15;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let col = ux >> 4;
                let tx = ux & 15;
                let tile_idx = (15 - col) * 32 + row;
                let attr = self.colorram0[tile_idx];
                let code =
                    (usize::from(self.videoram0[tile_idx]) + (usize::from(attr & 0x08) << 5)) & 255;
                let color = usize::from((attr & 0x30) >> 4);
                let ty = if (tile_idx % 32) >= 16 { 15 - raw_ty } else { raw_ty };
                let pen = self.gfx_bg[code * 256 + ty * 16 + tx];
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4]
                    .copy_from_slice(&self.palette[32 + color * 8 + usize::from(pen)]);
            }
        }

        // 2. Foreground 32x32 8x8 tilemap (TILEMAP_SCAN_COLS_FLIP_X, pen 0 transparent)
        let fg_color_base = usize::from(self.color_bank & 3) * 8;
        for fy in 0..240usize {
            let sy = fy + 8;
            let uy = if flip { 255 - sy } else { sy };
            let row = uy >> 3;
            let ty = uy & 7;
            let dst_row = fy * 256;
            for fx in 0..256usize {
                let ux = if flip { 255 - fx } else { fx };
                let col = ux >> 3;
                let tx = ux & 7;
                let tile_idx = (31 - col) * 32 + row;
                let code = (usize::from(self.videoram1[tile_idx])
                    + 256 * usize::from(self.colorram1[tile_idx] & 0x07))
                    % fg_count;
                let pen = self.gfx_fg[code * 64 + ty * 8 + tx];
                if pen == 0 {
                    continue;
                }
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[fg_color_base + usize::from(pen)]);
            }
        }

        // 3. Sprites (0x0780..0x0800 -> 32 entries of 4 bytes)
        for offs in (0..0x80).step_by(4) {
            let base = 0x0780 + offs;
            let attr = self.main_ram[base];
            if (attr & 0x01) == 0 {
                continue;
            }
            let code = usize::from(self.main_ram[base + 1]) + (usize::from(attr & 0xF0) << 4);
            let color = usize::from((attr & 0x08) >> 3);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x02) != 0;
            let mut sx = 239 - i32::from(self.main_ram[base + 3]);
            let mut sy = i32::from(240u8.wrapping_sub(self.main_ram[base + 2]));

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            blit_tile(
                &mut self.fb,
                &self.gfx_sprites,
                1280,
                16,
                16,
                code,
                &self.palette,
                64 + color * 8,
                sx,
                sy - 8,
                flipx,
                flipy,
                Some(0),
            );
        }
    }
}

impl ArcadeDriver for SsozumoBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual MOS 6502 (1.5 MHz / 975 kHz), Dual YM2149 + 8-bit DAC, 256x240 Rotate270 @ 57.44 Hz"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.synth.begin_frame();
        let main_line = scale_cycles(DECO_CPU_CYCLES_PER_LINE, self.config.cpu_speed_percent);

        for scanline in 0..DECO_VTOTAL {
            self.vblank = !(8..248).contains(&scanline);
            if scanline == 248 {
                self.main_irq_hold = true;
            }
            if (8..256).contains(&scanline)
                && (scanline - 8).is_multiple_of(16)
                && (self.sound_nmi_mask & 1) != 0
            {
                self.audio_nmi_pulse = 2;
            }

            {
                let mut main_bus = SsozumoMainBus {
                    rom: &self.main_rom,
                    main_ram: &mut self.main_ram,
                    extra_ram: &mut self.extra_ram,
                    videoram0: &mut self.videoram0,
                    colorram0: &mut self.colorram0,
                    videoram1: &mut self.videoram1,
                    colorram1: &mut self.colorram1,
                    paletteram: &mut self.paletteram,
                    palette: &mut self.palette,
                    scroll: &mut self.scroll,
                    color_bank: &mut self.color_bank,
                    flip_screen: &mut self.flip_screen,
                    main_irq_hold: &mut self.main_irq_hold,
                    coin_nmi: self.coin_nmi,
                    soundlatch: &mut self.soundlatch,
                    vblank: self.vblank,
                    p1_in: self.p1_in,
                    p2_in: self.p2_in,
                    dsw1: self.dsw1,
                    dsw2: self.dsw2,
                };
                step_6502_hold(
                    &mut self.maincpu,
                    &mut main_bus,
                    main_line,
                    self.main_irq_vec,
                    |b| *b.main_irq_hold = false,
                );
            }

            // Audio CPU runs at 975 kHz (exact ratio to 1.5 MHz main CPU)
            let audio_num = DECO_CPU_CYCLES_PER_LINE * SSOZUMO_AUDIO_HZ + self.audio_cyc_rem;
            let audio_line = audio_num / CLOCK_1_5_MHZ;
            self.audio_cyc_rem = audio_num % CLOCK_1_5_MHZ;
            {
                let mut audio_bus = SsozumoAudioBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    sound_nmi_mask: &mut self.sound_nmi_mask,
                    audio_nmi_pulse: &mut self.audio_nmi_pulse,
                    soundlatch: &mut self.soundlatch,
                    synth: &mut self.synth,
                };
                let target = self.audiocpu.cycles().saturating_add(audio_line);
                while self.audiocpu.cycles() < target {
                    self.audiocpu.step(&mut audio_bus);
                }
            }

            self.synth.advance_for_cycles(DECO_CPU_CYCLES_PER_LINE, CLOCK_1_5_MHZ, render_audio);
        }

        self.synth.finish_frame(DECO_REFRESH_MILLI_HZ, render_audio);
        if render_video {
            self.render();
        }
    }

    fn reset(&mut self) {
        self.maincpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.audiocpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.main_ram.fill(0);
        self.extra_ram.fill(0);
        self.audio_ram.fill(0);
        self.videoram0.fill(0);
        self.colorram0.fill(0);
        self.videoram1.fill(0);
        self.colorram1.fill(0);
        self.paletteram = [0; 48];
        self.palette[..64].copy_from_slice(&self.prom_colors);
        self.palette[64..80].fill([0, 0, 0, 0xFF]);
        self.scroll = 0;
        self.color_bank = 0;
        self.flip_screen = false;
        self.main_irq_hold = false;
        self.coin_nmi = false;
        self.sound_nmi_mask = 0;
        self.audio_nmi_pulse = 0;
        self.audio_cyc_rem = 0;
        self.soundlatch.reset();
        self.vblank = false;
        self.synth.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 240, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SSZM", 1, |io, _| {
            self.maincpu.state(io);
            self.audiocpu.state(io);
            io.bytes(&mut self.main_ram);
            io.bytes(&mut self.extra_ram);
            io.bytes(&mut self.audio_ram);
            io.bytes(&mut self.videoram0);
            io.bytes(&mut self.colorram0);
            io.bytes(&mut self.videoram1);
            io.bytes(&mut self.colorram1);
            io.bytes(&mut self.paletteram);
            state_palette(&mut self.palette, io);
            self.scroll.state(io);
            self.color_bank.state(io);
            self.flip_screen.state(io);
            self.main_irq_hold.state(io);
            self.coin_nmi.state(io);
            self.sound_nmi_mask.state(io);
            self.audio_nmi_pulse.state(io);
            self.audio_cyc_rem.state(io);
            self.soundlatch.state(io);
            self.vblank.state(io);
            self.synth.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_counts_and_unique_shortnames() {
        assert_eq!(drivers().len(), 6);
        let sets = rom_sets();
        assert_eq!(sets.len(), 14);
        let mut names: Vec<&str> = sets.iter().map(|s| s.shortname).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 14);
        for s in &sets {
            assert!(
                drivers().iter().any(|d| d.driver_id == s.driver_id),
                "missing driver for {}",
                s.shortname
            );
        }
    }

    #[test]
    fn resistor_palettes_are_monotonic() {
        let mut prom = [0u8; 32];
        prom[0] = 0x00;
        prom[1] = 0x07;
        prom[2] = 0x38;
        prom[3] = 0xC0;
        prom[4] = 0xFF;
        let pal = decode_tagteam_palette(&prom);
        assert_eq!(pal[0], [0, 0, 0, 0xFF]);
        assert!(pal[1][0] > pal[0][0]);
        assert!(pal[2][1] > pal[0][1]);
        assert!(pal[3][2] > pal[0][2]);
        assert_eq!(pal[4][0], 255);

        let (w_rg, w_b) = compute_mystston_weights();
        let black = decode_mystston_color(0x00, &w_rg, &w_b);
        let white = decode_mystston_color(0xFF, &w_rg, &w_b);
        assert_eq!(black, [0, 0, 0, 0xFF]);
        assert_eq!(white[0], 255);
        assert_eq!(white[1], 255);
        assert!(white[2] > 200);
    }
}
