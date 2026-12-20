//! Jaleco MegaSystem 1 arcade board drivers (`megasys1`).
//!
//! Covers all 55 parent and clone sets across all 5 MegaSystem 1 PCB revisions
//! (System Z, System A, System B, System C, and System D), including:
//! - Dual Motorola 68000 (System A/B/C), 68000 + Z80 (System Z), and single 68000 (System D)
//! - Yamaha YM2151 (OPM), Yamaha YM2203 (OPN), dual OKI MSM6295 ADPCM, and `p47bl` dual MSM5205
//! - NEC uPD65006 / Jaleco GS-88000 / UNKARRAY gate array decryption and ROM overlay
//! - System B/C/D I/O MCU protection simulation (`megasys1_bc_iosim_state` & Peek-a-Boo custom I/O)
//! - Triple `ms1_tmap` 8x8/16x16 scrolling tilemaps, priority PROM decoding, and sprite engine
//!
//! Hardware architecture, memory maps, gate array decryption, tilemap/sprite behavior,
//! and ROM manifests are derived from audited MAME `mame0289`
//! (`src/mame/jaleco/megasys1.cpp`, `megasys1.h`, `megasys1_v.cpp`,
//! `ms1_tmap.cpp`, `ms1_tmap.h`, `ms1_gatearray.cpp`, `ms1_gatearray.h`, BSD-3-Clause).
#![forbid(unsafe_code)]

pub mod config;
pub mod gatearray;
pub mod manifests;
pub mod video;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM5205, MSM6295, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_msm5205::{BitWidth, Msm5205};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::{CLOCKS_PER_SAMPLE as YM2151_DIV, Ym2151};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use self::config::{
    GameConfig, GfxUnmangle, InputProfile, IoKind, IrqKind, RomPatch, SoundKind, SystemKind,
    find_game_config,
};
use self::gatearray::{
    GateArray, decode_main_rom, decrypt_lordofkbp_rom, patch_monkelf_rom, unmangle_jitsupro_gfx,
    unmangle_rodland_gfx, unmangle_stdragona_gfx,
};
use self::manifests::ROM_SETS;
use self::video::{MegaSys1Video, VIS_MAX_Y, VIS_MIN_Y, unmangle_monkelf_prom};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "megasys1";

/// Standard sound 68000 clock (7.0 MHz).
const SOUND_68K_CLOCK_HZ: u64 = 7_000_000;
/// `p47bl` sound 68000 clock (7.2 MHz).
const P47BL_SOUND_68K_CLOCK_HZ: u64 = 7_200_000;
/// System Z Z80 audio CPU clock (3.0 MHz).
const SYS_Z_Z80_CLOCK_HZ: u64 = 3_000_000;
/// Standard YM2151 clock (`7 MHz / 2 = 3.5 MHz`).
const YM2151_CLOCK_HZ: u64 = 3_500_000;
/// Standard OKI6295 clock (4.0 MHz).
const OKI_CLOCK_4M_HZ: u64 = 4_000_000;
/// Half-rate OKI6295 clock (2.0 MHz, used by `hayaosi1` and System D `peekaboo`).
const OKI_CLOCK_2M_HZ: u64 = 2_000_000;
/// Sub-scanline scheduling slices for tight multi-CPU and MCU synchronization.
const SLICES_PER_SCANLINE: u32 = 4;

/// Simulated IO MCU command sequence for `hayaosi1`.
const HAYAOSI1_SEQ: [u8; 7] = [0x51, 0x52, 0x53, 0x54, 0x55, 0xFC, 0x06];
/// Simulated IO MCU command sequence for `chimeraba` / `chimerab`.
const CHIMERABA_SEQ: [u8; 7] = [0x56, 0x52, 0x53, 0x55, 0x54, 0xFA, 0x06];
/// Simulated IO MCU command sequence for `avspirit` (fallback when `avspirit.mcu` is absent).
const AVSPIRIT_SEQ: [u8; 7] = [0x37, 0x35, 0x36, 0x33, 0x34, 0xFF, 0x06];
/// Simulated IO MCU command sequence for `64street` (World/Japan).
const STREET64_SEQ: [u8; 7] = [0x57, 0x53, 0x54, 0x55, 0x56, 0xFA, 0x06];
/// Simulated IO MCU command sequence for `bigstrik` (fallback when MCU ROM is absent).
const BIGSTRIK_SEQ: [u8; 7] = [0x58, 0x54, 0x55, 0x56, 0x57, 0xFB, 0x06];
/// Simulated IO MCU command sequence for `cybattlr` (fallback when MCU ROM is absent).
const CYBATTLR_SEQ: [u8; 7] = [0x56, 0x52, 0x53, 0x54, 0x55, 0xFA, 0x06];
/// Simulated IO MCU command sequence for `edf` (fallback when MCU ROM is absent).
const EDF_SEQ: [u8; 7] = [0x20, 0x21, 0x22, 0x23, 0x24, 0xF0, 0x06];

static MEGASYS1_DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Jaleco MegaSystem 1 (Z/A/B/C/D)",
    create: create_driver,
}];

/// Returns all registered Jaleco MegaSystem 1 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    MEGASYS1_DRIVERS
}

/// Returns all 55 static ROM set descriptors for Jaleco MegaSystem 1 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ROM_SETS.to_vec()
}

/// Instantiates a [`MegaSys1Board`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if the shortname is unknown or required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MegaSys1Board::new(rom_set, config)?))
}

/// Reads a big-endian 16-bit word from a byte slice with wrapping bounds safety.
#[inline]
fn read_be16(rom: &[u8], addr: usize) -> u16 {
    if rom.len() < 2 {
        return 0;
    }
    let idx = (addr & !1) % rom.len();
    let hi = rom[idx];
    let lo = rom[(idx + 1) % rom.len()];
    u16::from_be_bytes([hi, lo])
}

/// Shared board state accessed by main CPU, sound CPU, extra CPU, and IO MCU buses.
struct BoardState {
    cfg: &'static GameConfig,
    driver_config: DriverConfig,

    // Immutable ROM buffers.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    extra_rom: Vec<u8>,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    /// System D banked 256 KiB view (`0x00000..0x1FFFF` fixed + `0x20000..0x3FFFF` bank).
    oki1_bank_view: Vec<u8>,
    oki1_bank: u8,

    // RAM.
    work_ram: Vec<u16>,
    audio_ram: Vec<u8>,

    // Video & protection.
    video: MegaSys1Video,
    gatearray: GateArray,

    // Inter-CPU communication & interrupts.
    soundlatch: [u16; 2],
    soundlatch3: u8,
    audio_reset: bool,
    audio_reset_pending: bool,
    main_irq_mask: u8,
    sound_irq_mask: u8,
    extra_irq_pending: bool,

    // Sound chips.
    ym2151: Ym2151,
    ym2151_prev_irq: bool,
    ym2203: Ym2203,
    ym2203_prev_irq: bool,
    oki: [Oki6295; 2],
    msm: [Msm5205; 2],

    // System B/C/D I/O protection simulation state.
    ip_latched: u16,
    peekaboo_prot: u16,

    // Latched frame input ports (active-low bits except Peek-a-Boo paddles).
    port_system: u16,
    port_p1: u16,
    port_p2: u16,
    port_dsw1: u16,
    port_dsw2: u16,
    port_dsw16: u16,
    paddle_pos: [u8; 2],
}

impl BoardState {
    fn refresh_peekaboo_oki_bank(&mut self, bank: u8) {
        self.oki1_bank = bank & 7;
        if self.oki1_bank_view.len() < 0x40000 || self.oki1_rom.is_empty() {
            return;
        }
        let rom_len = self.oki1_rom.len();
        let src_base = if self.oki1_bank == 7 {
            0x20000usize
        } else {
            0x20000usize + usize::from(self.oki1_bank) * 0x20000
        };
        for i in 0..0x20000usize {
            let src = src_base + i;
            self.oki1_bank_view[0x20000 + i] =
                if src < rom_len { self.oki1_rom[src] } else { 0xFF };
        }
    }

    fn fallback_iosim_seq(&self) -> Option<&'static [u8; 7]> {
        match self.cfg.input {
            InputProfile::Avspirit => Some(&AVSPIRIT_SEQ),
            InputProfile::Edf => Some(&EDF_SEQ),
            InputProfile::Street64 => Some(&STREET64_SEQ),
            InputProfile::Bigstrik => Some(&BIGSTRIK_SEQ),
            InputProfile::Chimerab => Some(&CYBATTLR_SEQ),
            InputProfile::Cybattlr => Some(&CYBATTLR_SEQ),
            InputProfile::Hayaosi1 => Some(&HAYAOSI1_SEQ),
            _ => None,
        }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let (dsw_lo, dsw_hi) = self.cfg.evaluate_dips(&self.driver_config, input.service_active);
        self.port_dsw1 = 0xFF00 | u16::from(dsw_lo);
        self.port_dsw2 = 0xFF00 | u16::from(dsw_hi);
        self.port_dsw16 = (u16::from(dsw_hi) << 8) | u16::from(dsw_lo);

        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];

        match self.cfg.input {
            InputProfile::Hayaosi1 => {
                let mut sys = 0xFFFFu16;
                if p1.has(ArcadePad::START) {
                    sys &= !0x0001;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x0002;
                }
                if input.service_active || p1.has(ArcadePad::TEST) {
                    sys &= !0x0008;
                }
                if p3.has(ArcadePad::START) {
                    sys &= !0x0010;
                }
                if p1.has(ArcadePad::SERVICE) {
                    sys &= !0x0020;
                }
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x0040;
                }
                if p2.has(ArcadePad::COIN) {
                    sys &= !0x0080;
                }
                self.port_system = sys;

                let mut pa = 0xFFFFu16;
                if p2.has(ArcadePad::BTN3) {
                    pa &= !0x0001;
                }
                if p2.has(ArcadePad::BTN1) {
                    pa &= !0x0002;
                }
                if p1.has(ArcadePad::BTN3) {
                    pa &= !0x0004;
                }
                if p1.has(ArcadePad::BTN1) {
                    pa &= !0x0008;
                }
                if p3.has(ArcadePad::BTN3) {
                    pa &= !0x0010;
                }
                if p3.has(ArcadePad::BTN1) {
                    pa &= !0x0020;
                }
                if p1.has(ArcadePad::BTN5) {
                    pa &= !0x0040;
                }
                if p3.has(ArcadePad::BTN5) {
                    pa &= !0x0080;
                }
                self.port_p1 = pa;

                let mut pb = 0xFFFFu16;
                if p2.has(ArcadePad::BTN4) {
                    pb &= !0x0001;
                }
                if p2.has(ArcadePad::BTN2) {
                    pb &= !0x0002;
                }
                if p1.has(ArcadePad::BTN4) {
                    pb &= !0x0004;
                }
                if p1.has(ArcadePad::BTN2) {
                    pb &= !0x0008;
                }
                if p3.has(ArcadePad::BTN4) {
                    pb &= !0x0010;
                }
                if p3.has(ArcadePad::BTN2) {
                    pb &= !0x0020;
                }
                if p2.has(ArcadePad::BTN5) {
                    pb &= !0x0040;
                }
                self.port_p2 = pb;
            }
            InputProfile::Peekaboo => {
                let mut sys = 0xFFFFu16;
                if p1.has(ArcadePad::SERVICE) {
                    sys &= !0x0001;
                }
                if p1.has(ArcadePad::TEST) {
                    sys &= !0x0002;
                }
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x0004;
                }
                if p2.has(ArcadePad::COIN) {
                    sys &= !0x0008;
                }
                if p1.has(ArcadePad::START) {
                    sys &= !0x0010;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x0020;
                }
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    sys &= !0x0100;
                }
                if p1.has(ArcadePad::BTN2) || input.pointer.right {
                    sys &= !0x0200;
                }
                if p2.has(ArcadePad::BTN1) {
                    sys &= !0x0400;
                }
                if p2.has(ArcadePad::BTN2) {
                    sys &= !0x0800;
                }
                if p1.has(ArcadePad::BTN3) {
                    sys &= !0x1000;
                }
                if p1.has(ArcadePad::BTN4) {
                    sys &= !0x2000;
                }
                self.port_system = sys;

                if input.pointer.on_screen {
                    let x = input.pointer.x.clamp(0.0, 1.0);
                    self.paddle_pos[0] = (0x18 as f32 + x * (0xE0 - 0x18) as f32) as u8;
                } else {
                    if p1.has(ArcadePad::LEFT) {
                        self.paddle_pos[0] = self.paddle_pos[0].saturating_sub(4).max(0x18);
                    }
                    if p1.has(ArcadePad::RIGHT) {
                        self.paddle_pos[0] = self.paddle_pos[0].saturating_add(4).min(0xE0);
                    }
                }
                if p2.has(ArcadePad::LEFT) {
                    self.paddle_pos[1] = self.paddle_pos[1].saturating_sub(4).max(0x18);
                }
                if p2.has(ArcadePad::RIGHT) {
                    self.paddle_pos[1] = self.paddle_pos[1].saturating_add(4).min(0xE0);
                }
                self.port_p1 = u16::from(self.paddle_pos[0]);
                self.port_p2 = u16::from(self.paddle_pos[1]);
            }
            _ => {
                let mut sys = 0xFFFFu16;
                if p1.has(ArcadePad::START) {
                    sys &= !0x0001;
                }
                if p2.has(ArcadePad::START) {
                    sys &= !0x0002;
                }
                if p1.has(ArcadePad::SERVICE) {
                    sys &= !0x0020;
                }
                if p1.has(ArcadePad::COIN) {
                    sys &= !0x0040;
                }
                if p2.has(ArcadePad::COIN) {
                    sys &= !0x0080;
                }
                self.port_system = sys;

                let has_btn3 = matches!(
                    self.cfg.input,
                    InputProfile::Astyanax
                        | InputProfile::Bigstrik
                        | InputProfile::Inyourfa
                        | InputProfile::Jitsupro
                        | InputProfile::Tshingen
                );
                self.port_p1 = encode_standard_pad(p1, has_btn3);
                self.port_p2 = encode_standard_pad(p2, has_btn3);
            }
        }
    }

    fn write_screen_flag(&mut self, data: u16, mask: u16) {
        let prev = self.video.screen_flag;
        self.video.screen_flag = (prev & !mask) | (data & mask);
        let reset_now = (self.video.screen_flag & 0x0010) != 0;
        let reset_prev = (prev & 0x0010) != 0;
        self.audio_reset = reset_now;
        if reset_now && !reset_prev {
            self.audio_reset_pending = true;
            self.ym2151.reset();
            self.ym2151_prev_irq = false;
            self.ym2203.reset();
            self.ym2203_prev_irq = false;
            self.oki[0].reset();
            self.oki[1].reset();
            self.sound_irq_mask = 0;
        } else if !reset_now && reset_prev {
            self.audio_reset_pending = true;
        }
    }

    fn write_soundlatch_a(&mut self, data: u16) {
        self.soundlatch[0] = data;
        self.sound_irq_mask |= 1 << 4;
    }

    fn write_soundlatch_c(&mut self, data: u16) {
        self.soundlatch[0] = data;
        self.sound_irq_mask |= 1 << 2;
    }

    fn write_soundlatch_z(&mut self, data: u16) {
        self.soundlatch[0] = data & 0xFF;
    }

    fn ip_select_sim_w(&mut self, data: u16, seq: &[u8; 7]) {
        let cmd = (data & 0xFF) as u8;
        if let Some(idx) = seq.iter().position(|&v| v == cmd) {
            self.ip_latched = match idx {
                0 => self.port_system,
                1 => self.port_p1,
                2 => self.port_p2,
                3 => self.port_dsw1,
                4 => self.port_dsw2,
                5 => 0x000D,
                6 => 0x0006,
                _ => return,
            };
            self.main_irq_mask |= 1 << 2;
        } else if matches!(cmd, 0xF0 | 0xF2 | 0xFA | 0xFB | 0xFC | 0xFF) {
            self.ip_latched = 0x000D;
            self.main_irq_mask |= 1 << 2;
        }
    }

    fn peekaboo_prot_r(&self) -> u16 {
        match self.peekaboo_prot {
            0x0002 => 0x0003,
            0x0051 => self.port_p1,
            0x0052 => self.port_p2,
            other => other,
        }
    }

    fn peekaboo_prot_w(&mut self, data: u16, mask: u16) {
        self.peekaboo_prot = (self.peekaboo_prot & !mask) | (data & mask);
        if (self.peekaboo_prot & 0x0090) == 0x0090 {
            self.refresh_peekaboo_oki_bank((self.peekaboo_prot & 7) as u8);
        }
        self.main_irq_mask |= 1 << 4;
    }

    fn read_main_word(&mut self, raw_addr: u32) -> u16 {
        match self.cfg.system {
            SystemKind::SystemZ | SystemKind::SystemA => self.read_main_az(raw_addr & 0xFFFFF),
            SystemKind::SystemB => self.read_main_b(raw_addr & 0xFFFFF),
            SystemKind::SystemC => self.read_main_c(raw_addr & 0x1FFFFF),
            SystemKind::SystemD => self.read_main_d(raw_addr & 0xFFFFFF),
        }
    }

    fn write_main_word(&mut self, raw_addr: u32, data: u16, mask: u16, is_byte: bool) {
        match self.cfg.system {
            SystemKind::SystemZ | SystemKind::SystemA => {
                self.write_main_az(raw_addr & 0xFFFFF, data, mask, is_byte);
            }
            SystemKind::SystemB => self.write_main_b(raw_addr & 0xFFFFF, data, mask, is_byte),
            SystemKind::SystemC => self.write_main_c(raw_addr & 0x1FFFFF, data, mask, is_byte),
            SystemKind::SystemD => self.write_main_d(raw_addr & 0xFFFFFF, data, mask),
        }
    }

    fn read_main_az(&mut self, addr: u32) -> u16 {
        let is_a = self.cfg.system == SystemKind::SystemA;
        match addr {
            0x00000..=0x3FFFF => {
                if let Some(ov) = self.gatearray.read_overlay_word(addr) {
                    return ov;
                }
                read_be16(&self.main_rom, addr as usize)
            }
            0x40000..=0x7FFFF if is_a => read_be16(&self.main_rom, addr as usize),
            0x80000..=0x80001 => self.port_system,
            0x80002..=0x80003 => self.port_p1,
            0x80004..=0x80005 => self.port_p2,
            0x80006..=0x80007 => self.port_dsw16,
            0x80008..=0x80009 if is_a => self.soundlatch[1],
            0x84008..=0x8400D if is_a => {
                self.video.tmaps[2].read_reg(((addr - 0x84008) >> 1) as usize)
            }
            0x84100..=0x84101 if is_a => self.video.sprite_flag,
            0x84200..=0x84205 => self.video.tmaps[0].read_reg(((addr - 0x84200) >> 1) as usize),
            0x84208..=0x8420D => self.video.tmaps[1].read_reg(((addr - 0x84208) >> 1) as usize),
            0x88000..=0x887FF => self.video.read_palette(((addr - 0x88000) >> 1) as usize),
            0x8C000..=0x8FFFF => self.video.objectram[((addr >> 1) & 0x0FFF) as usize],
            0x90000..=0x93FFF => self.video.tmaps[0].read_vram(((addr - 0x90000) >> 1) as usize),
            0x94000..=0x97FFF => self.video.tmaps[1].read_vram(((addr - 0x94000) >> 1) as usize),
            0x98000..=0x9BFFF if is_a => {
                self.video.tmaps[2].read_vram(((addr - 0x98000) >> 1) as usize)
            }
            0xF0000..=0xFFFFF => self.work_ram[((addr - 0xF0000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_main_az(&mut self, addr: u32, data: u16, mask: u16, is_byte: bool) {
        let is_a = self.cfg.system == SystemKind::SystemA;
        match addr {
            0x20000..=0x2FFFF if is_a => self.gatearray.write_word(addr, data, mask),
            0x84000..=0x84001 if is_a => {
                self.video.active_layers = (self.video.active_layers & !mask) | (data & mask);
            }
            0x84008..=0x8400D if is_a => {
                self.video.tmaps[2].write_reg(((addr - 0x84008) >> 1) as usize, data, mask);
            }
            0x84100..=0x84101 if is_a => {
                self.video.sprite_flag = (self.video.sprite_flag & !mask) | (data & mask);
            }
            0x84200..=0x84205 => {
                self.video.tmaps[0].write_reg(((addr - 0x84200) >> 1) as usize, data, mask);
            }
            0x84208..=0x8420D => {
                self.video.tmaps[1].write_reg(((addr - 0x84208) >> 1) as usize, data, mask);
            }
            0x84300..=0x84301 => self.write_screen_flag(data, mask),
            0x84308..=0x84309 => {
                if is_a {
                    self.write_soundlatch_a(data);
                } else {
                    self.write_soundlatch_z(data);
                }
            }
            0x88000..=0x887FF => {
                self.video.write_palette(((addr - 0x88000) >> 1) as usize, data, mask)
            }
            0x8C000..=0x8FFFF => {
                let slot = &mut self.video.objectram[((addr >> 1) & 0x0FFF) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x90000..=0x93FFF => {
                self.video.tmaps[0].write_vram(((addr - 0x90000) >> 1) as usize, data, mask);
            }
            0x94000..=0x97FFF => {
                self.video.tmaps[1].write_vram(((addr - 0x94000) >> 1) as usize, data, mask);
            }
            0x98000..=0x9BFFF if is_a => {
                self.video.tmaps[2].write_vram(((addr - 0x98000) >> 1) as usize, data, mask);
            }
            0xF0000..=0xFFFFF => {
                // MegaSystem 1 byte-smearing work RAM write (`ram_w` in megasys1.cpp).
                let idx = ((addr - 0xF0000) >> 1) as usize;
                let smeared = if is_byte {
                    let b = if mask == 0xFF00 { (data >> 8) as u8 } else { data as u8 };
                    u16::from_be_bytes([b, b])
                } else {
                    data
                };
                self.work_ram[idx] = smeared;
            }
            _ => {}
        }
    }

    fn read_main_b(&mut self, addr: u32) -> u16 {
        match addr {
            0x00000..=0x3FFFF => read_be16(&self.main_rom, addr as usize),
            0x44008..=0x4400D => self.video.tmaps[2].read_reg(((addr - 0x44008) >> 1) as usize),
            0x44100..=0x44101 => self.video.sprite_flag,
            0x44200..=0x44205 => self.video.tmaps[0].read_reg(((addr - 0x44200) >> 1) as usize),
            0x44208..=0x4420D => self.video.tmaps[1].read_reg(((addr - 0x44208) >> 1) as usize),
            0x48000..=0x487FF => self.video.read_palette(((addr - 0x48000) >> 1) as usize),
            0x4E000..=0x4FFFF => self.video.objectram[((addr - 0x4E000) >> 1) as usize],
            0x50000..=0x53FFF => self.video.tmaps[0].read_vram(((addr - 0x50000) >> 1) as usize),
            0x54000..=0x57FFF => self.video.tmaps[1].read_vram(((addr - 0x54000) >> 1) as usize),
            0x58000..=0x5BFFF => self.video.tmaps[2].read_vram(((addr - 0x58000) >> 1) as usize),
            0x60000..=0x7FFFF => self.work_ram[((addr >> 1) & 0x7FFF) as usize],
            0x80000..=0xBFFFF => read_be16(&self.main_rom, (addr - 0x40000) as usize),
            0xE0000..=0xE0001 => match self.cfg.io {
                IoKind::IoMcu | IoKind::IoSimHayaosi1 => self.ip_latched,
                _ => 0xFFFF,
            },
            0xE0002..=0xE000B => match self.cfg.io {
                IoKind::DirectEdfbl => match (addr - 0xE0002) >> 1 {
                    0 => self.port_system,
                    1 => self.port_p1,
                    2 => self.port_p2,
                    3 => self.port_dsw1,
                    4 => self.port_dsw2,
                    _ => 0xFFFF,
                },
                IoKind::DirectMonkelf => match (addr - 0xE0002) >> 1 {
                    0 => self.port_p1,
                    1 => self.port_p2,
                    2 => self.port_dsw1,
                    3 => self.port_dsw2,
                    4 => self.port_system,
                    _ => 0xFFFF,
                },
                _ => 0xFFFF,
            },
            _ => 0xFFFF,
        }
    }

    fn write_main_b(&mut self, addr: u32, data: u16, mask: u16, is_byte: bool) {
        match addr {
            0x44000..=0x44001 => {
                self.video.active_layers = (self.video.active_layers & !mask) | (data & mask);
            }
            0x44008..=0x4400D => {
                self.video.tmaps[2].write_reg(((addr - 0x44008) >> 1) as usize, data, mask);
            }
            0x44100..=0x44101 => {
                self.video.sprite_flag = (self.video.sprite_flag & !mask) | (data & mask);
            }
            0x44200..=0x44205 => {
                let reg = ((addr - 0x44200) >> 1) as usize;
                let mut val = data;
                if self.cfg.io == IoKind::DirectMonkelf && reg == 0 && (val & 0x0F) > 0x0D {
                    val = val.wrapping_sub(0x10);
                }
                self.video.tmaps[0].write_reg(reg, val, mask);
            }
            0x44208..=0x4420D => {
                let reg = ((addr - 0x44208) >> 1) as usize;
                let mut val = data;
                if self.cfg.io == IoKind::DirectMonkelf && reg == 0 && (val & 0x0F) > 0x0B {
                    val = val.wrapping_sub(0x10);
                }
                self.video.tmaps[1].write_reg(reg, val, mask);
            }
            0x44300..=0x44301 => self.write_screen_flag(data, mask),
            0x44308..=0x44309 => self.write_soundlatch_a(data),
            0x48000..=0x487FF => {
                self.video.write_palette(((addr - 0x48000) >> 1) as usize, data, mask)
            }
            0x4E000..=0x4FFFF => {
                let slot = &mut self.video.objectram[((addr - 0x4E000) >> 1) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x50000..=0x53FFF => {
                self.video.tmaps[0].write_vram(((addr - 0x50000) >> 1) as usize, data, mask);
            }
            0x54000..=0x57FFF => {
                self.video.tmaps[1].write_vram(((addr - 0x54000) >> 1) as usize, data, mask);
            }
            0x58000..=0x5BFFF => {
                self.video.tmaps[2].write_vram(((addr - 0x58000) >> 1) as usize, data, mask);
            }
            0x60000..=0x7FFFF => {
                let idx = ((addr >> 1) & 0x7FFF) as usize;
                let smeared = if is_byte {
                    let b = if mask == 0xFF00 { (data >> 8) as u8 } else { data as u8 };
                    u16::from_be_bytes([b, b])
                } else {
                    data
                };
                self.work_ram[idx] = smeared;
            }
            0xE0000..=0xE0001 => match self.cfg.io {
                IoKind::IoMcu => {
                    let b = if is_byte && mask == 0xFF00 { data >> 8 } else { data };
                    if let Some(seq) = self.fallback_iosim_seq() {
                        self.ip_select_sim_w(b, seq);
                    }
                }
                IoKind::IoSimHayaosi1 => {
                    let b = if is_byte && mask == 0xFF00 { data >> 8 } else { data };
                    self.ip_select_sim_w(b, &HAYAOSI1_SEQ);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn read_main_c(&mut self, addr: u32) -> u16 {
        match addr {
            0x000000..=0x07FFFF => read_be16(&self.main_rom, addr as usize),
            0x0C2000..=0x0C2005 => self.video.tmaps[0].read_reg(((addr - 0x0C2000) >> 1) as usize),
            0x0C2008..=0x0C200D => self.video.tmaps[1].read_reg(((addr - 0x0C2008) >> 1) as usize),
            0x0C2100..=0x0C2105 => self.video.tmaps[2].read_reg(((addr - 0x0C2100) >> 1) as usize),
            0x0C2200..=0x0C2201 => self.video.sprite_flag,
            0x0C8000..=0x0C8001 => self.soundlatch[1],
            0x0D2000..=0x0D3FFF => self.video.objectram[((addr - 0x0D2000) >> 1) as usize],
            0x0D8000..=0x0D8001 => match self.cfg.io {
                IoKind::IoMcu | IoKind::IoSimChimeraba => self.ip_latched,
                _ => 0xFFFF,
            },
            0x0E0000..=0x0E7FFF => self.video.tmaps[0].read_vram(((addr >> 1) & 0x1FFF) as usize),
            0x0E8000..=0x0EFFFF => self.video.tmaps[1].read_vram(((addr >> 1) & 0x1FFF) as usize),
            0x0F0000..=0x0F7FFF => self.video.tmaps[2].read_vram(((addr >> 1) & 0x1FFF) as usize),
            0x0F8000..=0x0F87FF => self.video.read_palette(((addr - 0x0F8000) >> 1) as usize),
            0x1C0000..=0x1FFFFF => self.work_ram[((addr >> 1) & 0x7FFF) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_main_c(&mut self, addr: u32, data: u16, mask: u16, is_byte: bool) {
        match addr {
            0x0C2000..=0x0C2005 => {
                self.video.tmaps[0].write_reg(((addr - 0x0C2000) >> 1) as usize, data, mask);
            }
            0x0C2008..=0x0C200D => {
                self.video.tmaps[1].write_reg(((addr - 0x0C2008) >> 1) as usize, data, mask);
            }
            0x0C2100..=0x0C2105 => {
                self.video.tmaps[2].write_reg(((addr - 0x0C2100) >> 1) as usize, data, mask);
            }
            0x0C2108..=0x0C2109 => {
                self.video.sprite_bank = (self.video.sprite_bank & !mask) | (data & mask);
            }
            0x0C2200..=0x0C2201 => {
                self.video.sprite_flag = (self.video.sprite_flag & !mask) | (data & mask);
            }
            0x0C2208..=0x0C2209 => {
                self.video.active_layers = (self.video.active_layers & !mask) | (data & mask);
            }
            0x0C2308..=0x0C2309 => self.write_screen_flag(data, mask),
            0x0C8000..=0x0C8001 => self.write_soundlatch_c(data),
            0x0D2000..=0x0D3FFF => {
                let slot = &mut self.video.objectram[((addr - 0x0D2000) >> 1) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x0D8000..=0x0D8001 => match self.cfg.io {
                IoKind::IoMcu => {
                    let b = if is_byte && mask == 0xFF00 { data >> 8 } else { data };
                    if let Some(seq) = self.fallback_iosim_seq() {
                        self.ip_select_sim_w(b, seq);
                    }
                }
                IoKind::IoSimChimeraba => {
                    let b = if is_byte && mask == 0xFF00 { data >> 8 } else { data };
                    self.ip_select_sim_w(b, &CHIMERABA_SEQ);
                }
                _ => {}
            },
            0x0E0000..=0x0E7FFF => {
                self.video.tmaps[0].write_vram(((addr >> 1) & 0x1FFF) as usize, data, mask);
            }
            0x0E8000..=0x0EFFFF => {
                self.video.tmaps[1].write_vram(((addr >> 1) & 0x1FFF) as usize, data, mask);
            }
            0x0F0000..=0x0F7FFF => {
                self.video.tmaps[2].write_vram(((addr >> 1) & 0x1FFF) as usize, data, mask);
            }
            0x0F8000..=0x0F87FF => {
                self.video.write_palette(((addr - 0x0F8000) >> 1) as usize, data, mask);
            }
            0x1C0000..=0x1FFFFF => {
                let idx = ((addr >> 1) & 0x7FFF) as usize;
                let smeared = if is_byte {
                    let b = if mask == 0xFF00 { (data >> 8) as u8 } else { data as u8 };
                    u16::from_be_bytes([b, b])
                } else {
                    data
                };
                self.work_ram[idx] = smeared;
            }
            _ => {}
        }
    }

    fn read_main_d(&mut self, addr: u32) -> u16 {
        match addr {
            0x000000..=0x03FFFF => read_be16(&self.main_rom, addr as usize),
            0x0C2000..=0x0C2005 => self.video.tmaps[0].read_reg(((addr - 0x0C2000) >> 1) as usize),
            0x0C2008..=0x0C200D => self.video.tmaps[1].read_reg(((addr - 0x0C2008) >> 1) as usize),
            0x0C2200..=0x0C2201 => self.video.sprite_flag,
            0x0CA000..=0x0CBFFF => self.video.objectram[((addr - 0x0CA000) >> 1) as usize],
            0x0D0000..=0x0D3FFF => self.video.tmaps[1].read_vram(((addr - 0x0D0000) >> 1) as usize),
            0x0D8000..=0x0DB7FF => self.video.read_palette(((addr >> 1) & 0x3FF) as usize),
            0x0E0000..=0x0E0001 => self.port_dsw16,
            0x0E8000..=0x0EBFFF => self.video.tmaps[0].read_vram(((addr - 0x0E8000) >> 1) as usize),
            0x0F0000..=0x0F0001 => self.port_system,
            0x0F8000..=0x0F8001 => u16::from(self.oki[0].read_status()),
            0x100000..=0x100001 => self.peekaboo_prot_r(),
            0x1F0000..=0x1FFFFF => self.work_ram[((addr - 0x1F0000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_main_d(&mut self, addr: u32, data: u16, mask: u16) {
        match addr {
            0x0C2000..=0x0C2005 => {
                self.video.tmaps[0].write_reg(((addr - 0x0C2000) >> 1) as usize, data, mask);
            }
            0x0C2008..=0x0C200D => {
                self.video.tmaps[1].write_reg(((addr - 0x0C2008) >> 1) as usize, data, mask);
            }
            0x0C2200..=0x0C2201 => {
                self.video.sprite_flag = (self.video.sprite_flag & !mask) | (data & mask);
            }
            0x0C2208..=0x0C2209 => {
                self.video.active_layers = (self.video.active_layers & !mask) | (data & mask);
            }
            0x0C2308..=0x0C2309 => self.write_screen_flag(data, mask),
            0x0CA000..=0x0CBFFF => {
                let slot = &mut self.video.objectram[((addr - 0x0CA000) >> 1) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x0D0000..=0x0D3FFF => {
                self.video.tmaps[1].write_vram(((addr - 0x0D0000) >> 1) as usize, data, mask);
            }
            0x0D8000..=0x0DB7FF => {
                self.video.write_palette(((addr >> 1) & 0x3FF) as usize, data, mask)
            }
            0x0E8000..=0x0EBFFF => {
                self.video.tmaps[0].write_vram(((addr - 0x0E8000) >> 1) as usize, data, mask);
            }
            0x0F8000..=0x0F8001 => {
                if (mask & 0x00FF) != 0 {
                    let cmd = (data & 0xFF) as u8;
                    let rom_len = self.oki1_bank_view.len();
                    if rom_len > 0 {
                        // Split borrow cleanly via local slice pointer replacement:
                        let view = std::mem::take(&mut self.oki1_bank_view);
                        self.oki[0].write(cmd, &view);
                        self.oki1_bank_view = view;
                    }
                }
            }
            0x100000..=0x100001 => self.peekaboo_prot_w(data, mask),
            0x1F0000..=0x1FFFFF => {
                let slot = &mut self.work_ram[((addr - 0x1F0000) >> 1) as usize];
                *slot = (*slot & !mask) | (data & mask);
            }
            _ => {}
        }
    }

    fn read_sound_68k_word(&mut self, addr: u32) -> u16 {
        let addr = addr & 0xFFFFF;
        let is_bc = matches!(self.cfg.system, SystemKind::SystemB | SystemKind::SystemC);
        match addr {
            0x00000..=0x3FFFF => read_be16(&self.audio_rom, addr as usize),
            0x40000..=0x40001 => self.soundlatch[0],
            0x60000..=0x60001 if is_bc => self.soundlatch[0],
            0x80000..=0x80003 => {
                let port = ((addr >> 1) & 1) as u8;
                let v = match self.cfg.sound {
                    SoundKind::M68kYm2203SingleOki | SoundKind::P47Bootleg => {
                        self.ym2203.read_port(port)
                    }
                    _ => self.ym2151.read_port(port),
                };
                u16::from(v)
            }
            0xA0000..=0xA0003 => {
                if self.cfg.sound == SoundKind::P47Bootleg || self.cfg.ignore_oki_status {
                    0
                } else {
                    u16::from(self.oki[0].read_status())
                }
            }
            0xC0000..=0xC0003 => {
                if matches!(self.cfg.sound, SoundKind::M68kYm2203SingleOki | SoundKind::P47Bootleg)
                    || self.cfg.ignore_oki_status
                {
                    0
                } else {
                    u16::from(self.oki[1].read_status())
                }
            }
            0xE0000..=0xFFFFF => read_be16(&self.audio_ram, (addr & 0xFFFF) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_sound_68k_word(&mut self, addr: u32, data: u16, mask: u16, is_byte: bool) {
        let addr = addr & 0xFFFFF;
        let is_bc = matches!(self.cfg.system, SystemKind::SystemB | SystemKind::SystemC);
        let byte_val = if is_byte && mask == 0xFF00 { (data >> 8) as u8 } else { data as u8 };
        match addr {
            0x40000..=0x40001 if is_bc => {
                self.soundlatch[1] = data;
            }
            0x60000..=0x60001 => {
                self.soundlatch[1] = data;
            }
            0x80000..=0x80003 => {
                let port = ((addr >> 1) & 1) as u8;
                match self.cfg.sound {
                    SoundKind::M68kYm2203SingleOki | SoundKind::P47Bootleg => {
                        self.ym2203.write_port(port, byte_val);
                    }
                    _ => {
                        self.ym2151.write_port(port, byte_val);
                    }
                }
            }
            0xA0000..=0xA0003 => {
                if self.cfg.sound != SoundKind::P47Bootleg {
                    self.oki[0].write(byte_val, &self.oki1_rom);
                }
            }
            0xC0000..=0xC0003 => {
                if self.cfg.sound == SoundKind::P47Bootleg {
                    if (addr & 2) == 0 {
                        self.soundlatch3 = byte_val;
                    }
                } else if self.cfg.sound != SoundKind::M68kYm2203SingleOki {
                    self.oki[1].write(byte_val, &self.oki2_rom);
                }
            }
            0xE0000..=0xFFFFF => {
                let idx = (addr & 0xFFFE) as usize;
                if idx + 1 < self.audio_ram.len() {
                    if (mask & 0xFF00) != 0 {
                        self.audio_ram[idx] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.audio_ram[idx + 1] = data as u8;
                    }
                }
            }
            _ => {}
        }
    }
}

/// Main 68000 bus adapter.
struct Main68kBus<'a> {
    state: &'a mut BoardState,
}

impl M68kBus for Main68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.state.read_main_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.state.read_main_word(addr & !1)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let (data, mask) =
            if (addr & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        self.state.write_main_word(addr & !1, data, mask, true);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.state.write_main_word(addr & !1, val, 0xFFFF, false);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        highest_irq_level(self.state.main_irq_mask)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.state.main_irq_mask &= !(1u8 << level);
        None
    }
}

/// Sound 68000 bus adapter (System A / B / C).
struct Sound68kBus<'a> {
    state: &'a mut BoardState,
}

impl M68kBus for Sound68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.state.read_sound_68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.state.read_sound_68k_word(addr & !1)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let (data, mask) =
            if (addr & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        self.state.write_sound_68k_word(addr & !1, data, mask, true);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.state.write_sound_68k_word(addr & !1, val, 0xFFFF, false);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        highest_irq_level(self.state.sound_irq_mask)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.state.sound_irq_mask &= !(1u8 << level);
        None
    }
}

/// System Z Z80 audio CPU bus adapter.
struct SystemZZ80Bus<'a> {
    state: &'a mut BoardState,
}

impl Z80Bus for SystemZZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3FFF => {
                let idx = usize::from(addr);
                if idx < self.state.audio_rom.len() { self.state.audio_rom[idx] } else { 0xFF }
            }
            0xC000..=0xC7FF => self.state.audio_ram[usize::from(addr - 0xC000)],
            0xE000 => (self.state.soundlatch[0] & 0xFF) as u8,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xC000..=0xC7FF).contains(&addr) {
            self.state.audio_ram[usize::from(addr - 0xC000)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if p <= 1 { self.state.ym2203.read_port(p) } else { 0xFF }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if p <= 1 {
            self.state.ym2203.write_port(p, val);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.state.ym2203.irq()
    }
}

/// `p47bl` extra Z80 ADPCM CPU bus adapter.
struct P47blZ80Bus<'a> {
    state: &'a mut BoardState,
}

impl Z80Bus for P47blZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let idx = usize::from(addr);
        if idx < self.state.extra_rom.len() { self.state.extra_rom[idx] } else { 0xFF }
    }

    fn write(&mut self, _addr: u16, _val: u8, _at: u64) {}

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 1 { self.state.soundlatch3 } else { 0xFF }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as usize;
        if p < 2 {
            let chip = &mut self.state.msm[p];
            chip.set_reset((val & 0x80) != 0);
            chip.write_data(val & 0x0F);
            let _ = chip.step_vck();
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.state.extra_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.state.extra_irq_pending = false;
        0xFF
    }
}

/// Returns the highest active 68000 interrupt level (`1..=7`), or `0` if none.
#[inline]
const fn highest_irq_level(mask: u8) -> u8 {
    let m = mask & 0xFE;
    if m == 0 { 0 } else { 7 - (m.leading_zeros() as u8) }
}

/// Encodes standard MegaSystem 1 player pad bits (`active-low`).
#[inline]
const fn encode_standard_pad(pad: ArcadePad, has_btn3: bool) -> u16 {
    let mut v = 0xFFFFu16;
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x0001;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x0002;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x0004;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x0008;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x0010;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x0020;
    }
    if has_btn3 && pad.has(ArcadePad::BTN3) {
        v &= !0x0040;
    }
    v
}

/// Complete Jaleco MegaSystem 1 board driver implementing [`ArcadeDriver`].
pub struct MegaSys1Board {
    desc: &'static RomSetDesc,
    state: BoardState,
    main_cpu: M68kCpu,
    sound_68k: Option<M68kCpu>,
    sound_z80: Option<Z80Cpu>,
    extra_z80: Option<Z80Cpu>,

    // Fractional cycle & sample accumulators.
    main_cyc_rem: f64,
    sound_cyc_rem: f64,
    extra_cyc_rem: f64,
    extra_irq_rem: f64,
    ym_clk_rem: f64,
    oki1_clk_rem: f64,
    oki2_clk_rem: f64,
    msm_clk_rem: f64,
    out_sample_rem: f64,

    // Scratch per-frame audio buffers (reused across frames, zero steady-state allocs).
    ym_stereo_buf: Vec<i16>,
    ym_mono_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,
    msm_buf: Vec<i16>,
    mixer: AudioMixer,
}

impl MegaSys1Board {
    /// Constructs a new MegaSystem 1 board instance from loaded ROM regions.
    ///
    /// # Errors
    /// Returns an error if the shortname has no MegaSystem 1 configuration or required regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let cfg = find_game_config(rom_set.desc.shortname).ok_or_else(|| {
            format!("no MegaSystem 1 configuration for '{}'", rom_set.desc.shortname)
        })?;

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        decode_main_rom(cfg.gatearray, &mut main_rom);
        match cfg.rom_patch {
            RomPatch::Lordofkbp => decrypt_lordofkbp_rom(&mut main_rom),
            RomPatch::Monkelf => patch_monkelf_rom(&mut main_rom),
            RomPatch::None => {}
        }

        let audio_rom = rom_set.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();
        let extra_rom = rom_set.region("extracpu").map(<[u8]>::to_vec).unwrap_or_default();
        let oki1_rom = rom_set.region("oki1").map(<[u8]>::to_vec).unwrap_or_default();
        let oki2_rom = rom_set.region("oki2").map(<[u8]>::to_vec).unwrap_or_default();

        let mut scroll1 = rom_set.region("scroll1").map(<[u8]>::to_vec).unwrap_or_default();
        let scroll2 = rom_set.region("scroll2").map(<[u8]>::to_vec).unwrap_or_default();
        let scroll3 = rom_set.region("scroll3").map(<[u8]>::to_vec).unwrap_or_default();
        let mut sprites = rom_set.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();
        let mut proms = rom_set.region("proms").map(<[u8]>::to_vec).unwrap_or_default();

        match cfg.gfx_unmangle {
            GfxUnmangle::Rodland => {
                unmangle_rodland_gfx(&mut scroll1);
                unmangle_rodland_gfx(&mut sprites);
            }
            GfxUnmangle::Jitsupro => {
                unmangle_jitsupro_gfx(&mut scroll1);
                unmangle_jitsupro_gfx(&mut sprites);
            }
            GfxUnmangle::Stdragona => {
                unmangle_stdragona_gfx(&mut scroll1);
                unmangle_stdragona_gfx(&mut sprites);
            }
            GfxUnmangle::None => {}
        }

        if cfg.rom_patch == RomPatch::Monkelf {
            unmangle_monkelf_prom(&mut proms);
        }

        let video = MegaSys1Video::new(
            cfg.system,
            &scroll1,
            &scroll2,
            &scroll3,
            &sprites,
            &proms,
            cfg.scroll1_8x8_factor,
        );

        let mut oki1_bank_view = if cfg.sound == SoundKind::DirectOkiBanked {
            let mut v = vec![0xFFu8; 0x40000];
            let fixed = oki1_rom.len().min(0x20000);
            v[..fixed].copy_from_slice(&oki1_rom[..fixed]);
            v
        } else {
            Vec::new()
        };
        if cfg.sound == SoundKind::DirectOkiBanked && oki1_rom.len() > 0x20000 {
            let len = (oki1_rom.len() - 0x20000).min(0x20000);
            oki1_bank_view[0x20000..0x20000 + len]
                .copy_from_slice(&oki1_rom[0x20000..0x20000 + len]);
        }

        let audio_ram_len = match cfg.sound {
            SoundKind::Z80Ym2203 => 0x800,
            SoundKind::M68kYm2151DualOki4M
            | SoundKind::M68kYm2151DualOki2M
            | SoundKind::M68kYm2203SingleOki
            | SoundKind::P47Bootleg => 0x10000,
            SoundKind::DirectOkiBanked | SoundKind::None => 0,
        };

        let mut msm0 = Msm5205::new();
        msm0.set_bit_width(BitWidth::Bit4);
        msm0.set_s1_s2(true, true);
        let mut msm1 = Msm5205::new();
        msm1.set_bit_width(BitWidth::Bit4);
        msm1.set_s1_s2(true, true);

        let state = BoardState {
            cfg,
            driver_config: *config,
            main_rom,
            audio_rom,
            extra_rom,
            oki1_rom,
            oki2_rom,
            oki1_bank_view,
            oki1_bank: 0,
            work_ram: vec![0; 0x8000],
            audio_ram: vec![0; audio_ram_len],
            video,
            gatearray: GateArray::new(cfg.gatearray),
            soundlatch: [0; 2],
            soundlatch3: 0,
            audio_reset: false,
            audio_reset_pending: false,
            main_irq_mask: 0,
            sound_irq_mask: 0,
            extra_irq_pending: false,
            ym2151: Ym2151::new(),
            ym2151_prev_irq: false,
            ym2203: Ym2203::new(),
            ym2203_prev_irq: false,
            oki: [Oki6295::new(true), Oki6295::new(true)],
            msm: [msm0, msm1],
            ip_latched: 0x0006,
            peekaboo_prot: 0,
            port_system: 0xFFFF,
            port_p1: 0xFFFF,
            port_p2: 0xFFFF,
            port_dsw1: 0xFFFF,
            port_dsw2: 0xFFFF,
            port_dsw16: 0xFFFF,
            paddle_pos: [0x80, 0x80],
        };

        let sound_68k = match cfg.sound {
            SoundKind::M68kYm2151DualOki4M
            | SoundKind::M68kYm2151DualOki2M
            | SoundKind::M68kYm2203SingleOki
            | SoundKind::P47Bootleg => Some(M68kCpu::new()),
            SoundKind::Z80Ym2203 | SoundKind::DirectOkiBanked | SoundKind::None => None,
        };
        let sound_z80 = (cfg.sound == SoundKind::Z80Ym2203).then(Z80Cpu::new);
        let extra_z80 = (cfg.sound == SoundKind::P47Bootleg).then(Z80Cpu::new);

        let mut board = Self {
            desc: rom_set.desc,
            state,
            main_cpu: M68kCpu::new(),
            sound_68k,
            sound_z80,
            extra_z80,
            main_cyc_rem: 0.0,
            sound_cyc_rem: 0.0,
            extra_cyc_rem: 0.0,
            extra_irq_rem: 0.0,
            ym_clk_rem: 0.0,
            oki1_clk_rem: 0.0,
            oki2_clk_rem: 0.0,
            msm_clk_rem: 0.0,
            out_sample_rem: 0.0,
            ym_stereo_buf: Vec::with_capacity(2048),
            ym_mono_buf: Vec::with_capacity(1024),
            oki1_buf: Vec::with_capacity(1024),
            oki2_buf: Vec::with_capacity(1024),
            msm_buf: Vec::with_capacity(256),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        board.reset();
        Ok(board)
    }

    /// Triggers per-scanline interrupts and VBlank sprite latching.
    fn trigger_scanline_events(&mut self, scanline: u32) {
        match self.state.cfg.irq {
            IrqKind::Base => {
                if scanline == 240 {
                    self.state.main_irq_mask |= 1 << 2;
                }
                if scanline == 96 {
                    self.state.main_irq_mask |= 1 << 1;
                }
                if scanline == 16 {
                    self.state.main_irq_mask |= 1 << 3;
                }
            }
            IrqKind::Iganinju => {
                if scanline == 240 && self.state.work_ram[0] != 0 {
                    self.state.main_irq_mask |= 1 << 2;
                }
            }
            IrqKind::Bc | IrqKind::BcIoMcu => {
                if scanline == 240 {
                    self.state.main_irq_mask |= 1 << 4;
                }
                if scanline == 96 {
                    self.state.main_irq_mask |= 1 << 1;
                }
                if scanline == 16 {
                    self.state.main_irq_mask |= 1 << 2;
                }
            }
            IrqKind::Bbl => {
                if scanline == 240 {
                    self.state.main_irq_mask |= 1 << 4;
                }
                if scanline == 128 {
                    self.state.main_irq_mask |= 1 << 1;
                }
                if scanline == 0 {
                    self.state.main_irq_mask |= 1 << 2;
                }
            }
            IrqKind::SystemD => {
                if scanline == 240 {
                    self.state.main_irq_mask |= 1 << 2;
                }
            }
        }

        if scanline == 240 {
            self.state.video.latch_vblank_sprites(&self.state.work_ram);
        }
    }

    /// Runs one sub-scanline slice across all CPUs and sound chips.
    #[allow(clippy::too_many_arguments)]
    fn run_slice(
        &mut self,
        main_target: u64,
        sound_cyc: f64,
        extra_cyc: f64,
        ym_clks: f64,
        oki1_clks: f64,
        oki2_clks: f64,
        msm_samples: f64,
        render_audio: bool,
    ) {
        // 1. Step main 68000.
        if self.main_cpu.cycles() < main_target {
            let mut bus = Main68kBus { state: &mut self.state };
            crate::trace::run_m68k(&mut self.main_cpu, &mut bus, main_target, |_| true);
        }

        // Handle sound CPU reset transitions written via screen_flag bit 4.
        if self.state.audio_reset_pending {
            self.state.audio_reset_pending = false;
            if let Some(ref mut scpu) = self.sound_68k {
                let mut sbus = Sound68kBus { state: &mut self.state };
                scpu.reset(&mut sbus);
            }
            if let Some(ref mut z80) = self.sound_z80 {
                z80.reset();
            }
        }

        // 3. Step sound chips & latch FM timer IRQs.
        self.step_sound_chips(ym_clks, oki1_clks, oki2_clks, msm_samples, render_audio);

        // 4. Step sound CPU (when not held in reset).
        if !self.state.audio_reset {
            if let Some(ref mut scpu) = self.sound_68k {
                self.sound_cyc_rem += sound_cyc;
                let s_budget = self.sound_cyc_rem as u64;
                if s_budget > 0 {
                    self.sound_cyc_rem -= s_budget as f64;
                    let target = scpu.cycles() + s_budget;
                    let mut sbus = Sound68kBus { state: &mut self.state };
                    scpu.run(&mut sbus, target);
                }
            } else if let Some(ref mut z80) = self.sound_z80 {
                self.sound_cyc_rem += sound_cyc;
                let s_budget = self.sound_cyc_rem as u64;
                if s_budget > 0 {
                    self.sound_cyc_rem -= s_budget as f64;
                    let target = z80.cycles() + s_budget;
                    let mut zbus = SystemZZ80Bus { state: &mut self.state };
                    z80.run(&mut zbus, target);
                }
            }

            if let Some(ref mut ez80) = self.extra_z80 {
                self.extra_irq_rem += msm_samples;
                while self.extra_irq_rem >= 1.0 {
                    self.extra_irq_rem -= 1.0;
                    self.state.extra_irq_pending = true;
                }
                self.extra_cyc_rem += extra_cyc;
                let e_budget = self.extra_cyc_rem as u64;
                if e_budget > 0 {
                    self.extra_cyc_rem -= e_budget as f64;
                    let target = ez80.cycles() + e_budget;
                    let mut ebus = P47blZ80Bus { state: &mut self.state };
                    ez80.run(&mut ebus, target);
                }
            }
        }
    }

    fn step_sound_chips(
        &mut self,
        ym_clks: f64,
        oki1_clks: f64,
        oki2_clks: f64,
        msm_samples: f64,
        render_audio: bool,
    ) {
        match self.state.cfg.sound {
            SoundKind::M68kYm2151DualOki4M | SoundKind::M68kYm2151DualOki2M => {
                self.ym_clk_rem += ym_clks;
                let div = f64::from(YM2151_DIV);
                let steps = (self.ym_clk_rem / div) as u32;
                self.ym_clk_rem -= f64::from(steps) * div;
                if render_audio {
                    for _ in 0..steps {
                        let (l, r) = self.state.ym2151.step_sample();
                        self.ym_stereo_buf.push(l);
                        self.ym_stereo_buf.push(r);
                        let irq = self.state.ym2151.irq();
                        if irq && !self.state.ym2151_prev_irq {
                            self.state.sound_irq_mask |= 1 << 4;
                        }
                        self.state.ym2151_prev_irq = irq;
                    }
                } else {
                    for _ in 0..steps {
                        self.state.ym2151.step_timers_only(1);
                        let irq = self.state.ym2151.irq();
                        if irq && !self.state.ym2151_prev_irq {
                            self.state.sound_irq_mask |= 1 << 4;
                        }
                        self.state.ym2151_prev_irq = irq;
                    }
                }

                self.step_oki(0, oki1_clks, render_audio);
                self.step_oki(1, oki2_clks, render_audio);
            }
            SoundKind::Z80Ym2203 | SoundKind::M68kYm2203SingleOki | SoundKind::P47Bootleg => {
                self.ym_clk_rem += ym_clks;
                let div = f64::from(self.state.ym2203.clocks_per_sample());
                let steps = (self.ym_clk_rem / div) as u32;
                self.ym_clk_rem -= f64::from(steps) * div;
                let is_68k_snd = self.state.cfg.sound != SoundKind::Z80Ym2203;
                if render_audio {
                    for _ in 0..steps {
                        let s = half(
                            self.state
                                .ym2203
                                .step_sample_mixed(route(0.50, YM2203_FM), route(0.50, YM2203_SSG)),
                        );
                        self.ym_mono_buf.push(s);
                        let irq = self.state.ym2203.irq();
                        if is_68k_snd && irq && !self.state.ym2203_prev_irq {
                            self.state.sound_irq_mask |= 1 << 4;
                        }
                        self.state.ym2203_prev_irq = irq;
                    }
                } else {
                    for _ in 0..steps {
                        self.state.ym2203.step_timers_only(1);
                        let irq = self.state.ym2203.irq();
                        if is_68k_snd && irq && !self.state.ym2203_prev_irq {
                            self.state.sound_irq_mask |= 1 << 4;
                        }
                        self.state.ym2203_prev_irq = irq;
                    }
                }

                if self.state.cfg.sound == SoundKind::M68kYm2203SingleOki {
                    self.step_oki(0, oki1_clks, render_audio);
                } else if self.state.cfg.sound == SoundKind::P47Bootleg {
                    self.msm_clk_rem += msm_samples;
                    let n = self.msm_clk_rem as u32;
                    self.msm_clk_rem -= f64::from(n);
                    if render_audio {
                        let s0 = i32::from(self.state.msm[0].output());
                        let s1 = i32::from(self.state.msm[1].output());
                        let mix = ((s0 + s1) >> 1).clamp(-32768, 32767) as i16;
                        for _ in 0..n {
                            self.msm_buf.push(mix);
                        }
                    }
                }
            }
            SoundKind::DirectOkiBanked => {
                self.step_oki(0, oki1_clks, render_audio);
            }
            SoundKind::None => {}
        }
    }

    fn step_oki(&mut self, chip: usize, clks: f64, render_audio: bool) {
        let div = f64::from(self.state.oki[chip].clocks_per_sample());
        let rem = if chip == 0 { &mut self.oki1_clk_rem } else { &mut self.oki2_clk_rem };
        *rem += clks;
        let steps = (*rem / div) as u32;
        *rem -= f64::from(steps) * div;
        if steps == 0 {
            return;
        }
        let buf = if chip == 0 { &mut self.oki1_buf } else { &mut self.oki2_buf };
        if chip == 0 {
            let rom_is_banked = self.state.cfg.sound == SoundKind::DirectOkiBanked;
            for _ in 0..steps {
                let s = if rom_is_banked {
                    self.state.oki[0].step_sample(&self.state.oki1_bank_view)
                } else {
                    self.state.oki[0].step_sample(&self.state.oki1_rom)
                };
                if render_audio {
                    buf.push(s);
                }
            }
        } else {
            for _ in 0..steps {
                let s = self.state.oki[1].step_sample(&self.state.oki2_rom);
                if render_audio {
                    buf.push(s);
                }
            }
        }
    }
}

impl ArcadeDriver for MegaSys1Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sys = match self.state.cfg.system {
            SystemKind::SystemZ => "MegaSystem 1-Z (68000 + Z80 + YM2203)",
            SystemKind::SystemA => "MegaSystem 1-A (2x 68000 + YM2151 + 2x OKI6295)",
            SystemKind::SystemB => "MegaSystem 1-B (2x 68000 + TMP91640 + YM2151 + 2x OKI6295)",
            SystemKind::SystemC => "MegaSystem 1-C (2x 68000 + TMP91640 + YM2151 + 2x OKI6295)",
            SystemKind::SystemD => "MegaSystem 1-D (68000 + Banked OKI6295)",
        };
        format!("{sys} [{}]", self.desc.shortname)
    }

    fn reset(&mut self) {
        self.state.work_ram.fill(0);
        self.state.audio_ram.fill(0);
        self.state.video.reset();
        self.state.gatearray.reset();
        self.state.soundlatch = [0; 2];
        self.state.soundlatch3 = 0;
        self.state.audio_reset = false;
        self.state.audio_reset_pending = false;
        self.state.main_irq_mask = 0;
        self.state.sound_irq_mask = 0;
        self.state.extra_irq_pending = false;
        self.state.ym2151.reset();
        self.state.ym2151_prev_irq = false;
        self.state.ym2203.reset();
        self.state.ym2203_prev_irq = false;
        self.state.oki[0].reset();
        self.state.oki[1].reset();
        self.state.msm[0].reset();
        self.state.msm[1].reset();
        self.state.ip_latched = 0x0006;
        self.state.peekaboo_prot = 0;
        self.state.paddle_pos = [0x80, 0x80];
        if self.state.cfg.sound == SoundKind::DirectOkiBanked {
            self.state.refresh_peekaboo_oki_bank(0);
        }

        {
            let mut bus = Main68kBus { state: &mut self.state };
            crate::m68k::reset(&mut self.main_cpu, &mut bus);
        }
        if let Some(ref mut scpu) = self.sound_68k {
            let mut sbus = Sound68kBus { state: &mut self.state };
            scpu.reset(&mut sbus);
        }
        if let Some(ref mut z80) = self.sound_z80 {
            z80.reset();
        }
        if let Some(ref mut ez80) = self.extra_z80 {
            ez80.reset();
        }

        self.main_cyc_rem = 0.0;
        self.sound_cyc_rem = 0.0;
        self.extra_cyc_rem = 0.0;
        self.extra_irq_rem = 0.0;
        self.ym_clk_rem = 0.0;
        self.oki1_clk_rem = 0.0;
        self.oki2_clk_rem = 0.0;
        self.msm_clk_rem = 0.0;
        self.out_sample_rem = 0.0;
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input);

        self.ym_stereo_buf.clear();
        self.ym_mono_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();
        self.msm_buf.clear();

        let total_lines = self.state.cfg.total_scanlines();
        let refresh = self.state.cfg.refresh_hz();
        let total_slices = f64::from(total_lines * SLICES_PER_SCANLINE);
        let speed_scale =
            f64::from(self.state.driver_config.cpu_speed_percent.clamp(25, 400)) / 100.0;

        // Frames on the 68000's clock from VBLANK (line 240), as MAME's screen (`crate::frame`);
        // its scanline timer first fires at line 0 after power on.
        let (start, end) = crate::frame::bounds_rate(
            self.main_cpu.cycles(),
            (self.state.cfg.effective_main_clock() as f64 * speed_scale).round() as u64,
            (refresh * 10_000.0).round() as u64,
            10_000,
        );
        let frame_cycles = end - (start + 1) as u64;
        let slices = u64::from(total_lines * SLICES_PER_SCANLINE);
        let mut slice = 0u64;

        let (sound_clk_hz, ym_clk_hz, oki1_clk_hz, oki2_clk_hz, extra_clk_hz) =
            match self.state.cfg.sound {
                SoundKind::Z80Ym2203 => (SYS_Z_Z80_CLOCK_HZ, 1_500_000u64, 0u64, 0u64, 0u64),
                SoundKind::M68kYm2151DualOki4M => {
                    (SOUND_68K_CLOCK_HZ, YM2151_CLOCK_HZ, OKI_CLOCK_4M_HZ, OKI_CLOCK_4M_HZ, 0)
                }
                SoundKind::M68kYm2151DualOki2M => {
                    (SOUND_68K_CLOCK_HZ, YM2151_CLOCK_HZ, OKI_CLOCK_2M_HZ, OKI_CLOCK_2M_HZ, 0)
                }
                SoundKind::M68kYm2203SingleOki => {
                    (SOUND_68K_CLOCK_HZ, YM2151_CLOCK_HZ, OKI_CLOCK_4M_HZ, 0, 0)
                }
                SoundKind::P47Bootleg => (P47BL_SOUND_68K_CLOCK_HZ, 3_600_000, 0, 0, 3_600_000),
                SoundKind::DirectOkiBanked => (0, 0, OKI_CLOCK_2M_HZ, 0, 0),
                SoundKind::None => (0, 0, 0, 0, 0),
            };

        let sound_cyc_slice = (sound_clk_hz as f64) / (refresh * total_slices);
        let extra_cyc_slice = (extra_clk_hz as f64) / (refresh * total_slices);
        let ym_clk_slice = (ym_clk_hz as f64) / (refresh * total_slices);
        let oki1_clk_slice = (oki1_clk_hz as f64) / (refresh * total_slices);
        let oki2_clk_slice = (oki2_clk_hz as f64) / (refresh * total_slices);
        let msm_samples_slice = if self.state.cfg.sound == SoundKind::P47Bootleg {
            8_000.0 / (refresh * total_slices)
        } else {
            0.0
        };

        for i in 0..total_lines {
            let scanline = (VIS_MAX_Y as u32 + i) % total_lines;
            if start >= 0 || scanline < VIS_MAX_Y as u32 {
                self.trigger_scanline_events(scanline);
            }

            for _ in 0..SLICES_PER_SCANLINE {
                slice += 1;
                let main_target = if slice == slices {
                    end
                } else {
                    crate::frame::at(start, frame_cycles * slice / slices)
                };
                self.run_slice(
                    main_target,
                    sound_cyc_slice,
                    extra_cyc_slice,
                    ym_clk_slice,
                    oki1_clk_slice,
                    oki2_clk_slice,
                    msm_samples_slice,
                    render_audio,
                );
            }

            if render_video {
                let y = scanline as usize;
                if (VIS_MIN_Y..VIS_MAX_Y).contains(&y) {
                    self.state.video.render_scanline(y);
                }
                if y + 1 == VIS_MAX_Y {
                    self.state.video.finish_frame_sprites(&self.state.work_ram);
                }
            }
        }

        self.out_sample_rem += f64::from(DEFAULT_SAMPLE_RATE) / refresh;
        let out_frames = self.out_sample_rem as usize;
        self.out_sample_rem -= out_frames as f64;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            match self.state.cfg.sound {
                SoundKind::M68kYm2151DualOki4M | SoundKind::M68kYm2151DualOki2M => {
                    self.mixer.mix_resampled_stereo(&self.ym_stereo_buf, route(0.80, YM2151));
                    self.mixer.mix_resampled_mono(&self.oki1_buf, route(0.30, MSM6295));
                    self.mixer.mix_resampled_mono(&self.oki2_buf, route(0.30, MSM6295));
                }
                SoundKind::Z80Ym2203 => {
                    self.mixer.mix_resampled_mono(&self.ym_mono_buf, DOUBLE);
                }
                SoundKind::M68kYm2203SingleOki => {
                    self.mixer.mix_resampled_mono(&self.ym_mono_buf, DOUBLE);
                    self.mixer.mix_resampled_mono(&self.oki1_buf, route(0.30, MSM6295));
                }
                SoundKind::P47Bootleg => {
                    self.mixer.mix_resampled_mono(&self.ym_mono_buf, DOUBLE);
                    self.mixer.mix_resampled_mono(&self.msm_buf, route(0.50, MSM5205 * 2.0));
                }
                SoundKind::DirectOkiBanked => {
                    self.mixer.mix_resampled_mono(&self.oki1_buf, route(1.0, MSM6295));
                }
                SoundKind::None => {}
            }
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.state.video.fb.width(),
            height: self.state.video.fb.height(),
            rgba: self.state.video.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MS1B", 1, |io, _| {
            self.main_cpu.state(io);
            if let Some(ref mut scpu) = self.sound_68k {
                scpu.state(io);
            }
            if let Some(ref mut z80) = self.sound_z80 {
                z80.state(io);
            }
            if let Some(ref mut ez80) = self.extra_z80 {
                ez80.state(io);
            }
            self.state.work_ram.state(io);
            self.state.audio_ram.state(io);
            self.state.video.state(io);
            self.state.gatearray.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch3.state(io);
            self.state.audio_reset.state(io);
            self.state.audio_reset_pending.state(io);
            self.state.main_irq_mask.state(io);
            self.state.sound_irq_mask.state(io);
            self.state.extra_irq_pending.state(io);
            self.state.ym2151.state(io);
            self.state.ym2151_prev_irq.state(io);
            self.state.ym2203.state(io);
            self.state.ym2203_prev_irq.state(io);
            self.state.oki[0].state(io);
            self.state.oki[1].state(io);
            self.state.msm[0].state(io);
            self.state.msm[1].state(io);
            self.state.oki1_bank.state(io);
            self.state.ip_latched.state(io);
            self.state.peekaboo_prot.state(io);
            self.state.paddle_pos.state(io);

            self.main_cyc_rem.state(io);
            self.sound_cyc_rem.state(io);
            self.extra_cyc_rem.state(io);
            self.extra_irq_rem.state(io);
            self.ym_clk_rem.state(io);
            self.oki1_clk_rem.state(io);
            self.oki2_clk_rem.state(io);
            self.msm_clk_rem.state(io);
            self.out_sample_rem.state(io);
            self.mixer.state(io);

            if io.loading() && self.state.cfg.sound == SoundKind::DirectOkiBanked {
                let bank = self.state.oki1_bank;
                self.state.refresh_peekaboo_oki_bank(bank);
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.state.work_ram)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};
    use forge_state::StateIo;

    use super::*;

    #[test]
    fn megasys1_manifests_and_configs_complete_and_unique() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 55, "expected 55 MegaSystem 1 ROM sets");
        let parents = sets.iter().filter(|s| !s.is_clone()).count();
        let clones = sets.iter().filter(|s| s.is_clone()).count();
        assert_eq!(parents, 21);
        assert_eq!(clones, 34);

        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname: {}", s.shortname);
            assert_eq!(s.driver_id, DRIVER_ID);
            assert!(
                find_game_config(s.shortname).is_some(),
                "missing GameConfig for {}",
                s.shortname
            );
        }
        assert_eq!(config::GAME_CONFIGS.len(), 55);
    }

    #[test]
    fn gatearray_handshake_and_savestate_roundtrip() {
        let mut ga = GateArray::new(gatearray::GateArrayKind::D65006);
        assert_eq!(ga.read_overlay_word(0xCF80), None);
        ga.write_word(0x23FF0, 0x0000, 0xFFFF);
        ga.write_word(0x23FF2, 0x0055, 0xFFFF);
        ga.write_word(0x23FF4, 0x00AA, 0xFFFF);
        ga.write_word(0x23FF6, 0x00FF, 0xFFFF);
        ga.write_word(0x23FF8, 0x033E, 0xFFFF);
        assert_eq!(ga.read_overlay_word(0xCF80), Some(0x835D));
        assert_eq!(ga.read_overlay_word(0xCFBE), Some(0x835D));
        assert_eq!(ga.read_overlay_word(0xCFC0), None);

        let mut save = StateIo::save();
        ga.state(&mut save);
        let bytes = save.into_bytes();

        ga.reset();
        assert_eq!(ga.read_overlay_word(0xCF80), None);
        let mut load = StateIo::load(bytes);
        ga.state(&mut load);
        assert!(load.failed().is_none());
        assert_eq!(ga.read_overlay_word(0xCF80), Some(0x835D));
    }

    #[test]
    fn synthetic_p47_savestate_roundtrip() {
        let desc = rom_sets().into_iter().find(|s| s.shortname == "p47").unwrap();
        // Build minimal synthetic ROMs matching p47 region filenames.
        let mut files: Vec<(&str, Vec<u8>)> = Vec::new();
        let mut seen_names = HashSet::new();
        for reg in desc.regions {
            for e in reg.entries {
                if !e.name.is_empty() && seen_names.insert(e.name) {
                    let mut buf = vec![0u8; e.size];
                    if reg.name == "maincpu" || reg.name == "audiocpu" {
                        // Valid initial SP (0x000F1000) and PC (0x00000100) + BRA.S -2 loop at 0x100.
                        if e.offset == 0 {
                            // Even bytes: SP = 00 0F 10 00, PC = 00 00 01 00; 0x100: 0x60FE
                            buf[0] = 0x00;
                            buf[1] = 0x10;
                            buf[2] = 0x00;
                            buf[3] = 0x01;
                            buf[0x80] = 0x60;
                        } else if e.offset == 1 {
                            buf[0] = 0x0F;
                            buf[1] = 0x00;
                            buf[2] = 0x00;
                            buf[3] = 0x00;
                            buf[0x80] = 0xFE;
                        }
                    }
                    files.push((e.name, buf));
                }
            }
        }
        let pairs: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
        let zip = build_stored_zip(&pairs);
        let loaded = load_rom_set(desc, &zip, &EmptyRomSource).unwrap();
        let mut board = MegaSys1Board::new(&loaded, &DriverConfig::default()).unwrap();

        let inp = FrameInput::default();
        for _ in 0..4 {
            board.step_frame(&inp, true, true);
        }
        let mut save = StateIo::save();
        board.state(&mut save);
        let saved = save.into_bytes();

        board.step_frame(&inp, true, true);
        let expected_px = board.video_frame().rgba.to_vec();
        let expected_aud = board.audio_samples().to_vec();

        let mut load = StateIo::load(saved);
        board.state(&mut load);
        assert!(load.failed().is_none());

        board.step_frame(&inp, true, true);
        assert_eq!(board.video_frame().rgba, expected_px.as_slice());
        assert_eq!(board.audio_samples(), expected_aud.as_slice());
    }
}
