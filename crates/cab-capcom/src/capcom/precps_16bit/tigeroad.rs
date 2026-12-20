//! Capcom Tiger Road, F-1 Dream, Pushman, and Bouncing Balls (`tigeroad.cpp`, 1987-1991)
//! arcade board driver.
//!
//! Hardware variants:
//! - Tiger Road (`tigeroad`, `tigeroadu`, `tigeroadb`, `f1dreamb`, `f1dreamba`):
//!   MC68000 @ 10 MHz, Z80 @ 3.58 MHz, 2x YM2203 @ 3.58 MHz.
//! - Tora e no Michi (`toramich`):
//!   Adds a second Z80 @ 3.58 MHz + OKI MSM5205 @ 384 kHz (`/96`, 4-bit ADPCM) for speech.
//! - F-1 Dream (`f1dream`):
//!   Adds an Intel i8751 protection/sound-bridge MCU @ 6 MHz (`forge-mcs51`).
//! - Pushman / Bouncing Balls (`pushman*`, `bballs*`, Comad hardware):
//!   MC68000 @ 8 MHz, Z80 @ 5 MHz, 2x YM2203 @ 2 MHz on Z80 I/O ports, Motorola MC68705R3
//!   protection MCU @ 4 MHz (`forge-m6805`).
//!
//! Derived from audited MAME `mame0289` (`src/mame/capcom/tigeroad.cpp`, `tigeroad.h`,
//! `tigeroad_v.cpp`, `tigeroad_spr.cpp`, `tigeroad_m.cpp`, BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, YM2203_FM, YM2203_SSG, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::gfx::{
    decode_gfx_layout, decode_tigeroad_sprites, decode_xrgb444, draw_tigeroad_sprites,
    write_be_word_masked, write_u16_masked,
};
use super::manifests::find_rom_layout;
use super::rom_unpack::{require_unpacked, unpack_named};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "tigeroad";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;

const PIXEL_CLOCK_HZ: u64 = 6_000_000;
const PIXELS_PER_LINE: u64 = 384;
const SCANLINES_PER_FRAME: u32 = 260;
const VBLANK_LINE: u32 = 240;
const FRAME_PIXELS: u64 = PIXELS_PER_LINE * (SCANLINES_PER_FRAME as u64);

const MCU_8751_MCYCLE_HZ: u64 = 500_000; // 6 MHz / 12
const MCU_68705_E_HZ: u64 = 1_000_000; // 4 MHz / 4
const MSM_CLOCK_HZ: u64 = 384_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Tigeroad,
    Toramich,
    F1Dream,
    F1DreamBootleg,
    Pushman,
    Bballs,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "toramich" => Self::Toramich,
            "f1dream" => Self::F1Dream,
            "f1dreamb" | "f1dreamba" => Self::F1DreamBootleg,
            "pushman" | "pushmana" | "pushmans" | "pushmant" => Self::Pushman,
            "bballs" | "bballsa" => Self::Bballs,
            _ => Self::Tigeroad,
        }
    }

    const fn is_comad(self) -> bool {
        matches!(self, Self::Pushman | Self::Bballs)
    }

    const fn m68k_clock_hz(self) -> u64 {
        if self.is_comad() { 8_000_000 } else { 10_000_000 }
    }

    const fn z80_clock_hz(self) -> u64 {
        if self.is_comad() { 5_000_000 } else { 3_579_545 }
    }

    const fn ym_clock_hz(self) -> u64 {
        if self.is_comad() { 2_000_000 } else { 3_579_545 }
    }
}

/// Registry constructor for [`TigeroadBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TigeroadBoard::new(rom_set, config)?))
}

struct TigeroadState {
    variant: Variant,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    sample_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    bgmap: Vec<u16>,
    tx_tiles: Vec<u8>,
    tx_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,

    // Main 68000 RAMs.
    wram: Vec<u8>,          // 0xFC000..=0xFFFFF (16 KiB)
    obj_bank: Vec<u16>,     // 0xE0000..=0xE0FFF (2048 words; 0x400..0x680 is spriteram)
    buffered_spr: Vec<u16>, // 640 words
    videoram: Vec<u16>,     // 0xEC000..=0xEC7FF (1024 words)
    pal_raw: Vec<u16>,      // 0xF8000..=0xF87FF (1024 words)
    palette: Vec<[u8; 4]>,

    // Video registers.
    scroll_x: u16,
    scroll_y: u16,
    bgcharbank: u8,
    flip_screen: bool,
    in_vblank: bool,

    // Audio subsystem.
    z80_ram: Vec<u8>,
    soundlatch: u8,
    soundlatch2: u8,
    ym1: Ym2203,
    ym2: Ym2203,
    ym_sample_rem: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    msm: Msm5205,
    msm_buf: Vec<i16>,
    sample_z80_irq: bool,
    render_audio_now: bool,

    // F1 Dream i8751 MCU state.
    mcu8751_p3: u8,
    mcu8751_sound_data: u8,
    mcu8751_int0: bool,
    mcu8751_triggered: bool,

    // Pushman / Bballs M68705R3 MCU state.
    host_semaphore: bool,
    mcu_semaphore: bool,
    host_latch: u16,
    mcu_latch: u16,
    mcu_output: u16,
    mcu_latch_ctl: u8,
    mcu6805_pa_in: u8,
    mcu6805_pb_in: u8,
    mcu6805_pd_in: u8,
    mcu6805_irq: bool,

    // Main CPU IRQ latches.
    irq2: bool,
    irq4: bool,

    // Inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl TigeroadState {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.obj_bank.fill(0);
        self.buffered_spr.fill(0);
        self.videoram.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.scroll_x = 0;
        self.scroll_y = 0;
        self.bgcharbank = 0;
        self.flip_screen = false;
        self.in_vblank = false;
        self.z80_ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch2 = 0;
        self.ym1.reset();
        self.ym2.reset();
        self.ym_sample_rem = 0;
        self.ym1_buf.clear();
        self.ym2_buf.clear();
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_s1_s2(false, false); // /96 (4 kHz)
        self.msm_buf.clear();
        self.sample_z80_irq = false;
        self.mcu8751_p3 = 0xFF;
        self.mcu8751_sound_data = 0xFF;
        self.mcu8751_int0 = false;
        self.mcu8751_triggered = false;
        self.host_semaphore = false;
        self.mcu_semaphore = false;
        self.host_latch = 0xFFFF;
        self.mcu_latch = 0xFFFF;
        self.mcu_output = 0xFFFF;
        self.mcu_latch_ctl = 0xFF;
        self.mcu6805_pa_in = 0xFF;
        self.mcu6805_pb_in = 0xFF;
        self.mcu6805_pd_in = 0xFF;
        self.mcu6805_irq = false;
        self.irq2 = false;
        self.irq4 = false;
    }

    fn step_ym_clocks(&mut self, ym_clocks: u64) {
        let div = u64::from(self.ym1.clocks_per_sample());
        let total = self.ym_sample_rem + ym_clocks;
        let samples = total / div;
        self.ym_sample_rem = total % div;
        if samples == 0 {
            return;
        }
        if self.render_audio_now {
            for _ in 0..samples {
                self.ym1_buf.push(super::gfx::level(
                    self.ym1.step_sample_mixed(route(0.25, YM2203_FM), route(0.25, YM2203_SSG)),
                ));
                self.ym2_buf.push(super::gfx::level(
                    self.ym2.step_sample_mixed(route(0.25, YM2203_FM), route(0.25, YM2203_SSG)),
                ));
            }
        } else {
            self.ym1.step_timers_only(samples as u32);
            self.ym2.step_timers_only(samples as u32);
        }
    }

    fn read_p1_p2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        if self.variant == Variant::Pushman && p1.has(ArcadePad::BTN3) {
            v &= !0x0040;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if self.variant == Variant::Pushman && p2.has(ArcadePad::BTN3) {
            v &= !0x4000;
        }
        v
    }

    fn read_system(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0200;
        }
        if self.variant.is_comad() && self.in_vblank {
            v &= !0x0400;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x2000;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x4000;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x8000;
        }
        v
    }

    fn read_dsw(&self) -> u16 {
        let mut v: u16 = match self.variant {
            Variant::Tigeroad | Variant::Toramich => 0xFBFF, // upright (bit 10 = 0), Normal, 3 lives, 1C/1C
            Variant::F1Dream | Variant::F1DreamBootleg => 0xBBFF, // World (bit 14 = 0), upright (bit 10 = 0)
            Variant::Pushman => 0xFFFF,
            Variant::Bballs => 0xFDCF, // music on (bits 4,5 = 0), display next ball yes (bit 9 = 0)
        };
        if self.cfg.dip_a != 0 {
            v ^= u16::from(self.cfg.dip_a);
        }
        if self.cfg.dip_b != 0 {
            v ^= u16::from(self.cfg.dip_b) << 8;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            match self.variant {
                Variant::Pushman => v &= !0x0020,
                Variant::Bballs => v &= !0x8000,
                _ => v &= !0x0040,
            }
        }
        match self.variant {
            Variant::Tigeroad | Variant::Toramich => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest => v = (v & !0x6000) | 0x2000,
                Difficulty::Easy => v = (v & !0x6000) | 0x4000,
                Difficulty::Normal => v = (v & !0x6000) | 0x6000,
                Difficulty::Hard | Difficulty::Hardest => v &= !0x6000,
            },
            Variant::F1Dream | Variant::F1DreamBootleg => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => v |= 0x2000,
                Difficulty::Hard | Difficulty::Hardest => v &= !0x2000,
            },
            Variant::Pushman => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => v |= 0x0800,
                Difficulty::Hard | Difficulty::Hardest => v &= !0x0800,
            },
            Variant::Bballs => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => v |= 0x0008,
                Difficulty::Hard | Difficulty::Hardest => v &= !0x0008,
            },
        }
        v
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFE;
        match a {
            0x00000..=0x3FFFF => {
                let i = a as usize;
                if i + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                } else {
                    0xFFFF
                }
            }
            0x60000..=0x60007 if self.variant.is_comad() => match ((a - 0x60000) / 2) & 3 {
                0 => {
                    self.mcu_semaphore = false;
                    self.mcu_latch
                }
                2 => {
                    if self.host_semaphore {
                        0xFFFE
                    } else {
                        0xFFFF
                    }
                }
                3 if self.mcu_semaphore => 0xFFFE,
                3 => 0xFFFF,
                _ => 0xFFFF,
            },
            0xE0000..=0xE3FFF => self.obj_bank[((a & 0x0FFF) / 2) as usize],
            0xE4000..=0xE4001 => self.read_p1_p2(),
            0xE4002..=0xE4003 => self.read_system(),
            0xE4004..=0xE4005 => self.read_dsw(),
            0xEC000..=0xEC7FF => self.videoram[((a - 0xEC000) / 2) as usize],
            0xF8000..=0xF87FF => self.pal_raw[((a - 0xF8000) / 2) as usize],
            0xFC000..=0xFFFFF => {
                let i = (a - 0xFC000) as usize;
                u16::from_be_bytes([self.wram[i], self.wram[i + 1]])
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xF_FFFE;
        match a {
            0x60000..=0x60003 if self.variant == Variant::Pushman => {
                if a == 0x60000 {
                    self.host_latch = val.swap_bytes();
                } else {
                    self.mcu6805_pd_in = (val & 0xFF) as u8;
                    self.host_semaphore = true;
                    self.mcu6805_irq = true;
                }
            }
            0x60000..=0x60001 if self.variant == Variant::Bballs => {
                self.host_latch = val;
                self.host_semaphore = true;
                self.mcu6805_irq = true;
            }
            0xE0000..=0xE3FFF => {
                let idx = ((a & 0x0FFF) / 2) as usize;
                write_u16_masked(&mut self.obj_bank[idx], val, mask);
            }
            0xE4000..=0xE4001 => {
                if (mask & 0xFF00) != 0 {
                    let hi = (val >> 8) as u8;
                    self.flip_screen = (hi & 0x02) != 0;
                    self.bgcharbank = (hi & 0x04) >> 2;
                }
            }
            0xE4002..=0xE4003 => {
                if self.variant == Variant::F1Dream {
                    self.mcu8751_int0 = true;
                    self.mcu8751_triggered = true;
                } else if (mask & 0xFF00) != 0 {
                    self.soundlatch = (val >> 8) as u8;
                }
            }
            0xE8000..=0xE8001 => {
                // MAME tigeroad_v.cpp: int scroll = 0; COMBINE_DATA(&scroll);
                self.scroll_x = val & mask;
            }
            0xE8002..=0xE8003 => {
                self.scroll_y = val & mask;
            }
            0xE800E..=0xE800F => {
                self.buffered_spr.copy_from_slice(&self.obj_bank[0x400..0x680]);
            }
            0xEC000..=0xEC7FF => {
                let idx = ((a - 0xEC000) / 2) as usize;
                write_u16_masked(&mut self.videoram[idx], val, mask);
            }
            0xF8000..=0xF87FF => {
                let idx = ((a - 0xF8000) / 2) as usize;
                write_u16_masked(&mut self.pal_raw[idx], val, mask);
                self.palette[idx] = decode_xrgb444(self.pal_raw[idx]);
            }
            0xFC000..=0xFFFFF => {
                let i = (a - 0xFC000) as usize;
                write_be_word_masked(&mut self.wram, i, val, mask);
            }
            _ => {}
        }
    }

    fn read_m68k_byte_raw(&mut self, addr: u32) -> u8 {
        let w = self.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn write_m68k_byte_raw(&mut self, addr: u32, val: u8) {
        if (addr & 1) == 0 {
            self.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let rgba = fb.rgba_mut();
        // 1. BG layer back half (LAYER1: group 0 all pens, group 1 pens 0..=8).
        self.draw_bg(rgba, false);
        // 2. Sprites (16x16, color base 0x200, rev_y = true).
        draw_tigeroad_sprites(
            rgba,
            SCREEN_W as i32,
            SCREEN_H as i32,
            VIS_Y0,
            &self.spr_tiles,
            self.spr_count,
            &self.buffered_spr,
            &self.palette,
            0x200,
            self.flip_screen,
            true,
        );
        // 3. BG layer front half (LAYER0: group 1 pens 9..=15).
        self.draw_bg(rgba, true);
        // 4. FG text layer (8x8x2, color base 0x300, transparent pen 3).
        self.draw_fg_text(rgba);

        if self.flip_screen {
            rgba.as_chunks_mut::<4>().0.reverse();
        }
    }

    fn draw_bg(&self, rgba: &mut [u8], front_half: bool) {
        if self.bg_count == 0 || self.bgmap.is_empty() {
            return;
        }
        let sx = i32::from(self.scroll_x);
        let sy = -i32::from(self.scroll_y) - 256;
        let bank_off = usize::from(self.bgcharbank) << 10;

        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0 + sy) & 4095;
            let row = (map_y >> 5) as usize;
            let py = (map_y & 31) as usize;
            let inv_row = 127 - row;
            let row_tidx = 8 * (inv_row & 7) + 0x400 * (inv_row >> 3);
            let dst_row = (y as usize) * (SCREEN_W as usize);

            for x in 0..SCREEN_W as i32 {
                let map_x = (x + sx) & 4095;
                let col = (map_x >> 5) as usize;
                let px = (map_x & 31) as usize;
                let tidx = (col & 7) + 0x40 * (col >> 3) + row_tidx;
                let data = self.bgmap[tidx & 0x3FFF];
                let attr = data >> 8;
                let group1 = (attr & 0x10) != 0;
                if front_half && !group1 {
                    continue;
                }
                let code =
                    ((usize::from(data & 0xFF)) + (usize::from(attr & 0xC0) << 2) + bank_off)
                        % self.bg_count;
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x20) != 0;
                let gx = if flipx { 31 - px } else { px };
                let pen = self.bg_tiles[code * 1024 + py * 32 + gx];

                if front_half {
                    // Group 1 LAYER0: pens 9..=15 opaque (mask 0x01FF transparent).
                    if pen < 9 {
                        continue;
                    }
                } else if group1 && pen >= 9 {
                    // Group 1 LAYER1: pens 0..=8 opaque (mask 0xFE00 transparent).
                    continue;
                }
                let c = self.palette[0x100 + color * 16 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_fg_text(&self, rgba: &mut [u8]) {
        if self.tx_count == 0 {
            return;
        }
        for y in 0..SCREEN_H as i32 {
            let map_y = y + VIS_Y0;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let tx = (x >> 3) as usize;
                let px = (x & 7) as usize;
                let data = self.videoram[ty * 32 + tx];
                let attr = data >> 8;
                let code = (usize::from(data & 0xFF)
                    + (usize::from(attr & 0xC0) << 2)
                    + (usize::from(attr & 0x20) << 5))
                    % self.tx_count;
                let color = usize::from(attr & 0x0F);
                let flipy = (attr & 0x10) != 0;
                let gy = if flipy { 7 - py } else { py };
                let pen = self.tx_tiles[code * 64 + gy * 8 + px];
                if pen == 3 {
                    continue;
                }
                let c = self.palette[0x300 + color * 4 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }
}

struct TigeroadM68kBus<'a>(&'a mut TigeroadState);

impl M68kBus for TigeroadM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_m68k_byte_raw(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_m68k_byte_raw(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq4 {
            4
        } else if self.0.irq2 {
            2
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq4 || self.0.irq2 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.0.irq4 = false;
        } else if level == 2 {
            self.0.irq2 = false;
        }
        None
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0xF_FFFF;
        !(0x40000..0xFC000).contains(&a)
    }
}

struct TigeroadAudioZ80Bus<'a>(&'a mut TigeroadState);

impl Z80Bus for TigeroadAudioZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.variant.is_comad() {
            match address {
                0x0000..=0x7FFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)],
                0xE000 => self.0.soundlatch,
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x7FFF => {
                    self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0x8001 => self.0.ym1.read_port((address & 1) as u8),
                0xA000..=0xA001 => self.0.ym2.read_port((address & 1) as u8),
                0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)],
                0xE000 => self.0.soundlatch,
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.0.variant.is_comad() {
            if (0xC000..=0xC7FF).contains(&address) {
                self.0.z80_ram[usize::from(address - 0xC000)] = value;
            }
        } else {
            match address {
                0x8000..=0x8001 => self.0.ym1.write_port((address & 1) as u8, value),
                0xA000..=0xA001 => self.0.ym2.write_port((address & 1) as u8, value),
                0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
                _ => {}
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.0.variant.is_comad() {
            match p {
                0x00..=0x01 => self.0.ym1.write_port(p & 1, value),
                0x80..=0x81 => self.0.ym2.write_port(p & 1, value),
                _ => {}
            }
        } else if self.0.variant == Variant::Toramich && p == 0x7F {
            self.0.soundlatch2 = value;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.ym1.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ym1.irq() { at } else { at.saturating_add(72) }
    }
}

struct ToramichSampleZ80Bus<'a>(&'a mut TigeroadState);

impl Z80Bus for ToramichSampleZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.sample_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
    }

    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0 { self.0.soundlatch2 } else { 0xFF }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 1 {
            self.0.msm.set_s1_s2((value & 0x40) != 0, false);
            self.0.msm.set_reset((value & 0x80) != 0);
            self.0.msm.write_data(value & 0x0F);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.sample_z80_irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sample_z80_irq = false;
        0xFF
    }
}

struct F1DreamMcuBus<'a>(&'a mut TigeroadState);

impl Mcs51Bus for F1DreamMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        if (0x7F0..=0x7FF).contains(&address) && (self.0.mcu8751_p3 & 0x20) == 0 {
            let off = u32::from(address - 0x7F0);
            self.0.read_m68k_byte_raw(0xFFFE0 | (off << 1) | 1)
        } else {
            0xFF
        }
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        if (0x7F0..=0x7FF).contains(&address) && (self.0.mcu8751_p3 & 0x20) == 0 {
            let off = u32::from(address - 0x7F0);
            self.0.write_m68k_byte_raw(0xFFFE0 | (off << 1) | 1, value);
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => self.0.mcu8751_sound_data = value,
            3 => {
                let prev = self.0.mcu8751_p3;
                if (prev & 0x01) != 0 && (value & 0x01) == 0 {
                    self.0.mcu8751_int0 = false;
                }
                if (prev & 0x40) != 0 && (value & 0x40) == 0 {
                    self.0.soundlatch = self.0.mcu8751_sound_data;
                }
                self.0.mcu8751_p3 = value;
            }
            _ => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu8751_int0
    }
}

struct PushmanMcuBus<'a>(&'a mut TigeroadState);

impl M6805Bus for PushmanMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0xFF
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::A => self.0.mcu6805_pa_in,
            m6805_port::B => self.0.mcu6805_pb_in,
            m6805_port::D => self.0.mcu6805_pd_in,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => {
                self.0.mcu_output = (self.0.mcu_output & 0xFF00) | u16::from(value);
            }
            m6805_port::B => {
                self.0.mcu_output = (self.0.mcu_output & 0x00FF) | (u16::from(value) << 8);
            }
            m6805_port::C => {
                if (value & 0x01) != 0 {
                    self.0.mcu6805_pa_in = 0xFF;
                    self.0.mcu6805_pb_in = 0xFF;
                } else {
                    self.0.host_semaphore = false;
                    self.0.mcu6805_irq = false;
                    self.0.mcu6805_pa_in = (self.0.host_latch & 0xFF) as u8;
                    self.0.mcu6805_pb_in = (self.0.host_latch >> 8) as u8;
                }
                if (self.0.mcu_latch_ctl & 0x02) != 0 && (value & 0x02) == 0 {
                    let mask =
                        if (self.0.mcu_latch_ctl & 0x01) != 0 { 0xFFFF } else { self.0.host_latch };
                    self.0.mcu_latch = self.0.mcu_output & mask;
                    self.0.mcu_semaphore = true;
                }
                self.0.mcu_latch_ctl = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.0.mcu6805_irq
    }
}

/// Complete Capcom Tiger Road / F-1 Dream / Pushman / Bouncing Balls board driver.
pub struct TigeroadBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    sample_z80: Option<Z80Cpu>,
    mcu8751: Option<Mcs51Cpu>,
    mcu6805: Option<M6805Cpu>,
    state: TigeroadState,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    master_pixels: u64,
    ym_clock_accum: u64,
    msm_clock_accum: u64,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl TigeroadBoard {
    /// Constructs a [`TigeroadBoard`] from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions cannot be unpacked.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = Variant::from_shortname(shortname);
        let layout = find_rom_layout(shortname);

        let mut main_rom = require_unpacked(rom_set, layout, "maincpu")?;
        // For f1dream, fall back to maincpu_alt (MAME f1dreama revision) when maincpu is unpopulated.
        if shortname == "f1dream"
            && main_rom.iter().all(|&b| b == 0)
            && let Some(alt) = unpack_named(rom_set, layout, "maincpu_alt")
            && alt.iter().any(|&b| b != 0)
        {
            main_rom = alt;
        }

        let audio_rom = unpack_named(rom_set, layout, "audiocpu").unwrap_or_default();
        let sample_rom = unpack_named(rom_set, layout, "sample").unwrap_or_default();
        let mcu_rom = unpack_named(rom_set, layout, "mcu").unwrap_or_default();
        let text_raw = unpack_named(rom_set, layout, "text").unwrap_or_default();
        let tiles_raw = unpack_named(rom_set, layout, "tiles").unwrap_or_default();
        let mut spr_raw = unpack_named(rom_set, layout, "spritegen").unwrap_or_default();
        let bgmap_raw = unpack_named(rom_set, layout, "bgmap").unwrap_or_default();

        // tigeroadb sprite nibble swap (MAME init_tigeroadb).
        if shortname == "tigeroadb" {
            for b in &mut spr_raw {
                *b = b.rotate_left(4);
            }
        }

        // Convert bgmap ROM (ROM_REGION16_LE) to u16 words.
        let mut bgmap = Vec::with_capacity(bgmap_raw.len() / 2);
        for chunk in bgmap_raw.as_chunks::<2>().0 {
            bgmap.push(u16::from_le_bytes([chunk[0], chunk[1]]));
        }

        // 8x8x2 text layout.
        let tx_count = text_raw.len() / 16;
        let tx_tiles = decode_gfx_layout(
            &text_raw,
            8,
            8,
            tx_count,
            &[4, 0],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        // 32x32x4 tile layout (MAME tigeroad.cpp tile_layout).
        let bg_count = tiles_raw.len() / 512;
        let half_bits = (tiles_raw.len() / 2) * 8;
        let mut tile_x = [0usize; 32];
        for blk in 0..4 {
            let base = blk * 512;
            for i in 0..4 {
                tile_x[blk * 8 + i] = base + i;
                tile_x[blk * 8 + 4 + i] = base + 8 + i;
            }
        }
        let mut tile_y = [0usize; 32];
        for (y, slot) in tile_y.iter_mut().enumerate() {
            *slot = y * 16;
        }
        let bg_tiles = decode_gfx_layout(
            &tiles_raw,
            32,
            32,
            bg_count,
            &[half_bits + 4, half_bits, 4, 0],
            &tile_x,
            &tile_y,
            2048,
        );

        let (spr_tiles, spr_count) = decode_tigeroad_sprites(&spr_raw);

        let state = TigeroadState {
            variant,
            main_rom,
            audio_rom,
            sample_rom,
            mcu_rom,
            bgmap,
            tx_tiles,
            tx_count,
            bg_tiles,
            bg_count,
            spr_tiles,
            spr_count,
            wram: vec![0; 0x4000],
            obj_bank: vec![0; 0x800],
            buffered_spr: vec![0; 0x280],
            videoram: vec![0; 0x400],
            pal_raw: vec![0; 1024],
            palette: vec![[0, 0, 0, 0xFF]; 1024],
            scroll_x: 0,
            scroll_y: 0,
            bgcharbank: 0,
            flip_screen: false,
            in_vblank: false,
            z80_ram: vec![0; 0x800],
            soundlatch: 0,
            soundlatch2: 0,
            ym1: Ym2203::new(),
            ym2: Ym2203::new(),
            ym_sample_rem: 0,
            ym1_buf: Vec::with_capacity(1024),
            ym2_buf: Vec::with_capacity(1024),
            msm: Msm5205::new(),
            msm_buf: Vec::with_capacity(256),
            sample_z80_irq: false,
            render_audio_now: true,
            mcu8751_p3: 0xFF,
            mcu8751_sound_data: 0xFF,
            mcu8751_int0: false,
            mcu8751_triggered: false,
            host_semaphore: false,
            mcu_semaphore: false,
            host_latch: 0xFFFF,
            mcu_latch: 0xFFFF,
            mcu_output: 0xFFFF,
            mcu_latch_ctl: 0xFF,
            mcu6805_pa_in: 0xFF,
            mcu6805_pb_in: 0xFF,
            mcu6805_pd_in: 0xFF,
            mcu6805_irq: false,
            irq2: false,
            irq4: false,
            input: FrameInput::default(),
            cfg: *config,
        };

        let sample_z80 = (variant == Variant::Toramich).then(Z80Cpu::new);
        let mcu8751 = (variant == Variant::F1Dream).then(|| Mcs51Cpu::new(Mcs51Model::I8751));
        let mcu6805 = variant.is_comad().then(|| M6805Cpu::new(M6805Model::Mc68705R3));

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            sample_z80,
            mcu8751,
            mcu6805,
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            master_pixels: 0,
            ym_clock_accum: 0,
            msm_clock_accum: 0,
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }

    fn service_f1dream_mcu(&mut self) {
        if !self.state.mcu8751_triggered {
            return;
        }
        self.state.mcu8751_triggered = false;
        if let Some(ref mut mcu) = self.mcu8751 {
            let mut bus = F1DreamMcuBus(&mut self.state);
            for _ in 0..40_000 {
                if !bus.0.mcu8751_int0 {
                    break;
                }
                mcu.step(&mut bus);
            }
        }
    }

    #[inline]
    fn target_m68k(&self, px: u64) -> u64 {
        let base = (u128::from(px) * u128::from(self.state.variant.m68k_clock_hz()))
            / u128::from(PIXEL_CLOCK_HZ);
        if self.cpu_speed_percent == 100 {
            base as u64
        } else {
            ((base * u128::from(self.cpu_speed_percent)) / 100) as u64
        }
    }

    #[inline]
    fn target_z80(&self, px: u64) -> u64 {
        ((u128::from(px) * u128::from(self.state.variant.z80_clock_hz()))
            / u128::from(PIXEL_CLOCK_HZ)) as u64
    }
}

impl ArcadeDriver for TigeroadBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.state.variant {
            Variant::Tigeroad | Variant::F1DreamBootleg => {
                "MC68000 10 MHz + Z80 3.58 MHz + 2x YM2203 (256x224)".to_owned()
            }
            Variant::Toramich => {
                "MC68000 10 MHz + 2x Z80 3.58 MHz + 2x YM2203 + MSM5205 (256x224)".to_owned()
            }
            Variant::F1Dream => {
                "MC68000 10 MHz + Z80 3.58 MHz + i8751 6 MHz + 2x YM2203 (256x224)".to_owned()
            }
            Variant::Pushman | Variant::Bballs => {
                "MC68000 8 MHz + Z80 5 MHz + MC68705R3 4 MHz + 2x YM2203 (256x224)".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym1_buf.clear();
        self.state.ym2_buf.clear();
        self.state.msm_buf.clear();

        let ym_hz = self.state.variant.ym_clock_hz();
        let sub_slices: u32 = if self.mcu6805.is_some() { 4 } else { 1 };
        let px_per_sub = PIXELS_PER_LINE / u64::from(sub_slices);

        // The frame starts at VBLANK (line 240); no interrupt is raised at power on.
        for i in 0..SCANLINES_PER_FRAME {
            let line = (VBLANK_LINE + i) % SCANLINES_PER_FRAME;
            self.state.in_vblank = !(16..VBLANK_LINE).contains(&line);
            if line == 128 {
                self.state.irq4 = true;
                self.m68k.invalidate_irq_cache();
            } else if line == VBLANK_LINE && self.master_pixels > 0 {
                self.state.irq2 = true;
                self.m68k.invalidate_irq_cache();
            }

            for _ in 0..sub_slices {
                self.master_pixels += px_per_sub;
                // The next slice's events fall just below its first cycle (`crate::frame`).
                let m68k_until = self.target_m68k(self.master_pixels) - 1;
                let z80_until = self.target_z80(self.master_pixels);

                while self.m68k.cycles() < m68k_until {
                    {
                        let mut bus = TigeroadM68kBus(&mut self.state);
                        self.m68k.step(&mut bus);
                    }
                    if self.state.mcu8751_triggered {
                        self.service_f1dream_mcu();
                    }
                }

                // Step i8751 MCU (F-1 Dream).
                if let Some(ref mut mcu) = self.mcu8751 {
                    let target = ((u128::from(self.master_pixels) * u128::from(MCU_8751_MCYCLE_HZ))
                        / u128::from(PIXEL_CLOCK_HZ)) as u64;
                    if mcu.cycles() < target {
                        let mut bus = F1DreamMcuBus(&mut self.state);
                        mcu.run(&mut bus, target);
                    }
                }

                // Step MC68705R3 MCU (Pushman / Bouncing Balls).
                if let Some(ref mut mcu) = self.mcu6805 {
                    let target = ((u128::from(self.master_pixels) * u128::from(MCU_68705_E_HZ))
                        / u128::from(PIXEL_CLOCK_HZ)) as u64;
                    if mcu.cycles() < target {
                        let mut bus = PushmanMcuBus(&mut self.state);
                        mcu.run(&mut bus, target);
                    }
                }

                // Step YM2203 timers + audio samples.
                let ym_num =
                    u128::from(px_per_sub) * u128::from(ym_hz) + u128::from(self.ym_clock_accum);
                let ym_ticks = (ym_num / u128::from(PIXEL_CLOCK_HZ)) as u64;
                self.ym_clock_accum = (ym_num % u128::from(PIXEL_CLOCK_HZ)) as u64;
                self.state.step_ym_clocks(ym_ticks);

                // Step audio Z80.
                {
                    let mut z80_bus = TigeroadAudioZ80Bus(&mut self.state);
                    self.z80.run(&mut z80_bus, z80_until);
                }

                // Step Toramich sample Z80 + MSM5205.
                if let Some(ref mut sz80) = self.sample_z80 {
                    let msm_num = u128::from(px_per_sub) * u128::from(MSM_CLOCK_HZ)
                        + u128::from(self.msm_clock_accum);
                    let msm_ticks = (msm_num / u128::from(PIXEL_CLOCK_HZ)) as u32;
                    self.msm_clock_accum = (msm_num % u128::from(PIXEL_CLOCK_HZ)) as u64;
                    let edges = self.state.msm.step_clocks(msm_ticks);
                    if edges > 0 {
                        self.state.sample_z80_irq = true;
                        if render_audio {
                            let s = self.state.msm.output();
                            for _ in 0..edges {
                                self.state.msm_buf.push(s);
                            }
                        }
                    }
                    let mut sbus = ToramichSampleZ80Bus(&mut self.state);
                    sz80.run(&mut sbus, z80_until);
                }
            }
        }
        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        let num = u128::from(FRAME_PIXELS) * u128::from(DEFAULT_SAMPLE_RATE)
            + u128::from(self.audio_sample_rem);
        let out_frames = (num / u128::from(PIXEL_CLOCK_HZ)) as usize;
        self.audio_sample_rem = (num % u128::from(PIXEL_CLOCK_HZ)) as u64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            super::gfx::mix_resampled_mono_safe(&mut self.mixer, &mut self.state.ym1_buf, 256);
            super::gfx::mix_resampled_mono_safe(&mut self.mixer, &mut self.state.ym2_buf, 256);
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.msm_buf,
                route(1.0, MSM5205),
            );
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = TigeroadM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.z80.reset();
        if let Some(ref mut sz80) = self.sample_z80 {
            sz80.reset();
        }
        if let Some(ref mut mcu) = self.mcu8751 {
            mcu.reset();
            let mut bus = F1DreamMcuBus(&mut self.state);
            mcu.run(&mut bus, 2_000);
        }
        if let Some(ref mut mcu) = self.mcu6805 {
            let mut bus = PushmanMcuBus(&mut self.state);
            mcu.reset(&mut bus);
        }
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
        self.master_pixels = 0;
        self.ym_clock_accum = 0;
        self.msm_clock_accum = 0;
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TGRD", 1, |io, _| {
            self.frame_count.state(io);
            self.master_pixels.state(io);
            self.ym_clock_accum.state(io);
            self.msm_clock_accum.state(io);
            self.audio_sample_rem.state(io);
            self.m68k.state(io);
            self.z80.state(io);
            if let Some(ref mut sz80) = self.sample_z80 {
                sz80.state(io);
            }
            if let Some(ref mut mcu) = self.mcu8751 {
                mcu.state(io);
            }
            if let Some(ref mut mcu) = self.mcu6805 {
                mcu.state(io);
            }
            self.state.wram.state(io);
            self.state.obj_bank.state(io);
            self.state.buffered_spr.state(io);
            self.state.videoram.state(io);
            self.state.pal_raw.state(io);
            if io.loading() {
                for (dst, &raw) in self.state.palette.iter_mut().zip(self.state.pal_raw.iter()) {
                    *dst = decode_xrgb444(raw);
                }
            }
            self.state.scroll_x.state(io);
            self.state.scroll_y.state(io);
            self.state.bgcharbank.state(io);
            self.state.flip_screen.state(io);
            self.state.in_vblank.state(io);
            self.state.z80_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch2.state(io);
            self.state.ym1.state(io);
            self.state.ym2.state(io);
            self.state.ym_sample_rem.state(io);
            self.state.msm.state(io);
            self.state.sample_z80_irq.state(io);
            self.state.mcu8751_p3.state(io);
            self.state.mcu8751_sound_data.state(io);
            self.state.mcu8751_int0.state(io);
            self.state.mcu8751_triggered.state(io);
            self.state.host_semaphore.state(io);
            self.state.mcu_semaphore.state(io);
            self.state.host_latch.state(io);
            self.state.mcu_latch.state(io);
            self.state.mcu_output.state(io);
            self.state.mcu_latch_ctl.state(io);
            self.state.mcu6805_pa_in.state(io);
            self.state.mcu6805_pb_in.state(io);
            self.state.mcu6805_pd_in.state(io);
            self.state.mcu6805_irq.state(io);
            self.state.irq2.state(io);
            self.state.irq4.state(io);
            self.mixer.state(io);
        });
    }
}
