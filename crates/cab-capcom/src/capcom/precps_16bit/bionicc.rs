//! Capcom Bionic Commando / Top Secret (`bionicc.cpp`, 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Motorola MC68000 @ 12.0 MHz (`24 MHz / 2`)
//! - Audio CPU: Zilog Z80 @ 3.579545 MHz (`14.318181 MHz / 4`) + Yamaha YM2151
//! - Protection MCU: Intel C8751H @ 6.0 MHz (`24 MHz / 4`, real firmware via `forge-mcs51`)
//! - Video: 256x224 @ 60.096 Hz (`6 MHz` pixel clock, 384x260 raster), 8x8 text layer,
//!   8x8 BG scroll layer, 16x16 FG split-priority scroll layer, 16x16 buffered sprites,
//!   and 1024-entry `RRRRGGGGBBBBIIII` palette.
//!
//! Derived from audited MAME `mame0289` (`src/mame/capcom/bionicc.cpp` and
//! `tigeroad_spr.cpp`, BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::gfx::{
    decode_bionicc_rgb4i, decode_gfx_layout, decode_tigeroad_sprites, draw_tigeroad_sprites,
    write_be_word_masked, write_u16_masked,
};
use super::manifests::find_rom_layout;
use super::rom_unpack::{require_unpacked, unpack_named};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "bionicc";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;

const PIXEL_CLOCK_HZ: u64 = 6_000_000;
const PIXELS_PER_LINE: u64 = 384;
const SCANLINES_PER_FRAME: u32 = 260;
const VBLANK_LINE: u32 = 240;
const FRAME_PIXELS: u64 = PIXELS_PER_LINE * (SCANLINES_PER_FRAME as u64);

const M68K_CLOCK_HZ: u64 = 12_000_000;
const Z80_CLOCK_HZ: u64 = 3_579_545;
const MCU_MCYCLE_HZ: u64 = 500_000; // 6 MHz / 12

/// Registry constructor for [`BioniccBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BioniccBoard::new(rom_set, config)?))
}

struct BioniccState {
    // Immutable unpacked ROMs & pre-decoded tiles.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    tx_tiles: Vec<u8>,
    tx_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    fg_tiles: Vec<u8>,
    fg_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,

    // Main 68000 RAMs.
    wram: Vec<u8>,          // 0xFC000..=0xFFFFF (16 KiB)
    obj_bank: Vec<u16>,     // 0xE0000..=0xE0FFF (2048 words; 0x400..0x680 is spriteram)
    buffered_spr: Vec<u16>, // 640 words (0x500 bytes, 0xE0800..=0xE0CFF)
    tx_ram: Vec<u16>,       // 0xEC000..=0xECFFF (2048 words)
    fg_ram: Vec<u16>,       // 0xF0000..=0xF3FFF (8192 words)
    bg_ram: Vec<u16>,       // 0xF4000..=0xF7FFF (8192 words)
    pal_raw: Vec<u16>,      // 0xF8000..=0xF87FF (1024 words)
    palette: Vec<[u8; 4]>,

    // Video registers.
    scroll: [u16; 4],
    flip_screen: bool,

    // Audio subsystem.
    z80_ram: Vec<u8>,
    ym2151: Ym2151,
    ym_cycle: u64,
    ym_buf: Vec<i16>,
    render_audio_now: bool,
    z80_nmi_pending: bool,

    // Protection MCU latches.
    audiocpu_to_mcu: u8,
    mcu_to_audiocpu: u8,
    mcu_p1: u8,
    mcu_p3: u8,
    mcu_int0: bool,
    mcu_int1: bool,
    m68k_halted: bool,

    // Interrupt latches for 68000 (IRQ2 = VBlank, IRQ4 = scanline 128).
    irq2: bool,
    irq4: bool,

    // Inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl BioniccState {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.obj_bank.fill(0);
        self.buffered_spr.fill(0);
        self.tx_ram.fill(0);
        self.fg_ram.fill(0);
        self.bg_ram.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.scroll = [0; 4];
        self.flip_screen = false;
        self.z80_ram.fill(0);
        self.ym2151.reset();
        self.ym_cycle = 0;
        self.ym_buf.clear();
        self.z80_nmi_pending = false;
        self.audiocpu_to_mcu = 0;
        self.mcu_to_audiocpu = 0;
        self.mcu_p1 = 0;
        self.mcu_p3 = 0xFF;
        self.mcu_int0 = false;
        self.mcu_int1 = false;
        self.m68k_halted = false;
        self.irq2 = false;
        self.irq4 = false;
    }

    fn catch_up_ym2151(&mut self, z80_at: u64) {
        if self.render_audio_now {
            while self.ym_cycle + 64 <= z80_at {
                self.ym_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                let mono = ((i32::from(l) + i32::from(r)) >> 1) as i16;
                self.ym_buf.push(mono);
            }
        } else if z80_at >= self.ym_cycle + 64 {
            let steps = (z80_at - self.ym_cycle) / 64;
            self.ym_cycle += steps * 64;
            self.ym2151.step_timers_only(steps as u32);
        }
    }

    fn read_inputs(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p2.has(ArcadePad::BTN2) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x0002;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0004;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0008;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0010;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0020;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0040;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0080;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0100;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0200;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0400;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x1000;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x4000;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x8000;
        }
        v
    }

    fn read_dsw(&self) -> u16 {
        // Default: SWB = 0xFF (1C/1C, service off, flip off), SWA = 0xDF (3 lives, upright, Easy).
        let mut swb = 0xFFu8;
        let mut swa = 0xDFu8;
        if self.cfg.dip_a != 0 {
            swa ^= self.cfg.dip_a;
        }
        if self.cfg.dip_b != 0 {
            swb ^= self.cfg.dip_b;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            swb &= !0x40;
        }
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => swa = (swa & !0x60) | 0x40,
            Difficulty::Normal => swa = (swa & !0x60) | 0x60,
            Difficulty::Hard => swa = (swa & !0x60) | 0x20,
            Difficulty::Hardest => swa &= !0x60,
        }
        (u16::from(swa) << 8) | u16::from(swb)
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFE;
        match a {
            0x00000..=0x3FFFF => {
                let i = a as usize;
                if i + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                } else {
                    0xFFFF
                }
            }
            0xE0000..=0xE3FFF => self.obj_bank[((a & 0x0FFF) / 2) as usize],
            0xE4000..=0xE7FFF => {
                if (a & 2) == 0 {
                    self.read_inputs()
                } else {
                    self.read_dsw()
                }
            }
            0xEC000..=0xEFFFF => self.tx_ram[((a & 0x0FFF) / 2) as usize],
            0xF0000..=0xF3FFF => self.fg_ram[((a - 0xF0000) / 2) as usize],
            0xF4000..=0xF7FFF => self.bg_ram[((a - 0xF4000) / 2) as usize],
            0xFC000..=0xFFFFF => {
                let i = (a - 0xFC000) as usize;
                u16::from_be_bytes([self.wram[i], self.wram[i + 1]])
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xF_FFFE;
        match a {
            0xE0000..=0xE3FFF => {
                let idx = ((a & 0x0FFF) / 2) as usize;
                write_u16_masked(&mut self.obj_bank[idx], val, mask);
            }
            0xE4000..=0xE7FFF => {
                if (mask & 0xFF00) != 0 {
                    let hi = (val >> 8) as u8;
                    if (a & 2) == 0 {
                        self.flip_screen = (hi & 1) != 0;
                    } else {
                        self.z80_nmi_pending = true;
                    }
                }
            }
            0xE8010..=0xE8017 => {
                let idx = ((a - 0xE8010) / 2) as usize;
                write_u16_masked(&mut self.scroll[idx], val, mask);
            }
            0xE8018..=0xE8019 => {
                // Buffered sprite RAM copy (0xE0800..=0xE0CFF -> words 0x400..0x680).
                self.buffered_spr.copy_from_slice(&self.obj_bank[0x400..0x680]);
            }
            0xE801A..=0xE801B => {
                self.mcu_int0 = true;
                self.m68k_halted = true;
            }
            0xEC000..=0xEFFFF => {
                let idx = ((a & 0x0FFF) / 2) as usize;
                write_u16_masked(&mut self.tx_ram[idx], val, mask);
            }
            0xF0000..=0xF3FFF => {
                let idx = ((a - 0xF0000) / 2) as usize;
                write_u16_masked(&mut self.fg_ram[idx], val, mask);
            }
            0xF4000..=0xF7FFF => {
                let idx = ((a - 0xF4000) / 2) as usize;
                write_u16_masked(&mut self.bg_ram[idx], val, mask);
            }
            0xF8000..=0xF87FF => {
                let idx = ((a - 0xF8000) / 2) as usize;
                write_u16_masked(&mut self.pal_raw[idx], val, mask);
                self.palette[idx] = decode_bionicc_rgb4i(self.pal_raw[idx]);
            }
            0xFC000..=0xFFFFF => {
                let i = (a - 0xFC000) as usize;
                write_be_word_masked(&mut self.wram, i, val, mask);
            }
            _ => {}
        }
    }

    fn read_m68k_byte_raw(&self, addr: u32) -> u8 {
        let w = self.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn write_m68k_byte_raw(&mut self, addr: u32, val: u8) {
        if (addr & 1) == 0 {
            self.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let rgba = fb.rgba_mut();
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }

        // 1. FG category 1, back half (pens 0..14).
        self.draw_fg(rgba, 1, false);
        // 2. BG layer (8x8, 64x64, color base 0, transparent pen 15).
        self.draw_bg(rgba);
        // 3. FG category 0, back half.
        self.draw_fg(rgba, 0, false);
        // 4. Sprites (16x16, color base 512, rev_y = false).
        draw_tigeroad_sprites(
            rgba,
            SCREEN_W as i32,
            SCREEN_H as i32,
            VIS_Y0,
            &self.spr_tiles,
            self.spr_count,
            &self.buffered_spr,
            &self.palette,
            512,
            self.flip_screen,
            false,
        );
        // 5. FG category 0, front half (group 1 pens 1..=5).
        self.draw_fg(rgba, 0, true);
        // 6. TX layer (8x8, 32x32, color base 768, transparent pen 3).
        self.draw_tx(rgba);

        if self.flip_screen {
            rgba.as_chunks_mut::<4>().0.reverse();
        }
    }

    fn draw_bg(&self, rgba: &mut [u8]) {
        if self.bg_count == 0 {
            return;
        }
        let sx = i32::from(self.scroll[2]);
        let sy = i32::from(self.scroll[3]);
        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0 + sy) & 511;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let row_base = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = (x + sx) & 511;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;
                let tidx = ty * 64 + tx;
                let code_lo = self.bg_ram[tidx * 2] & 0xFF;
                let attr = self.bg_ram[tidx * 2 + 1];
                let code = (usize::from(((attr & 0x07) << 8) | code_lo)) % self.bg_count;
                let color = usize::from((attr & 0x38) >> 3);
                let flipx = (attr & 0x80) != 0;
                let flipy = (attr & 0x40) != 0;
                let gx = if flipx { 7 - px } else { px };
                let gy = if flipy { 7 - py } else { py };
                let pen = self.bg_tiles[code * 64 + gy * 8 + gx];
                if pen == 15 {
                    continue;
                }
                let c = self.palette[color * 16 + usize::from(pen)];
                let dst = (row_base + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_fg(&self, rgba: &mut [u8], want_cat: u8, front_half: bool) {
        if self.fg_count == 0 {
            return;
        }
        let sx = i32::from(self.scroll[0]);
        let sy = i32::from(self.scroll[1]);
        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0 + sy) & 1023;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let row_base = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = (x + sx) & 1023;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;
                let tidx = ty * 64 + tx;
                let code_lo = self.fg_ram[tidx * 2] & 0xFF;
                let attr = self.fg_ram[tidx * 2 + 1];

                let (cat, group, flipx, flipy) = if (attr & 0xC0) == 0xC0 {
                    (1u8, 0u8, false, false)
                } else {
                    (0u8, ((attr & 0x20) >> 5) as u8, (attr & 0x80) != 0, (attr & 0x40) != 0)
                };
                if cat != want_cat {
                    continue;
                }
                if front_half && group == 0 {
                    continue;
                }
                let code = (usize::from(((attr & 0x07) << 8) | code_lo)) % self.fg_count;
                let color = usize::from((attr & 0x18) >> 3);
                let gx = if flipx { 15 - px } else { px };
                let gy = if flipy { 15 - py } else { py };
                let pen = self.fg_tiles[code * 256 + gy * 16 + gx];

                // Group 0: back half transparent mask = 0x8000 (pen 15 transparent).
                // Group 1: front half transparent mask = 0xFFC1 (pens 1..=5 opaque),
                //          back half transparent mask = 0x803E (pens 0, 6..=14 opaque).
                let trans_mask: u16 = match (group, front_half) {
                    (0, false) => 0x8000,
                    (0, true) => 0xFFFF,
                    (_, false) => 0x803E,
                    (_, true) => 0xFFC1,
                };
                if (trans_mask & (1u16 << pen)) != 0 {
                    continue;
                }
                let c = self.palette[256 + color * 16 + usize::from(pen)];
                let dst = (row_base + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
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
            let row_base = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let tx = (x >> 3) as usize;
                let px = (x & 7) as usize;
                let tidx = ty * 32 + tx;
                let code_lo = self.tx_ram[tidx] & 0xFF;
                let attr = self.tx_ram[tidx + 0x400];
                let code = (usize::from(((attr & 0xC0) << 2) | code_lo)) % self.tx_count;
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x10) != 0;
                let flipy = (attr & 0x20) != 0;
                let gx = if flipx { 7 - px } else { px };
                let gy = if flipy { 7 - py } else { py };
                let pen = self.tx_tiles[code * 64 + gy * 8 + gx];
                if pen == 3 {
                    continue;
                }
                let c = self.palette[768 + color * 4 + usize::from(pen)];
                let dst = (row_base + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }
}

struct BioniccM68kBus<'a>(&'a mut BioniccState);

impl M68kBus for BioniccM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_m68k_byte_raw(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_m68k_byte_raw(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq4 {
            4
        } else if self.0.irq2 {
            2
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq4 || self.0.irq2 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.0.irq4 = false;
        } else if level == 2 {
            self.0.irq2 = false;
        }
        None
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0xF_FFFF;
        !(0x40000..0xFC000).contains(&a)
    }
}

struct BioniccZ80Bus<'a>(&'a mut BioniccState);

impl Z80Bus for BioniccZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x8001 => {
                self.0.catch_up_ym2151(at);
                self.0.ym2151.read_port((address & 1) as u8)
            }
            0xA000 => self.0.mcu_to_audiocpu,
            0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x8001 => {
                self.0.catch_up_ym2151(at);
                self.0.ym2151.write_port((address & 1) as u8, value);
            }
            0xA000 => {
                self.0.audiocpu_to_mcu = value;
            }
            0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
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
        // On Bionic Commando (MAME bionicc.cpp), YM2151 IRQ is not wired;
        // the audio Z80 is driven by 68000 NMI pulses only.
        false
    }
}

struct BioniccMcuBus<'a>(&'a mut BioniccState);

impl Mcs51Bus for BioniccMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        if (self.0.mcu_p3 & 0x20) == 0 {
            let off = u32::from(address & 0x7FF);
            let m68k_addr = 0xE3E01 | ((off & 0x700) << 6) | ((off & 0xFF) << 1);
            self.0.read_m68k_byte_raw(m68k_addr)
        } else {
            0xFF
        }
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        if (self.0.mcu_p3 & 0x20) == 0 {
            let off = u32::from(address & 0x7FF);
            let m68k_addr = 0xE3E01 | ((off & 0x700) << 6) | ((off & 0xFF) << 1);
            self.0.write_m68k_byte_raw(m68k_addr, value);
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            1 => self.0.audiocpu_to_mcu & latch,
            3 => {
                let mut v = latch;
                if self.0.mcu_int0 {
                    v &= !0x04;
                }
                if self.0.mcu_int1 {
                    v &= !0x08;
                }
                v
            }
            _ => latch,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => self.0.mcu_p1 = value,
            3 => {
                let prev = self.0.mcu_p3;
                if (prev & 0x01) != 0 && (value & 0x01) == 0 {
                    self.0.mcu_int0 = false;
                    self.0.m68k_halted = false;
                }
                if (prev & 0x10) != 0 && (value & 0x10) == 0 {
                    self.0.mcu_int1 = false;
                }
                if (prev & 0x40) != 0 && (value & 0x40) == 0 {
                    self.0.mcu_to_audiocpu = self.0.mcu_p1;
                }
                self.0.mcu_p3 = value;
            }
            _ => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.0.mcu_int1
    }
}

/// Complete Capcom Bionic Commando / Top Secret arcade board driver.
pub struct BioniccBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    mcu: Mcs51Cpu,
    state: BioniccState,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    master_pixels: u64,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl BioniccBoard {
    /// Constructs a [`BioniccBoard`] from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions cannot be unpacked.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let layout = find_rom_layout(rom_set.desc.shortname);
        let main_rom = require_unpacked(rom_set, layout, "maincpu")?;
        let audio_rom = unpack_named(rom_set, layout, "audiocpu").unwrap_or_default();
        let mcu_rom = unpack_named(rom_set, layout, "mcu").unwrap_or_default();
        let gfx1 = unpack_named(rom_set, layout, "gfx1").unwrap_or_default();
        let gfx2 = unpack_named(rom_set, layout, "gfx2").unwrap_or_default();
        let gfx3 = unpack_named(rom_set, layout, "gfx3").unwrap_or_default();
        let spr_raw = unpack_named(rom_set, layout, "spritegen").unwrap_or_default();

        // Decode gfx1 (8x8x2 text: planes {4, 0}, x {0..3, 8..11}, y {0,16..112}, inc 128 bits).
        let tx_count = gfx1.len() / 16;
        let tx_tiles = decode_gfx_layout(
            &gfx1,
            8,
            8,
            tx_count,
            &[4, 0],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        // Decode gfx2 (8x8x4 BG: planes {half+4, half, 4, 0}, inc 128 bits).
        let bg_count = gfx2.len() / 32;
        let bg_half_bits = (gfx2.len() / 2) * 8;
        let bg_tiles = decode_gfx_layout(
            &gfx2,
            8,
            8,
            bg_count,
            &[bg_half_bits + 4, bg_half_bits, 4, 0],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        // Decode gfx3 (16x16x4 FG: planes {half+4, half, 4, 0}, inc 512 bits).
        let fg_count = gfx3.len() / 128;
        let fg_half_bits = (gfx3.len() / 2) * 8;
        let mut fg_y = [0usize; 16];
        for (y, slot) in fg_y.iter_mut().enumerate() {
            *slot = y * 16;
        }
        let fg_tiles = decode_gfx_layout(
            &gfx3,
            16,
            16,
            fg_count,
            &[fg_half_bits + 4, fg_half_bits, 4, 0],
            &[0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267],
            &fg_y,
            512,
        );

        let (spr_tiles, spr_count) = decode_tigeroad_sprites(&spr_raw);

        let state = BioniccState {
            main_rom,
            audio_rom,
            mcu_rom,
            tx_tiles,
            tx_count,
            bg_tiles,
            bg_count,
            fg_tiles,
            fg_count,
            spr_tiles,
            spr_count,
            wram: vec![0; 0x4000],
            obj_bank: vec![0; 0x800],
            buffered_spr: vec![0; 0x280],
            tx_ram: vec![0; 0x800],
            fg_ram: vec![0; 0x2000],
            bg_ram: vec![0; 0x2000],
            pal_raw: vec![0; 1024],
            palette: vec![[0, 0, 0, 0xFF]; 1024],
            scroll: [0; 4],
            flip_screen: false,
            z80_ram: vec![0; 0x800],
            ym2151: Ym2151::new(),
            ym_cycle: 0,
            ym_buf: Vec::with_capacity(1024),
            render_audio_now: true,
            z80_nmi_pending: false,
            audiocpu_to_mcu: 0,
            mcu_to_audiocpu: 0,
            mcu_p1: 0,
            mcu_p3: 0xFF,
            mcu_int0: false,
            mcu_int1: false,
            m68k_halted: false,
            irq2: false,
            irq4: false,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8751),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            master_pixels: 0,
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }

    fn step_slice(&mut self, slice_pixels: u64) {
        self.master_pixels += slice_pixels;
        // The next slice's events fall just below its first cycle (`crate::frame`).
        let m68k_until = self.target_m68k(self.master_pixels) - 1;
        let z80_until = Self::target_z80(self.master_pixels);
        let mcu_until = Self::target_mcu(self.master_pixels);

        // Run the 68000 up to m68k_until unless halted by an active i8751 DMA handshake.
        if self.state.m68k_halted {
            self.m68k.set_cycles(m68k_until);
        } else {
            while self.m68k.cycles() < m68k_until {
                {
                    let mut bus = BioniccM68kBus(&mut self.state);
                    self.m68k.step(&mut bus);
                }
                if self.state.z80_nmi_pending {
                    self.state.z80_nmi_pending = false;
                    self.z80.nmi();
                }
                if self.state.m68k_halted {
                    // Align MCU to current wall time and halt 68000 for the rest of this slice.
                    self.m68k.set_cycles(m68k_until);
                    break;
                }
            }
        }

        // Advance i8751 protection MCU concurrently at its 6 MHz clock (500 kHz M-cycles).
        if self.mcu.cycles() < mcu_until {
            let mut mcu_bus = BioniccMcuBus(&mut self.state);
            self.mcu.run(&mut mcu_bus, mcu_until);
        }

        // Advance Z80 audio CPU.
        {
            let mut z80_bus = BioniccZ80Bus(&mut self.state);
            self.z80.run(&mut z80_bus, z80_until);
        }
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

    #[inline]
    fn target_mcu(px: u64) -> u64 {
        ((u128::from(px) * u128::from(MCU_MCYCLE_HZ)) / u128::from(PIXEL_CLOCK_HZ)) as u64
    }
}

impl ArcadeDriver for BioniccBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC68000 12 MHz + Z80 3.58 MHz + i8751 6 MHz + YM2151 (256x224)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();

        // The frame starts at VBLANK (line 240); no interrupt is raised at power on.
        for i in 0..SCANLINES_PER_FRAME {
            let line = (VBLANK_LINE + i) % SCANLINES_PER_FRAME;
            if line == 128 {
                self.state.irq4 = true;
                self.m68k.invalidate_irq_cache();
            } else if line == VBLANK_LINE && self.master_pixels > 0 {
                self.state.irq2 = true;
                self.m68k.invalidate_irq_cache();
            }

            // Step 68000, i8751 MCU, and Z80 in tight 96-pixel (16 us) interleaved slices
            // so the i8751 services INT0 DMA and returns via RETI cleanly while 68000 is halted.
            const SLICES_PER_LINE: u64 = 4;
            const SLICE_PIXELS: u64 = PIXELS_PER_LINE / SLICES_PER_LINE;
            for _ in 0..SLICES_PER_LINE {
                self.step_slice(SLICE_PIXELS);
            }
        }
        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        // Catch up YM2151 to end of frame.
        let z80_end = self.z80.cycles();
        self.state.catch_up_ym2151(z80_end);

        let num = u128::from(FRAME_PIXELS) * u128::from(DEFAULT_SAMPLE_RATE)
            + u128::from(self.audio_sample_rem);
        let out_frames = (num / u128::from(PIXEL_CLOCK_HZ)) as usize;
        self.audio_sample_rem = (num % u128::from(PIXEL_CLOCK_HZ)) as u64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.ym_buf,
                route(0.60 * 2.0, YM2151),
            );
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = BioniccM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.z80 = crate::z80::power_on();
        self.mcu = Mcs51Cpu::new(Mcs51Model::I8751);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
        self.master_pixels = 0;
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
        io.section(*b"BION", 1, |io, _| {
            self.frame_count.state(io);
            self.master_pixels.state(io);
            self.audio_sample_rem.state(io);
            self.m68k.state(io);
            self.z80.state(io);
            self.mcu.state(io);
            self.state.wram.state(io);
            self.state.obj_bank.state(io);
            self.state.buffered_spr.state(io);
            self.state.tx_ram.state(io);
            self.state.fg_ram.state(io);
            self.state.bg_ram.state(io);
            self.state.pal_raw.state(io);
            if io.loading() {
                for (dst, &raw) in self.state.palette.iter_mut().zip(self.state.pal_raw.iter()) {
                    *dst = decode_bionicc_rgb4i(raw);
                }
            }
            self.state.scroll.state(io);
            self.state.flip_screen.state(io);
            self.state.z80_ram.state(io);
            self.state.ym2151.state(io);
            self.state.ym_cycle.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.audiocpu_to_mcu.state(io);
            self.state.mcu_to_audiocpu.state(io);
            self.state.mcu_p1.state(io);
            self.state.mcu_p3.state(io);
            self.state.mcu_int0.state(io);
            self.state.mcu_int1.state(io);
            self.state.m68k_halted.state(io);
            self.state.irq2.state(io);
            self.state.irq4.state(io);
            self.mixer.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_rom::{Orientation, RomRegionDesc, ScreenSpec};

    static TEST_BIONICC_DESC: RomSetDesc = RomSetDesc {
        shortname: "bionicc_test",
        parent: None,
        bios: None,
        description: "Synthetic Bionic Commando Test Board",
        year: "1987",
        manufacturer: "Capcom",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: SCREEN_W,
            height: SCREEN_H,
            refresh_hz: 60.096,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: &[] as &[RomRegionDesc],
    };

    fn make_synthetic_board(
        main_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        mcu_rom: Vec<u8>,
    ) -> BioniccBoard {
        let state = BioniccState {
            main_rom,
            audio_rom,
            mcu_rom,
            tx_tiles: Vec::new(),
            tx_count: 0,
            bg_tiles: Vec::new(),
            bg_count: 0,
            fg_tiles: Vec::new(),
            fg_count: 0,
            spr_tiles: Vec::new(),
            spr_count: 0,
            wram: vec![0; 0x4000],
            obj_bank: vec![0; 0x800],
            buffered_spr: vec![0; 0x280],
            tx_ram: vec![0; 0x800],
            fg_ram: vec![0; 0x2000],
            bg_ram: vec![0; 0x2000],
            pal_raw: vec![0; 1024],
            palette: vec![[0, 0, 0, 0xFF]; 1024],
            scroll: [0; 4],
            flip_screen: false,
            z80_ram: vec![0; 0x800],
            ym2151: Ym2151::new(),
            ym_cycle: 0,
            ym_buf: Vec::with_capacity(1024),
            render_audio_now: true,
            z80_nmi_pending: false,
            audiocpu_to_mcu: 0,
            mcu_to_audiocpu: 0,
            mcu_p1: 0,
            mcu_p3: 0xFF,
            mcu_int0: false,
            mcu_int1: false,
            m68k_halted: false,
            irq2: false,
            irq4: false,
            input: FrameInput::default(),
            cfg: DriverConfig::default(),
        };
        let mut board = BioniccBoard {
            desc: &TEST_BIONICC_DESC,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8751),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            master_pixels: 0,
            audio_sample_rem: 0,
            cpu_speed_percent: 100,
        };
        board.reset();
        board
    }

    #[test]
    fn mcu_consecutive_dma_handshakes_z80_nmi_ym2151_and_reset() {
        // 68000 program: wait for i8751 init, trigger two consecutive DMA handshakes (0xE801A),
        // then pulse Z80 NMI (0xE4002) and halt in a loop.
        let mut main_rom = vec![0u8; 0x40000];
        let emit_be32 = |buf: &mut [u8], addr: usize, val: u32| {
            buf[addr..addr + 4].copy_from_slice(&val.to_be_bytes());
        };
        let emit_be16 = |buf: &mut [u8], addr: usize, val: u16| {
            buf[addr..addr + 2].copy_from_slice(&val.to_be_bytes());
        };
        emit_be32(&mut main_rom, 0x0000, 0x000F_FF00);
        emit_be32(&mut main_rom, 0x0004, 0x0000_0100);
        let mut pc = 0x0100usize;
        // Delay loop so i8751 enables INT0 before first DMA.
        emit_be16(&mut main_rom, pc, 0x303C); // MOVE.W #$0100, D0
        pc += 2;
        emit_be16(&mut main_rom, pc, 0x0100);
        pc += 2;
        emit_be16(&mut main_rom, pc, 0x51C8); // DBRA D0, -2
        pc += 2;
        emit_be16(&mut main_rom, pc, 0xFFFE);
        pc += 2;
        // Two back-to-back DMA triggers (regression check: MCU must finish SETB P3.0/CLR IE0/RETI).
        for _ in 0..2 {
            emit_be16(&mut main_rom, pc, 0x33FC); // MOVE.W #$0000, $000E801A.L
            pc += 2;
            emit_be16(&mut main_rom, pc, 0x0000);
            pc += 2;
            emit_be32(&mut main_rom, pc, 0x000E_801A);
            pc += 4;
            // Short gap (still well within a scanline) before next DMA.
            emit_be16(&mut main_rom, pc, 0x303C); // MOVE.W #$0020, D0
            pc += 2;
            emit_be16(&mut main_rom, pc, 0x0020);
            pc += 2;
            emit_be16(&mut main_rom, pc, 0x51C8); // DBRA D0, -2
            pc += 2;
            emit_be16(&mut main_rom, pc, 0xFFFE);
            pc += 2;
        }
        // Pulse Z80 NMI via 0xE4002.
        emit_be16(&mut main_rom, pc, 0x13FC); // MOVE.B #$00, $000E4002.L
        pc += 2;
        emit_be16(&mut main_rom, pc, 0x0000);
        pc += 2;
        emit_be32(&mut main_rom, pc, 0x000E_4002);
        pc += 4;
        emit_be16(&mut main_rom, pc, 0x60FE); // BRA.S $

        // i8751 program matching real firmware INT0 ISR tail (CLR P3.0 -> SETB P3.0 -> CLR IE0 -> SETB EA -> RETI).
        let mut mcu_rom = vec![0u8; 0x1000];
        mcu_rom[0x0000..0x0003].copy_from_slice(&[0x02, 0x01, 0x00]); // LJMP 0x0100
        mcu_rom[0x0003..0x0006].copy_from_slice(&[0x02, 0x02, 0x00]); // LJMP 0x0200 (INT0)
        mcu_rom[0x0100..0x010B].copy_from_slice(&[
            0x75, 0x30, 0x00, // MOV 0x30, #0
            0x75, 0x88, 0x05, // MOV TCON, #0x05 (IT0=1, IT1=1)
            0x75, 0xA8, 0x85, // MOV IE, #0x85 (EA|EX1|EX0)
            0x80, 0xFE, // SJMP $
        ]);
        let mcu_isr: &[u8] = &[
            0xC2, 0xAF, // CLR EA
            0xC2, 0xB5, // CLR P3.5 (DMA on)
            0x05, 0x30, // INC 0x30
            0xE5, 0x30, // MOV A, 0x30
            0x90, 0x07, 0x00, // MOV DPTR, #0x0700 (-> m68k 0xFFE01 = wram[0x3E01])
            0xF0, // MOVX @DPTR, A
            0xF5, 0x90, // MOV P1, A
            0xC2, 0xB6, // CLR P3.6 (latch mcu_to_audiocpu)
            0xD2, 0xB6, // SETB P3.6
            0xD2, 0xB5, // SETB P3.5 (DMA off)
            0xC2, 0xB0, // CLR P3.0 (ack INT0 & resume 68000)
            0xD2, 0xB0, // SETB P3.0
            0xC2, 0x89, // CLR IE0
            0xD2, 0xAF, // SETB EA
            0x32, // RETI
        ];
        mcu_rom[0x0200..0x0200 + mcu_isr.len()].copy_from_slice(mcu_isr);

        // Z80 program: on NMI, copy 0xA000 (mcu_to_audiocpu) to 0xC000 and key-on YM2151 ch0.
        let mut audio_rom = vec![0u8; 0x8000];
        audio_rom[0x0000..0x0005].copy_from_slice(&[0x31, 0xF0, 0xC7, 0x18, 0xFE]);
        let mut zpc = 0x0066usize;
        let nmi_head = [
            0x3A, 0x00, 0xA0, // LD A, (0xA000)
            0x32, 0x00, 0xC0, // LD (0xC000), A
        ];
        audio_rom[zpc..zpc + nmi_head.len()].copy_from_slice(&nmi_head);
        zpc += nmi_head.len();
        let ym_seq: [(u8, u8); 9] = [
            (0x20, 0xC7),
            (0x28, 0x4A),
            (0x40, 0x01),
            (0x60, 0x00),
            (0x80, 0x1F),
            (0xA0, 0x00),
            (0xC0, 0x00),
            (0xE0, 0x0F),
            (0x08, 0x08),
        ];
        for (reg, val) in ym_seq {
            let chunk = [0x3E, reg, 0x32, 0x00, 0x80, 0x3E, val, 0x32, 0x01, 0x80];
            audio_rom[zpc..zpc + chunk.len()].copy_from_slice(&chunk);
            zpc += chunk.len();
        }
        audio_rom[zpc..zpc + 2].copy_from_slice(&[0xED, 0x45]); // RETN

        let mut board = make_synthetic_board(main_rom, audio_rom, mcu_rom);
        let input = FrameInput::default();
        board.step_frame(&input, false, true);
        board.step_frame(&input, false, true);

        // Both consecutive MCU DMAs must have completed without deadlocking INT0.
        assert!(!board.state.m68k_halted);
        assert!(!board.state.mcu_int0);
        assert_eq!(board.state.wram[0x3E01], 2);
        assert_eq!(board.state.mcu_to_audiocpu, 2);
        assert_eq!(board.state.z80_ram[0], 2);
        let peak = board.audio_samples().iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 0, "expected active YM2151 audio after MCU -> Z80 NMI handshake");

        // Verify reset() cleanly zeroes all three CPU cycle counters and reproduces identical state.
        let audio_run1 = board.audio_samples().to_vec();
        board.reset();
        assert_eq!((board.z80.cycles(), board.mcu.cycles()), (0, 0));
        assert!(board.m68k.cycles() <= 200);
        board.step_frame(&input, false, true);
        board.step_frame(&input, false, true);
        assert_eq!(board.state.wram[0x3E01], 2);
        assert_eq!(board.audio_samples(), audio_run1.as_slice());

        // Verify savestate round-trip determinism.
        let mut save_io = StateIo::save();
        board.state(&mut save_io);
        let snap = save_io.into_bytes();
        board.step_frame(&input, false, true);
        let next_audio = board.audio_samples().to_vec();

        let mut load_io = StateIo::load(snap);
        board.state(&mut load_io);
        assert!(load_io.failed().is_none());
        board.step_frame(&input, false, true);
        assert_eq!(board.audio_samples(), next_audio.as_slice());
    }
}
