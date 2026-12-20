//! Invi Image Egg Hunt (`egghunt`) arcade board driver (Mitchell-like hardware).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/capcom/egghunt.cpp`, BSD-3-Clause, copyright David Haywood).
//!
//! - Main CPU: Z80 at 6.0 MHz (`12 MHz / 2`), VBlank IRQ.
//! - Sound CPU: Z80 at 6.0 MHz (`12 MHz / 2`), IRQ on soundlatch write, OKI MSM6295 at 1.056 MHz (Pin 7 high).
//! - Video: 384x240 visible from 512x256 (`64..448, 8..248`), 64x32 8x8 4bpp tilemap,
//!   127 16x16 4bpp sprites, xRGB_555 palette RAM (`$C000-$C7FF`), banked BG/Sprite RAM (`$D000-$DFFF`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette, rgb555_to_rgba};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DecodedGfx, GfxLayout, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Egg Hunt hardware.
pub const DRIVER_ID: &str = "egghunt";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 240;
const CPU_CLOCK_HZ: u64 = 6_000_000;
const OKI_CLOCK_HZ: u64 = 1_056_000;
const REFRESH_HZ: f64 = 60.0;

struct MainBus<'a> {
    drv: &'a mut EgghuntDriver,
    input: &'a FrameInput,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.drv.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.drv.pal_ram[usize::from(addr & 0x7FF)],
            0xC800..=0xCFFF => self.drv.at_ram[usize::from(addr & 0x7FF)],
            0xD000..=0xDFFF => {
                let off = usize::from(addr & 0xFFF);
                if self.drv.vidram_bank != 0 { self.drv.spr_ram[off] } else { self.drv.bg_ram[off] }
            }
            0xE000..=0xFFFF => self.drv.work_ram[usize::from(addr & 0x1FFF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xC7FF => {
                let idx = usize::from(addr & 0x7FF);
                self.drv.pal_ram[idx] = val;
                let pair = idx & !1;
                let word = u16::from_le_bytes([self.drv.pal_ram[pair], self.drv.pal_ram[pair + 1]]);
                let rgba = rgb555_to_rgba(word);
                self.drv.palette.set_rgb(pair >> 1, rgba[0], rgba[1], rgba[2]);
            }
            0xC800..=0xCFFF => self.drv.at_ram[usize::from(addr & 0x7FF)] = val,
            0xD000..=0xDFFF => {
                let off = usize::from(addr & 0xFFF);
                if self.drv.vidram_bank != 0 {
                    self.drv.spr_ram[off] = val;
                } else {
                    self.drv.bg_ram[off] = val;
                }
            }
            0xE000..=0xFFFF => self.drv.work_ram[usize::from(addr & 0x1FFF)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        match port & 0xFF {
            0x00 => self.drv.dsw1,
            0x01 => {
                let mut v = 0xFFu8;
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x08;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                v
            }
            0x02 | 0x03 => {
                let p = if (port & 0xFF) == 0x02 { p1 } else { p2 };
                let mut v = 0xFFu8;
                if p.has(ArcadePad::BTN2) {
                    v &= !0x04;
                }
                if p.has(ArcadePad::BTN1) {
                    v &= !0x08;
                }
                if p.has(ArcadePad::RIGHT) {
                    v &= !0x10;
                }
                if p.has(ArcadePad::LEFT) {
                    v &= !0x20;
                }
                if p.has(ArcadePad::DOWN) {
                    v &= !0x40;
                }
                if p.has(ArcadePad::UP) {
                    v &= !0x80;
                }
                v
            }
            0x04 => self.drv.dsw2,
            0x06 => 0xFF,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.drv.vidram_bank = val & 1,
            0x01 => self.drv.gfx_banking = val & 0x33,
            0x03 => {
                self.drv.soundlatch = val;
                self.drv.sound_irq_pending = true;
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.main_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.main_irq_pending = false;
        0xFF
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x1000],
    oki: &'a mut Oki6295,
    oki_rom: &'a [u8],
    oki_banking: &'a mut u8,
    soundlatch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xE000 => self.soundlatch,
            0xE001 => *self.oki_banking,
            0xE004 => self.oki.read_status(),
            0xF000..=0xFFFF => self.ram[usize::from(addr & 0xFFF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xE001 => *self.oki_banking = val,
            0xE004 => {
                let bank = usize::from((*self.oki_banking >> 4) & 1);
                let base = bank * 0x40000;
                let end = (base + 0x40000).min(self.oki_rom.len());
                let slice =
                    if base < self.oki_rom.len() { &self.oki_rom[base..end] } else { self.oki_rom };
                self.oki.write(val, slice);
            }
            0xF000..=0xFFFF => self.ram[usize::from(addr & 0xFFF)] = val,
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

/// Egg Hunt arcade board driver.
pub struct EgghuntDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    bg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    work_ram: [u8; 0x2000],
    audio_ram: [u8; 0x1000],
    bg_ram: [u8; 0x1000],
    spr_ram: [u8; 0x1000],
    at_ram: [u8; 0x800],
    pal_ram: [u8; 0x800],
    palette: Palette,

    vidram_bank: u8,
    gfx_banking: u8,
    oki_banking: u8,
    soundlatch: u8,
    main_irq_pending: bool,
    sound_irq_pending: bool,

    oki: Oki6295,
    oki_clock_accum: u64,
    oki_buf: Vec<i16>,
    mixer: AudioMixer,
    fb: Framebuffer,

    dsw1: u8,
    dsw2: u8,
    cpu_speed_percent: u32,
}

impl EgghuntDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        // Both gfx1 and gfx2 carry ROMREGION_INVERT in MAME.
        let gfx1_inv: Vec<u8> = rom_set.region("gfx1").unwrap_or(&[]).iter().map(|b| !b).collect();
        let gfx2_inv: Vec<u8> = rom_set.region("gfx2").unwrap_or(&[]).iter().map(|b| !b).collect();

        let q1 = (gfx1_inv.len() * 8) / 4;
        let bg_layout = GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &[q1 * 2, q1 * 3, 0, q1],
            x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7],
            y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56],
            char_increment: 64,
        };
        let bg_gfx = DecodedGfx::decode_count(&gfx1_inv, &bg_layout, gfx1_inv.len() / 32);

        let q2 = (gfx2_inv.len() * 8) / 4;
        let spr_layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &[q2 * 2, q2 * 3, 0, q2],
            x_offsets: &[4, 5, 6, 7, 0, 1, 2, 3, 132, 133, 134, 135, 128, 129, 130, 131],
            y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
            char_increment: 256,
        };
        let spr_gfx = DecodedGfx::decode_count(&gfx2_inv, &spr_layout, gfx2_inv.len() / 128);

        let mut drv = Self {
            desc: rom_set.desc,
            main_rom,
            audio_rom,
            oki_rom,
            bg_gfx,
            spr_gfx,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            work_ram: [0; 0x2000],
            audio_ram: [0; 0x1000],
            bg_ram: [0; 0x1000],
            spr_ram: [0; 0x1000],
            at_ram: [0; 0x800],
            pal_ram: [0; 0x800],
            palette: Palette::new(1024),
            vidram_bank: 0,
            gfx_banking: 0,
            oki_banking: 0,
            soundlatch: 0,
            main_irq_pending: false,
            sound_irq_pending: false,
            oki: Oki6295::new(true),
            oki_clock_accum: 0,
            oki_buf: Vec::with_capacity(256),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            dsw1: 0x7F,
            dsw2: 0x7F,
            cpu_speed_percent: config.cpu_speed_percent,
        };
        drv.apply_config(config);
        Ok(drv)
    }

    fn rebuild_palette(&mut self) {
        for i in 0..1024 {
            let word = u16::from_le_bytes([self.pal_ram[i * 2], self.pal_ram[i * 2 + 1]]);
            let rgba = rgb555_to_rgba(word);
            self.palette.set_rgb(i, rgba[0], rgba[1], rgba[2]);
        }
    }

    fn render_video(&mut self) {
        self.fb.clear(self.palette.get(0));
        for row in 0..32usize {
            for col in 0..64usize {
                let dx = (col * 8) as i32 - 64;
                let dy = (row * 8) as i32 - 8;
                if dx <= -8 || dx >= SCREEN_W as i32 || dy <= -8 || dy >= SCREEN_H as i32 {
                    continue;
                }
                let idx = row * 64 + col;
                let mut code = (usize::from(self.bg_ram[idx * 2 + 1]) << 8)
                    | usize::from(self.bg_ram[idx * 2]);
                code &= 0x3FFF;
                if (code & 0x2000) != 0 {
                    match self.gfx_banking & 3 {
                        2 => code += 0x2000,
                        3 => code += 0x4000,
                        _ => {}
                    }
                }
                let color = usize::from(self.at_ram[idx] & 0x3F);
                let pixels = self.bg_gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    color * 16,
                    None,
                    false,
                    false,
                    1,
                );
            }
        }

        let mut offs = 0x1000 - 0x40;
        loop {
            let mut code = usize::from(self.spr_ram[offs]);
            let attr = self.spr_ram[offs + 1];
            let color = usize::from(attr & 0x0F);
            let sx = i32::from(self.spr_ram[offs + 3]) + ((i32::from(attr & 0x10)) << 4);
            let sy = ((i32::from(self.spr_ram[offs + 2]) + 8) & 0xFF) - 8;
            code += usize::from(attr & 0xE0) << 3;
            if (attr & 0xE0) != 0 {
                match self.gfx_banking & 0x30 {
                    0x20 => code += 0x400,
                    0x30 => code += 0x800,
                    _ => {}
                }
            }
            let dx = sx - 64;
            let dy = sy - 8;
            if dx > -16 && dx < SCREEN_W as i32 && dy > -16 && dy < SCREEN_H as i32 {
                let pixels = self.spr_gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    color * 16,
                    Some(15),
                    false,
                    false,
                    2,
                );
            }
            if offs == 0 {
                break;
            }
            offs -= 0x20;
        }
    }
}

impl ArcadeDriver for EgghuntDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "2x Z80 6MHz + OKI6295 1.056MHz (Egg Hunt)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let frame_cycles = scale_cycles(CPU_CLOCK_HZ / 60, self.cpu_speed_percent);
        let target_main = self.main_cpu.cycles().saturating_add(frame_cycles);
        self.main_irq_pending = true;
        {
            let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
            let mut bus = MainBus { drv: self, input };
            cpu.run(&mut bus, target_main);
            self.main_cpu = cpu;
        }

        let audio_cycles = CPU_CLOCK_HZ / 60;
        let target_audio = self.audio_cpu.cycles().saturating_add(audio_cycles);
        {
            let mut acpu = std::mem::replace(&mut self.audio_cpu, crate::z80::power_on());
            let mut abus = SoundBus {
                rom: &self.audio_rom,
                ram: &mut self.audio_ram,
                oki: &mut self.oki,
                oki_rom: &self.oki_rom,
                oki_banking: &mut self.oki_banking,
                soundlatch: self.soundlatch,
                irq_pending: &mut self.sound_irq_pending,
            };
            acpu.run(&mut abus, target_audio);
            self.audio_cpu = acpu;
        }

        let out_frames = (DEFAULT_SAMPLE_RATE as f64 / REFRESH_HZ).round() as usize;
        self.mixer.begin_frame(out_frames);
        self.oki_buf.clear();
        self.oki_clock_accum += OKI_CLOCK_HZ;
        let oki_div = 132 * 60;
        let oki_samples = (self.oki_clock_accum / oki_div) as usize;
        self.oki_clock_accum %= oki_div;
        let bank = usize::from((self.oki_banking >> 4) & 1);
        let base = bank * 0x40000;
        let end = (base + 0x40000).min(self.oki_rom.len());
        let oki_slice =
            if base < self.oki_rom.len() { &self.oki_rom[base..end] } else { &self.oki_rom[..] };
        for _ in 0..oki_samples {
            let s = self.oki.step_sample(oki_slice);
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
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.work_ram.fill(0);
        self.audio_ram.fill(0);
        self.bg_ram.fill(0);
        self.spr_ram.fill(0);
        self.at_ram.fill(0);
        self.pal_ram.fill(0);
        self.palette = Palette::new(1024);
        self.vidram_bank = 0;
        self.gfx_banking = 0;
        self.oki_banking = 0;
        self.soundlatch = 0;
        self.main_irq_pending = false;
        self.sound_irq_pending = false;
        self.oki.reset();
        self.oki_clock_accum = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        self.dsw1 = if config.dip_a != 0 { config.dip_a } else { 0x7F };
        self.dsw2 = if config.dip_b != 0 { config.dip_b } else { 0x7F };
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EGGH", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.work_ram.state(io);
            self.audio_ram.state(io);
            self.bg_ram.state(io);
            self.spr_ram.state(io);
            self.at_ram.state(io);
            self.pal_ram.state(io);
            self.vidram_bank.state(io);
            self.gfx_banking.state(io);
            self.oki_banking.state(io);
            self.soundlatch.state(io);
            self.main_irq_pending.state(io);
            self.sound_irq_pending.state(io);
            self.oki.state(io);
            self.oki_clock_accum.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs an Egg Hunt board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(EgghuntDriver::new(rom_set, config)?))
}
