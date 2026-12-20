//! Konami Crime Fighters (`GX821`, 1989) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` custom CPU @ 3.000 MHz (`24 MHz / 8` E-clock)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` 3-layer tilemap generator + Konami `051960` / `051937`
//!   sprite generator, 512-entry big-endian xBGR555 palette (`320x224`, `ROT0`)
//! - Sound: Yamaha YM2151 OPM + Konami `007232` dual-channel PCM @ 3.579545 MHz
//!
//! Hardware memory maps, callbacks, and DIP switches are derived from audited
//! MAME `mame0289` `crimfght.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K007232;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite, k052109::K052109Tile,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1,
    PMASK_2, PMASK_4, new_k052109, new_mixer, pack_konami_player,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Crime Fighters boards.
pub const DRIVER_ID: &str = "konami_crimfght";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const YM_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 64.0;
const K7232_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;

#[inline]
fn tile_callback(layer: usize, bank: u8, code: usize, attr: u8) -> K052109Tile {
    let flip_x = (attr & 0x20) != 0;
    let final_code = code | (usize::from(attr & 0x1F) << 8) | (usize::from(bank) << 13);
    let color = layer * 4 + usize::from((attr & 0xC0) >> 6);
    K052109Tile { code: final_code, color, flip_x, category: 0 }
}

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let priority = match color & 0x70 {
        0x10 => 0x00,
        0x00 => PMASK_4,
        0x40 => PMASK_4 | PMASK_2,
        0x20 | 0x60 => PMASK_4 | PMASK_2 | PMASK_1,
        0x50 => PMASK_2,
        0x30 | 0x70 => PMASK_2 | PMASK_1,
        _ => 0x00,
    };
    K051960Sprite { code, color: 16 + usize::from(color & 0x0F), priority, shadow }
}

struct CrimfghtMain {
    main_rom: Vec<u8>,
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    work_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    rom_bank: u8,
    woco: bool,
    rmrd: bool,
    init: bool,
    sound_latch: u8,
    sound_irq_trigger: bool,
    main_irq_clear: bool,
    port_system: u8,
    port_p: [u8; 4],
    dsw1: u8,
    dsw2: u8,
    dsw3_low: u8,
}

impl CrimfghtMain {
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
            let (clr_irq, _, _) = self.k051960.write_1937(offset - 0x3800, val);
            if clr_irq {
                self.main_irq_clear = true;
            }
        } else if offset < 0x3C00 {
            let _ = self.k052109.write(offset, val);
        } else {
            self.k051960.write(offset - 0x3C00, val);
        }
    }
}

impl Hd6309Bus for CrimfghtMain {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x03FF => {
                if self.woco {
                    self.palette.read_u8(a)
                } else {
                    self.work_ram[a]
                }
            }
            0x0400..=0x1FFF => self.work_ram[a],
            0x3F80 => self.port_system,
            0x3F81 => self.port_p[0],
            0x3F82 => self.port_p[1],
            0x3F83 => self.dsw2,
            0x3F84 => {
                let mut hi = 0x10u8; // VCC
                if self.woco {
                    hi |= 0x20;
                }
                if self.rmrd {
                    hi |= 0x40;
                }
                if self.init {
                    hi |= 0x80;
                }
                (self.dsw3_low & 0x0F) | hi
            }
            0x3F85 => self.port_p[2],
            0x3F86 => self.port_p[3],
            0x3F87 => self.dsw1,
            0x3F88..=0x3F8B => 0xFF, // watchdog reset
            0x2000..=0x5FFF => self.read_k052109_051960(a - 0x2000),
            0x6000..=0x7FFF => {
                let off = usize::from(self.rom_bank & 0x0F) * 0x2000 + (a - 0x6000);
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
            0x0000..=0x03FF => {
                if self.woco {
                    self.palette.write_u8(a, val);
                } else {
                    self.work_ram[a] = val;
                }
            }
            0x0400..=0x1FFF => self.work_ram[a] = val,
            0x3F88..=0x3F8B => {} // coin counters
            0x3F8C..=0x3F8F => {
                self.sound_latch = val;
                self.sound_irq_trigger = true;
            }
            0x2000..=0x5FFF => self.write_k052109_051960(a - 0x2000, val),
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.rom_bank = val & 0x0F;
        self.woco = (val & 0x20) != 0;
        self.rmrd = (val & 0x40) != 0;
        self.k052109.set_rmrd(self.rmrd);
        self.init = (val & 0x80) != 0;
    }
}

struct CrimfghtSound {
    audio_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    ym2151: Ym2151,
    k007232: K007232,
}

impl Z80Bus for CrimfghtSound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x9FFF => self.sound_ram[usize::from(addr & 0x07FF)],
            0xA000..=0xBFFF => self.ym2151.read_status(),
            0xC000..=0xDFFF => self.sound_latch,
            0xE000..=0xFFFF => self.k007232.read((addr & 0x0F) as u8, Some(&self.pcm_rom)),
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x9FFF => self.sound_ram[usize::from(addr & 0x07FF)] = val,
            0xA000..=0xBFFF => {
                if (addr & 1) == 0 {
                    self.ym2151.write_address(val);
                } else {
                    self.ym2151.write_data(val);
                    let bank_a = u32::from(self.ym2151.ct2()) * 0x20000;
                    let bank_b = u32::from(self.ym2151.ct1()) * 0x20000;
                    self.k007232.set_bank(bank_a, bank_b);
                }
            }
            0xE000..=0xFFFF => {
                let reg = (addr & 0x0F) as u8;
                self.k007232.write(reg, val, Some(&self.pcm_rom));
                if reg == 0x0C {
                    let v0 = val & 0x0F;
                    let v1 = (val >> 4) & 0x0F;
                    self.k007232.set_volume(0, v0, v0);
                    self.k007232.set_volume(1, v1, v1);
                }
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

/// Konami Crime Fighters (`GX821`) arcade board driver.
pub struct CrimfghtDriver {
    desc: &'static RomSetDesc,
    is_4p: bool,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: CrimfghtMain,
    sound: CrimfghtSound,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    pcm_frac: f64,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    audio_out: Vec<i16>,
}

impl CrimfghtDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let pcm_rom = rom_set.require_region("k007232")?.to_vec();

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);
        let is_4p = rom_set.desc.shortname == "crimfghtu";

        let main = CrimfghtMain {
            main_rom,
            char_rom,
            sprite_rom,
            work_ram: vec![0; 0x2000],
            palette: KonamiPalette::new(512, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            rom_bank: 0,
            woco: false,
            rmrd: false,
            init: false,
            sound_latch: 0,
            sound_irq_trigger: false,
            main_irq_clear: false,
            port_system: 0xFF,
            port_p: [0xFF; 4],
            dsw1: 0xFF,
            dsw2: 0x5D,
            dsw3_low: 0x0F,
        };

        let sound = CrimfghtSound {
            audio_rom,
            pcm_rom,
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            ym2151: Ym2151::new(),
            k007232: K007232::with_clock(SOUND_CLOCK_U32),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            is_4p,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            sprite_gfx,
            surface: KonamiSurface::new(320, 224, 0, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sound_frac: 0.0,
            ym_frac: 0.0,
            pcm_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
            pcm_buf: Vec::with_capacity(1024),
            audio_out: Vec::new(),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let mut dsw1 = if self.is_4p { 0x0Fu8 } else { 0xFFu8 };
        if self.config.free_play {
            dsw1 &= 0xF0;
        }
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        // Lives = 3 (0x01 for 2P, 0x03 unused for 4P), unused bits 2..4 high, Demo Sounds On (0x00)
        let lives = if self.is_4p { 0x03 } else { 0x01 };
        let dsw2 = lives | 0x1C | diff_bits;

        self.main.dsw1 = dsw1;
        self.main.dsw2 = dsw2;
        self.main.dsw3_low = 0x0F;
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
            sys &= !0x10;
        }
        if input.pads[1].has(ArcadePad::SERVICE) {
            sys &= !0x20;
        }
        if self.is_4p {
            if input.pads[2].has(ArcadePad::COIN) {
                sys &= !0x04;
            }
            if input.pads[3].has(ArcadePad::COIN) {
                sys &= !0x08;
            }
            if input.pads[2].has(ArcadePad::SERVICE) {
                sys &= !0x40;
            }
            if input.pads[3].has(ArcadePad::SERVICE) {
                sys &= !0x80;
            }
            for i in 0..4 {
                self.main.port_p[i] = pack_konami_player(input.pads[i], false, false);
            }
        } else {
            self.main.port_p[0] = pack_konami_player(input.pads[0], true, true);
            self.main.port_p[1] = pack_konami_player(input.pads[1], true, true);
            self.main.port_p[2] = 0xFF;
            self.main.port_p[3] = 0xFF;
        }
        self.main.port_system = sys;

        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            self.main.dsw3_low &= !0x04;
        } else {
            self.main.dsw3_low |= 0x04;
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_A,
            &self.tile_gfx,
            &self.main.palette,
            true,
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
            1,
            0xFF,
            tile_callback,
        );
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_B,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            2,
            0xFF,
            tile_callback,
        );
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_FIX,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            4,
            0xFF,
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

impl ArcadeDriver for CrimfghtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX821: K052001 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, YM2151, K007232"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();
        self.pcm_buf.clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let ym_per_line = YM_SAMPLE_RATE / line_hz;
        let pcm_per_line = K7232_SAMPLE_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.main.k051960.tick_busy();
            if line == K052109_VBLANK_LINE {
                self.main.k051960.vblank_dma();
                if self.main.k051960.irq_enabled() {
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

            self.pcm_frac += pcm_per_line;
            let pcm_n = self.pcm_frac.floor() as u32;
            if pcm_n > 0 {
                self.pcm_frac -= f64::from(pcm_n);
                for _ in 0..pcm_n {
                    let (l, r) = self.sound.k007232.step_sample_stereo(&self.sound.pcm_rom);
                    if render_audio {
                        self.pcm_buf.push(l);
                        self.pcm_buf.push(r);
                    }
                }
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(1.0, YM2151));
            self.mixer.mix_resampled_sum(&self.pcm_buf, route(0.20, K007232));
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
        self.main.rom_bank = 0;
        self.main.woco = false;
        self.main.rmrd = false;
        self.main.init = false;
        self.main.sound_latch = 0;
        self.main.sound_irq_trigger = false;
        self.main.main_irq_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.ym2151.reset();
        self.sound.k007232.reset();

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.ym_frac = 0.0;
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
        io.section(*b"CRMF", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.rom_bank.state(io);
            self.main.woco.state(io);
            self.main.rmrd.state(io);
            self.main.init.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_trigger.state(io);
            self.main.main_irq_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.ym2151.state(io);
            self.sound.k007232.state(io);

            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
            self.pcm_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami Crime Fighters driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CrimfghtDriver::new(rom_set, config)?))
}
