//! Nichibutsu Terra Cresta / Soldier Girl Amazon / Kid no Hore Hore Daisakusen
//! (`terracre`, `amazon`, `horekid`, 1985-1987) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC68000 @ 8 MHz (`16 MHz / 2`), VBlank IRQ 1 (hold-line,
//!   autovector).
//! - Audio CPU: Zilog Z80 @ 4 MHz (`16 MHz / 4`), periodic IRQ at `4 MHz / 512`
//!   (`7812.5 Hz`, hold-line).
//! - Sound chips: Yamaha YM3526 (OPL) @ 4 MHz (`terracre*`, `amazon*`, `horekid*`)
//!   or Yamaha YM2203 (OPN) @ 4 MHz (`terracren`), plus dual 8-bit R2R DACs.
//! - Custom protection chip: Nichibutsu NB1412M2 (`amazon`, `amazont`, `amatelas`,
//!   `horekid`) mapped at `0x070000..=0x070003`.
//! - Video: `256 x 224` visible (`Orientation::Rotate270`, `60 Hz`), 64x32 16x16
//!   scrolling background tilemap, 64x32 8x8 foreground character layer, and 64
//!   buffered 16x16 sprites using dual PROM palette lookup tables.
//!
//! Derived from audited MAME `mame0289` (`src/mame/nichibutsu/terracre.cpp`,
//! BSD-3-Clause, Carlos A. Lozano; `nb1412m2.cpp`, LGPL-2.1+, Angelo Salese).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, YM2203_FM, YM2203_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, decode_8x8_4bpp_lsb, decode_16x16_4bpp_lsb, decode_16x16_split_sprites, pal4bit,
    read_be_u16, write_u16_hi, write_u16_lo,
};
use super::nb1412m2::Nb1412m2;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// One step of each 8-bit DAC, at MAME's routes.
const DAC_STEPS: [i32; 2] = [route(0.2326, 1.0), route(0.5116, 1.0)];

/// Board driver identifier for Nichibutsu Terra Cresta / Amazon / Horekid hardware.
pub const DRIVER_ID: &str = "terracre";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y0: usize = 16;
const TOTAL_LINES: usize = 256;
const SAMPLES_PER_FRAME: usize = 735; // 44100 / 60

const M68K_CLOCK_HZ: u64 = 8_000_000;
const Z80_CLOCK_HZ: u64 = 4_000_000;
const Z80_IRQ_PERIOD: u64 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    TerracreYm3526,
    TerracreYm2203,
    Amazon,
    Horekid,
    HorekidBootleg,
    HorekidBootleg2,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "terracren" => Self::TerracreYm2203,
            "amazon" | "amazont" | "amatelas" => Self::Amazon,
            "horekid" => Self::Horekid,
            "horekidb" | "boobhack" => Self::HorekidBootleg,
            "horekidb2" => Self::HorekidBootleg2,
            _ => Self::TerracreYm3526,
        }
    }

    const fn is_amazon_map(self) -> bool {
        matches!(self, Self::Amazon | Self::Horekid | Self::HorekidBootleg | Self::HorekidBootleg2)
    }

    const fn uses_ym2203(self) -> bool {
        matches!(self, Self::TerracreYm2203)
    }

    const fn has_nb1412m2(self) -> bool {
        matches!(self, Self::Amazon | Self::Horekid)
    }
}

/// Constructs a Terra Cresta / Amazon / Horekid board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TerracreBoard::new(rom_set, config)?))
}

struct TerracreState {
    variant: Variant,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    fg_tiles: Vec<u8>,
    fg_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,
    coltable: [u8; 256],
    fg_pal: [[u8; 4]; 16],
    bg_pal: [[u8; 4]; 256],
    spr_pal: Vec<[u8; 4]>, // 4096 entries

    // Main 68000 memory & video registers.
    wram: Vec<u8>,          // 0x020200..0x021FFF (7680B) or 0x040200..0x040FFF (3584B)
    extra_ram: Vec<u8>,     // 0x023000..0x023FFF (4096B, terracre only)
    spriteram: Vec<u16>,    // 256 words (512B)
    buffered_spr: Vec<u16>, // 256 words (512B)
    bg_videoram: Vec<u16>,  // 2048 words (4 KiB)
    fg_videoram: Vec<u16>,  // 2048 words (4 KiB)
    xscroll: u16,
    yscroll: u16,
    flip_screen: bool,
    m68k_irq1: bool,
    prot: Option<Nb1412m2>,

    // Audio subsystem state.
    audio_ram: Vec<u8>, // 4 KiB (0xC000..=0xCFFF)
    soundlatch: u8,
    z80_irq_pending: bool,
    z80_irq_next: u64,
    ym3526: Opl,
    ym2203: Ym2203,
    dac1: u8,
    dac2: u8,
    dac1_dc: DcBlocker,
    dac2_dc: DcBlocker,
    ym_clk_rem: u64,
    audio_buf: Vec<i16>,
    render_audio_now: bool,

    // Inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl TerracreState {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.extra_ram.fill(0);
        self.spriteram.fill(0);
        self.buffered_spr.fill(0);
        self.bg_videoram.fill(0);
        self.fg_videoram.fill(0);
        self.xscroll = 0;
        self.yscroll = 0;
        self.flip_screen = false;
        self.m68k_irq1 = false;
        if let Some(ref mut p) = self.prot {
            p.reset();
        }
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.z80_irq_pending = false;
        self.z80_irq_next = Z80_IRQ_PERIOD;
        self.ym3526.reset();
        self.ym2203.reset();
        self.dac1 = 0;
        self.dac2 = 0;
        self.dac1_dc.reset();
        self.dac2_dc.reset();
        self.ym_clk_rem = 0;
        self.audio_buf.clear();
    }

    #[inline]
    fn pad_bits(pad: ArcadePad) -> u8 {
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }

    #[inline]
    fn system_word(&self, swap_start: bool) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut hi = 0xFFu8;
        let (s1_bit, s2_bit) = if swap_start { (0x02, 0x01) } else { (0x01, 0x02) };
        if p1.has(ArcadePad::START) {
            hi &= !s1_bit;
        }
        if p2.has(ArcadePad::START) {
            hi &= !s2_bit;
        }
        if p1.has(ArcadePad::COIN) {
            hi &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            hi &= !0x08;
        }
        if p1.has(ArcadePad::SERVICE) {
            hi &= !0x10;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            hi &= !0x20;
        }
        (u16::from(hi) << 8) | 0x00FF
    }

    #[inline]
    fn dsw_word(&self) -> u16 {
        // Defaults match MAME terracre.cpp for each game.
        let (def_a, def_b) = match self.variant {
            Variant::TerracreYm3526 | Variant::TerracreYm2203 | Variant::Amazon => (0xDF, 0xFF),
            Variant::Horekid | Variant::HorekidBootleg | Variant::HorekidBootleg2 => (0xCF, 0xFF),
        };
        let mut dsw1 = if self.input.dip_a != 0 { self.input.dip_a } else { def_a };
        let mut dsw2 = if self.input.dip_b != 0 { self.input.dip_b } else { def_b };
        if self.cfg.free_play {
            dsw2 &= !0x03;
        }
        match self.variant {
            Variant::Horekid | Variant::HorekidBootleg | Variant::HorekidBootleg2 => {
                match self.cfg.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy => dsw1 = (dsw1 & !0xC0) | 0xC0,
                    Difficulty::Normal => dsw1 = (dsw1 & !0xC0) | 0x80,
                    Difficulty::Hard => dsw1 = (dsw1 & !0xC0) | 0x40,
                    Difficulty::Hardest => dsw1 &= !0xC0,
                }
            }
            _ => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw2 |= 0x10,
                Difficulty::Hard | Difficulty::Hardest => dsw2 &= !0x10,
            },
        }
        (u16::from(dsw2) << 8) | u16::from(dsw1)
    }

    #[inline]
    fn read_input_slot(&self, slot: usize) -> u16 {
        let idx = if self.variant == Variant::HorekidBootleg2 { 3 - slot } else { slot };
        match self.variant {
            Variant::TerracreYm3526 | Variant::TerracreYm2203 => match idx {
                0 => 0xFF00 | u16::from(Self::pad_bits(self.input.pads[0])),
                1 => 0xFF00 | u16::from(Self::pad_bits(self.input.pads[1])),
                2 => self.system_word(false),
                _ => self.dsw_word(),
            },
            Variant::Amazon => match idx {
                0 => 0xFF00 | u16::from(Self::pad_bits(self.input.pads[0])),
                1 => 0xFF00 | u16::from(Self::pad_bits(self.input.pads[1])),
                2 => self.system_word(true),
                _ => self.dsw_word(),
            },
            Variant::Horekid | Variant::HorekidBootleg | Variant::HorekidBootleg2 => match idx {
                0 => self.dsw_word(),
                1 => self.system_word(self.variant == Variant::HorekidBootleg2),
                2 => 0xFF00 | u16::from(Self::pad_bits(self.input.pads[1])),
                _ => 0xFF00 | u16::from(Self::pad_bits(self.input.pads[0])),
            },
        }
    }

    fn step_sound_clocks(&mut self, clocks: u64) {
        self.ym_clk_rem += clocks;
        let step_clks = if self.variant.uses_ym2203() {
            u64::from(self.ym2203.clocks_per_sample())
        } else {
            u64::from(self.ym3526.clocks_per_sample())
        };
        let samples = (self.ym_clk_rem / step_clks) as u32;
        self.ym_clk_rem %= step_clks;
        if samples == 0 {
            return;
        }
        if !self.render_audio_now {
            if self.variant.uses_ym2203() {
                self.ym2203.step_timers_only(samples);
            } else {
                self.ym3526.step_timers_only(samples);
            }
            return;
        }

        for _ in 0..samples {
            let ym_s = if self.variant.uses_ym2203() {
                let (fm, ssg) = self.ym2203.step_sample_parts();
                // The SSG's amplifiers are in its route: 0.135 for A and B, 0.096 for C.
                ((i32::from(fm) * route(0.2415, YM2203_FM)) >> 8)
                    + ((i32::from(ssg) * route(0.12, YM2203_SSG)) >> 8)
            } else {
                (i32::from(self.ym3526.step_sample()) * route(0.2558, OPL)) >> 8
            };
            let d1 = i32::from(self.dac1_dc.process(i32::from(self.dac1) * DAC_STEPS[0]));
            let d2 = i32::from(self.dac2_dc.process(i32::from(self.dac2) * DAC_STEPS[1]));
            self.audio_buf.push((ym_s + d1 + d2).clamp(-32768, 32767) as i16);
        }
    }

    fn render(&self, fb: &mut Framebuffer) {
        let rgba = fb.rgba_mut();
        let flip = self.flip_screen;

        // 1. Background 16x16 tilemap (64x32, TILEMAP_SCAN_COLS -> col * 32 + row).
        if (self.xscroll & 0x2000) != 0 || self.bg_count == 0 {
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 0xFF];
            }
        } else {
            let sx_scroll = i32::from(self.xscroll);
            let sy_scroll = i32::from(self.yscroll);
            for py in 0..SCREEN_H {
                let screen_y = py + VIS_Y0;
                let map_y = if flip {
                    (255 - screen_y as i32 + sy_scroll).rem_euclid(512) as usize
                } else {
                    (screen_y as i32 + sy_scroll).rem_euclid(512) as usize
                };
                let tile_row = map_y >> 4;
                let fine_y = map_y & 15;
                let row_off = py * SCREEN_W;
                for px in 0..SCREEN_W {
                    let map_x = if flip {
                        (255 - px as i32 + sx_scroll).rem_euclid(1024) as usize
                    } else {
                        (px as i32 + sx_scroll).rem_euclid(1024) as usize
                    };
                    let tile_col = map_x >> 4;
                    let fine_x = map_x & 15;
                    let tdata = self.bg_videoram[tile_col * 32 + tile_row];
                    let code = usize::from(tdata & 0x03FF) % self.bg_count;
                    let color = usize::from((tdata >> 11) & 0x0F);
                    let pen = usize::from(self.bg_tiles[code * 256 + fine_y * 16 + fine_x]);
                    let off = (row_off + px) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.bg_pal[(color << 4) | pen]);
                }
            }
        }

        // 2. Buffered sprites (64 sprites * 4 words).
        if self.spr_count > 0 {
            let horekid_mode = self.spr_count > 0x200;
            let trans_pen: u8 = if horekid_mode { 0x0F } else { 0x00 };

            for idx in 0..64 {
                let base = idx * 4;
                let mut tile = usize::from(self.buffered_spr[base + 1] & 0xFF);
                let attrs = self.buffered_spr[base + 2];
                let mut flipx = (attrs & 0x04) != 0;
                let mut flipy = (attrs & 0x08) != 0;
                let mut color = usize::from((attrs & 0xF0) >> 4);
                let mut sx = i32::from(self.buffered_spr[base + 3] & 0xFF) - 0x80
                    + 256 * i32::from(attrs & 1);
                let mut sy = 240 - i32::from(self.buffered_spr[base] & 0xFF);

                if horekid_mode {
                    if (attrs & 0x02) != 0 {
                        tile |= 0x200;
                    }
                    if (attrs & 0x10) != 0 {
                        tile |= 0x100;
                    }
                    let mut bank = (tile & 0xFC) >> 1;
                    if (tile & 0x200) != 0 {
                        bank |= 0x80;
                    }
                    if (tile & 0x100) != 0 {
                        bank |= 0x01;
                    }
                    color &= 0x0E;
                    color += 16 * usize::from(self.coltable[bank & 0xFF] & 0x0F);
                } else {
                    if (attrs & 0x02) != 0 {
                        tile |= 0x100;
                    }
                    color += 16 * usize::from(self.coltable[(tile >> 1) & 0xFF] & 0x0F);
                }

                if flip {
                    sx = 240 - sx;
                    sy = 240 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let src = &self.spr_tiles[(tile % self.spr_count) * 256..][..256];
                let pal_base = (color & 0xFF) * 16;
                for ty in 0..16 {
                    let py = sy + ty as i32 - VIS_Y0 as i32;
                    if py < 0 || py >= SCREEN_H as i32 {
                        continue;
                    }
                    let src_y = if flipy { 15 - ty } else { ty };
                    let dst_row = (py as usize) * SCREEN_W;
                    for tx in 0..16 {
                        let px = sx + tx as i32;
                        if px < 0 || px >= SCREEN_W as i32 {
                            continue;
                        }
                        let src_x = if flipx { 15 - tx } else { tx };
                        let pen = src[src_y * 16 + src_x];
                        if pen == trans_pen {
                            continue;
                        }
                        let off = (dst_row + px as usize) * 4;
                        rgba[off..off + 4]
                            .copy_from_slice(&self.spr_pal[pal_base + usize::from(pen)]);
                    }
                }
            }
        }

        // 3. Foreground 8x8 tilemap (64x32, TILEMAP_SCAN_COLS -> col * 32 + row).
        if (self.xscroll & 0x1000) == 0 && self.fg_count > 0 {
            for col in 0..32usize {
                for row in 0..32usize {
                    let code = usize::from(self.fg_videoram[col * 32 + row] & 0xFF);
                    let src = &self.fg_tiles[(code % self.fg_count) * 64..][..64];
                    let base_x = if flip { (31 - col) as i32 * 8 } else { col as i32 * 8 };
                    let base_y = if flip {
                        (31 - row) as i32 * 8 - VIS_Y0 as i32
                    } else {
                        row as i32 * 8 - VIS_Y0 as i32
                    };
                    for ty in 0..8 {
                        let py = base_y + ty as i32;
                        if py < 0 || py >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flip { 7 - ty } else { ty };
                        let dst_row = (py as usize) * SCREEN_W;
                        for tx in 0..8 {
                            let px = base_x + tx as i32;
                            if px < 0 || px >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flip { 7 - tx } else { tx };
                            let pen = src[src_y * 8 + src_x];
                            if pen == 0x0F {
                                continue;
                            }
                            let off = (dst_row + px as usize) * 4;
                            rgba[off..off + 4].copy_from_slice(&self.fg_pal[usize::from(pen)]);
                        }
                    }
                }
            }
        }
    }
}

struct MainBus<'a>(&'a mut TerracreState);

impl M68kBus for MainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0xFF_FFFF) as usize;
        if a <= 0x01_FFFF {
            return self.0.main_rom.get(a).copied().unwrap_or(0xFF);
        }
        if !self.0.variant.is_amazon_map() {
            match a {
                0x02_0000..=0x02_01FF => {
                    let w = self.0.spriteram[(a - 0x02_0000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x02_0200..=0x02_1FFF => self.0.wram[a - 0x02_0200],
                0x02_2000..=0x02_2FFF => {
                    let w = self.0.bg_videoram[(a - 0x02_2000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x02_3000..=0x02_3FFF => self.0.extra_ram[a - 0x02_3000],
                0x02_4000..=0x02_4007 => {
                    let w = self.0.read_input_slot((a - 0x02_4000) >> 1);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x02_8000..=0x02_87FF => {
                    let w = self.0.fg_videoram[(a - 0x02_8000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                _ => 0xFF,
            }
        } else {
            match a {
                0x04_0000..=0x04_01FF => {
                    let w = self.0.spriteram[(a - 0x04_0000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x04_0200..=0x04_0FFF => self.0.wram[a - 0x04_0200],
                0x04_2000..=0x04_2FFF => {
                    let w = self.0.bg_videoram[(a - 0x04_2000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x04_4000..=0x04_4007 => {
                    let w = self.0.read_input_slot((a - 0x04_4000) >> 1);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x05_0000..=0x05_0FFF => {
                    let w = self.0.fg_videoram[(a - 0x05_0000) >> 1];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                }
                0x07_0001 => self.0.prot.as_ref().map_or(0xFF, Nb1412m2::data_r),
                _ => 0xFF,
            }
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0xFF_FFFE) as usize;
        if a <= 0x01_FFFE {
            return read_be_u16(&self.0.main_rom, a);
        }
        if !self.0.variant.is_amazon_map() {
            match a {
                0x02_0000..=0x02_01FE => self.0.spriteram[(a - 0x02_0000) >> 1],
                0x02_0200..=0x02_1FFE => read_be_u16(&self.0.wram, a - 0x02_0200),
                0x02_2000..=0x02_2FFE => self.0.bg_videoram[(a - 0x02_2000) >> 1],
                0x02_3000..=0x02_3FFE => read_be_u16(&self.0.extra_ram, a - 0x02_3000),
                0x02_4000..=0x02_4006 => self.0.read_input_slot((a - 0x02_4000) >> 1),
                0x02_8000..=0x02_87FE => self.0.fg_videoram[(a - 0x02_8000) >> 1],
                _ => 0xFFFF,
            }
        } else {
            match a {
                0x04_0000..=0x04_01FE => self.0.spriteram[(a - 0x04_0000) >> 1],
                0x04_0200..=0x04_0FFE => read_be_u16(&self.0.wram, a - 0x04_0200),
                0x04_2000..=0x04_2FFE => self.0.bg_videoram[(a - 0x04_2000) >> 1],
                0x04_4000..=0x04_4006 => self.0.read_input_slot((a - 0x04_4000) >> 1),
                0x05_0000..=0x05_0FFE => self.0.fg_videoram[(a - 0x05_0000) >> 1],
                0x07_0000 => {
                    0xFF00 | u16::from(self.0.prot.as_ref().map_or(0xFF, Nb1412m2::data_r))
                }
                _ => 0xFFFF,
            }
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0xFF_FFFF) as usize;
        if !self.0.variant.is_amazon_map() {
            match a {
                0x02_0000..=0x02_01FF => {
                    let s = &mut self.0.spriteram[(a - 0x02_0000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x02_0200..=0x02_1FFF => self.0.wram[a - 0x02_0200] = val,
                0x02_2000..=0x02_2FFF => {
                    let s = &mut self.0.bg_videoram[(a - 0x02_2000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x02_3000..=0x02_3FFF => self.0.extra_ram[a - 0x02_3000] = val,
                0x02_6001 => self.0.flip_screen = (val & 0x04) != 0,
                0x02_6002 => write_u16_hi(&mut self.0.xscroll, val),
                0x02_6003 => write_u16_lo(&mut self.0.xscroll, val),
                0x02_6004 => write_u16_hi(&mut self.0.yscroll, val),
                0x02_6005 => write_u16_lo(&mut self.0.yscroll, val),
                0x02_600C..=0x02_600D => self.0.soundlatch = ((val & 0x7F) << 1) | 1,
                0x02_8000..=0x02_87FF => {
                    let s = &mut self.0.fg_videoram[(a - 0x02_8000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                _ => {}
            }
        } else {
            match a {
                0x04_0000..=0x04_01FF => {
                    let s = &mut self.0.spriteram[(a - 0x04_0000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x04_0200..=0x04_0FFF => self.0.wram[a - 0x04_0200] = val,
                0x04_2000..=0x04_2FFF => {
                    let s = &mut self.0.bg_videoram[(a - 0x04_2000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x04_6001 => self.0.flip_screen = (val & 0x04) != 0,
                0x04_6002 => write_u16_hi(&mut self.0.xscroll, val),
                0x04_6003 => write_u16_lo(&mut self.0.xscroll, val),
                0x04_6004 => write_u16_hi(&mut self.0.yscroll, val),
                0x04_6005 => write_u16_lo(&mut self.0.yscroll, val),
                0x04_600C..=0x04_600D => self.0.soundlatch = ((val & 0x7F) << 1) | 1,
                0x05_0000..=0x05_0FFF => {
                    let s = &mut self.0.fg_videoram[(a - 0x05_0000) >> 1];
                    if (a & 1) == 0 {
                        write_u16_hi(s, val);
                    } else {
                        write_u16_lo(s, val);
                    }
                }
                0x07_0001 => {
                    if let Some(ref mut p) = self.0.prot {
                        p.data_w(val);
                    }
                }
                0x07_0003 => {
                    if let Some(ref mut p) = self.0.prot {
                        p.command_w(val);
                    }
                }
                _ => {}
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0xFF_FFFE) as usize;
        if !self.0.variant.is_amazon_map() {
            match a {
                0x02_0000..=0x02_01FE => self.0.spriteram[(a - 0x02_0000) >> 1] = val,
                0x02_0200..=0x02_1FFE => {
                    let off = a - 0x02_0200;
                    self.0.wram[off] = (val >> 8) as u8;
                    self.0.wram[off + 1] = val as u8;
                }
                0x02_2000..=0x02_2FFE => self.0.bg_videoram[(a - 0x02_2000) >> 1] = val,
                0x02_3000..=0x02_3FFE => {
                    let off = a - 0x02_3000;
                    self.0.extra_ram[off] = (val >> 8) as u8;
                    self.0.extra_ram[off + 1] = val as u8;
                }
                0x02_6000 => self.0.flip_screen = (val & 0x04) != 0,
                0x02_6002 => self.0.xscroll = val,
                0x02_6004 => self.0.yscroll = val,
                0x02_600C => self.0.soundlatch = (((val as u8) & 0x7F) << 1) | 1,
                0x02_8000..=0x02_87FE => self.0.fg_videoram[(a - 0x02_8000) >> 1] = val,
                _ => {}
            }
        } else {
            match a {
                0x04_0000..=0x04_01FE => self.0.spriteram[(a - 0x04_0000) >> 1] = val,
                0x04_0200..=0x04_0FFE => {
                    let off = a - 0x04_0200;
                    self.0.wram[off] = (val >> 8) as u8;
                    self.0.wram[off + 1] = val as u8;
                }
                0x04_2000..=0x04_2FFE => self.0.bg_videoram[(a - 0x04_2000) >> 1] = val,
                0x04_6000 => self.0.flip_screen = (val & 0x04) != 0,
                0x04_6002 => self.0.xscroll = val,
                0x04_6004 => self.0.yscroll = val,
                0x04_600C => self.0.soundlatch = (((val as u8) & 0x7F) << 1) | 1,
                0x05_0000..=0x05_0FFE => self.0.fg_videoram[(a - 0x05_0000) >> 1] = val,
                0x07_0000 => {
                    if let Some(ref mut p) = self.0.prot {
                        p.data_w(val as u8);
                    }
                }
                0x07_0002 => {
                    if let Some(ref mut p) = self.0.prot {
                        p.command_w(val as u8);
                    }
                }
                _ => {}
            }
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.m68k_irq1 { 1 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_irq1 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 1 {
            self.0.m68k_irq1 = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

struct AudioBus<'a>(&'a mut TerracreState);

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0x0000..=0xBFFF => self.0.audio_rom.get(a).copied().unwrap_or(0xFF),
            0xC000..=0xCFFF => self.0.audio_ram[a - 0xC000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if (0xC000..=0xCFFF).contains(&a) {
            self.0.audio_ram[a - 0xC000] = value;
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
            0x00 | 0x01 => {
                let p = (port & 1) as u8;
                if self.0.variant.uses_ym2203() {
                    self.0.ym2203.write_port(p, value);
                } else {
                    self.0.ym3526.write_port(p, value);
                }
            }
            0x02 => self.0.dac1 = value,
            0x03 => self.0.dac2 = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if at >= self.0.z80_irq_next {
            self.0.z80_irq_pending = true;
            while self.0.z80_irq_next <= at {
                self.0.z80_irq_next += Z80_IRQ_PERIOD;
            }
        }
        self.0.z80_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.z80_irq_pending { at } else { self.0.z80_irq_next }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.z80_irq_pending = false;
        0xFF
    }
}

/// Nichibutsu Terra Cresta / Amazon / Horekid arcade board driver.
pub struct TerracreBoard {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    state: TerracreState,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    cpu_speed_percent: u32,
}

impl TerracreBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Variant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let raw_audio = rom_set.require_region("audiocpu")?;
        let audio_rom = if variant == Variant::HorekidBootleg2 && raw_audio.len() >= 0x18000 {
            let mut compact = vec![0u8; 0x10000];
            compact[0x0000..0x4000].copy_from_slice(&raw_audio[0x04000..0x08000]);
            compact[0x4000..0x8000].copy_from_slice(&raw_audio[0x0C000..0x10000]);
            compact[0x8000..0xC000].copy_from_slice(&raw_audio[0x14000..0x18000]);
            compact
        } else {
            raw_audio.to_vec()
        };

        let (fg_tiles, fg_count) = decode_8x8_4bpp_lsb(rom_set.require_region("fgtiles")?);
        let (bg_tiles, bg_count) = decode_16x16_4bpp_lsb(rom_set.require_region("bgtiles")?);
        let (spr_tiles, spr_count) = decode_16x16_split_sprites(rom_set.require_region("sprites")?);
        let proms = rom_set.require_region("proms")?;
        let palbank = rom_set.require_region("palbank_prom")?;

        let mut indirect = [[0u8; 4]; 256];
        for (i, slot) in indirect.iter_mut().enumerate() {
            let r = pal4bit(proms.get(i).copied().unwrap_or(0));
            let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
            let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
            *slot = [r, g, b, 0xFF];
        }

        let mut fg_pal = [[0u8; 4]; 16];
        fg_pal.copy_from_slice(&indirect[..16]);

        let mut bg_pal = [[0u8; 4]; 256];
        for (i, slot) in bg_pal.iter_mut().enumerate() {
            let shift = if (i & 0x08) != 0 { 2 } else { 0 };
            let ctab = 0xC0 | (i & 0x0F) | ((i >> shift) & 0x30);
            *slot = indirect[ctab];
        }

        let mut spr_pal = vec![[0u8; 4]; 4096];
        for i in 0..0x1000usize {
            let shift = if (i & 0x80) != 0 { 2 } else { 4 };
            let clut = usize::from(proms.get(0x300 + (i >> 4)).copied().unwrap_or(0) & 0x0F);
            let ctab = 0x80 | ((i << shift) & 0x30) | clut;
            let i_swapped = ((i & 0x0F) << 8) | ((i & 0xFF0) >> 4);
            spr_pal[i_swapped] = indirect[ctab];
        }

        let mut coltable = [0u8; 256];
        for (i, slot) in coltable.iter_mut().enumerate() {
            *slot = palbank.get(i).copied().unwrap_or(0);
        }

        let prot = if variant.has_nb1412m2() {
            Some(Nb1412m2::new(rom_set.require_region("prot_chip")?.to_vec()))
        } else {
            None
        };

        let wram_len = if variant.is_amazon_map() { 0x0E00 } else { 0x1E00 };

        let state = TerracreState {
            variant,
            main_rom,
            audio_rom,
            fg_tiles,
            fg_count,
            bg_tiles,
            bg_count,
            spr_tiles,
            spr_count,
            coltable,
            fg_pal,
            bg_pal,
            spr_pal,
            wram: vec![0; wram_len],
            extra_ram: vec![0; 0x1000],
            spriteram: vec![0; 256],
            buffered_spr: vec![0; 256],
            bg_videoram: vec![0; 2048],
            fg_videoram: vec![0; 2048],
            xscroll: 0,
            yscroll: 0,
            flip_screen: false,
            m68k_irq1: false,
            prot,
            audio_ram: vec![0; 0x1000],
            soundlatch: 0,
            z80_irq_pending: false,
            z80_irq_next: Z80_IRQ_PERIOD,
            ym3526: Opl::ym3526(),
            ym2203: Ym2203::new(),
            dac1: 0,
            dac2: 0,
            dac1_dc: DcBlocker::new(),
            dac2_dc: DcBlocker::new(),
            ym_clk_rem: 0,
            audio_buf: Vec::with_capacity(1024),
            render_audio_now: true,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for TerracreBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let snd = if self.state.variant.uses_ym2203() {
            "YM2203 @ 4 MHz + 2x DAC"
        } else {
            "YM3526 @ 4 MHz + 2x DAC"
        };
        let prot = if self.state.variant.has_nb1412m2() { " + NB1412M2" } else { "" };
        format!("MC68000 @ 8 MHz + Z80 @ 4 MHz + {snd}{prot} (Nichibutsu Terra Cresta)")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.audio_buf.clear();

        let m68k_start = self.main_cpu.cycles();
        let z80_start = self.audio_cpu.cycles();
        let m68k_frame =
            ((u128::from(M68K_CLOCK_HZ) * u128::from(self.cpu_speed_percent)) / (60 * 100)) as u64;
        let z80_frame = Z80_CLOCK_HZ / 60;

        let mut prev_z80 = z80_start;
        for line in 0..TOTAL_LINES {
            if line == VIS_Y0 + SCREEN_H {
                // VBlank rising edge: latch buffered spriteram and assert M68K IRQ 1.
                self.state.buffered_spr.copy_from_slice(&self.state.spriteram);
                self.state.m68k_irq1 = true;
                self.main_cpu.invalidate_irq_cache();
            }

            let m68k_target = m68k_start + (m68k_frame * (line as u64 + 1)) / TOTAL_LINES as u64;
            let z80_target = z80_start + (z80_frame * (line as u64 + 1)) / TOTAL_LINES as u64;

            {
                let mut mbus = MainBus(&mut self.state);
                self.main_cpu.run(&mut mbus, m68k_target);
            }
            {
                let mut abus = AudioBus(&mut self.state);
                self.audio_cpu.run(&mut abus, z80_target);
            }
            let z80_now = self.audio_cpu.cycles();
            let z80_delta = z80_now.saturating_sub(prev_z80);
            prev_z80 = z80_now;
            self.state.step_sound_clocks(z80_delta);
            if let Some(ref mut p) = self.state.prot {
                p.tick_clocks(z80_delta as u32);
            }
        }

        if render_video {
            self.state.render(&mut self.fb);
        }

        self.mixer.begin_frame(SAMPLES_PER_FRAME);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.state.audio_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.mixer.reset();
        self.frame_count = 0;
        {
            let mut mbus = MainBus(&mut self.state);
            self.main_cpu.reset(&mut mbus);
        }
        self.audio_cpu.reset();
        self.state.z80_irq_next = self.audio_cpu.cycles() + Z80_IRQ_PERIOD;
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
        io.section(*b"TCRE", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.state.wram.state(io);
            self.state.extra_ram.state(io);
            for w in &mut self.state.spriteram {
                w.state(io);
            }
            for w in &mut self.state.buffered_spr {
                w.state(io);
            }
            for w in &mut self.state.bg_videoram {
                w.state(io);
            }
            for w in &mut self.state.fg_videoram {
                w.state(io);
            }
            self.state.xscroll.state(io);
            self.state.yscroll.state(io);
            self.state.flip_screen.state(io);
            self.state.m68k_irq1.state(io);
            if let Some(ref mut p) = self.state.prot {
                p.state(io);
            }
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.z80_irq_pending.state(io);
            self.state.z80_irq_next.state(io);
            self.state.ym3526.state(io);
            self.state.ym2203.state(io);
            self.state.dac1.state(io);
            self.state.dac2.state(io);
            self.state.dac1_dc.state(io);
            self.state.dac2_dc.state(io);
            self.state.ym_clk_rem.state(io);
            self.mixer.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }
}
