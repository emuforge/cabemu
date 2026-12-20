//! Konami '88 Games / Konami '88 / Hyper Sports Special (`GX861`, 1988) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` custom CPU @ 3.000 MHz (`24 MHz / 8` E-clock)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` 3-layer tilemap + Konami `051960` / `051937` sprites +
//!   Konami `051316` 4bpp PSAC ROZ layer, 2048-entry big-endian xBGR555 palette (`320x224`, `ROT0`)
//! - Storage: 2 KiB battery-backed NVRAM (`0x3000..=0x37FF`)
//! - Sound: Yamaha YM2151 OPM + Dual NEC uPD7759 ADPCM speech synthesizers
//!
//! Hardware memory maps, callbacks, and DIP switches are derived from audited
//! MAME `mame0289` `88games.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{UPD7759, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051316, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite, k052109::K052109Tile,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE,
    new_k052109, new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami '88 Games boards.
pub const DRIVER_ID: &str = "konami_88games";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const YM_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 64.0;
const UPD_CLOCK_HZ: f64 = 640_000.0;
const UPD_STEP_CLOCKS: u32 = 16;
const UPD_STEP_RATE: f64 = UPD_CLOCK_HZ / (UPD_STEP_CLOCKS as f64);

#[inline]
fn tile_callback(layer: usize, bank: u8, code: usize, attr: u8) -> K052109Tile {
    const LAYER_COLORBASE: [usize; 3] = [1024 / 16, 0, 256 / 16];
    let final_code = code | (usize::from(attr & 0x0F) << 8) | (usize::from(bank) << 12);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xF0) >> 4);
    K052109Tile { code: final_code, color, flip_x: false, category: 0 }
}

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let priority = u32::from((color & 0x20) >> 5);
    K051960Sprite { code, color: 32 + usize::from(color & 0x0F), priority, shadow }
}

#[inline]
fn zoom_callback(code: usize, color: u8) -> (usize, usize) {
    let final_code = code | (usize::from(color & 0x07) << 8);
    let pal_idx = 48 + usize::from((color & 0x38) >> 3) + usize::from((color & 0x80) >> 4);
    (final_code, pal_idx * 16)
}

#[inline]
fn pack_88_pair(p_lo: ArcadePad, p_hi: ArcadePad) -> u8 {
    let mut v = 0xFFu8;
    if p_lo.has(ArcadePad::BTN1) {
        v &= !0x01;
    }
    if p_lo.has(ArcadePad::BTN2) {
        v &= !0x02;
    }
    if p_lo.has(ArcadePad::BTN3) {
        v &= !0x04;
    }
    if p_lo.has(ArcadePad::START) {
        v &= !0x08;
    }
    if p_hi.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if p_hi.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if p_hi.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    if p_hi.has(ArcadePad::START) {
        v &= !0x80;
    }
    v
}

struct Games88Main {
    main_rom: Vec<u8>,
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    zoom_rom: Vec<u8>,
    work_ram: Vec<u8>,
    work_ram_hi: Vec<u8>,
    nvram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    k051316: K051316,
    rom_bank: u8,
    palette_read_view: bool,
    videobank: bool,
    zoomreadroms: bool,
    priority: bool,
    sound_latch: u8,
    sound_irq_trigger: bool,
    main_irq_clear: bool,
    port_in0: u8,
    port_in1: u8,
    port_in2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Games88Main {
    fn read_k052109_051960(&mut self, offset: usize) -> u8 {
        if !self.k052109.rmrd_line {
            if (0x3800..0x3808).contains(&offset) {
                self.k051960.read_1937(offset - 0x3800, &self.sprite_rom, sprite_callback)
            } else if offset < 0x3C00 {
                self.k052109.read(offset, &self.char_rom, tile_callback)
            } else {
                self.k051960.read(offset - 0x3C00, &self.sprite_rom, sprite_callback)
            }
        } else {
            self.k052109.read(offset, &self.char_rom, tile_callback)
        }
    }

    fn write_k052109_051960(&mut self, offset: usize, val: u8) {
        if (0x3800..0x3808).contains(&offset) {
            let _ = self.k051960.write_1937(offset - 0x3800, val);
        } else if offset < 0x3C00 {
            let (_, _, clr_irq) = self.k052109.write(offset, val);
            if clr_irq {
                self.main_irq_clear = true;
            }
        } else {
            self.k051960.write(offset - 0x3C00, val);
        }
    }
}

impl Hd6309Bus for Games88Main {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => {
                let off = 0x10000 + usize::from(self.rom_bank & 0x07) * 0x2000 + a;
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x1000..=0x1FFF => {
                if self.palette_read_view {
                    self.palette.read_u8(a - 0x1000)
                } else {
                    let off = 0x10000 + usize::from(self.rom_bank & 0x07) * 0x2000 + a;
                    self.main_rom.get(off).copied().unwrap_or(0xFF)
                }
            }
            0x2000..=0x2FFF => self.work_ram[a - 0x2000],
            0x3000..=0x37FF => self.nvram[a - 0x3000],
            0x3800..=0x3FFF => {
                if self.videobank {
                    self.work_ram_hi[a - 0x3800]
                } else if self.zoomreadroms {
                    self.k051316.rom_r(a - 0x3800, &self.zoom_rom)
                } else {
                    self.k051316.read(a - 0x3800)
                }
            }
            0x5F94 => self.port_in0,
            0x5F95 => self.port_in1,
            0x5F96 => self.port_in2,
            0x5F97 => self.dsw1,
            0x5F9B => self.dsw2,
            0x4000..=0x7FFF => self.read_k052109_051960(a - 0x4000),
            0x8000..=0xFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x1000..=0x1FFF => self.palette.write_u8(a - 0x1000, val),
            0x2000..=0x2FFF => self.work_ram[a - 0x2000] = val,
            0x3000..=0x37FF => self.nvram[a - 0x3000] = val,
            0x3800..=0x3FFF => {
                if self.videobank {
                    self.work_ram_hi[a - 0x3800] = val;
                } else {
                    self.k051316.write(a - 0x3800, val);
                }
            }
            0x5F84 => {
                self.zoomreadroms = (val & 0x04) != 0;
            }
            0x5F88 => {} // watchdog
            0x5F8C => self.sound_latch = val,
            0x5F90 => self.sound_irq_trigger = true,
            0x5FC0..=0x5FCF => self.k051316.ctrl_w(a - 0x5FC0, val),
            0x4000..=0x7FFF => self.write_k052109_051960(a - 0x4000, val),
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.rom_bank = val & 0x07;
        self.palette_read_view = (val & 0x08) != 0;
        self.videobank = (val & 0x10) != 0;
        self.k052109.set_rmrd((val & 0x20) != 0);
        self.priority = (val & 0x80) != 0;
    }
}

struct Games88Sound {
    audio_rom: Vec<u8>,
    upd_rom: [Vec<u8>; 2],
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    speech_chip: u8,
    ym2151: Ym2151,
    upd7759: [Upd7759; 2],
}

impl Z80Bus for Games88Sound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000 => self.sound_latch,
            0xC000..=0xC001 => self.ym2151.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)] = val,
            0x9000 => {
                let idx = usize::from(self.speech_chip & 1);
                self.upd7759[idx].write_port(val);
            }
            0xC000 => self.ym2151.write_address(val),
            0xC001 => self.ym2151.write_data(val),
            0xE000 => {
                let idx = usize::from((val & 0x04) != 0);
                self.speech_chip = idx as u8;
                self.upd7759[idx].set_reset((val & 0x02) == 0);
                self.upd7759[idx].set_start((val & 0x01) != 0, &self.upd_rom[idx]);
            }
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
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }
}

/// Konami '88 Games / Konami '88 / Hyper Sports Special arcade board driver.
pub struct Games88Driver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: Games88Main,
    sound: Games88Sound,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    zoom_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    upd_frac: f64,
    ym_buf: Vec<i16>,
    upd_buf: [Vec<i16>; 2],
    audio_out: Vec<i16>,
}

impl Games88Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let zoom_rom = rom_set.require_region("k051316")?.to_vec();
        let upd1_rom = rom_set.require_region("upd1")?.to_vec();
        let upd2_rom = rom_set.require_region("upd2")?.to_vec();

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);
        let zoom_gfx = GfxBank::decode_k051316(&zoom_rom, 4);

        let main = Games88Main {
            main_rom,
            char_rom,
            sprite_rom,
            zoom_rom,
            work_ram: vec![0; 0x1000],
            work_ram_hi: vec![0; 0x800],
            nvram: vec![0; 0x800],
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            k051316: K051316::new(4, 0, 0),
            rom_bank: 0,
            palette_read_view: false,
            videobank: false,
            zoomreadroms: false,
            priority: false,
            sound_latch: 0,
            sound_irq_trigger: false,
            main_irq_clear: false,
            port_in0: 0xFF,
            port_in1: 0xFF,
            port_in2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x7B,
        };

        let sound = Games88Sound {
            audio_rom,
            upd_rom: [upd1_rom, upd2_rom],
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            speech_chip: 0,
            ym2151: Ym2151::new(),
            upd7759: [Upd7759::new(UpdMode::Standalone), Upd7759::new(UpdMode::Standalone)],
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            sprite_gfx,
            zoom_gfx,
            surface: KonamiSurface::new(320, 224, 0, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sound_frac: 0.0,
            ym_frac: 0.0,
            upd_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
            upd_buf: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
            audio_out: Vec::new(),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let mut dsw1 = 0xFFu8;
        if self.config.free_play {
            dsw1 &= 0xF0;
        }
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        // Upright (0x02), unused bits 0,3,4 high (0x19), Demo Sounds On (0x00)
        self.main.dsw1 = dsw1;
        self.main.dsw2 = 0x1B | diff_bits;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut in0 = 0xFFu8;
        if input.pads[0].has(ArcadePad::COIN) {
            in0 &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            in0 &= !0x02;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            in0 &= !0x04;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            in0 &= !0x40;
        }
        self.main.port_in0 = in0;
        self.main.port_in1 = pack_88_pair(input.pads[0], input.pads[1]);
        self.main.port_in2 = pack_88_pair(input.pads[2], input.pads[3]);
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);
        if self.main.priority {
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_FIX,
                &self.tile_gfx,
                &self.main.palette,
                true,
                None,
                0,
                0xFF,
                tile_callback,
            );
            self.main.k051960.draw_sprites(
                &mut self.surface,
                &self.sprite_gfx,
                &self.main.palette,
                1,
                1,
                sprite_callback,
            );
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_B,
                &self.tile_gfx,
                &self.main.palette,
                false,
                None,
                0,
                0xFF,
                tile_callback,
            );
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &self.tile_gfx,
                &self.main.palette,
                false,
                None,
                0,
                0xFF,
                tile_callback,
            );
            self.main.k051960.draw_sprites(
                &mut self.surface,
                &self.sprite_gfx,
                &self.main.palette,
                0,
                0,
                sprite_callback,
            );
            self.main.k051316.zoom_draw(
                &mut self.surface,
                &self.zoom_gfx,
                &self.main.palette,
                false,
                0,
                0xFF,
                zoom_callback,
            );
        } else {
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_B,
                &self.tile_gfx,
                &self.main.palette,
                true,
                None,
                0,
                0xFF,
                tile_callback,
            );
            self.main.k051316.zoom_draw(
                &mut self.surface,
                &self.zoom_gfx,
                &self.main.palette,
                false,
                0,
                0xFF,
                zoom_callback,
            );
            self.main.k051960.draw_sprites(
                &mut self.surface,
                &self.sprite_gfx,
                &self.main.palette,
                0,
                0,
                sprite_callback,
            );
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &self.tile_gfx,
                &self.main.palette,
                false,
                None,
                0,
                0xFF,
                tile_callback,
            );
            self.main.k051960.draw_sprites(
                &mut self.surface,
                &self.sprite_gfx,
                &self.main.palette,
                1,
                1,
                sprite_callback,
            );
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_FIX,
                &self.tile_gfx,
                &self.main.palette,
                false,
                None,
                0,
                0xFF,
                tile_callback,
            );
        }
    }
}

impl ArcadeDriver for Games88Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX861: K052001 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, K051316, YM2151, 2x uPD7759"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();
        self.upd_buf[0].clear();
        self.upd_buf[1].clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let ym_per_line = YM_SAMPLE_RATE / line_hz;
        let upd_per_line = UPD_STEP_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.main.k051960.tick_busy();
            if line == K052109_VBLANK_LINE {
                self.main.k051960.vblank_dma();
                if self.main.k052109.irq_enabled() {
                    self.main_cpu.set_irq(true);
                }
            }

            self.main_frac += main_per_line;
            while self.main_frac >= 1.0 {
                let cyc = self.main_cpu.step(&mut self.main);
                self.main_frac -= f64::from(cyc);
                if self.main.main_irq_clear {
                    self.main.main_irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                if self.main.sound_irq_trigger {
                    self.main.sound_irq_trigger = false;
                    self.sound.sound_latch = self.main.sound_latch;
                    self.sound.irq_pending = true;
                }
            }
            self.sound.sound_latch = self.main.sound_latch;

            self.sound_frac += sound_per_line;
            let z80_budget = self.sound_frac.floor() as u64;
            if z80_budget > 0 {
                self.sound_frac -= z80_budget as f64;
                let target = self.sound_cpu.cycles().wrapping_add(z80_budget);
                self.sound_cpu.run(&mut self.sound, target);
            }

            self.ym_frac += ym_per_line;
            let ym_n = self.ym_frac.floor() as u32;
            if ym_n > 0 {
                self.ym_frac -= f64::from(ym_n);
                if render_audio {
                    for _ in 0..ym_n {
                        let (l, r) = self.sound.ym2151.step_sample();
                        self.ym_buf.push(l);
                        self.ym_buf.push(r);
                    }
                } else {
                    self.sound.ym2151.step_timers_only(ym_n);
                }
            }

            self.upd_frac += upd_per_line;
            let upd_n = self.upd_frac.floor() as u32;
            if upd_n > 0 {
                self.upd_frac -= f64::from(upd_n);
                for _ in 0..upd_n {
                    let s0 =
                        self.sound.upd7759[0].step_clocks(UPD_STEP_CLOCKS, &self.sound.upd_rom[0]);
                    let s1 =
                        self.sound.upd7759[1].step_clocks(UPD_STEP_CLOCKS, &self.sound.upd_rom[1]);
                    if render_audio {
                        self.upd_buf[0].push(s0);
                        self.upd_buf[1].push(s1);
                    }
                }
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_sum(&self.ym_buf, route(0.75, YM2151));
            self.mixer.mix_resampled_mono(&self.upd_buf[0], route(0.30, UPD7759));
            self.mixer.mix_resampled_mono(&self.upd_buf[1], route(0.30, UPD7759));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.work_ram_hi.fill(0);
        // Preserve NVRAM across reset
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k051960.reset();
        self.main.k051316.reset();
        self.main.rom_bank = 0;
        self.main.palette_read_view = false;
        self.main.videobank = false;
        self.main.zoomreadroms = false;
        self.main.priority = false;
        self.main.sound_latch = 0;
        self.main.sound_irq_trigger = false;
        self.main.main_irq_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.speech_chip = 0;
        self.sound.ym2151.reset();
        for chip in &mut self.sound.upd7759 {
            chip.reset();
            chip.set_reset(true);
        }

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.ym_frac = 0.0;
        self.upd_frac = 0.0;
        self.audio_out.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.update_dips();
    }

    fn fast_boot_frames(&self) -> usize {
        180
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"88GM", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.work_ram_hi);
            io.bytes(&mut self.main.nvram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.k051316.state(io);
            self.main.rom_bank.state(io);
            self.main.palette_read_view.state(io);
            self.main.videobank.state(io);
            self.main.zoomreadroms.state(io);
            self.main.priority.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_trigger.state(io);
            self.main.main_irq_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.speech_chip.state(io);
            self.sound.ym2151.state(io);
            self.sound.upd7759[0].state(io);
            self.sound.upd7759[1].state(io);

            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
            self.upd_frac.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.main.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.main.nvram.len());
        self.main.nvram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami '88 Games driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Games88Driver::new(rom_set, config)?))
}
