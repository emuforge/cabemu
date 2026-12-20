//! Tecmo 16-bit hardware driver (`tecmo16.cpp`):
//! *Final Star Force* (`fstarfrc` + 3 clones), *Riot* (`riot`, `riotw`), and
//! *Ganbare Ginkun* (`ginkun`).
//!
//! Hardware: M68000 (12 MHz) + Z80 (4 MHz) + YM2151 (4 MHz, stereo) +
//! OKIM6295 (1 MHz, pin 7 high) + Tecmo chained sprites + Tecmo 16-bit mixer.
//!
//! Derived from audited MAME `mame0289` (`src/mame/tecmo/tecmo16.cpp`,
//! `src/mame/tecmo/tecmo_mix.cpp`, `src/mame/shared/tecmo_spr.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::video::{
    DecodedTiles, TecmoMixerConfig, decode_8x8_packed_msb, decode_16x16_row_2x2_packed_msb,
    draw_gaiden_sprites, xbgr444_to_rgba,
};

/// Registered driver ID for the `tecmo16` board family.
pub const DRIVER_ID: &str = "tecmo16";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y_MIN: i32 = 16;
const M68K_CLOCK_HZ: u64 = 12_000_000;
const Z80_CLOCK_HZ: u64 = 4_000_000;
const YM_CLOCK_HZ: u64 = 4_000_000;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const SCANLINES_PER_FRAME: u32 = 264;
const VBLANK_START_LINE: u32 = 240;
const VBLANK_END_LINE: u32 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tecmo16Variant {
    Fstarfrc,
    Ginkun,
    Riot,
}

impl Tecmo16Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "ginkun" => Self::Ginkun,
            "riot" | "riotw" => Self::Riot,
            _ => Self::Fstarfrc,
        }
    }

    const fn is_wide_tilemap(self) -> bool {
        !matches!(self, Self::Fstarfrc)
    }

    const fn sprite_sizey_shift(self) -> u32 {
        if matches!(self, Self::Riot) { 0 } else { 2 }
    }
}

struct Tecmo16Audio {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    oki_rom: Vec<u8>,
    ram: [u8; 0x0C00],
    high_ram: [u8; 2],
    latch: u8,
    ym: Ym2151,
    oki: Oki6295,
    last_sync_cycle: u64,
    ym_accum: u64,
    oki_accum: u64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    render_audio: bool,
    mixer: AudioMixer,
    samples_per_frame_q16: u64,
    sample_frac_q16: u64,
}

impl Tecmo16Audio {
    fn new(rom: Vec<u8>, oki_rom: Vec<u8>, refresh_hz: f64) -> Self {
        let samples_per_frame_q16 =
            ((f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz) * 65536.0).round() as u64;
        Self {
            cpu: crate::z80::power_on(),
            rom,
            oki_rom,
            ram: [0; 0x0C00],
            high_ram: [0; 2],
            latch: 0,
            ym: Ym2151::new(),
            oki: Oki6295::new(true),
            last_sync_cycle: 0,
            ym_accum: 0,
            oki_accum: 0,
            ym_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(256),
            render_audio: true,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            samples_per_frame_q16,
            sample_frac_q16: 0,
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.high_ram.fill(0);
        self.latch = 0;
        self.ym.reset();
        self.oki.reset();
        self.last_sync_cycle = self.cpu.cycles();
        self.ym_accum = 0;
        self.oki_accum = 0;
        self.mixer.reset();
        self.sample_frac_q16 = 0;
    }

    fn write_latch(&mut self, val: u8) {
        self.latch = val;
        self.cpu.nmi();
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.ym_buf.clear();
        self.oki_buf.clear();
    }

    fn run_until(&mut self, target: u64) {
        let mut cpu = std::mem::replace(&mut self.cpu, crate::z80::power_on());
        {
            let mut bus = Tecmo16Z80Bus { audio: self };
            cpu.run(&mut bus, target);
            bus.sync_to(cpu.cycles());
        }
        self.cpu = cpu;
    }

    fn finish_frame(&mut self) {
        self.sample_frac_q16 += self.samples_per_frame_q16;
        let frames = (self.sample_frac_q16 >> 16) as usize;
        self.sample_frac_q16 &= 0xFFFF;
        self.mixer.begin_frame(frames);
        if self.render_audio {
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(0.60, YM2151));
            self.mixer.mix_resampled_mono(&self.oki_buf, route(0.40, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for Tecmo16Audio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T16A", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.high_ram.state(io);
            self.latch.state(io);
            self.ym.state(io);
            self.oki.state(io);
            self.last_sync_cycle.state(io);
            self.ym_accum.state(io);
            self.oki_accum.state(io);
            self.mixer.state(io);
            self.sample_frac_q16.state(io);
        });
    }
}

struct Tecmo16Z80Bus<'a> {
    audio: &'a mut Tecmo16Audio,
}

impl Tecmo16Z80Bus<'_> {
    fn sync_to(&mut self, at: u64) {
        if at <= self.audio.last_sync_cycle {
            return;
        }
        let dt = at - self.audio.last_sync_cycle;
        self.audio.last_sync_cycle = at;

        self.audio.ym_accum = self.audio.ym_accum.saturating_add(dt.saturating_mul(YM_CLOCK_HZ));
        let ym_step = Z80_CLOCK_HZ * u64::from(forge_ym2151::CLOCKS_PER_SAMPLE);
        while self.audio.ym_accum >= ym_step {
            self.audio.ym_accum -= ym_step;
            if self.audio.render_audio {
                let (l, r) = self.audio.ym.step_sample();
                self.audio.ym_buf.push(l);
                self.audio.ym_buf.push(r);
            } else {
                self.audio.ym.step_timers_only(1);
            }
        }

        self.audio.oki_accum = self.audio.oki_accum.saturating_add(dt.saturating_mul(OKI_CLOCK_HZ));
        let oki_step = Z80_CLOCK_HZ * u64::from(self.audio.oki.clocks_per_sample());
        while self.audio.oki_accum >= oki_step {
            self.audio.oki_accum -= oki_step;
            let s = self.audio.oki.step_sample(&self.audio.oki_rom);
            if self.audio.render_audio {
                self.audio.oki_buf.push(s);
            }
        }
    }
}

impl Z80Bus for Tecmo16Z80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xF000..=0xFBFF => self.audio.ram[usize::from(address - 0xF000)],
            0xFC00 => {
                self.sync_to(at);
                self.audio.oki.read_status()
            }
            0xFC04..=0xFC05 => {
                self.sync_to(at);
                self.audio.ym.read_port((address & 1) as u8)
            }
            0xFC08 => self.audio.latch,
            0xFFFE..=0xFFFF => self.audio.high_ram[usize::from(address - 0xFFFE)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xF000..=0xFBFF => self.audio.ram[usize::from(address - 0xF000)] = value,
            0xFC00 => {
                self.sync_to(at);
                self.audio.oki.write(value, &self.audio.oki_rom);
            }
            0xFC04..=0xFC05 => {
                self.sync_to(at);
                self.audio.ym.write_port((address & 1) as u8, value);
            }
            0xFFFE..=0xFFFF => self.audio.high_ram[usize::from(address - 0xFFFE)] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_to(at);
        self.audio.ym.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.sync_to(at);
        if self.audio.ym.irq() { at } else { at.saturating_add(256) }
    }
}

/// Complete Tecmo 16-bit (`tecmo16.cpp`) board driver.
pub struct Tecmo16Board {
    desc: &'static RomSetDesc,
    variant: Tecmo16Variant,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    charram: Vec<u16>,
    /// Unified 0x8000-byte tilemap / extra RAM window at `0x120000..=0x127FFF` (stored as 16-bit words).
    tile_ram: Vec<u16>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    tx_tiles: DecodedTiles,
    bg_tiles: DecodedTiles,
    spr_tiles: DecodedTiles,
    scroll_x: [u16; 2],
    scroll_y: [u16; 2],
    scroll_char_x: u16,
    scroll_char_y: u16,
    tx_y_written: bool,
    flip_screen: bool,
    irq5_asserted: bool,
    audio: Tecmo16Audio,
    tile_bitmap_bg: Vec<u16>,
    tile_bitmap_fg: Vec<u16>,
    tile_bitmap_tx: Vec<u16>,
    sprite_bitmap: Vec<u16>,
    fb: Framebuffer,
}

impl Tecmo16Board {
    /// Creates a new `tecmo16` board instance.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Tecmo16Variant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let oki_rom = rom_set.require_region("oki")?.to_vec();
        let tx_tiles = decode_8x8_packed_msb(rom_set.require_region("fgtiles")?);
        let bg_tiles = decode_16x16_row_2x2_packed_msb(rom_set.require_region("bgtiles")?);
        let spr_tiles = decode_8x8_packed_msb(rom_set.require_region("sprites")?);
        let audio = Tecmo16Audio::new(audio_rom, oki_rom, rom_set.desc.screen.refresh_hz);

        let mut board = Self {
            desc: rom_set.desc,
            variant,
            config: *config,
            main_cpu: M68kCpu::new(),
            main_rom,
            work_ram: vec![0u8; 0x4000],
            charram: vec![0u16; 0x0800],
            tile_ram: vec![0u16; 0x4000],
            spriteram: vec![0u16; 0x0800],
            spriteram_buf: vec![0u16; 0x0800],
            palette_ram: vec![0u16; 0x1000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x1000],
            tx_tiles,
            bg_tiles,
            spr_tiles,
            scroll_x: [0; 2],
            scroll_y: [0; 2],
            scroll_char_x: 0,
            scroll_char_y: 0,
            tx_y_written: false,
            flip_screen: false,
            irq5_asserted: false,
            audio,
            tile_bitmap_bg: vec![0u16; SCREEN_W * SCREEN_H],
            tile_bitmap_fg: vec![0u16; SCREEN_W * SCREEN_H],
            tile_bitmap_tx: vec![0u16; SCREEN_W * SCREEN_H],
            sprite_bitmap: vec![0u16; SCREEN_W * SCREEN_H],
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        };
        board.reset();
        Ok(board)
    }

    fn write_palette_word(&mut self, word_idx: usize, val: u16) {
        if word_idx < self.palette_ram.len() {
            self.palette_ram[word_idx] = val;
            self.palette_rgba[word_idx] = xbgr444_to_rgba(val);
        }
    }

    fn write_palette_byte(&mut self, byte_off: usize, val: u8) {
        let word_idx = byte_off >> 1;
        if word_idx < self.palette_ram.len() {
            let mut cur = self.palette_ram[word_idx];
            if (byte_off & 1) == 0 {
                cur = (cur & 0x00FF) | (u16::from(val) << 8);
            } else {
                cur = (cur & 0xFF00) | u16::from(val);
            }
            self.write_palette_word(word_idx, cur);
        }
    }

    fn build_inputs(&self, input: &FrameInput) -> (u16, u16, u16, u16) {
        // P1_P2: coins (bits 14, 15) are ACTIVE HIGH; joystick/buttons/start are ACTIVE LOW.
        let mut p1_p2: u16 = 0x3FFF;
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        if p1.has(ArcadePad::RIGHT) {
            p1_p2 &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_p2 &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            p1_p2 &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            p1_p2 &= !0x0008;
        }
        if self.variant == Tecmo16Variant::Riot {
            if p1.has(ArcadePad::BTN2) {
                p1_p2 &= !0x0010;
            }
            if p1.has(ArcadePad::BTN3) {
                p1_p2 &= !0x0020;
            }
        } else {
            if p1.has(ArcadePad::BTN1) {
                p1_p2 &= !0x0010;
            }
            if p1.has(ArcadePad::BTN2) {
                p1_p2 &= !0x0020;
            }
        }
        if p1.has(ArcadePad::START) {
            p1_p2 &= !0x0040;
        }
        if p2.has(ArcadePad::START) {
            p1_p2 &= !0x0080;
        }
        if p2.has(ArcadePad::RIGHT) {
            p1_p2 &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            p1_p2 &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            p1_p2 &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            p1_p2 &= !0x0800;
        }
        if self.variant == Tecmo16Variant::Riot {
            if p2.has(ArcadePad::BTN2) {
                p1_p2 &= !0x1000;
            }
            if p2.has(ArcadePad::BTN3) {
                p1_p2 &= !0x2000;
            }
        } else {
            if p2.has(ArcadePad::BTN1) {
                p1_p2 &= !0x1000;
            }
            if p2.has(ArcadePad::BTN2) {
                p1_p2 &= !0x2000;
            }
        }
        if p1.has(ArcadePad::COIN) {
            p1_p2 |= 0x4000;
        }
        if p2.has(ArcadePad::COIN) {
            p1_p2 |= 0x8000;
        }

        let mut extra: u16 = 0xFFFF;
        if self.variant == Tecmo16Variant::Riot {
            if p1.has(ArcadePad::BTN1) {
                extra &= !0x0002;
            }
            if p2.has(ArcadePad::BTN1) {
                extra &= !0x0020;
            }
        }

        let mut dsw1: u16 = 0x00FF;
        let mut dsw2: u16 = match self.variant {
            Tecmo16Variant::Riot => 0x00FC,
            _ => 0x00FF,
        };
        if self.config.free_play && self.variant == Tecmo16Variant::Fstarfrc {
            dsw1 &= !0x0080;
        }
        if input.dip_a != 0 {
            dsw1 = u16::from(input.dip_a);
        }
        if input.dip_b != 0 {
            dsw2 = u16::from(input.dip_b);
        }
        if self.config.difficulty != Difficulty::Default && self.variant != Tecmo16Variant::Riot {
            let bits = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x08,
                Difficulty::Normal => 0x0C,
                Difficulty::Hard => 0x04,
                Difficulty::Hardest => 0x00,
                Difficulty::Default => 0x0C,
            };
            dsw2 = (dsw2 & !0x0C) | bits;
        }
        (p1_p2, dsw1, dsw2, extra)
    }

    fn vblank_sprites(&mut self) {
        self.sprite_bitmap.fill(0);
        draw_gaiden_sprites(
            &mut self.sprite_bitmap,
            SCREEN_W,
            VIS_Y_MIN,
            SCREEN_H,
            &self.spriteram_buf,
            &self.spr_tiles,
            self.variant.sprite_sizey_shift(),
            0,
            self.flip_screen,
        );
        self.spriteram_buf.copy_from_slice(&self.spriteram);
    }

    fn render_bg_or_fg(&mut self, is_bg: bool) {
        let wide = self.variant.is_wide_tilemap();
        let cols: usize = if wide { 64 } else { 32 };
        let map_w: i32 = (cols * 16) as i32;
        let map_h: i32 = 512;
        let (vram_off, cram_off) = if wide {
            if is_bg { (0x1000, 0x1800) } else { (0x0000, 0x0800) }
        } else if is_bg {
            (0x0800, 0x0C00)
        } else {
            (0x0000, 0x0400)
        };
        let sx = i32::from(self.scroll_x[usize::from(is_bg)]);
        let sy = i32::from(self.scroll_y[usize::from(is_bg)]);
        let dst = if is_bg { &mut self.tile_bitmap_bg } else { &mut self.tile_bitmap_fg };

        for out_y in 0..SCREEN_H {
            let raw_y = VIS_Y_MIN + out_y as i32;
            let my = if self.flip_screen {
                (map_h - 1 - raw_y - sy) & (map_h - 1)
            } else {
                (raw_y + sy) & (map_h - 1)
            };
            let tile_y = (my >> 4) as usize;
            let py = (my & 15) as usize;
            let dst_row = out_y * SCREEN_W;
            for out_x in 0..SCREEN_W {
                let raw_x = out_x as i32;
                let mx = if self.flip_screen {
                    (map_w - 1 - raw_x - sx) & (map_w - 1)
                } else {
                    (raw_x + sx) & (map_w - 1)
                };
                let tile_x = (mx >> 4) as usize;
                let px = (mx & 15) as usize;
                let idx = tile_y * cols + tile_x;
                let code = usize::from(self.tile_ram[vram_off + idx] & 0x1FFF);
                let color = if is_bg {
                    self.tile_ram[cram_off + idx] & 0x000F
                } else {
                    self.tile_ram[cram_off + idx] & 0x001F
                };
                let tile = self.bg_tiles.tile(code);
                let pix = if tile.is_empty() { 0 } else { tile[py * 16 + px] };
                dst[dst_row + out_x] = if pix == 0 { 0 } else { (color << 4) | u16::from(pix) };
            }
        }
    }

    fn render_tx(&mut self) {
        let sx = i32::from(self.scroll_char_x);
        let sy = match self.variant {
            Tecmo16Variant::Fstarfrc => i32::from(self.scroll_char_y) - 16,
            Tecmo16Variant::Ginkun => {
                if self.tx_y_written {
                    i32::from(self.scroll_char_y) - 16
                } else {
                    0
                }
            }
            Tecmo16Variant::Riot => {
                if self.tx_y_written {
                    i32::from(self.scroll_char_y)
                } else {
                    16
                }
            }
        };

        for out_y in 0..SCREEN_H {
            let raw_y = VIS_Y_MIN + out_y as i32;
            let my = if self.flip_screen { (255 - raw_y - sy) & 255 } else { (raw_y + sy) & 255 };
            let tile_y = (my >> 3) as usize;
            let py = (my & 7) as usize;
            let dst_row = out_y * SCREEN_W;
            for out_x in 0..SCREEN_W {
                let raw_x = out_x as i32;
                let mx =
                    if self.flip_screen { (511 - raw_x - sx) & 511 } else { (raw_x + sx) & 511 };
                let tile_x = (mx >> 3) as usize;
                let px = (mx & 7) as usize;
                let entry = self.charram[tile_y * 64 + tile_x];
                let code = usize::from(entry & 0x0FFF);
                let color = entry >> 12;
                let tile = self.tx_tiles.tile(code);
                let pix = if tile.is_empty() { 0 } else { tile[py * 8 + px] };
                self.tile_bitmap_tx[dst_row + out_x] =
                    if pix == 0 { 0 } else { (color << 4) | u16::from(pix) };
            }
        }
    }

    fn render_video(&mut self) {
        self.render_bg_or_fg(true);
        self.render_bg_or_fg(false);
        self.render_tx();

        TecmoMixerConfig::TECMO16.mix_bitmaps(
            self.fb.rgba_mut(),
            &self.palette_rgba,
            &self.tile_bitmap_bg,
            &self.tile_bitmap_fg,
            Some(&self.tile_bitmap_tx),
            &self.sprite_bitmap,
        );
    }
}

struct Tecmo16M68kBus<'a> {
    board: &'a mut Tecmo16Board,
    p1_p2: u16,
    dsw1: u16,
    dsw2: u16,
    extra: u16,
}

impl Tecmo16M68kBus<'_> {
    #[inline]
    fn read_w(slice: &[u16], byte_off: usize) -> u16 {
        slice.get(byte_off >> 1).copied().unwrap_or(0)
    }

    #[inline]
    fn read_b(slice: &[u16], byte_off: usize) -> u8 {
        let w = slice.get(byte_off >> 1).copied().unwrap_or(0);
        if (byte_off & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline]
    fn write_w(slice: &mut [u16], byte_off: usize, val: u16) {
        if let Some(s) = slice.get_mut(byte_off >> 1) {
            *s = val;
        }
    }

    #[inline]
    fn write_b(slice: &mut [u16], byte_off: usize, val: u8) {
        if let Some(s) = slice.get_mut(byte_off >> 1) {
            if (byte_off & 1) == 0 {
                *s = (*s & 0x00FF) | (u16::from(val) << 8);
            } else {
                *s = (*s & 0xFF00) | u16::from(val);
            }
        }
    }

    fn combine_u16(slot: &mut u16, val: u16, mask: u16) {
        *slot = (*slot & !mask) | (val & mask);
    }

    fn write_io_word(&mut self, a: u32, val: u16, mask: u16) {
        match a {
            0x150000 => self.board.flip_screen = (val & 1) != 0,
            0x150010 => {
                if (mask & 0x00FF) != 0 {
                    self.board.audio.write_latch(val as u8);
                }
            }
            0x150020 => self.board.irq5_asserted = false,
            0x160000 => Self::combine_u16(&mut self.board.scroll_char_x, val, mask),
            0x160006 => {
                Self::combine_u16(&mut self.board.scroll_char_y, val, mask);
                self.board.tx_y_written = true;
            }
            0x16000C => Self::combine_u16(&mut self.board.scroll_x[0], val, mask),
            0x160012 => Self::combine_u16(&mut self.board.scroll_y[0], val, mask),
            0x160018 => Self::combine_u16(&mut self.board.scroll_x[1], val, mask),
            0x16001E => Self::combine_u16(&mut self.board.scroll_y[1], val, mask),
            _ => {}
        }
    }
}

impl M68kBus for Tecmo16M68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x000000..=0x07FFFF => self.board.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x100000..=0x103FFF => self.board.work_ram[(a - 0x100000) as usize],
            0x110000..=0x110FFF => Self::read_b(&self.board.charram, (a - 0x110000) as usize),
            0x120000..=0x127FFF => Self::read_b(&self.board.tile_ram, (a - 0x120000) as usize),
            0x130000..=0x130FFF => Self::read_b(&self.board.spriteram, (a - 0x130000) as usize),
            0x140000..=0x141FFF => Self::read_b(&self.board.palette_ram, (a - 0x140000) as usize),
            0x150020 => (self.extra >> 8) as u8,
            0x150021 => self.extra as u8,
            0x150030 => (self.dsw2 >> 8) as u8,
            0x150031 => self.dsw2 as u8,
            0x150040 => (self.dsw1 >> 8) as u8,
            0x150041 => self.dsw1 as u8,
            0x150050 => (self.p1_p2 >> 8) as u8,
            0x150051 => self.p1_p2 as u8,
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x07FFFE => {
                let idx = a as usize;
                u16::from_be_bytes([
                    self.board.main_rom.get(idx).copied().unwrap_or(0xFF),
                    self.board.main_rom.get(idx + 1).copied().unwrap_or(0xFF),
                ])
            }
            0x100000..=0x103FFE => {
                let idx = (a - 0x100000) as usize;
                u16::from_be_bytes([self.board.work_ram[idx], self.board.work_ram[idx + 1]])
            }
            0x110000..=0x110FFE => Self::read_w(&self.board.charram, (a - 0x110000) as usize),
            0x120000..=0x127FFE => Self::read_w(&self.board.tile_ram, (a - 0x120000) as usize),
            0x130000..=0x130FFE => Self::read_w(&self.board.spriteram, (a - 0x130000) as usize),
            0x140000..=0x141FFE => Self::read_w(&self.board.palette_ram, (a - 0x140000) as usize),
            0x150020 => self.extra,
            0x150030 => self.dsw2,
            0x150040 => self.dsw1,
            0x150050 => self.p1_p2,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x100000..=0x103FFF => self.board.work_ram[(a - 0x100000) as usize] = val,
            0x110000..=0x110FFF => {
                Self::write_b(&mut self.board.charram, (a - 0x110000) as usize, val)
            }
            0x120000..=0x127FFF => {
                Self::write_b(&mut self.board.tile_ram, (a - 0x120000) as usize, val)
            }
            0x130000..=0x130FFF => {
                Self::write_b(&mut self.board.spriteram, (a - 0x130000) as usize, val);
            }
            0x140000..=0x141FFF => self.board.write_palette_byte((a - 0x140000) as usize, val),
            _ => {
                let word_addr = a & !1;
                if (a & 1) == 0 {
                    self.write_io_word(word_addr, u16::from(val) << 8, 0xFF00);
                } else {
                    self.write_io_word(word_addr, u16::from(val), 0x00FF);
                }
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x100000..=0x103FFE => {
                let idx = (a - 0x100000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.board.work_ram[idx] = hi;
                self.board.work_ram[idx + 1] = lo;
            }
            0x110000..=0x110FFE => {
                Self::write_w(&mut self.board.charram, (a - 0x110000) as usize, val)
            }
            0x120000..=0x127FFE => {
                Self::write_w(&mut self.board.tile_ram, (a - 0x120000) as usize, val)
            }
            0x130000..=0x130FFE => {
                Self::write_w(&mut self.board.spriteram, (a - 0x130000) as usize, val);
            }
            0x140000..=0x141FFE => {
                self.board.write_palette_word(((a - 0x140000) >> 1) as usize, val);
            }
            _ => self.write_io_word(a, val, 0xFFFF),
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.irq5_asserted { 5 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq5_asserted { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        None
    }
}

impl ArcadeDriver for Tecmo16Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Tecmo 16-bit: M68000 12MHz + Z80 4MHz + YM2151 4MHz + OKI6295 1MHz".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.audio.begin_frame(render_audio);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let refresh = self.desc.screen.refresh_hz;
        let main_cycles_per_frame =
            ((M68K_CLOCK_HZ as f64 * (speed_pct as f64 / 100.0)) / refresh).round() as u64;
        let audio_cycles_per_frame = (Z80_CLOCK_HZ as f64 / refresh).round() as u64;

        let main_start = self.main_cpu.cycles();
        let audio_start = self.audio.cpu.cycles();
        let (p1_p2, dsw1, dsw2, extra) = self.build_inputs(input);

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_START_LINE {
                self.vblank_sprites();
                self.irq5_asserted = true;
                self.main_cpu.invalidate_irq_cache();
            } else if line == VBLANK_END_LINE && self.irq5_asserted {
                self.irq5_asserted = false;
                self.main_cpu.invalidate_irq_cache();
            }

            let main_target = main_start
                + (main_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let audio_target = audio_start
                + (audio_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);

            let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = Tecmo16M68kBus { board: self, p1_p2, dsw1, dsw2, extra };
                main_cpu.run(&mut bus, main_target);
            }
            self.main_cpu = main_cpu;

            self.audio.run_until(audio_target);
        }

        if render_video {
            self.render_video();
        }
        self.audio.finish_frame();
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.charram.fill(0);
        self.tile_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.scroll_x = [0; 2];
        self.scroll_y = [0; 2];
        self.scroll_char_x = 0;
        self.scroll_char_y = 0;
        self.tx_y_written = false;
        self.flip_screen = false;
        self.irq5_asserted = false;
        self.sprite_bitmap.fill(0);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio.reset();

        let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = Tecmo16M68kBus {
                board: self,
                p1_p2: 0x3FFF,
                dsw1: 0x00FF,
                dsw2: 0x00FF,
                extra: 0xFFFF,
            };
            main_cpu.reset(&mut bus);
        }
        self.main_cpu = main_cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        match self.variant {
            Tecmo16Variant::Fstarfrc => 600,
            Tecmo16Variant::Riot => 900,
            Tecmo16Variant::Ginkun => 0,
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T16B", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.charram.state(io);
            self.tile_ram.state(io);
            self.spriteram.state(io);
            self.spriteram_buf.state(io);
            self.palette_ram.state(io);
            self.scroll_x.state(io);
            self.scroll_y.state(io);
            self.scroll_char_x.state(io);
            self.scroll_char_y.state(io);
            self.tx_y_written.state(io);
            self.flip_screen.state(io);
            self.irq5_asserted.state(io);
            self.sprite_bitmap.state(io);
            self.audio.state(io);
        });
        if io.loading() {
            for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.palette_ram.iter()) {
                *dst = xbgr444_to_rgba(raw);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Registry constructor for the Tecmo 16-bit (`tecmo16`) family.
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Tecmo16Board::new(rom_set, config)?))
}
