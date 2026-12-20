//! Capcom CPS-1 single-board bootleg drivers:
//! - `cps1bl_5205` (`cps1bl_5205.cpp`: 13 sets, Playmark single-board CPS-1 bootlegs with
//!   MC68000 12 MHz + Z80 3.75 MHz + YM2151 + 2x OKI MSM5205 via LS157 nibble muxes)
//! - `fcrash` (`fcrash.cpp`: 11 sets, Final Crash / Carrier Air Wing bootlegs with 2x YM2203 +
//!   2x MSM5205, plus single-board YM2151 + OKI6295 bootlegs: `kodb`, `mtwinsb`, `sgyxz`,
//!   `wofabl`, `wofr1bl`, `varthb`).
//!
//! Derived from audited MAME `mame0289` (`src/mame/capcom/cps1bl_5205.cpp`, `fcrash.cpp`,
//! `fcrash.h`, `cps1_v.cpp`, BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, MSM6295, YM2151, YM2203_FM, YM2203_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_msm5205::{BitWidth, Msm5205};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::cps1::config::{
    BoardVariant, GameConfig, GfxMapper, GfxRange, InputLayout, KabukiKey, SpecialInit,
    find_game_config, gfx_type,
};
use crate::cps1::eeprom::Eeprom93c46;
use crate::cps1::video::{
    Cps1Video, GFXRAM_WORDS, PALETTE_ENTRIES, SCREEN_HEIGHT, SCREEN_WIDTH, cps_a,
    decode_cps1_color, decode_gfx_chunky,
};

use super::gfx::{write_be_word_masked, write_u16_masked};
use super::manifests::find_rom_layout;
use super::rom_unpack::{require_unpacked, unpack_named};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver ID for `cps1bl_5205.cpp` bootlegs (13 sets).
pub const BL5205_DRIVER_ID: &str = "cps1bl_5205";
/// Driver ID for `fcrash.cpp` bootlegs (11 sets).
pub const FCRASH_DRIVER_ID: &str = "fcrash";

const MASTER_CLOCK_HZ: u64 = 16_000_000;
const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_SCANLINE: u32 = 240;
const MASTER_CYCLES_PER_LINE: u64 = 1024;
const MASTER_CYCLES_PER_FRAME: u64 = (SCANLINES_PER_FRAME as u64) * MASTER_CYCLES_PER_LINE;
const OKI_CLOCK_HZ: u64 = 1_000_000;

/// Registry constructor for `cps1bl_5205` and `fcrash` boards.
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cps1BootlegBoard::new(rom_set, config)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BootlegKind {
    // cps1bl_5205.cpp
    CaptcommB2,
    KnightsB,
    KnightsB3,
    Sf2B,
    Sf2B2,
    Sf2Ceb,
    Sf2CebSwapped,
    Sf2Mdt,
    Sf2Mdta,
    Sf2Mdtb,
    // fcrash.cpp
    Fcrash,
    CawingBl,
    KodB,
    MtwinsB,
    Sgyxz,
    WofaBl,
    WofR1Bl,
    VarthB,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundHw {
    /// Z80 3.75 MHz + YM2151 3.75 MHz + 2x MSM5205 400 kHz via LS157 nibble muxes.
    Ym2151Dual5205Mux,
    /// Z80 4 MHz + 2x YM2203 4 MHz + 2x MSM5205 375 kHz (Final Crash / Carrier Air Wing).
    DualYm2203Dual5205,
    /// Z80 3.58 MHz + YM2151 3.58 MHz + OKI6295 1 MHz (`kodb` memory map).
    KodBYm2151Oki,
    /// Z80 3.58 MHz + YM2151 3.58 MHz + OKI6295 1 MHz (`sgyxz` standard CPS-1 sound map).
    StdYm2151Oki,
}

impl BootlegKind {
    fn from_shortname(name: &str) -> Self {
        match name {
            "captcommb2" => Self::CaptcommB2,
            "knightsb" => Self::KnightsB,
            "knightsb3" => Self::KnightsB3,
            "sf2b" => Self::Sf2B,
            "sf2b2" => Self::Sf2B2,
            "sf2ceb" | "sf2ceb5" => Self::Sf2Ceb,
            "sf2ceb2" | "sf2ceb3" | "sf2ceb4" => Self::Sf2CebSwapped,
            "sf2mdt" => Self::Sf2Mdt,
            "sf2mdta" => Self::Sf2Mdta,
            "sf2mdtb" => Self::Sf2Mdtb,
            "cawingbl" | "cawingb2" => Self::CawingBl,
            "kodb" => Self::KodB,
            "mtwinsb" => Self::MtwinsB,
            "sgyxz" => Self::Sgyxz,
            "wofabl" => Self::WofaBl,
            "wofr1bl" => Self::WofR1Bl,
            "varthb" => Self::VarthB,
            _ => Self::Fcrash,
        }
    }

    const fn sound_hw(self) -> SoundHw {
        match self {
            Self::CaptcommB2
            | Self::KnightsB
            | Self::KnightsB3
            | Self::Sf2B
            | Self::Sf2B2
            | Self::Sf2Ceb
            | Self::Sf2CebSwapped
            | Self::Sf2Mdt
            | Self::Sf2Mdta
            | Self::Sf2Mdtb => SoundHw::Ym2151Dual5205Mux,
            Self::Fcrash | Self::CawingBl => SoundHw::DualYm2203Dual5205,
            Self::KodB => SoundHw::KodBYm2151Oki,
            Self::MtwinsB | Self::Sgyxz | Self::WofaBl | Self::WofR1Bl | Self::VarthB => {
                SoundHw::StdYm2151Oki
            }
        }
    }

    const fn m68k_clock_hz(self) -> u64 {
        match self {
            Self::Fcrash | Self::CawingBl | Self::KodB | Self::MtwinsB => 10_000_000,
            _ => 12_000_000,
        }
    }

    const fn z80_clock_hz(self) -> u64 {
        match self.sound_hw() {
            SoundHw::Ym2151Dual5205Mux => 3_750_000,
            SoundHw::DualYm2203Dual5205 => 4_000_000,
            SoundHw::KodBYm2151Oki | SoundHw::StdYm2151Oki => 3_579_545,
        }
    }

    const fn vblank_irq_level(self) -> u8 {
        match self {
            Self::Sf2B
            | Self::Sf2B2
            | Self::Sf2Ceb
            | Self::Sf2CebSwapped
            | Self::Sf2Mdt
            | Self::Sf2Mdta
            | Self::Sf2Mdtb => 4,
            Self::CawingBl => 6,
            _ => 2,
        }
    }

    const fn no_brightness(self) -> bool {
        matches!(self, Self::Sgyxz | Self::WofaBl | Self::WofR1Bl)
    }

    const fn uses_captcommb2_sprites(self) -> bool {
        matches!(self, Self::CaptcommB2 | Self::KnightsB | Self::KnightsB3)
    }

    const fn has_separate_spriteram(self) -> bool {
        matches!(
            self,
            Self::CaptcommB2
                | Self::KnightsB
                | Self::KnightsB3
                | Self::Sf2B
                | Self::Sf2B2
                | Self::Sf2Ceb
                | Self::Sf2CebSwapped
                | Self::Sf2Mdt
                | Self::Sf2Mdta
                | Self::Sf2Mdtb
                | Self::KodB
                | Self::MtwinsB
                | Self::WofR1Bl
                | Self::VarthB
        )
    }

    const fn has_extra_wram(self) -> bool {
        matches!(self, Self::Sf2Ceb | Self::Sf2Mdt | Self::Sf2Mdta)
    }

    const fn has_eeprom(self) -> bool {
        matches!(self, Self::WofR1Bl)
    }

    const fn audio_bank_mask(self) -> u8 {
        match self {
            Self::CaptcommB2 | Self::KnightsB | Self::KnightsB3 => 0x0F,
            Self::Sf2B
            | Self::Sf2B2
            | Self::Sf2Ceb
            | Self::Sf2CebSwapped
            | Self::Sf2Mdt
            | Self::Sf2Mdta
            | Self::Sf2Mdtb
            | Self::Fcrash
            | Self::CawingBl
            | Self::MtwinsB => 0x07,
            _ => 0x01,
        }
    }
}

/// Identity pass-through mapper for bootlegs without a B-board PAL (matches MAME `mapper_cps2` wrap).
static IDENTITY_RANGES: &[GfxRange] = &[GfxRange {
    layer_mask: gfx_type::SPRITES | gfx_type::SCROLL1 | gfx_type::SCROLL2 | gfx_type::SCROLL3,
    start: 0x00000,
    end: 0x3FFFF,
    bank: 0,
}];

const MAPPER_IDENTITY: GfxMapper =
    GfxMapper { bank_sizes: [0x40000, 0, 0, 0], ranges: IDENTITY_RANGES };

fn build_bootleg_video_cfg(kind: BootlegKind, shortname: &str) -> GameConfig {
    let base = match kind {
        BootlegKind::CaptcommB2 => find_game_config("captcomm"),
        BootlegKind::KnightsB3 => find_game_config("knights"),
        BootlegKind::Sf2B | BootlegKind::Sf2B2 => find_game_config("sf2eb"),
        BootlegKind::Sf2Ceb
        | BootlegKind::Sf2CebSwapped
        | BootlegKind::Sf2Mdt
        | BootlegKind::Sf2Mdta
        | BootlegKind::Sf2Mdtb => find_game_config("sf2ce"),
        BootlegKind::CawingBl if shortname == "cawingbl" => find_game_config("cawing"),
        BootlegKind::KodB => find_game_config("kod"),
        BootlegKind::WofR1Bl => find_game_config("wof"),
        BootlegKind::VarthB => find_game_config("varth"),
        _ => None,
    };
    let mut cfg = base.copied().unwrap_or_else(|| *find_game_config("ffight").expect("ffight"));
    if base.is_none() {
        cfg.mapper = &MAPPER_IDENTITY;
    }
    if kind == BootlegKind::VarthB {
        cfg.bootleg_kludge = 0x0F;
        cfg.variant = BoardVariant::Std12MHz;
    }
    cfg.kabuki = KabukiKey::None;
    cfg.special = SpecialInit::None;
    cfg.input_layout = match kind {
        BootlegKind::CaptcommB2 => InputLayout::Players4,
        BootlegKind::KnightsB
        | BootlegKind::KnightsB3
        | BootlegKind::KodB
        | BootlegKind::Sgyxz
        | BootlegKind::WofaBl
        | BootlegKind::WofR1Bl => InputLayout::Players3,
        BootlegKind::Sf2B
        | BootlegKind::Sf2B2
        | BootlegKind::Sf2Ceb
        | BootlegKind::Sf2CebSwapped
        | BootlegKind::Sf2Mdt
        | BootlegKind::Sf2Mdta
        | BootlegKind::Sf2Mdtb => InputLayout::Fight6B,
        _ => InputLayout::Std2P,
    };
    cfg
}

struct BootlegVideoParams {
    layer_enable_reg: usize,
    layer_mask_reg: [usize; 4],
    scroll1x_off: i32,
    scroll2x_off: i32,
    scroll3x_off: i32,
    sprite_base: usize,
    sprite_end_marker: u16,
    sprite_x_off: i32,
}

impl BootlegVideoParams {
    fn for_kind(kind: BootlegKind) -> Self {
        match kind {
            BootlegKind::CaptcommB2 | BootlegKind::KnightsB | BootlegKind::KnightsB3 => Self {
                layer_enable_reg: 0x28 / 2,
                layer_mask_reg: [0x26 / 2, 0x24 / 2, 0x22 / 2, 0x20 / 2],
                scroll1x_off: 0x3E,
                scroll2x_off: 0x3C,
                scroll3x_off: 0x40,
                sprite_base: 0x1000,
                sprite_end_marker: 0x8000,
                sprite_x_off: 0,
            },
            BootlegKind::Sf2B
            | BootlegKind::Sf2B2
            | BootlegKind::Sf2Ceb
            | BootlegKind::Sf2CebSwapped
            | BootlegKind::Sf2Mdt
            | BootlegKind::Sf2Mdta
            | BootlegKind::Sf2Mdtb => Self {
                layer_enable_reg: 0x26 / 2,
                layer_mask_reg: [0x28 / 2, 0x2A / 2, 0x2C / 2, 0x2E / 2],
                scroll1x_off: 0,
                scroll2x_off: 0,
                scroll3x_off: 0,
                sprite_base: 0x1000,
                sprite_end_marker: 0x8000,
                sprite_x_off: 2,
            },
            BootlegKind::Fcrash => Self {
                layer_enable_reg: 0x20 / 2,
                layer_mask_reg: [0x26 / 2, 0x30 / 2, 0x28 / 2, 0x32 / 2],
                scroll1x_off: 62,
                scroll2x_off: 60,
                scroll3x_off: 64,
                sprite_base: 0x50C8,
                sprite_end_marker: 0x8000,
                sprite_x_off: 0,
            },
            BootlegKind::CawingBl => Self {
                layer_enable_reg: 0x0C / 2,
                layer_mask_reg: [0x0A / 2, 0x08 / 2, 0x06 / 2, 0x04 / 2],
                scroll1x_off: 63,
                scroll2x_off: 62,
                scroll3x_off: 65,
                sprite_base: 0x1000,
                sprite_end_marker: 0x8000,
                sprite_x_off: 0,
            },
            BootlegKind::KodB => Self {
                layer_enable_reg: 0x20 / 2,
                layer_mask_reg: [0x2E / 2, 0x2C / 2, 0x2A / 2, 0x28 / 2],
                scroll1x_off: 0,
                scroll2x_off: 0,
                scroll3x_off: 0,
                sprite_base: 0x1000,
                sprite_end_marker: 0xFFFF,
                sprite_x_off: 0,
            },
            BootlegKind::MtwinsB => Self {
                layer_enable_reg: 0x12 / 2,
                layer_mask_reg: [0x14 / 2, 0x16 / 2, 0x18 / 2, 0x1A / 2],
                scroll1x_off: 0,
                scroll2x_off: 0,
                scroll3x_off: 0,
                sprite_base: 0x1000,
                sprite_end_marker: 0x8000,
                sprite_x_off: 0,
            },
            BootlegKind::Sgyxz | BootlegKind::WofaBl => Self {
                layer_enable_reg: 0x20 / 2,
                layer_mask_reg: [0x38 / 2, 0x3A / 2, 0x3C / 2, 0x3E / 2],
                scroll1x_off: 0x40,
                scroll2x_off: 0x40,
                scroll3x_off: 0x40,
                sprite_base: 0x1000,
                sprite_end_marker: 0x8000,
                sprite_x_off: 0,
            },
            BootlegKind::WofR1Bl | BootlegKind::VarthB => Self {
                layer_enable_reg: 0x26 / 2,
                layer_mask_reg: [0x28 / 2, 0x2A / 2, 0x2C / 2, 0x2E / 2],
                scroll1x_off: 0x40,
                scroll2x_off: 0x40,
                scroll3x_off: 0x40,
                sprite_base: 0x1000,
                sprite_end_marker: 0x8000,
                sprite_x_off: 2,
            },
        }
    }
}

struct Cps1BootlegState {
    kind: BootlegKind,
    sound_hw: SoundHw,
    video_cfg: GameConfig,
    vparams: BootlegVideoParams,

    // Immutable unpacked ROMs.
    main_rom: Vec<u8>,
    gfx_chunky: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_rom: Vec<u8>,

    // Main RAM & bootleg RAMs.
    main_ram: Vec<u8>,
    extra_wram: Vec<u8>,
    bootleg_spr_ram: Vec<u16>,
    sprite_base_live: usize,

    // Video subsystem (uses Cps1Video's gfxram, cps_a_regs, cps_b_regs, palette).
    video: Cps1Video,
    prio_buf: Vec<u8>,

    // Audio subsystem.
    z80_ram: Vec<u8>,
    audio_bank: u8,
    sound_latch: [u8; 2],
    z80_irq_line: bool,
    z80_nmi_pending: bool,

    ym2151: Ym2151,
    ym2203: [Ym2203; 2],
    oki: Oki6295,
    msm: [Msm5205; 2],
    msm_mux_data: [u8; 2],
    msm_mux_toggle: bool,
    msm_sample_buf: [u8; 2],
    msm_sample_sel: [u8; 2],
    msm_mute: [bool; 2],

    // Persistent EEPROM (`wofr1bl`).
    eeprom: Eeprom93c46,

    // Audio timing cursors & buffers.
    master_cycle: u64,
    ym2151_cycle: u64,
    ym2203_rem: u64,
    oki_master_cycle: u64,
    msm_master_rem: u64,
    render_audio_now: bool,
    ym2151_buf: Vec<i16>,
    ym2203_buf: [Vec<i16>; 2],
    oki_buf: Vec<i16>,
    msm_buf: [Vec<i16>; 2],

    // 68000 VBlank IRQ latch.
    irq_vblank: bool,

    // Inputs & config.
    input: FrameInput,
    driver_cfg: DriverConfig,
}

impl Cps1BootlegState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.extra_wram.fill(0);
        self.bootleg_spr_ram.fill(0);
        self.sprite_base_live = self.vparams.sprite_base;
        self.video.reset();
        self.prio_buf.fill(0);
        if matches!(self.kind, BootlegKind::Sgyxz | BootlegKind::WofaBl) {
            self.video.cps_b_regs[self.vparams.layer_mask_reg[2]] = 0x01FF;
            self.video.cps_b_regs[self.vparams.layer_mask_reg[3]] = 0x01FF;
        }
        self.z80_ram.fill(0);
        self.audio_bank = 0;
        self.sound_latch = [0; 2];
        self.z80_irq_line = false;
        self.z80_nmi_pending = false;
        self.ym2151.reset();
        self.ym2203[0].reset();
        self.ym2203[1].reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        for m in &mut self.msm {
            m.reset();
            m.set_bit_width(BitWidth::Bit4);
            m.set_s1_s2(false, false); // /96 4-bit
        }
        if self.sound_hw == SoundHw::Ym2151Dual5205Mux {
            self.msm[1].set_s1_s2(true, true); // slave external VCK
        }
        self.msm_mux_data = [0; 2];
        self.msm_mux_toggle = false;
        self.msm_sample_buf = [0; 2];
        self.msm_sample_sel = [0; 2];
        self.msm_mute = [false; 2];
        self.eeprom.reset_bus();
        self.master_cycle = 0;
        self.ym2151_cycle = 0;
        self.ym2203_rem = 0;
        self.oki_master_cycle = 0;
        self.msm_master_rem = 0;
        self.ym2151_buf.clear();
        self.ym2203_buf[0].clear();
        self.ym2203_buf[1].clear();
        self.oki_buf.clear();
        self.msm_buf[0].clear();
        self.msm_buf[1].clear();
        self.irq_vblank = false;
    }

    fn catch_up_ym2151(&mut self, z80_at: u64) {
        if self.sound_hw == SoundHw::DualYm2203Dual5205 {
            return;
        }
        if self.render_audio_now {
            while self.ym2151_cycle + 64 <= z80_at {
                self.ym2151_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                self.ym2151_buf.push(((i32::from(l) + i32::from(r)) >> 1) as i16);
            }
        } else if z80_at >= self.ym2151_cycle + 64 {
            let steps = (z80_at - self.ym2151_cycle) / 64;
            self.ym2151_cycle += steps * 64;
            self.ym2151.step_timers_only(steps as u32);
        }
    }

    fn step_ym2203_master(&mut self, master_cycles: u64) {
        if self.sound_hw != SoundHw::DualYm2203Dual5205 {
            return;
        }
        // YM2203 clocked at 4 MHz = MASTER_CLOCK_HZ / 4.
        let ym_clocks = master_cycles / 4;
        let div = u64::from(self.ym2203[0].clocks_per_sample());
        let total = self.ym2203_rem + ym_clocks;
        let samples = total / div;
        self.ym2203_rem = total % div;
        if samples == 0 {
            return;
        }
        if self.render_audio_now {
            for _ in 0..samples {
                self.ym2203_buf[0].push(super::gfx::level(
                    self.ym2203[0]
                        .step_sample_mixed(route(1.0, YM2203_FM), route(0.10, YM2203_SSG)),
                ));
                self.ym2203_buf[1].push(super::gfx::level(
                    self.ym2203[1]
                        .step_sample_mixed(route(1.0, YM2203_FM), route(0.10, YM2203_SSG)),
                ));
            }
        } else {
            self.ym2203[0].step_timers_only(samples as u32);
            self.ym2203[1].step_timers_only(samples as u32);
        }
    }

    fn catch_up_oki(&mut self, target_master: u64) {
        if !matches!(self.sound_hw, SoundHw::KodBYm2151Oki | SoundHw::StdYm2151Oki) {
            return;
        }
        let step_master =
            (MASTER_CLOCK_HZ / OKI_CLOCK_HZ) * u64::from(self.oki.clocks_per_sample());
        while self.oki_master_cycle + step_master <= target_master {
            self.oki_master_cycle += step_master;
            let sample = self.oki.step_sample(&self.oki_rom);
            if self.render_audio_now {
                self.oki_buf.push(sample);
            }
        }
    }

    fn step_msm5205_master(&mut self, master_cycles: u64) {
        match self.sound_hw {
            SoundHw::Ym2151Dual5205Mux => {
                // 400 kHz / 96 = 4166.667 Hz -> master period = 16_000_000 * 96 / 400_000 = 3840 cycles.
                const PERIOD: u64 = 3840;
                self.msm_master_rem += master_cycles;
                while self.msm_master_rem >= PERIOD {
                    self.msm_master_rem -= PERIOD;
                    let s0 = self.msm[0].step_vck();
                    let s1 = self.msm[1].step_vck();
                    self.msm_mux_toggle = !self.msm_mux_toggle;
                    let shift = if self.msm_mux_toggle { 4 } else { 0 };
                    self.msm[0].write_data((self.msm_mux_data[0] >> shift) & 0x0F);
                    self.msm[1].write_data((self.msm_mux_data[1] >> shift) & 0x0F);
                    if self.msm_mux_toggle {
                        self.z80_nmi_pending = true;
                    }
                    if self.render_audio_now {
                        self.msm_buf[0].push(s0);
                        self.msm_buf[1].push(s1);
                    }
                }
            }
            SoundHw::DualYm2203Dual5205 => {
                // 24 MHz / 64 = 375 kHz, / 96 = 3906.25 Hz -> master period = 16_000_000 / 3906.25 = 4096 cycles.
                const PERIOD: u64 = 4096;
                self.msm_master_rem += master_cycles;
                while self.msm_master_rem >= PERIOD {
                    self.msm_master_rem -= PERIOD;
                    for chip in 0..2 {
                        let nib = self.msm_sample_buf[chip] & 0x0F;
                        self.msm[chip].write_data(nib);
                        self.msm_sample_buf[chip] >>= 4;
                        self.msm_sample_sel[chip] ^= 1;
                        let s = self.msm[chip].step_vck();
                        if self.render_audio_now {
                            self.msm_buf[chip].push(if self.msm_mute[chip] { 0 } else { s });
                        }
                    }
                    if self.msm_sample_sel[0] == 0 {
                        self.z80_nmi_pending = true;
                    }
                }
            }
            _ => {}
        }
    }

    fn read_in0(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x20;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x40;
        }
        v
    }

    fn read_in1(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            v &= !0x0040;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            v &= !0x4000;
        }
        v
    }

    fn read_in2(&self) -> u16 {
        match self.video_cfg.input_layout {
            InputLayout::Fight6B => {
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::BTN5) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::BTN6) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x10;
                }
                if p2.has(ArcadePad::BTN5) {
                    v &= !0x20;
                }
                if p2.has(ArcadePad::BTN6) {
                    v &= !0x40;
                }
                (u16::from(v) << 8) | u16::from(v)
            }
            InputLayout::Players3 | InputLayout::Players4 => {
                let p3 = self.input.pads[2];
                let mut lo = 0xFFu8;
                if p3.has(ArcadePad::RIGHT) {
                    lo &= !0x01;
                }
                if p3.has(ArcadePad::LEFT) {
                    lo &= !0x02;
                }
                if p3.has(ArcadePad::DOWN) {
                    lo &= !0x04;
                }
                if p3.has(ArcadePad::UP) {
                    lo &= !0x08;
                }
                if p3.has(ArcadePad::BTN1) {
                    lo &= !0x10;
                }
                if p3.has(ArcadePad::BTN2) {
                    lo &= !0x20;
                }
                if p3.has(ArcadePad::COIN) {
                    lo &= !0x40;
                }
                if p3.has(ArcadePad::START) {
                    lo &= !0x80;
                }
                if self.kind == BootlegKind::CaptcommB2 {
                    let p4 = self.input.pads[3];
                    let mut hi = 0xFFu8;
                    if p4.has(ArcadePad::RIGHT) {
                        hi &= !0x01;
                    }
                    if p4.has(ArcadePad::LEFT) {
                        hi &= !0x02;
                    }
                    if p4.has(ArcadePad::DOWN) {
                        hi &= !0x04;
                    }
                    if p4.has(ArcadePad::UP) {
                        hi &= !0x08;
                    }
                    if p4.has(ArcadePad::BTN1) {
                        hi &= !0x10;
                    }
                    if p4.has(ArcadePad::BTN2) {
                        hi &= !0x20;
                    }
                    if p4.has(ArcadePad::COIN) {
                        hi &= !0x40;
                    }
                    if p4.has(ArcadePad::START) {
                        hi &= !0x80;
                    }
                    (u16::from(hi) << 8) | u16::from(lo)
                } else {
                    (u16::from(lo) << 8) | u16::from(lo)
                }
            }
            _ => 0xFFFF,
        }
    }

    fn read_sgyxz_in0(&self) -> u16 {
        let p3 = self.input.pads[2];
        let mut lo = 0xFFu8;
        if p3.has(ArcadePad::RIGHT) {
            lo &= !0x01;
        }
        if p3.has(ArcadePad::LEFT) {
            lo &= !0x02;
        }
        if p3.has(ArcadePad::DOWN) {
            lo &= !0x04;
        }
        if p3.has(ArcadePad::UP) {
            lo &= !0x08;
        }
        if p3.has(ArcadePad::BTN1) {
            lo &= !0x10;
        }
        if p3.has(ArcadePad::BTN2) {
            lo &= !0x20;
        }
        if (self.kind == BootlegKind::Sgyxz && p3.has(ArcadePad::BTN3))
            || (self.kind == BootlegKind::WofaBl && p3.has(ArcadePad::COIN))
        {
            lo &= !0x40;
        }
        if p3.has(ArcadePad::START) {
            lo &= !0x80;
        }
        (u16::from(self.read_in0()) << 8) | u16::from(lo)
    }

    fn read_dsw(&self, bank: usize) -> u8 {
        let defaults: [u8; 3] = match self.kind {
            BootlegKind::Sgyxz => [0xFE, 0xFF, 0xEF],
            BootlegKind::WofaBl => [0xFF, 0xEC, 0xDF],
            _ => [0xFF, 0xFC, 0xDF],
        };
        let mut v = defaults[bank];
        if bank == 0 && self.driver_cfg.dip_a != 0 {
            v ^= self.driver_cfg.dip_a;
        }
        if bank == 1 && self.driver_cfg.dip_b != 0 {
            v ^= self.driver_cfg.dip_b;
        }
        if bank == 1 && !matches!(self.kind, BootlegKind::Sgyxz) {
            let diff = match self.driver_cfg.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest => Some(0x07),
                Difficulty::Easy => Some(0x05),
                Difficulty::Normal => Some(0x04),
                Difficulty::Hard => Some(0x02),
                Difficulty::Hardest => Some(0x00),
            };
            if let Some(bits) = diff {
                v = (v & !0x07) | bits;
            }
        }
        if bank == 2
            && self.driver_cfg.free_play
            && !matches!(self.kind, BootlegKind::Sgyxz | BootlegKind::WofaBl)
        {
            v &= !0x04;
        }
        v
    }

    fn read_cps1_dsw(&self, word_off: usize, hack: bool) -> u16 {
        let v = match word_off & 3 {
            0 => self.read_in0(),
            1..=3 => self.read_dsw((word_off & 3) - 1),
            _ => 0xFF,
        };
        if hack { (u16::from(v) << 8) | u16::from(v) } else { (u16::from(v) << 8) | 0x00FF }
    }

    fn read_cps_b(&self, word_off: usize) -> u16 {
        let cpsb = self.video_cfg.cpsb;
        let byte_off = (word_off * 2) as i16;
        if cpsb.cpsb_addr >= 0 && byte_off == cpsb.cpsb_addr {
            return cpsb.cpsb_value as u16;
        }
        if cpsb.mult_result_lo >= 0 && byte_off == cpsb.mult_result_lo {
            let f1 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor1 as usize) / 2]);
            let f2 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor2 as usize) / 2]);
            return (f1.wrapping_mul(f2) & 0xFFFF) as u16;
        }
        if cpsb.mult_result_hi >= 0 && byte_off == cpsb.mult_result_hi {
            let f1 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor1 as usize) / 2]);
            let f2 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor2 as usize) / 2]);
            return (f1.wrapping_mul(f2) >> 16) as u16;
        }
        if self.video_cfg.in2_addr != 0 && word_off == usize::from(self.video_cfg.in2_addr / 2) {
            return self.read_in2();
        }
        self.video.cps_b_regs.get(word_off).copied().unwrap_or(0xFFFF)
    }

    fn write_bootleg_layer(&mut self, offset: usize, data: u16) {
        let en = self.vparams.layer_enable_reg;
        let m1 = self.vparams.layer_mask_reg[1];
        let m2 = self.vparams.layer_mask_reg[2];
        let m3 = self.vparams.layer_mask_reg[3];

        match self.kind {
            BootlegKind::CaptcommB2 => match offset {
                0x00 => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                0x01 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data,
                0x02 => {
                    self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                0x03 => self.video.cps_a_regs[cps_a::SCROLL2_X] = data,
                0x04 => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                0x05 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data,
                0x06 => {
                    self.video.cps_b_regs[en] = data;
                    self.video.cps_a_regs[cps_a::SCROLL1_BASE] = 0x9000 + ((data & 0x1F) << 5);
                }
                0x10 => self.video.cps_b_regs[m1] = data,
                0x11 => {
                    self.video.cps_b_regs[m2] =
                        if (data & 0x8000) != 0 { data & 0x7FFF } else { data };
                    self.video.cps_b_regs[m3] = if (data & 0x8000) != 0 { 0x7FFF } else { 0x07FF };
                }
                _ => {}
            },
            BootlegKind::KnightsB | BootlegKind::KnightsB3 => match offset {
                0x00 => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                0x01 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data,
                0x02 => {
                    self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                0x03 => self.video.cps_a_regs[cps_a::SCROLL2_X] = data,
                0x04 => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                0x05 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data,
                0x06 => {
                    self.video.cps_b_regs[en] = match data {
                        0x0000 | 0x001F | 0x00FF | 0x07FF => 0x12F2,
                        0x2000 => 0x06C0,
                        0x5800 | 0x5F00 => 0x12C0,
                        0x80FF | 0x87FF | 0xD800 => 0x1380,
                        0xA000 => 0x24C0,
                        _ => 0x12C0,
                    };
                }
                0x10 => self.video.cps_b_regs[m1] = data,
                0x11 => self.video.cps_b_regs[m2] = data,
                0x12 => self.video.cps_b_regs[m3] = data,
                _ => {}
            },
            BootlegKind::Sf2B | BootlegKind::Sf2B2 => match offset {
                0x06 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data.wrapping_add(0xFFBE),
                0x07 => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                0x08 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data.wrapping_add(0xFFCE),
                0x09 => {
                    self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                0x0A => self.video.cps_a_regs[cps_a::SCROLL2_X] = data.wrapping_add(0xFFCE),
                0x0B => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                0x26 => self.video.cps_b_regs[en] = data,
                _ => {}
            },
            BootlegKind::Sf2Mdt => match offset {
                0x06 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data.wrapping_add(0xFFCE),
                0x07 => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                0x08 => self.video.cps_a_regs[cps_a::SCROLL2_X] = data.wrapping_add(0xFFCE),
                0x09 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data.wrapping_add(0xFFCA),
                0x0A => {
                    self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                0x0B => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                0x26 => self.video.cps_b_regs[en] = data,
                _ => {}
            },
            BootlegKind::Sf2Ceb
            | BootlegKind::Sf2CebSwapped
            | BootlegKind::Sf2Mdta
            | BootlegKind::Sf2Mdtb => match offset {
                0x06 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data.wrapping_add(0xFFBE),
                0x07 => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                0x08 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data.wrapping_add(0xFFCE),
                0x09 => {
                    self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                0x0A => self.video.cps_a_regs[cps_a::SCROLL2_X] = 0xFFCE,
                0x0B => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                0x26 => self.video.cps_b_regs[en] = data,
                _ => {}
            },
            BootlegKind::KodB => match offset {
                0x06 => self.video.cps_b_regs[en] = data,
                0x10 => self.video.cps_b_regs[m1] = data,
                0x11 => self.video.cps_b_regs[m2] = data,
                _ => {}
            },
            BootlegKind::MtwinsB => {
                self.video.cps_a_regs[cps_a::SCROLL3_BASE] = 0x9100;
                match offset {
                    0x00 => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                    0x01 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data.wrapping_sub(0x3E),
                    0x02 => {
                        self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                        self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                    }
                    0x03 => self.video.cps_a_regs[cps_a::SCROLL2_X] = data.wrapping_sub(0x3C),
                    0x04 => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                    0x05 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data.wrapping_sub(0x40),
                    _ => {}
                }
            }
            BootlegKind::VarthB => match offset {
                0x00 => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                0x01 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data,
                0x02 => {
                    self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                0x03 => self.video.cps_a_regs[cps_a::SCROLL2_X] = data,
                0x04 => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                0x05 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data,
                _ => {}
            },
            BootlegKind::WofR1Bl => match offset {
                0x00 => self.video.cps_a_regs[cps_a::SCROLL1_Y] = data,
                0x01 => self.video.cps_a_regs[cps_a::SCROLL1_X] = data,
                0x02 => {
                    self.video.cps_a_regs[cps_a::SCROLL2_Y] = data;
                    self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS] = data;
                }
                0x03 => self.video.cps_a_regs[cps_a::SCROLL2_X] = data,
                0x04 => self.video.cps_a_regs[cps_a::SCROLL3_Y] = data,
                0x05 => self.video.cps_a_regs[cps_a::SCROLL3_X] = data,
                0x06 => {
                    self.video.cps_b_regs[0x3E / 2] = data;
                    match data {
                        0 => {
                            self.video.cps_b_regs[en] = 0x12CE;
                            self.video.cps_b_regs[m1] = 0x001F;
                            self.video.cps_b_regs[m2] = 0x01FF;
                            self.video.cps_b_regs[m3] = 0x7FFF;
                        }
                        1 => {
                            self.video.cps_b_regs[en] = 0x138E;
                            self.video.cps_b_regs[m1] = 0x003F;
                            self.video.cps_b_regs[m2] = 0x01FF;
                            self.video.cps_b_regs[m3] = 0x7FFF;
                        }
                        2 => {
                            self.video.cps_b_regs[en] = 0x12CE;
                            self.video.cps_b_regs[m2] = 0x0780;
                            self.video.cps_b_regs[m3] = 0;
                        }
                        3 => {
                            self.video.cps_b_regs[en] = 0x1C8E;
                            self.video.cps_b_regs[m1] = 0x07FF;
                            self.video.cps_b_regs[m2] = 0x0780;
                            self.video.cps_b_regs[m3] = 0;
                        }
                        4 => {
                            self.video.cps_b_regs[en] = 0x12CE;
                            self.video.cps_b_regs[m2] = 0;
                            self.video.cps_b_regs[m3] = 0x7FFF;
                        }
                        6 => {
                            self.video.cps_b_regs[en] = 0x12CE;
                            self.video.cps_b_regs[m2] = 0x0781;
                            self.video.cps_b_regs[m3] = 0x001F;
                        }
                        8 => {
                            self.video.cps_b_regs[en] = 0x12CE;
                            self.video.cps_b_regs[m2] = 0;
                            self.video.cps_b_regs[m3] = 0x001F;
                        }
                        10 => {
                            self.video.cps_b_regs[en] = 0x12CE;
                            self.video.cps_b_regs[m2] = 0x40FF;
                            self.video.cps_b_regs[m3] = 0x7FFF;
                        }
                        14 => {
                            self.video.cps_b_regs[en] = 0x12CE;
                        }
                        15 => {
                            self.video.cps_b_regs[en] = 0x138E;
                            self.video.cps_b_regs[m1] = 0x7FFF;
                            self.video.cps_b_regs[m2] = 0x7FFF;
                            self.video.cps_b_regs[m3] = 0x7FFF;
                        }
                        _ => {}
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x40_0000 {
            let i = a as usize;
            if i + 1 < self.main_rom.len() {
                return u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]]);
            }
            return 0xFFFF;
        }
        if a >= 0xFF_0000 {
            let i = (a - 0xFF_0000) as usize;
            return u16::from_be_bytes([self.main_ram[i], self.main_ram[i + 1]]);
        }
        if self.kind.has_extra_wram() && (0xFC_0000..=0xFC_FFFF).contains(&a) {
            let i = (a - 0xFC_0000) as usize;
            return u16::from_be_bytes([self.extra_wram[i], self.extra_wram[i + 1]]);
        }

        // Separate bootleg sprite RAM overrides GFX RAM or 0x700000 / 0x990000.
        match self.kind {
            BootlegKind::Sf2B
            | BootlegKind::Sf2B2
            | BootlegKind::Sf2Ceb
            | BootlegKind::Sf2CebSwapped
            | BootlegKind::Sf2Mdt
            | BootlegKind::Sf2Mdta
            | BootlegKind::Sf2Mdtb => {
                if (0x70_0000..=0x70_7FFF).contains(&a) {
                    return self.bootleg_spr_ram[((a & 0x3FFF) / 2) as usize];
                }
                match a {
                    0x70_C000 => return self.read_in1(),
                    0x70_C008 => return self.read_in2(),
                    0x70_C018..=0x70_C01E => {
                        return self.read_cps1_dsw(((a - 0x70_C018) / 2) as usize, true);
                    }
                    0x80_0100..=0x80_013E => {
                        return self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize];
                    }
                    0x80_0140..=0x80_017E => {
                        return self.read_cps_b(((a - 0x80_0140) / 2) as usize);
                    }
                    0x90_0000..=0x92_FFFF => {
                        return self.video.gfxram[((a - 0x90_0000) / 2) as usize];
                    }
                    _ => return 0xFFFF,
                }
            }
            BootlegKind::KodB if (0x90_0000..=0x90_7FFF).contains(&a) => {
                return self.bootleg_spr_ram[((a & 0x3FFF) / 2) as usize];
            }
            BootlegKind::CaptcommB2
            | BootlegKind::KnightsB
            | BootlegKind::KnightsB3
            | BootlegKind::MtwinsB
            | BootlegKind::WofR1Bl
            | BootlegKind::VarthB
                if (0x99_0000..=0x99_3FFF).contains(&a) =>
            {
                return self.bootleg_spr_ram[((a - 0x99_0000) / 2) as usize];
            }
            _ => {}
        }

        if (0x90_0000..=0x92_FFFF).contains(&a) {
            return self.video.gfxram[((a - 0x90_0000) / 2) as usize];
        }

        match self.kind {
            BootlegKind::CaptcommB2 | BootlegKind::KnightsB | BootlegKind::KnightsB3 => match a {
                0x80_0000 => self.read_in1(),
                0x80_0002 => self.read_in2(),
                0x80_0018..=0x80_001E => self.read_cps1_dsw(((a - 0x80_0018) / 2) as usize, false),
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.video.cps_b_regs[((a - 0x80_0140) / 2) as usize],
                _ => 0xFFFF,
            },
            BootlegKind::Fcrash => match a {
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.video.cps_b_regs[((a - 0x80_0140) / 2) as usize],
                0x88_0000 => self.read_in1(),
                0x88_0008..=0x88_000E => self.read_cps1_dsw(((a - 0x88_0008) / 2) as usize, false),
                _ => 0xFFFF,
            },
            BootlegKind::CawingBl => match a {
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.video.cps_b_regs[((a - 0x80_0140) / 2) as usize],
                0x88_0000 | 0x88_2000 => self.read_in1(),
                0x88_0008..=0x88_000E => self.read_cps1_dsw(((a - 0x88_0008) / 2) as usize, false),
                0x88_2008..=0x88_200E => self.read_cps1_dsw(((a - 0x88_2008) / 2) as usize, false),
                _ => 0xFFFF,
            },
            BootlegKind::KodB => match a {
                0x80_0000..=0x80_0006 | 0x88_0000 => self.read_in1(),
                0x80_0018..=0x80_001E => self.read_cps1_dsw(((a - 0x80_0018) / 2) as usize, false),
                0x88_0008..=0x88_000E => self.read_cps1_dsw(((a - 0x88_0008) / 2) as usize, false),
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.read_cps_b(((a - 0x80_0140) / 2) as usize),
                _ => 0xFFFF,
            },
            BootlegKind::MtwinsB | BootlegKind::VarthB => match a {
                0x80_0000 => self.read_in1(),
                0x80_0018..=0x80_001E => self.read_cps1_dsw(((a - 0x80_0018) / 2) as usize, false),
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.read_cps_b(((a - 0x80_0140) / 2) as usize),
                _ => 0xFFFF,
            },
            BootlegKind::Sgyxz => match a {
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.video.cps_b_regs[((a - 0x80_0140) / 2) as usize],
                0x88_0000 => self.read_in1(),
                0x88_0006 => self.read_sgyxz_in0(),
                0x88_0008..=0x88_000C => {
                    let b = self.read_dsw(((a - 0x88_0008) / 2) as usize);
                    (u16::from(b) << 8) | 0x00FF
                }
                _ => 0xFFFF,
            },
            BootlegKind::WofaBl => match a {
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.video.cps_b_regs[((a - 0x80_0140) / 2) as usize],
                0x88_0000 => self.read_in1(),
                0x88_0008 => self.read_sgyxz_in0(),
                0x88_000A..=0x88_000E => {
                    let b = self.read_dsw(((a - 0x88_000A) / 2) as usize);
                    (u16::from(b) << 8) | 0x00FF
                }
                _ => 0xFFFF,
            },
            BootlegKind::WofR1Bl => match a {
                0x80_0000..=0x80_0006 => self.read_in1(),
                0x80_0018..=0x80_001E => self.read_cps1_dsw(((a - 0x80_0018) / 2) as usize, false),
                0x80_0100..=0x80_013E => self.video.cps_a_regs[((a - 0x80_0100) / 2) as usize],
                0x80_0140..=0x80_017E => self.read_cps_b(((a - 0x80_0140) / 2) as usize),
                0xF1_C000 => self.read_in2(),
                0xF1_C006 => u16::from(self.eeprom.output()),
                _ => 0xFFFF,
            },
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if a >= 0xFF_0000 {
            let off = (a - 0xFF_0000) as usize;
            write_be_word_masked(&mut self.main_ram, off, val, mask);
            return;
        }
        if self.kind.has_extra_wram() && (0xFC_0000..=0xFC_FFFF).contains(&a) {
            let off = (a - 0xFC_0000) as usize;
            write_be_word_masked(&mut self.extra_wram, off, val, mask);
            return;
        }

        // Separate bootleg sprite RAM writes.
        match self.kind {
            BootlegKind::Sf2B
            | BootlegKind::Sf2B2
            | BootlegKind::Sf2Ceb
            | BootlegKind::Sf2CebSwapped
            | BootlegKind::Sf2Mdt
            | BootlegKind::Sf2Mdta
            | BootlegKind::Sf2Mdtb => {
                if (0x70_0000..=0x70_7FFF).contains(&a) {
                    let idx = ((a & 0x3FFF) / 2) as usize;
                    write_u16_masked(&mut self.bootleg_spr_ram[idx], val, mask);
                    return;
                }
                if (0x70_8100..=0x70_81FE).contains(&a) {
                    self.write_bootleg_layer(((a - 0x70_8100) / 2) as usize, val);
                    return;
                }
                if a == 0x70_C106 {
                    if (mask & 0xFF00) != 0 {
                        self.sound_latch[0] = (val >> 8) as u8;
                        self.z80_irq_line = true;
                    }
                    return;
                }
            }
            BootlegKind::KodB if (0x90_0000..=0x90_7FFF).contains(&a) => {
                let idx = ((a & 0x3FFF) / 2) as usize;
                write_u16_masked(&mut self.bootleg_spr_ram[idx], val, mask);
                return;
            }
            BootlegKind::WofR1Bl if a == 0x99_0000 => {
                self.sprite_base_live = if val != 0 { 0x3000 } else { 0x1000 };
                return;
            }
            BootlegKind::CaptcommB2
            | BootlegKind::KnightsB
            | BootlegKind::KnightsB3
            | BootlegKind::MtwinsB
            | BootlegKind::WofR1Bl
            | BootlegKind::VarthB
                if (0x99_0000..=0x99_3FFF).contains(&a) =>
            {
                let idx = ((a - 0x99_0000) / 2) as usize;
                write_u16_masked(&mut self.bootleg_spr_ram[idx], val, mask);
                return;
            }
            _ => {}
        }

        if (0x90_0000..=0x92_FFFF).contains(&a) {
            let idx = ((a - 0x90_0000) / 2) as usize;
            write_u16_masked(&mut self.video.gfxram[idx], val, mask);
            return;
        }
        if (0x98_0000..=0x98_002E).contains(&a) {
            self.write_bootleg_layer(((a - 0x98_0000) / 2) as usize, val);
            return;
        }
        if (0x80_0100..=0x80_013E).contains(&a) {
            let idx = ((a - 0x80_0100) / 2) as usize;
            if self.kind == BootlegKind::VarthB {
                let cur = self.video.cps_a_regs[idx];
                let cfg = self.video_cfg;
                self.video.write_cps_a(idx, (cur & !mask) | (val & mask), &cfg);
            } else {
                write_u16_masked(&mut self.video.cps_a_regs[idx], val, mask);
            }
            return;
        }
        if (0x80_0140..=0x80_017E).contains(&a) {
            let idx = ((a - 0x80_0140) / 2) as usize;
            write_u16_masked(&mut self.video.cps_b_regs[idx], val, mask);
            return;
        }

        match self.kind {
            BootlegKind::CaptcommB2 | BootlegKind::KnightsB | BootlegKind::KnightsB3 => {
                if a == 0x80_0006 && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                    self.z80_irq_line = true;
                }
            }
            BootlegKind::Fcrash => {
                if a == 0x88_0006 && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                    self.z80_irq_line = true;
                }
            }
            BootlegKind::CawingBl => {
                if a == 0x88_2006 && (mask & 0xFF00) != 0 {
                    self.sound_latch[0] = (val >> 8) as u8;
                    self.z80_irq_line = true;
                } else if a == 0x88_0006 && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                    self.z80_irq_line = true;
                }
            }
            BootlegKind::KodB => {
                if (0x80_0180..=0x80_0186).contains(&a) && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                } else if a == 0x88_0006 && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                    self.z80_irq_line = true;
                }
            }
            BootlegKind::MtwinsB => {
                if a == 0x80_0006 && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                }
            }
            BootlegKind::Sgyxz => {
                if a == 0x88_000E && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                } else if a == 0x89_0000 && (mask & 0x00FF) != 0 {
                    self.sound_latch[1] = (val & 0xFF) as u8;
                }
            }
            BootlegKind::WofaBl => {
                if a == 0x88_0006 && (mask & 0x00FF) != 0 {
                    self.sound_latch[0] = (val & 0xFF) as u8;
                } else if a == 0x89_0000 && (mask & 0x00FF) != 0 {
                    self.sound_latch[1] = (val & 0xFF) as u8;
                }
            }
            BootlegKind::WofR1Bl => match a {
                0x80_0006 if (mask & 0x00FF) != 0 => self.sound_latch[0] = (val & 0xFF) as u8,
                0x80_0008 => self.video.cps_a_regs[cps_a::SCROLL3_BASE] = val,
                0xF1_C006 if (mask & 0x00FF) != 0 => {
                    let b = val as u8;
                    self.eeprom.wire((b & 0x80) != 0, (b & 0x40) != 0, (b & 0x01) != 0);
                }
                _ => {}
            },
            BootlegKind::VarthB => match a {
                0x80_0006 if (mask & 0x00FF) != 0 => self.sound_latch[0] = (val & 0xFF) as u8,
                0x80_0188 if val > 0x9000 => self.video.cps_a_regs[cps_a::SCROLL3_BASE] = val,
                _ => {}
            },
            _ => {}
        }
    }

    fn build_fcrash_palette(&mut self) {
        let base_word =
            ((usize::from(self.video.cps_a_regs[cps_a::PALETTE_BASE]) << 8) & 0x1FFFF) / 2;
        let no_brgt = self.kind.no_brightness();
        for i in 0..PALETTE_ENTRIES {
            let word = self.video.gfxram[(base_word + i) % GFXRAM_WORDS];
            self.video.palette_raw[i] = word;
            self.video.palette[i] = if no_brgt {
                let r = (((word >> 8) & 0x0F) as u8) * 0x11;
                let g = (((word >> 4) & 0x0F) as u8) * 0x11;
                let b = ((word & 0x0F) as u8) * 0x11;
                [r, g, b, 0xFF]
            } else {
                decode_cps1_color(word)
            };
        }
    }

    fn map_tile(&self, layer: u8, code: u32) -> Option<u32> {
        Cps1Video::map_gfx_code(&self.video_cfg, layer, code)
    }

    fn render_fcrash_frame(&mut self, fb: &mut Framebuffer, frame_number: u64) {
        if self.kind == BootlegKind::VarthB {
            let cfg = self.video_cfg;
            self.video.render_frame(fb, &self.gfx_chunky, None, &cfg, frame_number);
            return;
        }

        self.build_fcrash_palette();

        let videocontrol = self.video.cps_a_regs[cps_a::VIDEOCONTROL];
        let flip_screen = (videocontrol & 0x8000) != 0;
        let layercontrol = self.video.cps_b_regs[self.vparams.layer_enable_reg];
        let rowscroll_en = (videocontrol & 0x0001) != 0;

        let prio_masks: [u16; 4] = [
            self.video.cps_b_regs[self.vparams.layer_mask_reg[0]],
            self.video.cps_b_regs[self.vparams.layer_mask_reg[1]],
            self.video.cps_b_regs[self.vparams.layer_mask_reg[2]],
            self.video.cps_b_regs[self.vparams.layer_mask_reg[3]],
        ];

        let bg_color = self.video.palette[0xBFF];
        let rgba = fb.rgba_mut();
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = bg_color;
        }
        self.prio_buf.fill(0);

        let sx = [
            i32::from(self.video.cps_a_regs[cps_a::SCROLL1_X]) - self.vparams.scroll1x_off,
            i32::from(self.video.cps_a_regs[cps_a::SCROLL2_X]) - self.vparams.scroll2x_off,
            i32::from(self.video.cps_a_regs[cps_a::SCROLL3_X]) - self.vparams.scroll3x_off,
        ];
        let sy = [
            i32::from(self.video.cps_a_regs[cps_a::SCROLL1_Y]),
            i32::from(self.video.cps_a_regs[cps_a::SCROLL2_Y]),
            i32::from(self.video.cps_a_regs[cps_a::SCROLL3_Y]),
        ];

        let order = [
            ((layercontrol >> 6) & 3) as u8,
            ((layercontrol >> 8) & 3) as u8,
            ((layercontrol >> 10) & 3) as u8,
            ((layercontrol >> 12) & 3) as u8,
        ];

        for idx in 0..4 {
            let layer = order[idx];
            if layer == 0 && idx > 0 {
                let below = order[idx - 1];
                match below {
                    1 => self.draw_scroll1(rgba, sx[0], sy[0], Some(&prio_masks)),
                    2 => self.draw_scroll2(rgba, sx[1], sy[1], rowscroll_en, Some(&prio_masks)),
                    3 => self.draw_scroll3(rgba, sx[2], sy[2], Some(&prio_masks)),
                    _ => {}
                }
            }
            match layer {
                0 => self.draw_bootleg_sprites(rgba),
                1 => self.draw_scroll1(rgba, sx[0], sy[0], None),
                2 => self.draw_scroll2(rgba, sx[1], sy[1], rowscroll_en, None),
                3 => self.draw_scroll3(rgba, sx[2], sy[2], None),
                _ => {}
            }
        }

        if flip_screen {
            rgba.as_chunks_mut::<4>().0.reverse();
        }
    }

    fn draw_bootleg_sprites(&self, rgba: &mut [u8]) {
        let num_tiles = self.gfx_chunky.len() / 128;
        if num_tiles == 0 {
            return;
        }
        let sprite_ram: &[u16] = if self.kind.has_separate_spriteram() {
            &self.bootleg_spr_ram
        } else {
            &self.video.gfxram
        };

        if self.kind.uses_captcommb2_sprites() {
            let base = if sprite_ram[0] != 0 { 0x3000 / 2 } else { 0x1000 / 2 };
            let mut last = 0usize;
            let mut pos = base + 7;
            while pos < base + 0x400 && pos < sprite_ram.len() {
                if sprite_ram[pos] == self.vparams.sprite_end_marker {
                    last = pos - 3;
                    break;
                }
                pos += 4;
            }
            if last < base {
                return;
            }
            let mut p = (last - base) as isize;
            while p >= 0 {
                let idx = base + (p as usize);
                if idx >= 1 && idx + 2 < sprite_ram.len() {
                    let tileno = usize::from(sprite_ram[idx] & 0x7FFF);
                    if tileno < num_tiles {
                        let attr = sprite_ram[idx + 1];
                        let xpos =
                            i32::from(sprite_ram[idx + 2] & 0x1FF) + self.vparams.sprite_x_off + 49;
                        let ypos = 256 - i32::from(sprite_ram[idx - 1] & 0x1FF) - 16;
                        let flipx = (attr & 0x20) != 0;
                        let flipy = (attr & 0x40) != 0;
                        let colour = usize::from(attr & 0x1F);
                        self.blit_cps1_tile16(
                            rgba,
                            tileno,
                            colour,
                            flipx,
                            flipy,
                            xpos - 64,
                            ypos - 16,
                        );
                    }
                }
                p -= 4;
            }
            return;
        }

        let base = self.sprite_base_live / 2;
        let mut last = 0x1FFCusize.saturating_sub(base);
        let mut pos = last as isize;
        while pos >= 0 {
            let idx = base + (pos as usize);
            if idx >= 1
                && idx - 1 < sprite_ram.len()
                && sprite_ram[idx - 1] == self.vparams.sprite_end_marker
            {
                last = pos as usize;
            }
            pos -= 4;
        }

        if self.kind.has_separate_spriteram() && (base + last) >= 0x2000 {
            return;
        }
        let mut p = last as isize;
        while p >= 0 {
            let idx = base + (p as usize);
            if idx >= 1 && idx + 2 < sprite_ram.len() {
                let tileno = usize::from(sprite_ram[idx]);
                if tileno < num_tiles {
                    let attr = sprite_ram[idx + 1];
                    let xpos =
                        i32::from(sprite_ram[idx + 2] & 0x1FF) + self.vparams.sprite_x_off + 49;
                    let ypos = 256 - i32::from(sprite_ram[idx - 1] & 0x1FF) - 16;
                    let flipx = (attr & 0x20) != 0;
                    let flipy = (attr & 0x40) != 0;
                    let colour = usize::from(attr & 0x1F);
                    self.blit_cps1_tile16(rgba, tileno, colour, flipx, flipy, xpos - 64, ypos - 16);
                }
            }
            p -= 4;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_cps1_tile16(
        &self,
        rgba: &mut [u8],
        tile: usize,
        colour: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let base_off = tile * 128;
        if base_off + 128 > self.gfx_chunky.len() {
            return;
        }
        let pal_base = colour * 16;
        for py in 0..16i32 {
            let vy = sy + py;
            if !(0..SCREEN_HEIGHT as i32).contains(&vy) {
                continue;
            }
            let src_y = if flipy { 15 - py } else { py } as usize;
            let row_off = base_off + src_y * 8;
            let dst_row = (vy as usize) * (SCREEN_WIDTH as usize);
            for px in 0..16i32 {
                let vx = sx + px;
                if !(0..SCREEN_WIDTH as i32).contains(&vx) {
                    continue;
                }
                let p_idx = dst_row + (vx as usize);
                if self.prio_buf[p_idx] != 0 {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px } as usize;
                let byte = self.gfx_chunky[row_off + (src_x >> 1)];
                let pen = if (src_x & 1) == 0 { byte & 0x0F } else { byte >> 4 };
                if pen == 15 {
                    continue;
                }
                let c = self.video.palette[pal_base + usize::from(pen)];
                let dst = p_idx * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_scroll1(&mut self, rgba: &mut [u8], sx: i32, sy: i32, mark_prio: Option<&[u16; 4]>) {
        let num_tiles = self.gfx_chunky.len() / 64;
        if num_tiles == 0 {
            return;
        }
        let ram_base = self.video.base_word(cps_a::SCROLL1_BASE, 0x4000);
        for vy in 0..SCREEN_HEIGHT as i32 {
            let map_y = (vy + 16 + sy) & 511;
            let row = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let dst_row = (vy as usize) * (SCREEN_WIDTH as usize);
            for vx in 0..SCREEN_WIDTH as i32 {
                let map_x = (vx + 64 + sx) & 511;
                let col = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;
                // CPS-1 tilemap scan: (row & 0x1F) + ((col & 0x3F) << 5) + ((row & 0x20) << 6)
                let tidx = (row & 0x1F) + ((col & 0x3F) << 5) + ((row & 0x20) << 6);
                let word_off = ram_base + tidx * 2;
                let code_raw = u32::from(self.video.gfxram[word_off % GFXRAM_WORDS]);
                let attr = self.video.gfxram[(word_off + 1) % GFXRAM_WORDS];
                let Some(mapped) = self.map_tile(gfx_type::SCROLL1, code_raw) else {
                    continue;
                };
                let tile = (mapped as usize) % num_tiles;
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 7 - px } else { px };
                let gy = if flipy { 7 - py } else { py };
                let byte = self.gfx_chunky[tile * 64 + gy * 8 + (gx >> 1)];
                let pen = if (gx & 1) == 0 { byte & 0x0F } else { byte >> 4 };
                if pen == 15 {
                    continue;
                }
                let p_idx = dst_row + (vx as usize);
                if let Some(masks) = mark_prio {
                    let group = usize::from((attr >> 7) & 3);
                    if (masks[group] & (1u16 << pen)) != 0 {
                        self.prio_buf[p_idx] = 1;
                    }
                } else {
                    let colour = usize::from(attr & 0x1F);
                    let c = self.video.palette[0x200 + colour * 16 + usize::from(pen)];
                    let dst = p_idx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn draw_scroll2(
        &mut self,
        rgba: &mut [u8],
        sx: i32,
        sy: i32,
        rowscroll_en: bool,
        mark_prio: Option<&[u16; 4]>,
    ) {
        let num_tiles = self.gfx_chunky.len() / 128;
        if num_tiles == 0 {
            return;
        }
        let ram_base = self.video.base_word(cps_a::SCROLL2_BASE, 0x4000);
        let other_base = self.video.base_word(cps_a::OTHER_BASE, 0x0800);
        let rs_off = usize::from(self.video.cps_a_regs[cps_a::ROWSCROLL_OFFS]);
        let raw_sx = i32::from(self.video.cps_a_regs[cps_a::SCROLL2_X]);

        for vy in 0..SCREEN_HEIGHT as i32 {
            let line_sx = if rowscroll_en {
                let row_idx = ((vy + 16) as usize).wrapping_add(rs_off) & 0x3FF;
                let rval =
                    i32::from(self.video.gfxram[(other_base + row_idx) % GFXRAM_WORDS] as i16);
                raw_sx + rval
            } else {
                sx
            };
            let map_y = (vy + 16 + sy) & 1023;
            let row = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = (vy as usize) * (SCREEN_WIDTH as usize);
            for vx in 0..SCREEN_WIDTH as i32 {
                let map_x = (vx + 64 + line_sx) & 1023;
                let col = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;
                let tidx = (row & 0x1F) + ((col & 0x3F) << 5) + ((row & 0x20) << 6);
                let word_off = ram_base + tidx * 2;
                let code_raw = u32::from(self.video.gfxram[word_off % GFXRAM_WORDS]);
                let attr = self.video.gfxram[(word_off + 1) % GFXRAM_WORDS];
                let Some(mapped) = self.map_tile(gfx_type::SCROLL2, code_raw) else {
                    continue;
                };
                let tile = (mapped as usize) % num_tiles;
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 15 - px } else { px };
                let gy = if flipy { 15 - py } else { py };
                let byte = self.gfx_chunky[tile * 128 + gy * 8 + (gx >> 1)];
                let pen = if (gx & 1) == 0 { byte & 0x0F } else { byte >> 4 };
                if pen == 15 {
                    continue;
                }
                let p_idx = dst_row + (vx as usize);
                if let Some(masks) = mark_prio {
                    let group = usize::from((attr >> 7) & 3);
                    if (masks[group] & (1u16 << pen)) != 0 {
                        self.prio_buf[p_idx] = 1;
                    }
                } else {
                    let colour = usize::from(attr & 0x1F);
                    let c = self.video.palette[0x400 + colour * 16 + usize::from(pen)];
                    let dst = p_idx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn draw_scroll3(&mut self, rgba: &mut [u8], sx: i32, sy: i32, mark_prio: Option<&[u16; 4]>) {
        let num_tiles = self.gfx_chunky.len() / 512;
        if num_tiles == 0 {
            return;
        }
        let ram_base = self.video.base_word(cps_a::SCROLL3_BASE, 0x4000);
        for vy in 0..SCREEN_HEIGHT as i32 {
            let map_y = (vy + 16 + sy) & 2047;
            let row = (map_y >> 5) as usize;
            let py = (map_y & 31) as usize;
            let dst_row = (vy as usize) * (SCREEN_WIDTH as usize);
            for vx in 0..SCREEN_WIDTH as i32 {
                let map_x = (vx + 64 + sx) & 2047;
                let col = (map_x >> 5) as usize;
                let px = (map_x & 31) as usize;
                let tidx = (row & 0x1F) + ((col & 0x3F) << 5) + ((row & 0x20) << 6);
                let word_off = ram_base + tidx * 2;
                let code_raw = u32::from(self.video.gfxram[word_off % GFXRAM_WORDS]);
                let attr = self.video.gfxram[(word_off + 1) % GFXRAM_WORDS];
                let Some(mapped) = self.map_tile(gfx_type::SCROLL3, code_raw) else {
                    continue;
                };
                let tile = (mapped as usize) % num_tiles;
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 31 - px } else { px };
                let gy = if flipy { 31 - py } else { py };
                // 32x32 CPS-1 tile: 16 bytes/row (32 nibbles = 2 x 16-pixel halves).
                let byte = self.gfx_chunky[tile * 512 + gy * 16 + (gx >> 1)];
                let pen = if (gx & 1) == 0 { byte & 0x0F } else { byte >> 4 };
                if pen == 15 {
                    continue;
                }
                let p_idx = dst_row + (vx as usize);
                if let Some(masks) = mark_prio {
                    let group = usize::from((attr >> 7) & 3);
                    if (masks[group] & (1u16 << pen)) != 0 {
                        self.prio_buf[p_idx] = 1;
                    }
                } else {
                    let colour = usize::from(attr & 0x1F);
                    let c = self.video.palette[0x600 + colour * 16 + usize::from(pen)];
                    let dst = p_idx * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
        }
    }
}

struct BootlegM68kBus<'a>(&'a mut Cps1BootlegState);

impl M68kBus for BootlegM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq_vblank { self.0.kind.vblank_irq_level() } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_vblank { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.irq_vblank = false;
        None
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a < 0x40_0000 || (0x90_0000..=0x92_FFFF).contains(&a) || a >= 0xFF_0000
    }
}

struct BootlegZ80Bus<'a> {
    st: &'a mut Cps1BootlegState,
    slice_master_cycle: u64,
}

impl Z80Bus for BootlegZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match self.st.sound_hw {
            SoundHw::Ym2151Dual5205Mux => match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let bank = self.st.audio_bank & self.st.kind.audio_bank_mask();
                    let idx = 0x10000 + usize::from(bank) * 0x4000 + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)],
                0xD800..=0xD801 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.read_port((address & 1) as u8)
                }
                0xDC00 => {
                    self.st.z80_irq_line = false;
                    self.st.sound_latch[0]
                }
                _ => 0xFF,
            },
            SoundHw::DualYm2203Dual5205 => match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let bank = self.st.audio_bank & 0x07;
                    let idx = 0x10000 + usize::from(bank) * 0x4000 + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)],
                0xD800..=0xD801 => self.st.ym2203[0].read_port((address & 1) as u8),
                0xDC00..=0xDC01 => self.st.ym2203[1].read_port((address & 1) as u8),
                0xE400 => self.st.sound_latch[0],
                _ => 0xFF,
            },
            SoundHw::KodBYm2151Oki => match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let idx = 0x10000 + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)],
                0xE000..=0xE001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.read_port((address & 1) as u8)
                }
                0xE400 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.read_status()
                }
                0xE800 => self.st.sound_latch[0],
                _ => 0xFF,
            },
            SoundHw::StdYm2151Oki => match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let bank = self.st.audio_bank & self.st.kind.audio_bank_mask();
                    let idx = 0x10000 + usize::from(bank) * 0x4000 + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)],
                0xF000..=0xF001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.read_port((address & 1) as u8)
                }
                0xF002 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.read_status()
                }
                0xF008 => self.st.sound_latch[0],
                0xF00A => self.st.sound_latch[1],
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match self.st.sound_hw {
            SoundHw::Ym2151Dual5205Mux => match address {
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)] = value,
                0xD800..=0xD801 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.write_port((address & 1) as u8, value);
                }
                0xE000 => {
                    self.st.msm[0].set_reset((value & 0x20) != 0);
                    self.st.msm[1].set_reset((value & 0x10) != 0);
                    self.st.audio_bank = value & 0x0F;
                }
                0xE400 => self.st.msm_mux_data[0] = value,
                0xE800 => self.st.msm_mux_data[1] = value,
                _ => {}
            },
            SoundHw::DualYm2203Dual5205 => match address {
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)] = value,
                0xD800..=0xD801 => self.st.ym2203[0].write_port((address & 1) as u8, value),
                0xDC00..=0xDC01 => self.st.ym2203[1].write_port((address & 1) as u8, value),
                0xE000 => {
                    self.st.msm_mute[0] = (value & 0x08) != 0;
                    self.st.msm_mute[1] = (value & 0x10) != 0;
                    self.st.audio_bank = value & 0x07;
                }
                0xE800 => self.st.msm_sample_buf[0] = value,
                0xEC00 => self.st.msm_sample_buf[1] = value,
                _ => {}
            },
            SoundHw::KodBYm2151Oki => match address {
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)] = value,
                0xE000..=0xE001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.write_port((address & 1) as u8, value);
                }
                0xE400 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.write(value, &self.st.oki_rom);
                }
                _ => {}
            },
            SoundHw::StdYm2151Oki => match address {
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)] = value,
                0xF000..=0xF001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.write_port((address & 1) as u8, value);
                }
                0xF002 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.write(value, &self.st.oki_rom);
                }
                0xF004 => self.st.audio_bank = value & self.st.kind.audio_bank_mask(),
                0xF006 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.set_pin7((value & 1) != 0);
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        match self.st.sound_hw {
            SoundHw::Ym2151Dual5205Mux | SoundHw::DualYm2203Dual5205 => self.st.z80_irq_line,
            SoundHw::KodBYm2151Oki | SoundHw::StdYm2151Oki => {
                self.st.catch_up_ym2151(at);
                self.st.ym2151.irq()
            }
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        match self.st.sound_hw {
            SoundHw::Ym2151Dual5205Mux | SoundHw::DualYm2203Dual5205 => {
                if self.st.z80_irq_line {
                    at
                } else {
                    u64::MAX
                }
            }
            SoundHw::KodBYm2151Oki | SoundHw::StdYm2151Oki => {
                if self.st.ym2151.irq() {
                    at
                } else {
                    (at / 64 + 1) * 64
                }
            }
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.st.sound_hw == SoundHw::DualYm2203Dual5205 {
            self.st.z80_irq_line = false;
        }
        0xFF
    }
}

/// Complete CPS-1 bootleg (`cps1bl_5205` and `fcrash`) arcade board driver.
pub struct Cps1BootlegBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: Cps1BootlegState,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    cpu_speed_percent: u32,
    audio_sample_rem: u64,
}

impl Cps1BootlegBoard {
    /// Constructs a [`Cps1BootlegBoard`] from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions cannot be unpacked.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let kind = BootlegKind::from_shortname(shortname);
        let sound_hw = kind.sound_hw();
        let layout = find_rom_layout(shortname);

        let mut main_rom = require_unpacked(rom_set, layout, "maincpu")?;
        let mut gfx_raw = require_unpacked(rom_set, layout, "gfx")?;
        let audio_rom = unpack_named(rom_set, layout, "audiocpu").unwrap_or_default();
        let oki_rom = unpack_named(rom_set, layout, "oki").unwrap_or_default();

        // Per-set GFX/maincpu transforms from audited MAME cps1bl_5205.cpp.
        match kind {
            BootlegKind::CaptcommB2 => {
                // bitswap(x, 7, 6, 5, 2, 3, 4, 1, 0) on gfx[0..0x400000].
                let limit = gfx_raw.len().min(0x40_0000);
                for b in &mut gfx_raw[..limit] {
                    let x = *b;
                    let b4 = (x >> 4) & 1;
                    let b2 = (x >> 2) & 1;
                    *b = (x & !0x14) | (b2 << 4) | (b4 << 2);
                }
                // Patch to fix invisible startup test screen (MAME init_captcommb2).
                if main_rom.len() > 0x7B0 {
                    main_rom[0x65C] = 0x68;
                    main_rom[0x7B0] = 0x68;
                }
            }
            BootlegKind::Sf2B2
            | BootlegKind::Sf2CebSwapped
            | BootlegKind::Sf2Mdt
            | BootlegKind::Sf2Mdtb => {
                // Swap bytes (1 <-> 4) and (3 <-> 6) in every 8-byte GFX group (MAME init_sf2mdtb).
                for chunk in gfx_raw.as_chunks_mut::<8>().0 {
                    chunk.swap(1, 4);
                    chunk.swap(3, 6);
                }
            }
            _ => {}
        }

        let video_cfg = build_bootleg_video_cfg(kind, shortname);
        let vparams = BootlegVideoParams::for_kind(kind);

        let state = Cps1BootlegState {
            kind,
            sound_hw,
            video_cfg,
            sprite_base_live: vparams.sprite_base,
            vparams,
            main_rom,
            gfx_chunky: decode_gfx_chunky(&gfx_raw),
            audio_rom,
            oki_rom,
            main_ram: vec![0; 0x1_0000],
            extra_wram: vec![0; if kind.has_extra_wram() { 0x1_0000 } else { 0 }],
            bootleg_spr_ram: vec![0; if kind.has_separate_spriteram() { 0x2000 } else { 0 }],
            video: Cps1Video::new(),
            prio_buf: vec![0; (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
            z80_ram: vec![0; 0x0800],
            audio_bank: 0,
            sound_latch: [0; 2],
            z80_irq_line: false,
            z80_nmi_pending: false,
            ym2151: Ym2151::new(),
            ym2203: [Ym2203::new(), Ym2203::new()],
            oki: Oki6295::new(true),
            msm: [Msm5205::new(), Msm5205::new()],
            msm_mux_data: [0; 2],
            msm_mux_toggle: false,
            msm_sample_buf: [0; 2],
            msm_sample_sel: [0; 2],
            msm_mute: [false; 2],
            eeprom: Eeprom93c46::new(false),
            master_cycle: 0,
            ym2151_cycle: 0,
            ym2203_rem: 0,
            oki_master_cycle: 0,
            msm_master_rem: 0,
            render_audio_now: true,
            ym2151_buf: Vec::with_capacity(1024),
            ym2203_buf: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
            oki_buf: Vec::with_capacity(256),
            msm_buf: [Vec::with_capacity(256), Vec::with_capacity(256)],
            irq_vblank: false,
            input: FrameInput::default(),
            driver_cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
            audio_sample_rem: 0,
        };
        board.reset();
        Ok(board)
    }

    #[inline]
    fn target_m68k(&self, master: u64) -> u64 {
        let base = (u128::from(master) * u128::from(self.state.kind.m68k_clock_hz()))
            / u128::from(MASTER_CLOCK_HZ);
        if self.cpu_speed_percent == 100 {
            base as u64
        } else {
            ((base * u128::from(self.cpu_speed_percent)) / 100) as u64
        }
    }

    #[inline]
    fn target_z80(&self, master: u64) -> u64 {
        ((u128::from(master) * u128::from(self.state.kind.z80_clock_hz()))
            / u128::from(MASTER_CLOCK_HZ)) as u64
    }
}

impl ArcadeDriver for Cps1BootlegBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mhz = self.state.kind.m68k_clock_hz() / 1_000_000;
        match self.state.sound_hw {
            SoundHw::Ym2151Dual5205Mux => {
                format!("CPS-1 Bootleg (MC68000 {mhz} MHz + Z80 3.75 MHz + YM2151 + 2x MSM5205)")
            }
            SoundHw::DualYm2203Dual5205 => {
                format!("CPS-1 Bootleg (MC68000 {mhz} MHz + Z80 4 MHz + 2x YM2203 + 2x MSM5205)")
            }
            SoundHw::KodBYm2151Oki | SoundHw::StdYm2151Oki => {
                format!("CPS-1 Bootleg (MC68000 {mhz} MHz + Z80 3.58 MHz + YM2151 + OKI6295)")
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym2151_buf.clear();
        self.state.ym2203_buf[0].clear();
        self.state.ym2203_buf[1].clear();
        self.state.oki_buf.clear();
        self.state.msm_buf[0].clear();
        self.state.msm_buf[1].clear();

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_SCANLINE {
                if render_video {
                    self.state.render_fcrash_frame(&mut self.fb, self.frame_count);
                }
                let cfg = self.state.video_cfg;
                self.state.video.latch_objram(&cfg);
                self.state.irq_vblank = true;
                self.m68k.invalidate_irq_cache();
            }

            self.state.master_cycle += MASTER_CYCLES_PER_LINE;
            let mc = self.state.master_cycle;
            let m68k_until = self.target_m68k(mc);
            let z80_until = self.target_z80(mc);

            {
                let mut bus = BootlegM68kBus(&mut self.state);
                self.m68k.run(&mut bus, m68k_until);
            }

            self.state.step_ym2203_master(MASTER_CYCLES_PER_LINE);
            self.state.step_msm5205_master(MASTER_CYCLES_PER_LINE);
            if self.state.z80_nmi_pending {
                self.state.z80_nmi_pending = false;
                self.z80.nmi();
            }

            {
                let mut zbus = BootlegZ80Bus { st: &mut self.state, slice_master_cycle: mc };
                self.z80.run(&mut zbus, z80_until);
            }
        }

        let z80_end = self.z80.cycles();
        let master_end = self.state.master_cycle;
        self.state.catch_up_ym2151(z80_end);
        self.state.catch_up_oki(master_end);

        let num = u128::from(MASTER_CYCLES_PER_FRAME) * u128::from(DEFAULT_SAMPLE_RATE)
            + u128::from(self.audio_sample_rem);
        let out_frames = (num / u128::from(MASTER_CLOCK_HZ)) as usize;
        self.audio_sample_rem = (num % u128::from(MASTER_CLOCK_HZ)) as u64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.ym2151_buf,
                route(0.35 * 2.0, YM2151),
            );
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.ym2203_buf[0],
                256,
            );
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.ym2203_buf[1],
                256,
            );
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.oki_buf,
                route(0.30, MSM6295),
            );
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.msm_buf[0],
                route(0.25, MSM5205),
            );
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.msm_buf[1],
                route(0.25, MSM5205),
            );
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = BootlegM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_WIDTH, height: SCREEN_HEIGHT, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.state.kind.has_eeprom().then_some(&self.state.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.kind.has_eeprom() {
            let n = data.len().min(self.state.eeprom.data.len());
            self.state.eeprom.data[..n].copy_from_slice(&data[..n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CPBL", 1, |io, _| {
            self.frame_count.state(io);
            self.audio_sample_rem.state(io);
            self.m68k.state(io);
            self.z80.state(io);
            self.state.main_ram.state(io);
            self.state.extra_wram.state(io);
            self.state.bootleg_spr_ram.state(io);
            let mut sb = self.state.sprite_base_live as u32;
            sb.state(io);
            self.state.sprite_base_live = sb as usize;
            self.state.video.state(io);
            self.state.z80_ram.state(io);
            self.state.audio_bank.state(io);
            self.state.sound_latch.state(io);
            self.state.z80_irq_line.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.ym2151.state(io);
            self.state.ym2203[0].state(io);
            self.state.ym2203[1].state(io);
            self.state.oki.state(io);
            self.state.msm[0].state(io);
            self.state.msm[1].state(io);
            self.state.msm_mux_data.state(io);
            self.state.msm_mux_toggle.state(io);
            self.state.msm_sample_buf.state(io);
            self.state.msm_sample_sel.state(io);
            self.state.msm_mute.state(io);
            self.state.eeprom.state(io);
            self.state.master_cycle.state(io);
            self.state.ym2151_cycle.state(io);
            self.state.ym2203_rem.state(io);
            self.state.oki_master_cycle.state(io);
            self.state.msm_master_rem.state(io);
            self.state.irq_vblank.state(io);
            self.mixer.state(io);
        });
    }
}
