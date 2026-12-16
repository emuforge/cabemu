//! Capcom 1943: The Battle of Midway / 1943 Kai / 1943 Mark II (1987) arcade hardware driver.
//!
//! Hardware architecture (derived from audited MAME `mame0289` BSD-3-Clause
//! `src/mame/capcom/1943.cpp`, `1943.h`, and `1943_v.cpp`, copyright Paul Leaman):
//! - Main CPU: Zilog Z80 at 6.000 MHz (`24 MHz / 4`), 32 KiB fixed ROM + 8x 16 KiB banked ROM,
//!   2 interrupts per frame at scanlines 144 and 240.
//! - Protection MCU (official sets): Intel C8751H-88 (MCS-51) at 3.000 MHz (`24 MHz / 8`),
//!   connected via 74LS374 latches on ports P0/P2/P3 and VBlank on INT1.
//! - Sound CPU: Zilog Z80 at 3.000 MHz (`24 MHz / 8`) driving dual Yamaha YM2203 (OPN)
//!   chips at 1.500 MHz (`24 MHz / 16`), 4 IRQs per frame via `OpnSoundBoard`.
//! - Video: 256x224 visible (`y = 16..240` of 256x256, vertical Rotate270, 59.6374 Hz):
//!   - Back scrolling 32x32 4bpp ROM tilemap (`bg2`, `tilerom[0x8000..]`, X scroll only).
//!   - Front scrolling 32x32 4bpp ROM tilemap (`bg1`, `tilerom[0x0000..]`, indirect color `0x0F` transparent).
//!   - 16x16 4bpp buffered sprites (`0xF000..=0xFFFF`, 32-byte stride, per-pixel BG1 priority via PROM bit 3).
//!   - 8x8 2bpp foreground character layer (`32x32` row-major, pen 0 transparent).
//!   - 256-color resistor-weighted RGB444 PROM palette with per-layer color lookup PROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{Framebuffer, Palette};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, GfxLayout, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Capcom 1943 hardware.
pub const DRIVER_ID: &str = "1943";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_LINES: u32 = 262;
const SOUND_CLOCK_HZ: u64 = 3_000_000;
const YM_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const MAIN_CYCLES_PER_FRAME: u64 = 100_608; // 6_000_000 / 59.63740458
const Z80_PER_MCU_CYCLE: u64 = 24; // (24 MHz / 4) / ((24 MHz / 8) / 12) = 24

const CHAR_PLANES: [usize; 2] = [4, 0];
const CHAR_X: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
const CHAR_Y: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];

const TILE_X: [usize; 32] = [
    0, 1, 2, 3, 8, 9, 10, 11, 512, 513, 514, 515, 520, 521, 522, 523, 1024, 1025, 1026, 1027, 1032,
    1033, 1034, 1035, 1536, 1537, 1538, 1539, 1544, 1545, 1546, 1547,
];
const TILE_Y: [usize; 32] = [
    0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 272, 288, 304,
    320, 336, 352, 368, 384, 400, 416, 432, 448, 464, 480, 496,
];

const SPRITE_X: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
const SPRITE_Y: [usize; 16] =
    [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];

#[inline]
fn resistor_4bit(v: u8) -> u8 {
    let b0 = v & 1;
    let b1 = (v >> 1) & 1;
    let b2 = (v >> 2) & 1;
    let b3 = (v >> 3) & 1;
    0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3
}

fn flip_fb_180(fb: &mut Framebuffer) {
    let rgba = fb.rgba_mut();
    let total_px = rgba.len() / 4;
    for i in 0..(total_px / 2) {
        let j = total_px - 1 - i;
        let a = i * 4;
        let b = j * 4;
        for c in 0..4 {
            rgba.swap(a + c, b + c);
        }
    }
}

struct C1943McuState {
    has_mcu: bool,
    rom: Vec<u8>,
    cpu: Mcs51Cpu,
    cpu_to_mcu: u8,
    mcu_to_cpu: u8,
    audiocpu_to_mcu: u8,
    mcu_to_audiocpu: u8,
    p0: u8,
    p2: u8,
    p3: u8,
    vpos: u8,
    in_vblank: bool,
}

struct C1943McuBus<'a> {
    rom: &'a [u8],
    cpu_to_mcu: u8,
    mcu_to_cpu: &'a mut u8,
    audiocpu_to_mcu: u8,
    mcu_to_audiocpu: &'a mut u8,
    p0: &'a mut u8,
    p2: &'a mut u8,
    p3: &'a mut u8,
    vpos: u8,
    in_vblank: bool,
}

impl Mcs51Bus for C1943McuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            0 => self.cpu_to_mcu,
            1 => self.vpos,
            2 => self.audiocpu_to_mcu,
            _ => latch,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            0 => *self.p0 = value,
            2 => *self.p2 = value,
            3 => {
                // Falling edge on P3.6 strobes P0 -> main CPU latch and P2 -> audio CPU latch.
                if (*self.p3 & 0x40) != 0 && (value & 0x40) == 0 {
                    *self.mcu_to_cpu = *self.p0;
                    *self.mcu_to_audiocpu = *self.p2;
                }
                *self.p3 = value;
            }
            _ => {}
        }
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.in_vblank
    }
}

impl C1943McuState {
    fn new(rom: Option<Vec<u8>>) -> Self {
        let has_mcu = rom.as_ref().is_some_and(|r| !r.is_empty());
        Self {
            has_mcu,
            rom: rom.unwrap_or_default(),
            cpu: Mcs51Cpu::new(Mcs51Model::I8751),
            cpu_to_mcu: 0,
            mcu_to_cpu: 0,
            audiocpu_to_mcu: 0,
            mcu_to_audiocpu: 0,
            p0: 0,
            p2: 0,
            p3: 0,
            vpos: 0,
            in_vblank: false,
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.cpu_to_mcu = 0;
        self.mcu_to_cpu = 0;
        self.audiocpu_to_mcu = 0;
        self.mcu_to_audiocpu = 0;
        self.p0 = 0;
        self.p2 = 0;
        self.p3 = 0;
        self.vpos = 0;
        self.in_vblank = false;
    }

    fn sync_to_z80(&mut self, z80_cycles: u64) {
        if !self.has_mcu {
            return;
        }
        let target = z80_cycles / Z80_PER_MCU_CYCLE;
        if target > self.cpu.cycles() {
            let mut bus = C1943McuBus {
                rom: &self.rom,
                cpu_to_mcu: self.cpu_to_mcu,
                mcu_to_cpu: &mut self.mcu_to_cpu,
                audiocpu_to_mcu: self.audiocpu_to_mcu,
                mcu_to_audiocpu: &mut self.mcu_to_audiocpu,
                p0: &mut self.p0,
                p2: &mut self.p2,
                p3: &mut self.p3,
                vpos: self.vpos,
                in_vblank: self.in_vblank,
            };
            self.cpu.run(&mut bus, target);
        }
    }
}

impl Stateful for C1943McuState {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"43MC", 1, |io, _| {
            self.cpu.state(io);
            self.cpu_to_mcu.state(io);
            self.mcu_to_cpu.state(io);
            self.audiocpu_to_mcu.state(io);
            self.mcu_to_audiocpu.state(io);
            self.p0.state(io);
            self.p2.state(io);
            self.p3.state(io);
            self.vpos.state(io);
            self.in_vblank.state(io);
        });
    }
}

struct C1943Bus<'a> {
    rom: &'a [u8],
    main_bank: &'a mut u8,
    videoram: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    scrollx: &'a mut [u8; 2],
    scrolly: &'a mut u8,
    bgscrollx: &'a mut [u8; 2],
    work_ram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x1000],
    sprite_buf: &'a mut [u8; 0x1000],
    char_on: &'a mut bool,
    bg1_on: &'a mut bool,
    bg2_on: &'a mut bool,
    obj_on: &'a mut bool,
    flip_screen: &'a mut bool,
    mcu: &'a mut C1943McuState,
    sound: &'a mut OpnSoundBoard,
    ports: [u8; 5],
    irq_pending: &'a mut bool,
}

impl Z80Bus for C1943Bus<'_> {
    fn read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = 0x10000
                    + usize::from(*self.main_bank & 0x07) * 0x4000
                    + usize::from(addr - 0x8000);
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000 => self.ports[0],
            0xC001 => self.ports[1],
            0xC002 => self.ports[2],
            0xC003 => self.ports[3],
            0xC004 => self.ports[4],
            0xC007 => {
                if self.mcu.has_mcu {
                    self.mcu.sync_to_z80(at);
                    self.mcu.mcu_to_cpu
                } else {
                    0x00
                }
            }
            0xD000..=0xD3FF => self.videoram[usize::from(addr & 0x3FF)],
            0xD400..=0xD7FF => self.colorram[usize::from(addr & 0x3FF)],
            0xD800..=0xD801 => self.scrollx[usize::from(addr - 0xD800)],
            0xD802 => *self.scrolly,
            0xD803..=0xD804 => self.bgscrollx[usize::from(addr - 0xD803)],
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
            0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xC800 => self.sound.write_latch(val),
            0xC804 => {
                *self.main_bank = (val & 0x1C) >> 2;
                self.sound.set_reset((val & 0x20) != 0);
                *self.flip_screen = (val & 0x40) != 0;
                *self.char_on = (val & 0x80) != 0;
            }
            0xC806 => self.sprite_buf.copy_from_slice(self.spriteram),
            0xC807 => {
                if self.mcu.has_mcu {
                    self.mcu.sync_to_z80(at);
                    self.mcu.cpu_to_mcu = val;
                }
            }
            0xD000..=0xD3FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0xD400..=0xD7FF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0xD800..=0xD801 => self.scrollx[usize::from(addr - 0xD800)] = val,
            0xD802 => *self.scrolly = val,
            0xD803..=0xD804 => self.bgscrollx[usize::from(addr - 0xD803)] = val,
            0xD806 => {
                *self.bg1_on = (val & 0x10) != 0;
                *self.bg2_on = (val & 0x20) != 0;
                *self.obj_on = (val & 0x40) != 0;
            }
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
            0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)] = val,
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

/// Emulated Capcom 1943 arcade board.
pub struct C1943Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    tilerom: Vec<u8>,
    chars: DecodedGfx,
    bg1_tiles: DecodedGfx,
    bg2_tiles: DecodedGfx,
    sprites: DecodedGfx,
    palette: Palette,
    char_clut: [u8; 0x80],
    bg1_clut: [u8; 0x100],
    bg2_clut: [u8; 0x100],
    sprite_clut: [u8; 0x100],
    sprite_prio_prom: [u8; 0x100],
    main_cpu: Z80Cpu,
    main_bank: u8,
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    scrollx: [u8; 2],
    scrolly: u8,
    bgscrollx: [u8; 2],
    work_ram: [u8; 0x1000],
    spriteram: [u8; 0x1000],
    sprite_buf: [u8; 0x1000],
    char_on: bool,
    bg1_on: bool,
    bg2_on: bool,
    obj_on: bool,
    flip_screen: bool,
    irq_pending: bool,
    mcu: C1943McuState,
    sound: OpnSoundBoard,
    fb: Framebuffer,
    pri_buf: Vec<u8>,
}

impl C1943Driver {
    fn build_ports(&self, input: &FrameInput, in_vblank: bool) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // SYSTEM (0xC000): active-low except bit 3 (VBLANK active-HIGH).
        let mut system = 0xF7u8;
        if p1.has(ArcadePad::START) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x02;
        }
        if in_vblank {
            system |= 0x08;
        }
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
            system &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x80;
        }

        // P1 (0xC001), active-low.
        let mut in_p1 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in_p1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in_p1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in_p1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            in_p1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in_p1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in_p1 &= !0x20;
        }

        // P2 (0xC002), active-low.
        let mut in_p2 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in_p2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in_p2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            in_p2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            in_p2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in_p2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in_p2 &= !0x20;
        }

        // DSWA (0xC003): default 0xF8 (Difficulty 8 Normal, 2C/2P, Flip Off, Screen Stop Off, Service Off).
        let mut dswa = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Easiest => 0x0F,
                Difficulty::Easy => 0x0C,
                Difficulty::Hard => 0x04,
                Difficulty::Hardest => 0x00,
                Difficulty::Default | Difficulty::Normal => 0x08,
            };
            0xF0 | diff
        };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dswa &= !0x80;
        }

        // DSWB (0xC004): default 0xFF (1C/1C Coin A, 1C/1C Coin B, Allow Continue Yes, Demo Sounds On).
        let dswb = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xFF
        };

        [system, in_p1, in_p2, dswa, dswb]
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.pri_buf.fill(0);

        let tilerom_len = self.tilerom.len();

        // 1. BG2 (back layer, 2048x8 of 32x32, X scroll only, tilerom[0x8000..]).
        if self.bg2_on && tilerom_len >= 0x10000 {
            let bg2_sx = i32::from(u16::from_le_bytes(self.bgscrollx));
            for vis_y in 0..SCREEN_H as i32 {
                let map_y = (vis_y + 16).rem_euclid(256);
                let tile_row = (map_y >> 5) as usize;
                let py_in_tile = (map_y & 31) as usize;
                let row_base = (vis_y as usize) * (SCREEN_W as usize);
                for vis_x in 0..SCREEN_W as i32 {
                    let map_x = (vis_x + bg2_sx).rem_euclid(65536);
                    let tile_col = (map_x >> 5) as usize;
                    let px_in_tile = (map_x & 31) as usize;

                    let offs = 0x8000 + (tile_col * 8 + tile_row) * 2;
                    let code = usize::from(self.tilerom[offs]);
                    let attr = self.tilerom[offs + 1];
                    let color = usize::from((attr & 0x3C) >> 2);
                    let flip_x = (attr & 0x40) != 0;
                    let flip_y = (attr & 0x80) != 0;

                    let sx = if flip_x { 31 - px_in_tile } else { px_in_tile };
                    let sy = if flip_y { 31 - py_in_tile } else { py_in_tile };
                    let pen = self.bg2_tiles.tile(code)[sy * 32 + sx];
                    let pal_idx = self.bg2_clut[color * 16 + usize::from(pen)];
                    self.fb.put_pixel_prio(vis_x, vis_y, self.palette.get(usize::from(pal_idx)), 1);
                    self.pri_buf[row_base + (vis_x as usize)] = 1;
                }
            }
        }

        // 2. BG1 (front background layer, 2048x8 of 32x32, X+Y scroll, indirect color 0x0F transparent).
        if self.bg1_on && tilerom_len >= 0x8000 {
            let bg1_sx = i32::from(u16::from_le_bytes(self.scrollx));
            let bg1_sy = i32::from(self.scrolly);
            for vis_y in 0..SCREEN_H as i32 {
                let map_y = (vis_y + 16 + bg1_sy).rem_euclid(256);
                let tile_row = (map_y >> 5) as usize;
                let py_in_tile = (map_y & 31) as usize;
                let row_base = (vis_y as usize) * (SCREEN_W as usize);
                for vis_x in 0..SCREEN_W as i32 {
                    let map_x = (vis_x + bg1_sx).rem_euclid(65536);
                    let tile_col = (map_x >> 5) as usize;
                    let px_in_tile = (map_x & 31) as usize;

                    let offs = (tile_col * 8 + tile_row) * 2;
                    let lo = self.tilerom[offs];
                    let attr = self.tilerom[offs + 1];
                    let code = usize::from(lo) | (usize::from(attr & 0x01) << 8);
                    let color = usize::from((attr & 0x3C) >> 2);
                    let flip_x = (attr & 0x40) != 0;
                    let flip_y = (attr & 0x80) != 0;

                    let sx = if flip_x { 31 - px_in_tile } else { px_in_tile };
                    let sy = if flip_y { 31 - py_in_tile } else { py_in_tile };
                    let pen = self.bg1_tiles.tile(code)[sy * 32 + sx];
                    let pal_idx = self.bg1_clut[color * 16 + usize::from(pen)];
                    if pal_idx == 0x0F {
                        continue;
                    }
                    self.fb.put_pixel_prio(vis_x, vis_y, self.palette.get(usize::from(pal_idx)), 2);
                    self.pri_buf[row_base + (vis_x as usize)] = 2;
                }
            }
        }

        // 3. Buffered sprites (forward order 0..0x1000, stride 32, exact _1943_drawgfx priority).
        if self.obj_on {
            for offs in (0..self.sprite_buf.len()).step_by(32) {
                let attr = self.sprite_buf[offs + 1];
                let code = usize::from(self.sprite_buf[offs]) + (usize::from(attr & 0xE0) << 3);
                let color = usize::from(attr & 0x0F);
                let sx = i32::from(self.sprite_buf[offs + 3]) - (i32::from(attr & 0x10) << 4);
                let sy = i32::from(self.sprite_buf[offs + 2]) - 16;

                let pixels = self.sprites.tile(code);
                for ty in 0..16usize {
                    let py = sy + ty as i32;
                    if !(0..SCREEN_H as i32).contains(&py) {
                        continue;
                    }
                    let row_base = (py as usize) * (SCREEN_W as usize);
                    let src_row = ty * 16;
                    for tx in 0..16usize {
                        let px = sx + tx as i32;
                        if !(0..SCREEN_W as i32).contains(&px) {
                            continue;
                        }
                        let p_idx = row_base + (px as usize);
                        if (self.pri_buf[p_idx] & 0x80) != 0 {
                            continue;
                        }
                        let pen = pixels[src_row + tx];
                        if pen == 0 {
                            continue;
                        }
                        let clut_idx = (color << 4) + usize::from(pen);
                        if (self.pri_buf[p_idx] & 2) == 0
                            || (self.sprite_prio_prom[clut_idx] & 0x08) == 0
                        {
                            let pal_idx = self.sprite_clut[clut_idx];
                            self.fb.put_pixel_prio(
                                px,
                                py,
                                self.palette.get(usize::from(pal_idx)),
                                3,
                            );
                        }
                        self.pri_buf[p_idx] = 0xFF;
                    }
                }
            }
        }

        // 4. Foreground 8x8 characters (32x32 row-major, pen 0 transparent).
        if self.char_on {
            for row in 2..30usize {
                let dst_y = (row as i32 - 2) * 8;
                for col in 0..32usize {
                    let idx = row * 32 + col;
                    let attr = self.colorram[idx];
                    let code = usize::from(self.videoram[idx]) + (usize::from(attr & 0xE0) << 3);
                    let color = usize::from(attr & 0x1F);
                    let pixels = self.chars.tile(code);
                    for ty in 0..8usize {
                        let py = dst_y + ty as i32;
                        let src_row = ty * 8;
                        for tx in 0..8usize {
                            let pen = pixels[src_row + tx];
                            if pen == 0 {
                                continue;
                            }
                            let pal_idx = self.char_clut[color * 4 + usize::from(pen)];
                            let px = (col as i32) * 8 + tx as i32;
                            self.fb.put_pixel_prio(
                                px,
                                py,
                                self.palette.get(usize::from(pal_idx)),
                                4,
                            );
                        }
                    }
                }
            }
        }

        if self.flip_screen {
            flip_fb_180(&mut self.fb);
        }
    }
}

impl ArcadeDriver for C1943Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.mcu.has_mcu {
            "Capcom 1943 (Z80 6 MHz + 8751 MCU + Z80 3 MHz + 2x YM2203)".to_string()
        } else {
            "Capcom 1943 Bootleg (Z80 6 MHz + Z80 3 MHz + 2x YM2203)".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let total_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let mut prev_rel = 0u64;

        for scanline in 0..TOTAL_LINES {
            let in_vblank = !(16..240).contains(&scanline);
            self.mcu.vpos = (scanline & 0xFF) as u8;
            self.mcu.in_vblank = in_vblank;

            if scanline == 144 || scanline == 240 {
                self.irq_pending = true;
            }

            let target_rel = total_cycles * u64::from(scanline + 1) / u64::from(TOTAL_LINES);
            let delta = target_rel - prev_rel;
            prev_rel = target_rel;

            let ports = self.build_ports(input, in_vblank);
            let target_abs = self.main_cpu.cycles().saturating_add(delta);
            let mut bus = C1943Bus {
                rom: &self.main_rom,
                main_bank: &mut self.main_bank,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                scrollx: &mut self.scrollx,
                scrolly: &mut self.scrolly,
                bgscrollx: &mut self.bgscrollx,
                work_ram: &mut self.work_ram,
                spriteram: &mut self.spriteram,
                sprite_buf: &mut self.sprite_buf,
                char_on: &mut self.char_on,
                bg1_on: &mut self.bg1_on,
                bg2_on: &mut self.bg2_on,
                obj_on: &mut self.obj_on,
                flip_screen: &mut self.flip_screen,
                mcu: &mut self.mcu,
                sound: &mut self.sound,
                ports,
                irq_pending: &mut self.irq_pending,
            };
            self.main_cpu.run(&mut bus, target_abs);
            self.mcu.sync_to_z80(self.main_cpu.cycles());
        }

        let _ = self.sound.step_frame(render_audio);

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.main_bank = 0;
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.scrollx = [0; 2];
        self.scrolly = 0;
        self.bgscrollx = [0; 2];
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.sprite_buf.fill(0);
        self.char_on = false;
        self.bg1_on = false;
        self.bg2_on = false;
        self.obj_on = false;
        self.flip_screen = false;
        self.irq_pending = false;
        self.mcu.reset();
        self.sound.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"1943", 1, |io, _| {
            self.main_cpu.state(io);
            self.main_bank.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.bgscrollx.state(io);
            self.work_ram.state(io);
            self.spriteram.state(io);
            self.sprite_buf.state(io);
            self.char_on.state(io);
            self.bg1_on.state(io);
            self.bg2_on.state(io);
            self.obj_on.state(io);
            self.flip_screen.state(io);
            self.irq_pending.state(io);
            self.mcu.state(io);
            self.sound.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Capcom 1943 arcade board driver from a loaded ROM set.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let shortname = rom_set.desc.shortname;
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "1943: missing maincpu region".to_string())?
        .to_vec();
    let audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| "1943: missing audiocpu region".to_string())?
        .to_vec();
    let gfx1_rom = rom_set.region("gfx1").ok_or_else(|| "1943: missing gfx1 region".to_string())?;
    let gfx2_raw = rom_set.region("gfx2").ok_or_else(|| "1943: missing gfx2 region".to_string())?;
    let gfx3_raw = rom_set.region("gfx3").ok_or_else(|| "1943: missing gfx3 region".to_string())?;
    let gfx4_rom = rom_set.region("gfx4").ok_or_else(|| "1943: missing gfx4 region".to_string())?;
    let mut tilerom = rom_set
        .region("tilerom")
        .ok_or_else(|| "1943: missing tilerom region".to_string())?
        .to_vec();
    let proms = rom_set.region("proms").ok_or_else(|| "1943: missing proms region".to_string())?;

    // Unpack 1943bj ROMs into standard MAME layout.
    let gfx2_rom: Vec<u8> = if shortname == "1943bj" && gfx2_raw.len() >= 0x40000 {
        let mut out = vec![0u8; 0x40000];
        out[0x00000..0x08000].copy_from_slice(&gfx2_raw[0x00000..0x08000]);
        out[0x10000..0x18000].copy_from_slice(&gfx2_raw[0x08000..0x10000]);
        out[0x08000..0x10000].copy_from_slice(&gfx2_raw[0x10000..0x18000]);
        out[0x18000..0x20000].copy_from_slice(&gfx2_raw[0x18000..0x20000]);
        out[0x20000..0x28000].copy_from_slice(&gfx2_raw[0x20000..0x28000]);
        out[0x30000..0x38000].copy_from_slice(&gfx2_raw[0x28000..0x30000]);
        out[0x28000..0x30000].copy_from_slice(&gfx2_raw[0x30000..0x38000]);
        out[0x38000..0x40000].copy_from_slice(&gfx2_raw[0x38000..0x40000]);
        out
    } else {
        gfx2_raw.to_vec()
    };

    if shortname == "1943bj" && tilerom.len() >= 0x10000 {
        // In 1943bj, mkb07.8k loads its first 0x4000 at 0xC000 and second 0x4000 at 0x8000.
        let lower_nonzero = tilerom[0x8000..0xC000].iter().any(|&b| b != 0);
        if lower_nonzero {
            let (lo, hi) = tilerom[0x8000..0x10000].split_at_mut(0x4000);
            lo.swap_with_slice(hi);
        } else {
            let upper = tilerom[0xC000..0x10000].to_vec();
            tilerom[0x8000..0xC000].copy_from_slice(&upper);
        }
    }

    let chars = DecodedGfx::decode_count(
        gfx1_rom,
        &GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &CHAR_PLANES,
            x_offsets: &CHAR_X,
            y_offsets: &CHAR_Y,
            char_increment: 16 * 8,
        },
        gfx1_rom.len() / 16,
    );

    let bg1_half_bits = (gfx2_rom.len() / 2) * 8;
    let bg1_planes = [bg1_half_bits + 4, bg1_half_bits, 4, 0];
    let bg1_tiles = DecodedGfx::decode_count(
        &gfx2_rom,
        &GfxLayout {
            width: 32,
            height: 32,
            plane_offsets: &bg1_planes,
            x_offsets: &TILE_X,
            y_offsets: &TILE_Y,
            char_increment: 256 * 8,
        },
        (gfx2_rom.len() / 2) / 256,
    );

    let bg2_half_bits = (gfx3_raw.len() / 2) * 8;
    let bg2_planes = [bg2_half_bits + 4, bg2_half_bits, 4, 0];
    let bg2_tiles = DecodedGfx::decode_count(
        gfx3_raw,
        &GfxLayout {
            width: 32,
            height: 32,
            plane_offsets: &bg2_planes,
            x_offsets: &TILE_X,
            y_offsets: &TILE_Y,
            char_increment: 256 * 8,
        },
        (gfx3_raw.len() / 2) / 256,
    );

    let spr_half_bits = (gfx4_rom.len() / 2) * 8;
    let spr_planes = [spr_half_bits + 4, spr_half_bits, 4, 0];
    let sprites = DecodedGfx::decode_count(
        gfx4_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &SPRITE_X,
            y_offsets: &SPRITE_Y,
            char_increment: 64 * 8,
        },
        (gfx4_rom.len() / 2) / 64,
    );

    let mut palette = Palette::new(256);
    for i in 0..256 {
        let r = resistor_4bit(proms.get(i).copied().unwrap_or(0));
        let g = resistor_4bit(proms.get(256 + i).copied().unwrap_or(0));
        let b = resistor_4bit(proms.get(512 + i).copied().unwrap_or(0));
        palette.set_rgb(i, r, g, b);
    }

    let mut char_clut = [0u8; 0x80];
    for (i, slot) in char_clut.iter_mut().enumerate() {
        *slot = (proms.get(0x300 + i).copied().unwrap_or(0) & 0x0F) | 0x40;
    }

    let mut bg1_clut = [0u8; 0x100];
    for (i, slot) in bg1_clut.iter_mut().enumerate() {
        let lo = proms.get(0x400 + i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(0x500 + i).copied().unwrap_or(0) & 0x03;
        *slot = lo | (hi << 4);
    }

    let mut bg2_clut = [0u8; 0x100];
    for (i, slot) in bg2_clut.iter_mut().enumerate() {
        let lo = proms.get(0x600 + i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(0x700 + i).copied().unwrap_or(0) & 0x03;
        *slot = lo | (hi << 4);
    }

    let mut sprite_clut = [0u8; 0x100];
    let mut sprite_prio_prom = [0u8; 0x100];
    for i in 0..0x100 {
        let lo = proms.get(0x800 + i).copied().unwrap_or(0) & 0x0F;
        let bank_byte = proms.get(0x900 + i).copied().unwrap_or(0);
        sprite_clut[i] = lo | ((bank_byte & 0x07) << 4) | 0x80;
        sprite_prio_prom[i] = bank_byte;
    }

    let mcu_rom = if matches!(shortname, "1943b" | "1943bj") {
        None
    } else {
        rom_set.region("mcu").map(|r| r.to_vec())
    };

    let sound = OpnSoundBoard::new(
        audio_rom,
        OpnSoundConfig {
            cpu_clock_hz: SOUND_CLOCK_HZ,
            ym_clock_hz: YM_CLOCK_HZ,
            refresh_hz: REFRESH_HZ,
            map_kind: OpnMapKind::Standard,
            irq_mode: OpnIrqMode::Periodic(4),
            ym_readable: false,
            avengers_ack: false,
            gain_q8: 256,
        },
    );

    let mut driver = C1943Driver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        tilerom,
        chars,
        bg1_tiles,
        bg2_tiles,
        sprites,
        palette,
        char_clut,
        bg1_clut,
        bg2_clut,
        sprite_clut,
        sprite_prio_prom,
        main_cpu: crate::z80::power_on(),
        main_bank: 0,
        videoram: [0; 0x400],
        colorram: [0; 0x400],
        scrollx: [0; 2],
        scrolly: 0,
        bgscrollx: [0; 2],
        work_ram: [0; 0x1000],
        spriteram: [0; 0x1000],
        sprite_buf: [0; 0x1000],
        char_on: false,
        bg1_on: false,
        bg2_on: false,
        obj_on: false,
        flip_screen: false,
        irq_pending: false,
        mcu: C1943McuState::new(mcu_rom),
        sound,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        pri_buf: vec![0u8; (SCREEN_W * SCREEN_H) as usize],
    };
    driver.reset();
    Ok(Box::new(driver))
}
