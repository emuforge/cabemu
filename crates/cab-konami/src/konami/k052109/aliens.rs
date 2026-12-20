//! Konami Aliens (`GX875`, 1990) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` / `051962` 3-layer tilemap + `051960` / `051937`
//!   128-sprite generator (`Base` plane order), 512-entry big-endian xBGR555
//!   palette RAM (`288x224` @ `59.1856 Hz`)
//! - Sound: Yamaha YM2151 OPM (with `CT1`/`CT2` banking `K007232`) + Konami
//!   `007232` dual-channel 7-bit PCM (`3.579545 MHz`, mono output)
//!
//! Hardware register maps, memory banking, VBlank DMA/IRQ, and tile/sprite
//! callbacks are derived from audited MAME `mame0289` `aliens.cpp` (`BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K007232;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::k051960::K051960Sprite;
use crate::konami::chips::k052109::K052109Tile;
use crate::konami::chips::{
    GfxBank, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1,
    PMASK_2, PMASK_4, new_k052109, new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Aliens (`GX875`) boards.
pub const DRIVER_ID: &str = "konami_aliens";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const YM_CLOCK_HZ: f64 = 3_579_545.0;
const K007232_CLOCK_HZ: u32 = 3_579_545;

const MAIN_CYCLES_PER_LINE: f64 = MAIN_CLOCK_HZ / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const SOUND_CYCLES_PER_LINE: f64 =
    SOUND_CLOCK_HZ / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const YM_SAMPLES_PER_LINE: f64 =
    (YM_CLOCK_HZ / 64.0) / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const K007232_SAMPLES_PER_LINE: f64 =
    (K007232_CLOCK_HZ as f64 / 128.0) / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);

const STICK_DEADZONE: i16 = 8192;

#[inline]
fn read_pad_with_stick(input: &FrameInput, player: usize) -> ArcadePad {
    let mut bits = input.pads.get(player).copied().unwrap_or_default().0;
    if let Some(axes) = input.axes.get(player) {
        if axes[0] < -STICK_DEADZONE {
            bits |= ArcadePad::LEFT;
        } else if axes[0] > STICK_DEADZONE {
            bits |= ArcadePad::RIGHT;
        }
        if axes[1] > STICK_DEADZONE {
            bits |= ArcadePad::UP;
        } else if axes[1] < -STICK_DEADZONE {
            bits |= ArcadePad::DOWN;
        }
    }
    ArcadePad(bits)
}

/// Packs `KONAMI8_B12_COIN_START`: L/R/U/D/B1/B2/Coin/Start.
#[inline]
const fn pack_aliens_player(pad: ArcadePad) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::LEFT) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::COIN) {
        v &= !0x40;
    }
    if pad.has(ArcadePad::START) {
        v &= !0x80;
    }
    v
}

#[inline]
fn decode_aliens_tile(layer: usize, bank: u8, raw_code: usize, attr: u8) -> K052109Tile {
    let code = (raw_code & 0xFF) | (usize::from(attr & 0x3F) << 8) | (usize::from(bank) << 14);
    let color = layer * 4 + usize::from((attr & 0xC0) >> 6);
    K052109Tile { code, color, flip_x: false, category: 0 }
}

#[inline]
fn decode_aliens_sprite(raw_code: usize, raw_color: u8, _default_shadow: bool) -> K051960Sprite {
    const SPRITE_COLORBASE: usize = 256 / 16;
    let priority = match raw_color & 0x70 {
        0x10 => 0x00,
        0x00 => PMASK_4,
        0x40 => PMASK_4 | PMASK_2,
        0x20 | 0x60 => PMASK_4 | PMASK_2 | PMASK_1,
        0x50 => PMASK_2,
        0x30 | 0x70 => PMASK_2 | PMASK_1,
        _ => 0x00,
    };
    K051960Sprite {
        code: raw_code | (usize::from(raw_color & 0x80) << 6),
        color: SPRITE_COLORBASE + usize::from(raw_color & 0x0F),
        priority,
        shadow: false,
    }
}

struct AliensMain {
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    spr_rom: Vec<u8>,
    work_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    main_bank: u8,
    pal_view: bool,
    irq_clear: bool,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

struct AliensSound {
    audio_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    k007232_rom: Vec<u8>,
    ym2151: Ym2151,
    k007232: K007232,
    sound_latch: u8,
    irq_pending: bool,
}

struct AliensMainBus<'a> {
    main: &'a mut AliensMain,
    sound: &'a mut AliensSound,
}

impl Hd6309Bus for AliensMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x03FF => {
                if self.main.pal_view {
                    self.main.palette.read_u8(a)
                } else {
                    self.main.work_ram[a]
                }
            }
            0x0400..=0x1FFF => self.main.work_ram[a],
            0x2000..=0x3FFF => {
                let bank = usize::from(self.main.main_bank & 0x1F);
                let off = bank * 0x2000 + (a - 0x2000);
                self.main.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x5F80 => self.main.dsw3,
            0x5F81 => self.main.port_p1,
            0x5F82 => self.main.port_p2,
            0x5F83 => self.main.dsw2,
            0x5F84 => self.main.dsw1,
            0x5F88 => 0xFF, // Watchdog reset
            0x4000..=0x7FFF => {
                let off = a - 0x4000;
                if self.main.k052109.rmrd_line {
                    self.main.k052109.read(off, &self.main.tile_rom, decode_aliens_tile)
                } else if (0x3800..0x3808).contains(&off) {
                    self.main.k051960.read_1937(
                        off - 0x3800,
                        &self.main.spr_rom,
                        decode_aliens_sprite,
                    )
                } else if off < 0x3C00 {
                    self.main.k052109.read(off, &self.main.tile_rom, decode_aliens_tile)
                } else {
                    self.main.k051960.read(off - 0x3C00, &self.main.spr_rom, decode_aliens_sprite)
                }
            }
            0x8000..=0xFFFF => {
                let off = 0x28000 + (a - 0x8000);
                self.main.main_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x03FF => {
                if self.main.pal_view {
                    self.main.palette.write_u8(a, val);
                } else {
                    self.main.work_ram[a] = val;
                }
            }
            0x0400..=0x1FFF => self.main.work_ram[a] = val,
            0x5F88 => {
                self.main.pal_view = (val & 0x20) != 0;
                self.main.k052109.set_rmrd((val & 0x40) != 0);
            }
            0x5F8C => {
                self.sound.sound_latch = val;
                self.sound.irq_pending = true;
            }
            0x4000..=0x7FFF => {
                let off = a - 0x4000;
                if (0x3800..0x3808).contains(&off) {
                    let (clr_irq, _, _) = self.main.k051960.write_1937(off - 0x3800, val);
                    if clr_irq {
                        self.main.irq_clear = true;
                    }
                } else if off < 0x3C00 {
                    let _ = self.main.k052109.write(off, val);
                } else {
                    self.main.k051960.write(off - 0x3C00, val);
                }
            }
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.main.main_bank = val & 0x1F;
    }
}

impl Z80Bus for AliensSound {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x7FFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[a - 0x8000],
            0xA000..=0xA001 => self.ym2151.read_port((a - 0xA000) as u8),
            0xC000 => {
                self.irq_pending = false;
                self.sound_latch
            }
            0xE000..=0xE00D => {
                self.k007232.read((a - 0xE000) as u8, Some(self.k007232_rom.as_slice()))
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        match address {
            0x8000..=0x87FF => self.sound_ram[a - 0x8000] = value,
            0xA000..=0xA001 => {
                let prev_ct = self.ym2151.ct;
                self.ym2151.write_port((a - 0xA000) as u8, value);
                if self.ym2151.ct != prev_ct {
                    // YM2151 CT2 (bit 1) selects channel A bank, CT1 (bit 0) selects channel B bank.
                    let bank_a = if (self.ym2151.ct & 0x02) != 0 { 0x20000 } else { 0 };
                    let bank_b = if (self.ym2151.ct & 0x01) != 0 { 0x20000 } else { 0 };
                    self.k007232.set_bank(bank_a, bank_b);
                }
            }
            0xE000..=0xE00D => {
                self.k007232.write((a - 0xE000) as u8, value, Some(self.k007232_rom.as_slice()));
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

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq_pending { at } else { u64::MAX }
    }
}

/// Konami Aliens (`GX875`) arcade board driver.
pub struct AliensDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: AliensMain,
    sound: AliensSound,
    tile_gfx: GfxBank,
    spr_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    frame_number: u64,
    main_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    pcm_frac: f64,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    audio_out: Vec<i16>,
}

impl AliensDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x30000 {
            main_rom.resize(0x30000, 0xFF);
        }
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();

        let tile_rom = rom_set.require_region("k052109")?.to_vec();
        let tile_gfx = GfxBank::decode_k052109(&tile_rom);

        let spr_rom = rom_set.require_region("k051960")?.to_vec();
        let spr_gfx = GfxBank::decode_k051960_or_244(&spr_rom, false);

        let k007232_rom = rom_set.require_region("k007232")?.to_vec();

        let main = AliensMain {
            main_rom,
            tile_rom,
            spr_rom,
            work_ram: vec![0; 0x2000],
            palette: KonamiPalette::new(512, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            main_bank: 0,
            pal_view: false,
            irq_clear: false,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5E,
            dsw3: 0xFF,
        };

        let sound = AliensSound {
            audio_rom,
            sound_ram: [0; 0x800],
            k007232_rom,
            ym2151: Ym2151::new(),
            k007232: K007232::with_clock(K007232_CLOCK_HZ),
            sound_latch: 0,
            irq_pending: false,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            spr_gfx,
            surface: KonamiSurface::new(288, 224, 16, 16),
            mixer: new_mixer(),
            config: *config,
            frame_number: 0,
            main_frac: 0.0,
            sound_frac: 0.0,
            ym_frac: 0.0,
            pcm_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
            pcm_buf: Vec::with_capacity(1024),
            audio_out: Vec::with_capacity(K052109_AUDIO_FRAMES * 2),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let dsw1 = if self.config.free_play { 0xF0 } else { 0xFF };
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        // Lives = 2 (0x02), unused bits 2..4 = 1 (0x1C), Demo Sounds = On (0x00).
        let dsw2 = 0x02 | 0x1C | diff_bits;
        self.main.dsw1 = dsw1;
        self.main.dsw2 = dsw2;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        self.main.port_p1 = pack_aliens_player(p1);
        self.main.port_p2 = pack_aliens_player(p2);

        let mut dsw3 = 0xFFu8;
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw3 &= !0x04;
        }
        if p1.has(ArcadePad::SERVICE) {
            dsw3 &= !0x10;
        }
        self.main.dsw3 = dsw3;
    }

    fn step_audio_scanline(&mut self, render_audio: bool) {
        self.ym_frac += YM_SAMPLES_PER_LINE;
        let ym_n = self.ym_frac as u32;
        self.ym_frac -= f64::from(ym_n);
        for _ in 0..ym_n {
            let (l, r) = self.sound.ym2151.step_sample();
            if render_audio {
                let mono = ((i32::from(l) + i32::from(r)) >> 1) as i16;
                self.ym_buf.push(mono);
                self.ym_buf.push(mono);
            }
        }

        self.pcm_frac += K007232_SAMPLES_PER_LINE;
        let pcm_n = self.pcm_frac as u32;
        self.pcm_frac -= f64::from(pcm_n);
        for _ in 0..pcm_n {
            let mono = self.sound.k007232.step_sample(self.sound.k007232_rom.as_slice());
            if render_audio {
                self.pcm_buf.push(mono);
                self.pcm_buf.push(mono);
            }
        }
    }

    fn render_frame(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);

        // Layer 1 supplies the background color (opaque, prio 0), then layers 1, 2, 0 write bits 1, 2, 4.
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_A,
            &self.tile_gfx,
            &self.main.palette,
            true,
            None,
            0,
            0x00,
            decode_aliens_tile,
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
            decode_aliens_tile,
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
            decode_aliens_tile,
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
            decode_aliens_tile,
        );

        self.main.k051960.draw_sprites(
            &mut self.surface,
            &self.spr_gfx,
            &self.main.palette,
            -1,
            -1,
            decode_aliens_sprite,
        );
    }
}

impl ArcadeDriver for AliensDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Konami GX875 ({}): 052001 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109 + K051960, YM2151 + K007232",
            self.desc.shortname
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();
        self.pcm_buf.clear();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_per_line = MAIN_CYCLES_PER_LINE * speed_scale;

        for line in 0..K052109_TOTAL_LINES {
            if line == K052109_VBLANK_LINE {
                self.main.k051960.vblank_dma();
                if self.main.k051960.irq_enabled() {
                    self.main_cpu.set_irq(true);
                }
            } else if line > K052109_VBLANK_LINE {
                self.main.k051960.tick_busy();
            }

            self.main_frac += main_per_line;
            let mut main_budget = self.main_frac as i64;
            self.main_frac -= main_budget as f64;
            while main_budget > 0 {
                let mut bus = AliensMainBus { main: &mut self.main, sound: &mut self.sound };
                let c = self.main_cpu.step(&mut bus);
                if self.main.irq_clear {
                    self.main.irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                main_budget -= i64::from(c);
            }
            self.main_frac += main_budget as f64;

            self.sound_frac += SOUND_CYCLES_PER_LINE;
            let sound_step = self.sound_frac as u64;
            self.sound_frac -= sound_step as f64;
            let z80_target = self.sound_cpu.cycles().saturating_add(sound_step);
            self.sound_cpu.run(&mut self.sound, z80_target);

            self.step_audio_scanline(render_audio);
        }

        if render_video {
            self.render_frame();
        }

        self.audio_out.clear();
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(0.60 * 2.0, YM2151));
            self.mixer.mix_resampled_stereo(&self.pcm_buf, route(0.20 * 2.0, K007232));
            let mixed = self.mixer.finish_frame(false);
            self.audio_out.extend_from_slice(mixed);
        }

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k051960.reset();
        self.main.main_bank = 0;
        self.main.pal_view = false;
        self.main.irq_clear = false;

        self.sound.sound_ram = [0; 0x800];
        self.sound.ym2151.reset();
        self.sound.k007232.reset();
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        let mut bus = AliensMainBus { main: &mut self.main, sound: &mut self.sound };
        self.main_cpu.reset(&mut bus);

        self.sound_cpu.reset();
        self.mixer.reset();
        self.surface.clear([0, 0, 0, 0xFF]);
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.ym_frac = 0.0;
        self.pcm_frac = 0.0;
        self.audio_out.clear();
        self.frame_number = 0;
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

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ALIE", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.main_bank.state(io);
            self.main.pal_view.state(io);
            self.main.irq_clear.state(io);
            self.main.dsw1.state(io);
            self.main.dsw2.state(io);
            self.main.dsw3.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.ym2151.state(io);
            self.sound.k007232.state(io);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);

            self.mixer.state(io);
            self.frame_number.state(io);
            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
            self.pcm_frac.state(io);
        });
    }
}

/// Constructs a Konami Aliens (`GX875`) arcade board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AliensDriver::new(rom_set, config)?))
}
