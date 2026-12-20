//! Data East Lemmings (`lemmings`) DECO 16-bit 68000 arcade prototype driver (DE-0357).
//!
//! Hardware: M68000 (IC 59) @ 14 MHz, MC6809E sound CPU @ 1.3425 MHz, YM2151 @ 3.58 MHz,
//! OKI MSM6295 @ 1.024 MHz, DECO 146 protection/I/O ASIC, dual DECO 52/71 sprite generators
//! with triple-buffered sprite RAM, discrete 2048x256 pixel bitmap layer, dynamic RAM-backed
//! 64x32 8x8 foreground tilemap, dual trackballs, and 24-bit xBGR888 palette RAM.
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `lemmings.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use crate::dataeast::shared::deco_audio::{Commands, SLICES};
use crate::dataeast::shared::{
    DecoProtChip, DecoScreen, DecoSpr, DecodedGfx, TrackballState, oki_bank_slice,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, read_rom_u16, read_word_ram, require_region,
    stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Unique driver identifier for the Data East Lemmings hardware family.
pub const DRIVER_ID: &str = "deco_lemmings";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Lemmings (M68000 + Pixel VRAM + Dual DecoSpr + MC6809E)";

const MAIN_CLOCK_HZ: u32 = 28_000_000 / 2;
const AUDIO_CLOCK_HZ: u32 = 32_220_000 / 24;
const YM2151_CLOCK_HZ: u32 = 32_220_000 / 9;
const OKI_CLOCK_HZ: u32 = 1_023_924;
const REFRESH_HZ: f64 = 60.0;
const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 224;
const Y_CLIP_TOP: i32 = 16;

/// Decodes Lemmings 16x16 4bpp sprite layout (`planes = [0, 8, 16, 24]`, `char_inc = 1024`).
fn decode_lemmings_sprites(rom: &[u8]) -> DecodedGfx {
    let char_inc = 16 * 16 * 4;
    let count = (rom.len() * 8) / char_inc;
    let planes: [usize; 4] = [0, 8, 16, 24];
    let xoffs: [usize; 16] = [512, 513, 514, 515, 516, 517, 518, 519, 0, 1, 2, 3, 4, 5, 6, 7];
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * char_inc;
        let dst = tile * 256;
        for y in 0..16 {
            let yoff = y * 32;
            for (x, &xoff) in xoffs.iter().enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in planes.iter().enumerate() {
                    let bit_pos = base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                        pix |= bit << (3 - p);
                    }
                }
                pixels[dst + y * 16 + x] = pix;
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

/// MC6809E + YM2151 + OKI6295 sound subsystem for Lemmings.
struct LemmingsAudio {
    cpu: M6809Cpu,
    rom: Vec<u8>,
    ram: [u8; 0x800],
    ym2151: Ym2151,
    oki: Oki6295,
    oki_rom: Vec<u8>,
    soundlatch: u8,
    soundlatch_pending: bool,
    /// Commands sent while one was unread.
    waiting: Commands,
    ym_frac: u64,
    oki_frac: u64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
}

struct LemmingsAudioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    ym2151: &'a mut Ym2151,
    oki: &'a mut Oki6295,
    oki_rom: &'a [u8],
    soundlatch: &'a mut u8,
    soundlatch_pending: &'a mut bool,
}

impl M6809Bus for LemmingsAudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)],
            0x0800..=0x0801 => self.ym2151.read_port((addr & 1) as u8),
            0x1000 => self.oki.read_status(),
            0x1800 => {
                *self.soundlatch_pending = false;
                *self.soundlatch
            }
            0x8000..=0xFFFF => {
                let idx = usize::from(addr);
                if idx < self.rom.len() { self.rom[idx] } else { 0xFF }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)] = val,
            0x0800..=0x0801 => self.ym2151.write_port((addr & 1) as u8, val),
            0x1000 => {
                let slice = oki_bank_slice(self.oki_rom, 0);
                self.oki.write(val, slice);
            }
            _ => {}
        }
    }
}

impl LemmingsAudio {
    fn new(rom: Vec<u8>, oki_rom: Vec<u8>) -> Self {
        let mut audio = Self {
            cpu: M6809Cpu::new(),
            rom,
            ram: [0u8; 0x800],
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            oki_rom,
            soundlatch: 0,
            soundlatch_pending: false,
            waiting: Commands::default(),
            ym_frac: 0,
            oki_frac: 0,
            ym_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(1024),
        };
        audio.reset();
        audio
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.ym2151.reset();
        self.oki.reset();
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.ym_frac = 0;
        self.oki_frac = 0;
        let mut bus = LemmingsAudioBus {
            rom: &self.rom,
            ram: &mut self.ram,
            ym2151: &mut self.ym2151,
            oki: &mut self.oki,
            oki_rom: &self.oki_rom,
            soundlatch: &mut self.soundlatch,
            soundlatch_pending: &mut self.soundlatch_pending,
        };
        self.cpu.reset(&mut bus);
    }

    fn write_soundlatch(&mut self, val: u8) {
        self.waiting.send(val, &mut self.soundlatch, &mut self.soundlatch_pending);
    }

    fn step_frame(&mut self, render_audio: bool, mixer: &mut AudioMixer) {
        let slices = SLICES;
        let total_cycles = (f64::from(AUDIO_CLOCK_HZ) / REFRESH_HZ).round() as u32;
        let cycles_per_slice = (total_cycles / slices).max(1);

        let ym_rate = f64::from(YM2151_CLOCK_HZ) / 64.0;
        let ym_q16 = ((ym_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        let oki_rate = f64::from(OKI_CLOCK_HZ) / f64::from(self.oki.clocks_per_sample());
        let oki_q16 = ((oki_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        self.ym_buf.clear();
        self.oki_buf.clear();

        for _ in 0..slices {
            self.waiting.deliver(&mut self.soundlatch, &mut self.soundlatch_pending);
            let mut ran = 0u32;
            while ran < cycles_per_slice {
                self.cpu.set_irq(self.ym2151.irq());
                self.cpu.set_firq(self.soundlatch_pending);
                let mut bus = LemmingsAudioBus {
                    rom: &self.rom,
                    ram: &mut self.ram,
                    ym2151: &mut self.ym2151,
                    oki: &mut self.oki,
                    oki_rom: &self.oki_rom,
                    soundlatch: &mut self.soundlatch,
                    soundlatch_pending: &mut self.soundlatch_pending,
                };
                ran += self.cpu.step(&mut bus);
            }

            self.ym_frac += ym_q16;
            let n_ym = (self.ym_frac >> 16) as u32;
            self.ym_frac &= 0xFFFF;
            if render_audio {
                for _ in 0..n_ym {
                    let (l, r) = self.ym2151.step_sample();
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            } else {
                self.ym2151.step_timers_only(n_ym);
            }

            self.oki_frac += oki_q16;
            let n_oki = (self.oki_frac >> 16) as u32;
            self.oki_frac &= 0xFFFF;
            let slice = oki_bank_slice(&self.oki_rom, 0);
            for _ in 0..n_oki {
                let s = self.oki.step_sample(slice);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
        }

        self.waiting.finish(&mut self.soundlatch, &mut self.soundlatch_pending);

        if render_audio {
            if !self.ym_buf.is_empty() {
                mixer.mix_resampled_stereo(&self.ym_buf, route(0.45, YM2151));
            }
            if !self.oki_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki_buf, route(0.50, MSM6295));
            }
        }
    }
}

impl Stateful for LemmingsAudio {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.ym2151.state(io);
        self.oki.state(io);
        self.soundlatch.state(io);
        self.soundlatch_pending.state(io);
        self.ym_frac.state(io);
        self.oki_frac.state(io);
    }
}

struct LemmingsBusState {
    rom: Vec<u8>,
    work_ram: Vec<u16>,
    spriteram: [Vec<u16>; 2],
    spriteram_buf: [Vec<u16>; 2],
    sprite_triple_buf: [Vec<u16>; 2],
    control_data: [u16; 8],
    vram_data: Vec<u16>,
    vram_extra: Vec<u16>,
    pixel_data_0: Vec<u16>,
    pixel_data_1: Vec<u16>,
    vram_buffer: Vec<u8>,
    palette: Deco16Palette,
    prot: DecoProtChip,
    audio: LemmingsAudio,
    trackballs: [TrackballState; 2],
    vblank_irq: bool,
    in_vblank: bool,
    input: FrameInput,
    dsw_base: u16,
    free_play: bool,
}

impl LemmingsBusState {
    fn rebuild_vram_buffer(&mut self) {
        self.vram_buffer.fill(0);
        for (offset, &src) in self.pixel_data_1.iter().enumerate() {
            let sy = (offset << 1) >> 9;
            let sx = (offset << 1) & 0x1FF;
            let tile = ((sx / 8) * 32) + (sy / 8);
            if tile < 2048 {
                let row_off = tile * 64 + (sy & 7) * 8;
                self.vram_buffer[row_off + (sx & 7)] = ((src >> 8) & 0xF) as u8;
                self.vram_buffer[row_off + ((sx + 1) & 7)] = (src & 0xF) as u8;
            }
        }
    }

    fn write_pixel_1(&mut self, offset: usize, data: u16, mem_mask: u16) {
        if offset >= self.pixel_data_1.len() {
            return;
        }
        write_word_ram(&mut self.pixel_data_1, offset, data, mem_mask);
        let src = self.pixel_data_1[offset];
        let sy = (offset << 1) >> 9;
        let sx = (offset << 1) & 0x1FF;
        let tile = ((sx / 8) * 32) + (sy / 8);
        if tile < 2048 {
            let row_off = tile * 64 + (sy & 7) * 8;
            self.vram_buffer[row_off + (sx & 7)] = ((src >> 8) & 0xF) as u8;
            self.vram_buffer[row_off + ((sx + 1) & 7)] = (src & 0xF) as u8;
        }
    }

    fn port_inputs(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::START) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::BTN2) || self.input.pointer.right {
            v &= !0x0004;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0008;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        v
    }

    fn port_system(&self) -> u16 {
        let mut v = 0xFFF7u16;
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if self.input.service_active
            || self.input.pads[0].has(ArcadePad::SERVICE)
            || self.input.pads[0].has(ArcadePad::TEST)
        {
            v &= !0x0004;
        }
        if self.in_vblank {
            v |= 0x0008;
        }
        v
    }

    fn port_dsw(&self) -> u16 {
        let lo =
            if self.input.dip_a != 0 { self.input.dip_a } else { (self.dsw_base & 0xFF) as u8 };
        let hi = if self.input.dip_b != 0 { self.input.dip_b } else { (self.dsw_base >> 8) as u8 };
        let mut dsw = (u16::from(hi) << 8) | u16::from(lo);
        if self.free_play {
            dsw &= !0x0080;
        }
        dsw
    }

    fn trackball_r(&self, word_off: usize) -> u16 {
        if (word_off & 2) != 0 {
            return 0;
        }
        let idx = (word_off & 1) | ((word_off & 4) >> 1);
        let val = match idx {
            0 => 0u8.wrapping_sub(self.trackballs[0].x),
            1 => self.trackballs[0].y,
            2 => 0u8.wrapping_sub(self.trackballs[1].x),
            _ => self.trackballs[1].y,
        };
        u16::from(val)
    }

    #[inline]
    fn ioprot_addr(addr: u32) -> u16 {
        let real = (addr.wrapping_sub(0x1A_0000)) & !1;
        ((((real >> 14) & 0x0F) << 11) | (real & 0x07FF)) as u16
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x0F_FFFF => read_rom_u16(&self.rom, a as usize),
            0x10_0000..=0x10_FFFF => read_word_ram(&self.work_ram, ((a - 0x10_0000) >> 1) as usize),
            0x12_0000..=0x12_07FF => {
                read_word_ram(&self.spriteram[0], ((a - 0x12_0000) >> 1) as usize)
            }
            0x14_0000..=0x14_07FF => {
                read_word_ram(&self.spriteram[1], ((a - 0x14_0000) >> 1) as usize)
            }
            0x16_0000..=0x16_0FFF => {
                self.palette.read_32_half(((a - 0x16_0000) >> 1) as usize, true)
            }
            0x17_0000..=0x17_000F => self.control_data[((a - 0x17_0000) >> 1) as usize & 7],
            0x19_0000..=0x19_000F => self.trackball_r(((a - 0x19_0000) >> 1) as usize),
            0x1A_0000..=0x1A_3FFF => {
                let pa = self.port_inputs();
                let pb = self.port_system();
                let pc = self.port_dsw();
                let (val, _) = self.prot.read_data(Self::ioprot_addr(a), pa, pb, pc);
                val
            }
            0x20_0000..=0x20_1FFF => {
                read_word_ram(&self.vram_data, ((a - 0x20_0000) >> 1) as usize)
            }
            0x20_2000..=0x20_2FFF => {
                read_word_ram(&self.vram_extra, ((a - 0x20_2000) >> 1) as usize)
            }
            0x30_0000..=0x37_FFFF => {
                read_word_ram(&self.pixel_data_0, ((a - 0x30_0000) >> 1) as usize)
            }
            0x38_0000..=0x39_FFFF => {
                read_word_ram(&self.pixel_data_1, ((a - 0x38_0000) >> 1) as usize)
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x10_0000..=0x10_FFFF => {
                write_word_ram(&mut self.work_ram, ((a - 0x10_0000) >> 1) as usize, data, mem_mask);
            }
            0x12_0000..=0x12_07FF => {
                write_word_ram(
                    &mut self.spriteram[0],
                    ((a - 0x12_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x14_0000..=0x14_07FF => {
                write_word_ram(
                    &mut self.spriteram[1],
                    ((a - 0x14_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x16_0000..=0x16_0FFF => {
                self.palette.write_32_half(((a - 0x16_0000) >> 1) as usize, data, mem_mask, true);
            }
            0x17_0000..=0x17_000F => {
                let off = ((a - 0x17_0000) >> 1) as usize & 7;
                if off != 4 {
                    self.control_data[off] =
                        (self.control_data[off] & !mem_mask) | (data & mem_mask);
                }
            }
            0x1A_0000..=0x1A_3FFF => {
                let (_, snd) = self.prot.write_data(Self::ioprot_addr(a), data, mem_mask);
                if let Some(val) = snd {
                    self.audio.write_soundlatch(val);
                }
            }
            0x1C_0000..=0x1C_0001 => {
                self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
            }
            0x1E_0000..=0x1E_0001 => {
                self.spriteram_buf[1].copy_from_slice(&self.spriteram[1]);
            }
            0x20_0000..=0x20_1FFF => {
                write_word_ram(
                    &mut self.vram_data,
                    ((a - 0x20_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x20_2000..=0x20_2FFF => {
                write_word_ram(
                    &mut self.vram_extra,
                    ((a - 0x20_2000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x30_0000..=0x37_FFFF => {
                write_word_ram(
                    &mut self.pixel_data_0,
                    ((a - 0x30_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x38_0000..=0x39_FFFF => {
                self.write_pixel_1(((a - 0x38_0000) >> 1) as usize, data, mem_mask);
            }
            _ => {}
        }
    }
}

struct LemmingsBusView<'a>(&'a mut LemmingsBusState);

impl M68kBus for LemmingsBusView<'_> {
    #[inline]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        let w = self.0.read_m68k_word(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    #[inline]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            self.0.write_m68k_word(a & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(a & !1, u16::from(val), 0x00FF);
        }
    }

    #[inline]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.vblank_irq { 6 } else { 0 }
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.vblank_irq { at } else { u64::MAX }
    }

    #[inline]
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.0.vblank_irq = false;
        }
        None
    }

    #[inline]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    #[inline]
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a < 0x10_0000 || (0x10_0000..=0x10_FFFF).contains(&a)
    }
}

/// Emulated Data East Lemmings arcade board.
pub struct LemmingsDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    bus: LemmingsBusState,
    sprgen: [DecoSpr; 2],
    gfx_spr1: DecodedGfx,
    gfx_spr2: DecodedGfx,
    raw_spr: [Vec<u16>; 2],
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
    frame_number: u64,
}

impl LemmingsDriver {
    fn copy_pixel_bitmap(&mut self, xscroll: i32, x_start: usize, x_end: usize) {
        for sy in 0..(SCREEN_H as usize) {
            let hy = (sy + Y_CLIP_TOP as usize) & 0xFF;
            let row_base = hy << 10;
            for sx in x_start..x_end {
                let src_x = ((sx as i32) - xscroll) as usize & 0x7FF;
                let word = self.bus.pixel_data_0[row_base | (src_x >> 1)];
                let pen = if (src_x & 1) == 0 { (word >> 8) & 0xF } else { word & 0xF };
                if pen != 0 {
                    let color = self.bus.palette.palette.get(0x100 | usize::from(pen));
                    self.screen.set_pixel(sx as u32, sy as u32, color);
                }
            }
        }
    }

    fn draw_vram_tilemap(&mut self) {
        for sy in 0..(SCREEN_H as usize) {
            let hy = (sy + Y_CLIP_TOP as usize) & 0xFF;
            let row = (hy >> 3) & 31;
            let py = hy & 7;
            for sx in 0..(SCREEN_W as usize) {
                let col = (sx >> 3) & 63;
                let px = sx & 7;
                let vram_word = self.bus.vram_data[col * 32 + row];
                let tile = usize::from(vram_word & 0x7FF);
                let colour = usize::from((vram_word >> 12) & 0xF);
                let pen = self.bus.vram_buffer[tile * 64 + py * 8 + px];
                if pen != 0 {
                    let color = self.bus.palette.palette.get((colour << 4) | usize::from(pen));
                    self.screen.set_pixel(sx as u32, sy as u32, color);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;

        // Sprites are always flipped relative to the pixel/tilemap layers (lemmings.cpp).
        self.sprgen[0].flip_screen = true;
        self.sprgen[1].flip_screen = true;
        self.sprgen[0].draw_to_raw_bitmap(
            &mut self.raw_spr[0],
            w,
            h,
            &self.gfx_spr2,
            &self.bus.sprite_triple_buf[1],
            self.frame_number,
            Y_CLIP_TOP,
        );
        self.sprgen[1].draw_to_raw_bitmap(
            &mut self.raw_spr[1],
            w,
            h,
            &self.gfx_spr1,
            &self.bus.sprite_triple_buf[0],
            self.frame_number,
            Y_CLIP_TOP,
        );

        self.screen.clear([0, 0, 0, 0xFF]);

        self.sprgen[0].copy_sprite_bitmap(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.raw_spr[0],
            0x0800,
            0x0800,
            0x300,
            0xFF,
            0xFF,
        );

        let x1 = -i32::from(self.bus.control_data[0]);
        let x0 = -i32::from(self.bus.control_data[2]);
        if (self.bus.control_data[6] & 2) == 0 {
            self.copy_pixel_bitmap(x1, 0, w);
        } else {
            self.copy_pixel_bitmap(x0, 0, 160);
            self.copy_pixel_bitmap(x1, 160, w);
        }

        self.sprgen[1].copy_sprite_bitmap(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.raw_spr[1],
            0x0800,
            0x0800,
            0x200,
            0xFF,
            0xFF,
        );
        self.sprgen[0].copy_sprite_bitmap(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.raw_spr[0],
            0x0000,
            0x0800,
            0x300,
            0xFF,
            0xFF,
        );

        self.draw_vram_tilemap();

        self.sprgen[1].copy_sprite_bitmap(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.raw_spr[1],
            0x0000,
            0x0800,
            0x200,
            0xFF,
            0xFF,
        );
    }
}

impl ArcadeDriver for LemmingsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 14 MHz + MC6809E @ 1.34 MHz + YM2151 + OKI6295 + DECO146 + Dual DECO52 + Pixel VRAM"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        self.bus.trackballs[0].update(input, 0, false);
        self.bus.trackballs[1].update(input, 1, false);

        // 60 Hz frames start at VBLANK, which lasts 529 us (`lemmings.cpp`): its rising edge latches
        // the sprite lists and raises `irq6_line_hold`, after the picture of the frame before is
        // drawn; neither at power on.
        let (start, span) =
            frame_grid(self.cpu.cycles(), MAIN_CLOCK_HZ, self.cpu_speed_percent, 60, 1);
        let vblank = vblank_span(span, 529, 60, 1);

        self.bus.in_vblank = true;
        if start >= 0 {
            self.bus.sprite_triple_buf[0].copy_from_slice(&self.bus.spriteram_buf[0]);
            self.bus.sprite_triple_buf[1].copy_from_slice(&self.bus.spriteram_buf[1]);
            self.bus.vblank_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        self.cpu.run(&mut LemmingsBusView(&mut self.bus), (start + vblank).max(0) as u64);
        self.bus.in_vblank = false;
        self.cpu.run(&mut LemmingsBusView(&mut self.bus), (start + span) as u64);

        if render_video {
            self.render_frame();
        }

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        self.mixer.begin_frame(stereo_frames);
        self.bus.audio.step_frame(render_audio, &mut self.mixer);
        self.mixer.finish_frame(false);
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.bus.work_ram.fill(0);
        self.bus.spriteram[0].fill(0);
        self.bus.spriteram[1].fill(0);
        self.bus.spriteram_buf[0].fill(0);
        self.bus.spriteram_buf[1].fill(0);
        self.bus.sprite_triple_buf[0].fill(0);
        self.bus.sprite_triple_buf[1].fill(0);
        self.bus.control_data = [0; 8];
        self.bus.vram_data.fill(0);
        self.bus.vram_extra.fill(0);
        self.bus.pixel_data_0.fill(0);
        self.bus.pixel_data_1.fill(0);
        self.bus.vram_buffer.fill(0);
        self.bus.palette.reset();
        self.bus.prot.reset();
        self.bus.audio.reset();
        self.bus.trackballs[0].reset();
        self.bus.trackballs[1].reset();
        self.bus.vblank_irq = false;
        self.bus.in_vblank = false;
        self.frame_number = 0;
        self.cpu.set_cycles(0);
        self.cpu.reset(&mut LemmingsBusView(&mut self.bus));
        self.mixer.reset();
        self.screen.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        self.bus.free_play = config.free_play;
        let lo = if config.dip_a != 0 { config.dip_a } else { (self.bus.dsw_base & 0xFF) as u8 };
        let hi = if config.dip_b != 0 { config.dip_b } else { (self.bus.dsw_base >> 8) as u8 };
        self.bus.dsw_base = (u16::from(hi) << 8) | u16::from(lo);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LEMM", 1, |io, _| {
            self.cpu.state(io);
            self.bus.work_ram.state(io);
            self.bus.spriteram[0].state(io);
            self.bus.spriteram[1].state(io);
            self.bus.spriteram_buf[0].state(io);
            self.bus.spriteram_buf[1].state(io);
            self.bus.sprite_triple_buf[0].state(io);
            self.bus.sprite_triple_buf[1].state(io);
            self.bus.control_data.state(io);
            self.bus.vram_data.state(io);
            self.bus.vram_extra.state(io);
            self.bus.pixel_data_0.state(io);
            self.bus.pixel_data_1.state(io);
            if io.loading() {
                self.bus.rebuild_vram_buffer();
            }
            self.bus.palette.state(io);
            self.bus.prot.state(io);
            self.bus.audio.state(io);
            self.bus.trackballs[0].state(io);
            self.bus.trackballs[1].state(io);
            self.bus.vblank_irq.state(io);
            self.bus.in_vblank.state(io);
            self.frame_number.state(io);
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.bus.work_ram)
    }
}

/// Instantiates a Data East Lemmings arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = require_region(rom_set, "maincpu")?;
    let audio_rom = require_region(rom_set, "audiocpu")?;
    let sprites1_rom = require_region(rom_set, "sprites1")?;
    let sprites2_rom = require_region(rom_set, "sprites2")?;
    let oki_rom = require_region(rom_set, "oki")?;

    let gfx_spr1 = decode_lemmings_sprites(&sprites1_rom);
    let gfx_spr2 = decode_lemmings_sprites(&sprites2_rom);

    let mut prot = DecoProtChip::new_deco146();
    prot.set_use_magic_read_address_xor(true);

    let mut driver = LemmingsDriver {
        desc: rom_set.desc,
        cpu: M68kCpu::new(),
        bus: LemmingsBusState {
            rom: main_rom,
            work_ram: vec![0u16; 0x8000],
            spriteram: [vec![0u16; 0x400], vec![0u16; 0x400]],
            spriteram_buf: [vec![0u16; 0x400], vec![0u16; 0x400]],
            sprite_triple_buf: [vec![0u16; 0x400], vec![0u16; 0x400]],
            control_data: [0; 8],
            vram_data: vec![0u16; 0x1000],
            vram_extra: vec![0u16; 0x800],
            pixel_data_0: vec![0u16; 0x4_0000],
            pixel_data_1: vec![0u16; 0x1_0000],
            vram_buffer: vec![0u8; 2048 * 64],
            palette: Deco16Palette::new(1024),
            prot,
            audio: LemmingsAudio::new(audio_rom, oki_rom),
            trackballs: [TrackballState::default(), TrackballState::default()],
            vblank_irq: false,
            in_vblank: false,
            input: FrameInput::default(),
            dsw_base: 0xFFFF,
            free_play: config.free_play,
        },
        sprgen: [DecoSpr::new(), DecoSpr::new()],
        gfx_spr1,
        gfx_spr2,
        raw_spr: [
            vec![0u16; (SCREEN_W * SCREEN_H) as usize],
            vec![0u16; (SCREEN_W * SCREEN_H) as usize],
        ],
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        frame_number: 0,
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
