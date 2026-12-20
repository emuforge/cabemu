//! Nichibutsu Cosmo Police Galivan / UFO Robo Dangar / Ninja Emaki
//! (`galivan`, `dangar`, `ninjemak`, 1985-1986) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Zilog Z80 @ 6 MHz (`12 MHz / 2`), VBlank IRQ (level-asserted,
//!   cleared by I/O `0x47` on `galivan`/`dangar` or `0x87` on `ninjemak`).
//! - Audio CPU: Zilog Z80 @ 4 MHz (`8 MHz / 2`), periodic IRQ at `4 MHz / 512`
//!   (`7812.5 Hz`, hold-line).
//! - Sound chips: Yamaha YM3526 (OPL) @ 4 MHz + dual 8-bit R2R DACs.
//! - Custom chips: NB1412M2 protection chip (`dangarj`) and NB1414M4 text
//!   blitter/MCU (`ninjemak`, `youma`, `youma2`).
//! - Video: `256 x 224` visible (`Orientation::Rotate270`, `59.41 Hz`), ROM-based
//!   16x16 scrolling background tilemap, 32x32 8x8 foreground character layer,
//!   and buffered 16x16 sprites with PROM color lookup tables.
//!
//! Derived from audited MAME `mame0289` (`src/mame/nichibutsu/galivan.cpp`,
//! BSD-3-Clause, Luca Elia, Olivier Galibert; `nb1414m4.cpp` and `nb1412m2.cpp`,
//! LGPL-2.1+, Angelo Salese).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, decode_8x8_4bpp_lsb, decode_16x16_4bpp_lsb, decode_16x16_split_sprites, pal4bit,
};
use super::nb1412m2::Nb1412m2;
use super::nb1414m4::Nb1414m4;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// One step of each 8-bit DAC, at MAME's routes.
const DAC_STEPS: [i32; 2] = [route(0.2095, 1.0), route(0.2983, 1.0)];

/// Board driver identifier for Nichibutsu Galivan / Dangar / Ninja Emaki hardware.
pub const DRIVER_ID: &str = "galivan";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y0: usize = 16;
const TOTAL_LINES: usize = 263;
const PIXELS_PER_LINE: u64 = 384;
const PIXEL_CLOCK_HZ: u64 = 6_000_000;
const FRAME_PIXELS: u64 = PIXELS_PER_LINE * (TOTAL_LINES as u64);

const MAIN_Z80_HZ: u64 = 6_000_000;
const AUDIO_Z80_HZ: u64 = 4_000_000;
const Z80_IRQ_PERIOD: u64 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Galivan,
    Dangar,
    DangarJ,
    Ninjemak,
    Ninjemat,
    Youmab,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "dangar" | "dangara" | "dangarb" | "dangarbt" => Self::Dangar,
            "dangarj" => Self::DangarJ,
            "ninjemak" | "youma" | "youma2" => Self::Ninjemak,
            "ninjemat" => Self::Ninjemat,
            "youmab" | "youmab2" => Self::Youmab,
            _ => Self::Galivan,
        }
    }

    const fn is_ninjemak_hw(self) -> bool {
        matches!(self, Self::Ninjemak | Self::Youmab)
    }

    const fn is_dangar_input(self) -> bool {
        matches!(self, Self::Dangar | Self::DangarJ)
    }
}

/// Constructs a Galivan / Dangar / Ninja Emaki board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GalivanBoard::new(rom_set, config)?))
}

struct GalivanState {
    variant: Variant,
    main_rom: Vec<u8>,
    extra_bank_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bgrom: Vec<u8>,
    chars: Vec<u8>,
    char_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    sprites: Vec<u8>,
    spr_count: usize,
    sprpalbank: [u8; 256],
    tx_pal: [[u8; 4]; 256],
    bg_pal: [[u8; 4]; 256],
    spr_pal: Vec<[u8; 4]>, // 4096 entries

    // Main Z80 memory & video registers.
    videoram: Vec<u8>,     // 2 KiB (0xD800..=0xDFFF write-only)
    main_ram: Vec<u8>,     // 8 KiB (0xE000..=0xFFFF; first 256 or 512B is spriteram)
    buffered_spr: Vec<u8>, // 256 or 512 bytes
    rom_bank: u8,
    extra_rom_bank: u8,
    flip_screen: bool,
    main_irq: bool,

    // Galivan/Dangar scroll & layers.
    scrollx_b: [u8; 2],
    scrolly_b: [u8; 2],
    layers: u8,

    // Ninjemak/Youmab scroll & control.
    nm_scrollx: u16,
    nm_scrolly: u16,
    dispdisable: bool,
    shift_scroll: u8,
    shift_val: u32,
    prng: u32,

    // Custom chips.
    nb1414m4: Option<Nb1414m4>,
    prot: Option<Nb1412m2>,
    frame_number: u64,

    // Audio subsystem.
    audio_ram: Vec<u8>, // 2 KiB (0xC000..=0xC7FF)
    soundlatch: u8,
    audio_irq_pending: bool,
    audio_irq_next: u64,
    ym3526: Opl,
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

impl GalivanState {
    fn reset(&mut self) {
        self.videoram.fill(0);
        self.main_ram.fill(0);
        self.buffered_spr.fill(0);
        self.rom_bank = 0;
        self.extra_rom_bank = 0;
        self.flip_screen = false;
        self.main_irq = false;
        self.scrollx_b = [0; 2];
        self.scrolly_b = [0; 2];
        self.layers = 0;
        self.nm_scrollx = 0;
        self.nm_scrolly = 0;
        self.dispdisable = false;
        self.shift_scroll = 0;
        self.shift_val = 0;
        self.prng = 0x1234_5678;
        if let Some(ref mut m) = self.nb1414m4 {
            m.reset();
        }
        if let Some(ref mut p) = self.prot {
            p.reset();
        }
        self.frame_number = 0;
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.audio_irq_pending = false;
        self.audio_irq_next = Z80_IRQ_PERIOD;
        self.ym3526.reset();
        self.dac1 = 0;
        self.dac2 = 0;
        self.dac1_dc.reset();
        self.dac2_dc.reset();
        self.ym_clk_rem = 0;
        self.audio_buf.clear();
    }

    #[inline]
    fn port_player(&self, idx: usize) -> u8 {
        let p = self.input.pads[idx];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if p.has(ArcadePad::BTN3) {
            if self.variant.is_ninjemak_hw() {
                v &= !0x40;
            } else if !self.variant.is_dangar_input() {
                v &= !0x80;
            }
        }
        v
    }

    #[inline]
    fn port_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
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
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x10;
        }
        if !self.variant.is_ninjemak_hw() && (self.input.service_active || p1.has(ArcadePad::TEST))
        {
            v &= !0x20;
        }
        v
    }

    #[inline]
    fn port_ninjemak_service(&self) -> u8 {
        let p1 = self.input.pads[0];
        let mut v = 0xFFu8;
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x02;
        }
        v
    }

    #[inline]
    fn port_dsw1(&self) -> u8 {
        let def = if self.variant.is_ninjemak_hw() { 0xFF } else { 0xDF };
        let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { def };
        if self.variant.is_ninjemak_hw() && self.cfg.free_play {
            v &= !0x30;
        }
        v
    }

    #[inline]
    fn port_dsw2(&self) -> u8 {
        let def = match self.variant {
            Variant::Galivan | Variant::Ninjemat => 0xFF,
            Variant::Dangar | Variant::DangarJ => 0x7F,
            Variant::Ninjemak | Variant::Youmab => 0x7C,
        };
        let mut v = if self.input.dip_b != 0 { self.input.dip_b } else { def };
        if !self.variant.is_ninjemak_hw() && self.cfg.free_play {
            v &= !0x03;
        }
        let diff_bit = if self.variant.is_ninjemak_hw() { 0x04 } else { 0x10 };
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => v |= diff_bit,
            Difficulty::Hard | Difficulty::Hardest => v &= !diff_bit,
        }
        v
    }

    fn step_sound_clocks(&mut self, clocks: u64) {
        self.ym_clk_rem += clocks;
        let step_clks = u64::from(self.ym3526.clocks_per_sample());
        let samples = (self.ym_clk_rem / step_clks) as u32;
        self.ym_clk_rem %= step_clks;
        if samples == 0 {
            return;
        }
        if !self.render_audio_now {
            self.ym3526.step_timers_only(samples);
            return;
        }
        for _ in 0..samples {
            let ym_s = (i32::from(self.ym3526.step_sample()) * route(0.4922, OPL)) >> 8;
            let d1 = i32::from(self.dac1_dc.process(i32::from(self.dac1) * DAC_STEPS[0]));
            let d2 = i32::from(self.dac2_dc.process(i32::from(self.dac2) * DAC_STEPS[1]));
            self.audio_buf.push((ym_s + d1 + d2).clamp(-32768, 32767) as i16);
        }
    }

    fn draw_sprites(&self, rgba: &mut [u8]) {
        if self.spr_count == 0 {
            return;
        }
        let flip = self.flip_screen;
        for offs in (0..self.buffered_spr.len()).step_by(4) {
            let attr = self.buffered_spr[offs + 2];
            let base_color = usize::from((attr & 0x3C) >> 2);
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;

            let mut sx =
                (i32::from(self.buffered_spr[offs + 3]) - 0x80) + 256 * i32::from(attr & 0x01);
            let mut sy = 240 - i32::from(self.buffered_spr[offs]);
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let code = usize::from(self.buffered_spr[offs + 1]) + (usize::from(attr & 0x06) << 7);
            let bank = usize::from(self.sprpalbank[(code >> 2) & 0xFF] & 0x0F);
            let color = (base_color + 16 * bank) & 0xFF;
            let src = &self.sprites[(code % self.spr_count) * 256..][..256];
            let pal_base = color * 16;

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
                    if pen == 15 {
                        continue;
                    }
                    let off = (dst_row + px as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.spr_pal[pal_base + usize::from(pen)]);
                }
            }
        }
    }

    fn draw_tx(&self, rgba: &mut [u8]) {
        if self.char_count == 0 {
            return;
        }
        let flip = self.flip_screen;
        let is_nm = self.variant.is_ninjemak_hw();

        for col in 0..32usize {
            for row in 0..32usize {
                let mut tile_index = col * 32 + row;
                if is_nm && tile_index < 0x12 {
                    tile_index = 0x12;
                }
                let attr = self.videoram[tile_index + 0x400];
                let (code, color) = if is_nm {
                    (
                        usize::from(self.videoram[tile_index]) | (usize::from(attr & 0x03) << 8),
                        usize::from((attr & 0x1C) >> 2),
                    )
                } else {
                    (
                        usize::from(self.videoram[tile_index]) | (usize::from(attr & 0x01) << 8),
                        usize::from((attr & 0x78) >> 3),
                    )
                };
                let src = &self.chars[(code % self.char_count) * 64..][..64];
                let base_x = if flip { (31 - col) as i32 * 8 } else { col as i32 * 8 };
                let base_y = if flip {
                    (31 - row) as i32 * 8 - VIS_Y0 as i32
                } else {
                    row as i32 * 8 - VIS_Y0 as i32
                };
                let pal_base = (color & 0x0F) * 16;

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
                        if pen == 15 {
                            continue;
                        }
                        let off = (dst_row + px as usize) * 4;
                        rgba[off..off + 4]
                            .copy_from_slice(&self.tx_pal[(pal_base + usize::from(pen)) & 0xFF]);
                    }
                }
            }
        }
    }

    fn render(&self, fb: &mut Framebuffer) {
        let rgba = fb.rgba_mut();
        let flip = self.flip_screen;
        let is_nm = self.variant.is_ninjemak_hw();

        let bg_disabled = if is_nm { self.dispdisable } else { (self.layers & 0x40) != 0 };

        if bg_disabled || self.bg_count == 0 {
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 0xFF];
            }
        } else if is_nm {
            // Ninjemak BG: 512 x 32 tiles (8192 x 512 px), TILEMAP_SCAN_COLS (col * 32 + row).
            let sx_scroll = i32::from(self.nm_scrollx);
            let sy_scroll = i32::from(self.nm_scrolly);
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
                        (255 - px as i32 + sx_scroll).rem_euclid(8192) as usize
                    } else {
                        (px as i32 + sx_scroll).rem_euclid(8192) as usize
                    };
                    let tile_col = map_x >> 4;
                    let fine_x = map_x & 15;
                    let ti = (tile_col * 32 + tile_row) & 0x3FFF;
                    let attr = self.bgrom[ti + 0x4000];
                    let code = (usize::from(self.bgrom[ti]) | (usize::from(attr & 0x03) << 8))
                        % self.bg_count;
                    let color = usize::from(((attr & 0x60) >> 3) | ((attr & 0x0C) >> 2));
                    let pen = usize::from(self.bg_tiles[code * 256 + fine_y * 16 + fine_x]);
                    let off = (row_off + px) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.bg_pal[(color << 4) | pen]);
                }
            }
        } else {
            // Galivan/Dangar BG: 128 x 128 tiles (2048 x 2048 px), TILEMAP_SCAN_ROWS (row * 128 + col).
            let sx_scroll =
                i32::from(self.scrollx_b[0]) + 256 * i32::from(self.scrollx_b[1] & 0x07);
            let sy_scroll =
                i32::from(self.scrolly_b[0]) + 256 * i32::from(self.scrolly_b[1] & 0x07);
            for py in 0..SCREEN_H {
                let screen_y = py + VIS_Y0;
                let map_y = if flip {
                    (255 - screen_y as i32 + sy_scroll).rem_euclid(2048) as usize
                } else {
                    (screen_y as i32 + sy_scroll).rem_euclid(2048) as usize
                };
                let tile_row = map_y >> 4;
                let fine_y = map_y & 15;
                let row_off = py * SCREEN_W;
                for px in 0..SCREEN_W {
                    let map_x = if flip {
                        (255 - px as i32 + sx_scroll).rem_euclid(2048) as usize
                    } else {
                        (px as i32 + sx_scroll).rem_euclid(2048) as usize
                    };
                    let tile_col = map_x >> 4;
                    let fine_x = map_x & 15;
                    let ti = (tile_row * 128 + tile_col) & 0x3FFF;
                    let attr = self.bgrom[ti + 0x4000];
                    let code = (usize::from(self.bgrom[ti]) | (usize::from(attr & 0x03) << 8))
                        % self.bg_count;
                    let color = usize::from((attr & 0x78) >> 3);
                    let pen = usize::from(self.bg_tiles[code * 256 + fine_y * 16 + fine_x]);
                    let off = (row_off + px) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.bg_pal[(color << 4) | pen]);
                }
            }
        }

        if is_nm {
            self.draw_sprites(rgba);
            self.draw_tx(rgba);
        } else if (self.layers & 0x20) != 0 {
            if (self.layers & 0x80) == 0 {
                self.draw_tx(rgba);
            }
            self.draw_sprites(rgba);
        } else {
            self.draw_sprites(rgba);
            if (self.layers & 0x80) == 0 {
                self.draw_tx(rgba);
            }
        }
    }
}

struct MainBus<'a>(&'a mut GalivanState);

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0x0000..=0x7FFF => self.0.main_rom.get(a).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                if self.0.variant == Variant::Youmab && !self.0.extra_bank_rom.is_empty() {
                    let off = usize::from(self.0.extra_rom_bank & 1) * 0x4000 + (a - 0x8000);
                    self.0.extra_bank_rom.get(off).copied().unwrap_or(0xFF)
                } else {
                    self.0.main_rom.get(a).copied().unwrap_or(0xFF)
                }
            }
            0xC000..=0xDFFF => {
                let bank_mask = if self.0.variant.is_ninjemak_hw() { 3 } else { 1 };
                let off =
                    0x10000 + usize::from(self.0.rom_bank & bank_mask) * 0x2000 + (a - 0xC000);
                self.0.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xE000..=0xFFFF => self.0.main_ram[a - 0xE000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match a {
            0xD800..=0xDFFF => {
                if self.0.variant == Variant::Youmab && a <= 0xD81F {
                    return;
                }
                self.0.videoram[a - 0xD800] = value;
            }
            0xE000..=0xFFFF => self.0.main_ram[a - 0xE000] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = port & 0xFF;
        if self.0.variant.is_ninjemak_hw() {
            match p {
                0x80 => self.0.port_player(0),
                0x81 => self.0.port_player(1),
                0x82 => self.0.port_system(),
                0x83 => self.0.port_ninjemak_service(),
                0x84 => self.0.port_dsw1(),
                0x85 => self.0.port_dsw2(),
                0x8A if self.0.variant == Variant::Youmab => {
                    self.0.prng = self.0.prng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (self.0.prng >> 16) as u8
                }
                _ => 0xFF,
            }
        } else {
            match p {
                0x00 => self.0.port_player(0),
                0x01 => self.0.port_player(1),
                0x02 => self.0.port_system(),
                0x03 => self.0.port_dsw1(),
                0x04 => self.0.port_dsw2(),
                0x80 if self.0.variant == Variant::DangarJ => {
                    self.0.prot.as_ref().map_or(0xFF, Nb1412m2::data_r)
                }
                0xC0 => 0x58,
                _ => 0xFF,
            }
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = port & 0xFF;
        if self.0.variant.is_ninjemak_hw() {
            match p {
                0x80 => {
                    self.0.flip_screen = (value & 0x04) != 0;
                    self.0.dispdisable = (value & 0x10) != 0;
                    self.0.rom_bank = (value & 0xC0) >> 6;
                }
                0x82 if self.0.variant == Variant::Youmab => {
                    if value == 0xFF {
                        self.0.extra_rom_bank = 1;
                    } else if value == 0x00 {
                        self.0.extra_rom_bank = 0;
                    }
                }
                0x84 if self.0.variant == Variant::Youmab => {
                    let shift = u32::from(self.0.shift_scroll & 31);
                    self.0.shift_val &= !(1u32 << shift);
                    self.0.shift_val |= u32::from((value & 0x80) >> 7) << shift;
                    self.0.shift_scroll = self.0.shift_scroll.wrapping_add(1);
                }
                0x85 => self.0.soundlatch = ((value & 0x7F) << 1) | 1,
                0x86 => {
                    if self.0.variant == Variant::Youmab {
                        self.0.nm_scrolly = (self.0.shift_val & 0x03FF) as u16;
                        self.0.nm_scrollx = ((self.0.shift_val & 0x007F_FC00) >> 10) as u16;
                        self.0.shift_val = 0;
                        self.0.shift_scroll = 0;
                    } else if let Some(ref mut mcu) = self.0.nb1414m4 {
                        let cmd =
                            (u16::from(self.0.videoram[0]) << 8) | u16::from(self.0.videoram[1]);
                        mcu.exec(
                            cmd,
                            &mut self.0.videoram,
                            &mut self.0.nm_scrollx,
                            &mut self.0.nm_scrolly,
                            self.0.frame_number,
                        );
                    }
                }
                0x87 => {
                    if let Some(ref mut mcu) = self.0.nb1414m4 {
                        mcu.vblank_trigger();
                    }
                    self.0.main_irq = false;
                }
                _ => {}
            }
        } else {
            match p {
                0x40 => {
                    self.0.flip_screen = (value & 0x04) != 0;
                    self.0.rom_bank = (value & 0x80) >> 7;
                }
                0x41 => self.0.scrollx_b[0] = value,
                0x42 => {
                    self.0.layers = value & 0xE0;
                    self.0.scrollx_b[1] = value;
                }
                0x43 => self.0.scrolly_b[0] = value,
                0x44 => self.0.scrolly_b[1] = value,
                0x45 => self.0.soundlatch = ((value & 0x7F) << 1) | 1,
                0x47 => self.0.main_irq = false,
                0x80 if self.0.variant == Variant::DangarJ => {
                    if let Some(ref mut prot) = self.0.prot {
                        prot.data_w(value);
                    }
                }
                0x81 if self.0.variant == Variant::DangarJ => {
                    if let Some(ref mut prot) = self.0.prot {
                        prot.command_w(value);
                    }
                }
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.main_irq { at } else { u64::MAX }
    }
}

struct AudioBus<'a>(&'a mut GalivanState);

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match a {
            0x0000..=0xBFFF => self.0.audio_rom.get(a).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.0.audio_ram[a - 0xC000],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if (0xC000..=0xC7FF).contains(&a) {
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
            0x00 | 0x01 => self.0.ym3526.write_port((port & 1) as u8, value),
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

/// Nichibutsu Galivan / Dangar / Ninja Emaki arcade board driver.
pub struct GalivanBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    state: GalivanState,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl GalivanBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Variant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let extra_bank_rom =
            rom_set.region("extra_banked_rom").map_or_else(Vec::new, <[u8]>::to_vec);
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let bgrom = rom_set.require_region("bgtiles")?.to_vec();
        let (chars, char_count) = decode_8x8_4bpp_lsb(rom_set.require_region("chars")?);
        let (bg_tiles, bg_count) = decode_16x16_4bpp_lsb(rom_set.require_region("tiles")?);
        let (sprites, spr_count) = decode_16x16_split_sprites(rom_set.require_region("sprites")?);
        let proms = rom_set.require_region("proms")?;
        let sprpal_raw = rom_set.require_region("sprpalbank_prom")?;

        let mut indirect = [[0u8; 4]; 256];
        for (i, slot) in indirect.iter_mut().enumerate() {
            let r = pal4bit(proms.get(i).copied().unwrap_or(0));
            let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
            let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
            *slot = [r, g, b, 0xFF];
        }

        let mut tx_pal = [[0u8; 4]; 256];
        if variant.is_ninjemak_hw() {
            for (i, slot) in tx_pal.iter_mut().enumerate() {
                *slot = indirect[i & 0x7F];
            }
        } else {
            for (i, slot) in tx_pal.iter_mut().enumerate() {
                let shift = if (i & 0x08) != 0 { 2 } else { 0 };
                let ctab = (i & 0x0F) | ((i >> shift) & 0x30);
                *slot = indirect[ctab];
            }
        }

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

        let mut sprpalbank = [0u8; 256];
        for (i, slot) in sprpalbank.iter_mut().enumerate() {
            *slot = sprpal_raw.get(i).copied().unwrap_or(0);
        }

        let nb1414m4 = if variant == Variant::Ninjemak {
            Some(Nb1414m4::new(rom_set.require_region("nb1414m4")?.to_vec()))
        } else {
            None
        };
        let prot = if variant == Variant::DangarJ {
            Some(Nb1412m2::new(rom_set.require_region("prot_chip")?.to_vec()))
        } else {
            None
        };

        let spr_len = if variant.is_ninjemak_hw() { 0x200 } else { 0x100 };

        let state = GalivanState {
            variant,
            main_rom,
            extra_bank_rom,
            audio_rom,
            bgrom,
            chars,
            char_count,
            bg_tiles,
            bg_count,
            sprites,
            spr_count,
            sprpalbank,
            tx_pal,
            bg_pal,
            spr_pal,
            videoram: vec![0; 0x0800],
            main_ram: vec![0; 0x2000],
            buffered_spr: vec![0; spr_len],
            rom_bank: 0,
            extra_rom_bank: 0,
            flip_screen: false,
            main_irq: false,
            scrollx_b: [0; 2],
            scrolly_b: [0; 2],
            layers: 0,
            nm_scrollx: 0,
            nm_scrolly: 0,
            dispdisable: false,
            shift_scroll: 0,
            shift_val: 0,
            prng: 0x1234_5678,
            nb1414m4,
            prot,
            frame_number: 0,
            audio_ram: vec![0; 0x0800],
            soundlatch: 0,
            audio_irq_pending: false,
            audio_irq_next: Z80_IRQ_PERIOD,
            ym3526: Opl::ym3526(),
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
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for GalivanBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let extra = match self.state.variant {
            Variant::Ninjemak => " + NB1414M4",
            Variant::DangarJ => " + NB1412M2",
            _ => "",
        };
        format!("Z80 @ 6 MHz + Z80 @ 4 MHz + YM3526 @ 4 MHz + 2x DAC{extra} (Nichibutsu Galivan)")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.audio_buf.clear();

        let main_start = self.main_cpu.cycles();
        let audio_start = self.audio_cpu.cycles();

        let main_frame = ((u128::from(FRAME_PIXELS)
            * u128::from(MAIN_Z80_HZ)
            * u128::from(self.cpu_speed_percent))
            / (u128::from(PIXEL_CLOCK_HZ) * 100)) as u64;
        let audio_frame = ((u128::from(FRAME_PIXELS) * u128::from(AUDIO_Z80_HZ))
            / u128::from(PIXEL_CLOCK_HZ)) as u64;

        let spr_len = self.state.buffered_spr.len();
        let mut prev_audio = audio_start;

        for line in 0..TOTAL_LINES {
            if line == VIS_Y0 + SCREEN_H {
                self.state.buffered_spr.copy_from_slice(&self.state.main_ram[..spr_len]);
                self.state.main_irq = true;
            }

            let main_target = main_start + (main_frame * (line as u64 + 1)) / TOTAL_LINES as u64;
            let audio_target = audio_start + (audio_frame * (line as u64 + 1)) / TOTAL_LINES as u64;

            {
                let mut mbus = MainBus(&mut self.state);
                self.main_cpu.run(&mut mbus, main_target);
            }
            {
                let mut abus = AudioBus(&mut self.state);
                self.audio_cpu.run(&mut abus, audio_target);
            }
            let audio_now = self.audio_cpu.cycles();
            let audio_delta = audio_now.saturating_sub(prev_audio);
            prev_audio = audio_now;
            self.state.step_sound_clocks(audio_delta);
            if let Some(ref mut p) = self.state.prot {
                p.tick_clocks(audio_delta as u32);
            }
        }

        if render_video {
            self.state.render(&mut self.fb);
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
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.state.audio_irq_next = self.audio_cpu.cycles() + Z80_IRQ_PERIOD;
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
        io.section(*b"GALV", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.state.videoram.state(io);
            self.state.main_ram.state(io);
            self.state.buffered_spr.state(io);
            self.state.rom_bank.state(io);
            self.state.extra_rom_bank.state(io);
            self.state.flip_screen.state(io);
            self.state.main_irq.state(io);
            self.state.scrollx_b.state(io);
            self.state.scrolly_b.state(io);
            self.state.layers.state(io);
            self.state.nm_scrollx.state(io);
            self.state.nm_scrolly.state(io);
            self.state.dispdisable.state(io);
            self.state.shift_scroll.state(io);
            self.state.shift_val.state(io);
            self.state.prng.state(io);
            if let Some(ref mut m) = self.state.nb1414m4 {
                m.state(io);
            }
            if let Some(ref mut p) = self.state.prot {
                p.state(io);
            }
            self.state.frame_number.state(io);
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.audio_irq_pending.state(io);
            self.state.audio_irq_next.state(io);
            self.state.ym3526.state(io);
            self.state.dac1.state(io);
            self.state.dac2.state(io);
            self.state.dac1_dc.state(io);
            self.state.dac2_dc.state(io);
            self.state.ym_clk_rem.state(io);
            self.mixer.state(io);
            self.audio_sample_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}
