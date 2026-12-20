//! Capcom Last Duel, Mad Gear, and LED Storm (`lastduel.cpp`, 1988-1989) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Motorola MC68000 @ 10.0 MHz
//! - Audio CPU: Zilog Z80 @ 3.579545 MHz
//! - Sound chips: 2x Yamaha YM2203 @ 3.579545 MHz (`lastduel`), plus OKI MSM6295 @ 1.0 MHz
//!   (`madgear`, `ledstorm`, `leds2011`)
//! - Video: 384x240 Rotate270 @ 57.445 Hz (`8 MHz` pixel clock, 512x272 raster, visible
//!   `x = 64..448`, `y = 8..248`), dual 16x16 scrolling tilemaps, 8x8 text overlay,
//!   16x16 buffered sprites, and 1024-entry `RRRRGGGGBBBBIIII` brightness palette.
//!
//! Derived from audited MAME `mame0289` (`src/mame/capcom/lastduel.cpp`, BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2203_FM, YM2203_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::gfx::{
    decode_gfx_layout, decode_lastduel_rgb4i, write_be_word_masked, write_u16_masked,
};
use super::manifests::find_rom_layout;
use super::rom_unpack::{require_unpacked, unpack_named};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "lastduel";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 240;
const VIS_X0: i32 = 64;
const VIS_Y0: i32 = 8;

const PIXEL_CLOCK_HZ: u64 = 8_000_000;
const PIXELS_PER_LINE: u64 = 512;
const SCANLINES_PER_FRAME: u32 = 272;
const VBLANK_LINE: u32 = 248;
const FRAME_PIXELS: u64 = PIXELS_PER_LINE * (SCANLINES_PER_FRAME as u64);

const M68K_CLOCK_HZ: u64 = 10_000_000;
const Z80_CLOCK_HZ: u64 = 3_579_545;
const OKI_CLOCK_HZ: u64 = 1_000_000;

/// Registry constructor for [`LastDuelBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LastDuelBoard::new(rom_set, config)?))
}

struct LastDuelState {
    is_madgear: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_rom: Vec<u8>,

    spr_tiles: Vec<u8>,
    spr_count: usize,
    tx_tiles: Vec<u8>,
    tx_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    fg_tiles: Vec<u8>,
    fg_count: usize,

    // Main 68000 RAMs.
    wram: Vec<u8>,          // 32 KiB (lastduel) or 64 KiB (madgear)
    obj_bank: Vec<u16>,     // 0xFC0000..=0xFC0FFF (2048 words; 0x400..0x800 is spriteram)
    buffered_spr: Vec<u16>, // 1024 words (0x800 bytes)
    tx_ram: Vec<u16>,       // 4096 words (0x2000 bytes -> 64x32 = 2048 tiles)
    vram0: Vec<u16>,        // FG: 8192 words (0x4000 bytes)
    vram1: Vec<u16>,        // BG: 8192 words (lastduel) / 16384 words (madgear)
    pal_raw: Vec<u16>,      // 1024 words
    palette: Vec<[u8; 4]>,

    // Video registers.
    vctrl: [u16; 8],
    tilemap_priority: u16,
    flip_screen: bool,

    // Audio subsystem.
    z80_ram: Vec<u8>,
    audio_bank: u8,
    soundlatch: u8,
    ym1: Ym2203,
    ym2: Ym2203,
    oki: Oki6295,
    ym_sample_rem: u64,
    oki_pixel_rem: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    render_audio_now: bool,

    // 68000 interrupt latches.
    // lastduel: vblank start = IRQ2, vblank end = IRQ4.
    // madgear:  vblank start = IRQ5, vblank end = IRQ6.
    irq_vblank: bool,
    irq_ctrl: bool,

    // Inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl LastDuelState {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.obj_bank.fill(0);
        self.buffered_spr.fill(0);
        self.tx_ram.fill(0);
        self.vram0.fill(0);
        self.vram1.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.vctrl = [0; 8];
        self.tilemap_priority = 0;
        self.flip_screen = false;
        self.z80_ram.fill(0);
        self.audio_bank = 0;
        self.soundlatch = 0;
        self.ym1.reset();
        self.ym2.reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        self.ym_sample_rem = 0;
        self.oki_pixel_rem = 0;
        self.ym1_buf.clear();
        self.ym2_buf.clear();
        self.oki_buf.clear();
        self.irq_vblank = false;
        self.irq_ctrl = false;
    }

    fn step_ym_clocks(&mut self, ym_clocks: u64) {
        let div = u64::from(self.ym1.clocks_per_sample());
        let total = self.ym_sample_rem + ym_clocks;
        let samples = total / div;
        self.ym_sample_rem = total % div;
        if samples == 0 {
            return;
        }
        if self.render_audio_now {
            for _ in 0..samples {
                self.ym1_buf.push(super::gfx::level(
                    self.ym1.step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                ));
                self.ym2_buf.push(super::gfx::level(
                    self.ym2.step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                ));
            }
        } else {
            self.ym1.step_timers_only(samples as u32);
            self.ym2.step_timers_only(samples as u32);
        }
    }

    fn step_oki_pixels(&mut self, px: u64) {
        if !self.is_madgear {
            return;
        }
        // Pixel clock = 8 MHz, OKI clock = 1 MHz => 8 pixels per OKI clock.
        let step_px = (PIXEL_CLOCK_HZ / OKI_CLOCK_HZ) * u64::from(self.oki.clocks_per_sample());
        self.oki_pixel_rem += px;
        while self.oki_pixel_rem >= step_px {
            self.oki_pixel_rem -= step_px;
            let s = self.oki.step_sample(&self.oki_rom);
            if self.render_audio_now {
                self.oki_buf.push(s);
            }
        }
    }

    fn read_ld_p1_p2(&self) -> u16 {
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
        v
    }

    fn read_ld_system(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::START) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x02;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x80;
        }
        // An 8-bit port: the upper byte reads 0 (MAME `lastduel.cpp` SYSTEM).
        u16::from(v)
    }

    fn read_ld_dsw1(&self) -> u16 {
        let mut v = 0xFFFFu16;
        if self.cfg.dip_a != 0 {
            v ^= u16::from(self.cfg.dip_a);
        }
        if self.cfg.dip_b != 0 {
            v ^= u16::from(self.cfg.dip_b) << 8;
        }
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => v = (v & !0x0300) | 0x0200,
            Difficulty::Normal => v |= 0x0300,
            Difficulty::Hard => v = (v & !0x0300) | 0x0100,
            Difficulty::Hardest => v &= !0x0300,
        }
        v
    }

    fn read_ld_dsw2(&self) -> u16 {
        // An 8-bit port: the upper byte reads 0 (MAME `lastduel.cpp` DSW2).
        0x00FF
    }

    fn read_mg_p1_p2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p2.has(ArcadePad::BTN3) {
            v &= !0x0002;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x0004;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x0008;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0010;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0020;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0040;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0080;
        }
        if p1.has(ArcadePad::BTN3) {
            v &= !0x0200;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0400;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0800;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x1000;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x2000;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x4000;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x8000;
        }
        v
    }

    fn read_mg_system(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p2.has(ArcadePad::START) {
            v &= !0x0200;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0800;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x1000;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x8000;
        }
        v
    }

    fn read_mg_dsw1(&self) -> u16 {
        let mut v = 0xFFFFu16;
        if self.cfg.dip_a != 0 {
            v ^= u16::from(self.cfg.dip_a);
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x8000;
        }
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => v = (v & !0x000C) | 0x0008,
            Difficulty::Normal => v |= 0x000C,
            Difficulty::Hard => v = (v & !0x000C) | 0x0004,
            Difficulty::Hardest => v &= !0x000C,
        }
        v
    }

    fn read_mg_dsw2(&self) -> u16 {
        let mut v = 0xFFFFu16;
        if self.cfg.dip_b != 0 {
            v ^= u16::from(self.cfg.dip_b) << 8;
        }
        if self.cfg.free_play {
            v = (v & !0xF000) | 0x0F00;
        }
        v
    }

    fn write_vctrl(&mut self, offset: usize, val: u16, mask: u16) {
        if offset >= 8 {
            return;
        }
        write_u16_masked(&mut self.vctrl[offset], val, mask);
        match offset {
            4 => self.buffered_spr.copy_from_slice(&self.obj_bank[0x400..0x800]),
            7 => self.tilemap_priority = self.vctrl[7],
            _ => {}
        }
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if self.is_madgear {
            match a {
                0x000000..=0x07FFFF => {
                    let i = a as usize;
                    if i + 1 < self.main_rom.len() {
                        u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                    } else {
                        0xFFFF
                    }
                }
                0xFC0000..=0xFC3FFF => self.obj_bank[((a & 0x0FFF) / 2) as usize],
                0xFC4000..=0xFC4001 => self.read_mg_dsw1(),
                0xFC4002..=0xFC4003 => self.read_mg_dsw2(),
                0xFC4004..=0xFC4005 => self.read_mg_p1_p2(),
                0xFC4006..=0xFC4007 => self.read_mg_system(),
                0xFC8000..=0xFC9FFF => self.tx_ram[((a - 0xFC8000) / 2) as usize],
                0xFCC000..=0xFCC7FF => self.pal_raw[((a - 0xFCC000) / 2) as usize],
                0xFD4000..=0xFD7FFF => self.vram0[((a - 0xFD4000) / 2) as usize],
                0xFD8000..=0xFDFFFF => self.vram1[((a - 0xFD8000) / 2) as usize],
                0xFF0000..=0xFFFFFF => {
                    let i = (a - 0xFF0000) as usize;
                    u16::from_be_bytes([self.wram[i], self.wram[i + 1]])
                }
                _ => 0xFFFF,
            }
        } else {
            match a {
                0x000000..=0x05FFFF => {
                    let i = a as usize;
                    if i + 1 < self.main_rom.len() {
                        u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                    } else {
                        0xFFFF
                    }
                }
                0xFC0000..=0xFC3FFF => self.obj_bank[((a & 0x0FFF) / 2) as usize],
                0xFC4000..=0xFC4001 => self.read_ld_p1_p2(),
                0xFC4002..=0xFC4003 => self.read_ld_system(),
                0xFC4004..=0xFC4005 => self.read_ld_dsw1(),
                0xFC4006..=0xFC4007 => self.read_ld_dsw2(),
                0xFCC000..=0xFCDFFF => self.tx_ram[((a - 0xFCC000) / 2) as usize],
                0xFD0000..=0xFD3FFF => self.vram0[((a - 0xFD0000) / 2) as usize],
                0xFD4000..=0xFD7FFF => self.vram1[((a - 0xFD4000) / 2) as usize],
                0xFD8000..=0xFD87FF => self.pal_raw[((a - 0xFD8000) / 2) as usize],
                0xFE0000..=0xFFFFFF => {
                    let i = ((a - 0xFE0000) & 0x7FFF) as usize;
                    u16::from_be_bytes([self.wram[i], self.wram[i + 1]])
                }
                _ => 0xFFFF,
            }
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if self.is_madgear {
            match a {
                0xFC0000..=0xFC3FFF => {
                    let idx = ((a & 0x0FFF) / 2) as usize;
                    write_u16_masked(&mut self.obj_bank[idx], val, mask);
                }
                0xFC4000..=0xFC4001 => {
                    if (mask & 0x00FF) != 0 {
                        self.flip_screen = (val & 0x01) != 0;
                    }
                }
                0xFC4002..=0xFC4003 => {
                    if (mask & 0x00FF) != 0 {
                        self.soundlatch = (val & 0xFF) as u8;
                    }
                }
                0xFC8000..=0xFC9FFF => {
                    let idx = ((a - 0xFC8000) / 2) as usize;
                    write_u16_masked(&mut self.tx_ram[idx], val, mask);
                }
                0xFCC000..=0xFCC7FF => {
                    let idx = ((a - 0xFCC000) / 2) as usize;
                    write_u16_masked(&mut self.pal_raw[idx], val, mask);
                    self.palette[idx] = decode_lastduel_rgb4i(self.pal_raw[idx]);
                }
                0xFD0000..=0xFD000F => {
                    self.write_vctrl(((a - 0xFD0000) / 2) as usize, val, mask);
                }
                0xFD4000..=0xFD7FFF => {
                    let idx = ((a - 0xFD4000) / 2) as usize;
                    write_u16_masked(&mut self.vram0[idx], val, mask);
                }
                0xFD8000..=0xFDFFFF => {
                    let idx = ((a - 0xFD8000) / 2) as usize;
                    write_u16_masked(&mut self.vram1[idx], val, mask);
                }
                0xFF0000..=0xFFFFFF => {
                    let i = (a - 0xFF0000) as usize;
                    write_be_word_masked(&mut self.wram, i, val, mask);
                }
                _ => {}
            }
        } else {
            match a {
                0xFC0000..=0xFC3FFF => {
                    let idx = ((a & 0x0FFF) / 2) as usize;
                    write_u16_masked(&mut self.obj_bank[idx], val, mask);
                }
                0xFC4000..=0xFC4001 => {
                    if (mask & 0x00FF) != 0 {
                        self.flip_screen = (val & 0x01) != 0;
                    }
                }
                0xFC4002..=0xFC4003 => {
                    if (mask & 0x00FF) != 0 {
                        self.soundlatch = (val & 0xFF) as u8;
                    }
                }
                0xFC8000..=0xFC800F => {
                    self.write_vctrl(((a - 0xFC8000) / 2) as usize, val, mask);
                }
                0xFCC000..=0xFCDFFF => {
                    let idx = ((a - 0xFCC000) / 2) as usize;
                    write_u16_masked(&mut self.tx_ram[idx], val, mask);
                }
                0xFD0000..=0xFD3FFF => {
                    let idx = ((a - 0xFD0000) / 2) as usize;
                    write_u16_masked(&mut self.vram0[idx], val, mask);
                }
                0xFD4000..=0xFD7FFF => {
                    let idx = ((a - 0xFD4000) / 2) as usize;
                    write_u16_masked(&mut self.vram1[idx], val, mask);
                }
                0xFD8000..=0xFD87FF => {
                    let idx = ((a - 0xFD8000) / 2) as usize;
                    write_u16_masked(&mut self.pal_raw[idx], val, mask);
                    self.palette[idx] = decode_lastduel_rgb4i(self.pal_raw[idx]);
                }
                0xFE0000..=0xFFFFFF => {
                    let i = ((a - 0xFE0000) & 0x7FFF) as usize;
                    write_be_word_masked(&mut self.wram, i, val, mask);
                }
                _ => {}
            }
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let rgba = fb.rgba_mut();
        if self.is_madgear {
            if (self.tilemap_priority & 0x80) != 0 {
                self.draw_mg_fg(rgba, false, true);
                self.draw_sprites(rgba, 0, 0x10, 0x80);
                self.draw_mg_fg(rgba, true, false);
                self.draw_mg_bg(rgba, false);
                self.draw_sprites(rgba, 1, 0x10, 0x80);
            } else {
                self.draw_mg_bg(rgba, true);
                self.draw_mg_fg(rgba, false, false);
                self.draw_sprites(rgba, 0, 0x10, 0x80);
                self.draw_mg_fg(rgba, true, false);
                self.draw_sprites(rgba, 1, 0x10, 0x80);
            }
        } else {
            self.draw_ld_bg(rgba);
            self.draw_ld_fg(rgba, false);
            self.draw_sprites(rgba, 0, 0, 0x40);
            self.draw_ld_fg(rgba, true);
        }
        self.draw_tx(rgba);

        if self.flip_screen {
            rgba.as_chunks_mut::<4>().0.reverse();
        }
    }

    fn draw_ld_bg(&self, rgba: &mut [u8]) {
        if self.bg_count == 0 {
            return;
        }
        let sx = i32::from(self.vctrl[3]);
        let sy = i32::from(self.vctrl[2]);
        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0 + sy) & 1023;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = (x + VIS_X0 + sx) & 1023;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;
                let tidx = ty * 64 + tx;
                let code = usize::from(self.vram1[tidx * 2] & 0x1FFF) % self.bg_count;
                let attr = self.vram1[tidx * 2 + 1];
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 15 - px } else { px };
                let gy = if flipy { 15 - py } else { py };
                let pen = self.bg_tiles[code * 256 + gy * 16 + gx];
                let c = self.palette[color * 16 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_ld_fg(&self, rgba: &mut [u8], front_half: bool) {
        if self.fg_count == 0 {
            return;
        }
        let sx = i32::from(self.vctrl[1]);
        let sy = i32::from(self.vctrl[0]);
        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0 + sy) & 1023;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = (x + VIS_X0 + sx) & 1023;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;
                let tidx = ty * 64 + tx;
                let attr = self.vram0[tidx * 2 + 1];
                let group = (attr & 0x80) != 0;
                if front_half && !group {
                    continue;
                }
                let code = usize::from(self.vram0[tidx * 2] & 0x1FFF) % self.fg_count;
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 15 - px } else { px };
                let gy = if flipy { 15 - py } else { py };
                let pen = self.fg_tiles[code * 256 + gy * 16 + gx];
                let trans_mask: u16 = match (group, front_half) {
                    (false, false) => 0x0001,
                    (false, true) => 0xFFFF,
                    (true, false) => 0x0F81,
                    (true, true) => 0xF07F,
                };
                if (trans_mask & (1u16 << pen)) != 0 {
                    continue;
                }
                let c = self.palette[0x100 + color * 16 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_mg_bg(&self, rgba: &mut [u8], opaque: bool) {
        if self.bg_count == 0 {
            return;
        }
        let sx = i32::from(self.vctrl[3]);
        let sy = i32::from(self.vctrl[2]);
        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0 + sy) & 511;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = (x + VIS_X0 + sx) & 1023;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;
                // TILEMAP_SCAN_COLS 64x32 -> tidx = tx * 32 + ty
                let tidx = tx * 32 + ty;
                let code = usize::from(self.vram1[tidx] & 0x1FFF) % self.bg_count;
                let attr = self.vram1[tidx + 0x0800];
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 15 - px } else { px };
                let gy = if flipy { 15 - py } else { py };
                let pen = self.bg_tiles[code * 256 + gy * 16 + gx];
                if !opaque && pen == 15 {
                    continue;
                }
                let c = self.palette[color * 16 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_mg_fg(&self, rgba: &mut [u8], front_half: bool, opaque: bool) {
        if self.fg_count == 0 {
            return;
        }
        let sx = i32::from(self.vctrl[1]);
        let sy = i32::from(self.vctrl[0]);
        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0 + sy) & 511;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = (x + VIS_X0 + sx) & 1023;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;
                let tidx = tx * 32 + ty;
                let attr = self.vram0[tidx + 0x0800];
                let group = (attr & 0x10) != 0;
                if front_half && !group {
                    continue;
                }
                let code = usize::from(self.vram0[tidx] & 0x1FFF) % self.fg_count;
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x20) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 15 - px } else { px };
                let gy = if flipy { 15 - py } else { py };
                let pen = self.fg_tiles[code * 256 + gy * 16 + gx];
                if !opaque {
                    let trans_mask: u16 = match (group, front_half) {
                        (false, false) => 0x8000,
                        (false, true) => 0xFFFF,
                        (true, false) => 0xFF00,
                        (true, true) => 0x80FF,
                    };
                    if (trans_mask & (1u16 << pen)) != 0 {
                        continue;
                    }
                }
                let c = self.palette[0x100 + color * 16 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_sprites(&self, rgba: &mut [u8], pri: u8, pri_mask: u16, flipy_mask: u16) {
        if self.spr_count == 0 {
            return;
        }
        let mut offs = self.buffered_spr.len();
        while offs >= 4 {
            offs -= 4;
            let attr = self.buffered_spr[offs + 1];
            if pri_mask != 0 {
                if pri == 1 && (attr & pri_mask) != 0 {
                    continue;
                }
                if pri == 0 && (attr & pri_mask) == 0 {
                    continue;
                }
            }
            let code = usize::from(self.buffered_spr[offs]) % self.spr_count;
            let mut sx = i32::from(self.buffered_spr[offs + 3] & 0x01FF);
            let mut sy = i32::from(self.buffered_spr[offs + 2] & 0x01FF);
            if sy > 0x100 {
                sy -= 0x200;
            }
            let mut flipx = (attr & 0x20) != 0;
            let mut flipy = (attr & flipy_mask) != 0;
            let color = usize::from(attr & 0x0F);

            if self.flip_screen {
                sx = 496 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let tile_data = &self.spr_tiles[code * 256..(code + 1) * 256];
            let pal_base = 0x200 + color * 16;

            for py in 0..16i32 {
                let screen_y = sy + py - VIS_Y0;
                if screen_y < 0 || screen_y >= SCREEN_H as i32 {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py } as usize;
                let dst_row = (screen_y as usize) * (SCREEN_W as usize);
                for px in 0..16i32 {
                    let screen_x = sx + px - VIS_X0;
                    if screen_x < 0 || screen_x >= SCREEN_W as i32 {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px } as usize;
                    let pen = tile_data[src_y * 16 + src_x];
                    if pen == 15 {
                        continue;
                    }
                    let c = self.palette[pal_base + usize::from(pen)];
                    let dst = (dst_row + screen_x as usize) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn draw_tx(&self, rgba: &mut [u8]) {
        if self.tx_count == 0 {
            return;
        }
        for y in 0..SCREEN_H as i32 {
            let map_y = y + VIS_Y0;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = x + VIS_X0;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;
                let tile = self.tx_ram[ty * 64 + tx];
                let code = usize::from(tile & 0x7FF) % self.tx_count;
                let color = usize::from(tile >> 12);
                let flipy = (tile & 0x800) != 0;
                let gy = if flipy { 7 - py } else { py };
                let pen = self.tx_tiles[code * 64 + gy * 8 + px];
                if pen == 3 {
                    continue;
                }
                let c = self.palette[0x300 + color * 4 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }
}

struct LastDuelM68kBus<'a>(&'a mut LastDuelState);

impl M68kBus for LastDuelM68kBus<'_> {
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
        if self.0.is_madgear {
            if self.0.irq_ctrl {
                6
            } else if self.0.irq_vblank {
                5
            } else {
                0
            }
        } else if self.0.irq_ctrl {
            4
        } else if self.0.irq_vblank {
            2
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_ctrl || self.0.irq_vblank { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if self.0.is_madgear {
            if level == 6 {
                self.0.irq_ctrl = false;
            } else if level == 5 {
                self.0.irq_vblank = false;
            }
        } else if level == 4 {
            self.0.irq_ctrl = false;
        } else if level == 2 {
            self.0.irq_vblank = false;
        }
        None
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        !(0x08_0000..0xFE_0000).contains(&a)
    }
}

struct LastDuelZ80Bus<'a>(&'a mut LastDuelState);

impl Z80Bus for LastDuelZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.is_madgear {
            match address {
                0x0000..=0x7FFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xCFFF => {
                    let bank_off = 0x8000 + usize::from(self.0.audio_bank & 1) * 0x4000;
                    let idx = bank_off + usize::from(address - 0x8000);
                    self.0.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.0.z80_ram[usize::from(address - 0xD000)],
                0xF000..=0xF001 => self.0.ym1.read_port((address & 1) as u8),
                0xF002..=0xF003 => self.0.ym2.read_port((address & 1) as u8),
                0xF004 => self.0.oki.read_status(),
                0xF006 => self.0.soundlatch,
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0xDFFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xE000..=0xE7FF => self.0.z80_ram[usize::from(address - 0xE000)],
                0xE800..=0xE801 => self.0.ym1.read_port((address & 1) as u8),
                0xF000..=0xF001 => self.0.ym2.read_port((address & 1) as u8),
                0xF800 => self.0.soundlatch,
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.0.is_madgear {
            match address {
                0xD000..=0xD7FF => self.0.z80_ram[usize::from(address - 0xD000)] = value,
                0xF000..=0xF001 => self.0.ym1.write_port((address & 1) as u8, value),
                0xF002..=0xF003 => self.0.ym2.write_port((address & 1) as u8, value),
                0xF004 => self.0.oki.write(value, &self.0.oki_rom),
                0xF00A => self.0.audio_bank = value & 1,
                _ => {}
            }
        } else {
            match address {
                0xE000..=0xE7FF => self.0.z80_ram[usize::from(address - 0xE000)] = value,
                0xE800..=0xE801 => self.0.ym1.write_port((address & 1) as u8, value),
                0xF000..=0xF001 => self.0.ym2.write_port((address & 1) as u8, value),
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
        self.0.ym1.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ym1.irq() { at } else { at.saturating_add(72) }
    }
}

/// Complete Capcom Last Duel / Mad Gear / LED Storm arcade board driver.
pub struct LastDuelBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: LastDuelState,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    master_pixels: u64,
    ym_clock_accum: u64,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl LastDuelBoard {
    /// Constructs a [`LastDuelBoard`] from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions cannot be unpacked.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let is_madgear = !shortname.starts_with("lastduel");
        let layout = find_rom_layout(shortname);

        let main_rom = require_unpacked(rom_set, layout, "maincpu")?;
        let audio_rom = unpack_named(rom_set, layout, "audiocpu").unwrap_or_default();
        let oki_rom = unpack_named(rom_set, layout, "oki").unwrap_or_default();
        let spr_raw = unpack_named(rom_set, layout, "sprites").unwrap_or_default();
        let gfx2_raw = unpack_named(rom_set, layout, "gfx2").unwrap_or_default();
        let gfx3_raw = unpack_named(rom_set, layout, "gfx3").unwrap_or_default();
        let gfx4_raw = unpack_named(rom_set, layout, "gfx4").unwrap_or_default();

        // Sprites: 16x16x4, planes {16, 0, 24, 8}, x {0..7, 512..519}, y {STEP16(0, 32)}, inc 1024.
        let spr_count = spr_raw.len() / 128;
        let mut spr_x = [0usize; 16];
        for i in 0..8 {
            spr_x[i] = i;
            spr_x[i + 8] = 512 + i;
        }
        let mut y16 = [0usize; 16];
        for (y, slot) in y16.iter_mut().enumerate() {
            *slot = y * 32;
        }
        let spr_tiles =
            decode_gfx_layout(&spr_raw, 16, 16, spr_count, &[16, 0, 24, 8], &spr_x, &y16, 1024);

        // Text (gfx2): 8x8x2.
        let tx_count = gfx2_raw.len() / 16;
        let tx_tiles = decode_gfx_layout(
            &gfx2_raw,
            8,
            8,
            tx_count,
            &[4, 0],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        // BG/FG tiles (gfx3 / gfx4): 16x16x4, planes {12, 8, 4, 0},
        // x {0..3, 16..19, 512..515, 528..531}, y {STEP16(0, 32)}, inc 1024.
        let tile_x = [0, 1, 2, 3, 16, 17, 18, 19, 512, 513, 514, 515, 528, 529, 530, 531];
        let bg_count = gfx3_raw.len() / 128;
        let bg_tiles =
            decode_gfx_layout(&gfx3_raw, 16, 16, bg_count, &[12, 8, 4, 0], &tile_x, &y16, 1024);
        let fg_count = gfx4_raw.len() / 128;
        let fg_tiles =
            decode_gfx_layout(&gfx4_raw, 16, 16, fg_count, &[12, 8, 4, 0], &tile_x, &y16, 1024);

        let state = LastDuelState {
            is_madgear,
            main_rom,
            audio_rom,
            oki_rom,
            spr_tiles,
            spr_count,
            tx_tiles,
            tx_count,
            bg_tiles,
            bg_count,
            fg_tiles,
            fg_count,
            wram: vec![0; if is_madgear { 0x10000 } else { 0x8000 }],
            obj_bank: vec![0; 0x800],
            buffered_spr: vec![0; 0x400],
            tx_ram: vec![0; 0x1000],
            vram0: vec![0; 0x2000],
            vram1: vec![0; if is_madgear { 0x4000 } else { 0x2000 }],
            pal_raw: vec![0; 1024],
            palette: vec![[0, 0, 0, 0xFF]; 1024],
            vctrl: [0; 8],
            tilemap_priority: 0,
            flip_screen: false,
            z80_ram: vec![0; 0x800],
            audio_bank: 0,
            soundlatch: 0,
            ym1: Ym2203::new(),
            ym2: Ym2203::new(),
            oki: Oki6295::new(true),
            ym_sample_rem: 0,
            oki_pixel_rem: 0,
            ym1_buf: Vec::with_capacity(1024),
            ym2_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(256),
            render_audio_now: true,
            irq_vblank: false,
            irq_ctrl: false,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            master_pixels: 0,
            ym_clock_accum: 0,
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }

    #[inline]
    fn target_m68k(&self, px: u64) -> u64 {
        let base = (u128::from(px) * u128::from(M68K_CLOCK_HZ)) / u128::from(PIXEL_CLOCK_HZ);
        if self.cpu_speed_percent == 100 {
            base as u64
        } else {
            ((base * u128::from(self.cpu_speed_percent)) / 100) as u64
        }
    }

    #[inline]
    fn target_z80(px: u64) -> u64 {
        ((u128::from(px) * u128::from(Z80_CLOCK_HZ)) / u128::from(PIXEL_CLOCK_HZ)) as u64
    }
}

impl ArcadeDriver for LastDuelBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.state.is_madgear {
            "MC68000 10 MHz + Z80 3.58 MHz + 2x YM2203 + OKI6295 (384x240 TATE)".to_owned()
        } else {
            "MC68000 10 MHz + Z80 3.58 MHz + 2x YM2203 (384x240 TATE)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym1_buf.clear();
        self.state.ym2_buf.clear();
        self.state.oki_buf.clear();

        // The frame starts at VBLANK (line 248); no interrupt is raised at power on.
        for i in 0..SCANLINES_PER_FRAME {
            let line = (VBLANK_LINE + i) % SCANLINES_PER_FRAME;
            if line == 8 {
                self.state.irq_ctrl = true;
                self.m68k.invalidate_irq_cache();
            } else if line == VBLANK_LINE && self.master_pixels > 0 {
                self.state.irq_vblank = true;
                self.m68k.invalidate_irq_cache();
            }

            self.master_pixels += PIXELS_PER_LINE;
            // The next line's events fall just below its first cycle (`crate::frame`).
            let m68k_until = self.target_m68k(self.master_pixels) - 1;
            let z80_until = Self::target_z80(self.master_pixels);

            {
                let mut bus = LastDuelM68kBus(&mut self.state);
                self.m68k.run(&mut bus, m68k_until);
            }

            let ym_num = u128::from(PIXELS_PER_LINE) * u128::from(Z80_CLOCK_HZ)
                + u128::from(self.ym_clock_accum);
            let ym_ticks = (ym_num / u128::from(PIXEL_CLOCK_HZ)) as u64;
            self.ym_clock_accum = (ym_num % u128::from(PIXEL_CLOCK_HZ)) as u64;
            self.state.step_ym_clocks(ym_ticks);
            self.state.step_oki_pixels(PIXELS_PER_LINE);

            {
                let mut z80_bus = LastDuelZ80Bus(&mut self.state);
                self.z80.run(&mut z80_bus, z80_until);
            }
        }
        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        let num = u128::from(FRAME_PIXELS) * u128::from(DEFAULT_SAMPLE_RATE)
            + u128::from(self.audio_sample_rem);
        let out_frames = (num / u128::from(PIXEL_CLOCK_HZ)) as usize;
        self.audio_sample_rem = (num % u128::from(PIXEL_CLOCK_HZ)) as u64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            super::gfx::mix_resampled_mono_safe(&mut self.mixer, &mut self.state.ym1_buf, 256);
            super::gfx::mix_resampled_mono_safe(&mut self.mixer, &mut self.state.ym2_buf, 256);
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.oki_buf,
                route(0.98, MSM6295),
            );
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = LastDuelM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
        self.master_pixels = 0;
        self.ym_clock_accum = 0;
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LDUL", 1, |io, _| {
            self.frame_count.state(io);
            self.master_pixels.state(io);
            self.ym_clock_accum.state(io);
            self.audio_sample_rem.state(io);
            self.m68k.state(io);
            self.z80.state(io);
            self.state.wram.state(io);
            self.state.obj_bank.state(io);
            self.state.buffered_spr.state(io);
            self.state.tx_ram.state(io);
            self.state.vram0.state(io);
            self.state.vram1.state(io);
            self.state.pal_raw.state(io);
            if io.loading() {
                for (dst, &raw) in self.state.palette.iter_mut().zip(self.state.pal_raw.iter()) {
                    *dst = decode_lastduel_rgb4i(raw);
                }
            }
            self.state.vctrl.state(io);
            self.state.tilemap_priority.state(io);
            self.state.flip_screen.state(io);
            self.state.z80_ram.state(io);
            self.state.audio_bank.state(io);
            self.state.soundlatch.state(io);
            self.state.ym1.state(io);
            self.state.ym2.state(io);
            self.state.oki.state(io);
            self.state.ym_sample_rem.state(io);
            self.state.oki_pixel_rem.state(io);
            self.state.irq_vblank.state(io);
            self.state.irq_ctrl.state(io);
            self.mixer.state(io);
        });
    }
}
