//! NMK / MOSS Macross Plus & Quiz Bishoujo Senshi Sailor Moon (`macrossp`) arcade board driver.
//!
//! Hardware facts derived from audited MAME `mame0289` (`src/mame/nmk/macrossp.cpp`,
//! BSD-3-Clause, copyright David Haywood & Luca Elia):
//! - Main CPU: Motorola MC68EC020 @ 25 MHz (`50 MHz / 2`), VBlank IRQ 3.
//! - Sound CPU: Motorola MC68000 @ 16 MHz (`32 MHz / 2`), sound command latch IRQ 2.
//! - Audio: Ensoniq ES5506 (OTTO) @ 16 MHz, up to 4 sample banks (`ensoniq.0`, `ensoniq.2`).
//! - Video: 384x240 (`macrossp`, ROT270) or 384x224 (`quizmoon`, ROT0) @ 60 Hz;
//!   three 64x64 16x16x8 background tilemaps with per-line zoom, one 64x64 16x16x4
//!   text overlay, 2-frame buffered zoomed alpha-blended 16x16x8 sprites, and 4096-entry
//!   `RGBx_888` palette with global fade.

use cab_board::frame;
use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_es5505::{Es5505, SampleEndian};
use forge_m68000 as m68k;
use forge_m68020::{self as m020, Model};
use forge_state::{StateIo, Stateful};

use crate::m68020_arcade::shared::{
    blend_rgba, read_be16, read_be32, read_u8_from_u32, read_u16_from_u32, read_u32_from_u32,
    write_u8_to_u32, write_u16_to_u32, write_u32_to_u32,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: u64 = 25_000_000;
const SOUND_CLOCK_HZ: u64 = 16_000_000;
const ES5506_CLOCK_HZ: u64 = 16_000_000;
const FRAME_HZ_NUM: u64 = 60;
const FRAME_HZ_DEN: u64 = 1;
/// Native ES5506 sample rate at 16 MHz with 32 voices (`16_000_000 / (16 * 32) = 31250 Hz`).
const ES5506_NATIVE_RATE: usize = 31_250;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (DEFAULT_SAMPLE_RATE as usize) / 60;

const SCREEN_W: u32 = 384;

const fn rom_entry(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

static MACROSSP_MAIN: [RomEntry; 4] = [
    rom_entry("bp964a-c.u1", 0x080000, 0x39da_35e7, 0x000003, RomFlags::SKIP_3),
    rom_entry("bp964a-c.u2", 0x080000, 0x86d0_ca6a, 0x000002, RomFlags::SKIP_3),
    rom_entry("bp964a-c.u3", 0x080000, 0xfb89_5a7b, 0x000001, RomFlags::SKIP_3),
    rom_entry("bp964a-c.u4", 0x080000, 0x8c8b_966c, 0x000000, RomFlags::SKIP_3),
];
static MACROSSP_AUDIO: [RomEntry; 2] = [
    rom_entry("bp964a.u20", 0x080000, 0x1296_0cbb, 0x000001, RomFlags::SKIP_1),
    rom_entry("bp964a.u21", 0x080000, 0x87bd_d2fc, 0x000000, RomFlags::SKIP_1),
];
static MACROSSP_USER1: [RomEntry; 1] =
    [rom_entry("bp964a.u49", 0x020000, 0xad20_3f76, 0x000000, RomFlags::OPTIONAL)];
static MACROSSP_SPRITES: [RomEntry; 4] = [
    rom_entry("bp964a.u9", 0x400000, 0xbd51_a70d, 0x000003, RomFlags::SKIP_3),
    rom_entry("bp964a.u10", 0x400000, 0xab84_bba7, 0x000002, RomFlags::SKIP_3),
    rom_entry("bp964a.u11", 0x400000, 0xb9ae_1d0b, 0x000001, RomFlags::SKIP_3),
    rom_entry("bp964a.u12", 0x400000, 0x8dda_1052, 0x000000, RomFlags::SKIP_3),
];
static MACROSSP_BG0: [RomEntry; 2] = [
    rom_entry("bp964a.u13", 0x400000, 0xf4d3_c5bf, 0x000000, RomFlags::NONE),
    rom_entry("bp964a.u14", 0x400000, 0x4f2d_d1b2, 0x400000, RomFlags::NONE),
];
static MACROSSP_BG1: [RomEntry; 2] = [
    rom_entry("bp964a.u15", 0x400000, 0x5b97_a870, 0x000000, RomFlags::NONE),
    rom_entry("bp964a.u16", 0x400000, 0xc8a0_cd64, 0x400000, RomFlags::NONE),
];
static MACROSSP_BG2: [RomEntry; 2] = [
    rom_entry("bp964a.u17", 0x400000, 0xf247_0876, 0x000000, RomFlags::NONE),
    rom_entry("bp964a.u18", 0x400000, 0x52ef_21f3, 0x400000, RomFlags::NONE),
];
static MACROSSP_FG: [RomEntry; 1] =
    [rom_entry("bp964a.u19", 0x080000, 0x19c7_acd9, 0x000000, RomFlags::NONE)];
static MACROSSP_ES0: [RomEntry; 1] =
    [rom_entry("bp964a.u24", 0x400000, 0x93f9_0336, 0x000000, RomFlags::SKIP_1)];
static MACROSSP_REGIONS: [RomRegionDesc; 9] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &MACROSSP_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &MACROSSP_AUDIO,
    },
    RomRegionDesc { name: "user1", total_size: 0x020000, fill_byte: 0, entries: &MACROSSP_USER1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x1000000,
        fill_byte: 0,
        entries: &MACROSSP_SPRITES,
    },
    RomRegionDesc { name: "bgtiles0", total_size: 0x800000, fill_byte: 0, entries: &MACROSSP_BG0 },
    RomRegionDesc { name: "bgtiles1", total_size: 0x800000, fill_byte: 0, entries: &MACROSSP_BG1 },
    RomRegionDesc { name: "bgtiles2", total_size: 0x800000, fill_byte: 0, entries: &MACROSSP_BG2 },
    RomRegionDesc { name: "fgtiles", total_size: 0x400000, fill_byte: 0, entries: &MACROSSP_FG },
    RomRegionDesc {
        name: "ensoniq.0",
        total_size: 0x800000,
        fill_byte: 0xFF,
        entries: &MACROSSP_ES0,
    },
];

static QUIZMOON_MAIN: [RomEntry; 8] = [
    rom_entry("u1.bin", 0x020000, 0xea40_4553, 0x000003, RomFlags::SKIP_3),
    rom_entry("u2.bin", 0x020000, 0x024e_edff, 0x000002, RomFlags::SKIP_3),
    rom_entry("u3.bin", 0x020000, 0x545b_1d17, 0x000001, RomFlags::SKIP_3),
    rom_entry("u4.bin", 0x020000, 0x60b3_d18c, 0x000000, RomFlags::SKIP_3),
    rom_entry("u5.bin", 0x080000, 0x4cc6_5f5e, 0x200003, RomFlags::SKIP_3),
    rom_entry("u6.bin", 0x080000, 0xd84b_7c6c, 0x200002, RomFlags::SKIP_3),
    rom_entry("u7.bin", 0x080000, 0x656b_2125, 0x200001, RomFlags::SKIP_3),
    rom_entry("u8.bin", 0x080000, 0x944d_f309, 0x200000, RomFlags::SKIP_3),
];
static QUIZMOON_AUDIO: [RomEntry; 2] = [
    rom_entry("u20.bin", 0x020000, 0xd7ad_1ffb, 0x000001, RomFlags::SKIP_1),
    rom_entry("u21.bin", 0x020000, 0x6fc6_25c6, 0x000000, RomFlags::SKIP_1),
];
static QUIZMOON_USER1: [RomEntry; 1] =
    [rom_entry("u49.bin", 0x020000, 0x1590_ad81, 0x000000, RomFlags::OPTIONAL)];
static QUIZMOON_SPRITES: [RomEntry; 4] = [
    rom_entry("u9.bin", 0x400000, 0xaaaf_2ca9, 0x000003, RomFlags::SKIP_3),
    rom_entry("u10.bin", 0x400000, 0xf034_9691, 0x000002, RomFlags::SKIP_3),
    rom_entry("u11.bin", 0x400000, 0x893a_b178, 0x000001, RomFlags::SKIP_3),
    rom_entry("u12.bin", 0x400000, 0x39b7_31b8, 0x000000, RomFlags::SKIP_3),
];
static QUIZMOON_BG0: [RomEntry; 1] =
    [rom_entry("u13.bin", 0x400000, 0x3dcb_b041, 0x000000, RomFlags::NONE)];
static QUIZMOON_BG1: [RomEntry; 1] =
    [rom_entry("u15.bin", 0x400000, 0xb842_24f0, 0x000000, RomFlags::NONE)];
static QUIZMOON_BG2: [RomEntry; 1] =
    [rom_entry("u17.bin", 0x200000, 0xff93_c949, 0x000000, RomFlags::NONE)];
static QUIZMOON_ES0: [RomEntry; 2] = [
    rom_entry("u26.bin", 0x400000, 0x6c8f_30d4, 0x000000, RomFlags::SKIP_1),
    rom_entry("u24.bin", 0x400000, 0x5b12_d0b1, 0x000001, RomFlags::SKIP_1),
];
static QUIZMOON_ES2: [RomEntry; 2] = [
    rom_entry("u27.bin", 0x400000, 0xbd75_d165, 0x000000, RomFlags::SKIP_1),
    rom_entry("u25.bin", 0x400000, 0x3b96_89bc, 0x000001, RomFlags::SKIP_1),
];
static QUIZMOON_REGIONS: [RomRegionDesc; 9] = [
    RomRegionDesc { name: "maincpu", total_size: 0x400000, fill_byte: 0, entries: &QUIZMOON_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &QUIZMOON_AUDIO,
    },
    RomRegionDesc { name: "user1", total_size: 0x020000, fill_byte: 0, entries: &QUIZMOON_USER1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x1000000,
        fill_byte: 0,
        entries: &QUIZMOON_SPRITES,
    },
    RomRegionDesc { name: "bgtiles0", total_size: 0x400000, fill_byte: 0, entries: &QUIZMOON_BG0 },
    RomRegionDesc { name: "bgtiles1", total_size: 0x400000, fill_byte: 0, entries: &QUIZMOON_BG1 },
    RomRegionDesc { name: "bgtiles2", total_size: 0x200000, fill_byte: 0, entries: &QUIZMOON_BG2 },
    RomRegionDesc { name: "ensoniq.0", total_size: 0x800000, fill_byte: 0, entries: &QUIZMOON_ES0 },
    RomRegionDesc { name: "ensoniq.2", total_size: 0x800000, fill_byte: 0, entries: &QUIZMOON_ES2 },
];

/// Static ROM set descriptors for the `macrossp` family (2 parents, 0 clones).
pub static ROM_SETS: [RomSetDesc; 2] = [
    RomSetDesc {
        shortname: "macrossp",
        parent: None,
        bios: None,
        description: "Macross Plus",
        year: "1996",
        manufacturer: "MOSS / Banpresto",
        driver_id: "macrossp",
        screen: ScreenSpec {
            width: 384,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &MACROSSP_REGIONS,
    },
    RomSetDesc {
        shortname: "quizmoon",
        parent: None,
        bios: None,
        description: "Quiz Bishoujo Senshi Sailor Moon - Chiryoku Tairyoku Toki no Un",
        year: "1997",
        manufacturer: "Banpresto",
        driver_id: "macrossp",
        screen: ScreenSpec {
            width: 384,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: &QUIZMOON_REGIONS,
    },
];

struct MainBus {
    main_rom: Vec<u8>,
    main_ram: Vec<u32>,
    spriteram: Vec<u32>,
    scr_vram: [Vec<u32>; 3],
    scr_linezoom: [Vec<u32>; 3],
    scr_regs: [[u32; 3]; 3],
    text_vram: Vec<u32>,
    text_linezoom: Vec<u32>,
    text_regs: [u32; 3],
    pal_raw: Vec<u32>,
    palette: Vec<[u8; 4]>,
    brightness: u8,
    inputs_word: u32,
    dsw_word: u32,
    snd_toggle: u32,
    snd_pending: bool,
    snd_latch: u16,
    snd_irq_pending: bool,
    vblank_irq: bool,
}

impl MainBus {
    fn new(main_rom: Vec<u8>) -> Self {
        Self {
            main_rom,
            main_ram: vec![0; 0x20000 / 4],
            spriteram: vec![0; 0x3000 / 4],
            scr_vram: [vec![0; 0x4000 / 4], vec![0; 0x4000 / 4], vec![0; 0x4000 / 4]],
            scr_linezoom: [vec![0; 0x200 / 4], vec![0; 0x200 / 4], vec![0; 0x200 / 4]],
            scr_regs: [[0; 3]; 3],
            text_vram: vec![0; 0x4000 / 4],
            text_linezoom: vec![0; 0x200 / 4],
            text_regs: [0; 3],
            pal_raw: vec![0; 4096],
            palette: vec![[0, 0, 0, 0xFF]; 4096],
            brightness: 0xFF,
            inputs_word: 0xFFFF_FFFF,
            dsw_word: 0xFFFF_FFFF,
            snd_toggle: 0,
            snd_pending: false,
            snd_latch: 0,
            snd_irq_pending: false,
            vblank_irq: false,
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        for v in &mut self.scr_vram {
            v.fill(0);
        }
        for lz in &mut self.scr_linezoom {
            lz.fill(0);
        }
        self.scr_regs = [[0; 3]; 3];
        self.text_vram.fill(0);
        self.text_linezoom.fill(0);
        self.text_regs = [0; 3];
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.brightness = 0xFF;
        self.snd_toggle = 0;
        self.snd_pending = false;
        self.snd_latch = 0;
        self.snd_irq_pending = false;
        self.vblank_irq = false;
    }

    #[inline]
    fn rebuild_palette_entry(&mut self, idx: usize) {
        let w = self.pal_raw[idx];
        let br = u16::from(self.brightness);
        let r = (((w >> 24) & 0xFF) as u16 * br / 255) as u8;
        let g = (((w >> 16) & 0xFF) as u16 * br / 255) as u8;
        let b = (((w >> 8) & 0xFF) as u16 * br / 255) as u8;
        self.palette[idx] = [r, g, b, 0xFF];
    }

    fn rebuild_all_palette(&mut self) {
        for i in 0..self.pal_raw.len() {
            self.rebuild_palette_entry(i);
        }
    }

    fn read_io_u32(&mut self, addr: u32) -> u32 {
        match addr & 0xFF_FFFC {
            0xB0_0000 => self.inputs_word,
            0xB0_0004 => {
                self.snd_toggle ^= 1;
                (if self.snd_pending { 2 } else { 0 }) | self.snd_toggle
            }
            0xB0_000C => self.dsw_word,
            _ => 0,
        }
    }

    fn write_fade(&mut self, data: u16) {
        let hi = (data >> 8) as u8;
        if hi != 0xFF {
            let clamped = hi.clamp(40, 252);
            let fade = (((u32::from(clamped) - 40) * 255) / 212) as u8;
            let new_br = 0xFFu8.saturating_sub(fade);
            if new_br != self.brightness {
                self.brightness = new_br;
                self.rebuild_all_palette();
            }
        }
    }
}

impl m020::Bus for MainBus {
    #[inline]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x3F_FFFF => self.main_rom.get(a).copied().unwrap_or(0),
            0xF0_0000..=0xF1_FFFF => read_u8_from_u32(&self.main_ram, a - 0xF0_0000),
            0x80_0000..=0x80_2FFF => read_u8_from_u32(&self.spriteram, a - 0x80_0000),
            0x90_0000..=0x90_3FFF => read_u8_from_u32(&self.scr_vram[0], a - 0x90_0000),
            0x90_4200..=0x90_43FF => read_u8_from_u32(&self.scr_linezoom[0], a - 0x90_4200),
            0x90_5000..=0x90_500B => read_u8_from_u32(&self.scr_regs[0], a - 0x90_5000),
            0x90_8000..=0x90_BFFF => read_u8_from_u32(&self.scr_vram[1], a - 0x90_8000),
            0x90_C200..=0x90_C3FF => read_u8_from_u32(&self.scr_linezoom[1], a - 0x90_C200),
            0x90_D000..=0x90_D00B => read_u8_from_u32(&self.scr_regs[1], a - 0x90_D000),
            0x91_0000..=0x91_3FFF => read_u8_from_u32(&self.scr_vram[2], a - 0x91_0000),
            0x91_4200..=0x91_43FF => read_u8_from_u32(&self.scr_linezoom[2], a - 0x91_4200),
            0x91_5000..=0x91_500B => read_u8_from_u32(&self.scr_regs[2], a - 0x91_5000),
            0x91_8000..=0x91_BFFF => read_u8_from_u32(&self.text_vram, a - 0x91_8000),
            0x91_C200..=0x91_C3FF => read_u8_from_u32(&self.text_linezoom, a - 0x91_C200),
            0x91_D000..=0x91_D00B => read_u8_from_u32(&self.text_regs, a - 0x91_D000),
            0xA0_0000..=0xA0_3FFF => read_u8_from_u32(&self.pal_raw, a - 0xA0_0000),
            0xB0_0000..=0xB0_0023 => {
                let w = self.read_io_u32(addr);
                let shift = (3 - (addr & 3)) * 8;
                (w >> shift) as u8
            }
            _ => 0,
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x3F_FFFE => read_be16(&self.main_rom, a),
            0xF0_0000..=0xF1_FFFE => read_u16_from_u32(&self.main_ram, a - 0xF0_0000),
            0x80_0000..=0x80_2FFE => read_u16_from_u32(&self.spriteram, a - 0x80_0000),
            0xA0_0000..=0xA0_3FFE => read_u16_from_u32(&self.pal_raw, a - 0xA0_0000),
            0xB0_0000..=0xB0_000E if (addr & 1) == 0 => {
                let w = self.read_io_u32(addr);
                if (addr & 2) == 0 { (w >> 16) as u16 } else { w as u16 }
            }
            _ => {
                let hi = self.read_u8(addr, at);
                let lo = self.read_u8(addr.wrapping_add(1), at);
                u16::from_be_bytes([hi, lo])
            }
        }
    }

    #[inline]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr as usize;
        match addr {
            0x00_0000..=0x3F_FFFC => read_be32(&self.main_rom, a),
            0xF0_0000..=0xF1_FFFC => read_u32_from_u32(&self.main_ram, a - 0xF0_0000),
            0x80_0000..=0x80_2FFC => read_u32_from_u32(&self.spriteram, a - 0x80_0000),
            0xA0_0000..=0xA0_3FFC => read_u32_from_u32(&self.pal_raw, a - 0xA0_0000),
            0xB0_0000 | 0xB0_0004 | 0xB0_000C => self.read_io_u32(addr),
            _ => {
                let hi = self.read_u16(addr, at);
                let lo = self.read_u16(addr.wrapping_add(2), at);
                (u32::from(hi) << 16) | u32::from(lo)
            }
        }
    }

    #[inline]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr as usize;
        if a + 1 < self.main_rom.len() {
            read_be16(&self.main_rom, a)
        } else {
            self.read_u16(addr, at)
        }
    }

    #[inline]
    fn fetch_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr as usize;
        if a + 3 < self.main_rom.len() {
            read_be32(&self.main_rom, a)
        } else {
            self.read_u32(addr, at)
        }
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr as usize;
        match addr {
            0xF0_0000..=0xF1_FFFF => write_u8_to_u32(&mut self.main_ram, a - 0xF0_0000, val),
            0x80_0000..=0x80_2FFF => write_u8_to_u32(&mut self.spriteram, a - 0x80_0000, val),
            0x90_0000..=0x90_3FFF => write_u8_to_u32(&mut self.scr_vram[0], a - 0x90_0000, val),
            0x90_4200..=0x90_43FF => write_u8_to_u32(&mut self.scr_linezoom[0], a - 0x90_4200, val),
            0x90_5000..=0x90_500B => write_u8_to_u32(&mut self.scr_regs[0], a - 0x90_5000, val),
            0x90_8000..=0x90_BFFF => write_u8_to_u32(&mut self.scr_vram[1], a - 0x90_8000, val),
            0x90_C200..=0x90_C3FF => write_u8_to_u32(&mut self.scr_linezoom[1], a - 0x90_C200, val),
            0x90_D000..=0x90_D00B => write_u8_to_u32(&mut self.scr_regs[1], a - 0x90_D000, val),
            0x91_0000..=0x91_3FFF => write_u8_to_u32(&mut self.scr_vram[2], a - 0x91_0000, val),
            0x91_4200..=0x91_43FF => write_u8_to_u32(&mut self.scr_linezoom[2], a - 0x91_4200, val),
            0x91_5000..=0x91_500B => write_u8_to_u32(&mut self.scr_regs[2], a - 0x91_5000, val),
            0x91_8000..=0x91_BFFF => write_u8_to_u32(&mut self.text_vram, a - 0x91_8000, val),
            0x91_C200..=0x91_C3FF => write_u8_to_u32(&mut self.text_linezoom, a - 0x91_C200, val),
            0x91_D000..=0x91_D00B => write_u8_to_u32(&mut self.text_regs, a - 0x91_D000, val),
            0xA0_0000..=0xA0_3FFF => {
                let off = a - 0xA0_0000;
                write_u8_to_u32(&mut self.pal_raw, off, val);
                self.rebuild_palette_entry(off >> 2);
            }
            0xB0_0012 => self.write_fade(u16::from(val) << 8),
            0xC0_0000 => {
                self.snd_latch = (self.snd_latch & 0x00FF) | (u16::from(val) << 8);
                self.snd_pending = true;
                self.snd_irq_pending = true;
            }
            0xC0_0001 => {
                self.snd_latch = (self.snd_latch & 0xFF00) | u16::from(val);
                self.snd_pending = true;
                self.snd_irq_pending = true;
            }
            _ => {}
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr as usize;
        match addr {
            0xF0_0000..=0xF1_FFFE => write_u16_to_u32(&mut self.main_ram, a - 0xF0_0000, val),
            0x80_0000..=0x80_2FFE => write_u16_to_u32(&mut self.spriteram, a - 0x80_0000, val),
            0xA0_0000..=0xA0_3FFE => {
                let off = a - 0xA0_0000;
                write_u16_to_u32(&mut self.pal_raw, off, val);
                self.rebuild_palette_entry(off >> 2);
                if (off & 3) == 3 && (off >> 2) + 1 < self.pal_raw.len() {
                    self.rebuild_palette_entry((off >> 2) + 1);
                }
            }
            0xB0_0012 => self.write_fade(val),
            0xC0_0000 => {
                self.snd_latch = val;
                self.snd_pending = true;
                self.snd_irq_pending = true;
            }
            _ => {
                self.write_u8(addr, (val >> 8) as u8, at);
                self.write_u8(addr.wrapping_add(1), val as u8, at);
            }
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = addr as usize;
        match addr {
            0xF0_0000..=0xF1_FFFC => write_u32_to_u32(&mut self.main_ram, a - 0xF0_0000, val),
            0x80_0000..=0x80_2FFC => write_u32_to_u32(&mut self.spriteram, a - 0x80_0000, val),
            0x90_0000..=0x90_3FFC => write_u32_to_u32(&mut self.scr_vram[0], a - 0x90_0000, val),
            0x90_8000..=0x90_BFFC => write_u32_to_u32(&mut self.scr_vram[1], a - 0x90_8000, val),
            0x91_0000..=0x91_3FFC => write_u32_to_u32(&mut self.scr_vram[2], a - 0x91_0000, val),
            0x91_8000..=0x91_BFFC => write_u32_to_u32(&mut self.text_vram, a - 0x91_8000, val),
            0xA0_0000..=0xA0_3FFC if (addr & 3) == 0 => {
                let idx = (a - 0xA0_0000) >> 2;
                self.pal_raw[idx] = val;
                self.rebuild_palette_entry(idx);
            }
            0xC0_0000 => {
                self.snd_latch = (val >> 16) as u16;
                self.snd_pending = true;
                self.snd_irq_pending = true;
            }
            _ => {
                self.write_u16(addr, (val >> 16) as u16, at);
                self.write_u16(addr.wrapping_add(2), val as u16, at);
            }
        }
    }

    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vblank_irq { 3 } else { 0 }
    }

    #[inline]
    fn acknowledge_irq(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 3 {
            self.vblank_irq = false;
        }
        None
    }

    #[inline]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

struct SoundBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8],
    ensoniq: &'a mut Es5505,
    snd_latch: &'a mut u16,
    snd_pending: &'a mut bool,
    snd_irq_pending: &'a mut bool,
}

/// Exact ES5506 8-bit compressed u-law decoder (`[exp:3][sign:1][mant:4]` two's-complement).
#[inline]
fn es5506_ulaw_decode(byte: u8) -> i32 {
    let rawval = (u16::from(byte) << 8) | 0x0080;
    let exp = (rawval >> 13) as u32;
    let mut mant = u32::from(rawval.wrapping_shl(3));
    if exp == 0 {
        i32::from((mant as u16 as i16) >> 7)
    } else {
        mant = (mant >> 1) | (!mant & 0x8000);
        i32::from((mant as u16 as i16) >> (7 - exp))
    }
}

/// ES5506 8-bit host write wrapper working around `forge-es5505` latch-clear and
/// page `0x20..=0x3F` `W_END`/`LR_END` clobbering bugs.
#[inline]
fn es5506_write_u8(chip: &mut Es5505, offset: u8, val: u8) {
    let reg = (offset >> 2) & 0x0F;
    let lane = offset & 3;
    let page = chip.page();
    let saved_act = chip.active_voices;
    let saved_mode = chip.mode;
    chip.write_u8(offset, val);
    if lane == 3 {
        chip.write_latch = 0;
        if (0x20..0x40).contains(&page) && (reg == 0x0B || reg == 0x0C) {
            chip.active_voices = saved_act;
            chip.mode = saved_mode;
        }
    }
}

impl m68k::Bus for SoundBus<'_> {
    #[inline]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x00_0000..=0x0F_FFFF => self.audio_rom.get(a).copied().unwrap_or(0),
            0x20_0000..=0x20_7FFF => self.audio_ram[a - 0x20_0000],
            0x40_0000..=0x40_007F => {
                if (a & 1) == 1 {
                    self.ensoniq.read_u8(((a - 0x40_0000) >> 1) as u8)
                } else {
                    0
                }
            }
            0x60_0000 => {
                *self.snd_pending = false;
                (*self.snd_latch >> 8) as u8
            }
            0x60_0001 => {
                *self.snd_pending = false;
                *self.snd_latch as u8
            }
            _ => 0,
        }
    }

    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x00_0000..=0x0F_FFFE => read_be16(self.audio_rom, a),
            0x20_0000..=0x20_7FFE => read_be16(self.audio_ram, a - 0x20_0000),
            0x40_0000..=0x40_007E => u16::from(self.ensoniq.read_u8(((a - 0x40_0000) >> 1) as u8)),
            0x60_0000 => {
                *self.snd_pending = false;
                *self.snd_latch
            }
            _ => 0,
        }
    }

    #[inline]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x20_0000..=0x20_7FFF => self.audio_ram[a - 0x20_0000] = val,
            0x40_0000..=0x40_007F if (a & 1) == 1 => {
                es5506_write_u8(self.ensoniq, ((a - 0x40_0000) >> 1) as u8, val);
            }
            _ => {}
        }
    }

    #[inline]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x20_0000..=0x20_7FFE => {
                let off = a - 0x20_0000;
                let [hi, lo] = val.to_be_bytes();
                self.audio_ram[off] = hi;
                self.audio_ram[off + 1] = lo;
            }
            0x40_0000..=0x40_007E => {
                es5506_write_u8(self.ensoniq, ((a - 0x40_0000) >> 1) as u8, val as u8);
            }
            _ => {}
        }
    }

    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        if *self.snd_irq_pending { 2 } else { 0 }
    }

    #[inline]
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 2 {
            *self.snd_irq_pending = false;
        }
        None
    }

    #[inline]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// NMK `macrossp` arcade board driver (`macrossp`, `quizmoon`).
pub struct MacrosspDriver {
    desc: &'static RomSetDesc,
    screen_h: u32,
    main_cpu: m020::Cpu,
    main_bus: MainBus,
    sound_cpu: m68k::Cpu,
    audio_rom: Vec<u8>,
    audio_ram: Vec<u8>,
    ensoniq: Es5505,
    es_rom0: Vec<u8>,
    es_rom2: Vec<u8>,
    sprites_rom: Vec<u8>,
    bg_roms: [Vec<u8>; 3],
    fg_rom: Vec<u8>,
    spriteram_old: Vec<u32>,
    spriteram_old2: Vec<u32>,
    prio_buf: Vec<u8>,
    fb: Framebuffer,
    mixer: AudioMixer,
    raw_audio: Vec<i16>,
    free_play: bool,
    dip_a: u8,
    dip_b: u8,
    cpu_speed_pct: u32,
    sound_cycle_frac: u64,
    audio_sample_frac: u64,
}

impl MacrosspDriver {
    /// Creates a new `macrossp` driver instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let sprites_rom = rom_set.region("sprites").unwrap_or(&[]).to_vec();
        let bg0 = rom_set.region("bgtiles0").unwrap_or(&[]).to_vec();
        let bg1 = rom_set.region("bgtiles1").unwrap_or(&[]).to_vec();
        let bg2 = rom_set.region("bgtiles2").unwrap_or(&[]).to_vec();
        let fg_rom = rom_set.region("fgtiles").unwrap_or(&[]).to_vec();
        let es_rom0 = rom_set.region("ensoniq.0").unwrap_or(&[]).to_vec();
        let es_rom2 = rom_set.region("ensoniq.2").unwrap_or(&[]).to_vec();

        let screen_h = rom_set.desc.screen.height;
        let mut ensoniq = Es5505::new_es5506();
        ensoniq.set_sample_endian(SampleEndian::Big);

        let mut drv = Self {
            desc: rom_set.desc,
            screen_h,
            main_cpu: m020::Cpu::new(Model::Mc68ec020),
            main_bus: MainBus::new(main_rom),
            sound_cpu: m68k::Cpu::new(),
            audio_rom,
            audio_ram: vec![0; 0x8000],
            ensoniq,
            es_rom0,
            es_rom2,
            sprites_rom,
            bg_roms: [bg0, bg1, bg2],
            fg_rom,
            spriteram_old: vec![0; 0x3000 / 4],
            spriteram_old2: vec![0; 0x3000 / 4],
            prio_buf: vec![0; (SCREEN_W * screen_h) as usize],
            fb: Framebuffer::new(SCREEN_W, screen_h),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            raw_audio: Vec::with_capacity(ES5506_NATIVE_RATE / 30 * 2),
            free_play: config.free_play,
            dip_a: config.dip_a,
            dip_b: config.dip_b,
            cpu_speed_pct: config.cpu_speed_percent.clamp(25, 400),
            sound_cycle_frac: 0,
            audio_sample_frac: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut w = 0xFFFF_FFFFu32;
        if p1.has(ArcadePad::START) {
            w &= !0x0000_0001;
        }
        if p2.has(ArcadePad::START) {
            w &= !0x0000_0002;
        }
        if p1.has(ArcadePad::COIN) {
            w &= !0x0000_0004;
        }
        if p2.has(ArcadePad::COIN) {
            w &= !0x0000_0008;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            w &= !0x0000_0020;
        }
        if p1.has(ArcadePad::UP) {
            w &= !0x0001_0000;
        }
        if p1.has(ArcadePad::DOWN) {
            w &= !0x0002_0000;
        }
        if p1.has(ArcadePad::LEFT) {
            w &= !0x0004_0000;
        }
        if p1.has(ArcadePad::RIGHT) {
            w &= !0x0008_0000;
        }
        if p1.has(ArcadePad::BTN1) {
            w &= !0x0010_0000;
        }
        if p1.has(ArcadePad::BTN2) {
            w &= !0x0020_0000;
        }
        if p1.has(ArcadePad::BTN3) {
            w &= !0x0040_0000;
        }
        if p1.has(ArcadePad::BTN4) {
            w &= !0x0080_0000;
        }
        if p2.has(ArcadePad::UP) {
            w &= !0x0100_0000;
        }
        if p2.has(ArcadePad::DOWN) {
            w &= !0x0200_0000;
        }
        if p2.has(ArcadePad::LEFT) {
            w &= !0x0400_0000;
        }
        if p2.has(ArcadePad::RIGHT) {
            w &= !0x0800_0000;
        }
        if p2.has(ArcadePad::BTN1) {
            w &= !0x1000_0000;
        }
        if p2.has(ArcadePad::BTN2) {
            w &= !0x2000_0000;
        }
        if p2.has(ArcadePad::BTN3) {
            w &= !0x4000_0000;
        }
        if p2.has(ArcadePad::BTN4) {
            w &= !0x8000_0000;
        }
        self.main_bus.inputs_word = w;

        let mut dsw1 = if self.dip_a != 0 { !self.dip_a } else { 0xFF };
        if self.free_play {
            dsw1 &= !0x0F;
        }
        // MAME macrossp DSW2 default has SW2:7 (bit 6, Language) = 0 (English).
        let default_dsw2 = if self.desc.shortname == "macrossp" { 0xBF } else { 0xFF };
        let mut dsw2 = if self.dip_b != 0 { !self.dip_b } else { default_dsw2 };
        if p1.has(ArcadePad::TEST) {
            dsw2 &= !0x80;
        }
        self.main_bus.dsw_word = 0x0000_FFFF | (u32::from(dsw1) << 16) | (u32::from(dsw2) << 24);
    }

    fn render_bg_line(&mut self, layer: usize, y: usize, pri_bit: u8) {
        let rom = &self.bg_roms[layer];
        if rom.is_empty() {
            return;
        }
        let tile_count = rom.len() >> 8;
        if tile_count == 0 {
            return;
        }
        let vr = self.main_bus.scr_regs[layer];
        let vram = &self.main_bus.scr_vram[layer];
        let color_mode = vr[0] & 0x0000_0C00;
        let pal = &self.main_bus.palette;
        let w = SCREEN_W as usize;
        let row_off = y * w;
        let rgba_row = &mut self.fb.rgba_mut()[row_off * 4..(row_off + w) * 4];
        let prio_row = &mut self.prio_buf[row_off..row_off + w];

        if (vr[2] & 0xF000_0000) == 0xE000_0000 {
            // Zoomed ROZ line mode.
            let lz = self.main_bus.scr_linezoom[layer][y >> 1];
            let incx_raw = if (y & 1) != 0 { lz & 0xFFFF } else { lz >> 16 };
            let incx = (incx_raw as i32) << 10;
            let incy = ((vr[2] & 0x01FF_0000) >> 6) as i32;
            let startx = (((vr[0] & 0x03FF) as i32) << 16) - (368 / 2) * (incx - 0x1_0000);
            let starty = ((vr[0] & 0x03FF_0000) as i32) - (240 / 2) * (incy - 0x1_0000);
            let sy = ((starty + (y as i32) * incy) >> 16) & 0x3FF;
            let ty = (sy as usize) >> 4;
            let py_base = (sy as usize) & 15;
            let mut sx_fp = startx;
            for (x, px_out) in rgba_row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let sx = (sx_fp >> 16) & 0x3FF;
                sx_fp = sx_fp.wrapping_add(incx);
                let tx = (sx as usize) >> 4;
                let px_base = (sx as usize) & 15;
                let attr = vram[(ty << 6) | tx];
                let tileno = (attr & 0xFFFF) as usize;
                if tileno >= tile_count {
                    continue;
                }
                let flipx = (attr & 0x4000_0000) != 0;
                let flipy = (attr & 0x8000_0000) != 0;
                let px = if flipx { 15 - px_base } else { px_base };
                let py = if flipy { 15 - py_base } else { py_base };
                let pen = rom[(tileno << 8) | (py << 4) | px];
                if pen == 0 {
                    continue;
                }
                let col = match color_mode {
                    0x0800 => ((attr & 0x000E_0000) >> 15) as usize,
                    0x0400 => ((attr & 0x003E_0000) >> 17) as usize,
                    _ => 0,
                };
                let p_idx = (0x800 + col * 64 + usize::from(pen)) & 0xFFF;
                *px_out = pal[p_idx];
                prio_row[x] |= pri_bit;
            }
        } else {
            // Fast non-zoomed horizontal span renderer.
            let scrollx = (vr[0] & 0x03FF) as usize;
            let scrolly = ((vr[0] >> 16) & 0x03FF) as usize;
            let sy = (y + scrolly) & 0x3FF;
            let ty = sy >> 4;
            let py_base = sy & 15;
            let row_vram = &vram[(ty << 6)..(ty << 6) + 64];
            let mut x = 0usize;
            while x < w {
                let sx = (x + scrollx) & 0x3FF;
                let tx = sx >> 4;
                let px0 = sx & 15;
                let span = (16 - px0).min(w - x);
                let attr = row_vram[tx];
                let tileno = (attr & 0xFFFF) as usize;
                if tileno < tile_count {
                    let flipx = (attr & 0x4000_0000) != 0;
                    let flipy = (attr & 0x8000_0000) != 0;
                    let py = if flipy { 15 - py_base } else { py_base };
                    let tile_row = &rom[(tileno << 8) + (py << 4)..(tileno << 8) + (py << 4) + 16];
                    let col = match color_mode {
                        0x0800 => ((attr & 0x000E_0000) >> 15) as usize,
                        0x0400 => ((attr & 0x003E_0000) >> 17) as usize,
                        _ => 0,
                    };
                    let pal_base = 0x800 + col * 64;
                    let dst_slice = &mut rgba_row[x * 4..(x + span) * 4];
                    let prio_slice = &mut prio_row[x..x + span];
                    for (dx, dst_px) in dst_slice.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let px = if flipx { 15 - (px0 + dx) } else { px0 + dx };
                        let pen = tile_row[px];
                        if pen != 0 {
                            *dst_px = pal[(pal_base + usize::from(pen)) & 0xFFF];
                            prio_slice[dx] |= pri_bit;
                        }
                    }
                }
                x += span;
            }
        }
    }

    fn render_text_layer(&mut self) {
        if self.fg_rom.is_empty() {
            return;
        }
        let tile_count = self.fg_rom.len() >> 7;
        if tile_count == 0 {
            return;
        }
        let w = SCREEN_W as usize;
        let h = self.screen_h as usize;
        let pal = &self.main_bus.palette;
        let rgba = self.fb.rgba_mut();

        for y in 0..h {
            let ty = (y >> 4) & 63;
            let py = y & 15;
            let row_vram = &self.main_bus.text_vram[(ty << 6)..(ty << 6) + 64];
            let row_off = y * w;
            let rgba_row = &mut rgba[row_off * 4..(row_off + w) * 4];
            let prio_row = &mut self.prio_buf[row_off..row_off + w];
            for (tx, &attr) in row_vram.iter().enumerate().take(w >> 4) {
                let tileno = (attr & 0xFFFF) as usize;
                if tileno >= tile_count {
                    continue;
                }
                let col = ((attr & 0x00FE_0000) >> 17) as usize;
                let pal_base = 0x800 + col * 16;
                let src_row = (tileno << 7) + (py << 3);
                let x0 = tx << 4;
                let dst_chunks = &mut rgba_row[x0 * 4..(x0 + 16) * 4];
                for byte_i in 0..8usize {
                    let packed = self.fg_rom[src_row + byte_i];
                    let p0 = packed >> 4;
                    let p1 = packed & 0x0F;
                    let dx0 = byte_i * 2;
                    if p0 != 0 {
                        let o = dx0 * 4;
                        dst_chunks[o..o + 4]
                            .copy_from_slice(&pal[(pal_base + usize::from(p0)) & 0xFFF]);
                        prio_row[x0 + dx0] |= 8;
                    }
                    if p1 != 0 {
                        let o = (dx0 + 1) * 4;
                        dst_chunks[o..o + 4]
                            .copy_from_slice(&pal[(pal_base + usize::from(p1)) & 0xFFF]);
                        prio_row[x0 + dx0 + 1] |= 8;
                    }
                }
            }
        }
    }

    fn render_sprites(&mut self) {
        if self.sprites_rom.is_empty() {
            return;
        }
        let tile_count = self.sprites_rom.len() >> 8;
        if tile_count == 0 {
            return;
        }
        let w = SCREEN_W as i32;
        let h = self.screen_h as i32;
        let pal = &self.main_bus.palette;
        let rgba = self.fb.rgba_mut();
        let spr = &self.spriteram_old2;
        let mut idx = spr.len().saturating_sub(3);
        let mut tx_lut = [0u8; 384];

        loop {
            let s0 = spr[idx];
            let s1 = spr[idx + 1];
            let s2 = spr[idx + 2];

            let xzoom = (s1 & 0x03FF) as i32;
            let yzoom = ((s1 >> 16) & 0x03FF) as i32;
            if xzoom > 0 && yzoom > 0 {
                let wide = ((s0 & 0x0000_3C00) >> 10) as i32;
                let high = ((s0 & 0x3C00_0000) >> 26) as i32;
                let mut xpos = (s0 & 0x03FF) as i32;
                let mut ypos = ((s0 >> 16) & 0x03FF) as i32;
                if xpos > 0x1FF {
                    xpos -= 0x400;
                }
                if ypos > 0x1FF {
                    ypos -= 0x400;
                }

                let tileno = (s2 & 0xFFFF) as usize;
                let flipx = (s2 & 0x4000_0000) != 0;
                let flipy = (s2 & 0x8000_0000) != 0;
                let alpha = (s2 & 0x2000_0000) != 0;
                let pri = (s2 >> 26) & 3;
                let mut primask = 0u8;
                if pri == 0 {
                    primask |= 1;
                }
                if pri <= 1 {
                    primask |= 2;
                }
                if pri <= 2 {
                    primask |= 4;
                }
                primask |= 8;

                let col = match s0 & 0x0000_C000 {
                    0x8000 => ((s2 & 0x0038_0000) >> 17) as usize,
                    0x4000 => ((s2 & 0x00F8_0000) >> 19) as usize,
                    _ => 0,
                };
                let pal_base = col * 64;

                let fxz = (xzoom << 8) + if xzoom < 0x100 { 0x600 } else { 0 };
                let fyz = (yzoom << 8) + if yzoom < 0x100 { 0x600 } else { 0 };
                let dst_w = ((16 * fxz) >> 16).max(0);
                let dst_h = ((16 * fyz) >> 16).max(0);

                if dst_w > 0 && dst_h > 0 {
                    let yinc = if flipy { -1 } else { 1 };
                    let xinc = if flipx { -1 } else { 1 };
                    let yoff0 = if flipy { high * yzoom * 16 } else { 0 };
                    let xoff0 = if flipx { wide * xzoom * 16 } else { 0 };
                    let mut yoff = yoff0;
                    let mut loopno = 0usize;

                    for _ in 0..=high {
                        let sy0 = ypos + (yoff >> 8);
                        let mut xoff = xoff0;
                        for _ in 0..=wide {
                            let sx0 = xpos + (xoff >> 8);
                            let code = tileno + loopno;
                            if code < tile_count
                                && sx0 < w
                                && sx0 + dst_w > 0
                                && sy0 < h
                                && sy0 + dst_h > 0
                            {
                                let x0 = sx0.max(0);
                                let x1 = (sx0 + dst_w).min(w);
                                let y0 = sy0.max(0);
                                let y1 = (sy0 + dst_h).min(h);
                                let span = (x1 - x0) as usize;
                                for (dx, slot) in tx_lut.iter_mut().enumerate().take(span) {
                                    let rel = x0 + dx as i32 - sx0;
                                    let mut tx = ((rel * 16) / dst_w).clamp(0, 15) as u8;
                                    if flipx {
                                        tx = 15 - tx;
                                    }
                                    *slot = tx;
                                }
                                let tile_base = code << 8;
                                for py_s in y0..y1 {
                                    let rel_y = py_s - sy0;
                                    let mut ty = ((rel_y * 16) / dst_h).clamp(0, 15) as usize;
                                    if flipy {
                                        ty = 15 - ty;
                                    }
                                    let src_row = &self.sprites_rom
                                        [tile_base + (ty << 4)..tile_base + (ty << 4) + 16];
                                    let row_idx = (py_s as usize) * (w as usize) + (x0 as usize);
                                    for dx in 0..span {
                                        let pen = src_row[usize::from(tx_lut[dx])];
                                        if pen == 0 {
                                            continue;
                                        }
                                        let p_idx = row_idx + dx;
                                        if (self.prio_buf[p_idx] & primask) != 0 {
                                            continue;
                                        }
                                        let c = pal[(pal_base + usize::from(pen)) & 0xFFF];
                                        let o = p_idx * 4;
                                        if alpha {
                                            let dst = [rgba[o], rgba[o + 1], rgba[o + 2], 0xFF];
                                            rgba[o..o + 4]
                                                .copy_from_slice(&blend_rgba(dst, c, 0x80));
                                        } else {
                                            rgba[o..o + 4].copy_from_slice(&c);
                                        }
                                    }
                                }
                            }
                            xoff += xzoom * 16 * xinc;
                            loopno += 1;
                        }
                        yoff += yzoom * 16 * yinc;
                    }
                }
            }

            if idx < 3 {
                break;
            }
            idx -= 3;
        }
    }

    fn render_frame(&mut self) {
        self.prio_buf.fill(0);
        for px in self.fb.rgba_mut().as_chunks_mut::<4>().0 {
            *px = [0, 0, 0, 0xFF];
        }

        let layerpri = [
            ((self.main_bus.scr_regs[0][0] & 0x0000_C000) >> 14) as usize,
            ((self.main_bus.scr_regs[1][0] & 0x0000_C000) >> 14) as usize,
            ((self.main_bus.scr_regs[2][0] & 0x0000_C000) >> 14) as usize,
        ];

        let h = self.screen_h as usize;
        for pri in 0..=3usize {
            let pri_bit = 1u8 << pri;
            for y in 0..h {
                for layer in (0..3).rev() {
                    if layerpri[layer] == pri {
                        self.render_bg_line(layer, y, pri_bit);
                    }
                }
            }
        }

        self.render_text_layer();
        self.render_sprites();
    }

    fn step_sound_cpu(&mut self, main_cycles: u64, eff_main_hz: u64) {
        let denom = eff_main_hz.max(1);
        let snd_num = main_cycles * SOUND_CLOCK_HZ + self.sound_cycle_frac;
        let snd_cycles = snd_num / denom;
        self.sound_cycle_frac = snd_num % denom;

        if snd_cycles > 0 && !self.audio_rom.is_empty() {
            self.sound_cpu.invalidate_irq_cache();
            let target = self.sound_cpu.cycles().saturating_add(snd_cycles);
            let mut sbus = SoundBus {
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                ensoniq: &mut self.ensoniq,
                snd_latch: &mut self.main_bus.snd_latch,
                snd_pending: &mut self.main_bus.snd_pending,
                snd_irq_pending: &mut self.main_bus.snd_irq_pending,
            };
            self.sound_cpu.run(&mut sbus, target);
        }
    }

    fn step_es5506_sample(&mut self) -> (i16, i16) {
        let b0 = if self.es_rom0.len() >= 0x400000 {
            &self.es_rom0[..0x400000]
        } else {
            &self.es_rom0[..]
        };
        let b1 = if self.es_rom0.len() > 0x400000 { &self.es_rom0[0x400000..] } else { &[] };
        let b2 = if self.es_rom2.len() >= 0x400000 {
            &self.es_rom2[..0x400000]
        } else {
            &self.es_rom2[..]
        };
        let b3 = if self.es_rom2.len() > 0x400000 { &self.es_rom2[0x400000..] } else { &[] };
        let regions = [b0, b1, b2, b3];

        // Work around forge-es5505 ES5506 filter polarity (inverted LP3/LP4), K1/K2 swap,
        // and compressed u-law format + 2-byte word stride.
        let limit = self.ensoniq.active_voice_count();
        let mut saved_cr = [0u16; 32];
        let mut is_cmpd = [false; 32];
        for (i, v) in self.ensoniq.voices[..limit].iter_mut().enumerate() {
            let cr = v.control;
            saved_cr[i] = cr;
            is_cmpd[i] = (cr & 0x2000) != 0;
            let lp_hw = (cr >> 8) & 3;
            let lp_forge = match lp_hw {
                2 | 3 => 0b00u16, // 4-pole LP
                1 => 0b10u16,     // 3-pole LP + 1-pole HP
                _ => 0b11u16,     // 2-pole LP + 2-pole HP
            };
            v.control = (cr & !0x0300) | (lp_forge << 8);
            core::mem::swap(&mut v.k1, &mut v.k2);
        }

        let (l, r) = self.ensoniq.step_sample_with(|vidx, bank, idx| {
            let rom = regions[usize::from(bank & 3)];
            let word_count = rom.len() >> 1;
            if word_count == 0 {
                return 0;
            }
            let byte_off = ((idx as usize) % word_count) << 1;
            if is_cmpd[vidx & 31] {
                es5506_ulaw_decode(rom[byte_off])
            } else {
                i32::from(i16::from_be_bytes([rom[byte_off], rom[byte_off + 1]]))
            }
        });

        for (i, v) in self.ensoniq.voices[..limit].iter_mut().enumerate() {
            core::mem::swap(&mut v.k1, &mut v.k2);
            v.control = (saved_cr[i] & !0x00C3) | (v.control & 0x00C3);
        }

        // Match MAME macrossp.cpp add_route(..., 1.6) compensating forge-es5505 >> 2 headroom.
        let out_l = (i32::from(l) * 5).clamp(-32768, 32767) as i16;
        let out_r = (i32::from(r) * 5).clamp(-32768, 32767) as i16;
        (out_l, out_r)
    }

    fn render_audio_frame(&mut self, main_cycles: u64, eff_main_hz: u64, render_audio: bool) {
        let denom = eff_main_hz.max(1);
        let active = self.ensoniq.active_voice_count().max(1) as u64;
        let sample_hz = ES5506_CLOCK_HZ / (16 * active);
        let samp_num = main_cycles * sample_hz + self.audio_sample_frac;
        let samples = (samp_num / denom) as usize;
        self.audio_sample_frac = samp_num % denom;

        if render_audio {
            self.raw_audio.clear();
            for _ in 0..samples {
                let (l, r) = self.step_es5506_sample();
                self.raw_audio.push(l);
                self.raw_audio.push(r);
            }
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_stereo(&self.raw_audio, 320);
            self.mixer.finish_frame(false);
        } else {
            for _ in 0..samples {
                let _ = self.step_es5506_sample();
            }
        }
    }
}

impl ArcadeDriver for MacrosspDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "MC68EC020 @ 25 MHz, MC68000 @ 16 MHz, ES5506 @ 16 MHz, {}x{} @ 60 Hz",
            SCREEN_W, self.screen_h
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let eff_clock = (MAIN_CLOCK_HZ * u64::from(self.cpu_speed_pct)) / 100;
        let (start, end) =
            frame::bounds_rate(self.main_cpu.cycles(), eff_clock, FRAME_HZ_NUM, FRAME_HZ_DEN);
        if start >= 0 {
            self.main_bus.vblank_irq = true;
            self.main_cpu.invalidate_irq_cache();
            // 2-frame sprite pipeline latch at VBlank start.
            self.spriteram_old2.copy_from_slice(&self.spriteram_old);
            self.spriteram_old.copy_from_slice(&self.main_bus.spriteram);
        }

        let start_cyc = self.main_cpu.cycles();
        // Interleave main 68EC020 and sound 68000 in ~50 us slices (matching MAME
        // soundcmd_w spin_until_time(50us)) so back-to-back sound commands and
        // snd_pending handshakes never collide or stall the main CPU.
        let slices = 333u64;
        let span = end.saturating_sub(start_cyc);
        for s in 1..=slices {
            let slice_end = if s == slices { end } else { start_cyc + (span * s) / slices };
            let sub_start = self.main_cpu.cycles();
            self.main_cpu.run(&mut self.main_bus, slice_end);
            let sub_ran = self.main_cpu.cycles().saturating_sub(sub_start);
            self.step_sound_cpu(sub_ran, eff_clock);
        }
        let ran = self.main_cpu.cycles().saturating_sub(start_cyc);
        self.render_audio_frame(ran.max(1), eff_clock, render_audio);

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.main_bus.reset();
        self.main_cpu.reset(&mut self.main_bus);
        self.audio_ram.fill(0);
        self.ensoniq.reset();
        if !self.audio_rom.is_empty() {
            let mut sbus = SoundBus {
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                ensoniq: &mut self.ensoniq,
                snd_latch: &mut self.main_bus.snd_latch,
                snd_pending: &mut self.main_bus.snd_pending,
                snd_irq_pending: &mut self.main_bus.snd_irq_pending,
            };
            self.sound_cpu.reset(&mut sbus);
        }
        self.spriteram_old.fill(0);
        self.spriteram_old2.fill(0);
        self.mixer.reset();
        self.sound_cycle_frac = 0;
        self.audio_sample_frac = 0;
        let _ = ES5506_CLOCK_HZ;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: self.screen_h, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.free_play = config.free_play;
        self.dip_a = config.dip_a;
        self.dip_b = config.dip_b;
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MACP", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.ensoniq.state(io);
            self.main_bus.main_ram.state(io);
            self.main_bus.spriteram.state(io);
            for v in &mut self.main_bus.scr_vram {
                v.state(io);
            }
            for lz in &mut self.main_bus.scr_linezoom {
                lz.state(io);
            }
            for r in &mut self.main_bus.scr_regs {
                r.state(io);
            }
            self.main_bus.text_vram.state(io);
            self.main_bus.text_linezoom.state(io);
            self.main_bus.text_regs.state(io);
            self.main_bus.pal_raw.state(io);
            self.main_bus.brightness.state(io);
            self.main_bus.snd_toggle.state(io);
            self.main_bus.snd_pending.state(io);
            self.main_bus.snd_latch.state(io);
            self.main_bus.snd_irq_pending.state(io);
            self.main_bus.vblank_irq.state(io);
            io.bytes(&mut self.audio_ram);
            self.spriteram_old.state(io);
            self.spriteram_old2.state(io);
            self.sound_cycle_frac.state(io);
            self.audio_sample_frac.state(io);
            if io.loading() {
                self.main_bus.rebuild_all_palette();
            }
        });
    }
}
