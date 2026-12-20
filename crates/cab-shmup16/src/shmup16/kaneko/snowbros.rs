//! Snow Bros (Toaplan / Kaneko Pandora) and SemiCom / Barko / Syrmex / Nunal arcade board driver.
//!
//! Covers all 34 sets from MAME `kaneko/snowbros.cpp`:
//! - **Snow Bros. (`snowbros*`)** and **Come Back Toto (`toto`)**: M68000 @ 8 MHz, Z80 @ 6 MHz,
//!   YM3812 @ 3 MHz, Kaneko Pandora sprite chip, 256-entry `xBGR_555` palette, 57.5 Hz video.
//! - **The Winter Bobble (`wintbob`, `snowbroswb`)**: M68000 @ 10 MHz, bootleg sprite hardware.
//! - **SemiCom / Jeil / K1 Soft (`hyperpac*`, `cookbib2*`, `cookbib3`, `toppyrap`, `pzlbreak*`,
//!   `suhosong`, `twinkle*`, `3in1semi*`, `mcheonru`, `moremore`, `moremorp`, `finalttr`,
//!   `sutjarod`, `gwasu`, `4in1boot`)**: M68000 @ 12 MHz, Z80 @ 4 MHz (3.579545 MHz on
//!   `finalttr`), YM2151 + OKI M6295, Kaneko Pandora with SemiCom tile layout, and AT89C52
//!   MCU (`forge-mcs51`) or reset-copied `protdata` table.
//! - **Barko (`honeydol`, `twinadv*`, `multi96`)**: M68000 @ 12 MHz, Z80 @ 4 MHz, bootleg
//!   interleaved 4bpp/8bpp sprite hardware, YM3812/OKI M6295 audio.
//! - **Snow Bros. 3 / Ball Boy (`snowbro3`, `ballboy*`)**: M68000 @ 12 MHz, address-scrambled
//!   program ROM, 4bpp + 8bpp bootleg sprites, banked OKI M6295 music/SFX controller.
//! - **Puzzle Yutnori (`yutnori`)**: M68000 @ 8 MHz, Kaneko Pandora, protection response register.

#![forbid(unsafe_code)]

use std::sync::Arc;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, OPL, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::chips::{
    KanekoPandora, PandoraGfxLayout, decode_16x16x4_msb, decode_16x16x4_wintbob, state_u16_slice,
    xbgr555_to_rgba,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier registered for the Snow Bros / SemiCom hardware family.
pub const DRIVER_ID: &str = "snowbros";

/// Constructs a Snow Bros / SemiCom board instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SnowBrosBoard::new(rom_set, config)?))
}

const WIDTH: usize = 256;
const HEIGHT: usize = 224;
const Y_OFFSET: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SnowVariant {
    SnowBros,
    Toto,
    WintBob,
    SemiCom,
    SemiComMcu,
    SemiProt,
    FinalTtr,
    FourInOne,
    HoneyDol,
    TwinAdv,
    SnowBro3,
    Yutnori,
}

#[derive(Debug, Clone, Copy)]
struct SnowConfig {
    variant: SnowVariant,
    m68k_hz: u64,
    z80_hz: u64,
    ym_hz: u64,
    oki_hz: u64,
    refresh_hz: f64,
    total_lines: usize,
    active_high_inputs: bool,
    suhosong_inputs: bool,
    ballboy3p_inputs: bool,
    dsw1_default: u8,
    dsw2_default: u8,
    ram_size: usize,
    pal_entries: usize,
    bg_pen: u8,
    prot_base_words: usize,
    read_200000: Option<u16>,
    cookbib3_sound_reorder: bool,
    sutjarod_patch: bool,
    gwasu_patch: bool,
    has_vblank_dsw_bit: bool,
    unmap_flipscreen: bool,
}

impl SnowConfig {
    fn for_shortname(name: &str) -> Self {
        let mut cfg = Self {
            variant: SnowVariant::SnowBros,
            m68k_hz: 8_000_000,
            z80_hz: 6_000_000,
            ym_hz: 3_000_000,
            oki_hz: 0,
            refresh_hz: 57.5,
            total_lines: 262,
            active_high_inputs: false,
            suhosong_inputs: false,
            ballboy3p_inputs: false,
            dsw1_default: 0xFE,
            dsw2_default: 0xFF,
            ram_size: 0x4000,
            pal_entries: 256,
            bg_pen: 0xF0,
            prot_base_words: 0xF000 / 2,
            read_200000: None,
            cookbib3_sound_reorder: false,
            sutjarod_patch: false,
            gwasu_patch: false,
            has_vblank_dsw_bit: false,
            unmap_flipscreen: false,
        };

        match name {
            "snowbros" | "snowbrosa" | "snowbrosb" | "snowbrosc" => {
                cfg.dsw1_default = 0xFE;
                cfg.dsw2_default = 0xFF;
            }
            "snowbrosj" | "snowbrosd" => {
                cfg.dsw1_default = 0xFF;
                cfg.dsw2_default = 0xFF;
            }
            "toto" => {
                cfg.variant = SnowVariant::Toto;
                cfg.dsw1_default = 0xFE;
                cfg.dsw2_default = 0xFF;
            }
            "wintbob" | "snowbroswb" => {
                cfg.variant = SnowVariant::WintBob;
                cfg.m68k_hz = 10_000_000;
                cfg.dsw1_default = 0xFE;
                cfg.dsw2_default = 0xFF;
            }
            "honeydol" => {
                cfg.variant = SnowVariant::HoneyDol;
                cfg.m68k_hz = 12_000_000;
                cfg.z80_hz = 4_000_000;
                cfg.ym_hz = 3_000_000;
                cfg.oki_hz = 1_000_000;
                cfg.ram_size = 0x10000;
                cfg.pal_entries = 1024;
                cfg.dsw1_default = 0xFF;
                cfg.dsw2_default = 0xEF;
                cfg.has_vblank_dsw_bit = true;
            }
            "twinadv" | "twinadvk" | "multi96" => {
                cfg.variant = SnowVariant::TwinAdv;
                cfg.m68k_hz = 12_000_000;
                cfg.z80_hz = 4_000_000;
                cfg.ym_hz = 0;
                cfg.oki_hz = 1_000_000;
                cfg.ram_size = 0x10000;
                cfg.dsw1_default = 0xFF;
                cfg.dsw2_default = 0xFF;
                cfg.has_vblank_dsw_bit = true;
            }
            "finalttr" => {
                cfg.variant = SnowVariant::FinalTtr;
                cfg.m68k_hz = 12_000_000;
                cfg.z80_hz = 3_579_545;
                cfg.ym_hz = 3_579_545;
                cfg.oki_hz = 999_900;
                cfg.ram_size = 0x4000;
                cfg.prot_base_words = 0x2000 / 2;
                cfg.dsw1_default = 0xFF;
                cfg.dsw2_default = 0xFF;
            }
            "4in1boot" => {
                cfg.variant = SnowVariant::FourInOne;
                cfg.m68k_hz = 12_000_000;
                cfg.z80_hz = 4_000_000;
                cfg.ym_hz = 4_000_000;
                cfg.oki_hz = 1_000_000;
                cfg.ram_size = 0x10000;
                cfg.read_200000 = Some(0x0202);
                cfg.dsw1_default = 0xFE;
                cfg.dsw2_default = 0x83;
            }
            "snowbro3" | "ballboy" | "ballboy3p" => {
                cfg.variant = SnowVariant::SnowBro3;
                cfg.m68k_hz = 12_000_000;
                cfg.z80_hz = 0;
                cfg.ym_hz = 0;
                cfg.oki_hz = 1_000_000;
                cfg.refresh_hz = 60.0;
                cfg.total_lines = 256;
                cfg.ram_size = 0x4000;
                cfg.pal_entries = 512;
                cfg.dsw1_default = 0xFF;
                cfg.dsw2_default = 0xFF;
                if name == "ballboy3p" {
                    cfg.ballboy3p_inputs = true;
                    cfg.unmap_flipscreen = true;
                }
            }
            "yutnori" => {
                cfg.variant = SnowVariant::Yutnori;
                cfg.m68k_hz = 8_000_000;
                cfg.z80_hz = 0;
                cfg.ym_hz = 0;
                cfg.oki_hz = 1_000_000;
                cfg.ram_size = 0x10000;
                cfg.dsw1_default = 0xFF;
                cfg.dsw2_default = 0xFF;
            }
            _ => {
                cfg.m68k_hz = 12_000_000;
                cfg.z80_hz = 4_000_000;
                cfg.ym_hz = 4_000_000;
                cfg.oki_hz = 1_000_000;
                cfg.ram_size = 0x10000;
                cfg.active_high_inputs = true;
                cfg.dsw1_default = 0xFE;
                cfg.dsw2_default = 0x80;
                match name {
                    "hyperpac" => {
                        cfg.variant = SnowVariant::SemiComMcu;
                        cfg.prot_base_words = 0xE000 / 2;
                        cfg.dsw2_default = 0x00;
                    }
                    "hyperpacb" => {
                        cfg.variant = SnowVariant::SemiCom;
                        cfg.dsw2_default = 0x00;
                    }
                    "cookbib2" | "cookbib2a" => {
                        cfg.variant = SnowVariant::SemiComMcu;
                        cfg.prot_base_words = 0xF000 / 2;
                        cfg.dsw2_default = 0x00;
                    }
                    "cookbib2b" | "cookbib2c" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.dsw2_default = 0x00;
                    }
                    "toppyrap" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.dsw1_default = 0xFC;
                        cfg.dsw2_default = 0xEF;
                    }
                    "sutjarod" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.sutjarod_patch = true;
                        cfg.dsw1_default = 0xFF;
                        cfg.dsw2_default = 0xFF;
                    }
                    "gwasu" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.gwasu_patch = true;
                        cfg.dsw1_default = 0xFE;
                        cfg.dsw2_default = 0xFF;
                    }
                    "cookbib3" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.read_200000 = Some(0x2A2A);
                        cfg.cookbib3_sound_reorder = true;
                    }
                    "pzlbreak" | "pzlbreaka" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.bg_pen = 0xC0;
                    }
                    "suhosong" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.suhosong_inputs = true;
                        cfg.dsw1_default = 0x80;
                        cfg.dsw2_default = 0x00;
                    }
                    "twinkle" | "twinklea" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.dsw2_default = 0x92;
                    }
                    "3in1semi" | "3in1semia" | "moremore" | "moremorp" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.read_200000 = Some(0x000A);
                    }
                    "mcheonru" => {
                        cfg.variant = SnowVariant::SemiProt;
                        cfg.read_200000 = Some(0x000A);
                        cfg.dsw2_default = 0xFF;
                    }
                    _ => {
                        cfg.variant = SnowVariant::SemiProt;
                    }
                }
            }
        }
        cfg
    }

    /// Whether a write at `$400000` sets the flip screen: MAME `snowbros.cpp` maps it on the
    /// Snow Bros, Wint Bob, Twin Adventure and Snow Bros 3 boards only (`hyperpac_map` and
    /// `finalttr_map` leave it unmapped, Honey Doll acknowledges IRQ 4 there).
    const fn has_flip_register(self) -> bool {
        !self.unmap_flipscreen
            && matches!(
                self.variant,
                SnowVariant::SnowBros
                    | SnowVariant::Toto
                    | SnowVariant::WintBob
                    | SnowVariant::TwinAdv
                    | SnowVariant::SnowBro3
            )
    }

    const fn uses_pandora(self) -> bool {
        matches!(
            self.variant,
            SnowVariant::SnowBros
                | SnowVariant::Toto
                | SnowVariant::SemiCom
                | SnowVariant::SemiComMcu
                | SnowVariant::SemiProt
                | SnowVariant::FinalTtr
                | SnowVariant::FourInOne
                | SnowVariant::Yutnori
        )
    }

    const fn uses_ym3812(self) -> bool {
        matches!(
            self.variant,
            SnowVariant::SnowBros
                | SnowVariant::Toto
                | SnowVariant::WintBob
                | SnowVariant::HoneyDol
        )
    }

    const fn uses_ym2151(self) -> bool {
        matches!(
            self.variant,
            SnowVariant::SemiCom
                | SnowVariant::SemiComMcu
                | SnowVariant::SemiProt
                | SnowVariant::FinalTtr
                | SnowVariant::FourInOne
        )
    }

    const fn latch_triggers_nmi(self) -> bool {
        matches!(
            self.variant,
            SnowVariant::SnowBros
                | SnowVariant::Toto
                | SnowVariant::WintBob
                | SnowVariant::HoneyDol
                | SnowVariant::TwinAdv
        )
    }
}

fn decode_16x16x8_honeydol(src: &[u8], code: usize, x: usize, y: usize) -> u8 {
    let half = src.len() / 2;
    let tiles = half / 128;
    if tiles == 0 {
        return 0;
    }
    const XOFF: [usize; 16] = [0, 4, 8, 12, 16, 20, 24, 28, 256, 260, 264, 268, 272, 276, 280, 284];
    const YOFF: [usize; 16] =
        [0, 32, 64, 96, 128, 160, 192, 224, 512, 544, 576, 608, 640, 672, 704, 736];
    let t = code % tiles;
    let bit_hi = t * 1024 + YOFF[y] + XOFF[x];
    let bit_lo = half * 8 + bit_hi;
    let b_hi = src[bit_hi >> 3];
    let b_lo = src[bit_lo >> 3];
    let hi = if (bit_hi & 7) == 0 { b_hi >> 4 } else { b_hi & 0x0F };
    let lo = if (bit_lo & 7) == 0 { b_lo >> 4 } else { b_lo & 0x0F };
    (hi << 4) | lo
}

fn decode_16x16x8_sb3(src: &[u8], code: usize, x: usize, y: usize) -> u8 {
    let tiles = src.len() / 256;
    if tiles == 0 {
        return 0;
    }
    const XOFF: [usize; 16] =
        [0, 4, 16, 20, 32, 36, 48, 52, 512, 516, 528, 532, 544, 548, 560, 564];
    const YOFF: [usize; 16] =
        [0, 64, 128, 192, 256, 320, 384, 448, 1024, 1088, 1152, 1216, 1280, 1344, 1408, 1472];
    let t = code % tiles;
    let bit0 = t * 2048 + YOFF[y] + XOFF[x];
    let b0 = src[bit0 >> 3];
    let b1 = src[(bit0 + 8) >> 3];
    let lo = if (bit0 & 7) == 0 { b0 >> 4 } else { b0 & 0x0F };
    let hi = if ((bit0 + 8) & 7) == 0 { b1 >> 4 } else { b1 & 0x0F };
    (hi << 4) | lo
}

fn bitswap_toto(b: u8) -> u8 {
    (b & 0xE7) | ((b & 0x08) << 1) | ((b & 0x10) >> 1)
}

fn bitswap_sb3_addr(i: usize) -> usize {
    let hi = i & !0x1E;
    let b4 = (i >> 3) & 1;
    let b3 = (i >> 4) & 1;
    let b2 = (i >> 1) & 1;
    let b1 = (i >> 2) & 1;
    hi | (b4 << 4) | (b3 << 3) | (b2 << 2) | (b1 << 1)
}

struct SnowState {
    cfg: SnowConfig,
    main_rom: Arc<[u8]>,
    sound_rom: Arc<[u8]>,
    mcu_rom: Arc<[u8]>,
    protdata: Arc<[u8]>,
    oki_rom_full: Arc<[u8]>,
    oki_window: Vec<u8>,
    oki2_rom: Arc<[u8]>,
    gfx1_rom: Arc<[u8]>,
    gfx2_rom: Arc<[u8]>,

    ram: Vec<u16>,
    sound_ram: [u8; 0x800],
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    pandora: KanekoPandora,
    bootleg_spriteram: Vec<u16>,
    flip_screen: bool,

    irq_mask: u8,
    soundlatch_main_to_snd: u8,
    soundlatch_snd_to_main: u8,
    sound_nmi_pending: bool,
    sound_irq_pending: bool,

    semicom_prot_offset: u8,
    yutnori_prot_val: u16,

    twinadv_oki_bank: u8,
    sb3_oki_bank: u8,
    sb3_music_playing: bool,
    sb3_music: u8,

    ym3812: Opl,
    ym2151: Ym2151,
    ym2151_addr: u8,
    oki0: Oki6295,
    oki1: Oki6295,

    in_vblank: bool,
    dsw1: u8,
    dsw2: u8,
    input: FrameInput,
}

impl SnowState {
    fn rebuild_oki_window(&mut self) {
        self.oki_window.resize(0x40000, 0);
        if self.oki_rom_full.is_empty() {
            self.oki_window.fill(0);
            return;
        }
        match self.cfg.variant {
            SnowVariant::TwinAdv => {
                let base = usize::from(self.twinadv_oki_bank & 1) * 0x40000;
                let end = (base + 0x40000).min(self.oki_rom_full.len());
                if base < end {
                    let len = end - base;
                    self.oki_window[..len].copy_from_slice(&self.oki_rom_full[base..end]);
                    if len < 0x40000 {
                        self.oki_window[len..].fill(0);
                    }
                }
            }
            SnowVariant::SnowBro3 => {
                let fixed_len = 0x20000usize.min(self.oki_rom_full.len());
                self.oki_window[..fixed_len].copy_from_slice(&self.oki_rom_full[..fixed_len]);
                let bank_base = 0x20000 + usize::from(self.sb3_oki_bank.min(2)) * 0x20000;
                let end = (bank_base + 0x20000).min(self.oki_rom_full.len());
                if bank_base < end {
                    let len = end - bank_base;
                    self.oki_window[0x20000..0x20000 + len]
                        .copy_from_slice(&self.oki_rom_full[bank_base..end]);
                    if len < 0x20000 {
                        self.oki_window[0x20000 + len..].fill(0);
                    }
                } else {
                    self.oki_window[0x20000..].fill(0);
                }
            }
            _ => {
                let len = 0x40000usize.min(self.oki_rom_full.len());
                self.oki_window[..len].copy_from_slice(&self.oki_rom_full[..len]);
                if len < 0x40000 {
                    self.oki_window[len..].fill(0);
                }
            }
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.sound_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.pandora.bg_pen = self.cfg.bg_pen;
        self.pandora.reset();
        self.bootleg_spriteram.fill(0);
        self.flip_screen = false;
        self.irq_mask = 0;
        self.soundlatch_main_to_snd = 0;
        self.soundlatch_snd_to_main = 0;
        self.sound_nmi_pending = false;
        self.sound_irq_pending = false;
        self.semicom_prot_offset = 0;
        self.yutnori_prot_val = 0;
        self.twinadv_oki_bank = 0;
        self.sb3_oki_bank = 0;
        self.sb3_music_playing = false;
        self.sb3_music = 0;
        self.in_vblank = false;

        self.ym3812.reset();
        self.ym2151.reset();
        self.ym2151_addr = 0;
        self.oki0.reset();
        self.oki1.reset();
        self.rebuild_oki_window();

        if matches!(self.cfg.variant, SnowVariant::SemiProt | SnowVariant::FinalTtr)
            && !self.protdata.is_empty()
        {
            let words = (self.protdata.len() / 2).min(0x100);
            let base = self.cfg.prot_base_words;
            for i in 0..words {
                if base + i < self.ram.len() {
                    self.ram[base + i] =
                        u16::from_be_bytes([self.protdata[i * 2], self.protdata[i * 2 + 1]]);
                }
            }
        }
    }

    #[inline]
    fn write_palette(&mut self, word_idx: usize, val: u16) {
        if word_idx < self.palette_ram.len() {
            self.palette_ram[word_idx] = val;
            self.palette_rgba[word_idx] = xbgr555_to_rgba(val);
        }
    }

    fn read_dsw1_port(&self) -> u16 {
        let mut lo = self.dsw1;
        if self.cfg.ballboy3p_inputs {
            let p3 = self.input.pads[2];
            lo = 0x7F;
            if p3.has(ArcadePad::UP) {
                lo &= !0x01;
            }
            if p3.has(ArcadePad::DOWN) {
                lo &= !0x02;
            }
            if p3.has(ArcadePad::LEFT) {
                lo &= !0x04;
            }
            if p3.has(ArcadePad::RIGHT) {
                lo &= !0x08;
            }
            if p3.has(ArcadePad::BTN1) {
                lo &= !0x10;
            }
            if p3.has(ArcadePad::BTN2) {
                lo &= !0x20;
            }
            if p3.has(ArcadePad::BTN3) {
                lo &= !0x40;
            }
        } else if self.input.service_active {
            if self.cfg.active_high_inputs {
                lo &= !0x80;
            } else if matches!(
                self.cfg.variant,
                SnowVariant::SnowBros | SnowVariant::Toto | SnowVariant::WintBob
            ) {
                lo &= !0x04;
            }
        }

        let p1 = self.input.pads[0];
        let mut hi: u8 = if self.cfg.active_high_inputs { 0x00 } else { 0x7F };
        if self.cfg.suhosong_inputs {
            if p1.has(ArcadePad::BTN4) {
                hi |= 0x01;
            }
            if p1.has(ArcadePad::BTN1) {
                hi |= 0x02;
            }
            if p1.has(ArcadePad::BTN2) {
                hi |= 0x04;
            }
            if p1.has(ArcadePad::BTN3) {
                hi |= 0x08;
            }
            if p1.has(ArcadePad::BTN6) {
                hi |= 0x20;
            }
        } else {
            let mut bits = 0u8;
            if p1.has(ArcadePad::UP) {
                bits |= 0x01;
            }
            if p1.has(ArcadePad::DOWN) {
                bits |= 0x02;
            }
            if p1.has(ArcadePad::LEFT) {
                bits |= 0x04;
            }
            if p1.has(ArcadePad::RIGHT) {
                bits |= 0x08;
            }
            if p1.has(ArcadePad::BTN1) {
                bits |= 0x10;
            }
            if p1.has(ArcadePad::BTN2) {
                bits |= 0x20;
            }
            if p1.has(ArcadePad::BTN3) {
                bits |= 0x40;
            }
            if self.cfg.active_high_inputs {
                hi |= bits;
            } else {
                hi &= !bits;
            }
        }

        if self.cfg.has_vblank_dsw_bit && self.in_vblank {
            hi |= 0x80;
        }
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn read_dsw2_port(&self) -> u16 {
        let mut lo = self.dsw2;
        if self.input.service_active
            && matches!(self.cfg.variant, SnowVariant::FourInOne | SnowVariant::Yutnori)
        {
            lo &= !0x80;
        }
        let p2 = self.input.pads[1];
        let mut hi: u8 = if self.cfg.active_high_inputs { 0x00 } else { 0x7F };
        if !self.cfg.suhosong_inputs {
            let mut bits = 0u8;
            if p2.has(ArcadePad::UP) {
                bits |= 0x01;
            }
            if p2.has(ArcadePad::DOWN) {
                bits |= 0x02;
            }
            if p2.has(ArcadePad::LEFT) {
                bits |= 0x04;
            }
            if p2.has(ArcadePad::RIGHT) {
                bits |= 0x08;
            }
            if p2.has(ArcadePad::BTN1) {
                bits |= 0x10;
            }
            if p2.has(ArcadePad::BTN2) {
                bits |= 0x20;
            }
            if p2.has(ArcadePad::BTN3) {
                bits |= 0x40;
            }
            if self.cfg.active_high_inputs {
                hi |= bits;
            } else {
                hi &= !bits;
            }
        }
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn read_system_port(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let p3 = self.input.pads[2];

        let hi: u8 = if self.cfg.active_high_inputs {
            let mut v = 0xF0u8;
            if self.cfg.suhosong_inputs {
                if p1.has(ArcadePad::START) || p1.has(ArcadePad::BTN5) {
                    v |= 0x01;
                }
            } else {
                if p1.has(ArcadePad::START) {
                    v |= 0x01;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x02;
                }
            }
            if p1.has(ArcadePad::COIN) {
                v |= 0x04;
            }
            if p2.has(ArcadePad::COIN) {
                v |= 0x08;
            }
            v
        } else {
            let mut v = 0xFFu8;
            if p1.has(ArcadePad::START) {
                v &= !0x01;
            }
            if p2.has(ArcadePad::START) {
                v &= !0x02;
            }
            if p1.has(ArcadePad::COIN) {
                v &= !0x04;
            }
            if p2.has(ArcadePad::COIN) {
                v &= !0x08;
            }
            if self.cfg.ballboy3p_inputs && p3.has(ArcadePad::START) {
                v &= !0x10;
            }
            v
        };
        (u16::from(hi) << 8) | 0xFF
    }

    fn sb3_play_music(&mut self, data: u8) {
        self.sb3_music = data;
        match data {
            0x23 | 0x26 => {
                self.sb3_oki_bank = 0;
                self.rebuild_oki_window();
                self.sb3_music_playing = true;
            }
            0x24 => {
                self.sb3_oki_bank = 1;
                self.rebuild_oki_window();
                self.sb3_music_playing = true;
            }
            0x25 | 0x27..=0x2D => {
                self.sb3_oki_bank = 2;
                self.rebuild_oki_window();
                self.sb3_music_playing = true;
            }
            0x2E => {
                self.sb3_music_playing = false;
            }
            _ => {}
        }
    }

    fn sb3_play_sound(&mut self, data: u8) {
        let status = self.oki0.read_status();
        if (status & 0x01) == 0 {
            self.oki0.write(0x80 | data, &self.oki_window);
            self.oki0.write(0x12, &self.oki_window);
        } else if (status & 0x02) == 0 {
            self.oki0.write(0x80 | data, &self.oki_window);
            self.oki0.write(0x22, &self.oki_window);
        } else if (status & 0x04) == 0 {
            self.oki0.write(0x80 | data, &self.oki_window);
            self.oki0.write(0x42, &self.oki_window);
        }
    }

    fn sb3_sound_w(&mut self, data: u16) {
        if data == 0x00FE {
            self.sb3_music_playing = false;
            self.oki0.write(0x78, &self.oki_window);
        } else {
            let cmd = (data >> 8) as u8;
            if cmd <= 0x21 {
                self.sb3_play_sound(cmd);
            }
            if (0x22..=0x31).contains(&cmd) {
                self.sb3_play_music(cmd);
            }
            if (0x30..=0x51).contains(&cmd) {
                self.sb3_play_sound(cmd - 0x30);
            }
            if (0x52..=0x5F).contains(&cmd) {
                self.sb3_play_music(cmd - 0x30);
            }
        }
    }

    fn sb3_tick_music(&mut self) {
        let status = self.oki0.read_status();
        if self.sb3_music_playing {
            if (status & 0x08) == 0 {
                self.oki0.write(0x80 | self.sb3_music, &self.oki_window);
                self.oki0.write(0x82, &self.oki_window);
            }
        } else if (status & 0x08) != 0 {
            self.oki0.write(0x40, &self.oki_window);
        }
    }

    fn read_m68k_word_inner(&self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.cfg.variant {
            SnowVariant::HoneyDol => match a {
                0x00_0000..=0x03_FFFE => {
                    let off = a as usize;
                    if off + 1 < self.main_rom.len() {
                        u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                    } else {
                        0xFFFF
                    }
                }
                0x10_0000..=0x10_FFFE => {
                    let idx = ((a - 0x10_0000) >> 1) as usize;
                    self.ram.get(idx).copied().unwrap_or(0)
                }
                0x90_0000 => self.read_dsw1_port(),
                0x90_0002 => self.read_dsw2_port(),
                0x90_0004 => self.read_system_port(),
                0xA0_0000..=0xA0_07FE => {
                    let idx = ((a - 0xA0_0000) >> 1) as usize;
                    self.palette_ram.get(idx).copied().unwrap_or(0)
                }
                0xB0_0000..=0xB0_1FFE => {
                    let idx = ((a - 0xB0_0000) >> 1) as usize;
                    self.bootleg_spriteram.get(idx).copied().unwrap_or(0)
                }
                _ => 0,
            },
            SnowVariant::Yutnori => match a {
                0x00_0000..=0x07_FFFE => {
                    let off = a as usize;
                    if off + 1 < self.main_rom.len() {
                        u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                    } else {
                        0xFFFF
                    }
                }
                0x20_0000 => match self.yutnori_prot_val {
                    0x33 => 0x00CC,
                    0x60 => 0x00F9,
                    0xB8 => 0x0074,
                    _ => 0,
                },
                0x30_0000 => self.read_dsw1_port(),
                0x30_0002 => self.read_dsw2_port(),
                0x30_0004 => self.read_system_port(),
                0x50_0000..=0x50_01FE => {
                    let idx = ((a - 0x50_0000) >> 1) as usize;
                    self.palette_ram.get(idx).copied().unwrap_or(0)
                }
                0x60_0000..=0x60_1FFE => {
                    let off = ((a - 0x60_0000) >> 1) as usize;
                    self.pandora.read16_lsb(off)
                }
                0x70_0000..=0x70_FFFE => {
                    let idx = ((a - 0x70_0000) >> 1) as usize;
                    self.ram.get(idx).copied().unwrap_or(0)
                }
                _ => 0,
            },
            _ => match a {
                0x00_0000..=0x0F_FFFE => {
                    let off = a as usize;
                    if off + 1 < self.main_rom.len() {
                        u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                    } else {
                        0xFFFF
                    }
                }
                0x10_0000..=0x10_FFFE => {
                    let idx = (((a - 0x10_0000) >> 1) as usize) % self.ram.len();
                    self.ram[idx]
                }
                0x20_0000 => self.cfg.read_200000.unwrap_or(0),
                0x30_0000 => {
                    if self.cfg.variant == SnowVariant::SnowBro3 {
                        0x0003
                    } else {
                        u16::from(self.soundlatch_snd_to_main)
                    }
                }
                0x50_0000 => self.read_dsw1_port(),
                0x50_0002 => self.read_dsw2_port(),
                0x50_0004 => self.read_system_port(),
                0x50_0006 if self.cfg.variant == SnowVariant::Toto => 0x0700,
                0x60_0000..=0x60_03FE => {
                    let idx = (((a - 0x60_0000) >> 1) as usize) % self.palette_ram.len();
                    self.palette_ram[idx]
                }
                0x70_0000..=0x70_21FE => {
                    let off = ((a - 0x70_0000) >> 1) as usize;
                    if self.cfg.uses_pandora() {
                        if off < 0x1000 { self.pandora.read16_lsb(off) } else { 0 }
                    } else {
                        self.bootleg_spriteram.get(off).copied().unwrap_or(0)
                    }
                }
                _ => 0,
            },
        }
    }

    fn write_m68k_word_inner(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match self.cfg.variant {
            SnowVariant::HoneyDol => match a {
                0x10_0000..=0x10_FFFE => {
                    let idx = ((a - 0x10_0000) >> 1) as usize;
                    if idx < self.ram.len() {
                        self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
                    }
                }
                0x30_0000 if (mask & 0x00FF) != 0 => {
                    self.soundlatch_main_to_snd = (val & 0xFF) as u8;
                    self.sound_nmi_pending = true;
                }
                0x40_0000 => self.irq_mask &= !(1 << 4),
                0x50_0000 => self.irq_mask &= !(1 << 3),
                0x60_0000 => self.irq_mask &= !(1 << 2),
                0xA0_0000..=0xA0_07FE => {
                    let idx = ((a - 0xA0_0000) >> 1) as usize;
                    if idx < self.palette_ram.len() {
                        let next = (self.palette_ram[idx] & !mask) | (val & mask);
                        self.write_palette(idx, next);
                    }
                }
                0xB0_0000..=0xB0_1FFE => {
                    let idx = ((a - 0xB0_0000) >> 1) as usize;
                    if idx < self.bootleg_spriteram.len() {
                        self.bootleg_spriteram[idx] =
                            (self.bootleg_spriteram[idx] & !mask) | (val & mask);
                    }
                }
                _ => {}
            },
            SnowVariant::Yutnori => match a {
                0x20_0000 => self.yutnori_prot_val = val,
                0x50_0000..=0x50_01FE => {
                    let idx = ((a - 0x50_0000) >> 1) as usize;
                    if idx < self.palette_ram.len() {
                        let next = (self.palette_ram[idx] & !mask) | (val & mask);
                        self.write_palette(idx, next);
                    }
                }
                0x60_0000..=0x60_1FFE => {
                    let off = ((a - 0x60_0000) >> 1) as usize;
                    self.pandora.write16_lsb(off, val, mask);
                }
                0x70_0000..=0x70_FFFE => {
                    let idx = ((a - 0x70_0000) >> 1) as usize;
                    if idx < self.ram.len() {
                        self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
                    }
                }
                0x80_0000 => self.irq_mask &= !(1 << 4),
                0x90_0000 => self.irq_mask &= !(1 << 3),
                0xA0_0000 => self.irq_mask &= !(1 << 2),
                _ => {}
            },
            _ => match a {
                0x10_0000..=0x10_FFFE => {
                    let idx = (((a - 0x10_0000) >> 1) as usize) % self.ram.len();
                    self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
                }
                0x30_0000 => {
                    if self.cfg.variant == SnowVariant::SnowBro3 {
                        self.sb3_sound_w(val);
                    } else if (mask & 0x00FF) != 0 {
                        self.soundlatch_main_to_snd = (val & 0xFF) as u8;
                        if self.cfg.latch_triggers_nmi() {
                            self.sound_nmi_pending = true;
                        }
                    }
                }
                0x40_0000 if self.cfg.has_flip_register() && (mask & 0xFF00) != 0 => {
                    let byte = (val >> 8) as u8;
                    let flipped = (byte & 0x80) == 0;
                    if self.cfg.uses_pandora() {
                        self.pandora.flip_screen = flipped;
                    } else {
                        self.flip_screen = flipped;
                    }
                }
                0x60_0000..=0x60_03FE => {
                    let idx = (((a - 0x60_0000) >> 1) as usize) % self.palette_ram.len();
                    let next = (self.palette_ram[idx] & !mask) | (val & mask);
                    self.write_palette(idx, next);
                }
                0x70_0000..=0x70_21FE => {
                    let off = ((a - 0x70_0000) >> 1) as usize;
                    if self.cfg.uses_pandora() {
                        if off < 0x1000 {
                            self.pandora.write16_lsb(off, val, mask);
                        }
                    } else if off < self.bootleg_spriteram.len() {
                        self.bootleg_spriteram[off] =
                            (self.bootleg_spriteram[off] & !mask) | (val & mask);
                    }
                }
                0x80_0000 => self.irq_mask &= !(1 << 4),
                0x90_0000 => self.irq_mask &= !(1 << 3),
                0xA0_0000 => self.irq_mask &= !(1 << 2),
                _ => {}
            },
        }
    }
}

impl M68kBus for SnowState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let word = self.read_m68k_word_inner(addr);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { (word & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_m68k_word_inner(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_m68k_word_inner(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_m68k_word_inner(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_m68k_word_inner(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if (self.irq_mask & (1 << 4)) != 0 {
            4
        } else if (self.irq_mask & (1 << 3)) != 0 {
            3
        } else if (self.irq_mask & (1 << 2)) != 0 {
            2
        } else {
            0
        }
    }
}

struct SnowZ80Bus<'a> {
    st: &'a mut SnowState,
}

impl Z80Bus for SnowZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if self.st.cfg.uses_ym2151() {
            match addr {
                0x0000..=0xCFFF => {
                    self.st.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.st.sound_ram[usize::from(addr - 0xD000)],
                0xF000 | 0xF001 => self.st.ym2151.status,
                0xF002 => self.st.oki0.read_status(),
                0xF008 => self.st.soundlatch_main_to_snd,
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x7FFF => {
                    self.st.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0x8000..=0x87FF => self.st.sound_ram[usize::from(addr - 0x8000)],
                0xE010 if self.st.cfg.variant == SnowVariant::HoneyDol => {
                    self.st.oki0.read_status()
                }
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if self.st.cfg.uses_ym2151() {
            match addr {
                0xD000..=0xD7FF => self.st.sound_ram[usize::from(addr - 0xD000)] = val,
                0xF000 => self.st.ym2151_addr = val,
                0xF001 => self.st.ym2151.write_reg(self.st.ym2151_addr, val),
                0xF002 => self.st.oki0.write(val, &self.st.oki_window),
                _ => {}
            }
        } else {
            match addr {
                0x8000..=0x87FF => self.st.sound_ram[usize::from(addr - 0x8000)] = val,
                0xE010 if self.st.cfg.variant == SnowVariant::HoneyDol => {
                    self.st.oki0.write(val, &self.st.oki_window);
                }
                _ => {}
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if self.st.cfg.variant == SnowVariant::TwinAdv {
            match p {
                0x02 => {
                    self.st.sound_nmi_pending = false;
                    self.st.soundlatch_main_to_snd
                }
                0x06 => self.st.oki0.read_status(),
                _ => 0xFF,
            }
        } else if self.st.cfg.uses_ym3812() {
            match p {
                0x02 | 0x03 => self.st.ym3812.read_port(p - 0x02),
                0x04 => {
                    self.st.sound_nmi_pending = false;
                    self.st.soundlatch_main_to_snd
                }
                _ => 0xFF,
            }
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.st.cfg.variant == SnowVariant::TwinAdv {
            match p {
                0x02 => self.st.soundlatch_snd_to_main = val,
                0x04 => {
                    self.st.twinadv_oki_bank = (val >> 1) & 1;
                    self.st.rebuild_oki_window();
                }
                0x06 => self.st.oki0.write(val, &self.st.oki_window),
                _ => {}
            }
        } else if self.st.cfg.uses_ym3812() {
            match p {
                0x02 | 0x03 => self.st.ym3812.write_port(p - 0x02, val),
                0x04 => self.st.soundlatch_snd_to_main = val,
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.st.cfg.uses_ym3812() {
            self.st.ym3812.irq()
        } else if self.st.cfg.uses_ym2151() {
            self.st.ym2151.irq()
        } else {
            self.st.sound_irq_pending
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.st.cfg.variant == SnowVariant::TwinAdv {
            self.st.sound_irq_pending = false;
        }
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let pending = self.st.sound_nmi_pending;
        self.st.sound_nmi_pending = false;
        pending
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.st.sound_nmi_pending { at } else { u64::MAX }
    }
}

struct SemiComMcuBus<'a> {
    st: &'a mut SnowState,
}

impl Mcs51Bus for SemiComMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.st.mcu_rom.is_empty() {
            0x00
        } else {
            self.st.mcu_rom[usize::from(address) % self.st.mcu_rom.len()]
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        let idx = self.st.cfg.prot_base_words + usize::from(self.st.semicom_prot_offset);
        match port {
            0 => {
                if idx < self.st.ram.len() {
                    self.st.ram[idx] = (self.st.ram[idx] & 0xFF00) | u16::from(value);
                }
            }
            1 => {
                if idx < self.st.ram.len() {
                    self.st.ram[idx] = (self.st.ram[idx] & 0x00FF) | (u16::from(value) << 8);
                }
            }
            2 => {
                self.st.semicom_prot_offset = value;
            }
            _ => {}
        }
    }
}

/// Snow Bros / SemiCom arcade board driver.
pub struct SnowBrosBoard {
    rom_set: &'static RomSetDesc,
    cpu_speed_percent: u32,
    m68k: M68kCpu,
    z80: Z80Cpu,
    mcu: Mcs51Cpu,
    st: SnowState,
    mixer: AudioMixer,
    ym_buf_mono: Vec<i16>,
    ym_buf_stereo: Vec<i16>,
    oki_buf: Vec<i16>,
    ym_frac: f64,
    oki_frac: f64,
    m68k_frac: f64,
    z80_frac: f64,
    mcu_frac: f64,
    fb: Framebuffer,
}

impl SnowBrosBoard {
    /// Constructs a new `SnowBrosBoard` from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(loaded: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let cfg = SnowConfig::for_shortname(rom_set.shortname);

        let mut main_rom = loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default();
        let mut sound_rom = loaded.region("soundcpu").map(<[u8]>::to_vec).unwrap_or_default();
        let mut gfx1_raw = loaded.region("gfx1").map(<[u8]>::to_vec).unwrap_or_default();
        let gfx2_raw = loaded.region("gfx2").map(<[u8]>::to_vec).unwrap_or_default();
        let mcu_rom = loaded.region("protection").map(<[u8]>::to_vec).unwrap_or_default();
        let protdata = loaded.region("protdata").map(<[u8]>::to_vec).unwrap_or_default();
        let oki_rom = loaded.region("oki1").map(<[u8]>::to_vec).unwrap_or_default();
        let oki2_rom = loaded.region("oki2").map(<[u8]>::to_vec).unwrap_or_default();

        if cfg.variant == SnowVariant::Toto {
            for b in &mut main_rom {
                *b = bitswap_toto(*b);
            }
            for b in &mut gfx1_raw {
                *b = bitswap_toto(*b);
            }
            for b in &mut sound_rom {
                *b = bitswap_toto(*b);
            }
        }

        if cfg.variant == SnowVariant::FourInOne {
            for (i, b) in main_rom.iter_mut().enumerate() {
                if (i & 1) == 0 {
                    let v = *b;
                    *b = (v & 0x3F) | ((v & 0x40) << 1) | ((v & 0x80) >> 1);
                }
            }
            if sound_rom.len() >= 0x8000 {
                let orig = sound_rom.clone();
                for (i, slot) in sound_rom.iter_mut().enumerate() {
                    let src = i ^ 0x4000;
                    if src < orig.len() {
                        *slot = orig[src];
                    }
                }
            }
        }

        if cfg.variant == SnowVariant::SnowBro3 && !main_rom.is_empty() {
            let orig = main_rom.clone();
            for (i, slot) in main_rom.iter_mut().enumerate() {
                let src = bitswap_sb3_addr(i);
                if src < orig.len() {
                    *slot = orig[src];
                }
            }
        }

        if cfg.cookbib3_sound_reorder && sound_rom.len() >= 0x10000 {
            let orig = sound_rom.clone();
            sound_rom[0xC000..0x10000].copy_from_slice(&orig[0x0000..0x4000]);
            sound_rom[0x8000..0xC000].copy_from_slice(&orig[0x4000..0x8000]);
            sound_rom[0x4000..0x8000].copy_from_slice(&orig[0x8000..0xC000]);
            sound_rom[0x0000..0x4000].copy_from_slice(&orig[0xC000..0x10000]);
        }

        if cfg.sutjarod_patch && main_rom.len() >= 0xB998 {
            main_rom[0xB994..0xB996].copy_from_slice(&0x434Bu16.to_be_bytes());
            main_rom[0xB996..0xB998].copy_from_slice(&0x3345u16.to_be_bytes());
            main_rom[0x0054..0x0056].copy_from_slice(&0x2508u16.to_be_bytes());
        }

        if cfg.gwasu_patch && main_rom.len() >= 0xFDAC {
            main_rom[0xFDA8..0xFDAA].copy_from_slice(&0x434Bu16.to_be_bytes());
            main_rom[0xFDAA..0xFDAC].copy_from_slice(&0x3345u16.to_be_bytes());
            main_rom[0x0054..0x0056].copy_from_slice(&0x11EFu16.to_be_bytes());
        }

        let pandora_layout = match cfg.variant {
            SnowVariant::SemiCom
            | SnowVariant::SemiComMcu
            | SnowVariant::SemiProt
            | SnowVariant::FinalTtr
            | SnowVariant::Yutnori => PandoraGfxLayout::HyperPac,
            _ => PandoraGfxLayout::StandardMsb,
        };
        let mut pandora = KanekoPandora::new(
            if cfg.uses_pandora() { gfx1_raw.clone() } else { Vec::new() },
            pandora_layout,
            0,
        );
        pandora.bg_pen = cfg.bg_pen;

        let bootleg_words =
            if cfg.variant == SnowVariant::SnowBro3 { 0x2200 / 2 } else { 0x2000 / 2 };

        let mut st = SnowState {
            cfg,
            main_rom: Arc::from(main_rom),
            sound_rom: Arc::from(sound_rom),
            mcu_rom: Arc::from(mcu_rom),
            protdata: Arc::from(protdata),
            oki_rom_full: Arc::from(oki_rom),
            oki_window: vec![0; 0x40000],
            oki2_rom: Arc::from(oki2_rom),
            gfx1_rom: Arc::from(gfx1_raw),
            gfx2_rom: Arc::from(gfx2_raw),
            ram: vec![0; cfg.ram_size / 2],
            sound_ram: [0; 0x800],
            palette_ram: vec![0; cfg.pal_entries],
            palette_rgba: vec![[0, 0, 0, 0xFF]; cfg.pal_entries],
            pandora,
            bootleg_spriteram: vec![0; bootleg_words],
            flip_screen: false,
            irq_mask: 0,
            soundlatch_main_to_snd: 0,
            soundlatch_snd_to_main: 0,
            sound_nmi_pending: false,
            sound_irq_pending: false,
            semicom_prot_offset: 0,
            yutnori_prot_val: 0,
            twinadv_oki_bank: 0,
            sb3_oki_bank: 0,
            sb3_music_playing: false,
            sb3_music: 0,
            ym3812: Opl::ym3812(),
            ym2151: Ym2151::new(),
            ym2151_addr: 0,
            oki0: Oki6295::new(true),
            oki1: Oki6295::new(true),
            in_vblank: false,
            dsw1: cfg.dsw1_default,
            dsw2: cfg.dsw2_default,
            input: FrameInput::default(),
        };

        let mut m68k = M68kCpu::new();
        let mut z80 = crate::z80::power_on();
        let mut mcu = Mcs51Cpu::new(Mcs51Model::I8052);
        st.reset();
        m68k.reset(&mut st);
        z80.reset();
        mcu.reset();

        Ok(Self {
            rom_set,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
            m68k,
            z80,
            mcu,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf_mono: Vec::with_capacity(1024),
            ym_buf_stereo: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(512),
            ym_frac: 0.0,
            oki_frac: 0.0,
            m68k_frac: 0.0,
            z80_frac: 0.0,
            mcu_frac: 0.0,
            fb: Framebuffer::new(WIDTH as u32, HEIGHT as u32),
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_bootleg_tile<F: Fn(usize, usize) -> u8>(
        fb: &mut [u8],
        palette: &[[u8; 4]],
        pal_base: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
        sample: F,
    ) {
        let pal_mask = palette.len().saturating_sub(1);
        for row in 0..16i32 {
            let dy = sy + row - Y_OFFSET as i32;
            if !(0..HEIGHT as i32).contains(&dy) {
                continue;
            }
            let ty = if flipy { 15 - row } else { row } as usize;
            let row_off = dy as usize * WIDTH;
            for col in 0..16i32 {
                let dx = sx + col;
                if !(0..WIDTH as i32).contains(&dx) {
                    continue;
                }
                let tx = if flipx { 15 - col } else { col } as usize;
                let px = sample(tx, ty);
                if px != 0 {
                    let dst = (row_off + dx as usize) * 4;
                    let col_rgba = palette[(pal_base + usize::from(px)) & pal_mask];
                    fb[dst..dst + 4].copy_from_slice(&col_rgba);
                }
            }
        }
    }

    fn render_video(&mut self) {
        let rgba = self.fb.rgba_mut();
        if self.st.cfg.uses_pandora() {
            self.st.pandora.update_fb(
                true,
                0,
                Y_OFFSET,
                WIDTH,
                HEIGHT,
                &self.st.palette_rgba,
                rgba,
            );
            return;
        }

        // Bootleg variants
        let bg_col = if matches!(self.st.cfg.variant, SnowVariant::WintBob | SnowVariant::SnowBro3)
        {
            [0, 0, 0, 0xFF]
        } else {
            self.st.palette_rgba[usize::from(self.st.cfg.bg_pen) % self.st.palette_rgba.len()]
        };
        for chunk in rgba.as_chunks_mut::<4>().0 {
            *chunk = bg_col;
        }

        let flip = self.st.flip_screen;
        let n = self.st.bootleg_spriteram.len();
        match self.st.cfg.variant {
            SnowVariant::WintBob => {
                let mut offs = 0;
                while offs + 7 < n {
                    let attr = (self.st.bootleg_spriteram[offs + 1] & 0xFF) as u8;
                    if (attr & 0x02) == 0 {
                        let mut xpos = i32::from(self.st.bootleg_spriteram[offs] & 0xFF);
                        let mut ypos = i32::from(self.st.bootleg_spriteram[offs + 4] & 0xFF);
                        let colr = usize::from((attr & 0xF0) >> 4);
                        let tile_flip = (self.st.bootleg_spriteram[offs + 2] & 0xFF) as u8;
                        let tile = (usize::from(tile_flip) << 8)
                            + usize::from(self.st.bootleg_spriteram[offs + 3] & 0xFF);
                        let mut fx = (tile_flip & 0x80) != 0;
                        let mut fy = (tile_flip & 0x40) != 0;
                        if (attr & 0x08) != 0 {
                            xpos -= 256;
                        }
                        if flip {
                            xpos = 240 - xpos;
                            ypos = 240 - ypos;
                            fx = !fx;
                            fy = !fy;
                        }
                        if xpos > -16 && ypos > 0 && xpos < 256 && ypos < 240 {
                            let rom = &self.st.gfx1_rom;
                            Self::draw_bootleg_tile(
                                rgba,
                                &self.st.palette_rgba,
                                colr * 16,
                                fx,
                                fy,
                                xpos,
                                ypos,
                                |x, y| decode_16x16x4_wintbob(rom, tile, x, y),
                            );
                        }
                    }
                    offs += 8;
                }
            }
            SnowVariant::HoneyDol => {
                let mut offs = 0;
                while offs + 7 < n {
                    let mut dx = i32::from((self.st.bootleg_spriteram[offs + 4] >> 8) & 0xFF);
                    let mut dy = i32::from((self.st.bootleg_spriteram[offs + 5] >> 8) & 0xFF);
                    let col8 = usize::from((self.st.bootleg_spriteram[offs + 3] >> 8) & 3);
                    let attr8 = (self.st.bootleg_spriteram[offs + 7] >> 8) as u8;
                    let mut fx8 = (attr8 & 0x80) != 0;
                    let mut fy8 = (attr8 & 0x40) != 0;
                    let tile8 = (usize::from(attr8 & 0x3F) << 8)
                        + usize::from((self.st.bootleg_spriteram[offs + 6] >> 8) & 0xFF);
                    if flip {
                        dx = 240 - dx;
                        dy = 240 - dy;
                        fx8 = !fx8;
                        fy8 = !fy8;
                    }
                    let rom2 = &self.st.gfx2_rom;
                    Self::draw_bootleg_tile(
                        rgba,
                        &self.st.palette_rgba,
                        col8 * 256,
                        fx8,
                        fy8,
                        dx,
                        dy,
                        |x, y| decode_16x16x8_honeydol(rom2, tile8, x, y),
                    );

                    let mut dx4 = i32::from(self.st.bootleg_spriteram[offs + 4] & 0xFF);
                    let mut dy4 = i32::from(self.st.bootleg_spriteram[offs + 5] & 0xFF);
                    let col4 =
                        usize::from(((self.st.bootleg_spriteram[offs + 3] & 0x03F0) >> 4) ^ 0x3F);
                    let attr4 = (self.st.bootleg_spriteram[offs + 7] & 0xFF) as u8;
                    let mut fx4 = (attr4 & 0x80) != 0;
                    let mut fy4 = (attr4 & 0x40) != 0;
                    let tile4 = (usize::from(attr4 & 0x3F) << 8)
                        + usize::from(self.st.bootleg_spriteram[offs + 6] & 0xFF);
                    if flip {
                        dx4 = 240 - dx4;
                        dy4 = 240 - dy4;
                        fx4 = !fx4;
                        fy4 = !fy4;
                    }
                    let rom1 = &self.st.gfx1_rom;
                    Self::draw_bootleg_tile(
                        rgba,
                        &self.st.palette_rgba,
                        col4 * 16,
                        fx4,
                        fy4,
                        dx4,
                        dy4,
                        |x, y| decode_16x16x4_msb(rom1, tile4, x, y),
                    );
                    offs += 8;
                }
            }
            SnowVariant::TwinAdv => {
                let mut offs = 0;
                while offs + 7 < n {
                    let mut dx = i32::from(self.st.bootleg_spriteram[offs + 4] & 0xFF);
                    let mut dy = i32::from(self.st.bootleg_spriteram[offs + 5] & 0xFF);
                    let col =
                        usize::from(((self.st.bootleg_spriteram[offs + 3] & 0x00F0) >> 4) ^ 0x0F);
                    let attr = (self.st.bootleg_spriteram[offs + 7] & 0xFF) as u8;
                    let mut fx = (attr & 0x80) != 0;
                    let mut fy = (attr & 0x40) != 0;
                    let tile = (usize::from(attr & 0x3F) << 8)
                        + usize::from(self.st.bootleg_spriteram[offs + 6] & 0xFF);
                    if flip {
                        dx = 240 - dx;
                        dy = 240 - dy;
                        fx = !fx;
                        fy = !fy;
                    }
                    let rom1 = &self.st.gfx1_rom;
                    Self::draw_bootleg_tile(
                        rgba,
                        &self.st.palette_rgba,
                        col * 16,
                        fx,
                        fy,
                        dx,
                        dy,
                        |x, y| decode_16x16x4_msb(rom1, tile, x, y),
                    );
                    offs += 8;
                }
            }
            SnowVariant::SnowBro3 => {
                let mut x = 0i32;
                let mut y = 0i32;
                let mut offs = 0;
                while offs + 7 < n {
                    let mut dx = i32::from(self.st.bootleg_spriteram[offs + 4] & 0xFF);
                    let mut dy = i32::from(self.st.bootleg_spriteram[offs + 5] & 0xFF);
                    let tilecolour = (self.st.bootleg_spriteram[offs + 3] & 0xFF) as u8;
                    let attr = (self.st.bootleg_spriteram[offs + 7] & 0xFF) as u8;
                    let mut fx = (attr & 0x80) != 0;
                    let mut fy = (attr & 0x40) != 0;
                    let tile = (usize::from(attr) << 8)
                        + usize::from(self.st.bootleg_spriteram[offs + 6] & 0xFF);

                    if (tilecolour & 1) != 0 {
                        dx = -1 - (dx ^ 0xFF);
                    }
                    if (tilecolour & 2) != 0 {
                        dy = -1 - (dy ^ 0xFF);
                    }
                    if (tilecolour & 4) != 0 {
                        x += dx;
                        y += dy;
                    } else {
                        x = dx;
                        y = dy;
                    }
                    if x > 511 {
                        x &= 0x1FF;
                    }
                    if y > 511 {
                        y &= 0x1FF;
                    }
                    let (sx, sy) = if flip {
                        fx = !fx;
                        fy = !fy;
                        (240 - x, 240 - y)
                    } else {
                        (x, y)
                    };
                    if offs < 0x800 {
                        let rom2 = &self.st.gfx2_rom;
                        Self::draw_bootleg_tile(
                            rgba,
                            &self.st.palette_rgba,
                            256,
                            fx,
                            fy,
                            sx,
                            sy,
                            |tx, ty| decode_16x16x8_sb3(rom2, tile, tx, ty),
                        );
                    } else {
                        let rom1 = &self.st.gfx1_rom;
                        Self::draw_bootleg_tile(
                            rgba,
                            &self.st.palette_rgba,
                            usize::from(tilecolour >> 4) * 16,
                            fx,
                            fy,
                            sx,
                            sy,
                            |tx, ty| decode_16x16x4_msb(rom1, tile, tx, ty),
                        );
                    }
                    offs += 8;
                }
            }
            _ => {}
        }
    }
}

impl ArcadeDriver for SnowBrosBoard {
    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.st.ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Snow Bros / SemiCom ({}, M68000 @ {} MHz)",
            self.rom_set.shortname,
            self.st.cfg.m68k_hz / 1_000_000
        )
    }

    fn reset(&mut self) {
        self.st.reset();
        self.m68k.reset(&mut self.st);
        self.z80.reset();
        self.mcu.reset();
        self.mixer.reset();
        self.ym_frac = 0.0;
        self.oki_frac = 0.0;
        self.m68k_frac = 0.0;
        self.z80_frac = 0.0;
        self.mcu_frac = 0.0;
        for px in self.fb.rgba_mut().as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let cfg = self.st.cfg;
        let lines = cfg.total_lines;
        let line_hz = cfg.refresh_hz * lines as f64;

        let z80_per_line = cfg.z80_hz as f64 / line_hz;
        let mcu_per_line = if cfg.variant == SnowVariant::SemiComMcu {
            (16_000_000.0 / 12.0) / line_hz
        } else {
            0.0
        };
        let ym_per_line = if cfg.uses_ym3812() {
            (cfg.ym_hz as f64 / 72.0) / line_hz
        } else if cfg.uses_ym2151() {
            (cfg.ym_hz as f64 / 64.0) / line_hz
        } else {
            0.0
        };
        let oki_per_line = if cfg.oki_hz > 0 { (cfg.oki_hz as f64 / 132.0) / line_hz } else { 0.0 };

        self.ym_buf_mono.clear();
        self.ym_buf_stereo.clear();
        self.oki_buf.clear();

        // The frame starts at VBLANK (line 240) on the 68000's clock; the scanline timer first
        // fires at line 0 after power on (`crate::frame`).
        let clock = cfg.m68k_hz * u64::from(self.cpu_speed_percent) / 100;
        let (start, end) = crate::frame::bounds_rate(
            self.m68k.cycles(),
            clock,
            (cfg.refresh_hz * 1000.0).round() as u64,
            1000,
        );
        let frame_len = (end as i64 - start) as u64;
        for i in 0..lines {
            let line = (240 + i) % lines;
            self.st.in_vblank = line >= 240;
            if start < 0 && line >= 240 {
                // Before line 0 at power on: no timer has fired yet.
            } else if line == 32 {
                self.st.irq_mask |= 1 << 4;
                self.m68k.invalidate_irq_cache();
            } else if line == 128 {
                self.st.irq_mask |= 1 << 3;
                self.m68k.invalidate_irq_cache();
            } else if line == 240 {
                self.st.irq_mask |= 1 << 2;
                self.m68k.invalidate_irq_cache();
                if cfg.uses_pandora() {
                    self.st.pandora.eof();
                }
                if cfg.variant == SnowVariant::TwinAdv {
                    self.st.sound_irq_pending = true;
                }
            }

            if cfg.variant == SnowVariant::SnowBro3 {
                self.st.sb3_tick_music();
            }

            let target = crate::frame::at(start, frame_len * (i as u64 + 1) / lines as u64);
            self.m68k.run(&mut self.st, target);

            if mcu_per_line > 0.0 {
                self.mcu_frac += mcu_per_line;
                let mcu_step = self.mcu_frac as u64;
                self.mcu_frac -= mcu_step as f64;
                if mcu_step > 0 {
                    let target = self.mcu.cycles().saturating_add(mcu_step);
                    let mut bus = SemiComMcuBus { st: &mut self.st };
                    self.mcu.run(&mut bus, target);
                }
            }

            if z80_per_line > 0.0 {
                self.z80_frac += z80_per_line;
                let z80_step = self.z80_frac as u64;
                self.z80_frac -= z80_step as f64;
                if z80_step > 0 {
                    let target = self.z80.cycles().saturating_add(z80_step);
                    let mut bus = SnowZ80Bus { st: &mut self.st };
                    self.z80.run(&mut bus, target);
                }
            }

            if ym_per_line > 0.0 {
                self.ym_frac += ym_per_line;
                let n = self.ym_frac as usize;
                self.ym_frac -= n as f64;
                if cfg.uses_ym3812() {
                    for _ in 0..n {
                        let (l, _) = self.st.ym3812.step_sample_stereo_with_rom(&[]);
                        if render_audio {
                            self.ym_buf_mono.push(l);
                        }
                    }
                } else if cfg.uses_ym2151() {
                    for _ in 0..n {
                        let (l, r) = self.st.ym2151.step_sample();
                        if render_audio {
                            self.ym_buf_stereo.push(l);
                            self.ym_buf_stereo.push(r);
                        }
                    }
                }
            }

            if oki_per_line > 0.0 {
                self.oki_frac += oki_per_line;
                let n = self.oki_frac as usize;
                self.oki_frac -= n as f64;
                for _ in 0..n {
                    let s = if cfg.variant == SnowVariant::Yutnori {
                        let s0 = i32::from(self.st.oki0.step_sample(&self.st.oki_window));
                        let s1 = i32::from(self.st.oki1.step_sample(&self.st.oki2_rom));
                        ((s0 + s1) >> 1) as i16
                    } else {
                        self.st.oki0.step_sample(&self.st.oki_window)
                    };
                    if render_audio {
                        self.oki_buf.push(s);
                    }
                }
            }
        }

        if render_video {
            self.render_video();
        }

        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / cfg.refresh_hz).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.ym_buf_mono.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym_buf_mono, route(1.0, OPL));
            }
            if !self.ym_buf_stereo.is_empty() {
                self.mixer.mix_resampled_sum(&self.ym_buf_stereo, route(0.10, YM2151));
            }
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
            }
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SNBR", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            self.mcu.state(io);
            self.mixer.state(io);
            state_u16_slice(io, &mut self.st.ram);
            self.st.sound_ram.state(io);
            state_u16_slice(io, &mut self.st.palette_ram);
            self.st.pandora.state(io);
            state_u16_slice(io, &mut self.st.bootleg_spriteram);
            self.st.flip_screen.state(io);
            self.st.irq_mask.state(io);
            self.st.soundlatch_main_to_snd.state(io);
            self.st.soundlatch_snd_to_main.state(io);
            self.st.sound_nmi_pending.state(io);
            self.st.sound_irq_pending.state(io);
            self.st.semicom_prot_offset.state(io);
            self.st.yutnori_prot_val.state(io);
            self.st.twinadv_oki_bank.state(io);
            self.st.sb3_oki_bank.state(io);
            self.st.sb3_music_playing.state(io);
            self.st.sb3_music.state(io);
            self.st.ym3812.state(io);
            self.st.ym2151.state(io);
            self.st.ym2151_addr.state(io);
            self.st.oki0.state(io);
            self.st.oki1.state(io);
            self.st.in_vblank.state(io);
            self.ym_frac.state(io);
            self.oki_frac.state(io);
            self.m68k_frac.state(io);
            self.z80_frac.state(io);
            self.mcu_frac.state(io);
        });
        if io.loading() {
            for (i, &w) in self.st.palette_ram.iter().enumerate() {
                self.st.palette_rgba[i] = xbgr555_to_rgba(w);
            }
            self.st.rebuild_oki_window();
            self.m68k.invalidate_irq_cache();
        }
    }
}

#[cfg(test)]
pub(crate) fn synthetic_board() -> SnowBrosBoard {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    let mut main = vec![0u8; 0x4000];
    main[0..4].copy_from_slice(&0x0010_3FFEu32.to_be_bytes());
    main[4..8].copy_from_slice(&0x0000_0400u32.to_be_bytes());
    main[0x400..0x402].copy_from_slice(&0x60FEu16.to_be_bytes());
    let snd = vec![0x76u8; 0x1000];
    let gfx = vec![0u8; 0x1000];
    static REGIONS: &[RomRegionDesc] = &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x4000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "main.rom",
                size: 0x4000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "soundcpu",
            total_size: 0x1000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "snd.rom",
                size: 0x1000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "gfx1",
            total_size: 0x1000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "gfx.rom",
                size: 0x1000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ];
    static DESC: RomSetDesc = RomSetDesc {
        shortname: "snowbros",
        parent: None,
        bios: None,
        description: "Synthetic SnowBros Test",
        year: "1990",
        manufacturer: "Toaplan",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 57.5,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REGIONS,
    };
    let zip = build_stored_zip(&[("main.rom", &main), ("snd.rom", &snd), ("gfx.rom", &gfx)]);
    let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load synthetic snowbros");
    SnowBrosBoard::new(&loaded, &DriverConfig::default()).expect("synthetic snowbros")
}
