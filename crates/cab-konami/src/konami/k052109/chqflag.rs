//! Konami Chequered Flag (`GX717`, 1988) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` custom CPU @ 3.000 MHz (`24 MHz / 8` E-clock)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Dual Konami `051316` PSAC ROZ layers (4bpp HUD + 8bpp road/track with
//!   `0xC0` bridge priority mask) + Konami `051960` / `051937` sprites,
//!   1024-entry big-endian xBGR555 palette (`304x224`, `ROT90`)
//! - Math/Protection: Konami `051733` + National Semiconductor ADC0804 (steering/gas)
//! - Sound: Yamaha YM2151 OPM + Dual Konami `007232` PCM @ 3.579545 MHz
//!
//! Hardware memory maps, callbacks, and ADC0804 timing are derived from audited
//! MAME `mame0289` `chqflag.cpp` and `adc0804.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K007232;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051316, K051733, K051960, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1,
    new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Chequered Flag boards.
pub const DRIVER_ID: &str = "konami_chqflag";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const YM_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 64.0;
const K7232_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;
const ADC_CONVERSION_CYCLES: u32 = 300;

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let priority = if (color & 0x10) != 0 { 0 } else { PMASK_1 };
    K051960Sprite { code, color: usize::from(color & 0x0F), priority, shadow }
}

#[inline]
fn zoom_callback_1(code: usize, color: u8) -> (usize, usize) {
    let final_code = code | (usize::from(color & 0x03) << 8);
    let pal_idx = 16 + usize::from((color & 0x3C) >> 2);
    (final_code, pal_idx * 16)
}

#[inline]
fn zoom_callback_2(code: usize, color: u8) -> (usize, usize) {
    let final_code = code | (usize::from(color & 0x0F) << 8);
    let pal_idx = 2 + usize::from((color & 0x10) >> 4);
    (final_code, pal_idx * 256)
}

struct ChqflagMain {
    main_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    zoom_rom: [Vec<u8>; 2],
    work_ram: Vec<u8>,
    work_ram_hi: Vec<u8>,
    palette: KonamiPalette,
    k051960: K051960,
    k051316: [K051316; 2],
    k051733: K051733,
    rom_bank: u8,
    bank1000_video: bool,
    k051316_readroms: bool,
    vreg: u8,
    analog_ctrl: u8,
    adc_result: u8,
    adc_intr_active: bool,
    adc_countdown: u32,
    sound_latch1: u8,
    sound_latch2: u8,
    sound_latch2_written: bool,
    main_irq_clear: bool,
    main_nmi_clear: bool,
    dsw1: u8,
    dsw2: u8,
    port_in0: u8,
    port_in1: u8,
    port_in2_base: u8,
    gas_value: u8,
    wheel_value: u8,
}

impl ChqflagMain {
    fn sample_analog(&self) -> u8 {
        if (self.analog_ctrl & 0x01) == 0 { self.gas_value } else { self.wheel_value }
    }
}

impl Hd6309Bus for ChqflagMain {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => self.work_ram[a],
            0x1000..=0x17FF => {
                if self.bank1000_video {
                    if self.k051316_readroms {
                        self.k051316[0].rom_r(a - 0x1000, &self.zoom_rom[0])
                    } else {
                        self.k051316[0].read(a - 0x1000)
                    }
                } else {
                    self.work_ram_hi[a - 0x1000]
                }
            }
            0x1800..=0x1FFF => {
                if self.bank1000_video {
                    self.palette.read_u8(a - 0x1800)
                } else {
                    self.work_ram_hi[a - 0x1000]
                }
            }
            0x2000..=0x2007 => {
                self.k051960.read_1937(a - 0x2000, &self.sprite_rom, sprite_callback)
            }
            0x2400..=0x27FF => self.k051960.read(a - 0x2400, &self.sprite_rom, sprite_callback),
            0x2800..=0x2FFF => {
                if self.k051316_readroms {
                    self.k051316[1].rom_r(a - 0x2800, &self.zoom_rom[1])
                } else {
                    self.k051316[1].read(a - 0x2800)
                }
            }
            0x3100 => self.dsw1,
            0x3200 => self.port_in1,
            0x3201 => self.port_in0,
            0x3203 => self.dsw2,
            0x3400..=0x341F => self.k051733.read(a - 0x3400),
            0x3701 => {
                let intr_bit = if self.adc_intr_active { 0x00 } else { 0x80 };
                (self.port_in2_base & 0x7F) | intr_bit
            }
            0x3702 => {
                self.adc_intr_active = false;
                self.adc_result
            }
            0x4000..=0x7FFF => {
                let b = usize::from(self.rom_bank).min(19);
                let off = b * 0x4000 + (a - 0x4000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => {
                let off = 0x48000 + (a - 0x8000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => self.work_ram[a] = val,
            0x1000..=0x17FF => {
                if self.bank1000_video {
                    self.k051316[0].write(a - 0x1000, val);
                } else {
                    self.work_ram_hi[a - 0x1000] = val;
                }
            }
            0x1800..=0x1FFF => {
                if self.bank1000_video {
                    self.palette.write_u8(a - 0x1800, val);
                } else {
                    self.work_ram_hi[a - 0x1000] = val;
                }
            }
            0x2000..=0x2007 => {
                let (clr_irq, _, clr_nmi) = self.k051960.write_1937(a - 0x2000, val);
                if clr_irq {
                    self.main_irq_clear = true;
                }
                if clr_nmi {
                    self.main_nmi_clear = true;
                }
            }
            0x2400..=0x27FF => self.k051960.write(a - 0x2400, val),
            0x2800..=0x2FFF => self.k051316[1].write(a - 0x2800, val),
            0x3000 => self.sound_latch1 = val,
            0x3001 => {
                self.sound_latch2 = val;
                self.sound_latch2_written = true;
            }
            0x3002 => {
                let bank = val & 0x1F;
                if bank < 20 {
                    self.rom_bank = bank;
                }
                self.bank1000_video = (val & 0x20) != 0;
            }
            0x3003 => {
                self.k051316_readroms = (val & 0x10) != 0;
                self.vreg = val;
            }
            0x3300 => {} // watchdog
            0x3400..=0x341F => self.k051733.write(a - 0x3400, val),
            0x3500..=0x350F => self.k051316[0].ctrl_w(a - 0x3500, val),
            0x3600..=0x360F => self.k051316[1].ctrl_w(a - 0x3600, val),
            0x3700 => self.analog_ctrl = val,
            0x3702 => {
                self.adc_intr_active = false;
                if self.adc_countdown == 0 {
                    self.adc_countdown = ADC_CONVERSION_CYCLES;
                }
            }
            _ => {}
        }
    }
}

struct ChqflagSound {
    audio_rom: Vec<u8>,
    pcm_rom: [Vec<u8>; 2],
    sound_ram: [u8; 0x800],
    sound_latch1: u8,
    sound_latch2: u8,
    latch2_pending: bool,
    ym2151: Ym2151,
    ym_prev_irq: bool,
    k007232: [K007232; 2],
    c0_ch0_vol: (u8, u8),
    c0_ch1_vol: (u8, u8),
}

impl Z80Bus for ChqflagSound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000..=0xA00D => self.k007232[0].read((addr - 0xA000) as u8, Some(&self.pcm_rom[0])),
            0xB000..=0xB00D => self.k007232[1].read((addr - 0xB000) as u8, Some(&self.pcm_rom[1])),
            0xC000..=0xC001 => self.ym2151.read_status(),
            0xD000 => self.sound_latch1,
            0xE000 => {
                self.latch2_pending = false;
                self.sound_latch2
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)] = val,
            0x9000 => {
                self.k007232[0].set_bank(
                    u32::from((val >> 4) & 0x03) * 0x20000,
                    u32::from((val >> 6) & 0x03) * 0x20000,
                );
                self.k007232[1].set_bank(
                    u32::from(val & 0x03) * 0x20000,
                    u32::from((val >> 2) & 0x03) * 0x20000,
                );
            }
            0xA000..=0xA00D => {
                let reg = (addr - 0xA000) as u8;
                self.k007232[0].write(reg, val, Some(&self.pcm_rom[0]));
                if reg == 0x0C {
                    self.c0_ch0_vol = ((val & 0x0F) >> 1, ((val >> 4) & 0x0F) >> 1);
                    self.k007232[0].set_volume(0, self.c0_ch0_vol.0, self.c0_ch0_vol.1);
                    self.k007232[0].set_volume(1, self.c0_ch1_vol.0, self.c0_ch1_vol.1);
                }
            }
            0xA01C => {
                self.c0_ch1_vol = ((val & 0x0F) >> 1, ((val >> 4) & 0x0F) >> 1);
                self.k007232[0].set_volume(0, self.c0_ch0_vol.0, self.c0_ch0_vol.1);
                self.k007232[0].set_volume(1, self.c0_ch1_vol.0, self.c0_ch1_vol.1);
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
        self.latch2_pending
    }
}

/// Konami Chequered Flag (`GX717`) arcade board driver.
pub struct ChqflagDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: ChqflagMain,
    sound: ChqflagSound,
    sprite_gfx: GfxBank,
    zoom_gfx: [GfxBank; 2],
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    shift_high: bool,
    prev_shift_btn: bool,
    wheel_pos: i32,
    main_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    pcm_frac: f64,
    ym_buf: Vec<i16>,
    pcm_buf: [Vec<i16>; 2],
    audio_out: Vec<i16>,
}

impl ChqflagDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let zoom1_rom = rom_set.require_region("k051316_1")?.to_vec();
        let zoom2_rom = rom_set.require_region("k051316_2")?.to_vec();
        let pcm1_rom = rom_set.require_region("k007232_1")?.to_vec();
        let pcm2_rom = rom_set.require_region("k007232_2")?.to_vec();

        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);
        let zoom1_gfx = GfxBank::decode_k051316(&zoom1_rom, 4);
        let zoom2_gfx = GfxBank::decode_k051316(&zoom2_rom, 8);

        let k0 = K051316::new(4, 7, 0);
        let mut k1 = K051316::new(8, 7, 0);
        k1.wrap = true;

        let main = ChqflagMain {
            main_rom,
            sprite_rom,
            zoom_rom: [zoom1_rom, zoom2_rom],
            work_ram: vec![0; 0x1000],
            work_ram_hi: vec![0; 0x1000],
            palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
            k051960: K051960::new(),
            k051316: [k0, k1],
            k051733: K051733::new(),
            rom_bank: 0,
            bank1000_video: false,
            k051316_readroms: false,
            vreg: 0,
            analog_ctrl: 0,
            adc_result: 0x80,
            adc_intr_active: false,
            adc_countdown: 0,
            sound_latch1: 0,
            sound_latch2: 0,
            sound_latch2_written: false,
            main_irq_clear: false,
            main_nmi_clear: false,
            dsw1: 0xFF,
            dsw2: 0x5F,
            port_in0: 0xFF,
            port_in1: 0xFF,
            port_in2_base: 0x0F,
            gas_value: 0x38,
            wheel_value: 0x80,
        };

        let sound = ChqflagSound {
            audio_rom,
            pcm_rom: [pcm1_rom, pcm2_rom],
            sound_ram: [0; 0x800],
            sound_latch1: 0,
            sound_latch2: 0,
            latch2_pending: false,
            ym2151: Ym2151::new(),
            ym_prev_irq: false,
            k007232: [K007232::with_clock(SOUND_CLOCK_U32), K007232::with_clock(SOUND_CLOCK_U32)],
            c0_ch0_vol: (7, 7),
            c0_ch1_vol: (7, 7),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            sprite_gfx,
            zoom_gfx: [zoom1_gfx, zoom2_gfx],
            surface: KonamiSurface::new(304, 224, 0, 16),
            mixer: new_mixer(),
            config: *config,
            shift_high: false,
            prev_shift_btn: false,
            wheel_pos: 0x80,
            main_frac: 0.0,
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
        self.main.dsw1 = dsw1;
        self.main.dsw2 = 0x1F | diff_bits;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let pad = input.pads[0];
        let mut in1 = 0xFFu8;
        if pad.has(ArcadePad::COIN) {
            in1 &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            in1 &= !0x02;
        }
        if pad.has(ArcadePad::SERVICE) {
            in1 &= !0x04;
        }
        if pad.has(ArcadePad::START) {
            in1 &= !0x08;
        }
        if input.service_active || pad.has(ArcadePad::TEST) {
            in1 &= !0x80;
        }
        self.main.port_in0 = 0xFF;
        self.main.port_in1 = in1;

        // Gear shift toggle on BTN3 rising edge
        let shift_btn = pad.has(ArcadePad::BTN3);
        if shift_btn && !self.prev_shift_btn {
            self.shift_high = !self.shift_high;
        }
        self.prev_shift_btn = shift_btn;

        // Brake: L2 trigger or BTN2
        let brake = input.triggers[0][0] > 32 || pad.has(ArcadePad::BTN2);

        // IN2: bit 0 = shift (active low), bit 1 = brake (active low), bits 2..3 must stay high!
        let mut in2 = 0x0Fu8;
        if self.shift_high {
            in2 &= !0x01;
        }
        if brake {
            in2 &= !0x02;
        }
        self.main.port_in2_base = in2;

        // Gas pedal (0x38..=0xA0): R2 trigger or BTN1
        let r2 = input.triggers[0][1];
        self.main.gas_value = if r2 > 32 {
            let span = 0xA0u32 - 0x38u32;
            (0x38 + (u32::from(r2) * span) / 255) as u8
        } else if pad.has(ArcadePad::BTN1) {
            0xA0
        } else {
            0x38
        };

        // Steering wheel (0x60..=0xA0, center 0x80): analog left stick X or D-pad Left/Right
        let axis_x = i32::from(input.axes[0][0]);
        if axis_x.abs() > 4096 {
            self.wheel_pos = (0x80 + (axis_x * 0x20) / 32767).clamp(0x60, 0xA0);
        } else if pad.has(ArcadePad::LEFT) {
            self.wheel_pos = (self.wheel_pos - 3).max(0x60);
        } else if pad.has(ArcadePad::RIGHT) {
            self.wheel_pos = (self.wheel_pos + 3).min(0xA0);
        } else if self.wheel_pos < 0x80 {
            self.wheel_pos = (self.wheel_pos + 3).min(0x80);
        } else if self.wheel_pos > 0x80 {
            self.wheel_pos = (self.wheel_pos - 3).max(0x80);
        }
        self.main.wheel_value = self.wheel_pos as u8;
    }

    fn draw_road_layer(&mut self) {
        let k = &self.main.k051316[1];
        let gfx = &self.zoom_gfx[1];
        if gfx.count == 0 {
            return;
        }
        let dim_bg = (self.main.vreg & 0x80) != 0;

        let mut startx = i64::from(i16::from_be_bytes([k.ctrlram[0], k.ctrlram[1]])) * 256;
        let incxx = i64::from(i16::from_be_bytes([k.ctrlram[2], k.ctrlram[3]]));
        let incyx = i64::from(i16::from_be_bytes([k.ctrlram[4], k.ctrlram[5]]));
        let mut starty = i64::from(i16::from_be_bytes([k.ctrlram[6], k.ctrlram[7]])) * 256;
        let incxy = i64::from(i16::from_be_bytes([k.ctrlram[8], k.ctrlram[9]]));
        let incyy = i64::from(i16::from_be_bytes([k.ctrlram[10], k.ctrlram[11]]));

        startx -= i64::from(16 + k.dy) * incyx;
        starty -= i64::from(16 + k.dy) * incyy;
        startx -= i64::from(-7 + k.dx) * incxx;
        starty -= i64::from(-7 + k.dx) * incxy;

        startx +=
            i64::from(self.surface.origin_x) * incxx + i64::from(self.surface.origin_y) * incyx;
        starty +=
            i64::from(self.surface.origin_x) * incxy + i64::from(self.surface.origin_y) * incyy;

        let w = self.surface.width as usize;
        let h = self.surface.height as usize;

        for sy in 0..h {
            let mut cx = startx + (sy as i64) * incyx;
            let mut cy = starty + (sy as i64) * incyy;
            for sx in 0..w {
                let mx = ((cx >> 11) as i32 & 511) as usize;
                let my = ((cy >> 11) as i32 & 511) as usize;
                cx += incxx;
                cy += incxy;

                let tile_idx = ((my >> 4) << 5) | (mx >> 4);
                let raw_code = usize::from(k.ram[tile_idx]);
                let raw_color = k.ram[tile_idx + 0x400];
                let fx = k.flipx_enabled && (raw_color & 0x40) != 0;
                let fy = k.flipy_enabled && (raw_color & 0x80) != 0;
                let (code, pal_base) = zoom_callback_2(raw_code, raw_color);
                let tile = gfx.tile(code);
                if tile.len() < 256 {
                    continue;
                }
                let tx = if fx { 15 - (mx & 15) } else { mx & 15 };
                let ty = if fy { 15 - (my & 15) } else { my & 15 };
                let pen = tile[ty * 16 + tx];
                let mut rgba = self.main.palette.get(pal_base + usize::from(pen));
                if dim_bg {
                    rgba[0] = ((u16::from(rgba[0]) * 3) >> 2) as u8;
                    rgba[1] = ((u16::from(rgba[1]) * 3) >> 2) as u8;
                    rgba[2] = ((u16::from(rgba[2]) * 3) >> 2) as u8;
                }
                // Pens with (pen & 0xC0) == 0xC0 map to LAYER0 (priority 1, over sprites)
                let prio = if (pen & 0xC0) == 0xC0 { 1 } else { 0 };
                self.surface.put_tile_pixel(sx, sy, rgba, prio, 0xFF);
            }
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);

        // Configure shadow vs highlight preset on palette from K051937 reg 1 bit 0 & vreg
        let highlight_mode = (self.main.k051960.shadow_config & 0x01) != 0;
        if highlight_mode {
            let boost = match ((self.main.vreg >> 7) & 1) << 1 | ((self.main.vreg >> 3) & 1) {
                0 => 24,
                1 => 36,
                2 => 52,
                _ => 72,
            };
            self.main.palette.multiplicative_shadow = false;
            self.main.palette.shadow_rgb[0] = [boost, boost, boost];
        } else {
            self.main.palette.multiplicative_shadow = true;
        }

        self.draw_road_layer();
        self.main.k051960.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.main.palette,
            -1,
            -1,
            sprite_callback,
        );
        self.main.k051316[0].zoom_draw(
            &mut self.surface,
            &self.zoom_gfx[0],
            &self.main.palette,
            false,
            0,
            0xFF,
            zoom_callback_1,
        );
    }
}

impl ArcadeDriver for ChqflagDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX717: K052001 @ 3.00 MHz, Z80 @ 3.58 MHz, 2x K051316, K051960, K051733, YM2151, 2x K007232"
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
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let ym_per_line = YM_SAMPLE_RATE / line_hz;
        let pcm_per_line = K7232_SAMPLE_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.main.k051960.tick_busy();
            if (line & 0x1F) == 0 && self.main.k051960.nmi_enabled() {
                self.main_cpu.set_nmi(true);
            }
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

                if self.main.adc_countdown > 0 {
                    if self.main.adc_countdown <= cyc {
                        self.main.adc_countdown = 0;
                        self.main.adc_result = self.main.sample_analog();
                        self.main.adc_intr_active = true;
                    } else {
                        self.main.adc_countdown -= cyc;
                    }
                }
                if self.main.main_irq_clear {
                    self.main.main_irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                if self.main.main_nmi_clear {
                    self.main.main_nmi_clear = false;
                    self.main_cpu.set_nmi(false);
                }
                if self.main.sound_latch2_written {
                    self.main.sound_latch2_written = false;
                    self.sound.sound_latch1 = self.main.sound_latch1;
                    self.sound.sound_latch2 = self.main.sound_latch2;
                    self.sound.latch2_pending = true;
                }
            }
            self.sound.sound_latch1 = self.main.sound_latch1;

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
                let ym_irq = self.sound.ym2151.irq();
                if ym_irq && !self.sound.ym_prev_irq {
                    self.sound_cpu.nmi();
                }
                self.sound.ym_prev_irq = ym_irq;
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
            self.mixer.mix_resampled_stereo(&self.ym_buf, 192);
            self.mixer.mix_resampled_stereo(&self.pcm_buf[0], 110);
            self.mixer.mix_resampled_stereo(&self.pcm_buf[1], 110);
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.work_ram_hi.fill(0);
        self.main.palette.reset();
        self.main.k051960.reset();
        self.main.k051316[0].reset();
        self.main.k051316[1].reset();
        self.main.k051316[1].wrap = true;
        self.main.k051733.reset();
        self.main.rom_bank = 0;
        self.main.bank1000_video = false;
        self.main.k051316_readroms = false;
        self.main.vreg = 0;
        self.main.analog_ctrl = 0;
        self.main.adc_result = 0x80;
        self.main.adc_intr_active = false;
        self.main.adc_countdown = 0;
        self.main.sound_latch1 = 0;
        self.main.sound_latch2 = 0;
        self.main.sound_latch2_written = false;
        self.main.main_irq_clear = false;
        self.main.main_nmi_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch1 = 0;
        self.sound.sound_latch2 = 0;
        self.sound.latch2_pending = false;
        self.sound.ym2151.reset();
        self.sound.ym_prev_irq = false;
        self.sound.k007232[0].reset();
        self.sound.k007232[1].reset();
        self.sound.c0_ch0_vol = (7, 7);
        self.sound.c0_ch1_vol = (7, 7);

        self.shift_high = false;
        self.prev_shift_btn = false;
        self.wheel_pos = 0x80;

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
        io.section(*b"CHQF", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.work_ram_hi);
            self.main.palette.state(io);
            self.main.k051960.state(io);
            self.main.k051316[0].state(io);
            self.main.k051316[1].state(io);
            self.main.k051733.state(io);
            self.main.rom_bank.state(io);
            self.main.bank1000_video.state(io);
            self.main.k051316_readroms.state(io);
            self.main.vreg.state(io);
            self.main.analog_ctrl.state(io);
            self.main.adc_result.state(io);
            self.main.adc_intr_active.state(io);
            self.main.adc_countdown.state(io);
            self.main.sound_latch1.state(io);
            self.main.sound_latch2.state(io);
            self.main.sound_latch2_written.state(io);
            self.main.main_irq_clear.state(io);
            self.main.main_nmi_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch1.state(io);
            self.sound.sound_latch2.state(io);
            self.sound.latch2_pending.state(io);
            self.sound.ym2151.state(io);
            self.sound.ym_prev_irq.state(io);
            self.sound.k007232[0].state(io);
            self.sound.k007232[1].state(io);
            self.sound.c0_ch0_vol.0.state(io);
            self.sound.c0_ch0_vol.1.state(io);
            self.sound.c0_ch1_vol.0.state(io);
            self.sound.c0_ch1_vol.1.state(io);

            self.shift_high.state(io);
            self.prev_shift_btn.state(io);
            self.wheel_pos.state(io);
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

/// Constructs a Konami Chequered Flag driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ChqflagDriver::new(rom_set, config)?))
}
