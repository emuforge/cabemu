//! Tecmo *Super Pinball Action* hardware driver (`spbactn.cpp`: `spbactn`, `spbactnj`, `spbactnp`).
//!
//! Hardware: M68000 (12 MHz) + Z80 (4 MHz) + YM3812 (4 MHz) + OKIM6295 (1 MHz) +
//! 512x224 16x8 FG/BG tilemaps + Tecmo chained sprites + Tecmo 16-bit mixer.
//!
//! Derived from audited MAME `mame0289` (`src/mame/tecmo/spbactn.cpp`,
//! `src/mame/tecmo/tecmo_mix.cpp`, `src/mame/shared/tecmo_spr.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::{OPL_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::video::{
    DecodedTiles, TecmoMixerConfig, decode_8x8_packed_msb, decode_16x8_spbactn_bg,
    decode_16x8_spbactn_fg, draw_gaiden_sprites, xbgr444_to_rgba, xbrg444_to_rgba,
};

/// Registered driver ID for *Super Pinball Action*.
pub const DRIVER_ID: &str = "spbactn";

const SCREEN_W: usize = 512;
const SCREEN_H: usize = 224;
const VIS_Y_MIN: i32 = 16;
const M68K_CLOCK_HZ: u64 = 12_000_000;
const Z80_CLOCK_HZ: u64 = 4_000_000;
const OPL_CLOCK_HZ: u64 = 4_000_000;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_SCANLINE: u32 = 240;

struct SpbactnAudio {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    oki_rom: Vec<u8>,
    ram: [u8; 0x0800],
    latch: u8,
    opl: Opl,
    oki: Oki6295,
    last_sync_cycle: u64,
    opl_accum: u64,
    oki_accum: u64,
    opl_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    render_audio: bool,
    mixer: AudioMixer,
    samples_per_frame_q16: u64,
    sample_frac_q16: u64,
}

impl SpbactnAudio {
    fn new(rom: Vec<u8>, oki_rom: Vec<u8>, refresh_hz: f64) -> Self {
        let samples_per_frame_q16 =
            ((f64::from(DEFAULT_SAMPLE_RATE) / refresh_hz) * 65536.0).round() as u64;
        Self {
            cpu: crate::z80::power_on(),
            rom,
            oki_rom,
            ram: [0; 0x0800],
            latch: 0,
            opl: Opl::ym3812(),
            oki: Oki6295::new(true),
            last_sync_cycle: 0,
            opl_accum: 0,
            oki_accum: 0,
            opl_buf: Vec::with_capacity(1024),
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
        self.latch = 0;
        self.opl.reset();
        self.oki.reset();
        self.last_sync_cycle = self.cpu.cycles();
        self.opl_accum = 0;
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
        self.opl_buf.clear();
        self.oki_buf.clear();
    }

    fn run_until(&mut self, target: u64) {
        let mut cpu = std::mem::replace(&mut self.cpu, crate::z80::power_on());
        {
            let mut bus = SpbactnZ80Bus { audio: self };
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
            self.mixer.mix_resampled_mono(&self.opl_buf, route(1.0, OPL));
            self.mixer.mix_resampled_mono(&self.oki_buf, route(0.50, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for SpbactnAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SPBA", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.latch.state(io);
            self.opl.state(io);
            self.oki.state(io);
            self.last_sync_cycle.state(io);
            self.opl_accum.state(io);
            self.oki_accum.state(io);
            self.mixer.state(io);
            self.sample_frac_q16.state(io);
        });
    }
}

struct SpbactnZ80Bus<'a> {
    audio: &'a mut SpbactnAudio,
}

impl SpbactnZ80Bus<'_> {
    fn sync_to(&mut self, at: u64) {
        if at <= self.audio.last_sync_cycle {
            return;
        }
        let dt = at - self.audio.last_sync_cycle;
        self.audio.last_sync_cycle = at;

        self.audio.opl_accum = self.audio.opl_accum.saturating_add(dt.saturating_mul(OPL_CLOCK_HZ));
        let opl_step = Z80_CLOCK_HZ * u64::from(OPL_CLOCKS_PER_SAMPLE);
        while self.audio.opl_accum >= opl_step {
            self.audio.opl_accum -= opl_step;
            if self.audio.render_audio {
                self.audio.opl_buf.push(self.audio.opl.step_sample());
            } else {
                self.audio.opl.step_timers_only(1);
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

impl Z80Bus for SpbactnZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.audio.ram[usize::from(address & 0x07FF)],
            0xF800 => {
                self.sync_to(at);
                self.audio.oki.read_status()
            }
            0xF810..=0xF811 => {
                self.sync_to(at);
                self.audio.opl.read_port((address & 1) as u8)
            }
            0xFC20 => self.audio.latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xF000..=0xF7FF => self.audio.ram[usize::from(address & 0x07FF)] = value,
            0xF800 => {
                self.sync_to(at);
                self.audio.oki.write(value, &self.audio.oki_rom);
            }
            0xF810..=0xF811 => {
                self.sync_to(at);
                self.audio.opl.write_port((address & 1) as u8, value);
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

    fn int(&mut self, at: u64) -> bool {
        self.sync_to(at);
        self.audio.opl.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.sync_to(at);
        if self.audio.opl.irq() { at } else { at.saturating_add(256) }
    }
}

/// Complete *Super Pinball Action* board driver.
pub struct SpbactnBoard {
    desc: &'static RomSetDesc,
    is_proto: bool,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    sp_vram: Vec<u16>,
    fg_vram: Vec<u16>,
    bg_vram: Vec<u16>,
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    fg_tiles: DecodedTiles,
    bg_tiles: DecodedTiles,
    spr_tiles: DecodedTiles,
    bg_scroll_x: i32,
    bg_scroll_y: i32,
    irq3_asserted: bool,
    audio: SpbactnAudio,
    tile_bitmap_bg: Vec<u16>,
    tile_bitmap_fg: Vec<u16>,
    sprite_bitmap: Vec<u16>,
    fb: Framebuffer,
}

impl SpbactnBoard {
    /// Creates a new `spbactn` board instance.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_proto = rom_set.desc.shortname == "spbactnp";
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let oki_rom = rom_set.require_region("oki")?.to_vec();
        let fg_tiles = decode_16x8_spbactn_fg(rom_set.require_region("fgtiles")?);
        let bg_rom = rom_set.require_region("bgtiles")?;
        let bg_tiles =
            if is_proto { decode_16x8_spbactn_fg(bg_rom) } else { decode_16x8_spbactn_bg(bg_rom) };
        let spr_tiles = decode_8x8_packed_msb(rom_set.require_region("sprites")?);
        let audio = SpbactnAudio::new(audio_rom, oki_rom, rom_set.desc.screen.refresh_hz);

        let mut board = Self {
            desc: rom_set.desc,
            is_proto,
            config: *config,
            main_cpu: M68kCpu::new(),
            main_rom,
            work_ram: vec![0u8; 0x4000],
            sp_vram: vec![0u16; 0x0800],
            fg_vram: vec![0u16; 0x4000],
            bg_vram: vec![0u16; 0x4000],
            palette_ram: vec![0u16; 0x1400],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x1400],
            fg_tiles,
            bg_tiles,
            spr_tiles,
            bg_scroll_x: 0,
            bg_scroll_y: 0,
            irq3_asserted: false,
            audio,
            tile_bitmap_bg: vec![0u16; SCREEN_W * SCREEN_H],
            tile_bitmap_fg: vec![0u16; SCREEN_W * SCREEN_H],
            sprite_bitmap: vec![0u16; SCREEN_W * SCREEN_H],
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        };
        board.reset();
        Ok(board)
    }

    #[inline]
    fn decode_color(&self, raw: u16) -> [u8; 4] {
        if self.is_proto { xbrg444_to_rgba(raw) } else { xbgr444_to_rgba(raw) }
    }

    fn write_palette_word(&mut self, word_idx: usize, val: u16) {
        if word_idx < self.palette_ram.len() {
            self.palette_ram[word_idx] = val;
            self.palette_rgba[word_idx] = self.decode_color(val);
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

    fn render_tilemap_16x8(
        dst: &mut [u16],
        vram: &[u16],
        tiles: &DecodedTiles,
        scroll_x: i32,
        scroll_y: i32,
        fg_blend: bool,
    ) {
        for out_y in 0..SCREEN_H {
            let my = (VIS_Y_MIN + out_y as i32 + scroll_y) & 1023;
            let tile_y = (my >> 3) as usize;
            let py = (my & 7) as usize;
            let dst_row = out_y * SCREEN_W;
            for out_x in 0..SCREEN_W {
                let mx = (out_x as i32 + scroll_x) & 1023;
                let tile_x = (mx >> 4) as usize;
                let px = (mx & 15) as usize;
                let idx = tile_y * 64 + tile_x;
                let attr = vram[idx];
                let code = usize::from(vram[idx + 0x2000]);
                let mut color = (attr & 0x00F0) >> 4;
                if fg_blend && (attr & 0x0008) != 0 {
                    color |= 0x10;
                }
                let tile = tiles.tile(code);
                let pix = if tile.is_empty() { 0 } else { tile[py * 16 + px] };
                dst[dst_row + out_x] = if pix == 0 { 0 } else { (color << 4) | u16::from(pix) };
            }
        }
    }

    fn render_video(&mut self) {
        self.sprite_bitmap.fill(0);
        draw_gaiden_sprites(
            &mut self.sprite_bitmap,
            SCREEN_W,
            VIS_Y_MIN,
            SCREEN_H,
            &self.sp_vram,
            &self.spr_tiles,
            0,
            0,
            false,
        );
        Self::render_tilemap_16x8(
            &mut self.tile_bitmap_bg,
            &self.bg_vram,
            &self.bg_tiles,
            self.bg_scroll_x,
            self.bg_scroll_y,
            false,
        );
        Self::render_tilemap_16x8(
            &mut self.tile_bitmap_fg,
            &self.fg_vram,
            &self.fg_tiles,
            0,
            0,
            true,
        );

        let mixer_cfg =
            if self.is_proto { TecmoMixerConfig::SPBACTNP } else { TecmoMixerConfig::SPBACTN };
        mixer_cfg.mix_bitmaps(
            self.fb.rgba_mut(),
            &self.palette_rgba,
            &self.tile_bitmap_bg,
            &self.tile_bitmap_fg,
            None,
            &self.sprite_bitmap,
        );
    }

    fn build_inputs(&self, input: &FrameInput) -> (u16, u16, u16, u16, u16) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        if self.is_proto {
            let mut in0 = 0xFFFFu16;
            if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::RIGHT) {
                in0 &= !0x0001;
            }
            if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::LEFT) {
                in0 &= !0x0002;
            }
            if p1.has(ArcadePad::START) {
                in0 &= !0x0004;
            }
            if p1.has(ArcadePad::COIN) {
                in0 &= !0x2000;
            }
            if p2.has(ArcadePad::COIN) {
                in0 &= !0x4000;
            }
            let mut in1 = 0xFFFFu16;
            if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::DOWN) {
                in1 &= !0x4000;
            }
            let dsw = if input.dip_a != 0 || input.dip_b != 0 {
                (u16::from(input.dip_b) << 8) | u16::from(input.dip_a)
            } else {
                0xFFFF
            };
            return (in0, in1, 0xFFFF, dsw, 0xFFFF);
        }

        let mut in0 = 0x00FFu16;
        if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::LEFT) {
            in0 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::UP) {
            in0 &= !0x0020;
        }

        let mut in1 = 0x00FFu16;
        if p1.has(ArcadePad::BTN4) || p1.has(ArcadePad::DOWN) {
            in1 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::RIGHT) {
            in1 &= !0x0020;
        }

        // SYSTEM: COIN1/COIN2 active HIGH, START1 active LOW.
        let mut system = 0x00FCu16;
        if p1.has(ArcadePad::COIN) {
            system |= 0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            system |= 0x0002;
        }
        if p1.has(ArcadePad::START) {
            system &= !0x0004;
        }

        let dsw1 = if input.dip_a != 0 { u16::from(input.dip_a) } else { 0x00FF };
        let dsw2 = if input.dip_b != 0 { u16::from(input.dip_b) } else { 0x00FF };
        (in0, in1, system, dsw1, dsw2)
    }
}

struct SpbactnM68kBus<'a> {
    board: &'a mut SpbactnBoard,
    in0: u16,
    in1: u16,
    system: u16,
    dsw1: u16,
    dsw2: u16,
}

impl SpbactnM68kBus<'_> {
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

    fn write_io_word(&mut self, a: u32, val: u16, mask: u16) {
        if self.board.is_proto {
            match a {
                0x90002 => self.board.irq3_asserted = false,
                0x90006 => {
                    if (mask & 0x00FF) != 0 {
                        self.board.audio.write_latch(val as u8);
                    }
                }
                0x90124 => self.board.bg_scroll_y = i32::from(val),
                0x9012C => self.board.bg_scroll_x = i32::from(val),
                _ => {}
            }
        } else {
            match a {
                0x90010 => {
                    if (mask & 0x00FF) != 0 {
                        self.board.audio.write_latch(val as u8);
                    }
                }
                0x90020 => self.board.irq3_asserted = false,
                _ => {}
            }
        }
    }
}

impl M68kBus for SpbactnM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x00000..=0x3FFFF => self.board.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x40000..=0x43FFF => self.board.work_ram[(a - 0x40000) as usize],
            0x50000..=0x50FFF => Self::read_b(&self.board.sp_vram, (a - 0x50000) as usize),
            0x60000..=0x67FFF => Self::read_b(&self.board.fg_vram, (a - 0x60000) as usize),
            0x70000..=0x77FFF => Self::read_b(&self.board.bg_vram, (a - 0x70000) as usize),
            0x80000..=0x827FF => Self::read_b(&self.board.palette_ram, (a - 0x80000) as usize),
            _ => {
                let w = self.read_word(a & !1, _at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x00000..=0x3FFFE => {
                let idx = a as usize;
                u16::from_be_bytes([
                    self.board.main_rom.get(idx).copied().unwrap_or(0xFF),
                    self.board.main_rom.get(idx + 1).copied().unwrap_or(0xFF),
                ])
            }
            0x40000..=0x43FFE => {
                let idx = (a - 0x40000) as usize;
                u16::from_be_bytes([self.board.work_ram[idx], self.board.work_ram[idx + 1]])
            }
            0x50000..=0x50FFE => Self::read_w(&self.board.sp_vram, (a - 0x50000) as usize),
            0x60000..=0x67FFE => Self::read_w(&self.board.fg_vram, (a - 0x60000) as usize),
            0x70000..=0x77FFE => Self::read_w(&self.board.bg_vram, (a - 0x70000) as usize),
            0x80000..=0x827FE => Self::read_w(&self.board.palette_ram, (a - 0x80000) as usize),
            _ if self.board.is_proto => match a {
                0x90000 => self.in0,
                0x90002 => self.in1,
                0x90006 => self.dsw1,
                _ => 0xFFFF,
            },
            0x90000 => self.in0,
            0x90010 => self.in1,
            0x90020 => self.system,
            0x90030 => self.dsw1,
            0x90040 => self.dsw2,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x40000..=0x43FFF => self.board.work_ram[(a - 0x40000) as usize] = val,
            0x50000..=0x50FFF => {
                Self::write_b(&mut self.board.sp_vram, (a - 0x50000) as usize, val)
            }
            0x60000..=0x67FFF => {
                Self::write_b(&mut self.board.fg_vram, (a - 0x60000) as usize, val)
            }
            0x70000..=0x77FFF => {
                Self::write_b(&mut self.board.bg_vram, (a - 0x70000) as usize, val)
            }
            0x80000..=0x827FF => self.board.write_palette_byte((a - 0x80000) as usize, val),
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
            0x40000..=0x43FFE => {
                let idx = (a - 0x40000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.board.work_ram[idx] = hi;
                self.board.work_ram[idx + 1] = lo;
            }
            0x50000..=0x50FFE => {
                Self::write_w(&mut self.board.sp_vram, (a - 0x50000) as usize, val)
            }
            0x60000..=0x67FFE => {
                Self::write_w(&mut self.board.fg_vram, (a - 0x60000) as usize, val)
            }
            0x70000..=0x77FFE => {
                Self::write_w(&mut self.board.bg_vram, (a - 0x70000) as usize, val)
            }
            0x80000..=0x827FE => {
                self.board.write_palette_word(((a - 0x80000) >> 1) as usize, val);
            }
            _ => self.write_io_word(a, val, 0xFFFF),
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.irq3_asserted { 3 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq3_asserted { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        None
    }
}

impl ArcadeDriver for SpbactnBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Tecmo Super Pinball Action: M68000 12MHz + Z80 4MHz + YM3812 + OKI6295".into()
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
        let (in0, in1, system, dsw1, dsw2) = self.build_inputs(input);

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_SCANLINE {
                self.irq3_asserted = true;
                self.main_cpu.invalidate_irq_cache();
            }

            let main_target = main_start
                + (main_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);
            let audio_target = audio_start
                + (audio_cycles_per_frame * u64::from(line + 1)) / u64::from(SCANLINES_PER_FRAME);

            let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = SpbactnM68kBus { board: self, in0, in1, system, dsw1, dsw2 };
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
        self.sp_vram.fill(0);
        self.fg_vram.fill(0);
        self.bg_vram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.bg_scroll_x = 0;
        self.bg_scroll_y = 0;
        self.irq3_asserted = false;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio.reset();

        let mut main_cpu = std::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = SpbactnM68kBus {
                board: self,
                in0: 0xFFFF,
                in1: 0xFFFF,
                system: 0x00FC,
                dsw1: 0xFFFF,
                dsw2: 0xFFFF,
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SPBN", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.sp_vram.state(io);
            self.fg_vram.state(io);
            self.bg_vram.state(io);
            self.palette_ram.state(io);
            self.bg_scroll_x.state(io);
            self.bg_scroll_y.state(io);
            self.irq3_asserted.state(io);
            self.audio.state(io);
        });
        if io.loading() {
            for i in 0..self.palette_ram.len() {
                self.palette_rgba[i] = self.decode_color(self.palette_ram[i]);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Registry constructor for *Super Pinball Action*.
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SpbactnBoard::new(rom_set, config)?))
}
