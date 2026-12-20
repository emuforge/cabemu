//! Konami Double Dribble (`GX690`, 1986) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/konami/ddribble.cpp`
//! - `src/mame/konami/konamipt.h`
//!
//! Hardware overview:
//! - CPUs: Triple Motorola MC6809E @ 1.536 MHz (`18.432 MHz / 12`):
//!   - Main CPU (video, 8 x 8 KiB ROM bank, VBlank FIRQ from `K005885 #1`)
//!   - Sub CPU (game logic & inputs, shared RAM with main and audio CPUs, VBlank FIRQ from `K005885 #2`)
//!   - Audio CPU (YM2203 + VLM5030 speech via shared sound RAM)
//! - Video: Dual Konami `K005885` 64x32 tilemaps and dual sprite planes, 64-entry big-endian
//!   `xBGR555` palette RAM with 256-byte lookup PROM for sprite plane #2
//! - Audio: Yamaha YM2203 (OPN + SSG) @ 3.579545 MHz + Sanyo VLM5030 LPC speech @ 3.579545 MHz (2 x 64 KiB banks)
//! - Screen: `256 x 224` visible (`256 x 256` total, visarea `0..256, 16..240`, `60.0 Hz`, `Horizontal`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{VLM5030, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu, cc as m6809_cc};
use forge_state::{StateIo, Stateful};

use super::common::{
    Vlm5030Runner, Ym2203Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::konami::chips::{GfxBank, K005885, KonamiPalFormat, KonamiPalette, KonamiSurface};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami Double Dribble.
pub const DRIVER_ID: &str = "ddribble";

const CPU_CLOCK_HZ: u64 = 18_432_000 / 12; // 1.536 MHz MC6809E
const SOUND_XTAL_HZ: u32 = 3_579_545;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const REFRESH_HZ: f64 = 60.0;
const SLICES_PER_FRAME: usize = 100;
const CYCLES_PER_SLICE: u64 = CPU_CLOCK_HZ / (60 * SLICES_PER_FRAME as u64);

fn decode_konami_16x16_4bpp(rom: &[u8]) -> GfxBank {
    let count = rom.len() / 128;
    let mut pixels = vec![0u8; count * 256];
    for c in 0..count {
        let src = &rom[c * 128..(c + 1) * 128];
        let dst = &mut pixels[c * 256..(c + 1) * 256];
        for qy in 0..2 {
            for qx in 0..2 {
                let q_off = qy * 64 + qx * 32;
                for y in 0..8 {
                    let row_off = q_off + y * 4;
                    let dy = (qy * 8 + y) * 16 + qx * 8;
                    for bx in 0..4 {
                        let b = src[row_off + bx];
                        dst[dy + bx * 2] = (b >> 4) & 0x0F;
                        dst[dy + bx * 2 + 1] = b & 0x0F;
                    }
                }
            }
        }
    }
    GfxBank { width: 16, height: 16, count, granularity: 16, pixels }
}

struct BoardState {
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    vlm_rom: Vec<u8>,
    proms: Vec<u8>,
    fg_vram: [u8; 0x1000],
    bg_vram: [u8; 0x1000],
    sprite_ram: [[u8; 0x1000]; 2],
    shared_ram: [u8; 0x2000],
    snd_shared_ram: [u8; 0x800],
    k005885: [K005885; 2],
    palette: KonamiPalette,
    ym: Ym2203Runner,
    vlm: Vlm5030Runner,
    main_bank: u8,
    vlm_bank: u8,
    char_bank: [u8; 2],
    int_enable: [bool; 2],
    main_firq_pending: bool,
    sub_firq_pending: bool,
    busy_lfsr: u32,
    input: FrameInput,
    config: DriverConfig,
}

impl BoardState {
    fn next_busy_byte(&mut self) -> u8 {
        // Deterministic xorshift matching MAME ddribble_state::vlm5030_busy_r() patch.
        let mut x = if self.busy_lfsr == 0 { 0xACE1_1234 } else { self.busy_lfsr };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.busy_lfsr = x;
        (x & 0xFF) as u8
    }

    fn player_r(&self, player: usize) -> u8 {
        // KONAMI8_B132: bit 4 = BTN1, bit 5 = BTN3, bit 6 = BTN2.
        let pad = read_pad_with_stick(&self.input, player);
        let mut val = 0xFFu8;
        if pad.has(ArcadePad::LEFT) {
            val &= !0x01;
        }
        if pad.has(ArcadePad::RIGHT) {
            val &= !0x02;
        }
        if pad.has(ArcadePad::UP) {
            val &= !0x04;
        }
        if pad.has(ArcadePad::DOWN) {
            val &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            val &= !0x10;
        }
        if pad.has(ArcadePad::BTN3) {
            val &= !0x20;
        }
        if pad.has(ArcadePad::BTN2) {
            val &= !0x40;
        }
        val
    }

    fn system_r(&self) -> u8 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        let mut val = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            val &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            val &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            val &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            val &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            val &= !0x10;
        }
        val
    }

    fn dsw1_r(&self) -> u8 {
        // KONAMI_COINAGE_ALT_LOC (default 1C/1C = 0xFF).
        let _ = self.config.free_play;
        0xFF
    }

    fn dsw2_r(&self) -> u8 {
        // Upright (0x00), Demo Sounds On (0x00), Difficulty on bits 5..6 (factory default Hard = 0x20).
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Normal => 0x40,
            Difficulty::Default | Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        }
    }

    fn dsw3_r(&self) -> u8 {
        let p1 = read_pad_with_stick(&self.input, 0);
        // Flip Off (0x01), Unused bit 1 = 0, Service Off (0x04), VS 1 Credit Off (0x08), bits 4..7 high.
        let mut val = 0xFDu8;
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            val &= !0x04;
        }
        val
    }
}

struct MainBus<'a> {
    st: &'a mut BoardState,
}

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x1800..=0x187F => self.st.palette.read_u8(usize::from(addr - 0x1800)),
            0x2000..=0x2FFF => self.st.fg_vram[usize::from(addr - 0x2000)],
            0x3000..=0x3FFF => self.st.sprite_ram[0][usize::from(addr - 0x3000)],
            0x4000..=0x5FFF => self.st.shared_ram[usize::from(addr - 0x4000)],
            0x6000..=0x6FFF => self.st.bg_vram[usize::from(addr - 0x6000)],
            0x7000..=0x7FFF => self.st.sprite_ram[1][usize::from(addr - 0x7000)],
            0x8000..=0x9FFF => {
                let idx = usize::from(self.st.main_bank & 7) * 0x2000 + usize::from(addr - 0x8000);
                self.st.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xA000..=0xFFFF => self.st.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0004 => {
                let off = usize::from(addr);
                self.st.k005885[0].write(off, val);
                match off {
                    3 => self.st.char_bank[0] = val & 0x03,
                    4 => {
                        self.st.int_enable[0] = (val & 0x02) != 0;
                        self.st.k005885[0].flipscreen = (val & 0x08) != 0;
                    }
                    _ => {}
                }
            }
            0x0800..=0x0804 => {
                let off = usize::from(addr - 0x0800);
                self.st.k005885[1].write(off, val);
                match off {
                    3 => self.st.char_bank[1] = val & 0x03,
                    4 => {
                        self.st.int_enable[1] = (val & 0x02) != 0;
                        self.st.k005885[1].flipscreen = (val & 0x08) != 0;
                    }
                    _ => {}
                }
            }
            0x1800..=0x187F => self.st.palette.write_u8(usize::from(addr - 0x1800), val),
            0x2000..=0x2FFF => self.st.fg_vram[usize::from(addr - 0x2000)] = val,
            0x3000..=0x3FFF => self.st.sprite_ram[0][usize::from(addr - 0x3000)] = val,
            0x4000..=0x5FFF => self.st.shared_ram[usize::from(addr - 0x4000)] = val,
            0x6000..=0x6FFF => self.st.bg_vram[usize::from(addr - 0x6000)] = val,
            0x7000..=0x7FFF => self.st.sprite_ram[1][usize::from(addr - 0x7000)] = val,
            0x8000 => self.st.main_bank = val & 7,
            _ => {}
        }
    }
}

struct SubBus<'a> {
    st: &'a mut BoardState,
}

impl M6809Bus for SubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.st.shared_ram[usize::from(addr)],
            0x2000..=0x27FF => self.st.snd_shared_ram[usize::from(addr - 0x2000)],
            0x2800 => self.st.dsw1_r(),
            0x2801 => self.st.player_r(0),
            0x2802 => self.st.player_r(1),
            0x2803 => self.st.system_r(),
            0x2C00 => self.st.dsw2_r(),
            0x3000 => self.st.dsw3_r(),
            0x8000..=0xFFFF => {
                self.st.sub_rom.get(usize::from(addr - 0x8000)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.st.shared_ram[usize::from(addr)] = val,
            0x2000..=0x27FF => self.st.snd_shared_ram[usize::from(addr - 0x2000)] = val,
            0x3400 => {
                // Coin counters.
            }
            0x3C00 => {
                // Watchdog reset.
            }
            _ => {}
        }
    }
}

struct AudioBus<'a> {
    st: &'a mut BoardState,
}

impl M6809Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.st.snd_shared_ram[usize::from(addr)],
            0x1000..=0x1001 => {
                let port = (addr & 1) as u8;
                if port == 1 && self.st.ym.chip.addr == 0x0F {
                    let b = self.st.next_busy_byte();
                    self.st.ym.chip.set_port_b(b);
                }
                self.st.ym.chip.read_port(port)
            }
            0x8000..=0xFFFF => {
                self.st.audio_rom.get(usize::from(addr - 0x8000)).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.st.snd_shared_ram[usize::from(addr)] = val,
            0x1000..=0x1001 => {
                let port = (addr & 1) as u8;
                self.st.ym.chip.write_port(port, val);
                if port == 1 && self.st.ym.chip.addr == 0x0E {
                    self.st.vlm_bank = (val >> 3) & 1;
                    self.st.vlm.chip.set_rst((val & 0x40) != 0);
                    let start = usize::from(self.st.vlm_bank) * 0x10000;
                    let rom_slice = if start < self.st.vlm_rom.len() {
                        &self.st.vlm_rom[start..(start + 0x10000).min(self.st.vlm_rom.len())]
                    } else {
                        &[]
                    };
                    // The program drops ST and VCU together: ST's fall still finds VCU high.
                    self.st.vlm.chip.set_st((val & 0x20) != 0, rom_slice);
                    self.st.vlm.chip.set_vcu((val & 0x10) != 0);
                }
            }
            0x3000 => self.st.vlm.chip.write_data(val),
            _ => {}
        }
    }
}

struct DdribbleDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809Cpu,
    sub_cpu: M6809Cpu,
    audio_cpu: M6809Cpu,
    st: BoardState,
    fg_gfx: GfxBank,
    bg_gfx: GfxBank,
    spr0_gfx: GfxBank,
    spr1_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    main_cycle_rem: i64,
    sub_cycle_rem: i64,
    audio_cycle_rem: i64,
}

impl DdribbleDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = rom_set.require_region("subcpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let gfx2 = rom_set.require_region("gfx2")?;
        let proms = rom_set.require_region("proms")?.to_vec();
        let vlm_rom = rom_set.require_region("vlm")?.to_vec();

        let fg_gfx = GfxBank::decode_packed_4bpp_8x8(gfx1.get(0x00000..0x20000).unwrap_or(&[]));
        let spr0_gfx = decode_konami_16x16_4bpp(gfx1.get(0x20000..0x40000).unwrap_or(&[]));
        let bg_gfx = GfxBank::decode_packed_4bpp_8x8(gfx2.get(0x00000..0x40000).unwrap_or(&[]));
        let spr1_gfx = decode_konami_16x16_4bpp(gfx2.get(0x40000..0x80000).unwrap_or(&[]));

        let st = BoardState {
            main_rom,
            sub_rom,
            audio_rom,
            vlm_rom,
            proms,
            fg_vram: [0; 0x1000],
            bg_vram: [0; 0x1000],
            sprite_ram: [[0; 0x1000]; 2],
            shared_ram: [0; 0x2000],
            snd_shared_ram: [0; 0x800],
            k005885: [K005885::new(), K005885::new()],
            palette: KonamiPalette::new(64, KonamiPalFormat::Xbgr555Be),
            ym: Ym2203Runner::new(SOUND_XTAL_HZ, 0.25, 0.25),
            vlm: Vlm5030Runner::new(SOUND_XTAL_HZ),
            main_bank: 0,
            vlm_bank: 0,
            char_bank: [0; 2],
            int_enable: [false; 2],
            main_firq_pending: false,
            sub_firq_pending: false,
            busy_lfsr: 0xACE1_1234,
            input: FrameInput::default(),
            config: *config,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809Cpu::new(),
            sub_cpu: M6809Cpu::new(),
            audio_cpu: M6809Cpu::new(),
            st,
            fg_gfx,
            bg_gfx,
            spr0_gfx,
            spr1_gfx,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 16),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            main_cycle_rem: 0,
            sub_cycle_rem: 0,
            audio_cycle_rem: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn run_main_cycles(&mut self, cycles: u64) {
        let mut budget = (cycles as i64) + self.main_cycle_rem;
        while budget > 0 {
            let pre_firq_enabled = (self.main_cpu.cc & m6809_cc::F) == 0;
            self.main_cpu.set_firq(self.st.main_firq_pending);
            let will_take_firq = self.st.main_firq_pending && pre_firq_enabled;
            let mut bus = MainBus { st: &mut self.st };
            let used = self.main_cpu.step(&mut bus);
            if will_take_firq {
                self.st.main_firq_pending = false;
                self.main_cpu.set_firq(false);
            }
            budget -= i64::from(used);
        }
        self.main_cycle_rem = budget;
    }

    fn run_sub_cycles(&mut self, cycles: u64) {
        let mut budget = (cycles as i64) + self.sub_cycle_rem;
        while budget > 0 {
            let pre_firq_enabled = (self.sub_cpu.cc & m6809_cc::F) == 0;
            self.sub_cpu.set_firq(self.st.sub_firq_pending);
            let will_take_firq = self.st.sub_firq_pending && pre_firq_enabled;
            let mut bus = SubBus { st: &mut self.st };
            let used = self.sub_cpu.step(&mut bus);
            if will_take_firq {
                self.st.sub_firq_pending = false;
                self.sub_cpu.set_firq(false);
            }
            budget -= i64::from(used);
        }
        self.sub_cycle_rem = budget;
    }

    fn run_audio_cycles(&mut self, cycles: u64) {
        let mut budget = (cycles as i64) + self.audio_cycle_rem;
        while budget > 0 {
            let mut bus = AudioBus { st: &mut self.st };
            let used = self.audio_cpu.step(&mut bus);
            budget -= i64::from(used);
        }
        self.audio_cycle_rem = budget;
    }

    fn draw_tilemap(&mut self, is_fg: bool) {
        let chip_idx = if is_fg { 0 } else { 1 };
        let vregs = self.st.k005885[chip_idx].ctrl;
        let flip = (vregs[4] & 0x08) != 0;
        let scroll_x = i32::from(vregs[1]) | (i32::from(vregs[2] & 1) << 8);
        let scroll_y = i32::from(vregs[0]);
        let char_bank = usize::from(self.st.char_bank[chip_idx]);
        let pal_base = if is_fg { 48 } else { 16 };
        let gfx = if is_fg { &self.fg_gfx } else { &self.bg_gfx };
        let vram = if is_fg { &self.st.fg_vram } else { &self.st.bg_vram };
        let w = self.surface.width as i32;
        let h = self.surface.height as i32;

        for sy in 0..h {
            let vy =
                if flip { 255 - (sy + self.surface.origin_y) } else { sy + self.surface.origin_y };
            let map_y = (vy.wrapping_add(scroll_y)) & 0xFF;
            let row = ((map_y >> 3) & 0x1F) as usize;
            let ty = (map_y & 7) as usize;

            for sx in 0..w {
                let vx = if flip {
                    255 - (sx + self.surface.origin_x)
                } else {
                    sx + self.surface.origin_x
                };
                let map_x = (vx.wrapping_add(scroll_x)) & 0x1FF;
                let col = (map_x >> 3) as usize;
                let tile_idx = (col & 0x1F) + (row << 5) + ((col & 0x20) << 6);
                let attr = vram[tile_idx];
                let bank_bits = if is_fg { (char_bank & 2) << 10 } else { char_bank << 11 };
                let code = usize::from(vram[tile_idx + 0x400])
                    + (usize::from(attr & 0xC0) << 2)
                    + (usize::from(attr & 0x20) << 5)
                    + bank_bits;
                let fx = (attr & 0x10) != 0;
                let fy = (attr & 0x20) != 0;
                let tile = gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let tx = (map_x & 7) as usize;
                let px = if fx { 7 - tx } else { tx };
                let py = if fy { 7 - ty } else { ty };
                let pen = tile[py * 8 + px];
                if is_fg && pen == 0 {
                    continue;
                }
                let rgba = self.st.palette.get(pal_base + usize::from(pen));
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }

    fn draw_sprites(&mut self, sram_idx: usize, length: usize, use_prom: bool) {
        const X_OFFSET: [usize; 2] = [0x00, 0x01];
        const Y_OFFSET: [usize; 2] = [0x00, 0x02];

        let flipscreen = (self.st.k005885[sram_idx].ctrl[4] & 0x08) != 0;
        let gfx = if sram_idx == 0 { &self.spr0_gfx } else { &self.spr1_gfx };
        let w = self.surface.width as i32;
        let h = self.surface.height as i32;
        let mut offs = 0usize;

        while offs < length {
            let s = &self.st.sprite_ram[sram_idx][offs..offs + 5];
            let mut number = usize::from(s[0]) | (usize::from(s[1] & 0x07) << 8);
            let attr = s[4];
            let mut sx = i32::from(s[3]) | (i32::from(attr & 0x01) << 8);
            let mut sy = i32::from(s[2]);
            let mut flipx = (attr & 0x20) != 0;
            let mut flipy = (attr & 0x40) != 0;
            let color = usize::from((s[1] & 0xF0) >> 4);

            if (sx & 0x100) != 0 {
                sx -= 0x200;
            }
            if flipscreen {
                flipx = !flipx;
                flipy = !flipy;
                sx = 240 - sx;
                sy = 240 - sy;
                if (attr & 0x1C) == 0x10 {
                    sx -= 0x10;
                    sy -= 0x10;
                }
            }

            let (sw, sh) = match attr & 0x1C {
                0x10 => {
                    number &= !3;
                    (2, 2)
                }
                0x08 => {
                    number &= !2;
                    (1, 2)
                }
                0x04 => {
                    number &= !1;
                    (2, 1)
                }
                _ => (1, 1),
            };

            for ty in 0..sh {
                for tx in 0..sw {
                    let ex = if flipx { sw - 1 - tx } else { tx };
                    let ey = if flipy { sh - 1 - ty } else { ty };
                    let tile = gfx.tile(number + X_OFFSET[ex] + Y_OFFSET[ey]);
                    if tile.len() < 256 {
                        continue;
                    }
                    let screen_x = sx + (tx as i32) * 16 - self.surface.origin_x;
                    let screen_y = sy + (ty as i32) * 16 - self.surface.origin_y;
                    for py in 0..16 {
                        let dst_y = screen_y + py as i32;
                        if dst_y < 0 || dst_y >= h {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py };
                        for px in 0..16 {
                            let dst_x = screen_x + px as i32;
                            if dst_x < 0 || dst_x >= w {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px };
                            let pen = tile[src_y * 16 + src_x];
                            if pen == 0 {
                                continue;
                            }
                            let pal_idx = if use_prom {
                                usize::from(
                                    self.st
                                        .proms
                                        .get(color * 16 + usize::from(pen))
                                        .copied()
                                        .unwrap_or(0)
                                        & 0x0F,
                                )
                            } else {
                                32 + usize::from(pen)
                            };
                            let rgba = self.st.palette.get(pal_idx);
                            self.surface.put_sprite_pixel(
                                dst_x as usize,
                                dst_y as usize,
                                rgba,
                                0,
                                false,
                            );
                        }
                    }
                }
            }
            offs += 5;
        }
    }

    fn render_video(&mut self) {
        self.draw_tilemap(false);
        self.draw_sprites(0, 0x07D, false);
        self.draw_sprites(1, 0x140, true);
        self.draw_tilemap(true);
    }
}

impl ArcadeDriver for DdribbleDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX690: 3x MC6809E @ 1.536 MHz, Dual K005885, YM2203 + VLM5030".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let out_samples = frame_audio_samples(self.mixer.sample_rate(), REFRESH_HZ);
        self.mixer.begin_frame(out_samples);
        self.st.ym.begin_frame();
        self.st.vlm.begin_frame();

        let main_per_slice = scale_cycles(CYCLES_PER_SLICE, self.st.config.cpu_speed_percent);
        let ym_clocks_per_slice = f64::from(SOUND_XTAL_HZ) / (REFRESH_HZ * SLICES_PER_FRAME as f64);
        let seconds_per_slice = 1.0 / (REFRESH_HZ * SLICES_PER_FRAME as f64);

        for slice in 0..SLICES_PER_FRAME {
            if slice == 87 {
                if self.st.int_enable[0] {
                    self.st.main_firq_pending = true;
                }
                if self.st.int_enable[1] {
                    self.st.sub_firq_pending = true;
                }
            }
            self.run_main_cycles(main_per_slice);
            self.run_sub_cycles(CYCLES_PER_SLICE);
            self.run_audio_cycles(CYCLES_PER_SLICE);
            self.st.ym.advance(ym_clocks_per_slice, render_audio);
            let start = usize::from(self.st.vlm_bank & 1) * 0x10000;
            let rom_slice = if start < self.st.vlm_rom.len() {
                &self.st.vlm_rom[start..(start + 0x10000).min(self.st.vlm_rom.len())]
            } else {
                &[]
            };
            self.st.vlm.advance_seconds(seconds_per_slice, rom_slice, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.st.ym.mix_into(&mut self.mixer);
            self.st.vlm.mix_into(&mut self.mixer, route(1.0, VLM5030));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.st.fg_vram.fill(0);
        self.st.bg_vram.fill(0);
        for bank in &mut self.st.sprite_ram {
            bank.fill(0);
        }
        self.st.shared_ram.fill(0);
        self.st.snd_shared_ram.fill(0);
        self.st.k005885[0].reset();
        self.st.k005885[1].reset();
        self.st.palette.reset();
        self.st.ym.reset();
        self.st.vlm.reset();
        self.st.main_bank = 0;
        self.st.vlm_bank = 0;
        self.st.char_bank = [0; 2];
        self.st.int_enable = [false; 2];
        self.st.main_firq_pending = false;
        self.st.sub_firq_pending = false;
        self.st.busy_lfsr = 0xACE1_1234;
        self.main_cycle_rem = 0;
        self.sub_cycle_rem = 0;
        self.audio_cycle_rem = 0;
        self.mixer.reset();
        {
            let mut bus = MainBus { st: &mut self.st };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = SubBus { st: &mut self.st };
            self.sub_cpu.reset(&mut bus);
        }
        {
            let mut bus = AudioBus { st: &mut self.st };
            self.audio_cpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.st.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DDRB", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.st.fg_vram);
            io.bytes(&mut self.st.bg_vram);
            for bank in &mut self.st.sprite_ram {
                io.bytes(bank);
            }
            io.bytes(&mut self.st.shared_ram);
            io.bytes(&mut self.st.snd_shared_ram);
            self.st.k005885[0].state(io);
            self.st.k005885[1].state(io);
            self.st.palette.state(io);
            self.st.ym.state(io);
            self.st.vlm.state(io);
            self.st.main_bank.state(io);
            self.st.vlm_bank.state(io);
            io.bytes(&mut self.st.char_bank);
            self.st.int_enable[0].state(io);
            self.st.int_enable[1].state(io);
            self.st.main_firq_pending.state(io);
            self.st.sub_firq_pending.state(io);
            self.st.busy_lfsr.state(io);
            self.main_cycle_rem.state(io);
            self.sub_cycle_rem.state(io);
            self.audio_cycle_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.shared_ram)
    }
}

/// Instantiates a Double Dribble board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DdribbleDriver::new(rom_set, config)?))
}
