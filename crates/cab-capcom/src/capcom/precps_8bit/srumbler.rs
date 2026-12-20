//! Capcom The Speed Rumbler / Rush & Crash (1986) arcade hardware driver.
//!
//! Hardware architecture (derived from audited MAME `mame0289` BSD-3-Clause
//! `src/mame/capcom/srumbler.cpp`, copyright Paul Leaman):
//! - Main CPU: Motorola MC6809 (HD68B09P) at 2.000 MHz E-clock (`16 MHz / 2` XTAL / 4),
//!   with 11x 4 KiB ROM banking windows (`0x5000..=0xFFFF`) decoded through two 63S141 PROMs.
//! - Sound CPU: Zilog Z80 at 4.000 MHz (`16 MHz / 4`) driving dual Yamaha YM2203 (OPN)
//!   chips at 4.000 MHz (`16 MHz / 4`), YM1 Timer IRQ via `OpnSoundBoard`.
//! - Video: 352x240 visible (`x = 80..432, y = 8..248` of 512x272, vertical Rotate270, 57.4449 Hz):
//!   - 16x16 4bpp scrolling background tilemap (`64x64` column-major, split pen priority 11..15).
//!   - 16x16 4bpp VBlank-buffered sprites (`0x1E00..=0x1FFF`, 128 entries, pen 15 transparent).
//!   - 8x8 2bpp foreground character layer (`64x32` column-major, pen 3 transparent unless bit 6 set).
//!   - 512-entry RGBx444 big-endian palette RAM (`0x7000..=0x73FF` write-only).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{Framebuffer, Palette};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809, vector};
use forge_state::{StateIo, Stateful};

use super::common::{
    DecodedGfx, GfxLayout, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig,
    capcom_rgb444_rg_b, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Capcom Speed Rumbler hardware.
pub const DRIVER_ID: &str = "srumbler";

const SCREEN_W: u32 = 352;
const SCREEN_H: u32 = 240;
const VIS_X0: i32 = 80;
const VIS_Y0: i32 = 8;
const TOTAL_LINES: u32 = 272;
const VBLANK_END_LINE: u32 = 8;
const VBLANK_START_LINE: u32 = 248;
const SOUND_CLOCK_HZ: u64 = 4_000_000;
const YM_CLOCK_HZ: u64 = 4_000_000;
const REFRESH_HZ: f64 = 8_000_000.0 / (512.0 * 272.0);
const MAIN_CYCLES_PER_FRAME: u64 = 34_816; // 2_000_000 / 57.44485294

const CHAR_PLANES: [usize; 2] = [4, 0];
const CHAR_X: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
const CHAR_Y: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];

const TILE_X: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
const TILE_Y: [usize; 16] =
    [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];

const SPRITE_X: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135];
const SPRITE_Y: [usize; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];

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

struct SrumblerBus<'a> {
    main_rom: &'a [u8],
    bank_proms: &'a [u8; 0x200],
    rom_banks: &'a mut [u8; 11],
    work_ram: &'a mut [u8; 0x1E00],
    spriteram: &'a mut [u8; 0x200],
    bgram: &'a mut [u8; 0x2000],
    fgram: &'a mut [u8; 0x1000],
    palram: &'a mut [u8; 0x400],
    palette: &'a mut Palette,
    scroll: &'a mut [u8; 4],
    flip_screen: &'a mut bool,
    sound: &'a mut OpnSoundBoard,
    ports: [u8; 5],
    irq_pending: &'a mut bool,
    firq_pending: &'a mut bool,
}

impl SrumblerBus<'_> {
    fn apply_bankswitch(&mut self, data: u8) {
        let p1_base = usize::from(data & 0xF0);
        let p2_base = 0x100 + usize::from(data & 0x0F) * 16;
        for i in 5..16usize {
            let hi = (self.bank_proms[p1_base + i] & 0x03) << 4;
            let lo = self.bank_proms[p2_base + i] & 0x0F;
            self.rom_banks[i - 5] = hi | lo;
        }
    }

    fn update_palette_entry(&mut self, entry: usize) {
        let hi = self.palram[entry * 2];
        let lo = self.palram[entry * 2 + 1];
        let [r, g, b, _] = capcom_rgb444_rg_b(hi, lo);
        self.palette.set_rgb(entry, r, g, b);
    }
}

impl Bus6809 for SrumblerBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if addr == vector::IRQ {
            *self.irq_pending = false;
        } else if addr == vector::FIRQ {
            *self.firq_pending = false;
        }

        match addr {
            0x0000..=0x1DFF => self.work_ram[usize::from(addr)],
            0x1E00..=0x1FFF => self.spriteram[usize::from(addr - 0x1E00)],
            0x2000..=0x3FFF => self.bgram[usize::from(addr - 0x2000)],
            0x4008 => self.ports[0],
            0x4009 => self.ports[1],
            0x400A => self.ports[2],
            0x400B => self.ports[3],
            0x400C => self.ports[4],
            0x5000..=0xFFFF => {
                let slot = usize::from(addr >> 12) - 5;
                let bank = usize::from(self.rom_banks[slot]);
                let off = bank * 0x1000 + usize::from(addr & 0x0FFF);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1DFF => self.work_ram[usize::from(addr)] = val,
            0x1E00..=0x1FFF => self.spriteram[usize::from(addr - 0x1E00)] = val,
            0x2000..=0x3FFF => self.bgram[usize::from(addr - 0x2000)] = val,
            0x4008 => self.apply_bankswitch(val),
            0x4009 => *self.flip_screen = (val & 0x01) != 0,
            0x400A..=0x400D => self.scroll[usize::from(addr - 0x400A)] = val,
            0x400E => self.sound.write_latch(val),
            0x5000..=0x5FFF => self.fgram[usize::from(addr - 0x5000)] = val,
            0x7000..=0x73FF => {
                let off = usize::from(addr - 0x7000);
                self.palram[off] = val;
                self.update_palette_entry(off >> 1);
            }
            _ => {}
        }
    }
}

/// Emulated Capcom The Speed Rumbler arcade board.
pub struct SrumblerDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    bank_proms: [u8; 0x200],
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,
    main_cpu: Cpu6809,
    rom_banks: [u8; 11],
    work_ram: [u8; 0x1E00],
    spriteram: [u8; 0x200],
    sprite_buf: [u8; 0x200],
    bgram: [u8; 0x2000],
    fgram: [u8; 0x1000],
    palram: [u8; 0x400],
    palette: Palette,
    scroll: [u8; 4],
    flip_screen: bool,
    irq_pending: bool,
    firq_pending: bool,
    sound: OpnSoundBoard,
    fb: Framebuffer,
}

impl SrumblerDriver {
    fn init_banks(&mut self, data: u8) {
        let p1_base = usize::from(data & 0xF0);
        let p2_base = 0x100 + usize::from(data & 0x0F) * 16;
        for i in 5..16usize {
            let hi = (self.bank_proms[p1_base + i] & 0x03) << 4;
            let lo = self.bank_proms[p2_base + i] & 0x0F;
            self.rom_banks[i - 5] = hi | lo;
        }
    }

    fn rebuild_palette(&mut self) {
        for entry in 0..512usize {
            let hi = self.palram[entry * 2];
            let lo = self.palram[entry * 2 + 1];
            let [r, g, b, _] = capcom_rgb444_rg_b(hi, lo);
            self.palette.set_rgb(entry, r, g, b);
        }
    }

    fn build_ports(&self, input: &FrameInput) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // SYSTEM (0x4008), active-low.
        let mut system = 0xFFu8;
        if p1.has(ArcadePad::START) {
            system &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            system &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            system &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            system &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x80;
        }

        // P1 (0x4009), active-low.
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

        // P2 (0x400A), active-low.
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

        // DSW1 (0x400B): default 0xFF (1C/1C Coin B, 1C/1C Coin A, Service Off, Flip Off).
        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw1 &= !0x40;
        }

        // DSW2 (0x400C): default 0x73 (3 lives, Upright, Bonus 30k/80k+, Normal, No continue).
        let dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x40,
                Difficulty::Hard => 0x20,
                Difficulty::Hardest => 0x00,
                Difficulty::Default | Difficulty::Normal => 0x60,
            };
            0x13 | diff
        };

        [system, in_p1, in_p2, dsw1, dsw2]
    }

    fn run_cpu_cycles(&mut self, budget: u64, ports: [u8; 5]) {
        let mut spent = 0u64;
        let mut bus = SrumblerBus {
            main_rom: &self.main_rom,
            bank_proms: &self.bank_proms,
            rom_banks: &mut self.rom_banks,
            work_ram: &mut self.work_ram,
            spriteram: &mut self.spriteram,
            bgram: &mut self.bgram,
            fgram: &mut self.fgram,
            palram: &mut self.palram,
            palette: &mut self.palette,
            scroll: &mut self.scroll,
            flip_screen: &mut self.flip_screen,
            sound: &mut self.sound,
            ports,
            irq_pending: &mut self.irq_pending,
            firq_pending: &mut self.firq_pending,
        };
        while spent < budget {
            self.main_cpu.set_irq(*bus.irq_pending);
            self.main_cpu.set_firq(*bus.firq_pending);
            spent += u64::from(self.main_cpu.step(&mut bus));
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);

        let scroll_x = i32::from(u16::from_le_bytes([self.scroll[0], self.scroll[1]]));
        let scroll_y = i32::from(u16::from_le_bytes([self.scroll[2], self.scroll[3]]));

        // 1. Background 16x16 tilemap (64x64 column-major = 1024x1024).
        // Layer 1 (back) draws at priority 1; Layer 0 (front, split==1 && pen >= 11) draws at priority 3.
        for vis_y in 0..SCREEN_H as i32 {
            let map_y = (vis_y + VIS_Y0 + scroll_y).rem_euclid(1024);
            let tile_row = (map_y >> 4) as usize;
            let py_in_tile = (map_y & 15) as usize;
            for vis_x in 0..SCREEN_W as i32 {
                let map_x = (vis_x + VIS_X0 + scroll_x).rem_euclid(1024);
                let tile_col = (map_x >> 4) as usize;
                let px_in_tile = (map_x & 15) as usize;

                let idx = tile_col * 64 + tile_row;
                let attr = self.bgram[idx * 2];
                let code = usize::from(self.bgram[idx * 2 + 1]) | (usize::from(attr & 0x07) << 8);
                let color = usize::from((attr & 0xE0) >> 5);
                let flip_y = (attr & 0x08) != 0;
                let split = (attr & 0x10) != 0;

                let sy = if flip_y { 15 - py_in_tile } else { py_in_tile };
                let pen = self.tiles.tile(code)[sy * 16 + px_in_tile];
                let col = self.palette.get(128 + color * 16 + usize::from(pen));
                let prio = if split && pen >= 11 { 3 } else { 1 };
                self.fb.put_pixel_prio(vis_x, vis_y, col, prio);
            }
        }

        // 2. Buffered sprites (0x200 bytes = 128 sprites, priority 2 so bg split pens 11..15 stay in front).
        let mut offs = self.sprite_buf.len() as i32 - 4;
        while offs >= 0 {
            let o = offs as usize;
            let attr = self.sprite_buf[o + 1];
            let code = usize::from(self.sprite_buf[o]) | (usize::from(attr & 0xE0) << 3);
            let color = usize::from((attr & 0x1C) >> 2);
            let sy = i32::from(self.sprite_buf[o + 2]) - VIS_Y0;
            let sx = (i32::from(self.sprite_buf[o + 3]) + 0x100 * i32::from(attr & 0x01)) - VIS_X0;
            let flip_y = (attr & 0x02) != 0;

            let pixels = self.sprites.tile(code);
            self.fb.blit_indexed(
                sx,
                sy,
                16,
                16,
                pixels,
                &self.palette,
                256 + color * 16,
                Some(15),
                false,
                flip_y,
                2,
            );
            offs -= 4;
        }

        // 3. Foreground 8x8 character layer (64x32 column-major = 512x256, visible cols 10..54, rows 1..31).
        for col in 10..54usize {
            let dst_x = (col as i32) * 8 - VIS_X0;
            for row in 1..31usize {
                let dst_y = (row as i32) * 8 - VIS_Y0;
                let idx = col * 32 + row;
                let attr = self.fgram[idx * 2];
                let code = usize::from(self.fgram[idx * 2 + 1]) | (usize::from(attr & 0x03) << 8);
                let color = usize::from((attr & 0x3C) >> 2);
                let transparent = if (attr & 0x40) != 0 { None } else { Some(3) };

                let pixels = self.chars.tile(code);
                self.fb.blit_indexed(
                    dst_x,
                    dst_y,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    448 + color * 4,
                    transparent,
                    false,
                    false,
                    4,
                );
            }
        }

        if self.flip_screen {
            flip_fb_180(&mut self.fb);
        }
    }
}

impl ArcadeDriver for SrumblerDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Capcom Speed Rumbler (MC6809 2 MHz + Z80 4 MHz + 2x YM2203)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.build_ports(input);
        let total_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let c_vblank_end = total_cycles * u64::from(VBLANK_END_LINE) / u64::from(TOTAL_LINES);
        let c_vblank_start = total_cycles * u64::from(VBLANK_START_LINE) / u64::from(TOTAL_LINES);

        // Phase 1: scanlines 0..8 (end of VBlank).
        self.run_cpu_cycles(c_vblank_end, ports);

        // VBlank falling edge at scanline 8 -> FIRQ.
        self.firq_pending = true;
        self.run_cpu_cycles(c_vblank_start - c_vblank_end, ports);

        // VBlank rising edge at scanline 248 -> IRQ + buffered spriteram copy.
        self.sprite_buf.copy_from_slice(&self.spriteram);
        self.irq_pending = true;
        self.run_cpu_cycles(total_cycles - c_vblank_start, ports);

        let _ = self.sound.step_frame(render_audio);

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.sprite_buf.fill(0);
        self.bgram.fill(0);
        self.fgram.fill(0);
        self.palram.fill(0);
        self.rebuild_palette();
        self.scroll = [0; 4];
        self.flip_screen = false;
        self.irq_pending = false;
        self.firq_pending = false;
        self.init_banks(0);
        self.sound.reset();

        let mut bus = SrumblerBus {
            main_rom: &self.main_rom,
            bank_proms: &self.bank_proms,
            rom_banks: &mut self.rom_banks,
            work_ram: &mut self.work_ram,
            spriteram: &mut self.spriteram,
            bgram: &mut self.bgram,
            fgram: &mut self.fgram,
            palram: &mut self.palram,
            palette: &mut self.palette,
            scroll: &mut self.scroll,
            flip_screen: &mut self.flip_screen,
            sound: &mut self.sound,
            ports: [0xFF; 5],
            irq_pending: &mut self.irq_pending,
            firq_pending: &mut self.firq_pending,
        };
        self.main_cpu.reset(&mut bus);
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
        io.section(*b"SRMB", 1, |io, _| {
            self.main_cpu.state(io);
            self.rom_banks.state(io);
            self.work_ram.state(io);
            self.spriteram.state(io);
            self.sprite_buf.state(io);
            self.bgram.state(io);
            self.fgram.state(io);
            self.palram.state(io);
            self.scroll.state(io);
            self.flip_screen.state(io);
            self.irq_pending.state(io);
            self.firq_pending.state(io);
            self.sound.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Capcom Speed Rumbler arcade board driver from a loaded ROM set.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "srumbler: missing maincpu region".to_string())?
        .to_vec();
    let audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| "srumbler: missing audiocpu region".to_string())?
        .to_vec();
    let chars_rom =
        rom_set.region("chars").ok_or_else(|| "srumbler: missing chars region".to_string())?;
    let tiles_rom =
        rom_set.region("tiles").ok_or_else(|| "srumbler: missing tiles region".to_string())?;
    let sprites_rom =
        rom_set.region("sprites").ok_or_else(|| "srumbler: missing sprites region".to_string())?;
    let proms =
        rom_set.region("proms").ok_or_else(|| "srumbler: missing proms region".to_string())?;

    let mut bank_proms = [0u8; 0x200];
    let n = proms.len().min(0x200);
    bank_proms[..n].copy_from_slice(&proms[..n]);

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
        chars_rom.len() / 16,
    );

    let tile_half_bits = (tiles_rom.len() / 2) * 8;
    let tile_planes = [tile_half_bits + 4, tile_half_bits, 4, 0];
    let tiles = DecodedGfx::decode_count(
        tiles_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &tile_planes,
            x_offsets: &TILE_X,
            y_offsets: &TILE_Y,
            char_increment: 64 * 8,
        },
        (tiles_rom.len() / 2) / 64,
    );

    let spr_q_bits = (sprites_rom.len() / 4) * 8;
    let spr_planes = [spr_q_bits * 3, spr_q_bits * 2, spr_q_bits, 0];
    let sprites = DecodedGfx::decode_count(
        sprites_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &SPRITE_X,
            y_offsets: &SPRITE_Y,
            char_increment: 32 * 8,
        },
        (sprites_rom.len() / 4) / 32,
    );

    let sound = OpnSoundBoard::new(
        audio_rom,
        OpnSoundConfig {
            cpu_clock_hz: SOUND_CLOCK_HZ,
            ym_clock_hz: YM_CLOCK_HZ,
            refresh_hz: REFRESH_HZ,
            map_kind: OpnMapKind::Srumbler,
            irq_mode: OpnIrqMode::Ym1Timer,
            ym_readable: false,
            avengers_ack: false,
            fm_route: 0.25,
            ssg_route: 0.10,
        },
    );

    let mut driver = SrumblerDriver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        bank_proms,
        chars,
        tiles,
        sprites,
        main_cpu: Cpu6809::new(),
        rom_banks: [0; 11],
        work_ram: [0; 0x1E00],
        spriteram: [0; 0x200],
        sprite_buf: [0; 0x200],
        bgram: [0; 0x2000],
        fgram: [0; 0x1000],
        palram: [0; 0x400],
        palette: Palette::new(512),
        scroll: [0; 4],
        flip_screen: false,
        irq_pending: false,
        firq_pending: false,
        sound,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
    };
    driver.reset();
    Ok(Box::new(driver))
}
