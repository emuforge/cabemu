//! Tecmo Ninja Gaiden / Shadow Warriors / Wild Fang / Raiga / Dragon Bowl hardware
//! driver (`gaiden.cpp`).
//!
//! Covers all 15 MAME `mame0289` sets:
//! - Standard Gaiden board: `shadoww`, `shadowwa`, `gaiden`, `ryukendn`, `ryukendna`,
//!   `ryukendnb` (M68000 9.216 MHz + Z80 4 MHz + 2x YM2203 4 MHz + OKIM6295 1 MHz).
//! - Wild Fang / Tecmo Knight: `wildfang`, `wildfangs`, `tknight` (adds MCU protection).
//! - Raiga / Strato Fighter: `stratof`, `raiga`, `raigaa` (adds MCU protection,
//!   independent sprite Y size, and 2-frame sprite buffering).
//! - Dragon Bowl: `drgnbowl`, `drgnbowla` (M68000 10 MHz + Z80 6 MHz + YM2151 4 MHz +
//!   OKIM6295 1 MHz, custom descrambling and bootleg sprite format).
//! - Master Ninja: `mastninj` (bootleg with 2x YM2203 + 2x MSM5205).
//!
//! Derived from audited MAME `mame0289` (`src/mame/tecmo/gaiden.cpp`,
//! `src/mame/tecmo/tecmo_mix.cpp`, `src/mame/shared/tecmo_spr.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM5205, MSM6295, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_msm5205::{BitWidth, Msm5205};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::video::{
    DecodedTiles, TecmoMixerConfig, decode_8x8_packed_msb, decode_16x16_mastninj_tiles,
    decode_16x16_planar4, decode_16x16_row_2x2_packed_msb, draw_gaiden_sprites, xbgr444_to_rgba,
};

/// Registered driver ID for the `gaiden` board family.
pub const DRIVER_ID: &str = "gaiden";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_SCANLINE: u32 = 240;

const WILDFANG_JUMPPOINTS: [i32; 17] = [
    0x0C0C, 0x0CAC, 0x0D42, 0x0DA2, 0x0EEA, 0x112E, 0x1300, 0x13FA, 0x159A, 0x1630, 0x109A, 0x1700,
    0x1750, 0x1806, 0x18D6, 0x1A44, 0x1B52,
];

const RAIGA_JUMPPOINTS_00: [i32; 64] = [
    0x6669, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0x4A46, -1, -1, 0x6704, -2, -1, -1,
    -1, -1, -1, -1, -2, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -2, -1, -1, -1, -1,
    0x4E75, -1, -1, -1, -2, -1, 0x4E71, 0x60FC, -1, 0x7288, -1, -1, -1, -1, -1, -1, -1, -1, -1,
];

const RAIGA_JUMPPOINTS_OTHER: [i32; 64] = [
    0x5457, 0x494E, 0x5F4B, 0x4149, 0x5345, 0x525F, 0x4D49, 0x5941, 0x5241, 0x5349, 0x4D4F, 0x4A49,
    -1, -1, -1, -1, -1, -1, -2, 0x594F, -1, 0x4E75, -1, -1, -1, -2, -1, -1, 0x4E75, -1, 0x5349, -1,
    -1, -1, -1, 0x4E75, -1, 0x4849, -1, -1, -2, -1, -1, 0x524F, -1, -1, -1, -1, -1, -2, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
];

/// Sub-hardware variant within the `gaiden` family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GaidenVariant {
    Shadoww,
    Wildfang,
    Raiga,
    Drgnbowl,
    Mastninj,
}

impl GaidenVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "wildfang" | "wildfangs" | "tknight" => Self::Wildfang,
            "stratof" | "raiga" | "raigaa" => Self::Raiga,
            "drgnbowl" | "drgnbowla" => Self::Drgnbowl,
            "mastninj" => Self::Mastninj,
            _ => Self::Shadoww,
        }
    }

    const fn is_bootleg(self) -> bool {
        matches!(self, Self::Drgnbowl | Self::Mastninj)
    }

    const fn vis_y_min(self) -> i32 {
        if self.is_bootleg() { 16 } else { 32 }
    }

    const fn m68k_clock_hz(self) -> u64 {
        if self.is_bootleg() { 10_000_000 } else { 9_216_000 }
    }

    const fn z80_clock_hz(self) -> u64 {
        match self {
            Self::Drgnbowl => 6_000_000,
            Self::Mastninj => 5_000_000,
            _ => 4_000_000,
        }
    }

    const fn sprite_sizey_shift(self) -> u32 {
        if matches!(self, Self::Raiga) { 2 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug)]
struct Bitswap24;

impl Bitswap24 {
    /// Descramble `drgnbowl` main CPU ROM (swap address bits 15 and 16).
    fn descramble_drgnbowl_cpu(rom: &mut [u8]) {
        let orig = rom.to_vec();
        for (i, dst) in rom.iter_mut().enumerate() {
            let b15 = (i >> 15) & 1;
            let b16 = (i >> 16) & 1;
            let src_idx = (i & !((1 << 15) | (1 << 16))) | (b15 << 16) | (b16 << 15);
            if src_idx < orig.len() {
                *dst = orig[src_idx];
            }
        }
    }

    /// Descramble `drgnbowl` BG tiles ROM.
    fn descramble_drgnbowl_bgtiles(rom: &mut [u8]) {
        let orig = rom.to_vec();
        for (i, dst) in rom.iter_mut().enumerate() {
            let src_idx = (i & !0x0003_FFFF)
                | (((i >> 16) & 1) << 17)
                | (((i >> 17) & 1) << 16)
                | (((i >> 15) & 1) << 15)
                | (((i >> 14) & 1) << 14)
                | (((i >> 13) & 1) << 13)
                | (((i >> 4) & 1) << 12)
                | (((i >> 3) & 1) << 11)
                | (((i >> 12) & 1) << 10)
                | (((i >> 11) & 1) << 9)
                | (((i >> 10) & 1) << 8)
                | (((i >> 9) & 1) << 7)
                | (((i >> 8) & 1) << 6)
                | (((i >> 7) & 1) << 5)
                | (((i >> 6) & 1) << 4)
                | (((i >> 5) & 1) << 3)
                | (i & 0x07);
            if src_idx < orig.len() {
                *dst = orig[src_idx];
            }
        }
    }

    /// Descramble `mastninj` BG/FG tile ROMs.
    fn descramble_mastninj_gfx(rom: &mut [u8]) {
        let len = rom.len().min(0x80000);
        let orig = rom[..len].to_vec();
        for (i, dst) in rom[..len].iter_mut().enumerate() {
            let src_idx = (i & !0x0000_7FE0)
                | (((i >> 5) & 1) << 14)
                | (((i >> 6) & 1) << 13)
                | (((i >> 14) & 1) << 12)
                | (((i >> 13) & 1) << 11)
                | (((i >> 12) & 1) << 10)
                | (((i >> 11) & 1) << 9)
                | (((i >> 10) & 1) << 8)
                | (((i >> 9) & 1) << 7)
                | (((i >> 8) & 1) << 6)
                | (((i >> 7) & 1) << 5);
            if src_idx < orig.len() {
                *dst = orig[src_idx];
            }
        }
    }
}

/// Sound subsystem for `gaiden` family boards.
struct GaidenAudio {
    variant: GaidenVariant,
    cpu: Z80Cpu,
    rom: Vec<u8>,
    oki_rom: Vec<u8>,
    ram: [u8; 0x0800],
    latch: u8,
    latch_irq: bool,
    ym1: Ym2203,
    ym2: Ym2203,
    ym2151: Ym2151,
    oki: Oki6295,
    msm: [Msm5205; 2],
    adpcm_bank: u8,
    adpcm_toggle: bool,
    adpcm_data: [u8; 2],
    last_sync_cycle: u64,
    ym1_accum: u64,
    ym2_accum: u64,
    ym2151_accum: u64,
    oki_accum: u64,
    msm_accum: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    ym2151_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    msm0_buf: Vec<i16>,
    msm1_buf: Vec<i16>,
    render_audio: bool,
    mixer: AudioMixer,
    samples_per_frame_q16: u64,
    sample_frac_q16: u64,
}

impl GaidenAudio {
    fn new(variant: GaidenVariant, rom: Vec<u8>, oki_rom: Vec<u8>, refresh_hz: f64) -> Self {
        let mut msm = [Msm5205::new(), Msm5205::new()];
        msm[0].set_bit_width(BitWidth::Bit4);
        msm[0].set_prescaler_code(2); // S96_4B
        msm[1].set_bit_width(BitWidth::Bit4);
        let samples_per_frame_q16 =
            ((f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz) * 65536.0).round() as u64;
        Self {
            variant,
            cpu: crate::z80::power_on(),
            rom,
            oki_rom,
            ram: [0; 0x0800],
            latch: 0,
            latch_irq: false,
            ym1: Ym2203::new(),
            ym2: Ym2203::new(),
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            msm,
            adpcm_bank: 0,
            adpcm_toggle: false,
            adpcm_data: [0; 2],
            last_sync_cycle: 0,
            ym1_accum: 0,
            ym2_accum: 0,
            ym2151_accum: 0,
            oki_accum: 0,
            msm_accum: 0,
            ym1_buf: Vec::with_capacity(1024),
            ym2_buf: Vec::with_capacity(1024),
            ym2151_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(256),
            msm0_buf: Vec::with_capacity(256),
            msm1_buf: Vec::with_capacity(256),
            render_audio: true,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            samples_per_frame_q16,
            sample_frac_q16: 0,
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.latch = 0;
        self.latch_irq = false;
        self.ym1.reset();
        self.ym2.reset();
        self.ym2151.reset();
        self.oki.reset();
        self.msm[0].reset();
        self.msm[1].reset();
        self.msm[0].set_bit_width(BitWidth::Bit4);
        self.msm[0].set_prescaler_code(2);
        self.msm[1].set_bit_width(BitWidth::Bit4);
        self.adpcm_bank = 0;
        self.adpcm_toggle = false;
        self.adpcm_data = [0; 2];
        self.last_sync_cycle = self.cpu.cycles();
        self.ym1_accum = 0;
        self.ym2_accum = 0;
        self.ym2151_accum = 0;
        self.oki_accum = 0;
        self.msm_accum = 0;
        self.mixer.reset();
        self.sample_frac_q16 = 0;
    }

    fn write_latch(&mut self, val: u8) {
        self.latch = val;
        if self.variant.is_bootleg() {
            self.latch_irq = true;
        } else {
            self.cpu.nmi();
        }
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.ym1_buf.clear();
        self.ym2_buf.clear();
        self.ym2151_buf.clear();
        self.oki_buf.clear();
        self.msm0_buf.clear();
        self.msm1_buf.clear();
    }

    fn run_until(&mut self, target: u64) {
        let mut cpu = std::mem::replace(&mut self.cpu, crate::z80::power_on());
        {
            let mut bus = GaidenZ80Bus { audio: self };
            cpu.run(&mut bus, target);
            bus.sync_to(cpu.cycles());
        }
        self.cpu = cpu;
    }

    fn finish_frame(&mut self) {
        self.sample_frac_q16 += self.samples_per_frame_q16;
        let frames = (self.sample_frac_q16 >> 16) as usize;
        self.sample_frac_q16 &= 0xFFFF;
        self.mixer.begin_frame(frames);
        if self.render_audio {
            match self.variant {
                GaidenVariant::Drgnbowl => {
                    self.mixer.mix_resampled_sum(&self.ym2151_buf, route(0.40, YM2151));
                    self.mixer.mix_resampled_mono(&self.oki_buf, route(0.50, MSM6295));
                }
                GaidenVariant::Mastninj => {
                    self.mixer.mix_resampled_mono(&self.ym1_buf, DOUBLE);
                    self.mixer.mix_resampled_mono(&self.ym2_buf, DOUBLE);
                    self.mixer.mix_resampled_mono(&self.msm0_buf, route(0.20, MSM5205));
                    self.mixer.mix_resampled_mono(&self.msm1_buf, route(0.20, MSM5205));
                }
                _ => {
                    self.mixer.mix_resampled_mono(&self.ym1_buf, DOUBLE);
                    self.mixer.mix_resampled_mono(&self.ym2_buf, DOUBLE);
                    self.mixer.mix_resampled_mono(&self.oki_buf, route(0.20, MSM6295));
                }
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for GaidenAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GDNA", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.latch.state(io);
            self.latch_irq.state(io);
            self.ym1.state(io);
            self.ym2.state(io);
            self.ym2151.state(io);
            self.oki.state(io);
            self.msm[0].state(io);
            self.msm[1].state(io);
            self.adpcm_bank.state(io);
            self.adpcm_toggle.state(io);
            self.adpcm_data.state(io);
            self.last_sync_cycle.state(io);
            self.ym1_accum.state(io);
            self.ym2_accum.state(io);
            self.ym2151_accum.state(io);
            self.oki_accum.state(io);
            self.msm_accum.state(io);
            self.mixer.state(io);
            self.sample_frac_q16.state(io);
        });
    }
}

struct GaidenZ80Bus<'a> {
    audio: &'a mut GaidenAudio,
}

impl GaidenZ80Bus<'_> {
    fn sync_to(&mut self, at: u64) {
        if at <= self.audio.last_sync_cycle {
            return;
        }
        let dt = at - self.audio.last_sync_cycle;
        self.audio.last_sync_cycle = at;
        let z80_clk = self.audio.variant.z80_clock_hz();

        match self.audio.variant {
            GaidenVariant::Drgnbowl => {
                // YM2151 @ 4 MHz
                self.audio.ym2151_accum =
                    self.audio.ym2151_accum.saturating_add(dt.saturating_mul(4_000_000));
                let ym_step = z80_clk * u64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
                while self.audio.ym2151_accum >= ym_step {
                    self.audio.ym2151_accum -= ym_step;
                    if self.audio.render_audio {
                        let (l, r) = self.audio.ym2151.step_sample();
                        self.audio.ym2151_buf.push(l);
                        self.audio.ym2151_buf.push(r);
                    } else {
                        self.audio.ym2151.step_timers_only(1);
                    }
                }
                // OKI6295 @ 1 MHz
                self.audio.oki_accum =
                    self.audio.oki_accum.saturating_add(dt.saturating_mul(1_000_000));
                let oki_step = z80_clk * u64::from(self.audio.oki.clocks_per_sample());
                while self.audio.oki_accum >= oki_step {
                    self.audio.oki_accum -= oki_step;
                    let s = self.audio.oki.step_sample(&self.audio.oki_rom);
                    if self.audio.render_audio {
                        self.audio.oki_buf.push(s);
                    }
                }
            }
            GaidenVariant::Mastninj => {
                // 2x YM2203 @ 1.25 MHz
                let add = dt.saturating_mul(1_250_000);
                self.audio.ym1_accum = self.audio.ym1_accum.saturating_add(add);
                let step1 = z80_clk * u64::from(self.audio.ym1.clocks_per_sample());
                while self.audio.ym1_accum >= step1 {
                    self.audio.ym1_accum -= step1;
                    if self.audio.render_audio {
                        self.audio.ym1_buf.push(half(
                            self.audio
                                .ym1
                                .step_sample_mixed(route(0.60, YM2203_FM), route(0.15, YM2203_SSG)),
                        ));
                    } else {
                        self.audio.ym1.step_timers_only(1);
                    }
                }
                self.audio.ym2_accum = self.audio.ym2_accum.saturating_add(add);
                let step2 = z80_clk * u64::from(self.audio.ym2.clocks_per_sample());
                while self.audio.ym2_accum >= step2 {
                    self.audio.ym2_accum -= step2;
                    if self.audio.render_audio {
                        self.audio.ym2_buf.push(half(
                            self.audio
                                .ym2
                                .step_sample_mixed(route(0.60, YM2203_FM), route(0.15, YM2203_SSG)),
                        ));
                    } else {
                        self.audio.ym2.step_timers_only(1);
                    }
                }
                // 2x MSM5205 @ 400 kHz / 96 = 4166.67 Hz
                self.audio.msm_accum =
                    self.audio.msm_accum.saturating_add(dt.saturating_mul(400_000));
                let msm_step = z80_clk * 96;
                while self.audio.msm_accum >= msm_step {
                    self.audio.msm_accum -= msm_step;
                    self.audio.adpcm_toggle = !self.audio.adpcm_toggle;
                    let n0 = if self.audio.adpcm_toggle {
                        self.audio.adpcm_data[0] >> 4
                    } else {
                        self.audio.adpcm_data[0] & 0x0F
                    };
                    let n1 = if self.audio.adpcm_toggle {
                        self.audio.adpcm_data[1] >> 4
                    } else {
                        self.audio.adpcm_data[1] & 0x0F
                    };
                    self.audio.msm[0].write_data(n0);
                    self.audio.msm[1].write_data(n1);
                    let s0 = self.audio.msm[0].step_vck();
                    let s1 = self.audio.msm[1].step_vck();
                    if self.audio.render_audio {
                        self.audio.msm0_buf.push(s0);
                        self.audio.msm1_buf.push(s1);
                    }
                }
            }
            _ => {
                // 2x YM2203 @ 4 MHz
                let add = dt.saturating_mul(4_000_000);
                self.audio.ym1_accum = self.audio.ym1_accum.saturating_add(add);
                let step1 = z80_clk * u64::from(self.audio.ym1.clocks_per_sample());
                while self.audio.ym1_accum >= step1 {
                    self.audio.ym1_accum -= step1;
                    if self.audio.render_audio {
                        self.audio.ym1_buf.push(half(
                            self.audio
                                .ym1
                                .step_sample_mixed(route(0.60, YM2203_FM), route(0.15, YM2203_SSG)),
                        ));
                    } else {
                        self.audio.ym1.step_timers_only(1);
                    }
                }
                self.audio.ym2_accum = self.audio.ym2_accum.saturating_add(add);
                let step2 = z80_clk * u64::from(self.audio.ym2.clocks_per_sample());
                while self.audio.ym2_accum >= step2 {
                    self.audio.ym2_accum -= step2;
                    if self.audio.render_audio {
                        self.audio.ym2_buf.push(half(
                            self.audio
                                .ym2
                                .step_sample_mixed(route(0.60, YM2203_FM), route(0.15, YM2203_SSG)),
                        ));
                    } else {
                        self.audio.ym2.step_timers_only(1);
                    }
                }
                // OKI6295 @ 1 MHz
                self.audio.oki_accum =
                    self.audio.oki_accum.saturating_add(dt.saturating_mul(1_000_000));
                let oki_step = z80_clk * u64::from(self.audio.oki.clocks_per_sample());
                while self.audio.oki_accum >= oki_step {
                    self.audio.oki_accum -= oki_step;
                    let s = self.audio.oki.step_sample(&self.audio.oki_rom);
                    if self.audio.render_audio {
                        self.audio.oki_buf.push(s);
                    }
                }
            }
        }
    }
}

impl Z80Bus for GaidenZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.audio.variant {
            GaidenVariant::Drgnbowl => match address {
                0x0000..=0xF7FF => {
                    self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xF800..=0xFFFF => self.audio.ram[usize::from(address & 0x07FF)],
            },
            GaidenVariant::Mastninj => match address {
                0x0000..=0x7FFF => {
                    self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let off = (usize::from(self.audio.adpcm_bank & 7) << 14)
                        | usize::from(address & 0x3FFF);
                    self.audio.rom.get(off).copied().unwrap_or(0xFF)
                }
                0xC400..=0xC401 => {
                    self.sync_to(at);
                    self.audio.ym1.read_port((address & 1) as u8)
                }
                0xC800..=0xC801 => {
                    self.sync_to(at);
                    self.audio.ym2.read_port((address & 1) as u8)
                }
                0xCC00 => {
                    self.audio.latch_irq = false;
                    self.audio.latch
                }
                0xF000..=0xF7FF => self.audio.ram[usize::from(address & 0x07FF)],
                _ => 0xFF,
            },
            _ => match address {
                0x0000..=0xEFFF => {
                    self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xF000..=0xF7FF => self.audio.ram[usize::from(address & 0x07FF)],
                0xF800 => {
                    self.sync_to(at);
                    self.audio.oki.read_status()
                }
                0xF810..=0xF811 => {
                    self.sync_to(at);
                    self.audio.ym1.read_port((address & 1) as u8)
                }
                0xF820..=0xF821 => {
                    self.sync_to(at);
                    self.audio.ym2.read_port((address & 1) as u8)
                }
                // `0xFC00` and the unmapped addresses read 0 (`gaiden.cpp` sound_map, noprw at
                // `0xFC00`); Raiga's sound program polls `0xFC00` and starts no voice on 0.
                0xFC20 => self.audio.latch,
                _ => 0x00,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.audio.variant {
            GaidenVariant::Drgnbowl => {
                if address >= 0xF800 {
                    self.audio.ram[usize::from(address & 0x07FF)] = value;
                }
            }
            GaidenVariant::Mastninj => match address {
                0xC400..=0xC401 => {
                    self.sync_to(at);
                    self.audio.ym1.write_port((address & 1) as u8, value);
                }
                0xC800..=0xC801 => {
                    self.sync_to(at);
                    self.audio.ym2.write_port((address & 1) as u8, value);
                }
                0xD000 => {
                    self.sync_to(at);
                    self.audio.adpcm_data[1] = value;
                }
                0xD400 => {
                    self.sync_to(at);
                    self.audio.msm[0].set_reset((value & 0x08) != 0);
                    self.audio.msm[1].set_reset((value & 0x10) != 0);
                    self.audio.adpcm_bank = value & 0x07;
                }
                0xD800 => {
                    self.sync_to(at);
                    self.audio.adpcm_data[0] = value;
                }
                0xF000..=0xF7FF => self.audio.ram[usize::from(address & 0x07FF)] = value,
                _ => {}
            },
            _ => match address {
                0xF000..=0xF7FF => self.audio.ram[usize::from(address & 0x07FF)] = value,
                0xF800 => {
                    self.sync_to(at);
                    self.audio.oki.write(value, &self.audio.oki_rom);
                }
                0xF810..=0xF811 => {
                    self.sync_to(at);
                    self.audio.ym1.write_port((address & 1) as u8, value);
                }
                0xF820..=0xF821 => {
                    self.sync_to(at);
                    self.audio.ym2.write_port((address & 1) as u8, value);
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        if self.audio.variant == GaidenVariant::Drgnbowl {
            match port & 0xFF {
                0x00..=0x01 => {
                    self.sync_to(at);
                    self.audio.ym2151.read_port((port & 1) as u8)
                }
                0x80 => {
                    self.sync_to(at);
                    self.audio.oki.read_status()
                }
                0xC0 => {
                    self.audio.latch_irq = false;
                    self.audio.latch
                }
                _ => 0xFF,
            }
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if self.audio.variant == GaidenVariant::Drgnbowl {
            match port & 0xFF {
                0x00..=0x01 => {
                    self.sync_to(at);
                    self.audio.ym2151.write_port((port & 1) as u8, value);
                }
                0x80 => {
                    self.sync_to(at);
                    self.audio.oki.write(value, &self.audio.oki_rom);
                }
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_to(at);
        match self.audio.variant {
            GaidenVariant::Drgnbowl | GaidenVariant::Mastninj => self.audio.latch_irq,
            _ => self.audio.ym1.irq(),
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.sync_to(at);
        match self.audio.variant {
            GaidenVariant::Drgnbowl | GaidenVariant::Mastninj => {
                if self.audio.latch_irq {
                    at
                } else {
                    u64::MAX
                }
            }
            _ => {
                if self.audio.ym1.irq() {
                    at
                } else {
                    at.saturating_add(256)
                }
            }
        }
    }

    fn nmi(&mut self, at: u64) -> bool {
        if self.audio.variant == GaidenVariant::Mastninj {
            self.sync_to(at);
            self.audio.adpcm_toggle
        } else {
            false
        }
    }
}

/// Complete Tecmo `gaiden` board driver.
pub struct GaidenBoard {
    desc: &'static RomSetDesc,
    variant: GaidenVariant,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    tx_vram: Vec<u16>,
    fg_vram: Vec<u16>,
    bg_vram: Vec<u16>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    tx_tiles: DecodedTiles,
    fg_tiles: DecodedTiles,
    bg_tiles: DecodedTiles,
    spr_tiles: DecodedTiles,
    tx_scroll_x: i32,
    tx_scroll_y: i32,
    tx_dx: i32,
    tx_dx_flip: i32,
    tx_dy: i32,
    tx_dy_flip: i32,
    fg_scroll_x: i32,
    fg_scroll_y: i32,
    fg_dx: i32,
    fg_dx_flip: i32,
    fg_dy: i32,
    fg_dy_flip: i32,
    bg_scroll_x: i32,
    bg_scroll_y: i32,
    bg_dx: i32,
    bg_dx_flip: i32,
    bg_dy: i32,
    bg_dy_flip: i32,
    spr_offset_y: i8,
    flip_screen: bool,
    irq5_asserted: bool,
    prot: u16,
    jumpcode: u8,
    protmode: bool,
    audio: GaidenAudio,
    tile_bitmap_bg: Vec<u16>,
    tile_bitmap_fg: Vec<u16>,
    tile_bitmap_tx: Vec<u16>,
    sprite_bitmap: Vec<u16>,
    prio_buf: Vec<u8>,
    fb: Framebuffer,
}

impl GaidenBoard {
    /// Creates a new `gaiden` board instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = GaidenVariant::from_shortname(rom_set.desc.shortname);
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let oki_rom = rom_set.region("oki").map_or_else(Vec::new, |r| r.to_vec());
        let tx_rom = rom_set.require_region("txtiles")?;
        let mut bg_rom = rom_set.require_region("bgtiles")?.to_vec();
        let mut fg_rom = rom_set.region("fgtiles").map_or_else(Vec::new, |r| r.to_vec());
        let mut spr_rom = rom_set.require_region("sprites")?.to_vec();

        if variant == GaidenVariant::Drgnbowl {
            if rom_set.desc.shortname == "drgnbowl" {
                Bitswap24::descramble_drgnbowl_cpu(&mut main_rom);
            }
            Bitswap24::descramble_drgnbowl_bgtiles(&mut bg_rom);
            for b in &mut spr_rom {
                *b ^= 0xFF;
            }
        } else if variant == GaidenVariant::Mastninj {
            Bitswap24::descramble_mastninj_gfx(&mut bg_rom);
            Bitswap24::descramble_mastninj_gfx(&mut fg_rom);
            for b in &mut spr_rom {
                *b ^= 0xFF;
            }
        }

        let tx_tiles = decode_8x8_packed_msb(tx_rom);
        let (bg_tiles, fg_tiles, spr_tiles) = match variant {
            GaidenVariant::Drgnbowl => {
                let plane_stride = bg_rom.len() / 4;
                let tile_count = plane_stride / 64;
                let bg =
                    decode_16x16_planar4(&bg_rom, 0x00000, plane_stride, tile_count, [3, 2, 1, 0]);
                let fg =
                    decode_16x16_planar4(&bg_rom, 0x20000, plane_stride, tile_count, [3, 2, 1, 0]);
                let spr_plane = spr_rom.len() / 4;
                let spr_count = spr_plane / 32;
                let spr = decode_16x16_planar4(&spr_rom, 0, spr_plane, spr_count, [0, 1, 2, 3]);
                (bg, fg, spr)
            }
            GaidenVariant::Mastninj => {
                let bg = decode_16x16_mastninj_tiles(&bg_rom);
                let fg = decode_16x16_mastninj_tiles(&fg_rom);
                let spr_plane = spr_rom.len() / 4;
                let spr_count = spr_plane / 32;
                let spr = decode_16x16_planar4(&spr_rom, 0, spr_plane, spr_count, [0, 1, 2, 3]);
                (bg, fg, spr)
            }
            _ => (
                decode_16x16_row_2x2_packed_msb(&bg_rom),
                decode_16x16_row_2x2_packed_msb(&fg_rom),
                decode_8x8_packed_msb(&spr_rom),
            ),
        };

        let audio = GaidenAudio::new(variant, audio_rom, oki_rom, rom_set.desc.screen.refresh_hz);
        let (init_bg_dx, init_fg_dx) = if variant.is_bootleg() { (-248, -252) } else { (0, 0) };

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            config: *config,
            main_cpu: M68kCpu::new(),
            main_rom,
            work_ram: vec![0u8; 0x4000],
            tx_vram: vec![0u16; 0x0800],
            fg_vram: vec![0u16; 0x1000],
            bg_vram: vec![0u16; 0x1000],
            spriteram: vec![0u16; 0x1000],
            spriteram_buf: vec![0u16; 0x1000],
            palette_ram: vec![0u16; 0x1000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x1000],
            tx_tiles,
            fg_tiles,
            bg_tiles,
            spr_tiles,
            tx_scroll_x: 0,
            tx_scroll_y: 0,
            tx_dx: 0,
            tx_dx_flip: 0,
            tx_dy: 0,
            tx_dy_flip: 0,
            fg_scroll_x: 0,
            fg_scroll_y: 0,
            fg_dx: init_fg_dx,
            fg_dx_flip: -init_fg_dx,
            fg_dy: 0,
            fg_dy_flip: 0,
            bg_scroll_x: 0,
            bg_scroll_y: 0,
            bg_dx: init_bg_dx,
            bg_dx_flip: -init_bg_dx,
            bg_dy: 0,
            bg_dy_flip: 0,
            spr_offset_y: 0,
            flip_screen: false,
            irq5_asserted: false,
            prot: 0,
            jumpcode: 0,
            protmode: false,
            audio,
            tile_bitmap_bg: vec![0u16; SCREEN_W * SCREEN_H],
            tile_bitmap_fg: vec![0u16; SCREEN_W * SCREEN_H],
            tile_bitmap_tx: vec![0u16; SCREEN_W * SCREEN_H],
            sprite_bitmap: vec![0u16; SCREEN_W * SCREEN_H],
            prio_buf: vec![0u8; SCREEN_W * SCREEN_H],
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        };
        board.reset();
        Ok(board)
    }

    fn write_palette_word(&mut self, word_idx: usize, val: u16) {
        if word_idx < self.palette_ram.len() {
            self.palette_ram[word_idx] = val;
            self.palette_rgba[word_idx] = xbgr444_to_rgba(val);
        }
    }

    fn write_palette_byte(&mut self, byte_off: usize, val: u8) {
        let word_idx = byte_off >> 1;
        if word_idx < self.palette_ram.len() {
            let mut cur = self.palette_ram[word_idx];
            if (byte_off & 1) == 0 {
                cur = (cur & 0x00FF) | (u16::from(val) << 8);
            } else {
                cur = (cur & 0xFF00) | u16::from(val);
            }
            self.write_palette_word(word_idx, cur);
        }
    }

    fn handle_protection_write(&mut self, data: u8) {
        match self.variant {
            GaidenVariant::Wildfang => match data & 0xF0 {
                0x00 => self.prot = 0x00,
                0x10 => {
                    self.jumpcode = (data & 0x0F) << 4;
                    self.prot = 0x10;
                }
                0x20 => {
                    self.jumpcode |= data & 0x0F;
                    if usize::from(self.jumpcode) >= WILDFANG_JUMPPOINTS.len() {
                        self.jumpcode = 0;
                    }
                    self.prot = 0x20;
                }
                0x30 => {
                    let jp = WILDFANG_JUMPPOINTS[usize::from(self.jumpcode)];
                    self.prot = 0x40 | (((jp >> 12) & 0x0F) as u16);
                }
                0x40 => {
                    let jp = WILDFANG_JUMPPOINTS[usize::from(self.jumpcode)];
                    self.prot = 0x50 | (((jp >> 8) & 0x0F) as u16);
                }
                0x50 => {
                    let jp = WILDFANG_JUMPPOINTS[usize::from(self.jumpcode)];
                    self.prot = 0x60 | (((jp >> 4) & 0x0F) as u16);
                }
                0x60 => {
                    let jp = WILDFANG_JUMPPOINTS[usize::from(self.jumpcode)];
                    self.prot = 0x70 | ((jp & 0x0F) as u16);
                }
                _ => {}
            },
            GaidenVariant::Raiga => {
                let table =
                    if self.protmode { &RAIGA_JUMPPOINTS_OTHER } else { &RAIGA_JUMPPOINTS_00 };
                match data & 0xF0 {
                    0x00 => self.prot = 0x00,
                    0x10 => {
                        self.jumpcode = (data & 0x0F) << 4;
                        self.prot = 0x10;
                    }
                    0x20 => {
                        self.jumpcode |= data & 0x0F;
                        let entry = table.get(usize::from(self.jumpcode)).copied().unwrap_or(-1);
                        if entry == -2 {
                            self.protmode = true;
                        } else if entry == -1 {
                            self.jumpcode = 0;
                        }
                        self.prot = 0x20;
                    }
                    0x30 | 0x40 | 0x50 | 0x60 => {
                        let table = if self.protmode {
                            &RAIGA_JUMPPOINTS_OTHER
                        } else {
                            &RAIGA_JUMPPOINTS_00
                        };
                        let jp = table.get(usize::from(self.jumpcode)).copied().unwrap_or(0);
                        let (base, shift) = match data & 0xF0 {
                            0x30 => (0x40, 12),
                            0x40 => (0x50, 8),
                            0x50 => (0x60, 4),
                            _ => (0x70, 0),
                        };
                        self.prot = base | (((jp >> shift) & 0x0F) as u16);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn build_inputs(&self, input: &FrameInput) -> (u16, u16, u16) {
        let mut system: u16 = 0xFFFF;
        if input.pads[0].has(ArcadePad::START) {
            system &= !0x0001;
        }
        if input.pads[1].has(ArcadePad::START) {
            system &= !0x0002;
        }
        if input.pads[0].has(ArcadePad::COIN) {
            system &= !0x0040;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            system &= !0x0080;
        }

        let mut p1_p2: u16 = 0xFFFF;
        for (p, shift) in [(0usize, 0u32), (1usize, 8u32)] {
            let pad = input.pads[p];
            let mut bits = 0xFFu16;
            if pad.has(ArcadePad::LEFT) {
                bits &= !0x01;
            }
            if pad.has(ArcadePad::RIGHT) {
                bits &= !0x02;
            }
            if pad.has(ArcadePad::DOWN) {
                bits &= !0x04;
            }
            if pad.has(ArcadePad::UP) {
                bits &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                bits &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                bits &= !0x20;
            }
            if self.variant != GaidenVariant::Raiga && pad.has(ArcadePad::BTN3) {
                bits &= !0x40;
            }
            p1_p2 = (p1_p2 & !(0xFF << shift)) | (bits << shift);
        }

        let mut dsw: u16 = match self.variant {
            GaidenVariant::Raiga => 0x5FFF,
            _ => 0xFFFF,
        };
        if input.dip_a != 0 {
            dsw = (dsw & 0xFF00) | u16::from(input.dip_a);
        }
        if input.dip_b != 0 {
            dsw = (dsw & 0x00FF) | (u16::from(input.dip_b) << 8);
        }
        if self.config.difficulty != Difficulty::Default {
            match self.variant {
                GaidenVariant::Raiga => {
                    let bits = match self.config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x3000,
                        Difficulty::Normal => 0x1000,
                        Difficulty::Hard => 0x2000,
                        Difficulty::Hardest => 0x0000,
                        Difficulty::Default => 0x1000,
                    };
                    dsw = (dsw & !0x3000) | bits;
                }
                GaidenVariant::Wildfang => {
                    let bits = match self.config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x0C00,
                        Difficulty::Normal => 0x0400,
                        Difficulty::Hard => 0x0800,
                        Difficulty::Hardest => 0x0000,
                        Difficulty::Default => 0x0C00,
                    };
                    dsw = (dsw & !0x0C00) | bits;
                }
                _ => {}
            }
        }
        (system, p1_p2, dsw)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_tilemap_16(
        vis_y_min: i32,
        flip_screen: bool,
        dst: &mut [u16],
        vram: &[u16],
        tiles: &DecodedTiles,
        scroll_x: i32,
        scroll_y: i32,
        dx: i32,
        dx_flip: i32,
        dy: i32,
        dy_flip: i32,
        fg_blend_mode: bool,
    ) {
        let eff_dx = if flip_screen { dx_flip } else { dx };
        let eff_dy = if flip_screen { dy_flip } else { dy };
        let sx_base = scroll_x - eff_dx;
        let sy_base = scroll_y - eff_dy;

        for out_y in 0..SCREEN_H {
            let raw_y = vis_y_min + out_y as i32;
            let my =
                if flip_screen { (511 - raw_y - sy_base) & 511 } else { (raw_y + sy_base) & 511 };
            let tile_y = (my >> 4) as usize;
            let py = (my & 15) as usize;
            let dst_row = out_y * SCREEN_W;
            for out_x in 0..SCREEN_W {
                let raw_x = out_x as i32;
                let mx = if flip_screen {
                    (1023 - raw_x - sx_base) & 1023
                } else {
                    (raw_x + sx_base) & 1023
                };
                let tile_x = (mx >> 4) as usize;
                let px = (mx & 15) as usize;
                let t_idx = tile_y * 64 + tile_x;
                let code = usize::from(vram[0x0800 + t_idx] & 0x0FFF);
                let attr = vram[t_idx];
                let mut color = (attr & 0x00F0) >> 4;
                if fg_blend_mode && (attr & 0x0008) != 0 {
                    color |= 0x10;
                }
                let tile = tiles.tile(code);
                let pix = if tile.is_empty() { 0 } else { tile[py * 16 + px] };
                dst[dst_row + out_x] = (color << 4) | u16::from(pix);
            }
        }
    }

    fn render_tilemap_tx(&mut self) {
        let vis_y_min = self.variant.vis_y_min();
        let eff_dx = if self.flip_screen { self.tx_dx_flip } else { self.tx_dx };
        let eff_dy = if self.flip_screen { self.tx_dy_flip } else { self.tx_dy };
        let sx_base = self.tx_scroll_x - eff_dx;
        let sy_base = self.tx_scroll_y - eff_dy;

        for out_y in 0..SCREEN_H {
            let raw_y = vis_y_min + out_y as i32;
            let my = if self.flip_screen {
                (255 - raw_y - sy_base) & 255
            } else {
                (raw_y + sy_base) & 255
            };
            let tile_y = (my >> 3) as usize;
            let py = (my & 7) as usize;
            let dst_row = out_y * SCREEN_W;
            for out_x in 0..SCREEN_W {
                let raw_x = out_x as i32;
                let mx = if self.flip_screen {
                    (255 - raw_x - sx_base) & 255
                } else {
                    (raw_x + sx_base) & 255
                };
                let tile_x = (mx >> 3) as usize;
                let px = (mx & 7) as usize;
                let t_idx = tile_y * 32 + tile_x;
                let code = usize::from(self.tx_vram[0x0400 + t_idx] & 0x07FF);
                let color = (self.tx_vram[t_idx] & 0x00F0) >> 4;
                let tile = self.tx_tiles.tile(code);
                let pix = if tile.is_empty() { 0 } else { tile[py * 8 + px] };
                self.tile_bitmap_tx[dst_row + out_x] = (color << 4) | u16::from(pix);
            }
        }
    }

    fn render_bootleg_video(&mut self) {
        let vis_y_min = self.variant.vis_y_min();
        Self::render_tilemap_16(
            vis_y_min,
            self.flip_screen,
            &mut self.tile_bitmap_bg,
            &self.bg_vram,
            &self.bg_tiles,
            self.bg_scroll_x,
            self.bg_scroll_y,
            self.bg_dx,
            self.bg_dx_flip,
            self.bg_dy,
            self.bg_dy_flip,
            false,
        );
        Self::render_tilemap_16(
            vis_y_min,
            self.flip_screen,
            &mut self.tile_bitmap_fg,
            &self.fg_vram,
            &self.fg_tiles,
            self.fg_scroll_x,
            self.fg_scroll_y,
            self.fg_dx,
            self.fg_dx_flip,
            self.fg_dy,
            self.fg_dy_flip,
            false,
        );
        self.render_tilemap_tx();

        let rgba = self.fb.rgba_mut();
        let pal_len = self.palette_rgba.len();
        for i in 0..(SCREEN_W * SCREEN_H) {
            let bg_val = usize::from(self.tile_bitmap_bg[i] & 0xFF);
            let mut pen = 0x300 + bg_val;
            let mut prio = 1u8;

            let fg_val = usize::from(self.tile_bitmap_fg[i] & 0xFF);
            if (fg_val & 0x0F) != 15 {
                pen = 0x200 + fg_val;
                prio = 2;
            }
            let tx_val = usize::from(self.tile_bitmap_tx[i] & 0xFF);
            if (tx_val & 0x0F) != 15 {
                pen = tx_val;
                prio = 4;
            }
            self.prio_buf[i] = prio;
            let c = if pen < pal_len { self.palette_rgba[pen] } else { [0, 0, 0, 0xFF] };
            let off = i * 4;
            rgba[off..off + 4].copy_from_slice(&c);
        }

        // Bootleg sprites (`drgnbowl_state::draw_sprites`)
        let vis_y_min = self.variant.vis_y_min();
        for i in (0..0x400).step_by(4) {
            let code = usize::from(self.spriteram[i] & 0xFF)
                | (usize::from(self.spriteram[i + 3] & 0x1F) << 8);
            let y = 256 - i32::from(self.spriteram[i + 1] & 0xFF) - 12;
            let mut x = i32::from(self.spriteram[i + 2] & 0xFF);
            let aux = self.spriteram[0x400 + i];
            let color = usize::from(aux & 0x0F);
            let flipx = (self.spriteram[i + 3] & 0x40) != 0;
            let flipy = (self.spriteram[i + 3] & 0x80) != 0;
            if (aux & 0x80) != 0 {
                x -= 256;
            }
            x += 256;
            let obscured_by_fg = (self.spriteram[i + 3] & 0x20) != 0;
            let tile = self.spr_tiles.tile(code);
            if tile.is_empty() {
                continue;
            }
            for sx_base in [x, x - 512] {
                if sx_base + 16 <= 0 || sx_base >= SCREEN_W as i32 {
                    continue;
                }
                for py in 0..16usize {
                    let dy = y + py as i32;
                    if dy < vis_y_min || dy >= vis_y_min + SCREEN_H as i32 {
                        continue;
                    }
                    let ty = if flipy { 15 - py } else { py };
                    let row = (dy - vis_y_min) as usize * SCREEN_W;
                    for px in 0..16usize {
                        let dx = sx_base + px as i32;
                        if dx < 0 || dx >= SCREEN_W as i32 {
                            continue;
                        }
                        let tx = if flipx { 15 - px } else { px };
                        let pix = tile[ty * 16 + tx];
                        if pix == 15 {
                            continue;
                        }
                        let pidx = row + dx as usize;
                        if obscured_by_fg && (self.prio_buf[pidx] & 6) != 0 {
                            continue;
                        }
                        let pen = 0x100 + color * 16 + usize::from(pix);
                        if pen < pal_len {
                            let off = pidx * 4;
                            rgba[off..off + 4].copy_from_slice(&self.palette_rgba[pen]);
                        }
                    }
                }
            }
        }
    }

    fn render_video(&mut self) {
        if self.variant.is_bootleg() {
            self.render_bootleg_video();
            return;
        }
        let vis_y_min = self.variant.vis_y_min();
        Self::render_tilemap_16(
            vis_y_min,
            self.flip_screen,
            &mut self.tile_bitmap_bg,
            &self.bg_vram,
            &self.bg_tiles,
            self.bg_scroll_x,
            self.bg_scroll_y,
            self.bg_dx,
            self.bg_dx_flip,
            self.bg_dy,
            self.bg_dy_flip,
            false,
        );
        Self::render_tilemap_16(
            vis_y_min,
            self.flip_screen,
            &mut self.tile_bitmap_fg,
            &self.fg_vram,
            &self.fg_tiles,
            self.fg_scroll_x,
            self.fg_scroll_y,
            self.fg_dx,
            self.fg_dx_flip,
            self.fg_dy,
            self.fg_dy_flip,
            true,
        );
        self.render_tilemap_tx();

        if self.variant != GaidenVariant::Raiga {
            self.sprite_bitmap.fill(0);
            let off_y = if self.flip_screen {
                -i32::from(self.spr_offset_y)
            } else {
                i32::from(self.spr_offset_y)
            };
            draw_gaiden_sprites(
                &mut self.sprite_bitmap,
                SCREEN_W,
                self.variant.vis_y_min(),
                SCREEN_H,
                &self.spriteram,
                &self.spr_tiles,
                self.variant.sprite_sizey_shift(),
                off_y,
                self.flip_screen,
            );
        }

        TecmoMixerConfig::GAIDEN.mix_bitmaps(
            self.fb.rgba_mut(),
            &self.palette_rgba,
            &self.tile_bitmap_bg,
            &self.tile_bitmap_fg,
            Some(&self.tile_bitmap_tx),
            &self.sprite_bitmap,
        );
    }

    fn raiga_vblank_sprites(&mut self) {
        self.sprite_bitmap.fill(0);
        let off_y = if self.flip_screen {
            -i32::from(self.spr_offset_y)
        } else {
            i32::from(self.spr_offset_y)
        };
        draw_gaiden_sprites(
            &mut self.sprite_bitmap,
            SCREEN_W,
            self.variant.vis_y_min(),
            SCREEN_H,
            &self.spriteram_buf,
            &self.spr_tiles,
            self.variant.sprite_sizey_shift(),
            off_y,
            self.flip_screen,
        );
        self.spriteram_buf.copy_from_slice(&self.spriteram);
    }
}

struct GaidenM68kBus<'a> {
    board: &'a mut GaidenBoard,
    system: u16,
    p1_p2: u16,
    dsw: u16,
}

impl GaidenM68kBus<'_> {
    #[inline]
    fn read_ram_word(slice: &[u16], byte_off: usize) -> u16 {
        slice.get(byte_off >> 1).copied().unwrap_or(0)
    }

    #[inline]
    fn read_ram_byte(slice: &[u16], byte_off: usize) -> u8 {
        let w = slice.get(byte_off >> 1).copied().unwrap_or(0);
        if (byte_off & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline]
    fn write_ram_word(slice: &mut [u16], byte_off: usize, val: u16) {
        if let Some(slot) = slice.get_mut(byte_off >> 1) {
            *slot = val;
        }
    }

    #[inline]
    fn write_ram_byte(slice: &mut [u16], byte_off: usize, val: u8) {
        if let Some(slot) = slice.get_mut(byte_off >> 1) {
            if (byte_off & 1) == 0 {
                *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
            } else {
                *slot = (*slot & 0xFF00) | u16::from(val);
            }
        }
    }

    fn write_io_word(&mut self, a: u32, val: u16, byte_mask: u16) {
        if self.board.variant.is_bootleg() {
            match a {
                0x07A00E => {
                    if (byte_mask & 0xFF00) != 0 {
                        self.board.audio.write_latch((val >> 8) as u8);
                    } else {
                        self.board.audio.write_latch(val as u8);
                    }
                }
                0x07E000 => self.board.irq5_asserted = false,
                0x07F000 => self.board.bg_scroll_y = i32::from(val & 0x1FF),
                0x07F002 => self.board.bg_scroll_x = i32::from(val & 0x3FF),
                0x07F004 => self.board.fg_scroll_y = i32::from(val & 0x1FF),
                0x07F006 => self.board.fg_scroll_x = i32::from(val & 0x3FF),
                _ => {}
            }
            return;
        }

        match a {
            0x07A002 => {
                if (byte_mask & 0x00FF) != 0 {
                    self.board.spr_offset_y = (val & 0xFF) as i8;
                }
            }
            0x07A100 => {
                let d = i32::from(val & 0xFF);
                self.board.tx_dx = 0xB2 - d;
                self.board.tx_dx_flip = 0x4D - d;
            }
            0x07A104 => self.board.tx_scroll_y = i32::from(val & 0x1FF),
            0x07A108 => {
                let d = i32::from(val & 0xFF);
                self.board.tx_dy = d;
                self.board.tx_dy_flip = 0xFF - d;
            }
            0x07A10C => self.board.tx_scroll_x = i32::from(val & 0xFF),
            0x07A200 => {
                let d = i32::from(val & 0x3FF);
                self.board.fg_dx = 0x3B2 - d;
                self.board.fg_dx_flip = 0x14D - d;
            }
            0x07A204 => self.board.fg_scroll_y = i32::from(val & 0x1FF),
            0x07A208 => {
                let d = i32::from(val & 0x1FF);
                self.board.fg_dy = 0x20 - d;
                self.board.fg_dy_flip = 0x2FF - d;
            }
            0x07A20C => self.board.fg_scroll_x = i32::from(val & 0x3FF),
            0x07A300 => {
                let d = i32::from(val & 0x3FF);
                self.board.bg_dx = 0x3B2 - d;
                self.board.bg_dx_flip = 0x14D - d;
            }
            0x07A304 => self.board.bg_scroll_y = i32::from(val & 0x1FF),
            0x07A308 => {
                let d = i32::from(val & 0x1FF);
                self.board.bg_dy = 0x20 - d;
                self.board.bg_dy_flip = 0x2FF - d;
            }
            0x07A30C => self.board.bg_scroll_x = i32::from(val & 0x3FF),
            0x07A802 => {
                let cmd = if (byte_mask & 0x00FF) != 0 { val as u8 } else { (val >> 8) as u8 };
                self.board.audio.write_latch(cmd);
            }
            0x07A804 => {
                if (byte_mask & 0xFF00) != 0 {
                    self.board.handle_protection_write((val >> 8) as u8);
                }
            }
            0x07A806 => self.board.irq5_asserted = false,
            0x07A808 if (byte_mask & 0x00FF) != 0 => {
                self.board.flip_screen = (val & 1) != 0;
            }
            _ => {}
        }
    }
}

impl M68kBus for GaidenM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x000000..=0x03FFFF => self.board.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x060000..=0x063FFF => self.board.work_ram[(a - 0x060000) as usize],
            0x070000..=0x070FFF => {
                Self::read_ram_byte(&self.board.tx_vram, (a - 0x070000) as usize)
            }
            0x072000..=0x073FFF => {
                Self::read_ram_byte(&self.board.fg_vram, (a - 0x072000) as usize)
            }
            0x074000..=0x075FFF => {
                Self::read_ram_byte(&self.board.bg_vram, (a - 0x074000) as usize)
            }
            0x076000..=0x077FFF => {
                Self::read_ram_byte(&self.board.spriteram, (a - 0x076000) as usize)
            }
            0x078000..=0x079FFF => {
                Self::read_ram_byte(&self.board.palette_ram, (a - 0x078000) as usize)
            }
            0x07A000 => (self.system >> 8) as u8,
            0x07A001 => self.system as u8,
            0x07A002 => (self.p1_p2 >> 8) as u8,
            0x07A003 => self.p1_p2 as u8,
            0x07A004 => (self.dsw >> 8) as u8,
            0x07A005 => self.dsw as u8,
            0x07A006 => (self.board.prot >> 8) as u8,
            0x07A007 => self.board.prot as u8,
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x03FFFE => {
                let idx = a as usize;
                u16::from_be_bytes([
                    self.board.main_rom.get(idx).copied().unwrap_or(0xFF),
                    self.board.main_rom.get(idx + 1).copied().unwrap_or(0xFF),
                ])
            }
            0x060000..=0x063FFE => {
                let idx = (a - 0x060000) as usize;
                u16::from_be_bytes([self.board.work_ram[idx], self.board.work_ram[idx + 1]])
            }
            0x070000..=0x070FFE => {
                Self::read_ram_word(&self.board.tx_vram, (a - 0x070000) as usize)
            }
            0x072000..=0x073FFE => {
                Self::read_ram_word(&self.board.fg_vram, (a - 0x072000) as usize)
            }
            0x074000..=0x075FFE => {
                Self::read_ram_word(&self.board.bg_vram, (a - 0x074000) as usize)
            }
            0x076000..=0x077FFE => {
                Self::read_ram_word(&self.board.spriteram, (a - 0x076000) as usize)
            }
            0x078000..=0x079FFE => {
                Self::read_ram_word(&self.board.palette_ram, (a - 0x078000) as usize)
            }
            0x07A000 => self.system,
            0x07A002 => self.p1_p2,
            0x07A004 => self.dsw,
            0x07A006 => self.board.prot,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x060000..=0x063FFF => self.board.work_ram[(a - 0x060000) as usize] = val,
            0x070000..=0x070FFF => {
                Self::write_ram_byte(&mut self.board.tx_vram, (a - 0x070000) as usize, val);
            }
            0x072000..=0x073FFF => {
                Self::write_ram_byte(&mut self.board.fg_vram, (a - 0x072000) as usize, val);
            }
            0x074000..=0x075FFF => {
                Self::write_ram_byte(&mut self.board.bg_vram, (a - 0x074000) as usize, val);
            }
            0x076000..=0x077FFF => {
                Self::write_ram_byte(&mut self.board.spriteram, (a - 0x076000) as usize, val);
            }
            0x078000..=0x079FFF => {
                self.board.write_palette_byte((a - 0x078000) as usize, val);
            }
            _ => {
                let word_addr = a & !1;
                if (a & 1) == 0 {
                    self.write_io_word(word_addr, u16::from(val) << 8, 0xFF00);
                } else {
                    self.write_io_word(word_addr, u16::from(val), 0x00FF);
                }
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x060000..=0x063FFE => {
                let idx = (a - 0x060000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.board.work_ram[idx] = hi;
                self.board.work_ram[idx + 1] = lo;
            }
            0x070000..=0x070FFE => {
                Self::write_ram_word(&mut self.board.tx_vram, (a - 0x070000) as usize, val);
            }
            0x072000..=0x073FFE => {
                Self::write_ram_word(&mut self.board.fg_vram, (a - 0x072000) as usize, val);
            }
            0x074000..=0x075FFE => {
                Self::write_ram_word(&mut self.board.bg_vram, (a - 0x074000) as usize, val);
            }
            0x076000..=0x077FFE => {
                Self::write_ram_word(&mut self.board.spriteram, (a - 0x076000) as usize, val);
            }
            0x078000..=0x079FFE => {
                self.board.write_palette_word(((a - 0x078000) >> 1) as usize, val);
            }
            _ => self.write_io_word(a, val, 0xFFFF),
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.irq5_asserted { 5 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq5_asserted { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        // IRQ5 stays asserted until main CPU writes irq_ack_w (`0x07A806` / `0x07E000`).
        None
    }
}

impl ArcadeDriver for GaidenBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            GaidenVariant::Drgnbowl => {
                "Tecmo Gaiden (Dragon Bowl): M68000 10MHz + Z80 6MHz + YM2151 + OKI6295".into()
            }
            GaidenVariant::Mastninj => {
                "Tecmo Gaiden (Master Ninja): M68000 10MHz + Z80 5MHz + 2x YM2203 + 2x MSM5205"
                    .into()
            }
            _ => "Tecmo Gaiden: M68000 9.216MHz + Z80 4MHz + 2x YM2203 + OKI6295".into(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.audio.begin_frame(render_audio);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let refresh = self.desc.screen.refresh_hz;
        let main_cycles_per_frame =
            ((self.variant.m68k_clock_hz() as f64 * (speed_pct as f64 / 100.0)) / refresh).round()
                as u64;
        let audio_cycles_per_frame = (self.variant.z80_clock_hz() as f64 / refresh).round() as u64;

        let main_start = self.main_cpu.cycles();
        let audio_start = self.audio.cpu.cycles();
        let (system, p1_p2, dsw) = self.build_inputs(input);

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_SCANLINE {
                if self.variant == GaidenVariant::Raiga {
                    self.raiga_vblank_sprites();
                }
                self.irq5_asserted = true;
                self.main_cpu.invalidate_irq_cache();
            }

            let main_target = main_start
                + (main_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let audio_target = audio_start
                + (audio_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);

            let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = GaidenM68kBus { board: self, system, p1_p2, dsw };
                main_cpu.run(&mut bus, main_target);
            }
            self.main_cpu = main_cpu;

            self.audio.run_until(audio_target);
        }

        if render_video {
            self.render_video();
        }
        self.audio.finish_frame();
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.tx_vram.fill(0);
        self.fg_vram.fill(0);
        self.bg_vram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        let (init_bg_dx, init_fg_dx) =
            if self.variant.is_bootleg() { (-248, -252) } else { (0, 0) };
        self.tx_scroll_x = 0;
        self.tx_scroll_y = 0;
        self.tx_dx = 0;
        self.tx_dx_flip = 0;
        self.tx_dy = 0;
        self.tx_dy_flip = 0;
        self.fg_scroll_x = 0;
        self.fg_scroll_y = 0;
        self.fg_dx = init_fg_dx;
        self.fg_dx_flip = -init_fg_dx;
        self.fg_dy = 0;
        self.fg_dy_flip = 0;
        self.bg_scroll_x = 0;
        self.bg_scroll_y = 0;
        self.bg_dx = init_bg_dx;
        self.bg_dx_flip = -init_bg_dx;
        self.bg_dy = 0;
        self.bg_dy_flip = 0;
        self.spr_offset_y = 0;
        self.flip_screen = false;
        self.irq5_asserted = false;
        self.prot = 0;
        self.jumpcode = 0;
        self.protmode = false;
        self.sprite_bitmap.fill(0);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio.reset();

        let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = GaidenM68kBus { board: self, system: 0xFFFF, p1_p2: 0xFFFF, dsw: 0xFFFF };
            main_cpu.reset(&mut bus);
        }
        self.main_cpu = main_cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        match self.variant {
            GaidenVariant::Shadoww | GaidenVariant::Raiga => 960,
            _ => 0,
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GDEN", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.tx_vram.state(io);
            self.fg_vram.state(io);
            self.bg_vram.state(io);
            self.spriteram.state(io);
            self.spriteram_buf.state(io);
            self.palette_ram.state(io);
            self.tx_scroll_x.state(io);
            self.tx_scroll_y.state(io);
            self.tx_dx.state(io);
            self.tx_dx_flip.state(io);
            self.tx_dy.state(io);
            self.tx_dy_flip.state(io);
            self.fg_scroll_x.state(io);
            self.fg_scroll_y.state(io);
            self.fg_dx.state(io);
            self.fg_dx_flip.state(io);
            self.fg_dy.state(io);
            self.fg_dy_flip.state(io);
            self.bg_scroll_x.state(io);
            self.bg_scroll_y.state(io);
            self.bg_dx.state(io);
            self.bg_dx_flip.state(io);
            self.bg_dy.state(io);
            self.bg_dy_flip.state(io);
            self.spr_offset_y.state(io);
            self.flip_screen.state(io);
            self.irq5_asserted.state(io);
            self.prot.state(io);
            self.jumpcode.state(io);
            self.protmode.state(io);
            self.sprite_bitmap.state(io);
            self.audio.state(io);
        });
        if io.loading() {
            for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.palette_ram.iter()) {
                *dst = xbgr444_to_rgba(raw);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Registry constructor for the Tecmo `gaiden` family.
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GaidenBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::{GaidenAudio, GaidenVariant, GaidenZ80Bus, Z80Bus};

    #[test]
    fn sound_cpu_reads_zero_at_fc00_and_unmapped_addresses() {
        let mut audio =
            GaidenAudio::new(GaidenVariant::Raiga, vec![0; 0x10000], vec![0; 0x40000], 60.0);
        let mut bus = GaidenZ80Bus { audio: &mut audio };
        assert_eq!(bus.read(0xFC00, 0), 0x00);
        assert_eq!(bus.read(0xFFFE, 0), 0x00);
    }
}
