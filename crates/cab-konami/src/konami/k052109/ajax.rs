//! Konami Ajax / Typhoon (`GX770`, 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` custom CPU @ 3.000 MHz (`24 MHz / 8` E-clock)
//! - Sub CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` 3-layer tilemap + Konami `051960` / `051937` sprites +
//!   Konami `051316` 7bpp PSAC ROZ layer, 2048-entry big-endian xBGR555 palette (`312x224`, `ROT90`)
//! - Sound: Yamaha YM2151 OPM + Dual Konami `007232` PCM @ 3.579545 MHz
//!
//! Hardware memory maps, callbacks, and DIP switches are derived from audited
//! MAME `mame0289` `ajax.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant, cc};
use forge_konami_snd::K007232;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051316, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite, k052109::K052109Tile,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1,
    PMASK_2, PMASK_4, new_k052109, new_mixer, pack_konami_player,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Ajax / Typhoon boards.
pub const DRIVER_ID: &str = "konami_ajax";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SUB_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const YM_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 64.0;
const K7232_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;

#[inline]
fn tile_callback(layer: usize, bank: u8, code: usize, attr: u8) -> K052109Tile {
    const LAYER_COLORBASE: [usize; 3] = [1024 / 16, 0, 512 / 16];
    let final_code = code | (usize::from(attr & 0x0F) << 8) | (usize::from(bank) << 12);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xF0) >> 4);
    K052109Tile { code: final_code, color, flip_x: false, category: 0 }
}

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let mut priority = 0u32;
    if (color & 0x10) != 0 {
        priority |= PMASK_4;
    }
    if (color & 0x40) == 0 {
        priority |= PMASK_2;
    }
    if (color & 0x20) != 0 {
        priority |= PMASK_1;
    }
    K051960Sprite { code, color: 16 + usize::from(color & 0x0F), priority, shadow }
}

#[inline]
fn zoom_callback(code: usize, color: u8) -> (usize, usize) {
    let final_code = code | (usize::from(color & 0x07) << 8);
    let pal_base = 768 + usize::from((color & 0x08) >> 3) * 128;
    (final_code, pal_base)
}

struct AjaxShared {
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    zoom_rom: Vec<u8>,
    work_ram: Vec<u8>,
    shared_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    k051316: K051316,
    main_bank: u8,
    sub_bank: u8,
    priority: bool,
    firq_enable: bool,
    sub_firq_hold: bool,
    main_irq_clear: bool,
    sub_irq_clear: bool,
    sound_latch: u8,
    sound_irq_trigger: bool,
    port_system: u8,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

struct AjaxMainBus<'a>(&'a mut AjaxShared);

impl Hd6309Bus for AjaxMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let s = &mut *self.0;
        let a = usize::from(addr);
        match addr {
            0x0000..=0x01FF => match (addr & 0x01C0) >> 6 {
                0x00 => 0xFF,
                0x04 => s.port_p2,
                0x06 => match addr & 0x03 {
                    0 => s.port_system,
                    1 => s.port_p1,
                    2 => s.dsw1,
                    _ => s.dsw2,
                },
                0x07 => s.dsw3,
                _ => 0,
            },
            0x0800..=0x0807 => s.k051960.read_1937(a - 0x0800, &s.sprite_rom, sprite_callback),
            0x0C00..=0x0FFF => s.k051960.read(a - 0x0C00, &s.sprite_rom, sprite_callback),
            0x1000..=0x1FFF => s.palette.read_u8(a - 0x1000),
            0x2000..=0x3FFF => s.shared_ram[a - 0x2000],
            0x4000..=0x5FFF => s.work_ram[a - 0x4000],
            0x6000..=0x7FFF => {
                let b = usize::from(s.main_bank) % 12;
                let base = if b < 4 { b * 0x2000 } else { 0x10000 + (b - 4) * 0x2000 };
                s.main_rom.get(base + (a - 0x6000)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => s.main_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let s = &mut *self.0;
        let a = usize::from(addr);
        match addr {
            0x0000..=0x01FF => match (addr & 0x01C0) >> 6 {
                0x00 => {
                    if addr == 0x0000 && s.firq_enable {
                        s.sub_firq_hold = true;
                    }
                }
                0x01 => s.sound_irq_trigger = true,
                0x02 => s.sound_latch = val,
                0x03 => {
                    let mut bank = if (val & 0x80) == 0 { 4u8 } else { 0u8 };
                    bank = bank.wrapping_add(val & 0x07);
                    s.main_bank = bank % 12;
                    s.priority = (val & 0x08) != 0;
                }
                0x05 => {} // lamps / vibration
                _ => {}
            },
            0x0800..=0x0807 => {
                let (clr_irq, _, _) = s.k051960.write_1937(a - 0x0800, val);
                if clr_irq {
                    s.main_irq_clear = true;
                }
            }
            0x0C00..=0x0FFF => s.k051960.write(a - 0x0C00, val),
            0x1000..=0x1FFF => s.palette.write_u8(a - 0x1000, val),
            0x2000..=0x3FFF => s.shared_ram[a - 0x2000] = val,
            0x4000..=0x5FFF => s.work_ram[a - 0x4000] = val,
            _ => {}
        }
    }
}

struct AjaxSubBus<'a>(&'a mut AjaxShared);

impl Hd6309Bus for AjaxSubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let s = &mut *self.0;
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => s.k051316.read(a),
            0x1000..=0x17FF => s.k051316.rom_r(a - 0x1000, &s.zoom_rom),
            0x2000..=0x3FFF => s.shared_ram[a - 0x2000],
            0x4000..=0x7FFF => s.k052109.read(a - 0x4000, &s.char_rom, tile_callback),
            0x8000..=0x9FFF => {
                let b = usize::from(s.sub_bank & 0x0F) % 9;
                let off = b * 0x2000 + (a - 0x8000);
                s.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xA000..=0xFFFF => {
                let off = 0x12000 + (a - 0xA000);
                s.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let s = &mut *self.0;
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => s.k051316.write(a, val),
            0x0800..=0x080F => s.k051316.ctrl_w(a - 0x0800, val),
            0x1800 => {
                s.k052109.set_rmrd((val & 0x40) != 0);
                s.k051316.wrap = (val & 0x20) != 0;
                s.firq_enable = (val & 0x10) != 0;
                s.sub_bank = val & 0x0F;
            }
            0x2000..=0x3FFF => s.shared_ram[a - 0x2000] = val,
            0x4000..=0x7FFF => {
                let (_, _, clr_irq) = s.k052109.write(a - 0x4000, val);
                if clr_irq {
                    s.sub_irq_clear = true;
                }
            }
            _ => {}
        }
    }
}

struct AjaxSound {
    audio_rom: Vec<u8>,
    pcm_rom: [Vec<u8>; 2],
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    ym2151: Ym2151,
    k007232: [K007232; 2],
    ext_vol_ch0: u8,
    ext_vol_ch1_l: u8,
    ext_vol_ch1_r: u8,
}

impl Z80Bus for AjaxSound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000..=0xA00D => self.k007232[0].read((addr - 0xA000) as u8, Some(&self.pcm_rom[0])),
            0xB000..=0xB00D => self.k007232[1].read((addr - 0xB000) as u8, Some(&self.pcm_rom[1])),
            0xC000..=0xC001 => self.ym2151.read_status(),
            0xE000 => self.sound_latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)] = val,
            0x9000 => {
                let b0a = u32::from((val >> 1) & 1) * 0x20000;
                let b0b = u32::from(val & 1) * 0x20000;
                self.k007232[0].set_bank(b0a, b0b);
                let b1a = u32::from((val >> 4) & 3) * 0x20000;
                let b1b = u32::from((val >> 2) & 3) * 0x20000;
                self.k007232[1].set_bank(b1a, b1b);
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
                    self.ext_vol_ch1_l = (val & 0x0F) >> 1;
                    self.ext_vol_ch1_r = ((val >> 4) & 0x0F) >> 1;
                    self.k007232[1].set_volume(0, self.ext_vol_ch0, self.ext_vol_ch0);
                    self.k007232[1].set_volume(1, self.ext_vol_ch1_l, self.ext_vol_ch1_r);
                }
            }
            0xB80C => {
                self.ext_vol_ch0 = (val & 0x0F) >> 1;
                self.k007232[1].set_volume(0, self.ext_vol_ch0, self.ext_vol_ch0);
                self.k007232[1].set_volume(1, self.ext_vol_ch1_l, self.ext_vol_ch1_r);
            }
            0xC000 => self.ym2151.write_address(val),
            0xC001 => self.ym2151.write_data(val),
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

/// Konami Ajax / Typhoon (`GX770`) arcade board driver.
pub struct AjaxDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sub_cpu: Hd6309,
    sound_cpu: Z80,
    shared: AjaxShared,
    sound: AjaxSound,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    zoom_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sub_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    pcm_frac: f64,
    ym_buf: Vec<i16>,
    pcm_buf: [Vec<i16>; 2],
    audio_out: Vec<i16>,
}

impl AjaxDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = rom_set.require_region("sub")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let zoom_rom = rom_set.require_region("k051316")?.to_vec();
        let pcm1_rom = rom_set.require_region("k007232_1")?.to_vec();
        let pcm2_rom = rom_set.require_region("k007232_2")?.to_vec();

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);
        let zoom_gfx = GfxBank::decode_k051316(&zoom_rom, 7);

        let shared = AjaxShared {
            main_rom,
            sub_rom,
            char_rom,
            sprite_rom,
            zoom_rom,
            work_ram: vec![0; 0x2000],
            shared_ram: vec![0; 0x2000],
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            k051316: K051316::new(7, 0, 0),
            main_bank: 0,
            sub_bank: 0,
            priority: false,
            firq_enable: false,
            sub_firq_hold: false,
            main_irq_clear: false,
            sub_irq_clear: false,
            sound_latch: 0,
            sound_irq_trigger: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5A,
            dsw3: 0xFF,
        };

        let sound = AjaxSound {
            audio_rom,
            pcm_rom: [pcm1_rom, pcm2_rom],
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            ym2151: Ym2151::new(),
            k007232: [K007232::with_clock(SOUND_CLOCK_U32), K007232::with_clock(SOUND_CLOCK_U32)],
            ext_vol_ch0: 7,
            ext_vol_ch1_l: 7,
            ext_vol_ch1_r: 7,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sub_cpu: Hd6309::with_variant(Variant::Hd6309),
            sound_cpu: crate::z80::power_on(),
            shared,
            sound,
            tile_gfx,
            sprite_gfx,
            zoom_gfx,
            surface: KonamiSurface::new(312, 224, 8, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sub_frac: 0.0,
            sound_frac: 0.0,
            ym_frac: 0.0,
            pcm_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
            pcm_buf: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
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
        // Lives = 3 (0x02), Upright (0x00), Bonus 30k/150k (0x18), Demo Sounds On (0x00)
        self.shared.dsw1 = dsw1;
        self.shared.dsw2 = 0x02 | 0x18 | diff_bits;
        self.shared.dsw3 = 0xFF;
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
        if input.pads[0].has(ArcadePad::START) {
            sys &= !0x08;
        }
        if input.pads[1].has(ArcadePad::START) {
            sys &= !0x10;
        }
        self.shared.port_system = sys;
        self.shared.port_p1 = pack_konami_player(input.pads[0], true, false);
        self.shared.port_p2 = pack_konami_player(input.pads[1], true, false);

        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            self.shared.dsw3 &= !0x04;
        } else {
            self.shared.dsw3 |= 0x04;
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);

        self.shared.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_B,
            &self.tile_gfx,
            &self.shared.palette,
            false,
            None,
            1,
            0xFF,
            tile_callback,
        );

        if self.shared.priority {
            self.shared.k051316.zoom_draw(
                &mut self.surface,
                &self.zoom_gfx,
                &self.shared.palette,
                false,
                4,
                0xFF,
                zoom_callback,
            );
            self.shared.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &self.tile_gfx,
                &self.shared.palette,
                false,
                None,
                2,
                0xFF,
                tile_callback,
            );
        } else {
            self.shared.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &self.tile_gfx,
                &self.shared.palette,
                false,
                None,
                2,
                0xFF,
                tile_callback,
            );
            self.shared.k051316.zoom_draw(
                &mut self.surface,
                &self.zoom_gfx,
                &self.shared.palette,
                false,
                4,
                0xFF,
                zoom_callback,
            );
        }

        self.shared.k051960.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.shared.palette,
            -1,
            -1,
            sprite_callback,
        );
        self.shared.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_FIX,
            &self.tile_gfx,
            &self.shared.palette,
            false,
            None,
            0,
            0xFF,
            tile_callback,
        );
    }
}

impl ArcadeDriver for AjaxDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX770: K052001 @ 3.00 MHz, HD6309E @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, K051316, YM2151, 2x K007232"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();
        self.pcm_buf[0].clear();
        self.pcm_buf[1].clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sub_per_line = (SUB_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let ym_per_line = YM_SAMPLE_RATE / line_hz;
        let pcm_per_line = K7232_SAMPLE_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.shared.k051960.tick_busy();
            if line == K052109_VBLANK_LINE {
                self.shared.k051960.vblank_dma();
                if self.shared.k051960.irq_enabled() {
                    self.main_cpu.set_irq(true);
                }
                if self.shared.k052109.irq_enabled() {
                    self.sub_cpu.set_irq(true);
                }
            }

            // Step main CPU (K052001)
            self.main_frac += main_per_line;
            while self.main_frac >= 1.0 {
                let cyc = {
                    let mut bus = AjaxMainBus(&mut self.shared);
                    self.main_cpu.step(&mut bus)
                };
                self.main_frac -= f64::from(cyc);
                if self.shared.main_irq_clear {
                    self.shared.main_irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                if self.shared.sound_irq_trigger {
                    self.shared.sound_irq_trigger = false;
                    self.sound.sound_latch = self.shared.sound_latch;
                    self.sound.irq_pending = true;
                }
            }
            self.sound.sound_latch = self.shared.sound_latch;

            // Step sub CPU (HD6309E)
            self.sub_frac += sub_per_line;
            while self.sub_frac >= 1.0 {
                let firq_fired = if self.shared.sub_firq_hold && (self.sub_cpu.cc & cc::F) == 0 {
                    self.sub_cpu.set_firq(true);
                    true
                } else {
                    false
                };
                let cyc = {
                    let mut bus = AjaxSubBus(&mut self.shared);
                    self.sub_cpu.step(&mut bus)
                };
                if firq_fired {
                    self.sub_cpu.set_firq(false);
                    self.shared.sub_firq_hold = false;
                }
                self.sub_frac -= f64::from(cyc);
                if self.shared.sub_irq_clear {
                    self.shared.sub_irq_clear = false;
                    self.sub_cpu.set_irq(false);
                }
            }

            // Step sound CPU (Z80)
            self.sound_frac += sound_per_line;
            let z80_budget = self.sound_frac.floor() as u64;
            if z80_budget > 0 {
                self.sound_frac -= z80_budget as f64;
                let target = self.sound_cpu.cycles().wrapping_add(z80_budget);
                self.sound_cpu.run(&mut self.sound, target);
            }

            // Step YM2151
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

            // Step both K007232 PCM chips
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
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(1.0, YM2151));
            self.mixer.mix_resampled_sum(&self.pcm_buf[0], route(0.20, K007232));
            self.mixer.mix_resampled_stereo(&self.pcm_buf[1], route(0.50 * 2.0, K007232));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.shared.work_ram.fill(0);
        self.shared.shared_ram.fill(0);
        self.shared.palette.reset();
        self.shared.k052109.reset();
        self.shared.k051960.reset();
        self.shared.k051316.reset();
        self.shared.main_bank = 0;
        self.shared.sub_bank = 0;
        self.shared.priority = false;
        self.shared.firq_enable = false;
        self.shared.sub_firq_hold = false;
        self.shared.main_irq_clear = false;
        self.shared.sub_irq_clear = false;
        self.shared.sound_latch = 0;
        self.shared.sound_irq_trigger = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.ym2151.reset();
        self.sound.k007232[0].reset();
        self.sound.k007232[1].reset();
        self.sound.ext_vol_ch0 = 7;
        self.sound.ext_vol_ch1_l = 7;
        self.sound.ext_vol_ch1_r = 7;

        {
            let mut bus = AjaxMainBus(&mut self.shared);
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = AjaxSubBus(&mut self.shared);
            self.sub_cpu.reset(&mut bus);
        }
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sub_frac = 0.0;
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
        io.section(*b"AJAX", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.shared.work_ram);
            io.bytes(&mut self.shared.shared_ram);
            self.shared.palette.state(io);
            self.shared.k052109.state(io);
            self.shared.k051960.state(io);
            self.shared.k051316.state(io);
            self.shared.main_bank.state(io);
            self.shared.sub_bank.state(io);
            self.shared.priority.state(io);
            self.shared.firq_enable.state(io);
            self.shared.sub_firq_hold.state(io);
            self.shared.main_irq_clear.state(io);
            self.shared.sub_irq_clear.state(io);
            self.shared.sound_latch.state(io);
            self.shared.sound_irq_trigger.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.ym2151.state(io);
            self.sound.k007232[0].state(io);
            self.sound.k007232[1].state(io);
            self.sound.ext_vol_ch0.state(io);
            self.sound.ext_vol_ch1_l.state(io);
            self.sound.ext_vol_ch1_r.state(io);

            self.main_frac.state(io);
            self.sub_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
            self.pcm_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.work_ram)
    }
}

/// Constructs a Konami Ajax / Typhoon driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AjaxDriver::new(rom_set, config)?))
}
