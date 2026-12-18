//! Seibu Kaihatsu *Panic Road* (1986) arcade board driver.
//!
//! Hardware:
//! - Main CPU: NEC V20 (Sony CXQ70116D-8) @ 8.000 MHz (`16 MHz / 2`)
//! - Sound MCU: Toshiba T5182 (Z80 + 8 KiB internal ROM + 256-byte shared RAM) @ 3.579545 MHz
//! - Sound chip: Yamaha YM2151 (OPM) @ 3.579545 MHz
//! - Video: 256x224 visible (`256x256` total, `ROT270`), 16x16 ROM-backed scrolling background
//!   with per-pixel priority and 2-bit hardware collision map, 16x16 sprites, 8x8 text overlay,
//!   and PROM-driven RGB444 palette with separate text/tile/sprite lookup PROMs.
//!
//! Hardware architecture and ROM manifests derived from audited MAME `mame0289`
//! (`src/mame/seibu/panicr.cpp` [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};

use super::common::{decode_gfx_layout, pal4bit};
use super::t5182::{T5182, T5182_BIOS_NAME, T5182_CPU_REGION, T5182_GAIN_ROUTE_FULL};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "seibu_panicr";

/// Static driver factory for *Panic Road*.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Panic Road (V20 + T5182)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: usize = 16;
const TOTAL_SCANLINES: u32 = 256;
const REFRESH_HZ: f64 = 60.0;

const MAIN_CLOCK_HZ: u32 = 8_000_000;
const SOUND_CLOCK_HZ: u32 = 3_579_545;

const V20_VEC_VBLANK: u8 = 0xC4 / 4; // 0x31
const V20_VEC_LINE0: u8 = 0xC8 / 4; // 0x32

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const SHARED_T5182_EXT_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "22d.bin",
    size: 0x8000,
    crc32: 0xEB1A_46E1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SHARED_CHARS_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "13f.bin",
        size: 0x2000,
        crc32: 0x4E6B_3C04,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15f.bin",
        size: 0x2000,
        crc32: 0xD735_B572,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

const SHARED_TILES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2a.bin",
        size: 0x2_0000,
        crc32: 0x3AC0_E5B4,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2b.bin",
        size: 0x2_0000,
        crc32: 0x567D_327B,
        offset: 0x2_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2c.bin",
        size: 0x2_0000,
        crc32: 0xCD77_EC79,
        offset: 0x4_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2d.bin",
        size: 0x2_0000,
        crc32: 0x218D_2C3E,
        offset: 0x6_0000,
        flags: RomFlags::NONE,
    },
];

const SHARED_SPRITES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2j.bin",
        size: 0x2_0000,
        crc32: 0x80F0_5923,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2k.bin",
        size: 0x2_0000,
        crc32: 0x35F0_7BCA,
        offset: 0x2_0000,
        flags: RomFlags::NONE,
    },
];

const SHARED_TILEROM_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5d.bin",
    size: 0x4000,
    crc32: 0xF346_6906,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SHARED_ATTRROM_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "7d.bin",
    size: 0x4000,
    crc32: 0x8032_C1E9,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SHARED_PROMS_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b.14c",
        size: 0x0100,
        crc32: 0x145D_1E0D,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a.15c",
        size: 0x0100,
        crc32: 0xC757_72BC,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c.13c",
        size: 0x0100,
        crc32: 0x11C1_1BBD,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12d.bpr",
        size: 0x0100,
        crc32: 0x0DF8_AA3C,
        offset: 0x0300,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8a.bpr",
        size: 0x0100,
        crc32: 0x9086_84A6,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10j.bpr",
        size: 0x0100,
        crc32: 0x1DD8_0EE1,
        offset: 0x0500,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d.9b",
        size: 0x0100,
        crc32: 0xF99C_AC4B,
        offset: 0x0600,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10l.bpr",
        size: 0x0100,
        crc32: 0xF3F2_9695,
        offset: 0x0700,
        flags: RomFlags::NONE,
    },
];

static PANICR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.19m",
                size: 0x8000,
                crc32: 0x3D48_B0B5,
                offset: 0x0F_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1.19n",
                size: 0x8000,
                crc32: 0x6741_31B9,
                offset: 0x0F_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    T5182_CPU_REGION,
    RomRegionDesc {
        name: "t5182:external",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: SHARED_T5182_EXT_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SHARED_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: SHARED_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: SHARED_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "tilerom",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SHARED_TILEROM_ENTRIES,
    },
    RomRegionDesc {
        name: "attrrom",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SHARED_ATTRROM_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: SHARED_PROMS_ENTRIES,
    },
];

static PANICRG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2g.19m",
                size: 0x8000,
                crc32: 0xCF75_9403,
                offset: 0x0F_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1g.19n",
                size: 0x8000,
                crc32: 0x0687_7F9B,
                offset: 0x0F_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    T5182_CPU_REGION,
    RomRegionDesc {
        name: "t5182:external",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: SHARED_T5182_EXT_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SHARED_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: SHARED_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: SHARED_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "tilerom",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SHARED_TILEROM_ENTRIES,
    },
    RomRegionDesc {
        name: "attrrom",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SHARED_ATTRROM_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: SHARED_PROMS_ENTRIES,
    },
];

static ROM_PANICR: RomSetDesc = RomSetDesc {
    shortname: "panicr",
    parent: None,
    bios: Some(T5182_BIOS_NAME),
    description: "Panic Road (Japan)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PANICR_REGIONS,
};

static ROM_PANICRG: RomSetDesc = RomSetDesc {
    shortname: "panicrg",
    parent: Some("panicr"),
    bios: Some(T5182_BIOS_NAME),
    description: "Panic Road (Germany)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Tuning license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: PANICRG_REGIONS,
};

/// All static ROM set manifests supported by the *Panic Road* driver.
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_PANICR, &ROM_PANICRG];

#[inline]
fn bitswap16(val: u16, bits: [u8; 16]) -> u16 {
    let mut out = 0u16;
    for (idx, &src_bit) in bits.iter().enumerate() {
        let bit = (val >> src_bit) & 1;
        out |= bit << (15 - idx);
    }
    out
}

#[inline]
fn bitswap_chars_addr(i: usize) -> usize {
    let high = i & !0x3F;
    let b5 = (i >> 2) & 1;
    let b4 = (i >> 3) & 1;
    let b3 = (i >> 1) & 1;
    let b2 = i & 1;
    let b1 = (i >> 5) & 1;
    let b0 = (i >> 4) & 1;
    high | (b5 << 5) | (b4 << 4) | (b3 << 3) | (b2 << 2) | (b1 << 1) | b0
}

#[inline]
fn bitswap_tiles_addr(i: usize) -> usize {
    let high = i & !0xFFF;
    let mid_hi = (i >> 2) & 0x0F; // bits 5,4,3,2 -> 11,10,9,8
    let mid_lo = (i >> 6) & 0x3F; // bits 11,10,9,8,7,6 -> 7,6,5,4,3,2
    let b1 = i & 1; // bit 0 -> 1
    let b0 = (i >> 1) & 1; // bit 1 -> 0
    high | (mid_hi << 8) | (mid_lo << 2) | (b1 << 1) | b0
}

fn descramble_chars(raw: &[u8]) -> Vec<u8> {
    let size = raw.len();
    let half = size / 2;
    let mut buf = vec![0u8; size];
    for i in 0..half {
        let w = (u16::from(raw[i]) << 8) | u16::from(raw[i + half]);
        let sw = bitswap16(w, [9, 12, 7, 3, 8, 13, 6, 2, 11, 14, 1, 5, 10, 15, 4, 0]);
        buf[i] = (sw >> 8) as u8;
        buf[i + half] = sw as u8;
    }
    let mut out = vec![0u8; size];
    for (i, dst) in out.iter_mut().enumerate() {
        let src = bitswap_chars_addr(i);
        *dst = buf.get(src).copied().unwrap_or(0);
    }
    out
}

fn descramble_tiles(raw: &[u8]) -> Vec<u8> {
    let size = raw.len();
    let q = size / 4;
    let mut buf = vec![0u8; size];
    for i in 0..q {
        let w1 = (u16::from(raw[i]) << 8) | u16::from(raw[i + 3 * q]);
        let w2 = (u16::from(raw[i + q]) << 8) | u16::from(raw[i + 2 * q]);
        let sw1 = bitswap16(w1, [14, 12, 11, 9, 3, 2, 1, 0, 10, 15, 13, 8, 7, 6, 5, 4]);
        let sw2 = bitswap16(w2, [3, 13, 15, 4, 12, 2, 5, 11, 14, 6, 1, 10, 8, 7, 9, 0]);
        buf[i] = (sw1 >> 8) as u8;
        buf[i + q] = sw1 as u8;
        buf[i + 2 * q] = (sw2 >> 8) as u8;
        buf[i + 3 * q] = sw2 as u8;
    }
    let mut out = vec![0u8; size];
    for (i, dst) in out.iter_mut().enumerate() {
        let src = bitswap_tiles_addr(i);
        *dst = buf.get(src).copied().unwrap_or(0);
    }
    out
}

fn descramble_sprites(raw: &[u8]) -> Vec<u8> {
    let size = raw.len();
    let half = size / 2;
    let mut out = vec![0u8; size];
    for i in 0..half {
        let w = (u16::from(raw[i]) << 8) | u16::from(raw[i + half]);
        let sw = bitswap16(w, [11, 5, 7, 12, 4, 10, 13, 3, 6, 14, 9, 2, 0, 15, 1, 8]);
        out[i] = (sw >> 8) as u8;
        out[i + half] = sw as u8;
    }
    out
}

fn rearrange_map_rom(raw: &[u8]) -> Vec<u8> {
    let size = raw.len();
    let row_len = size / 16;
    let mut out = vec![0u8; size];
    for j in 0..16 {
        let mut i = 0;
        while i + 8 <= row_len {
            let src = i * 16 + 8 * j;
            let dst = i + row_len * j;
            if src + 8 <= size && dst + 8 <= size {
                out[dst..dst + 8].copy_from_slice(&raw[src..src + 8]);
            }
            i += 8;
        }
    }
    out
}

struct PanicrBus {
    main_rom: Vec<u8>,
    tilerom: Vec<u8>,
    attrrom: Vec<u8>,
    info_tiles: Vec<u8>,
    info_tile_count: usize,

    ram: Vec<u8>, // 0x00000..=0x03FFF (0x0000..0x1FFF mainram, 0x2000..0x3CFF spriteram, 0x3D00..0x3FFF ram)
    textram: Vec<u8>, // 0x0C000..=0x0CFFF (4 KiB)

    scrollx: u16,
    spritebank: u8,
    pending_irq: Option<u8>,

    t5182: T5182,
    input: FrameInput,
    cfg: DriverConfig,
}

impl PanicrBus {
    fn reset(&mut self) {
        self.ram.fill(0);
        self.textram.fill(0);
        self.scrollx = 0;
        self.spritebank = 0;
        self.pending_irq = None;
        self.t5182.reset();
    }

    fn collision_r(&self, offset: usize) -> u8 {
        if self.info_tile_count == 0 || self.tilerom.len() < 0x4000 || self.attrrom.len() < 0x4000 {
            return 0;
        }
        let actual_line = (offset >> 6) & 0xFF;
        let base_col = (offset & 0x3F) * 4;
        let scroll = usize::from(self.scrollx);
        let actual_col = base_col.wrapping_sub(scroll) & 0xFF;
        let tile_row = actual_line >> 4;
        let py = actual_line & 0x0F;

        let mut ret = 0u8;
        for k in 0..4 {
            let screen_x = (actual_col + k) & 0xFF;
            let world_x = (screen_x + scroll) & 0x3FFF;
            let tile_col = world_x >> 4;
            let px = world_x & 0x0F;
            let tile_idx = (tile_row * 1024 + tile_col) & 0x3FFF;
            let code = usize::from(self.tilerom[tile_idx])
                | (usize::from(self.attrrom[tile_idx] & 7) << 8);
            let code = code % self.info_tile_count;
            let val = self.info_tiles[code * 256 + py * 16 + px] & 3;
            ret |= val << (6 - k * 2);
        }
        ret
    }

    fn read_player(&self, idx: usize) -> u8 {
        let pad = self.input.pads[idx];
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::LEFT) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::BTN2) || pad.has(ArcadePad::RIGHT) {
            v &= !0x02;
        }
        if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::UP) {
            v &= !0x04;
        }
        if pad.has(ArcadePad::BTN4) || pad.has(ArcadePad::DOWN) {
            v &= !0x08;
        }
        v
    }

    fn read_start(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x10;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        // Default: 1C/1C Coin A (0x07), 1C/1C Coin B (0x18), Service off (0x20),
        // Allow Continue Yes (0x00), Unknown off (0x80).
        let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { 0xBF };
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x20;
        }
        v
    }

    fn read_dsw2(&self) -> u8 {
        // Default: Demo Sounds On (0x00), Difficulty Easy (0x06), Bonus 5k/10k (0x18),
        // Lives 3 (0x20), Upright (0x80).
        let mut v = if self.input.dip_b != 0 { self.input.dip_b } else { 0xBE };
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => v = (v & !0x06) | 0x06,
            Difficulty::Normal => v = (v & !0x06) | 0x04,
            Difficulty::Hard => v = (v & !0x06) | 0x02,
            Difficulty::Hardest => v &= !0x06,
        }
        v
    }
}

impl V30Bus for PanicrBus {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x03FFF => self.ram[a],
            0x08000..=0x0BFFF => self.collision_r(a - 0x08000),
            0x0C000..=0x0CFFF => self.textram[a - 0x0C000],
            0x0D004 => self.t5182.semaphore_snd_r(),
            0x0D200..=0x0D2FF => {
                let off = a - 0x0D200;
                if (off & 1) == 0 { self.t5182.sharedram_r((off >> 1) as u8) } else { 0 }
            }
            0x0D400 => self.read_player(0),
            0x0D402 => self.read_player(1),
            0x0D404 => self.read_start(),
            0x0D406 => self.read_dsw1(),
            0x0D407 => self.read_dsw2(),
            0xF0000..=0xFFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x03FFF => self.ram[a] = val,
            0x0C000..=0x0CFFF => self.textram[a - 0x0C000] = val,
            0x0D000 => self.t5182.sound_irq_w(),
            0x0D002 => self.t5182.semaphore_main_acquire_w(),
            0x0D006 => self.t5182.semaphore_main_release_w(),
            0x0D200..=0x0D2FF => {
                let off = a - 0x0D200;
                if (off & 1) == 0 {
                    self.t5182.sharedram_w((off >> 1) as u8, val);
                }
            }
            0x0D802 => {
                let hi = (u16::from(val & 0xF0) << 4) | (u16::from(val & 0x0F) << 12);
                self.scrollx = (self.scrollx & 0x00FF) | hi;
            }
            0x0D804 => {
                let lo = (u16::from(val) << 1 & 0x00FE) | (u16::from(val) >> 7 & 0x0001);
                self.scrollx = (self.scrollx & 0xFF00) | lo;
            }
            0x0D80A => {
                // Coin counters (bits 6..7).
            }
            0x0D80C => self.spritebank = val,
            0x0D818 => {
                // Watchdog reset.
            }
            _ => {}
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        self.pending_irq
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.pending_irq = None;
    }
}

/// *Panic Road* arcade board driver.
pub struct PanicrBoard {
    desc: &'static RomSetDesc,
    cpu: V30,
    bus: PanicrBus,

    chars_tiles: Vec<u8>,
    chars_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,

    indirect_colors: [[u8; 4]; 256],
    pen_indirect: [u8; 0x400],

    fb: Framebuffer,
    mixer: AudioMixer,
    audio_rem: f64,
    cpu_rem: f64,
    snd_rem: f64,
    audio_out: Vec<i16>,
}

impl PanicrBoard {
    /// Creates a new *Panic Road* board driver from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let t5182_cpu = rom_set.region("t5182:cpu").unwrap_or(&[]).to_vec();
        let t5182_ext = rom_set.require_region("t5182:external")?.to_vec();
        let chars_raw = rom_set.require_region("chars")?;
        let tiles_raw = rom_set.require_region("tiles")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let tilerom_raw = rom_set.require_region("tilerom")?;
        let attrrom_raw = rom_set.require_region("attrrom")?;
        let proms = rom_set.require_region("proms")?;

        let chars_dec = descramble_chars(chars_raw);
        let tiles_dec = descramble_tiles(tiles_raw);
        let sprites_dec = descramble_sprites(sprites_raw);
        let tilerom = rearrange_map_rom(tilerom_raw);
        let attrrom = rearrange_map_rom(attrrom_raw);

        // Chars: 8x8, RGN_FRAC(1,2), 4bpp
        let chars_half_bits = (chars_dec.len() / 2) * 8;
        let chars_count = (chars_dec.len() / 2) / 16;
        let chars_tiles = decode_gfx_layout(
            &chars_dec,
            8,
            8,
            chars_count,
            &[0, 4, chars_half_bits, chars_half_bits + 4],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            16 * 8,
        );

        // BG tiles: 16x16, RGN_FRAC(1,4), 5bpp (bit 4 = priority, bits 3..0 = pen)
        let tiles_q_bits = (tiles_dec.len() / 4) * 8;
        let bg_count = (tiles_dec.len() / 4) / 64;
        let bg_x = [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27];
        let bg_y = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
        let bg_tiles = decode_gfx_layout(
            &tiles_dec,
            16,
            16,
            bg_count,
            &[
                tiles_q_bits,
                tiles_q_bits * 2,
                tiles_q_bits * 2 + 4,
                tiles_q_bits * 3,
                tiles_q_bits * 3 + 4,
            ],
            &bg_x,
            &bg_y,
            32 * 16,
        );

        // Collision info tiles: 16x16, RGN_FRAC(1,4), 2bpp
        let info_tiles = decode_gfx_layout(
            &tiles_dec,
            16,
            16,
            bg_count,
            &[tiles_q_bits + 4, 4],
            &bg_x,
            &bg_y,
            32 * 16,
        );

        // Sprites: 16x16, RGN_FRAC(1,2), 4bpp
        let spr_half_bits = (sprites_dec.len() / 2) * 8;
        let spr_count = (sprites_dec.len() / 2) / 64;
        let spr_x = [0, 1, 2, 3, 32, 33, 34, 35, 64, 65, 66, 67, 96, 97, 98, 99];
        let spr_y = [0, 8, 16, 24, 128, 136, 144, 152, 256, 264, 272, 280, 384, 392, 400, 408];
        let spr_tiles = decode_gfx_layout(
            &sprites_dec,
            16,
            16,
            spr_count,
            &[0, 4, spr_half_bits, spr_half_bits + 4],
            &spr_x,
            &spr_y,
            32 * 16,
        );

        let mut indirect_colors = [[0, 0, 0, 0xFF]; 256];
        for (i, col) in indirect_colors.iter_mut().enumerate() {
            let r = pal4bit(proms.get(i).copied().unwrap_or(0));
            let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
            let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
            *col = [r, g, b, 0xFF];
        }

        let mut pen_indirect = [0u8; 0x400];
        for i in 0..0x100 {
            let t = proms.get(0x300 + i).copied().unwrap_or(0);
            pen_indirect[i] = if (t & 0x40) != 0 { 0 } else { (t & 0x3F) | 0x80 };

            let bg = proms.get(0x400 + i).copied().unwrap_or(0) & 0x3F;
            let bg_idx = (i & 0x0F) + ((i & 0xF0) << 1);
            pen_indirect[0x200 + bg_idx] = bg;
            pen_indirect[0x210 + bg_idx] = bg;

            let sp = proms.get(0x500 + i).copied().unwrap_or(0);
            pen_indirect[0x100 + i] = if (sp & 0x40) != 0 { 0 } else { (sp & 0x3F) | 0x40 };
        }

        let t5182 = T5182::new(SOUND_CLOCK_HZ, t5182_cpu, t5182_ext);
        let bus = PanicrBus {
            main_rom,
            tilerom,
            attrrom,
            info_tiles,
            info_tile_count: bg_count,
            ram: vec![0; 0x4000],
            textram: vec![0; 0x1000],
            scrollx: 0,
            spritebank: 0,
            pending_irq: None,
            t5182,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            cpu: V30::with_model(V30Model::V20),
            bus,
            chars_tiles,
            chars_count,
            bg_tiles,
            bg_count,
            spr_tiles,
            spr_count,
            indirect_colors,
            pen_indirect,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_rem: 0.0,
            cpu_rem: 0.0,
            snd_rem: 0.0,
            audio_out: Vec::new(),
        };
        board.reset();
        Ok(board)
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        let fb_w = SCREEN_W as usize;
        let fb_h = SCREEN_H as usize;
        let scroll = usize::from(self.bus.scrollx);

        // Pass 1: Background layer (low priority and all pixels).
        let mut bg_pri_mask = vec![0u16; fb_w * fb_h];
        if self.bg_count > 0 && self.bus.tilerom.len() >= 0x4000 && self.bus.attrrom.len() >= 0x4000
        {
            let rgba = self.fb.rgba_mut();
            for sy in 0..fb_h {
                let wy = (sy + VIS_Y0) & 0xFF;
                let tile_row = wy >> 4;
                let py = wy & 0x0F;
                let dst_row = sy * fb_w;
                for sx in 0..fb_w {
                    let wx = (sx + scroll) & 0x3FFF;
                    let tile_col = wx >> 4;
                    let px = wx & 0x0F;
                    let tile_idx = (tile_row * 1024 + tile_col) & 0x3FFF;
                    let attr = self.bus.attrrom[tile_idx];
                    let code = (usize::from(self.bus.tilerom[tile_idx])
                        | (usize::from(attr & 7) << 8))
                        % self.bg_count;
                    let color = usize::from((attr & 0xF0) >> 4);
                    let raw_px = self.bg_tiles[code * 256 + py * 16 + px];
                    let pen_idx = 0x200 + (color << 5) + usize::from(raw_px & 0x0F);
                    let col = self.indirect_colors[usize::from(self.pen_indirect[pen_idx])];
                    let off = (dst_row + sx) * 4;
                    rgba[off..off + 4].copy_from_slice(&col);
                    if (raw_px & 0x10) != 0 {
                        bg_pri_mask[dst_row + sx] = (pen_idx as u16) | 0x8000;
                    }
                }
            }
        }

        // Pass 2: Sprites (0x2000..0x3CFF, 16-byte stride, reverse draw order).
        if self.spr_count > 0 {
            let spr_ram = &self.bus.ram[0x2000..0x3D00];
            let rgba = self.fb.rgba_mut();
            let bank = usize::from(self.bus.spritebank) << 8;
            let mut offs = spr_ram.len().saturating_sub(16);
            loop {
                let b0 = spr_ram[offs];
                let b1 = spr_ram[offs + 1];
                let y = i32::from(spr_ram[offs + 2]) - VIS_Y0 as i32;
                let mut x = i32::from(spr_ram[offs + 3]);
                if (b1 & 0x40) != 0 {
                    x -= 0x100;
                }
                let flip_y = (b1 & 0x80) != 0;
                let color = usize::from(b1 & 0x0F);
                let code = (usize::from(b0) | bank) % self.spr_count;
                let src_base = code * 256;
                let pen_base = 0x100 + color * 16;

                for py in 0..16 {
                    let dy = y + py as i32;
                    if dy < 0 || dy >= fb_h as i32 {
                        continue;
                    }
                    let ty = if flip_y { 15 - py } else { py };
                    let src_row = src_base + ty * 16;
                    let dst_row = (dy as usize) * fb_w;
                    for px in 0..16 {
                        let dx = x + px as i32;
                        if dx < 0 || dx >= fb_w as i32 {
                            continue;
                        }
                        let pen = usize::from(self.spr_tiles[src_row + px]);
                        let indirect = self.pen_indirect[pen_base + pen];
                        if indirect == 0 {
                            continue;
                        }
                        let off = (dst_row + dx as usize) * 4;
                        rgba[off..off + 4]
                            .copy_from_slice(&self.indirect_colors[usize::from(indirect)]);
                    }
                }

                if offs < 16 {
                    break;
                }
                offs -= 16;
            }
        }

        // Pass 3: High-priority background pixels over sprites.
        {
            let rgba = self.fb.rgba_mut();
            for (idx, &entry) in bg_pri_mask.iter().enumerate() {
                if (entry & 0x8000) != 0 {
                    let pen_idx = usize::from(entry & 0x03FF);
                    let col = self.indirect_colors[usize::from(self.pen_indirect[pen_idx])];
                    let off = idx * 4;
                    rgba[off..off + 4].copy_from_slice(&col);
                }
            }
        }

        // Pass 4: Text overlay (32x32 8x8 tiles).
        if self.chars_count > 0 {
            let rgba = self.fb.rgba_mut();
            for row in 0..32usize {
                let sy = (row * 8) as i32 - VIS_Y0 as i32;
                if sy + 8 <= 0 || sy >= fb_h as i32 {
                    continue;
                }
                for col in 0..32usize {
                    let tile_idx = row * 32 + col;
                    let raw_code = usize::from(self.bus.textram[tile_idx * 4]);
                    let attr = self.bus.textram[tile_idx * 4 + 2];
                    let color = usize::from(attr & 0x07);
                    let code = (raw_code | (usize::from(attr & 8) << 5)) % self.chars_count;
                    let src_base = code * 64;
                    let pen_base = color * 16;
                    let sx = (col * 8) as i32;

                    for py in 0..8 {
                        let dy = sy + py as i32;
                        if dy < 0 || dy >= fb_h as i32 {
                            continue;
                        }
                        let src_row = src_base + py * 8;
                        let dst_row = (dy as usize) * fb_w;
                        for px in 0..8 {
                            let dx = sx + px as i32;
                            if dx < 0 || dx >= fb_w as i32 {
                                continue;
                            }
                            let pen = usize::from(self.chars_tiles[src_row + px]);
                            let indirect = self.pen_indirect[pen_base + pen];
                            if indirect == 0 {
                                continue;
                            }
                            let off = (dst_row + dx as usize) * 4;
                            rgba[off..off + 4]
                                .copy_from_slice(&self.indirect_colors[usize::from(indirect)]);
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for PanicrBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "NEC V20 @ 8 MHz + Toshiba T5182 + YM2151 @ 3.58 MHz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        self.bus
            .t5182
            .set_coins(input.pads[0].has(ArcadePad::COIN), input.pads[1].has(ArcadePad::COIN));
        self.bus.t5182.begin_frame();

        let speed_scale = f64::from(self.bus.cfg.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let cpu_per_line =
            (f64::from(MAIN_CLOCK_HZ) * speed_scale) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));
        let snd_per_line = f64::from(SOUND_CLOCK_HZ) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));

        for line in 0..TOTAL_SCANLINES {
            if line == 0 {
                self.bus.pending_irq = Some(V20_VEC_LINE0);
            } else if line == 240 {
                self.bus.pending_irq = Some(V20_VEC_VBLANK);
            }

            self.cpu_rem += cpu_per_line;
            let cpu_cycles = self.cpu_rem as u32;
            self.cpu_rem -= f64::from(cpu_cycles);
            if cpu_cycles > 0 {
                self.cpu.run(&mut self.bus, cpu_cycles);
            }

            self.snd_rem += snd_per_line;
            let snd_cycles = self.snd_rem as u32;
            self.snd_rem -= f64::from(snd_cycles);
            if snd_cycles > 0 {
                self.bus.t5182.step_cycles(snd_cycles, render_audio);
            }
        }

        if render_video {
            self.render_frame();
        }

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.audio_rem;
        let out_frames = exact_samples as usize;
        self.audio_rem = exact_samples - out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.bus.t5182.mix_into(&mut self.mixer, T5182_GAIN_ROUTE_FULL);
        }
        let samples = self.mixer.finish_frame(false);
        self.audio_out.clear();
        self.audio_out.extend_from_slice(samples);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.bus.reset();
        self.mixer.reset();
        self.audio_rem = 0.0;
        self.cpu_rem = 0.0;
        self.snd_rem = 0.0;
        self.audio_out.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.bus.cfg = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PNCR", 1, |io, _| {
            self.cpu.state(io);
            self.bus.ram.state(io);
            self.bus.textram.state(io);
            self.bus.scrollx.state(io);
            self.bus.spritebank.state(io);
            let mut has_irq = self.bus.pending_irq.is_some();
            let mut irq_vec = self.bus.pending_irq.unwrap_or(0);
            has_irq.state(io);
            irq_vec.state(io);
            if io.loading() {
                self.bus.pending_irq = if has_irq { Some(irq_vec) } else { None };
            }
            self.bus.t5182.state(io);
            self.mixer.state(io);
            self.audio_rem.state(io);
            self.cpu_rem.state(io);
            self.snd_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.ram[..0x2000])
    }
}

/// Registry constructor for [`PanicrBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PanicrBoard::new(rom_set, config)?))
}
