//! Seibu Kaihatsu *The Lost Castle In Darkmist* (`darkmist`) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/darkmist.cpp` [BSD-3-Clause]):
//! - Main CPU: Zilog Z80 at 4.0 MHz with custom opcode/data decryption on
//!   `0x0000..=0x7FFF` and 2x 16 KiB banked ROM at `0x8000..=0xBFFF`.
//! - Sound subsystem: Toshiba T5182 sound MCU + Yamaha YM2151 OPM at
//!   `14.318180 MHz / 4` (`3.579545 MHz`) with SEI8608B descrambled external
//!   sound ROM, 128-byte shared RAM (`0xD600..=0xD67F`), and hardware
//!   semaphores (`0xD680..=0xD683`).
//! - Video: `256x224` visible (`256x256` total, `visarea 0..256 x 16..240`,
//!   `Rotate270`) at `60.0 Hz`; ROM-backed 512x64 16x16 BG tilemap, ROM-backed
//!   64x256 16x16 FG tilemap, RAM-backed 32x32 8x8 text layer, 128 16x16 4bpp
//!   sprites, four 256-entry CLUT PROMs with bit-6 transparency mixing, and
//!   256-entry `xRGB_444` indirect palette RAM (`0xD000..=0xD0FF`,
//!   `0xD200..=0xD2FF`).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{CoinImpulse, bitswap8, decode_gfx_layout, xrgb444_to_rgba};
use super::t5182::{
    T5182, T5182_BIOS_NAME, T5182_CPU_REGION, T5182_GAIN_ROUTE_FULL, descramble_darkmist_t5182_rom,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Seibu *Dark Mist* hardware.
pub const DRIVER_ID: &str = "seibu_darkmist";

/// Driver factory registered in the static `cab-drivers` catalog.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Dark Mist (Z80 + T5182)",
    create: create_driver,
};

/// Visible framebuffer width.
const SCREEN_W: u32 = 256;
/// Visible framebuffer height (`visarea 16..240`).
const SCREEN_H: u32 = 224;
/// Vertical visible-area start offset in hardware pixels.
const VIS_Y0: usize = 16;
/// Vertical refresh rate in Hz.
const REFRESH_HZ: f64 = 60.0;
/// Main Z80 clock frequency in Hz.
const MAIN_CLOCK_HZ: u64 = 4_000_000;
/// Toshiba T5182 / YM2151 clock frequency in Hz (`14.318180 MHz / 4`).
const SOUND_CLOCK_HZ: u32 = 3_579_545;
/// Total scanlines per video frame.
const TOTAL_SCANLINES: usize = 256;

const DISPLAY_SPR: u8 = 1;
const DISPLAY_FG: u8 = 2;
const DISPLAY_BG: u8 = 4;
const DISPLAY_TXT: u8 = 16;

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// ---------------------------------------------------------------------------
// ROM set descriptors (exact MAME mame0289 CRCs, sizes, and offsets)
// ---------------------------------------------------------------------------

static DARKMIST_MAINCPU: &[RomEntry] = &[
    RomEntry {
        name: "dm_15.rom",
        size: 0x08000,
        crc32: 0x21E6_503C,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm_16.rom",
        size: 0x08000,
        crc32: 0x0945_79D9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static DARKMIST_T5182_EXT: &[RomEntry] = &[RomEntry {
    name: "dm_17.rom",
    size: 0x8000,
    crc32: 0x7723_DCAE,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static DARKMIST_TX_GFX: &[RomEntry] = &[
    RomEntry {
        name: "dm_13.rom",
        size: 0x2000,
        crc32: 0x38BB_38D9,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm_14.rom",
        size: 0x2000,
        crc32: 0xAC5A_31F3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static DARKMIST_FG_GFX: &[RomEntry] = &[
    RomEntry {
        name: "dm_05.rom",
        size: 0x10000,
        crc32: 0xCA79_A738,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm_06.rom",
        size: 0x10000,
        crc32: 0x9629_ED2C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static DARKMIST_BG_GFX: &[RomEntry] = &[
    RomEntry {
        name: "dm_01.rom",
        size: 0x10000,
        crc32: 0x652A_EE6B,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm_02.rom",
        size: 0x10000,
        crc32: 0xE2DD_15AA,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static DARKMIST_SPR_GFX: &[RomEntry] = &[
    RomEntry {
        name: "dm_09.rom",
        size: 0x10000,
        crc32: 0x5215_4B50,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm_11.rom",
        size: 0x08000,
        crc32: 0x3118_E2F9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm_10.rom",
        size: 0x10000,
        crc32: 0x34FD_52B5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dm_12.rom",
        size: 0x08000,
        crc32: 0xCC4B_9839,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static DARKMIST_BG_MAP: &[RomEntry] = &[
    RomEntry {
        name: "dm_03.rom",
        size: 0x8000,
        crc32: 0x60B4_0C2A,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dm_04.rom",
        size: 0x8000,
        crc32: 0xD47B_8CD9,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static DARKMIST_FG_MAP: &[RomEntry] = &[
    RomEntry {
        name: "dm_07.rom",
        size: 0x4000,
        crc32: 0x889B_1277,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dm_08.rom",
        size: 0x4000,
        crc32: 0xF76F_6F46,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static DARKMIST_BG_CLUT: &[RomEntry] = &[RomEntry {
    name: "63s281n.m7",
    size: 0x100,
    crc32: 0x897E_F49F,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static DARKMIST_FG_CLUT: &[RomEntry] = &[RomEntry {
    name: "63s281n.d7",
    size: 0x100,
    crc32: 0xA997_5A96,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static DARKMIST_SPR_CLUT: &[RomEntry] = &[RomEntry {
    name: "63s281n.f11",
    size: 0x100,
    crc32: 0x8096_B206,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static DARKMIST_TX_CLUT: &[RomEntry] = &[RomEntry {
    name: "63s281n.j15",
    size: 0x100,
    crc32: 0x2EA7_80A4,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static DARKMIST_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "63s281n.l1",
        size: 0x100,
        crc32: 0x208D_17CA,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "82s129.d11",
        size: 0x100,
        crc32: 0x866E_AB0E,
        offset: 0x0100,
        flags: RomFlags::OPTIONAL,
    },
];

static DARKMIST_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x18000,
        fill_byte: 0xFF,
        entries: DARKMIST_MAINCPU,
    },
    T5182_CPU_REGION,
    RomRegionDesc {
        name: "t5182:external",
        total_size: 0x8000,
        fill_byte: 0xFF,
        entries: DARKMIST_T5182_EXT,
    },
    RomRegionDesc {
        name: "tx_gfx",
        total_size: 0x04000,
        fill_byte: 0x00,
        entries: DARKMIST_TX_GFX,
    },
    RomRegionDesc {
        name: "fg_gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: DARKMIST_FG_GFX,
    },
    RomRegionDesc {
        name: "bg_gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: DARKMIST_BG_GFX,
    },
    RomRegionDesc {
        name: "spr_gfx",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: DARKMIST_SPR_GFX,
    },
    RomRegionDesc {
        name: "bg_map",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DARKMIST_BG_MAP,
    },
    RomRegionDesc {
        name: "fg_map",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: DARKMIST_FG_MAP,
    },
    RomRegionDesc {
        name: "bg_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: DARKMIST_BG_CLUT,
    },
    RomRegionDesc {
        name: "fg_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: DARKMIST_FG_CLUT,
    },
    RomRegionDesc {
        name: "spr_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: DARKMIST_SPR_CLUT,
    },
    RomRegionDesc {
        name: "tx_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: DARKMIST_TX_CLUT,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: DARKMIST_PROMS },
];

static ROM_DARKMIST: RomSetDesc = RomSetDesc {
    shortname: "darkmist",
    parent: None,
    bios: Some(T5182_BIOS_NAME),
    description: "The Lost Castle In Darkmist",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DARKMIST_REGIONS,
};

/// All supported *Dark Mist* ROM sets (1 parent, 0 clones).
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_DARKMIST];

// ---------------------------------------------------------------------------
// Decryption and tile decoding
// ---------------------------------------------------------------------------

#[inline]
fn bitswap16(val: u16, bits: [u8; 16]) -> u16 {
    let mut out = 0u16;
    for (i, &b) in bits.iter().enumerate() {
        out |= ((val >> b) & 1) << (15 - i);
    }
    out
}

#[inline]
fn bitswap24(val: usize, bits: [u8; 24]) -> usize {
    let mut out = 0usize;
    for (i, &b) in bits.iter().enumerate() {
        out |= ((val >> b) & 1) << (23 - i);
    }
    out
}

fn decrypt_gfx_region(raw: &[u8], addr_bits: [u8; 24]) -> Vec<u8> {
    let size = raw.len();
    let half = size / 2;
    let mut buf = vec![0u8; size];
    for i in 0..half {
        let w = (u16::from(raw[i]) << 8) | u16::from(raw[i + half]);
        let w = bitswap16(w, [9, 14, 7, 2, 6, 8, 3, 15, 10, 13, 5, 12, 0, 11, 4, 1]);
        buf[i] = (w >> 8) as u8;
        buf[i + half] = w as u8;
    }
    let mut out = vec![0u8; size];
    for (i, dst) in out.iter_mut().enumerate() {
        let src = bitswap24(i, addr_bits);
        *dst = buf.get(src).copied().unwrap_or(0);
    }
    out
}

fn decrypt_map_region(raw: &[u8], addr_bits: [u8; 24]) -> Vec<u8> {
    let mut out = vec![0u8; raw.len()];
    for (i, dst) in out.iter_mut().enumerate() {
        let src = bitswap24(i, addr_bits);
        *dst = raw.get(src).copied().unwrap_or(0);
    }
    out
}

fn decrypt_main_rom(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut data = vec![0xFFu8; 0x8000];
    let mut opcodes = vec![0xFFu8; 0x8000];
    let len = raw.len().min(0x8000);
    for i in 0..len {
        let mut p = raw[i];
        let mut d = p;

        if (i & 0x20) == 0 && (i & 0x08) != 0 {
            p ^= 0x20;
        }
        if (i & 0x20) == 0 && (i & 0x0A) != 0 {
            d ^= 0x20;
        }
        if (i & 0x200) == 0x200 && (i & 0x408) != 0 {
            p ^= 0x10;
        }
        if (i & 0x220) != 0x200 {
            p = bitswap8(p, 7, 6, 5, 2, 3, 4, 1, 0);
            d = bitswap8(d, 7, 6, 5, 2, 3, 4, 1, 0);
        }
        data[i] = d;
        opcodes[i] = p;
    }
    (data, opcodes)
}

fn decode_tx_gfx(raw: &[u8]) -> Vec<u8> {
    let half_bits = (raw.len() / 2) * 8;
    let count = (raw.len() / 2) / 16;
    decode_gfx_layout(
        raw,
        8,
        8,
        count,
        &[0, 4, half_bits, half_bits + 4],
        &[0, 1, 2, 3, 8, 9, 10, 11],
        &[0, 16, 32, 48, 64, 80, 96, 112],
        16 * 8,
    )
}

fn decode_16x16_gfx(raw: &[u8]) -> Vec<u8> {
    let half_bits = (raw.len() / 2) * 8;
    let count = (raw.len() / 2) / 64;
    decode_gfx_layout(
        raw,
        16,
        16,
        count,
        &[0, 4, half_bits, half_bits + 4],
        &[0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27],
        &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
        32 * 16,
    )
}

#[inline]
fn dm_getscroll(scroll: &[u8; 32], n: usize) -> usize {
    let lo = usize::from(scroll[n]);
    let hi = usize::from(scroll[n - 1]);
    ((lo << 1) & 0xFF) + usize::from((lo & 0x80) != 0) + (((hi << 4) | (hi << 12)) & 0xFF00)
}

// ---------------------------------------------------------------------------
// Driver state and bus
// ---------------------------------------------------------------------------

struct DarkmistBus {
    decrypted_data: Vec<u8>,
    decrypted_opcodes: Vec<u8>,
    bank_rom: Vec<u8>,
    hw: u8,
    spritebank: u8,
    pal_lo: [u8; 0x100],
    pal_hi: [u8; 0x100],
    indirect_palette: [[u8; 4]; 0x100],
    scroll: [u8; 0x20],
    videoram: [u8; 0x800],
    workram: [u8; 0x1000],
    spriteram: [u8; 0x1000],
    t5182: T5182,
    p1: u8,
    p2: u8,
    start: u8,
    dsw1: u8,
    dsw2: u8,
    irq_pending: bool,
    irq_vector: u8,
}

impl DarkmistBus {
    #[inline]
    fn update_palette_entry(&mut self, idx: usize) {
        let raw = u16::from(self.pal_lo[idx]) | (u16::from(self.pal_hi[idx]) << 8);
        self.indirect_palette[idx] = xrgb444_to_rgba(raw);
    }

    fn rebuild_palette(&mut self) {
        for i in 0..0x100 {
            self.update_palette_entry(i);
        }
    }

    #[inline]
    fn read_banked(&self, address: u16) -> u8 {
        let bank = usize::from((self.hw >> 7) & 1);
        let off = bank * 0x4000 + usize::from(address - 0x8000);
        self.bank_rom.get(off).copied().unwrap_or(0xFF)
    }
}

impl Z80Bus for DarkmistBus {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                self.decrypted_opcodes.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xBFFF => self.read_banked(address),
            _ => self.read(address, _at),
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                self.decrypted_data.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xBFFF => self.read_banked(address),
            0xC801 => self.p1,
            0xC802 => self.p2,
            0xC803 => self.start,
            0xC806 => self.dsw1,
            0xC807 => self.dsw2,
            0xC808 => 0xFF,
            0xD000..=0xD0FF => self.pal_lo[usize::from(address - 0xD000)],
            0xD200..=0xD2FF => self.pal_hi[usize::from(address - 0xD200)],
            0xD400..=0xD41F => self.scroll[usize::from(address - 0xD400)],
            0xD600..=0xD67F => self.t5182.sharedram_r((address & 0x7F) as u8),
            0xD681 => self.t5182.semaphore_snd_r(),
            0xD800..=0xDFFF => self.videoram[usize::from(address - 0xD800)],
            0xE000..=0xEFFF => self.workram[usize::from(address - 0xE000)],
            0xF000..=0xFFFF => self.spriteram[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC804 => self.hw = value,
            0xC805 => self.spritebank = value,
            0xD000..=0xD0FF => {
                let idx = usize::from(address - 0xD000);
                self.pal_lo[idx] = value;
                self.update_palette_entry(idx);
            }
            0xD200..=0xD2FF => {
                let idx = usize::from(address - 0xD200);
                self.pal_hi[idx] = value;
                self.update_palette_entry(idx);
            }
            0xD400..=0xD41F => self.scroll[usize::from(address - 0xD400)] = value,
            0xD600..=0xD67F => self.t5182.sharedram_w((address & 0x7F) as u8, value),
            0xD680 => self.t5182.sound_irq_w(),
            0xD682 => self.t5182.semaphore_main_acquire_w(),
            0xD683 => self.t5182.semaphore_main_release_w(),
            0xD800..=0xDFFF => self.videoram[usize::from(address - 0xD800)] = value,
            0xE000..=0xEFFF => self.workram[usize::from(address - 0xE000)] = value,
            0xF000..=0xFFFF => self.spriteram[usize::from(address - 0xF000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        self.irq_vector
    }
}

struct DarkmistDriver {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    bus: DarkmistBus,
    tx_gfx: Vec<u8>,
    bg_gfx: Vec<u8>,
    fg_gfx: Vec<u8>,
    spr_gfx: Vec<u8>,
    bg_map: Vec<u8>,
    fg_map: Vec<u8>,
    bg_clut: [u8; 0x100],
    fg_clut: [u8; 0x100],
    spr_clut: [u8; 0x100],
    tx_clut: [u8; 0x100],
    pen_to_indirect: [u8; 0x400],
    temp_bitmap: Vec<u16>,
    out_bitmap: Vec<u16>,
    start1_impulse: CoinImpulse,
    start2_impulse: CoinImpulse,
    prng_state: u32,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    cpu_cycle_rem: f64,
    snd_cycle_rem: f64,
    audio_sample_rem: f64,
}

impl DarkmistDriver {
    #[inline]
    fn next_rand(&mut self) -> u32 {
        let mut x = self.prng_state;
        if x == 0 {
            x = 0x6D2B_79F5;
        }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.prng_state = x;
        x
    }

    fn compute_dsw(&self, service_active: bool) -> (u8, u8) {
        // DSW1 default: 1C_1C Coin A (0x07) | 1C_1C Coin B (0x18) | Service Off (0x20) | Unk Off (0x40) | Free Play Off (0x80) = 0xFF
        let mut dsw1 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xFF };
        if self.config.free_play {
            dsw1 &= !0x80;
        }
        if service_active {
            dsw1 &= !0x20;
        }
        // DSW2 default: Upright (0x01) | Easy (0x06) | 1 Life (0x18) | Bonus 20K/40K (0x60) | Demo Sounds On (0x00) = 0x7F
        let mut dsw2 = if self.config.dip_b != 0 { self.config.dip_b } else { 0x7F };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw2 = (dsw2 & !0x06) | 0x06,
            Difficulty::Normal => dsw2 = (dsw2 & !0x06) | 0x04,
            Difficulty::Hard => dsw2 = (dsw2 & !0x06) | 0x02,
            Difficulty::Hardest => dsw2 &= !0x06,
        }
        (dsw1, dsw2)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1_byte = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            p1_byte &= !0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            p1_byte &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_byte &= !0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1_byte &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            p1_byte &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            p1_byte &= !0x20;
        }

        let mut p2_byte = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            p2_byte &= !0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            p2_byte &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            p2_byte &= !0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2_byte &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            p2_byte &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            p2_byte &= !0x20;
        }

        let s1 = self.start1_impulse.update(p1.has(ArcadePad::START), 1);
        let s2 = self.start2_impulse.update(p2.has(ArcadePad::START), 1);
        let mut start_byte = 0xFFu8;
        if s1 {
            start_byte &= !0x08;
        }
        if s2 {
            start_byte &= !0x10;
        }

        let service = input.service_active || p1.has(ArcadePad::TEST) || p1.has(ArcadePad::SERVICE);
        let (dsw1, dsw2) = self.compute_dsw(service);

        self.bus.p1 = p1_byte;
        self.bus.p2 = p2_byte;
        self.bus.start = start_byte;
        self.bus.dsw1 = dsw1;
        self.bus.dsw2 = dsw2;

        self.bus.t5182.set_coins(p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN));
    }

    fn mix_layer(&mut self, clut: &[u8; 0x100]) {
        for (dst, &src) in self.out_bitmap.iter_mut().zip(self.temp_bitmap.iter()) {
            let pix = (src & 0xFF) as usize;
            if (clut[pix] & 0x40) == 0 {
                *dst = src;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_rom_tilemap(
        temp: &mut [u16],
        map: &[u8],
        gfx: &[u8],
        cols: usize,
        rows: usize,
        scrollx: usize,
        scrolly: usize,
        plane_base: u16,
    ) {
        let num_tiles = (gfx.len() / 256).max(1);
        let map_w_px = cols * 16;
        let map_h_px = rows * 16;
        let x_mask = map_w_px - 1;
        let y_mask = map_h_px - 1;

        for fb_y in 0..(SCREEN_H as usize) {
            let hw_y = fb_y + VIS_Y0;
            let my = (hw_y + scrolly) & y_mask;
            let tile_row = my >> 4;
            let ty = my & 15;
            let dst_row = fb_y * (SCREEN_W as usize);

            for fb_x in 0..(SCREEN_W as usize) {
                let mx = (fb_x + scrollx) & x_mask;
                let tile_col = mx >> 4;
                let tx = mx & 15;
                let tile_index = tile_row * cols + tile_col;
                let lo = usize::from(map.get(tile_index * 2).copied().unwrap_or(0));
                let attr = map.get(tile_index * 2 + 1).copied().unwrap_or(0);
                let code = (lo + (usize::from(attr & 3) << 8)) % num_tiles;
                let pal = u16::from((attr >> 4) & 0x0F);
                let pen = u16::from(gfx[code * 256 + ty * 16 + tx]);
                temp[dst_row + fb_x] = plane_base | (pal << 4) | pen;
            }
        }
    }

    fn draw_tx_tilemap(&mut self) {
        let num_tiles = (self.tx_gfx.len() / 64).max(1);
        for fb_y in 0..(SCREEN_H as usize) {
            let hw_y = fb_y + VIS_Y0;
            let row = (hw_y >> 3) & 31;
            let ty = hw_y & 7;
            let dst_row = fb_y * (SCREEN_W as usize);
            for fb_x in 0..(SCREEN_W as usize) {
                let col = (fb_x >> 3) & 31;
                let tx = fb_x & 7;
                let tile_index = row * 32 + col;
                let lo = usize::from(self.bus.videoram[tile_index]);
                let attr = self.bus.videoram[tile_index + 0x400];
                let code = (lo + (usize::from(attr & 1) << 8)) % num_tiles;
                let pal = u16::from((attr >> 1) & 0x0F);
                let pen = u16::from(self.tx_gfx[code * 64 + ty * 8 + tx]);
                self.temp_bitmap[dst_row + fb_x] = 0x300 | (pal << 4) | pen;
            }
        }
    }

    fn draw_sprites_into_temp(&mut self) {
        let num_tiles = (self.spr_gfx.len() / 256).max(1);
        let spr_bank_base = usize::from(self.bus.spritebank) << 8;

        for i in (0..self.bus.spriteram.len()).step_by(32).rev() {
            let attr = self.bus.spriteram[i + 1];
            let fy = (attr & 0x40) != 0;
            let fx = (attr & 0x80) != 0;
            let mut tile = usize::from(self.bus.spriteram[i]);
            if (attr & 0x20) != 0 {
                tile += spr_bank_base;
            }
            tile %= num_tiles;

            let pal = if (attr & 0x01) != 0 {
                (self.next_rand() & 0x0F) as u16
            } else {
                u16::from((attr >> 1) & 0x0F)
            };

            let sx = i32::from(self.bus.spriteram[i + 3]);
            let sy = i32::from(self.bus.spriteram[i + 2]) - (VIS_Y0 as i32);
            let src_base = tile * 256;

            for py in 0..16i32 {
                let dy = sy + py;
                if !(0..SCREEN_H as i32).contains(&dy) {
                    continue;
                }
                let ty = if fy { 15 - py as usize } else { py as usize };
                let dst_row = (dy as usize) * (SCREEN_W as usize);
                for px in 0..16i32 {
                    let dx = sx + px;
                    if !(0..SCREEN_W as i32).contains(&dx) {
                        continue;
                    }
                    let tx = if fx { 15 - px as usize } else { px as usize };
                    let pen = self.spr_gfx[src_base + ty * 16 + tx];
                    if pen == 0 {
                        continue;
                    }
                    self.temp_bitmap[dst_row + dx as usize] = 0x200 | (pal << 4) | u16::from(pen);
                }
            }
        }
    }

    fn render_video(&mut self) {
        let bg_sx = dm_getscroll(&self.bus.scroll, 0x2);
        let bg_sy = dm_getscroll(&self.bus.scroll, 0x6);
        let fg_sx = dm_getscroll(&self.bus.scroll, 0xA);
        let fg_sy = dm_getscroll(&self.bus.scroll, 0xE);

        self.temp_bitmap.fill(0);
        self.out_bitmap.fill(0xFFFF);

        if (self.bus.hw & DISPLAY_BG) != 0 {
            Self::draw_rom_tilemap(
                &mut self.temp_bitmap,
                &self.bg_map,
                &self.bg_gfx,
                512,
                64,
                bg_sx,
                bg_sy,
                0x000,
            );
            let clut = self.bg_clut;
            self.mix_layer(&clut);
        }

        if (self.bus.hw & DISPLAY_FG) != 0 {
            Self::draw_rom_tilemap(
                &mut self.temp_bitmap,
                &self.fg_map,
                &self.fg_gfx,
                64,
                256,
                fg_sx,
                fg_sy,
                0x100,
            );
            let clut = self.fg_clut;
            self.mix_layer(&clut);
        }

        if (self.bus.hw & DISPLAY_SPR) != 0 {
            self.draw_sprites_into_temp();
            let clut = self.spr_clut;
            self.mix_layer(&clut);
        }

        if (self.bus.hw & DISPLAY_TXT) != 0 {
            self.draw_tx_tilemap();
            let clut = self.tx_clut;
            self.mix_layer(&clut);
        }

        let rgba = self.fb.rgba_mut();
        for (i, &pen) in self.out_bitmap.iter().enumerate() {
            let color = if pen == 0xFFFF {
                [0, 0, 0, 0xFF]
            } else {
                let indirect = usize::from(self.pen_to_indirect[usize::from(pen & 0x3FF)]);
                self.bus.indirect_palette[indirect]
            };
            let off = i * 4;
            rgba[off..off + 4].copy_from_slice(&color);
        }
    }
}

impl ArcadeDriver for DarkmistDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 4.0 MHz, Toshiba T5182 + YM2151 @ 3.58 MHz, 256x224 @ 60 Hz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.bus.t5182.begin_frame();

        let speed_scale = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        // 60 Hz frames of 256 lines start at VBLANK (line 240, `vblank_time` 0); the scanline
        // timer first fires at line 0, so line 240 raises nothing at power on.
        let frame_cycles = (MAIN_CLOCK_HZ as f64 * speed_scale / REFRESH_HZ).round() as i64;
        let (start, _) = crate::frame::bounds(self.cpu.cycles(), frame_cycles as u64);
        let snd_per_line = f64::from(SOUND_CLOCK_HZ) / (REFRESH_HZ * TOTAL_SCANLINES as f64);

        for l in 0..TOTAL_SCANLINES {
            let line = (240 + l) % TOTAL_SCANLINES;
            if line == 0 {
                self.bus.irq_pending = true;
                self.bus.irq_vector = 0xCF; // RST 08h (vblank-in)
            } else if line == 240 && start >= 0 {
                self.bus.irq_pending = true;
                self.bus.irq_vector = 0xD7; // RST 10h (vblank-out)
            }

            let target = (start + frame_cycles * (l as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            crate::trace::run_z80(&mut self.cpu, &mut self.bus, target);

            self.snd_cycle_rem += snd_per_line;
            let snd_steps = self.snd_cycle_rem as u32;
            self.snd_cycle_rem -= f64::from(snd_steps);
            if snd_steps > 0 {
                self.bus.t5182.step_cycles(snd_steps, render_audio);
            }
        }

        if render_video {
            self.render_video();
        }

        self.audio_sample_rem += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_sample_rem as usize;
        self.audio_sample_rem -= out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.bus.t5182.mix_into(&mut self.mixer, T5182_GAIN_ROUTE_FULL);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.bus.hw = 0;
        self.bus.spritebank = 0;
        self.bus.pal_lo.fill(0);
        self.bus.pal_hi.fill(0);
        self.bus.rebuild_palette();
        self.bus.scroll.fill(0);
        self.bus.videoram.fill(0);
        self.bus.workram.fill(0);
        self.bus.spriteram.fill(0);
        self.bus.t5182.reset();
        self.bus.irq_pending = false;
        self.bus.irq_vector = 0xCF;
        self.start1_impulse.reset();
        self.start2_impulse.reset();
        self.prng_state = 0x6D2B_79F5;
        self.cpu_cycle_rem = 0.0;
        self.snd_cycle_rem = 0.0;
        self.audio_sample_rem = 0.0;
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DKMT", 1, |io, _| {
            self.cpu.state(io);
            self.bus.hw.state(io);
            self.bus.spritebank.state(io);
            self.bus.pal_lo.state(io);
            self.bus.pal_hi.state(io);
            self.bus.scroll.state(io);
            self.bus.videoram.state(io);
            self.bus.workram.state(io);
            self.bus.spriteram.state(io);
            self.bus.t5182.state(io);
            self.bus.p1.state(io);
            self.bus.p2.state(io);
            self.bus.start.state(io);
            self.bus.dsw1.state(io);
            self.bus.dsw2.state(io);
            self.bus.irq_pending.state(io);
            self.bus.irq_vector.state(io);
            self.start1_impulse.state(io);
            self.start2_impulse.state(io);
            self.prng_state.state(io);
            self.cpu_cycle_rem.state(io);
            self.snd_cycle_rem.state(io);
            self.audio_sample_rem.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.bus.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.workram)
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set.require_region("maincpu")?;
    let t5182_cpu = rom_set.region("t5182:cpu").unwrap_or(&[]).to_vec();
    let mut t5182_ext = rom_set.require_region("t5182:external")?.to_vec();
    descramble_darkmist_t5182_rom(&mut t5182_ext);

    let tx_raw = decrypt_gfx_region(
        rom_set.require_region("tx_gfx")?,
        [23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 3, 2, 1, 11, 10, 9, 8, 0, 7, 6, 5, 4],
    );
    let fg_bg_bits =
        [23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 5, 4, 3, 2, 12, 11, 10, 9, 8, 1, 0, 7, 6];
    let bg_raw = decrypt_gfx_region(rom_set.require_region("bg_gfx")?, fg_bg_bits);
    let fg_raw = decrypt_gfx_region(rom_set.require_region("fg_gfx")?, fg_bg_bits);
    let spr_raw = decrypt_gfx_region(
        rom_set.require_region("spr_gfx")?,
        [23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 12, 11, 10, 9, 8, 5, 4, 3, 13, 7, 6, 1, 0, 2],
    );

    let tx_gfx = decode_tx_gfx(&tx_raw);
    let bg_gfx = decode_16x16_gfx(&bg_raw);
    let fg_gfx = decode_16x16_gfx(&fg_raw);
    let spr_gfx = decode_16x16_gfx(&spr_raw);

    let bg_map = decrypt_map_region(
        rom_set.require_region("bg_map")?,
        [23, 22, 21, 20, 19, 18, 17, 16, 7, 6, 5, 4, 3, 15, 14, 13, 12, 9, 8, 2, 1, 11, 10, 0],
    );
    let fg_map = decrypt_map_region(
        rom_set.require_region("fg_map")?,
        [23, 22, 21, 20, 19, 18, 17, 16, 15, 6, 5, 4, 3, 12, 11, 10, 9, 14, 13, 2, 1, 8, 7, 0],
    );

    let mut bg_clut = [0u8; 0x100];
    let mut fg_clut = [0u8; 0x100];
    let mut spr_clut = [0u8; 0x100];
    let mut tx_clut = [0u8; 0x100];
    bg_clut.copy_from_slice(&rom_set.require_region("bg_clut")?[..0x100]);
    fg_clut.copy_from_slice(&rom_set.require_region("fg_clut")?[..0x100]);
    spr_clut.copy_from_slice(&rom_set.require_region("spr_clut")?[..0x100]);
    tx_clut.copy_from_slice(&rom_set.require_region("tx_clut")?[..0x100]);

    let mut pen_to_indirect = [0u8; 0x400];
    let planes: [(&[u8; 0x100], u8); 4] =
        [(&bg_clut, 0x80), (&fg_clut, 0x00), (&spr_clut, 0x40), (&tx_clut, 0xC0)];
    for (plane_idx, (clut, base)) in planes.iter().enumerate() {
        for i in 0..0x100 {
            pen_to_indirect[(plane_idx << 8) | i] = (clut[i] & 0x3F) | base;
        }
    }

    let (decrypted_data, decrypted_opcodes) = decrypt_main_rom(main_rom);
    let bank_rom =
        if main_rom.len() > 0x10000 { main_rom[0x10000..].to_vec() } else { vec![0xFF; 0x8000] };

    let t5182 = T5182::new(SOUND_CLOCK_HZ, t5182_cpu, t5182_ext);
    let fb_pixels = (SCREEN_W as usize) * (SCREEN_H as usize);

    let mut driver = DarkmistDriver {
        desc: rom_set.desc,
        cpu: crate::z80::power_on(),
        bus: DarkmistBus {
            decrypted_data,
            decrypted_opcodes,
            bank_rom,
            hw: 0,
            spritebank: 0,
            pal_lo: [0; 0x100],
            pal_hi: [0; 0x100],
            indirect_palette: [[0, 0, 0, 0xFF]; 0x100],
            scroll: [0; 0x20],
            videoram: [0; 0x800],
            workram: [0; 0x1000],
            spriteram: [0; 0x1000],
            t5182,
            p1: 0xFF,
            p2: 0xFF,
            start: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x7F,
            irq_pending: false,
            irq_vector: 0xCF,
        },
        tx_gfx,
        bg_gfx,
        fg_gfx,
        spr_gfx,
        bg_map,
        fg_map,
        bg_clut,
        fg_clut,
        spr_clut,
        tx_clut,
        pen_to_indirect,
        temp_bitmap: vec![0u16; fb_pixels],
        out_bitmap: vec![0xFFFFu16; fb_pixels],
        start1_impulse: CoinImpulse::default(),
        start2_impulse: CoinImpulse::default(),
        prng_state: 0x6D2B_79F5,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        cpu_cycle_rem: 0.0,
        snd_cycle_rem: 0.0,
        audio_sample_rem: 0.0,
    };
    driver.reset();
    Ok(Box::new(driver))
}
