//! Konami Surprise Attack (`GX911`, 1990) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `053248` (`052001` core) @ 3.000 MHz (`24 MHz / 8`),
//!   single-CPU board directly driving YM2151 with YM2151 IRQ wired to FIRQ
//! - Video: Konami `052109` / `051962` 3-layer tilemap + `053244` / `053245`
//!   128-sprite generator + `053251` priority encoder, 2048-entry big-endian
//!   xBGR555 palette RAM with cyan shadows (`320x224` @ `59.1856 Hz`)
//! - Sound: Yamaha YM2151 OPM @ 3.579545 MHz (stereo)
//!
//! Hardware register maps, memory banking, cyan shadow behavior, and tile/sprite
//! callbacks are derived from audited MAME `mame0289` `surpratk.cpp` (`BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use crate::konami::chips::k052109::K052109Tile;
use crate::konami::chips::k053244::K053244Sprite;
use crate::konami::chips::{
    GfxBank, K052109, K053244, K053251, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE,
    k053251_sort_3, k053251_sprite_mask, new_k052109, new_mixer,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Surprise Attack (`GX911`) boards.
pub const DRIVER_ID: &str = "konami_surpratk";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const YM_CLOCK_HZ: f64 = 3_579_545.0;

const MAIN_CYCLES_PER_LINE: f64 = MAIN_CLOCK_HZ / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const YM_SAMPLES_PER_LINE: f64 =
    (YM_CLOCK_HZ / 64.0) / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);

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

/// Packs `KONAMI8_ALT_B12`: bit0=Start, 1=Up, 2=Down, 3=Left, 4=Right, 5=Btn1, 6=Btn2, 7=1.
#[inline]
const fn pack_konami_alt_b12(pad: ArcadePad) -> u8 {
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
    v
}

#[inline]
fn decode_surpratk_tile(
    layer_colorbase: &[usize; 3],
    layer: usize,
    bank: u8,
    raw_code: usize,
    attr: u8,
) -> K052109Tile {
    let code = (raw_code & 0xFF)
        | (usize::from(attr & 0x03) << 8)
        | (usize::from(attr & 0x10) << 6)
        | (usize::from(attr & 0x0C) << 9)
        | (usize::from(bank) << 13);
    let color = layer_colorbase[layer.min(2)] + usize::from((attr & 0x60) >> 5);
    let flip_x = (attr & 0x80) != 0;
    K052109Tile { code, color, flip_x, category: 0 }
}

struct SurpratkMain {
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    spr_rom: Vec<u8>,
    work_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k053244: K053244,
    k053251: K053251,
    ym2151: Ym2151,
    main_bank: u8,
    video_bank: u8,
    irq_clear: bool,
    ym_written: bool,
    layer_colorbase: [usize; 3],
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl Hd6309Bus for SurpratkMain {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => {
                if (self.video_bank & 2) != 0 {
                    let pal_base = if (self.video_bank & 4) != 0 { 0x800 } else { 0 };
                    self.palette.read_u8(pal_base + a)
                } else if (self.video_bank & 1) != 0 {
                    self.k053244.ram_r(a)
                } else {
                    self.work_ram[a]
                }
            }
            0x0800..=0x1FFF => self.work_ram[a],
            0x2000..=0x3FFF => {
                let off = usize::from(self.main_bank & 0x1F) * 0x2000 + (a - 0x2000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x5F8C => self.port_p1,
            0x5F8D => self.port_p2,
            0x5F8E => self.dsw3,
            0x5F8F => self.dsw1,
            0x5F90 => self.dsw2,
            0x5FA0..=0x5FAF => self.k053244.reg_r(a - 0x5FA0, &self.spr_rom),
            0x5FC0 => 0xFF, // Watchdog reset
            0x4000..=0x7FFF => {
                let cb = self.layer_colorbase;
                self.k052109.read(a - 0x4000, &self.tile_rom, |l, b, c, at| {
                    decode_surpratk_tile(&cb, l, b, c, at)
                })
            }
            0x8000..=0xFFFF => {
                let off = 0x38000 + (a - 0x8000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => {
                if (self.video_bank & 2) != 0 {
                    let pal_base = if (self.video_bank & 4) != 0 { 0x800 } else { 0 };
                    self.palette.write_u8(pal_base + a, val);
                } else if (self.video_bank & 1) != 0 {
                    self.k053244.ram_w(a, val);
                } else {
                    self.work_ram[a] = val;
                }
            }
            0x0800..=0x1FFF => self.work_ram[a] = val,
            0x5FA0..=0x5FAF => self.k053244.reg_w(a - 0x5FA0, val),
            0x5FB0..=0x5FBF => self.k053251.write(a - 0x5FB0, val),
            0x5FC0 => self.k052109.set_rmrd((val & 0x08) != 0),
            0x5FC4 => self.video_bank = val & 0x07,
            0x5FD0..=0x5FD1 => {
                self.ym2151.write_port((a - 0x5FD0) as u8, val);
                self.ym_written = true;
            }
            0x4000..=0x7FFF => {
                let (_, _, clr_irq) = self.k052109.write(a - 0x4000, val);
                if clr_irq {
                    self.irq_clear = true;
                }
            }
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.main_bank = val & 0x1F;
    }
}

/// Konami Surprise Attack (`GX911`) arcade board driver.
pub struct SurpratkDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    main: SurpratkMain,
    tile_gfx: GfxBank,
    spr_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    frame_number: u64,
    main_frac: f64,
    ym_frac: f64,
    ym_buf: Vec<i16>,
    audio_out: Vec<i16>,
}

impl SurpratkDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x40000 {
            main_rom.resize(0x40000, 0xFF);
        }

        let tile_rom = rom_set.require_region("k052109")?.to_vec();
        let tile_gfx = GfxBank::decode_k052109(&tile_rom);

        let spr_rom = rom_set.require_region("k053244")?.to_vec();
        let spr_gfx = GfxBank::decode_k051960_or_244(&spr_rom, true);

        let mut palette = KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be);
        // Surprise Attack hardware applies cyan shadows (attenuates red channel only).
        palette.multiplicative_shadow = false;
        palette.shadow_rgb[0] = [-96, 0, 0];

        let main = SurpratkMain {
            main_rom,
            tile_rom,
            spr_rom,
            work_ram: vec![0; 0x2000],
            palette,
            k052109: new_k052109(),
            k053244: K053244::new(0, 0),
            k053251: K053251::new(),
            ym2151: Ym2151::new(),
            main_bank: 0,
            video_bank: 0,
            irq_clear: false,
            ym_written: false,
            layer_colorbase: [0; 3],
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5A,
            dsw3: 0xFF,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            main,
            tile_gfx,
            spr_gfx,
            surface: KonamiSurface::new(320, 224, 0, 16),
            mixer: new_mixer(),
            config: *config,
            frame_number: 0,
            main_frac: 0.0,
            ym_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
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
        // Lives = 3 (0x02), Upright (0x00), unused bits 3..4 = 1 (0x18), Demo Sounds = On (0x00).
        let dsw2 = 0x02 | 0x18 | diff_bits;
        self.main.dsw1 = dsw1;
        self.main.dsw2 = dsw2;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        self.main.port_p1 = pack_konami_alt_b12(p1);
        self.main.port_p2 = pack_konami_alt_b12(p2);

        let mut dsw3 = 0xFFu8;
        if p1.has(ArcadePad::SERVICE) {
            dsw3 &= !0x01;
        }
        if p1.has(ArcadePad::COIN) {
            dsw3 &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            dsw3 &= !0x08;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw3 &= !0x40;
        }
        self.main.dsw3 = dsw3;
    }

    fn step_audio_scanline(&mut self, render_audio: bool) {
        self.ym_frac += YM_SAMPLES_PER_LINE;
        let ym_n = self.ym_frac as u32;
        self.ym_frac -= f64::from(ym_n);
        for _ in 0..ym_n {
            let (l, r) = self.main.ym2151.step_sample();
            if render_audio {
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        }
        self.main_cpu.set_firq(self.main.ym2151.irq());
    }

    fn render_frame(&mut self) {
        // Surprise Attack wires K052109 [FIX, A, B] to K053251 [CI2, CI4, CI3].
        const CI: [usize; 3] = [K053251::CI2, K053251::CI4, K053251::CI3];
        let bg_colorbase = self.main.k053251.get_palette_index(K053251::CI0);
        let sprite_colorbase = self.main.k053251.get_palette_index(K053251::CI1);
        let mut layer_cb = [0usize; 3];
        let mut raw_pri = [0u8; 3];
        for i in 0..3 {
            layer_cb[i] = self.main.k053251.get_palette_index(CI[i]);
            raw_pri[i] = self.main.k053251.get_priority(CI[i]);
        }
        self.main.layer_colorbase = layer_cb;

        let (order, sorted_pri) = k053251_sort_3(raw_pri);
        let bg_rgba = self.main.palette.get(bg_colorbase * 16);
        self.surface.clear(bg_rgba);

        for (slot, &layer) in order.iter().enumerate() {
            let prio_bit = 1u8 << slot;
            self.main.k052109.draw_layer(
                &mut self.surface,
                layer,
                &self.tile_gfx,
                &self.main.palette,
                false,
                None,
                prio_bit,
                0xFF,
                |l, b, c, at| decode_surpratk_tile(&layer_cb, l, b, c, at),
            );
        }

        self.main.k053244.draw_sprites(
            &mut self.surface,
            &self.spr_gfx,
            &self.main.palette,
            |code, raw_color| {
                let pri = 0x20 | ((raw_color & 0x60) >> 2);
                let prio_mask = k053251_sprite_mask(pri, sorted_pri, true);
                let color = sprite_colorbase + usize::from(raw_color & 0x1F);
                K053244Sprite { code, color, prio_mask }
            },
        );
    }
}

impl ArcadeDriver for SurpratkDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Konami GX911 ({}): 053248 @ 3.00 MHz, K052109 + K053244 + K053251, direct YM2151",
            self.desc.shortname
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_per_line = MAIN_CYCLES_PER_LINE * speed_scale;

        for line in 0..K052109_TOTAL_LINES {
            if line == K052109_VBLANK_LINE && self.main.k052109.irq_enabled() {
                self.main_cpu.set_irq(true);
            }

            self.main_frac += main_per_line;
            let mut main_budget = self.main_frac as i64;
            self.main_frac -= main_budget as f64;
            while main_budget > 0 {
                let c = self.main_cpu.step(&mut self.main);
                if self.main.irq_clear {
                    self.main.irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                if self.main.ym_written {
                    self.main.ym_written = false;
                    self.main_cpu.set_firq(self.main.ym2151.irq());
                }
                main_budget -= i64::from(c);
            }
            self.main_frac += main_budget as f64;

            self.step_audio_scanline(render_audio);
        }

        if render_video {
            self.render_frame();
        }

        self.audio_out.clear();
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(1.0, YM2151));
            let mixed = self.mixer.finish_frame(false);
            self.audio_out.extend_from_slice(mixed);
        }

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k053244.reset();
        self.main.k053251.reset();
        self.main.ym2151.reset();
        self.main.main_bank = 0;
        self.main.video_bank = 0;
        self.main.irq_clear = false;
        self.main.ym_written = false;
        self.main.layer_colorbase = [0; 3];

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        self.main_cpu.reset(&mut self.main);

        self.mixer.reset();
        self.surface.clear([0, 0, 0, 0xFF]);
        self.main_frac = 0.0;
        self.ym_frac = 0.0;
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
        io.section(*b"SURP", 1, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k053244.state(io);
            self.main.k053251.state(io);
            self.main.ym2151.state(io);
            self.main.main_bank.state(io);
            self.main.video_bank.state(io);
            self.main.irq_clear.state(io);
            self.main.ym_written.state(io);
            for cb in &mut self.main.layer_colorbase {
                let mut v = *cb as u32;
                v.state(io);
                *cb = v as usize;
            }
            self.main.dsw1.state(io);
            self.main.dsw2.state(io);
            self.main.dsw3.state(io);

            self.mixer.state(io);
            self.frame_number.state(io);
            self.main_frac.state(io);
            self.ym_frac.state(io);
        });
    }
}

/// Constructs a Konami Surprise Attack (`GX911`) arcade board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SurpratkDriver::new(rom_set, config)?))
}
