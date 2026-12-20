//! Nichibutsu Armed F / Terra Force / Legion / Kozure Ookami / Crazy Climber 2 /
//! Sky Robo (`armedf`, 1987-1989) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC68000 @ 8 MHz (`16 MHz / 2`), VBlank IRQ 1 (`armedf`,
//!   `terraf`, `kozure`, `skyrobo`) or IRQ 2 (`legion`, `cclimbr2`), cleared on
//!   acknowledgment write.
//! - Audio CPU: Zilog Z80 @ 4 MHz (`24 MHz / 6`), periodic IRQ at `4 MHz / 512`
//!   (`7812.5 Hz`, hold-line).
//! - Sound chips: Yamaha YM3812 (OPL2) @ 4 MHz (`armedf`, `terraf`, `kozure`,
//!   `skyrobo`, `legionjb*`) or YM3526 (OPL) @ 4 MHz (`legion*`, `cclimbr2*`),
//!   plus dual 8-bit R2R DACs.
//! - Custom / auxiliary processors:
//!   - NB1414M4 blitter/MCU (`legion*`, `terraf*`, `kozure`, `cclimbr2*`);
//!   - Extra Z80 @ 4 MHz (`terrafjb` bootleg replacement);
//!   - Intel i8751 MCU @ 8 MHz (`skyrobo`, `bigfghtr`).
//! - Video: `320 x 240` (`armedf`, `terraf`, `kozure`, `skyrobo`) or `288 x 224`
//!   (`legion`, `cclimbr2`) @ `59.08 Hz`, 2048-entry xRGB444 palette RAM, 64x32
//!   16x16 background and foreground tilemaps, 64x32 8x8 text layer with dual
//!   priority categories, and 192 buffered 16x16 sprites with 128-bank CLUT RAM
//!   for hardware color cycling.
//!
//! Derived from audited MAME `mame0289` (`src/mame/nichibutsu/armedf.cpp`,
//! `armedf.h`, `armedf_v.cpp`, BSD-3-Clause, David Haywood, Phil Stroffolino,
//! Carlos A. Lozano; `nb1414m4.cpp`, LGPL-2.1+, Angelo Salese).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, rgb444_to_rgba};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, decode_8x8_4bpp_lsb, decode_16x16_4bpp_lsb, read_be_u16, write_u16_hi, write_u16_lo,
};
use super::nb1414m4::Nb1414m4;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// One step of either 8-bit DAC, at MAME's route of 0.4.
const DAC_STEP: i32 = route(0.4, 1.0);

/// Board driver identifier for Nichibutsu Armed F / Terra Force / Legion hardware.
pub const DRIVER_ID: &str = "armedf";

const PIXEL_CLOCK_HZ: u64 = 8_000_000;
const PIXELS_PER_LINE: u64 = 531;
const TOTAL_LINES: usize = 255;
const FRAME_PIXELS: u64 = PIXELS_PER_LINE * (TOTAL_LINES as u64);

const M68K_CLOCK_HZ: u64 = 8_000_000;
const AUDIO_Z80_HZ: u64 = 4_000_000;
const EXTRA_Z80_HZ: u64 = 4_000_000;
const MCS51_MCYCLE_HZ: u64 = 8_000_000 / 12;
const Z80_IRQ_PERIOD: u64 = 512;

const GFX_PMASK_2: u32 = 0xCCCC_CCCC;
const GFX_PMASK_4: u32 = 0xF0F0_F0F0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Legion,
    LegionJb,
    LegionJb2,
    Terraf,
    TerrafJb,
    TerrafB,
    Kozure,
    Cclimbr2,
    Armedf,
    Skyrobo,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "legion" | "legionj" | "legionj2" => Self::Legion,
            "legionjb" => Self::LegionJb,
            "legionjb2" => Self::LegionJb2,
            "terrafjb" => Self::TerrafJb,
            "terrafb" => Self::TerrafB,
            "kozure" => Self::Kozure,
            "cclimbr2" | "cclimbr2a" => Self::Cclimbr2,
            "armedf" | "armedff" => Self::Armedf,
            "skyrobo" | "bigfghtr" | "skyrobobl" => Self::Skyrobo,
            _ => Self::Terraf,
        }
    }

    const fn scroll_type(self) -> u8 {
        match self {
            Self::Terraf | Self::TerrafJb | Self::TerrafB | Self::Kozure => 0,
            Self::Armedf | Self::Skyrobo => 1,
            Self::Legion | Self::LegionJb | Self::LegionJb2 => 2,
            Self::Cclimbr2 => 3,
        }
    }

    const fn screen_geometry(self) -> (usize, usize, usize, usize) {
        // (vis_x0, vis_y0, width, height)
        match self {
            Self::Legion | Self::LegionJb | Self::LegionJb2 | Self::Cclimbr2 => (112, 16, 288, 224),
            _ => (96, 8, 320, 240),
        }
    }

    const fn vblank_irq_level(self) -> u8 {
        match self {
            Self::Legion | Self::LegionJb | Self::LegionJb2 | Self::Cclimbr2 => 2,
            _ => 1,
        }
    }

    const fn uses_ym3526(self) -> bool {
        matches!(self, Self::Legion | Self::Cclimbr2)
    }

    const fn uses_cclimbr2_soundmap(self) -> bool {
        matches!(self, Self::Legion | Self::LegionJb | Self::LegionJb2 | Self::Cclimbr2)
    }

    const fn has_nb1414m4(self) -> bool {
        matches!(self, Self::Legion | Self::Terraf | Self::Kozure | Self::Cclimbr2)
    }

    const fn is_armedf_tx(self) -> bool {
        matches!(self, Self::Armedf | Self::Skyrobo)
    }
}

/// Constructs an Armed F / Terra Force / Legion / Sky Robo board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ArmedfBoard::new(rom_set, config)?))
}

struct ArmedfState {
    variant: Variant,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    extra_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    tx_tiles: Vec<u8>,
    tx_count: usize,
    fg_tiles: Vec<u8>,
    fg_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,

    // Main 68000 RAM & video state.
    spriteram: Vec<u16>,    // 0x600 bytes = 768 words (192 sprites)
    buffered_spr: Vec<u16>, // 768 words
    wram: Vec<u8>,          // main work RAM (size depends on map)
    extra_wram: Vec<u8>, // secondary work RAM (0x06A000..=0x06A9FF or 0x06C000..=0x06C7FF or bigfghtr 0x084000..=0x085FFF)
    palram: Vec<u16>,    // 2048 words (xRGB444)
    pal_rgba: Vec<[u8; 4]>, // cached RGBA8888 for 2048 entries
    text_vram: Vec<u8>,  // 4 KiB
    spr_pal_clut: Vec<u16>, // 2048 words (128 * 16)
    fg_vram: Vec<u16>,   // 2048 words (64x32)
    bg_vram: Vec<u16>,   // 2048 words (64x32)

    vreg: u16,
    fg_scrollx: u16,
    fg_scrolly: u16,
    bg_scrollx: u16,
    bg_scrolly: u16,
    scroll_msb: u16,
    waiting_msb: bool,
    legion_cmd: [u16; 4],
    flip_screen: bool,
    m68k_irq: u8,

    // Custom chips / auxiliary CPUs.
    nb1414m4: Option<Nb1414m4>,
    extra_ram5: Vec<u8>, // terrafjb extra Z80 0x5000..=0x5FFF (4 KiB)
    extra_ram8: Vec<u8>, // terrafjb extra Z80 0x8000..=0x87FF (2 KiB)
    extra_irq: bool,
    mcu_int0: bool,
    mcu_triggered: bool,
    frame_number: u64,

    // Audio subsystem.
    audio_ram: Vec<u8>, // 16 KiB (used as 2 KiB at 0xF800.. or 16 KiB at 0xC000..)
    soundlatch: u8,
    audio_irq_pending: bool,
    audio_irq_next: u64,
    opl: Opl,
    dac1: u8,
    dac2: u8,
    dac1_dc: DcBlocker,
    dac2_dc: DcBlocker,
    opl_clk_rem: u64,
    audio_buf: Vec<i16>,
    render_audio_now: bool,

    // Inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl ArmedfState {
    fn reset(&mut self) {
        self.spriteram.fill(0);
        self.buffered_spr.fill(0);
        self.wram.fill(0);
        self.extra_wram.fill(0);
        self.palram.fill(0);
        self.pal_rgba.fill([0, 0, 0, 0xFF]);
        self.text_vram.fill(0);
        self.spr_pal_clut.fill(0);
        self.fg_vram.fill(0);
        self.bg_vram.fill(0);
        self.vreg = 0;
        self.fg_scrollx = 0;
        self.fg_scrolly = 0;
        self.bg_scrollx = 0;
        self.bg_scrolly = 0;
        self.scroll_msb = 0;
        self.waiting_msb = false;
        self.legion_cmd = [0; 4];
        self.flip_screen = false;
        self.m68k_irq = 0;
        if let Some(ref mut m) = self.nb1414m4 {
            m.reset();
        }
        self.extra_ram5.fill(0);
        self.extra_ram8.fill(0);
        self.extra_irq = false;
        self.mcu_int0 = false;
        self.mcu_triggered = false;
        self.frame_number = 0;
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.audio_irq_pending = false;
        self.audio_irq_next = Z80_IRQ_PERIOD;
        self.opl.reset();
        self.dac1 = 0;
        self.dac2 = 0;
        self.dac1_dc.reset();
        self.dac2_dc.reset();
        self.opl_clk_rem = 0;
        self.audio_buf.clear();
    }

    fn rebuild_palette_cache(&mut self) {
        for (dst, &w) in self.pal_rgba.iter_mut().zip(self.palram.iter()) {
            *dst = rgb444_to_rgba(w);
        }
    }

    #[inline]
    fn write_pal_word(&mut self, idx: usize, val: u16) {
        self.palram[idx] = val;
        self.pal_rgba[idx] = rgb444_to_rgba(val);
    }

    #[inline]
    fn write_pal_byte(&mut self, byte_off: usize, val: u8) {
        let idx = byte_off >> 1;
        if (byte_off & 1) == 0 {
            write_u16_hi(&mut self.palram[idx], val);
        } else {
            write_u16_lo(&mut self.palram[idx], val);
        }
        self.pal_rgba[idx] = rgb444_to_rgba(self.palram[idx]);
    }

    #[inline]
    fn port_p1(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if self.variant == Variant::Cclimbr2 {
            // Dual-stick right joystick mapped onto BTN1..BTN4 (Up, Down, Left, Right).
            if p1.has(ArcadePad::BTN1) {
                v &= !0x0010;
            }
            if p1.has(ArcadePad::BTN2) {
                v &= !0x0020;
            }
            if p1.has(ArcadePad::BTN3) {
                v &= !0x0040;
            }
            if p1.has(ArcadePad::BTN4) {
                v &= !0x0080;
            }
        } else {
            if p1.has(ArcadePad::BTN1) {
                v &= !0x0010;
            }
            if p1.has(ArcadePad::BTN2) {
                v &= !0x0020;
            }
            if p1.has(ArcadePad::BTN3) {
                v &= !0x0040;
            }
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0200;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0800;
        }
        v
    }

    #[inline]
    fn port_p2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p2.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if self.variant == Variant::Cclimbr2 {
            if p2.has(ArcadePad::BTN1) {
                v &= !0x0010;
            }
            if p2.has(ArcadePad::BTN2) {
                v &= !0x0020;
            }
            if p2.has(ArcadePad::BTN3) {
                v &= !0x0040;
            }
            if p2.has(ArcadePad::BTN4) {
                v &= !0x0080;
            }
        } else {
            if p2.has(ArcadePad::BTN1) {
                v &= !0x0010;
            }
            if p2.has(ArcadePad::BTN2) {
                v &= !0x0020;
            }
            if p2.has(ArcadePad::BTN3) {
                v &= !0x0040;
            }
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x0100;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x0200;
        }
        v
    }

    #[inline]
    fn port_dsw1(&self) -> u16 {
        // Default DIPs from MAME armedf.cpp per game.
        let def: u8 = match self.variant {
            Variant::Legion | Variant::LegionJb | Variant::LegionJb2 => 0xF7, // Demo sounds ON (0x00), flip off (0x10)
            Variant::Terraf | Variant::TerrafJb | Variant::TerrafB | Variant::Kozure => 0xCF, // Demo sounds ON (0x00), upright (0x00)
            Variant::Cclimbr2 | Variant::Armedf | Variant::Skyrobo => 0xDF, // Demo sounds ON (0x10), upright (0x00)
        };
        let mut d = if self.input.dip_a != 0 { self.input.dip_a } else { def };
        match self.variant {
            Variant::Armedf
            | Variant::Terraf
            | Variant::TerrafJb
            | Variant::TerrafB
            | Variant::Skyrobo => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy => d = (d & !0xC0) | 0xC0,
                Difficulty::Normal => d = (d & !0xC0) | 0x80,
                Difficulty::Hard => d = (d & !0xC0) | 0x40,
                Difficulty::Hardest => d &= !0xC0,
            },
            Variant::Kozure | Variant::Cclimbr2 => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy => d |= 0x40,
                Difficulty::Normal | Difficulty::Hard | Difficulty::Hardest => d &= !0x40,
            },
            Variant::Legion | Variant::LegionJb | Variant::LegionJb2 => {}
        }
        0xFF00 | u16::from(d)
    }

    #[inline]
    fn port_dsw2(&self) -> u16 {
        let def: u8 = match self.variant {
            Variant::Legion | Variant::LegionJb | Variant::LegionJb2 => 0xFF,
            Variant::Terraf | Variant::TerrafJb | Variant::TerrafB => 0x3F,
            Variant::Kozure => 0xFF,
            Variant::Cclimbr2 => 0xFF,
            Variant::Armedf => 0xCF,
            Variant::Skyrobo => 0xFF,
        };
        let mut d = if self.input.dip_b != 0 { self.input.dip_b } else { def };
        if self.cfg.free_play {
            d &= !0x03;
        }
        if matches!(self.variant, Variant::Legion | Variant::LegionJb | Variant::LegionJb2) {
            match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => d |= 0x20,
                Difficulty::Hard | Difficulty::Hardest => d &= !0x20,
            }
        }
        0xFF00 | u16::from(d)
    }

    fn write_io_reg(&mut self, new_vreg: u16) {
        let rising_14 = (new_vreg & 0x4000) != 0 && (self.vreg & 0x4000) == 0;
        if rising_14 {
            if self.variant == Variant::TerrafJb {
                self.extra_irq = true;
            } else if let Some(ref mut mcu) = self.nb1414m4 {
                let cmd = (u16::from(self.text_vram[0]) << 8) | u16::from(self.text_vram[1]);
                mcu.exec(
                    cmd,
                    &mut self.text_vram,
                    &mut self.fg_scrollx,
                    &mut self.fg_scrolly,
                    self.frame_number,
                );
            }
        }
        self.vreg = new_vreg;
        self.flip_screen = (self.vreg & 0x1000) != 0;
    }

    fn step_sound_clocks(&mut self, clocks: u64) {
        self.opl_clk_rem += clocks;
        let step_clks = u64::from(self.opl.clocks_per_sample());
        let samples = (self.opl_clk_rem / step_clks) as u32;
        self.opl_clk_rem %= step_clks;
        if samples == 0 {
            return;
        }
        if !self.render_audio_now {
            self.opl.step_timers_only(samples);
            return;
        }
        for _ in 0..samples {
            let ym_s = (i32::from(self.opl.step_sample()) * route(0.2, OPL)) >> 8;
            let d1 = i32::from(self.dac1_dc.process(i32::from(self.dac1) * DAC_STEP));
            let d2 = i32::from(self.dac2_dc.process(i32::from(self.dac2) * DAC_STEP));
            self.audio_buf.push((ym_s + d1 + d2).clamp(-32768, 32767) as i16);
        }
    }

    #[inline]
    fn tx_tile_index(&self, col: usize, row: usize) -> usize {
        match self.variant.scroll_type() {
            1 => col * 32 + row,
            2 => 32 * (col & 0x1F) + row + 0x800 * (col >> 5),
            _ => 32 * (31 - row) + (col & 0x1F) + 0x800 * (col >> 5),
        }
    }

    fn render(&self, fb: &mut Framebuffer, primap: &mut [u8]) {
        let (vis_x0, vis_y0, w, h) = self.variant.screen_geometry();
        let rgba = fb.rgba_mut();
        let flip = self.flip_screen;
        let scroll_type = self.variant.scroll_type();
        let armedf_tx = self.variant.is_armedf_tx();

        let bg_en = (self.vreg & 0x0800) != 0;
        let fg_en = (self.vreg & 0x0400) != 0;
        let spr_en = (self.vreg & 0x0200) != 0;
        let tx_en = (self.vreg & 0x0100) != 0;

        // Clear priority map and fill backdrop with palette entry 0xFF.
        primap.fill(0);
        let backdrop = self.pal_rgba[0xFF];
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = backdrop;
        }

        let fg_sx = if scroll_type == 1 {
            i32::from(self.fg_scrollx)
        } else {
            i32::from(self.fg_scrollx & 0x03FF)
        };
        let fg_sy = if scroll_type == 1 {
            i32::from(self.fg_scrolly)
        } else {
            i32::from(self.fg_scrolly & 0x03FF)
        };
        let bg_sx = i32::from(self.bg_scrollx);
        let bg_sy = i32::from(self.bg_scrolly);
        let tx_offx: i32 = if scroll_type != 1 { -128 } else { 0 };

        // Helper for text layer category pass (cat == 1 behind BG/FG, cat == 0 in front of FG).
        let draw_tx_pass = |target_cat: u8, prio_val: u8, rgba: &mut [u8], primap: &mut [u8]| {
            if !tx_en || self.tx_count == 0 {
                return;
            }
            for py in 0..h {
                let sy = vis_y0 + py;
                let map_y = if flip { (255 - sy as i32) & 255 } else { sy as i32 & 255 } as usize;
                let tile_row = map_y >> 3;
                let fine_y = map_y & 7;
                let row_base = py * w;
                for px in 0..w {
                    let sx = vis_x0 + px;
                    let map_x = if flip {
                        (511 - sx as i32 + tx_offx).rem_euclid(512)
                    } else {
                        (sx as i32 + tx_offx).rem_euclid(512)
                    } as usize;
                    let tile_col = map_x >> 3;
                    let fine_x = map_x & 7;
                    let ti = self.tx_tile_index(tile_col, tile_row);
                    let (mut tile_num, mut attr) = if armedf_tx {
                        (self.text_vram[ti & 0x0FFF], self.text_vram[(ti + 0x800) & 0x0FFF])
                    } else {
                        (self.text_vram[ti & 0x0FFF], self.text_vram[(ti + 0x400) & 0x0FFF])
                    };
                    if !armedf_tx && ti < 0x12 {
                        tile_num = 0;
                        attr = 0;
                    }
                    let cat = (attr & 0x08) >> 3;
                    if cat != target_cat {
                        continue;
                    }
                    let code =
                        (usize::from(tile_num) + 256 * usize::from(attr & 0x03)) % self.tx_count;
                    let pen = self.tx_tiles[code * 64 + fine_y * 8 + fine_x];
                    if pen == 0x0F {
                        continue;
                    }
                    let color = usize::from(attr >> 4);
                    let idx = row_base + px;
                    primap[idx] = prio_val;
                    let off = idx * 4;
                    rgba[off..off + 4]
                        .copy_from_slice(&self.pal_rgba[color * 16 + usize::from(pen)]);
                }
            }
        };

        // Pass 1: TX category 1 (prio 1).
        draw_tx_pass(1, 1, rgba, primap);

        // Pass 2: BG 16x16 tilemap (64x32, TILEMAP_SCAN_COLS, prio 1, color base 96*16 = 1536).
        if bg_en && self.bg_count > 0 {
            for py in 0..h {
                let sy = vis_y0 + py;
                let map_y = if flip {
                    (255 - sy as i32 + bg_sy).rem_euclid(512)
                } else {
                    (sy as i32 + bg_sy).rem_euclid(512)
                } as usize;
                let tile_row = map_y >> 4;
                let fine_y = map_y & 15;
                let row_base = py * w;
                for px in 0..w {
                    let sx = vis_x0 + px;
                    let map_x = if flip {
                        (511 - sx as i32 + bg_sx).rem_euclid(1024)
                    } else {
                        (sx as i32 + bg_sx).rem_euclid(1024)
                    } as usize;
                    let tile_col = map_x >> 4;
                    let fine_x = map_x & 15;
                    let data = self.bg_vram[tile_col * 32 + tile_row];
                    let code = usize::from(data & 0x03FF) % self.bg_count;
                    let pen = self.bg_tiles[code * 256 + fine_y * 16 + fine_x];
                    if pen == 0x0F {
                        continue;
                    }
                    let color = usize::from((data >> 11) & 0x1F);
                    let idx = row_base + px;
                    primap[idx] = 1;
                    let off = idx * 4;
                    rgba[off..off + 4]
                        .copy_from_slice(&self.pal_rgba[96 * 16 + color * 16 + usize::from(pen)]);
                }
            }
        }

        // Pass 3: FG 16x16 tilemap (64x32, TILEMAP_SCAN_COLS, prio 2, color base 64*16 = 1024).
        if fg_en && self.fg_count > 0 {
            for py in 0..h {
                let sy = vis_y0 + py;
                let map_y = if flip {
                    (255 - sy as i32 + fg_sy).rem_euclid(512)
                } else {
                    (sy as i32 + fg_sy).rem_euclid(512)
                } as usize;
                let tile_row = map_y >> 4;
                let fine_y = map_y & 15;
                let row_base = py * w;
                for px in 0..w {
                    let sx = vis_x0 + px;
                    let map_x = if flip {
                        (511 - sx as i32 + fg_sx).rem_euclid(1024)
                    } else {
                        (sx as i32 + fg_sx).rem_euclid(1024)
                    } as usize;
                    let tile_col = map_x >> 4;
                    let fine_x = map_x & 15;
                    let data = self.fg_vram[tile_col * 32 + tile_row];
                    let code = usize::from(data & 0x07FF) % self.fg_count;
                    let pen = self.fg_tiles[code * 256 + fine_y * 16 + fine_x];
                    if pen == 0x0F {
                        continue;
                    }
                    let color = usize::from((data >> 11) & 0x1F);
                    let idx = row_base + px;
                    primap[idx] = 2;
                    let off = idx * 4;
                    rgba[off..off + 4]
                        .copy_from_slice(&self.pal_rgba[64 * 16 + color * 16 + usize::from(pen)]);
                }
            }
        }

        // Pass 4: TX category 0 (prio 4).
        draw_tx_pass(0, 4, rgba, primap);

        // Pass 5: Buffered sprites (192 sprites, reverse iteration with priority mask & CLUT RAM).
        if spr_en && self.spr_count > 0 {
            let sprite_offy: i32 = if (scroll_type & 2) != 0 { 0 } else { 128 };
            for offs in (0..self.buffered_spr.len()).step_by(4).rev() {
                let w0 = self.buffered_spr[offs];
                let pri = (w0 & 0x3000) >> 12;
                if pri == 3 {
                    continue;
                }
                let mut pmask: u32 = 1u32 << 31;
                if pri >= 1 {
                    pmask |= GFX_PMASK_4;
                }
                if pri >= 2 {
                    pmask |= GFX_PMASK_2;
                }

                let w1 = self.buffered_spr[offs + 1];
                let w2 = self.buffered_spr[offs + 2];
                let w3 = self.buffered_spr[offs + 3];

                let code = usize::from(w1 & 0x0FFF) % self.spr_count;
                let mut flipx = (w1 & 0x2000) != 0;
                let mut flipy = (w1 & 0x1000) != 0;
                let color = usize::from((w2 >> 8) & 0x1F);
                let clut = usize::from(w2 & 0x7F);

                let mut sx = i32::from(w3);
                let mut sy = sprite_offy + 240 - i32::from(w0 & 0x01FF);
                if flip {
                    sx = 320 - sx + 176;
                    sy = 240 - sy + 1;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let dst_x0 = sx - vis_x0 as i32;
                let dst_y0 = sy - vis_y0 as i32;
                let src = &self.spr_tiles[code * 256..][..256];
                let clut_base = clut * 16;
                let pal_base = 32 * 16 + color * 16;

                for ty in 0..16 {
                    let py = dst_y0 + ty as i32;
                    if py < 0 || py >= h as i32 {
                        continue;
                    }
                    let src_y = if flipy { 15 - ty } else { ty };
                    let row_base = (py as usize) * w;
                    for tx in 0..16 {
                        let px = dst_x0 + tx as i32;
                        if px < 0 || px >= w as i32 {
                            continue;
                        }
                        let src_x = if flipx { 15 - tx } else { tx };
                        let raw_pen = usize::from(src[src_y * 16 + src_x] & 0x0F);
                        let c =
                            usize::from(self.spr_pal_clut[(clut_base + raw_pen) & 0x07FF] & 0x0F);
                        if c == 15 {
                            continue;
                        }
                        let idx = row_base + px as usize;
                        let pbit = 1u32 << (primap[idx] & 0x1F);
                        if (pbit & pmask) == 0 {
                            let off = idx * 4;
                            rgba[off..off + 4].copy_from_slice(&self.pal_rgba[pal_base + c]);
                        }
                        primap[idx] = 0x1F;
                    }
                }
            }
        }
    }
}

struct MainBus<'a>(&'a mut ArmedfState);

impl MainBus<'_> {
    #[inline]
    fn read_input_word(&self, slot: usize) -> u16 {
        match slot {
            0 => self.0.port_p1(),
            1 => self.0.port_p2(),
            2 => self.0.port_dsw1(),
            _ => self.0.port_dsw2(),
        }
    }
}

impl M68kBus for MainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0xFF_FFFF) as usize;
        match self.0.variant {
            Variant::Skyrobo => match a {
                0x00_0000..=0x07_FFFF => self.0.main_rom.get(a).copied().unwrap_or(0xFF),
                0x08_0000..=0x08_05FF => {
                    let w = self.0.spriteram[(a - 0x08_0000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x08_0600..=0x08_3FFF => self.0.wram[a - 0x08_0600],
                0x08_4000..=0x08_5FFF => self.0.extra_wram[a - 0x08_4000],
                0x08_6000..=0x08_6FFF => {
                    let w = self.0.bg_vram[(a - 0x08_6000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x08_7000..=0x08_7FFF => {
                    let w = self.0.fg_vram[(a - 0x08_7000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x08_8000..=0x08_9FFF => {
                    if (a & 1) == 1 {
                        self.0.text_vram[(a - 0x08_8000) >> 1]
                    } else {
                        0
                    }
                }
                0x08_A000..=0x08_AFFF => {
                    let w = self.0.palram[(a - 0x08_A000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x08_B000..=0x08_BFFF => {
                    let w = self.0.spr_pal_clut[(a - 0x08_B000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x08_C000..=0x08_C007 => {
                    let w = self.read_input_word((a - 0x08_C000) >> 1);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x40_0000..=0x40_0001 => {
                    self.0.mcu_int0 = true;
                    self.0.mcu_triggered = true;
                    0
                }
                _ => 0xFF,
            },
            Variant::Armedf => match a {
                0x00_0000..=0x05_FFFF => self.0.main_rom.get(a).copied().unwrap_or(0xFF),
                0x06_0000..=0x06_05FF => {
                    let w = self.0.spriteram[(a - 0x06_0000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x06_0600..=0x06_5FFF => self.0.wram[a - 0x06_0600],
                0x06_6000..=0x06_6FFF => {
                    let w = self.0.bg_vram[(a - 0x06_6000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x06_7000..=0x06_7FFF => {
                    let w = self.0.fg_vram[(a - 0x06_7000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x06_8000..=0x06_9FFF => {
                    if (a & 1) == 1 {
                        self.0.text_vram[(a - 0x06_8000) >> 1]
                    } else {
                        0
                    }
                }
                0x06_A000..=0x06_AFFF => {
                    let w = self.0.palram[(a - 0x06_A000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x06_B000..=0x06_BFFF => {
                    let w = self.0.spr_pal_clut[(a - 0x06_B000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x06_C000..=0x06_C007 => {
                    let w = self.read_input_word((a - 0x06_C000) >> 1);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x06_C008..=0x06_C7FF => self.0.extra_wram[a - 0x06_C000],
                _ => 0xFF,
            },
            _ => {
                // terraf / kozure / cclimbr2 / legion family
                let rom_end = if matches!(
                    self.0.variant,
                    Variant::Legion | Variant::LegionJb | Variant::LegionJb2
                ) {
                    0x03_FFFF
                } else {
                    0x05_FFFF
                };
                if a <= rom_end {
                    return self.0.main_rom.get(a).copied().unwrap_or(0xFF);
                }
                match a {
                    0x06_0000..=0x06_05FF => {
                        let w = self.0.spriteram[(a - 0x06_0000) >> 1];
                        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                    }
                    0x06_0600..=0x06_3FFF => self.0.wram[a - 0x06_0600],
                    0x06_4000..=0x06_4FFF => {
                        let w = self.0.palram[(a - 0x06_4000) >> 1];
                        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                    }
                    0x06_8000..=0x06_9FFF => {
                        if (a & 1) == 1 {
                            self.0.text_vram[(a - 0x06_8000) >> 1]
                        } else {
                            0
                        }
                    }
                    0x06_A000..=0x06_A9FF => self.0.extra_wram[a - 0x06_A000],
                    0x06_C000..=0x06_CFFF => {
                        let w = self.0.spr_pal_clut[(a - 0x06_C000) >> 1];
                        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                    }
                    0x07_0000..=0x07_0FFF => {
                        let w = self.0.fg_vram[(a - 0x07_0000) >> 1];
                        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                    }
                    0x07_4000..=0x07_4FFF => {
                        let w = self.0.bg_vram[(a - 0x07_4000) >> 1];
                        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                    }
                    0x07_8000..=0x07_8007 => {
                        let w = self.read_input_word((a - 0x07_8000) >> 1);
                        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                    }
                    _ => 0xFF,
                }
            }
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0xFF_FFFE) as usize;
        match self.0.variant {
            Variant::Skyrobo => match a {
                0x00_0000..=0x07_FFFE => read_be_u16(&self.0.main_rom, a),
                0x08_0000..=0x08_05FE => self.0.spriteram[(a - 0x08_0000) >> 1],
                0x08_0600..=0x08_3FFE => read_be_u16(&self.0.wram, a - 0x08_0600),
                0x08_4000..=0x08_5FFE => read_be_u16(&self.0.extra_wram, a - 0x08_4000),
                0x08_6000..=0x08_6FFE => self.0.bg_vram[(a - 0x08_6000) >> 1],
                0x08_7000..=0x08_7FFE => self.0.fg_vram[(a - 0x08_7000) >> 1],
                0x08_8000..=0x08_9FFE => u16::from(self.0.text_vram[(a - 0x08_8000) >> 1]),
                0x08_A000..=0x08_AFFE => self.0.palram[(a - 0x08_A000) >> 1],
                0x08_B000..=0x08_BFFE => self.0.spr_pal_clut[(a - 0x08_B000) >> 1],
                0x08_C000..=0x08_C006 => self.read_input_word((a - 0x08_C000) >> 1),
                0x40_0000 => {
                    self.0.mcu_int0 = true;
                    self.0.mcu_triggered = true;
                    0
                }
                _ => 0xFFFF,
            },
            Variant::Armedf => match a {
                0x00_0000..=0x05_FFFE => read_be_u16(&self.0.main_rom, a),
                0x06_0000..=0x06_05FE => self.0.spriteram[(a - 0x06_0000) >> 1],
                0x06_0600..=0x06_5FFE => read_be_u16(&self.0.wram, a - 0x06_0600),
                0x06_6000..=0x06_6FFE => self.0.bg_vram[(a - 0x06_6000) >> 1],
                0x06_7000..=0x06_7FFE => self.0.fg_vram[(a - 0x06_7000) >> 1],
                0x06_8000..=0x06_9FFE => u16::from(self.0.text_vram[(a - 0x06_8000) >> 1]),
                0x06_A000..=0x06_AFFE => self.0.palram[(a - 0x06_A000) >> 1],
                0x06_B000..=0x06_BFFE => self.0.spr_pal_clut[(a - 0x06_B000) >> 1],
                0x06_C000..=0x06_C006 => self.read_input_word((a - 0x06_C000) >> 1),
                0x06_C008..=0x06_C7FE => read_be_u16(&self.0.extra_wram, a - 0x06_C000),
                _ => 0xFFFF,
            },
            _ => {
                let rom_end = if matches!(
                    self.0.variant,
                    Variant::Legion | Variant::LegionJb | Variant::LegionJb2
                ) {
                    0x03_FFFE
                } else {
                    0x05_FFFE
                };
                if a <= rom_end {
                    return read_be_u16(&self.0.main_rom, a);
                }
                match a {
                    0x06_0000..=0x06_05FE => self.0.spriteram[(a - 0x06_0000) >> 1],
                    0x06_0600..=0x06_3FFE => read_be_u16(&self.0.wram, a - 0x06_0600),
                    0x06_4000..=0x06_4FFE => self.0.palram[(a - 0x06_4000) >> 1],
                    0x06_8000..=0x06_9FFE => u16::from(self.0.text_vram[(a - 0x06_8000) >> 1]),
                    0x06_A000..=0x06_A9FE => read_be_u16(&self.0.extra_wram, a - 0x06_A000),
                    0x06_C000..=0x06_CFFE => self.0.spr_pal_clut[(a - 0x06_C000) >> 1],
                    0x07_0000..=0x07_0FFE => self.0.fg_vram[(a - 0x07_0000) >> 1],
                    0x07_4000..=0x07_4FFE => self.0.bg_vram[(a - 0x07_4000) >> 1],
                    0x07_8000..=0x07_8006 => self.read_input_word((a - 0x07_8000) >> 1),
                    _ => 0xFFFF,
                }
            }
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0xFF_FFFF) as usize;
        match self.0.variant {
            Variant::Skyrobo => match a {
                0x08_0000..=0x08_05FF => {
                    let s = &mut self.0.spriteram[(a - 0x08_0000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x08_0600..=0x08_3FFF => self.0.wram[a - 0x08_0600] = val,
                0x08_4000..=0x08_5FFF => self.0.extra_wram[a - 0x08_4000] = val,
                0x08_6000..=0x08_6FFF => {
                    let s = &mut self.0.bg_vram[(a - 0x08_6000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x08_7000..=0x08_7FFF => {
                    let s = &mut self.0.fg_vram[(a - 0x08_7000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x08_8000..=0x08_9FFF => {
                    if (a & 1) == 1 {
                        self.0.text_vram[(a - 0x08_8000) >> 1] = val;
                    }
                }
                0x08_A000..=0x08_AFFF => self.0.write_pal_byte(a - 0x08_A000, val),
                0x08_B000..=0x08_BFFF => {
                    let s = &mut self.0.spr_pal_clut[(a - 0x08_B000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x08_D000 => {
                    let mut nv = self.0.vreg;
                    write_u16_hi(&mut nv, val);
                    self.0.write_io_reg(nv);
                }
                0x08_D001 => {
                    let mut nv = self.0.vreg;
                    write_u16_lo(&mut nv, val);
                    self.0.write_io_reg(nv);
                }
                0x08_D002 => write_u16_hi(&mut self.0.bg_scrollx, val),
                0x08_D003 => write_u16_lo(&mut self.0.bg_scrollx, val),
                0x08_D004 => write_u16_hi(&mut self.0.bg_scrolly, val),
                0x08_D005 => write_u16_lo(&mut self.0.bg_scrolly, val),
                0x08_D006 => write_u16_hi(&mut self.0.fg_scrollx, val),
                0x08_D007 => write_u16_lo(&mut self.0.fg_scrollx, val),
                0x08_D008 => write_u16_hi(&mut self.0.fg_scrolly, val),
                0x08_D009 => write_u16_lo(&mut self.0.fg_scrolly, val),
                0x08_D00B => self.0.soundlatch = ((val & 0x7F) << 1) | 1,
                0x08_D00E..=0x08_D00F => self.0.m68k_irq = 0,
                _ => {}
            },
            Variant::Armedf => match a {
                0x06_0000..=0x06_05FF => {
                    let s = &mut self.0.spriteram[(a - 0x06_0000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x06_0600..=0x06_5FFF => self.0.wram[a - 0x06_0600] = val,
                0x06_6000..=0x06_6FFF => {
                    let s = &mut self.0.bg_vram[(a - 0x06_6000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x06_7000..=0x06_7FFF => {
                    let s = &mut self.0.fg_vram[(a - 0x06_7000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x06_8000..=0x06_9FFF => {
                    if (a & 1) == 1 {
                        self.0.text_vram[(a - 0x06_8000) >> 1] = val;
                    }
                }
                0x06_A000..=0x06_AFFF => self.0.write_pal_byte(a - 0x06_A000, val),
                0x06_B000..=0x06_BFFF => {
                    let s = &mut self.0.spr_pal_clut[(a - 0x06_B000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x06_C000..=0x06_C7FF => self.0.extra_wram[a - 0x06_C000] = val,
                0x06_D000 => {
                    let mut nv = self.0.vreg;
                    write_u16_hi(&mut nv, val);
                    self.0.write_io_reg(nv);
                }
                0x06_D001 => {
                    let mut nv = self.0.vreg;
                    write_u16_lo(&mut nv, val);
                    self.0.write_io_reg(nv);
                }
                0x06_D002 => write_u16_hi(&mut self.0.bg_scrollx, val),
                0x06_D003 => write_u16_lo(&mut self.0.bg_scrollx, val),
                0x06_D004 => write_u16_hi(&mut self.0.bg_scrolly, val),
                0x06_D005 => write_u16_lo(&mut self.0.bg_scrolly, val),
                0x06_D006 => write_u16_hi(&mut self.0.fg_scrollx, val),
                0x06_D007 => write_u16_lo(&mut self.0.fg_scrollx, val),
                0x06_D008 => write_u16_hi(&mut self.0.fg_scrolly, val),
                0x06_D009 => write_u16_lo(&mut self.0.fg_scrolly, val),
                0x06_D00B => self.0.soundlatch = ((val & 0x7F) << 1) | 1,
                0x06_D00E..=0x06_D00F => self.0.m68k_irq = 0,
                _ => {}
            },
            _ => {
                // Bootleg legionjb / legionjb2 fg scroll writes.
                if (self.0.variant == Variant::LegionJb && (0x04_0000..=0x04_003F).contains(&a))
                    || (self.0.variant == Variant::LegionJb2 && a <= 0x00_003F)
                {
                    if (a & 1) == 1 {
                        let off = (a & 0x3F) >> 1;
                        if (0x0B..0x0F).contains(&off) {
                            self.0.legion_cmd[off - 0x0B] = u16::from(val);
                        }
                        self.0.fg_scrollx =
                            (self.0.legion_cmd[2] & 0xFF) | ((self.0.legion_cmd[3] & 3) << 8);
                        self.0.fg_scrolly =
                            (self.0.legion_cmd[0] & 0xFF) | ((self.0.legion_cmd[1] & 3) << 8);
                    }
                    return;
                }
                match a {
                    0x06_0000..=0x06_05FF => {
                        let s = &mut self.0.spriteram[(a - 0x06_0000) >> 1];
                        if (a & 1) == 0 {
                            write_u16_hi(s, val);
                        } else {
                            write_u16_lo(s, val);
                        }
                    }
                    0x06_0600..=0x06_3FFF => self.0.wram[a - 0x06_0600] = val,
                    0x06_4000..=0x06_4FFF => self.0.write_pal_byte(a - 0x06_4000, val),
                    0x06_8000..=0x06_9FFF => {
                        if (a & 1) == 1 {
                            self.0.text_vram[(a - 0x06_8000) >> 1] = val;
                        }
                    }
                    0x06_A000..=0x06_A9FF => self.0.extra_wram[a - 0x06_A000] = val,
                    0x06_C000..=0x06_CFFF => {
                        let s = &mut self.0.spr_pal_clut[(a - 0x06_C000) >> 1];
                        if (a & 1) == 0 {
                            write_u16_hi(s, val);
                        } else {
                            write_u16_lo(s, val);
                        }
                    }
                    0x07_0000..=0x07_0FFF => {
                        let s = &mut self.0.fg_vram[(a - 0x07_0000) >> 1];
                        if (a & 1) == 0 {
                            write_u16_hi(s, val);
                        } else {
                            write_u16_lo(s, val);
                        }
                    }
                    0x07_4000..=0x07_4FFF => {
                        let s = &mut self.0.bg_vram[(a - 0x07_4000) >> 1];
                        if (a & 1) == 0 {
                            write_u16_hi(s, val);
                        } else {
                            write_u16_lo(s, val);
                        }
                    }
                    0x07_C000 => {
                        let mut nv = self.0.vreg;
                        write_u16_hi(&mut nv, val);
                        self.0.write_io_reg(nv);
                    }
                    0x07_C001 => {
                        let mut nv = self.0.vreg;
                        write_u16_lo(&mut nv, val);
                        self.0.write_io_reg(nv);
                    }
                    0x07_C002 => write_u16_hi(&mut self.0.bg_scrollx, val),
                    0x07_C003 => write_u16_lo(&mut self.0.bg_scrollx, val),
                    0x07_C004 => write_u16_hi(&mut self.0.bg_scrolly, val),
                    0x07_C005 => write_u16_lo(&mut self.0.bg_scrolly, val),
                    0x07_C006 if self.0.variant == Variant::TerrafB => {
                        self.0.fg_scrolly = u16::from(val) | (self.0.fg_scrolly & 0x300);
                        self.0.waiting_msb = true;
                    }
                    0x07_C008 if self.0.variant == Variant::TerrafB => {
                        if self.0.waiting_msb {
                            self.0.scroll_msb = u16::from(val);
                            self.0.fg_scrollx =
                                (self.0.fg_scrollx & 0xFF) | (((self.0.scroll_msb >> 4) & 3) << 8);
                            self.0.fg_scrolly =
                                (self.0.fg_scrolly & 0xFF) | ((self.0.scroll_msb & 3) << 8);
                        } else {
                            self.0.fg_scrollx = u16::from(val) | (self.0.fg_scrollx & 0x300);
                        }
                    }
                    0x0C_0000 if self.0.variant == Variant::TerrafB => {
                        self.0.waiting_msb = false;
                    }
                    0x07_C00B => self.0.soundlatch = ((val & 0x7F) << 1) | 1,
                    0x07_C00E..=0x07_C00F => {
                        if let Some(ref mut mcu) = self.0.nb1414m4 {
                            mcu.vblank_trigger();
                        }
                        self.0.m68k_irq = 0;
                    }
                    _ => {}
                }
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0xFF_FFFE) as usize;
        match self.0.variant {
            Variant::Skyrobo => match a {
                0x08_0000..=0x08_05FE => self.0.spriteram[(a - 0x08_0000) >> 1] = val,
                0x08_0600..=0x08_3FFE => {
                    let off = a - 0x08_0600;
                    self.0.wram[off] = (val >> 8) as u8;
                    self.0.wram[off + 1] = val as u8;
                }
                0x08_4000..=0x08_5FFE => {
                    let off = a - 0x08_4000;
                    self.0.extra_wram[off] = (val >> 8) as u8;
                    self.0.extra_wram[off + 1] = val as u8;
                }
                0x08_6000..=0x08_6FFE => self.0.bg_vram[(a - 0x08_6000) >> 1] = val,
                0x08_7000..=0x08_7FFE => self.0.fg_vram[(a - 0x08_7000) >> 1] = val,
                0x08_8000..=0x08_9FFE => self.0.text_vram[(a - 0x08_8000) >> 1] = val as u8,
                0x08_A000..=0x08_AFFE => self.0.write_pal_word((a - 0x08_A000) >> 1, val),
                0x08_B000..=0x08_BFFE => self.0.spr_pal_clut[(a - 0x08_B000) >> 1] = val,
                0x08_D000 => self.0.write_io_reg(val),
                0x08_D002 => self.0.bg_scrollx = val,
                0x08_D004 => self.0.bg_scrolly = val,
                0x08_D006 => self.0.fg_scrollx = val,
                0x08_D008 => self.0.fg_scrolly = val,
                0x08_D00A => self.0.soundlatch = (((val as u8) & 0x7F) << 1) | 1,
                0x08_D00E => self.0.m68k_irq = 0,
                _ => {}
            },
            Variant::Armedf => match a {
                0x06_0000..=0x06_05FE => self.0.spriteram[(a - 0x06_0000) >> 1] = val,
                0x06_0600..=0x06_5FFE => {
                    let off = a - 0x06_0600;
                    self.0.wram[off] = (val >> 8) as u8;
                    self.0.wram[off + 1] = val as u8;
                }
                0x06_6000..=0x06_6FFE => self.0.bg_vram[(a - 0x06_6000) >> 1] = val,
                0x06_7000..=0x06_7FFE => self.0.fg_vram[(a - 0x06_7000) >> 1] = val,
                0x06_8000..=0x06_9FFE => self.0.text_vram[(a - 0x06_8000) >> 1] = val as u8,
                0x06_A000..=0x06_AFFE => self.0.write_pal_word((a - 0x06_A000) >> 1, val),
                0x06_B000..=0x06_BFFE => self.0.spr_pal_clut[(a - 0x06_B000) >> 1] = val,
                0x06_C000..=0x06_C7FE => {
                    let off = a - 0x06_C000;
                    self.0.extra_wram[off] = (val >> 8) as u8;
                    self.0.extra_wram[off + 1] = val as u8;
                }
                0x06_D000 => self.0.write_io_reg(val),
                0x06_D002 => self.0.bg_scrollx = val,
                0x06_D004 => self.0.bg_scrolly = val,
                0x06_D006 => self.0.fg_scrollx = val,
                0x06_D008 => self.0.fg_scrolly = val,
                0x06_D00A => self.0.soundlatch = (((val as u8) & 0x7F) << 1) | 1,
                0x06_D00E => self.0.m68k_irq = 0,
                _ => {}
            },
            _ => {
                if (self.0.variant == Variant::LegionJb && (0x04_0000..=0x04_003E).contains(&a))
                    || (self.0.variant == Variant::LegionJb2 && a <= 0x00_003E)
                {
                    let off = (a & 0x3F) >> 1;
                    if (0x0B..0x0F).contains(&off) {
                        self.0.legion_cmd[off - 0x0B] = val & 0xFF;
                    }
                    self.0.fg_scrollx =
                        (self.0.legion_cmd[2] & 0xFF) | ((self.0.legion_cmd[3] & 3) << 8);
                    self.0.fg_scrolly =
                        (self.0.legion_cmd[0] & 0xFF) | ((self.0.legion_cmd[1] & 3) << 8);
                    return;
                }
                match a {
                    0x06_0000..=0x06_05FE => self.0.spriteram[(a - 0x06_0000) >> 1] = val,
                    0x06_0600..=0x06_3FFE => {
                        let off = a - 0x06_0600;
                        self.0.wram[off] = (val >> 8) as u8;
                        self.0.wram[off + 1] = val as u8;
                    }
                    0x06_4000..=0x06_4FFE => self.0.write_pal_word((a - 0x06_4000) >> 1, val),
                    0x06_8000..=0x06_9FFE => self.0.text_vram[(a - 0x06_8000) >> 1] = val as u8,
                    0x06_A000..=0x06_A9FE => {
                        let off = a - 0x06_A000;
                        self.0.extra_wram[off] = (val >> 8) as u8;
                        self.0.extra_wram[off + 1] = val as u8;
                    }
                    0x06_C000..=0x06_CFFE => self.0.spr_pal_clut[(a - 0x06_C000) >> 1] = val,
                    0x07_0000..=0x07_0FFE => self.0.fg_vram[(a - 0x07_0000) >> 1] = val,
                    0x07_4000..=0x07_4FFE => self.0.bg_vram[(a - 0x07_4000) >> 1] = val,
                    0x07_C000 => self.0.write_io_reg(val),
                    0x07_C002 => self.0.bg_scrollx = val,
                    0x07_C004 => self.0.bg_scrolly = val,
                    0x07_C006 if self.0.variant == Variant::TerrafB => {
                        let hi = (val >> 8) as u8;
                        self.0.fg_scrolly = u16::from(hi) | (self.0.fg_scrolly & 0x300);
                        self.0.waiting_msb = true;
                    }
                    0x07_C008 if self.0.variant == Variant::TerrafB => {
                        let hi = (val >> 8) as u8;
                        if self.0.waiting_msb {
                            self.0.scroll_msb = u16::from(hi);
                            self.0.fg_scrollx =
                                (self.0.fg_scrollx & 0xFF) | (((self.0.scroll_msb >> 4) & 3) << 8);
                            self.0.fg_scrolly =
                                (self.0.fg_scrolly & 0xFF) | ((self.0.scroll_msb & 3) << 8);
                        } else {
                            self.0.fg_scrollx = u16::from(hi) | (self.0.fg_scrollx & 0x300);
                        }
                    }
                    0x0C_0000 if self.0.variant == Variant::TerrafB => {
                        self.0.waiting_msb = false;
                    }
                    0x07_C00A => self.0.soundlatch = (((val as u8) & 0x7F) << 1) | 1,
                    0x07_C00E => {
                        if let Some(ref mut mcu) = self.0.nb1414m4 {
                            mcu.vblank_trigger();
                        }
                        self.0.m68k_irq = 0;
                    }
                    _ => {}
                }
            }
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.m68k_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_irq != 0 { at } else { u64::MAX }
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        matches!(addr & 0xFF_FFFE, 0x06_D00E | 0x07_C00E | 0x08_D00E)
    }
}

struct AudioBus<'a>(&'a mut ArmedfState);

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.0.variant.uses_cclimbr2_soundmap() {
            match a {
                0x0000..=0xBFFF => self.0.audio_rom.get(a).copied().unwrap_or(0xFF),
                0xC000..=0xFFFF => self.0.audio_ram[a - 0xC000],
                _ => 0xFF,
            }
        } else {
            match a {
                0x0000..=0xF7FF => self.0.audio_rom.get(a).copied().unwrap_or(0xFF),
                0xF800..=0xFFFF => self.0.audio_ram[a - 0xF800],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if self.0.variant.uses_cclimbr2_soundmap() {
            if a >= 0xC000 {
                self.0.audio_ram[a - 0xC000] = value;
            }
        } else if a >= 0xF800 {
            self.0.audio_ram[a - 0xF800] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x04 => {
                self.0.soundlatch = 0;
                0
            }
            0x06 => self.0.soundlatch,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 | 0x01 => self.0.opl.write_port((port & 1) as u8, value),
            0x02 => self.0.dac1 = value,
            0x03 => self.0.dac2 = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if at >= self.0.audio_irq_next {
            self.0.audio_irq_pending = true;
            while self.0.audio_irq_next <= at {
                self.0.audio_irq_next += Z80_IRQ_PERIOD;
            }
        }
        self.0.audio_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.audio_irq_pending { at } else { self.0.audio_irq_next }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio_irq_pending = false;
        0xFF
    }
}

struct ExtraZ80Bus<'a>(&'a mut ArmedfState);

impl Z80Bus for ExtraZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0x0000..=0x3FFF => self.0.extra_rom.get(a).copied().unwrap_or(0xFF),
            0x4000..=0x4FFF => self.0.text_vram[a - 0x4000],
            0x5000..=0x5FFF => self.0.extra_ram5[a - 0x5000],
            0x8000..=0x87FF => self.0.extra_ram8[a - 0x8000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0x4000..=0x4FFF => self.0.text_vram[a - 0x4000] = value,
            0x5000..=0x5FFF => self.0.extra_ram5[a - 0x5000] = value,
            0x8000..=0x87FF => self.0.extra_ram8[a - 0x8000] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.0.fg_scrollx = u16::from(value) | (self.0.fg_scrollx & 0x300),
            0x01 => self.0.fg_scrolly = u16::from(value) | (self.0.fg_scrolly & 0x300),
            0x02 => {
                self.0.fg_scrolly = (u16::from(value & 0x03) << 8) | (self.0.fg_scrolly & 0xFF);
                self.0.fg_scrollx =
                    (u16::from((value & 0x0C) >> 2) << 8) | (self.0.fg_scrollx & 0xFF);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.extra_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.extra_irq { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.extra_irq = false;
        0xFF
    }
}

struct SkyroboMcuBus<'a>(&'a mut ArmedfState);

impl Mcs51Bus for SkyroboMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if (0x0600..=0x3FFF).contains(&a) { self.0.wram[a - 0x0600] } else { 0xFF }
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if (0x0600..=0x3FFF).contains(&a) {
            self.0.wram[a - 0x0600] = value;
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 1 { latch & 0xDF } else { latch }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }
}

/// Nichibutsu Armed F / Terra Force / Legion / Crazy Climber 2 / Sky Robo board driver.
pub struct ArmedfBoard {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    extra_cpu: Option<Z80Cpu>,
    mcu: Option<Mcs51Cpu>,
    state: ArmedfState,
    fb: Framebuffer,
    primap: Vec<u8>,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl ArmedfBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Variant::from_shortname(rom_set.desc.shortname);
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if variant == Variant::Kozure && main_rom.len() >= 0x1016E {
            // MAME init_kozure: patch timer-over bug and POST ROM checksum check.
            main_rom[0x1016C] = 0x4E;
            main_rom[0x1016D] = 0x71;
            main_rom[0x04FC6] = 0x4E;
            main_rom[0x04FC7] = 0x71;
        }

        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let extra_rom = rom_set.region("extra").map_or_else(Vec::new, <[u8]>::to_vec);
        let mcu_rom = rom_set.region("mcu").map_or_else(Vec::new, <[u8]>::to_vec);

        let (tx_tiles, tx_count) = decode_8x8_4bpp_lsb(rom_set.require_region("text")?);
        let (fg_tiles, fg_count) = decode_16x16_4bpp_lsb(rom_set.require_region("foreground")?);
        let (bg_tiles, bg_count) = decode_16x16_4bpp_lsb(rom_set.require_region("background")?);
        let (spr_tiles, spr_count) = decode_16x16_4bpp_lsb(rom_set.require_region("sprite")?);

        let nb1414m4 = if variant.has_nb1414m4() {
            Some(Nb1414m4::new(rom_set.require_region("nb1414m4")?.to_vec()))
        } else {
            None
        };

        let wram_len = match variant {
            Variant::Armedf => 0x5A00,  // 0x060600..=0x065FFF
            Variant::Skyrobo => 0x3A00, // 0x080600..=0x083FFF (shared with i8751)
            _ => 0x3A00,                // 0x060600..=0x063FFF
        };
        let extra_wram_len = match variant {
            Variant::Skyrobo => 0x2000, // 0x084000..=0x085FFF
            Variant::Armedf => 0x0800,  // 0x06C000..=0x06C7FF
            _ => 0x0A00,                // 0x06A000..=0x06A9FF
        };

        let opl = if variant.uses_ym3526() { Opl::ym3526() } else { Opl::ym3812() };
        let (_, _, w, h) = variant.screen_geometry();

        let state = ArmedfState {
            variant,
            main_rom,
            audio_rom,
            extra_rom,
            mcu_rom,
            tx_tiles,
            tx_count,
            fg_tiles,
            fg_count,
            bg_tiles,
            bg_count,
            spr_tiles,
            spr_count,
            spriteram: vec![0; 768],
            buffered_spr: vec![0; 768],
            wram: vec![0; wram_len],
            extra_wram: vec![0; extra_wram_len],
            palram: vec![0; 2048],
            pal_rgba: vec![[0, 0, 0, 0xFF]; 2048],
            text_vram: vec![0; 0x1000],
            spr_pal_clut: vec![0; 2048],
            fg_vram: vec![0; 2048],
            bg_vram: vec![0; 2048],
            vreg: 0,
            fg_scrollx: 0,
            fg_scrolly: 0,
            bg_scrollx: 0,
            bg_scrolly: 0,
            scroll_msb: 0,
            waiting_msb: false,
            legion_cmd: [0; 4],
            flip_screen: false,
            m68k_irq: 0,
            nb1414m4,
            extra_ram5: vec![0; 0x1000],
            extra_ram8: vec![0; 0x0800],
            extra_irq: false,
            mcu_int0: false,
            mcu_triggered: false,
            frame_number: 0,
            audio_ram: vec![0; 0x4000],
            soundlatch: 0,
            audio_irq_pending: false,
            audio_irq_next: Z80_IRQ_PERIOD,
            opl,
            dac1: 0,
            dac2: 0,
            dac1_dc: DcBlocker::new(),
            dac2_dc: DcBlocker::new(),
            opl_clk_rem: 0,
            audio_buf: Vec::with_capacity(1024),
            render_audio_now: true,
            input: FrameInput::default(),
            cfg: *config,
        };

        let extra_cpu =
            if variant == Variant::TerrafJb { Some(crate::z80::power_on()) } else { None };
        let mcu = if variant == Variant::Skyrobo {
            Some(Mcs51Cpu::new(ModelOrI8751::I8751))
        } else {
            None
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            extra_cpu,
            mcu,
            state,
            fb: Framebuffer::new(w as u32, h as u32),
            primap: vec![0; w * h],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }

    fn service_skyrobo_mcu(&mut self, budget_cycles: u64) {
        if let Some(ref mut mcu) = self.mcu {
            let target = mcu.cycles() + budget_cycles;
            let mut bus = SkyroboMcuBus(&mut self.state);
            while mcu.cycles() < target {
                let prev_pc = mcu.pc;
                mcu.step(&mut bus);
                if bus.0.mcu_int0 && (mcu.pc == 0x0003 || prev_pc == 0x0003) {
                    bus.0.mcu_int0 = false;
                }
            }
        }
    }
}

type ModelOrI8751 = Mcs51Model;

impl ArcadeDriver for ArmedfBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let ym = if self.state.variant.uses_ym3526() { "YM3526" } else { "YM3812" };
        let extra = match self.state.variant {
            Variant::Legion | Variant::Terraf | Variant::Kozure | Variant::Cclimbr2 => {
                " + NB1414M4"
            }
            Variant::TerrafJb => " + Z80 MCU",
            Variant::Skyrobo => " + i8751 MCU",
            _ => "",
        };
        format!("MC68000 @ 8 MHz + Z80 @ 4 MHz + {ym} @ 4 MHz + 2x DAC{extra} (Nichibutsu Armed F)")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.audio_buf.clear();

        let (_, vis_y0, _, h) = self.state.variant.screen_geometry();
        let vblank_line = vis_y0 + h;
        let irq_lvl = self.state.variant.vblank_irq_level();

        let m68k_start = self.main_cpu.cycles();
        let audio_start = self.audio_cpu.cycles();
        let extra_start = self.extra_cpu.as_ref().map_or(0, Z80Cpu::cycles);

        let m68k_frame = ((u128::from(FRAME_PIXELS)
            * u128::from(M68K_CLOCK_HZ)
            * u128::from(self.cpu_speed_percent))
            / (u128::from(PIXEL_CLOCK_HZ) * 100)) as u64;
        let audio_frame = ((u128::from(FRAME_PIXELS) * u128::from(AUDIO_Z80_HZ))
            / u128::from(PIXEL_CLOCK_HZ)) as u64;
        let extra_frame = ((u128::from(FRAME_PIXELS) * u128::from(EXTRA_Z80_HZ))
            / u128::from(PIXEL_CLOCK_HZ)) as u64;
        let mcu_per_line = (FRAME_PIXELS * MCS51_MCYCLE_HZ) / (PIXEL_CLOCK_HZ * TOTAL_LINES as u64);

        let mut prev_audio = audio_start;

        for line in 0..TOTAL_LINES {
            if line == vblank_line {
                self.state.buffered_spr.copy_from_slice(&self.state.spriteram);
                self.state.m68k_irq = irq_lvl;
                self.main_cpu.invalidate_irq_cache();
            }

            let m68k_target = m68k_start + (m68k_frame * (line as u64 + 1)) / TOTAL_LINES as u64;
            let audio_target = audio_start + (audio_frame * (line as u64 + 1)) / TOTAL_LINES as u64;

            {
                let mut mbus = MainBus(&mut self.state);
                self.main_cpu.run(&mut mbus, m68k_target);
            }

            if self.state.mcu_triggered {
                self.state.mcu_triggered = false;
                self.service_skyrobo_mcu(2000);
            } else if self.mcu.is_some() {
                self.service_skyrobo_mcu(mcu_per_line.max(1));
            }

            if let Some(ref mut ecpu) = self.extra_cpu {
                let extra_target =
                    extra_start + (extra_frame * (line as u64 + 1)) / TOTAL_LINES as u64;
                let mut ebus = ExtraZ80Bus(&mut self.state);
                ecpu.run(&mut ebus, extra_target);
            }

            {
                let mut abus = AudioBus(&mut self.state);
                self.audio_cpu.run(&mut abus, audio_target);
            }
            let audio_now = self.audio_cpu.cycles();
            let audio_delta = audio_now.saturating_sub(prev_audio);
            prev_audio = audio_now;
            self.state.step_sound_clocks(audio_delta);
        }

        if render_video {
            self.state.render(&mut self.fb, &mut self.primap);
        }

        let num = self.audio_sample_rem + FRAME_PIXELS * u64::from(DEFAULT_SAMPLE_RATE);
        let out_samples = (num / PIXEL_CLOCK_HZ) as usize;
        self.audio_sample_rem = num % PIXEL_CLOCK_HZ;

        self.mixer.begin_frame(out_samples);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.state.audio_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.state.frame_number = self.state.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.mixer.reset();
        self.audio_sample_rem = 0;
        {
            let mut mbus = MainBus(&mut self.state);
            self.main_cpu.reset(&mut mbus);
        }
        self.audio_cpu.reset();
        self.state.audio_irq_next = self.audio_cpu.cycles() + Z80_IRQ_PERIOD;
        if let Some(ref mut ecpu) = self.extra_cpu {
            ecpu.reset();
        }
        if let Some(ref mut mcu) = self.mcu {
            mcu.reset();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ARMF", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            if let Some(ref mut ecpu) = self.extra_cpu {
                ecpu.state(io);
            }
            if let Some(ref mut mcu) = self.mcu {
                mcu.state(io);
            }
            for w in &mut self.state.spriteram {
                w.state(io);
            }
            for w in &mut self.state.buffered_spr {
                w.state(io);
            }
            self.state.wram.state(io);
            self.state.extra_wram.state(io);
            for w in &mut self.state.palram {
                w.state(io);
            }
            if io.loading() {
                self.state.rebuild_palette_cache();
            }
            self.state.text_vram.state(io);
            for w in &mut self.state.spr_pal_clut {
                w.state(io);
            }
            for w in &mut self.state.fg_vram {
                w.state(io);
            }
            for w in &mut self.state.bg_vram {
                w.state(io);
            }
            self.state.vreg.state(io);
            self.state.fg_scrollx.state(io);
            self.state.fg_scrolly.state(io);
            self.state.bg_scrollx.state(io);
            self.state.bg_scrolly.state(io);
            self.state.scroll_msb.state(io);
            self.state.waiting_msb.state(io);
            self.state.legion_cmd.state(io);
            self.state.flip_screen.state(io);
            self.state.m68k_irq.state(io);
            if let Some(ref mut mcu) = self.state.nb1414m4 {
                mcu.state(io);
            }
            self.state.extra_ram5.state(io);
            self.state.extra_ram8.state(io);
            self.state.extra_irq.state(io);
            self.state.mcu_int0.state(io);
            self.state.mcu_triggered.state(io);
            self.state.frame_number.state(io);
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.audio_irq_pending.state(io);
            self.state.audio_irq_next.state(io);
            self.state.opl.state(io);
            self.state.dac1.state(io);
            self.state.dac2.state(io);
            self.state.dac1_dc.state(io);
            self.state.dac2_dc.state(io);
            self.state.opl_clk_rem.state(io);
            self.mixer.state(io);
            self.audio_sample_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }
}
