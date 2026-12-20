//! Konami The Simpsons (`GX072`, 1991) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `053248` (`052001` core) @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` / `051962` 3-layer tilemap + `053246` / `053247`
//!   256-sprite generator + `053251` priority encoder, 2048-entry big-endian
//!   xBGR555 palette RAM with shadows (`320x224` @ `59.1856 Hz`)
//! - Sound: Yamaha YM2151 OPM (left channel wired mono) + Konami `053260`
//!   4-channel stereo PCM/KADPCM (`3.579545 MHz`, `SH1` driving Z80 NMI)
//! - Storage: `ER5911` 128x8-bit Microwire serial EEPROM
//!
//! Hardware register maps, memory banking, object DMA, and tile/sprite callbacks
//! are derived from audited MAME `mame0289` `simpsons.cpp` (`BSD-3-Clause`).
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
use crate::konami::chips::k053246::K053247Sprite;
use crate::konami::chips::{
    GfxBank, K052109, K053247, K053251, K055673Layout, KonamiPalFormat, KonamiPalette,
    KonamiSurface, state_u16_slice,
};
use crate::konami::k052109::common::{
    Er5911, K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE,
    interleave_load64_word, k053251_sort_3, k053251_sprite_mask, new_k052109, new_mixer,
    pack_konami_player,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami The Simpsons (`GX072`) boards.
pub const DRIVER_ID: &str = "konami_simpsons";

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

#[inline]
fn decode_simpsons_tile(
    layer_colorbase: &[usize; 3],
    layer: usize,
    bank: u8,
    raw_code: usize,
    attr: u8,
) -> K052109Tile {
    let code = (raw_code & 0xFF) | (usize::from(attr & 0x3F) << 8) | (usize::from(bank) << 14);
    let color = layer_colorbase[layer.min(2)] + usize::from((attr & 0xC0) >> 6);
    K052109Tile { code, color, flip_x: false, category: 0 }
}

struct SimpsonsMain {
    main_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    spr_rom: Vec<u8>,
    work_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    spriteram: Vec<u16>,
    palette: KonamiPalette,
    k052109: K052109,
    k053247: K053247,
    k053251: K053251,
    eeprom: Er5911,
    main_bank: u8,
    video_bank: u8,
    firq_enabled: bool,
    dma_firq_active: bool,
    irq_clear: bool,
    firq_clear: bool,
    layer_colorbase: [usize; 3],
    port_p: [u8; 4],
    port_coin: u8,
    test_pressed: bool,
}

struct SimpsonsSound {
    audio_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    k053260_rom: Vec<u8>,
    ym2151: Ym2151,
    k053260: K053260,
    audio_bank: u8,
    irq_pending: bool,
    nmi_next_cycle: u64,
}

struct SimpsonsMainBus<'a> {
    main: &'a mut SimpsonsMain,
    sound: &'a mut SimpsonsSound,
}

impl Hd6309Bus for SimpsonsMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => {
                if (self.main.video_bank & 1) != 0 {
                    self.main.palette.read_u8(a)
                } else {
                    let cb = self.main.layer_colorbase;
                    self.main.k052109.read(a, &self.main.tile_rom, |l, b, c, at| {
                        decode_simpsons_tile(&cb, l, b, c, at)
                    })
                }
            }
            0x1F80 => self.main.port_coin,
            0x1F81 => {
                let mut v = 0xCFu8;
                if self.main.test_pressed {
                    v &= !0x01;
                }
                if self.main.eeprom.do_read() {
                    v |= 0x10;
                }
                if self.main.eeprom.ready_read() {
                    v |= 0x20;
                }
                v
            }
            0x1F90..=0x1F93 => self.main.port_p[a - 0x1F90],
            0x1FC4 => {
                self.sound.irq_pending = true;
                0x00
            }
            0x1FC6..=0x1FC7 => self.sound.k053260.main_read((a - 0x1FC6) as u8),
            0x1FC8..=0x1FC9 => self.main.k053247.k053246_r(a - 0x1FC8, &self.main.spr_rom),
            0x1FCA => 0xFF, // Watchdog reset
            0x1000..=0x1FFF => {
                let cb = self.main.layer_colorbase;
                self.main.k052109.read(a, &self.main.tile_rom, |l, b, c, at| {
                    decode_simpsons_tile(&cb, l, b, c, at)
                })
            }
            0x2000..=0x2FFF => {
                if (self.main.video_bank & 2) != 0 {
                    let off = a - 0x2000;
                    let w = self.main.spriteram[off >> 1];
                    if (off & 1) != 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
                } else {
                    let cb = self.main.layer_colorbase;
                    self.main.k052109.read(a, &self.main.tile_rom, |l, b, c, at| {
                        decode_simpsons_tile(&cb, l, b, c, at)
                    })
                }
            }
            0x3000..=0x3FFF => {
                if (self.main.video_bank & 2) != 0 {
                    self.main.extra_ram[a - 0x3000]
                } else {
                    let cb = self.main.layer_colorbase;
                    self.main.k052109.read(a, &self.main.tile_rom, |l, b, c, at| {
                        decode_simpsons_tile(&cb, l, b, c, at)
                    })
                }
            }
            0x4000..=0x5FFF => self.main.work_ram[a - 0x4000],
            0x6000..=0x7FFF => {
                let off = usize::from(self.main.main_bank & 0x3F) * 0x2000 + (a - 0x6000);
                self.main.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => {
                let off = 0x78000 + (a - 0x8000);
                self.main.main_rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => {
                if (self.main.video_bank & 1) != 0 {
                    self.main.palette.write_u8(a, val);
                } else {
                    let (_, _, clr_irq) = self.main.k052109.write(a, val);
                    if clr_irq {
                        self.main.irq_clear = true;
                    }
                }
            }
            0x1FA0..=0x1FA7 => self.main.k053247.k053246_w(a - 0x1FA0, val),
            0x1FB0..=0x1FBF => self.main.k053251.write(a - 0x1FB0, val),
            0x1FC0 => {
                self.main.k052109.set_rmrd((val & 0x08) != 0);
                self.main.k053247.set_objcha((val & 0x20) == 0);
            }
            0x1FC2 => {
                if val == 0xFF {
                    return;
                }
                self.main.eeprom.write_lines(
                    (val & 0x08) != 0,
                    (val & 0x10) != 0,
                    (val & 0x80) != 0,
                );
                self.main.video_bank = val & 0x03;
                self.main.firq_enabled = (val & 0x04) != 0;
                if !self.main.firq_enabled {
                    self.main.firq_clear = true;
                }
            }
            0x1FC6..=0x1FC7 => self.sound.k053260.main_write((a - 0x1FC6) as u8, val),
            0x1000..=0x1FFF => {
                let (_, _, clr_irq) = self.main.k052109.write(a, val);
                if clr_irq {
                    self.main.irq_clear = true;
                }
            }
            0x2000..=0x2FFF => {
                if (self.main.video_bank & 2) != 0 {
                    let off = a - 0x2000;
                    let slot = &mut self.main.spriteram[off >> 1];
                    if (off & 1) != 0 {
                        *slot = (*slot & 0xFF00) | u16::from(val);
                    } else {
                        *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
                    }
                } else {
                    let (_, _, clr_irq) = self.main.k052109.write(a, val);
                    if clr_irq {
                        self.main.irq_clear = true;
                    }
                }
            }
            0x3000..=0x3FFF => {
                if (self.main.video_bank & 2) != 0 {
                    self.main.extra_ram[a - 0x3000] = val;
                } else {
                    let (_, _, clr_irq) = self.main.k052109.write(a, val);
                    if clr_irq {
                        self.main.irq_clear = true;
                    }
                }
            }
            0x4000..=0x5FFF => self.main.work_ram[a - 0x4000] = val,
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.main.main_bank = val & 0x3F;
    }
}

impl Z80Bus for SimpsonsSound {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        match address {
            0x0000..=0x7FFF => self.audio_rom.get(a).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.audio_bank & 7);
                let base = if bank < 2 { 0x10000 } else { 0x10000 + (bank - 2) * 0x4000 };
                self.audio_rom.get(base + (a - 0x8000)).copied().unwrap_or(0xFF)
            }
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
                // Arm NMI flip-flop on next K053260 SH1 rising edge (64 T-state period),
                // delayed at least 4 T-states so the following HALT starts first.
                self.nmi_next_cycle = (at.saturating_add(4 + 63)) & !63;
            }
            0xFC00..=0xFC2F => {
                self.k053260.write((a - 0xFC00) as u8, value, Some(self.k053260_rom.as_slice()));
            }
            0xFE00 => {
                self.audio_bank = value & 7;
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

/// Konami The Simpsons (`GX072`) arcade board driver.
pub struct SimpsonsDriver {
    desc: &'static RomSetDesc,
    is_2p_ports: bool,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: SimpsonsMain,
    sound: SimpsonsSound,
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

impl SimpsonsDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x80000 {
            main_rom.resize(0x80000, 0xFF);
        }

        // Expand contiguous 0x20000 audio ROM into MAME's 0x28000 layout:
        // [0x00000..0x08000] = raw[0x00000..0x08000]
        // [0x10000..0x28000] = raw[0x08000..0x20000]
        let audio_raw = rom_set.require_region("audiocpu")?;
        let mut audio_rom = vec![0xFFu8; 0x28000];
        let fixed_len = audio_raw.len().min(0x8000);
        audio_rom[..fixed_len].copy_from_slice(&audio_raw[..fixed_len]);
        if audio_raw.len() > 0x8000 {
            let bank_len = (audio_raw.len() - 0x8000).min(0x18000);
            audio_rom[0x10000..0x10000 + bank_len]
                .copy_from_slice(&audio_raw[0x8000..0x8000 + bank_len]);
        }

        let tile_rom = rom_set.require_region("k052109")?.to_vec();
        let tile_gfx = GfxBank::decode_k052109(&tile_rom);

        let spr_raw = rom_set.require_region("k053246")?;
        let spr_rom = interleave_load64_word(spr_raw);
        let spr_gfx = GfxBank::decode_k055673(&spr_rom, K055673Layout::Normal4Bpp);

        let k053260_rom = rom_set.require_region("k053260")?.to_vec();

        let mut eeprom = Er5911::new();
        if let Some(ee_raw) = rom_set.region("eeprom") {
            let all_zero = ee_raw.iter().all(|&b| b == 0x00);
            let all_ff = ee_raw.iter().all(|&b| b == 0xFF);
            if !all_zero && !all_ff {
                eeprom.load(ee_raw);
            } else {
                // Non-flipped clean baseline when optional .nv file is absent.
                eeprom.data.fill(0x00);
            }
        } else {
            eeprom.data.fill(0x00);
        }

        let is_2p_ports = matches!(
            rom_set.desc.shortname,
            "simpsons2p" | "simpsons2p3" | "simpsons2pa" | "simpsons2pj"
        );

        let main = SimpsonsMain {
            main_rom,
            tile_rom,
            spr_rom,
            work_ram: vec![0; 0x2000],
            extra_ram: vec![0; 0x1000],
            spriteram: vec![0; 0x800],
            palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k053247: K053247::new(4, -43, 23),
            k053251: K053251::new(),
            eeprom,
            main_bank: 0,
            video_bank: 0,
            firq_enabled: false,
            dma_firq_active: false,
            irq_clear: false,
            firq_clear: false,
            layer_colorbase: [0; 3],
            port_p: [0xFF; 4],
            port_coin: 0xFF,
            test_pressed: false,
        };

        let sound = SimpsonsSound {
            audio_rom,
            sound_ram: [0; 0x800],
            k053260_rom,
            ym2151: Ym2151::new(),
            k053260: K053260::with_clock(K053260_CLOCK_HZ),
            audio_bank: 0,
            irq_pending: false,
            nmi_next_cycle: u64::MAX,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            is_2p_ports,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            spr_gfx,
            surface: KonamiSurface::new(320, 224, 0, 16),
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
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);
        let p3 = read_pad_with_stick(input, 2);
        let p4 = read_pad_with_stick(input, 3);

        self.main.port_p[0] = pack_konami_player(p1, false, true);
        self.main.port_p[1] = pack_konami_player(p2, false, true);
        if self.is_2p_ports {
            self.main.port_p[2] = 0xFF;
            self.main.port_p[3] = 0xFF;
        } else {
            self.main.port_p[2] = pack_konami_player(p3, false, true);
            self.main.port_p[3] = pack_konami_player(p4, false, true);
        }

        let mut coin = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            coin &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            coin &= !0x02;
        }
        if !self.is_2p_ports {
            if p3.has(ArcadePad::COIN) {
                coin &= !0x04;
            }
            if p4.has(ArcadePad::COIN) {
                coin &= !0x08;
            }
        } else if p1.has(ArcadePad::SERVICE) {
            coin &= !0x10;
        }
        self.main.port_coin = coin;
        self.main.test_pressed = input.service_active || p1.has(ArcadePad::TEST);
    }

    fn object_dma(&mut self) {
        let mut dst = 0usize;
        let mut remaining = 256usize;
        for src in (0..0x800).step_by(8) {
            let w0 = self.main.spriteram[src];
            if (w0 & 0x8000) != 0 && (w0 & 0x00FF) != 0 {
                self.main.k053247.ram[dst..dst + 8]
                    .copy_from_slice(&self.main.spriteram[src..src + 8]);
                dst += 8;
                remaining -= 1;
            }
        }
        for _ in 0..remaining {
            self.main.k053247.ram[dst] = 0;
            dst += 8;
        }
    }

    fn step_audio_scanline(&mut self, render_audio: bool) {
        self.ym_frac += YM_SAMPLES_PER_LINE;
        let ym_n = self.ym_frac as u32;
        self.ym_frac -= f64::from(ym_n);
        for _ in 0..ym_n {
            let (l, _r) = self.sound.ym2151.step_sample();
            if render_audio {
                // Only left YM2151 channel is wired on GX072 PCB, routed to both speakers.
                self.ym_buf.push(l);
                self.ym_buf.push(l);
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
        const CI: [usize; 3] = [K053251::CI2, K053251::CI3, K053251::CI4];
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
                |l, b, c, at| decode_simpsons_tile(&layer_cb, l, b, c, at),
            );
        }

        self.main.k053247.draw_sprites(
            &mut self.surface,
            &self.spr_gfx,
            &self.main.palette,
            |raw_code, w6, _w7| {
                let pri = ((w6 & 0x0F80) >> 6) as u8;
                let prio_mask = k053251_sprite_mask(pri, sorted_pri, true);
                let color = sprite_colorbase + usize::from(w6 & 0x001F);
                let shadow_preset = ((w6 >> 10) & 3) as u8;
                K053247Sprite::normal(raw_code, color, prio_mask, shadow_preset)
            },
        );
    }
}

impl ArcadeDriver for SimpsonsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Konami GX072 ({}): 053248 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109 + K053247 + K053251, YM2151 + K053260",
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
                if self.main.k052109.irq_enabled() {
                    self.main_cpu.set_irq(true);
                }
                if self.main.k053247.is_irq_enabled() {
                    self.object_dma();
                    self.main.dma_firq_active = true;
                }
            } else if line == K052109_VBLANK_LINE + 1
                && self.main.dma_firq_active
                && self.main.firq_enabled
            {
                self.main_cpu.set_firq(true);
            } else if line == K052109_VBLANK_LINE + 7 && self.main.dma_firq_active {
                self.main.dma_firq_active = false;
                self.main_cpu.set_firq(false);
            }

            self.main_frac += main_per_line;
            let mut main_budget = self.main_frac as i64;
            self.main_frac -= main_budget as f64;
            while main_budget > 0 {
                let mut bus = SimpsonsMainBus { main: &mut self.main, sound: &mut self.sound };
                let c = self.main_cpu.step(&mut bus);
                if self.main.irq_clear {
                    self.main.irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                if self.main.firq_clear {
                    self.main.firq_clear = false;
                    self.main_cpu.set_firq(false);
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
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(0.50, YM2151));
            self.mixer.mix_resampled_stereo(&self.pcm_buf, route(0.50, K053260));
            let mixed = self.mixer.finish_frame(false);
            self.audio_out.extend_from_slice(mixed);
        }

        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.extra_ram.fill(0);
        self.main.spriteram.fill(0);
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k053247.reset();
        self.main.k053251.reset();
        self.main.eeprom.reset_bus();
        self.main.main_bank = 0;
        self.main.video_bank = 0;
        self.main.firq_enabled = false;
        self.main.dma_firq_active = false;
        self.main.irq_clear = false;
        self.main.firq_clear = false;
        self.main.layer_colorbase = [0; 3];

        self.sound.sound_ram = [0; 0x800];
        self.sound.ym2151.reset();
        self.sound.k053260.reset();
        self.sound.audio_bank = 0;
        self.sound.irq_pending = false;
        self.sound.nmi_next_cycle = u64::MAX;

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        let mut bus = SimpsonsMainBus { main: &mut self.main, sound: &mut self.sound };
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
    }

    fn fast_boot_frames(&self) -> usize {
        240
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.main.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.main.eeprom.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SIMP", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.extra_ram);
            state_u16_slice(io, &mut self.main.spriteram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k053247.state(io);
            self.main.k053251.state(io);
            self.main.eeprom.state(io);
            self.main.main_bank.state(io);
            self.main.video_bank.state(io);
            self.main.firq_enabled.state(io);
            self.main.dma_firq_active.state(io);
            self.main.irq_clear.state(io);
            self.main.firq_clear.state(io);
            for cb in &mut self.main.layer_colorbase {
                let mut v = *cb as u32;
                v.state(io);
                *cb = v as usize;
            }

            io.bytes(&mut self.sound.sound_ram);
            self.sound.ym2151.state(io);
            self.sound.k053260.state(io);
            self.sound.audio_bank.state(io);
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

/// Constructs a Konami The Simpsons (`GX072`) arcade board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SimpsonsDriver::new(rom_set, config)?))
}
