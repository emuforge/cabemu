//! Comad Super Duck (`supduck`) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/capcom/supduck.cpp`, `src/mame/capcom/tigeroad_spr.cpp`, BSD-3-Clause,
//! copyright David Haywood).
//!
//! - Main CPU: Motorola 68000 at 8.0 MHz, VBlank IPL 2 interrupt.
//! - Sound CPU: Z80 at 2.0 MHz (`8 MHz / 4`), IRQ on soundlatch write, OKI MSM6295 at 1.0 MHz
//!   (Pin 7 high, static 128 KiB low half + 4x 128 KiB banked upper half).
//! - Video: 256x224 (`384x262` @ `59.6374 Hz`), 32x32 8x8 2bpp text tilemap, dual 128x64
//!   32x32 4bpp scrolling BG/FG tilemaps, Tiger Road 16x16 4bpp buffered sprites, 1024-entry
//!   `xRGBRRRRGGGGBBBB_bit4` palette RAM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DecodedGfx, GfxLayout, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Super Duck hardware.
pub const DRIVER_ID: &str = "supduck";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const MAIN_CLOCK_HZ: u64 = 8_000_000;
const AUDIO_CLOCK_HZ: u64 = 2_000_000;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);

/// Decodes MAME `xRGBRRRRGGGGBBBB_bit4` 16-bit palette word into RGB888.
#[inline]
fn decode_rgb_bit4(w: u16) -> (u8, u8, u8) {
    let r5 = (((w >> 8) & 0x0F) << 1) | ((w >> 14) & 1);
    let g5 = (((w >> 4) & 0x0F) << 1) | ((w >> 13) & 1);
    let b5 = ((w & 0x0F) << 1) | ((w >> 12) & 1);
    let r = ((r5 << 3) | (r5 >> 2)) as u8;
    let g = ((g5 << 3) | (g5 >> 2)) as u8;
    let b = ((b5 << 3) | (b5 >> 2)) as u8;
    (r, g, b)
}

#[inline]
fn tilemap_scan(col: usize, row: usize) -> usize {
    let pagesize = 8 * 8;
    let mut off = ((col & !7) / 8) * pagesize;
    off += ((row ^ 0x3F) & 7) * 8;
    off += col & 7;
    off &= 0x3FF;
    off += (((row ^ 0x3F) & !7) / 8) * 0x400;
    off
}

struct SupduckMainBus<'a> {
    drv: &'a mut SupduckDriver,
    input: &'a FrameInput,
    in_vblank: bool,
}

impl SupduckMainBus<'_> {
    fn read_p1_p2(&self) -> u16 {
        let mut v = 0xFFFFu16;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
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
        if p1.has(ArcadePad::BTN4) {
            v &= !0x0080;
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
        if p2.has(ArcadePad::BTN4) {
            v &= !0x8000;
        }
        v
    }

    fn read_system(&self) -> u16 {
        let mut v = 0xFFFFu16;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if p1.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0200;
        }
        if self.in_vblank {
            v &= !0x0400;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x2000;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x4000;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x8000;
        }
        v
    }

    fn read_dsw(&self) -> u16 {
        let mut v = self.drv.dsw;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x8000;
        }
        v
    }
}

impl M68kBus for SupduckMainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x03FFFF => self.drv.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0xFE0000..=0xFE1FFF => self.drv.spr_ram[(a - 0xFE0000) as usize],
            0xFE4000..=0xFE4005 => {
                let w = self.read_word(a & !1, _at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xFEC000..=0xFECFFF => self.drv.text_ram[(a - 0xFEC000) as usize],
            0xFF0000..=0xFF3FFF => self.drv.back_ram[(a - 0xFF0000) as usize],
            0xFF4000..=0xFF7FFF => self.drv.fore_ram[(a - 0xFF4000) as usize],
            0xFF8000..=0xFF87FF => self.drv.pal_ram[(a - 0xFF8000) as usize],
            0xFFC000..=0xFFFFFF => self.drv.work_ram[(a - 0xFFC000) as usize],
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0xFE4000 => self.read_p1_p2(),
            0xFE4002 => self.read_system(),
            0xFE4004 => self.read_dsw(),
            _ => {
                let hi = self.read_byte(a, at);
                let lo = self.read_byte(a + 1, at);
                u16::from_be_bytes([hi, lo])
            }
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0xFE0000..=0xFE1FFF => self.drv.spr_ram[(a - 0xFE0000) as usize] = val,
            0xFE4002 => {
                self.drv.soundlatch = val;
                self.drv.sound_irq_pending = true;
            }
            0xFE8000..=0xFE8007 => {
                let idx = ((a - 0xFE8000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.drv.scroll[idx] = (self.drv.scroll[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.drv.scroll[idx] = (self.drv.scroll[idx] & 0xFF00) | u16::from(val);
                }
            }
            0xFEC000..=0xFECFFF => self.drv.text_ram[(a - 0xFEC000) as usize] = val,
            0xFF0000..=0xFF3FFF => self.drv.back_ram[(a - 0xFF0000) as usize] = val,
            0xFF4000..=0xFF7FFF => self.drv.fore_ram[(a - 0xFF4000) as usize] = val,
            0xFF8000..=0xFF87FF => {
                let off = (a - 0xFF8000) as usize;
                self.drv.pal_ram[off] = val;
                let pair = off & !1;
                let w = u16::from_be_bytes([self.drv.pal_ram[pair], self.drv.pal_ram[pair + 1]]);
                let (r, g, b) = decode_rgb_bit4(w);
                self.drv.palette.set_rgb(pair >> 1, r, g, b);
            }
            0xFFC000..=0xFFFFFF => self.drv.work_ram[(a - 0xFFC000) as usize] = val,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        let [hi, lo] = val.to_be_bytes();
        match a {
            0xFE4002 => {
                self.drv.soundlatch = hi;
                self.drv.sound_irq_pending = true;
            }
            0xFE8000..=0xFE8006 => {
                let idx = ((a - 0xFE8000) >> 1) as usize;
                self.drv.scroll[idx] = val;
            }
            _ => {
                self.write_byte(a, hi, at);
                self.write_byte(a + 1, lo, at);
            }
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.drv.main_irq_pending { 2 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.drv.main_irq_pending = false;
        None
    }
}

struct SupduckSoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    oki: &'a mut Oki6295,
    oki_window: &'a mut [u8; 0x40000],
    oki_bank_rom: &'a [u8],
    oki_bank: &'a mut u8,
    soundlatch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for SupduckSoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.ram[usize::from(addr & 0x7FF)],
            0x9800 => self.oki.read_status(),
            0xA000 => {
                *self.irq_pending = false;
                self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.ram[usize::from(addr & 0x7FF)] = val,
            0x9000 => {
                let bank = val & 3;
                *self.oki_bank = bank;
                let base = usize::from(bank) * 0x20000;
                if base + 0x20000 <= self.oki_bank_rom.len() {
                    self.oki_window[0x20000..0x40000]
                        .copy_from_slice(&self.oki_bank_rom[base..base + 0x20000]);
                }
            }
            0x9800 => self.oki.write(val, self.oki_window),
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Super Duck arcade board driver.
pub struct SupduckDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_bank_rom: Vec<u8>,
    chars_gfx: DecodedGfx,
    fg_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    main_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    work_ram: [u8; 0x4000],
    audio_ram: [u8; 0x800],
    text_ram: [u8; 0x1000],
    back_ram: [u8; 0x4000],
    fore_ram: [u8; 0x4000],
    spr_ram: [u8; 0x2000],
    spr_buf: [u8; 0x2000],
    pal_ram: [u8; 0x800],
    palette: Palette,

    scroll: [u16; 4],
    soundlatch: u8,
    main_irq_pending: bool,
    sound_irq_pending: bool,
    oki_bank: u8,
    oki_window: Box<[u8; 0x40000]>,

    oki: Oki6295,
    oki_clock_accum: u64,
    oki_buf: Vec<i16>,
    sample_frac: u64,
    mixer: AudioMixer,
    fb: Framebuffer,

    dsw: u16,
    cpu_speed_percent: u32,
}

impl SupduckDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let oki_static = rom_set.region("oki").unwrap_or(&[]);
        let oki_bank_rom = rom_set.region("okibank").unwrap_or(&[]).to_vec();

        let mut oki_window = Box::new([0u8; 0x40000]);
        let static_len = oki_static.len().min(0x20000);
        oki_window[..static_len].copy_from_slice(&oki_static[..static_len]);
        let bank_len = oki_bank_rom.len().min(0x20000);
        oki_window[0x20000..0x20000 + bank_len].copy_from_slice(&oki_bank_rom[..bank_len]);

        let chars_rom = rom_set.region("chars").unwrap_or(&[]);
        let chars_layout = GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &[4, 0],
            x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11],
            y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112],
            char_increment: 128,
        };
        let chars_gfx = DecodedGfx::decode_count(chars_rom, &chars_layout, chars_rom.len() / 16);

        let decode_32x32 = |rom: &[u8]| {
            let half = (rom.len() * 8) / 2;
            let mut xoff = [0usize; 32];
            for q in 0..4 {
                let base = q * 32 * 16;
                for i in 0..4 {
                    xoff[q * 8 + i] = base + i;
                    xoff[q * 8 + 4 + i] = base + 8 + i;
                }
            }
            let mut yoff = [0usize; 32];
            for (y, slot) in yoff.iter_mut().enumerate() {
                *slot = y * 16;
            }
            let layout = GfxLayout {
                width: 32,
                height: 32,
                plane_offsets: &[half + 4, half, 4, 0],
                x_offsets: &xoff,
                y_offsets: &yoff,
                char_increment: 256 * 8,
            };
            DecodedGfx::decode_count(rom, &layout, rom.len() / 512)
        };
        let fg_gfx = decode_32x32(rom_set.region("fgtiles").unwrap_or(&[]));
        let bg_gfx = decode_32x32(rom_set.region("bgtiles").unwrap_or(&[]));

        let spr_rom = rom_set.region("spritegen").unwrap_or(&[]);
        let spr_layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &[0, 8, 16, 24],
            x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 512, 513, 514, 515, 516, 517, 518, 519],
            y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
            char_increment: 1024,
        };
        let spr_gfx = DecodedGfx::decode_count(spr_rom, &spr_layout, spr_rom.len() / 128);

        let mut drv = Self {
            desc: rom_set.desc,
            main_rom,
            audio_rom,
            oki_bank_rom,
            chars_gfx,
            fg_gfx,
            bg_gfx,
            spr_gfx,
            main_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            work_ram: [0; 0x4000],
            audio_ram: [0; 0x800],
            text_ram: [0; 0x1000],
            back_ram: [0; 0x4000],
            fore_ram: [0; 0x4000],
            spr_ram: [0; 0x2000],
            spr_buf: [0; 0x2000],
            pal_ram: [0; 0x800],
            palette: Palette::new(1024),
            scroll: [0; 4],
            soundlatch: 0,
            main_irq_pending: false,
            sound_irq_pending: false,
            oki_bank: 0,
            oki_window,
            oki: Oki6295::new(true),
            oki_clock_accum: 0,
            oki_buf: Vec::with_capacity(256),
            sample_frac: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            dsw: 0xFFBF,
            cpu_speed_percent: config.cpu_speed_percent,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn rebuild_palette(&mut self) {
        for i in 0..1024 {
            let w = u16::from_be_bytes([self.pal_ram[i * 2], self.pal_ram[i * 2 + 1]]);
            let (r, g, b) = decode_rgb_bit4(w);
            self.palette.set_rgb(i, r, g, b);
        }
    }

    fn draw_big_layer(&mut self, is_fore: bool) {
        let sx = i32::from(if is_fore { self.scroll[2] } else { self.scroll[0] });
        let raw_sy = i32::from(if is_fore { self.scroll[3] } else { self.scroll[1] });
        let sy = -raw_sy - 256;
        let pal_offset = if is_fore { 0usize } else { 256usize };
        let trans = if is_fore { Some(15u8) } else { None };
        let prio = if is_fore { 2u8 } else { 1u8 };

        let map_w = 128i32 * 32;
        let map_h = 64i32 * 32;
        let base_x = sx.rem_euclid(map_w);
        let base_y = (sy + 16).rem_euclid(map_h);

        let start_col = (base_x / 32) as usize;
        let start_row = (base_y / 32) as usize;
        let off_x = -(base_x % 32);
        let off_y = -(base_y % 32);

        for dr in 0..9usize {
            let row = (start_row + dr) & 63;
            let dy = off_y + (dr as i32) * 32;
            for dc in 0..10usize {
                let col = (start_col + dc) & 127;
                let dx = off_x + (dc as i32) * 32;
                let tidx = tilemap_scan(col, row);
                let ram = if is_fore { &self.fore_ram } else { &self.back_ram };
                let word = u16::from_be_bytes([ram[tidx * 2], ram[tidx * 2 + 1]]);
                let mut code = usize::from(word & 0xFF);
                if (word & 0x4000) != 0 {
                    code |= 0x100;
                }
                if (word & 0x8000) != 0 {
                    code |= 0x200;
                }
                let color = usize::from((word >> 8) & 0x0F);
                let fx = (word & 0x2000) != 0;
                let fy = (word & 0x1000) != 0;
                let gfx = if is_fore { &self.fg_gfx } else { &self.bg_gfx };
                let pixels = gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    32,
                    32,
                    pixels,
                    &self.palette,
                    pal_offset + color * 16,
                    trans,
                    fx,
                    fy,
                    prio,
                );
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.draw_big_layer(false);
        self.draw_big_layer(true);

        // Buffered Tiger Road sprites (rev_y = true, color_base = 512)
        let mut off = self.spr_buf.len() - 8;
        loop {
            let tile = usize::from(u16::from_be_bytes([self.spr_buf[off], self.spr_buf[off + 1]]));
            let attr = u16::from_be_bytes([self.spr_buf[off + 2], self.spr_buf[off + 3]]);
            let raw_y = u16::from_be_bytes([self.spr_buf[off + 4], self.spr_buf[off + 5]]) & 0x1FF;
            let raw_x = u16::from_be_bytes([self.spr_buf[off + 6], self.spr_buf[off + 7]]) & 0x1FF;
            let mut sy =
                if (raw_y & 0x100) != 0 { i32::from(raw_y) - 512 } else { i32::from(raw_y) };
            let sx = if (raw_x & 0x100) != 0 { i32::from(raw_x) - 512 } else { i32::from(raw_x) };
            sy = 240 - sy;
            let fx = (attr & 0x02) != 0;
            let fy = (attr & 0x01) != 0;
            let color = usize::from((attr >> 2) & 0x0F);
            let dy = sy - 16;
            if sx > -16 && sx < SCREEN_W as i32 && dy > -16 && dy < SCREEN_H as i32 {
                let pixels = self.spr_gfx.tile(tile);
                self.fb.blit_indexed(
                    sx,
                    dy,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    512 + color * 16,
                    Some(15),
                    fx,
                    fy,
                    3,
                );
            }
            if off == 0 {
                break;
            }
            off -= 8;
        }

        // 32x32 8x8 text layer (visible y = 16..240)
        for row in 2..30usize {
            let dy = ((row - 2) * 8) as i32;
            for col in 0..32usize {
                let dx = (col * 8) as i32;
                let idx = row * 32 + col;
                let word = u16::from_be_bytes([self.text_ram[idx * 2], self.text_ram[idx * 2 + 1]]);
                let attr = (word >> 8) as u8;
                let code = usize::from(word & 0xFF)
                    + (usize::from(attr & 0xC0) << 2)
                    + (usize::from(attr & 0x20) << 5);
                let color = usize::from(attr & 0x0F);
                let fy = (attr & 0x10) != 0;
                let pixels = self.chars_gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    768 + color * 4,
                    Some(3),
                    false,
                    fy,
                    4,
                );
            }
        }
    }
}

impl ArcadeDriver for SupduckDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 8MHz + Z80 2MHz + OKI6295 1MHz (Super Duck)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let base_cycles = ((MAIN_CLOCK_HZ as f64) / REFRESH_HZ).round() as u64;
        let frame_cycles = scale_cycles(base_cycles, self.cpu_speed_percent);
        let active_cycles = (frame_cycles * 224) / 262;
        let vblank_cycles = frame_cycles - active_cycles;

        let target_active = self.main_cpu.cycles().saturating_add(active_cycles);
        {
            let mut cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
            let mut bus = SupduckMainBus { drv: self, input, in_vblank: false };
            cpu.run(&mut bus, target_active);
            self.main_cpu = cpu;
        }

        // VBlank: buffer sprite RAM and assert IPL 2
        self.spr_buf.copy_from_slice(&self.spr_ram);
        self.main_irq_pending = true;
        let target_end = self.main_cpu.cycles().saturating_add(vblank_cycles);
        {
            let mut cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
            let mut bus = SupduckMainBus { drv: self, input, in_vblank: true };
            cpu.run(&mut bus, target_end);
            self.main_cpu = cpu;
        }

        // Audio Z80
        let acycles = ((AUDIO_CLOCK_HZ as f64) / REFRESH_HZ).round() as u64;
        let atarget = self.audio_cpu.cycles().saturating_add(acycles);
        {
            let mut acpu = std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
            let mut abus = SupduckSoundBus {
                rom: &self.audio_rom,
                ram: &mut self.audio_ram,
                oki: &mut self.oki,
                oki_window: &mut self.oki_window,
                oki_bank_rom: &self.oki_bank_rom,
                oki_bank: &mut self.oki_bank,
                soundlatch: self.soundlatch,
                irq_pending: &mut self.sound_irq_pending,
            };
            acpu.run(&mut abus, atarget);
            self.audio_cpu = acpu;
        }

        // OKI6295 audio
        let hz_milli = (REFRESH_HZ * 1000.0).round() as u64;
        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / hz_milli) as usize).max(1);
        self.sample_frac %= hz_milli;
        self.mixer.begin_frame(out_frames);

        self.oki_buf.clear();
        self.oki_clock_accum += OKI_CLOCK_HZ * 1000;
        let oki_div = 132 * hz_milli;
        let oki_samples = (self.oki_clock_accum / oki_div) as usize;
        self.oki_clock_accum %= oki_div;
        for _ in 0..oki_samples {
            let s = self.oki.step_sample(&*self.oki_window);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
        if render_audio && !self.oki_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_video();
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.audio_ram.fill(0);
        self.text_ram.fill(0);
        self.back_ram.fill(0);
        self.fore_ram.fill(0);
        self.spr_ram.fill(0);
        self.spr_buf.fill(0);
        self.pal_ram.fill(0);
        self.palette = Palette::new(1024);
        self.scroll = [0; 4];
        self.soundlatch = 0;
        self.main_irq_pending = false;
        self.sound_irq_pending = false;
        self.oki_bank = 0;
        self.oki.reset();
        self.oki_clock_accum = 0;
        self.sample_frac = 0;
        self.mixer.reset();
        self.audio_cpu.reset();
        let dummy = FrameInput::default();
        let mut cpu = M68kCpu::new();
        {
            let mut bus = SupduckMainBus { drv: self, input: &dummy, in_vblank: false };
            cpu.reset(&mut bus);
        }
        self.main_cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        let lo = if config.dip_a != 0 { config.dip_a } else { 0xBF };
        let hi = if config.dip_b != 0 { config.dip_b } else { 0xFF };
        self.dsw = u16::from_be_bytes([hi, lo]);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SDUK", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.work_ram.state(io);
            self.audio_ram.state(io);
            self.text_ram.state(io);
            self.back_ram.state(io);
            self.fore_ram.state(io);
            self.spr_ram.state(io);
            self.spr_buf.state(io);
            self.pal_ram.state(io);
            self.scroll.state(io);
            self.soundlatch.state(io);
            self.main_irq_pending.state(io);
            self.sound_irq_pending.state(io);
            self.oki_bank.state(io);
            self.oki.state(io);
            self.oki_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.rebuild_palette();
                let base = usize::from(self.oki_bank & 3) * 0x20000;
                if base + 0x20000 <= self.oki_bank_rom.len() {
                    self.oki_window[0x20000..0x40000]
                        .copy_from_slice(&self.oki_bank_rom[base..base + 0x20000]);
                }
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Super Duck board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SupduckDriver::new(rom_set, config)?))
}
