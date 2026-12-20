//! Mitchell / Data East Mad Motor (`madmotor`) DECO 16-bit 68000 arcade driver.
//!
//! Hardware: M68000 (IC 59) @ 12 MHz, HuC6280 (IC 45) @ 4.0265 MHz, YM2203 @ 3.58 MHz,
//! YM2151 @ 3.58 MHz, dual OKI MSM6295 (@ 1.024 MHz and @ 2.048 MHz), triple BAC06
//! playfield tilemap generators (`DecoBac06`), MXC06 sprite generator (`DecoMxc06`),
//! and 12-bit xBGR444 palette RAM (1024 entries).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `madmotor.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{
    DecoBac06, DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, DecoMxc06, DecoScreen, DecodedGfx,
    DrawFlags,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, read_rom_u16, read_word_ram, require_region,
    stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Unique driver identifier for the Mad Motor hardware family.
pub const DRIVER_ID: &str = "deco_madmotor";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Mitchell / Data East Mad Motor (3x BAC06 + MXC06 + HuC6280)";

const MAIN_CLOCK_HZ: u32 = 24_000_000 / 2;
const HUC_HIGH_CLOCK_HZ: u32 = 8_053_000 / 2 / 3;
const YM2203_CLOCK_HZ: u32 = 21_477_272 / 6;
const YM2151_CLOCK_HZ: u32 = 21_477_272 / 6;
const OKI1_CLOCK_HZ: u32 = 1_023_924;
const OKI2_CLOCK_HZ: u32 = 2_047_848;
const REFRESH_HZ: f64 = 58.0;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const Y_CLIP_TOP: i32 = 8;

/// Decodes Mad Motor 8x8 4bpp char ROM (`RGN_FRAC(1,2)`, planes `[half + 8, half, 8, 0]`).
fn decode_madmotor_8x8(rom: &[u8]) -> DecodedGfx {
    let half_bits = (rom.len() * 8) / 2;
    let char_inc = 16 * 8;
    let count = half_bits / char_inc;
    let planes = [half_bits + 8, half_bits, 8, 0];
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

/// Decodes Mad Motor 16x16 4bpp tile/sprite ROM (`RGN_FRAC(1,2)`, planes `[half + 8, half, 8, 0]`).
fn decode_madmotor_16x16(rom: &[u8]) -> DecodedGfx {
    let half_bits = (rom.len() * 8) / 2;
    let char_inc = 64 * 8;
    let count = half_bits / char_inc;
    let planes = [half_bits + 8, half_bits, 8, 0];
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

struct MadmotorBusState {
    rom: Vec<u8>,
    work_ram: Vec<u16>,
    scroll_extra_ram: Vec<u16>,
    spriteram: Vec<u16>,
    tilegen: [DecoBac06; 3],
    spritegen: DecoMxc06,
    palette: Deco16Palette,
    sound: DecoHucSoundBoard,
    vblank_irq: bool,
    in_vblank: bool,
    input: FrameInput,
    dsw_base: u16,
    difficulty: Difficulty,
}

impl MadmotorBusState {
    fn port_p1_p2(&self) -> u16 {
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

    fn port_dsw(&self) -> u16 {
        let lo =
            if self.input.dip_a != 0 { self.input.dip_a } else { (self.dsw_base & 0xFF) as u8 };
        let hi = if self.input.dip_b != 0 { self.input.dip_b } else { (self.dsw_base >> 8) as u8 };
        let mut dsw = (u16::from(hi) << 8) | u16::from(lo);
        match self.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => {
                dsw = (dsw & !0x0C00) | 0x0800;
            }
            Difficulty::Normal => {
                dsw = (dsw & !0x0C00) | 0x0C00;
            }
            Difficulty::Hard => {
                dsw = (dsw & !0x0C00) | 0x0400;
            }
            Difficulty::Hardest => {
                dsw &= !0x0C00;
            }
        }
        dsw
    }

    fn port_system(&self) -> u16 {
        let mut v = 0xFFF7u16;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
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

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x07_FFFF => read_rom_u16(&self.rom, a as usize),
            0x18_0000..=0x18_0007 => self.tilegen[0].ctrlreg_r(((a - 0x18_0000) >> 1) as usize),
            0x18_0010..=0x18_0017 => self.tilegen[0].scrollreg_r(((a - 0x18_0010) >> 1) as usize),
            0x18_4000..=0x18_407F => self.tilegen[0].colscroll_r(((a - 0x18_4000) >> 1) as usize),
            0x18_4080..=0x18_43FF => {
                read_word_ram(&self.scroll_extra_ram, ((a - 0x18_4080) >> 1) as usize)
            }
            0x18_4400..=0x18_47FF => self.tilegen[0].rowscroll_r(((a - 0x18_4400) >> 1) as usize),
            0x18_8000..=0x18_9FFF => self.tilegen[0].vram_r(((a - 0x18_8000) >> 1) as usize),
            0x18_C000 => 0,
            0x19_0000..=0x19_0007 => self.tilegen[1].ctrlreg_r(((a - 0x19_0000) >> 1) as usize),
            0x19_0010..=0x19_0017 => self.tilegen[1].scrollreg_r(((a - 0x19_0010) >> 1) as usize),
            0x19_8000..=0x19_87FF => self.tilegen[1].vram_r(((a - 0x19_8000) >> 1) as usize),
            0x19_C000 => 0,
            0x1A_0000..=0x1A_0007 => self.tilegen[2].ctrlreg_r(((a - 0x1A_0000) >> 1) as usize),
            0x1A_0010..=0x1A_0017 => self.tilegen[2].scrollreg_r(((a - 0x1A_0010) >> 1) as usize),
            0x1A_4000..=0x1A_4FFF => self.tilegen[2].vram_r(((a - 0x1A_4000) >> 1) as usize),
            0x3E_0000..=0x3E_3FFF => read_word_ram(&self.work_ram, ((a - 0x3E_0000) >> 1) as usize),
            0x3E_8000..=0x3E_87FF => {
                read_word_ram(&self.spriteram, ((a - 0x3E_8000) >> 1) as usize)
            }
            0x3F_0000..=0x3F_07FF => self.palette.read_lo(((a - 0x3F_0000) >> 1) as usize),
            0x3F_8002 => self.port_p1_p2(),
            0x3F_8004 => self.port_dsw(),
            0x3F_8006 => self.port_system(),
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x18_0000..=0x18_0007 => {
                self.tilegen[0].ctrlreg_w(((a - 0x18_0000) >> 1) as usize, data, mem_mask);
            }
            0x18_0010..=0x18_0017 => {
                self.tilegen[0].scrollreg_w(((a - 0x18_0010) >> 1) as usize, data, mem_mask);
            }
            0x18_4000..=0x18_407F => {
                self.tilegen[0].colscroll_w(((a - 0x18_4000) >> 1) as usize, data, mem_mask);
            }
            0x18_4080..=0x18_43FF => {
                write_word_ram(
                    &mut self.scroll_extra_ram,
                    ((a - 0x18_4080) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x18_4400..=0x18_47FF => {
                self.tilegen[0].rowscroll_w(((a - 0x18_4400) >> 1) as usize, data, mem_mask);
            }
            0x18_8000..=0x18_9FFF => {
                self.tilegen[0].vram_w(((a - 0x18_8000) >> 1) as usize, data, mem_mask);
            }
            0x19_0000..=0x19_0007 => {
                self.tilegen[1].ctrlreg_w(((a - 0x19_0000) >> 1) as usize, data, mem_mask);
            }
            0x19_0010..=0x19_0017 => {
                self.tilegen[1].scrollreg_w(((a - 0x19_0010) >> 1) as usize, data, mem_mask);
            }
            0x19_8000..=0x19_87FF => {
                self.tilegen[1].vram_w(((a - 0x19_8000) >> 1) as usize, data, mem_mask);
            }
            0x1A_0000..=0x1A_0007 => {
                self.tilegen[2].ctrlreg_w(((a - 0x1A_0000) >> 1) as usize, data, mem_mask);
            }
            0x1A_0010..=0x1A_0017 => {
                self.tilegen[2].scrollreg_w(((a - 0x1A_0010) >> 1) as usize, data, mem_mask);
            }
            0x1A_4000..=0x1A_4FFF => {
                self.tilegen[2].vram_w(((a - 0x1A_4000) >> 1) as usize, data, mem_mask);
            }
            0x3E_0000..=0x3E_3FFF => {
                write_word_ram(&mut self.work_ram, ((a - 0x3E_0000) >> 1) as usize, data, mem_mask);
            }
            0x3E_8000..=0x3E_87FF => {
                write_word_ram(
                    &mut self.spriteram,
                    ((a - 0x3E_8000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x3F_0000..=0x3F_07FF => {
                self.palette.write_xbgr444(((a - 0x3F_0000) >> 1) as usize, data, mem_mask);
            }
            0x3F_C004 if (mem_mask & 0x00FF) != 0 => {
                self.sound.write_soundlatch((data & 0xFF) as u8);
            }
            _ => {}
        }
    }
}

struct MadmotorBusView<'a>(&'a mut MadmotorBusState);

impl M68kBus for MadmotorBusView<'_> {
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
        a < 0x08_0000 || (0x3E_0000..=0x3E_3FFF).contains(&a)
    }
}

/// Emulated Mitchell / Data East Mad Motor arcade board.
pub struct MadmotorDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    bus: MadmotorBusState,
    gfx_char: DecodedGfx,
    gfx_tiles1: DecodedGfx,
    gfx_tiles2: DecodedGfx,
    gfx_spr: DecodedGfx,
    gfx_empty: DecodedGfx,
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
    frame_number: u64,
}

impl MadmotorDriver {
    fn render_frame(&mut self) {
        let flip = (self.bus.tilegen[0].ctrlreg[0] & 0x0080) != 0;
        self.bus.tilegen[0].flip_screen = flip;
        self.bus.tilegen[1].flip_screen = flip;
        self.bus.tilegen[2].flip_screen = flip;
        self.bus.spritegen.flip_screen = flip;

        self.screen.clear([0, 0, 0, 0xFF]);

        let col2 = if self.bus.tilegen[2].is_8x8() { 0 } else { 768 };
        self.bus.tilegen[2].draw(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_char,
            &self.gfx_tiles2,
            col2,
            Y_CLIP_TOP,
            DrawFlags::OPAQUE,
            0,
            0xFF,
            |_, _, _| {},
        );

        let col1 = if self.bus.tilegen[1].is_8x8() { 0 } else { 512 };
        self.bus.tilegen[1].draw(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_char,
            &self.gfx_tiles1,
            col1,
            Y_CLIP_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _| {},
        );

        self.bus.spritegen.draw_sprites(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_spr,
            &self.bus.spriteram,
            self.frame_number,
            256,
            Y_CLIP_TOP,
            None::<fn(&mut u32, &mut u8)>,
        );

        self.bus.tilegen[0].draw(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_char,
            &self.gfx_empty,
            0,
            Y_CLIP_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _| {},
        );
    }
}

impl ArcadeDriver for MadmotorDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 12 MHz + HuC6280 @ 4.03 MHz + YM2203 + YM2151 + 2x OKI6295 + 3x BAC06 + MXC06"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        // 58 Hz frames start at VBLANK, which lasts 2500 us (`madmotor.cpp`), with
        // `irq6_line_hold`; none at power on.
        let (start, span) =
            frame_grid(self.cpu.cycles(), MAIN_CLOCK_HZ, self.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 2500, 58, 1);

        self.bus.in_vblank = true;
        if start >= 0 {
            self.bus.vblank_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        self.cpu.run(&mut MadmotorBusView(&mut self.bus), (start + vblank).max(0) as u64);
        self.bus.in_vblank = false;
        self.cpu.run(&mut MadmotorBusView(&mut self.bus), (start + span) as u64);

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
        self.bus.scroll_extra_ram.fill(0);
        self.bus.spriteram.fill(0);
        self.bus.tilegen[0].reset();
        self.bus.tilegen[1].reset();
        self.bus.tilegen[2].reset();
        self.bus.spritegen.reset();
        self.bus.palette.reset();
        self.bus.sound.reset();
        self.bus.vblank_irq = false;
        self.bus.in_vblank = false;
        self.frame_number = 0;
        self.cpu.set_cycles(0);
        self.cpu.reset(&mut MadmotorBusView(&mut self.bus));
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
        io.section(*b"MADM", 1, |io, _| {
            self.cpu.state(io);
            self.bus.work_ram.state(io);
            self.bus.scroll_extra_ram.state(io);
            self.bus.spriteram.state(io);
            self.bus.tilegen[0].state(io);
            self.bus.tilegen[1].state(io);
            self.bus.tilegen[2].state(io);
            self.bus.spritegen.state(io);
            self.bus.palette.state(io);
            if io.loading() {
                self.bus.palette.refresh_all_xbgr444();
            }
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

/// Instantiates a Mad Motor arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = require_region(rom_set, "maincpu")?;
    for byte in &mut main_rom {
        let mut v = *byte;
        v = (v & 0xDB) | ((v & 0x04) << 3) | ((v & 0x20) >> 3);
        v = (v & 0x7E) | ((v & 0x01) << 7) | ((v & 0x80) >> 7);
        *byte = v;
    }

    let audio_rom = require_region(rom_set, "audiocpu")?;
    let char_rom = require_region(rom_set, "char")?;
    let tiles1_rom = require_region(rom_set, "tiles1")?;
    let tiles2_rom = require_region(rom_set, "tiles2")?;
    let sprites_rom = require_region(rom_set, "sprites")?;
    let oki1_rom = require_region(rom_set, "oki1")?;
    let oki2_rom = require_region(rom_set, "oki2")?;

    let gfx_char = decode_madmotor_8x8(&char_rom);
    let gfx_tiles1 = decode_madmotor_16x16(&tiles1_rom);
    let gfx_tiles2 = decode_madmotor_16x16(&tiles2_rom);
    let gfx_spr = decode_madmotor_16x16(&sprites_rom);

    let mut tg0 = DecoBac06::new();
    tg0.wide = 0;
    tg0.supports_16x16 = false;
    let mut tg1 = DecoBac06::new();
    tg1.wide = 0;
    let mut tg2 = DecoBac06::new();
    tg2.wide = 1;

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
        mix: DecoMix { mono: true, ym2203: 0.40, ym2151: 0.45, oki: [0.50, 0.25] },
        ym2203_base: 0x10_0000,
        ym2151_base: 0x11_0000,
        oki1_base: 0x12_0000,
        oki2_base: 0x13_0000,
        latch_base: 0x14_0000,
        ram_base: 0x1F_0000,
        ct2_switches_oki1_bank: false,
        ct1_switches_oki2_bank: false,
    };

    let mut driver = MadmotorDriver {
        desc: rom_set.desc,
        cpu: M68kCpu::new(),
        bus: MadmotorBusState {
            rom: main_rom,
            work_ram: vec![0u16; 0x2000],
            scroll_extra_ram: vec![0u16; 0x1C0],
            spriteram: vec![0u16; 0x400],
            tilegen: [tg0, tg1, tg2],
            spritegen: DecoMxc06::new(),
            palette: Deco16Palette::new(1024),
            sound: DecoHucSoundBoard::new(sound_cfg, audio_rom, oki1_rom, oki2_rom),
            vblank_irq: false,
            in_vblank: false,
            input: FrameInput::default(),
            dsw_base: 0x4F7F,
            difficulty: config.difficulty,
        },
        gfx_char,
        gfx_tiles1,
        gfx_tiles2,
        gfx_spr,
        gfx_empty: DecodedGfx::default(),
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        frame_number: 0,
    };
    driver.apply_config(config);
    driver.reset();
    Ok(Box::new(driver))
}
