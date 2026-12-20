//! Konami The Main Event (`GX799`, 1988) and Devastators (`GX890`, 1988) arcade board driver.
//!
//! Hardware (`PWB351024A`):
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` 3-layer tilemap + Konami `051960` / `051937` sprites,
//!   256-entry big-endian xBGR555 palette (`288x224`)
//! - Protection/Math (`devstors`): Konami `051733` divider/sqrt/LFSR/NMI timer
//! - Sound: Konami `007232` PCM + NEC uPD7759 ADPCM (`mainevt`) or Yamaha YM2151 (`devstors`)
//!
//! Hardware memory maps, callbacks, and DIP switches are derived from audited
//! MAME `mame0289` `mainevt.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, UPD7759, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K007232;
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051733, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite, k052109::K052109Tile,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_2,
    PMASK_4, PMASK_8, new_k052109, new_mixer, pack_konami_player,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for The Main Event / Devastators boards.
pub const DRIVER_ID: &str = "konami_mainevt";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CLOCK_U32: u32 = 3_579_545;
const YM_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 64.0;
const K7232_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 128.0;
const UPD_CLOCK_HZ: f64 = 640_000.0;
const UPD_STEP_CLOCKS: u32 = 16;
const UPD_STEP_RATE: f64 = UPD_CLOCK_HZ / (UPD_STEP_CLOCKS as f64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardKind {
    MainEvt4P,
    MainEvt2P,
    Devstors,
}

#[inline]
fn tile_cb_mainevt(layer: usize, _bank: u8, code: usize, attr: u8) -> K052109Tile {
    const LAYER_COLORBASE: [usize; 3] = [0, 128 / 16, 64 / 16];
    let flip_x = (attr & 0x02) != 0;
    let category = if layer == K052109::LAYER_B { (attr & 0x20) >> 5 } else { 0 };
    let final_code = code | (usize::from(attr & 0x01) << 8) | (usize::from(attr & 0x1C) << 7);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xC0) >> 6);
    K052109Tile { code: final_code, color, flip_x, category }
}

#[inline]
fn tile_cb_devstors(layer: usize, _bank: u8, code: usize, attr: u8) -> K052109Tile {
    const LAYER_COLORBASE: [usize; 3] = [0, 0, 64 / 16];
    let final_code = code | (usize::from(attr & 0x01) << 8) | (usize::from(attr & 0x3C) << 7);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xC0) >> 6);
    K052109Tile { code: final_code, color, flip_x: false, category: 0 }
}

#[inline]
fn sprite_cb_mainevt(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let priority = if (color & 0x20) != 0 {
        PMASK_8
    } else if (color & 0x40) != 0 {
        PMASK_8 | PMASK_4
    } else {
        PMASK_8 | PMASK_4 | PMASK_2
    };
    K051960Sprite { code, color: 12 + usize::from(color & 0x03), priority, shadow }
}

#[inline]
fn sprite_cb_devstors(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    K051960Sprite { code, color: 8 + usize::from(color & 0x07), priority: 0, shadow }
}

struct MainEvtMain {
    kind: BoardKind,
    main_rom: Vec<u8>,
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    work_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    k051733: K051733,
    rom_bank: u8,
    sound_latch: u8,
    sound_irq_trigger: bool,
    main_irq_clear: bool,
    port_system: u8,
    port_p: [u8; 4],
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl MainEvtMain {
    fn is_devstors(&self) -> bool {
        self.kind == BoardKind::Devstors
    }

    fn read_k052109_051960(&mut self, offset: usize) -> u8 {
        let tcb = if self.is_devstors() { tile_cb_devstors } else { tile_cb_mainevt };
        let scb = if self.is_devstors() { sprite_cb_devstors } else { sprite_cb_mainevt };
        if !self.k052109.rmrd_line {
            if (0x3800..0x3808).contains(&offset) {
                self.k051960.read_1937(offset - 0x3800, &self.sprite_rom, scb)
            } else if offset < 0x3C00 {
                self.k052109.read(offset, &self.char_rom, tcb)
            } else {
                self.k051960.read(offset - 0x3C00, &self.sprite_rom, scb)
            }
        } else {
            self.k052109.read(offset, &self.char_rom, tcb)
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

impl Hd6309Bus for MainEvtMain {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x1F8C => 0xFF, // watchdog
            0x1F94 => self.port_system,
            0x1F95 => self.port_p[0],
            0x1F96 => self.port_p[1],
            0x1F97 => self.dsw1,
            0x1F98 => self.dsw3,
            0x1F99 if !self.is_devstors() => self.port_p[2],
            0x1F9A if !self.is_devstors() => self.port_p[3],
            0x1F9B => self.dsw2,
            0x1FA0..=0x1FBF if self.is_devstors() => self.k051733.read(a - 0x1FA0),
            0x0000..=0x3FFF => self.read_k052109_051960(a),
            0x4000..=0x5DFF => self.work_ram[a - 0x4000],
            0x5E00..=0x5FFF => self.palette.read_u8(a - 0x5E00),
            0x6000..=0x7FFF => {
                let off = usize::from(self.rom_bank & 0x03) * 0x2000 + (a - 0x6000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x1F80 => {
                self.rom_bank = val & 0x03;
                self.k052109.set_rmrd((val & 0x40) != 0);
            }
            0x1F84 => self.sound_latch = val,
            0x1F88 => self.sound_irq_trigger = true,
            0x1F8C | 0x1F90 => {} // watchdog / coin counters + LEDs
            0x1FA0..=0x1FBF if self.is_devstors() => self.k051733.write(a - 0x1FA0, val),
            0x0000..=0x3FFF => self.write_k052109_051960(a, val),
            0x4000..=0x5DFF => self.work_ram[a - 0x4000] = val,
            0x5E00..=0x5FFF => self.palette.write_u8(a - 0x5E00, val),
            _ => {}
        }
    }
}

struct MainEvtSound {
    is_devstors: bool,
    audio_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    upd_rom: Vec<u8>,
    sound_ram: [u8; 0x400],
    sound_latch: u8,
    irq_pending: bool,
    sound_irq_mask: bool,
    upd_bank: u8,
    k007232: K007232,
    ym2151: Ym2151,
    upd7759: Upd7759,
}

impl Z80Bus for MainEvtSound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x83FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000 => self.sound_latch,
            0xB000..=0xB00D => self.k007232.read((addr - 0xB000) as u8, Some(&self.pcm_rom)),
            0xC000..=0xC001 if self.is_devstors => self.ym2151.read_status(),
            0xD000 if !self.is_devstors => {
                // /BUSY is active-low (1 = idle, 0 = busy)
                if self.upd7759.busy() { 0 } else { 1 }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x83FF => self.sound_ram[usize::from(addr - 0x8000)] = val,
            0x9000 if !self.is_devstors => self.upd7759.write_port(val),
            0xB000..=0xB00D => {
                let reg = (addr - 0xB000) as u8;
                self.k007232.write(reg, val, Some(&self.pcm_rom));
                if reg == 0x0C {
                    let v0 = (val >> 4) & 0x0F;
                    let v1 = val & 0x0F;
                    self.k007232.set_volume(0, v0, v0);
                    self.k007232.set_volume(1, v1, v1);
                }
            }
            0xC000 if self.is_devstors => self.ym2151.write_address(val),
            0xC001 if self.is_devstors => self.ym2151.write_data(val),
            0xE000 => {
                if !self.is_devstors {
                    // /RESET is active-low (bit 1 = 0 puts chip in reset)
                    self.upd7759.set_reset((val & 0x02) == 0);
                    // /ST active-low inverted on PCB -> bit 0 rising 0->1 triggers start
                    let start = (val & 0x01) != 0;
                    let rom_bank = usize::from(self.upd_bank & 0x03);
                    let start_off = if self.upd_rom.is_empty() {
                        0
                    } else {
                        (rom_bank * 0x20000) % self.upd_rom.len()
                    };
                    let end_off = (start_off + 0x20000).min(self.upd_rom.len());
                    self.upd7759.set_start(start, &self.upd_rom[start_off..end_off]);
                }
                self.sound_irq_mask = (val & 0x04) != 0;
            }
            0xF000 => {
                let bank_a = u32::from(val & 0x03) * 0x20000;
                let bank_b = u32::from((val >> 2) & 0x03) * 0x20000;
                self.k007232.set_bank(bank_a, bank_b);
                if !self.is_devstors {
                    self.upd_bank = (val >> 4) & 0x03;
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

/// Konami The Main Event / Devastators arcade board driver.
pub struct MainEvtDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: MainEvtMain,
    sound: MainEvtSound,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    pcm_frac: f64,
    upd_frac: f64,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    upd_buf: Vec<i16>,
    audio_out: Vec<i16>,
}

impl MainEvtDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let kind = match rom_set.desc.shortname {
            "mainevt" | "mainevto" => BoardKind::MainEvt4P,
            "mainevt2p" | "ringohja" => BoardKind::MainEvt2P,
            _ => BoardKind::Devstors,
        };
        let is_devstors = kind == BoardKind::Devstors;

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();
        let pcm_rom = rom_set.require_region("k007232")?.to_vec();
        let upd_rom =
            if !is_devstors { rom_set.require_region("upd")?.to_vec() } else { Vec::new() };

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);
        let origin_x = if is_devstors { 24 } else { 16 };

        let main = MainEvtMain {
            kind,
            main_rom,
            char_rom,
            sprite_rom,
            work_ram: vec![0; 0x1E00],
            palette: KonamiPalette::new(256, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            k051733: K051733::new(),
            rom_bank: 0,
            sound_latch: 0,
            sound_irq_trigger: false,
            main_irq_clear: false,
            port_system: 0xFF,
            port_p: [0xFF; 4],
            dsw1: 0xFF,
            dsw2: 0x57,
            dsw3: 0xFF,
        };

        let sound = MainEvtSound {
            is_devstors,
            audio_rom,
            pcm_rom,
            upd_rom,
            sound_ram: [0; 0x400],
            sound_latch: 0,
            irq_pending: false,
            sound_irq_mask: false,
            upd_bank: 0,
            k007232: K007232::with_clock(SOUND_CLOCK_U32),
            ym2151: Ym2151::new(),
            upd7759: Upd7759::new(UpdMode::Standalone),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Hd6309),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            sprite_gfx,
            surface: KonamiSurface::new(288, 224, origin_x, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sound_frac: 0.0,
            ym_frac: 0.0,
            pcm_frac: 0.0,
            upd_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
            pcm_buf: Vec::with_capacity(1024),
            upd_buf: Vec::with_capacity(1024),
            audio_out: Vec::new(),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let mut dsw1 = 0xFFu8;
        if self.config.free_play && self.main.kind == BoardKind::Devstors {
            dsw1 &= 0xF0;
        }
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        let dsw2 = match self.main.kind {
            BoardKind::Devstors => 0x02 | 0x04 | 0x10 | diff_bits,
            _ => 0x07 | 0x10 | diff_bits,
        };
        self.main.dsw1 = dsw1;
        self.main.dsw2 = dsw2;
        self.main.dsw3 = 0xFF;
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

        match self.main.kind {
            BoardKind::MainEvt4P => {
                if input.pads[2].has(ArcadePad::COIN) {
                    sys &= !0x04;
                }
                if input.pads[3].has(ArcadePad::COIN) {
                    sys &= !0x08;
                }
                if input.pads[1].has(ArcadePad::SERVICE) {
                    sys &= !0x20;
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
            }
            BoardKind::MainEvt2P => {
                if input.pads[1].has(ArcadePad::SERVICE) {
                    sys &= !0x20;
                }
                self.main.port_p[0] = pack_konami_player(input.pads[0], true, true);
                self.main.port_p[1] = pack_konami_player(input.pads[1], true, true);
                self.main.port_p[2] = 0xFF;
                self.main.port_p[3] = 0xFF;
            }
            BoardKind::Devstors => {
                self.main.port_p[0] = pack_konami_player(input.pads[0], false, true);
                self.main.port_p[1] = pack_konami_player(input.pads[1], false, true);
                self.main.port_p[2] = 0xFF;
                self.main.port_p[3] = 0xFF;
            }
        }
        self.main.port_system = sys;

        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            self.main.dsw3 &= !0x04;
        } else {
            self.main.dsw3 |= 0x04;
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);
        if self.main.is_devstors() {
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &self.tile_gfx,
                &self.main.palette,
                true,
                None,
                0,
                0xFF,
                tile_cb_devstors,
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
                tile_cb_devstors,
            );
            self.main.k051960.draw_sprites(
                &mut self.surface,
                &self.sprite_gfx,
                &self.main.palette,
                0,
                0,
                sprite_cb_devstors,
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
                tile_cb_devstors,
            );
        } else {
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &self.tile_gfx,
                &self.main.palette,
                true,
                None,
                1,
                0xFF,
                tile_cb_mainevt,
            );
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_B,
                &self.tile_gfx,
                &self.main.palette,
                false,
                Some(1),
                2,
                0xFF,
                tile_cb_mainevt,
            );
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_B,
                &self.tile_gfx,
                &self.main.palette,
                false,
                Some(0),
                4,
                0xFF,
                tile_cb_mainevt,
            );
            self.main.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_FIX,
                &self.tile_gfx,
                &self.main.palette,
                false,
                None,
                8,
                0xFF,
                tile_cb_mainevt,
            );
            self.main.k051960.draw_sprites(
                &mut self.surface,
                &self.sprite_gfx,
                &self.main.palette,
                -1,
                -1,
                sprite_cb_mainevt,
            );
        }
    }
}

impl ArcadeDriver for MainEvtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.main.is_devstors() {
            "Konami GX890: HD6309E @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, K051733, YM2151, K007232"
                .to_owned()
        } else {
            "Konami GX799: HD6309E @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, K007232, uPD7759"
                .to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();
        self.pcm_buf.clear();
        self.upd_buf.clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let ym_per_line = YM_SAMPLE_RATE / line_hz;
        let pcm_per_line = K7232_SAMPLE_RATE / line_hz;
        let upd_per_line = UPD_STEP_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.main.k051960.tick_busy();

            if line == 0 && self.main.is_devstors() {
                let _ = self.main.k051733.clock_nmi(false);
            }
            if line == K052109_VBLANK_LINE {
                self.main.k051960.vblank_dma();
                if self.main.k052109.irq_enabled() {
                    self.main_cpu.set_irq(true);
                }
                if self.main.is_devstors() && self.main.k051733.clock_nmi(true) {
                    self.main_cpu.set_nmi(true);
                    self.main_cpu.set_nmi(false);
                }
            }

            // Periodic sound timer interrupts
            if self.sound.sound_irq_mask {
                if self.sound.is_devstors {
                    if (line & 0x3F) == 0x20 {
                        self.sound.irq_pending = true;
                    }
                } else if (line & 0x1F) == 0x10 {
                    self.sound_cpu.nmi();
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

            if self.sound.is_devstors {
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
            } else {
                self.upd_frac += upd_per_line;
                let upd_n = self.upd_frac.floor() as u32;
                if upd_n > 0 {
                    self.upd_frac -= f64::from(upd_n);
                    let (start, end) = if self.sound.upd_rom.is_empty() {
                        (0, 0)
                    } else {
                        let s = (usize::from(self.sound.upd_bank & 0x03) * 0x20000)
                            % self.sound.upd_rom.len();
                        (s, (s + 0x20000).min(self.sound.upd_rom.len()))
                    };
                    for _ in 0..upd_n {
                        let s = self
                            .sound
                            .upd7759
                            .step_clocks(UPD_STEP_CLOCKS, &self.sound.upd_rom[start..end]);
                        if render_audio {
                            self.upd_buf.push(s);
                        }
                    }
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
            if self.sound.is_devstors {
                self.mixer.mix_resampled_sum(&self.ym_buf, route(0.30, YM2151));
                self.mixer.mix_resampled_sum(&self.pcm_buf, route(0.20, K007232));
            } else {
                self.mixer.mix_resampled_sum(&self.pcm_buf, route(0.20, K007232));
                self.mixer.mix_resampled_mono(&self.upd_buf, route(0.50, UPD7759));
            }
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
        self.main.k051733.reset();
        self.main.rom_bank = 0;
        self.main.sound_latch = 0;
        self.main.sound_irq_trigger = false;
        self.main.main_irq_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.sound_irq_mask = false;
        self.sound.upd_bank = 0;
        self.sound.k007232.reset();
        self.sound.ym2151.reset();
        self.sound.upd7759.reset();
        self.sound.upd7759.set_reset(true);

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.ym_frac = 0.0;
        self.pcm_frac = 0.0;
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
        io.section(*b"MNEV", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.k051733.state(io);
            self.main.rom_bank.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_trigger.state(io);
            self.main.main_irq_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.sound_irq_mask.state(io);
            self.sound.upd_bank.state(io);
            self.sound.k007232.state(io);
            self.sound.ym2151.state(io);
            self.sound.upd7759.state(io);

            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
            self.pcm_frac.state(io);
            self.upd_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami The Main Event / Devastators driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MainEvtDriver::new(rom_set, config)?))
}
