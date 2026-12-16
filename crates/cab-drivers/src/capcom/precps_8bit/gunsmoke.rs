//! Capcom Gun.Smoke (1985) arcade hardware driver.
//!
//! Hardware architecture (derived from audited MAME `mame0289` BSD-3-Clause
//! `src/mame/capcom/gunsmoke.cpp`, copyright Paul Leaman):
//! - Main CPU: Zilog Z80 at 3.000 MHz (`12 MHz / 4`), 32 KiB fixed ROM + 4x 16 KiB banked ROM.
//! - Sound CPU: Zilog Z80 at 3.000 MHz (`12 MHz / 4`) driving dual Yamaha YM2203 (OPN)
//!   chips at 1.500 MHz (`12 MHz / 8`), 4 IRQs per frame via `OpnSoundBoard`.
//! - Video: 256x224 visible (`y = 16..240` of 256x256, vertical Rotate270, 59.6374 Hz):
//!   - 32x32 4bpp ROM-based scrolling background tilemap (`2048x8` column-major in `bgtiles`).
//!   - 16x16 4bpp buffered sprites (`0xF000..=0xFFFF`, 128 entries at 32-byte stride, bank 3 extended).
//!   - 8x8 2bpp foreground character layer (`32x32` row-major, transparent indirect color `0x4F`).
//!   - 256-entry RGB444 PROM palette with per-layer color lookup table PROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, GfxLayout, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig,
    load_rgb444_proms, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Capcom Gun.Smoke hardware.
pub const DRIVER_ID: &str = "gunsmoke";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_LINES: u32 = 262;
const VBLANK_LINE: u32 = 240;
const SOUND_CLOCK_HZ: u64 = 3_000_000;
const YM_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const MAIN_CYCLES_PER_FRAME: u64 = 50_304; // 3_000_000 / 59.63740458

const CHAR_PLANES: [usize; 2] = [4, 0];
const CHAR_X: [usize; 8] = [11, 10, 9, 8, 3, 2, 1, 0];
const CHAR_Y: [usize; 8] = [112, 96, 80, 64, 48, 32, 16, 0];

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

struct GunsmokeBus<'a> {
    rom: &'a [u8],
    main_bank: &'a mut u8,
    videoram: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    scrollx: &'a mut [u8; 2],
    scrolly: &'a mut u8,
    work_ram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x1000],
    sprite_buf: &'a mut [u8; 0x1000],
    chon: &'a mut bool,
    bgon: &'a mut bool,
    objon: &'a mut bool,
    sprite3bank: &'a mut u8,
    flip_screen: &'a mut bool,
    sound: &'a mut OpnSoundBoard,
    ports: [u8; 5],
    irq_pending: &'a mut bool,
}

impl Z80Bus for GunsmokeBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = 0x8000
                    + usize::from(*self.main_bank & 0x03) * 0x4000
                    + usize::from(addr - 0x8000);
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000 => self.ports[0],
            0xC001 => self.ports[1],
            0xC002 => self.ports[2],
            0xC003 => self.ports[3],
            0xC004 => self.ports[4],
            0xC4C9 => 0xFF,
            0xC4CA..=0xC4CB => 0x00,
            0xD000..=0xD3FF => self.videoram[usize::from(addr & 0x3FF)],
            0xD400..=0xD7FF => self.colorram[usize::from(addr & 0x3FF)],
            0xD800..=0xD801 => self.scrollx[usize::from(addr - 0xD800)],
            0xD802 => *self.scrolly,
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
            0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC800 => self.sound.write_latch(val),
            0xC804 => {
                *self.main_bank = (val & 0x0C) >> 2;
                *self.flip_screen = (val & 0x40) != 0;
                *self.chon = (val & 0x80) != 0;
            }
            0xC806 => self.sprite_buf.copy_from_slice(self.spriteram),
            0xD000..=0xD3FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0xD400..=0xD7FF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0xD800..=0xD801 => self.scrollx[usize::from(addr - 0xD800)] = val,
            0xD802 => *self.scrolly = val,
            0xD806 => {
                *self.sprite3bank = val & 0x07;
                *self.bgon = (val & 0x10) != 0;
                *self.objon = (val & 0x20) != 0;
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

/// Emulated Capcom Gun.Smoke arcade board.
pub struct GunsmokeDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    bgtiles_rom: Vec<u8>,
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,
    palette: Palette,
    char_clut: [u8; 0x80],
    tile_clut: [u8; 0x100],
    sprite_clut: [u8; 0x100],
    main_cpu: Z80Cpu,
    main_bank: u8,
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    scrollx: [u8; 2],
    scrolly: u8,
    work_ram: [u8; 0x1000],
    spriteram: [u8; 0x1000],
    sprite_buf: [u8; 0x1000],
    chon: bool,
    bgon: bool,
    objon: bool,
    sprite3bank: u8,
    flip_screen: bool,
    irq_pending: bool,
    sound: OpnSoundBoard,
    fb: Framebuffer,
}

impl GunsmokeDriver {
    fn build_ports(&self, input: &FrameInput) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // SYSTEM (0xC000), active-low.
        let mut system = 0xFFu8;
        if p1.has(ArcadePad::START) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            system &= !0x10;
        }
        if p1.has(ArcadePad::COIN) {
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
        if p1.has(ArcadePad::BTN3) {
            in_p1 &= !0x40;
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
        if p2.has(ArcadePad::BTN3) {
            in_p2 &= !0x40;
        }

        // DSW1 (0xC003): default 0xF7 (Bonus 30K/100K+, Demo On / 3 Lives, Upright, Normal, Freeze Off, Service Off).
        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x20,
                Difficulty::Hard => 0x10,
                Difficulty::Hardest => 0x00,
                Difficulty::Default | Difficulty::Normal => 0x30,
            };
            0xC7 | diff
        };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw1 &= !0x80;
        }

        // DSW2 (0xC004): default 0xFF (1C/1C Coin A, 1C/1C Coin B, Allow Continue Yes, Demo Sounds On).
        let dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xFF
        };

        [system, in_p1, in_p2, dsw1, dsw2]
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);

        // 1. Background ROM tilemap (2048x8 of 32x32, column-major, total 65536x256).
        if self.bgon {
            let scroll_x = i32::from(u16::from_le_bytes(self.scrollx));
            let scroll_y = i32::from(self.scrolly);
            let rom_len = self.bgtiles_rom.len();
            for vis_y in 0..SCREEN_H as i32 {
                let map_y = (vis_y + 16 + scroll_y).rem_euclid(256);
                let tile_row = (map_y >> 5) as usize;
                let py_in_tile = (map_y & 31) as usize;
                for vis_x in 0..SCREEN_W as i32 {
                    let map_x = (vis_x + scroll_x).rem_euclid(65536);
                    let tile_col = (map_x >> 5) as usize;
                    let px_in_tile = (map_x & 31) as usize;

                    let offs = (tile_col * 8 + tile_row) * 2;
                    if offs + 1 >= rom_len {
                        continue;
                    }
                    let lo = self.bgtiles_rom[offs];
                    let attr = self.bgtiles_rom[offs + 1];
                    let code = usize::from(lo) | (usize::from(attr & 0x01) << 8);
                    let color = usize::from((attr & 0x3C) >> 2);
                    let flip_x = (attr & 0x40) != 0;
                    let flip_y = (attr & 0x80) != 0;

                    let sx = if flip_x { 31 - px_in_tile } else { px_in_tile };
                    let sy = if flip_y { 31 - py_in_tile } else { py_in_tile };
                    let pen = self.tiles.tile(code)[sy * 32 + sx];
                    let pal_idx = self.tile_clut[color * 16 + usize::from(pen)];
                    self.fb.put_pixel_prio(vis_x, vis_y, self.palette.get(usize::from(pal_idx)), 1);
                }
            }
        }

        // 2. Buffered sprites (0x1000 bytes, 32-byte stride, drawn back-to-front).
        if self.objon {
            let mut offs = self.sprite_buf.len() as i32 - 32;
            while offs >= 0 {
                let o = offs as usize;
                let attr = self.sprite_buf[o + 1];
                let mut bank = usize::from((attr & 0xC0) >> 6);
                if bank == 3 {
                    bank += usize::from(self.sprite3bank);
                }
                let code = usize::from(self.sprite_buf[o]) + 256 * bank;
                let color = usize::from(attr & 0x0F);
                let flip_y = (attr & 0x10) != 0;
                let sx = i32::from(self.sprite_buf[o + 3]) - (i32::from(attr & 0x20) << 3);
                let sy = i32::from(self.sprite_buf[o + 2]) - 16;

                let pixels = self.sprites.tile(code);
                for ty in 0..16usize {
                    let py = sy + ty as i32;
                    if !(0..SCREEN_H as i32).contains(&py) {
                        continue;
                    }
                    let src_row = (if flip_y { 15 - ty } else { ty }) * 16;
                    for tx in 0..16usize {
                        let px = sx + tx as i32;
                        if !(0..SCREEN_W as i32).contains(&px) {
                            continue;
                        }
                        let pen = pixels[src_row + tx];
                        if pen == 0 {
                            continue;
                        }
                        let pal_idx = self.sprite_clut[color * 16 + usize::from(pen)];
                        self.fb.put_pixel_prio(px, py, self.palette.get(usize::from(pal_idx)), 2);
                    }
                }
                offs -= 32;
            }
        }

        // 3. Foreground 8x8 characters (32x32 row-major, indirect color 0x4F is transparent).
        if self.chon {
            for row in 2..30usize {
                let dst_y = (row as i32 - 2) * 8;
                for col in 0..32usize {
                    let idx = row * 32 + col;
                    let attr = self.colorram[idx];
                    let code = usize::from(self.videoram[idx]) + (usize::from(attr & 0xE0) << 2);
                    let color = usize::from(attr & 0x1F);
                    let pixels = self.chars.tile(code);
                    for ty in 0..8usize {
                        let py = dst_y + ty as i32;
                        let src_row = ty * 8;
                        for tx in 0..8usize {
                            let pen = pixels[src_row + tx];
                            let pal_idx = self.char_clut[color * 4 + usize::from(pen)];
                            if pal_idx == 0x4F {
                                continue;
                            }
                            let px = (col as i32) * 8 + tx as i32;
                            self.fb.put_pixel_prio(
                                px,
                                py,
                                self.palette.get(usize::from(pal_idx)),
                                3,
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

impl ArcadeDriver for GunsmokeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Capcom Gun.Smoke (Z80 3 MHz + Z80 3 MHz + 2x YM2203)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.build_ports(input);
        let total_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let vblank_cycles = total_cycles * u64::from(VBLANK_LINE) / u64::from(TOTAL_LINES);

        let phases = [(vblank_cycles, false), (total_cycles - vblank_cycles, true)];
        for (delta, fire_irq) in phases {
            if fire_irq {
                self.irq_pending = true;
            }
            let target_abs = self.main_cpu.cycles().saturating_add(delta);
            let mut bus = GunsmokeBus {
                rom: &self.main_rom,
                main_bank: &mut self.main_bank,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                scrollx: &mut self.scrollx,
                scrolly: &mut self.scrolly,
                work_ram: &mut self.work_ram,
                spriteram: &mut self.spriteram,
                sprite_buf: &mut self.sprite_buf,
                chon: &mut self.chon,
                bgon: &mut self.bgon,
                objon: &mut self.objon,
                sprite3bank: &mut self.sprite3bank,
                flip_screen: &mut self.flip_screen,
                sound: &mut self.sound,
                ports,
                irq_pending: &mut self.irq_pending,
            };
            self.main_cpu.run(&mut bus, target_abs);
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
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.sprite_buf.fill(0);
        self.chon = false;
        self.bgon = false;
        self.objon = false;
        self.sprite3bank = 0;
        self.flip_screen = false;
        self.irq_pending = false;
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
        io.section(*b"GNSM", 1, |io, _| {
            self.main_cpu.state(io);
            self.main_bank.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.work_ram.state(io);
            self.spriteram.state(io);
            self.sprite_buf.state(io);
            self.chon.state(io);
            self.bgon.state(io);
            self.objon.state(io);
            self.sprite3bank.state(io);
            self.flip_screen.state(io);
            self.irq_pending.state(io);
            self.sound.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Capcom Gun.Smoke arcade board driver from a loaded ROM set.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "gunsmoke: missing maincpu region".to_string())?
        .to_vec();
    let audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| "gunsmoke: missing audiocpu region".to_string())?
        .to_vec();
    let chars_rom =
        rom_set.region("chars").ok_or_else(|| "gunsmoke: missing chars region".to_string())?;
    let tiles_rom =
        rom_set.region("tiles").ok_or_else(|| "gunsmoke: missing tiles region".to_string())?;
    let sprites_rom =
        rom_set.region("sprites").ok_or_else(|| "gunsmoke: missing sprites region".to_string())?;
    let bgtiles_rom = rom_set
        .region("bgtiles")
        .ok_or_else(|| "gunsmoke: missing bgtiles region".to_string())?
        .to_vec();
    let proms =
        rom_set.region("proms").ok_or_else(|| "gunsmoke: missing proms region".to_string())?;

    let chars = DecodedGfx::decode_count(
        chars_rom,
        &GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &CHAR_PLANES,
            x_offsets: &CHAR_X,
            y_offsets: &CHAR_Y,
            char_increment: 16 * 8,
        },
        1024,
    );

    let tile_planes = [512 * 256 * 8 + 4, 512 * 256 * 8, 4, 0];
    let tiles = DecodedGfx::decode_count(
        tiles_rom,
        &GfxLayout {
            width: 32,
            height: 32,
            plane_offsets: &tile_planes,
            x_offsets: &TILE_X,
            y_offsets: &TILE_Y,
            char_increment: 256 * 8,
        },
        512,
    );

    let spr_planes = [2048 * 64 * 8 + 4, 2048 * 64 * 8, 4, 0];
    let sprites = DecodedGfx::decode_count(
        sprites_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &SPRITE_X,
            y_offsets: &SPRITE_Y,
            char_increment: 64 * 8,
        },
        2048,
    );

    let mut palette = Palette::new(256);
    load_rgb444_proms(&mut palette, proms);

    let mut char_clut = [0u8; 0x80];
    for (i, slot) in char_clut.iter_mut().enumerate() {
        let lo = proms.get(0x300 + i).copied().unwrap_or(0) & 0x0F;
        *slot = lo | 0x40;
    }

    let mut tile_clut = [0u8; 0x100];
    for (i, slot) in tile_clut.iter_mut().enumerate() {
        let lo = proms.get(0x400 + i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(0x500 + i).copied().unwrap_or(0) & 0x03;
        *slot = lo | (hi << 4);
    }

    let mut sprite_clut = [0u8; 0x100];
    for (i, slot) in sprite_clut.iter_mut().enumerate() {
        let lo = proms.get(0x600 + i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(0x700 + i).copied().unwrap_or(0) & 0x07;
        *slot = lo | (hi << 4) | 0x80;
    }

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

    let mut driver = GunsmokeDriver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        bgtiles_rom,
        chars,
        tiles,
        sprites,
        palette,
        char_clut,
        tile_clut,
        sprite_clut,
        main_cpu: crate::z80::power_on(),
        main_bank: 0,
        videoram: [0; 0x400],
        colorram: [0; 0x400],
        scrollx: [0; 2],
        scrolly: 0,
        work_ram: [0; 0x1000],
        spriteram: [0; 0x1000],
        sprite_buf: [0; 0x1000],
        chon: false,
        bgon: false,
        objon: false,
        sprite3bank: 0,
        flip_screen: false,
        irq_pending: false,
        sound,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
    };
    driver.reset();
    Ok(Box::new(driver))
}
