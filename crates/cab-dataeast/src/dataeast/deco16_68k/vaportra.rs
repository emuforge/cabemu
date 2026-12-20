//! Data East Vapor Trail / Kuhga (`vaportra`) DECO 16-bit 68000 arcade board driver.
//!
//! Hardware: M68000 (IC 59) @ 12 MHz, HuC6280 (IC 45) @ 6 MHz, YM2203 @ 4.0275 MHz,
//! YM2151 @ 3.58 MHz, dual OKI MSM6295 (@ 1.007 MHz and @ 2.014 MHz), dual DECO 55
//! playfield tilemap generators (`Deco16Ic`), MXC06 sprite generator (`DecoMxc06`)
//! with buffered sprite RAM, split 24-bit xBGR888 palette RAM (1280 entries),
//! vertical CRT (`Rotate270`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `vaportra.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, DecoMxc06, DecoScreen,
    DecodedGfx, DrawFlags, bitswap8,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, read_rom_u16, read_word_ram, require_region,
    stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Unique driver identifier for the Vapor Trail / Kuhga hardware family.
pub const DRIVER_ID: &str = "deco_vaportra";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Vapor Trail (Dual DECO16IC + MXC06 + HuC6280)";

const MAIN_CLOCK_HZ: u32 = 24_000_000 / 2;
const HUC_HIGH_CLOCK_HZ: u32 = 24_000_000 / 4 / 3;
const YM2203_CLOCK_HZ: u32 = 32_220_000 / 8;
const YM2151_CLOCK_HZ: u32 = 32_220_000 / 9;
const OKI1_CLOCK_HZ: u32 = 32_220_000 / 32;
const OKI2_CLOCK_HZ: u32 = 32_220_000 / 16;
const REFRESH_HZ: f64 = 58.0;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const Y_CLIP_TOP: i32 = 8;

/// Decodes Vapor Trail 8x8 4bpp layout (`RGN_FRAC(1,2)`, planes `[8, 0, half + 8, half]`).
fn decode_vaportra_8x8(rom: &[u8]) -> DecodedGfx {
    let half_bits = (rom.len() * 8) / 2;
    let char_inc = 16 * 8;
    let count = half_bits / char_inc;
    let planes = [8, 0, half_bits + 8, half_bits];
    let mut pixels = vec![0u8; count * 64];
    for tile in 0..count {
        let base = tile * char_inc;
        let dst = tile * 64;
        for y in 0..8 {
            let yoff = y * 16;
            for x in 0..8 {
                let mut pix = 0u8;
                for (p, &poff) in planes.iter().enumerate() {
                    let bit_pos = base + poff + yoff + x;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let bit = (rom[byte_idx] >> (7 - (bit_pos & 7))) & 1;
                        pix |= bit << (3 - p);
                    }
                }
                pixels[dst + y * 8 + x] = pix;
            }
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

/// Decodes Vapor Trail 16x16 4bpp layout (`RGN_FRAC(1,2)`, planes `[8, 0, half + 8, half]`).
fn decode_vaportra_16x16(rom: &[u8]) -> DecodedGfx {
    let half_bits = (rom.len() * 8) / 2;
    let char_inc = 64 * 8;
    let count = half_bits / char_inc;
    let planes = [8, 0, half_bits + 8, half_bits];
    let xoffs: [usize; 16] = [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
    let mut pixels = vec![0u8; count * 256];
    for tile in 0..count {
        let base = tile * char_inc;
        let dst = tile * 256;
        for y in 0..16 {
            let yoff = y * 16;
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

struct VaportraBusState {
    rom: Vec<u8>,
    work_ram: Vec<u16>,
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    priority: [u16; 2],
    tilegen: [Deco16Ic; 2],
    spritegen: DecoMxc06,
    palette: Deco16Palette,
    sound: DecoHucSoundBoard,
    vblank_irq: bool,
    in_vblank: bool,
    input: FrameInput,
    dsw_base: u16,
    difficulty: Difficulty,
}

impl VaportraBusState {
    fn port_players(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0080;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x8000;
        }
        v
    }

    fn port_coins(&self) -> u16 {
        let mut v = 0xFFF7u16;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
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
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw &= !0x8000;
        }
        match self.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => {
                dsw = (dsw & !0x000C) | 0x0008;
            }
            Difficulty::Normal => {
                dsw = (dsw & !0x000C) | 0x000C;
            }
            Difficulty::Hard => {
                dsw = (dsw & !0x000C) | 0x0004;
            }
            Difficulty::Hardest => {
                dsw &= !0x000C;
            }
        }
        dsw
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if (a & 0x31_F800) == 0x31_8000 {
            return read_word_ram(&self.spriteram, ((a & 0x07FE) >> 1) as usize);
        }
        match a {
            0x00_0000..=0x07_FFFF => read_rom_u16(&self.rom, a as usize),
            0x10_0000 => self.port_players(),
            0x10_0002 => self.port_coins(),
            0x10_0004 => self.port_dsw(),
            0x20_0000..=0x20_1FFF => self.tilegen[1].vram_r(0, ((a - 0x20_0000) >> 1) as usize),
            0x20_2000..=0x20_3FFF => self.tilegen[1].vram_r(1, ((a - 0x20_2000) >> 1) as usize),
            0x24_0000..=0x24_000F => self.tilegen[1].control_r(((a - 0x24_0000) >> 1) as usize),
            0x28_0000..=0x28_1FFF => self.tilegen[0].vram_r(0, ((a - 0x28_0000) >> 1) as usize),
            0x28_2000..=0x28_3FFF => self.tilegen[0].vram_r(1, ((a - 0x28_2000) >> 1) as usize),
            0x2C_0000..=0x2C_000F => self.tilegen[0].control_r(((a - 0x2C_0000) >> 1) as usize),
            0x30_0000..=0x30_09FF => self.palette.read_lo(((a - 0x30_0000) >> 1) as usize),
            0x30_4000..=0x30_49FF => self.palette.read_hi(((a - 0x30_4000) >> 1) as usize),
            0x30_8000 => {
                self.vblank_irq = false;
                0
            }
            0xFF_C000..=0xFF_FFFF => read_word_ram(&self.work_ram, ((a - 0xFF_C000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if (a & 0x31_F800) == 0x31_8000 {
            write_word_ram(&mut self.spriteram, ((a & 0x07FE) >> 1) as usize, data, mem_mask);
            return;
        }
        match a {
            0x10_0000 => {
                self.priority[0] = (self.priority[0] & !mem_mask) | (data & mem_mask);
            }
            0x10_0002 => {
                self.priority[1] = (self.priority[1] & !mem_mask) | (data & mem_mask);
            }
            0x10_0006 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.sound.write_soundlatch((data & 0xFF) as u8);
                }
            }
            0x20_0000..=0x20_1FFF => {
                self.tilegen[1].vram_w(0, ((a - 0x20_0000) >> 1) as usize, data, mem_mask);
            }
            0x20_2000..=0x20_3FFF => {
                self.tilegen[1].vram_w(1, ((a - 0x20_2000) >> 1) as usize, data, mem_mask);
            }
            0x24_0000..=0x24_000F => {
                self.tilegen[1].control_w(((a - 0x24_0000) >> 1) as usize, data, mem_mask);
            }
            0x28_0000..=0x28_1FFF => {
                self.tilegen[0].vram_w(0, ((a - 0x28_0000) >> 1) as usize, data, mem_mask);
            }
            0x28_2000..=0x28_3FFF => {
                self.tilegen[0].vram_w(1, ((a - 0x28_2000) >> 1) as usize, data, mem_mask);
            }
            0x2C_0000..=0x2C_000F => {
                self.tilegen[0].control_w(((a - 0x2C_0000) >> 1) as usize, data, mem_mask);
            }
            0x30_0000..=0x30_09FF => {
                self.palette.write_lo(((a - 0x30_0000) >> 1) as usize, data, mem_mask);
            }
            0x30_4000..=0x30_49FF => {
                self.palette.write_hi(((a - 0x30_4000) >> 1) as usize, data, mem_mask);
            }
            0x30_8000 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.vblank_irq = false;
                }
            }
            0x30_C000 => {
                self.spriteram_buf.copy_from_slice(&self.spriteram);
            }
            0xFF_C000..=0xFF_FFFF => {
                write_word_ram(&mut self.work_ram, ((a - 0xFF_C000) >> 1) as usize, data, mem_mask);
            }
            _ => {}
        }
    }
}

struct VaportraBusView<'a>(&'a mut VaportraBusState);

impl M68kBus for VaportraBusView<'_> {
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
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (addr & 0x00FF_FFFE) == 0x30_8000
    }

    #[inline]
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a < 0x08_0000 || (0xFF_C000..=0xFF_FFFF).contains(&a)
    }
}

/// Emulated Data East Vapor Trail / Kuhga arcade board.
pub struct VaportraDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    bus: VaportraBusState,
    gfx1_8x8: DecodedGfx,
    gfx1_16x16: DecodedGfx,
    gfx2_8x8: DecodedGfx,
    gfx2_16x16: DecodedGfx,
    gfx_spr: DecodedGfx,
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
    frame_number: u64,
}

impl VaportraDriver {
    fn render_frame(&mut self) {
        let orig0 = self.bus.tilegen[0].control[0];
        let orig1 = self.bus.tilegen[1].control[0];
        // Vapor Trail inverts bit 7 of tilegen[0] control[0] for screen flip (vaportra.cpp).
        let flip = (orig0 & 0x0080) == 0;
        let flip_bit = if flip { 0x0080 } else { 0x0000 };
        self.bus.tilegen[0].control[0] = (orig0 & !0x0080) | flip_bit;
        self.bus.tilegen[1].control[0] = (orig1 & !0x0080) | flip_bit;
        self.bus.spritegen.flip_screen = flip;

        self.screen.clear([0, 0, 0, 0xFF]);

        let bank0_0 = (u32::from(self.bus.tilegen[0].layers[0].bankval) & 0x70) << 8;
        let bank0_1 = (u32::from(self.bus.tilegen[0].layers[1].bankval) & 0x70) << 8;
        let bank1_0 = (u32::from(self.bus.tilegen[1].layers[0].bankval) & 0x70) << 8;
        let bank1_1 = (u32::from(self.bus.tilegen[1].layers[1].bankval) & 0x70) << 8;

        let pri = self.bus.priority[0] & 0x03;
        match pri {
            0 => {
                self.bus.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_1,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_0,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx1_8x8,
                    &self.gfx1_16x16,
                    None,
                    bank0_1,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    4,
                    0xFF,
                    |_, _, _, _| {},
                );
            }
            1 => {
                self.bus.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_0,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_1,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx1_8x8,
                    &self.gfx1_16x16,
                    None,
                    bank0_1,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    4,
                    0xFF,
                    |_, _, _, _| {},
                );
            }
            2 => {
                self.bus.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_1,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx1_8x8,
                    &self.gfx1_16x16,
                    None,
                    bank0_1,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_0,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    4,
                    0xFF,
                    |_, _, _, _| {},
                );
            }
            _ => {
                self.bus.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_0,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx1_8x8,
                    &self.gfx1_16x16,
                    None,
                    bank0_1,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _, _| {},
                );
                self.bus.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.bus.palette.palette,
                    &self.gfx2_8x8,
                    &self.gfx2_16x16,
                    None,
                    bank1_1,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    4,
                    0xFF,
                    |_, _, _, _| {},
                );
            }
        }

        let pri_thresh = u32::from(self.bus.priority[1]);
        self.bus.spritegen.draw_sprites(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_spr,
            &self.bus.spriteram_buf,
            self.frame_number,
            0x100,
            Y_CLIP_TOP,
            Some(|colour: &mut u32, pri_mask: &mut u8| {
                *pri_mask = if *colour >= pri_thresh { 0x04 } else { 0x00 };
            }),
        );

        // Top HUD / text layer (tilegen[0] PF1) is always drawn above sprites.
        self.bus.tilegen[0].draw_playfield(
            0,
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx1_8x8,
            &self.gfx1_16x16,
            None,
            bank0_0,
            Y_CLIP_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );

        self.bus.tilegen[0].control[0] = orig0;
        self.bus.tilegen[1].control[0] = orig1;
    }
}

impl ArcadeDriver for VaportraDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 12 MHz + HuC6280 @ 6 MHz + YM2203 + YM2151 + 2x OKI6295 + Dual DECO55 + MXC06"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        // 58 Hz frames start at VBLANK, which lasts 529 us (`vaportra.cpp`), with
        // `irq6_line_assert`; none at power on.
        let (start, span) =
            frame_grid(self.cpu.cycles(), MAIN_CLOCK_HZ, self.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 529, 58, 1);

        self.bus.in_vblank = true;
        if start >= 0 {
            self.bus.vblank_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        self.cpu.run(&mut VaportraBusView(&mut self.bus), (start + vblank).max(0) as u64);
        self.bus.in_vblank = false;
        self.cpu.run(&mut VaportraBusView(&mut self.bus), (start + span) as u64);

        if render_video {
            self.render_frame();
        }

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        self.mixer.begin_frame(stereo_frames);
        self.bus.sound.step_frame(REFRESH_HZ, render_audio, &mut self.mixer);
        self.mixer.finish_frame(false);
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.bus.work_ram.fill(0);
        self.bus.spriteram.fill(0);
        self.bus.spriteram_buf.fill(0);
        self.bus.priority = [0; 2];
        self.bus.tilegen[0].reset();
        self.bus.tilegen[1].reset();
        self.bus.spritegen.reset();
        self.bus.palette.reset();
        self.bus.sound.reset();
        self.bus.vblank_irq = false;
        self.bus.in_vblank = false;
        self.frame_number = 0;
        self.cpu.set_cycles(0);
        self.cpu.reset(&mut VaportraBusView(&mut self.bus));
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
        self.bus.difficulty = config.difficulty;
        let lo = if config.dip_a != 0 { config.dip_a } else { (self.bus.dsw_base & 0xFF) as u8 };
        let hi = if config.dip_b != 0 { config.dip_b } else { (self.bus.dsw_base >> 8) as u8 };
        self.bus.dsw_base = (u16::from(hi) << 8) | u16::from(lo);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"VAPT", 1, |io, _| {
            self.cpu.state(io);
            self.bus.work_ram.state(io);
            self.bus.spriteram.state(io);
            self.bus.spriteram_buf.state(io);
            self.bus.priority.state(io);
            self.bus.tilegen[0].state(io);
            self.bus.tilegen[1].state(io);
            self.bus.spritegen.state(io);
            self.bus.palette.state(io);
            self.bus.sound.state(io);
            self.bus.vblank_irq.state(io);
            self.bus.in_vblank.state(io);
            self.frame_number.state(io);
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.bus.work_ram)
    }
}

/// Instantiates a Vapor Trail / Kuhga arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = require_region(rom_set, "maincpu")?;
    for byte in &mut main_rom {
        *byte = bitswap8(*byte, &[0, 6, 5, 4, 3, 2, 1, 7]);
    }

    let audio_rom = require_region(rom_set, "audiocpu")?;
    let tiles1_rom = require_region(rom_set, "tiles1")?;
    let tiles2_rom = require_region(rom_set, "tiles2")?;
    let sprites_rom = require_region(rom_set, "sprites")?;
    let oki1_rom = require_region(rom_set, "oki1")?;
    let oki2_rom = require_region(rom_set, "oki2")?;

    let gfx1_8x8 = decode_vaportra_8x8(&tiles1_rom);
    let gfx1_16x16 = decode_vaportra_16x16(&tiles1_rom);
    let gfx2_8x8 = decode_vaportra_8x8(&tiles2_rom);
    let gfx2_16x16 = decode_vaportra_16x16(&tiles2_rom);
    let gfx_spr = decode_vaportra_16x16(&sprites_rom);

    let sound_cfg = DecoHucSoundConfig {
        huc_clock_hz: HUC_HIGH_CLOCK_HZ,
        ym2151_clock_hz: YM2151_CLOCK_HZ,
        ym2203_clock_hz: YM2203_CLOCK_HZ,
        oki1_clock_hz: OKI1_CLOCK_HZ,
        oki1_pin7: true,
        oki2_clock_hz: OKI2_CLOCK_HZ,
        oki2_pin7: true,
        ym2151_irq_mask: huc_irq::IRQ2,
        ym2203_irq_mask: 0,
        soundlatch_irq_mask: huc_irq::IRQ1,
        soundlatch_triggers_nmi: false,
        enable_psg: false,
        mix: DecoMix { mono: true, ym2203: 0.60, ym2151: 0.60, oki: [0.75, 0.60] },
        ym2203_base: 0x10_0000,
        ym2151_base: 0x11_0000,
        oki1_base: 0x12_0000,
        oki2_base: 0x13_0000,
        latch_base: 0x14_0000,
        ram_base: 0x1F_0000,
        ct2_switches_oki1_bank: false,
        ct1_switches_oki2_bank: false,
    };

    let mut driver = VaportraDriver {
        desc: rom_set.desc,
        cpu: M68kCpu::new(),
        bus: VaportraBusState {
            rom: main_rom,
            work_ram: vec![0u16; 0x2000],
            spriteram: vec![0u16; 0x400],
            spriteram_buf: vec![0u16; 0x400],
            priority: [0; 2],
            tilegen: [
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x20),
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x30, 0x40),
            ],
            spritegen: DecoMxc06::new(),
            palette: Deco16Palette::new(1280),
            sound: DecoHucSoundBoard::new(sound_cfg, audio_rom, oki1_rom, oki2_rom),
            vblank_irq: false,
            in_vblank: false,
            input: FrameInput::default(),
            dsw_base: 0xFF7F,
            difficulty: config.difficulty,
        },
        gfx1_8x8,
        gfx1_16x16,
        gfx2_8x8,
        gfx2_16x16,
        gfx_spr,
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        frame_number: 0,
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
