//! Konami Gradius III (GX945) dual-68000 arcade board driver (`gradius3.cpp`, `BSD-3-Clause`).
//!
//! Hardware summary:
//! - Main CPU (CPU A): Motorola 68000 @ 10 MHz
//! - Sub CPU (CPU B): Motorola 68000 @ 10 MHz (starts held in reset until released by CPU A)
//! - Sound CPU: Z80 @ `3.579545` MHz
//! - Video: `K052109` with 128 KiB RAM-backed 4bpp tiles + `K051960` (`K051960_PLANEORDER_GRADIUS3`)
//!   + 2048-entry xRGB555 palette
//! - Audio: `YM2151` (left channel) + `K007232` (banked 512 KiB samples)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K007232, YM2151, route};
use forge_konami_snd::K007232;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    K052109_AUDIO_FRAMES, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1, PMASK_2, PMASK_4,
    new_k052109, new_mixer, pack_konami_player,
};
use crate::konami::chips::k051960::K051960Sprite;
use crate::konami::chips::k052109::K052109Tile;
use crate::konami::chips::{
    GfxBank, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "konami_gradius3";

const LINE_HZ: f64 = 6_000_000.0 / 384.0;
const M68K_CLOCK_HZ: f64 = 10_000_000.0;
const Z80_CLOCK_HZ: f64 = 3_579_545.0;

/// Converts an xRGB555 16-bit color word into xBGR555 for `KonamiPalette`.
#[inline]
const fn xrgb555_to_xbgr555(w: u16) -> u16 {
    let r = (w >> 10) & 0x1F;
    let g = (w >> 5) & 0x1F;
    let b = w & 0x1F;
    (b << 10) | (g << 5) | r
}

struct Gradius3State {
    // ROMs & graphics
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    k007232_rom: Vec<u8>,
    tiles_gfx: GfxBank,
    sprites_gfx: GfxBank,
    // RAM
    main_ram: Vec<u8>,   // 16 KiB CPU A private RAM (0x040000..0x043fff)
    sub_ram: Vec<u8>,    // 16 KiB CPU B private RAM (0x100000..0x103fff)
    shared_ram: Vec<u8>, // 16 KiB shared RAM
    gfx_ram: Vec<u16>,   // 128 KiB (0x10000 words) RAM-backed K052109 tiles
    pal_raw: Vec<u16>,   // 2048 raw xRGB555 palette words for CPU readback
    z80_ram: Vec<u8>,    // 2 KiB Z80 RAM (0xf800..0xffff)
    // ASICs
    k052109: K052109,
    k051960: K051960,
    palette: KonamiPalette,
    ym2151: Ym2151,
    k007232: K007232,
    // Control & interrupts
    priority: u8,
    irq_a_en: bool,
    irq_a_pending: bool,
    irq_b_mask: u8,
    irq_b_pending: u8, // bitmask of pending M68K IRQ levels (1, 2, 4)
    sub_in_reset: bool,
    sub_needs_reset: bool,
    soundlatch: u8,
    z80_irq_pending: bool,
    // Input / config
    input: FrameInput,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    cpu_speed_pct: u32,
}

impl Gradius3State {
    fn tile_cb(layer: usize, raw_code: usize, color: u8) -> K052109Tile {
        const LAYER_COLORBASE: [usize; 3] = [0, 32, 48];
        let c = usize::from(color);
        let code = raw_code | ((c & 0x01) << 8) | ((c & 0x1C) << 7);
        K052109Tile {
            code,
            color: LAYER_COLORBASE[layer] + ((c & 0xE0) >> 5),
            flip_x: false,
            category: 0,
        }
    }

    fn sprite_cb(&self, raw_code: usize, raw_color: u8, default_shadow: bool) -> K051960Sprite {
        const PRIMASK: [[u32; 4]; 2] = [
            [PMASK_1 | PMASK_4, PMASK_1, PMASK_1 | PMASK_4, PMASK_1 | PMASK_2 | PMASK_4],
            [PMASK_2 | PMASK_4, PMASK_4, 0, PMASK_1 | PMASK_2 | PMASK_4],
        ];
        let pri_idx = usize::from((raw_color & 0x60) >> 5);
        let p_sel = usize::from(self.priority & 1);
        K051960Sprite {
            code: raw_code | (usize::from(raw_color & 0x01) << 13),
            color: 16 + usize::from((raw_color & 0x1E) >> 1),
            priority: PRIMASK[p_sel][pri_idx],
            shadow: default_shadow,
        }
    }

    fn write_pal_word(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0x7FF;
        let next = (self.pal_raw[idx] & !mask) | (data & mask);
        self.pal_raw[idx] = next;
        self.palette.write_u16(idx, xrgb555_to_xbgr555(next), 0xFFFF);
    }

    fn rebuild_palette(&mut self) {
        for (idx, &w) in self.pal_raw.iter().enumerate() {
            self.palette.write_u16(idx, xrgb555_to_xbgr555(w), 0xFFFF);
        }
    }

    fn write_gfxram_word(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0xFFFF;
        let next = (self.gfx_ram[idx] & !mask) | (data & mask);
        if next != self.gfx_ram[idx] {
            self.gfx_ram[idx] = next;
            Self::decode_gfxram_word_into(&mut self.tiles_gfx.pixels, idx, next);
        }
    }

    #[inline]
    fn decode_gfxram_word_into(pixels: &mut [u8], idx: usize, word: u16) {
        let base = idx * 4;
        // Little-endian host storage of u16 puts low byte first, high byte second,
        // matching MAME k052109 charlayout_ram + gradius3 gfxrom_r.
        let hi = (word >> 8) as u8;
        let lo = (word & 0xFF) as u8;
        pixels[base] = (hi >> 4) & 0x0F;
        pixels[base + 1] = hi & 0x0F;
        pixels[base + 2] = (lo >> 4) & 0x0F;
        pixels[base + 3] = lo & 0x0F;
    }

    fn rebuild_tiles_gfx(&mut self) {
        for (idx, &w) in self.gfx_ram.iter().enumerate() {
            Self::decode_gfxram_word_into(&mut self.tiles_gfx.pixels, idx, w);
        }
    }

    fn read_system(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x10;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x40;
        }
        v
    }

    fn k052109_halfword_w(&mut self, word_off: usize, data: u16, mask: u16) {
        let val = if (mask & 0x00FF) != 0 { (data & 0xFF) as u8 } else { (data >> 8) as u8 };
        let _ = self.k052109.write(word_off & 0x3FFF, val);
    }

    fn cpu_a_ctrl_w(&mut self, data: u16, mask: u16) {
        if (mask & 0xFF00) == 0 {
            return;
        }
        let d = (data >> 8) as u8;
        self.priority = (d >> 2) & 1;
        let release_sub = (d & 0x08) != 0;
        if release_sub && self.sub_in_reset {
            self.sub_in_reset = false;
            self.sub_needs_reset = true;
        } else if !release_sub {
            self.sub_in_reset = true;
        }
        self.irq_a_en = (d & 0x20) != 0;
        if !self.irq_a_en {
            self.irq_a_pending = false;
        }
    }
}

struct CpuABus<'a> {
    st: &'a mut Gradius3State,
}

impl CpuABus<'_> {
    fn read_word_mapped(&self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x03FFFF => {
                let i = a as usize;
                let hi = self.st.main_rom.get(i).copied().unwrap_or(0);
                let lo = self.st.main_rom.get(i + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x040000..=0x043FFF => {
                let i = (a - 0x040000) as usize;
                u16::from_be_bytes([self.st.main_ram[i], self.st.main_ram[i + 1]])
            }
            0x080000..=0x080FFF => self.st.pal_raw[((a - 0x080000) >> 1) as usize],
            0x0C8000 => u16::from(self.st.read_system()),
            0x0C8002 => u16::from(pack_konami_player(self.st.input.pads[0], true, false)),
            0x0C8004 => u16::from(pack_konami_player(self.st.input.pads[1], true, false)),
            0x0C8006 => {
                let mut v = self.st.dsw3;
                if self.st.input.service_active || self.st.input.pads[0].has(ArcadePad::TEST) {
                    v &= !0x04;
                }
                u16::from(v)
            }
            0x0D0000 => u16::from(self.st.dsw1),
            0x0D0002 => u16::from(self.st.dsw2),
            0x100000..=0x103FFF => {
                let i = (a - 0x100000) as usize;
                u16::from_be_bytes([self.st.shared_ram[i], self.st.shared_ram[i + 1]])
            }
            0x14C000..=0x153FFF => {
                let off = ((a - 0x14C000) >> 1) as usize;
                u16::from(self.st.k052109.ram.get(off).copied().unwrap_or(0))
            }
            0x180000..=0x19FFFF => self.st.gfx_ram[((a - 0x180000) >> 1) as usize],
            _ => 0,
        }
    }

    fn write_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x040000..=0x043FFF => {
                let i = (a - 0x040000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.st.main_ram[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.st.main_ram[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x080000..=0x080FFF => {
                self.st.write_pal_word(((a - 0x080000) >> 1) as usize, data, mask)
            }
            0x0C0000 => self.st.cpu_a_ctrl_w(data, mask),
            0x0D8000 => {
                if (self.st.irq_b_mask & 0x04) != 0 {
                    self.st.irq_b_pending |= 1 << 4;
                }
            }
            0x0E8000 if (mask & 0xFF00) != 0 => {
                self.st.soundlatch = (data >> 8) as u8;
            }
            0x0F0000 => {
                self.st.z80_irq_pending = true;
            }
            0x100000..=0x103FFF => {
                let i = (a - 0x100000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.st.shared_ram[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.st.shared_ram[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x14C000..=0x153FFF => {
                self.st.k052109_halfword_w(((a - 0x14C000) >> 1) as usize, data, mask);
            }
            0x180000..=0x19FFFF => {
                self.st.write_gfxram_word(((a - 0x180000) >> 1) as usize, data, mask);
            }
            _ => {}
        }
    }
}

impl M68kBus for CpuABus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        let w = self.read_word_mapped(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_mapped(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.write_masked(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_masked(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.st.irq_a_pending && self.st.irq_a_en { 2 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 2 {
            self.st.irq_a_pending = false;
        }
        None
    }
}

struct CpuBBus<'a> {
    st: &'a mut Gradius3State,
}

impl CpuBBus<'_> {
    fn read_word_mapped(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x0FFFFF => {
                let i = a as usize;
                let hi = self.st.sub_rom.get(i).copied().unwrap_or(0);
                let lo = self.st.sub_rom.get(i + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x100000..=0x103FFF => {
                let i = (a - 0x100000) as usize;
                u16::from_be_bytes([self.st.sub_ram[i], self.st.sub_ram[i + 1]])
            }
            0x200000..=0x203FFF => {
                let i = (a - 0x200000) as usize;
                u16::from_be_bytes([self.st.shared_ram[i], self.st.shared_ram[i + 1]])
            }
            0x24C000..=0x253FFF => {
                let off = ((a - 0x24C000) >> 1) as usize;
                u16::from(self.st.k052109.ram.get(off).copied().unwrap_or(0))
            }
            0x280000..=0x29FFFF => self.st.gfx_ram[((a - 0x280000) >> 1) as usize],
            0x2C0000..=0x2C000F => {
                let off = ((a - 0x2C0000) >> 1) as usize;
                let rom = &self.st.gfx_rom;
                let pri = self.st.priority;
                u16::from(self.st.k051960.read_1937(off, rom, |code, color, sh| K051960Sprite {
                    code: code | (usize::from(color & 1) << 13),
                    color: 16 + usize::from((color & 0x1E) >> 1),
                    priority: u32::from(pri),
                    shadow: sh,
                }))
            }
            0x2C0800..=0x2C0FFF => {
                let off = ((a - 0x2C0800) >> 1) as usize;
                let rom = &self.st.gfx_rom;
                let pri = self.st.priority;
                u16::from(self.st.k051960.read(off, rom, |code, color, sh| K051960Sprite {
                    code: code | (usize::from(color & 1) << 13),
                    color: 16 + usize::from((color & 0x1E) >> 1),
                    priority: u32::from(pri),
                    shadow: sh,
                }))
            }
            0x400000..=0x5FFFFF => {
                // Byte-swapped 16-bit read from k051960 ROM
                let i = (a - 0x400000) as usize;
                let b0 = self.st.gfx_rom.get(i).copied().unwrap_or(0);
                let b1 = self.st.gfx_rom.get(i + 1).copied().unwrap_or(0);
                u16::from_be_bytes([b1, b0])
            }
            _ => 0,
        }
    }

    fn write_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x100000..=0x103FFF => {
                let i = (a - 0x100000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.st.sub_ram[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.st.sub_ram[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x140000 if (mask & 0xFF00) != 0 => {
                self.st.irq_b_mask = ((data >> 8) & 0x07) as u8;
            }
            0x200000..=0x203FFF => {
                let i = (a - 0x200000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.st.shared_ram[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.st.shared_ram[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x24C000..=0x253FFF => {
                self.st.k052109_halfword_w(((a - 0x24C000) >> 1) as usize, data, mask);
            }
            0x280000..=0x29FFFF => {
                self.st.write_gfxram_word(((a - 0x280000) >> 1) as usize, data, mask);
            }
            0x2C0000..=0x2C000F if (mask & 0x00FF) != 0 => {
                let _ =
                    self.st.k051960.write_1937(((a - 0x2C0000) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x2C0800..=0x2C0FFF if (mask & 0x00FF) != 0 => {
                self.st.k051960.write(((a - 0x2C0800) >> 1) as usize, (data & 0xFF) as u8);
            }
            _ => {}
        }
    }
}

impl M68kBus for CpuBBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        let w = self.read_word_mapped(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_mapped(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.write_masked(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_masked(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if (self.st.irq_b_pending & (1 << 4)) != 0 {
            4
        } else if (self.st.irq_b_pending & (1 << 2)) != 0 {
            2
        } else if (self.st.irq_b_pending & (1 << 1)) != 0 {
            1
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.st.irq_b_pending &= !(1u8 << level);
        }
        None
    }
}

struct Gradius3Z80Bus<'a> {
    st: &'a mut Gradius3State,
}

impl Z80Bus for Gradius3Z80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xEFFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0),
            0xF010 => self.st.soundlatch,
            0xF020..=0xF02D => {
                self.st.k007232.read((addr - 0xF020) as u8, Some(&self.st.k007232_rom))
            }
            0xF030..=0xF031 => self.st.ym2151.read_status(),
            0xF800..=0xFFFF => self.st.z80_ram[usize::from(addr - 0xF800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xF000 => {
                let bank_a = u32::from(val & 0x03) << 17;
                let bank_b = u32::from((val >> 2) & 0x03) << 17;
                self.st.k007232.set_bank(bank_a, bank_b);
            }
            0xF020..=0xF02D => {
                let off = (addr - 0xF020) as u8;
                self.st.k007232.write(off, val, Some(&self.st.k007232_rom));
                if off == 0x0C {
                    let v0 = val >> 4;
                    let v1 = val & 0x0F;
                    self.st.k007232.set_volume(0, v0, v0);
                    self.st.k007232.set_volume(1, v1, v1);
                }
            }
            0xF030 => self.st.ym2151.write_address(val),
            0xF031 => self.st.ym2151.write_data(val),
            0xF800..=0xFFFF => self.st.z80_ram[usize::from(addr - 0xF800)] = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.z80_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.z80_irq_pending = false;
        0xFF
    }
}

/// Konami Gradius III arcade board driver.
pub struct Gradius3Driver {
    desc: &'static RomSetDesc,
    cpu_a: M68kCpu,
    cpu_b: M68kCpu,
    z80: Z80Cpu,
    state: Gradius3State,
    surface: KonamiSurface,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    k7232_buf: Vec<i16>,
    ym_acc: f64,
    k7232_acc: f64,
}

impl Gradius3Driver {
    fn render_screen(&mut self) {
        // Per gradius3.cpp: enforce K052109 char banks every frame
        let _ = self.state.k052109.write(0x1D80, 0x10);
        let _ = self.state.k052109.write(0x1F00, 0x32);

        self.surface.clear([0, 0, 0, 0xFF]);
        let st = &self.state;
        let tile_cb = |l, _b, c, col| Gradius3State::tile_cb(l, c, col);

        if st.priority == 0 {
            st.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &st.tiles_gfx,
                &st.palette,
                true,
                None,
                2,
                0xFF,
                tile_cb,
            );
            st.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_B,
                &st.tiles_gfx,
                &st.palette,
                false,
                None,
                4,
                0xFF,
                tile_cb,
            );
            st.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_FIX,
                &st.tiles_gfx,
                &st.palette,
                false,
                None,
                1,
                0xFF,
                tile_cb,
            );
        } else {
            st.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_FIX,
                &st.tiles_gfx,
                &st.palette,
                true,
                None,
                1,
                0xFF,
                tile_cb,
            );
            st.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_A,
                &st.tiles_gfx,
                &st.palette,
                false,
                None,
                2,
                0xFF,
                tile_cb,
            );
            st.k052109.draw_layer(
                &mut self.surface,
                K052109::LAYER_B,
                &st.tiles_gfx,
                &st.palette,
                false,
                None,
                4,
                0xFF,
                tile_cb,
            );
        }

        st.k051960.draw_sprites(
            &mut self.surface,
            &st.sprites_gfx,
            &st.palette,
            -1,
            -1,
            |c, col, sh| st.sprite_cb(c, col, sh),
        );
    }

    fn step_audio_line(&mut self, render_audio: bool) {
        let ym_per_line = (Z80_CLOCK_HZ / 64.0) / LINE_HZ;
        self.ym_acc += ym_per_line;
        let ym_steps = self.ym_acc as u32;
        self.ym_acc -= f64::from(ym_steps);
        if render_audio {
            for _ in 0..ym_steps {
                let (l, _r) = self.state.ym2151.step_sample();
                // Gradius III routes YM2151 left channel to mono speaker
                self.ym_buf.push(l);
                self.ym_buf.push(l);
            }
        } else {
            self.state.ym2151.step_timers_only(ym_steps);
        }

        let k_per_line = self.state.k007232.sample_rate() / LINE_HZ;
        self.k7232_acc += k_per_line;
        let k_steps = self.k7232_acc as u32;
        self.k7232_acc -= f64::from(k_steps);
        for _ in 0..k_steps {
            let (l, r) = self.state.k007232.step_sample_stereo(&self.state.k007232_rom);
            if render_audio {
                self.k7232_buf.push(l);
                self.k7232_buf.push(r);
            }
        }
    }
}

impl ArcadeDriver for Gradius3Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami Gradius III (Dual M68000 10 MHz + Z80 + K052109 RAM-chars + K051960 + YM2151 + K007232)"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        if render_audio {
            self.ym_buf.clear();
            self.k7232_buf.clear();
        }

        let m68k_line =
            (((M68K_CLOCK_HZ / LINE_HZ) as u64) * u64::from(self.state.cpu_speed_pct)) / 100;
        let z80_line = (Z80_CLOCK_HZ / LINE_HZ) as u64;

        for line in 0..K052109_TOTAL_LINES {
            if line == 16 && (self.state.irq_b_mask & 0x02) != 0 {
                self.state.irq_b_pending |= 1 << 2;
                self.cpu_b.invalidate_irq_cache();
            }
            if line == K052109_VBLANK_LINE {
                self.state.k051960.vblank_dma();
                if self.state.irq_a_en {
                    self.state.irq_a_pending = true;
                    self.cpu_a.invalidate_irq_cache();
                }
                if (self.state.irq_b_mask & 0x01) != 0 {
                    self.state.irq_b_pending |= 1 << 1;
                    self.cpu_b.invalidate_irq_cache();
                }
            }
            self.state.k051960.tick_busy();

            // Run CPU A and CPU B in interleaved sub-slices per scanline for tight shared-RAM sync
            let half = m68k_line / 2;
            for _ in 0..2 {
                let ta = self.cpu_a.cycles() + half;
                let mut bus_a = CpuABus { st: &mut self.state };
                self.cpu_a.run(&mut bus_a, ta);

                if self.state.sub_needs_reset {
                    self.state.sub_needs_reset = false;
                    let mut bus_b = CpuBBus { st: &mut self.state };
                    self.cpu_b.reset(&mut bus_b);
                }
                if !self.state.sub_in_reset {
                    self.cpu_b.invalidate_irq_cache();
                    let tb = self.cpu_b.cycles() + half;
                    let mut bus_b = CpuBBus { st: &mut self.state };
                    self.cpu_b.run(&mut bus_b, tb);
                }
            }

            let tz = self.z80.cycles() + z80_line;
            let mut zbus = Gradius3Z80Bus { st: &mut self.state };
            self.z80.run(&mut zbus, tz);

            self.step_audio_line(render_audio);
        }

        if render_video {
            self.render_screen();
        }

        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(1.0, YM2151));
            self.mixer.mix_resampled_sum(&self.k7232_buf, route(0.20, K007232));
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.main_ram.fill(0);
        self.state.sub_ram.fill(0);
        self.state.shared_ram.fill(0);
        self.state.gfx_ram.fill(0);
        self.state.tiles_gfx.pixels.fill(0);
        self.state.pal_raw.fill(0);
        self.state.z80_ram.fill(0);
        self.state.k052109.reset();
        self.state.k051960.reset();
        self.state.palette.reset();
        self.state.ym2151.reset();
        self.state.k007232.reset();
        self.state.priority = 0;
        self.state.irq_a_en = false;
        self.state.irq_a_pending = false;
        self.state.irq_b_mask = 0;
        self.state.irq_b_pending = 0;
        self.state.sub_in_reset = true;
        self.state.sub_needs_reset = false;
        self.state.soundlatch = 0;
        self.state.z80_irq_pending = false;
        self.ym_acc = 0.0;
        self.k7232_acc = 0.0;
        self.mixer.reset();
        {
            let mut bus_a = CpuABus { st: &mut self.state };
            self.cpu_a.reset(&mut bus_a);
        }
        {
            let mut bus_b = CpuBBus { st: &mut self.state };
            self.cpu_b.reset(&mut bus_b);
        }
        self.z80.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
        self.state.dsw1 = if config.free_play { 0x00 } else { 0xFF };
        let mut dsw2 = 0x5A; // 3 lives, Upright, 20k/70k bonus, Normal difficulty, Demo Sounds On
        let diff = match config.difficulty {
            Difficulty::Default => 0x40,
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        dsw2 = (dsw2 & !0x60) | diff;
        self.state.dsw2 = dsw2;
        self.state.dsw3 = 0xFF;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GRD3", 1, |io, _| {
            self.cpu_a.state(io);
            self.cpu_b.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.main_ram);
            io.bytes(&mut self.state.sub_ram);
            io.bytes(&mut self.state.shared_ram);
            state_u16_slice(io, &mut self.state.gfx_ram);
            state_u16_slice(io, &mut self.state.pal_raw);
            io.bytes(&mut self.state.z80_ram);
            self.state.k052109.state(io);
            self.state.k051960.state(io);
            self.state.ym2151.state(io);
            self.state.k007232.state(io);
            self.state.priority.state(io);
            self.state.irq_a_en.state(io);
            self.state.irq_a_pending.state(io);
            self.state.irq_b_mask.state(io);
            self.state.irq_b_pending.state(io);
            self.state.sub_in_reset.state(io);
            self.state.sub_needs_reset.state(io);
            self.state.soundlatch.state(io);
            self.state.z80_irq_pending.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.state.rebuild_tiles_gfx();
                self.state.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

/// Instantiates a Konami Gradius III arcade board driver from `rom_set`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let sub_rom = rom_set.require_region("sub")?.to_vec();
    let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    let gfx_rom = rom_set.require_region("k051960")?.to_vec();
    let k007232_rom = rom_set.region("k007232").unwrap_or(&[]).to_vec();

    let tiles_gfx =
        GfxBank { width: 8, height: 8, count: 4096, granularity: 16, pixels: vec![0; 4096 * 64] };
    let sprites_gfx = GfxBank::decode_k051960_gradius3(&gfx_rom);

    let state = Gradius3State {
        main_rom,
        sub_rom,
        audio_rom,
        gfx_rom,
        k007232_rom,
        tiles_gfx,
        sprites_gfx,
        main_ram: vec![0; 0x4000],
        sub_ram: vec![0; 0x4000],
        shared_ram: vec![0; 0x4000],
        gfx_ram: vec![0; 0x10000],
        pal_raw: vec![0; 2048],
        z80_ram: vec![0; 0x800],
        k052109: new_k052109(),
        k051960: K051960::new(),
        palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
        ym2151: Ym2151::new(),
        k007232: K007232::new(),
        priority: 0,
        irq_a_en: false,
        irq_a_pending: false,
        irq_b_mask: 0,
        irq_b_pending: 0,
        sub_in_reset: true,
        sub_needs_reset: false,
        soundlatch: 0,
        z80_irq_pending: false,
        input: FrameInput::default(),
        dsw1: 0xFF,
        dsw2: 0x5A,
        dsw3: 0xFF,
        cpu_speed_pct: 100,
    };

    let mut drv = Gradius3Driver {
        desc: rom_set.desc,
        cpu_a: M68kCpu::new(),
        cpu_b: M68kCpu::new(),
        z80: crate::z80::power_on(),
        state,
        surface: KonamiSurface::new(320, 224, 0, 16),
        mixer: new_mixer(),
        ym_buf: Vec::with_capacity(2048),
        k7232_buf: Vec::with_capacity(2048),
        ym_acc: 0.0,
        k7232_acc: 0.0,
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}
