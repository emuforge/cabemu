//! Extended Nintendo Golden Age arcade board drivers:
//! - `dkong_ext`: Donkey Kong Jr., Donkey Kong 3 (dual Ricoh RP2A03 sound CPUs + Z80-DMA),
//!   Radar Scope, Pest Place, and Donkey Kong Z80/S2650 conversions.
//! - `mario`: Mario Bros. (Z80 + M58715 MCS-48 + Z80-DMA + discrete walk/skid SFX) and Masao (AY-3-8910).
//! - `popeye`: Popeye and Sky Skipper (Z80 with TPP2/TNX1 decryption, AY-3-8910, 512x448 video).
//! - `spacefb`: Space Firebird and Space Demon (Z80 + I8035 + 8-bit DAC + 17-bit LFSR starfield).
//!
//! Hardware details and circuit equations are derived from audited BSD-3-Clause MAME `mame0289`
//! sources (`nintendo/dkong.cpp`, `nintendo/dkong_v.cpp`, `nintendo/dkong_a.cpp`,
//! `nintendo/mario.cpp`, `nintendo/popeye.cpp`, `nintendo/popeye_v.cpp`, `nintendo/spacefb.cpp`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_6502::{Bus as Cpu6502Bus, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_s2650::Cpu as S2650Cpu;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::nintendo_ext_roms::{NintendoVariant, rom_chunk_map, variant_for};

mod dkong_s2650;
mod epos;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};
use dkong_s2650::{DkongExtS2650Bus, S2650Conv};
use epos::Epos;

/// Board driver identifier for extended Donkey Kong family boards.
pub const DKONG_EXT_DRIVER_ID: &str = "dkong_ext";
/// Board driver identifier for Mario Bros. and Masao.
pub const MARIO_DRIVER_ID: &str = "mario";
/// Board driver identifier for Popeye and Sky Skipper.
pub const POPEYE_DRIVER_ID: &str = "popeye";
/// Board driver identifier for Space Firebird and Space Demon.
pub const SPACEFB_DRIVER_ID: &str = "spacefb";

const AUDIO_SR: f64 = DEFAULT_SAMPLE_RATE as f64;
const AUDIO_DT: f64 = 1.0 / AUDIO_SR;

/// Builds an unpacked ROM buffer applying any MAME `ROM_CONTINUE` chunk map for `(shortname, region)`.
fn load_unpacked_region(rom_set: &LoadedRomSet, region: &str, min_size: usize) -> Vec<u8> {
    let raw = rom_set.region(region).unwrap_or(&[]);
    if let Some(chunks) = rom_chunk_map(rom_set.desc.shortname, region) {
        // At least the region's whole size: the chunks can leave its end unfilled, and the
        // graphics decoders find their planes from the size.
        let mut max_end = min_size.max(raw.len());
        for &(_, dst, len) in chunks {
            max_end = max_end.max(dst + len);
        }
        let mut out = vec![0u8; max_end];
        for &(src, dst, len) in chunks {
            if src + len <= raw.len() && dst + len <= out.len() {
                out[dst..dst + len].copy_from_slice(&raw[src..src + len]);
            }
        }
        out
    } else {
        let mut out = vec![0u8; raw.len().max(min_size)];
        out[..raw.len()].copy_from_slice(raw);
        out
    }
}

/// Evaluates a Nintendo open-collector resistor-network color channel (inverted or direct).
fn eval_nintendo_dac(bits: u8, weights: &[f64], inverted: bool) -> u8 {
    let mut sum_g = 0.0f64;
    let mut max_g = 0.0f64;
    for (i, &r_ohm) in weights.iter().enumerate() {
        if r_ohm <= 0.0 {
            continue;
        }
        let g = 1.0 / r_ohm;
        max_g += g;
        let bit = ((bits >> i) & 1) != 0;
        let active = if inverted { !bit } else { bit };
        if active {
            sum_g += g;
        }
    }
    if max_g <= 0.0 {
        return 0;
    }
    ((sum_g / max_g) * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Decodes a standard 256-entry Donkey Kong / DKJr / Radar Scope inverted dual-4-bit PROM palette
/// using the TKG-04 / Sanyo EZV20 resistor network (`dkong_v.cpp` `dkong2b_palette`).
///
/// `proms[0..0x100]` is the low nibble PROM (`2e`/`2k`: G low 2 bits + B 2 bits), and
/// `proms[0x100..0x200]` is the high nibble PROM (`2f`/`2j`: R 3 bits + G high 1 bit).
fn decode_dkong_palette(proms: &[u8], invert_prom: bool) -> Palette {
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
    let mask = if invert_prom { 0xFF } else { 0x00 };
    let mut rgb = [[0u8; 3]; 256];
    for (i, c) in rgb.iter_mut().enumerate() {
        let (n, bits) = if (i & 0x03) == 0 {
            (&background, [1, 1, 1])
        } else {
            let lo = proms.get(i).copied().unwrap_or(0) ^ mask;
            let hi = proms.get(0x100 + i).copied().unwrap_or(0) ^ mask;
            (&colour, [(hi >> 1) & 0x07, ((hi << 2) & 0x04) | ((lo >> 2) & 0x03), lo & 0x03])
        };
        *c = [
            crate::resnet::level(n, 0, bits[0]),
            crate::resnet::level(n, 1, bits[1]),
            crate::resnet::level(n, 2, bits[2]),
        ];
    }
    crate::resnet::normalize(&mut rgb);
    let mut pal = Palette::new(256);
    for (i, c) in rgb.iter().enumerate() {
        if (i & 0x03) == 0 {
            pal.set_rgb(i, 0, 0, 0);
        } else {
            pal.set_rgb(i, c[0], c[1], c[2]);
        }
    }
    pal
}

/// Decodes Donkey Kong 3's 256-entry 12-bit inverted PROM palette (`dkc1-c.1d` RG, `dkc1-c.1c` B).
fn decode_dkong3_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    let w = [2200.0, 1000.0, 470.0, 220.0];
    for i in 0..256 {
        if (i & 0x03) == 0 {
            pal.set_rgb(i, 0, 0, 0);
            continue;
        }
        let rg = proms.get(i).copied().unwrap_or(0);
        let b_byte = proms.get(0x200 + i).copied().unwrap_or(0);
        let r = eval_nintendo_dac((rg >> 4) & 0x0F, &w, true);
        let g = eval_nintendo_dac(rg & 0x0F, &w, true);
        let b = eval_nintendo_dac(b_byte & 0x0F, &w, true);
        pal.set_rgb(i, r, g, b);
    }
    pal
}

/// Decodes Mario Bros. 256-entry inverted PROM palette (`tma1-c-4p.4p` bytes `0..256`).
fn decode_mario_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    let rg_w = [1000.0, 470.0, 220.0];
    let b_w = [470.0, 220.0];
    for i in 0..256 {
        let v = proms.get(i).copied().unwrap_or(0);
        let r = eval_nintendo_dac((v >> 5) & 0x07, &rg_w, true);
        let g = eval_nintendo_dac((v >> 2) & 0x07, &rg_w, true);
        let b = eval_nintendo_dac(v & 0x03, &b_w, true);
        pal.set_rgb(i, r, g, b);
    }
    pal
}

// ============================================================================
// Shared DMA Controllers: Intel 8257 (DKJr/RadarScp) and Zilog Z80-DMA (DK3/Mario)
// ============================================================================

/// Intel 8257 DMA controller subset used by Nintendo Donkey Kong / DKJr boards.
#[derive(Clone, Debug, Default)]
struct Dma8257 {
    addr: [u16; 4],
    count: [u16; 4],
    mode: u8,
    hi_byte: bool,
    drq: bool,
}

impl Dma8257 {
    fn write(&mut self, reg: u8, val: u8) {
        let r = reg & 0x0F;
        if r < 8 {
            let ch = usize::from(r >> 1);
            let is_count = (r & 1) != 0;
            if !self.hi_byte {
                if is_count {
                    self.count[ch] = (self.count[ch] & 0xFF00) | u16::from(val);
                } else {
                    self.addr[ch] = (self.addr[ch] & 0xFF00) | u16::from(val);
                }
            } else if is_count {
                self.count[ch] = (self.count[ch] & 0x00FF) | (u16::from(val) << 8);
            } else {
                self.addr[ch] = (self.addr[ch] & 0x00FF) | (u16::from(val) << 8);
            }
            self.hi_byte = !self.hi_byte;
        } else if r == 8 {
            self.mode = val;
            self.hi_byte = false;
        }
    }

    fn read(&self, reg: u8) -> u8 {
        let r = reg & 0x0F;
        if r == 8 { 0x0F } else { 0 }
    }

    /// Executes channel 0 -> channel 1 memory-to-memory transfer when DRQ rises.
    fn collect_transfer(&mut self) -> Option<(u16, u16, usize)> {
        if (self.mode & 0x03) == 0 {
            return None;
        }
        let len = (usize::from(self.count[0] & 0x3FFF) + 1).min(0x400);
        let src = self.addr[0];
        let dst = self.addr[1];
        if (self.mode & 0x80) != 0 {
            self.addr[0] = self.addr[2];
            self.count[0] = self.count[2];
            self.addr[1] = self.addr[3];
            self.count[1] = self.count[3];
        }
        Some((src, dst, len))
    }
}

impl Stateful for Dma8257 {
    fn state(&mut self, io: &mut StateIo) {
        self.addr.state(io);
        self.count.state(io);
        self.mode.state(io);
        self.hi_byte.state(io);
        self.drq.state(io);
    }
}

/// Zilog Z80-DMA controller subset used by Donkey Kong 3 and Mario Bros. (`OUT ($00)` + RDY latch).
#[derive(Clone, Debug, Default)]
struct Z80Dma {
    port_a_start: u16,
    port_b_start: u16,
    block_len: u16,
    port_a_step: i16,
    port_b_step: i16,
    dir_a_to_b: bool,
    enabled: bool,
    rdy: bool,
    /// Pending parameter byte queue for multi-byte WR0..WR6 commands.
    pending_kind: u8,
    pending_mask: u8,
    pending_idx: u8,
}

impl Z80Dma {
    fn reset(&mut self) {
        self.enabled = false;
        self.pending_kind = 0;
        self.pending_mask = 0;
        self.pending_idx = 0;
    }

    fn write(&mut self, val: u8) {
        if self.pending_mask != 0 {
            // Consume next parameter byte indicated by lowest set bit of pending_mask.
            let bit = self.pending_mask.trailing_zeros() as u8;
            self.pending_mask &= !(1 << bit);
            match (self.pending_kind, bit) {
                (0, 0) => self.port_a_start = (self.port_a_start & 0xFF00) | u16::from(val),
                (0, 1) => self.port_a_start = (self.port_a_start & 0x00FF) | (u16::from(val) << 8),
                (0, 2) => self.block_len = (self.block_len & 0xFF00) | u16::from(val),
                (0, 3) => self.block_len = (self.block_len & 0x00FF) | (u16::from(val) << 8),
                (4, 0) => self.port_b_start = (self.port_b_start & 0xFF00) | u16::from(val),
                (4, 1) => self.port_b_start = (self.port_b_start & 0x00FF) | (u16::from(val) << 8),
                _ => {}
            }
            return;
        }

        if (val & 0x80) == 0 {
            match val & 0x03 {
                // WR1 (Port A config): bit 4..5 increment/decrement/fixed, bit 6 timing follows.
                0x00 if (val & 0x07) == 0x04 => {
                    self.port_a_step = match (val >> 4) & 3 {
                        0 => -1,
                        1 => 1,
                        _ => 0,
                    };
                    if (val & 0x40) != 0 {
                        self.pending_kind = 1;
                        self.pending_mask = 0x01;
                    }
                }
                // WR2 (Port B config): bit 4..5 increment/decrement/fixed, bit 6 timing follows.
                0x00 => {
                    self.port_b_step = match (val >> 4) & 3 {
                        0 => -1,
                        1 => 1,
                        _ => 0,
                    };
                    if (val & 0x40) != 0 {
                        self.pending_kind = 2;
                        self.pending_mask = 0x01;
                    }
                }
                // WR0: transfer/search command + parameter mask in bits 3..6.
                _ => {
                    self.dir_a_to_b = (val & 0x04) != 0;
                    self.pending_kind = 0;
                    self.pending_mask = (val >> 3) & 0x0F;
                }
            }
        } else {
            match val & 0x83 {
                // WR3
                0x80 => {
                    self.enabled = (val & 0x40) != 0;
                    self.pending_kind = 3;
                    self.pending_mask = (val >> 3) & 0x03;
                }
                // WR4: mode + Port B start address + interrupt control
                0x81 => {
                    self.pending_kind = 4;
                    let mut mask = (val >> 2) & 0x03;
                    if (val & 0x10) != 0 {
                        mask |= 0x04;
                    }
                    self.pending_mask = mask;
                }
                // WR5
                0x82 => {}
                // WR6: commands
                0x83 => match val {
                    0xC3 => self.reset(),
                    0x87 => self.enabled = true,
                    0x83 => self.enabled = false,
                    0xBB => {
                        self.pending_kind = 6;
                        self.pending_mask = 0x01;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn read(&self) -> u8 {
        0x3B
    }

    fn transfer_params(&self) -> Option<(u16, u16, i16, i16, bool, usize)> {
        if !self.enabled {
            return None;
        }
        let len = (usize::from(self.block_len) + 1).min(0x800);
        Some((
            self.port_a_start,
            self.port_b_start,
            self.port_a_step,
            self.port_b_step,
            self.dir_a_to_b,
            len,
        ))
    }
}

impl Stateful for Z80Dma {
    fn state(&mut self, io: &mut StateIo) {
        self.port_a_start.state(io);
        self.port_b_start.state(io);
        self.block_len.state(io);
        self.port_a_step.state(io);
        self.port_b_step.state(io);
        self.dir_a_to_b.state(io);
        self.enabled.state(io);
        self.rdy.state(io);
        self.pending_kind.state(io);
        self.pending_mask.state(io);
        self.pending_idx.state(io);
    }
}

// ============================================================================
// Ricoh RP2A03 APU (Dual-2A03 Sound System for Donkey Kong 3)
// ============================================================================

const APU_LENGTH_TABLE: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14, 12, 16, 24, 18, 48, 20, 96, 22,
    192, 24, 72, 26, 16, 28, 32, 30,
];

const APU_DUTY_TABLE: [[u8; 8]; 4] = [
    [0, 1, 0, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 0, 0, 0],
    [0, 1, 1, 1, 1, 0, 0, 0],
    [1, 0, 0, 1, 1, 1, 1, 1],
];

const APU_TRI_TABLE: [u8; 32] = [
    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15,
];

const APU_NOISE_PERIOD: [u16; 16] =
    [4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068];

const APU_DMC_RATE: [u16; 16] =
    [428, 380, 340, 320, 286, 254, 226, 214, 190, 160, 142, 128, 106, 84, 72, 54];

#[derive(Clone, Debug, Default)]
struct ApuPulse {
    enabled: bool,
    duty: u8,
    halt_loop: bool,
    const_vol: bool,
    vol_env: u8,
    env_start: bool,
    env_div: u8,
    env_decay: u8,
    sweep_en: bool,
    sweep_period: u8,
    sweep_neg: bool,
    sweep_shift: u8,
    sweep_reload: bool,
    sweep_div: u8,
    timer_period: u16,
    timer_val: u16,
    seq_pos: u8,
    length: u8,
    is_ch1: bool,
}

impl ApuPulse {
    fn write(&mut self, reg: u8, val: u8) {
        match reg {
            0 => {
                self.duty = (val >> 6) & 3;
                self.halt_loop = (val & 0x20) != 0;
                self.const_vol = (val & 0x10) != 0;
                self.vol_env = val & 0x0F;
            }
            1 => {
                self.sweep_en = (val & 0x80) != 0;
                self.sweep_period = (val >> 4) & 7;
                self.sweep_neg = (val & 0x08) != 0;
                self.sweep_shift = val & 7;
                self.sweep_reload = true;
            }
            2 => {
                self.timer_period = (self.timer_period & 0x0700) | u16::from(val);
            }
            3 => {
                self.timer_period = (self.timer_period & 0x00FF) | (u16::from(val & 7) << 8);
                if self.enabled {
                    self.length = APU_LENGTH_TABLE[usize::from(val >> 3)];
                }
                self.seq_pos = 0;
                self.env_start = true;
            }
            _ => {}
        }
    }

    fn clock_timer(&mut self) {
        if self.timer_val == 0 {
            self.timer_val = self.timer_period;
            self.seq_pos = (self.seq_pos + 1) & 7;
        } else {
            self.timer_val -= 1;
        }
    }

    fn clock_envelope(&mut self) {
        if self.env_start {
            self.env_start = false;
            self.env_decay = 15;
            self.env_div = self.vol_env;
        } else if self.env_div == 0 {
            self.env_div = self.vol_env;
            if self.env_decay > 0 {
                self.env_decay -= 1;
            } else if self.halt_loop {
                self.env_decay = 15;
            }
        } else {
            self.env_div -= 1;
        }
    }

    fn sweep_target(&self) -> u16 {
        let change = self.timer_period >> self.sweep_shift;
        if self.sweep_neg {
            let sub = if self.is_ch1 { change.wrapping_add(1) } else { change };
            self.timer_period.saturating_sub(sub)
        } else {
            self.timer_period.wrapping_add(change)
        }
    }

    fn clock_sweep_and_length(&mut self) {
        if !self.halt_loop && self.length > 0 {
            self.length -= 1;
        }
        let target = self.sweep_target();
        let muted = self.timer_period < 8 || target > 0x7FF;
        if self.sweep_div == 0 && self.sweep_en && self.sweep_shift > 0 && !muted {
            self.timer_period = target;
        }
        if self.sweep_div == 0 || self.sweep_reload {
            self.sweep_div = self.sweep_period;
            self.sweep_reload = false;
        } else {
            self.sweep_div -= 1;
        }
    }

    fn output(&self) -> u8 {
        if !self.enabled || self.length == 0 || self.timer_period < 8 || self.sweep_target() > 0x7FF
        {
            return 0;
        }
        if APU_DUTY_TABLE[usize::from(self.duty)][usize::from(self.seq_pos)] == 0 {
            return 0;
        }
        if self.const_vol { self.vol_env } else { self.env_decay }
    }
}

impl Stateful for ApuPulse {
    fn state(&mut self, io: &mut StateIo) {
        self.enabled.state(io);
        self.duty.state(io);
        self.halt_loop.state(io);
        self.const_vol.state(io);
        self.vol_env.state(io);
        self.env_start.state(io);
        self.env_div.state(io);
        self.env_decay.state(io);
        self.sweep_en.state(io);
        self.sweep_period.state(io);
        self.sweep_neg.state(io);
        self.sweep_shift.state(io);
        self.sweep_reload.state(io);
        self.sweep_div.state(io);
        self.timer_period.state(io);
        self.timer_val.state(io);
        self.seq_pos.state(io);
        self.length.state(io);
        self.is_ch1.state(io);
    }
}

#[derive(Clone, Debug, Default)]
struct ApuTriangle {
    enabled: bool,
    control: bool,
    linear_load: u8,
    linear_val: u8,
    linear_reload: bool,
    timer_period: u16,
    timer_val: u16,
    seq_pos: u8,
    length: u8,
}

impl ApuTriangle {
    fn write(&mut self, reg: u8, val: u8) {
        match reg {
            0 => {
                self.control = (val & 0x80) != 0;
                self.linear_load = val & 0x7F;
            }
            2 => {
                self.timer_period = (self.timer_period & 0x0700) | u16::from(val);
            }
            3 => {
                self.timer_period = (self.timer_period & 0x00FF) | (u16::from(val & 7) << 8);
                if self.enabled {
                    self.length = APU_LENGTH_TABLE[usize::from(val >> 3)];
                }
                self.linear_reload = true;
            }
            _ => {}
        }
    }

    fn clock_timer(&mut self) {
        if self.timer_val == 0 {
            self.timer_val = self.timer_period;
            if self.length > 0 && self.linear_val > 0 && self.timer_period >= 2 {
                self.seq_pos = (self.seq_pos + 1) & 31;
            }
        } else {
            self.timer_val -= 1;
        }
    }

    fn clock_linear(&mut self) {
        if self.linear_reload {
            self.linear_val = self.linear_load;
        } else if self.linear_val > 0 {
            self.linear_val -= 1;
        }
        if !self.control {
            self.linear_reload = false;
        }
    }

    fn clock_length(&mut self) {
        if !self.control && self.length > 0 {
            self.length -= 1;
        }
    }

    fn output(&self) -> u8 {
        if !self.enabled || self.timer_period < 2 {
            return 0;
        }
        APU_TRI_TABLE[usize::from(self.seq_pos)]
    }
}

impl Stateful for ApuTriangle {
    fn state(&mut self, io: &mut StateIo) {
        self.enabled.state(io);
        self.control.state(io);
        self.linear_load.state(io);
        self.linear_val.state(io);
        self.linear_reload.state(io);
        self.timer_period.state(io);
        self.timer_val.state(io);
        self.seq_pos.state(io);
        self.length.state(io);
    }
}

#[derive(Clone, Debug)]
struct ApuNoise {
    enabled: bool,
    halt_loop: bool,
    const_vol: bool,
    vol_env: u8,
    env_start: bool,
    env_div: u8,
    env_decay: u8,
    mode: bool,
    timer_period: u16,
    timer_val: u16,
    lfsr: u16,
    length: u8,
}

impl Default for ApuNoise {
    fn default() -> Self {
        Self {
            enabled: false,
            halt_loop: false,
            const_vol: false,
            vol_env: 0,
            env_start: false,
            env_div: 0,
            env_decay: 0,
            mode: false,
            timer_period: APU_NOISE_PERIOD[0],
            timer_val: 0,
            lfsr: 1,
            length: 0,
        }
    }
}

impl ApuNoise {
    fn write(&mut self, reg: u8, val: u8) {
        match reg {
            0 => {
                self.halt_loop = (val & 0x20) != 0;
                self.const_vol = (val & 0x10) != 0;
                self.vol_env = val & 0x0F;
            }
            2 => {
                self.mode = (val & 0x80) != 0;
                self.timer_period = APU_NOISE_PERIOD[usize::from(val & 0x0F)];
            }
            3 => {
                if self.enabled {
                    self.length = APU_LENGTH_TABLE[usize::from(val >> 3)];
                }
                self.env_start = true;
            }
            _ => {}
        }
    }

    fn clock_timer(&mut self) {
        if self.timer_val == 0 {
            self.timer_val = self.timer_period;
            let tap = if self.mode { (self.lfsr >> 6) & 1 } else { (self.lfsr >> 1) & 1 };
            let fb = (self.lfsr & 1) ^ tap;
            self.lfsr = (self.lfsr >> 1) | (fb << 14);
        } else {
            self.timer_val -= 1;
        }
    }

    fn clock_envelope(&mut self) {
        if self.env_start {
            self.env_start = false;
            self.env_decay = 15;
            self.env_div = self.vol_env;
        } else if self.env_div == 0 {
            self.env_div = self.vol_env;
            if self.env_decay > 0 {
                self.env_decay -= 1;
            } else if self.halt_loop {
                self.env_decay = 15;
            }
        } else {
            self.env_div -= 1;
        }
    }

    fn clock_length(&mut self) {
        if !self.halt_loop && self.length > 0 {
            self.length -= 1;
        }
    }

    fn output(&self) -> u8 {
        if !self.enabled || self.length == 0 || (self.lfsr & 1) != 0 {
            return 0;
        }
        if self.const_vol { self.vol_env } else { self.env_decay }
    }
}

impl Stateful for ApuNoise {
    fn state(&mut self, io: &mut StateIo) {
        self.enabled.state(io);
        self.halt_loop.state(io);
        self.const_vol.state(io);
        self.vol_env.state(io);
        self.env_start.state(io);
        self.env_div.state(io);
        self.env_decay.state(io);
        self.mode.state(io);
        self.timer_period.state(io);
        self.timer_val.state(io);
        self.lfsr.state(io);
        self.length.state(io);
    }
}

#[derive(Clone, Debug, Default)]
struct ApuDmc {
    irq_en: bool,
    loop_flag: bool,
    rate_period: u16,
    rate_val: u16,
    output_level: u8,
    sample_addr: u16,
    sample_len: u16,
    cur_addr: u16,
    bytes_left: u16,
    shift_reg: u8,
    bits_left: u8,
    silence: bool,
    irq_flag: bool,
}

impl ApuDmc {
    fn write(&mut self, reg: u8, val: u8) {
        match reg {
            0 => {
                self.irq_en = (val & 0x80) != 0;
                if !self.irq_en {
                    self.irq_flag = false;
                }
                self.loop_flag = (val & 0x40) != 0;
                self.rate_period = APU_DMC_RATE[usize::from(val & 0x0F)];
            }
            1 => {
                self.output_level = val & 0x7F;
            }
            2 => {
                self.sample_addr = 0xC000 | (u16::from(val) << 6);
            }
            3 => {
                self.sample_len = (u16::from(val) << 4) | 1;
            }
            _ => {}
        }
    }

    fn set_enabled(&mut self, en: bool) {
        self.irq_flag = false;
        if !en {
            self.bytes_left = 0;
        } else if self.bytes_left == 0 {
            self.cur_addr = self.sample_addr;
            self.bytes_left = self.sample_len;
        }
    }

    fn clock(&mut self, rom: &[u8]) {
        if self.rate_val == 0 {
            self.rate_val = self.rate_period.max(54);
            if !self.silence {
                if (self.shift_reg & 1) != 0 {
                    if self.output_level <= 125 {
                        self.output_level += 2;
                    }
                } else if self.output_level >= 2 {
                    self.output_level -= 2;
                }
            }
            self.shift_reg >>= 1;
            if self.bits_left == 0 {
                self.bits_left = 8;
                if self.bytes_left > 0 {
                    let rom_off = usize::from(self.cur_addr & 0x1FFF);
                    self.shift_reg = rom.get(rom_off).copied().unwrap_or(0);
                    self.cur_addr =
                        if self.cur_addr == 0xFFFF { 0x8000 } else { self.cur_addr + 1 };
                    self.bytes_left -= 1;
                    self.silence = false;
                    if self.bytes_left == 0 {
                        if self.loop_flag {
                            self.cur_addr = self.sample_addr;
                            self.bytes_left = self.sample_len;
                        } else if self.irq_en {
                            self.irq_flag = true;
                        }
                    }
                } else {
                    self.silence = true;
                }
            }
            self.bits_left = self.bits_left.saturating_sub(1);
        } else {
            self.rate_val -= 1;
        }
    }
}

impl Stateful for ApuDmc {
    fn state(&mut self, io: &mut StateIo) {
        self.irq_en.state(io);
        self.loop_flag.state(io);
        self.rate_period.state(io);
        self.rate_val.state(io);
        self.output_level.state(io);
        self.sample_addr.state(io);
        self.sample_len.state(io);
        self.cur_addr.state(io);
        self.bytes_left.state(io);
        self.shift_reg.state(io);
        self.bits_left.state(io);
        self.silence.state(io);
        self.irq_flag.state(io);
    }
}

/// Complete Ricoh RP2A03 sound unit (6502 CPU without decimal mode + 5-channel NES APU).
#[derive(Clone)]
struct Rp2a03Unit {
    cpu: Cpu6502,
    ram: Vec<u8>,
    rom: Vec<u8>,
    pulse1: ApuPulse,
    pulse2: ApuPulse,
    triangle: ApuTriangle,
    noise: ApuNoise,
    dmc: ApuDmc,
    frame_mode5: bool,
    frame_irq_inhibit: bool,
    frame_irq: bool,
    frame_cycles: u32,
    apu_odd: bool,
    nmi_line: bool,
    in_reset: bool,
    latch_a: u8,
    latch_b: u8,
    hp_prev_in: f32,
    hp_prev_out: f32,
    sample_accum: f32,
    sample_count: u32,
    cycle_accum: u32,
}

impl Rp2a03Unit {
    fn new(rom_region: &[u8]) -> Self {
        let mut rom = vec![0u8; 0x2000];
        let src = if rom_region.len() >= 0xA000 {
            &rom_region[0x8000..0xA000]
        } else if rom_region.len() >= 0x2000 {
            &rom_region[..0x2000]
        } else {
            rom_region
        };
        rom[..src.len().min(0x2000)].copy_from_slice(&src[..src.len().min(0x2000)]);
        let pulse1 = ApuPulse { is_ch1: true, ..Default::default() };
        let mut unit = Self {
            cpu: Cpu6502::new(Cpu6502Variant::Ricoh2A03),
            ram: vec![0u8; 0x800],
            rom,
            pulse1,
            pulse2: ApuPulse::default(),
            triangle: ApuTriangle::default(),
            noise: ApuNoise::default(),
            dmc: ApuDmc::default(),
            frame_mode5: false,
            frame_irq_inhibit: false,
            frame_irq: false,
            frame_cycles: 0,
            apu_odd: false,
            nmi_line: false,
            in_reset: false,
            latch_a: 0,
            latch_b: 0,
            hp_prev_in: 0.0,
            hp_prev_out: 0.0,
            sample_accum: 0.0,
            sample_count: 0,
            cycle_accum: 0,
        };
        unit.reset();
        unit
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.pulse1 = ApuPulse { is_ch1: true, ..ApuPulse::default() };
        self.pulse2 = ApuPulse::default();
        self.triangle = ApuTriangle::default();
        self.noise = ApuNoise::default();
        self.dmc = ApuDmc::default();
        self.frame_mode5 = false;
        self.frame_irq_inhibit = false;
        self.frame_irq = false;
        self.frame_cycles = 0;
        self.apu_odd = false;
        self.nmi_line = false;
        self.hp_prev_in = 0.0;
        self.hp_prev_out = 0.0;
        self.sample_accum = 0.0;
        self.sample_count = 0;
        self.cycle_accum = 0;
        self.cpu = Cpu6502::new(Cpu6502Variant::Ricoh2A03);
    }

    fn write_apu(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x4003 => self.pulse1.write((addr & 3) as u8, val),
            0x4004..=0x4007 => self.pulse2.write((addr & 3) as u8, val),
            0x4008..=0x400B => self.triangle.write((addr & 3) as u8, val),
            0x400C..=0x400F => self.noise.write((addr & 3) as u8, val),
            0x4010..=0x4013 => self.dmc.write((addr & 3) as u8, val),
            0x4015 => {
                self.pulse1.enabled = (val & 0x01) != 0;
                if !self.pulse1.enabled {
                    self.pulse1.length = 0;
                }
                self.pulse2.enabled = (val & 0x02) != 0;
                if !self.pulse2.enabled {
                    self.pulse2.length = 0;
                }
                self.triangle.enabled = (val & 0x04) != 0;
                if !self.triangle.enabled {
                    self.triangle.length = 0;
                }
                self.noise.enabled = (val & 0x08) != 0;
                if !self.noise.enabled {
                    self.noise.length = 0;
                }
                self.dmc.set_enabled((val & 0x10) != 0);
            }
            0x4017 => {
                self.frame_mode5 = (val & 0x80) != 0;
                self.frame_irq_inhibit = (val & 0x40) != 0;
                if self.frame_irq_inhibit {
                    self.frame_irq = false;
                }
                self.frame_cycles = 0;
                if self.frame_mode5 {
                    self.clock_quarter();
                    self.clock_half();
                }
            }
            _ => {}
        }
    }

    fn read_status(&mut self) -> u8 {
        let mut s = 0u8;
        if self.pulse1.length > 0 {
            s |= 0x01;
        }
        if self.pulse2.length > 0 {
            s |= 0x02;
        }
        if self.triangle.length > 0 {
            s |= 0x04;
        }
        if self.noise.length > 0 {
            s |= 0x08;
        }
        if self.dmc.bytes_left > 0 {
            s |= 0x10;
        }
        if self.frame_irq {
            s |= 0x40;
        }
        if self.dmc.irq_flag {
            s |= 0x80;
        }
        self.frame_irq = false;
        s
    }

    fn clock_quarter(&mut self) {
        self.pulse1.clock_envelope();
        self.pulse2.clock_envelope();
        self.triangle.clock_linear();
        self.noise.clock_envelope();
    }

    fn clock_half(&mut self) {
        self.pulse1.clock_sweep_and_length();
        self.pulse2.clock_sweep_and_length();
        self.triangle.clock_length();
        self.noise.clock_length();
    }

    fn step_apu_cycle(&mut self, out: &mut Vec<i16>) {
        self.triangle.clock_timer();
        self.dmc.clock(&self.rom);
        self.apu_odd = !self.apu_odd;
        if self.apu_odd {
            self.pulse1.clock_timer();
            self.pulse2.clock_timer();
            self.noise.clock_timer();
        }
        self.frame_cycles += 1;
        match self.frame_cycles {
            7457 => self.clock_quarter(),
            14913 => {
                self.clock_quarter();
                self.clock_half();
            }
            22371 => self.clock_quarter(),
            29829 if !self.frame_mode5 => {
                self.clock_quarter();
                self.clock_half();
                if !self.frame_irq_inhibit {
                    self.frame_irq = true;
                }
                self.frame_cycles = 0;
            }
            37281 if self.frame_mode5 => {
                self.clock_quarter();
                self.clock_half();
                self.frame_cycles = 0;
            }
            _ => {}
        }

        let p_sum = f32::from(self.pulse1.output()) + f32::from(self.pulse2.output());
        let pulse_out = if p_sum > 0.0 { 95.88 / (8128.0 / p_sum + 100.0) } else { 0.0 };
        let t_out = f32::from(self.triangle.output()) / 8227.0
            + f32::from(self.noise.output()) / 12241.0
            + f32::from(self.dmc.output_level) / 22638.0;
        let tnd_out = if t_out > 0.0 { 159.79 / (1.0 / t_out + 100.0) } else { 0.0 };
        let raw = (pulse_out + tnd_out) * 28000.0;
        self.sample_accum += raw;
        self.sample_count += 1;
        self.cycle_accum += 1;
        // Native decimation: 1_789_773 Hz / 32 = 55_930.4 Hz, then resampled by AudioMixer!
        if self.cycle_accum >= 32 {
            self.cycle_accum = 0;
            let avg = self.sample_accum / (self.sample_count.max(1) as f32);
            self.sample_accum = 0.0;
            self.sample_count = 0;
            // DC-blocking high-pass filter (~40 Hz at 55.9 kHz).
            let hp = avg - self.hp_prev_in + 0.995 * self.hp_prev_out;
            self.hp_prev_in = avg;
            self.hp_prev_out = hp;
            out.push(hp.clamp(-32768.0, 32767.0) as i16);
        }
    }

    fn run_cycles(&mut self, cycles: u64, out: &mut Vec<i16>) {
        if self.in_reset {
            for _ in 0..cycles {
                self.step_apu_cycle(out);
            }
            return;
        }
        let target = self.cpu.cycles() + cycles;
        let mut cpu = std::mem::replace(&mut self.cpu, Cpu6502::new(Cpu6502Variant::Ricoh2A03));
        let mut bus = Rp2a03Bus { unit: self, out };
        while cpu.cycles() < target {
            cpu.step(&mut bus);
        }
        self.cpu = cpu;
    }
}

struct Rp2a03Bus<'a> {
    unit: &'a mut Rp2a03Unit,
    out: &'a mut Vec<i16>,
}

impl Cpu6502Bus for Rp2a03Bus<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.unit.step_apu_cycle(self.out);
        if address >= 0x8000 {
            self.unit.rom[usize::from(address & 0x1FFF)]
        } else if address == 0x4015 {
            self.unit.read_status()
        } else if address == 0x4016 {
            self.unit.latch_a
        } else if address == 0x4017 {
            self.unit.latch_b
        } else {
            self.unit.ram[usize::from(address & 0x07FF)]
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.unit.step_apu_cycle(self.out);
        if (0x4000..=0x4017).contains(&address) {
            self.unit.write_apu(address, value);
            // dkong3 hardware write conflict tap (`init_dkong3` in MAME dkong.cpp):
            // writes to $4000-$4017 also write through to mirrored RAM.
            self.unit.ram[usize::from(address & 0x07FF)] = value;
        } else if address < 0x8000 {
            self.unit.ram[usize::from(address & 0x07FF)] = value;
        }
    }

    fn nmi(&mut self) -> bool {
        self.unit.nmi_line
    }

    fn irq(&mut self) -> bool {
        self.unit.frame_irq || self.unit.dmc.irq_flag
    }
}

impl Stateful for Rp2a03Unit {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.pulse1.state(io);
        self.pulse2.state(io);
        self.triangle.state(io);
        self.noise.state(io);
        self.dmc.state(io);
        self.frame_mode5.state(io);
        self.frame_irq_inhibit.state(io);
        self.frame_irq.state(io);
        self.frame_cycles.state(io);
        self.apu_odd.state(io);
        self.nmi_line.state(io);
        self.in_reset.state(io);
        self.latch_a.state(io);
        self.latch_b.state(io);
        self.hp_prev_in.state(io);
        self.hp_prev_out.state(io);
        self.sample_accum.state(io);
        self.sample_count.state(io);
        self.cycle_accum.state(io);
    }
}

// ============================================================================
// Discrete Sound Circuits for DKJr & Mario Bros. (from audited MAME dkong_a.cpp / nl_mario.cpp)
// ============================================================================

/// Discrete sound engine for Donkey Kong Jr. (`dkong_a.cpp` `dkongjr_discrete`) and
/// Mario Bros. (`nl_mario.cpp` walk/skid circuits), plus DAC RC decay and low-pass filtering.
#[derive(Clone, Debug, Default)]
struct NintendoDiscreteSfx {
    dac_byte: u8,
    dac_discharge_en: bool,
    dac_env: f64,
    dac_lp: f64,
    dac_hp: f64,
    // DKJr discrete inputs (active-high logic state)
    sound0: bool, // walk
    sound1: bool, // jump
    sound2: bool, // land / roar
    sound7: bool, // climb / vine pitch switch
    sound9: bool, // fall / spring
    // Monostable / RC states
    walk_env: f64,
    walk_phase: f64,
    jump_env: f64,
    jump_freq: f64,
    jump_phase: f64,
    land_env: f64,
    land_phase: f64,
    fall_env: f64,
    fall_phase: f64,
    skid_env: f64,
    skid_phase: f64,
    lfsr: u32,
}

impl NintendoDiscreteSfx {
    fn new() -> Self {
        Self { dac_byte: 0x00, dac_env: 1.0, lfsr: 0x1_5555, ..Self::default() }
    }

    fn set_dkjr_line(&mut self, bit: u8, high: bool) {
        match bit {
            0 => {
                if high && !self.sound0 {
                    self.walk_env = 1.0;
                }
                self.sound0 = high;
            }
            1 => {
                if high && !self.sound1 {
                    self.jump_env = 1.0;
                    self.jump_freq = 180.0;
                }
                self.sound1 = high;
            }
            2 => {
                if high && !self.sound2 {
                    self.land_env = 1.0;
                }
                self.sound2 = high;
            }
            7 => {
                self.sound7 = high;
            }
            9 => {
                if high && !self.sound9 {
                    self.fall_env = 1.0;
                }
                self.sound9 = high;
            }
            _ => {}
        }
    }

    fn trigger_mario_walk(&mut self, luigi: bool) {
        self.walk_env = 1.0;
        self.sound7 = luigi;
    }

    fn set_mario_skid(&mut self, active: bool) {
        if active {
            self.skid_env = 1.0;
        }
        self.sound9 = active;
    }

    fn step_sample(&mut self) -> i16 {
        // 17-bit LFSR noise (4 kHz clock approximation at 44.1 kHz)
        let bit = ((self.lfsr >> 16) ^ (self.lfsr >> 13)) & 1;
        self.lfsr = ((self.lfsr << 1) | bit) & 0x1FFFF;
        let noise = if (self.lfsr & 1) != 0 { 1.0 } else { -1.0 };

        // DAC with RC decay (P2.7 discharge control on TKG-04 / DKJr), 1-pole LPF,
        // and AC-coupling DC-blocking HPF so silent idle DAC produces zero DC offset.
        if self.dac_discharge_en {
            self.dac_env *= (-AUDIO_DT / 0.045).exp();
        } else {
            self.dac_env += (1.0 - self.dac_env) * (1.0 - (-AUDIO_DT / 0.002).exp());
        }
        let dac_in = (f64::from(self.dac_byte) / 255.0) * self.dac_env;
        self.dac_lp += (dac_in - self.dac_lp) * (1.0 - (-AUDIO_DT / 0.00018).exp());
        let dac_ac = self.dac_lp - self.dac_hp;
        self.dac_hp += dac_ac * (1.0 - (-AUDIO_DT / 0.015).exp());

        let mut sfx = 0.0f64;

        // Walk / Climb (CD4049 oscillator gated by LS123 monostable ~45ms)
        if self.walk_env > 0.002 {
            let freq = if self.sound7 { 310.0 } else { 220.0 } + 160.0 * self.walk_env;
            self.walk_phase = (self.walk_phase + freq * AUDIO_DT) % 1.0;
            let sq = if self.walk_phase < 0.5 { 1.0 } else { -1.0 };
            sfx += sq * self.walk_env * 0.22;
            self.walk_env *= (-AUDIO_DT / 0.045).exp();
        }

        // Jump (rising VCO sweep)
        if self.jump_env > 0.002 {
            self.jump_freq = (self.jump_freq + 900.0 * AUDIO_DT).min(880.0);
            self.jump_phase = (self.jump_phase + self.jump_freq * AUDIO_DT) % 1.0;
            let sq = if self.jump_phase < 0.5 { 1.0 } else { -1.0 };
            sfx += sq * self.jump_env * 0.22;
            self.jump_env *= (-AUDIO_DT / 0.14).exp();
        }

        // Land / Roar (low filtered noise burst)
        if self.land_env > 0.002 {
            self.land_phase = (self.land_phase + 115.0 * AUDIO_DT) % 1.0;
            let osc = if self.land_phase < 0.5 { 1.0 } else { -1.0 };
            sfx += (0.5 * noise + 0.5 * osc) * self.land_env * 0.24;
            self.land_env *= (-AUDIO_DT / 0.12).exp();
        }

        // Fall / Spring / Skid
        if self.fall_env > 0.002 {
            let freq = 260.0 + 340.0 * self.fall_env;
            self.fall_phase = (self.fall_phase + freq * AUDIO_DT) % 1.0;
            let sq = if self.fall_phase < 0.5 { 1.0 } else { -1.0 };
            sfx += sq * self.fall_env * 0.22;
            self.fall_env *= (-AUDIO_DT / 0.22).exp();
        }
        if self.skid_env > 0.002 {
            self.skid_phase = (self.skid_phase + 1650.0 * AUDIO_DT) % 1.0;
            let sq = if self.skid_phase < 0.5 { 1.0 } else { -1.0 };
            sfx += (0.65 * sq + 0.35 * noise) * self.skid_env * 0.20;
            if !self.sound9 {
                self.skid_env *= (-AUDIO_DT / 0.04).exp();
            }
        }

        let mixed = (dac_ac * 1.44 + sfx) * 26000.0;
        mixed.clamp(-32768.0, 32767.0) as i16
    }
}

impl Stateful for NintendoDiscreteSfx {
    fn state(&mut self, io: &mut StateIo) {
        self.dac_byte.state(io);
        self.dac_discharge_en.state(io);
        self.dac_env.state(io);
        self.dac_lp.state(io);
        self.sound0.state(io);
        self.sound1.state(io);
        self.sound2.state(io);
        self.sound7.state(io);
        self.sound9.state(io);
        self.walk_env.state(io);
        self.walk_phase.state(io);
        self.jump_env.state(io);
        self.jump_freq.state(io);
        self.jump_phase.state(io);
        self.land_env.state(io);
        self.land_phase.state(io);
        self.fall_env.state(io);
        self.fall_phase.state(io);
        self.skid_env.state(io);
        self.skid_phase.state(io);
        self.lfsr.state(io);
    }
}

// ============================================================================
// Driver 1: Extended Donkey Kong Family (DKJr, DK3, RadarScp, PestPlce, Conversions)
// ============================================================================

struct DkongExtBoard {
    desc: &'static RomSetDesc,
    variant: NintendoVariant,
    z80: Z80Cpu,
    s2650: S2650Cpu,
    /// The 2650 conversion's own state, on the boards that have one.
    s2650_conv: Option<S2650Conv>,
    /// Epos's decoding of the program ROM, on Drakton and Street Heat.
    epos: Option<Epos>,
    mcu: Mcs48Cpu,
    rp2a03a: Rp2a03Unit,
    rp2a03b: Rp2a03Unit,
    dma8257: Dma8257,
    /// Cycles the 8257 still holds the Z80 off the bus for.
    dma_hold: u64,
    z80dma: Z80Dma,
    discrete: NintendoDiscreteSfx,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    color_codes: Vec<u8>,
    palette: Palette,
    ram: Vec<u8>,
    sprite_ram: Vec<u8>,
    video_ram: Vec<u8>,
    gfx_bank: u8,
    palette_bank: u8,
    sprite_bank: u8,
    flip_screen: bool,
    nmi_mask: bool,
    nmi_pending: bool,
    // DKJr / RadarScp sound latches
    ls174_3d: u8,
    ls259_4h: u8,
    dev_6h: u8,
    ls259_5h: u8,
    mcu_irq: bool,
    mcu_p2_out: u8,
    // RadarScp grid
    grid_on: bool,
    grid_col: u8,
    // Current inputs
    in0: u8,
    in1: u8,
    in2: u8,
    dsw0: u8,
    dsw1: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_a: Vec<i16>,
    audio_b: Vec<i16>,
    discrete_buf: Vec<i16>,
}

impl DkongExtBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let mut main_rom = load_unpacked_region(rom_set, "maincpu", 0x10000);
        if rom_set.desc.shortname == "herodk" {
            // Data lines D3 and D4 swapped outside 0x1000-0x1FFF (`dkong.cpp` init_herodk).
            for (a, v) in main_rom.iter_mut().enumerate().take(0x8000) {
                if a & 0x1000 == 0 {
                    *v = (*v & 0xE7) | ((*v & 0x10) >> 1) | ((*v & 0x08) << 1);
                }
            }
        }
        let epos = Epos::for_set(rom_set.desc.shortname, &main_rom);
        let s2650_conv =
            S2650Conv::for_set(rom_set.desc.shortname, rom_set.region("user1").unwrap_or(&[]));
        let sound_rom = load_unpacked_region(rom_set, "soundcpu", 0x1800);
        let gfx1 = load_unpacked_region(rom_set, "gfx1", 0x1000);
        let gfx2 = load_unpacked_region(rom_set, "gfx2", 0x2000);
        let proms = rom_set.region("proms").unwrap_or(&[]);

        let (palette, color_codes) = match variant {
            NintendoVariant::Dkong3 | NintendoVariant::Dkong3Bootleg => {
                let pal = decode_dkong3_palette(proms);
                let cc =
                    if proms.len() >= 0x500 { proms[0x400..0x500].to_vec() } else { vec![0; 256] };
                (pal, cc)
            }
            NintendoVariant::DkongJrInvPal => {
                let pal = decode_dkong_palette(proms, true);
                let cc =
                    if proms.len() >= 0x300 { proms[0x200..0x300].to_vec() } else { vec![0; 256] };
                (pal, cc)
            }
            _ => {
                let pal = decode_dkong_palette(proms, false);
                let cc =
                    if proms.len() >= 0x300 { proms[0x200..0x300].to_vec() } else { vec![0; 256] };
                (pal, cc)
            }
        };

        let rp2a03a = Rp2a03Unit::new(rom_set.region("rp2a03a").unwrap_or(&[]));
        let rp2a03b = Rp2a03Unit::new(rom_set.region("rp2a03b").unwrap_or(&[]));

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            z80: crate::z80::power_on(),
            s2650: S2650Cpu::new(),
            s2650_conv,
            epos,
            mcu: Mcs48Cpu::new(Mcs48Model::I8048),
            rp2a03a,
            rp2a03b,
            dma8257: Dma8257::default(),
            dma_hold: 0,
            z80dma: Z80Dma::default(),
            discrete: NintendoDiscreteSfx::new(),
            main_rom,
            sound_rom,
            gfx1,
            gfx2,
            color_codes,
            palette,
            ram: vec![0u8; 0x1000],
            sprite_ram: vec![0u8; 0x400],
            video_ram: vec![0u8; 0x400],
            gfx_bank: 0,
            palette_bank: 0,
            sprite_bank: 0,
            flip_screen: false,
            nmi_mask: false,
            nmi_pending: false,
            ls174_3d: 0,
            ls259_4h: 0,
            dev_6h: 0,
            ls259_5h: 0,
            mcu_irq: false,
            mcu_p2_out: 0xFF,
            grid_on: false,
            grid_col: 0,
            in0: 0,
            in1: 0,
            in2: 0,
            dsw0: if rom_set.desc.shortname == "drakton" { 0x1D } else { 0x80 },
            dsw1: 0x00,
            config: *config,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_a: Vec::with_capacity(1024),
            audio_b: Vec::with_capacity(1024),
            discrete_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        if self.variant == NintendoVariant::Dkong3 {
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
            if p1.has(ArcadePad::START) {
                in0 |= 0x20;
            }
            if p2.has(ArcadePad::START) {
                in0 |= 0x40;
            }
            if input.service_active || p1.has(ArcadePad::SERVICE) {
                in0 |= 0x80;
            }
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
            if p1.has(ArcadePad::COIN) {
                in1 |= 0x20;
            }
            if p2.has(ArcadePad::COIN) {
                in1 |= 0x40;
            }
            self.in0 = in0;
            self.in1 = in1;
        } else {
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
            let mut in2 = 0u8;
            if input.service_active || p1.has(ArcadePad::SERVICE) {
                in2 |= 0x01;
            }
            if p1.has(ArcadePad::START) {
                in2 |= 0x04;
            }
            if p2.has(ArcadePad::START) {
                in2 |= 0x08;
            }
            if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
                in2 |= 0x80;
            }
            if matches!(self.variant, NintendoVariant::DkongJr | NintendoVariant::DkongJrInvPal) {
                in2 |= 0x40; // MCU line not connected on dkongjr (active low -> 1)
            }
            self.in0 = in0;
            self.in1 = in1;
            self.in2 = in2;
        }
    }

    fn read_mem(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF if self.epos.is_some() => {
                self.epos.as_ref().map_or(0xFF, |e| e.read(addr))
            }
            0x0000..=0x5FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x6000..=0x6FFF => self.ram[usize::from(addr - 0x6000)],
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)],
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)],
            0x7800..=0x780F => self.dma8257.read((addr & 0x0F) as u8),
            0x7C00 => self.in0,
            0x7C80 => self.in1,
            0x7D00 => {
                if self.variant == NintendoVariant::Dkong3 {
                    self.dsw0
                } else if matches!(
                    self.variant,
                    NintendoVariant::RadarScp
                        | NintendoVariant::DkongBase
                        | NintendoVariant::DkongConv
                        | NintendoVariant::S2650Conv
                ) {
                    let mcu_status = if (self.mcu_p2_out & 0x10) == 0 { 0x40 } else { 0x00 };
                    (self.in2 & !0x40) | mcu_status
                } else {
                    self.in2
                }
            }
            0x7D80 => {
                if self.variant == NintendoVariant::Dkong3 {
                    self.dsw1
                } else {
                    self.dsw0
                }
            }
            0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_mem(&mut self, addr: u16, val: u8) {
        match addr {
            0x6000..=0x6FFF => self.ram[usize::from(addr - 0x6000)] = val,
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)] = val,
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)] = val,
            0x7800..=0x780F => self.dma8257.write((addr & 0x0F) as u8, val),
            0x7C00..=0x7C7F => {
                if self.variant == NintendoVariant::Dkong3 {
                    self.rp2a03a.latch_a = val;
                } else if matches!(
                    self.variant,
                    NintendoVariant::DkongJr
                        | NintendoVariant::DkongJrInvPal
                        | NintendoVariant::PestPlce
                        | NintendoVariant::Dkong3Bootleg
                ) {
                    // `dkong_a.cpp`: `ls174.3d` has maskout 0xE0 -> bits 0..4 active.
                    self.ls174_3d = val & 0x1F;
                } else {
                    self.ls174_3d = (val & 0x0F) ^ 0x0F;
                }
            }
            0x7C80..=0x7C87 => {
                if self.variant == NintendoVariant::Dkong3 && addr == 0x7C80 {
                    self.rp2a03a.latch_b = val;
                } else {
                    let bit = (addr & 7) as u8;
                    if (val & 1) != 0 {
                        self.ls259_4h |= 1 << bit;
                    } else {
                        self.ls259_4h &= !(1 << bit);
                    }
                    if addr == 0x7C80 {
                        self.gfx_bank = val & 1;
                    }
                }
            }
            0x7D00..=0x7D07 => {
                if self.variant == NintendoVariant::Dkong3 && addr == 0x7D00 {
                    self.rp2a03b.latch_a = val;
                } else {
                    let bit = (addr & 7) as u8;
                    let high = (val & 1) != 0;
                    if high {
                        self.dev_6h |= 1 << bit;
                    } else {
                        self.dev_6h &= !(1 << bit);
                    }
                    self.discrete.set_dkjr_line(bit, high);
                }
            }
            0x7D80..=0x7D87 => {
                if self.variant == NintendoVariant::Dkong3 {
                    if addr == 0x7D80 {
                        let hold_reset = (val & 1) == 0;
                        if self.rp2a03a.in_reset && !hold_reset {
                            self.rp2a03a.reset();
                            self.rp2a03b.reset();
                        }
                        self.rp2a03a.in_reset = hold_reset;
                        self.rp2a03b.in_reset = hold_reset;
                    }
                } else {
                    let bit = (addr & 7) as u8;
                    let high = (val & 1) != 0;
                    if high {
                        self.ls259_5h |= 1 << bit;
                    } else {
                        self.ls259_5h &= !(1 << bit);
                    }
                    match bit {
                        0 => {
                            let next = val != 0;
                            // Step the I8035 before de-asserting INT so short same-scanline
                            // IRQ pulses (used by Drakton / Hunchback) are not missed.
                            if self.mcu_irq && !next {
                                let target = self.mcu.cycles() + 2;
                                let mut mcu = std::mem::replace(
                                    &mut self.mcu,
                                    Mcs48Cpu::new(Mcs48Model::I8048),
                                );
                                let mut bus = DkongExtMcuBus { board: self };
                                mcu.run(&mut bus, target);
                                self.mcu = mcu;
                            }
                            self.mcu_irq = next;
                        }
                        1 => self.discrete.set_dkjr_line(9, high),
                        2 => self.flip_screen = high,
                        3 => self.sprite_bank = u8::from(high),
                        4 => self.nmi_mask = high,
                        5 => {
                            if high && !self.dma8257.drq {
                                self.do_dma8257();
                            }
                            self.dma8257.drq = high;
                        }
                        6 => {
                            if high {
                                self.palette_bank |= 1;
                            } else {
                                self.palette_bank &= !1;
                            }
                        }
                        7 => {
                            if high {
                                self.palette_bank |= 2;
                            } else {
                                self.palette_bank &= !2;
                            }
                        }
                        _ => {}
                    }
                }
            }
            0x7E80..=0x7E87 if self.variant == NintendoVariant::Dkong3 => {
                let high = (val & 1) != 0;
                match addr & 7 {
                    1 => self.gfx_bank = u8::from(!high),
                    2 => self.flip_screen = high,
                    3 => self.sprite_bank = u8::from(high),
                    4 => self.nmi_mask = high,
                    5 => {
                        if high && !self.z80dma.rdy {
                            self.do_z80dma();
                        }
                        self.z80dma.rdy = high;
                    }
                    6 => {
                        if high {
                            self.palette_bank |= 1;
                        } else {
                            self.palette_bank &= !1;
                        }
                    }
                    7 => {
                        if high {
                            self.palette_bank |= 2;
                        } else {
                            self.palette_bank &= !2;
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn do_dma8257(&mut self) {
        if let Some((mut src, mut dst, len)) = self.dma8257.collect_transfer() {
            if self.s2650_conv.is_some() {
                // The 8257 reaches the 2650's space through the conversion's PROM
                // (`hb_dma_read_byte`, `hb_dma_write_byte`).
                for _ in 0..len {
                    let c = self.s2650_conv.as_ref().expect("a 2650 board");
                    if let (Some(s), Some(d)) = (c.dma_address(src), c.dma_address(dst)) {
                        let b = self.s2650_read(s);
                        self.s2650_write(d, b);
                    }
                    src = src.wrapping_add(1);
                    dst = dst.wrapping_add(1);
                }
                return;
            }
            for _ in 0..len {
                let b = self.read_mem(src);
                self.write_mem(dst, b);
                src = src.wrapping_add(1);
                dst = dst.wrapping_add(1);
            }
            // Two transfers a byte (channel 0 reads, channel 1 writes), four 1H clocks each,
            // with the Z80 held off the bus (as `classic::dkong`).
            self.dma_hold = len as u64 * 2 * 4;
        }
    }

    fn do_z80dma(&mut self) {
        if let Some((mut a, mut b, step_a, step_b, a_to_b, len)) = self.z80dma.transfer_params() {
            for _ in 0..len {
                if a_to_b {
                    let byte = self.read_mem(a);
                    self.write_mem(b, byte);
                } else {
                    let byte = self.read_mem(b);
                    self.write_mem(a, byte);
                }
                a = a.wrapping_add(step_a as u16);
                b = b.wrapping_add(step_b as u16);
            }
        }
    }

    fn render_frame(&mut self) {
        let flip = self.flip_screen;
        let pal_bank = usize::from(self.palette_bank & 0x03) * 16;
        let spr_base = usize::from(self.sprite_bank & 1) << 9;
        let num_tiles = (self.gfx1.len() / 16).max(1);
        let plane_off_tile = self.gfx1.len() / 2;
        let quarter = self.gfx2.len() / 4;
        let num_sprites = (quarter / 16).max(1);
        let has_256_sprites = self.gfx2.len() >= 0x4000;
        let rgba = self.fb.rgba_mut();

        // Hardware scanline renderer matching Nintendo TKG-04 / DKJr / DK3 / Radar Scope
        // (`dkong_v.cpp`), honoring `flip_screen` on both tilemap and 16-per-line sprites.
        for vis_y in 0..224usize {
            let scanline = vis_y + 16;
            let row_out = vis_y * 256 * 4;

            // 1. Background 32x32 2bpp tilemap row.
            let tile_y_src = if flip { 255 - scanline } else { scanline };
            let ty = tile_y_src >> 3;
            let py = tile_y_src & 7;
            for tx in 0..32usize {
                let col_src = if flip { 31 - tx } else { tx };
                let tile_idx = ty * 32 + col_src;
                let code = (usize::from(self.video_ram[tile_idx])
                    + 256 * usize::from(self.gfx_bank))
                    % num_tiles;
                let cc_idx = (col_src + 32 * (ty / 4)) & 0xFF;
                let color = usize::from(self.color_codes[cc_idx] & 0x0F) + pal_bank;
                let base = code * 8 + py;
                let b0 = self.gfx1.get(base).copied().unwrap_or(0);
                let b1 = self.gfx1.get(plane_off_tile + base).copied().unwrap_or(0);
                let base_x = tx * 8;
                for px in 0..8usize {
                    let sx = if flip { 7 - px } else { px };
                    let shift = 7 - sx;
                    let pen = usize::from(((b0 >> shift) & 1) | (((b1 >> shift) & 1) << 1));
                    let c = self.palette.get((color * 4 + pen) & 0xFF);
                    let off = row_out + (base_x + px) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }

            // 2. 16x16 2bpp sprites on this scanline (up to 16 active sprites, wrapping X).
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
                let spr_y = usize::from(self.sprite_ram[offs]);
                let sum_y = spr_y.wrapping_add(add_y).wrapping_add(1).wrapping_add(scanline_vf);
                if (sum_y & 0xF0) != 0xF0 {
                    continue;
                }

                let attr1 = self.sprite_ram[offs + 1];
                let attr2 = self.sprite_ram[offs + 2];
                let raw_x = usize::from(self.sprite_ram[offs + 3]);

                // `dkong_v.cpp`: standard `screen_update_dkong` uses `(attr2 & 0x40) << 1`
                // (DK3 256 sprites); `spclforc` uses `(attr2 & 0x10) << 3`.
                let bank_bit = if has_256_sprites {
                    if matches!(self.desc.shortname, "spclforc" | "spcfrcii") {
                        usize::from(attr2 & 0x10) << 3
                    } else {
                        usize::from(attr2 & 0x40) << 1
                    }
                } else {
                    0
                };
                let code = (usize::from(attr1 & 0x7F) | bank_bit) % num_sprites;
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
                let p0_l = self.gfx2.get(code * 16 + spr_row).copied().unwrap_or(0);
                let p0_r = self.gfx2.get(quarter + code * 16 + spr_row).copied().unwrap_or(0);
                let p1_l = self.gfx2.get(2 * quarter + code * 16 + spr_row).copied().unwrap_or(0);
                let p1_r = self.gfx2.get(3 * quarter + code * 16 + spr_row).copied().unwrap_or(0);

                for px in 0..16i32 {
                    let col = if flipx { 15 - px } else { px } as usize;
                    let (b0, b1, bit) =
                        if col < 8 { (p0_l, p1_l, 7 - col) } else { (p0_r, p1_r, 15 - col) };
                    let pen = usize::from(((b0 >> bit) & 1) | (((b1 >> bit) & 1) << 1));
                    if pen == 0 {
                        continue;
                    }
                    let dst_x = (x + px).rem_euclid(256) as usize;
                    let c = self.palette.get((color * 4 + pen) & 0xFF);
                    let off = row_out + dst_x * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
                count += 1;
            }
        }
    }
}

struct DkongExtZ80Bus<'a> {
    board: &'a mut DkongExtBoard,
}

impl Z80Bus for DkongExtZ80Bus<'_> {
    fn bus_request(&mut self, _at: u64) -> u64 {
        std::mem::take(&mut self.board.dma_hold)
    }
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.read_mem(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.write_mem(address, value);
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if let Some(e) = &mut self.board.epos {
            return e.io_read(port as u8);
        }
        if self.board.variant == NintendoVariant::Dkong3 && (port & 0xFF) == 0 {
            self.board.z80dma.read()
        } else {
            0xFF
        }
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if self.board.variant == NintendoVariant::Dkong3 && (port & 0xFF) == 0 {
            self.board.z80dma.write(value);
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        false
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.nmi_pending;
        self.board.nmi_pending = false;
        p
    }
}

struct DkongExtMcuBus<'a> {
    board: &'a mut DkongExtBoard,
}

impl DkongExtMcuBus<'_> {
    fn read_tune_or_latch(&self, address: u8) -> u8 {
        if matches!(
            self.board.variant,
            NintendoVariant::RadarScp
                | NintendoVariant::DkongBase
                | NintendoVariant::DkongConv
                | NintendoVariant::S2650Conv
        ) {
            let page = self.board.mcu_p2_out & 0x47;
            if (page & 0x40) != 0 {
                self.board.ls174_3d
            } else {
                let idx = 0x1000 + usize::from(page & 7) * 256 + usize::from(address);
                self.board.sound_rom.get(idx).copied().unwrap_or(0xFF)
            }
        } else {
            self.board.ls174_3d
        }
    }
}

impl Mcs48Bus for DkongExtMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        let len = self.board.sound_rom.len().min(0x1000);
        if len == 0 {
            return 0;
        }
        self.board.sound_rom[usize::from(address) % len]
    }
    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        self.read_tune_or_latch(address)
    }
    fn bus_input(&mut self, _at: u64) -> u8 {
        self.read_tune_or_latch(0)
    }
    fn write_external(&mut self, _address: u8, value: u8, _at: u64) {
        self.board.discrete.dac_byte = value;
    }
    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 2 {
            if matches!(
                self.board.variant,
                NintendoVariant::RadarScp
                    | NintendoVariant::DkongBase
                    | NintendoVariant::DkongConv
                    | NintendoVariant::S2650Conv
            ) {
                let b5 = u8::from((self.board.dev_6h & 0x08) == 0) << 5;
                (self.board.mcu_p2_out & !0x20) | b5
            } else {
                // DKJr virtual P2 latch (inverted bits 4..6 from ls259_4h[1], dev_6h[3], dev_6h[6]).
                let b6 = u8::from((self.board.ls259_4h & 0x02) == 0) << 6;
                let b5 = u8::from((self.board.dev_6h & 0x08) == 0) << 5;
                let b4 = u8::from((self.board.dev_6h & 0x40) == 0) << 4;
                (latch & 0x8F) | b6 | b5 | b4
            }
        } else {
            latch
        }
    }
    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            self.board.discrete.dac_byte = value;
        } else if port == 2 {
            self.board.mcu_p2_out = value;
            self.board.discrete.dac_discharge_en = (value & 0x80) == 0;
        }
    }
    fn t0(&mut self, _at: u64) -> bool {
        // `dkong_a.cpp`: both `dkong2b_audio` and `dkongjr_audio` wire `m_dev_6h::bit5_q_r` (inverted).
        (self.board.dev_6h & 0x20) == 0
    }
    fn t1(&mut self, _at: u64) -> bool {
        // `dkong_a.cpp`: both `dkong2b_audio` and `dkongjr_audio` wire `m_dev_6h::bit4_q_r` (inverted).
        (self.board.dev_6h & 0x10) == 0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.board.mcu_irq
    }
}

impl ArcadeDriver for DkongExtBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        match self.variant {
            NintendoVariant::Dkong3 => {
                "Nintendo Donkey Kong 3 (Z80 4 MHz + Dual RP2A03 APU + Z80-DMA)".to_owned()
            }
            NintendoVariant::RadarScp => {
                "Nintendo Radar Scope (Z80 3.072 MHz + I8035 + Discrete SFX)".to_owned()
            }
            NintendoVariant::S2650Conv => "Signetics 2650 Donkey Kong Conversion Board".to_owned(),
            _ => "Nintendo Donkey Kong Jr. (Z80 3.072 MHz + I8035 + Discrete SFX)".to_owned(),
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let is_dk3 = self.variant == NintendoVariant::Dkong3;
        let main_per_line = (if is_dk3 { 250u64 } else { 192u64 } * speed_pct) / 100;
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);

        self.audio_a.clear();
        self.audio_b.clear();
        self.discrete_buf.clear();

        // 384 x 264 pixels at 6.144 MHz a frame; it starts as VBLANK starts, with the Z80's NMI
        // or the 2650's interrupt (`dkong.cpp` vblank_irq, s2650_interrupt).
        let s2650_per_line = (dkong_s2650::LINE * speed_pct) / 100;
        let (fstart, fend) = if self.s2650_conv.is_some() {
            crate::frame::bounds(self.s2650.cycles(), s2650_per_line * 264)
        } else {
            crate::frame::bounds(self.z80.cycles(), main_per_line * 264)
        };
        if let Some(c) = &mut self.s2650_conv {
            c.vblank_end = crate::frame::at(fstart, dkong_s2650::VBLANK_LINES * s2650_per_line);
            if fstart >= 0 {
                c.irq = true;
            }
        } else if fstart >= 0 && self.nmi_mask {
            self.nmi_pending = true;
        }
        for line in 0..264usize {
            if is_dk3 && line < 2 {
                self.rp2a03a.nmi_line = line == 0;
                self.rp2a03b.nmi_line = line == 0;
            }
            let per_line = if self.s2650_conv.is_some() { s2650_per_line } else { main_per_line };
            let target = if line == 263 {
                fend
            } else {
                crate::frame::at(fstart, (line as u64 + 1) * per_line)
            };
            if self.s2650_conv.is_some() {
                let mut cpu = self.s2650;
                let mut bus = DkongExtS2650Bus { board: self };
                cpu.run(&mut bus, target);
                self.s2650 = cpu;
            } else {
                let mut cpu = self.z80;
                let mut bus = DkongExtZ80Bus { board: self };
                crate::trace::run_z80(&mut cpu, &mut bus, target);
                self.z80 = cpu;
            }

            if is_dk3 {
                // 1_789_773 Hz / (60.6061 * 264) = 111.86 cycles/scanline.
                self.rp2a03a.run_cycles(112, &mut self.audio_a);
                self.rp2a03b.run_cycles(112, &mut self.audio_b);
            } else {
                let target = self.mcu.cycles() + 25;
                let mut mcu = std::mem::replace(&mut self.mcu, Mcs48Cpu::new(Mcs48Model::I8048));
                let mut bus = DkongExtMcuBus { board: self };
                mcu.run(&mut bus, target);
                self.mcu = mcu;

                if render_audio {
                    let s_start = (line * out_samples) / 264;
                    let s_end = ((line + 1) * out_samples) / 264;
                    for _ in s_start..s_end {
                        self.discrete_buf.push(self.discrete.step_sample());
                    }
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            if is_dk3 {
                self.mixer.mix_resampled_mono(&self.audio_a, 200);
                self.mixer.mix_resampled_mono(&self.audio_b, 200);
            } else {
                self.mixer.mix_mono(&self.discrete_buf, 256);
            }
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.s2650 = S2650Cpu::new();
        self.mcu = Mcs48Cpu::new(Mcs48Model::I8048);
        self.rp2a03a.reset();
        self.rp2a03b.reset();
        self.dma8257 = Dma8257::default();
        self.dma_hold = 0;
        self.z80dma.reset();
        self.discrete = NintendoDiscreteSfx::new();
        self.ram.fill(0);
        self.sprite_ram.fill(0);
        self.video_ram.fill(0);
        self.gfx_bank = 0;
        self.palette_bank = 0;
        self.sprite_bank = 0;
        self.flip_screen = false;
        self.nmi_mask = false;
        self.nmi_pending = false;
        self.ls174_3d = 0;
        self.ls259_4h = 0;
        self.dev_6h = 0;
        self.ls259_5h = 0;
        self.mcu_irq = false;
        if let Some(c) = &mut self.s2650_conv {
            c.reset();
        }
        if let Some(e) = &mut self.epos {
            e.reset();
        }
        self.mcu_p2_out = 0xFF;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 224, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw0 = if self.variant == NintendoVariant::Dkong3 {
            0x00
        } else if self.desc.shortname == "drakton" {
            0x1D
        } else {
            0x80
        };
        self.dsw1 = 0x00;
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DKEX", 3, |io, ver| {
            self.z80.state(io);
            self.s2650.state(io);
            self.mcu.state(io);
            self.rp2a03a.state(io);
            self.rp2a03b.state(io);
            self.dma8257.state(io);
            self.z80dma.state(io);
            self.discrete.state(io);
            if ver >= 2 {
                self.discrete.dac_hp.state(io);
            }
            self.ram.state(io);
            self.sprite_ram.state(io);
            self.video_ram.state(io);
            self.gfx_bank.state(io);
            self.palette_bank.state(io);
            self.sprite_bank.state(io);
            self.flip_screen.state(io);
            self.nmi_mask.state(io);
            self.nmi_pending.state(io);
            self.ls174_3d.state(io);
            self.ls259_4h.state(io);
            self.dev_6h.state(io);
            self.ls259_5h.state(io);
            self.mcu_irq.state(io);
            self.mcu_p2_out.state(io);
            self.grid_on.state(io);
            self.grid_col.state(io);
            self.mixer.state(io);
            if ver >= 3
                && let Some(c) = &mut self.s2650_conv
            {
                c.state(io);
            }
            if ver >= 3 {
                self.dma_hold.state(io);
            }
            if ver >= 3
                && let Some(e) = &mut self.epos
            {
                e.state(io);
            }
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        // The work RAM MAME maps: 0x6000-0x6BFF, 0x6000-0x67FF on Donkey Kong 3 (`dkong.cpp`).
        let len = if self.s2650_conv.is_some() {
            dkong_s2650::RAM_LEN
        } else if self.variant == NintendoVariant::Dkong3 {
            0x800
        } else {
            0xC00
        };
        Some(&mut self.ram[..len])
    }
}

// ============================================================================
// Driver 2: Mario Bros. / Masao (`nintendo/mario.cpp`)
// ============================================================================

struct MarioBoard {
    desc: &'static RomSetDesc,
    is_masao: bool,
    z80: Z80Cpu,
    mcu: Mcs48Cpu,
    masao_z80: Z80Cpu,
    ay: Ym2149,
    z80dma: Z80Dma,
    discrete: NintendoDiscreteSfx,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    masao_ram: Vec<u8>,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    palette: Palette,
    ram: Vec<u8>,
    sprite_ram: Vec<u8>,
    video_ram: Vec<u8>,
    gfx_bank: u8,
    palette_bank: u8,
    flip_screen: bool,
    scroll_y: u8,
    nmi_mask: bool,
    nmi_pending: bool,
    // Mario sound latches 0..3 + MCU INT/EA
    soundlatch: [u8; 4],
    mcu_irq: bool,
    mcu_ea: bool,
    // Masao sound IRQ
    masao_irq_line: bool,
    masao_irq_pending: bool,
    ay_addr: u8,
    in0: u8,
    in1: u8,
    dsw: u8,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

impl MarioBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_masao = variant_for(rom_set.desc.shortname) == NintendoVariant::Masao;
        let main_rom = load_unpacked_region(rom_set, "maincpu", 0x10000);
        let sound_rom = if is_masao {
            load_unpacked_region(rom_set, "audiocpu", 0x1000)
        } else {
            load_unpacked_region(rom_set, "soundrom", 0x1000)
        };
        let gfx1 = load_unpacked_region(rom_set, "gfx1", 0x2000);
        let gfx2 = load_unpacked_region(rom_set, "gfx2", 0x6000);
        let palette = decode_mario_palette(rom_set.region("proms").unwrap_or(&[]));

        let mut board = Self {
            desc: rom_set.desc,
            is_masao,
            z80: crate::z80::power_on(),
            mcu: Mcs48Cpu::new(Mcs48Model::I8049),
            masao_z80: crate::z80::power_on(),
            ay: Ym2149::ay38910(),
            z80dma: Z80Dma::default(),
            discrete: NintendoDiscreteSfx::new(),
            main_rom,
            sound_rom,
            masao_ram: vec![0u8; 0x400],
            gfx1,
            gfx2,
            palette,
            ram: vec![0u8; 0x1000],
            sprite_ram: vec![0u8; 0x400],
            video_ram: vec![0u8; 0x400],
            gfx_bank: 0,
            palette_bank: 0,
            flip_screen: false,
            scroll_y: 0,
            nmi_mask: false,
            nmi_pending: false,
            soundlatch: [0, 0, 0xFF, 0],
            mcu_irq: false,
            mcu_ea: false,
            masao_irq_line: false,
            masao_irq_pending: false,
            ay_addr: 0,
            in0: 0,
            in1: 0,
            dsw: 0x00,
            config: *config,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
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
        if p1.has(ArcadePad::BTN1) {
            in0 |= 0x10;
        }
        if p1.has(ArcadePad::START) {
            in0 |= 0x20;
        }
        if p2.has(ArcadePad::START) {
            in0 |= 0x40;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            in0 |= 0x80;
        }
        let mut in1 = 0u8;
        if p2.has(ArcadePad::RIGHT) {
            in1 |= 0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 |= 0x02;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 |= 0x10;
        }
        if p1.has(ArcadePad::COIN) {
            in1 |= 0x40;
        }
        if p2.has(ArcadePad::COIN) {
            in1 |= 0x20;
        }
        self.in0 = in0;
        self.in1 = in1;
    }

    fn read_mem(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x5FFF | 0xF000..=0xFFFF => {
                self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x6FFF => self.ram[usize::from(addr - 0x6000)],
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)],
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)],
            0x7C00 => self.in0,
            0x7C80 => self.in1,
            0x7F80 => self.dsw,
            _ => 0xFF,
        }
    }

    fn write_mem(&mut self, addr: u16, val: u8) {
        match addr {
            0x6000..=0x6FFF => self.ram[usize::from(addr - 0x6000)] = val,
            0x7000..=0x73FF => self.sprite_ram[usize::from(addr - 0x7000)] = val,
            0x7400..=0x77FF => self.video_ram[usize::from(addr - 0x7400)] = val,
            0x7C00 if !self.is_masao => self.discrete.trigger_mario_walk(false),
            0x7C80 if !self.is_masao => self.discrete.trigger_mario_walk(true),
            0x7D00 => self.scroll_y = val,
            0x7E00 => self.soundlatch[0] = val,
            0x7E80..=0x7E87 => {
                let high = (val & 1) != 0;
                match addr & 7 {
                    0 => self.gfx_bank = u8::from(high),
                    2 => self.flip_screen = high,
                    3 => self.palette_bank = u8::from(high),
                    4 => self.nmi_mask = high,
                    5 => {
                        if high
                            && !self.z80dma.rdy
                            && let Some((mut a, mut b, step_a, step_b, a_to_b, len)) =
                                self.z80dma.transfer_params()
                        {
                            for _ in 0..len {
                                if a_to_b {
                                    let byte = self.read_mem(a);
                                    self.write_mem(b, byte);
                                } else {
                                    let byte = self.read_mem(b);
                                    self.write_mem(a, byte);
                                }
                                a = a.wrapping_add(step_a as u16);
                                b = b.wrapping_add(step_b as u16);
                            }
                        }
                        self.z80dma.rdy = high;
                    }
                    _ => {}
                }
            }
            0x7F00 if self.is_masao => {
                let high = (val & 1) != 0;
                if self.masao_irq_line && !high {
                    self.masao_irq_pending = true;
                }
                self.masao_irq_line = high;
            }
            0x7F00..=0x7F07 if !self.is_masao => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => self.mcu_irq = bit,
                    1 | 2 => {
                        let mask = 1u8 << ((addr & 7) - 1);
                        if bit {
                            self.soundlatch[3] |= mask;
                        } else {
                            self.soundlatch[3] &= !mask;
                        }
                    }
                    3..=6 => {
                        let mask = 1u8 << ((addr & 7) - 3);
                        if bit {
                            self.soundlatch[1] |= mask;
                        } else {
                            self.soundlatch[1] &= !mask;
                        }
                    }
                    7 => self.discrete.set_mario_skid(bit),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear(self.palette.get(0));
        let scrolly = usize::from(self.scroll_y.wrapping_add(17));
        let plane1_off = 0x1000;

        // 32x32 2bpp tilemap (`gfx1`: 512 tiles, 2 planes separated by 0x1000, color granularity 8).
        for sy in 0..224usize {
            let map_y = (sy + 16 + scrolly) & 0xFF;
            let ty = map_y >> 3;
            let py = map_y & 7;
            for tx in 0..32usize {
                let v = self.video_ram[ty * 32 + tx];
                let code = usize::from(v) + 256 * usize::from(self.gfx_bank & 1);
                let color = 8 + usize::from(v >> 5) + 16 * usize::from(self.palette_bank & 1);
                let b0 = self.gfx1.get(code * 8 + py).copied().unwrap_or(0);
                let b1 = self.gfx1.get(plane1_off + code * 8 + py).copied().unwrap_or(0);
                for px in 0..8usize {
                    let shift = 7 - px;
                    let pix = ((b0 >> shift) & 1) | (((b1 >> shift) & 1) << 1);
                    let pen = (color * 8 + usize::from(pix)) & 0xFF;
                    self.fb.put_pixel_prio(
                        (tx * 8 + px) as i32,
                        sy as i32,
                        self.palette.get(pen),
                        0,
                    );
                }
            }
        }

        // 16x16 3bpp sprites (`gfx2`: 256 sprites, 3 planes of 0x2000 bytes each; left/right halves 0x1000 apart).
        for offs in (0..self.sprite_ram.len()).step_by(4) {
            let raw_y = self.sprite_ram[offs];
            if raw_y == 0 {
                continue;
            }
            let attr = self.sprite_ram[offs + 1];
            let code = usize::from(self.sprite_ram[offs + 2]);
            let raw_x = self.sprite_ram[offs + 3];
            let y_adj = i32::from(raw_y.wrapping_add(0xF9).wrapping_add(1));
            let sy_base = 240 - y_adj + 1 - 16;
            let sx_base = i32::from(raw_x) - 8;
            let color = usize::from(attr & 0x0F) + 16 * usize::from(self.palette_bank & 1);
            let flipx = (attr & 0x80) != 0;
            let flipy = (attr & 0x40) != 0;

            for py in 0..16usize {
                let row = if flipy { 15 - py } else { py };
                let sy = sy_base + py as i32;
                if !(0..224).contains(&sy) {
                    continue;
                }
                let base_l = code * 16 + row;
                let base_r = 0x1000 + base_l;
                let p0_l = self.gfx2.get(base_l).copied().unwrap_or(0);
                let p1_l = self.gfx2.get(0x2000 + base_l).copied().unwrap_or(0);
                let p2_l = self.gfx2.get(0x4000 + base_l).copied().unwrap_or(0);
                let p0_r = self.gfx2.get(base_r).copied().unwrap_or(0);
                let p1_r = self.gfx2.get(0x2000 + base_r).copied().unwrap_or(0);
                let p2_r = self.gfx2.get(0x4000 + base_r).copied().unwrap_or(0);
                for px in 0..16usize {
                    let col = if flipx { 15 - px } else { px };
                    let (b0, b1, b2, bit) = if col < 8 {
                        (p0_l, p1_l, p2_l, 7 - col)
                    } else {
                        (p0_r, p1_r, p2_r, 15 - col)
                    };
                    let pix =
                        ((b0 >> bit) & 1) | (((b1 >> bit) & 1) << 1) | (((b2 >> bit) & 1) << 2);
                    if pix == 0 {
                        continue;
                    }
                    let sx = sx_base + px as i32;
                    if (0..256).contains(&sx) {
                        let pen = (color * 8 + usize::from(pix)) & 0xFF;
                        self.fb.put_pixel_prio(sx, sy, self.palette.get(pen), 1);
                    }
                }
            }
        }

        if self.flip_screen {
            let rgba = self.fb.rgba_mut();
            let pixels = rgba.len() / 4;
            for i in 0..(pixels / 2) {
                let a = i * 4;
                let b = (pixels - 1 - i) * 4;
                for c in 0..4 {
                    rgba.swap(a + c, b + c);
                }
            }
        }
    }
}

struct MarioZ80Bus<'a> {
    board: &'a mut MarioBoard,
}

impl Z80Bus for MarioZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.board.read_mem(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.board.write_mem(address, value);
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0 { self.board.z80dma.read() } else { 0xFF }
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 0 {
            self.board.z80dma.write(value);
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        false
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.nmi_pending;
        self.board.nmi_pending = false;
        p
    }
}

struct MarioMcuBus<'a> {
    board: &'a mut MarioBoard,
}

impl Mcs48Bus for MarioMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        // Bootstrap at 0x000..0x002 when EA=0 jumps to MB1 (`0x800`) in external `soundrom`.
        if !self.board.mcu_ea && address < 0x800 {
            match address {
                0 => 0xF5, // SEL MB1
                1 => 0x04, // JMP 0x000 (in MB1 -> 0x800)
                _ => 0x00,
            }
        } else {
            self.board.sound_rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0)
        }
    }
    fn read_external(&mut self, address: u8, _at: u64) -> u8 {
        let p2 = self.board.soundlatch[2];
        if (p2 & 0x80) != 0 {
            self.board.soundlatch[0]
        } else {
            let idx = (usize::from(p2 & 0x0F) << 8) | usize::from(address);
            self.board.sound_rom.get(idx).copied().unwrap_or(0)
        }
    }
    fn bus_input(&mut self, _at: u64) -> u8 {
        self.read_external(0, 0)
    }
    fn write_external(&mut self, _address: u8, value: u8, _at: u64) {
        self.board.discrete.dac_byte = value;
    }
    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            1 => self.board.soundlatch[1],
            2 => self.board.soundlatch[2] & 0xEF, // bit 4 is GND on PCB
            _ => latch,
        }
    }
    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 2 {
            self.board.soundlatch[2] = value;
            self.board.mcu_ea = (value & 0x20) == 0;
        }
    }
    fn t0(&mut self, _at: u64) -> bool {
        (self.board.soundlatch[3] & 0x01) != 0
    }
    fn t1(&mut self, _at: u64) -> bool {
        (self.board.soundlatch[3] & 0x02) != 0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.board.mcu_irq
    }
}

struct MasaoSoundBus<'a> {
    board: &'a mut MarioBoard,
}

impl Z80Bus for MasaoSoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x0FFF => self.board.sound_rom.get(usize::from(address)).copied().unwrap_or(0),
            0x2000..=0x23FF => self.board.masao_ram[usize::from(address - 0x2000)],
            0x4000 => {
                self.board.ay.set_port_a(self.board.soundlatch[0]);
                self.board.ay.read(self.board.ay_addr)
            }
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x23FF => self.board.masao_ram[usize::from(address - 0x2000)] = value,
            0x4000 => self.board.ay.write(self.board.ay_addr, value),
            0x6000 => self.board.ay_addr = value & 0x0F,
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
        self.board.masao_irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.masao_irq_pending = false;
        0xFF
    }
}

impl ArcadeDriver for MarioBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        if self.is_masao {
            "Masao (Mario Bros. Z80 + Z80/AY-3-8910 Sound)".to_owned()
        } else {
            "Nintendo Mario Bros. (Z80 4 MHz + M58715 MCS-48 + Z80-DMA + Discrete SFX)".to_owned()
        }
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let z80_per_line = (256 * speed_pct) / 100;
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.audio_buf.clear();

        for line in 0..264usize {
            if line == 240 && self.nmi_mask {
                self.nmi_pending = true;
            }
            let target = self.z80.cycles() + z80_per_line;
            let mut z80 = self.z80;
            let mut bus = MarioZ80Bus { board: self };
            z80.run(&mut bus, target);
            self.z80 = z80;

            if self.is_masao {
                let starget = self.masao_z80.cycles() + 160;
                let mut sz = self.masao_z80;
                let mut sbus = MasaoSoundBus { board: self };
                sz.run(&mut sbus, starget);
                self.masao_z80 = sz;
                if render_audio {
                    // AY clocked at 1.5 MHz: ~96 clocks per scanline, 12 steps of 8 clocks.
                    for _ in 0..12 {
                        self.ay.clock_many(8);
                        self.audio_buf
                            .push((self.ay.output() * 24000.0).clamp(-32768.0, 32767.0) as i16);
                    }
                }
            } else {
                // M58715 at 11 MHz -> 733,333 machine cycles/s -> 46 cycles/line.
                let mtarget = self.mcu.cycles() + 46;
                let mut mcu = std::mem::replace(&mut self.mcu, Mcs48Cpu::new(Mcs48Model::I8049));
                let mut mbus = MarioMcuBus { board: self };
                mcu.run(&mut mbus, mtarget);
                self.mcu = mcu;

                if render_audio {
                    let s_start = (line * out_samples) / 264;
                    let s_end = ((line + 1) * out_samples) / 264;
                    for _ in s_start..s_end {
                        self.audio_buf.push(self.discrete.step_sample());
                    }
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            if self.is_masao {
                self.mixer.mix_resampled_mono(&self.audio_buf, 256);
            } else {
                self.mixer.mix_mono(&self.audio_buf, 256);
            }
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.mcu = Mcs48Cpu::new(Mcs48Model::I8049);
        self.masao_z80 = crate::z80::power_on();
        self.ay = Ym2149::ay38910();
        self.z80dma.reset();
        self.discrete = NintendoDiscreteSfx::new();
        self.ram.fill(0);
        self.masao_ram.fill(0);
        self.sprite_ram.fill(0);
        self.video_ram.fill(0);
        self.gfx_bank = 0;
        self.palette_bank = 0;
        self.flip_screen = false;
        self.scroll_y = 0;
        self.nmi_mask = false;
        self.nmi_pending = false;
        self.soundlatch = [0, 0, 0xFF, 0];
        self.mcu_irq = false;
        self.mcu_ea = false;
        self.masao_irq_line = false;
        self.masao_irq_pending = false;
        self.ay_addr = 0;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 256, height: 224, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw = 0x00;
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MRIO", 2, |io, ver| {
            self.z80.state(io);
            self.mcu.state(io);
            self.masao_z80.state(io);
            self.ay.state(io);
            self.z80dma.state(io);
            self.discrete.state(io);
            if ver >= 2 {
                self.discrete.dac_hp.state(io);
            }
            self.ram.state(io);
            self.masao_ram.state(io);
            self.sprite_ram.state(io);
            self.video_ram.state(io);
            self.gfx_bank.state(io);
            self.palette_bank.state(io);
            self.flip_screen.state(io);
            self.scroll_y.state(io);
            self.nmi_mask.state(io);
            self.nmi_pending.state(io);
            self.soundlatch.state(io);
            self.mcu_irq.state(io);
            self.mcu_ea.state(io);
            self.masao_irq_line.state(io);
            self.masao_irq_pending.state(io);
            self.ay_addr.state(io);
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// ============================================================================
// Driver 3: Popeye / Sky Skipper (`nintendo/popeye.cpp`, `popeye_v.cpp`)
// ============================================================================

#[inline]
#[allow(clippy::too_many_arguments)]
fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn bitswap16(
    v: usize,
    b15: u32,
    b14: u32,
    b13: u32,
    b12: u32,
    b11: u32,
    b10: u32,
    b9: u32,
    b8: u32,
    b7: u32,
    b6: u32,
    b5: u32,
    b4: u32,
    b3: u32,
    b2: u32,
    b1: u32,
    b0: u32,
) -> usize {
    (((v >> b15) & 1) << 15)
        | (((v >> b14) & 1) << 14)
        | (((v >> b13) & 1) << 13)
        | (((v >> b12) & 1) << 12)
        | (((v >> b11) & 1) << 11)
        | (((v >> b10) & 1) << 10)
        | (((v >> b9) & 1) << 9)
        | (((v >> b8) & 1) << 8)
        | (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

struct PopeyeBoard {
    desc: &'static RomSetDesc,
    variant: NintendoVariant,
    z80: Z80Cpu,
    ay: Ym2149,
    ay_addr: u8,
    main_rom: Vec<u8>,
    gfx1: Vec<u8>,
    gfx2: Vec<u8>,
    proms: Vec<u8>,
    sprpal: Vec<u8>,
    ram_low: Vec<u8>,
    dmasource: Vec<u8>,
    ram_high: Vec<u8>,
    video_ram: Vec<u8>,
    color_ram: Vec<u8>,
    background_ram: Vec<u8>,
    sprite_ram: Vec<u8>,
    background_scroll: [u8; 3],
    palette_bank: u8,
    field: u8,
    flip_screen: bool,
    dswbit: u8,
    prot0: u8,
    prot1: u8,
    prot_shift: u8,
    nmi_pending: bool,
    in_p1: u8,
    in_p2: u8,
    in_sys: u8,
    dsw0: u8,
    dsw1: u8,
    config: DriverConfig,
    bg_pal: Palette,
    txt_pal: Palette,
    spr_pal: Palette,
    fb: Framebuffer,
    mixer: AudioMixer,
    ay_buf: Vec<i16>,
    hp_prev_in: f32,
    hp_prev_out: f32,
}

impl PopeyeBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = variant_for(rom_set.desc.shortname);
        let raw_main = load_unpacked_region(rom_set, "maincpu", 0x8000);
        let main_rom = match variant {
            NintendoVariant::PopeyeTpp2 | NintendoVariant::PopeyeTpp2NoAlu => {
                let mut dec = vec![0u8; raw_main.len()];
                for (i, slot) in dec.iter_mut().enumerate() {
                    let src =
                        bitswap16(i, 15, 14, 13, 12, 11, 10, 8, 7, 6, 3, 9, 5, 4, 2, 1, 0) ^ 0x3F;
                    let b = raw_main.get(src).copied().unwrap_or(0);
                    *slot = bitswap8(b, 3, 4, 2, 5, 1, 6, 0, 7);
                }
                dec
            }
            NintendoVariant::SkySkipr | NintendoVariant::PopeyeTpp1 => {
                let mut dec = vec![0u8; raw_main.len()];
                for (i, slot) in dec.iter_mut().enumerate() {
                    let src =
                        bitswap16(i, 15, 14, 13, 12, 11, 10, 8, 7, 0, 1, 2, 4, 5, 9, 3, 6) ^ 0xFC;
                    let b = raw_main.get(src).copied().unwrap_or(0);
                    *slot = bitswap8(b, 3, 4, 2, 5, 1, 6, 0, 7);
                }
                dec
            }
            _ => raw_main,
        };

        let raw_gfx1 = rom_set.region("gfx1").unwrap_or(&[]);
        let gfx1 = if raw_gfx1.len() >= 0x1000 {
            raw_gfx1[0x0800..0x1000].to_vec()
        } else {
            let mut g = vec![0u8; 0x800];
            let n = raw_gfx1.len().min(0x800);
            g[..n].copy_from_slice(&raw_gfx1[..n]);
            g
        };
        let gfx2 = load_unpacked_region(rom_set, "gfx2", 0x4000);
        let mut proms = vec![0u8; 0x40];
        if let Some(p) = rom_set.region("proms") {
            let n = p.len().min(0x40);
            proms[..n].copy_from_slice(&p[..n]);
        }
        // Mirror tied address pin on TPP1/TPP2 char PROM (`popeye_v.cpp`).
        if variant != NintendoVariant::SkySkipr {
            let orig = proms.clone();
            for i in 0..0x20 {
                let c = (i & 0x0F) | ((i & 0x08) << 1);
                proms[0x20 + i] = orig[0x20 + c];
            }
        }
        let lo = rom_set.region("sprpal_lo").unwrap_or(&[]);
        let hi = rom_set.region("sprpal_hi").unwrap_or(&[]);
        let mut sprpal = vec![0u8; 0x100];
        for (i, slot) in sprpal.iter_mut().enumerate() {
            let l = lo.get(i).copied().unwrap_or(0) & 0x0F;
            let h = hi.get(i).copied().unwrap_or(0) & 0x0F;
            *slot = l | (h << 4);
        }

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            z80: crate::z80::power_on(),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            main_rom,
            gfx1,
            gfx2,
            proms,
            sprpal,
            ram_low: vec![0u8; 0x800],
            dmasource: vec![0u8; 0x280],
            ram_high: vec![0u8; 0x180],
            video_ram: vec![0u8; 0x400],
            color_ram: vec![0u8; 0x400],
            background_ram: vec![0u8; 0x1000],
            sprite_ram: vec![0u8; 0x400],
            background_scroll: [0; 3],
            palette_bank: 0,
            field: 0,
            flip_screen: false,
            dswbit: 0,
            prot0: 0,
            prot1: 0,
            prot_shift: 0,
            nmi_pending: false,
            in_p1: 0,
            in_p2: 0,
            in_sys: 0,
            dsw0: if variant == NintendoVariant::SkySkipr { 0xFF } else { 0x5F },
            dsw1: if variant == NintendoVariant::SkySkipr { 0x6D } else { 0x3D },
            config: *config,
            bg_pal: Palette::new(16),
            txt_pal: Palette::new(16),
            spr_pal: Palette::new(32),
            fb: Framebuffer::new(512, 448),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ay_buf: Vec::with_capacity(4096),
            hp_prev_in: 0.0,
            hp_prev_out: 0.0,
        };
        board.apply_config(config);
        board.rebuild_palettes();
        board.reset();
        Ok(board)
    }

    fn rebuild_palettes(&mut self) {
        let inverted = self.variant != NintendoVariant::PopeyeBootleg;
        // Popeye / Sky Skipper resistor-weighted color LUTs (`popeye_v.cpp`):
        // fg (chars/sprites): RG = 1000/470/220 ohm (max 225), B = 470/220 ohm (max 238);
        // bg: RG = 1200/680/470 ohm, B = 680/470 ohm (with ~1.2k load).
        const FG_RG: [u8; 8] = [0, 36, 71, 102, 139, 167, 197, 225];
        const FG_B: [u8; 4] = [0, 88, 168, 238];
        const BG_RG: [u8; 8] = [0, 40, 71, 111, 103, 143, 174, 214];
        const BG_B: [u8; 4] = [0, 84, 123, 207];
        let fg_rg_val = |bits: u8| {
            let b = usize::from(if inverted { (!bits) & 7 } else { bits & 7 });
            FG_RG[b]
        };
        let fg_b_val = |bits: u8| {
            let b = usize::from(if inverted { (!bits) & 3 } else { bits & 3 });
            FG_B[b]
        };
        let bg_rg_val = |bits: u8| {
            let b = usize::from(if inverted { (!bits) & 7 } else { bits & 7 });
            BG_RG[b]
        };
        let bg_b_val = |bits: u8| {
            let b = usize::from(if inverted { (!bits) & 3 } else { bits & 3 });
            BG_B[b]
        };

        let bg_off = usize::from((self.palette_bank & 0x08) << 1);
        for i in 0..16 {
            let v = self.proms[(bg_off + i) & 0x1F];
            self.bg_pal.set_rgb(
                i,
                bg_rg_val(v & 7),
                bg_rg_val((v >> 3) & 7),
                bg_b_val((v >> 6) & 3),
            );
            let vt = self.proms[0x20 + ((bg_off + i) & 0x1F)];
            self.txt_pal.set_rgb(
                i,
                fg_rg_val(vt & 7),
                fg_rg_val((vt >> 3) & 7),
                fg_b_val((vt >> 6) & 3),
            );
        }

        let spr_off = 32 * usize::from(self.palette_bank & 7);
        for i in 0..32 {
            let v = self.sprpal[(spr_off + i) & 0xFF];
            self.spr_pal.set_rgb(
                i,
                fg_rg_val(v & 7),
                fg_rg_val((v >> 3) & 7),
                fg_b_val((v >> 6) & 3),
            );
        }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut r1 = 0u8;
        if p1.has(ArcadePad::RIGHT) {
            r1 |= 0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            r1 |= 0x02;
        }
        if p1.has(ArcadePad::UP) {
            r1 |= 0x04;
        }
        if p1.has(ArcadePad::DOWN) {
            r1 |= 0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            r1 |= 0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            r1 |= 0x80;
        }
        let mut r2 = 0u8;
        if p2.has(ArcadePad::RIGHT) {
            r2 |= 0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            r2 |= 0x02;
        }
        if p2.has(ArcadePad::UP) {
            r2 |= 0x04;
        }
        if p2.has(ArcadePad::DOWN) {
            r2 |= 0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            r2 |= 0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            r2 |= 0x80;
        }
        let mut sys = 0u8;
        if p1.has(ArcadePad::START) {
            sys |= 0x04;
        }
        if p2.has(ArcadePad::START) {
            sys |= 0x08;
        }
        if (self.field ^ 1) != 0 {
            sys |= 0x10;
        }
        if p2.has(ArcadePad::COIN) {
            sys |= 0x20;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            sys |= 0x40;
        }
        if p1.has(ArcadePad::COIN) {
            sys |= 0x80;
        }
        self.in_p1 = r1;
        self.in_p2 = r2;
        self.in_sys = sys;
    }

    fn render_frame(&mut self) {
        self.rebuild_palettes();
        let mut bg_colors = [[0u8; 4]; 16];
        let mut txt_colors = [[0u8; 4]; 16];
        let mut spr_colors = [[0u8; 4]; 32];
        for i in 0..16 {
            bg_colors[i] = self.bg_pal.get(i);
            txt_colors[i] = self.txt_pal.get(i);
        }
        for (i, slot) in spr_colors.iter_mut().enumerate() {
            *slot = self.spr_pal.get(i);
        }

        let is_tpp2 =
            matches!(self.variant, NintendoVariant::PopeyeTpp2 | NintendoVariant::PopeyeTpp2NoAlu);
        let is_tnx1 = self.variant == NintendoVariant::SkySkipr;
        let rgba = self.fb.rgba_mut();

        // 1. Background layer (512x448 covering y = 32..480 of 512x512).
        // Each pair of scanlines (fy = 2*r, 2*r + 1) shares the same y/2 and identical pixels,
        // and each (roh >> 2) span shares the same color for up to 8 horizontal pixels.
        let scroll0 = self.background_scroll[0];
        let scroll1 = u16::from(self.background_scroll[1]);
        let scroll2_hi = u16::from(self.background_scroll[2] & 1) << 8;
        for r in 0..224usize {
            let fy0 = r * 2;
            let rovi = ((r + 16) as u16).wrapping_add(scroll1);
            let rovi_vis = (rovi & 0x100) != 0;
            let row0_off = fy0 * 512 * 4;
            let row0 = &mut rgba[row0_off..row0_off + 512 * 4];

            if is_tpp2 {
                let shift = if (rovi & 0x80) != 0 { 4 } else { 0 };
                if !rovi_vis {
                    let pen = usize::from((self.background_ram[0] >> shift) & 0x0F);
                    let c = bg_colors[pen];
                    for px in row0.as_chunks_mut::<4>().0 {
                        *px = c;
                    }
                } else {
                    let row_base = ((usize::from(rovi) >> 1) & 0x3F) << 6;
                    let roh_base = 0x38u8.wrapping_add(scroll0);
                    let mut hx = 0usize;
                    while hx < 256 {
                        let roh = roh_base.wrapping_add(hx as u8);
                        let run = (4 - usize::from(roh & 3)).min(256 - hx);
                        let idx = row_base | ((usize::from(roh) >> 2) & 0x3F);
                        let pen = usize::from((self.background_ram[idx] >> shift) & 0x0F);
                        let c = bg_colors[pen];
                        let px_slice = &mut row0[hx * 8..(hx + run) * 8];
                        for px in px_slice.as_chunks_mut::<4>().0 {
                            *px = c;
                        }
                        hx += run;
                    }
                }
            } else if !is_tnx1 && !rovi_vis {
                let shift = if (rovi & 0x02) != 0 { 4 } else { 0 };
                let pen = usize::from((self.background_ram[0] >> shift) & 0x0F);
                let c = bg_colors[pen];
                for px in row0.as_chunks_mut::<4>().0 {
                    *px = c;
                }
            } else {
                let row_base = ((usize::from(rovi) >> 2) & 0x3F) << 6;
                let roh_base = 0x38u16.wrapping_add(u16::from(scroll0)).wrapping_add(scroll2_hi);
                let non_tnx_shift = if (rovi & 0x02) != 0 { 4 } else { 0 };
                let mut hx = 0usize;
                while hx < 256 {
                    let roh = roh_base.wrapping_add(hx as u16);
                    let run = (4 - usize::from(roh & 3)).min(256 - hx);
                    let shift = if is_tnx1 {
                        if (roh & 0x100) != 0 { 4 } else { 0 }
                    } else {
                        non_tnx_shift
                    };
                    let idx =
                        if rovi_vis { row_base | ((usize::from(roh) >> 2) & 0x3F) } else { 0 };
                    let pen = usize::from((self.background_ram[idx] >> shift) & 0x0F);
                    let c = bg_colors[pen];
                    let px_slice = &mut row0[hx * 8..(hx + run) * 8];
                    for px in px_slice.as_chunks_mut::<4>().0 {
                        *px = c;
                    }
                    hx += run;
                }
            }
            rgba.copy_within(row0_off..row0_off + 512 * 4, row0_off + 512 * 4);
        }

        // 2. Sprites (16x16 2bpp, drawn per scanline via 64-slot hardware attribute memory).
        let quarter = self.gfx2.len() / 4;
        let num_sprites = (quarter / 16).max(1);
        let num_sprites_pow2 = num_sprites.is_power_of_two();
        let num_sprites_mask = num_sprites.wrapping_sub(1);

        // Pre-filter sprite entries that overlap visible lines [32..480).
        // Preserve zero-color entries because they overwrite and clear earlier entries in the same slot.
        #[derive(Clone, Copy)]
        struct ActiveSprite {
            sy: i32,
            sx: i32,
            slot: u8,
            sp: u16,
            color: u8,
            flipx: bool,
            flipy: bool,
        }
        let mut active =
            [ActiveSprite { sy: 0, sx: 0, slot: 0, sp: 0, color: 0, flipx: false, flipy: false };
                160];
        let mut active_len = 0usize;
        let mut y_has_sprite = [false; 448];

        for offs in (4..self.dmasource.len()).step_by(4) {
            let sy = 0x200 - i32::from(self.sprite_ram[offs + 1]) * 2;
            if sy + 16 <= 32 || sy >= 480 {
                continue;
            }
            let b0 = self.sprite_ram[offs];
            let b2 = self.sprite_ram[offs + 2];
            let b3 = self.sprite_ram[offs + 3];
            let code = (usize::from(b2 & 0x7F)
                + (usize::from(b3 & 0x10) << 3)
                + (usize::from(b3 & 0x04) << 6))
                ^ 0x1FF;
            let sp = if num_sprites_pow2 { code & num_sprites_mask } else { code % num_sprites };
            let color = b3 & 0x07;
            active[active_len] = ActiveSprite {
                sy,
                sx: i32::from(b0) * 2,
                slot: b0 >> 2,
                sp: sp as u16,
                color,
                flipx: (b2 & 0x80) != 0,
                flipy: (b3 & 0x08) != 0,
            };
            active_len += 1;
            if color != 0 {
                let fy_lo = (sy - 32).max(0) as usize;
                let fy_hi = (sy + 16 - 32).min(448) as usize;
                for flag in &mut y_has_sprite[fy_lo..fy_hi] {
                    *flag = true;
                }
            }
        }

        let active = &active[..active_len];
        let mut slots = [(0i32, 0usize, 0usize, 0u8, false, false); 64];
        for (fy, &has_spr) in y_has_sprite.iter().enumerate() {
            if !has_spr {
                continue;
            }
            let y = (fy + 32) as i32;
            let mut used_mask = 0u64;
            for spr in active {
                let row = y - spr.sy;
                if (0..16).contains(&row) {
                    let slot = usize::from(spr.slot);
                    if spr.color == 0 {
                        used_mask &= !(1u64 << slot);
                    } else {
                        slots[slot] = (
                            spr.sx,
                            row as usize,
                            usize::from(spr.sp),
                            spr.color,
                            spr.flipx,
                            spr.flipy,
                        );
                        used_mask |= 1u64 << slot;
                    }
                }
            }
            if used_mask == 0 {
                continue;
            }
            let row_rgba = &mut rgba[fy * 512 * 4..(fy + 1) * 512 * 4];
            while used_mask != 0 {
                let slot = used_mask.trailing_zeros() as usize;
                used_mask &= used_mask - 1;
                let (sx, row, sp, color, flipx, flipy) = slots[slot];
                let r = if flipy { 15 - row } else { row };
                // spritelayout has inverted Y rows (`15*8 .. 0*8`) and right-half at +0, left-half at +quarter.
                let y_off = (15 - r) + sp * 16;
                let p0_l = self.gfx2.get(quarter + y_off).copied().unwrap_or(0);
                let p0_r = self.gfx2.get(y_off).copied().unwrap_or(0);
                let p1_l = self.gfx2.get(3 * quarter + y_off).copied().unwrap_or(0);
                let p1_r = self.gfx2.get(2 * quarter + y_off).copied().unwrap_or(0);
                if (p0_l | p0_r | p1_l | p1_r) == 0 {
                    continue;
                }
                let x0 = sx - 6;
                let px_start = (-x0).max(0) as usize;
                let px_end = (512 - x0).clamp(0, 16) as usize;
                let color_base = usize::from(color) * 4;
                for px in px_start..px_end {
                    let col = if flipx { 15 - px } else { px };
                    let (b0, b1, bit) =
                        if col < 8 { (p0_l, p1_l, col) } else { (p0_r, p1_r, col - 8) };
                    // `popeye_v.cpp` spritelayout has `planes = { 0, RGN_FRAC(1,2) }`:
                    // first half (b0) is MSB (bit 1), second half (b1) is LSB (bit 0).
                    let pix = ((b1 >> bit) & 1) | (((b0 >> bit) & 1) << 1);
                    if pix != 0 {
                        let dx = (x0 + px as i32) as usize;
                        let pen = (color_base + usize::from(pix)) & 31;
                        let off = dx * 4;
                        row_rgba[off..off + 4].copy_from_slice(&spr_colors[pen]);
                    }
                }
            }
        }

        // 3. Foreground 32x32 1bpp chars scaled 2x2 (16x16 on 512x448 screen).
        for ty in 2..30usize {
            let fy_base = (ty - 2) * 16;
            for tx in 0..32usize {
                let idx = ty * 32 + tx;
                let code = usize::from(self.video_ram[idx]);
                let color = usize::from(self.color_ram[idx] & 0x0F);
                let c = txt_colors[color];
                let fx_base = tx * 16;
                let glyph_base = code * 8;
                for py in 0..8usize {
                    let bits = self.gfx1.get(glyph_base + py).copied().unwrap_or(0);
                    if bits == 0 {
                        continue;
                    }
                    let row0_off = (fy_base + py * 2) * 512 * 4;
                    let row1_off = row0_off + 512 * 4;
                    let mut m = bits;
                    while m != 0 {
                        let px = m.trailing_zeros() as usize;
                        m &= m - 1;
                        // charlayout X offsets: { 7, 6, 5, 4, 3, 2, 1, 0 } (LSB first!).
                        let off0 = row0_off + (fx_base + px * 2) * 4;
                        let off1 = row1_off + (fx_base + px * 2) * 4;
                        rgba[off0..off0 + 4].copy_from_slice(&c);
                        rgba[off0 + 4..off0 + 8].copy_from_slice(&c);
                        rgba[off1..off1 + 4].copy_from_slice(&c);
                        rgba[off1 + 4..off1 + 8].copy_from_slice(&c);
                    }
                }
            }
        }

        if self.flip_screen {
            let chunks = rgba.as_chunks_mut::<4>().0;
            chunks.reverse();
        }
    }
}

struct PopeyeZ80Bus<'a> {
    board: &'a mut PopeyeBoard,
}

impl Z80Bus for PopeyeZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let is_tpp2 = matches!(
            self.board.variant,
            NintendoVariant::PopeyeTpp2 | NintendoVariant::PopeyeTpp2NoAlu
        );
        match address {
            0x0000..=0x7FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0x87FF if !is_tpp2 => self.board.ram_low[usize::from(address - 0x8000)],
            0x8800..=0x8BFF if is_tpp2 => self.board.ram_low[usize::from(address - 0x8800)],
            0x8C00..=0x8E7F => self.board.dmasource[usize::from(address - 0x8C00)],
            0x8E80..=0x8FFF => self.board.ram_high[usize::from(address - 0x8E80)],
            0xA000..=0xA3FF => self.board.video_ram[usize::from(address - 0xA000)],
            0xA400..=0xA7FF => self.board.color_ram[usize::from(address - 0xA400)],
            0xE000 => {
                if self.board.variant == NintendoVariant::PopeyeTpp2NoAlu {
                    0xFF
                } else {
                    let s = self.board.prot_shift & 7;
                    if s == 0 {
                        self.board.prot1
                    } else {
                        self.board.prot1.wrapping_shl(u32::from(s))
                            | self.board.prot0.wrapping_shr(u32::from(8 - s))
                    }
                }
            }
            0xE001 => 0x00,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let is_tpp2 = matches!(
            self.board.variant,
            NintendoVariant::PopeyeTpp2 | NintendoVariant::PopeyeTpp2NoAlu
        );
        match address {
            0x8000..=0x87FF if !is_tpp2 => {
                self.board.ram_low[usize::from(address - 0x8000)] = value
            }
            0x8800..=0x8BFF if is_tpp2 => self.board.ram_low[usize::from(address - 0x8800)] = value,
            0x8C00..=0x8E7F => self.board.dmasource[usize::from(address - 0x8C00)] = value,
            0x8E80..=0x8FFF => self.board.ram_high[usize::from(address - 0x8E80)] = value,
            0xA000..=0xA3FF => self.board.video_ram[usize::from(address - 0xA000)] = value,
            0xA400..=0xA7FF => self.board.color_ram[usize::from(address - 0xA400)] = value,
            0xC000..=0xDFFF => {
                if is_tpp2 {
                    let shift = if (address & 0x1000) != 0 { 4 } else { 0 };
                    let off = usize::from(address & 0x0FFF);
                    self.board.background_ram[off] = (self.board.background_ram[off]
                        & !(0x0F << shift))
                        | ((value & 0x0F) << shift);
                } else if address < 0xD000 {
                    let shift = if (value & 0x80) != 0 { 4 } else { 0 };
                    let off = usize::from(address & 0x0FFF);
                    self.board.background_ram[off] = (self.board.background_ram[off]
                        & !(0x0F << shift))
                        | ((value & 0x0F) << shift);
                }
            }
            0xE000 => self.board.prot_shift = value & 0x07,
            0xE001 => {
                self.board.prot0 = self.board.prot1;
                self.board.prot1 = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00 => self.board.in_p1,
            0x01 => self.board.in_p2,
            0x02 => self.board.in_sys,
            0x03 => {
                let dsw1_bit = (self.board.dsw1 >> (self.board.dswbit & 7)) & 1;
                let pa = (self.board.dsw0 & 0x7F) | (dsw1_bit << 7);
                self.board.ay.set_port_a(pa);
                self.board.ay.read(self.board.ay_addr)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.board.ay_addr = value & 0x0F,
            0x01 => {
                self.board.ay.write(self.board.ay_addr, value);
                if self.board.ay_addr == 15 {
                    self.board.flip_screen = (value & 1) != 0;
                    self.board.dswbit = (value >> 1) & 7;
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.board.nmi_pending;
        self.board.nmi_pending = false;
        p
    }
}

impl ArcadeDriver for PopeyeBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        "Nintendo Popeye / Sky Skipper (Z80 4 MHz + AY-3-8910 + 512x448 Video)".to_owned()
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let z80_per_line = (254 * speed_pct) / 100;
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.ay_buf.clear();

        // AY-3-8910 at 2.0 MHz (`8 MHz / 4`), 8 clocks/step = 250 kHz native step rate.
        // We step 4170 AY half-steps per frame (~16 per scanline -> 250 kHz / 16 = 15.625 kHz? No:
        // step 8 clocks per call -> 250,000 calls/sec -> 4170 calls/frame; average every 4 steps = 62.5 kHz!).
        for line in 0..262usize {
            if line == 240 {
                // VBlank DMA copy + scroll/palette latch + field toggle + NMI (gated by Z80 I register bit 0!).
                let copy_len = self.dmasource.len().min(self.sprite_ram.len());
                self.sprite_ram[..copy_len].copy_from_slice(&self.dmasource[..copy_len]);
                self.background_scroll.copy_from_slice(&self.dmasource[0..3]);
                self.palette_bank = self.dmasource[3];
                self.field ^= 1;
                if (self.z80.i & 1) != 0 {
                    self.nmi_pending = true;
                }
            }
            let target = self.z80.cycles() + z80_per_line;
            let mut z80 = self.z80;
            let mut bus = PopeyeZ80Bus { board: self };
            crate::trace::run_z80(&mut z80, &mut bus, target);
            self.z80 = z80;

            if render_audio {
                // 2_000_000 / 59.94 / 262 = 127.34 AY clocks/scanline -> 16 steps of 8 clocks.
                for _ in 0..4 {
                    let mut sum = 0.0f32;
                    for _ in 0..4 {
                        self.ay.clock_many(8);
                        sum += self.ay.output();
                    }
                    let raw = sum * 0.25;
                    let hp = raw - self.hp_prev_in + 0.996 * self.hp_prev_out;
                    self.hp_prev_in = raw;
                    self.hp_prev_out = hp;
                    let s = (hp * 22000.0).clamp(-32768.0, 32767.0) as i16;
                    self.ay_buf.push(s);
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            self.mixer.mix_resampled_mono(&self.ay_buf, 256);
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.ram_low.fill(0);
        self.dmasource.fill(0);
        self.ram_high.fill(0);
        self.video_ram.fill(0);
        self.color_ram.fill(0);
        self.background_ram.fill(0);
        self.sprite_ram.fill(0);
        self.background_scroll = [0; 3];
        self.palette_bank = 0;
        self.field = 0;
        self.flip_screen = false;
        self.dswbit = 0;
        self.prot0 = 0;
        self.prot1 = 0;
        self.prot_shift = 0;
        self.nmi_pending = false;
        self.hp_prev_in = 0.0;
        self.hp_prev_out = 0.0;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 512, height: 448, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        if self.variant == NintendoVariant::SkySkipr {
            self.dsw0 = if config.free_play { 0xF0 } else { 0xFF };
            self.dsw1 = 0x6D; // Sky Skipper defaults: test OFF (bit 6=1), upright, 3 lives
        } else {
            self.dsw0 = if config.free_play { 0x50 } else { 0x5F };
            self.dsw1 = 0x3D; // 3 lives, easy, bonus 40k, demo sounds ON, upright
        }
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"POPE", 2, |io, ver| {
            self.z80.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.ram_low.state(io);
            self.dmasource.state(io);
            self.ram_high.state(io);
            self.video_ram.state(io);
            self.color_ram.state(io);
            self.background_ram.state(io);
            self.sprite_ram.state(io);
            self.background_scroll.state(io);
            self.palette_bank.state(io);
            self.field.state(io);
            self.flip_screen.state(io);
            self.dswbit.state(io);
            self.prot0.state(io);
            self.prot1.state(io);
            self.prot_shift.state(io);
            self.nmi_pending.state(io);
            if ver >= 2 {
                self.hp_prev_in.state(io);
                self.hp_prev_out.state(io);
            }
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram_low)
    }
}

// ============================================================================
// Driver 4: Space Firebird / Space Demon (`nintendo/spacefb.cpp`)
// ============================================================================

struct SpaceFbBoard {
    desc: &'static RomSetDesc,
    z80: Z80Cpu,
    mcu: Mcs48Cpu,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    sprites_rom: Vec<u8>,
    bullets_rom: Vec<u8>,
    proms: Vec<u8>,
    ram: Vec<u8>,
    vram: Vec<u8>,
    port_0: u8,
    port_1: u8,
    port_2: u8,
    star_shift_reg: u32,
    irq_pending: bool,
    irq_vector: u8,
    // Discrete sound triggers from port_1 + 8035 8-bit DAC
    dac_byte: u8,
    dac_hp: f64,
    fire_env: f64,
    fire_phase: f64,
    kill_env: f64,
    kill_phase: f64,
    expl_env: f64,
    expl_loop: bool,
    lfsr: u32,
    in_p1: u8,
    in_p2: u8,
    in_sys: u8,
    dsw: u8,
    config: DriverConfig,
    fb: Framebuffer,
    obj_present: Vec<u8>,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

impl SpaceFbBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = load_unpacked_region(rom_set, "maincpu", 0x4000);
        let audio_rom = load_unpacked_region(rom_set, "audiocpu", 0x400);
        let sprites_rom = load_unpacked_region(rom_set, "sprites", 0x1000);
        let bullets_rom = load_unpacked_region(rom_set, "bullets", 0x100);
        let proms = load_unpacked_region(rom_set, "proms", 0x20);

        let mut board = Self {
            desc: rom_set.desc,
            z80: crate::z80::power_on(),
            mcu: Mcs48Cpu::new(Mcs48Model::I8048),
            main_rom,
            audio_rom,
            sprites_rom,
            bullets_rom,
            proms,
            ram: vec![0u8; 0x800],
            vram: vec![0u8; 0x400],
            port_0: 0,
            port_1: 0,
            port_2: 0,
            star_shift_reg: 0,
            irq_pending: false,
            irq_vector: 0xCF,
            dac_byte: 0x00,
            dac_hp: 0.0,
            fire_env: 0.0,
            fire_phase: 0.0,
            kill_env: 0.0,
            kill_phase: 0.0,
            expl_env: 0.0,
            expl_loop: false,
            lfsr: 0x1_ABCD,
            in_p1: 0,
            in_p2: 0,
            in_sys: 0,
            dsw: 0x00,
            config: *config,
            fb: Framebuffer::new(512, 224),
            obj_present: vec![0u8; 512 * 224],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
        };
        board.apply_config(config);
        board.reset();
        Ok(board)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut r1 = 0u8;
        if p1.has(ArcadePad::RIGHT) {
            r1 |= 0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            r1 |= 0x02;
        }
        if p1.has(ArcadePad::BTN1) {
            r1 |= 0x80;
        }
        if p1.has(ArcadePad::BTN2) {
            r1 |= 0x10;
        }
        let mut r2 = 0u8;
        if p2.has(ArcadePad::RIGHT) {
            r2 |= 0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            r2 |= 0x02;
        }
        if p2.has(ArcadePad::BTN1) {
            r2 |= 0x80;
        }
        if p2.has(ArcadePad::BTN2) {
            r2 |= 0x10;
        }
        let mut sys = 0u8;
        if p1.has(ArcadePad::START) {
            sys |= 0x04;
        }
        if p2.has(ArcadePad::START) {
            sys |= 0x08;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            sys |= 0x40;
        }
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            sys |= 0x80;
        }
        self.in_p1 = r1;
        self.in_p2 = r2;
        self.in_sys = sys;
    }

    fn step_audio_sample(&mut self) -> i16 {
        let bit = ((self.lfsr >> 16) ^ (self.lfsr >> 13)) & 1;
        self.lfsr = ((self.lfsr << 1) | bit) & 0x1FFFF;
        let noise = if (self.lfsr & 1) != 0 { 1.0 } else { -1.0 };

        let dac_raw = f64::from(self.dac_byte) / 128.0;
        let dac = dac_raw - self.dac_hp;
        self.dac_hp += dac * (1.0 - (-AUDIO_DT / 0.015).exp());
        let mut sfx = 0.0f64;

        if self.fire_env > 0.002 {
            let f = 420.0 + 1400.0 * self.fire_env;
            self.fire_phase = (self.fire_phase + f * AUDIO_DT) % 1.0;
            sfx += (if self.fire_phase < 0.5 { 1.0 } else { -1.0 }) * self.fire_env * 0.28;
            self.fire_env *= (-AUDIO_DT / 0.09).exp();
        }
        if self.kill_env > 0.002 {
            let f = 900.0 - 500.0 * (1.0 - self.kill_env);
            self.kill_phase = (self.kill_phase + f * AUDIO_DT) % 1.0;
            sfx += (if self.kill_phase < 0.5 { 1.0 } else { -1.0 }) * self.kill_env * 0.28;
            self.kill_env *= (-AUDIO_DT / 0.14).exp();
        }
        if self.expl_loop {
            self.expl_env = 0.7;
        }
        if self.expl_env > 0.002 {
            sfx += noise * self.expl_env * 0.35;
            if !self.expl_loop {
                self.expl_env *= (-AUDIO_DT / 0.30).exp();
            }
        }
        ((dac * 0.45 + sfx) * 26000.0).clamp(-32768.0, 32767.0) as i16
    }

    fn shift_star(&mut self) {
        let fb = ((!(self.star_shift_reg >> 16)) ^ (self.star_shift_reg >> 4)) & 1;
        self.star_shift_reg = ((self.star_shift_reg << 1) | fb) & 0x1_FFFF;
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 255]);
        self.obj_present.fill(0);

        let rg_w = [1000.0, 470.0, 220.0];
        let b_w = [470.0, 220.0];
        let fade_w = [1.0, 1.5, 2.5, 4.0];
        let mut sprite_pens = [[0u8; 4]; 64];
        for (i, slot) in sprite_pens.iter_mut().enumerate() {
            let p_idx = (usize::from((self.port_0 & 0x40) >> 2) | (i & 0x0F)) & 0x1F;
            let data = self.proms[p_idx];
            let mut r = f64::from(eval_nintendo_dac(data & 7, &rg_w, false));
            let mut g = f64::from(eval_nintendo_dac((data >> 3) & 7, &rg_w, false));
            let mut b = f64::from(eval_nintendo_dac((data >> 6) & 3, &b_w, false));
            if (i >> 4) != 0 {
                let fw = fade_w[i >> 4];
                r /= fw;
                g /= fw;
                b /= fw;
            }
            *slot = [r.round() as u8, g.round() as u8, b.round() as u8, 255];
        }

        let bank = if (self.port_0 & 0x20) != 0 { 0x80usize } else { 0x00usize };
        let flip = (self.port_0 & 0x01) != 0;

        for idx in 0..128usize {
            let offs = bank + idx;
            let flags = self.vram[offs + 0x300];
            if (flags & 0x20) != 0 {
                // Bullet
                let code = usize::from(self.vram[offs + 0x200] & 0x3F);
                let mut y = (!self.vram[offs + 0x100]).wrapping_sub(2);
                for sy in 0..4usize {
                    let mut data = self.bullets_rom[(code << 2) | sy];
                    let mut x = self.vram[offs];
                    let dy = if flip { !y } else { y };
                    if (16..240).contains(&dy) {
                        let fy = usize::from(dy - 16);
                        for _ in 0..4 {
                            if (data & 1) != 0 {
                                let dx = 2 * usize::from(if flip { !x } else { x });
                                self.fb.put_pixel_prio(dx as i32, fy as i32, [255, 0, 0, 255], 1);
                                self.fb.put_pixel_prio(
                                    (dx + 1) as i32,
                                    fy as i32,
                                    [255, 0, 0, 255],
                                    1,
                                );
                                self.obj_present[fy * 512 + dx] = 1;
                                self.obj_present[fy * 512 + dx + 1] = 1;
                            }
                            x = x.wrapping_add(1);
                            data >>= 1;
                        }
                    }
                    y = y.wrapping_add(1);
                }
            } else if (flags & 0x40) != 0 {
                // Sprite
                let code = usize::from(!self.vram[offs + 0x200]);
                let color_base = usize::from(!flags & 0x0F) << 2;
                let mut y = (!self.vram[offs + 0x100]).wrapping_sub(2);
                for sy in 0..8usize {
                    let mut d1 = self.sprites_rom[(code << 3) | (sy ^ 7)];
                    let mut d2 = self.sprites_rom[0x800 | (code << 3) | (sy ^ 7)];
                    let mut x = self.vram[offs].wrapping_sub(3);
                    let dy = if flip { !y } else { y };
                    if (16..240).contains(&dy) {
                        let fy = usize::from(dy - 16);
                        for _ in 0..8 {
                            let dx = 2 * usize::from(if flip { !x } else { x });
                            let pix = usize::from(((d1 << 1) & 2) | (d2 & 1));
                            let rgba = sprite_pens[(color_base | pix) & 63];
                            self.fb.put_pixel_prio(dx as i32, fy as i32, rgba, 1);
                            self.fb.put_pixel_prio((dx + 1) as i32, fy as i32, rgba, 1);
                            let present = u8::from(pix != 0);
                            self.obj_present[fy * 512 + dx] = present;
                            self.obj_present[fy * 512 + dx + 1] = present;
                            x = x.wrapping_add(1);
                            d1 >>= 1;
                            d2 >>= 1;
                        }
                    }
                    y = y.wrapping_add(1);
                }
            }
        }

        // Starfield (17-bit LFSR shifted across top VBlank, visible area, bottom VBlank).
        let disable_stars = (self.port_2 & 0x80) != 0;
        let bg_r = if (self.port_2 & 0x08) != 0 && !disable_stars { 140 } else { 0 };
        let bg_b = if (self.port_2 & 0x10) != 0 && !disable_stars { 140 } else { 0 };
        for _ in 0..(512 * 16 - 1) {
            self.shift_star();
        }
        for fy in 0..224usize {
            for fx in 0..512usize {
                if self.obj_present[fy * 512 + fx] == 0 {
                    let star = !disable_stars
                        && matches!(
                            self.star_shift_reg & 0x1_C0FF,
                            0x0_C0B7 | 0x0_C0BB | 0x0_C0D7 | 0x0_C0DB
                        );
                    if star {
                        let c = (self.star_shift_reg >> 8) & 0x3F;
                        let r = if (c & 0x30) != 0 { 220 } else { bg_r };
                        let g = if (c & 0x03) != 0 { 220 } else { 0 };
                        let b = if (c & 0x0C) != 0 { 220 } else { bg_b };
                        self.fb.put_pixel_prio(fx as i32, fy as i32, [r, g, b, 255], 0);
                    } else if bg_r != 0 || bg_b != 0 {
                        self.fb.put_pixel_prio(fx as i32, fy as i32, [bg_r, 0, bg_b, 255], 0);
                    }
                }
                self.shift_star();
            }
        }
        for _ in 0..(512 * 16) {
            self.shift_star();
        }
    }
}

struct SpaceFbZ80Bus<'a> {
    board: &'a mut SpaceFbBoard,
}

impl Z80Bus for SpaceFbZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => {
                self.board.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xBFFF => self.board.vram[usize::from(address & 0x3FF)],
            0xC000..=0xFFFF if (address & 0x0800) == 0 => {
                self.board.ram[usize::from(address & 0x7FF)]
            }
            _ => 0xFF,
        }
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0xBFFF => self.board.vram[usize::from(address & 0x3FF)] = value,
            0xC000..=0xFFFF if (address & 0x0800) == 0 => {
                self.board.ram[usize::from(address & 0x7FF)] = value;
            }
            _ => {}
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 7 {
            0 => self.board.in_p1,
            1 => self.board.in_p2,
            2 => self.board.in_sys,
            3 => self.board.dsw,
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 3 {
            0 => self.board.port_0 = value,
            1 => {
                let prev = self.board.port_1;
                if (value & 0x01) == 0 && (prev & 0x01) != 0 {
                    self.board.kill_env = 1.0;
                }
                if (value & 0x40) == 0 && (prev & 0x40) != 0 {
                    self.board.fire_env = 1.0;
                }
                if ((value ^ prev) & 0x80) != 0 {
                    self.board.expl_loop = (value & 0x80) == 0;
                    if !self.board.expl_loop {
                        self.board.expl_env = 0.8;
                    }
                }
                self.board.port_1 = value;
            }
            2 => self.board.port_2 = value,
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.board.irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.irq_pending = false;
        self.board.irq_vector
    }
}

struct SpaceFbMcuBus<'a> {
    board: &'a mut SpaceFbBoard,
}

impl Mcs48Bus for SpaceFbMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.board.audio_rom[usize::from(address & 0x3FF)]
    }
    fn input(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 2 { (self.board.port_1 & 0x18) << 1 } else { latch }
    }
    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            self.board.dac_byte = value;
        }
    }
    fn t0(&mut self, _at: u64) -> bool {
        (self.board.port_1 & 0x20) != 0
    }
    fn t1(&mut self, _at: u64) -> bool {
        (self.board.port_1 & 0x04) != 0
    }
    fn int(&mut self, _at: u64) -> bool {
        (self.board.port_1 & 0x02) == 0
    }
}

impl ArcadeDriver for SpaceFbBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }
    fn hardware_summary(&self) -> String {
        "Nintendo Space Firebird (Z80 4 MHz + I8035 + 8-bit DAC + Starfield)".to_owned()
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let z80_per_line = (260 * speed_pct) / 100;
        let out_samples = ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round()
            as usize)
            .max(1);
        self.audio_buf.clear();

        for line in 0..256usize {
            if line == 0x80 {
                self.irq_vector = 0xCF; // RST 08
                self.irq_pending = true;
            } else if line == 0xF0 {
                self.irq_vector = 0xD7; // RST 10
                self.irq_pending = true;
            }
            let target = self.z80.cycles() + z80_per_line;
            let mut z80 = self.z80;
            let mut bus = SpaceFbZ80Bus { board: self };
            z80.run(&mut bus, target);
            self.z80 = z80;

            let mtarget = self.mcu.cycles() + 26;
            let mut mcu = std::mem::replace(&mut self.mcu, Mcs48Cpu::new(Mcs48Model::I8048));
            let mut mbus = SpaceFbMcuBus { board: self };
            mcu.run(&mut mbus, mtarget);
            self.mcu = mcu;

            if render_audio {
                let s_start = (line * out_samples) / 256;
                let s_end = ((line + 1) * out_samples) / 256;
                for _ in s_start..s_end {
                    let s = self.step_audio_sample();
                    self.audio_buf.push(s);
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(out_samples);
            self.mixer.mix_mono(&self.audio_buf, 256);
            let _ = self.mixer.finish_frame(false);
        }
    }
    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.mcu = Mcs48Cpu::new(Mcs48Model::I8048);
        self.ram.fill(0);
        self.vram.fill(0);
        self.port_0 = 0;
        self.port_1 = 0;
        self.port_2 = 0;
        self.star_shift_reg = 0;
        self.irq_pending = false;
        self.dac_byte = 0x00;
        self.dac_hp = 0.0;
        self.fire_env = 0.0;
        self.kill_env = 0.0;
        self.expl_env = 0.0;
        self.expl_loop = false;
        self.mixer.reset();
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: 512, height: 224, rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.dsw = 0x20; // Upright cabinet (`spacefb.cpp` default)
    }
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SPFB", 2, |io, ver| {
            self.z80.state(io);
            self.mcu.state(io);
            self.ram.state(io);
            self.vram.state(io);
            self.port_0.state(io);
            self.port_1.state(io);
            self.port_2.state(io);
            self.star_shift_reg.state(io);
            self.irq_pending.state(io);
            self.irq_vector.state(io);
            self.dac_byte.state(io);
            if ver >= 2 {
                self.dac_hp.state(io);
            }
            self.fire_env.state(io);
            self.fire_phase.state(io);
            self.kill_env.state(io);
            self.kill_phase.state(io);
            self.expl_env.state(io);
            self.expl_loop.state(io);
            self.lfsr.state(io);
            self.mixer.state(io);
        });
    }
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

/// Instantiates an extended Donkey Kong family board driver.
pub fn create_dkong_ext(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DkongExtBoard::new(rom_set, config)?))
}

/// Instantiates a Mario Bros. / Masao board driver.
pub fn create_mario(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MarioBoard::new(rom_set, config)?))
}

/// Instantiates a Popeye / Sky Skipper board driver.
pub fn create_popeye(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PopeyeBoard::new(rom_set, config)?))
}

/// Instantiates a Space Firebird / Space Demon board driver.
pub fn create_spacefb(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SpaceFbBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classic_ext::nintendo_ext_roms::ROM_SETS;

    fn rom_desc(name: &str) -> &'static RomSetDesc {
        ROM_SETS.iter().copied().find(|d| d.shortname == name).expect("registered Nintendo ROM set")
    }

    #[test]
    fn decode_dkong_palette_maps_high_prom_to_red_low_prom_to_blue_and_blacks_pen_zero() {
        // Inverted PROMs: 0x0F means all outputs off (black), 0x00 means all outputs on.
        // Pen 0 (index 0) must always decode to black even if PROM bytes are 0x00.
        let mut proms = vec![0x0Fu8; 0x300];
        proms[0] = 0x00;
        proms[0x100] = 0x00;
        // Pen 1 (index 1): lo=0x0F (B=0, G_lo=0), hi=0x01 (R=0b000 -> inverted 0b111 = full red, G_hi=1 -> inverted 0).
        proms[1] = 0x0F;
        proms[0x101] = 0x01;
        // Pen 2 (index 2): lo=0x0C (B=0b00 -> inverted 0b11 = full blue, G_lo=0b11 -> inverted 0), hi=0x0F (R=0, G_hi=0).
        proms[2] = 0x0C;
        proms[0x102] = 0x0F;
        // Pen 3 (index 3): full white anchor so Sanyo EZV20 luminance normalization matches real PROMs.
        proms[3] = 0x00;
        proms[0x103] = 0x00;

        let pal = decode_dkong_palette(&proms, false);
        assert_eq!(pal.get(0), [0, 0, 0, 255], "pen 0 must be tri-stated to pure black");
        let p1 = pal.get(1);
        assert!(
            p1[0] > 200 && p1[1] < 30 && p1[2] < 30,
            "high PROM bits 1..3 must drive red: {p1:?}"
        );
        let p2 = pal.get(2);
        assert!(
            p2[2] > 200 && p2[0] < 30 && p2[1] < 30,
            "low PROM bits 0..1 must drive blue: {p2:?}"
        );
    }

    #[test]
    fn nintendo_discrete_sfx_blocks_constant_dac_dc_offset() {
        let mut sfx = NintendoDiscreteSfx::new();
        sfx.dac_byte = 0x00;
        for _ in 0..4410 {
            let _ = sfx.step_sample();
        }
        assert_eq!(sfx.step_sample(), 0, "idle DAC at 0x00 must settle to 0");

        sfx.dac_byte = 0xFF;
        let first = sfx.step_sample();
        assert!(first.abs() > 100, "DAC step transition must produce audible AC transient");
        for _ in 0..8820 {
            let _ = sfx.step_sample();
        }
        assert!(sfx.step_sample().abs() <= 2, "constant DAC at 0xFF must settle back near 0");
    }

    #[test]
    fn dkong_ext_flip_screen_inverts_tilemap_coordinates() {
        let desc = rom_desc("dkongjr");
        let mut board = DkongExtBoard {
            desc,
            variant: NintendoVariant::DkongJr,
            z80: crate::z80::power_on(),
            s2650: S2650Cpu::new(),
            s2650_conv: None,
            epos: None,
            mcu: Mcs48Cpu::new(Mcs48Model::I8048),
            rp2a03a: Rp2a03Unit::new(&[]),
            rp2a03b: Rp2a03Unit::new(&[]),
            dma8257: Dma8257::default(),
            dma_hold: 0,
            z80dma: Z80Dma::default(),
            discrete: NintendoDiscreteSfx::new(),
            main_rom: vec![0; 0x6000],
            sound_rom: vec![0; 0x1000],
            gfx1: vec![0; 0x2000],
            gfx2: vec![0; 0x2000],
            color_codes: vec![0; 256],
            palette: Palette::new(256),
            ram: vec![0; 0x1000],
            sprite_ram: vec![0; 0x400],
            video_ram: vec![0; 0x400],
            gfx_bank: 0,
            palette_bank: 0,
            sprite_bank: 0,
            flip_screen: false,
            nmi_mask: false,
            nmi_pending: false,
            ls174_3d: 0,
            ls259_4h: 0,
            dev_6h: 0,
            ls259_5h: 0,
            mcu_irq: false,
            mcu_p2_out: 0xFF,
            grid_on: false,
            grid_col: 0,
            in0: 0,
            in1: 0,
            in2: 0,
            dsw0: 0x80,
            dsw1: 0,
            config: DriverConfig::default(),
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_a: Vec::new(),
            audio_b: Vec::new(),
            discrete_buf: Vec::new(),
        };
        // Set pen 1 to white and draw a solid 8x8 tile at tile (tx=0, ty=2) -> unflipped (0..8, 0..8).
        board.palette.set_rgb(1, 255, 255, 255);
        for row in 0..8 {
            board.gfx1[8 + row] = 0xFF;
        }
        board.video_ram[2 * 32] = 1;

        board.flip_screen = false;
        board.render_frame();
        assert_eq!(&board.fb.rgba()[0..4], &[255, 255, 255, 255]);
        let br = (223 * 256 + 255) * 4;
        assert_eq!(&board.fb.rgba()[br..br + 4], &[0, 0, 0, 255]);

        board.flip_screen = true;
        board.render_frame();
        assert_eq!(&board.fb.rgba()[0..4], &[0, 0, 0, 255]);
        assert_eq!(&board.fb.rgba()[br..br + 4], &[255, 255, 255, 255]);
    }

    #[test]
    fn spacefb_inputs_map_start_fire_and_hyper_to_hardware_bits() {
        let desc = rom_desc("spacefb");
        let mut board = SpaceFbBoard {
            desc,
            z80: crate::z80::power_on(),
            mcu: Mcs48Cpu::new(Mcs48Model::I8048),
            main_rom: vec![0; 0x4000],
            audio_rom: vec![0; 0x400],
            sprites_rom: vec![0; 0x1000],
            bullets_rom: vec![0; 0x100],
            proms: vec![0; 0x20],
            ram: vec![0; 0x800],
            vram: vec![0; 0x400],
            port_0: 0,
            port_1: 0,
            port_2: 0,
            star_shift_reg: 0,
            irq_pending: false,
            irq_vector: 0xCF,
            dac_byte: 0,
            dac_hp: 0.0,
            fire_env: 0.0,
            fire_phase: 0.0,
            kill_env: 0.0,
            kill_phase: 0.0,
            expl_env: 0.0,
            expl_loop: false,
            lfsr: 1,
            in_p1: 0,
            in_p2: 0,
            in_sys: 0,
            dsw: 0x20,
            config: DriverConfig::default(),
            fb: Framebuffer::new(512, 224),
            obj_present: vec![0; 512 * 224],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::new(),
        };
        let mut input = FrameInput::default();
        input.pads[0] =
            ArcadePad(ArcadePad::START | ArcadePad::BTN1 | ArcadePad::BTN2 | ArcadePad::COIN);
        board.update_inputs(&input);
        assert_eq!(board.in_p1, 0x90, "BTN1=0x80 and BTN2=0x10 on Space Firebird");
        assert_eq!(board.in_sys, 0x84, "P1 START=0x04 and COIN=0x80 on Space Firebird");
    }
}
