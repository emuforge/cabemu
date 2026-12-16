//! Irem M63 arcade board driver (`wilytowr`, `atomboy`, `atomboya`, and `fghtbskt`).
//!
//! Hardware modeled from audited MAME `mame0289` (`src/mame/irem/m63.cpp`, BSD-3-Clause):
//! - Main CPU: Zilog Z80 at `3.0 MHz` (`12 MHz / 4`), VBlank NMI gated by `74LS259` latch;
//! - Sound CPU: Intel 8039 (`MSM80C39R6`, MCS-48 with 128 B internal RAM) at `3.0 MHz`
//!   (`200 kHz` machine cycles), external `/INT` triggered by main Z80 and cleared via P2,
//!   periodic `T1` strobe at `60 Hz` (`wilytowr`) or `30 Hz` (`atomboy`, `atomboya`, `fghtbskt`),
//!   and external data ROM (`user1`) paged through P1;
//! - Sound chips: Dual AY-3-8910 PSGs at `1.5 MHz` (`12 MHz / 8`) on `wilytowr`/`atomboy`,
//!   or single AY-3-8910 plus `8 kHz` 8-bit unsigned PCM sample ROM playback on `fghtbskt`;
//! - Video: `256 x 224` visible (`32x32` 8x8 tiles, visible `y = 16..240`) at `60 Hz`,
//!   3bpp column-scrolled background tilemap (`gfx2`), 64 16x16 3bpp sprites (`gfx3`) with
//!   horizontal wraparound, 2bpp foreground text tilemap (`gfx1`), and bipolar color PROMs
//!   (`256 + 4` weighted PROMs on `wilytowr`/`atomboy`; `256` RGB444 PROMs on `fghtbskt`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_state::{StateIo, Stateful, state_enum};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

pub use super::m63_roms::ROM_SETS;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Irem M63 hardware.
pub const DRIVER_ID: &str = "irem_m63";

/// Visible native framebuffer width in pixels.
const SCREEN_W: u32 = 256;
/// Visible native framebuffer height in pixels.
const SCREEN_H: u32 = 224;
/// First visible scanline (`visarea(0, 255, 16, 239)`).
const VIS_Y0: usize = 16;
/// Main Z80 clock frequency in Hz (`12 MHz / 4`).
const MAIN_CLOCK_HZ: u64 = 3_000_000;
/// Frame refresh rate in Hz.
const REFRESH_HZ: f64 = 60.0;
/// Nominal main Z80 T-states per `60 Hz` frame (`3_000_000 / 60`).
const CYCLES_PER_FRAME: u64 = 50_000;
/// Fighting Basketball raw PCM sample playback rate in Hz.
const PCM_SAMPLE_RATE: u64 = 8_000;
/// Fighting Basketball PCM clip length in bytes (`0x2000` samples).
const PCM_CLIP_LEN: usize = 0x2000;

/// Hardware variant within the Irem M63 family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum M63Variant {
    /// Wily Tower: `m63_map`, 2x AY-3-8910, `60 Hz` sound T1 tick, `sy_offset = 238`.
    WilyTowr,
    /// Atomic Boy (rev A / B): `m63_map`, 2x AY-3-8910, `30 Hz` sound T1 tick, `sy_offset = 238`.
    AtomBoy,
    /// Fighting Basketball: `fghtbskt_map`, 1x AY-3-8910 + PCM samples, `30 Hz` T1, `sy_offset = 240`.
    FghtBskt,
}

state_enum!(M63Variant { WilyTowr, AtomBoy, FghtBskt });

impl M63Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "atomboy" | "atomboya" => Self::AtomBoy,
            "fghtbskt" => Self::FghtBskt,
            _ => Self::WilyTowr,
        }
    }

    const fn is_fghtbskt(self) -> bool {
        matches!(self, Self::FghtBskt)
    }

    const fn has_ay2(self) -> bool {
        !self.is_fghtbskt()
    }

    const fn sy_offset(self) -> i32 {
        if self.is_fghtbskt() { 240 } else { 238 }
    }

    const fn fg_pal_base(self) -> usize {
        if self.is_fghtbskt() { 16 } else { 256 }
    }

    const fn sound_t1_divider(self) -> u64 {
        match self {
            Self::WilyTowr => 1,
            Self::AtomBoy | Self::FghtBskt => 2,
        }
    }
}

/// Decodes M63 2bpp planar `8x8` foreground tiles (`gfx_8x8x2_planar`).
fn decode_gfx1(rom: &[u8]) -> Vec<u8> {
    let plane_bytes = rom.len() / 2;
    let num_tiles = plane_bytes / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        for y in 0..8 {
            let b0 = rom[tile * 8 + y];
            let b1 = rom[plane_bytes + tile * 8 + y];
            let row = tile * 64 + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let p0 = (b0 >> shift) & 1;
                let p1 = (b1 >> shift) & 1;
                out[row + x] = (p1 << 1) | p0;
            }
        }
    }
    out
}

/// Decodes M63 3bpp planar `8x8` background tiles (`gfx_8x8x3_planar`).
fn decode_gfx2(rom: &[u8]) -> Vec<u8> {
    let plane_bytes = rom.len() / 3;
    let num_tiles = plane_bytes / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        for y in 0..8 {
            let b0 = rom[tile * 8 + y];
            let b1 = rom[plane_bytes + tile * 8 + y];
            let b2 = rom[plane_bytes * 2 + tile * 8 + y];
            let row = tile * 64 + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                let p0 = (b0 >> shift) & 1;
                let p1 = (b1 >> shift) & 1;
                let p2 = (b2 >> shift) & 1;
                out[row + x] = (p2 << 2) | (p1 << 1) | p0;
            }
        }
    }
    out
}

/// Decodes M63 3bpp planar `16x16` sprites (`spritelayout`).
fn decode_gfx3(rom: &[u8]) -> Vec<u8> {
    let frac16 = rom.len() / 6;
    let frac13 = rom.len() / 3;
    let frac23 = frac13 * 2;
    let num_sprites = frac16 / 16;
    let mut out = vec![0u8; num_sprites * 256];
    for spr in 0..num_sprites {
        for y in 0..16 {
            let off_l = spr * 16 + y;
            let off_r = frac16 + off_l;
            let row = spr * 256 + y * 16;
            let l0 = rom[off_l];
            let l1 = rom[frac13 + off_l];
            let l2 = rom[frac23 + off_l];
            let r0 = rom[off_r];
            let r1 = rom[frac13 + off_r];
            let r2 = rom[frac23 + off_r];
            for x in 0..8 {
                let shift = 7 - x;
                out[row + x] =
                    (((l2 >> shift) & 1) << 2) | (((l1 >> shift) & 1) << 1) | ((l0 >> shift) & 1);
                out[row + 8 + x] =
                    (((r2 >> shift) & 1) << 2) | (((r1 >> shift) & 1) << 1) | ((r0 >> shift) & 1);
            }
        }
    }
    out
}

/// Builds the RGBA8888 palette from the M63 color PROMs.
fn build_palette(variant: M63Variant, proms: &[u8]) -> Palette {
    if variant.is_fghtbskt() {
        let mut pal = Palette::new(256);
        for i in 0..256 {
            let r4 = proms.get(i).copied().unwrap_or(0) & 0x0F;
            let g4 = proms.get(i + 256).copied().unwrap_or(0) & 0x0F;
            let b4 = proms.get(i + 512).copied().unwrap_or(0) & 0x0F;
            pal.set_rgb(i, (r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4);
        }
        pal
    } else {
        let mut pal = Palette::new(260);
        for i in 0..256 {
            let pr = proms.get(i).copied().unwrap_or(0);
            let pg = proms.get(i + 256).copied().unwrap_or(0);
            let pb = proms.get(i + 512).copied().unwrap_or(0);
            let r = 0x0E * (pr & 1)
                + 0x1F * ((pr >> 1) & 1)
                + 0x43 * ((pr >> 2) & 1)
                + 0x8F * ((pr >> 3) & 1);
            let g = 0x0E * (pg & 1)
                + 0x1F * ((pg >> 1) & 1)
                + 0x43 * ((pg >> 2) & 1)
                + 0x8F * ((pg >> 3) & 1);
            let b = 0x0E * (pb & 1)
                + 0x1F * ((pb >> 1) & 1)
                + 0x43 * ((pb >> 2) & 1)
                + 0x8F * ((pb >> 3) & 1);
            pal.set_rgb(i, r, g, b);
        }
        for i in 0..4 {
            let p = proms.get(768 + i).copied().unwrap_or(0);
            let r = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
            let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
            let b = 0x52 * ((p >> 6) & 1) + 0xAD * ((p >> 7) & 1);
            pal.set_rgb(256 + i, r, g, b);
        }
        pal
    }
}

/// MCS-48 bus adapter for the M63 I8039 sound subsystem.
struct M63SoundBus<'a> {
    sound_rom: &'a [u8],
    user1_rom: &'a [u8],
    has_ay2: bool,
    ay1: &'a mut Ym2149,
    ay2: &'a mut Ym2149,
    ay1_addr: &'a mut u8,
    ay2_addr: &'a mut u8,
    p1: &'a mut u8,
    p2: &'a mut u8,
    soundlatch: u8,
    sound_status: &'a mut u8,
    sound_int_line: &'a mut bool,
    sound_irq_t1: &'a mut bool,
}

impl Mcs48Bus for M63SoundBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        let idx = usize::from(address & 0x0FFF);
        self.sound_rom.get(idx).copied().unwrap_or(0x00)
    }

    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        match *self.p2 & 0xF0 {
            0x60 => self.soundlatch,
            0x70 => {
                let idx = (usize::from(*self.p1 & 0x1F) << 8) | usize::from(address);
                self.user1_rom.get(idx).copied().unwrap_or(0x00)
            }
            _ => 0xFF,
        }
    }

    fn write_external(&mut self, address: u8, _value: u8, _at: u64) {
        // On M63 hardware, the 8039 external address byte (MOVX @Rr,A) carries the
        // data/register value latched into AY1, AY2, or the sound status port.
        if (*self.p2 & 0xF0) == 0xE0 {
            *self.ay1_addr = address & 0x0F;
        } else if (*self.p2 & 0xF0) == 0xA0 {
            self.ay1.write(*self.ay1_addr, address);
        } else if self.has_ay2 && (*self.p1 & 0xE0) == 0x60 {
            *self.ay2_addr = address & 0x0F;
        } else if self.has_ay2 && (*self.p1 & 0xE0) == 0x40 {
            self.ay2.write(*self.ay2_addr, address);
        } else if (*self.p2 & 0xF0) == 0x70 {
            *self.sound_status = address;
        }
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => *self.p1 = value,
            2 => {
                *self.p2 = value;
                if (value & 0xF0) == 0x50 {
                    *self.sound_int_line = false;
                }
            }
            _ => {}
        }
    }

    fn t1(&mut self, _at: u64) -> bool {
        if *self.sound_irq_t1 {
            *self.sound_irq_t1 = false;
            true
        } else {
            false
        }
    }

    fn t1_falls(&mut self, _from: u64, _to: u64) -> u32 {
        if *self.sound_irq_t1 {
            *self.sound_irq_t1 = false;
            1
        } else {
            0
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.sound_int_line
    }
}

/// Complete Irem M63 sound subsystem (I8039 + AY-3-8910(s) + optional PCM sample player).
#[derive(Clone, Debug)]
struct M63Sound {
    variant: M63Variant,
    cpu: Mcs48Cpu,
    sound_rom: Vec<u8>,
    user1_rom: Vec<u8>,
    pcm_samples: Vec<i16>,
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    p1: u8,
    p2: u8,
    soundlatch: u8,
    sound_status: u8,
    sound_int_line: bool,
    sound_irq_t1: bool,
    pcm_pos: usize,
    pcm_remaining: usize,
    pcm_phase_acc: u64,
    mcu_cycle_acc: u64,
    ay_clock_acc: u64,
    sample_acc: u64,
    frame_sample_frac: u64,
    dc_prev_in: f32,
    dc_prev_out: f32,
    sample_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl M63Sound {
    fn new(
        variant: M63Variant,
        sound_rom: Vec<u8>,
        user1_rom: Vec<u8>,
        raw_samples: &[u8],
    ) -> Self {
        let pcm_samples =
            raw_samples.iter().map(|&b| i16::from((b ^ 0x80) as i8).wrapping_mul(256)).collect();
        let mut snd = Self {
            variant,
            cpu: Mcs48Cpu::new(Mcs48Model::I8049),
            sound_rom,
            user1_rom,
            pcm_samples,
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            p1: 0,
            p2: 0,
            soundlatch: 0,
            sound_status: 0,
            sound_int_line: false,
            sound_irq_t1: false,
            pcm_pos: 0,
            pcm_remaining: 0,
            pcm_phase_acc: 0,
            mcu_cycle_acc: 0,
            ay_clock_acc: 0,
            sample_acc: 0,
            frame_sample_frac: 0,
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
            sample_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        snd.reset();
        snd
    }

    fn reset(&mut self) {
        self.cpu = Mcs48Cpu::new(Mcs48Model::I8049);
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.p1 = 0;
        self.p2 = 0;
        self.soundlatch = 0;
        self.sound_status = 0;
        self.sound_int_line = false;
        self.sound_irq_t1 = false;
        self.pcm_pos = 0;
        self.pcm_remaining = 0;
        self.pcm_phase_acc = 0;
        self.mcu_cycle_acc = 0;
        self.ay_clock_acc = 0;
        self.sample_acc = 0;
        self.frame_sample_frac = 0;
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.sample_buf.clear();
        self.mixer.reset();
    }

    fn begin_frame(&mut self) {
        self.sample_buf.clear();
    }

    fn trigger_pcm(&mut self, data: u8) {
        if (data & 0x01) != 0 && !self.pcm_samples.is_empty() {
            let start = usize::from(data & 0xF0) << 8;
            if start < self.pcm_samples.len() {
                self.pcm_pos = start;
                self.pcm_remaining = PCM_CLIP_LEN.min(self.pcm_samples.len() - start);
                self.pcm_phase_acc = 0;
            }
        }
    }

    /// Advances the I8039, AY-3-8910(s), and PCM sample player by `main_z80_cycles` (`3 MHz` ticks).
    fn step_for_main_cycles(&mut self, main_z80_cycles: u64, render_audio: bool) {
        let mut remaining = main_z80_cycles;
        while remaining > 0 {
            // 60 main Z80 cycles = 4 I8039 machine cycles = 30 AY clocks (~0.88 samples @ 44.1 kHz).
            let chunk = remaining.min(60);
            remaining -= chunk;

            self.mcu_cycle_acc += chunk;
            let mcu_cycles = self.mcu_cycle_acc / 15;
            self.mcu_cycle_acc %= 15;

            if mcu_cycles > 0 {
                let target = self.cpu.cycles() + mcu_cycles;
                let mut bus = M63SoundBus {
                    sound_rom: &self.sound_rom,
                    user1_rom: &self.user1_rom,
                    has_ay2: self.variant.has_ay2(),
                    ay1: &mut self.ay1,
                    ay2: &mut self.ay2,
                    ay1_addr: &mut self.ay1_addr,
                    ay2_addr: &mut self.ay2_addr,
                    p1: &mut self.p1,
                    p2: &mut self.p2,
                    soundlatch: self.soundlatch,
                    sound_status: &mut self.sound_status,
                    sound_int_line: &mut self.sound_int_line,
                    sound_irq_t1: &mut self.sound_irq_t1,
                };
                self.cpu.run(&mut bus, target);
            }

            self.ay_clock_acc += chunk;
            let ay_clocks = (self.ay_clock_acc / 2) as u32;
            self.ay_clock_acc %= 2;
            if ay_clocks > 0 {
                self.ay1.clock_many(ay_clocks);
                if self.variant.has_ay2() {
                    self.ay2.clock_many(ay_clocks);
                }
            }

            self.sample_acc += chunk * u64::from(DEFAULT_SAMPLE_RATE);
            while self.sample_acc >= MAIN_CLOCK_HZ {
                self.sample_acc -= MAIN_CLOCK_HZ;
                let sample = self.mix_sample(render_audio);
                if render_audio {
                    self.sample_buf.push(sample);
                }
            }
        }
    }

    fn step_pcm_sample(&mut self) -> f32 {
        if self.pcm_remaining == 0 || self.pcm_samples.is_empty() {
            return 0.0;
        }
        let s = f32::from(self.pcm_samples[self.pcm_pos]) / 32_768.0;
        self.pcm_phase_acc += PCM_SAMPLE_RATE;
        while self.pcm_phase_acc >= u64::from(DEFAULT_SAMPLE_RATE) {
            self.pcm_phase_acc -= u64::from(DEFAULT_SAMPLE_RATE);
            if self.pcm_remaining > 0 {
                self.pcm_pos += 1;
                self.pcm_remaining -= 1;
                if self.pcm_pos >= self.pcm_samples.len() {
                    self.pcm_remaining = 0;
                    break;
                }
            }
        }
        s
    }

    fn mix_sample(&mut self, render_audio: bool) -> i16 {
        let pcm = self.step_pcm_sample();
        if !render_audio {
            return 0;
        }

        let ay_raw = if self.variant.has_ay2() {
            // Preserve MAME 0.25 : 1.00 routing ratio between AY1 and AY2.
            self.ay1.output() * 0.12 + self.ay2.output() * 0.36
        } else {
            self.ay1.output() * 0.36
        };

        // AC-couple unipolar AY-3-8910 output to remove DC bias cleanly to exact zero at idle.
        let mut hp = ay_raw - self.dc_prev_in + 0.996 * self.dc_prev_out;
        if hp.abs() < 1.0e-5 && ay_raw == 0.0 && self.dc_prev_in == 0.0 {
            hp = 0.0;
        }
        self.dc_prev_in = ay_raw;
        self.dc_prev_out = hp;

        let mixed = hp + pcm * 0.45;
        (mixed * 22_000.0).clamp(-32_768.0, 32_767.0) as i16
    }

    fn finish_frame(&mut self, render_audio: bool) -> &[i16] {
        let hz_milli = (REFRESH_HZ * 1000.0).round() as u64;
        self.frame_sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.frame_sample_frac / hz_milli) as usize).max(1);
        self.frame_sample_frac %= hz_milli;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.sample_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.sample_buf, 256);
        }
        self.mixer.finish_frame(render_audio)
    }
}

impl Stateful for M63Sound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"M63S", 1, |io, _| {
            self.variant.state(io);
            self.cpu.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay1_addr.state(io);
            self.ay2_addr.state(io);
            self.p1.state(io);
            self.p2.state(io);
            self.soundlatch.state(io);
            self.sound_status.state(io);
            self.sound_int_line.state(io);
            self.sound_irq_t1.state(io);
            let mut pcm_pos = self.pcm_pos as u32;
            let mut pcm_rem = self.pcm_remaining as u32;
            pcm_pos.state(io);
            pcm_rem.state(io);
            if io.loading() {
                self.pcm_pos = (pcm_pos as usize).min(self.pcm_samples.len());
                self.pcm_remaining =
                    (pcm_rem as usize).min(self.pcm_samples.len().saturating_sub(self.pcm_pos));
            }
            self.pcm_phase_acc.state(io);
            self.mcu_cycle_acc.state(io);
            self.ay_clock_acc.state(io);
            self.sample_acc.state(io);
            self.frame_sample_frac.state(io);
            self.dc_prev_in.state(io);
            self.dc_prev_out.state(io);
            self.mixer.state(io);
        });
    }
}

/// Bus adapter exposing M63 memory-mapped hardware to the main Z80 CPU.
struct M63MainBus<'a> {
    variant: M63Variant,
    main_rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    extra_ram: &'a mut [u8; 0x0200],
    spriteram: &'a mut [u8; 0x0100],
    scrollram: &'a mut [u8; 0x0100],
    videoram2: &'a mut [u8; 0x0400],
    videoram: &'a mut [u8; 0x0400],
    colorram: &'a mut [u8; 0x0400],
    nmi_mask: &'a mut bool,
    flip_screen: &'a mut bool,
    pal_bank: &'a mut u8,
    fg_flag: &'a mut bool,
    coin_counters: &'a mut [u32; 2],
    coin_prev: &'a mut [bool; 2],
    p1_port: u8,
    p2_port: u8,
    dsw1: u8,
    dsw2: u8,
    sound: &'a mut M63Sound,
    sound_sync_cycle: &'a mut u64,
    sound_scale_rem: &'a mut u64,
    cpu_speed_pct: u64,
    render_audio: bool,
}

impl M63MainBus<'_> {
    fn sync_sound(&mut self, at: u64) {
        let delta = at.saturating_sub(*self.sound_sync_cycle);
        if delta == 0 {
            return;
        }
        *self.sound_sync_cycle = at;
        let scaled = if self.cpu_speed_pct == 100 {
            delta
        } else {
            let num = *self.sound_scale_rem + delta * 100;
            *self.sound_scale_rem = num % self.cpu_speed_pct;
            num / self.cpu_speed_pct
        };
        if scaled > 0 {
            self.sound.step_for_main_cycles(scaled, self.render_audio);
        }
    }

    fn write_outlatch_m63(&mut self, bit: u8, state: bool) {
        match bit {
            0 => *self.nmi_mask = state,
            2 => *self.flip_screen = !state, // LS259 Q2 inverted in MAME m63
            3 => *self.pal_bank = u8::from(state),
            6 => {
                if state && !self.coin_prev[0] {
                    self.coin_counters[0] = self.coin_counters[0].wrapping_add(1);
                }
                self.coin_prev[0] = state;
            }
            7 => {
                if state && !self.coin_prev[1] {
                    self.coin_counters[1] = self.coin_counters[1].wrapping_add(1);
                }
                self.coin_prev[1] = state;
            }
            _ => {}
        }
    }

    fn write_outlatch_fghtbskt(&mut self, bit: u8, state: bool) {
        match bit {
            1 => *self.nmi_mask = state,
            2 => {
                *self.flip_screen = state;
                *self.fg_flag = state;
            }
            _ => {}
        }
    }
}

impl Z80Bus for M63MainBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        if self.variant.is_fghtbskt() {
            match address {
                0x0000..=0x5FFF | 0x8000..=0xBFFF => {
                    self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)],
                0xD000..=0xD1FF => self.extra_ram[usize::from(address - 0xD000)],
                0xD200..=0xD2FF => self.spriteram[usize::from(address - 0xD200)],
                0xD300..=0xD3FF => self.scrollram[usize::from(address - 0xD300)],
                0xD400..=0xD7FF => self.videoram2[usize::from(address - 0xD400)],
                0xD800..=0xDBFF => self.videoram[usize::from(address - 0xD800)],
                0xDC00..=0xDFFF => self.colorram[usize::from(address - 0xDC00)],
                0xF000 => {
                    self.sync_sound(at);
                    self.sound.sound_status
                }
                0xF001 => self.p1_port,
                0xF002 => self.p2_port,
                0xF003 => self.dsw1,
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0xBFFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xD000..=0xDFFF => self.work_ram[usize::from(address - 0xD000)],
                0xE000..=0xE1FF => self.extra_ram[usize::from(address - 0xE000)],
                0xE200..=0xE2FF => self.spriteram[usize::from(address - 0xE200)],
                0xE300..=0xE3FF => self.scrollram[usize::from(address - 0xE300)],
                0xE400..=0xE7FF => self.videoram2[usize::from(address - 0xE400)],
                0xE800..=0xEBFF => self.videoram[usize::from(address - 0xE800)],
                0xEC00..=0xEFFF => self.colorram[usize::from(address - 0xEC00)],
                0xF800 => self.p1_port,
                0xF801 => self.p2_port,
                0xF802 => self.dsw1,
                0xF806 => self.dsw2,
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if self.variant.is_fghtbskt() {
            match address {
                0xC000..=0xC7FF => self.work_ram[usize::from(address - 0xC000)] = value,
                0xD000..=0xD1FF => self.extra_ram[usize::from(address - 0xD000)] = value,
                0xD200..=0xD2FF => self.spriteram[usize::from(address - 0xD200)] = value,
                0xD300..=0xD3FF => self.scrollram[usize::from(address - 0xD300)] = value,
                0xD400..=0xD7FF => self.videoram2[usize::from(address - 0xD400)] = value,
                0xD800..=0xDBFF => self.videoram[usize::from(address - 0xD800)] = value,
                0xDC00..=0xDFFF => self.colorram[usize::from(address - 0xDC00)] = value,
                0xF000 => {
                    self.sync_sound(at);
                    self.sound.sound_int_line = true;
                }
                0xF002 => {
                    self.sync_sound(at);
                    self.sound.soundlatch = value;
                }
                0xF800..=0xF806 => {
                    self.write_outlatch_fghtbskt((address & 7) as u8, (value & 1) != 0);
                }
                0xF807 => {
                    self.sync_sound(at);
                    self.sound.trigger_pcm(value);
                }
                _ => {}
            }
        } else {
            match address {
                0xD000..=0xDFFF => self.work_ram[usize::from(address - 0xD000)] = value,
                0xE000..=0xE1FF => self.extra_ram[usize::from(address - 0xE000)] = value,
                0xE200..=0xE2FF => self.spriteram[usize::from(address - 0xE200)] = value,
                0xE300..=0xE3FF => self.scrollram[usize::from(address - 0xE300)] = value,
                0xE400..=0xE7FF => self.videoram2[usize::from(address - 0xE400)] = value,
                0xE800..=0xEBFF => self.videoram[usize::from(address - 0xE800)] = value,
                0xEC00..=0xEFFF => self.colorram[usize::from(address - 0xEC00)] = value,
                0xF000..=0xF007 => {
                    self.write_outlatch_m63((address & 7) as u8, (value & 1) != 0);
                }
                0xF800 => {
                    self.sync_sound(at);
                    self.sound.soundlatch = value;
                }
                0xF803 => {
                    self.sync_sound(at);
                    self.sound.sound_int_line = true;
                }
                _ => {}
            }
        }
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

/// Complete Irem M63 arcade board driver.
pub struct M63Driver {
    desc: &'static RomSetDesc,
    variant: M63Variant,
    config: DriverConfig,
    main_cpu: Z80Cpu,
    main_rom: Vec<u8>,
    work_ram: [u8; 0x1000],
    extra_ram: [u8; 0x0200],
    spriteram: [u8; 0x0100],
    scrollram: [u8; 0x0100],
    videoram2: [u8; 0x0400],
    videoram: [u8; 0x0400],
    colorram: [u8; 0x0400],
    nmi_mask: bool,
    flip_screen: bool,
    pal_bank: u8,
    fg_flag: bool,
    coin_counters: [u32; 2],
    coin_prev: [bool; 2],
    frame_count: u64,
    sound_sync_cycle: u64,
    sound_scale_rem: u64,
    sound: M63Sound,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    gfx3: Vec<u8>,
    palette: Palette,
    fb: Framebuffer,
}

impl M63Driver {
    /// Creates a new Irem M63 board driver from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = M63Variant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let user1_rom = rom_set.require_region("user1")?.to_vec();
        let gfx1_raw = rom_set.require_region("gfx1")?;
        let gfx2_raw = rom_set.require_region("gfx2")?;
        let gfx3_raw = rom_set.require_region("gfx3")?;
        let proms = rom_set.require_region("proms")?;
        let samples_raw = rom_set.region("samples").unwrap_or(&[]);

        let gfx1 = decode_gfx1(gfx1_raw);
        let gfx2 = decode_gfx2(gfx2_raw);
        let gfx3 = decode_gfx3(gfx3_raw);
        let palette = build_palette(variant, proms);
        let sound = M63Sound::new(variant, sound_rom, user1_rom, samples_raw);

        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            config: *config,
            main_cpu: crate::z80::power_on(),
            main_rom,
            work_ram: [0; 0x1000],
            extra_ram: [0; 0x0200],
            spriteram: [0; 0x0100],
            scrollram: [0; 0x0100],
            videoram2: [0; 0x0400],
            videoram: [0; 0x0400],
            colorram: [0; 0x0400],
            nmi_mask: false,
            flip_screen: !variant.is_fghtbskt(),
            pal_bank: 0,
            fg_flag: false,
            coin_counters: [0; 2],
            coin_prev: [false; 2],
            frame_count: 0,
            sound_sync_cycle: 0,
            sound_scale_rem: 0,
            sound,
            gfx1,
            gfx2,
            gfx3,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };
        drv.reset();
        Ok(drv)
    }

    fn build_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8) {
        let p1_pad = input.pads[0];
        let p2_pad = input.pads[1];

        if self.variant.is_fghtbskt() {
            // Fighting Basketball: all inputs active high.
            let mut p1 = 0u8;
            if p1_pad.has(ArcadePad::DOWN) {
                p1 |= 0x01;
            }
            if p1_pad.has(ArcadePad::UP) {
                p1 |= 0x02;
            }
            if p1_pad.has(ArcadePad::RIGHT) {
                p1 |= 0x04;
            }
            if p1_pad.has(ArcadePad::LEFT) {
                p1 |= 0x08;
            }
            if p1_pad.has(ArcadePad::BTN1) {
                p1 |= 0x10;
            }
            if p1_pad.has(ArcadePad::COIN) {
                p1 |= 0x20;
            }
            if p2_pad.has(ArcadePad::START) {
                p1 |= 0x40;
            }
            if p1_pad.has(ArcadePad::START) {
                p1 |= 0x80;
            }

            let mut p2 = 0u8;
            if p2_pad.has(ArcadePad::DOWN) {
                p2 |= 0x01;
            }
            if p2_pad.has(ArcadePad::UP) {
                p2 |= 0x02;
            }
            if p2_pad.has(ArcadePad::RIGHT) {
                p2 |= 0x04;
            }
            if p2_pad.has(ArcadePad::LEFT) {
                p2 |= 0x08;
            }
            if p2_pad.has(ArcadePad::BTN1) {
                p2 |= 0x10;
            }
            if p2_pad.has(ArcadePad::COIN) {
                p2 |= 0x20;
            }

            // Default DSW: Coin A 1C/1C (0x00), Coin B 1C/1C (0x04), Time Slow (0x00),
            // Upright (0x40), Demo Sounds On (0x80).
            let mut dsw = 0xC4u8;
            if matches!(self.config.difficulty, Difficulty::Hard | Difficulty::Hardest) {
                dsw |= 0x20;
            }
            if input.dip_a != 0 {
                dsw = input.dip_a;
            } else if self.config.dip_a != 0 {
                dsw = self.config.dip_a;
            }
            (p1, p2, dsw, 0x00)
        } else {
            // Wily Tower / Atomic Boy: all inputs active high.
            let mut p1 = 0u8;
            if p1_pad.has(ArcadePad::BTN1) {
                p1 |= 0x01;
            }
            if p1_pad.has(ArcadePad::RIGHT) {
                p1 |= 0x02;
            }
            if p1_pad.has(ArcadePad::LEFT) {
                p1 |= 0x04;
            }
            if p1_pad.has(ArcadePad::DOWN) {
                p1 |= 0x08;
            }
            if p1_pad.has(ArcadePad::UP) {
                p1 |= 0x10;
            }
            if p2_pad.has(ArcadePad::START) {
                p1 |= 0x20;
            }
            if p1_pad.has(ArcadePad::START) {
                p1 |= 0x40;
            }
            if p1_pad.has(ArcadePad::COIN) {
                p1 |= 0x80;
            }

            let mut p2 = 0u8;
            if p2_pad.has(ArcadePad::BTN1) {
                p2 |= 0x01;
            }
            if p2_pad.has(ArcadePad::RIGHT) {
                p2 |= 0x02;
            }
            if p2_pad.has(ArcadePad::LEFT) {
                p2 |= 0x04;
            }
            if p2_pad.has(ArcadePad::DOWN) {
                p2 |= 0x08;
            }
            if p2_pad.has(ArcadePad::UP) {
                p2 |= 0x10;
            }
            if p2_pad.has(ArcadePad::COIN) {
                p2 |= 0x20;
            }
            if p1_pad.has(ArcadePad::SERVICE) {
                p2 |= 0x40;
            }

            // DSW1 default: 3 lives (0x01), Normal bonus rate (0x00), 1C/1C Coin Mode 1 (0x00).
            let mut dsw1 = 0x01u8;
            match self.config.difficulty {
                Difficulty::Easiest => dsw1 = (dsw1 & !0x03) | 0x03, // 5 lives
                Difficulty::Easy => dsw1 = (dsw1 & !0x03) | 0x02,    // 4 lives
                Difficulty::Normal | Difficulty::Default => dsw1 = (dsw1 & !0x03) | 0x01, // 3 lives
                Difficulty::Hard | Difficulty::Hardest => dsw1 &= !0x03, // 2 lives
            }
            // DSW2 default: Flip Off (0x00), Upright (0x02), Coin Mode 1 (0x00), Service Off (0x00).
            let mut dsw2 = 0x02u8;
            if self.config.free_play {
                dsw1 = (dsw1 & !0xF0) | 0xF0;
                dsw2 &= !0x04;
            }
            if input.dip_a != 0 {
                dsw1 = input.dip_a;
            } else if self.config.dip_a != 0 {
                dsw1 = self.config.dip_a;
            }
            if input.dip_b != 0 {
                dsw2 = input.dip_b;
            } else if self.config.dip_b != 0 {
                dsw2 = self.config.dip_b;
            }
            if input.service_active || p1_pad.has(ArcadePad::TEST) {
                dsw2 |= 0x80;
            }
            (p1, p2, dsw1, dsw2)
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);

        let num_bg = self.gfx2.len() / 64;
        let num_fg = self.gfx1.len() / 64;
        let num_spr = self.gfx3.len() / 256;
        let pal_bank_shift = usize::from(self.pal_bank) << 4;

        // 1. Background 3bpp column-scrolled tilemap (32x32 tiles of 8x8).
        if num_bg > 0 {
            let rgba = self.fb.rgba_mut();
            for fb_y in 0..(SCREEN_H as usize) {
                let raw_y = fb_y + VIS_Y0;
                let sy_base = if self.flip_screen { 255 - raw_y } else { raw_y };
                let dst_row = fb_y * (SCREEN_W as usize) * 4;
                for fb_x in 0..(SCREEN_W as usize) {
                    let sx = if self.flip_screen { 255 - fb_x } else { fb_x };
                    let col = sx >> 3;
                    let px = sx & 7;
                    let scroll = usize::from(self.scrollram[col * 8]);
                    let ty = (sy_base + scroll) & 0xFF;
                    let row = ty >> 3;
                    let py = ty & 7;
                    let tile_idx = (row << 5) | col;
                    let attr = usize::from(self.colorram[tile_idx]);
                    let code =
                        (usize::from(self.videoram[tile_idx]) | ((attr & 0x30) << 4)) % num_bg;
                    let color = (attr & 0x0F) + pal_bank_shift;
                    let pen = usize::from(self.gfx2[code * 64 + py * 8 + px]);
                    let c = self.palette.get((color << 3) + pen);
                    let off = dst_row + fb_x * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }

        // 2. Sprites (64 entries x 4 bytes, 16x16 3bpp, transparent pen 0).
        if num_spr > 0 {
            let sy_offset = self.variant.sy_offset();
            for offs in (0..self.spriteram.len()).step_by(4) {
                let s0 = self.spriteram[offs];
                let s1 = self.spriteram[offs + 1];
                let s2 = self.spriteram[offs + 2];
                let s3 = self.spriteram[offs + 3];

                let code = (usize::from(s1) | (usize::from(s2 & 0x10) << 4)) % num_spr;
                let color = usize::from(s2 & 0x0F) + pal_bank_shift;
                let mut flip_x = (s2 & 0x20) != 0;
                let mut flip_y = false;
                let mut sx = i32::from(s3);
                let mut sy = sy_offset - i32::from(s0);

                if self.flip_screen {
                    sx = 240 - sx;
                    sy = sy_offset - sy;
                    flip_x = !flip_x;
                    flip_y = !flip_y;
                }

                let sprite_pixels = &self.gfx3[code * 256..(code + 1) * 256];
                let dst_y = sy - VIS_Y0 as i32;
                self.fb.blit_indexed(
                    sx,
                    dst_y,
                    16,
                    16,
                    sprite_pixels,
                    &self.palette,
                    color << 3,
                    Some(0),
                    flip_x,
                    flip_y,
                    1,
                );
                // Sprite horizontal wraparound verified on M63 hardware.
                if sx > 0xF0 {
                    self.fb.blit_indexed(
                        sx - 0x100,
                        dst_y,
                        16,
                        16,
                        sprite_pixels,
                        &self.palette,
                        color << 3,
                        Some(0),
                        flip_x,
                        flip_y,
                        1,
                    );
                }
            }
        }

        // 3. Foreground 2bpp text tilemap (32x32 tiles of 8x8, transparent pen 0).
        if num_fg > 0 {
            let fg_pal_base = self.variant.fg_pal_base();
            let rgba = self.fb.rgba_mut();
            for fb_y in 0..(SCREEN_H as usize) {
                let raw_y = fb_y + VIS_Y0;
                let sy = if self.flip_screen { 255 - raw_y } else { raw_y };
                let row = sy >> 3;
                let py = sy & 7;
                let dst_row = fb_y * (SCREEN_W as usize) * 4;
                for fb_x in 0..(SCREEN_W as usize) {
                    let sx = if self.flip_screen { 255 - fb_x } else { fb_x };
                    let col = sx >> 3;
                    let px_raw = sx & 7;
                    let px = if self.fg_flag { 7 - px_raw } else { px_raw };
                    let tile_idx = (row << 5) | col;
                    let code = usize::from(self.videoram2[tile_idx]) % num_fg;
                    let pen = usize::from(self.gfx1[code * 64 + py * 8 + px]);
                    if pen != 0 {
                        let c = self.palette.get(fg_pal_base + pen);
                        let off = dst_row + fb_x * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for M63Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.variant.is_fghtbskt() {
            "Irem M63 (Z80 @ 3 MHz, I8039 @ 3 MHz, AY-3-8910 + 8 kHz PCM, 256x224)".to_owned()
        } else {
            "Irem M63 (Z80 @ 3 MHz, I8039 @ 3 MHz, 2x AY-3-8910, 256x224)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.sound.begin_frame();
        if self.frame_count.is_multiple_of(self.variant.sound_t1_divider()) {
            self.sound.sound_irq_t1 = true;
        }
        self.frame_count = self.frame_count.wrapping_add(1);

        let (p1_port, p2_port, dsw1, dsw2) = self.build_ports(input);
        let cpu_speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 300));
        let frame_cycles = (CYCLES_PER_FRAME * cpu_speed_pct) / 100;
        let (start, end) = crate::frame::bounds(self.main_cpu.cycles(), frame_cycles);
        // The frame starts at VBLANK, which pulses `/NMI` when it is unmasked (`vblank_irq`).
        if start >= 0 && self.nmi_mask {
            self.main_cpu.nmi();
        }

        {
            let mut bus = M63MainBus {
                variant: self.variant,
                main_rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                extra_ram: &mut self.extra_ram,
                spriteram: &mut self.spriteram,
                scrollram: &mut self.scrollram,
                videoram2: &mut self.videoram2,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                nmi_mask: &mut self.nmi_mask,
                flip_screen: &mut self.flip_screen,
                pal_bank: &mut self.pal_bank,
                fg_flag: &mut self.fg_flag,
                coin_counters: &mut self.coin_counters,
                coin_prev: &mut self.coin_prev,
                p1_port,
                p2_port,
                dsw1,
                dsw2,
                sound: &mut self.sound,
                sound_sync_cycle: &mut self.sound_sync_cycle,
                sound_scale_rem: &mut self.sound_scale_rem,
                cpu_speed_pct,
                render_audio,
            };

            crate::trace::run_z80(&mut self.main_cpu, &mut bus, end);
            let end_cycle = self.main_cpu.cycles();
            bus.sync_sound(end_cycle);
        }

        if render_video {
            self.render_frame();
        }
        let _ = self.sound.finish_frame(render_audio);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.work_ram.fill(0);
        self.extra_ram.fill(0);
        self.spriteram.fill(0);
        self.scrollram.fill(0);
        self.videoram2.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.nmi_mask = false;
        self.flip_screen = !self.variant.is_fghtbskt();
        self.pal_bank = 0;
        self.fg_flag = false;
        self.coin_counters = [0; 2];
        self.coin_prev = [false; 2];
        self.frame_count = 0;
        self.sound_sync_cycle = self.main_cpu.cycles();
        self.sound_scale_rem = 0;
        self.sound.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM63", 1, |io, _| {
            self.variant.state(io);
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.extra_ram.state(io);
            self.spriteram.state(io);
            self.scrollram.state(io);
            self.videoram2.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.nmi_mask.state(io);
            self.flip_screen.state(io);
            self.pal_bank.state(io);
            self.fg_flag.state(io);
            self.coin_counters.state(io);
            self.coin_prev.state(io);
            self.frame_count.state(io);
            self.sound_sync_cycle.state(io);
            self.sound_scale_rem.state(io);
            self.sound.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        if self.variant.is_fghtbskt() {
            Some(&mut self.work_ram[..0x0800])
        } else {
            Some(&mut self.work_ram)
        }
    }
}

/// Factory function creating an [`M63Driver`] instance for `cab-drivers` registration.
///
/// # Errors
/// Returns an error if the ROM set is missing any required region.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(M63Driver::new(rom_set, config)?))
}
