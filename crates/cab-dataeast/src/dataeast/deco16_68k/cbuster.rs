//! Data East Crude Buster / Two Crude (`cbuster.cpp`, PCB DE-0333-3) arcade driver.
//!
//! Supports all 5 sets: `cbuster`, `cbusterw`, `cbusterj`, `twocrude`, and `twocrudea`.
//!
//! Hardware:
//! - Main CPU: Data East 59 (Motorola 68000) @ 12 MHz (bit-swapped program ROM)
//! - Sound CPU: Data East 45 (HuC6280) @ 6 MHz
//! - Sound chips: YM2203 @ 4.0275 MHz, YM2151 @ 3.58 MHz, 2x OKI MSM6295 @ 1.0068 / 2.01375 MHz
//! - Video: Dual DECO 55 tilemap generators (`Deco16Ic`), DECO 52 sprite generator (`DecoSpr`),
//!   2048-entry split 24-bit xBGR888 palette with `0x8E` analog white-level scaling
//!
//! Derived from audited MAME `mame0289` (`src/mame/dataeast/cbuster.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, DecoScreen, DecoSpr,
    DecodedGfx, DrawFlags,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, frame_grid, optional_region, read_rom_u8, read_rom_u16, read_word_ram,
    read_word_ram_u8, require_region, stereo_frames_per_video_frame, vblank_span, write_word_ram,
    write_word_ram_u8,
};

/// Registered driver ID for the Crude Buster / Two Crude board family.
pub const DRIVER_ID: &str = "deco_cbuster";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Crude Buster / Two Crude";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y_TOP: i32 = 8;
const REFRESH_HZ: f64 = 58.0;
const MAIN_CLOCK_HZ: u32 = 12_000_000;
const SCANLINES_PER_FRAME: u32 = 256;

/// Decrypts the Crude Buster / Two Crude big-endian M68000 program ROM in-place.
fn decrypt_cbuster_main_rom(rom: &mut [u8]) {
    for pair in rom.as_chunks_mut::<2>().0 {
        let mut h = pair[0];
        let mut l = pair[1];
        h = (h & 0xCF) | ((h & 0x10) << 1) | ((h & 0x20) >> 1);
        h = (h & 0x5F) | ((h & 0x20) << 2) | ((h & 0x80) >> 2);
        l = (l & 0xBD) | ((l & 0x02) << 5) | ((l & 0x40) >> 5);
        l = (l & 0xF5) | ((l & 0x02) << 2) | ((l & 0x08) >> 2);
        pair[0] = h;
        pair[1] = l;
    }
}

/// Decodes the 16x16 packed 4bpp layout used by `cbuster` tiles and sprites.
fn decode_cbuster_16x16(rom: &[u8]) -> DecodedGfx {
    let planes = [24, 16, 8, 0];
    let xoff = [512, 513, 514, 515, 516, 517, 518, 519, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
    DecodedGfx::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 128 * 8)
}

/// Scales one Crude Buster 24-bit palette entry (`0x8E` analog white level).
#[inline]
fn update_cbuster_palette_entry(pal: &mut Deco16Palette, idx: usize) {
    let lo = pal.ram_lo[idx];
    let hi = pal.ram_hi[idx];
    let r = (u32::from(lo & 0xFF).min(0x8E) * 255 / 0x8E) as u8;
    let g = (u32::from(lo >> 8).min(0x8E) * 255 / 0x8E) as u8;
    let b = (u32::from(hi & 0xFF).min(0x8E) * 255 / 0x8E) as u8;
    pal.palette.set_rgb(idx, r, g, b);
}

fn refresh_cbuster_palette(pal: &mut Deco16Palette) {
    for idx in 0..pal.ram_lo.len() {
        update_cbuster_palette_entry(pal, idx);
    }
}

struct CbusterBoard {
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    tilegen: [Deco16Ic; 2],
    rowscroll: [Vec<u16>; 4],
    spriteram: Vec<u16>,
    spriteram_buf: Vec<u16>,
    sprgen: DecoSpr,
    palette: Deco16Palette,
    sound: DecoHucSoundBoard,
    prot: u16,
    pri: u8,
    vbl_irq: bool,
    in_vblank: bool,
    p1_p2: u16,
    coins: u8,
    dsw: u16,
    frame_count: u64,
}

impl CbusterBoard {
    fn new(
        main_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        oki1_rom: Vec<u8>,
        oki2_rom: Vec<u8>,
        config: &DriverConfig,
    ) -> Self {
        let sound_cfg = DecoHucSoundConfig {
            huc_clock_hz: 6_000_000,
            ym2151_clock_hz: 3_580_000,
            ym2203_clock_hz: 4_027_500,
            oki1_clock_hz: 1_006_875,
            oki1_pin7: true,
            oki2_clock_hz: 2_013_750,
            oki2_pin7: true,
            ym2151_irq_mask: huc_irq::IRQ2,
            ym2203_irq_mask: 0,
            soundlatch_irq_mask: huc_irq::IRQ1,
            soundlatch_triggers_nmi: false,
            enable_psg: false,
            mix: DecoMix { mono: true, ym2203: 0.60, ym2151: 0.45, oki: [0.75, 0.60] },
            ym2203_base: 0x10_0000,
            ym2151_base: 0x11_0000,
            oki1_base: 0x12_0000,
            oki2_base: 0x13_0000,
            latch_base: 0x14_0000,
            ram_base: 0x1F_0000,
            ct2_switches_oki1_bank: false,
            ct1_switches_oki2_bank: false,
        };

        let mut board = Self {
            main_rom,
            main_ram: vec![0u8; 0x4000],
            tilegen: [
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x00, 0x20),
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0x30, 0x40),
            ],
            rowscroll: [vec![0u16; 0x400], vec![0u16; 0x400], vec![0u16; 0x400], vec![0u16; 0x400]],
            spriteram: vec![0u16; 0x400],
            spriteram_buf: vec![0u16; 0x400],
            sprgen: DecoSpr::new(),
            palette: Deco16Palette::new(2048),
            sound: DecoHucSoundBoard::new(sound_cfg, audio_rom, oki1_rom, oki2_rom),
            prot: 0,
            pri: 0,
            vbl_irq: false,
            in_vblank: false,
            p1_p2: 0xFFFF,
            coins: 0xF7,
            dsw: 0x7FFF,
            frame_count: 0,
        };
        board.apply_config(config);
        board
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.tilegen[0].reset();
        self.tilegen[1].reset();
        for rs in &mut self.rowscroll {
            rs.fill(0);
        }
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.sprgen.reset();
        self.palette.reset();
        self.sound.reset();
        self.prot = 0;
        self.pri = 0;
        self.vbl_irq = false;
        self.in_vblank = false;
        self.frame_count = 0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        // Default SW1 = 0xFF (1C/1C, Flip Off), SW2 = 0x7F (3 lives, Normal, Continue Yes, Demo Sound On).
        let mut dsw: u16 = 0x7FFF;
        let diff_bits: u16 = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x0800,
            Difficulty::Default | Difficulty::Normal => 0x0C00,
            Difficulty::Hard => 0x0400,
            Difficulty::Hardest => 0x0000,
        };
        dsw = (dsw & !0x0C00) | diff_bits;
        self.dsw = dsw;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut p = 0xFFFFu16;
        let p1 = input.pads[0];
        if p1.has(ArcadePad::UP) {
            p &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            p &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            p &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            p &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            p &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            p &= !0x0020;
        }
        if p1.has(ArcadePad::BTN3) {
            p &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            p &= !0x0080;
        }

        let p2 = input.pads[1];
        if p2.has(ArcadePad::UP) {
            p &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            p &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            p &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            p &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            p &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            p &= !0x2000;
        }
        if p2.has(ArcadePad::BTN3) {
            p &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            p &= !0x8000;
        }
        self.p1_p2 = p;

        let mut c = 0xF7u8;
        if p1.has(ArcadePad::COIN) {
            c &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            c &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            c &= !0x04;
        }
        self.coins = c;
    }

    fn write_prot(&mut self, data: u16, mem_mask: u16) {
        let val = data & mem_mask;
        match val {
            0x9A00 => self.prot = 0,
            0x00AA => self.prot = 0x74,
            0x0200 => self.prot = 0x63 << 8,
            0x009A => self.prot = 0x0E,
            0x0055 => self.prot = 0x1E,
            0x000E => {
                self.prot = 0x0E;
                self.pri = 0;
            }
            0x0000 => {
                self.prot = 0x0E;
                self.pri = 0;
            }
            0x00F1 => {
                self.prot = 0x36;
                self.pri = 1;
            }
            0x0080 => {
                self.prot = 0x2E;
                self.pri = 1;
            }
            0x0040 => {
                self.prot = 0x1E;
                self.pri = 1;
            }
            0x00C0 => {
                self.prot = 0x3E;
                self.pri = 0;
            }
            0x00FF => {
                self.prot = 0x76;
                self.pri = 1;
            }
            _ => {}
        }
    }

    fn read_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFF => read_rom_u16(&self.main_rom, a as usize),
            0x080000..=0x083FFF => {
                let off = (a - 0x080000) as usize;
                u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
            }
            0x0A0000..=0x0A1FFF => self.tilegen[0].vram_r(0, ((a - 0x0A0000) >> 1) as usize),
            0x0A2000..=0x0A2FFF => self.tilegen[0].vram_r(1, ((a - 0x0A2000) >> 1) as usize),
            0x0A4000..=0x0A47FF => {
                read_word_ram(&self.rowscroll[0], ((a - 0x0A4000) >> 1) as usize)
            }
            0x0A6000..=0x0A67FF => {
                read_word_ram(&self.rowscroll[1], ((a - 0x0A6000) >> 1) as usize)
            }
            0x0A8000..=0x0A8FFF => self.tilegen[1].vram_r(0, ((a - 0x0A8000) >> 1) as usize),
            0x0AA000..=0x0AAFFF => self.tilegen[1].vram_r(1, ((a - 0x0AA000) >> 1) as usize),
            0x0AC000..=0x0AC7FF => {
                read_word_ram(&self.rowscroll[2], ((a - 0x0AC000) >> 1) as usize)
            }
            0x0AE000..=0x0AE7FF => {
                read_word_ram(&self.rowscroll[3], ((a - 0x0AE000) >> 1) as usize)
            }
            0x0B0000..=0x0B07FF => read_word_ram(&self.spriteram, ((a - 0x0B0000) >> 1) as usize),
            0x0B8000..=0x0B8FFF => self.palette.read_lo(((a - 0x0B8000) >> 1) as usize),
            0x0B9000..=0x0B9FFF => self.palette.read_hi(((a - 0x0B9000) >> 1) as usize),
            0x0BC000 => self.p1_p2,
            0x0BC002 => self.dsw,
            0x0BC004 => self.prot,
            0x0BC006 => u16::from(self.coins | if self.in_vblank { 0x08 } else { 0x00 }),
            _ => 0xFFFF,
        }
    }

    fn read_byte(&self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x07FFFF => read_rom_u8(&self.main_rom, a as usize),
            0x080000..=0x083FFF => self.main_ram[(a - 0x080000) as usize],
            0x0A4000..=0x0A47FF => read_word_ram_u8(&self.rowscroll[0], (a - 0x0A4000) as usize),
            0x0A6000..=0x0A67FF => read_word_ram_u8(&self.rowscroll[1], (a - 0x0A6000) as usize),
            0x0AC000..=0x0AC7FF => read_word_ram_u8(&self.rowscroll[2], (a - 0x0AC000) as usize),
            0x0AE000..=0x0AE7FF => read_word_ram_u8(&self.rowscroll[3], (a - 0x0AE000) as usize),
            0x0B0000..=0x0B07FF => read_word_ram_u8(&self.spriteram, (a - 0x0B0000) as usize),
            _ => {
                let w = self.read_word(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
            }
        }
    }

    fn write_word_masked(&mut self, addr: u32, val: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x080000..=0x083FFF => {
                let off = (a - 0x080000) as usize;
                if (mem_mask & 0xFF00) != 0 {
                    self.main_ram[off] = (val >> 8) as u8;
                }
                if (mem_mask & 0x00FF) != 0 {
                    self.main_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x0A0000..=0x0A1FFF => {
                self.tilegen[0].vram_w(0, ((a - 0x0A0000) >> 1) as usize, val, mem_mask);
            }
            0x0A2000..=0x0A2FFF => {
                self.tilegen[0].vram_w(1, ((a - 0x0A2000) >> 1) as usize, val, mem_mask);
            }
            0x0A4000..=0x0A47FF => {
                write_word_ram(
                    &mut self.rowscroll[0],
                    ((a - 0x0A4000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x0A6000..=0x0A67FF => {
                write_word_ram(
                    &mut self.rowscroll[1],
                    ((a - 0x0A6000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x0A8000..=0x0A8FFF => {
                self.tilegen[1].vram_w(0, ((a - 0x0A8000) >> 1) as usize, val, mem_mask);
            }
            0x0AA000..=0x0AAFFF => {
                self.tilegen[1].vram_w(1, ((a - 0x0AA000) >> 1) as usize, val, mem_mask);
            }
            0x0AC000..=0x0AC7FF => {
                write_word_ram(
                    &mut self.rowscroll[2],
                    ((a - 0x0AC000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x0AE000..=0x0AE7FF => {
                write_word_ram(
                    &mut self.rowscroll[3],
                    ((a - 0x0AE000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x0B0000..=0x0B07FF => {
                write_word_ram(&mut self.spriteram, ((a - 0x0B0000) >> 1) as usize, val, mem_mask);
            }
            0x0B4000 => {}
            0x0B5000..=0x0B500F => {
                self.tilegen[0].control_w(((a - 0x0B5000) >> 1) as usize, val, mem_mask);
            }
            0x0B6000..=0x0B600F => {
                self.tilegen[1].control_w(((a - 0x0B6000) >> 1) as usize, val, mem_mask);
            }
            0x0B8000..=0x0B8FFF => {
                let idx = (((a - 0x0B8000) >> 1) as usize) % self.palette.ram_lo.len();
                self.palette.ram_lo[idx] =
                    (self.palette.ram_lo[idx] & !mem_mask) | (val & mem_mask);
                update_cbuster_palette_entry(&mut self.palette, idx);
            }
            0x0B9000..=0x0B9FFF => {
                let idx = (((a - 0x0B9000) >> 1) as usize) % self.palette.ram_hi.len();
                self.palette.ram_hi[idx] =
                    (self.palette.ram_hi[idx] & !mem_mask) | (val & mem_mask);
                update_cbuster_palette_entry(&mut self.palette, idx);
            }
            0x0BC000 => {
                self.spriteram_buf.copy_from_slice(&self.spriteram);
            }
            0x0BC002 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.sound.write_soundlatch((val & 0xFF) as u8);
                }
            }
            0x0BC004 => {
                self.write_prot(val, mem_mask);
            }
            0x0BC006 => {
                self.vbl_irq = false;
            }
            _ => {}
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x080000..=0x083FFF => self.main_ram[(a - 0x080000) as usize] = val,
            0x0A4000..=0x0A47FF => {
                write_word_ram_u8(&mut self.rowscroll[0], (a - 0x0A4000) as usize, val)
            }
            0x0A6000..=0x0A67FF => {
                write_word_ram_u8(&mut self.rowscroll[1], (a - 0x0A6000) as usize, val)
            }
            0x0AC000..=0x0AC7FF => {
                write_word_ram_u8(&mut self.rowscroll[2], (a - 0x0AC000) as usize, val)
            }
            0x0AE000..=0x0AE7FF => {
                write_word_ram_u8(&mut self.rowscroll[3], (a - 0x0AE000) as usize, val)
            }
            0x0B0000..=0x0B07FF => {
                write_word_ram_u8(&mut self.spriteram, (a - 0x0B0000) as usize, val)
            }
            _ => {
                if (a & 1) == 0 {
                    self.write_word_masked(a, u16::from(val) << 8, 0xFF00);
                } else {
                    self.write_word_masked(a & !1, u16::from(val), 0x00FF);
                }
            }
        }
    }
}

impl Stateful for CbusterBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.tilegen[0].state(io);
        self.tilegen[1].state(io);
        for rs in &mut self.rowscroll {
            rs.state(io);
        }
        self.spriteram.state(io);
        self.spriteram_buf.state(io);
        self.sprgen.state(io);
        self.palette.ram_lo.state(io);
        self.palette.ram_hi.state(io);
        if io.loading() {
            refresh_cbuster_palette(&mut self.palette);
        }
        self.sound.state(io);
        self.prot.state(io);
        self.pri.state(io);
        self.vbl_irq.state(io);
        self.in_vblank.state(io);
        self.frame_count.state(io);
    }
}

struct CbusterBus<'a>(&'a mut CbusterBoard);

impl M68kBus for CbusterBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_byte(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.vbl_irq { 4 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.vbl_irq { at } else { u64::MAX }
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (addr & 0x00FF_FFFE) == 0x0BC006
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a <= 0x083FFF
    }
}

struct CbusterDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    board: CbusterBoard,
    gfx_chars: DecodedGfx,
    gfx_tiles1: DecodedGfx,
    gfx_tiles2: DecodedGfx,
    gfx_sprites: DecodedGfx,
    sprite_raw: Vec<u16>,
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
}

impl CbusterDriver {
    fn render_video(&mut self) {
        let flip = (self.board.tilegen[0].control_r(0) & 0x0080) == 0;
        self.board.sprgen.flip_screen = flip;

        self.board.sprgen.draw_to_raw_bitmap(
            &mut self.sprite_raw,
            SCREEN_W as usize,
            SCREEN_H as usize,
            &self.gfx_sprites,
            &self.board.spriteram_buf,
            self.board.frame_count,
            VIS_Y_TOP,
        );

        let saved_ctrl0 = [self.board.tilegen[0].control[0], self.board.tilegen[1].control[0]];
        let flip_bit = if flip { 0x0080 } else { 0x0000 };
        self.board.tilegen[0].control[0] = (saved_ctrl0[0] & !0x0080) | flip_bit;
        self.board.tilegen[1].control[0] = (saved_ctrl0[1] & !0x0080) | flip_bit;

        let bank0_0 = u32::from(self.board.tilegen[0].layers[0].bankval & 0x70) << 8;
        let bank0_1 = u32::from(self.board.tilegen[0].layers[1].bankval & 0x70) << 8;
        let bank1_0 = u32::from(self.board.tilegen[1].layers[0].bankval & 0x70) << 8;
        let bank1_1 = u32::from(self.board.tilegen[1].layers[1].bankval & 0x70) << 8;

        self.screen.clear([0, 0, 0, 0xFF]);

        // PF4 (tilegen[1] layer 1) opaque background
        self.board.tilegen[1].draw_playfield(
            1,
            &mut self.screen,
            &self.board.palette.palette,
            &self.gfx_chars,
            &self.gfx_tiles2,
            Some(&self.board.rowscroll[3]),
            bank1_1,
            VIS_Y_TOP,
            DrawFlags::OPAQUE,
            0,
            0xFF,
            |_, _, _, _| {},
        );

        // Low-priority sprites
        self.board.sprgen.copy_sprite_bitmap(
            &mut self.screen,
            &self.board.palette.palette,
            &self.sprite_raw,
            0x0800,
            0x0900,
            0x100,
            0x0FF,
            0xFF,
        );
        self.board.sprgen.copy_sprite_bitmap(
            &mut self.screen,
            &self.board.palette.palette,
            &self.sprite_raw,
            0x0900,
            0x0900,
            0x500,
            0x0FF,
            0xFF,
        );

        // Middle playfields (order controlled by protection priority flag)
        if self.board.pri != 0 {
            self.board.tilegen[0].draw_playfield(
                1,
                &mut self.screen,
                &self.board.palette.palette,
                &self.gfx_chars,
                &self.gfx_tiles1,
                Some(&self.board.rowscroll[1]),
                bank0_1,
                VIS_Y_TOP,
                DrawFlags::TRANSPARENT,
                0,
                0xFF,
                |_, _, _, _| {},
            );
            self.board.tilegen[1].draw_playfield(
                0,
                &mut self.screen,
                &self.board.palette.palette,
                &self.gfx_chars,
                &self.gfx_tiles2,
                Some(&self.board.rowscroll[2]),
                bank1_0,
                VIS_Y_TOP,
                DrawFlags::TRANSPARENT,
                0,
                0xFF,
                |_, _, _, _| {},
            );
        } else {
            self.board.tilegen[1].draw_playfield(
                0,
                &mut self.screen,
                &self.board.palette.palette,
                &self.gfx_chars,
                &self.gfx_tiles2,
                Some(&self.board.rowscroll[2]),
                bank1_0,
                VIS_Y_TOP,
                DrawFlags::TRANSPARENT,
                0,
                0xFF,
                |_, _, _, _| {},
            );
            self.board.tilegen[0].draw_playfield(
                1,
                &mut self.screen,
                &self.board.palette.palette,
                &self.gfx_chars,
                &self.gfx_tiles1,
                Some(&self.board.rowscroll[1]),
                bank0_1,
                VIS_Y_TOP,
                DrawFlags::TRANSPARENT,
                0,
                0xFF,
                |_, _, _, _| {},
            );
        }

        // High-priority sprites
        self.board.sprgen.copy_sprite_bitmap(
            &mut self.screen,
            &self.board.palette.palette,
            &self.sprite_raw,
            0x0000,
            0x0900,
            0x100,
            0x0FF,
            0xFF,
        );
        self.board.sprgen.copy_sprite_bitmap(
            &mut self.screen,
            &self.board.palette.palette,
            &self.sprite_raw,
            0x0100,
            0x0900,
            0x500,
            0x0FF,
            0xFF,
        );

        // Foreground HUD (tilegen[0] layer 0)
        self.board.tilegen[0].draw_playfield(
            0,
            &mut self.screen,
            &self.board.palette.palette,
            &self.gfx_chars,
            &self.gfx_tiles1,
            Some(&self.board.rowscroll[0]),
            bank0_0,
            VIS_Y_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );

        self.board.tilegen[0].control[0] = saved_ctrl0[0];
        self.board.tilegen[1].control[0] = saved_ctrl0[1];
    }
}

impl ArcadeDriver for CbusterDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "M68000 @ 12 MHz + HuC6280 @ 6 MHz + YM2203 + YM2151 + 2x OKI6295 + 2x DECO55 + DECO52"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input);

        // 58 Hz frames start at VBLANK (line 248), which lasts 529 us, with the VBL interrupt;
        // none at power on.
        let (start, span) =
            frame_grid(self.cpu.cycles(), MAIN_CLOCK_HZ, self.cpu_speed_percent, 58, 1);
        let vblank = vblank_span(span, 529, 58, 1);
        let lines = i64::from(SCANLINES_PER_FRAME);
        if start >= 0 {
            self.board.vbl_irq = true;
            self.cpu.invalidate_irq_cache();
        }

        for l in 0..lines {
            self.board.in_vblank = span * l / lines < vblank;
            let target = (start + span * (l + 1) / lines) as u64;
            let mut bus = CbusterBus(&mut self.board);
            self.cpu.run(&mut bus, target);
        }

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(stereo_frames);
        }
        self.board.sound.step_frame(REFRESH_HZ, render_audio, &mut self.mixer);
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_video();
        }
        self.board.frame_count = self.board.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.board.reset();
        let mut bus = CbusterBus(&mut self.board);
        self.cpu.reset(&mut bus);
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        self.board.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.board.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.main_ram)
    }
}

/// Instantiates a Crude Buster / Two Crude arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = require_region(rom_set, "maincpu")?;
    decrypt_cbuster_main_rom(&mut main_rom);

    let audio_rom = require_region(rom_set, "audiocpu")?;
    let tiles1_rom = require_region(rom_set, "tiles1")?;
    let tiles2_rom = require_region(rom_set, "tiles2")?;
    let sprites_rom = require_region(rom_set, "sprites")?;
    let oki1_rom = optional_region(rom_set, "oki1");
    let oki2_rom = optional_region(rom_set, "oki2");

    let gfx_chars = DecodedGfx::decode_deco_8x8_4bpp_packed(&tiles1_rom);
    let gfx_tiles1 = decode_cbuster_16x16(&tiles1_rom);
    let gfx_tiles2 = decode_cbuster_16x16(&tiles2_rom);
    let gfx_sprites = decode_cbuster_16x16(&sprites_rom);

    let mut board = CbusterBoard::new(main_rom, audio_rom, oki1_rom, oki2_rom, config);
    let mut cpu = M68kCpu::new();
    {
        let mut bus = CbusterBus(&mut board);
        cpu.reset(&mut bus);
    }

    Ok(Box::new(CbusterDriver {
        desc: rom_set.desc,
        cpu,
        board,
        gfx_chars,
        gfx_tiles1,
        gfx_tiles2,
        gfx_sprites,
        sprite_raw: vec![0u16; (SCREEN_W * SCREEN_H) as usize],
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_speed_percent: config.cpu_speed_percent,
    }))
}
