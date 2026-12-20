//! Konami Parodius Da! (`GX955`, 1990) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `053248` (`052001` core) @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` / `051962` 3-layer tilemap + `053244` / `053245`
//!   128-sprite generator + `053251` priority encoder, 2048-entry big-endian
//!   xBGR555 palette RAM with shadows (`288x224` @ `59.1856 Hz`)
//! - Sound: Yamaha YM2151 OPM + Konami `053260` 4-channel stereo PCM/KADPCM
//!   (`3.579545 MHz`, `SH1` driving Z80 NMI)
//!
//! Hardware register maps, memory banking, and tile/sprite callbacks are derived
//! from audited MAME `mame0289` `parodius.cpp` (`BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K053260, YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_konami_snd::K053260;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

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

/// Static driver family identifier for Konami Parodius Da! (`GX955`) boards.
pub const DRIVER_ID: &str = "konami_parodius";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const YM_CLOCK_HZ: f64 = 3_579_545.0;
const K053260_CLOCK_HZ: u32 = 3_579_545;

const MAIN_CYCLES_PER_LINE: f64 = MAIN_CLOCK_HZ / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const SOUND_CYCLES_PER_LINE: f64 =
    SOUND_CLOCK_HZ / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const YM_SAMPLES_PER_LINE: f64 =
    (YM_CLOCK_HZ / 64.0) / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);
const K053260_SAMPLES_PER_LINE: f64 =
    (K053260_CLOCK_HZ as f64 / 128.0) / (K052109_REFRESH_HZ * K052109_TOTAL_LINES as f64);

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

/// Packs `KONAMI8_ALT_B123`: bit0=Start, 1=Up, 2=Down, 3=Left, 4=Right, 5=Btn1, 6=Btn2, 7=Btn3.
#[inline]
const fn pack_konami_alt(pad: ArcadePad) -> u8 {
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
    if pad.has(ArcadePad::BTN3) {
        v &= !0x80;
    }
    v
}

#[inline]
fn decode_parodius_tile(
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
    let color = layer_colorbase[layer.min(2)] + usize::from((attr & 0xE0) >> 5);
    K052109Tile { code, color, flip_x: false, category: 0 }
}

struct ParodiusMain {
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    spr_rom: Vec<u8>,
    work_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k053244: K053244,
    k053251: K053251,
    main_bank: u8,
    video_bank: u8,
    irq_clear: bool,
    layer_colorbase: [usize; 3],
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

struct ParodiusSound {
    audio_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    k053260_rom: Vec<u8>,
    ym2151: Ym2151,
    k053260: K053260,
    irq_pending: bool,
    nmi_next_cycle: u64,
}

struct ParodiusMainBus<'a> {
    main: &'a mut ParodiusMain,
    sound: &'a mut ParodiusSound,
}

impl Hd6309Bus for ParodiusMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => {
                if (self.main.video_bank & 1) != 0 {
                    let pal_base = if (self.main.video_bank & 4) != 0 { 0x800 } else { 0 };
                    self.main.palette.read_u8(pal_base + a)
                } else {
                    self.main.work_ram[a]
                }
            }
            0x0800..=0x1FFF => self.main.work_ram[a],
            0x2000..=0x27FF => {
                if (self.main.video_bank & 2) != 0 {
                    self.main.k053244.ram_r(a - 0x2000)
                } else {
                    let cb = self.main.layer_colorbase;
                    self.main.k052109.read(a - 0x2000, &self.main.tile_rom, |l, b, c, at| {
                        decode_parodius_tile(&cb, l, b, c, at)
                    })
                }
            }
            0x3F8C => self.main.port_p1,
            0x3F8D => self.main.port_p2,
            0x3F8E => self.main.dsw3,
            0x3F8F => self.main.dsw1,
            0x3F90 => self.main.dsw2,
            0x3FA0..=0x3FAF => self.main.k053244.reg_r(a - 0x3FA0, &self.main.spr_rom),
            0x3FC0 => 0xFF, // Watchdog reset
            0x3FCC..=0x3FCD => self.sound.k053260.main_read((a - 0x3FCC) as u8),
            0x2800..=0x5FFF => {
                let cb = self.main.layer_colorbase;
                self.main.k052109.read(a - 0x2000, &self.main.tile_rom, |l, b, c, at| {
                    decode_parodius_tile(&cb, l, b, c, at)
                })
            }
            0x6000..=0x9FFF => {
                let off = usize::from(self.main.main_bank & 0x0F) * 0x4000 + (a - 0x6000);
                self.main.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xA000..=0xFFFF => {
                let off = 0x3A000 + (a - 0xA000);
                self.main.main_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => {
                if (self.main.video_bank & 1) != 0 {
                    let pal_base = if (self.main.video_bank & 4) != 0 { 0x800 } else { 0 };
                    self.main.palette.write_u8(pal_base + a, val);
                } else {
                    self.main.work_ram[a] = val;
                }
            }
            0x0800..=0x1FFF => self.main.work_ram[a] = val,
            0x2000..=0x27FF => {
                if (self.main.video_bank & 2) != 0 {
                    self.main.k053244.ram_w(a - 0x2000, val);
                } else {
                    let (_, _, clr_irq) = self.main.k052109.write(a - 0x2000, val);
                    if clr_irq {
                        self.main.irq_clear = true;
                    }
                }
            }
            0x3FA0..=0x3FAF => self.main.k053244.reg_w(a - 0x3FA0, val),
            0x3FB0..=0x3FBF => self.main.k053251.write(a - 0x3FB0, val),
            0x3FC0 => self.main.k052109.set_rmrd((val & 0x08) != 0),
            0x3FC4 => self.main.video_bank = val & 0x07,
            0x3FC8 => self.sound.irq_pending = true,
            0x3FCC..=0x3FCD => self.sound.k053260.main_write((a - 0x3FCC) as u8, val),
            0x2800..=0x5FFF => {
                let (_, _, clr_irq) = self.main.k052109.write(a - 0x2000, val);
                if clr_irq {
                    self.main.irq_clear = true;
                }
            }
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.main.main_bank = (val & 0x0F) ^ 0x0F;
    }
}

impl Z80Bus for ParodiusSound {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0xEFFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.sound_ram[a - 0xF000],
            0xF800..=0xF801 => self.ym2151.read_port((a - 0xF800) as u8),
            0xFC00..=0xFC2F => {
                self.k053260.read((a - 0xFC00) as u8, Some(self.k053260_rom.as_slice()))
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        let a = usize::from(address);
        match address {
            0xF000..=0xF7FF => self.sound_ram[a - 0xF000] = value,
            0xF800..=0xF801 => self.ym2151.write_port((a - 0xF800) as u8, value),
            0xFA00 => {
                self.nmi_next_cycle = (at.saturating_add(4 + 63)) & !63;
            }
            0xFC00..=0xFC2F => {
                self.k053260.write((a - 0xFC00) as u8, value, Some(self.k053260_rom.as_slice()));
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

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, at: u64) -> bool {
        if at >= self.nmi_next_cycle {
            self.nmi_next_cycle = u64::MAX;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, _at: u64) -> u64 {
        self.nmi_next_cycle
    }
}

/// Konami Parodius Da! (`GX955`) arcade board driver.
pub struct ParodiusDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: ParodiusMain,
    sound: ParodiusSound,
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

impl ParodiusDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x40000 {
            main_rom.resize(0x40000, 0xFF);
        }
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();

        let tile_rom = rom_set.require_region("k052109")?.to_vec();
        let tile_gfx = GfxBank::decode_k052109(&tile_rom);

        let spr_rom = rom_set.require_region("k053245")?.to_vec();
        let spr_gfx = GfxBank::decode_k051960_or_244(&spr_rom, true);

        let k053260_rom = rom_set.require_region("k053260")?.to_vec();

        let main = ParodiusMain {
            main_rom,
            tile_rom,
            spr_rom,
            work_ram: vec![0; 0x2000],
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k053244: K053244::new(0, 0),
            k053251: K053251::new(),
            main_bank: 0,
            video_bank: 0,
            irq_clear: false,
            layer_colorbase: [0; 3],
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x52,
            dsw3: 0xFF,
        };

        let sound = ParodiusSound {
            audio_rom,
            sound_ram: [0; 0x800],
            k053260_rom,
            ym2151: Ym2151::new(),
            k053260: K053260::with_clock(K053260_CLOCK_HZ),
            irq_pending: false,
            nmi_next_cycle: u64::MAX,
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
        // Lives = 3 (0x02), Upright (0x00), Bonus 30k/100k (0x10), Demo Sounds = On (0x00).
        let dsw2 = 0x02 | 0x10 | diff_bits;
        self.main.dsw1 = dsw1;
        self.main.dsw2 = dsw2;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        self.main.port_p1 = pack_konami_alt(p1);
        self.main.port_p2 = pack_konami_alt(p2);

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
            let (l, r) = self.sound.ym2151.step_sample();
            if render_audio {
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        }

        self.pcm_frac += K053260_SAMPLES_PER_LINE;
        let pcm_n = self.pcm_frac as u32;
        self.pcm_frac -= f64::from(pcm_n);
        for _ in 0..pcm_n {
            let (l, r) = self.sound.k053260.step_sample_stereo(self.sound.k053260_rom.as_slice());
            if render_audio {
                self.pcm_buf.push(l);
                self.pcm_buf.push(r);
            }
        }
    }

    fn render_frame(&mut self) {
        // Parodius wires K052109 [FIX, A, B] to K053251 [CI2, CI4, CI3].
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
                |l, b, c, at| decode_parodius_tile(&layer_cb, l, b, c, at),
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

impl ArcadeDriver for ParodiusDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Konami GX955 ({}): 053248 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109 + K053244 + K053251, YM2151 + K053260",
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
            if line == K052109_VBLANK_LINE && self.main.k052109.irq_enabled() {
                self.main_cpu.set_irq(true);
            }

            self.main_frac += main_per_line;
            let mut main_budget = self.main_frac as i64;
            self.main_frac -= main_budget as f64;
            while main_budget > 0 {
                let mut bus = ParodiusMainBus { main: &mut self.main, sound: &mut self.sound };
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
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(1.0, YM2151));
            self.mixer.mix_resampled_stereo(&self.pcm_buf, route(0.70, K053260));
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
        self.main.main_bank = 0;
        self.main.video_bank = 0;
        self.main.irq_clear = false;
        self.main.layer_colorbase = [0; 3];

        self.sound.sound_ram = [0; 0x800];
        self.sound.ym2151.reset();
        self.sound.k053260.reset();
        self.sound.irq_pending = false;
        self.sound.nmi_next_cycle = u64::MAX;

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        let mut bus = ParodiusMainBus { main: &mut self.main, sound: &mut self.sound };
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
        io.section(*b"PARO", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k053244.state(io);
            self.main.k053251.state(io);
            self.main.main_bank.state(io);
            self.main.video_bank.state(io);
            self.main.irq_clear.state(io);
            for cb in &mut self.main.layer_colorbase {
                let mut v = *cb as u32;
                v.state(io);
                *cb = v as usize;
            }
            self.main.dsw1.state(io);
            self.main.dsw2.state(io);
            self.main.dsw3.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.ym2151.state(io);
            self.sound.k053260.state(io);
            self.sound.irq_pending.state(io);
            self.sound.nmi_next_cycle.state(io);

            self.mixer.state(io);
            self.frame_number.state(io);
            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
            self.pcm_frac.state(io);
        });
    }
}

/// Constructs a Konami Parodius Da! (`GX955`) arcade board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ParodiusDriver::new(rom_set, config)?))
}
