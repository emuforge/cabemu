//! Konami S.P.Y. - Special Project Y (`GX857`, 1989) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Motorola MC6809E @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` (`051961`) 3-layer tilemap + Konami `051960` / `051937` sprites,
//!   1024-entry big-endian xBGR555 palette (`304x224`, `ROT0`)
//! - Protection: Konami `052591` PMC projection and 3D AABB collision HLE
//! - Sound: Yamaha YM3812 OPL2 (IRQ -> Z80 NMI) + Dual Konami `007232` PCM @ 3.579545 MHz
//!
//! Hardware memory maps, callbacks, and `K052591` PMC HLE are derived from audited
//! MAME `mame0289` `spy.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, OPL, route};
use forge_konami_snd::K007232;
use forge_m6809::{Bus as M6809Bus, Cpu as M6809, cc};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite, k052109::K052109Tile,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1,
    PMASK_2, new_k052109, new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami S.P.Y. boards.
pub const DRIVER_ID: &str = "konami_spy";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const OPL_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 72.0;
const K7232_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;

const LAYER_COLORBASE: [usize; 3] = [768 / 16, 0, 256 / 16];

#[inline]
fn tile_callback(layer: usize, bank: u8, code: usize, attr: u8) -> K052109Tile {
    let flip_x = (attr & 0x20) != 0;
    let final_code = code
        | (usize::from(attr & 0x03) << 8)
        | (usize::from(attr & 0x10) << 6)
        | (usize::from(attr & 0x0C) << 9)
        | (usize::from(bank) << 13);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xC0) >> 6);
    K052109Tile { code: final_code, color, flip_x, category: 0 }
}

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let mut priority = 0u32;
    if (color & 0x10) != 0 {
        priority |= PMASK_1;
    }
    if (color & 0x20) == 0 {
        priority |= PMASK_2;
    }
    K051960Sprite { code, color: 32 + usize::from(color & 0x0F), priority, shadow }
}

#[inline]
fn pack_konami_alt_b21(pad: ArcadePad) -> u8 {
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
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x40;
    }
    v
}

struct SpyMain {
    main_rom: Vec<u8>, // Rearranged into MAME's 0x28000 layout
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    work_ram: Vec<u8>,
    pmc_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    rom_bank: u8,
    rambank: u8,
    pmcbank: bool,
    pmcpc: u8,
    video_enable: bool,
    old_3f90: i32,
    sound_latch: u8,
    sound_irq_trigger: bool,
    main_irq_clear: bool,
    pmc_firq_hold: bool,
    port_system: u8,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl SpyMain {
    fn pmc_run(&mut self) {
        const MAX_SPRITES: usize = 64;
        const DEF_NEAR_PLANE: u32 = 0x6400;

        if self.pmcpc == 0x00 {
            let mut loopend = usize::from(u16::from_be_bytes([self.pmc_ram[0], self.pmc_ram[1]]));
            let mut nearplane = u32::from(u16::from_be_bytes([self.pmc_ram[2], self.pmc_ram[3]]));
            if loopend > MAX_SPRITES {
                loopend = MAX_SPRITES;
            }
            if nearplane == 0 {
                nearplane = DEF_NEAR_PLANE;
            }
            let end_off = ((loopend << 1) + 4).min(self.pmc_ram.len());
            let mut i = 4usize;
            while i + 1 < end_off {
                let op = u32::from(u16::from_be_bytes([self.pmc_ram[i], self.pmc_ram[i + 1]]));
                let res = ((op << 8) / nearplane) as u16;
                let be = res.to_be_bytes();
                self.pmc_ram[i] = be[0];
                self.pmc_ram[i + 1] = be[1];
                i += 2;
            }
            if end_off < self.pmc_ram.len() {
                self.pmc_ram[end_off..].fill(0);
            }
        } else {
            if self.pmc_ram[2] == 0 {
                return;
            }
            let count = usize::from(u16::from_be_bytes([self.pmc_ram[0], self.pmc_ram[1]]));
            let limit = (16 + 14 * count).min(self.pmc_ram.len());
            let mut i = 16usize;
            while i + 13 < limit {
                if self.pmc_ram[i] != 0 {
                    let mut tests_failed = 3u8;
                    for dim in 0..3 {
                        let j = dim * 4;
                        let a_pos = i32::from(i16::from_be_bytes([
                            self.pmc_ram[j + 3],
                            self.pmc_ram[j + 4],
                        ]));
                        let a_size = i32::from(i16::from_be_bytes([
                            self.pmc_ram[j + 5],
                            self.pmc_ram[j + 6],
                        ]));
                        let b_pos = i32::from(i16::from_be_bytes([
                            self.pmc_ram[i + j + 1],
                            self.pmc_ram[i + j + 2],
                        ]));
                        let b_size = i32::from(i16::from_be_bytes([
                            self.pmc_ram[i + j + 3],
                            self.pmc_ram[i + j + 4],
                        ]));

                        let a_max = a_pos + a_size;
                        let a_min = a_pos - a_size;
                        let b_max = b_pos + b_size;
                        let b_min = b_pos - b_size;

                        if b_min > a_min {
                            if a_max >= b_min {
                                tests_failed -= 1;
                            }
                        } else if b_max >= a_min {
                            tests_failed -= 1;
                        }
                    }
                    if tests_failed == 0 {
                        self.pmc_ram[0x0F] = 0;
                    }
                    self.pmc_ram[i + 0x0D] = tests_failed;
                }
                i += 14;
            }
        }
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

impl M6809Bus for SpyMain {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => {
                if self.rambank == 0 {
                    self.work_ram[a]
                } else if (self.rambank & 1) != 0 {
                    self.palette.read_u8(a)
                } else if self.pmcbank {
                    self.pmc_ram[a]
                } else {
                    0
                }
            }
            0x0800..=0x1AFF => self.work_ram[a],
            0x3FD0 => self.port_system,
            0x3FD1 => self.port_p1,
            0x3FD2 => self.port_p2,
            0x3FD3 => self.dsw1,
            0x3FE0 => self.dsw2,
            0x2000..=0x5FFF => self.read_k052109_051960(a - 0x2000),
            0x6000..=0x7FFF => {
                let off = 0x10000 + (usize::from(self.rom_bank) % 12) * 0x2000 + (a - 0x6000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => {
                if self.rambank == 0 {
                    self.work_ram[a] = val;
                } else if (self.rambank & 1) != 0 {
                    self.palette.write_u8(a, val);
                } else if self.pmcbank {
                    self.pmc_ram[a] = val;
                } else {
                    self.pmcpc = val & 0x3F;
                }
            }
            0x0800..=0x1AFF => self.work_ram[a] = val,
            0x3F80 => {
                self.rom_bank =
                    if (val & 0x10) != 0 { 8 + ((val & 0x06) >> 1) } else { (val & 0x0E) >> 1 };
            }
            0x3F90 => {
                self.k052109.set_rmrd((val & 0x04) != 0);
                self.video_enable = (val & 0x08) == 0;
                self.rambank = (val & 0x30) >> 4;
                self.pmcbank = (val & 0x80) != 0;
                if (val & 0x40) != 0 && (self.old_3f90 < 0 || (self.old_3f90 & 0x40) == 0) {
                    self.pmc_run();
                    self.pmc_firq_hold = true;
                }
                self.old_3f90 = i32::from(val);
            }
            0x3FA0 => {} // watchdog
            0x3FB0 => self.sound_latch = val,
            0x3FC0 => self.sound_irq_trigger = true,
            0x2000..=0x5FFF => self.write_k052109_051960(a - 0x2000, val),
            _ => {}
        }
    }
}

struct SpySound {
    audio_rom: Vec<u8>,
    pcm_rom: [Vec<u8>; 2],
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    ym3812: Opl,
    opl_prev_irq: bool,
    k007232: [K007232; 2],
}

impl Z80Bus for SpySound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000..=0xA00D => self.k007232[0].read((addr - 0xA000) as u8, Some(&self.pcm_rom[0])),
            0xB000..=0xB00D => self.k007232[1].read((addr - 0xB000) as u8, Some(&self.pcm_rom[1])),
            0xC000..=0xC001 => self.ym3812.read_port((addr & 1) as u8),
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
            0xC000..=0xC001 => self.ym3812.write_port((addr & 1) as u8, val),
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

/// Konami S.P.Y. - Special Project Y (`GX857`) arcade board driver.
pub struct SpyDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809,
    sound_cpu: Z80,
    main: SpyMain,
    sound: SpySound,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sound_frac: f64,
    opl_frac: f64,
    pcm_frac: f64,
    opl_buf: Vec<i16>,
    pcm_buf: [Vec<i16>; 2],
    audio_out: Vec<i16>,
}

impl SpyDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let raw_main = rom_set.require_region("maincpu")?;
        if raw_main.len() < 0x20000 {
            return Err("spy maincpu ROM region smaller than 0x20000 bytes".to_owned());
        }
        // Rearrange 0x20000 (857n03 + 857n02) into MAME's 0x28000 banked layout:
        // [0x08000..0x10000] = raw[0x18000..0x20000] (fixed top 32K)
        // [0x10000..0x20000] = raw[0x00000..0x10000] (banks 0..7)
        // [0x20000..0x28000] = raw[0x10000..0x18000] (banks 8..11)
        let mut main_rom = vec![0u8; 0x28000];
        main_rom[0x08000..0x10000].copy_from_slice(&raw_main[0x18000..0x20000]);
        main_rom[0x10000..0x20000].copy_from_slice(&raw_main[0x00000..0x10000]);
        main_rom[0x20000..0x28000].copy_from_slice(&raw_main[0x10000..0x18000]);

        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let pcm1_rom = rom_set.require_region("k007232_1")?.to_vec();
        let pcm2_rom = rom_set.require_region("k007232_2")?.to_vec();

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);

        let main = SpyMain {
            main_rom,
            char_rom,
            sprite_rom,
            work_ram: vec![0; 0x1B00],
            pmc_ram: vec![0; 0x800],
            palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            rom_bank: 0,
            rambank: 0,
            pmcbank: false,
            pmcpc: 0,
            video_enable: false,
            old_3f90: -1,
            sound_latch: 0,
            sound_irq_trigger: false,
            main_irq_clear: false,
            pmc_firq_hold: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x4E,
        };

        let sound = SpySound {
            audio_rom,
            pcm_rom: [pcm1_rom, pcm2_rom],
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            ym3812: Opl::ym3812(),
            opl_prev_irq: false,
            k007232: [K007232::with_clock(SOUND_CLOCK_U32), K007232::with_clock(SOUND_CLOCK_U32)],
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809::new(),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            sprite_gfx,
            surface: KonamiSurface::new(304, 224, 8, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sound_frac: 0.0,
            opl_frac: 0.0,
            pcm_frac: 0.0,
            opl_buf: Vec::with_capacity(1024),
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
        // Lives = 3 (0x02), unused bit 2 high (0x04), Bonus 20k only (0x08), Demo Sounds On (0x00)
        self.main.dsw1 = dsw1;
        self.main.dsw2 = 0x02 | 0x04 | 0x08 | diff_bits;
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
        self.main.port_p1 = pack_konami_alt_b21(input.pads[0]);
        self.main.port_p2 = pack_konami_alt_b21(input.pads[1]);
    }

    fn render_video(&mut self) {
        self.surface.clear(self.main.palette.get(LAYER_COLORBASE[0] * 16));
        if !self.main.video_enable {
            return;
        }
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_A,
            &self.tile_gfx,
            &self.main.palette,
            true,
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
        self.main.k051960.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.main.palette,
            -1,
            -1,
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

impl ArcadeDriver for SpyDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX857: MC6809E @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, K052591, YM3812, 2x K007232"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.opl_buf.clear();
        self.pcm_buf[0].clear();
        self.pcm_buf[1].clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let opl_per_line = OPL_SAMPLE_RATE / line_hz;
        let pcm_per_line = K7232_SAMPLE_RATE / line_hz;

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
                let firq_fired = if self.main.pmc_firq_hold && (self.main_cpu.cc & cc::F) == 0 {
                    self.main_cpu.set_firq(true);
                    true
                } else {
                    false
                };
                let cyc = self.main_cpu.step(&mut self.main);
                if firq_fired {
                    self.main_cpu.set_firq(false);
                    self.main.pmc_firq_hold = false;
                }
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

            self.opl_frac += opl_per_line;
            let opl_n = self.opl_frac.floor() as u32;
            if opl_n > 0 {
                self.opl_frac -= f64::from(opl_n);
                if render_audio {
                    for _ in 0..opl_n {
                        self.opl_buf.push(self.sound.ym3812.step_sample());
                    }
                } else {
                    self.sound.ym3812.step_timers_only(opl_n);
                }
                let opl_irq = self.sound.ym3812.irq();
                if opl_irq && !self.sound.opl_prev_irq {
                    self.sound_cpu.nmi();
                }
                self.sound.opl_prev_irq = opl_irq;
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
            self.mixer.mix_resampled_mono(&self.opl_buf, route(1.0, OPL));
            self.mixer.mix_resampled_sum(&self.pcm_buf[0], route(0.20, K007232));
            self.mixer.mix_resampled_sum(&self.pcm_buf[1], route(0.20, K007232));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.pmc_ram.fill(0);
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k051960.reset();
        self.main.rom_bank = 0;
        self.main.rambank = 0;
        self.main.pmcbank = false;
        self.main.pmcpc = 0;
        self.main.video_enable = false;
        self.main.old_3f90 = -1;
        self.main.sound_latch = 0;
        self.main.sound_irq_trigger = false;
        self.main.main_irq_clear = false;
        self.main.pmc_firq_hold = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.ym3812.reset();
        self.sound.opl_prev_irq = false;
        self.sound.k007232[0].reset();
        self.sound.k007232[1].reset();

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.opl_frac = 0.0;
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
        io.section(*b"SPYY", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.pmc_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.rom_bank.state(io);
            self.main.rambank.state(io);
            self.main.pmcbank.state(io);
            self.main.pmcpc.state(io);
            self.main.video_enable.state(io);
            self.main.old_3f90.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_trigger.state(io);
            self.main.main_irq_clear.state(io);
            self.main.pmc_firq_hold.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.ym3812.state(io);
            self.sound.opl_prev_irq.state(io);
            self.sound.k007232[0].state(io);
            self.sound.k007232[1].state(io);

            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.opl_frac.state(io);
            self.pcm_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami S.P.Y. driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SpyDriver::new(rom_set, config)?))
}
