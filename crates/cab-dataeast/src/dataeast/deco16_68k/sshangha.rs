//! Hot-B / Data East Super Shanghai Dragon's Eye (`HB-PCB-A5`) driver.
//!
//! Hardware:
//! - Main CPU: M68000 at `16 MHz`
//! - Protection / I/O: DECO 146 (original sets) or direct I/O decode (`sshanghab` bootleg)
//! - Sound CPU: Z80 at `4 MHz`, communicating via 8 words of shared sound RAM
//! - Sound chips: YM2203 (`4 MHz`, IRQ -> Z80 INT) + OKIM6295 (`2 MHz`, pin 7 low)
//! - Video: DECO 55 dual playfield (`Deco16Ic` with optional 4bpp+4bpp=8bpp combine mode) +
//!   2x DECO 52/71 sprite generators (`DecoSpr`) + 24-bit `xBGR_888` palette (1024 entries)
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `sshangha.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoProtChip, DecoScreen, DecoSpr, DecodedGfx, DrawFlags,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, optional_region, read_rom_u8, read_rom_u16, read_word_ram,
    require_region, stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Registered driver ID for the `sshangha` board family.
pub const DRIVER_ID: &str = "deco_sshangha";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Hot-B / Data East Super Shanghai Dragon's Eye";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 256;
const VIS_TOP: u32 = 8;
const M68K_CLOCK_HZ: u32 = 16_000_000;
const Z80_CLOCK_HZ: u64 = 4_000_000;
const YM_CLOCK_HZ: u64 = 4_000_000;
const OKI_CLOCK_HZ: u64 = 2_000_000;
const REFRESH_HZ: f64 = 60.0;

#[inline]
const fn deco146_bitswap_addr(real_address: u32) -> u16 {
    ((real_address & 0x07FF) | (((real_address >> 14) & 0x0F) << 11)) as u16
}

/// Decodes `sshangha` 8x8 4bpp tiles with planes `[8, 0, half + 8, half + 0]`.
fn decode_sshangha_8x8(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 16;
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let base = tile * 16;
        let dst_base = tile * 64;
        for y in 0..8 {
            let row = base + y * 2;
            let p3 = rom[row + 1];
            let p2 = rom[row];
            let p1 = rom[half_bytes + row + 1];
            let p0 = rom[half_bytes + row];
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

/// Decodes `sshangha` 16x16 4bpp tiles/sprites with planes `[8, 0, half + 8, half + 0]`
/// and X offsets `[256..263, 0..7]`.
fn decode_sshangha_16x16(rom: &[u8]) -> DecodedGfx {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 64;
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * 64;
        let dst_base = tile * 256;
        for y in 0..16 {
            let dst_row = dst_base + y * 16;
            let row_l = base + 32 + y * 2;
            let lp3 = rom[row_l + 1];
            let lp2 = rom[row_l];
            let lp1 = rom[half_bytes + row_l + 1];
            let lp0 = rom[half_bytes + row_l];
            for x in 0..8 {
                let shift = 7 - x;
                pixels[dst_row + x] = (((lp3 >> shift) & 1) << 3)
                    | (((lp2 >> shift) & 1) << 2)
                    | (((lp1 >> shift) & 1) << 1)
                    | ((lp0 >> shift) & 1);
            }
            let row_r = base + y * 2;
            let rp3 = rom[row_r + 1];
            let rp2 = rom[row_r];
            let rp1 = rom[half_bytes + row_r + 1];
            let rp0 = rom[half_bytes + row_r];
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

struct SshanghaAudio {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    oki_rom: Vec<u8>,
    ram: [u8; 0x7F8],
    ym: Ym2203,
    oki: Oki6295,
    last_sync_cycle: u64,
    ym_accum: u64,
    oki_accum: u64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    render_audio: bool,
    mixer: AudioMixer,
}

impl SshanghaAudio {
    fn new(rom: Vec<u8>, oki_rom: Vec<u8>) -> Self {
        Self {
            cpu: crate::z80::power_on(),
            rom,
            oki_rom,
            ram: [0; 0x7F8],
            ym: Ym2203::new(),
            oki: Oki6295::new(false), // PIN7_LOW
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

    fn run_until(&mut self, target: u64, shared: &mut [u16; 8]) {
        let mut cpu = core::mem::replace(&mut self.cpu, crate::z80::power_on());
        {
            let mut bus = SshanghaZ80Bus { audio: self, shared };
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
                self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            }
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(0.27, MSM6295));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }
}

impl Stateful for SshanghaAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SSHA", 1, |io, _| {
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

struct SshanghaZ80Bus<'a> {
    audio: &'a mut SshanghaAudio,
    shared: &'a mut [u16; 8],
}

impl SshanghaZ80Bus<'_> {
    fn sync_to(&mut self, at: u64) {
        if at <= self.audio.last_sync_cycle {
            return;
        }
        let dt = at - self.audio.last_sync_cycle;
        self.audio.last_sync_cycle = at;

        self.audio.ym_accum = self.audio.ym_accum.saturating_add(dt.saturating_mul(YM_CLOCK_HZ));
        let ym_step = Z80_CLOCK_HZ * u64::from(self.audio.ym.clocks_per_sample().max(1));
        while self.audio.ym_accum >= ym_step {
            self.audio.ym_accum -= ym_step;
            if self.audio.render_audio {
                let s = half(
                    self.audio
                        .ym
                        .step_sample_mixed(route(0.33, YM2203_FM), route(0.33, YM2203_SSG)),
                );
                self.audio.ym_buf.push(s);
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

impl Z80Bus for SshanghaZ80Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC001 => {
                self.sync_to(at);
                self.audio.ym.read_port((address & 1) as u8)
            }
            0xC200..=0xC201 => {
                self.sync_to(at);
                self.audio.oki.read_status()
            }
            0xF800..=0xF807 => (self.shared[usize::from(address - 0xF800)] & 0xFF) as u8,
            0xF808..=0xFFFF => self.audio.ram[usize::from(address - 0xF808)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xC001 => {
                self.sync_to(at);
                self.audio.ym.write_port((address & 1) as u8, value);
            }
            0xC200..=0xC201 => {
                self.sync_to(at);
                self.audio.oki.write(value, &self.audio.oki_rom);
            }
            0xF800..=0xF807 => {
                self.shared[usize::from(address - 0xF800)] = u16::from(value);
            }
            0xF808..=0xFFFF => self.audio.ram[usize::from(address - 0xF808)] = value,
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

struct SshanghaBoard {
    desc: &'static RomSetDesc,
    is_bootleg: bool,
    config: DriverConfig,
    main_cpu: M68kCpu,
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    extra_vram: Vec<u8>,
    unused_pal_ram: Vec<u8>,
    bootleg_spr_buf: Vec<u8>,
    bootleg_hi_ram: Vec<u8>,
    sound_shared_ram: [u16; 8],
    spriteram0: Vec<u16>,
    spriteram1: Vec<u16>,
    rowscroll0: Vec<u16>,
    rowscroll1: Vec<u16>,
    video_control: u16,
    tilegen: Deco16Ic,
    sprgen0: DecoSpr,
    sprgen1: DecoSpr,
    spr_raw0: Vec<u16>,
    spr_raw1: Vec<u16>,
    deco146: DecoProtChip,
    palette: Deco16Palette,
    gfx_8x8: DecodedGfx,
    gfx_16x16: DecodedGfx,
    gfx_spr1: DecodedGfx,
    gfx_spr2: DecodedGfx,
    audio: SshanghaAudio,
    screen: DecoScreen,
    vblank_irq: bool,
    in_vblank: bool,
    frame_number: u64,
}

impl SshanghaBoard {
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
        if p1.has(ArcadePad::SERVICE) {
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
            0xFF
        };

        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw_lo &= !0x20;
        }
        if self.config.difficulty != Difficulty::Default {
            let bits: u8 = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x40,
                Difficulty::Normal => 0xC0,
                Difficulty::Hard => 0x80,
                Difficulty::Hardest => 0x00,
                Difficulty::Default => 0xC0,
            };
            dsw_hi = (dsw_hi & !0xC0) | bits;
        }

        let dsw = (u16::from(dsw_hi) << 8) | u16::from(dsw_lo);
        (inputs, system, dsw)
    }

    fn render_frame(&mut self) {
        let combine_tilemaps = (self.video_control & 4) == 0;
        let flip = self.tilegen.flip_screen();
        self.sprgen0.flip_screen = !flip;
        self.sprgen1.flip_screen = !flip;

        self.sprgen0.draw_to_raw_bitmap(
            &mut self.spr_raw0,
            SCREEN_W as usize,
            SCREEN_H as usize,
            &self.gfx_spr1,
            &self.spriteram0,
            self.frame_number,
            VIS_TOP as i32,
        );
        self.sprgen1.draw_to_raw_bitmap(
            &mut self.spr_raw1,
            SCREEN_W as usize,
            SCREEN_H as usize,
            &self.gfx_spr2,
            &self.spriteram1,
            self.frame_number,
            VIS_TOP as i32,
        );

        self.screen.clear([0, 0, 0, 255]);

        let bank0 = (u32::from(self.tilegen.layers[0].bankval) & !0x0F) << 8;
        let bank1 = (u32::from(self.tilegen.layers[1].bankval) & !0x0F) << 8;
        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};

        if combine_tilemaps {
            self.tilegen.draw_combine_12(
                &mut self.screen,
                &self.palette.palette,
                &self.gfx_16x16,
                Some(&self.rowscroll0),
                bank0,
                bank1,
                VIS_TOP as i32,
                false,
                0,
                0xFF,
                no_cb,
                |p, p2| (p2 & 0x300) ^ (((p & 0x10) << 5) | (p & 0x0F) | ((p2 & 0x0F) << 4)),
            );
        } else {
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
                0,
                0xFF,
                no_cb,
            );
        }

        // Low + high pri spr0 (below spr1 and PF1)
        self.sprgen0.copy_sprite_bitmap(
            &mut self.screen,
            &self.palette.palette,
            &self.spr_raw0,
            0x000,
            0x000,
            0x200,
            0x0FF,
            0xFF,
        );
        // Low pri spr1 (below PF1)
        self.sprgen1.copy_sprite_bitmap(
            &mut self.screen,
            &self.palette.palette,
            &self.spr_raw1,
            0x200,
            0x200,
            0x000,
            0x0FF,
            0xFF,
        );

        if !combine_tilemaps {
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
                0,
                0xFF,
                no_cb,
            );
        }

        // High pri spr1 (above PF1)
        self.sprgen1.copy_sprite_bitmap(
            &mut self.screen,
            &self.palette.palette,
            &self.spr_raw1,
            0x000,
            0x200,
            0x000,
            0x0FF,
            0xFF,
        );
    }
}

struct SshanghaBus<'a> {
    board: &'a mut SshanghaBoard,
    inputs: u16,
    system: u16,
    dsw: u16,
}

impl SshanghaBus<'_> {
    fn read_w(&mut self, raw_addr: u32) -> u16 {
        let a = if self.board.is_bootleg { raw_addr & 0xFF_FFFE } else { raw_addr & 0x3F_FFFE };
        if self.board.is_bootleg {
            match a {
                0x000000..=0x03FFFE => read_rom_u16(&self.board.main_rom, a as usize),
                0x084000..=0x0847FE => match (a - 0x084000) >> 1 {
                    0x028 => self.inputs,
                    0x3B5 => self.system,
                    0x056 => self.dsw,
                    _ => 0,
                },
                0x101000..=0x10100E => self.board.sound_shared_ram[((a - 0x101000) >> 1) as usize],
                0x200000..=0x201FFE => self.board.tilegen.vram_r(0, ((a - 0x200000) >> 1) as usize),
                0x202000..=0x203FFE => self.board.tilegen.vram_r(1, ((a - 0x202000) >> 1) as usize),
                0x204000..=0x2047FE => {
                    read_word_ram(&self.board.rowscroll0, ((a - 0x204000) >> 1) as usize)
                }
                0x206000..=0x2067FE => {
                    read_word_ram(&self.board.rowscroll1, ((a - 0x206000) >> 1) as usize)
                }
                0x206800..=0x207FFE => {
                    let off = (a - 0x206800) as usize;
                    u16::from_be_bytes([self.board.extra_vram[off], self.board.extra_vram[off + 1]])
                }
                0x300000..=0x30000E => self.board.tilegen.control_r(((a - 0x300000) >> 1) as usize),
                0x320006 => 0xFFFF,
                0x340000..=0x340FFE => {
                    let off = (a - 0x340000) as usize;
                    u16::from_be_bytes([
                        self.board.bootleg_spr_buf[off],
                        self.board.bootleg_spr_buf[off + 1],
                    ])
                }
                0x380000..=0x380FFE => {
                    self.board.palette.read_32_half(((a - 0x380000) >> 1) as usize, true)
                }
                0x381000..=0x383FFE => {
                    let off = (a - 0x381000) as usize;
                    u16::from_be_bytes([
                        self.board.unused_pal_ram[off],
                        self.board.unused_pal_ram[off + 1],
                    ])
                }
                0x3C0000..=0x3C07FE => {
                    read_word_ram(&self.board.spriteram0, ((a - 0x3C0000) >> 1) as usize)
                }
                0x3C0800..=0x3C0FFE => {
                    read_word_ram(&self.board.spriteram1, ((a - 0x3C0800) >> 1) as usize)
                }
                0xFEC000..=0xFF3FFE => {
                    let off = (a - 0xFEC000) as usize;
                    u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
                }
                0xFF4000..=0xFF47FE => {
                    let off = (a - 0xFF4000) as usize;
                    u16::from_be_bytes([
                        self.board.bootleg_hi_ram[off],
                        self.board.bootleg_hi_ram[off + 1],
                    ])
                }
                _ => 0xFFFF,
            }
        } else {
            match a {
                0x000000..=0x03FFFE => read_rom_u16(&self.board.main_rom, a as usize),
                0x100000..=0x10000E => self.board.sound_shared_ram[((a - 0x100000) >> 1) as usize],
                0x200000..=0x201FFE => self.board.tilegen.vram_r(0, ((a - 0x200000) >> 1) as usize),
                0x202000..=0x203FFE => self.board.tilegen.vram_r(1, ((a - 0x202000) >> 1) as usize),
                0x204000..=0x2047FE => {
                    read_word_ram(&self.board.rowscroll0, ((a - 0x204000) >> 1) as usize)
                }
                0x206000..=0x2067FE => {
                    read_word_ram(&self.board.rowscroll1, ((a - 0x206000) >> 1) as usize)
                }
                0x206800..=0x207FFE => {
                    let off = (a - 0x206800) as usize;
                    u16::from_be_bytes([self.board.extra_vram[off], self.board.extra_vram[off + 1]])
                }
                0x300000..=0x30000E => self.board.tilegen.control_r(((a - 0x300000) >> 1) as usize),
                0x320006 => 0xFFFF,
                0x340000..=0x340FFE => {
                    read_word_ram(&self.board.spriteram1, (((a - 0x340000) & 0x7FE) >> 1) as usize)
                }
                0x350000 | 0x370000 => 0xFFFF, // deco_71_r (sprite DMA complete)
                0x360000..=0x360FFE => {
                    read_word_ram(&self.board.spriteram0, (((a - 0x360000) & 0x7FE) >> 1) as usize)
                }
                0x380000..=0x380FFE => {
                    self.board.palette.read_32_half(((a - 0x380000) >> 1) as usize, true)
                }
                0x381000..=0x383FFE => {
                    let off = (a - 0x381000) as usize;
                    u16::from_be_bytes([
                        self.board.unused_pal_ram[off],
                        self.board.unused_pal_ram[off + 1],
                    ])
                }
                0x3E0000..=0x3E3FFE | 0x3F4000..=0x3F7FFE => {
                    let addr = deco146_bitswap_addr(a);
                    let (val, _) =
                        self.board.deco146.read_data(addr, self.inputs, self.system, self.dsw);
                    val
                }
                0x3EC000..=0x3F3FFE => {
                    let off = (a - 0x3EC000) as usize;
                    u16::from_be_bytes([self.board.work_ram[off], self.board.work_ram[off + 1]])
                }
                _ => 0xFFFF,
            }
        }
    }

    fn write_w(&mut self, raw_addr: u32, val: u16, mask: u16) {
        let a = if self.board.is_bootleg { raw_addr & 0xFF_FFFE } else { raw_addr & 0x3F_FFFE };
        if self.board.is_bootleg {
            match a {
                0x101000..=0x10100E => {
                    let idx = ((a - 0x101000) >> 1) as usize;
                    self.board.sound_shared_ram[idx] =
                        (self.board.sound_shared_ram[idx] & !mask) | (val & mask);
                }
                0x200000..=0x201FFE => {
                    self.board.tilegen.vram_w(0, ((a - 0x200000) >> 1) as usize, val, mask);
                }
                0x202000..=0x203FFE => {
                    self.board.tilegen.vram_w(1, ((a - 0x202000) >> 1) as usize, val, mask);
                }
                0x204000..=0x2047FE => {
                    write_word_ram(
                        &mut self.board.rowscroll0,
                        ((a - 0x204000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x206000..=0x2067FE => {
                    write_word_ram(
                        &mut self.board.rowscroll1,
                        ((a - 0x206000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x206800..=0x207FFE => {
                    let off = (a - 0x206800) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.extra_vram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.extra_vram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x300000..=0x30000E => {
                    self.board.tilegen.control_w(((a - 0x300000) >> 1) as usize, val, mask);
                }
                0x320000 => {
                    self.board.video_control = (self.board.video_control & !mask) | (val & mask);
                }
                0x340000..=0x340FFE => {
                    let off = (a - 0x340000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.bootleg_spr_buf[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.bootleg_spr_buf[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x380000..=0x380FFE => {
                    self.board.palette.write_32_half(
                        ((a - 0x380000) >> 1) as usize,
                        val,
                        mask,
                        true,
                    );
                }
                0x381000..=0x383FFE => {
                    let off = (a - 0x381000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.unused_pal_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.unused_pal_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x3C0000..=0x3C07FE => {
                    write_word_ram(
                        &mut self.board.spriteram0,
                        ((a - 0x3C0000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x3C0800..=0x3C0FFE => {
                    write_word_ram(
                        &mut self.board.spriteram1,
                        ((a - 0x3C0800) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0xFEC000..=0xFF3FFE => {
                    let off = (a - 0xFEC000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.work_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.work_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0xFF4000..=0xFF47FE => {
                    let off = (a - 0xFF4000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.bootleg_hi_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.bootleg_hi_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                _ => {}
            }
        } else {
            match a {
                0x100000..=0x10000E => {
                    let idx = ((a - 0x100000) >> 1) as usize;
                    self.board.sound_shared_ram[idx] =
                        (self.board.sound_shared_ram[idx] & !mask) | (val & mask);
                }
                0x200000..=0x201FFE => {
                    self.board.tilegen.vram_w(0, ((a - 0x200000) >> 1) as usize, val, mask);
                }
                0x202000..=0x203FFE => {
                    self.board.tilegen.vram_w(1, ((a - 0x202000) >> 1) as usize, val, mask);
                }
                0x204000..=0x2047FE => {
                    write_word_ram(
                        &mut self.board.rowscroll0,
                        ((a - 0x204000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x206000..=0x2067FE => {
                    write_word_ram(
                        &mut self.board.rowscroll1,
                        ((a - 0x206000) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x206800..=0x207FFE => {
                    let off = (a - 0x206800) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.extra_vram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.extra_vram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x300000..=0x30000E => {
                    self.board.tilegen.control_w(((a - 0x300000) >> 1) as usize, val, mask);
                }
                0x320000 => {
                    self.board.video_control = (self.board.video_control & !mask) | (val & mask);
                }
                0x340000..=0x340FFE => {
                    write_word_ram(
                        &mut self.board.spriteram1,
                        (((a - 0x340000) & 0x7FE) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x360000..=0x360FFE => {
                    write_word_ram(
                        &mut self.board.spriteram0,
                        (((a - 0x360000) & 0x7FE) >> 1) as usize,
                        val,
                        mask,
                    );
                }
                0x380000..=0x380FFE => {
                    self.board.palette.write_32_half(
                        ((a - 0x380000) >> 1) as usize,
                        val,
                        mask,
                        true,
                    );
                }
                0x381000..=0x383FFE => {
                    let off = (a - 0x381000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.board.unused_pal_ram[off] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.board.unused_pal_ram[off + 1] = (val & 0xFF) as u8;
                    }
                }
                0x3E0000..=0x3E3FFE | 0x3F4000..=0x3F7FFE => {
                    let addr = deco146_bitswap_addr(a);
                    let _ = self.board.deco146.write_data(addr, val, mask);
                }
                0x3EC000..=0x3F3FFE => {
                    let off = (a - 0x3EC000) as usize;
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
}

impl M68kBus for SshanghaBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = if self.board.is_bootleg { addr & 0xFF_FFFF } else { addr & 0x3F_FFFF };
        if a < 0x040000 {
            return read_rom_u8(&self.board.main_rom, a as usize);
        }
        let w = self.read_w(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_w(addr)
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
        self.write_w(addr, val, 0xFFFF);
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

impl ArcadeDriver for SshanghaBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Hot-B / DECO: M68000 16MHz + DECO146 + Z80 4MHz + YM2203 + OKI6295 + 2x DECO52".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        // 60 Hz frames start at VBLANK (line 248), which lasts 529 us (`sshangha.cpp`), with
        // `irq6_line_hold`; none at power on. Each CPU runs on its own clock.
        let (m68k_start, m68k_span) =
            frame_grid(self.main_cpu.cycles(), M68K_CLOCK_HZ, self.config.cpu_speed_percent, 60, 1);
        let (z80_start, z80_span) =
            frame_grid(self.audio.cpu.cycles(), Z80_CLOCK_HZ as u32, 100, 60, 1);
        let vblank = vblank_span(m68k_span, 529, 60, 1);
        let lines = i64::from(TOTAL_SCANLINES);

        self.audio.begin_frame(render_audio);

        for line in 0..TOTAL_SCANLINES {
            let l = i64::from(line);
            self.in_vblank = m68k_span * l / lines < vblank;
            if line == 0 && m68k_start >= 0 {
                self.vblank_irq = true;
                self.main_cpu.invalidate_irq_cache();
            }
            let (inputs, system, dsw) = self.build_inputs(input);
            let m68k_target = (m68k_start + m68k_span * (l + 1) / lines) as u64;
            let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
            {
                let mut bus = SshanghaBus { board: self, inputs, system, dsw };
                cpu.run(&mut bus, m68k_target);
            }
            self.main_cpu = cpu;

            let z80_target = (z80_start + z80_span * (l + 1) / lines) as u64;
            self.audio.run_until(z80_target, &mut self.sound_shared_ram);
        }

        if render_video {
            self.render_frame();
        }
        self.audio.finish_frame();
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.extra_vram.fill(0);
        self.unused_pal_ram.fill(0);
        self.bootleg_spr_buf.fill(0);
        self.bootleg_hi_ram.fill(0);
        self.sound_shared_ram = [0; 8];
        self.spriteram0.fill(0);
        self.spriteram1.fill(0);
        self.rowscroll0.fill(0);
        self.rowscroll1.fill(0);
        self.video_control = 0;
        self.tilegen.reset();
        self.sprgen0.reset();
        self.sprgen1.reset();
        self.deco146.reset();
        self.palette.reset();
        self.audio.reset();
        self.vblank_irq = false;
        self.in_vblank = false;
        self.frame_number = 0;

        let mut cpu = core::mem::replace(&mut self.main_cpu, M68kCpu::new());
        {
            let mut bus = SshanghaBus { board: self, inputs: 0xFFFF, system: 0xFFF7, dsw: 0xFFFF };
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
        io.section(*b"DSSH", 1, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.work_ram);
            io.bytes(&mut self.extra_vram);
            io.bytes(&mut self.unused_pal_ram);
            io.bytes(&mut self.bootleg_spr_buf);
            io.bytes(&mut self.bootleg_hi_ram);
            self.sound_shared_ram.state(io);
            self.spriteram0.state(io);
            self.spriteram1.state(io);
            self.rowscroll0.state(io);
            self.rowscroll1.state(io);
            self.video_control.state(io);
            self.tilegen.state(io);
            self.sprgen0.state(io);
            self.sprgen1.state(io);
            self.deco146.state(io);
            self.palette.state(io);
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

/// Instantiates a `sshangha` board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let is_bootleg = rom_set.desc.shortname == "sshanghab";
    let main_rom = require_region(rom_set, "maincpu")?;
    let audio_rom = require_region(rom_set, "audiocpu")?;
    let tiles_rom = require_region(rom_set, "tiles")?;
    let sprites1_rom = require_region(rom_set, "sprites1")?;
    let sprites2_rom = optional_region(rom_set, "sprites2");
    let oki_rom = require_region(rom_set, "oki")?;

    let gfx_8x8 = decode_sshangha_8x8(&tiles_rom);
    let gfx_16x16 = decode_sshangha_16x16(&tiles_rom);
    let gfx_spr1 = decode_sshangha_16x16(&sprites1_rom);
    let gfx_spr2 = if sprites2_rom.is_empty() || sprites2_rom == sprites1_rom {
        gfx_spr1.clone()
    } else {
        decode_sshangha_16x16(&sprites2_rom)
    };

    let mut board = SshanghaBoard {
        desc: rom_set.desc,
        is_bootleg,
        config: *config,
        main_cpu: M68kCpu::new(),
        main_rom,
        work_ram: vec![0u8; 0x8000],
        extra_vram: vec![0u8; 0x1800],
        unused_pal_ram: vec![0u8; 0x3000],
        bootleg_spr_buf: vec![0u8; 0x1000],
        bootleg_hi_ram: vec![0u8; 0x0800],
        sound_shared_ram: [0; 8],
        spriteram0: vec![0u16; 0x400],
        spriteram1: vec![0u16; 0x400],
        rowscroll0: vec![0u16; 0x400],
        rowscroll1: vec![0u16; 0x400],
        video_control: 0,
        tilegen: Deco16Ic::new(Deco16Size::Size64x64, Deco16Size::Size64x32, 0x10, 0x30),
        sprgen0: DecoSpr::new(),
        sprgen1: DecoSpr::new(),
        spr_raw0: vec![0u16; (SCREEN_W as usize) * (SCREEN_H as usize)],
        spr_raw1: vec![0u16; (SCREEN_W as usize) * (SCREEN_H as usize)],
        deco146: DecoProtChip::new_deco146(),
        palette: Deco16Palette::new(1024),
        gfx_8x8,
        gfx_16x16,
        gfx_spr1,
        gfx_spr2,
        audio: SshanghaAudio::new(audio_rom, oki_rom),
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        vblank_irq: false,
        in_vblank: false,
        frame_number: 0,
    };
    board.reset();
    Ok(Box::new(board))
}
