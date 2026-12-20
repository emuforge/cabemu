//! Data East / Mitchell Double Wings (`DEC-22V0` / `DE-102` / `DE-104`) driver.
//!
//! Hardware:
//! - Main CPU: DECO 102 encrypted M68000 at `28 MHz / 2` (`14 MHz`), separate data/opcode decryption
//! - Protection / I/O: DECO 104 (`interleave` address scramble + magic read address XOR)
//! - Sound CPU: Z80 at `32.22 MHz / 9` (`3.58 MHz`)
//! - Sound chips: YM2151 (`3.58 MHz`) + OKIM6295 (`1 MHz`, pin 7 high)
//! - Video: DECO 141 dual playfield (`Deco16Ic`, DECO 56 encrypted GFX) + DECO 52 sprites (`DecoSpr`) +
//!   12-bit `xBGR_444` palette (1024 entries), vertical `Rotate90` CRT
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `dblewing.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoProtChip, DecoScreen, DecoSpr, DecodedGfx, DrawFlags,
    deco56_decrypt_gfx, deco102_decrypt_cpu,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, read_rom_u8, read_rom_u16, read_word_ram, require_region,
    stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Registered driver ID for the `dblewing` board family.
pub const DRIVER_ID: &str = "deco_dblewing";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Double Wings (DE-102 / DE-104)";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 256;
const VIS_TOP: u32 = 8;
const M68K_CLOCK_HZ: u32 = 14_000_000;
const Z80_CLOCK_HZ: u64 = 32_220_000 / 9;
const YM_CLOCK_HZ: u64 = 32_220_000 / 9;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const REFRESH_HZ: f64 = 58.443;

#[inline]
const fn deco146_bitswap_addr(real_address: u32) -> u16 {
    ((real_address & 0x07FF) | (((real_address >> 14) & 0x0F) << 11)) as u16
}

fn decode_tile_8x8(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 16;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let base = tile * 16;
        let dst_base = tile * 64;
        for y in 0..8 {
            let row = base + y * 2;
            let p0 = rom[row];
            let p1 = rom[row + 1];
            let p2 = rom[half_bytes + row];
            let p3 = rom[half_bytes + row + 1];
            let dst_row = dst_base + y * 8;
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + x] = (((p3 >> shift) & 1) << 3)
                    | (((p2 >> shift) & 1) << 2)
                    | (((p1 >> shift) & 1) << 1)
                    | ((p0 >> shift) & 1);
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

fn decode_tile_16x16(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 64;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 64;
        let dst_base = tile * 256;
        for y in 0..16 {
            let dst_row = dst_base + y * 16;
            let row_l = base + 32 + y * 2;
            let lp0 = rom[row_l];
            let lp1 = rom[row_l + 1];
            let lp2 = rom[half_bytes + row_l];
            let lp3 = rom[half_bytes + row_l + 1];
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + x] = (((lp3 >> shift) & 1) << 3)
                    | (((lp2 >> shift) & 1) << 2)
                    | (((lp1 >> shift) & 1) << 1)
                    | ((lp0 >> shift) & 1);
            }
            let row_r = base + y * 2;
            let rp0 = rom[row_r];
            let rp1 = rom[row_r + 1];
            let rp2 = rom[half_bytes + row_r];
            let rp3 = rom[half_bytes + row_r + 1];
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + 8 + x] = (((rp3 >> shift) & 1) << 3)
                    | (((rp2 >> shift) & 1) << 2)
                    | (((rp1 >> shift) & 1) << 1)
                    | ((rp0 >> shift) & 1);
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

struct DblewingAudio {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    oki_rom: Vec<u8>,
    ram: [u8; 0x800],
    ym: Ym2151,
    oki: Oki6295,
    last_sync_cycle: u64,
    ym_accum: u64,
    oki_accum: u64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    render_audio: bool,
    mixer: AudioMixer,
}

impl DblewingAudio {
    fn new(rom: Vec<u8>, oki_rom: Vec<u8>) -> Self {
        Self {
            cpu: crate::z80::power_on(),
            rom,
            oki_rom,
            ram: [0; 0x800],
            ym: Ym2151::new(),
            oki: Oki6295::new(true),
            last_sync_cycle: 0,
            ym_accum: 0,
            oki_accum: 0,
            ym_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(512),
            render_audio: true,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.ym.reset();
        self.oki.reset();
        self.last_sync_cycle = self.cpu.cycles();
        self.ym_accum = 0;
        self.oki_accum = 0;
        self.mixer.reset();
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.ym_buf.clear();
        self.oki_buf.clear();
    }

    fn run_until(&mut self, target: u64, deco104: &mut DecoProtChip) {
        let mut cpu = core::mem::replace(&mut self.cpu, crate::z80::power_on());
        {
            let mut bus = DblewingZ80Bus { audio: self, deco104 };
            cpu.run(&mut bus, target);
            bus.sync_to(cpu.cycles());
        }
        self.cpu = cpu;
    }

    fn finish_frame(&mut self) {
        let frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        self.mixer.begin_frame(frames);
        if self.render_audio {
            if !self.ym_buf.is_empty() {
                self.mixer.mix_resampled_sum(&self.ym_buf, route(1.0, YM2151));
            }
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }
}

impl Stateful for DblewingAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DBWA", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.ram);
            self.ym.state(io);
            self.oki.state(io);
            self.last_sync_cycle.state(io);
            self.ym_accum.state(io);
            self.oki_accum.state(io);
            self.mixer.state(io);
        });
    }
}

struct DblewingZ80Bus<'a> {
    audio: &'a mut DblewingAudio,
    deco104: &'a mut DecoProtChip,
}

impl DblewingZ80Bus<'_> {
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

impl Z80Bus for DblewingZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.audio.ram[usize::from(address - 0x8000)],
            0xA000..=0xA001 => {
                self.sync_to(at);
                self.audio.ym.read_status()
            }
            0xB000 | 0xF000 => {
                self.sync_to(at);
                self.audio.oki.read_status()
            }
            0xC000 => self.deco104.read_soundlatch(),
            0xD000 => {
                // Bit 0: IRQ type (0 = soundlatch pending, 1 = YM2151)
                if self.deco104.soundlatch_pending() { 0 } else { 1 }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x87FF => self.audio.ram[usize::from(address - 0x8000)] = value,
            0xA000..=0xA001 => {
                self.sync_to(at);
                self.audio.ym.write_port((address & 1) as u8, value);
            }
            0xB000 | 0xF000 => {
                self.sync_to(at);
                self.audio.oki.write(value, &self.audio.oki_rom);
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if self.audio.rom.is_empty() {
            0xFF
        } else {
            self.audio.rom[usize::from(port) % self.audio.rom.len()]
        }
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_to(at);
        self.deco104.soundlatch_pending() || self.audio.ym.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.sync_to(at);
        if self.deco104.soundlatch_pending() || self.audio.ym.irq() {
            at
        } else {
            at.saturating_add(256)
        }
    }
}

struct DblewingBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_data_rom: Vec<u8>,
    main_opcode_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u16>,
    rowscroll0: Vec<u16>,
    rowscroll1: Vec<u16>,
    ram_284: u16,
    ram_288: u16,
    tilegen: Deco16Ic,
    sprgen: DecoSpr,
    deco104: DecoProtChip,
    palette: Deco16Palette,
    gfx_8x8: DecodedGfx,
    gfx_16x16: DecodedGfx,
    gfx_spr: DecodedGfx,
    audio: DblewingAudio,
    screen: DecoScreen,
    vblank_irq: bool,
    in_vblank: bool,
    frame_number: u64,
}

impl DblewingBoard {
    fn build_inputs(&self, input: &FrameInput) -> (u16, u16, u16) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut inputs = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            inputs &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            inputs &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            inputs &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            inputs &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            inputs &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            inputs &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            inputs &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            inputs &= !0x0080;
        }
        if p2.has(ArcadePad::UP) {
            inputs &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            inputs &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            inputs &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            inputs &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            inputs &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            inputs &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            inputs &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            inputs &= !0x8000;
        }

        let mut system = 0xFFF7u16;
        if p1.has(ArcadePad::COIN) {
            system &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            system &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            system &= !0x0004;
        }
        if self.in_vblank {
            system |= 0x0008;
        }

        let mut dsw_lo = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        let mut dsw_hi = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0x7F // Demo Sounds ON (bit 15 = 0), Normal difficulty, 3 lives
        };

        if self.config.region == Region::Japan {
            dsw_lo |= 0x80;
        }
        if self.config.difficulty != Difficulty::Default {
            let bits: u8 = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x08,
                Difficulty::Normal => 0x0C,
                Difficulty::Hard => 0x04,
                Difficulty::Hardest => 0x00,
                Difficulty::Default => 0x0C,
            };
            dsw_hi = (dsw_hi & !0x0C) | bits;
        }

        let dsw = (u16::from(dsw_hi) << 8) | u16::from(dsw_lo);
        (inputs, system, dsw)
    }

    fn render_frame(&mut self) {
        let flip = self.tilegen.flip_screen();
        self.sprgen.flip_screen = flip;
        self.screen.clear(self.palette.palette.get(0));

        let bank0 = (u32::from(self.tilegen.layers[0].bankval) & 0x70) << 8;
        let bank1 = (u32::from(self.tilegen.layers[1].bankval) & 0x70) << 8;
        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};

        self.tilegen.draw_playfield(
            1,
            &mut self.screen,
            &self.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.rowscroll1),
            bank1,
            VIS_TOP as i32,
            DrawFlags::TRANSPARENT,
            2,
            0xFF,
            no_cb,
        );
        self.tilegen.draw_playfield(
            0,
            &mut self.screen,
            &self.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.rowscroll0),
            bank0,
            VIS_TOP as i32,
            DrawFlags::TRANSPARENT,
            4,
            0xFF,
            no_cb,
        );
        self.sprgen.draw_sprites(
            &mut self.screen,
            &self.palette.palette,
            &self.gfx_spr,
            &self.spriteram,
            self.frame_number,
            VIS_TOP as i32,
            0x200,
            |word2, _| (word2 >> 9) & 0x1F,
            Some(|_: u16, _: bool| 0u8),
        );
    }
}

struct DblewingBus<'a> {
    board: &'a mut DblewingBoard,
    inputs: u16,
    system: u16,
    dsw: u16,
}

impl DblewingBus<'_> {
    fn read_w(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE => read_rom_u16(&self.board.main_data_rom, a as usize),
            0x100000..=0x100FFE => self.board.tilegen.vram_r(0, ((a - 0x100000) >> 1) as usize),
            0x102000..=0x102FFE => self.board.tilegen.vram_r(1, ((a - 0x102000) >> 1) as usize),
            0x104000..=0x104FFE => {
                read_word_ram(&self.board.rowscroll0, ((a - 0x104000) >> 1) as usize)
            }
            0x106000..=0x106FFE => {
                read_word_ram(&self.board.rowscroll1, ((a - 0x106000) >> 1) as usize)
            }
            0x280000..=0x283FFE => {
                let addr = deco146_bitswap_addr(a - 0x280000);
                let (val, _) =
                    self.board.deco104.read_data(addr, self.inputs, self.system, self.dsw);
                val
            }
            0x284000 => self.board.ram_284,
            0x288000 => self.board.ram_288,
            0x28C000..=0x28C00E => self.board.tilegen.control_r(((a - 0x28C000) >> 1) as usize),
            0x300000..=0x3007FE => {
                read_word_ram(&self.board.spriteram, ((a - 0x300000) >> 1) as usize)
            }
            0x320000..=0x3207FE => self.board.palette.read_lo(((a - 0x320000) >> 1) as usize),
            0xFF0000..=0xFFFFFE => {
                let off = (a & 0x3FFE) as usize;
                u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
            }
            _ => 0xFFFF,
        }
    }

    fn write_w(&mut self, a: u32, val: u16, mask: u16) {
        match a {
            0x100000..=0x100FFE => {
                self.board.tilegen.vram_w(0, ((a - 0x100000) >> 1) as usize, val, mask);
            }
            0x102000..=0x102FFE => {
                self.board.tilegen.vram_w(1, ((a - 0x102000) >> 1) as usize, val, mask);
            }
            0x104000..=0x104FFE => {
                write_word_ram(
                    &mut self.board.rowscroll0,
                    ((a - 0x104000) >> 1) as usize,
                    val,
                    mask,
                );
            }
            0x106000..=0x106FFE => {
                write_word_ram(
                    &mut self.board.rowscroll1,
                    ((a - 0x106000) >> 1) as usize,
                    val,
                    mask,
                );
            }
            0x280000..=0x283FFE => {
                let addr = deco146_bitswap_addr(a - 0x280000);
                let _ = self.board.deco104.write_data(addr, val, mask);
            }
            0x284000 => {
                self.board.ram_284 = (self.board.ram_284 & !mask) | (val & mask);
            }
            0x288000 => {
                self.board.ram_288 = (self.board.ram_288 & !mask) | (val & mask);
            }
            0x28C000..=0x28C00E => {
                self.board.tilegen.control_w(((a - 0x28C000) >> 1) as usize, val, mask);
            }
            0x300000..=0x3007FE => {
                write_word_ram(
                    &mut self.board.spriteram,
                    ((a - 0x300000) >> 1) as usize,
                    val,
                    mask,
                );
            }
            0x320000..=0x3207FE => {
                self.board.palette.write_xbgr444(((a - 0x320000) >> 1) as usize, val, mask);
            }
            0xFF0000..=0xFFFFFE => {
                let off = (a & 0x3FFE) as usize;
                if (mask & 0xFF00) != 0 {
                    self.board.work_ram[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            _ => {}
        }
    }
}

impl M68kBus for DblewingBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        if a < 0x080000 {
            return read_rom_u8(&self.board.main_data_rom, a as usize);
        }
        let w = self.read_w(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn fetch_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        if a < 0x080000 {
            return read_rom_u8(&self.board.main_opcode_rom, a as usize);
        }
        self.read_byte(addr, at)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_w(addr & 0xFF_FFFE)
    }

    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        if a < 0x080000 {
            return read_rom_u16(&self.board.main_opcode_rom, a as usize);
        }
        self.read_word(addr, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.write_w(a & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_w(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_w(addr & 0xFF_FFFE, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.vblank_irq { 6 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.vblank_irq { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.board.vblank_irq = false;
        }
        None
    }
}

impl ArcadeDriver for DblewingBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Data East DEC-22V0: DECO102 14MHz + DECO104 + Z80 3.58MHz + YM2151 + OKI6295".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        // 58.443 Hz frames start at VBLANK, which lasts 2500 us (`dblewing.cpp`), with the vblank
        // interrupt; none at power on.
        let (start, span) = frame_grid(
            self.main_cpu.cycles(),
            M68K_CLOCK_HZ,
            self.config.cpu_speed_percent,
            58443,
            1000,
        );
        let vblank = vblank_span(span, 2500, 58443, 1000);
        let lines = i64::from(TOTAL_SCANLINES);
        let (z80_start, z80_span) =
            frame_grid(self.audio.cpu.cycles(), Z80_CLOCK_HZ as u32, 100, 58_443, 1_000);

        self.audio.begin_frame(render_audio);

        for line in 0..TOTAL_SCANLINES {
            let l = i64::from(line);
            self.in_vblank = span * l / lines < vblank;
            if line == 0 && start >= 0 {
                self.vblank_irq = true;
                self.main_cpu.invalidate_irq_cache();
            }
            let (inputs, system, dsw) = self.build_inputs(input);
            let m68k_target = (start + span * (l + 1) / lines) as u64;
            let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = DblewingBus { board: self, inputs, system, dsw };
                cpu.run(&mut bus, m68k_target);
            }
            self.main_cpu = cpu;

            let z80_target = (z80_start + z80_span * (l + 1) / lines) as u64;
            self.audio.run_until(z80_target, &mut self.deco104);
        }

        if render_video {
            self.render_frame();
        }
        self.audio.finish_frame();
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.rowscroll0.fill(0);
        self.rowscroll1.fill(0);
        self.ram_284 = 0;
        self.ram_288 = 0;
        self.tilegen.reset();
        self.sprgen.reset();
        self.deco104.reset();
        self.palette.reset();
        self.audio.reset();
        self.vblank_irq = false;
        self.in_vblank = false;
        self.frame_number = 0;

        let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = DblewingBus { board: self, inputs: 0xFFFF, system: 0xFFF7, dsw: 0x7FFF };
            cpu.reset(&mut bus);
        }
        self.main_cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DDBW", 1, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.work_ram);
            self.spriteram.state(io);
            self.rowscroll0.state(io);
            self.rowscroll1.state(io);
            self.ram_284.state(io);
            self.ram_288.state(io);
            self.tilegen.state(io);
            self.sprgen.state(io);
            self.deco104.state(io);
            self.palette.state(io);
            if io.loading() {
                self.palette.refresh_all_xbgr444();
            }
            self.audio.state(io);
            self.vblank_irq.state(io);
            self.in_vblank.state(io);
            self.frame_number.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Instantiates a `dblewing` board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let raw_main = require_region(rom_set, "maincpu")?;
    let audio_rom = require_region(rom_set, "audiocpu")?;
    let mut tiles_rom = require_region(rom_set, "tiles")?;
    let sprites_rom = require_region(rom_set, "sprites")?;
    let mut oki_rom = require_region(rom_set, "oki")?;

    // Mirror lower 128 KiB into upper 128 KiB (matches ROM_RELOAD(0x020000, 0x020000)).
    if oki_rom.len() >= 0x40000 {
        let lower = oki_rom[0..0x20000].to_vec();
        oki_rom[0x20000..0x40000].copy_from_slice(&lower);
    }

    deco56_decrypt_gfx(&mut tiles_rom);
    let (main_data_rom, main_opcode_rom) = deco102_decrypt_cpu(&raw_main, 0x399D, 0x25, 0x3D);

    let gfx_8x8 = decode_tile_8x8(&tiles_rom);
    let gfx_16x16 = decode_tile_16x16(&tiles_rom);
    let gfx_spr = decode_tile_16x16(&sprites_rom);

    let mut deco104 = DecoProtChip::new_deco104();
    deco104.set_interface_scramble_interleave();
    deco104.set_use_magic_read_address_xor(true);

    let mut board = DblewingBoard {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M68kCpu::new(),
        main_data_rom,
        main_opcode_rom,
        work_ram: vec![0u8; 0x4000],
        spriteram: vec![0u16; 0x400],
        rowscroll0: vec![0u16; 0x800],
        rowscroll1: vec![0u16; 0x800],
        ram_284: 0,
        ram_288: 0,
        tilegen: Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x10),
        sprgen: DecoSpr::new(),
        deco104,
        palette: Deco16Palette::new(1024),
        gfx_8x8,
        gfx_16x16,
        gfx_spr,
        audio: DblewingAudio::new(audio_rom, oki_rom),
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        vblank_irq: false,
        in_vblank: false,
        frame_number: 0,
    };
    board.reset();
    Ok(Box::new(board))
}
