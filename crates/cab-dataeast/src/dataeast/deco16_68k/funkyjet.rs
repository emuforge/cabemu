//! Data East / Mitchell Funky Jet & Sotsugyo Shousho (`funkyjet`) DECO 16-bit
//! 68000 arcade board driver (DE-0372-0 PCB).
//!
//! Hardware: M68000 (IC 59) @ 14.161 MHz, HuC6280 (IC 45) @ 8.055 MHz,
//! YM2151 @ 3.58 MHz, OKI MSM6295 @ 1 MHz, DECO 146 protection/I/O ASIC,
//! DECO 74 encrypted dual-playfield tilemap generator (`Deco16Ic`), DECO 52
//! sprite generator (`DecoSpr`), 12-bit xBGR444 palette RAM.
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `funkyjet.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, DecoProtChip, DecoScreen,
    DecoSpr, DecodedGfx, DrawFlags, deco74_decrypt_gfx,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, read_rom_u16, read_word_ram, require_region,
    stereo_frames_per_video_frame, vblank_span, write_word_ram,
};

/// Unique driver identifier for the Funky Jet / Sotsugyo Shousho hardware family.
pub const DRIVER_ID: &str = "deco_funkyjet";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East / Mitchell Funky Jet (DECO 146 + DECO 74 + DECO16IC)";

const MAIN_CLOCK_HZ: u32 = 28_322_000 / 2;
const HUC_HIGH_CLOCK_HZ: u32 = 32_220_000 / 4 / 3;
const YM2151_CLOCK_HZ: u32 = 32_220_000 / 9;
const OKI_CLOCK_HZ: u32 = 28_000_000 / 28;
const REFRESH_HZ: f64 = 58.0;
const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const Y_CLIP_TOP: i32 = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DswVariant {
    FunkyJetWorld,
    FunkyJetJapan,
    Sotsugyo,
}

fn decode_two_half_8x8(rom: &[u8]) -> DecodedGfx {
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

fn decode_two_half_16x16(rom: &[u8]) -> DecodedGfx {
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

struct FunkyjetBusState {
    rom: Vec<u8>,
    work_ram: Vec<u16>,
    spriteram: Vec<u16>,
    rowscroll: [Vec<u16>; 2],
    tilegen: Deco16Ic,
    sprgen: DecoSpr,
    palette: Deco16Palette,
    prot: DecoProtChip,
    sound: DecoHucSoundBoard,
    vblank_irq: bool,
    in_vblank: bool,
    input: FrameInput,
    dsw_variant: DswVariant,
    dsw_base: u16,
    free_play: bool,
    difficulty: Difficulty,
}

impl FunkyjetBusState {
    fn port_inputs(&self) -> u16 {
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
        if p1.has(ArcadePad::BTN3) {
            v &= !0x0040;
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
        if p2.has(ArcadePad::BTN3) {
            v &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x8000;
        }
        v
    }

    fn port_system(&self) -> u16 {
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
            dsw &= !0x0001;
        }
        match self.dsw_variant {
            DswVariant::Sotsugyo => {
                if self.free_play {
                    dsw &= !0x4000;
                }
                match self.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy => {
                        dsw = (dsw & !0x3000) | 0x3000;
                    }
                    Difficulty::Normal => {
                        dsw = (dsw & !0x3000) | 0x2000;
                    }
                    Difficulty::Hard => {
                        dsw = (dsw & !0x3000) | 0x1000;
                    }
                    Difficulty::Hardest => {
                        dsw &= !0x3000;
                    }
                }
            }
            DswVariant::FunkyJetWorld | DswVariant::FunkyJetJapan => {
                if self.free_play {
                    dsw &= !0x0400;
                }
                match self.difficulty {
                    Difficulty::Default => {}
                    Difficulty::Easiest | Difficulty::Easy => {
                        dsw = (dsw & !0x3000) | 0x1000;
                    }
                    Difficulty::Normal => {
                        dsw = (dsw & !0x3000) | 0x3000;
                    }
                    Difficulty::Hard => {
                        dsw = (dsw & !0x3000) | 0x2000;
                    }
                    Difficulty::Hardest => {
                        dsw &= !0x3000;
                    }
                }
            }
        }
        dsw
    }

    #[inline]
    fn ioprot_addr(addr: u32) -> u16 {
        let real = (addr.wrapping_sub(0x18_0000)) & !1;
        ((((real >> 14) & 0x0F) << 11) | (real & 0x07FF)) as u16
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x07_FFFF => read_rom_u16(&self.rom, a as usize),
            0x12_0000..=0x12_07FF => self.palette.read_lo(((a - 0x12_0000) >> 1) as usize),
            0x14_0000..=0x14_3FFF => read_word_ram(&self.work_ram, ((a - 0x14_0000) >> 1) as usize),
            0x16_0000..=0x16_07FF => {
                read_word_ram(&self.spriteram, ((a - 0x16_0000) >> 1) as usize)
            }
            0x18_0000..=0x18_3FFF => {
                let pa = self.port_inputs();
                let pb = self.port_system();
                let pc = self.port_dsw();
                let (val, _) = self.prot.read_data(Self::ioprot_addr(a), pa, pb, pc);
                val
            }
            0x30_0000..=0x30_000F => self.tilegen.control_r(((a - 0x30_0000) >> 1) as usize),
            0x32_0000..=0x32_1FFF => self.tilegen.vram_r(0, ((a - 0x32_0000) >> 1) as usize),
            0x32_2000..=0x32_3FFF => self.tilegen.vram_r(1, ((a - 0x32_2000) >> 1) as usize),
            0x34_0000..=0x34_0BFF => {
                read_word_ram(&self.rowscroll[0], ((a - 0x34_0000) >> 1) as usize)
            }
            0x34_2000..=0x34_2BFF => {
                read_word_ram(&self.rowscroll[1], ((a - 0x34_2000) >> 1) as usize)
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x12_0000..=0x12_07FF => {
                self.palette.write_xbgr444(((a - 0x12_0000) >> 1) as usize, data, mem_mask);
            }
            0x14_0000..=0x14_3FFF => {
                write_word_ram(&mut self.work_ram, ((a - 0x14_0000) >> 1) as usize, data, mem_mask);
            }
            0x16_0000..=0x16_07FF => {
                write_word_ram(
                    &mut self.spriteram,
                    ((a - 0x16_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x18_0000..=0x18_3FFF => {
                let (_, snd) = self.prot.write_data(Self::ioprot_addr(a), data, mem_mask);
                if let Some(val) = snd {
                    self.sound.write_soundlatch(val);
                }
            }
            0x30_0000..=0x30_000F => {
                self.tilegen.control_w(((a - 0x30_0000) >> 1) as usize, data, mem_mask);
            }
            0x32_0000..=0x32_1FFF => {
                self.tilegen.vram_w(0, ((a - 0x32_0000) >> 1) as usize, data, mem_mask);
            }
            0x32_2000..=0x32_3FFF => {
                self.tilegen.vram_w(1, ((a - 0x32_2000) >> 1) as usize, data, mem_mask);
            }
            0x34_0000..=0x34_0BFF => {
                write_word_ram(
                    &mut self.rowscroll[0],
                    ((a - 0x34_0000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            0x34_2000..=0x34_2BFF => {
                write_word_ram(
                    &mut self.rowscroll[1],
                    ((a - 0x34_2000) >> 1) as usize,
                    data,
                    mem_mask,
                );
            }
            _ => {}
        }
    }
}

struct FunkyjetBusView<'a>(&'a mut FunkyjetBusState);

impl M68kBus for FunkyjetBusView<'_> {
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
        a < 0x08_0000 || (0x14_0000..=0x14_3FFF).contains(&a)
    }
}

/// Emulated Funky Jet / Sotsugyo Shousho arcade board.
pub struct FunkyjetDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    bus: FunkyjetBusState,
    gfx_8x8: DecodedGfx,
    gfx_16x16: DecodedGfx,
    gfx_spr: DecodedGfx,
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
    frame_number: u64,
}

impl FunkyjetDriver {
    fn render_frame(&mut self) {
        let flip = self.bus.tilegen.flip_screen();
        self.bus.sprgen.flip_screen = flip;
        self.screen.clear(self.bus.palette.palette.get(768));

        self.bus.tilegen.draw_playfield(
            1,
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.bus.rowscroll[1]),
            0,
            Y_CLIP_TOP,
            DrawFlags::OPAQUE,
            0,
            0xFF,
            |_, _, _, _| {},
        );
        self.bus.tilegen.draw_playfield(
            0,
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_8x8,
            &self.gfx_16x16,
            Some(&self.bus.rowscroll[0]),
            0,
            Y_CLIP_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );
        self.bus.sprgen.draw_sprites(
            &mut self.screen,
            &self.bus.palette.palette,
            &self.gfx_spr,
            &self.bus.spriteram,
            self.frame_number,
            Y_CLIP_TOP,
            0,
            |raw_x, _| (raw_x >> 9) & 0x0F,
            None::<fn(u16, bool) -> u8>,
        );
    }
}

impl ArcadeDriver for FunkyjetDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 14.16 MHz + HuC6280 @ 8.055 MHz + YM2151 + OKI6295 + DECO146 + DECO74 + DECO52"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        // 58 Hz frames start at VBLANK, which lasts 529 us (`funkyjet.cpp`), with `irq6_line_hold`;
        // none at power on.
        let (start, span) =
            frame_grid(self.cpu.cycles(), MAIN_CLOCK_HZ, self.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 529, 58, 1);

        self.bus.in_vblank = true;
        if start >= 0 {
            self.bus.vblank_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        self.cpu.run(&mut FunkyjetBusView(&mut self.bus), (start + vblank).max(0) as u64);
        self.bus.in_vblank = false;
        self.cpu.run(&mut FunkyjetBusView(&mut self.bus), (start + span) as u64);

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
        self.bus.rowscroll[0].fill(0);
        self.bus.rowscroll[1].fill(0);
        self.bus.tilegen.reset();
        self.bus.sprgen.reset();
        self.bus.palette.reset();
        self.bus.prot.reset();
        self.bus.sound.reset();
        self.bus.vblank_irq = false;
        self.bus.in_vblank = false;
        self.frame_number = 0;
        self.cpu.set_cycles(0);
        self.cpu.reset(&mut FunkyjetBusView(&mut self.bus));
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
        self.bus.difficulty = config.difficulty;
        let lo = if config.dip_a != 0 { config.dip_a } else { (self.bus.dsw_base & 0xFF) as u8 };
        let hi = if config.dip_b != 0 { config.dip_b } else { (self.bus.dsw_base >> 8) as u8 };
        self.bus.dsw_base = (u16::from(hi) << 8) | u16::from(lo);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FJET", 1, |io, _| {
            self.cpu.state(io);
            self.bus.work_ram.state(io);
            self.bus.spriteram.state(io);
            self.bus.rowscroll[0].state(io);
            self.bus.rowscroll[1].state(io);
            self.bus.tilegen.state(io);
            self.bus.sprgen.state(io);
            self.bus.palette.state(io);
            if io.loading() {
                self.bus.palette.refresh_all_xbgr444();
            }
            self.bus.prot.state(io);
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

/// Instantiates a Funky Jet / Sotsugyo Shousho arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = require_region(rom_set, "maincpu")?;
    let audio_rom = require_region(rom_set, "audiocpu")?;
    let mut tiles_rom = require_region(rom_set, "tiles")?;
    deco74_decrypt_gfx(&mut tiles_rom);
    let sprites_rom = require_region(rom_set, "sprites")?;
    let oki_rom = require_region(rom_set, "oki")?;

    let gfx_8x8 = decode_two_half_8x8(&tiles_rom);
    let gfx_16x16 = decode_two_half_16x16(&tiles_rom);
    let gfx_spr = decode_two_half_16x16(&sprites_rom);

    let mut tilegen = Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x10, 0x20);
    // Hardware 1-pixel horizontal scroll offset verified on real PCBs (funkyjet.cpp).
    tilegen.layers[0].scrolldx_16 = (1, 1);
    tilegen.layers[0].scrolldx_8 = (1, 1);
    tilegen.layers[1].scrolldx_16 = (1, 1);
    tilegen.layers[1].scrolldx_8 = (1, 1);

    let mut prot = DecoProtChip::new_deco146();
    prot.set_interface_scramble_interleave();
    prot.set_use_magic_read_address_xor(false);

    let sound_cfg = DecoHucSoundConfig {
        huc_clock_hz: HUC_HIGH_CLOCK_HZ,
        ym2151_clock_hz: YM2151_CLOCK_HZ,
        ym2203_clock_hz: 0,
        oki1_clock_hz: OKI_CLOCK_HZ,
        oki1_pin7: true,
        oki2_clock_hz: 0,
        oki2_pin7: true,
        ym2151_irq_mask: huc_irq::IRQ2,
        ym2203_irq_mask: 0,
        soundlatch_irq_mask: huc_irq::IRQ1,
        soundlatch_triggers_nmi: false,
        enable_psg: false,
        mix: DecoMix { mono: false, ym2203: 0.00, ym2151: 0.45, oki: [0.50, 0.00] },
        ym2203_base: 0,
        ym2151_base: 0x11_0000,
        oki1_base: 0x12_0000,
        oki2_base: 0,
        latch_base: 0x14_0000,
        ram_base: 0x1F_0000,
        ct2_switches_oki1_bank: false,
        ct1_switches_oki2_bank: false,
    };

    let (dsw_variant, dsw_base) = match rom_set.desc.shortname {
        "sotsugyo" | "sotsugyok" => (DswVariant::Sotsugyo, 0xEDFF),
        "funkyjetj" | "funkyjeta2" => (DswVariant::FunkyJetJapan, 0xFEFF),
        _ => (DswVariant::FunkyJetWorld, 0xFFFF),
    };

    let mut driver = FunkyjetDriver {
        desc: rom_set.desc,
        cpu: M68kCpu::new(),
        bus: FunkyjetBusState {
            rom: main_rom,
            work_ram: vec![0u16; 0x2000],
            spriteram: vec![0u16; 0x400],
            rowscroll: [vec![0u16; 0x600], vec![0u16; 0x600]],
            tilegen,
            sprgen: DecoSpr::new(),
            palette: Deco16Palette::new(1024),
            prot,
            sound: DecoHucSoundBoard::new(sound_cfg, audio_rom, oki_rom, Vec::new()),
            vblank_irq: false,
            in_vblank: false,
            input: FrameInput::default(),
            dsw_variant,
            dsw_base,
            free_play: config.free_play,
            difficulty: config.difficulty,
        },
        gfx_8x8,
        gfx_16x16,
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
