//! Konami Super Contra (`GX775`), Thunder Cross (`GX873`), and Gang Busters (`GX878`)
//! arcade board driver (1988).
//!
//! Hardware:
//! - Main CPU: Konami `052001` (`scontra`, `thunderx`) / `052526` (`gbusters`) @ 3.000 MHz
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` (`051961`) 3-layer tilemap + Konami `051960` / `051937`
//!   sprite generator, 1024-entry big-endian xBGR555 palette (`320x224`)
//! - Protection: Konami `052591` PMC collision HLE (`thunderx`)
//! - Sound: Yamaha YM2151 OPM (+ Konami `007232` PCM on `scontra` and `gbusters`)
//!
//! Hardware memory maps, callbacks, and `K052591` collision HLE are derived from audited
//! MAME `mame0289` `thunderx.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant, cc};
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
    PMASK_2, new_k052109, new_mixer, pack_konami_player,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Super Contra / Thunder Cross / Gang Busters boards.
pub const DRIVER_ID: &str = "konami_thunderx";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const YM_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 64.0;
const K7232_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;

const LAYER_COLORBASE: [usize; 3] = [768 / 16, 0, 256 / 16];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardKind {
    Scontra,
    Thunderx,
    Gbusters,
}

#[inline]
fn tile_cb_standard(layer: usize, bank: u8, code: usize, attr: u8) -> K052109Tile {
    let final_code = code | (usize::from(attr & 0x1F) << 8) | (usize::from(bank) << 13);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xE0) >> 5);
    K052109Tile { code: final_code, color, flip_x: false, category: 0 }
}

#[inline]
fn tile_cb_gbusters(layer: usize, bank: u8, code: usize, attr: u8) -> K052109Tile {
    let final_code = code
        | (usize::from(attr & 0x0D) << 8)
        | (usize::from(attr & 0x10) << 5)
        | (usize::from(bank) << 12);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xE0) >> 5);
    K052109Tile { code: final_code, color, flip_x: false, category: 0 }
}

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let priority = match color & 0x30 {
        0x00 => 0,
        0x10 => PMASK_2 | PMASK_1,
        0x20 => PMASK_2,
        _ => 0xFFFF,
    };
    K051960Sprite { code, color: 32 + usize::from(color & 0x0F), priority, shadow }
}

struct ThunderxMain {
    kind: BoardKind,
    main_rom: Vec<u8>,
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    work_ram: Vec<u8>,
    pmc_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    rom_bank: u8,
    bank5800_mode: u8, // 0 = palette, 1 = PMC (thunderx), 2 = work RAM
    priority: bool,
    latch_1f98: u8,
    sound_latch: u8,
    sound_irq_trigger: bool,
    main_irq_clear: bool,
    main_nmi_clear: bool,
    pmc_firq_delay: u32,
    pmc_firq_hold: bool,
    port_system: u8,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl ThunderxMain {
    fn pmc_run(&mut self) {
        let len = self.pmc_ram.len();
        if len < 8 {
            return;
        }
        let e0 = usize::from(u16::from_be_bytes([self.pmc_ram[0], self.pmc_ram[1]])).min(len);
        let e1 = usize::from(self.pmc_ram[2]).min(len);
        let (s0, s1, p0_lim) = if self.pmc_ram[5] < 16 {
            (
                usize::from(u16::from_be_bytes([self.pmc_ram[5], self.pmc_ram[6]])),
                usize::from(self.pmc_ram[7]),
                0x136usize,
            )
        } else {
            (usize::from(self.pmc_ram[5]), usize::from(self.pmc_ram[6]), 0x0E6usize)
        };
        let cm = self.pmc_ram[3];
        let hm = self.pmc_ram[4];

        let mut p0 = s0;
        while p0 + 4 < e0 && p0 + 4 < len {
            let p0_flags = self.pmc_ram[p0];
            if (p0_flags & cm) != 0 {
                let p0_w = i32::from(self.pmc_ram[p0 + 1]);
                let p0_h = i32::from(self.pmc_ram[p0 + 2]);
                let p0_x = i32::from(self.pmc_ram[p0 + 3]);
                let p0_y = i32::from(self.pmc_ram[p0 + 4]);

                let mut p1 = s1;
                while p1 + 4 < e1 && p1 + 4 < len {
                    let p1_flags = self.pmc_ram[p1];
                    if (p1_flags & hm) != 0 {
                        let p1_w = i32::from(self.pmc_ram[p1 + 1]);
                        let p1_h = i32::from(self.pmc_ram[p1 + 2]);
                        let p1_x = i32::from(self.pmc_ram[p1 + 3]);
                        let p1_y = i32::from(self.pmc_ram[p1 + 4]);

                        if p1_w + p0_w >= (p1_x - p0_x).abs() && p1_h + p0_h >= (p1_y - p0_y).abs()
                        {
                            let new_p1 = (p1_flags & 0x8F) | 0x10;
                            self.pmc_ram[p1] = new_p1;
                            if p0 + 4 >= p0_lim {
                                self.pmc_ram[p0] = (p0_flags & 0x9B) | (new_p1 & 0x04) | 0x10;
                            }
                            break;
                        }
                    }
                    p1 += 5;
                }
            }
            p0 += 5;
        }
        self.pmc_firq_delay = 100;
    }

    fn read_k052109_051960(&mut self, offset: usize) -> u8 {
        let cb = if self.kind == BoardKind::Gbusters { tile_cb_gbusters } else { tile_cb_standard };
        if !self.k052109.rmrd_line {
            if (0x3800..0x3808).contains(&offset) {
                self.k051960.read_1937(offset - 0x3800, &self.sprite_rom, sprite_callback)
            } else if offset < 0x3C00 {
                self.k052109.read(offset, &self.char_rom, cb)
            } else {
                self.k051960.read(offset - 0x3C00, &self.sprite_rom, sprite_callback)
            }
        } else {
            self.k052109.read(offset, &self.char_rom, cb)
        }
    }

    fn write_k052109_051960(&mut self, offset: usize, val: u8) {
        if (0x3800..0x3808).contains(&offset) {
            let _ = self.k051960.write_1937(offset - 0x3800, val);
        } else if offset < 0x3C00 {
            let (clr_nmi, _, clr_irq) = self.k052109.write(offset, val);
            if clr_irq {
                self.main_irq_clear = true;
            }
            if clr_nmi && self.kind == BoardKind::Thunderx {
                self.main_nmi_clear = true;
            }
        } else {
            self.k051960.write(offset - 0x3C00, val);
        }
    }
}

impl Hd6309Bus for ThunderxMain {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x1F90 => self.port_system,
            0x1F91 => self.port_p1,
            0x1F92 => self.port_p2,
            0x1F93 => self.dsw3,
            0x1F94 => self.dsw1,
            0x1F95 => self.dsw2,
            0x1F98 => self.latch_1f98,
            0x0000..=0x3FFF => self.read_k052109_051960(a),
            0x4000..=0x57FF => self.work_ram[a - 0x4000],
            0x5800..=0x5FFF => match self.bank5800_mode {
                0 => self.palette.read_u8(a - 0x5800),
                1 => {
                    if (self.latch_1f98 & 0x02) != 0 {
                        self.pmc_ram[a - 0x5800]
                    } else {
                        0
                    }
                }
                _ => self.work_ram[a - 0x4000],
            },
            0x6000..=0x7FFF => {
                let bank = usize::from(self.rom_bank & 0x0F);
                let base =
                    if bank < 8 { (bank & 3) * 0x2000 } else { 0x10000 + (bank - 8) * 0x2000 };
                self.main_rom.get(base + (a - 0x6000)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x1F80 => match self.kind {
                BoardKind::Scontra => {
                    self.rom_bank = val & 0x0F;
                    self.bank5800_mode = if (val & 0x10) != 0 { 2 } else { 0 };
                    self.priority = (val & 0x80) != 0;
                }
                BoardKind::Thunderx => {
                    self.bank5800_mode = if (val & 0x10) != 0 {
                        1
                    } else if (val & 0x01) != 0 {
                        2
                    } else {
                        0
                    };
                    self.priority = (val & 0x08) != 0;
                }
                BoardKind::Gbusters => {
                    self.bank5800_mode = if (val & 0x01) != 0 { 2 } else { 0 };
                    self.priority = (val & 0x08) != 0;
                }
            },
            0x1F84 => self.sound_latch = val,
            0x1F88 => self.sound_irq_trigger = true,
            0x1F8C => {} // watchdog
            0x1F98 => {
                if self.kind == BoardKind::Thunderx
                    && (val & 0x04) != 0
                    && (self.latch_1f98 & 0x04) == 0
                {
                    self.pmc_run();
                }
                self.k052109.set_rmrd((val & 0x01) != 0);
                self.latch_1f98 = val;
            }
            0x0000..=0x3FFF => self.write_k052109_051960(a, val),
            0x4000..=0x57FF => self.work_ram[a - 0x4000] = val,
            0x5800..=0x5FFF => match self.bank5800_mode {
                0 => self.palette.write_u8(a - 0x5800, val),
                1 => {
                    if (self.latch_1f98 & 0x02) != 0 {
                        self.pmc_ram[a - 0x5800] = val;
                    }
                }
                _ => self.work_ram[a - 0x4000] = val,
            },
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        if self.kind != BoardKind::Scontra {
            self.rom_bank = val & 0x0F;
        }
    }
}

struct ThunderxSound {
    has_k007232: bool,
    audio_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    ym2151: Ym2151,
    k007232: K007232,
}

impl Z80Bus for ThunderxSound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000 => self.sound_latch,
            0xB000..=0xB00D if self.has_k007232 => {
                self.k007232.read((addr - 0xB000) as u8, Some(&self.pcm_rom))
            }
            0xC000..=0xC001 => self.ym2151.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)] = val,
            0xB000..=0xB00D if self.has_k007232 => {
                let reg = (addr - 0xB000) as u8;
                self.k007232.write(reg, val, Some(&self.pcm_rom));
                if reg == 0x0C {
                    let v0 = (val >> 4) & 0x0F;
                    let v1 = val & 0x0F;
                    self.k007232.set_volume(0, v0, v0);
                    self.k007232.set_volume(1, v1, v1);
                }
            }
            0xC000 => self.ym2151.write_address(val),
            0xC001 => self.ym2151.write_data(val),
            0xF000 if self.has_k007232 => {
                let bank_a = u32::from(val & 0x03) * 0x20000;
                let bank_b = u32::from((val >> 2) & 0x03) * 0x20000;
                self.k007232.set_bank(bank_a, bank_b);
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

/// Konami Super Contra / Thunder Cross / Gang Busters arcade board driver.
pub struct ThunderxDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: ThunderxMain,
    sound: ThunderxSound,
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

impl ThunderxDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let kind = match rom_set.desc.shortname {
            "scontra" | "scontraa" | "scontraj" => BoardKind::Scontra,
            "gbusters" | "gbustersa" | "crazycop" => BoardKind::Gbusters,
            _ => BoardKind::Thunderx,
        };
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let has_k007232 = kind != BoardKind::Thunderx;
        let pcm_rom =
            if has_k007232 { rom_set.require_region("k007232")?.to_vec() } else { Vec::new() };

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);

        let main = ThunderxMain {
            kind,
            main_rom,
            char_rom,
            sprite_rom,
            work_ram: vec![0; 0x2000],
            pmc_ram: vec![0; 0x800],
            palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            rom_bank: 0,
            bank5800_mode: 0,
            priority: false,
            latch_1f98: 0,
            sound_latch: 0,
            sound_irq_trigger: false,
            main_irq_clear: false,
            main_nmi_clear: false,
            pmc_firq_delay: 0,
            pmc_firq_hold: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5A,
            dsw3: 0xF7,
        };

        let sound = ThunderxSound {
            has_k007232,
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
        let dsw2 = match self.main.kind {
            BoardKind::Gbusters => 0x02 | 0x04 | 0x10 | diff_bits,
            _ => 0x02 | 0x18 | diff_bits,
        };
        let dsw3 = match self.main.kind {
            BoardKind::Scontra => 0xF7, // 5 continues / flip off / test off
            _ => 0xFF,
        };
        self.main.dsw1 = dsw1;
        self.main.dsw2 = dsw2;
        self.main.dsw3 = dsw3;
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
        self.main.port_system = sys;
        self.main.port_p1 = pack_konami_player(input.pads[0], false, false);
        self.main.port_p2 = pack_konami_player(input.pads[1], false, false);

        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            self.main.dsw3 &= !0x04;
        } else {
            self.main.dsw3 |= 0x04;
        }
    }

    fn render_video(&mut self) {
        let tile_cb =
            if self.main.kind == BoardKind::Gbusters { tile_cb_gbusters } else { tile_cb_standard };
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
            tile_cb,
        );

        let (bg, fg) = if self.main.priority {
            (K052109::LAYER_B, K052109::LAYER_A)
        } else {
            (K052109::LAYER_A, K052109::LAYER_B)
        };
        self.main.k052109.draw_layer(
            &mut self.surface,
            bg,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            1,
            0xFF,
            tile_cb,
        );
        self.main.k052109.draw_layer(
            &mut self.surface,
            fg,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            2,
            0xFF,
            tile_cb,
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
            tile_cb,
        );
    }
}

impl ArcadeDriver for ThunderxDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.main.kind {
            BoardKind::Scontra => {
                "Konami GX775: K052001 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, YM2151, K007232"
                    .to_owned()
            }
            BoardKind::Thunderx => {
                "Konami GX873: K052001 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, K052591, YM2151"
                    .to_owned()
            }
            BoardKind::Gbusters => {
                "Konami GX878: K052526 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, YM2151, K007232"
                    .to_owned()
            }
        }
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
            if self.main.kind == BoardKind::Thunderx
                && (line & 0x1F) == 0
                && self.main.k052109.nmi_enabled()
            {
                self.main_cpu.set_nmi(true);
            }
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

                if self.main.pmc_firq_delay > 0 {
                    if self.main.pmc_firq_delay <= cyc {
                        self.main.pmc_firq_delay = 0;
                        self.main.pmc_firq_hold = true;
                    } else {
                        self.main.pmc_firq_delay -= cyc;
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

            if self.sound.has_k007232 {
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
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_sum(&self.ym_buf, route(0.50, YM2151));
            if self.sound.has_k007232 {
                self.mixer.mix_resampled_sum(&self.pcm_buf, route(0.10, K007232));
            }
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
        self.main.bank5800_mode = 0;
        self.main.priority = false;
        self.main.latch_1f98 = 0;
        self.main.sound_latch = 0;
        self.main.sound_irq_trigger = false;
        self.main.main_irq_clear = false;
        self.main.main_nmi_clear = false;
        self.main.pmc_firq_delay = 0;
        self.main.pmc_firq_hold = false;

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
        io.section(*b"THNX", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.pmc_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.rom_bank.state(io);
            self.main.bank5800_mode.state(io);
            self.main.priority.state(io);
            self.main.latch_1f98.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_trigger.state(io);
            self.main.main_irq_clear.state(io);
            self.main.main_nmi_clear.state(io);
            self.main.pmc_firq_delay.state(io);
            self.main.pmc_firq_hold.state(io);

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

/// Constructs a Konami Super Contra / Thunder Cross / Gang Busters driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ThunderxDriver::new(rom_set, config)?))
}
