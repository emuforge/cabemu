//! Sega System 16A, System 16B (including System 16C, Korean boards, bootlegs,
//! and ISG Selection Master Type 2006), and System 18 arcade board drivers.
//!
//! Derived from audited MAME `mame0289` (`src/mame/sega/segas16a.cpp`,
//! `segas16b.cpp`, `segas16b_v.cpp`, `segas16b_isgsm.cpp`, `system16.cpp`,
//! `segas18.cpp`, `segas18_v.cpp`, `315_5195.cpp`, `315_5296.cpp`,
//! BSD-3-Clause, Aaron Giles, David Haywood, Nicola Salmoria, Phil Stroffolino,
//! Mirko Buffoni).

use std::collections::BTreeMap;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_oki6295::Oki6295;
use forge_rf5c68::Rf5c68;
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_ym2151::Ym2151;
use forge_ym2413::{Opll, Patches as OpllPatches};

/// Built-in YM2413 (OPLL) ROM instrument table (15 melodic + 3 rhythm patches).
const YM2413_PATCHES: OpllPatches = [
    [0x71, 0x61, 0x1E, 0x17, 0xEF, 0x7F, 0x00, 0x17],
    [0x13, 0x41, 0x1A, 0x0D, 0xF8, 0xF7, 0x23, 0x13],
    [0x13, 0x01, 0x99, 0x00, 0xF2, 0xC4, 0x11, 0x23],
    [0x31, 0x61, 0x0E, 0x07, 0x98, 0x64, 0x70, 0x27],
    [0x22, 0x21, 0x1E, 0x06, 0xBF, 0x76, 0x00, 0x28],
    [0x31, 0x22, 0x16, 0x05, 0xE0, 0x71, 0x0F, 0x18],
    [0x21, 0x61, 0x1D, 0x07, 0x82, 0x8F, 0x10, 0x07],
    [0x23, 0x21, 0x2D, 0x14, 0xFF, 0x7F, 0x00, 0x07],
    [0x41, 0x61, 0x1B, 0x06, 0x64, 0x65, 0x10, 0x17],
    [0x61, 0x61, 0x0B, 0x18, 0x85, 0xFF, 0x81, 0x07],
    [0x13, 0x01, 0x83, 0x11, 0xFA, 0xE4, 0x10, 0x04],
    [0x17, 0x81, 0x23, 0x07, 0xF8, 0xF8, 0x22, 0x12],
    [0x61, 0x50, 0x0C, 0x05, 0xF2, 0xF5, 0x29, 0x42],
    [0x01, 0x01, 0x54, 0x03, 0xC3, 0x92, 0x03, 0x02],
    [0x41, 0x41, 0x89, 0x03, 0xF1, 0xE5, 0x11, 0x13],
    [0x01, 0x01, 0x18, 0x0F, 0xDF, 0xF8, 0x6A, 0x6D],
    [0x01, 0x01, 0x00, 0x00, 0xC8, 0xD8, 0xA7, 0x48],
    [0x05, 0x01, 0x00, 0x00, 0xF8, 0xAA, 0x59, 0x55],
];
use forge_ym2612::Ym2612;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::sega16::crypt315::{
    Compare315_5250, Io315_5296, Mapper315_5195, MapperBusOp, Math315_5248, decode_sega_z80,
    mc8123_decode_rom,
};
use crate::sega16::fd1089::{self, Fd1089Variant};
use crate::sega16::fd1094::Fd1094;
use crate::sega16::manifests_s16::{find_game_meta, find_rom_layout};
use crate::sega16::rom_layout::{SegaGameMeta, unpack_set_roms};
use crate::sega16::segaic16::{
    PaletteMode, SegaPalette, SegaTilemap, SpriteConfig, TileLayer, TilemapType, decode_tiles_3bpp,
    decode_tiles_4bpp, render_sprites_s16a, render_sprites_s16b,
};
use crate::sega16::upd7751::{self, Upd7751};
use crate::sega16::vdp315_5313::Vdp315_5313;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

const SCREEN_W: usize = 320;
const SCREEN_H: usize = 224;
const TOTAL_LINES: usize = 262;
const M68K_CLOCK_HZ: u64 = 10_000_000;
const S16_FRAME_HZ_NUM: u64 = 60;
/// System 16B's pixel clock (25 MHz / 4) and pixel clocks a frame (400 x 262).
const S16B_PIXEL_HZ: u64 = 6_293_700;
const S16B_FRAME_CLOCKS: u64 = 400 * 262;
const AUDIO_FRAMES_PER_VIDEO: usize = (DEFAULT_SAMPLE_RATE as usize) / 60;

// ---------------------------------------------------------------------------
// Shared MC68000 decryption & ROM access helper
// ---------------------------------------------------------------------------

#[derive(Clone)]
enum CpuCrypto {
    Plain,
    Fd1089 { variant: Fd1089Variant, key: Vec<u8> },
    Fd1094 { state: Box<Fd1094> },
    SplitOpcodes { opcodes: Vec<u8> },
}

impl CpuCrypto {
    fn from_machine(
        machine: &str,
        regions: &BTreeMap<String, Vec<u8>>,
        split_opcodes: Option<Vec<u8>>,
    ) -> Self {
        if let Some(opcodes) = split_opcodes {
            return Self::SplitOpcodes { opcodes };
        }
        if let Some(key) = regions.get("maincpu:key") {
            if machine.contains("fd1094") {
                return Self::Fd1094 { state: Box::new(Fd1094::new(key)) };
            }
            if machine.contains("fd1089a") {
                return Self::Fd1089 { variant: Fd1089Variant::A, key: key.clone() };
            }
            if machine.contains("fd1089b") {
                return Self::Fd1089 { variant: Fd1089Variant::B, key: key.clone() };
            }
        }
        Self::Plain
    }

    fn reset(&mut self) {
        if let Self::Fd1094 { state } = self {
            state.reset();
        }
    }

    #[inline]
    fn is_fd1094(&self) -> bool {
        matches!(self, Self::Fd1094 { .. })
    }

    #[inline]
    fn on_irq(&mut self) {
        if let Self::Fd1094 { state } = self {
            state.on_irq();
        }
    }

    #[inline]
    fn begin_instruction(&mut self, pc: u32) {
        if let Self::Fd1094 { state } = self {
            state.begin_instruction(pc);
        }
    }

    #[inline]
    fn end_instruction(&mut self) {
        if let Self::Fd1094 { state } = self {
            state.end_instruction();
        }
    }

    fn apply_reset_vectors(&self, cpu: &mut M68kCpu, rom: &[u8]) {
        if let Self::Fd1094 { state } = self {
            let (ssp, pc) = state.decrypt_reset_vectors(rom);
            cpu.ssp = ssp;
            cpu.pc = pc;
        }
    }

    #[inline]
    fn read_rom_word(&self, rom: &[u8], cpu_addr: u32, rom_off: usize) -> u16 {
        let raw = read_be_u16(rom, rom_off);
        match self {
            Self::Fd1089 { variant, key } => {
                fd1089::decrypt_word(*variant, cpu_addr & 0x00FF_FFFE, raw, key, false)
            }
            Self::Plain | Self::Fd1094 { .. } | Self::SplitOpcodes { .. } => raw,
        }
    }

    #[inline]
    fn read_rom_byte(&self, rom: &[u8], cpu_addr: u32, rom_off: usize) -> u8 {
        let word = self.read_rom_word(rom, cpu_addr & !1, rom_off & !1);
        if (cpu_addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    #[inline]
    fn fetch_rom_byte(&self, rom: &[u8], cpu_addr: u32, rom_off: usize) -> u8 {
        let word = match self {
            Self::Plain => read_be_u16(rom, rom_off & !1),
            Self::Fd1089 { variant, key } => {
                let raw = read_be_u16(rom, rom_off & !1);
                fd1089::decrypt_word(*variant, cpu_addr & 0x00FF_FFFE, raw, key, true)
            }
            Self::Fd1094 { state } => {
                let raw = read_be_u16(rom, rom_off & !1);
                state.decrypt_fetch(cpu_addr & 0x00FF_FFFE, raw)
            }
            Self::SplitOpcodes { opcodes } => {
                let off = rom_off & !1;
                if off + 1 < opcodes.len() {
                    read_be_u16(opcodes, off)
                } else {
                    read_be_u16(rom, off)
                }
            }
        };
        if (cpu_addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    #[inline]
    fn fetch_rom_word(&mut self, rom: &[u8], cpu_addr: u32, rom_off: usize) -> u16 {
        match self {
            Self::Plain => read_be_u16(rom, rom_off),
            Self::Fd1089 { variant, key } => {
                let raw = read_be_u16(rom, rom_off);
                fd1089::decrypt_word(*variant, cpu_addr & 0x00FF_FFFE, raw, key, true)
            }
            Self::Fd1094 { state } => {
                let raw = read_be_u16(rom, rom_off);
                let dec = state.decrypt_fetch_cached(cpu_addr & 0x00FF_FFFE, raw);
                state.observe_fetch(cpu_addr & 0x00FF_FFFE, dec);
                dec
            }
            Self::SplitOpcodes { opcodes } => {
                if rom_off + 1 < opcodes.len() {
                    read_be_u16(opcodes, rom_off)
                } else {
                    read_be_u16(rom, rom_off)
                }
            }
        }
    }
}

impl Stateful for CpuCrypto {
    fn state(&mut self, io: &mut StateIo) {
        if let Self::Fd1094 { state } = self {
            state.state(io);
        }
    }
}

#[inline]
fn read_be_u16(buf: &[u8], off: usize) -> u16 {
    if off + 1 < buf.len() {
        u16::from_be_bytes([buf[off], buf[off + 1]])
    } else if off < buf.len() {
        u16::from(buf[off]) << 8
    } else {
        0xFFFF
    }
}

#[inline]
fn write_word_vec(ram: &mut [u16], byte_off: usize, val: u16) {
    let idx = (byte_off >> 1) % ram.len();
    ram[idx] = val;
}

#[inline]
fn read_word_vec(ram: &[u16], byte_off: usize) -> u16 {
    ram[(byte_off >> 1) % ram.len()]
}

#[inline]
fn read_byte_vec_u16(ram: &[u16], byte_off: usize) -> u8 {
    let w = ram[(byte_off >> 1) % ram.len()];
    if (byte_off & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
}

#[inline]
fn write_byte_vec_u16(ram: &mut [u16], byte_off: usize, val: u8) {
    let idx = (byte_off >> 1) % ram.len();
    if (byte_off & 1) == 0 {
        ram[idx] = (ram[idx] & 0x00FF) | (u16::from(val) << 8);
    } else {
        ram[idx] = (ram[idx] & 0xFF00) | u16::from(val);
    }
}

#[inline]
fn read_be_u16_bytes(ram: &[u8], byte_off: usize) -> u16 {
    let len = ram.len();
    if len < 2 {
        return 0xFFFF;
    }
    let idx = (byte_off & !1) % len;
    u16::from_be_bytes([ram[idx], ram[(idx + 1) % len]])
}

#[inline]
fn write_be_u16_bytes(ram: &mut [u8], byte_off: usize, val: u16) {
    let len = ram.len();
    if len < 2 {
        return;
    }
    let idx = (byte_off & !1) % len;
    let [hi, lo] = val.to_be_bytes();
    ram[idx] = hi;
    ram[(idx + 1) % len] = lo;
}

/// Active-low input snapshot for Sega System 16 / System 18 boards.
#[derive(Clone, Copy, Debug)]
struct SegaPortState {
    service: u8,
    p1: u8,
    p2: u8,
    p3: u8,
    p4: u8,
    dsw1: u8,
    dsw2: u8,
    analog_x1: u8,
    analog_y1: u8,
    analog_x2: u8,
    analog_y2: u8,
    /// The two DIP switch banks with nothing set: MAME's defaults (`dips.tsv`), else 1 coin 1
    /// credit and demo sounds on.
    dsw_default: [u8; 2],
}

/// `game`'s two DIP switch banks as MAME 0.289 reads them with nothing set (`dips.tsv`).
fn mame_dips(game: &str) -> Option<[u8; 2]> {
    include_str!("dips.tsv").lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut f = l.split('\t');
        if f.next()? != game {
            return None;
        }
        let a = u8::from_str_radix(f.next()?, 16).ok()?;
        let b = u8::from_str_radix(f.next()?, 16).ok()?;
        Some([a, b])
    })
}

impl SegaPortState {
    fn for_game(game: &str) -> Self {
        Self { dsw_default: mame_dips(game).unwrap_or([0xFF, 0xFD]), ..Self::default() }
    }
}

impl Default for SegaPortState {
    fn default() -> Self {
        Self {
            service: 0xFF,
            p1: 0xFF,
            p2: 0xFF,
            p3: 0xFF,
            p4: 0xFF,
            dsw1: 0xFF,
            dsw2: 0xFF,
            analog_x1: 0x80,
            analog_y1: 0x80,
            analog_x2: 0x80,
            analog_y2: 0x80,
            dsw_default: [0xFF, 0xFD],
        }
    }
}

impl SegaPortState {
    fn update(&mut self, input: &FrameInput, config: &DriverConfig, is_s18: bool) {
        let p0 = input.pads[0];
        let p1_pad = input.pads[1];
        let p2_pad = input.pads[2];
        let p3_pad = input.pads[3];

        let mut svc = 0xFFu8;
        if p0.has(ArcadePad::COIN) {
            svc &= !0x01;
        }
        if p1_pad.has(ArcadePad::COIN) {
            svc &= !0x02;
        }
        if p0.has(ArcadePad::TEST) {
            svc &= !0x04;
        }
        if p0.has(ArcadePad::SERVICE) || input.service_active {
            svc &= !0x08;
        }
        if p0.has(ArcadePad::START) {
            svc &= !0x10;
        }
        if p1_pad.has(ArcadePad::START) {
            svc &= !0x20;
        }
        if p2_pad.has(ArcadePad::START) {
            svc &= !0x40;
        }
        self.service = svc;

        let encode_pad = |pad: ArcadePad| -> u8 {
            let mut v = 0xFFu8;
            if is_s18 {
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::BTN3) {
                    v &= !0x04;
                }
            } else {
                if pad.has(ArcadePad::BTN3) {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x04;
                }
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x10;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x20;
            }
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x40;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x80;
            }
            v
        };

        self.p1 = encode_pad(p0);
        self.p2 = encode_pad(p1_pad);
        self.p3 = encode_pad(p2_pad);
        self.p4 = encode_pad(p3_pad);

        // Active-low DIPs: Sega default 1 coin / 1 credit (0xFF), Free Play = 0x00 on coinage nibble.
        let mut dsw1 = if input.dip_a != 0 {
            !input.dip_a
        } else if config.dip_a != 0 {
            !config.dip_a
        } else {
            self.dsw_default[0]
        };
        if config.free_play {
            dsw1 &= 0xF0;
        }
        let mut dsw2 = if input.dip_b != 0 {
            !input.dip_b
        } else if config.dip_b != 0 {
            !config.dip_b
        } else {
            self.dsw_default[1]
        };
        match config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw2 = (dsw2 & !0x30) | 0x20,
            Difficulty::Normal => dsw2 = (dsw2 & !0x30) | 0x30,
            Difficulty::Hard => dsw2 = (dsw2 & !0x30) | 0x10,
            Difficulty::Hardest => dsw2 &= !0x30,
        }
        self.dsw1 = dsw1;
        self.dsw2 = dsw2;

        // Pointer / analog axis mapping (0..255).
        let to_u8 = |ax: i16| -> u8 { ((i32::from(ax) + 32768) >> 8).clamp(0, 255) as u8 };
        if input.pointer.on_screen {
            self.analog_x1 = (input.pointer.x.clamp(0.0, 1.0) * 255.0) as u8;
            self.analog_y1 = (input.pointer.y.clamp(0.0, 1.0) * 255.0) as u8;
        } else {
            self.analog_x1 = to_u8(input.axes[0][0]);
            self.analog_y1 = to_u8(input.axes[0][1]);
        }
        self.analog_x2 = to_u8(input.axes[1][0]);
        self.analog_y2 = to_u8(input.axes[1][1]);
    }
}

/// Decodes a Sega System 16 / 18 frame (tilemap + sprites + shadow/highlight) into RGBA8888.
#[allow(clippy::too_many_arguments)]
fn composite_s16_frame(
    tilemap: &SegaTilemap,
    tiles_chunky: &[u8],
    spriteram: &mut [u16],
    sprite_rom: &[u8],
    sprite_cfg: &SpriteConfig,
    palette: &SegaPalette,
    sprite_pal_base: u16,
    is_s16a: bool,
    pen_buf: &mut [u16],
    pri_buf: &mut [u8],
    spr_buf: &mut [u16],
    rgba_out: &mut [u8],
) {
    if !tilemap.display_enable {
        for px in rgba_out.as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 255];
        }
        return;
    }

    if tiles_chunky.len() < 64 {
        pen_buf.fill(0);
        pri_buf.fill(0);
    } else {
        // Background opaque + non-transparent priority (0x00 / 0x01 / 0x02) in one pass
        tilemap.draw_bg_opaque_and_pri(
            tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            0x01,
            0x02,
            pen_buf,
            pri_buf,
        );
    }
    // Foreground pass (priority 0x02 / 0x04)
    tilemap.draw_layer_dual_pri(
        tiles_chunky,
        SCREEN_W,
        SCREEN_H,
        TileLayer::Foreground,
        0x02,
        0x04,
        pen_buf,
        pri_buf,
    );
    // Text pass (priority 0x04 / 0x08)
    tilemap.draw_layer_dual_pri(
        tiles_chunky,
        SCREEN_W,
        SCREEN_H,
        TileLayer::Text,
        0x04,
        0x08,
        pen_buf,
        pri_buf,
    );

    if is_s16a {
        render_sprites_s16a(spriteram, sprite_rom, sprite_cfg, SCREEN_W, SCREEN_H, spr_buf);
    } else {
        render_sprites_s16b(spriteram, sprite_rom, sprite_cfg, SCREEN_W, SCREEN_H, spr_buf);
    }

    let pal_len = palette.raw.len();
    let pal_mask = pal_len - 1;
    let norm_pal = &palette.normal[..pal_len];
    let eff_pal = &palette.effect[..pal_len];
    let dst_pixels = rgba_out.as_chunks_mut::<4>().0;
    if pal_len.is_power_of_two() {
        for (dst, (&bg_pen, (&pri, &spix))) in
            dst_pixels.iter_mut().zip(pen_buf.iter().zip(pri_buf.iter().zip(spr_buf.iter())))
        {
            if spix != 0xFFFF {
                let spri = ((spix >> 10) & 3) as u8;
                if (1u8 << spri) > pri {
                    if (spix & 0x03F0) == 0x03F0 {
                        *dst = eff_pal[usize::from(bg_pen) & pal_mask];
                    } else {
                        *dst = norm_pal[usize::from(sprite_pal_base | (spix & 0x03FF)) & pal_mask];
                    }
                    continue;
                }
            }
            *dst = norm_pal[usize::from(bg_pen) & pal_mask];
        }
    } else {
        for (dst, (&bg_pen, (&pri, &spix))) in
            dst_pixels.iter_mut().zip(pen_buf.iter().zip(pri_buf.iter().zip(spr_buf.iter())))
        {
            if spix != 0xFFFF {
                let spri = ((spix >> 10) & 3) as u8;
                if (1u8 << spri) > pri {
                    if (spix & 0x03F0) == 0x03F0 {
                        *dst = eff_pal[usize::from(bg_pen) % pal_len];
                    } else {
                        *dst = norm_pal[usize::from(sprite_pal_base | (spix & 0x03FF)) % pal_len];
                    }
                    continue;
                }
            }
            *dst = norm_pal[usize::from(bg_pen) % pal_len];
        }
    }
}

// ---------------------------------------------------------------------------
// Minimal i8255 PPI model for System 16A
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct Ppi8255 {
    pa: u8,
    pb: u8,
    pc: u8,
    ctrl: u8,
    obf_pending: bool,
}

impl Default for Ppi8255 {
    fn default() -> Self {
        Self { pa: 0, pb: 0, pc: 0xFF, ctrl: 0, obf_pending: false }
    }
}

impl Ppi8255 {
    fn reset(&mut self) {
        self.pa = 0;
        self.pb = 0;
        self.pc = 0xFF;
        self.ctrl = 0;
        self.obf_pending = false;
    }

    fn effective_pc(&self) -> u8 {
        if (self.ctrl & 0x60) != 0 {
            // Group A Mode 1: PC7 is /OBF (0 while sound byte pending).
            if self.obf_pending { self.pc & !0x80 } else { self.pc | 0x80 }
        } else {
            self.pc
        }
    }

    fn read(&self, reg: u32) -> u8 {
        match reg & 3 {
            0 => self.pa,
            1 => self.pb,
            2 => self.effective_pc(),
            _ => self.ctrl,
        }
    }

    /// Writes PPI register; returns `(pb_changed, pc_changed)`.
    fn write(&mut self, reg: u32, data: u8) -> (bool, bool) {
        match reg & 3 {
            0 => {
                self.pa = data;
                if (self.ctrl & 0x60) != 0 {
                    self.obf_pending = true;
                    return (false, true);
                }
                (false, false)
            }
            1 => {
                self.pb = data;
                (true, false)
            }
            2 => {
                self.pc = data;
                (false, true)
            }
            _ => {
                if (data & 0x80) == 0 {
                    // BSR mode: set/reset bit of Port C.
                    let bit = (data >> 1) & 7;
                    if (data & 1) != 0 {
                        self.pc |= 1 << bit;
                    } else {
                        self.pc &= !(1 << bit);
                    }
                    (false, true)
                } else {
                    self.ctrl = data;
                    self.pa = 0;
                    self.pb = 0;
                    self.pc = 0xFF;
                    self.obf_pending = false;
                    (true, true)
                }
            }
        }
    }

    fn ack_sound_read(&mut self) -> bool {
        if self.obf_pending {
            self.obf_pending = false;
            true
        } else {
            false
        }
    }
}

impl Stateful for Ppi8255 {
    fn state(&mut self, io: &mut StateIo) {
        self.pa.state(io);
        self.pb.state(io);
        self.pc.state(io);
        self.ctrl.state(io);
        self.obf_pending.state(io);
    }
}

// ---------------------------------------------------------------------------
// System 16B uPD7759 slave preamble adapter (5 preamble bytes before script)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct S16bUpd7759 {
    chip: Upd7759,
    md_low: bool,
    reset_active: bool,
    preamble_left: u8,
    drq_clocks: u32,
    nmi_pending: bool,
}

impl Default for S16bUpd7759 {
    fn default() -> Self {
        let mut chip = Upd7759::new(UpdMode::Slave);
        chip.set_reset(true);
        Self {
            chip,
            md_low: false,
            reset_active: true,
            preamble_left: 0,
            drq_clocks: 0,
            nmi_pending: false,
        }
    }
}

impl S16bUpd7759 {
    fn reset(&mut self) {
        self.chip.set_mode(UpdMode::Slave);
        self.chip.set_reset(true);
        self.md_low = false;
        self.reset_active = true;
        self.preamble_left = 0;
        self.drq_clocks = 0;
        self.nmi_pending = false;
    }

    fn write_control(&mut self, data: u8) {
        let new_md_low = (data & 0x80) != 0;
        let new_reset_active = (data & 0x40) == 0;

        // Per MAME segas16b.cpp: md_w before reset_w so simultaneous /RESET low does not start.
        let rising_start = new_md_low && !self.md_low && !self.reset_active && !new_reset_active;
        self.md_low = new_md_low;

        if new_reset_active {
            self.reset_active = true;
            self.chip.set_reset(true);
            self.preamble_left = 0;
            self.drq_clocks = 0;
        } else {
            if self.reset_active {
                self.reset_active = false;
                self.chip.set_reset(false);
            }
            if rising_start && !self.chip.busy() && self.preamble_left == 0 {
                // NEC uPD7759 slave mode requests 5 preamble bytes before the first block header.
                self.preamble_left = 5;
                self.drq_clocks = 70;
                self.chip.start_slave();
            }
        }
    }

    fn write_port(&mut self, data: u8) {
        if self.reset_active {
            return;
        }
        if self.preamble_left > 0 {
            self.preamble_left -= 1;
            self.drq_clocks = 36;
        } else {
            self.chip.write_port(data);
        }
    }

    fn read_status(&self) -> u8 {
        // Active-low /BUSY on real hardware; MAME busy_r() returns 1 when idle, 0 when busy.
        if self.chip.busy() || self.preamble_left > 0 { 0x00 } else { 0x80 }
    }

    fn step_clocks(&mut self, clocks: u32) -> i16 {
        if self.reset_active {
            return 0;
        }
        if self.preamble_left > 0 {
            if self.drq_clocks <= clocks {
                self.drq_clocks = 44;
                self.nmi_pending = true;
            } else {
                self.drq_clocks -= clocks;
            }
            return 0;
        }
        let was_drq = self.chip.drq();
        let sample = self.chip.step_clocks(clocks, &[]);
        if self.chip.drq() && !was_drq {
            self.nmi_pending = true;
        } else if self.chip.drq() {
            if self.drq_clocks <= clocks {
                self.drq_clocks = 64;
                self.nmi_pending = true;
            } else {
                self.drq_clocks -= clocks;
            }
        }
        sample
    }

    fn take_nmi(&mut self) -> bool {
        let p = self.nmi_pending;
        self.nmi_pending = false;
        p
    }
}

impl Stateful for S16bUpd7759 {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.md_low.state(io);
        self.reset_active.state(io);
        self.preamble_left.state(io);
        self.drq_clocks.state(io);
        self.nmi_pending.state(io);
    }
}

// ---------------------------------------------------------------------------
// 1. Sega System 16A Driver (`sega_s16a`)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum S16AIoMode {
    Standard,
    Passsht16a,
    Sdi,
    Sjryukoa,
    Mjleague,
    Aceattaca,
}

struct S16ABoard {
    main_rom: Vec<u8>,
    crypto: CpuCrypto,
    workram: Vec<u8>,
    spriteram: Vec<u16>,
    tilemap: SegaTilemap,
    palette: SegaPalette,
    sprite_cfg: SpriteConfig,
    ppi: Ppi8255,
    sound_rom: Vec<u8>,
    sound_opcodes: Option<Vec<u8>>,
    sound_ram: Vec<u8>,
    ym2151: Ym2151,
    /// The uPD7751 sample player, on the sets that have it.
    upd7751: Option<Upd7751>,
    /// The uPD7751's DAC samples of the running frame.
    dac_buf: Vec<i16>,
    render_audio: bool,
    sound_nmi_line: bool,
    sound_nmi_edge: bool,
    mcu_rom: Vec<u8>,
    has_mcu: bool,
    dumpmtmt_hle: bool,
    mcu_control: u8,
    mcu_int0: bool,
    mcu_int1: bool,
    main_reset_held: bool,
    main_irq_level: u8,
    /// The cycle `main_irq_level` was raised at by the frame's VBLANK.
    main_irq_at: u64,
    video_control: u8,
    read_port: u8,
    mj_input_num: u8,
    io_mode: S16AIoMode,
    ports: SegaPortState,
}

impl S16ABoard {
    /// Runs the uPD7751 to the Z80's cycle `z80_at` (4 MHz).
    fn catch_up_upd7751(&mut self, z80_at: u64) {
        if let Some(u) = &mut self.upd7751 {
            u.run(
                z80_at * upd7751::CYCLES_PER_SECOND / 4_000_000,
                &mut self.dac_buf,
                self.render_audio,
            );
        }
    }

    fn apply_ppi_pb(&mut self, data: u8) {
        if self.io_mode == S16AIoMode::Sjryukoa
            && ((self.video_control ^ data) & 0x04) != 0
            && (data & 0x04) != 0
        {
            self.mj_input_num = (self.mj_input_num + 1) % 6;
        }
        self.video_control = data;
        let flip = (data & 0x80) != 0;
        self.tilemap.flip = flip;
        self.sprite_cfg.flip = flip;
        self.mcu_int1 = (data & 0x40) == 0;
        self.tilemap.display_enable = (data & 0x10) != 0;
    }

    fn apply_ppi_pc(&mut self) {
        let pc = self.ppi.effective_pc();
        let new_nmi = (pc & 0x80) == 0;
        if new_nmi && !self.sound_nmi_line {
            self.sound_nmi_edge = true;
        }
        self.sound_nmi_line = new_nmi;
        self.tilemap.colscroll = (pc & 0x04) == 0;
        self.tilemap.rowscroll = (pc & 0x02) == 0;
    }

    fn read_io_word(&mut self, offset_words: u32) -> u16 {
        let off = offset_words & 0x1FFF;
        let group = off & (0x3000 / 2);
        if group == 0x1000 / 2 {
            match self.io_mode {
                S16AIoMode::Passsht16a => match off & 3 {
                    0 => {
                        self.read_port = 0;
                    }
                    1 => {
                        let p = self.read_port & 3;
                        self.read_port = self.read_port.wrapping_add(1);
                        return match p {
                            0 => u16::from(self.ports.p1),
                            1 => u16::from(self.ports.p2),
                            2 => u16::from(self.ports.p3),
                            _ => u16::from(self.ports.p4),
                        };
                    }
                    _ => {}
                },
                S16AIoMode::Sdi => match off & 3 {
                    1 => {
                        return u16::from(if (self.video_control & 4) != 0 {
                            self.ports.analog_y1
                        } else {
                            self.ports.analog_x1
                        });
                    }
                    3 => {
                        return u16::from(if (self.video_control & 4) != 0 {
                            self.ports.analog_y2
                        } else {
                            self.ports.analog_x2
                        });
                    }
                    _ => {}
                },
                S16AIoMode::Sjryukoa => {
                    if (off & 3) == 1 || (off & 3) == 2 {
                        return 0x00FF;
                    }
                }
                S16AIoMode::Mjleague => {
                    if (off & 3) == 2 {
                        return u16::from(self.ports.analog_x1);
                    }
                }
                S16AIoMode::Aceattaca | S16AIoMode::Standard => {}
            }
        }

        match group {
            0x0000 => u16::from(self.ppi.read(off & 3)),
            0x0800 => match off & 3 {
                0 => u16::from(self.ports.service),
                1 => u16::from(self.ports.p1),
                2 => 0x00FF,
                _ => u16::from(self.ports.p2),
            },
            0x1000 => {
                if (off & 1) != 0 {
                    u16::from(self.ports.dsw2)
                } else {
                    u16::from(self.ports.dsw1)
                }
            }
            _ => 0xFFFF,
        }
    }

    fn write_io_word(&mut self, offset_words: u32, data: u16, write_lo: bool) {
        let off = offset_words & 0x1FFF;
        if (off & (0x3000 / 2)) == 0 && write_lo {
            let (pb_changed, pc_changed) = self.ppi.write(off & 3, data as u8);
            if pb_changed {
                let pb = self.ppi.pb;
                self.apply_ppi_pb(pb);
            }
            if pc_changed {
                self.apply_ppi_pc();
            }
        }
    }

    fn bus_read_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x3FFFFF => {
                let off = (a & 0x03FFFF) as usize;
                self.crypto.read_rom_byte(&self.main_rom, a, off)
            }
            0x400000..=0x7FFFFF => {
                if (a & 0x040000) != 0 {
                    read_byte_vec_u16(&self.spriteram, (a & 0x07FF) as usize)
                } else if (a & 0x010000) != 0 {
                    read_byte_vec_u16(&self.tilemap.textram, (a & 0x0FFF) as usize)
                } else {
                    read_byte_vec_u16(&self.tilemap.tileram, (a & 0x7FFF) as usize)
                }
            }
            0x800000..=0xBFFFFF => {
                if (a & 0x040000) != 0 {
                    let w = self.palette.read_word(((a & 0x0FFF) >> 1) as usize);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                } else if (a & 0x010000) != 0 {
                    read_byte_vec_u16(&self.tilemap.textram, (a & 0x0FFF) as usize)
                } else {
                    read_byte_vec_u16(&self.tilemap.tileram, (a & 0x7FFF) as usize)
                }
            }
            0xC00000..=0xFFFFFF => {
                if (a & 0x070000) == 0x070000 {
                    self.workram[(a & 0x3FFF) as usize]
                } else if (a & 0x060000) == 0x060000 {
                    0xFF
                } else if (a & 0x040000) != 0 {
                    let w = self.read_io_word((a & 0x3FFF) >> 1);
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                } else if (a & 0x010000) != 0 {
                    read_byte_vec_u16(&self.tilemap.textram, (a & 0x0FFF) as usize)
                } else {
                    read_byte_vec_u16(&self.tilemap.tileram, (a & 0x7FFF) as usize)
                }
            }
            _ => 0xFF,
        }
    }

    fn bus_read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x3FFFFF => {
                let off = (a & 0x03FFFF) as usize;
                self.crypto.read_rom_word(&self.main_rom, a, off)
            }
            0x400000..=0x7FFFFF => {
                if (a & 0x040000) != 0 {
                    read_word_vec(&self.spriteram, (a & 0x07FF) as usize)
                } else if (a & 0x010000) != 0 {
                    read_word_vec(&self.tilemap.textram, (a & 0x0FFF) as usize)
                } else {
                    read_word_vec(&self.tilemap.tileram, (a & 0x7FFF) as usize)
                }
            }
            0x800000..=0xBFFFFF => {
                if (a & 0x040000) != 0 {
                    self.palette.read_word(((a & 0x0FFF) >> 1) as usize)
                } else if (a & 0x010000) != 0 {
                    read_word_vec(&self.tilemap.textram, (a & 0x0FFF) as usize)
                } else {
                    read_word_vec(&self.tilemap.tileram, (a & 0x7FFF) as usize)
                }
            }
            0xC00000..=0xFFFFFF => {
                if (a & 0x070000) == 0x070000 {
                    read_be_u16_bytes(&self.workram, (a & 0x3FFF) as usize)
                } else if (a & 0x060000) == 0x060000 {
                    0xFFFF
                } else if (a & 0x040000) != 0 {
                    self.read_io_word((a & 0x3FFF) >> 1)
                } else if (a & 0x010000) != 0 {
                    read_word_vec(&self.tilemap.textram, (a & 0x0FFF) as usize)
                } else {
                    read_word_vec(&self.tilemap.tileram, (a & 0x7FFF) as usize)
                }
            }
            _ => 0xFFFF,
        }
    }

    fn bus_write_byte(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x3FFFFF => {}
            0x400000..=0x7FFFFF => {
                if (a & 0x040000) != 0 {
                    write_byte_vec_u16(&mut self.spriteram, (a & 0x07FF) as usize, val);
                } else if (a & 0x010000) != 0 {
                    write_byte_vec_u16(&mut self.tilemap.textram, (a & 0x0FFF) as usize, val);
                } else {
                    write_byte_vec_u16(&mut self.tilemap.tileram, (a & 0x7FFF) as usize, val);
                }
            }
            0x800000..=0xBFFFFF => {
                if (a & 0x040000) != 0 {
                    let word_off = ((a & 0x0FFF) >> 1) as usize;
                    if (a & 1) == 0 {
                        self.palette.write_word(word_off, u16::from(val) << 8, 0xFF00);
                    } else {
                        self.palette.write_word(word_off, u16::from(val), 0x00FF);
                    }
                } else if (a & 0x010000) != 0 {
                    write_byte_vec_u16(&mut self.tilemap.textram, (a & 0x0FFF) as usize, val);
                } else {
                    write_byte_vec_u16(&mut self.tilemap.tileram, (a & 0x7FFF) as usize, val);
                }
            }
            0xC00000..=0xFFFFFF => {
                if (a & 0x070000) == 0x070000 {
                    self.workram[(a & 0x3FFF) as usize] = val;
                } else if (a & 0x040000) != 0 && (a & 0x060000) != 0x060000 {
                    if (a & 1) == 1 {
                        self.write_io_word((a & 0x3FFF) >> 1, u16::from(val), true);
                    }
                } else if (a & 0x010000) != 0 {
                    write_byte_vec_u16(&mut self.tilemap.textram, (a & 0x0FFF) as usize, val);
                } else {
                    write_byte_vec_u16(&mut self.tilemap.tileram, (a & 0x7FFF) as usize, val);
                }
            }
            _ => {}
        }
    }

    fn bus_write_word(&mut self, addr: u32, val: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x3FFFFF => {}
            0x400000..=0x7FFFFF => {
                if (a & 0x040000) != 0 {
                    write_word_vec(&mut self.spriteram, (a & 0x07FF) as usize, val);
                } else if (a & 0x010000) != 0 {
                    write_word_vec(&mut self.tilemap.textram, (a & 0x0FFF) as usize, val);
                } else {
                    write_word_vec(&mut self.tilemap.tileram, (a & 0x7FFF) as usize, val);
                }
            }
            0x800000..=0xBFFFFF => {
                if (a & 0x040000) != 0 {
                    self.palette.write_word(((a & 0x0FFF) >> 1) as usize, val, 0xFFFF);
                } else if (a & 0x010000) != 0 {
                    write_word_vec(&mut self.tilemap.textram, (a & 0x0FFF) as usize, val);
                } else {
                    write_word_vec(&mut self.tilemap.tileram, (a & 0x7FFF) as usize, val);
                }
            }
            0xC00000..=0xFFFFFF => {
                if (a & 0x070000) == 0x070000 {
                    write_be_u16_bytes(&mut self.workram, (a & 0x3FFF) as usize, val);
                } else if (a & 0x040000) != 0 && (a & 0x060000) != 0x060000 {
                    self.write_io_word((a & 0x3FFF) >> 1, val, true);
                } else if (a & 0x010000) != 0 {
                    write_word_vec(&mut self.tilemap.textram, (a & 0x0FFF) as usize, val);
                } else {
                    write_word_vec(&mut self.tilemap.tileram, (a & 0x7FFF) as usize, val);
                }
            }
            _ => {}
        }
    }

    fn run_dumpmtmt_vblank(&mut self) {
        let mut flag = self.workram[0x200];
        let mut tick = self.workram[0x201];
        let mut sec = self.workram[0x202];
        let mut min = self.workram[0x203];
        if tick == 0 && sec == 0 && min == 0 {
            flag = 1;
        } else if tick != 0 {
            tick -= 1;
        } else {
            tick = 0x40;
            if sec != 0 {
                sec = if (sec & 0x0F) != 0 { sec - 1 } else { (sec - 0x10) + 9 };
            } else {
                sec = 0x59;
                if min != 0 {
                    min -= 1;
                } else {
                    flag = 1;
                }
            }
        }
        self.workram[0x200] = flag;
        self.workram[0x201] = tick;
        self.workram[0x202] = sec;
        self.workram[0x203] = min;
        self.main_irq_level = 4;
    }
}

struct S16AM68kBus<'a>(&'a mut S16ABoard);

impl M68kBus for S16AM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.bus_read_byte(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.bus_read_word(addr)
    }

    fn fetch_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x400000 {
            let off = (a & 0x03FFFF) as usize;
            self.0.crypto.fetch_rom_byte(&self.0.main_rom, a, off)
        } else {
            self.0.bus_read_byte(a)
        }
    }

    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x400000 {
            let off = (a & 0x03FFFF) as usize;
            self.0.crypto.fetch_rom_word(&self.0.main_rom, a, off)
        } else {
            self.0.bus_read_word(a)
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.bus_write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.bus_write_word(addr, val);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.ipl_sampled(at.saturating_sub(4), at)
    }

    /// A level raised at `main_irq_at` is latched from the next cycle on (`crate::m68k::Irqs`).
    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        if sample > self.0.main_irq_at { self.0.main_irq_level } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        // A level raised without a bus write (the MCU, the frame) is asked for again at once.
        if self.0.main_irq_level != 0 { (self.0.main_irq_at + 5).max(at) } else { at }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.crypto.on_irq();
        if !self.0.has_mcu || self.0.dumpmtmt_hle {
            self.0.main_irq_level = 0;
        }
        None
    }
}

struct S16AZ80Bus<'a>(&'a mut S16ABoard);

impl Z80Bus for S16AZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xE800 => {
                if self.0.ppi.ack_sound_read() {
                    self.0.apply_ppi_pc();
                }
                self.0.ppi.pa
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(address - 0xF800)],
            _ => 0xFF,
        }
    }

    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0x8000
            && let Some(op) = &self.0.sound_opcodes
        {
            return op.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, _at)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xF800 {
            self.0.sound_ram[usize::from(address - 0xF800)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xC0 {
            0x00 => self.0.ym2151.read_port((port & 1) as u8),
            0xC0 => {
                if self.0.ppi.ack_sound_read() {
                    self.0.apply_ppi_pc();
                }
                self.0.ppi.pa
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xC0 {
            0x00 => {
                self.0.ym2151.write_port((port & 1) as u8, value);
                if self.0.upd7751.is_some() {
                    self.0.catch_up_upd7751(at);
                    let (ct1, ct2) = (self.0.ym2151.ct1(), self.0.ym2151.ct2());
                    if let Some(u) = &mut self.0.upd7751 {
                        u.control_w(ct1, ct2);
                    }
                }
            }
            0x80 => {
                self.0.catch_up_upd7751(at);
                if let Some(u) = &mut self.0.upd7751 {
                    u.command_w(value);
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sound_nmi_edge {
            self.0.sound_nmi_edge = false;
            true
        } else {
            false
        }
    }
}

struct S16AMcuBus<'a>(&'a mut S16ABoard);

impl Mcs51Bus for S16AMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.0.mcu_rom.get(usize::from(address) % self.0.mcu_rom.len().max(1)).copied().unwrap_or(0)
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        let off = u32::from(address);
        match (self.0.mcu_control >> 3) & 7 {
            0 => {
                if (0x4000..0x8000).contains(&address) {
                    self.0.bus_read_byte(0xC70001 ^ (off & 0x3FFF))
                } else if (0x8000..0xC000).contains(&address) {
                    self.0.bus_read_byte(0xC40001 ^ (off & 0x3FFF))
                } else {
                    0xFF
                }
            }
            1 => {
                if address < 0x8000 {
                    self.0.bus_read_byte(0x400001 ^ (off & 0x7FFF))
                } else if address < 0x9000 {
                    self.0.bus_read_byte(0x410001 ^ (off & 0x0FFF))
                } else {
                    0xFF
                }
            }
            3 => self.0.bus_read_byte(0x840001 ^ (off & 0x0FFF)),
            5 => self.0.main_rom.get(off as usize).copied().unwrap_or(0xFF),
            6 => self.0.main_rom.get(0x10000 + off as usize).copied().unwrap_or(0xFF),
            7 => self.0.main_rom.get(0x20000 + off as usize).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        let off = u32::from(address);
        match (self.0.mcu_control >> 3) & 7 {
            0 => {
                if (0x4000..0x8000).contains(&address) {
                    self.0.bus_write_byte(0xC70001 ^ (off & 0x3FFF), value);
                } else if (0x8000..0xC000).contains(&address) {
                    self.0.bus_write_byte(0xC40001 ^ (off & 0x3FFF), value);
                }
            }
            1 => {
                if address < 0x8000 {
                    self.0.bus_write_byte(0x400001 ^ (off & 0x7FFF), value);
                } else if address < 0x9000 {
                    self.0.bus_write_byte(0x410001 ^ (off & 0x0FFF), value);
                }
            }
            3 => self.0.bus_write_byte(0x840001 ^ (off & 0x0FFF), value),
            _ => {}
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 && !self.0.dumpmtmt_hle {
            self.0.main_reset_held = (value & 0x40) != 0;
            let irq = (!value) & 7;
            self.0.main_irq_level = irq;
            if (value & 0x40) != 0 {
                self.0.tilemap.display_enable = true;
            }
            self.0.mcu_control = value;
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.0.mcu_int1
    }
}

struct SegaS16ADriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    maincpu: M68kCpu,
    soundcpu: Z80Cpu,
    mcu: Mcs51Cpu,
    board: S16ABoard,
    tiles_chunky: Vec<u8>,
    sprite_rom: Vec<u8>,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    spr_buf: Vec<u16>,
    rgba: Vec<u8>,
}

impl SegaS16ADriver {
    fn new(
        desc: &'static RomSetDesc,
        meta: SegaGameMeta,
        regions: BTreeMap<String, Vec<u8>>,
        config: DriverConfig,
    ) -> Self {
        let main_rom = regions.get("maincpu").cloned().unwrap_or_else(|| vec![0; 0x40000]);
        let tiles_raw = regions
            .get("gfx1")
            .or_else(|| regions.get("tiles"))
            .cloned()
            .unwrap_or_else(|| vec![0; 0x18000]);
        let tiles_chunky = decode_tiles_3bpp(&tiles_raw);
        let sprite_rom = regions.get("sprites").cloned().unwrap_or_else(|| vec![0; 0x40000]);
        let sound_rom = regions.get("soundcpu").cloned().unwrap_or_else(|| vec![0; 0x8000]);
        let sound_opcodes = if meta.machine == "system16a_no7751p" {
            let dec_len = sound_rom.len().min(0x8000);
            let (op, _dt) = decode_sega_z80("315-5177", &sound_rom, dec_len, 1, 0);
            Some(op)
        } else {
            None
        };
        let mcu_rom = regions.get("mcu").cloned().unwrap_or_default();
        let dumpmtmt_hle = meta.init == "init_dumpmtmt";
        let has_mcu = !mcu_rom.is_empty() && meta.machine.contains("i8751") && !dumpmtmt_hle;

        let io_mode = match meta.init {
            "init_passsht16a" => S16AIoMode::Passsht16a,
            "init_sdi" => S16AIoMode::Sdi,
            "init_sjryukoa" => S16AIoMode::Sjryukoa,
            "init_mjleague" => S16AIoMode::Mjleague,
            "init_aceattaca" => S16AIoMode::Aceattaca,
            _ => S16AIoMode::Standard,
        };

        let crypto = CpuCrypto::from_machine(meta.machine, &regions, None);
        let tilemap = SegaTilemap::new(TilemapType::Sys16A, 0x000, 0, 1);
        let sprite_cfg = SpriteConfig { xorigin: 189, yorigin: -1, ..SpriteConfig::default() };

        let board = S16ABoard {
            main_rom,
            crypto,
            workram: vec![0; 0x4000],
            spriteram: vec![0; 0x400],
            tilemap,
            palette: SegaPalette::new(2048, PaletteMode::Standard),
            sprite_cfg,
            ppi: Ppi8255::default(),
            sound_rom,
            sound_opcodes,
            sound_ram: vec![0; 0x800],
            ym2151: Ym2151::new(),
            upd7751: if meta.machine.contains("no7751") {
                None
            } else {
                Upd7751::new(
                    regions.get("upd7751").cloned().unwrap_or_default(),
                    regions.get("upd7751data").cloned().unwrap_or_default(),
                )
            },
            dac_buf: Vec::with_capacity(512),
            render_audio: true,
            sound_nmi_line: false,
            sound_nmi_edge: false,
            mcu_rom,
            has_mcu,
            dumpmtmt_hle,
            mcu_control: 0,
            mcu_int0: false,
            mcu_int1: false,
            main_reset_held: false,
            main_irq_level: 0,
            main_irq_at: 0,
            video_control: 0,
            read_port: 0,
            mj_input_num: 0,
            io_mode,
            ports: SegaPortState::for_game(desc.shortname),
        };

        let mut drv = Self {
            desc,
            config,
            maincpu: M68kCpu::new(),
            soundcpu: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8051),
            board,
            tiles_chunky,
            sprite_rom,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(2200),
            pen_buf: vec![0; SCREEN_W * SCREEN_H],
            pri_buf: vec![0; SCREEN_W * SCREEN_H],
            spr_buf: vec![0xFFFF; SCREEN_W * SCREEN_H],
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
        };
        drv.reset();
        drv
    }

    fn reset_maincpu(&mut self) {
        self.board.crypto.reset();
        let mut bus = S16AM68kBus(&mut self.board);
        crate::m68k::reset(&mut self.maincpu, &mut bus);
        self.board.crypto.apply_reset_vectors(&mut self.maincpu, &self.board.main_rom);
    }

    fn step_m68k_until(&mut self, until: u64) {
        // Held in reset, the CPU's time still passes.
        if self.board.main_reset_held {
            self.maincpu.set_cycles(self.maincpu.cycles().max(until));
            return;
        }
        if self.board.crypto.is_fd1094() {
            let trace = crate::trace::active();
            let mut lines = String::new();
            while self.maincpu.cycles() < until {
                let before = trace.then(|| crate::trace::m68k_before(&self.maincpu, &mut lines));
                self.board.crypto.begin_instruction(self.maincpu.pc);
                let mut bus = S16AM68kBus(&mut self.board);
                self.maincpu.step(&mut bus);
                self.board.crypto.end_instruction();
                if let Some(before) = before {
                    crate::trace::m68k_after(&self.maincpu, before, &mut lines);
                }
            }
            if trace {
                crate::trace::write_lines(&lines);
            }
        } else {
            let mut bus = S16AM68kBus(&mut self.board);
            crate::trace::run_m68k(&mut self.maincpu, &mut bus, until, |_| true);
        }
    }
}

impl SegaS16ADriver {
    /// The `S16A` section's fields as version `v` lays them out.
    fn state_fields(&mut self, io: &mut StateIo, v: u32) {
        self.maincpu.state(io);
        self.soundcpu.state(io);
        self.mcu.state(io);
        self.board.crypto.state(io);
        self.board.workram.state(io);
        self.board.spriteram.state(io);
        self.board.tilemap.state(io);
        self.board.palette.state(io);
        self.board.sprite_cfg.state(io);
        self.board.ppi.state(io);
        self.board.sound_ram.state(io);
        self.board.ym2151.state(io);
        // Version 1 had no uPD7751: a loaded one keeps it at power on.
        if v >= 2
            && let Some(u) = self.board.upd7751.as_mut()
        {
            u.state(io);
        }
        self.board.sound_nmi_line.state(io);
        self.board.sound_nmi_edge.state(io);
        self.board.mcu_control.state(io);
        self.board.mcu_int0.state(io);
        self.board.mcu_int1.state(io);
        self.board.main_reset_held.state(io);
        self.board.main_irq_level.state(io);
        self.board.video_control.state(io);
        self.board.read_port.state(io);
        self.board.mj_input_num.state(io);
        self.mixer.state(io);
    }
}

impl ArcadeDriver for SegaS16ADriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Sega System 16A (MC68000 10 MHz + Z80 4 MHz + YM2151)".to_string()
    }

    fn reset(&mut self) {
        self.board.spriteram.fill(0);
        self.board.tilemap.reset();
        self.board.palette.reset();
        self.board.ppi.reset();
        self.board.sound_ram.fill(0);
        self.board.ym2151.reset();
        if let Some(u) = self.board.upd7751.as_mut() {
            u.reset();
        }
        self.board.sound_nmi_line = false;
        self.board.sound_nmi_edge = false;
        self.board.mcu_control = 0;
        self.board.mcu_int0 = false;
        self.board.mcu_int1 = false;
        self.board.main_reset_held = false;
        self.board.main_irq_level = 0;
        self.board.video_control = 0;
        self.board.read_port = 0;
        self.board.mj_input_num = 0;
        let cycles = self.soundcpu.cycles();
        self.soundcpu = crate::z80::power_on();
        self.soundcpu.set_cycles(cycles);
        self.mcu.reset();
        self.mixer.reset();
        self.reset_maincpu();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.ports.update(input, &self.config, false);
        self.board.dac_buf.clear();
        self.board.render_audio = render_audio;

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.maincpu.cycles(),
            M68K_CLOCK_HZ * speed_pct / 100,
            S16_FRAME_HZ_NUM,
            1,
        );
        let (z80_start, z80_end) =
            crate::frame::bounds_rate(self.soundcpu.cycles(), 4_000_000, S16_FRAME_HZ_NUM, 1);
        let m68k_frame = m68k_end - (m68k_start + 1) as u64;
        let z80_frame = z80_end - (z80_start + 1) as u64;
        let mcu_frame: u64 = 6_000_000 / 12 / S16_FRAME_HZ_NUM;
        // YM2151 native rate = 4_000_000 / 64 = 62_500 Hz -> ~1042 samples/frame
        let ym_total_samples: usize = 1042;
        self.ym_buf.clear();

        let slices: usize = if self.board.has_mcu { TOTAL_LINES } else { 64 };
        let mcu_start = self.mcu.cycles();

        // A frame starts at VBLANK (`crate::frame`).
        for s in 0..slices {
            let last = s + 1 == slices;
            let part = |n: u64| (n * (s as u64 + 1)) / (slices as u64);
            let m68k_target =
                if last { m68k_end } else { crate::frame::at(m68k_start, part(m68k_frame)) };
            let z80_target =
                if last { z80_end } else { crate::frame::at(z80_start, part(z80_frame)) };
            let mcu_target = mcu_start + part(mcu_frame);

            if s == 0 && m68k_start >= 0 {
                if self.board.dumpmtmt_hle {
                    self.board.run_dumpmtmt_vblank();
                } else if self.board.has_mcu {
                    self.board.mcu_int0 = true;
                } else {
                    self.board.main_irq_level = 4;
                }
                self.board.main_irq_at = m68k_start as u64;
            } else if s == 1 && self.board.has_mcu {
                self.board.mcu_int0 = false;
            }

            if self.board.has_mcu {
                let was_held = self.board.main_reset_held;
                let mut mbus = S16AMcuBus(&mut self.board);
                self.mcu.run(&mut mbus, mcu_target);
                if was_held && !self.board.main_reset_held {
                    self.reset_maincpu();
                }
            }

            self.step_m68k_until(m68k_target);

            let mut zbus = S16AZ80Bus(&mut self.board);
            self.soundcpu.run(&mut zbus, z80_target);
            self.board.catch_up_upd7751(z80_target);

            let ym_target = (ym_total_samples * (s + 1)) / slices;
            let ym_prev = (ym_total_samples * s) / slices;
            for _ in ym_prev..ym_target {
                let (l, r) = self.board.ym2151.step_sample();
                if render_audio {
                    // The board's speaker is mono: the YM2151's two outputs are summed.
                    self.ym_buf.push(((i32::from(l) + i32::from(r)) >> 1) as i16);
                }
            }
        }

        if render_video {
            composite_s16_frame(
                &self.board.tilemap,
                &self.tiles_chunky,
                &mut self.board.spriteram,
                &self.sprite_rom,
                &self.board.sprite_cfg,
                &self.board.palette,
                0x400,
                true,
                &mut self.pen_buf,
                &mut self.pri_buf,
                &mut self.spr_buf,
                &mut self.rgba,
            );
        }

        self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO);
        if render_audio {
            // MAME `segas16a.cpp` routes the YM2151 at 0.43 and the DAC at 0.4. forge-ym2151 sums
            // its channels at a quarter of the operator scale (4 x 0.43, times 2 for the mean of
            // its outputs); a DAC sample here spans its full swing, MAME's unsigned DAC half that.
            self.mixer.mix_resampled_mono(&self.ym_buf, 881);
            if !self.board.dac_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.board.dac_buf, 51);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S16A", 2, |io, v| self.state_fields(io, v));
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.workram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.board.workram.len());
        self.board.workram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.workram)
    }
}

// ---------------------------------------------------------------------------
// 2. Sega System 16B / System 16C / Bootleg / ISGSM Driver (`sega_s16b`)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum S16BRomBoard {
    Board5358Small,
    Board5358,
    Board5521,
    Board5704,
    Board5797,
    Korean,
    BootlegFlat,
    Isgsm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum S16BIoMode {
    Standard,
    Aceattac,
    Dunkshot,
    Hwchamp,
    Passshtj,
    Sdi,
    Sjryuko,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum S16BMcuSim {
    None,
    Wb3,
    Tturf,
}

#[derive(Clone, Debug, Default)]
struct IsgsmState {
    bios_rom: Vec<u8>,
    cart_rom: Vec<u8>,
    decomp_ram: Vec<u8>,
    read_xor: u8,
    is_shinfz: bool,
    bank_game: bool,
    cart_addrlatch: u16,
    cart_addr: u32,
    data_type: u8,
    data_addr: u32,
    data_mode: u8,
    addr_latch: u16,
    security_value: u32,
    security_latch: u16,
    rle_pos: u8,
    rle_ctrl: u8,
    rle_latched: bool,
    rle_byte: u8,
    tiles_dirty: bool,
}

impl IsgsmState {
    fn reset(&mut self) {
        self.decomp_ram.fill(0);
        self.bank_game = false;
        self.cart_addrlatch = 0;
        self.cart_addr = 0;
        self.data_type = 0;
        self.data_addr = 0;
        self.data_mode = 0;
        self.addr_latch = 0;
        self.security_value = 0;
        self.security_latch = 0;
        self.rle_pos = 8;
        self.rle_ctrl = 0;
        self.rle_latched = false;
        self.rle_byte = 0;
        self.tiles_dirty = false;
    }

    fn shinfz_security(v: u32) -> u32 {
        const BITS: [u8; 32] = [
            19, 20, 25, 26, 15, 0, 16, 2, 8, 9, 13, 14, 31, 21, 7, 18, 11, 30, 22, 17, 3, 4, 12,
            28, 29, 5, 27, 10, 23, 24, 1, 6,
        ];
        let mut out = 0u32;
        for (i, &b) in BITS.iter().enumerate() {
            out |= ((v >> b) & 1) << (31 - i);
        }
        out
    }

    fn bitswap16(v: u16, bits: [u8; 16]) -> u16 {
        let mut out = 0u16;
        for (i, &b) in bits.iter().enumerate() {
            out |= ((v >> b) & 1) << (15 - i);
        }
        out
    }

    fn decrypt_bios(raw: &[u8]) -> Vec<u8> {
        let mut out = vec![0u8; raw.len().max(0x20000)];
        let words = 0x20000 / 2;
        for addr in 0..words {
            let w = read_be_u16(raw, addr * 2);
            let dec = Self::bitswap16(w, [6, 14, 4, 2, 12, 10, 8, 0, 1, 9, 11, 13, 3, 5, 7, 15]);
            let dst = (addr ^ 0x4127) * 2;
            out[dst..dst + 2].copy_from_slice(&dec.to_be_bytes());
        }
        out
    }

    fn decrypt_cart(raw: &[u8], is_shinfz: bool) -> Vec<u8> {
        // The cart regions are 2 MiB (shinfz) and 4 MiB (tetrbx, 512 KiB of it loaded); reads wrap
        // at the region's size (MAME segas16b_isgsm.cpp).
        let len = if is_shinfz { 0x200000 } else { 0x80000 };
        let region = if is_shinfz { 0x200000 } else { 0x400000 };
        let mut out = vec![0u8; raw.len().max(region)];
        let words = len / 2;
        for addr in 0..words {
            let w = read_be_u16(raw, addr * 2);
            let (dec, xor_addr) = if is_shinfz {
                (
                    Self::bitswap16(w, [8, 4, 12, 3, 6, 7, 1, 0, 15, 11, 5, 14, 10, 2, 9, 13]),
                    addr ^ 0x68956,
                )
            } else {
                (
                    Self::bitswap16(w, [4, 0, 12, 5, 7, 3, 1, 14, 10, 11, 9, 6, 15, 2, 13, 8]),
                    addr ^ 0x2A6E6,
                )
            };
            let dst = xor_addr * 2;
            if dst + 1 < out.len() {
                out[dst..dst + 2].copy_from_slice(&dec.to_be_bytes());
            }
        }
        out
    }
}

impl Stateful for IsgsmState {
    fn state(&mut self, io: &mut StateIo) {
        self.decomp_ram.state(io);
        self.bank_game.state(io);
        self.cart_addrlatch.state(io);
        self.cart_addr.state(io);
        self.data_type.state(io);
        self.data_addr.state(io);
        self.data_mode.state(io);
        self.addr_latch.state(io);
        self.security_value.state(io);
        self.security_latch.state(io);
        self.rle_pos.state(io);
        self.rle_ctrl.state(io);
        self.rle_latched.state(io);
        self.rle_byte.state(io);
    }
}

struct S16BBoard {
    romboard: S16BRomBoard,
    io_mode: S16BIoMode,
    mcu_sim: S16BMcuSim,
    disable_blanking: bool,
    sprite_pal_base: u16,
    is_korean_ym2413: bool,
    is_atomicp: bool,
    korean_irq_divisor: u8,
    korean_irq_count: u8,
    is_lockonph: bool,
    is_fpointbl: bool,
    main_rom: Vec<u8>,
    crypto: CpuCrypto,
    mapper: Mapper315_5195,
    use_mapper: bool,
    workram: Vec<u8>,
    spriteram: Vec<u16>,
    tilemap: SegaTilemap,
    palette: SegaPalette,
    sprite_cfg: SpriteConfig,
    multiplier: Math315_5248,
    cmptimer_1: Compare315_5250,
    cmptimer_2: Compare315_5250,
    sound_rom: Vec<u8>,
    sound_opcodes: Option<Vec<u8>>,
    sound_ram: Vec<u8>,
    sound_bank_off: usize,
    sound_latch: u8,
    sound_irq_pending: bool,
    sound_halted: bool,
    ym2151: Ym2151,
    ym2413: Opll,
    ym2413_clocks: u64,
    upd7759: S16bUpd7759,
    /// Philko's Lock On board plays its speech on an MSM6295 where Sega's has the uPD7759.
    oki: Option<PhilkoOki>,
    mcu_rom: Vec<u8>,
    has_mcu: bool,
    main_irq_level: u8,
    /// The cycle `main_irq_level` was raised at by the frame's VBLANK.
    main_irq_at: u64,
    /// Frames run since power on, for the sound chips' share of each frame.
    frames: u64,
    main_spin_cycles: u64,
    mj_input_num: u8,
    mj_last_val: u8,
    last_rom_word: u16,
    bootleg_scroll: Vec<u16>,
    bootleg_page: Vec<u16>,
    tiles_raw: Vec<u8>,
    tiles_chunky: Vec<u8>,
    sprite_rom: Vec<u8>,
    isgsm: Option<IsgsmState>,
    ports: SegaPortState,
}

impl S16BBoard {
    fn reset_sprite_banks(&mut self) {
        const DEFAULT_BANKS: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        const ALT_BANKS: [u8; 16] =
            [0, 255, 255, 255, 255, 255, 255, 3, 255, 255, 255, 2, 255, 1, 0, 255];
        self.sprite_cfg.banks =
            if matches!(self.romboard, S16BRomBoard::Board5358 | S16BRomBoard::Board5358Small) {
                ALT_BANKS
            } else {
                DEFAULT_BANKS
            };
    }

    fn read_io_word(&mut self, offset_words: u32) -> u16 {
        let off = offset_words & 0x1FFF;
        let group = off & (0x3000 / 2);

        if group == 0x3000 / 2 {
            match self.io_mode {
                S16BIoMode::Dunkshot => {
                    let v = match (off / 2) & 7 {
                        0 => self.ports.analog_x1,
                        1 => self.ports.analog_y1,
                        2 => self.ports.analog_x2,
                        3 => self.ports.analog_y2,
                        _ => 0x80,
                    };
                    return (u16::from(v) << 4) >> (8 * (off & 1));
                }
                S16BIoMode::Passshtj => {
                    return match off & 3 {
                        0 => u16::from(self.ports.p1),
                        1 => u16::from(self.ports.p2),
                        2 => u16::from(self.ports.p3),
                        _ => u16::from(self.ports.p4),
                    };
                }
                S16BIoMode::Sdi => {
                    return match (off / 2) & 3 {
                        0 => u16::from(self.ports.analog_x1),
                        1 => u16::from(self.ports.analog_y1),
                        2 => u16::from(self.ports.analog_x2),
                        _ => u16::from(self.ports.analog_y2),
                    };
                }
                S16BIoMode::Hwchamp => {
                    if (off & (0x30 / 2)) == (0x30 / 2) {
                        return 0x00F0;
                    }
                    return 0x0080;
                }
                S16BIoMode::Aceattac => return 0x00FF,
                _ => {}
            }
        }

        if self.io_mode == S16BIoMode::Sjryuko
            && group == 0x1000 / 2
            && ((off & 3) == 1 || (off & 3) == 2)
        {
            return 0x00FF;
        }

        match group {
            0x0800 => match off & 3 {
                0 => u16::from(self.ports.service),
                1 => u16::from(self.ports.p1),
                2 => 0x00FF,
                _ => u16::from(if self.is_atomicp { 0x2F } else { self.ports.p2 }),
            },
            0x1000 => {
                if (off & 1) != 0 {
                    u16::from(self.ports.dsw1)
                } else {
                    u16::from(self.ports.dsw2)
                }
            }
            _ => self.last_rom_word,
        }
    }

    fn write_io_word(&mut self, offset_words: u32, data: u16) {
        let off = offset_words & 0x1FFF;
        let group = off & (0x3000 / 2);
        if group == 0 {
            if self.io_mode == S16BIoMode::Sjryuko {
                let d = data as u8;
                if ((self.mj_last_val ^ d) & 4) != 0 && (d & 4) != 0 {
                    self.mj_input_num = (self.mj_input_num + 1) % 6;
                }
                self.mj_last_val = d;
            }
            let flip = (data & 0x40) != 0;
            self.tilemap.flip = flip;
            self.sprite_cfg.flip = flip;
            if !self.disable_blanking {
                self.tilemap.display_enable = (data & 0x20) != 0;
            }
        }
    }

    fn rom_5797_math_read(&mut self, offset_words: u32) -> u16 {
        let off = offset_words & 0x1FFF;
        match off & (0x3000 / 2) {
            0x0000 => self.multiplier.read(off),
            0x0800 => self.cmptimer_1.read(off),
            _ => self.last_rom_word,
        }
    }

    fn rom_5797_math_write(&mut self, offset_words: u32, data: u16, mask: u16) {
        let off = offset_words & 0x1FFF;
        match off & (0x3000 / 2) {
            0x0000 => self.multiplier.write(off, data, mask),
            0x0800 => self.cmptimer_1.write(off, data, mask),
            0x1000 if (mask & 0x00FF) != 0 => {
                self.tilemap.set_bank((off & 1) as usize, (data & 7) as u8);
            }
            _ => {}
        }
    }

    fn upd7759_control_w(&mut self, data: u8) {
        self.upd7759.write_control(data);
        let bank_area = self.sound_rom.len().saturating_sub(0x10000);
        if bank_area > 0 {
            let mut bankoffs = 0usize;
            match self.romboard {
                S16BRomBoard::Board5358 | S16BRomBoard::Board5358Small => {
                    if (data & 0x04) == 0 {
                        bankoffs = 0x00000;
                    }
                    if (data & 0x08) == 0 {
                        bankoffs = 0x10000;
                    }
                    if (data & 0x10) == 0 {
                        bankoffs = 0x20000;
                    }
                    if (data & 0x20) == 0 {
                        bankoffs = 0x30000;
                    }
                    bankoffs += usize::from(data & 0x03) * 0x4000;
                }
                S16BRomBoard::Board5797 => {
                    bankoffs = usize::from((data & 0x08) >> 3) * 0x40000
                        + usize::from((data & 0x10) >> 4) * 0x20000
                        + usize::from(data & 0x07) * 0x04000;
                }
                _ => {
                    bankoffs = usize::from((data & 0x08) >> 3) * 0x20000
                        + usize::from(data & 0x07) * 0x04000;
                }
            }
            self.sound_bank_off = 0x10000 + (bankoffs % bank_area);
        }
    }

    fn isgsm_data_w(&mut self, raw_data: u16) {
        let Some(isg) = self.isgsm.as_mut() else {
            return;
        };
        let mut data = (raw_data & 0xFF) as u8;
        if (isg.data_type & 0x10) == 0 {
            let shift = ((isg.data_type >> 5) & 7).wrapping_sub(1) & 7;
            data = data.rotate_left(u32::from(shift));
        }

        let mut bytes_to_write = 1usize;
        if (isg.data_mode & 0x04) != 0 {
            if !isg.rle_latched {
                if isg.rle_pos == 8 {
                    isg.rle_ctrl = data;
                    isg.rle_pos = 0;
                    bytes_to_write = 0;
                } else {
                    if ((isg.rle_ctrl << isg.rle_pos) & 0x80) == 0 {
                        // The run's byte is written once as it is latched, then `count + 2` times
                        // (MAME segas16b_isgsm.cpp `data_w`).
                        isg.rle_byte = data;
                        isg.rle_latched = true;
                    } else {
                        bytes_to_write = 1;
                    }
                    isg.rle_pos += 1;
                }
            } else {
                isg.rle_latched = false;
                bytes_to_write = usize::from(data) + 2;
                data = isg.rle_byte;
            }
        }

        let target = isg.data_type & 0x0F;
        let post_rot = (isg.data_type & 0x10) != 0;
        let post_shift = ((isg.data_type >> 5) & 7).wrapping_sub(1) & 7;
        let mode = isg.data_mode;

        for _ in 0..bytes_to_write {
            if (mode & 0x08) != 0 {
                isg.data_addr = isg.data_addr.wrapping_add(1) & 0x0FFF_FFFF;
            } else {
                isg.data_addr = isg.data_addr.wrapping_sub(1) & 0x0FFF_FFFF;
            }
            // MAME keeps the 68000's regions (sprites, maincpu) as native 16-bit words and the BIOS
            // writes their bytes there, so a byte lands at `addr ^ 1` of the big-endian image.
            let addr = if matches!(target, 0 | 3) {
                isg.data_addr as usize ^ 1
            } else {
                isg.data_addr as usize
            };
            let dst: Option<&mut Vec<u8>> = match target {
                0 => Some(&mut self.sprite_rom),
                1 => {
                    isg.tiles_dirty = true;
                    Some(&mut self.tiles_raw)
                }
                2 => Some(&mut self.sound_rom),
                3 => Some(&mut self.main_rom),
                _ => None,
            };
            if let Some(buf) = dst
                && addr < buf.len()
            {
                let mut b = match mode & 3 {
                    0 => data,
                    1 => buf[addr] ^ data,
                    2 => buf[addr] | data,
                    _ => buf[addr] & data,
                };
                if post_rot {
                    b = b.rotate_left(u32::from(post_shift));
                }
                buf[addr] = b;
            }
        }
    }

    fn execute_mapper_bus_op(&mut self, op: MapperBusOp) {
        match op {
            MapperBusOp::WriteWord { addr, val } => self.bus_write_word(addr, val),
            MapperBusOp::ReadWord { addr } => {
                let val = self.bus_read_word(addr);
                self.mapper.finish_read_word(val);
            }
        }
    }

    fn rom_offset_for_region(&self, region: usize, off: u32) -> Option<usize> {
        match (self.romboard, region) {
            (S16BRomBoard::Board5358Small, 0) => Some((off & 0x01FFFF) as usize),
            (S16BRomBoard::Board5358Small, 1) => Some(0x10000 + (off & 0x01FFFF) as usize),
            (S16BRomBoard::Board5358Small, 2) => Some(0x20000 + (off & 0x01FFFF) as usize),
            (S16BRomBoard::Board5358, 0) => Some((off & 0x01FFFF) as usize),
            (S16BRomBoard::Board5358, 1) => Some(0x20000 + (off & 0x01FFFF) as usize),
            (S16BRomBoard::Board5358, 2) => Some(0x40000 + (off & 0x01FFFF) as usize),
            (S16BRomBoard::Board5521 | S16BRomBoard::Board5704, 0) => {
                Some((off & 0x03FFFF) as usize)
            }
            (S16BRomBoard::Board5521 | S16BRomBoard::Board5704, 1) => {
                Some(0x40000 + (off & 0x03FFFF) as usize)
            }
            (S16BRomBoard::Board5797, 0) => Some((off & 0x07FFFF) as usize),
            (S16BRomBoard::Korean, 0) => Some((off & 0x03FFFF) as usize),
            _ => None,
        }
    }

    fn bus_read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if !self.use_mapper {
            return self.flat_read_word(a);
        }
        if let Some((region, off)) = self.mapper.lookup_region(a) {
            match region {
                7 => return self.read_io_word((off & 0x3FFF) >> 1),
                6 => return self.palette.read_word(((off & 0x0FFF) >> 1) as usize),
                5 => {
                    if (off & 0x10000) != 0 {
                        return read_word_vec(&self.tilemap.textram, (off & 0x0FFF) as usize);
                    }
                    return read_word_vec(&self.tilemap.tileram, (off & 0xFFFF) as usize);
                }
                4 => return read_word_vec(&self.spriteram, (off & 0x07FF) as usize),
                3 => {
                    return read_be_u16_bytes(
                        &self.workram,
                        (off as usize) & (self.workram.len() - 1),
                    );
                }
                2 => match self.romboard {
                    S16BRomBoard::Board5358Small | S16BRomBoard::Board5358 => {
                        if let Some(ro) = self.rom_offset_for_region(2, off)
                            && ro < self.main_rom.len()
                        {
                            return self.crypto.read_rom_word(&self.main_rom, a, ro);
                        }
                        return self.last_rom_word;
                    }
                    S16BRomBoard::Board5797 => return self.cmptimer_2.read((off & 0xFFFF) >> 1),
                    S16BRomBoard::Board5521 | S16BRomBoard::Board5704 => return self.last_rom_word,
                    S16BRomBoard::Korean => {} // unmapped -> falls through to mapper
                    _ => return self.last_rom_word,
                },
                1 => match self.romboard {
                    S16BRomBoard::Board5797 => return self.rom_5797_math_read((off & 0x3FFF) >> 1),
                    S16BRomBoard::Korean => return self.last_rom_word,
                    _ => {
                        if let Some(ro) = self.rom_offset_for_region(1, off)
                            && ro < self.main_rom.len()
                        {
                            return self.crypto.read_rom_word(&self.main_rom, a, ro);
                        }
                        return self.last_rom_word;
                    }
                },
                0 => {
                    if let Some(ro) = self.rom_offset_for_region(0, off)
                        && ro < self.main_rom.len()
                    {
                        return self.crypto.read_rom_word(&self.main_rom, a, ro);
                    }
                    return self.last_rom_word;
                }
                _ => {}
            }
        }
        let lo = self.mapper.read_reg(a >> 1);
        (self.last_rom_word & 0xFF00) | u16::from(lo)
    }

    fn bus_read_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if !self.use_mapper {
            let w = self.flat_read_word(a & !1);
            return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
        }
        if let Some((region, off)) = self.mapper.lookup_region(a) {
            match region {
                3 => return self.workram[(off as usize) & (self.workram.len() - 1)],
                0..=2 => {
                    if let Some(ro) = self.rom_offset_for_region(region, off)
                        && ro < self.main_rom.len()
                    {
                        return self.crypto.read_rom_byte(&self.main_rom, a, ro);
                    }
                }
                _ => {}
            }
        }
        let w = self.bus_read_word(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn bus_fetch_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if !self.use_mapper {
            if self.romboard != S16BRomBoard::Isgsm && a < self.main_rom.len() as u32 {
                return self.crypto.fetch_rom_byte(&self.main_rom, a, a as usize);
            }
            return self.bus_read_byte(a);
        }
        if let Some((region, off)) = self.mapper.lookup_region(a)
            && matches!(region, 0..=2)
            && let Some(ro) = self.rom_offset_for_region(region, off)
            && ro < self.main_rom.len()
        {
            return self.crypto.fetch_rom_byte(&self.main_rom, a, ro);
        }
        self.bus_read_byte(a)
    }

    fn bus_fetch_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if !self.use_mapper {
            if self.romboard == S16BRomBoard::Isgsm {
                let w = self.flat_read_word(a);
                self.last_rom_word = w;
                return w;
            }
            if a < self.main_rom.len() as u32 {
                self.last_rom_word = read_be_u16(&self.main_rom, a as usize);
                return self.crypto.fetch_rom_word(&self.main_rom, a, a as usize);
            }
            return self.flat_read_word(a);
        }
        if let Some((region, off)) = self.mapper.lookup_region(a)
            && matches!(region, 0..=2)
            && let Some(ro) = self.rom_offset_for_region(region, off)
            && ro < self.main_rom.len()
        {
            self.last_rom_word = read_be_u16(&self.main_rom, ro);
            return self.crypto.fetch_rom_word(&self.main_rom, a, ro);
        }
        let w = self.bus_read_word(a);
        self.last_rom_word = w;
        w
    }

    fn bus_write_word_masked(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if !self.use_mapper {
            self.flat_write_word_masked(a, val, mask);
            return;
        }
        if let Some((region, off)) = self.mapper.lookup_region(a) {
            match region {
                7 => {
                    self.write_io_word((off & 0x3FFF) >> 1, val);
                    return;
                }
                6 => {
                    self.palette.write_word(((off & 0x0FFF) >> 1) as usize, val, mask);
                    return;
                }
                5 => {
                    if (off & 0x10000) != 0 {
                        let idx = ((off & 0x0FFF) >> 1) as usize;
                        self.tilemap.textram[idx] =
                            (self.tilemap.textram[idx] & !mask) | (val & mask);
                    } else {
                        let idx = ((off & 0xFFFF) >> 1) as usize;
                        self.tilemap.tileram[idx] =
                            (self.tilemap.tileram[idx] & !mask) | (val & mask);
                    }
                    return;
                }
                4 => {
                    let idx = ((off & 0x07FF) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
                    return;
                }
                3 => {
                    let wmask = self.workram.len() - 1;
                    let idx = (off as usize) & wmask & !1;
                    if (mask & 0xFF00) != 0 {
                        self.workram[idx] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.workram[(idx + 1) & wmask] = val as u8;
                    }
                    return;
                }
                2 => match self.romboard {
                    S16BRomBoard::Board5521 | S16BRomBoard::Board5704 => {
                        if (mask & 0x00FF) != 0 {
                            self.tilemap.set_bank(((off >> 1) & 1) as usize, (val & 7) as u8);
                        }
                        return;
                    }
                    S16BRomBoard::Board5797 => {
                        self.cmptimer_2.write((off & 0xFFFF) >> 1, val, mask);
                        return;
                    }
                    S16BRomBoard::Korean => {} // unmapped -> falls through to mapper
                    _ => return,               // ROM write ignored (do not fall through to mapper)
                },
                1 => match self.romboard {
                    S16BRomBoard::Board5797 => {
                        self.rom_5797_math_write((off & 0x3FFF) >> 1, val, mask);
                        return;
                    }
                    S16BRomBoard::Korean => {
                        if (mask & 0xFF00) != 0 {
                            let val8 = (val >> 8) as u8;
                            if ((off >> 1) & 1) == 0 {
                                self.ym2413.write_address(val8, self.ym2413_clocks);
                            } else {
                                self.ym2413.write_data(val8, self.ym2413_clocks);
                            }
                        }
                        return;
                    }
                    _ => return, // ROM write ignored
                },
                0 => return, // ROM write ignored
                _ => {}
            }
        }
        if (mask & 0x00FF) != 0 {
            if let Some(op) = self.mapper.write_reg(a >> 1, val as u8) {
                self.execute_mapper_bus_op(op);
            }
            if !self.has_mcu && self.mapper.mcu_irq_level != 0 {
                self.main_irq_level = self.mapper.mcu_irq_level;
            }
        }
    }

    fn bus_write_word(&mut self, addr: u32, val: u16) {
        self.bus_write_word_masked(addr, val, 0xFFFF);
    }

    fn bus_write_byte(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            self.bus_write_word_masked(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.bus_write_word_masked(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn flat_read_word(&mut self, a: u32) -> u16 {
        if self.romboard == S16BRomBoard::Isgsm {
            match a {
                0x000000..=0x0FFFFF => {
                    if let Some(isg) = &self.isgsm {
                        if isg.bank_game {
                            return read_be_u16(&self.main_rom, a as usize);
                        }
                        return read_be_u16(
                            &isg.bios_rom,
                            (a as usize) % isg.bios_rom.len().max(2),
                        );
                    }
                    0xFFFF
                }
                0x200000..=0x23FFFF => {
                    if let Some(isg) = &self.isgsm {
                        return read_be_u16_bytes(&isg.decomp_ram, (a - 0x200000) as usize);
                    }
                    0xFFFF
                }
                0x400000..=0x40FFFF => read_word_vec(&self.tilemap.tileram, (a & 0xFFFF) as usize),
                0x410000..=0x410FFF => read_word_vec(&self.tilemap.textram, (a & 0x0FFF) as usize),
                0x440000..=0x4407FF => read_word_vec(&self.spriteram, (a & 0x07FF) as usize),
                0x840000..=0x840FFF => self.palette.read_word(((a & 0x0FFF) >> 1) as usize),
                0xC40000..=0xC43FFF => self.read_io_word((a & 0x3FFF) >> 1),
                0xE80000 => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        isg.cart_addr = isg.cart_addr.wrapping_add(1);
                        let sz = isg.cart_rom.len().max(2);
                        // cart_rom holds big-endian words, so byte n is the cart's byte n (MAME reads
                        // `rgn[n ^ 1]` from its byte-swapped copy).
                        let idx = (isg.cart_addr as usize) & (sz - 1);
                        return u16::from(isg.cart_rom[idx] ^ isg.read_xor);
                    }
                    0xFFFF
                }
                0xE80002 => 0x0000, // CARDDSW: game 0 selected
                0xE80008 => self.isgsm.as_ref().map_or(0, |i| (i.security_value >> 16) as u16),
                0xE8000A => self.isgsm.as_ref().map_or(0, |i| i.security_value as u16),
                0xEE0000..=0xEFFFFF => self
                    .isgsm
                    .as_ref()
                    .map_or(0xFFFF, |i| read_be_u16(&i.cart_rom, (a - 0xEE0000) as usize)),
                0xFFC000..=0xFFFFFF => read_be_u16_bytes(&self.workram, (a - 0xFFC000) as usize),
                _ => 0xFFFF,
            }
        } else {
            // Flat bootlegs (`lockonph`, `fpointbl`, `system16b_split`, `system16.cpp`)
            match a {
                0x000000..=0x0BFFFF if a < self.main_rom.len() as u32 => {
                    read_be_u16(&self.main_rom, a as usize)
                }
                0x400000..=0x40FFFF => read_word_vec(&self.tilemap.tileram, (a & 0xFFFF) as usize),
                0x410000..=0x410FFF => read_word_vec(&self.tilemap.textram, (a & 0x0FFF) as usize),
                0x440000..=0x440FFF => read_word_vec(&self.spriteram, (a & 0x07FF) as usize),
                0x600000..=0x601FFF if self.is_fpointbl => match a {
                    0x600000 => u16::from(self.ports.dsw2),
                    0x600002 => u16::from(self.ports.dsw1),
                    0x601000 => u16::from(self.ports.service),
                    0x601002 => u16::from(self.ports.p1),
                    0x601004 => u16::from(self.ports.p2),
                    _ => 0xFFFF,
                },
                0x840000..=0x841FFF => self.palette.read_word(((a & 0x1FFF) >> 1) as usize),
                0xC40000..=0xC43FFF => {
                    if self.is_lockonph {
                        match a {
                            0xC41000 => u16::from(self.ports.p1),
                            0xC41002 => u16::from(self.ports.p2),
                            0xC41004 => u16::from(self.ports.service),
                            0xC42000 => u16::from(self.ports.dsw1),
                            0xC42002 => u16::from(self.ports.dsw2),
                            _ => 0xFFFF,
                        }
                    } else {
                        self.read_io_word((a & 0x3FFF) >> 1)
                    }
                }
                0xC46000..=0xC4601F => read_word_vec(&self.bootleg_scroll, (a - 0xC46000) as usize),
                0xC46020..=0xC46027 => read_word_vec(&self.bootleg_page, (a - 0xC46020) as usize),
                0xFF0000..=0xFFFFFF => {
                    read_be_u16_bytes(&self.workram, (a as usize) & (self.workram.len() - 1))
                }
                _ => 0xFFFF,
            }
        }
    }

    fn flat_write_word_masked(&mut self, a: u32, val: u16, mask: u16) {
        if self.romboard == S16BRomBoard::Isgsm {
            match a {
                0x200000..=0x23FFFF => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        let idx = (a - 0x200000) as usize;
                        if (mask & 0xFF00) != 0 {
                            isg.decomp_ram[idx] = (val >> 8) as u8;
                        }
                        if (mask & 0x00FF) != 0 {
                            isg.decomp_ram[idx + 1] = val as u8;
                        }
                    }
                }
                0x3F0000..=0x3FFFFF => {
                    if (mask & 0x00FF) != 0 {
                        self.tilemap.set_bank(((a >> 1) & 1) as usize, (val & 7) as u8);
                    }
                }
                0x400000..=0x40FFFF => {
                    let idx = ((a & 0xFFFF) >> 1) as usize;
                    self.tilemap.tileram[idx] = (self.tilemap.tileram[idx] & !mask) | (val & mask);
                }
                0x410000..=0x410FFF => {
                    let idx = ((a & 0x0FFF) >> 1) as usize;
                    self.tilemap.textram[idx] = (self.tilemap.textram[idx] & !mask) | (val & mask);
                }
                0x440000..=0x4407FF => {
                    let idx = ((a & 0x07FF) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
                }
                0x840000..=0x840FFF => {
                    self.palette.write_word(((a & 0x0FFF) >> 1) as usize, val, mask)
                }
                0xC40000..=0xC43FFF => self.write_io_word((a & 0x3FFF) >> 1, val),
                0xE00000 => self.isgsm_data_w(val),
                0xE00002 => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        isg.data_type = val as u8;
                    }
                }
                0xE00004 => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        isg.addr_latch = val;
                    }
                }
                0xE00006 => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        isg.data_mode = (isg.addr_latch >> 12) as u8;
                        isg.data_addr = u32::from(val) | (u32::from(isg.addr_latch & 0x0FFF) << 16);
                        isg.rle_pos = 8;
                        isg.rle_ctrl = 0;
                        isg.rle_latched = false;
                    }
                }
                0xE80004 => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        isg.cart_addrlatch = val;
                    }
                }
                0xE80006 => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        isg.cart_addr = u32::from(val) | (u32::from(isg.cart_addrlatch) << 16);
                    }
                }
                0xE80008 => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        isg.security_latch = val;
                    }
                }
                0xE8000A => {
                    if let Some(isg) = self.isgsm.as_mut() {
                        let raw = u32::from(val) | (u32::from(isg.security_latch) << 16);
                        isg.security_value =
                            if isg.is_shinfz { IsgsmState::shinfz_security(raw) } else { raw };
                    }
                }
                0xFE0006 => {
                    self.sound_latch = val as u8;
                    self.sound_irq_pending = true;
                }
                0xFE0008 => {
                    self.sound_halted = val != 0;
                }
                0xFE000A => {
                    if val != 0
                        && let Some(isg) = self.isgsm.as_mut()
                    {
                        isg.bank_game = true;
                    }
                }
                0xFFC000..=0xFFFFFF => {
                    let idx = (a - 0xFFC000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.workram[idx] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.workram[idx + 1] = val as u8;
                    }
                }
                _ => {}
            }
            return;
        }

        match a {
            0x123406 | 0x600006 | 0x777706 | 0xC42006 => {
                if (mask & 0x00FF) != 0 {
                    self.sound_latch = val as u8;
                    self.sound_irq_pending = true;
                }
            }
            0x3F0000..=0x3FFFFF => {
                if (mask & 0x00FF) != 0 {
                    self.tilemap.set_bank(((a >> 1) & 1) as usize, (val & 7) as u8);
                }
            }
            0x400000..=0x40FFFF => {
                let idx = ((a & 0xFFFF) >> 1) as usize;
                self.tilemap.tileram[idx] = (self.tilemap.tileram[idx] & !mask) | (val & mask);
            }
            0x410000..=0x410FFF => {
                let idx = ((a & 0x0FFF) >> 1) as usize;
                self.tilemap.textram[idx] = (self.tilemap.textram[idx] & !mask) | (val & mask);
            }
            0x440000..=0x440FFF => {
                let idx = ((a & 0x07FF) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            0x840000..=0x841FFF => {
                self.palette.write_word(((a & 0x1FFF) >> 1) as usize, val, mask);
            }
            0xC40000..=0xC43FFF => self.write_io_word((a & 0x3FFF) >> 1, val),
            0xC46000..=0xC4601F => {
                let idx = ((a - 0xC46000) >> 1) as usize;
                self.bootleg_scroll[idx] = (self.bootleg_scroll[idx] & !mask) | (val & mask);
            }
            0xC46020..=0xC46027 => {
                let idx = ((a - 0xC46020) >> 1) as usize;
                self.bootleg_page[idx] = (self.bootleg_page[idx] & !mask) | (val & mask);
            }
            0xFF0000..=0xFFFFFF => {
                let wmask = self.workram.len() - 1;
                let idx = (a as usize) & wmask & !1;
                if (mask & 0xFF00) != 0 {
                    self.workram[idx] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.workram[(idx + 1) & wmask] = val as u8;
                }
            }
            _ => {}
        }
    }

    fn run_mcu_sim_vblank(&mut self) {
        match self.mcu_sim {
            S16BMcuSim::Wb3 => {
                self.main_irq_level = 4;
                let temp = read_be_u16_bytes(&self.workram, 0x0008);
                if (temp & 0x00FF) != 0 {
                    self.mapper.write_reg(0x03, (temp >> 8) as u8);
                    write_be_u16_bytes(&mut self.workram, 0x0008, temp & 0xFF00);
                }
            }
            S16BMcuSim::Tturf => {
                self.main_irq_level = 4;
                let temp = read_be_u16_bytes(&self.workram, 0x01D0);
                if (temp & 0xFF00) != 0 {
                    self.mapper.write_reg(0x03, temp as u8);
                    write_be_u16_bytes(&mut self.workram, 0x01D0, temp & 0x00FF);
                }
                write_be_u16_bytes(&mut self.workram, 0x01E6, u16::from(self.ports.service) << 8);
                write_be_u16_bytes(&mut self.workram, 0x01E8, u16::from(self.ports.p1) << 8);
                write_be_u16_bytes(&mut self.workram, 0x01EA, u16::from(self.ports.p2) << 8);
            }
            S16BMcuSim::None => {}
        }
    }
}

struct S16BM68kBus<'a>(&'a mut S16BBoard);

impl M68kBus for S16BM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.bus_read_byte(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.bus_read_word(addr)
    }

    fn fetch_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.bus_fetch_byte(addr)
    }

    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.bus_fetch_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.bus_write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.bus_write_word(addr, val);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.ipl_sampled(at.saturating_sub(4), at)
    }

    /// A level raised at `main_irq_at` is latched from the next cycle on (`crate::m68k::Irqs`).
    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        if sample > self.0.main_irq_at { self.0.main_irq_level } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        // A level raised without a bus write (the MCU, the frame) is asked for again at once.
        if self.0.main_irq_level != 0 { (self.0.main_irq_at + 5).max(at) } else { at }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.crypto.on_irq();
        self.0.main_irq_level = 0;
        self.0.mapper.mcu_irq_level = 0;
        None
    }
}

/// The MSM6295 of Philko's Lock On board: 1 MHz, pin 7 low (MAME `segas16b.cpp`, `lockonph`).
struct PhilkoOki {
    chip: Oki6295,
    rom: Vec<u8>,
    /// Master clocks not yet turned into a sample.
    clocks: u32,
}

impl PhilkoOki {
    const CLOCK_HZ: u64 = 1_000_000;

    /// Runs `clocks` master clocks, pushing each sample made into `out`.
    fn run(&mut self, clocks: u32, out: &mut Vec<i16>, render: bool) {
        self.clocks += clocks;
        let per = self.chip.clocks_per_sample();
        while self.clocks >= per {
            self.clocks -= per;
            let s = self.chip.step_sample(&self.rom);
            if render {
                out.push(s);
            }
        }
    }
}

struct S16BZ80Bus<'a>(&'a mut S16BBoard);

impl Z80Bus for S16BZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xF7FF if self.0.oki.is_some() => {
                self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xDFFF => {
                let off = self.0.sound_bank_off + usize::from(address - 0x8000);
                self.0.sound_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xE000 if self.0.is_fpointbl => {
                self.0.sound_irq_pending = false;
                self.0.sound_latch
            }
            0xE800 => {
                if self.0.use_mapper {
                    self.0.mapper.sound_read()
                } else {
                    self.0.sound_irq_pending = false;
                    self.0.sound_latch
                }
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(address - 0xF800)],
            _ => 0xFF,
        }
    }

    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0x8000
            && let Some(op) = &self.0.sound_opcodes
        {
            return op.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, _at)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xF800 {
            self.0.sound_ram[usize::from(address - 0xF800)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xC0 {
            0x00 => self.0.ym2151.read_port((port & 1) as u8),
            0x80 if let Some(oki) = &self.0.oki => oki.chip.read_status(),
            0x80 => self.0.upd7759.read_status(),
            0xC0 => {
                if self.0.use_mapper {
                    self.0.mapper.sound_read()
                } else {
                    self.0.sound_irq_pending = false;
                    self.0.sound_latch
                }
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xC0 {
            0x00 => self.0.ym2151.write_port((port & 1) as u8, value),
            0x40 if self.0.oki.is_some() => {}
            0x80 if let Some(oki) = &mut self.0.oki => oki.chip.write(value, &oki.rom),
            0x40 => self.0.upd7759_control_w(value),
            0x80 => self.0.upd7759.write_port(value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.0.use_mapper { self.0.mapper.to_sound_pending } else { self.0.sound_irq_pending }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        self.0.upd7759.take_nmi()
    }
}

struct S16BMcuBus<'a> {
    board: &'a mut S16BBoard,
    vblank_int0: bool,
}

impl Mcs51Bus for S16BMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.board
            .mcu_rom
            .get(usize::from(address) % self.board.mcu_rom.len().max(1))
            .copied()
            .unwrap_or(0)
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        self.board.mapper.read_reg(u32::from(address & 0x1F))
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        let reg = u32::from(address & 0x1F);
        if let Some(op) = self.board.mapper.write_reg(reg, value) {
            self.board.execute_mapper_bus_op(op);
        }
        if reg == 0x04 && (value & 7) != 7 {
            self.board.main_irq_level = (!value) & 7;
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 1 { self.board.ports.service & latch } else { latch }
    }

    fn write_port(&mut self, port: u8, _value: u8, _at: u64) {
        if port == 1 {
            // Matches MAME segas16b.cpp spin_68k_w: yield 68k briefly to avoid i8751 race.
            self.board.main_spin_cycles = self.board.main_spin_cycles.max(20_000);
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.vblank_int0
    }
}

/// The System 16B sound board's output stage (MAME `nl_segas16b.cpp`): the YM3012 and uPD7759
/// outputs meet in an inverting summer whose feedback is 47 kOhm || 1000 pF, a first-order
/// low-pass at 3.39 kHz, and reach the amplifier through 2.2 uF coupling capacitors, which take
/// out DC (a high-pass near 1.5 Hz). Per channel, at the mixer's rate.
#[derive(Clone, Copy, Debug, Default)]
struct S16bOutputStage {
    lp: [f64; 2],
    hp_in: [f64; 2],
    hp_out: [f64; 2],
}

impl S16bOutputStage {
    fn run(&mut self, rate: u32, samples: &[i16], out: &mut Vec<i16>) {
        let decay = |fc: f64| (-2.0 * std::f64::consts::PI * fc / f64::from(rate)).exp();
        let lp_k = 1.0 - decay(1.0 / (2.0 * std::f64::consts::PI * 47_000.0 * 1.0e-9));
        let hp_k = decay(1.5);
        out.clear();
        for pair in samples.as_chunks::<2>().0 {
            for c in 0..2 {
                self.lp[c] += (f64::from(pair[c]) - self.lp[c]) * lp_k;
                let y = self.lp[c] - self.hp_in[c] + self.hp_out[c] * hp_k;
                self.hp_in[c] = self.lp[c];
                self.hp_out[c] = y;
                out.push(y.round().clamp(-32768.0, 32767.0) as i16);
            }
        }
    }
}

impl Stateful for S16bOutputStage {
    fn state(&mut self, io: &mut StateIo) {
        self.lp.state(io);
        self.hp_in.state(io);
        self.hp_out.state(io);
    }
}

struct SegaS16BDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    maincpu: M68kCpu,
    soundcpu: Z80Cpu,
    mcu: Mcs51Cpu,
    board: S16BBoard,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    upd_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    spr_buf: Vec<u16>,
    rgba: Vec<u8>,
    /// The sound board's output stage, and what it gives.
    out_stage: S16bOutputStage,
    out: Vec<i16>,
}

impl SegaS16BDriver {
    fn new(
        desc: &'static RomSetDesc,
        meta: SegaGameMeta,
        regions: BTreeMap<String, Vec<u8>>,
        config: DriverConfig,
    ) -> Self {
        let is_isgsm = meta.source_driver == "segas16b_isgsm";
        let is_system16_bl = meta.source_driver == "system16";
        let is_lockonph = meta.machine == "lockonph";
        let is_fpointbl = meta.machine == "fpointbl";
        let is_split = meta.machine == "system16b_split";
        let is_korean_ym2413 = meta.machine == "atomicp";
        let is_atomicp = desc.shortname == "atomicp";

        let romboard = if is_isgsm {
            S16BRomBoard::Isgsm
        } else if is_system16_bl || is_lockonph || is_fpointbl || is_split {
            S16BRomBoard::BootlegFlat
        } else if meta.init.contains("5358_small") {
            S16BRomBoard::Board5358Small
        } else if meta.init.contains("5358") {
            S16BRomBoard::Board5358
        } else if meta.init.contains("5521") {
            S16BRomBoard::Board5521
        } else if meta.init.contains("5797") || meta.machine.contains("5797") {
            S16BRomBoard::Board5797
        } else if meta.init.contains("korean") || meta.init.contains("snapper") {
            S16BRomBoard::Korean
        } else {
            S16BRomBoard::Board5704
        };

        let use_mapper = !matches!(romboard, S16BRomBoard::BootlegFlat | S16BRomBoard::Isgsm);
        let io_mode = match meta.init {
            "init_aceattac_5358" => S16BIoMode::Aceattac,
            "init_dunkshot_5358_small" => S16BIoMode::Dunkshot,
            "init_hwchamp_5521" => S16BIoMode::Hwchamp,
            "init_passshtj_5358" | "init_cencourt_5358" => S16BIoMode::Passshtj,
            "init_sdi_5358_small" | "init_defense_5358_small" | "init_exctleag_5358" => {
                S16BIoMode::Sdi
            }
            "init_sjryuko_5358_small" => S16BIoMode::Sjryuko,
            _ => S16BIoMode::Standard,
        };

        let mcu_sim = match meta.init {
            "init_wb3_5704" => S16BMcuSim::Wb3,
            "init_tturf_5704" => S16BMcuSim::Tturf,
            _ => S16BMcuSim::None,
        };

        let main_rom = regions.get("maincpu").cloned().unwrap_or_else(|| vec![0; 0x80000]);
        let tiles_raw = regions
            .get("tiles")
            .or_else(|| regions.get("gfx1"))
            .cloned()
            .unwrap_or_else(|| vec![0; 0x60000]);
        // Lock-On's bootleg board has 4bpp tiles (MAME `gfx_lockonph`).
        let tiles_chunky =
            if is_lockonph { decode_tiles_4bpp(&tiles_raw) } else { decode_tiles_3bpp(&tiles_raw) };
        let sprite_rom = regions.get("sprites").cloned().unwrap_or_else(|| vec![0; 0x80000]);
        let mut sound_rom = regions.get("soundcpu").cloned().unwrap_or_else(|| vec![0; 0x10000]);
        let mut sound_opcodes = None;
        if meta.machine == "system16b_mc8123"
            && let Some(key) = regions.get("soundcpu:key")
        {
            let dec_len = sound_rom.len().min(0x8000);
            let (op, dt) = mc8123_decode_rom(&sound_rom[..dec_len], key);
            sound_rom[..dec_len].copy_from_slice(&dt);
            sound_opcodes = Some(op);
        }

        let mcu_rom = regions.get("mcu").cloned().unwrap_or_default();
        let has_mcu =
            !mcu_rom.is_empty() && meta.machine.contains("i8751") && mcu_sim == S16BMcuSim::None;

        let split_opcodes = regions.get("maincpux").cloned();
        let crypto = CpuCrypto::from_machine(meta.machine, &regions, split_opcodes);

        let tilemap_kind = if matches!(
            meta.init,
            "init_dunkshot_5358_small" | "init_sjryuko_5358_small" | "init_timescan_5358_small"
        ) {
            TilemapType::Sys16BAlt
        } else {
            TilemapType::Sys16B
        };
        let mut tilemap = SegaTilemap::new(tilemap_kind, 0x000, 0, 2);
        if is_lockonph {
            tilemap.color_shift = 4;
        }
        let disable_blanking = matches!(romboard, S16BRomBoard::Korean | S16BRomBoard::BootlegFlat);
        if disable_blanking {
            tilemap.display_enable = true;
        }

        let workram_size = if meta.machine == "system16c" {
            0x40000
        } else if is_lockonph {
            0x10000
        } else {
            0x4000
        };

        let palette_mode = if is_lockonph { PaletteMode::Philko } else { PaletteMode::Standard };
        let palette_entries = if is_lockonph { 4096 } else { 2048 };
        let sprite_pal_base = if is_lockonph { 0x800 } else { 0x400 };

        let isgsm = if is_isgsm {
            let is_shinfz = meta.init == "init_shinfz";
            let bios_raw = regions.get("bios").cloned().unwrap_or_else(|| vec![0; 0x20000]);
            let cart_raw = regions.get("gamecart_rgn").cloned().unwrap_or_else(|| vec![0; 0x80000]);
            Some(IsgsmState {
                bios_rom: IsgsmState::decrypt_bios(&bios_raw),
                cart_rom: IsgsmState::decrypt_cart(&cart_raw, is_shinfz),
                decomp_ram: vec![0; 0x40000],
                read_xor: if is_shinfz { 0x66 } else { 0x73 },
                is_shinfz,
                ..IsgsmState::default()
            })
        } else {
            None
        };

        let mut board = S16BBoard {
            romboard,
            io_mode,
            mcu_sim,
            disable_blanking,
            sprite_pal_base,
            is_korean_ym2413,
            is_atomicp,
            korean_irq_divisor: if meta.init == "init_snapper" { 4 } else { 1 },
            korean_irq_count: 0,
            is_lockonph,
            is_fpointbl,
            main_rom,
            crypto,
            mapper: Mapper315_5195::new(),
            use_mapper,
            workram: vec![0; workram_size],
            spriteram: vec![0; 0x400],
            tilemap,
            palette: SegaPalette::new(palette_entries, palette_mode),
            sprite_cfg: SpriteConfig::default(),
            multiplier: Math315_5248::default(),
            cmptimer_1: Compare315_5250::default(),
            cmptimer_2: Compare315_5250::default(),
            sound_rom,
            sound_opcodes,
            sound_ram: vec![0; 0x800],
            sound_bank_off: 0x10000,
            sound_latch: 0,
            sound_irq_pending: false,
            sound_halted: false,
            ym2151: Ym2151::new(),
            ym2413: Opll::new(&YM2413_PATCHES),
            ym2413_clocks: 0,
            upd7759: S16bUpd7759::default(),
            oki: is_lockonph.then(|| PhilkoOki {
                chip: Oki6295::new(false),
                rom: regions.get("oki").cloned().unwrap_or_default(),
                clocks: 0,
            }),
            mcu_rom,
            has_mcu,
            main_irq_level: 0,
            main_irq_at: 0,
            frames: 0,
            main_spin_cycles: 0,
            mj_input_num: 0,
            mj_last_val: 0,
            last_rom_word: 0xFFFF,
            bootleg_scroll: vec![0; 16],
            bootleg_page: vec![0; 4],
            tiles_raw,
            tiles_chunky,
            sprite_rom,
            isgsm,
            ports: SegaPortState::for_game(desc.shortname),
        };
        board.reset_sprite_banks();

        let mut drv = Self {
            desc,
            config,
            maincpu: M68kCpu::new(),
            soundcpu: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8051),
            board,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(2200),
            upd_buf: Vec::with_capacity(1100),
            oki_buf: Vec::with_capacity(128),
            pen_buf: vec![0; SCREEN_W * SCREEN_H],
            pri_buf: vec![0; SCREEN_W * SCREEN_H],
            spr_buf: vec![0xFFFF; SCREEN_W * SCREEN_H],
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
            out_stage: S16bOutputStage::default(),
            out: Vec::new(),
        };
        drv.reset();
        drv
    }

    fn reset_maincpu(&mut self) {
        self.board.crypto.reset();
        let mut bus = S16BM68kBus(&mut self.board);
        crate::m68k::reset(&mut self.maincpu, &mut bus);
        self.board.crypto.apply_reset_vectors(&mut self.maincpu, &self.board.main_rom);
    }

    fn step_m68k_to(&mut self, until: u64) {
        // Held in reset or yielding to the MCU, the CPU's time still passes.
        if self.board.use_mapper && self.board.mapper.cpu_reset_held {
            self.maincpu.set_cycles(self.maincpu.cycles().max(until));
            return;
        }
        if self.board.main_spin_cycles > 0 {
            let now = self.maincpu.cycles();
            let idle = until.saturating_sub(now).min(self.board.main_spin_cycles);
            self.maincpu.set_cycles(now + idle);
            self.board.main_spin_cycles -= idle;
            if self.board.main_spin_cycles > 0 {
                return;
            }
        }
        if self.board.crypto.is_fd1094() {
            let trace = crate::trace::active();
            let mut lines = String::new();
            while self.maincpu.cycles() < until {
                let before = trace.then(|| crate::trace::m68k_before(&self.maincpu, &mut lines));
                self.board.crypto.begin_instruction(self.maincpu.pc);
                let mut bus = S16BM68kBus(&mut self.board);
                self.maincpu.step(&mut bus);
                self.board.crypto.end_instruction();
                if let Some(before) = before {
                    crate::trace::m68k_after(&self.maincpu, before, &mut lines);
                }
            }
            if trace {
                crate::trace::write_lines(&lines);
            }
        } else {
            let mut bus = S16BM68kBus(&mut self.board);
            crate::trace::run_m68k(&mut self.maincpu, &mut bus, until, |_| true);
        }
    }
}

impl SegaS16BDriver {
    /// The `S16B` section's fields as version `v` lays them out.
    fn state_fields(&mut self, io: &mut StateIo, v: u32) {
        self.maincpu.state(io);
        self.soundcpu.state(io);
        self.mcu.state(io);
        self.board.crypto.state(io);
        self.board.mapper.state(io);
        self.board.workram.state(io);
        self.board.spriteram.state(io);
        self.board.tilemap.state(io);
        self.board.palette.state(io);
        self.board.sprite_cfg.state(io);
        self.board.multiplier.state(io);
        self.board.cmptimer_1.state(io);
        self.board.cmptimer_2.state(io);
        self.board.sound_ram.state(io);
        self.board.sound_bank_off.state(io);
        self.board.sound_latch.state(io);
        self.board.sound_irq_pending.state(io);
        self.board.sound_halted.state(io);
        self.board.ym2151.state(io);
        self.board.ym2413.state(io);
        self.board.ym2413_clocks.state(io);
        self.board.upd7759.state(io);
        self.board.main_irq_level.state(io);
        self.board.main_spin_cycles.state(io);
        self.board.korean_irq_count.state(io);
        self.board.mj_input_num.state(io);
        self.board.mj_last_val.state(io);
        self.board.last_rom_word.state(io);
        self.board.bootleg_scroll.state(io);
        self.board.bootleg_page.state(io);
        if let Some(isg) = self.board.isgsm.as_mut() {
            isg.state(io);
        }
        // Version 1 had neither Lock On's MSM6295 (a loaded one keeps it at power on), the frame
        // count (derived from the main CPU's cycles) nor the output stage (at rest).
        if v >= 2 {
            if let Some(oki) = self.board.oki.as_mut() {
                oki.chip.state(io);
                oki.clocks.state(io);
            }
            self.board.frames.state(io);
        } else if io.loading() {
            let clock =
                if self.board.romboard == S16BRomBoard::Isgsm { 16_000_000 } else { M68K_CLOCK_HZ };
            self.board.frames = crate::frame::index_rate(
                self.maincpu.cycles().saturating_sub(1),
                clock,
                S16B_PIXEL_HZ,
                S16B_FRAME_CLOCKS,
            );
        }
        self.mixer.state(io);
        if v >= 2 {
            self.out_stage.state(io);
        } else if io.loading() {
            self.out_stage = S16bOutputStage::default();
        }
    }
}

impl ArcadeDriver for SegaS16BDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.romboard == S16BRomBoard::Isgsm {
            "ISG Selection Master Type 2006 (System 16B bootleg)".to_string()
        } else {
            "Sega System 16B (MC68000 10 MHz + Z80 5 MHz + YM2151 + uPD7759)".to_string()
        }
    }

    fn reset(&mut self) {
        self.board.mapper.reset();
        self.board.spriteram.fill(0);
        self.board.tilemap.reset();
        if self.board.disable_blanking {
            self.board.tilemap.display_enable = true;
        }
        self.board.palette.reset();
        self.board.reset_sprite_banks();
        self.board.multiplier.reset();
        self.board.cmptimer_1.reset();
        self.board.cmptimer_2.reset();
        self.board.sound_ram.fill(0);
        self.board.sound_bank_off = 0x10000;
        self.board.sound_latch = 0;
        self.board.sound_irq_pending = false;
        self.board.sound_halted = false;
        self.board.ym2151.reset();
        self.board.ym2413 = Opll::new(&YM2413_PATCHES);
        self.board.ym2413_clocks = 0;
        self.board.upd7759.reset();
        self.board.main_irq_level = 0;
        self.board.frames = 0;
        self.board.main_spin_cycles = 0;
        self.board.korean_irq_count = 0;
        self.board.mj_input_num = 0;
        self.board.mj_last_val = 0;
        self.board.last_rom_word = 0xFFFF;
        self.board.bootleg_scroll.fill(0);
        self.board.bootleg_page.fill(0);
        if let Some(isg) = self.board.isgsm.as_mut() {
            isg.reset();
        }
        let cycles = self.soundcpu.cycles();
        self.soundcpu = crate::z80::power_on();
        self.soundcpu.set_cycles(cycles);
        self.mcu.reset();
        self.mixer.reset();
        self.out_stage = S16bOutputStage::default();
        self.reset_maincpu();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.ports.update(input, &self.config, false);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let m68k_clock =
            if self.board.romboard == S16BRomBoard::Isgsm { 16_000_000 } else { M68K_CLOCK_HZ };
        // A frame is 400 x 262 pixel clocks at 25.1748 MHz / 4 (60.054 Hz), as MAME's screen;
        // it is not a whole number of cycles, so each CPU counts frames on its own clock.
        let rate = |cycles: u64, clock: u64| {
            let (s, e) = crate::frame::bounds_rate(cycles, clock, S16B_PIXEL_HZ, S16B_FRAME_CLOCKS);
            (s, e, e - (s + 1) as u64)
        };
        // The YM2151 makes a sample every 64 clocks of 4 MHz and the uPD7759 runs at 640 kHz;
        // each frame takes its share of them, counted from power on.
        let k = self.board.frames;
        self.board.frames += 1;
        let share = |rate: u64| {
            let upto = |k: u64| k * rate * S16B_FRAME_CLOCKS / S16B_PIXEL_HZ;
            upto(k + 1) - upto(k)
        };
        let ym_total_samples: usize =
            if self.board.is_korean_ym2413 { 829 } else { share(62_500) as usize };
        let upd_total_clocks = share(640_000) as u32;
        self.ym_buf.clear();
        self.upd_buf.clear();
        self.oki_buf.clear();

        let slices: usize = if self.board.has_mcu { TOTAL_LINES } else { 128 };
        let (m68k_start, m68k_end, m68k_frame) =
            rate(self.maincpu.cycles(), m68k_clock * speed_pct / 100);
        let (z80_start, z80_end, z80_frame) = rate(self.soundcpu.cycles(), 5_000_000);
        // The i8751 runs at 8 MHz, a machine cycle every 12 clocks.
        let (mcu_start, mcu_end) = crate::frame::bounds_rate(
            self.mcu.cycles(),
            8_000_000,
            S16B_PIXEL_HZ * 12,
            S16B_FRAME_CLOCKS,
        );
        let mcu_frame = mcu_end - (mcu_start + 1) as u64;
        // The frame starts at VBLANK (line 224, `crate::frame`): IRQ 4, then the blank's lines.
        let vblank_slices = (slices * (TOTAL_LINES - 224)) / TOTAL_LINES;
        if m68k_start >= 0 {
            if self.board.mcu_sim != S16BMcuSim::None {
                self.board.run_mcu_sim_vblank();
            } else if !self.board.has_mcu {
                self.board.main_irq_level = 4;
            }
            self.board.main_irq_at = m68k_start as u64;
        }

        for s in 0..slices {
            let last = s + 1 == slices;
            let part = |n: u64| (n * (s as u64 + 1)) / (slices as u64);
            let m68k_target =
                if last { m68k_end } else { crate::frame::at(m68k_start, part(m68k_frame)) };
            let z80_target =
                if last { z80_end } else { crate::frame::at(z80_start, part(z80_frame)) };
            let mcu_target =
                if last { mcu_end } else { crate::frame::at(mcu_start, part(mcu_frame)) };
            let in_vblank = s < vblank_slices;

            if self.board.is_korean_ym2413 {
                self.board.korean_irq_count = self.board.korean_irq_count.wrapping_add(1);
                if self.board.korean_irq_count >= self.board.korean_irq_divisor {
                    self.board.korean_irq_count = 0;
                    if self.board.main_irq_level < 2 {
                        self.board.main_irq_level = 2;
                    }
                }
            }

            if self.board.has_mcu {
                let was_held = self.board.mapper.cpu_reset_held;
                let mut mbus = S16BMcuBus { board: &mut self.board, vblank_int0: in_vblank };
                self.mcu.run(&mut mbus, mcu_target);
                if was_held && !self.board.mapper.cpu_reset_held {
                    self.reset_maincpu();
                }
            }

            self.step_m68k_to(m68k_target);

            if !self.board.is_korean_ym2413 && !self.board.sound_halted {
                let mut zbus = S16BZ80Bus(&mut self.board);
                self.soundcpu.run(&mut zbus, z80_target);
            }

            let ym_target = (ym_total_samples * (s + 1)) / slices;
            let ym_prev = (ym_total_samples * s) / slices;
            if self.board.is_korean_ym2413 {
                // Korean S16B boards (`atomicp`, `snapper`) clock the YM2413 at 5.0 MHz (10 MHz / 2).
                let opll_step = ((5_000_000u64 / 60) * (s as u64 + 1)) / (slices as u64)
                    - ((5_000_000u64 / 60) * (s as u64)) / (slices as u64);
                self.board.ym2413_clocks = self.board.ym2413_clocks.wrapping_add(opll_step);
                self.board.ym2413.run_to(self.board.ym2413_clocks);
                if render_audio {
                    for &s16 in self.board.ym2413.samples() {
                        self.ym_buf.push(s16);
                    }
                }
                self.board.ym2413.clear();
            } else {
                let upd_clocks = ((upd_total_clocks * (s as u32 + 1)) / (slices as u32))
                    .saturating_sub((upd_total_clocks * (s as u32)) / (slices as u32));
                let upd_s = self.board.upd7759.step_clocks(upd_clocks);
                if render_audio {
                    self.upd_buf.push(upd_s);
                }
                if let Some(oki) = &mut self.board.oki {
                    let per_frame = PhilkoOki::CLOCK_HZ * 1000 / 60_054;
                    let n = (per_frame * (s as u64 + 1)) / slices as u64
                        - (per_frame * s as u64) / slices as u64;
                    oki.run(n as u32, &mut self.oki_buf, render_audio);
                }
                for _ in ym_prev..ym_target {
                    let (l, r) = self.board.ym2151.step_sample();
                    if render_audio {
                        // The board's speaker is mono: the YM2151's two outputs are summed.
                        self.ym_buf.push(((i32::from(l) + i32::from(r)) >> 1) as i16);
                    }
                }
            }
        }

        // Re-decode ISGSM dynamically decompressed tiles if written.
        if let Some(isg) = self.board.isgsm.as_mut()
            && isg.tiles_dirty
        {
            isg.tiles_dirty = false;
            self.board.tiles_chunky = decode_tiles_3bpp(&self.board.tiles_raw);
        }

        // Latch System 16B scroll & page registers for the rendered frame.
        self.board.tilemap.latch_16b_values();
        if self.board.is_fpointbl {
            for i in 0..2 {
                let lo = self.board.bootleg_page[i * 2] & 0x0F;
                let hi = self.board.bootleg_page[i * 2 + 1] & 0x0F;
                self.board.tilemap.latched_pages[i] = lo | (hi << 4) | (lo << 8) | (hi << 12);
                self.board.tilemap.latched_xscroll[i] = self.board.bootleg_scroll[i];
                self.board.tilemap.latched_yscroll[i] = self.board.bootleg_scroll[i + 2];
            }
        }

        if render_video {
            composite_s16_frame(
                &self.board.tilemap,
                &self.board.tiles_chunky,
                &mut self.board.spriteram,
                &self.board.sprite_rom,
                &self.board.sprite_cfg,
                &self.board.palette,
                self.board.sprite_pal_base,
                false,
                &mut self.pen_buf,
                &mut self.pri_buf,
                &mut self.spr_buf,
                &mut self.rgba,
            );
        }

        self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO);
        if render_audio {
            // A mono speaker. Lock On routes its YM2151 at 0.5 and its MSM6295 at 0.4 (MAME
            // `segas16b.cpp`; forge's chips at a quarter of MAME's scale, the YM2151 taken as the mean
            // of its outputs). Sega's board goes through MAME's netlist mixer instead; its gains
            // here match MAME's output level, measured on Altered Beast and Golden Axe.
            let ym_gain = if self.board.is_korean_ym2413 {
                400
            } else if self.board.oki.is_some() {
                1024
            } else {
                367
            };
            self.mixer.mix_resampled_mono(&self.ym_buf, ym_gain);
            if !self.upd_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.upd_buf, 123);
            }
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, 410);
            }
        }
        let _ = self.mixer.finish_frame(false);
        // Lock On's board has no such stage (MAME `segas16b.cpp`, `lockonph`).
        if self.board.is_korean_ym2413 || self.board.oki.is_some() {
            self.out.clear();
            self.out.extend_from_slice(self.mixer.samples());
        } else {
            self.out_stage.run(self.mixer.sample_rate(), self.mixer.samples(), &mut self.out);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S16B", 2, |io, v| self.state_fields(io, v));
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.workram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.board.workram.len());
        self.board.workram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.workram)
    }
}

// ---------------------------------------------------------------------------
// 3. Sega System 18 Driver (`sega_s18`)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum S18RomBoard {
    Shadow,
    Board5874,
    Board5987,
    Board837_7525,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum S18CustomIo {
    None,
    Ddcrew4p,
    Lghost,
    Wwally,
}

struct S18Board {
    romboard: S18RomBoard,
    custom_io: S18CustomIo,
    main_rom: Vec<u8>,
    crypto: CpuCrypto,
    mapper: Mapper315_5195,
    io5296: Io315_5296,
    vdp: Vdp315_5313,
    workram: Vec<u8>,
    spriteram: Vec<u16>,
    tilemap: SegaTilemap,
    palette: SegaPalette,
    sprite_cfg: SpriteConfig,
    grayscale_enable: bool,
    vdp_enable: bool,
    vdp_mixing: u8,
    sound_rom: Vec<u8>,
    sound_ram: Vec<u8>,
    sound_bank: u8,
    sound_nmi_edge: bool,
    ym1: Ym2612,
    ym2: Ym2612,
    rf5c68: Rf5c68,
    mcu_rom: Vec<u8>,
    has_mcu: bool,
    main_irq_level: u8,
    /// The cycle `main_irq_level` was raised at by the frame's VBLANK.
    main_irq_at: u64,
    last_rom_word: u16,
    lghost_select: u8,
    lghost_adc_chan: u8,
    lghost_adc_shift: u8,
    num_tile_banks_max: usize,
    num_sprite_banks_max: usize,
    ports: SegaPortState,
}

impl S18Board {
    fn rom_size_half(&self) -> u32 {
        if self.main_rom.len() <= 0x100000 { 0x80000 } else { 0x100000 }
    }

    fn read_vdp_bus_word(&mut self, addr: u32) -> u16 {
        self.bus_read_word(addr & 0x00FF_FFFE)
    }

    fn vdp_read(&mut self, offset_words: u32) -> u16 {
        match offset_words & 7 {
            0 | 1 => self.vdp.read_data(),
            2 | 3 => self.vdp.read_control(),
            4 | 5 => self.vdp.read_hv(0),
            _ => 0xFFFF,
        }
    }

    fn vdp_write(&mut self, offset_words: u32, val: u16) {
        match offset_words & 7 {
            0 | 1 => self.vdp.write_data(val),
            2 | 3 => {
                // Temporarily split borrow via raw local closure pattern:
                // Copy VDP out to run DMA callback safely with zero unsafe code.
                let mut vdp = std::mem::take(&mut self.vdp);
                vdp.write_control(val, |src_addr| self.read_vdp_bus_word(src_addr));
                self.vdp = vdp;
            }
            _ => {}
        }
    }

    fn rom_5874_bank_w(&mut self, data: u8) {
        if matches!(self.romboard, S18RomBoard::Board5874 | S18RomBoard::Shadow) {
            for i in 0..4usize {
                self.tilemap.set_bank(i, (data & 0x0F) * 4 + i as u8);
                self.tilemap.set_bank(4 + i, ((data >> 4) & 0x0F) * 4 + i as u8);
            }
        }
    }

    fn rom_5987_bank_w(&mut self, offset_words: u32, data: u16, mask: u16) {
        if (mask & 0x00FF) == 0 {
            return;
        }
        let off = (offset_words & 0x0F) as usize;
        let mut d = (data & 0xFF) as u8;
        if off < 8 {
            if self.num_tile_banks_max > 0 && usize::from(d) >= self.num_tile_banks_max {
                d = (usize::from(d) % self.num_tile_banks_max) as u8;
            }
            self.tilemap.set_bank(off, d);
        } else {
            let slot = (off - 8) * 2;
            if usize::from(d) >= self.num_sprite_banks_max {
                self.sprite_cfg.banks[slot] = 255;
                self.sprite_cfg.banks[slot + 1] = 255;
            } else {
                self.sprite_cfg.banks[slot] = d.wrapping_mul(2);
                self.sprite_cfg.banks[slot + 1] = d.wrapping_mul(2).wrapping_add(1);
            }
        }
    }

    fn rom_837_7525_bank_w(&mut self, offset_words: u32, data: u16, mask: u16) {
        if (mask & 0x00FF) == 0 {
            return;
        }
        let off = (offset_words & 0x0F) as usize;
        if off < 8 {
            let mut d = (data as u8) & 0x9F;
            if (d & 0x80) != 0 {
                d = d.wrapping_add(0x20);
            }
            self.tilemap.set_bank(off, d & 0x3F);
        }
    }

    fn read_misc_io(&mut self, offset_words: u32) -> u16 {
        let off = offset_words & 0x1FFF;
        match off & (0x3000 / 2) {
            0x0000 | 0x0800 => {
                let ports = self.ports;
                let lo = self.io5296.read(off, |p| match p {
                    0 => ports.p1,
                    1 => ports.p2,
                    2 => ports.p3,
                    4 => ports.service,
                    5 => ports.dsw1,
                    6 => ports.dsw2,
                    _ => 0xFF,
                });
                (self.last_rom_word & 0xFF00) | u16::from(lo)
            }
            0x1000 => 0x00FF,
            _ => match self.custom_io {
                S18CustomIo::Ddcrew4p => match off {
                    0x1810 => u16::from(self.ports.p3),
                    0x1811 => u16::from(self.ports.p4),
                    0x1812 => u16::from(self.ports.service),
                    _ => self.last_rom_word,
                },
                S18CustomIo::Lghost => {
                    if (0x1808..=0x180B).contains(&off) {
                        let sample = match self.lghost_adc_chan & 3 {
                            0 => 255u8.saturating_sub(self.ports.analog_y1),
                            1 => self.ports.analog_x1,
                            2 => 255u8.saturating_sub(self.ports.analog_y2),
                            _ => self.ports.analog_x2,
                        };
                        let bit = (sample >> (7 - (self.lghost_adc_shift & 7))) & 1;
                        self.lghost_adc_shift = self.lghost_adc_shift.wrapping_add(1);
                        return (u16::from(bit) << 7) | 0x7F;
                    }
                    self.last_rom_word
                }
                S18CustomIo::Wwally => {
                    if (0x1800..0x180C).contains(&off) {
                        return if (off & 1) == 0 {
                            u16::from(self.ports.analog_x1)
                        } else {
                            u16::from(self.ports.analog_y1)
                        };
                    }
                    self.last_rom_word
                }
                S18CustomIo::None => self.last_rom_word,
            },
        }
    }

    fn write_misc_io(&mut self, offset_words: u32, data: u16, mask: u16) {
        let off = offset_words & 0x1FFF;
        match off & (0x3000 / 2) {
            0x0000 | 0x0800 => {
                if (mask & 0x00FF) != 0 {
                    let byte = data as u8;
                    let mut pd_out: Option<u8> = None;
                    let mut ph_out: Option<u8> = None;
                    let is_cnt = (off & 0x3F) == 0x0E;
                    self.io5296.write(off, byte, |port, v| {
                        if port == 3 {
                            pd_out = Some(v);
                        } else if port == 7 {
                            ph_out = Some(v);
                        }
                    });
                    if let Some(pd) = pd_out {
                        self.grayscale_enable = (pd & 0x40) == 0;
                        let flip = (pd & 0x20) != 0;
                        self.tilemap.flip = flip;
                        self.sprite_cfg.flip = flip;
                    }
                    if let Some(ph) = ph_out {
                        self.rom_5874_bank_w(ph);
                    }
                    if is_cnt {
                        self.tilemap.display_enable = (byte & 0x02) != 0;
                        self.vdp_enable = (byte & 0x04) != 0;
                    }
                }
            }
            0x1000 => {
                if (mask & 0x00FF) != 0 {
                    self.vdp_mixing = data as u8;
                }
            }
            _ => match self.custom_io {
                S18CustomIo::Lghost => {
                    if (0x1808..=0x180B).contains(&off) {
                        self.lghost_adc_chan = (off & 3) as u8;
                        self.lghost_adc_shift = 0;
                    } else if off == 0x1810 {
                        self.lghost_select = (data & 1) as u8;
                    }
                }
                S18CustomIo::Ddcrew4p | S18CustomIo::Wwally | S18CustomIo::None => {}
            },
        }
    }

    fn execute_mapper_bus_op(&mut self, op: MapperBusOp) {
        match op {
            MapperBusOp::WriteWord { addr, val } => self.bus_write_word_masked(addr, val, 0xFFFF),
            MapperBusOp::ReadWord { addr } => {
                let val = self.bus_read_word(addr);
                self.mapper.finish_read_word(val);
            }
        }
    }

    fn rom_offset_for_region(&self, region: usize, off: u32) -> Option<usize> {
        let half = self.rom_size_half();
        let mask = half - 1;
        match (self.romboard, region) {
            (S18RomBoard::Shadow | S18RomBoard::Board5874, 0) => Some((off & 0x7FFFF) as usize),
            (S18RomBoard::Board5874, 1) => Some(0x80000 + (off & 0x7FFFF) as usize),
            (S18RomBoard::Board5987, 0) => Some((off & mask) as usize),
            (S18RomBoard::Board5987, 1) => Some((half + (off & mask)) as usize),
            (S18RomBoard::Board837_7525, 0) => Some((off & mask) as usize),
            (S18RomBoard::Board837_7525, 1) => Some(0x80000 + (off & 0x7FFFF) as usize),
            _ => None,
        }
    }

    fn bus_read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if let Some((region, off)) = self.mapper.lookup_region(a) {
            match region {
                7 => return self.read_misc_io((off & 0x3FFF) >> 1),
                6 => return self.palette.read_word(((off & 0x0FFF) >> 1) as usize),
                5 => {
                    if (off & 0x10000) != 0 {
                        return read_word_vec(&self.tilemap.textram, (off & 0x0FFF) as usize);
                    }
                    return read_word_vec(&self.tilemap.tileram, (off & 0xFFFF) as usize);
                }
                4 => return read_word_vec(&self.spriteram, (off & 0x07FF) as usize),
                3 => return read_be_u16_bytes(&self.workram, (off & 0x3FFF) as usize),
                2 => match self.romboard {
                    S18RomBoard::Shadow => {} // unmapped -> falls through to mapper
                    _ => return self.vdp_read((off & 0x0F) >> 1),
                },
                1 => match self.romboard {
                    S18RomBoard::Shadow => return self.vdp_read((off & 0x0F) >> 1),
                    _ => {
                        if let Some(ro) = self.rom_offset_for_region(1, off)
                            && ro < self.main_rom.len()
                        {
                            return self.crypto.read_rom_word(&self.main_rom, a, ro);
                        }
                        return self.last_rom_word;
                    }
                },
                0 => {
                    if let Some(ro) = self.rom_offset_for_region(0, off)
                        && ro < self.main_rom.len()
                    {
                        return self.crypto.read_rom_word(&self.main_rom, a, ro);
                    }
                    return self.last_rom_word;
                }
                _ => {}
            }
        }
        let lo = self.mapper.read_reg(a >> 1);
        (self.last_rom_word & 0xFF00) | u16::from(lo)
    }

    fn bus_read_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if let Some((region, off)) = self.mapper.lookup_region(a) {
            match region {
                3 => return self.workram[(off & 0x3FFF) as usize],
                0 | 1 => {
                    if let Some(ro) = self.rom_offset_for_region(region, off)
                        && ro < self.main_rom.len()
                    {
                        return self.crypto.read_rom_byte(&self.main_rom, a, ro);
                    }
                }
                _ => {}
            }
        }
        let w = self.bus_read_word(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn bus_fetch_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if let Some((region, off)) = self.mapper.lookup_region(a)
            && matches!(region, 0 | 1)
            && let Some(ro) = self.rom_offset_for_region(region, off)
            && ro < self.main_rom.len()
        {
            return self.crypto.fetch_rom_byte(&self.main_rom, a, ro);
        }
        self.bus_read_byte(a)
    }

    fn bus_fetch_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if let Some((region, off)) = self.mapper.lookup_region(a)
            && matches!(region, 0 | 1)
            && let Some(ro) = self.rom_offset_for_region(region, off)
            && ro < self.main_rom.len()
        {
            self.last_rom_word = read_be_u16(&self.main_rom, ro);
            return self.crypto.fetch_rom_word(&self.main_rom, a, ro);
        }
        let w = self.bus_read_word(a);
        self.last_rom_word = w;
        w
    }

    fn bus_write_word_masked(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if let Some((region, off)) = self.mapper.lookup_region(a) {
            match region {
                7 => {
                    self.write_misc_io((off & 0x3FFF) >> 1, val, mask);
                    return;
                }
                6 => {
                    self.palette.write_word(((off & 0x0FFF) >> 1) as usize, val, mask);
                    return;
                }
                5 => {
                    if (off & 0x10000) != 0 {
                        let idx = ((off & 0x0FFF) >> 1) as usize;
                        self.tilemap.textram[idx] =
                            (self.tilemap.textram[idx] & !mask) | (val & mask);
                    } else {
                        let idx = ((off & 0xFFFF) >> 1) as usize;
                        self.tilemap.tileram[idx] =
                            (self.tilemap.tileram[idx] & !mask) | (val & mask);
                    }
                    return;
                }
                4 => {
                    let idx = ((off & 0x07FF) >> 1) as usize;
                    self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
                    return;
                }
                3 => {
                    let idx = (off & 0x3FFE) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.workram[idx] = (val >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.workram[idx + 1] = val as u8;
                    }
                    return;
                }
                2 => match self.romboard {
                    S18RomBoard::Shadow => {} // unmapped -> falls through to mapper
                    _ => {
                        self.vdp_write((off & 0x0F) >> 1, val);
                        return;
                    }
                },
                1 => match self.romboard {
                    S18RomBoard::Shadow => {
                        self.vdp_write((off & 0x0F) >> 1, val);
                        return;
                    }
                    S18RomBoard::Board5987 => {
                        self.rom_5987_bank_w(off >> 1, val, mask);
                        return;
                    }
                    S18RomBoard::Board837_7525 => {
                        self.rom_837_7525_bank_w(off >> 1, val, mask);
                        return;
                    }
                    S18RomBoard::Board5874 => return, // ROM write ignored
                },
                0 => return, // ROM write ignored (shdancer stage 2-4 protection!)
                _ => {}
            }
        }
        if (mask & 0x00FF) != 0 {
            let was_pending = self.mapper.to_sound_pending;
            if let Some(op) = self.mapper.write_reg(a >> 1, val as u8) {
                self.execute_mapper_bus_op(op);
            }
            if !was_pending && self.mapper.to_sound_pending {
                self.sound_nmi_edge = true;
            }
            if !self.has_mcu && self.mapper.mcu_irq_level != 0 {
                self.main_irq_level = self.mapper.mcu_irq_level;
            }
        }
    }
}

struct S18M68kBus<'a>(&'a mut S18Board);

impl M68kBus for S18M68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.bus_read_byte(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.bus_read_word(addr)
    }

    fn fetch_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.bus_fetch_byte(addr)
    }

    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.bus_fetch_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            self.0.bus_write_word_masked(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.bus_write_word_masked(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.bus_write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.ipl_sampled(at.saturating_sub(4), at)
    }

    /// A level raised at `main_irq_at` is latched from the next cycle on (`crate::m68k::Irqs`).
    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        if sample > self.0.main_irq_at { self.0.main_irq_level } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        // A level raised without a bus write (the MCU, the frame) is asked for again at once.
        if self.0.main_irq_level != 0 { (self.0.main_irq_at + 5).max(at) } else { at }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.crypto.on_irq();
        self.0.main_irq_level = 0;
        self.0.mapper.mcu_irq_level = 0;
        None
    }
}

struct S18Z80Bus<'a>(&'a mut S18Board);

impl Z80Bus for S18Z80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x9FFF => self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xA000..=0xBFFF => {
                let off = usize::from(self.0.sound_bank) * 0x2000 + usize::from(address - 0xA000);
                self.0.sound_rom.get(off % self.0.sound_rom.len().max(1)).copied().unwrap_or(0xFF)
            }
            0xC000..=0xCFFF => self.0.rf5c68.read_reg((address & 0xFF) as u8),
            0xD000..=0xDFFF => self.0.rf5c68.read_wave_window(address & 0x0FFF),
            0xE000..=0xFFFF => self.0.sound_ram[usize::from(address - 0xE000)],
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xCFFF => self.0.rf5c68.write_reg((address & 0xFF) as u8, value),
            0xD000..=0xDFFF => self.0.rf5c68.write_wave_window(address & 0x0FFF, value),
            0xE000..=0xFFFF => self.0.sound_ram[usize::from(address - 0xE000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xF0 {
            0x80 => self.0.ym1.read_port((port & 3) as u8),
            0x90 => self.0.ym2.read_port((port & 3) as u8),
            0xC0 | 0xD0 => self.0.mapper.sound_read(),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xF0 {
            0x80 => self.0.ym1.write_port((port & 3) as u8, value),
            0x90 => self.0.ym2.write_port((port & 3) as u8, value),
            0xA0 | 0xB0 => self.0.sound_bank = value,
            0xC0 | 0xD0 => self.0.mapper.sound_write(value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.ym1.timer_flag()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sound_nmi_edge {
            self.0.sound_nmi_edge = false;
            true
        } else {
            false
        }
    }
}

struct S18McuBus<'a> {
    board: &'a mut S18Board,
    vblank_int0: bool,
}

impl Mcs51Bus for S18McuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.board
            .mcu_rom
            .get(usize::from(address) % self.board.mcu_rom.len().max(1))
            .copied()
            .unwrap_or(0)
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        self.board.mapper.read_reg(u32::from(address & 0x1F))
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        let reg = u32::from(address & 0x1F);
        let was_pending = self.board.mapper.to_sound_pending;
        if let Some(op) = self.board.mapper.write_reg(reg, value) {
            self.board.execute_mapper_bus_op(op);
        }
        if !was_pending && self.board.mapper.to_sound_pending {
            self.board.sound_nmi_edge = true;
        }
        if reg == 0x04 && (value & 7) != 7 {
            self.board.main_irq_level = (!value) & 7;
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.vblank_int0
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.board.mapper.from_sound_pending
    }
}

struct SegaS18Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    maincpu: M68kCpu,
    soundcpu: Z80Cpu,
    mcu: Mcs51Cpu,
    board: S18Board,
    tiles_chunky: Vec<u8>,
    sprite_rom: Vec<u8>,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    vdp_pens: Vec<u8>,
    vdp_flags: Vec<u8>,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    spr_buf: Vec<u16>,
    rgba: Vec<u8>,
}

impl SegaS18Driver {
    fn new(
        desc: &'static RomSetDesc,
        meta: SegaGameMeta,
        regions: BTreeMap<String, Vec<u8>>,
        config: DriverConfig,
    ) -> Self {
        let romboard = match meta.init {
            "init_generic_shad" => S18RomBoard::Shadow,
            "init_generic_5874" => S18RomBoard::Board5874,
            "init_hamaway" => S18RomBoard::Board837_7525,
            _ => S18RomBoard::Board5987,
        };
        let custom_io = match meta.init {
            "init_ddcrew4p" => S18CustomIo::Ddcrew4p,
            "init_lghost" => S18CustomIo::Lghost,
            "init_wwally" => S18CustomIo::Wwally,
            _ => S18CustomIo::None,
        };

        let main_rom = regions.get("maincpu").cloned().unwrap_or_else(|| vec![0; 0x80000]);
        let tiles_raw = regions.get("tiles").cloned().unwrap_or_else(|| vec![0; 0x60000]);
        let tiles_chunky = decode_tiles_3bpp(&tiles_raw);
        let sprite_rom = regions.get("sprites").cloned().unwrap_or_else(|| vec![0; 0x200000]);
        let sound_rom = regions.get("soundcpu").cloned().unwrap_or_else(|| vec![0; 0x200000]);
        let mcu_rom = regions.get("mcu").cloned().unwrap_or_default();
        let has_mcu = !mcu_rom.is_empty() && meta.machine.contains("i8751");

        let crypto = CpuCrypto::from_machine(meta.machine, &regions, None);
        let tilemap = SegaTilemap::new(TilemapType::Sys16B, 0x000, 0, 8);
        let num_tile_banks_max = (tiles_chunky.len() / 64 / 0x400).max(1);
        let num_sprite_banks_max = (sprite_rom.len() / 0x40000).max(1);

        let board = S18Board {
            romboard,
            custom_io,
            main_rom,
            crypto,
            mapper: Mapper315_5195::new(),
            io5296: Io315_5296::new(),
            vdp: Vdp315_5313::new(),
            workram: vec![0; 0x4000],
            spriteram: vec![0; 0x400],
            tilemap,
            palette: SegaPalette::new(2048, PaletteMode::Standard),
            sprite_cfg: SpriteConfig::default(),
            grayscale_enable: false,
            vdp_enable: false,
            vdp_mixing: 0,
            sound_rom,
            sound_ram: vec![0; 0x2000],
            sound_bank: 0,
            sound_nmi_edge: false,
            ym1: Ym2612::new_ym3438(),
            ym2: Ym2612::new_ym3438(),
            rf5c68: Rf5c68::new(),
            mcu_rom,
            has_mcu,
            main_irq_level: 0,
            main_irq_at: 0,
            last_rom_word: 0xFFFF,
            lghost_select: 0,
            lghost_adc_chan: 0,
            lghost_adc_shift: 0,
            num_tile_banks_max,
            num_sprite_banks_max,
            ports: SegaPortState::for_game(desc.shortname),
        };

        let mut drv = Self {
            desc,
            config,
            maincpu: M68kCpu::new(),
            soundcpu: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8051),
            board,
            tiles_chunky,
            sprite_rom,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(2048),
            pcm_buf: Vec::with_capacity(1024),
            vdp_pens: vec![0; SCREEN_W * SCREEN_H],
            vdp_flags: vec![0; SCREEN_W * SCREEN_H],
            pen_buf: vec![0; SCREEN_W * SCREEN_H],
            pri_buf: vec![0; SCREEN_W * SCREEN_H],
            spr_buf: vec![0xFFFF; SCREEN_W * SCREEN_H],
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
        };
        drv.reset();
        drv
    }

    fn reset_maincpu(&mut self) {
        self.board.crypto.reset();
        let mut bus = S18M68kBus(&mut self.board);
        crate::m68k::reset(&mut self.maincpu, &mut bus);
        self.board.crypto.apply_reset_vectors(&mut self.maincpu, &self.board.main_rom);
    }

    fn step_m68k_cycles(&mut self, slice_cycles: u64) {
        if self.board.mapper.cpu_reset_held {
            self.maincpu.set_cycles(self.maincpu.cycles() + slice_cycles);
            return;
        }
        if slice_cycles == 0 {
            return;
        }
        let until = self.maincpu.cycles().saturating_add(slice_cycles);
        if self.board.crypto.is_fd1094() {
            let trace = crate::trace::active();
            let mut lines = String::new();
            while self.maincpu.cycles() < until {
                let before = trace.then(|| crate::trace::m68k_before(&self.maincpu, &mut lines));
                self.board.crypto.begin_instruction(self.maincpu.pc);
                let mut bus = S18M68kBus(&mut self.board);
                self.maincpu.step(&mut bus);
                self.board.crypto.end_instruction();
                if let Some(before) = before {
                    crate::trace::m68k_after(&self.maincpu, before, &mut lines);
                }
            }
            if trace {
                crate::trace::write_lines(&lines);
            }
        } else {
            let mut bus = S18M68kBus(&mut self.board);
            crate::trace::run_m68k(&mut self.maincpu, &mut bus, until, |_| true);
        }
    }

    fn render_frame(&mut self) {
        if !self.board.tilemap.display_enable {
            for px in self.rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 255];
            }
            return;
        }

        let vdplayer = (self.board.vdp_mixing >> 1) & 3;
        let vdppri = if (self.board.vdp_mixing & 1) != 0 { 1u8 << vdplayer } else { 0 };
        let vdp_on = self.board.vdp_enable;

        let draw_vdp_layer =
            |vdp_pens: &[u8], vdp_flags: &[u8], pen_buf: &mut [u16], pri_buf: &mut [u8]| {
                for ((&vf, &vp), (dp, dr)) in vdp_flags
                    .iter()
                    .zip(vdp_pens.iter())
                    .zip(pen_buf.iter_mut().zip(pri_buf.iter_mut()))
                {
                    if (vf & 1) != 0 && (vp & 0x0F) != 0 {
                        *dp = 0x1000 | u16::from(vp & 0x3F);
                        *dr |= vdppri;
                    }
                }
            };

        let tm = &self.board.tilemap;
        if !(vdp_on && vdplayer == 0) {
            if self.tiles_chunky.len() < 64 {
                self.pen_buf.fill(0);
                self.pri_buf.fill(0);
            } else {
                tm.draw_bg_opaque_and_pri(
                    &self.tiles_chunky,
                    SCREEN_W,
                    SCREEN_H,
                    0x01,
                    0x02,
                    &mut self.pen_buf,
                    &mut self.pri_buf,
                );
            }
        } else {
            if self.tiles_chunky.len() < 64 {
                self.pen_buf.fill(0);
                self.pri_buf.fill(0);
            } else {
                tm.draw_layer(
                    &self.tiles_chunky,
                    SCREEN_W,
                    SCREEN_H,
                    TileLayer::Background,
                    None,
                    true,
                    0x00,
                    &mut self.pen_buf,
                    &mut self.pri_buf,
                );
            }
            draw_vdp_layer(&self.vdp_pens, &self.vdp_flags, &mut self.pen_buf, &mut self.pri_buf);
            tm.draw_layer_dual_pri(
                &self.tiles_chunky,
                SCREEN_W,
                SCREEN_H,
                TileLayer::Background,
                0x01,
                0x02,
                &mut self.pen_buf,
                &mut self.pri_buf,
            );
        }

        if vdp_on && vdplayer == 1 {
            draw_vdp_layer(&self.vdp_pens, &self.vdp_flags, &mut self.pen_buf, &mut self.pri_buf);
        }

        tm.draw_layer_dual_pri(
            &self.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Foreground,
            0x02,
            0x04,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );
        if vdp_on && vdplayer == 2 {
            draw_vdp_layer(&self.vdp_pens, &self.vdp_flags, &mut self.pen_buf, &mut self.pri_buf);
        }

        tm.draw_layer_dual_pri(
            &self.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Text,
            0x04,
            0x08,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );
        if vdp_on && vdplayer == 3 {
            draw_vdp_layer(&self.vdp_pens, &self.vdp_flags, &mut self.pen_buf, &mut self.pri_buf);
        }

        render_sprites_s16b(
            &mut self.board.spriteram,
            &self.sprite_rom,
            &self.board.sprite_cfg,
            SCREEN_W,
            SCREEN_H,
            &mut self.spr_buf,
        );

        let norm_pal: &[[u8; 4]; 2048] = self.board.palette.normal.as_slice().try_into().unwrap();
        let eff_pal: &[[u8; 4]; 2048] = self.board.palette.effect.as_slice().try_into().unwrap();
        let gray = self.board.grayscale_enable;
        let dst_pixels = self.rgba.as_chunks_mut::<4>().0;

        if !vdp_on && !gray {
            for (dst, (&bg_pen, (&pri, &spix))) in dst_pixels
                .iter_mut()
                .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
            {
                if spix != 0xFFFF {
                    let spri = ((spix >> 10) & 3) as u8;
                    if (1u8 << spri) > pri {
                        if (spix & 0x03F0) == 0x03F0 {
                            *dst = eff_pal[usize::from(bg_pen) & 0x7FF];
                        } else {
                            *dst = norm_pal[usize::from(0x400 | (spix & 0x03FF))];
                        }
                        continue;
                    }
                }
                *dst = norm_pal[usize::from(bg_pen) & 0x7FF];
            }
        } else {
            let mut vdp_pal = [[0u8; 4]; 64];
            if vdp_on {
                for (i, entry) in vdp_pal.iter_mut().enumerate() {
                    *entry = self.board.vdp.cram_rgba(i);
                }
            }
            for (dst, (&bg_pen, (&pri, &spix))) in dst_pixels
                .iter_mut()
                .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
            {
                let mut pen = bg_pen;
                let mut shadow_effect = false;
                if spix != 0xFFFF {
                    let spri = ((spix >> 10) & 3) as u8;
                    if (1u8 << spri) > pri {
                        if (spix & 0x03F0) == 0x03F0 {
                            shadow_effect = true;
                        } else {
                            pen = 0x400 | (spix & 0x03FF);
                        }
                    }
                }

                let mut color = if (pen & 0x1000) != 0 {
                    vdp_pal[usize::from(pen & 0x3F)]
                } else if shadow_effect {
                    eff_pal[usize::from(pen) & 0x7FF]
                } else {
                    norm_pal[usize::from(pen) & 0x7FF]
                };

                if gray {
                    let luma = ((u16::from(color[0]) * 77
                        + u16::from(color[1]) * 150
                        + u16::from(color[2]) * 29)
                        >> 8) as u8;
                    color = [luma, luma, luma, 255];
                }
                *dst = color;
            }
        }
    }
}

impl ArcadeDriver for SegaS18Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Sega System 18 (MC68000 10 MHz + Z80 8 MHz + 315-5313 VDP + 2x YM3438 + RF5C68)"
            .to_string()
    }

    fn reset(&mut self) {
        self.board.mapper.reset();
        self.board.io5296.reset();
        self.board.vdp.reset();
        self.board.spriteram.fill(0);
        self.board.tilemap.reset();
        self.board.palette.reset();
        self.board.sprite_cfg = SpriteConfig::default();
        self.board.grayscale_enable = false;
        self.board.vdp_enable = false;
        self.board.vdp_mixing = 0;
        self.board.sound_ram.fill(0);
        self.board.sound_bank = 0;
        self.board.sound_nmi_edge = false;
        self.board.ym1.reset();
        self.board.ym2.reset();
        self.board.rf5c68.reset();
        self.board.main_irq_level = 0;
        self.board.last_rom_word = 0xFFFF;
        self.board.lghost_select = 0;
        self.board.lghost_adc_chan = 0;
        self.board.lghost_adc_shift = 0;
        let cycles = self.soundcpu.cycles();
        self.soundcpu = crate::z80::power_on();
        self.soundcpu.set_cycles(cycles);
        self.mcu.reset();
        self.mixer.reset();
        self.reset_maincpu();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.ports.update(input, &self.config, true);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        // MAME's System 18 screen runs at 57.23 Hz (measured on a board); a frame starts at VBLANK.
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.maincpu.cycles(),
            M68K_CLOCK_HZ * speed_pct / 100,
            5723,
            100,
        );
        let (z80_start, z80_end) =
            crate::frame::bounds_rate(self.soundcpu.cycles(), 8_000_000, 5723, 100);
        let mcu_frame: u64 = 8_000_000 / 12 * 100 / 5723;
        // YM3438s at 8 MHz / 144 and the RF5C68 at 10 MHz / 384, counted on the Z80's 8 MHz.
        let on_z80 = |per: u64, mul: u64| {
            let n = |c: i64| ((c + 1) as u64 * mul / per) as usize;
            (n(z80_start), n(z80_end as i64))
        };
        let (ym_first, ym_last) = on_z80(144, 1);
        let (pcm_first, pcm_last) = on_z80(3072, 10);
        self.ym_buf.clear();
        self.pcm_buf.clear();

        let mcu_start = self.mcu.cycles();
        let lines = TOTAL_LINES as u64;
        let m68k_frame = m68k_end - (m68k_start + 1) as u64;
        let z80_frame = z80_end - (z80_start + 1) as u64;

        for i in 0..TOTAL_LINES {
            let line = (224 + i) % TOTAL_LINES;
            self.board.vdp.begin_scanline(line as u16);

            let last = i + 1 == TOTAL_LINES;
            let part = |n: u64| n * (i as u64 + 1) / lines;
            let m68k_target =
                if last { m68k_end } else { crate::frame::at(m68k_start, part(m68k_frame)) };
            let z80_target =
                if last { z80_end } else { crate::frame::at(z80_start, part(z80_frame)) };
            let mcu_target = mcu_start + part(mcu_frame);

            if i == 0 && m68k_start >= 0 && !self.board.has_mcu {
                self.board.main_irq_level = 4;
                self.board.main_irq_at = m68k_start as u64;
            }

            if self.board.has_mcu {
                let was_held = self.board.mapper.cpu_reset_held;
                let mut mbus = S18McuBus { board: &mut self.board, vblank_int0: line == 224 };
                self.mcu.run(&mut mbus, mcu_target);
                if was_held && !self.board.mapper.cpu_reset_held {
                    self.reset_maincpu();
                }
            }

            self.step_m68k_cycles(m68k_target.saturating_sub(self.maincpu.cycles()));

            let mut zbus = S18Z80Bus(&mut self.board);
            self.soundcpu.run(&mut zbus, z80_target);

            if render_video && line < SCREEN_H {
                let row = line * SCREEN_W;
                self.board.vdp.render_scanline(
                    line,
                    &mut self.vdp_pens[row..row + SCREEN_W],
                    &mut self.vdp_flags[row..row + SCREEN_W],
                );
            }

            let ym_prev = ym_first + (ym_last - ym_first) * i / TOTAL_LINES;
            let ym_next = ym_first + (ym_last - ym_first) * (i + 1) / TOTAL_LINES;
            for _ in ym_prev..ym_next {
                let (l1, r1) = self.board.ym1.step_sample_stereo();
                let (l2, r2) = self.board.ym2.step_sample_stereo();
                if render_audio {
                    let l = ((i32::from(l1) + i32::from(l2)) >> 1).clamp(-32768, 32767) as i16;
                    let r = ((i32::from(r1) + i32::from(r2)) >> 1).clamp(-32768, 32767) as i16;
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            }

            let pcm_prev = pcm_first + (pcm_last - pcm_first) * i / TOTAL_LINES;
            let pcm_next = pcm_first + (pcm_last - pcm_first) * (i + 1) / TOTAL_LINES;
            for _ in pcm_prev..pcm_next {
                let (pl, pr) = self.board.rf5c68.step_sample();
                if render_audio {
                    self.pcm_buf.push(pl);
                    self.pcm_buf.push(pr);
                }
            }
        }

        self.board.tilemap.latch_16b_values();
        if render_video {
            self.render_frame();
        }

        self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO);
        if render_audio {
            // System 18 sums both YM3438s (L+R @ 0.40 each in MAME segas18.cpp) and the RF5C68
            // (L+R @ 1.0, where forge-rf5c68 scales by >> 7 vs hardware >> 5).
            self.mixer.mix_resampled_stereo(&self.ym_buf, 512);
            self.mixer.mix_resampled_stereo(&self.pcm_buf, 1408);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S18 ", 1, |io, _| {
            self.maincpu.state(io);
            self.soundcpu.state(io);
            self.mcu.state(io);
            self.board.crypto.state(io);
            self.board.mapper.state(io);
            self.board.io5296.state(io);
            self.board.vdp.state(io);
            self.board.workram.state(io);
            self.board.spriteram.state(io);
            self.board.tilemap.state(io);
            self.board.palette.state(io);
            self.board.sprite_cfg.state(io);
            self.board.grayscale_enable.state(io);
            self.board.vdp_enable.state(io);
            self.board.vdp_mixing.state(io);
            self.board.sound_ram.state(io);
            self.board.sound_bank.state(io);
            self.board.sound_nmi_edge.state(io);
            self.board.ym1.state(io);
            self.board.ym2.state(io);
            self.board.rf5c68.state(io);
            self.board.main_irq_level.state(io);
            self.board.last_rom_word.state(io);
            self.board.lghost_select.state(io);
            self.board.lghost_adc_chan.state(io);
            self.board.lghost_adc_shift.state(io);
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.workram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.board.workram.len());
        self.board.workram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.workram)
    }
}

// ---------------------------------------------------------------------------
// Public factory entry points
// ---------------------------------------------------------------------------

fn unpack_s16_set(
    rom_set: &LoadedRomSet,
) -> Result<(SegaGameMeta, BTreeMap<String, Vec<u8>>), String> {
    let short = rom_set.desc.shortname;
    let layout = find_rom_layout(short)
        .ok_or_else(|| format!("missing Sega System 16/18 ROM layout for `{short}`"))?;
    let meta = find_game_meta(short)
        .copied()
        .ok_or_else(|| format!("missing Sega System 16/18 metadata for `{short}`"))?;
    let regions = unpack_set_roms(rom_set, Some(layout));
    Ok((meta, regions))
}

/// Creates a Sega System 16A board driver.
pub fn create_s16a(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let (meta, regions) = unpack_s16_set(rom_set)?;
    Ok(Box::new(SegaS16ADriver::new(rom_set.desc, meta, regions, *config)))
}

/// Creates a Sega System 16B / System 16C / bootleg / ISGSM board driver.
pub fn create_s16b(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let (meta, regions) = unpack_s16_set(rom_set)?;
    Ok(Box::new(SegaS16BDriver::new(rom_set.desc, meta, regions, *config)))
}

/// Creates a Sega System 18 board driver.
pub fn create_s18(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let (meta, regions) = unpack_s16_set(rom_set)?;
    Ok(Box::new(SegaS18Driver::new(rom_set.desc, meta, regions, *config)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sega16::manifests_s16::ROM_SETS;

    fn synthetic_regions(main_size: usize) -> BTreeMap<String, Vec<u8>> {
        let mut main = vec![0u8; main_size];
        // Initial SSP = 0x00C73FFE (S16A) / 0x00FF3FFE, PC = 0x00000100 -> BRA.S -2 (0x60FE)
        main[0..4].copy_from_slice(&0x00C7_3FFEu32.to_be_bytes());
        main[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        main[0x100..0x102].copy_from_slice(&0x60FEu16.to_be_bytes());
        let mut sound = vec![0u8; 0x20000];
        // JR -2 (0x18, 0xFE)
        sound[0] = 0x18;
        sound[1] = 0xFE;

        let mut map = BTreeMap::new();
        map.insert("maincpu".to_string(), main);
        map.insert("gfx1".to_string(), vec![0u8; 0x18000]);
        map.insert("tiles".to_string(), vec![0u8; 0x60000]);
        map.insert("sprites".to_string(), vec![0u8; 0x80000]);
        map.insert("soundcpu".to_string(), sound);
        map
    }

    fn roundtrip_state(drv: &mut dyn ArcadeDriver) {
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().width, 320);
        assert_eq!(drv.video_frame().height, 224);
        assert!(!drv.audio_samples().is_empty());

        let mut saved = StateIo::save();
        drv.state(&mut saved);
        let blob = saved.into_bytes();

        drv.step_frame(&input, true, true);
        let expected_rgba = drv.video_frame().rgba.to_vec();

        let mut load = StateIo::load(blob);
        drv.state(&mut load);
        assert!(load.failed().is_none());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, expected_rgba.as_slice());
    }

    #[test]
    fn s16a_s16b_s18_step_and_savestate_roundtrip() {
        let s16a_desc = ROM_SETS.iter().copied().find(|d| d.shortname == "shinobi").unwrap();
        let s16a_meta = *find_game_meta("shinobi").unwrap();
        let mut s16a = SegaS16ADriver::new(
            s16a_desc,
            s16a_meta,
            synthetic_regions(0x40000),
            DriverConfig::default(),
        );
        roundtrip_state(&mut s16a);

        let s16b_desc = ROM_SETS.iter().copied().find(|d| d.shortname == "aliensyn").unwrap();
        let s16b_meta = *find_game_meta("aliensyn").unwrap();
        let mut s16b = SegaS16BDriver::new(
            s16b_desc,
            s16b_meta,
            synthetic_regions(0x80000),
            DriverConfig::default(),
        );
        roundtrip_state(&mut s16b);

        let s18_desc = ROM_SETS.iter().copied().find(|d| d.shortname == "shdancer").unwrap();
        let s18_meta = *find_game_meta("shdancer").unwrap();
        let mut s18 = SegaS18Driver::new(
            s18_desc,
            s18_meta,
            synthetic_regions(0x80000),
            DriverConfig::default(),
        );
        roundtrip_state(&mut s18);
    }

    /// A state written in `tag`'s version 1 layout, from `fields` called with version 1.
    fn v1_state(tag: [u8; 4], fields: impl FnOnce(&mut StateIo, u32)) -> Vec<u8> {
        let mut io = StateIo::save();
        io.section(tag, 1, fields);
        io.into_bytes()
    }

    #[test]
    fn s16a_loads_a_version_1_state() {
        let desc = ROM_SETS.iter().copied().find(|d| d.shortname == "alexkidd").unwrap();
        let meta = *find_game_meta("alexkidd").unwrap();
        let regions = || {
            let mut r = synthetic_regions(0x40000);
            r.insert("upd7751".to_string(), vec![0x04, 0x00, 0, 0]); // JMP $000
            r.insert("upd7751data".to_string(), vec![0x80; 0x8000]);
            r
        };
        let mut old = SegaS16ADriver::new(desc, meta, regions(), DriverConfig::default());
        assert!(old.board.upd7751.is_some());
        for _ in 0..3 {
            old.step_frame(&FrameInput::default(), true, true);
        }
        let bytes = v1_state(*b"S16A", |io, v| old.state_fields(io, v));

        let mut new = SegaS16ADriver::new(desc, meta, regions(), DriverConfig::default());
        let mut io = StateIo::load(bytes);
        new.state(&mut io);
        assert!(io.failed().is_none());
        assert_eq!(new.maincpu.cycles(), old.maincpu.cycles());
        assert_eq!(new.board.workram, old.board.workram);
        new.step_frame(&FrameInput::default(), true, true);
    }

    #[test]
    fn s16b_loads_a_version_1_state() {
        let desc = ROM_SETS.iter().copied().find(|d| d.shortname == "lockonph").unwrap();
        let meta = *find_game_meta("lockonph").unwrap();
        let regions = || {
            let mut r = synthetic_regions(0xC0000);
            r.insert("oki".to_string(), vec![0; 0x40000]);
            r
        };
        let mut old = SegaS16BDriver::new(desc, meta, regions(), DriverConfig::default());
        assert!(old.board.oki.is_some());
        for _ in 0..3 {
            old.step_frame(&FrameInput::default(), true, true);
        }
        let bytes = v1_state(*b"S16B", |io, v| old.state_fields(io, v));

        let mut new = SegaS16BDriver::new(desc, meta, regions(), DriverConfig::default());
        let mut io = StateIo::load(bytes);
        new.state(&mut io);
        assert!(io.failed().is_none());
        assert_eq!(new.maincpu.cycles(), old.maincpu.cycles());
        assert_eq!(new.board.workram, old.board.workram);
        // The frame count comes back from the main CPU's cycles.
        assert_eq!(new.board.frames, old.board.frames);
        new.step_frame(&FrameInput::default(), true, true);
    }
}
