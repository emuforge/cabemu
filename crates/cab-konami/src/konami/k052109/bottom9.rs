//! Konami Bottom of the Ninth / Main Stadium (`GX891`, 1989) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` (`051961`) 3-layer tilemap + Konami `051960` / `051937` sprites +
//!   Konami `051316` 4bpp PSAC ROZ layer, 1024-entry big-endian xBGR555 palette (`288x224`, `ROT0`)
//! - Sound: Dual Konami `007232` PCM @ 3.579545 MHz (with 8x/frame Z80 NMI timer)
//!
//! Hardware memory maps, callbacks, and DIP switches are derived from audited
//! MAME `mame0289` `bottom9.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K007232;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051316, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite, k052109::K052109Tile,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1,
    PMASK_2, PMASK_4, new_k052109, new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Bottom of the Ninth / Main Stadium boards.
pub const DRIVER_ID: &str = "konami_bottom9";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const K7232_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;

#[inline]
fn tile_callback(layer: usize, _bank: u8, code: usize, attr: u8) -> K052109Tile {
    const LAYER_COLORBASE: [usize; 3] = [0, 0, 256 / 16];
    let final_code = code | (usize::from(attr & 0x3F) << 8);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xC0) >> 6);
    K052109Tile { code: final_code, color, flip_x: false, category: 0 }
}

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let mut priority = PMASK_4;
    if (color & 0x10) != 0 {
        priority |= PMASK_1;
    }
    if (color & 0x20) == 0 {
        priority |= PMASK_2;
    }
    K051960Sprite { code, color: 32 + usize::from(color & 0x0F), priority, shadow }
}

#[inline]
fn zoom_callback(code: usize, color: u8) -> (usize, usize) {
    let final_code = code | (usize::from(color & 0x03) << 8);
    let pal_idx = 48 + usize::from((color & 0x3C) >> 2);
    (final_code, pal_idx * 16)
}

#[inline]
fn pack_konami_alt(pad: ArcadePad, include_btn3: bool) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::START) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x40;
    }
    if include_btn3 && pad.has(ArcadePad::BTN3) {
        v &= !0x80;
    }
    v
}

struct Bottom9Main {
    main_rom: Vec<u8>,
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    zoom_rom: Vec<u8>,
    work_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    k051316: K051316,
    rom_bank: u8,
    video_enable: bool,
    ram_bank_bit5: bool,
    k051316_rom_read: bool,
    sound_latch: u8,
    sound_irq_trigger: bool,
    main_irq_clear: bool,
    port_system: u8,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Bottom9Main {
    fn write_1f90(&mut self, val: u8) {
        self.k052109.set_rmrd((val & 0x04) != 0);
        self.video_enable = (val & 0x08) == 0;
        self.k051316_rom_read = (val & 0x10) != 0;
        self.ram_bank_bit5 = (val & 0x20) != 0;
    }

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

impl Hd6309Bus for Bottom9Main {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF if !self.ram_bank_bit5 => {
                if self.k051316_rom_read {
                    self.k051316.rom_r(a, &self.zoom_rom)
                } else {
                    self.k051316.read(a)
                }
            }
            0x1FD0 => self.port_system,
            0x1FD1 => self.port_p1,
            0x1FD2 => self.port_p2,
            0x1FD3 => self.dsw1,
            0x1FE0 => self.dsw2,
            0x2000..=0x27FF if !self.ram_bank_bit5 => self.palette.read_u8(a - 0x2000),
            0x0000..=0x3FFF => self.read_k052109_051960(a),
            0x4000..=0x5FFF => self.work_ram[a - 0x4000],
            0x6000..=0x7FFF => {
                let off = (usize::from(self.rom_bank) % 12) * 0x2000 + (a - 0x6000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => {
                let off = 0x18000 + (a - 0x8000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF if !self.ram_bank_bit5 => self.k051316.write(a, val),
            0x1F80 => {
                self.rom_bank =
                    if (val & 0x10) != 0 { 8 + ((val & 0x06) >> 1) } else { (val & 0x0E) >> 1 };
            }
            0x1F90 => self.write_1f90(val),
            0x1FA0 => {} // watchdog
            0x1FB0 => self.sound_latch = val,
            0x1FC0 => self.sound_irq_trigger = true,
            0x1FF0..=0x1FFF => self.k051316.ctrl_w(a - 0x1FF0, val),
            0x2000..=0x27FF if !self.ram_bank_bit5 => self.palette.write_u8(a - 0x2000, val),
            0x0000..=0x3FFF => self.write_k052109_051960(a, val),
            0x4000..=0x5FFF => self.work_ram[a - 0x4000] = val,
            _ => {}
        }
    }
}

struct Bottom9Sound {
    audio_rom: Vec<u8>,
    pcm_rom: [Vec<u8>; 2],
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    nmi_enable: bool,
    k007232: [K007232; 2],
}

impl Z80Bus for Bottom9Sound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000..=0xA00D => self.k007232[0].read((addr - 0xA000) as u8, Some(&self.pcm_rom[0])),
            0xB000..=0xB00D => self.k007232[1].read((addr - 0xB000) as u8, Some(&self.pcm_rom[1])),
            0xD000 => self.sound_latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)] = val,
            0x9000 => {
                self.k007232[0].set_bank(
                    u32::from(val & 0x03) * 0x20000,
                    u32::from((val >> 2) & 0x03) * 0x20000,
                );
                self.k007232[1].set_bank(
                    u32::from((val >> 4) & 0x03) * 0x20000,
                    u32::from((val >> 6) & 0x03) * 0x20000,
                );
            }
            0xA000..=0xA00D => {
                let reg = (addr - 0xA000) as u8;
                self.k007232[0].write(reg, val, Some(&self.pcm_rom[0]));
                if reg == 0x0C {
                    let v0 = (val >> 4) & 0x0F;
                    let v1 = val & 0x0F;
                    self.k007232[0].set_volume(0, v0, v0);
                    self.k007232[0].set_volume(1, v1, v1);
                }
            }
            0xB000..=0xB00D => {
                let reg = (addr - 0xB000) as u8;
                self.k007232[1].write(reg, val, Some(&self.pcm_rom[1]));
                if reg == 0x0C {
                    let v0 = (val >> 4) & 0x0F;
                    let v1 = val & 0x0F;
                    self.k007232[1].set_volume(0, v0, v0);
                    self.k007232[1].set_volume(1, v1, v1);
                }
            }
            0xF000 => self.nmi_enable = (val & 0x01) != 0,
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

/// Konami Bottom of the Ninth / Main Stadium (`GX891`) arcade board driver.
pub struct Bottom9Driver {
    desc: &'static RomSetDesc,
    is_mstadium: bool,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: Bottom9Main,
    sound: Bottom9Sound,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    zoom_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sound_frac: f64,
    pcm_frac: f64,
    pcm_buf: [Vec<i16>; 2],
    audio_out: Vec<i16>,
}

impl Bottom9Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_mstadium = rom_set.desc.shortname == "mstadium";
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let zoom_rom = rom_set.require_region("k051316")?.to_vec();
        let pcm1_rom = rom_set.require_region("k007232_1")?.to_vec();
        let pcm2_rom = rom_set.require_region("k007232_2")?.to_vec();

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);
        let zoom_gfx = GfxBank::decode_k051316(&zoom_rom, 4);

        let main = Bottom9Main {
            main_rom,
            char_rom,
            sprite_rom,
            zoom_rom,
            work_ram: vec![0; 0x2000],
            palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            k051316: K051316::new(4, 0, 0),
            rom_bank: 0,
            video_enable: true,
            ram_bank_bit5: false,
            k051316_rom_read: false,
            sound_latch: 0,
            sound_irq_trigger: false,
            main_irq_clear: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x4C,
        };

        let sound = Bottom9Sound {
            audio_rom,
            pcm_rom: [pcm1_rom, pcm2_rom],
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            nmi_enable: false,
            k007232: [K007232::with_clock(SOUND_CLOCK_U32), K007232::with_clock(SOUND_CLOCK_U32)],
        };

        let mut drv = Self {
            desc: rom_set.desc,
            is_mstadium,
            main_cpu: Hd6309::with_variant(Variant::Hd6309),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            sprite_gfx,
            zoom_gfx,
            surface: KonamiSurface::new(288, 224, 16, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sound_frac: 0.0,
            pcm_frac: 0.0,
            pcm_buf: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
            audio_out: Vec::new(),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        self.main.dsw1 = 0xFF;
        self.main.dsw2 =
            if self.is_mstadium { 0x01 | 0x08 | 0x10 | diff_bits } else { 0x04 | 0x08 | diff_bits };
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut sys = 0xFFu8;
        if input.pads[0].has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            sys &= !0x04;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            sys &= !0x40;
        }
        self.main.port_system = sys;
        self.main.port_p1 = pack_konami_alt(input.pads[0], self.is_mstadium);
        self.main.port_p2 = pack_konami_alt(input.pads[1], self.is_mstadium);
    }

    fn render_video(&mut self) {
        self.surface.clear(self.main.palette.get(0));
        if !self.main.video_enable {
            return;
        }
        self.main.k051316.zoom_draw(
            &mut self.surface,
            &self.zoom_gfx,
            &self.main.palette,
            false,
            1,
            0xFF,
            zoom_callback,
        );
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_B,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            2,
            2,
            tile_callback,
        );
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_A,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            4,
            4,
            tile_callback,
        );
        self.main.k051960.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.main.palette,
            -1,
            -1,
            sprite_callback,
        );
    }
}

impl ArcadeDriver for Bottom9Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX891: HD6309E @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, K051316, 2x K007232"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.pcm_buf[0].clear();
        self.pcm_buf[1].clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let pcm_per_line = K7232_SAMPLE_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.main.k051960.tick_busy();
            if line == K052109_VBLANK_LINE {
                self.main.k051960.vblank_dma();
                if self.main.k052109.irq_enabled() {
                    self.main_cpu.set_irq(true);
                }
            }
            if (line & 0x1F) == 0x10 && self.sound.nmi_enable {
                self.sound_cpu.nmi();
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

            self.pcm_frac += pcm_per_line;
            let pcm_n = self.pcm_frac.floor() as u32;
            if pcm_n > 0 {
                self.pcm_frac -= f64::from(pcm_n);
                for _ in 0..pcm_n {
                    let (l0, r0) = self.sound.k007232[0].step_sample_stereo(&self.sound.pcm_rom[0]);
                    let (l1, r1) = self.sound.k007232[1].step_sample_stereo(&self.sound.pcm_rom[1]);
                    if render_audio {
                        self.pcm_buf[0].push(l0);
                        self.pcm_buf[0].push(r0);
                        self.pcm_buf[1].push(l1);
                        self.pcm_buf[1].push(r1);
                    }
                }
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_sum(&self.pcm_buf[0], route(0.40, K007232));
            self.mixer.mix_resampled_sum(&self.pcm_buf[1], route(0.40, K007232));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k051960.reset();
        self.main.k051316.reset();
        self.main.rom_bank = 0;
        self.main.write_1f90(0);
        self.main.sound_latch = 0;
        self.main.sound_irq_trigger = false;
        self.main.main_irq_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.nmi_enable = false;
        self.sound.k007232[0].reset();
        self.sound.k007232[1].reset();

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.pcm_frac = 0.0;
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
        io.section(*b"BTM9", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.k051316.state(io);
            self.main.rom_bank.state(io);
            self.main.video_enable.state(io);
            self.main.ram_bank_bit5.state(io);
            self.main.k051316_rom_read.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_trigger.state(io);
            self.main.main_irq_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.nmi_enable.state(io);
            self.sound.k007232[0].state(io);
            self.sound.k007232[1].state(io);

            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.pcm_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami Bottom of the Ninth / Main Stadium driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Bottom9Driver::new(rom_set, config)?))
}
