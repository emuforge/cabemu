//! Capcom Ghosts'n Goblins (`gng`, `makaimur`, `diamrun`) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/capcom/gng.cpp`, BSD-3-Clause, copyright Pierpaolo Prazzoli).
//!
//! - Main CPU: Motorola MC6809 at 1.5 MHz E-clock (`12 MHz / 2 / 4`), 5x 8 KiB ROM banks
//!   at `$4000-$5FFF`, VBlank IRQ.
//! - Sound CPU: Zilog Z80 at 3.0 MHz (`12 MHz / 4`), 240 Hz periodic IRQ, dual Yamaha
//!   YM2203 (OPN) at 1.5 MHz (`12 MHz / 8`).
//! - Video: 256x224 (`384x262` @ `59.6374 Hz`), 32x32 8x8 2bpp FG tilemap, 32x32 16x16
//!   3bpp column-major scrolling BG tilemap with per-tile split priority, 128 buffered
//!   16x16 4bpp sprites (DMA triggered on `$3C00` write), 256-entry RGBx_444 palette RAM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{Framebuffer, Palette};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu, cc as m6809_cc};
use forge_state::{StateIo, Stateful};

use super::common::{
    DecodedGfx, GfxLayout, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig,
    capcom_rgb444_rg_b, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Ghosts'n Goblins hardware.
pub const DRIVER_ID: &str = "gng";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const MAIN_E_CLOCK_HZ: u64 = 1_500_000;
const SOUND_CLOCK_HZ: u64 = 3_000_000;
const YM_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);

struct GngMainBus<'a> {
    drv: &'a mut GngDriver,
    input: &'a FrameInput,
}

impl GngMainBus<'_> {
    fn read_system(&self) -> u8 {
        let mut v = 0xFFu8;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if p1.has(ArcadePad::START) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x80;
        }
        v
    }

    fn read_player(&self, idx: usize) -> u8 {
        let p = self.input.pads[idx];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::RIGHT) {
            v &= !0x01;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x02;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x04;
        }
        if p.has(ArcadePad::UP) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        let mut v = self.drv.dsw1;
        if self.drv.free_play && !self.drv.is_diamrun {
            v &= !0x0F;
        }
        if !self.drv.is_diamrun
            && (self.input.service_active || self.input.pads[0].has(ArcadePad::TEST))
        {
            v &= !0x40;
        }
        v
    }
}

impl M6809Bus for GngMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1DFF => self.drv.work_ram[usize::from(addr)],
            0x1E00..=0x1FFF => self.drv.spr_ram[usize::from(addr - 0x1E00)],
            0x2000..=0x27FF => self.drv.fg_ram[usize::from(addr - 0x2000)],
            0x2800..=0x2FFF => self.drv.bg_ram[usize::from(addr - 0x2800)],
            0x3000 => self.read_system(),
            0x3001 => self.read_player(0),
            0x3002 => self.read_player(1),
            0x3003 => self.read_dsw1(),
            0x3004 => self.drv.dsw2,
            0x3800..=0x38FF => self.drv.pal_hi[usize::from(addr & 0xFF)],
            0x3900..=0x39FF => self.drv.pal_lo[usize::from(addr & 0xFF)],
            0x4000..=0x5FFF => {
                let off = if self.drv.rom_bank == 4 {
                    0x4000 + usize::from(addr - 0x4000)
                } else {
                    0x10000
                        + usize::from(self.drv.rom_bank & 3) * 0x2000
                        + usize::from(addr - 0x4000)
                };
                self.drv.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x6000 if self.drv.is_diamrun => 0x00,
            0x6000..=0xFFFF => self.drv.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1DFF => self.drv.work_ram[usize::from(addr)] = val,
            0x1E00..=0x1FFF => self.drv.spr_ram[usize::from(addr - 0x1E00)] = val,
            0x2000..=0x27FF => self.drv.fg_ram[usize::from(addr - 0x2000)] = val,
            0x2800..=0x2FFF => self.drv.bg_ram[usize::from(addr - 0x2800)] = val,
            0x3800..=0x38FF => {
                let idx = usize::from(addr & 0xFF);
                self.drv.pal_hi[idx] = val;
                let c = capcom_rgb444_rg_b(self.drv.pal_hi[idx], self.drv.pal_lo[idx]);
                self.drv.palette.set_rgb(idx, c[0], c[1], c[2]);
            }
            0x3900..=0x39FF => {
                let idx = usize::from(addr & 0xFF);
                self.drv.pal_lo[idx] = val;
                let c = capcom_rgb444_rg_b(self.drv.pal_hi[idx], self.drv.pal_lo[idx]);
                self.drv.palette.set_rgb(idx, c[0], c[1], c[2]);
            }
            0x3A00 => self.drv.sound.write_latch(val),
            0x3B08..=0x3B09 => self.drv.scrollx[usize::from(addr & 1)] = val,
            0x3B0A..=0x3B0B => self.drv.scrolly[usize::from(addr & 1)] = val,
            0x3C00 => self.drv.spr_buf.copy_from_slice(&self.drv.spr_ram),
            0x3D00..=0x3D07 if !self.drv.is_diamrun => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => self.drv.flip_screen = !bit,
                    1 => self.drv.sound.set_reset(!bit),
                    _ => {}
                }
            }
            0x3E00 => {
                self.drv.rom_bank = if val == 4 { 4 } else { val & 3 };
            }
            _ => {}
        }
    }
}

/// Ghosts'n Goblins / Diamond Run arcade board driver.
pub struct GngDriver {
    desc: &'static RomSetDesc,
    is_diamrun: bool,
    main_rom: Vec<u8>,
    chars_gfx: DecodedGfx,
    tiles_gfx: DecodedGfx,
    sprites_gfx: DecodedGfx,

    main_cpu: M6809Cpu,
    sound: OpnSoundBoard,
    work_ram: [u8; 0x1E00],
    spr_ram: [u8; 0x200],
    spr_buf: [u8; 0x200],
    fg_ram: [u8; 0x800],
    bg_ram: [u8; 0x800],
    pal_hi: [u8; 0x100],
    pal_lo: [u8; 0x100],
    palette: Palette,

    scrollx: [u8; 2],
    scrolly: [u8; 2],
    rom_bank: u8,
    flip_screen: bool,
    main_irq_pending: bool,
    fb: Framebuffer,

    dsw1: u8,
    dsw2: u8,
    free_play: bool,
    cpu_speed_percent: u32,
}

impl GngDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_diamrun = rom_set.desc.shortname == "diamrun";
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();

        let chars_rom = rom_set.region("chars").unwrap_or(&[]);
        let char_layout = GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &[4, 0],
            x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11],
            y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112],
            char_increment: 128,
        };
        let chars_gfx = DecodedGfx::decode_count(chars_rom, &char_layout, chars_rom.len() / 16);

        let tiles_rom = rom_set.region("tiles").unwrap_or(&[]);
        let t_third = (tiles_rom.len() * 8) / 3;
        let tile_layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &[t_third * 2, t_third, 0],
            x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135],
            y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
            char_increment: 256,
        };
        let tiles_gfx = DecodedGfx::decode_count(tiles_rom, &tile_layout, tiles_rom.len() / 96);

        let spr_rom = rom_set.region("sprites").unwrap_or(&[]);
        let s_half = (spr_rom.len() * 8) / 2;
        let spr_layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &[s_half + 4, s_half, 4, 0],
            x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267],
            y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240],
            char_increment: 512,
        };
        let sprites_gfx = DecodedGfx::decode_count(spr_rom, &spr_layout, spr_rom.len() / 128);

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
                fm_route: 0.20,
                ssg_route: 0.40,
            },
        );

        let mut drv = Self {
            desc: rom_set.desc,
            is_diamrun,
            main_rom,
            chars_gfx,
            tiles_gfx,
            sprites_gfx,
            main_cpu: M6809Cpu::new(),
            sound,
            work_ram: [0; 0x1E00],
            spr_ram: [0; 0x200],
            spr_buf: [0; 0x200],
            fg_ram: [0; 0x800],
            bg_ram: [0; 0x800],
            pal_hi: [0; 0x100],
            pal_lo: [0; 0x100],
            palette: Palette::new(256),
            scrollx: [0; 2],
            scrolly: [0; 2],
            rom_bank: 0,
            flip_screen: false,
            main_irq_pending: false,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            dsw1: if is_diamrun { 0x81 } else { 0xDF },
            dsw2: if is_diamrun { 0x07 } else { 0xFB },
            free_play: config.free_play,
            cpu_speed_percent: config.cpu_speed_percent,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn init_default_palette(&mut self) {
        for i in (0..256).step_by(4) {
            self.pal_hi[i] = 0x00;
            self.pal_lo[i] = 0x00;
            self.pal_hi[i + 1] = 0x55;
            self.pal_lo[i + 1] = 0x55;
            self.pal_hi[i + 2] = 0xAA;
            self.pal_lo[i + 2] = 0xAA;
            self.pal_hi[i + 3] = 0xFF;
            self.pal_lo[i + 3] = 0xFF;
        }
        self.rebuild_palette();
    }

    fn rebuild_palette(&mut self) {
        for i in 0..256 {
            let c = capcom_rgb444_rg_b(self.pal_hi[i], self.pal_lo[i]);
            self.palette.set_rgb(i, c[0], c[1], c[2]);
        }
    }

    fn render_bg_layer(&mut self, front_pass: bool) {
        let sx = (i32::from(self.scrollx[0]) + 256 * i32::from(self.scrollx[1])).rem_euclid(512);
        let sy = (i32::from(self.scrolly[0]) + 256 * i32::from(self.scrolly[1])).rem_euclid(512);
        let prio = if front_pass { 3u8 } else { 1u8 };

        for py in 0..SCREEN_H as i32 {
            let screen_y = if self.flip_screen { 239 - py } else { py + 16 };
            let map_y = (screen_y + sy) & 511;
            let tile_row = (map_y >> 4) as usize;
            let fine_y = (map_y & 15) as usize;

            for px in 0..SCREEN_W as i32 {
                let screen_x = if self.flip_screen { 255 - px } else { px };
                let map_x = (screen_x + sx) & 511;
                let tile_col = (map_x >> 4) as usize;
                let fine_x = (map_x & 15) as usize;

                // TILEMAP_SCAN_COLS: index = col * 32 + row
                let tidx = tile_col * 32 + tile_row;
                let attr = self.bg_ram[tidx + 0x400];
                let group = (attr >> 3) & 1;
                if front_pass && group == 0 {
                    continue;
                }
                let code = usize::from(self.bg_ram[tidx]) + (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x07);
                let fx = (attr & 0x10) != 0;
                let fy = (attr & 0x20) != 0;
                let tx = if fx { 15 - fine_x } else { fine_x };
                let ty = if fy { 15 - fine_y } else { fine_y };
                let pen = self.tiles_gfx.tile(code)[ty * 16 + tx];

                if front_pass {
                    // group 1: pens 0 and 6 are transparent in front pass
                    if pen == 0 || pen == 6 {
                        continue;
                    }
                } else if group == 1 && pen != 0 && pen != 6 {
                    continue;
                }
                let rgba = self.palette.get(color * 8 + usize::from(pen));
                self.fb.put_pixel_prio(px, py, rgba, prio);
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear(self.palette.get(0));
        self.render_bg_layer(false);

        // Sprites (reverse order from 0x1FC down to 0, step 4)
        let mut offs = self.spr_buf.len() - 4;
        loop {
            let attr = self.spr_buf[offs + 1];
            let mut sx = i32::from(self.spr_buf[offs + 3]) - 0x100 * i32::from(attr & 1);
            let mut sy = i32::from(self.spr_buf[offs + 2]);
            let mut fx = (attr & 0x04) != 0;
            let mut fy = (attr & 0x08) != 0;
            if self.flip_screen {
                sx = 240 - sx;
                sy = 240 - sy;
                fx = !fx;
                fy = !fy;
            }
            let dy = sy - 16;
            if sx > -16 && sx < SCREEN_W as i32 && dy > -16 && dy < SCREEN_H as i32 {
                let code = usize::from(self.spr_buf[offs]) + ((usize::from(attr) << 2) & 0x300);
                let color = usize::from((attr >> 4) & 3);
                let pixels = self.sprites_gfx.tile(code);
                self.fb.blit_indexed(
                    sx,
                    dy,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    0x40 + color * 16,
                    Some(15),
                    fx,
                    fy,
                    2,
                );
            }
            if offs == 0 {
                break;
            }
            offs -= 4;
        }

        self.render_bg_layer(true);

        // FG 32x32 8x8 chars (visible y = 16..240)
        for row in 0..32usize {
            for col in 0..32usize {
                let tidx = row * 32 + col;
                let attr = self.fg_ram[tidx + 0x400];
                let code = usize::from(self.fg_ram[tidx]) + (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let mut fx = (attr & 0x10) != 0;
                let mut fy = (attr & 0x20) != 0;
                let (dx, dy) = if self.flip_screen {
                    fx = !fx;
                    fy = !fy;
                    (((31 - col) * 8) as i32, ((31 - row) * 8) as i32 - 16)
                } else {
                    ((col * 8) as i32, (row * 8) as i32 - 16)
                };
                if dy <= -8 || dy >= SCREEN_H as i32 {
                    continue;
                }
                let pixels = self.chars_gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    0x80 + color * 4,
                    Some(3),
                    fx,
                    fy,
                    4,
                );
            }
        }
    }
}

impl ArcadeDriver for GngDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC6809 1.5MHz + Z80 3MHz + 2x YM2203 1.5MHz (Ghosts'n Goblins)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let base_cycles = ((MAIN_E_CLOCK_HZ as f64) / REFRESH_HZ).round() as u64;
        let frame_cycles = scale_cycles(base_cycles, self.cpu_speed_percent);
        let active_cycles = (frame_cycles * 224) / 262;
        let vblank_cycles = frame_cycles - active_cycles;

        let mut cpu = std::mem::replace(&mut self.main_cpu, M6809Cpu::new());
        {
            let mut ran = 0u64;
            while ran < active_cycles {
                let irq_was_ready = self.main_irq_pending && (cpu.cc & m6809_cc::I) == 0;
                cpu.set_irq(self.main_irq_pending);
                let mut bus = GngMainBus { drv: self, input };
                ran += u64::from(cpu.step(&mut bus));
                if irq_was_ready {
                    self.main_irq_pending = false;
                    cpu.set_irq(false);
                }
            }
        }

        // VBlank IRQ (HOLD_LINE)
        self.main_irq_pending = true;
        {
            let mut ran = 0u64;
            while ran < vblank_cycles {
                let irq_was_ready = self.main_irq_pending && (cpu.cc & m6809_cc::I) == 0;
                cpu.set_irq(self.main_irq_pending);
                let mut bus = GngMainBus { drv: self, input };
                ran += u64::from(cpu.step(&mut bus));
                if irq_was_ready {
                    self.main_irq_pending = false;
                    cpu.set_irq(false);
                }
            }
        }
        self.main_cpu = cpu;

        let _ = self.sound.step_frame(render_audio);

        if render_video {
            self.render_video();
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spr_ram.fill(0);
        self.spr_buf.fill(0);
        self.fg_ram.fill(0);
        self.bg_ram.fill(0);
        self.scrollx = [0; 2];
        self.scrolly = [0; 2];
        self.rom_bank = 0;
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.init_default_palette();
        self.sound.reset();
        if !self.is_diamrun {
            self.sound.set_reset(true);
        }
        let dummy = FrameInput::default();
        let mut cpu = M6809Cpu::new();
        {
            let mut bus = GngMainBus { drv: self, input: &dummy };
            cpu.reset(&mut bus);
        }
        self.main_cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        self.free_play = config.free_play;
        if config.dip_a != 0 {
            self.dsw1 = config.dip_a;
        }
        if config.dip_b != 0 {
            self.dsw2 = config.dip_b;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GNG1", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound.state(io);
            self.work_ram.state(io);
            self.spr_ram.state(io);
            self.spr_buf.state(io);
            self.fg_ram.state(io);
            self.bg_ram.state(io);
            self.pal_hi.state(io);
            self.pal_lo.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.rom_bank.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Ghosts'n Goblins / Diamond Run board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GngDriver::new(rom_set, config)?))
}
