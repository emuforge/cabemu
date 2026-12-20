//! Data East / Wood Place Fire Trap (`firetrap`) arcade board driver.
//!
//! Hardware summary (from audited MAME `mame0289` `src/mame/dataeast/firetrap.cpp`, `BSD-3-Clause`):
//! - Main CPU: Zilog Z80 @ 6.0 MHz (`12 MHz / 2`), 4x 16 KiB ROM banks at `0x8000..=0xBFFF`.
//! - Sound CPU: MOS 6502 @ 1.5 MHz (`12 MHz / 8`), 2x 16 KiB ROM banks at `0x4000..=0x7FFF`.
//! - Protection MCU (`firetrap`, `firetrapa`, `firetrapj`): Intel i8751 @ 8.0 MHz (`forge-mcs51`)
//!   with 4 KiB internal program ROM handling coin and protection handshakes.
//! - Bootleg (`firetrapbl`): No MCU; extra ROM window at `0xF800..=0xF8FF` and coin status read at
//!   `0xF016`.
//! - Sound chips: Yamaha YM3526 (OPL1) @ 3.0 MHz (`forge-opl`) + OKI MSM5205 ADPCM @ 375 kHz
//!   (`S48_4B`, 7.8125 kHz) fed through a 74LS157 nibble multiplexer (`forge-msm5205`).
//! - Video: 256x240 visible (`384x272` raw @ 57.445 Hz, `ROT90`), two 32x32 16x16 4bpp scrolling
//!   background tilemaps, 96 16x16/16x32 4bpp sprites, 32x32 8x8 2bpp foreground tilemap, and
//!   256-entry DECO RM-C3 resistor-weighted color PROM palette.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{MSM5205, OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Variant6502};
use forge_mcs51::{Bus as BusMcs51, Cpu as CpuMcs51, Model as ModelMcs51};
use forge_msm5205::{BitWidth, ChipVariant, Msm5205};
use forge_opl::{OPL_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as BusZ80, Cpu as CpuZ80};

use crate::dataeast::shared::{DecodedGfx, init_rmc3_palette_from_prom};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East / Wood Place Fire Trap hardware.
pub const DRIVER_ID: &str = "deco_firetrap";

/// Driver factory registered in the static `cab-drivers` catalog.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East / Wood Place Fire Trap (Z80 + 6502 + i8751 + YM3526 + MSM5205)",
    create: create_driver,
};

const MASTER_XTAL_HZ: u64 = 12_000_000;
const PIXEL_CLOCK_HZ: u64 = MASTER_XTAL_HZ / 2; // 6.0 MHz
const HTOTAL: u32 = 384;
const VTOTAL: u32 = 272;
const VIS_Y_START: u32 = 8;
const VIS_Y_END: u32 = 248;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = VIS_Y_END - VIS_Y_START; // 240
const REFRESH_HZ: f64 = (PIXEL_CLOCK_HZ as f64) / ((HTOTAL * VTOTAL) as f64); // 57.44485 Hz

// 8 sub-slices per scanline -> 48 pixels per sub-slice (divisible by 1, 2, 4, 16).
const SUBSLICES_PER_LINE: u32 = 8;
const PIXELS_PER_SUBSLICE: u32 = HTOTAL / SUBSLICES_PER_LINE; // 48
const AUDIO_CYCLES_PER_SUBSLICE: u64 = (PIXELS_PER_SUBSLICE / 4) as u64; // 12 (1.5 MHz)
const OPL_CLOCKS_PER_SUBSLICE: u32 = PIXELS_PER_SUBSLICE / 2; // 24 (3.0 MHz)
const MSM_CLOCKS_PER_SUBSLICE: u32 = PIXELS_PER_SUBSLICE / 16; // 3 (375 kHz)
// 8 MHz i8751 / 12 osc per M-cycle = 666_666.67 Hz; 6 MHz / (8 MHz / 12) = 9 pixels per M-cycle.
const PIXELS_PER_MCU_CYCLE: u32 = 9;

const FIRETRAP_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

// ---------------------------------------------------------------------------
// ROM set manifests (4 sets: firetrap, firetrapa, firetrapj, firetrapbl)
// ---------------------------------------------------------------------------

static FIRETRAP_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "di-02.4a",
        size: 0x8000,
        crc32: 0x3d1e_4bf7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-01.3a",
        size: 0x8000,
        crc32: 0x9bba_e38b,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-00-a.2a",
        size: 0x8000,
        crc32: 0xf39e_2cf4,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "di-02.4a",
        size: 0x8000,
        crc32: 0x3d1e_4bf7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-01.3a",
        size: 0x8000,
        crc32: 0x9bba_e38b,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-00.2a",
        size: 0x8000,
        crc32: 0xd0da_d7de,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fi-03.4a",
        size: 0x8000,
        crc32: 0x20b2_a4ff,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-02.3a",
        size: 0x8000,
        crc32: 0x5c8a_0562,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-01.2a",
        size: 0x8000,
        crc32: 0xf241_2fe8,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPBL_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ft0d.bin",
        size: 0x8000,
        crc32: 0x793e_f849,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ft0a.bin",
        size: 0x8000,
        crc32: 0x6133_13ee,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-02.3a",
        size: 0x8000,
        crc32: 0x5c8a_0562,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-01.2a",
        size: 0x8000,
        crc32: 0xf241_2fe8,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAP_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "di-17.10j",
        size: 0x8000,
        crc32: 0x8605_f6b9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-18.12j",
        size: 0x8000,
        crc32: 0x4950_8c93,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPJ_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "fi-18.10j",
        size: 0x8000,
        crc32: 0x8605_f6b9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-19.12j",
        size: 0x8000,
        crc32: 0x4950_8c93,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAP_MCU: &[RomEntry] = &[RomEntry {
    name: "di-12.16h",
    size: 0x1000,
    crc32: 0x6340_a4d7,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static FIRETRAPJ_MCU: &[RomEntry] = &[RomEntry {
    name: "fi-13.16h",
    size: 0x1000,
    crc32: 0xe531_a633,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static FIRETRAP_CHARS: &[RomEntry] = &[RomEntry {
    name: "di-03.17c",
    size: 0x2000,
    crc32: 0x4672_1930,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static FIRETRAPJ_CHARS: &[RomEntry] = &[RomEntry {
    name: "fi-04.17c",
    size: 0x2000,
    crc32: 0xa584_fc16,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

// Each tile ROM is 0x8000 bytes loaded contiguously here and unpacked into MAME's
// ROM_CONTINUE layout in `rearrange_tile_rom`.
static FIRETRAP_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "di-06.3e",
        size: 0x8000,
        crc32: 0x441d_9154,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-04.2e",
        size: 0x8000,
        crc32: 0x8e6e_7eec,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-07.6e",
        size: 0x8000,
        crc32: 0xef0a_7e23,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-05.4e",
        size: 0x8000,
        crc32: 0xec08_0082,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPJ_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fi-06.3e",
        size: 0x8000,
        crc32: 0x441d_9154,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-05.2e",
        size: 0x8000,
        crc32: 0x8e6e_7eec,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-08.6e",
        size: 0x8000,
        crc32: 0xef0a_7e23,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-07.4e",
        size: 0x8000,
        crc32: 0xec08_0082,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAP_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "di-09.3j",
        size: 0x8000,
        crc32: 0xd11e_28e8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-08.2j",
        size: 0x8000,
        crc32: 0xc32a_21d8,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-11.6j",
        size: 0x8000,
        crc32: 0x6424_d5c3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-10.4j",
        size: 0x8000,
        crc32: 0x9b89_300a,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPJ_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "fi-10.3j",
        size: 0x8000,
        crc32: 0xd11e_28e8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-09.2j",
        size: 0x8000,
        crc32: 0xc32a_21d8,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-12.6j",
        size: 0x8000,
        crc32: 0x6424_d5c3,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-11.4j",
        size: 0x8000,
        crc32: 0x9b89_300a,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAP_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "di-16.17h",
        size: 0x8000,
        crc32: 0x0de0_55d7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-13.13h",
        size: 0x8000,
        crc32: 0x8692_19da,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-14.14h",
        size: 0x8000,
        crc32: 0x6b65_812e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "di-15.15h",
        size: 0x8000,
        crc32: 0x3e27_f77d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fi-17.17h",
        size: 0x8000,
        crc32: 0x0de0_55d7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-14.13h",
        size: 0x8000,
        crc32: 0xdbcd_d3df,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-15.14h",
        size: 0x8000,
        crc32: 0x6b65_812e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-16.15h",
        size: 0x8000,
        crc32: 0x3e27_f77d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPBL_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fi-17.17h",
        size: 0x8000,
        crc32: 0x0de0_55d7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-14.13h",
        size: 0x8000,
        crc32: 0x8692_19da,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-15.14h",
        size: 0x8000,
        crc32: 0x6b65_812e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-16.15h",
        size: 0x8000,
        crc32: 0x3e27_f77d,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];

static FIRETRAP_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "firetrap.3b",
        size: 0x0100,
        crc32: 0x8bb4_5337,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "firetrap.4b",
        size: 0x0100,
        crc32: 0xd5ab_fc64,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "firetrap.1a",
        size: 0x0100,
        crc32: 0xd67f_3514,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static FIRETRAPJ_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "fi-2.3b",
        size: 0x0100,
        crc32: 0x8bb4_5337,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-3.4b",
        size: 0x0100,
        crc32: 0xd5ab_fc64,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fi-1.1a",
        size: 0x0100,
        crc32: 0xd67f_3514,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static FIRETRAP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: FIRETRAP_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FIRETRAP_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: FIRETRAP_MCU },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: FIRETRAP_CHARS },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAP_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAP_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAP_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: FIRETRAP_PROMS },
];

static FIRETRAPA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: FIRETRAPA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FIRETRAP_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: FIRETRAP_MCU },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: FIRETRAP_CHARS },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAP_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAP_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAP_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: FIRETRAP_PROMS },
];

static FIRETRAPJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: FIRETRAPJ_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FIRETRAPJ_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: FIRETRAPJ_MCU },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: FIRETRAPJ_CHARS },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAPJ_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAPJ_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAPJ_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: FIRETRAPJ_PROMS },
];

static FIRETRAPBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x28000,
        fill_byte: 0xFF,
        entries: FIRETRAPBL_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: FIRETRAPJ_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: FIRETRAPJ_CHARS },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAPJ_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAPJ_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: FIRETRAPBL_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: FIRETRAPJ_PROMS },
];

static FIRETRAP_DESC: RomSetDesc = RomSetDesc {
    shortname: "firetrap",
    parent: None,
    bios: None,
    description: "Fire Trap (US, rev A)",
    year: "1986",
    manufacturer: "Wood Place (Data East USA license)",
    driver_id: DRIVER_ID,
    screen: FIRETRAP_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: FIRETRAP_REGIONS,
};

static FIRETRAPA_DESC: RomSetDesc = RomSetDesc {
    shortname: "firetrapa",
    parent: Some("firetrap"),
    bios: None,
    description: "Fire Trap (US)",
    year: "1986",
    manufacturer: "Wood Place (Data East USA license)",
    driver_id: DRIVER_ID,
    screen: FIRETRAP_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: FIRETRAPA_REGIONS,
};

static FIRETRAPJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "firetrapj",
    parent: Some("firetrap"),
    bios: None,
    description: "Fire Trap (Japan)",
    year: "1986",
    manufacturer: "Wood Place",
    driver_id: DRIVER_ID,
    screen: FIRETRAP_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: FIRETRAPJ_REGIONS,
};

static FIRETRAPBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "firetrapbl",
    parent: Some("firetrap"),
    bios: None,
    description: "Fire Trap (Japan bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: FIRETRAP_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: FIRETRAPBL_REGIONS,
};

/// All static ROM set descriptors for the Fire Trap board family.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&FIRETRAP_DESC, &FIRETRAPA_DESC, &FIRETRAPJ_DESC, &FIRETRAPBL_DESC];

// ---------------------------------------------------------------------------
// Graphics decoding helpers
// ---------------------------------------------------------------------------

/// Rearranges four contiguous 32 KiB tile ROMs into Fire Trap's interleaved 8 KiB chunk layout.
fn rearrange_tile_rom(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x20000];
    let rom_dst: [[usize; 4]; 4] = [
        [0x00000, 0x08000, 0x02000, 0x0a000],
        [0x04000, 0x0c000, 0x06000, 0x0e000],
        [0x10000, 0x18000, 0x12000, 0x1a000],
        [0x14000, 0x1c000, 0x16000, 0x1e000],
    ];
    for (rom_idx, dsts) in rom_dst.iter().enumerate() {
        for (chunk_idx, &dst_off) in dsts.iter().enumerate() {
            let src_off = rom_idx * 0x8000 + chunk_idx * 0x2000;
            if src_off + 0x2000 <= raw.len() {
                out[dst_off..dst_off + 0x2000].copy_from_slice(&raw[src_off..src_off + 0x2000]);
            }
        }
    }
    out
}

/// Decodes planar ROM bytes into a [`DecodedGfx`] using an explicit tile count.
#[allow(clippy::too_many_arguments)]
fn decode_gfx_exact(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    let planes = plane_offsets.len();
    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }
    DecodedGfx { width, height, count, pixels }
}

fn decode_chars(raw: &[u8]) -> DecodedGfx {
    let half_bits = (raw.len() / 2) * 8;
    let planes = [0, 4];
    let xoff = [3, 2, 1, 0, half_bits + 3, half_bits + 2, half_bits + 1, half_bits];
    let yoff = [7 * 8, 6 * 8, 5 * 8, 4 * 8, 3 * 8, 2 * 8, 8, 0];
    let count = (raw.len() / 2) / 8;
    decode_gfx_exact(raw, 8, 8, count, &planes, &xoff, &yoff, 8 * 8)
}

fn decode_tiles(raw: &[u8]) -> DecodedGfx {
    let unpacked = rearrange_tile_rom(raw);
    let q = (unpacked.len() / 4) * 8;
    let h = (unpacked.len() / 2) * 8;
    let planes = [0, 4, h, h + 4];
    let xoff = [
        3,
        2,
        1,
        0,
        q + 3,
        q + 2,
        q + 1,
        q,
        16 * 8 + 3,
        16 * 8 + 2,
        16 * 8 + 1,
        16 * 8,
        q + 16 * 8 + 3,
        q + 16 * 8 + 2,
        q + 16 * 8 + 1,
        q + 16 * 8,
    ];
    let yoff = [
        15 * 8,
        14 * 8,
        13 * 8,
        12 * 8,
        11 * 8,
        10 * 8,
        9 * 8,
        8 * 8,
        7 * 8,
        6 * 8,
        5 * 8,
        4 * 8,
        3 * 8,
        2 * 8,
        8,
        0,
    ];
    let count = (unpacked.len() / 4) / 32;
    decode_gfx_exact(&unpacked, 16, 16, count, &planes, &xoff, &yoff, 32 * 8)
}

fn decode_sprites(raw: &[u8]) -> DecodedGfx {
    let q = (raw.len() / 4) * 8;
    let planes = [0, q, 2 * q, 3 * q];
    let xoff = [
        7,
        6,
        5,
        4,
        3,
        2,
        1,
        0,
        16 * 8 + 7,
        16 * 8 + 6,
        16 * 8 + 5,
        16 * 8 + 4,
        16 * 8 + 3,
        16 * 8 + 2,
        16 * 8 + 1,
        16 * 8,
    ];
    let yoff = [
        15 * 8,
        14 * 8,
        13 * 8,
        12 * 8,
        11 * 8,
        10 * 8,
        9 * 8,
        8 * 8,
        7 * 8,
        6 * 8,
        5 * 8,
        4 * 8,
        3 * 8,
        2 * 8,
        8,
        0,
    ];
    let count = (raw.len() / 4) / 32;
    decode_gfx_exact(raw, 16, 16, count, &planes, &xoff, &yoff, 32 * 8)
}

// ---------------------------------------------------------------------------
// Hardware state
// ---------------------------------------------------------------------------

struct FiretrapHw {
    desc: &'static RomSetDesc,
    is_bootleg: bool,

    // Immutable ROM and decoded graphics
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    chars_gfx: DecodedGfx,
    tiles_gfx: [DecodedGfx; 2],
    sprites_gfx: DecodedGfx,
    palette: Palette,

    // Main Z80 RAM and video RAM
    main_ram: Vec<u8>,     // 0x1000 (0xC000..=0xCFFF)
    bg_vram: [Vec<u8>; 2], // 2 x 0x0800 (0xD000..=0xD7FF, 0xD800..=0xDFFF)
    fg_vram: Vec<u8>,      // 0x0800 (0xE000..=0xE7FF)
    spriteram: Vec<u8>,    // 0x0180 (0xE800..=0xE97F)
    audio_ram: Vec<u8>,    // 0x0800 (0x0000..=0x07FF)

    // Banking, scrolling, and video control
    main_bank: u8,
    audio_bank: u8,
    scroll_x: [[u8; 2]; 2],
    scroll_y: [[u8; 2]; 2],
    flip_screen: bool,

    // Interrupt and communication latches
    nmi_enable: bool,
    main_nmi_line: bool,
    main_irq: bool,
    sound_latch: u8,
    sound_latch_pending: bool,
    sound_irq_enable: bool,
    audio_irq: bool,
    adpcm_latch: u8,
    adpcm_toggle: u8,

    // i8751 protection MCU state (original sets)
    mcu_p3: u8,
    maincpu_to_mcu: u8,
    mcu_to_maincpu: u8,
    mcu_int0: bool,
    mcu_int1: bool,
    mcu_written: bool,

    // Bootleg coin protection state (`firetrapbl`)
    coin_command_pending: u8,
    last_instr_end_pc: u16,

    // Sound synthesis state
    opl: Opl,
    msm: Msm5205,
    opl_clock_accum: u32,
    msm_clock_accum: u32,
    opl_buf: Vec<i16>,
    msm_buf: Vec<i16>,

    // Timing, inputs, and output buffers
    vblank: bool,
    input: FrameInput,
    dsw0_base: u8,
    dsw1_base: u8,
    cpu_speed_percent: u32,
    fb: Framebuffer,
}

impl FiretrapHw {
    #[inline]
    fn update_msm_data(&mut self) {
        // 74LS157 `ba_w`: select == 0 -> A (low nibble), select == 1 -> B (high nibble).
        let nibble = if self.adpcm_toggle != 0 {
            (self.adpcm_latch >> 4) & 0x0F
        } else {
            self.adpcm_latch & 0x0F
        };
        self.msm.write_data(nibble);
    }

    fn on_adpcm_vck(&mut self) {
        self.adpcm_toggle ^= 1;
        self.update_msm_data();
        if self.sound_irq_enable && self.adpcm_toggle != 0 {
            self.audio_irq = true;
        }
    }

    fn step_sound_subslice(&mut self, render_audio: bool) {
        // Step MSM5205 prescaler at 375 kHz (divider 48 -> 7.8125 kHz VCK).
        // On real MSM5205 hardware, VCK continues clocking even while RESET is high
        // (Fire Trap uses VCK IRQs as its YM3526 music tempo clock while ADPCM is in reset).
        self.msm_clock_accum += MSM_CLOCKS_PER_SUBSLICE;
        while self.msm_clock_accum >= 48 {
            self.msm_clock_accum -= 48;
            let _ = self.msm.step_vck();
            self.on_adpcm_vck();
        }

        // Step YM3526 at 3.0 MHz (24 clocks per sub-slice, 72 clocks per native sample).
        self.opl_clock_accum += OPL_CLOCKS_PER_SUBSLICE;
        while self.opl_clock_accum >= OPL_CLOCKS_PER_SAMPLE {
            self.opl_clock_accum -= OPL_CLOCKS_PER_SAMPLE;
            if render_audio {
                self.opl_buf.push(self.opl.step_sample());
                self.msm_buf.push(self.msm.output());
            } else {
                self.opl.step_timers_only(1);
            }
        }
    }

    /// Reads a player's twin 4-way climbing sticks (`IN0` for P1, `IN1` for P2), active low.
    fn read_sticks(&self, player: usize) -> u8 {
        let pad = self.input.pads[player.min(3)];
        let axes = self.input.axes[player.min(3)];
        let mut val = 0xFFu8;

        // Left 4-way stick: D-pad or left analog stick.
        let mut l_up = pad.has(ArcadePad::UP);
        let mut l_down = pad.has(ArcadePad::DOWN);
        let mut l_left = pad.has(ArcadePad::LEFT);
        let mut l_right = pad.has(ArcadePad::RIGHT);
        if !(l_up || l_down || l_left || l_right) {
            let lx = i32::from(axes[0]);
            let ly = i32::from(axes[1]);
            if lx.abs().max(ly.abs()) > 8_192 {
                if ly.abs() >= lx.abs() {
                    if ly > 0 {
                        l_up = true;
                    } else {
                        l_down = true;
                    }
                } else if lx > 0 {
                    l_right = true;
                } else {
                    l_left = true;
                }
            }
        }
        if l_up {
            val &= !0x01;
        } else if l_down {
            val &= !0x02;
        }
        if l_left {
            val &= !0x04;
        } else if l_right {
            val &= !0x08;
        }

        // Right 4-way stick: right analog stick, with BTN2/BTN3/BTN4/BTN5 digital fallback.
        let mut r_up = pad.has(ArcadePad::BTN2);
        let mut r_down = pad.has(ArcadePad::BTN3);
        let mut r_left = pad.has(ArcadePad::BTN4);
        let mut r_right = pad.has(ArcadePad::BTN5);
        if !(r_up || r_down || r_left || r_right) {
            let rx = i32::from(axes[2]);
            let ry = i32::from(axes[3]);
            if rx.abs().max(ry.abs()) > 8_192 {
                if ry.abs() >= rx.abs() {
                    if ry > 0 {
                        r_up = true;
                    } else {
                        r_down = true;
                    }
                } else if rx > 0 {
                    r_right = true;
                } else {
                    r_left = true;
                }
            }
        }
        if r_up {
            val &= !0x10;
        } else if r_down {
            val &= !0x20;
        }
        if r_left {
            val &= !0x40;
        } else if r_right {
            val &= !0x80;
        }

        val
    }

    fn read_in2(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut val = 0x7Fu8; // bits 0..6 active low, bit 7 = vblank active high
        if p1.has(ArcadePad::BTN1) || self.input.triggers[0][1] > 128 {
            val &= !0x01;
        }
        if p1.has(ArcadePad::START) {
            val &= !0x02;
        }
        if p2.has(ArcadePad::BTN1) || self.input.triggers[1][1] > 128 {
            val &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            val &= !0x08;
        }
        if self.is_bootleg {
            if p1.has(ArcadePad::SERVICE) {
                val &= !0x10;
            }
            if p1.has(ArcadePad::COIN) {
                val &= !0x20;
            }
            if p2.has(ArcadePad::COIN) {
                val &= !0x40;
            }
        }
        if self.vblank {
            val |= 0x80;
        }
        val
    }

    fn read_dsw0(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw0_base }
    }

    fn read_dsw1(&self) -> u8 {
        let mut dsw1 = if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw1_base };
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw1 &= !0x80; // SW2:8 service mode (active low)
        }
        dsw1
    }

    fn read_coins_mcu(&self) -> u8 {
        // ----3--- coin2 (active low)
        // -----2-- coin1 (active low)
        // ------1- service coin (active low)
        // -------0 coin inserted (1 when no coin pressed, 0 when any coin active)
        let mut coins = 0x0Eu8;
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            coins &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            coins &= !0x04;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            coins &= !0x08;
        }
        let no_coin = u8::from((coins & 0x0E) == 0x0E);
        coins | no_coin
    }

    fn bootleg_coin_r(&mut self) -> u8 {
        if self.last_instr_end_pc == 0x1188 {
            return !self.coin_command_pending;
        }
        let port = self.read_in2() & 0x70;
        if port != 0x70 {
            let mut coin = 0u8;
            if (port & 0x20) == 0 {
                coin = 1; // COIN1
            }
            if (port & 0x40) == 0 {
                coin = 2; // COIN2
            }
            if (port & 0x10) == 0 {
                coin = 3; // SERVICE1
            }
            self.coin_command_pending = coin;
            return 0xFF;
        }
        0
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        if addr == self.last_instr_end_pc {
            self.last_instr_end_pc = addr.wrapping_add(1);
        }
        let a = usize::from(addr);
        match addr {
            0x0000..=0x7FFF => self.main_rom[a],
            0x8000..=0xBFFF => {
                let bank_off = 0x10000 + usize::from(self.main_bank & 0x03) * 0x4000;
                self.main_rom[bank_off + (a - 0x8000)]
            }
            0xC000..=0xCFFF => self.main_ram[a - 0xC000],
            0xD000..=0xD7FF => self.bg_vram[0][a - 0xD000],
            0xD800..=0xDFFF => self.bg_vram[1][a - 0xD800],
            0xE000..=0xE7FF => self.fg_vram[a - 0xE000],
            0xE800..=0xE97F => self.spriteram[a - 0xE800],
            0xF010 => self.read_sticks(0),
            0xF011 => self.read_sticks(1),
            0xF012 => self.read_in2(),
            0xF013 => self.read_dsw0(),
            0xF014 => self.read_dsw1(),
            0xF016 => {
                if self.is_bootleg {
                    self.bootleg_coin_r()
                } else {
                    self.mcu_to_maincpu
                }
            }
            0xF800..=0xF8FF if self.is_bootleg => self.main_rom[a],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, data: u8) {
        let a = usize::from(addr);
        match addr {
            0xC000..=0xCFFF => self.main_ram[a - 0xC000] = data,
            0xD000..=0xD7FF => self.bg_vram[0][a - 0xD000] = data,
            0xD800..=0xDFFF => self.bg_vram[1][a - 0xD800] = data,
            0xE000..=0xE7FF => self.fg_vram[a - 0xE000] = data,
            0xE800..=0xE97F => self.spriteram[a - 0xE800] = data,
            0xF000 => self.main_irq = false,
            0xF001 => {
                self.sound_latch = data;
                self.sound_latch_pending = true;
            }
            0xF002 => self.main_bank = data & 0x03,
            0xF003 => self.flip_screen = data != 0,
            0xF004 => {
                self.nmi_enable = (data & 0x01) == 0;
                if !self.nmi_enable {
                    self.main_nmi_line = false;
                }
            }
            0xF005 if !self.is_bootleg => {
                self.maincpu_to_mcu = data;
                self.mcu_int0 = true;
                self.mcu_written = true;
            }
            0xF008..=0xF009 => self.scroll_x[0][a & 1] = data,
            0xF00A..=0xF00B => self.scroll_y[0][a & 1] = data,
            0xF00C..=0xF00D => self.scroll_x[1][a & 1] = data,
            0xF00E..=0xF00F => self.scroll_y[1][a & 1] = data,
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.audio_ram[a],
            0x1000..=0x1001 => self.opl.read_port((addr & 1) as u8),
            0x3400 => {
                self.sound_latch_pending = false;
                self.sound_latch
            }
            0x4000..=0x7FFF => {
                let bank_off = 0x8000 + usize::from(self.audio_bank & 0x01) * 0x4000;
                self.audio_rom[bank_off + (a - 0x4000)]
            }
            0x8000..=0xFFFF => self.audio_rom[a - 0x8000],
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, data: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x07FF => self.audio_ram[a] = data,
            0x1000..=0x1001 => self.opl.write_port((addr & 1) as u8, data),
            0x2000 => {
                self.audio_irq = false;
                self.adpcm_latch = data;
                self.update_msm_data();
            }
            0x2400 => {
                self.msm.set_reset((data & 0x01) == 0);
                self.sound_irq_enable = (data & 0x02) != 0;
                if !self.sound_irq_enable {
                    self.audio_irq = false;
                }
            }
            0x2800 => self.audio_bank = data & 0x01,
            _ => {}
        }
    }

    fn render_bg_layer(&mut self, which: usize, transparent_zero: bool) {
        if self.tiles_gfx[which].count == 0 {
            return;
        }
        let sx_reg = i32::from(self.scroll_x[which][0]) | (i32::from(self.scroll_x[which][1]) << 8);
        let sy_reg =
            -(i32::from(self.scroll_y[which][0]) | (i32::from(self.scroll_y[which][1]) << 8));
        let pal_base_layer = if which == 0 { 0x80usize } else { 0xC0usize };
        let flip = self.flip_screen;
        let vram = &self.bg_vram[which];
        let gfx = &self.tiles_gfx[which];
        let palette = &self.palette;
        let dst = self.fb.rgba_mut();

        for vis_y in 0..SCREEN_H as i32 {
            let screen_y = vis_y + VIS_Y_START as i32;
            let map_y =
                if flip { (511 - screen_y + sy_reg) & 511 } else { (screen_y + sy_reg) & 511 };
            let row = (map_y >> 4) as usize;
            let ty_base = (map_y & 15) as usize;
            let dst_row = (vis_y as usize) * (SCREEN_W as usize);

            for screen_x in 0..SCREEN_W as i32 {
                let map_x =
                    if flip { (511 - screen_x + sx_reg) & 511 } else { (screen_x + sx_reg) & 511 };
                let col = (map_x >> 4) as usize;
                let tx_base = (map_x & 15) as usize;

                let tile_index = ((row & 0x0F) ^ 0x0F)
                    | ((col & 0x0F) << 4)
                    | ((row & 0x10) << 5)
                    | ((col & 0x10) << 6);
                let code_lo = usize::from(vram[tile_index]);
                let color_byte = vram[tile_index + 0x100];
                let code = code_lo + (usize::from(color_byte & 0x03) << 8);
                let color = usize::from((color_byte & 0x30) >> 4);
                // TILE_FLIPXY((color & 0x0c) >> 2): bit 3 flips X, bit 2 flips Y (`firetrap.cpp`).
                let tile_flip_x = (color_byte & 0x08) != 0;
                let tile_flip_y = (color_byte & 0x04) != 0;

                let tx = if tile_flip_x { 15 - tx_base } else { tx_base };
                let ty = if tile_flip_y { 15 - ty_base } else { ty_base };
                let tile_pixels = gfx.tile(code);
                let pen = tile_pixels[ty * 16 + tx];
                if transparent_zero && pen == 0 {
                    continue;
                }
                let rgba = palette.get(pal_base_layer + color * 16 + usize::from(pen));
                let off = (dst_row + screen_x as usize) * 4;
                dst[off..off + 4].copy_from_slice(&rgba);
            }
        }
    }

    fn render_sprites(&mut self) {
        let flip_scr = self.flip_screen;
        for offs in (0..self.spriteram.len()).step_by(4) {
            let mut sy = i32::from(self.spriteram[offs]);
            let attr = self.spriteram[offs + 1];
            let mut sx = i32::from(self.spriteram[offs + 2]);
            let code = usize::from(self.spriteram[offs + 3]) + 4 * usize::from(attr & 0xC0);
            let color = usize::from(((attr & 0x08) >> 2) | (attr & 0x01));
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x02) != 0;
            if flip_scr {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            let pal_base = 0x40 + color * 16;

            if (attr & 0x10) != 0 {
                if flip_scr {
                    sy -= 16;
                }
                let y_even = (if flipy { sy } else { sy + 16 }) - VIS_Y_START as i32;
                let y_odd = (if flipy { sy + 16 } else { sy }) - VIS_Y_START as i32;
                let pix_even = self.sprites_gfx.tile(code & !1);
                let pix_odd = self.sprites_gfx.tile(code | 1);
                for x_draw in [sx, sx - 256] {
                    self.fb.blit_indexed(
                        x_draw,
                        y_even,
                        16,
                        16,
                        pix_even,
                        &self.palette,
                        pal_base,
                        Some(0),
                        flipx,
                        flipy,
                        0,
                    );
                    self.fb.blit_indexed(
                        x_draw,
                        y_odd,
                        16,
                        16,
                        pix_odd,
                        &self.palette,
                        pal_base,
                        Some(0),
                        flipx,
                        flipy,
                        0,
                    );
                }
            } else {
                let y_draw = sy - VIS_Y_START as i32;
                let pix = self.sprites_gfx.tile(code);
                for x_draw in [sx, sx - 256] {
                    self.fb.blit_indexed(
                        x_draw,
                        y_draw,
                        16,
                        16,
                        pix,
                        &self.palette,
                        pal_base,
                        Some(0),
                        flipx,
                        flipy,
                        0,
                    );
                }
            }
        }
    }

    fn render_fg_layer(&mut self) {
        if self.chars_gfx.count == 0 {
            return;
        }
        let flip = self.flip_screen;
        let vram = &self.fg_vram;
        let gfx = &self.chars_gfx;
        let palette = &self.palette;
        let dst = self.fb.rgba_mut();

        for vis_y in 0..SCREEN_H as i32 {
            let screen_y = vis_y + VIS_Y_START as i32;
            let map_y = if flip { 255 - screen_y } else { screen_y };
            let row = (map_y >> 3) as usize;
            let ty = (map_y & 7) as usize;
            let dst_row = (vis_y as usize) * (SCREEN_W as usize);

            for screen_x in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - screen_x } else { screen_x };
                let col = (map_x >> 3) as usize;
                let tx = (map_x & 7) as usize;

                let tile_index = (row ^ 0x1F) + (col << 5);
                let code_lo = usize::from(vram[tile_index]);
                let color_byte = vram[tile_index + 0x400];
                let code = code_lo | (usize::from(color_byte & 0x01) << 8);
                let color = usize::from(color_byte >> 4);
                let pen = gfx.tile(code)[ty * 8 + tx];
                if pen == 0 {
                    continue;
                }
                let rgba = palette.get(color * 4 + usize::from(pen));
                let off = (dst_row + screen_x as usize) * 4;
                dst[off..off + 4].copy_from_slice(&rgba);
            }
        }
    }

    fn render_frame(&mut self) {
        self.render_bg_layer(1, false);
        self.render_bg_layer(0, true);
        self.render_sprites();
        self.render_fg_layer();
    }
}

// ---------------------------------------------------------------------------
// CPU bus adapters
// ---------------------------------------------------------------------------

struct FiretrapMainBus<'a>(&'a mut FiretrapHw);

impl BusZ80 for FiretrapMainBus<'_> {
    #[inline]
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        self.0.last_instr_end_pc = address.wrapping_add(1);
        self.0.main_read(address)
    }

    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
    }

    #[inline]
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    #[inline]
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq
    }
}

struct FiretrapAudioBus<'a>(&'a mut FiretrapHw);

impl Bus6502 for FiretrapAudioBus<'_> {
    #[inline]
    fn read(&mut self, address: u16) -> u8 {
        self.0.audio_read(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8) {
        self.0.audio_write(address, value);
    }

    #[inline]
    fn nmi(&mut self) -> bool {
        self.0.sound_latch_pending
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.0.audio_irq
    }
}

struct FiretrapMcuBus<'a>(&'a mut FiretrapHw);

impl BusMcs51 for FiretrapMcuBus<'_> {
    #[inline]
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        let len = self.0.mcu_rom.len();
        if len == 0 { 0xFF } else { self.0.mcu_rom[usize::from(address) % len] }
    }

    #[inline]
    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            0 => latch & self.0.read_coins_mcu(),
            2 => latch & self.0.maincpu_to_mcu,
            3 => {
                let mut val = latch;
                if self.0.mcu_int0 {
                    val &= !0x04;
                }
                if self.0.mcu_int1 {
                    val &= !0x08;
                }
                val
            }
            _ => latch,
        }
    }

    #[inline]
    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            1 => self.0.mcu_to_maincpu = value,
            3 => {
                if (self.0.mcu_p3 & 0x01) != 0 && (value & 0x01) == 0 {
                    self.0.main_irq = true;
                }
                if (self.0.mcu_p3 & 0x02) != 0 && (value & 0x02) == 0 {
                    self.0.mcu_int0 = false;
                }
                self.0.mcu_p3 = value;
            }
            _ => {}
        }
    }

    #[inline]
    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }

    #[inline]
    fn int1(&mut self, _at: u64) -> bool {
        self.0.mcu_int1
    }
}

// ---------------------------------------------------------------------------
// Complete Fire Trap board driver
// ---------------------------------------------------------------------------

/// Complete Fire Trap arcade board driver.
pub struct FiretrapDriver {
    main_cpu: CpuZ80,
    audio_cpu: Cpu6502,
    mcu_cpu: CpuMcs51,
    hw: FiretrapHw,
    mixer: AudioMixer,
    main_cycle_rem: u64,
    mcu_pixel_accum: u32,
    audio_sample_accum: u64,
}

impl FiretrapDriver {
    /// Creates a new Fire Trap board driver from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let is_bootleg = desc.shortname == "firetrapbl";

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x20000 {
            main_rom.resize(0x20000, 0xFF);
        }
        let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        if audio_rom.len() < 0x10000 {
            audio_rom.resize(0x10000, 0xFF);
        }
        let mcu_rom = if is_bootleg { Vec::new() } else { rom_set.require_region("mcu")?.to_vec() };

        let chars_gfx = decode_chars(rom_set.require_region("chars")?);
        let tiles1_gfx = decode_tiles(rom_set.require_region("tiles1")?);
        let tiles2_gfx = decode_tiles(rom_set.require_region("tiles2")?);
        let sprites_gfx = decode_sprites(rom_set.require_region("sprites")?);

        let prom = rom_set.require_region("proms")?;
        let mut palette = Palette::new(256);
        init_rmc3_palette_from_prom(&mut palette, &prom[..prom.len().min(0x200)]);

        let mut msm = Msm5205::with_variant(ChipVariant::Msm5205);
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_s1_s2(true, false); // S48_4B: 375 kHz / 48 = 7.8125 kHz

        let hw = FiretrapHw {
            desc,
            is_bootleg,
            main_rom,
            audio_rom,
            mcu_rom,
            chars_gfx,
            tiles_gfx: [tiles1_gfx, tiles2_gfx],
            sprites_gfx,
            palette,
            main_ram: vec![0; 0x1000],
            bg_vram: [vec![0; 0x0800], vec![0; 0x0800]],
            fg_vram: vec![0; 0x0800],
            spriteram: vec![0; 0x0180],
            audio_ram: vec![0; 0x0800],
            main_bank: 0,
            audio_bank: 0,
            scroll_x: [[0; 2]; 2],
            scroll_y: [[0; 2]; 2],
            flip_screen: false,
            nmi_enable: false,
            main_nmi_line: false,
            main_irq: false,
            sound_latch: 0,
            sound_latch_pending: false,
            sound_irq_enable: false,
            audio_irq: false,
            adpcm_latch: 0,
            adpcm_toggle: 0,
            mcu_p3: 0,
            maincpu_to_mcu: 0,
            mcu_to_maincpu: 0,
            mcu_int0: false,
            mcu_int1: false,
            mcu_written: false,
            coin_command_pending: 0,
            last_instr_end_pc: 0,
            opl: Opl::ym3526(),
            msm,
            opl_clock_accum: 0,
            msm_clock_accum: 0,
            opl_buf: Vec::with_capacity(1024),
            msm_buf: Vec::with_capacity(1024),
            vblank: false,
            input: FrameInput::default(),
            dsw0_base: 0xDF, // 1C/1C, Upright, Demo Sounds On, Flip Off
            dsw1_base: 0xFF, // Normal, 3 lives, default bonus, Continue Yes, Service Off
            cpu_speed_percent: 100,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };

        let mut drv = Self {
            main_cpu: crate::z80::power_on(),
            audio_cpu: Cpu6502::new(Variant6502::Nmos),
            mcu_cpu: CpuMcs51::new(ModelMcs51::I8751),
            hw,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            main_cycle_rem: 0,
            mcu_pixel_accum: 0,
            audio_sample_accum: 0,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn run_mcu_cycles(&mut self, mcycles: u64) {
        if self.hw.is_bootleg || mcycles == 0 {
            return;
        }
        let target = self.mcu_cpu.cycles().saturating_add(mcycles);
        let mut bus = FiretrapMcuBus(&mut self.hw);
        self.mcu_cpu.run(&mut bus, target);
    }
}

impl ArcadeDriver for FiretrapDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.is_bootleg {
            "Z80 @ 6 MHz + 6502 @ 1.5 MHz + YM3526 + MSM5205 (bootleg)".to_owned()
        } else {
            "Z80 @ 6 MHz + 6502 @ 1.5 MHz + i8751 MCU @ 8 MHz + YM3526 + MSM5205".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.opl_buf.clear();
        self.hw.msm_buf.clear();

        let speed = u64::from(self.hw.cpu_speed_percent);

        for scanline in 0..VTOTAL {
            self.hw.vblank = !(VIS_Y_START..VIS_Y_END).contains(&scanline);

            if scanline == 0 {
                if self.hw.nmi_enable && !self.hw.main_nmi_line {
                    self.hw.main_nmi_line = true;
                    self.main_cpu.nmi();
                }
                if !self.hw.is_bootleg {
                    self.hw.mcu_int1 = true;
                }
            } else if scanline == 1 && !self.hw.is_bootleg {
                self.hw.mcu_int1 = false;
            }

            for _ in 0..SUBSLICES_PER_LINE {
                // Main Z80 slice (scaled by cpu_speed_percent).
                let scaled = u64::from(PIXELS_PER_SUBSLICE) * speed + self.main_cycle_rem;
                let main_budget = scaled / 100;
                self.main_cycle_rem = scaled % 100;
                let main_target = self.main_cpu.cycles().saturating_add(main_budget);

                // MCU M-cycle budget for this sub-slice.
                self.mcu_pixel_accum += PIXELS_PER_SUBSLICE;
                let mut mcu_remaining = u64::from(self.mcu_pixel_accum / PIXELS_PER_MCU_CYCLE);
                self.mcu_pixel_accum %= PIXELS_PER_MCU_CYCLE;

                while self.main_cpu.cycles() < main_target {
                    {
                        let mut bus = FiretrapMainBus(&mut self.hw);
                        self.main_cpu.step(&mut bus);
                    }
                    if self.hw.mcu_written {
                        self.hw.mcu_written = false;
                        // Give the i8751 immediate visibility of INT0 on writes to 0xF005.
                        if mcu_remaining > 0 {
                            self.run_mcu_cycles(mcu_remaining);
                            mcu_remaining = 0;
                        }
                    }
                }

                if mcu_remaining > 0 {
                    self.run_mcu_cycles(mcu_remaining);
                }

                // Audio 6502 slice (1.5 MHz -> 12 cycles per 48-pixel sub-slice).
                let audio_target =
                    self.audio_cpu.cycles().saturating_add(AUDIO_CYCLES_PER_SUBSLICE);
                {
                    let mut bus = FiretrapAudioBus(&mut self.hw);
                    while self.audio_cpu.cycles() < audio_target {
                        self.audio_cpu.step(&mut bus);
                    }
                }

                // Sound chips (YM3526 + MSM5205).
                self.hw.step_sound_subslice(render_audio);
            }
        }

        // Mix audio to 44.1 kHz stereo output.
        self.audio_sample_accum +=
            u64::from(DEFAULT_SAMPLE_RATE) * u64::from(HTOTAL) * u64::from(VTOTAL);
        let out_frames = (self.audio_sample_accum / PIXEL_CLOCK_HZ) as usize;
        self.audio_sample_accum %= PIXEL_CLOCK_HZ;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            // YM3526 weight 1.0, MSM5205 weight 0.30 (matching MAME route gains with headroom).
            self.mixer.mix_resampled_mono(&self.hw.opl_buf, route(1.0, OPL));
            self.mixer.mix_resampled_mono(&self.hw.msm_buf, route(0.30, MSM5205));
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.hw.render_frame();
        }
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.bg_vram[0].fill(0);
        self.hw.bg_vram[1].fill(0);
        self.hw.fg_vram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.main_bank = 0;
        self.hw.audio_bank = 0;
        self.hw.scroll_x = [[0; 2]; 2];
        self.hw.scroll_y = [[0; 2]; 2];
        self.hw.flip_screen = false;
        self.hw.nmi_enable = false;
        self.hw.main_nmi_line = false;
        self.hw.main_irq = false;
        self.hw.sound_latch = 0;
        self.hw.sound_latch_pending = false;
        self.hw.sound_irq_enable = false;
        self.hw.audio_irq = false;
        self.hw.adpcm_latch = 0;
        self.hw.adpcm_toggle = 0;
        self.hw.mcu_p3 = 0;
        self.hw.maincpu_to_mcu = 0;
        self.hw.mcu_to_maincpu = 0;
        self.hw.mcu_int0 = false;
        self.hw.mcu_int1 = false;
        self.hw.mcu_written = false;
        self.hw.coin_command_pending = 0;
        self.hw.last_instr_end_pc = 0;
        self.hw.opl.reset();
        self.hw.msm.set_reset(false);
        self.hw.msm.reset();
        self.hw.opl_clock_accum = 0;
        self.hw.msm_clock_accum = 0;
        self.hw.opl_buf.clear();
        self.hw.msm_buf.clear();
        self.hw.vblank = false;
        self.hw.fb.clear([0, 0, 0, 0xFF]);

        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.mcu_cpu.reset();
        self.mixer.reset();
        self.main_cycle_rem = 0;
        self.mcu_pixel_accum = 0;
        self.audio_sample_accum = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.hw.fb.width(),
            height: self.hw.fb.height(),
            rgba: self.hw.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        let dsw0 = if config.dip_a != 0 { config.dip_a } else { 0xDF };
        let mut dsw1 = if config.dip_b != 0 { config.dip_b } else { 0xFF };
        if config.dip_b == 0 {
            let diff_bits = match config.difficulty {
                Difficulty::Default | Difficulty::Normal => 0x03,
                Difficulty::Easiest | Difficulty::Easy => 0x02,
                Difficulty::Hard => 0x01,
                Difficulty::Hardest => 0x00,
            };
            dsw1 = (dsw1 & !0x03) | diff_bits;
        }
        self.hw.dsw0_base = dsw0;
        self.hw.dsw1_base = dsw1;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FTRP", 2, |io, ver| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu_cpu.state(io);
            self.hw.opl.state(io);
            self.hw.msm.state(io);
            self.mixer.state(io);
            self.hw.main_ram.state(io);
            self.hw.bg_vram[0].state(io);
            self.hw.bg_vram[1].state(io);
            self.hw.fg_vram.state(io);
            self.hw.spriteram.state(io);
            self.hw.audio_ram.state(io);
            self.hw.main_bank.state(io);
            self.hw.audio_bank.state(io);
            self.hw.scroll_x.state(io);
            self.hw.scroll_y.state(io);
            self.hw.flip_screen.state(io);
            self.hw.nmi_enable.state(io);
            self.hw.main_nmi_line.state(io);
            self.hw.main_irq.state(io);
            self.hw.sound_latch.state(io);
            self.hw.sound_latch_pending.state(io);
            self.hw.sound_irq_enable.state(io);
            self.hw.audio_irq.state(io);
            self.hw.adpcm_latch.state(io);
            self.hw.adpcm_toggle.state(io);
            self.hw.mcu_p3.state(io);
            self.hw.maincpu_to_mcu.state(io);
            self.hw.mcu_to_maincpu.state(io);
            self.hw.mcu_int0.state(io);
            self.hw.mcu_int1.state(io);
            self.hw.mcu_written.state(io);
            self.hw.coin_command_pending.state(io);
            self.hw.last_instr_end_pc.state(io);
            self.hw.opl_clock_accum.state(io);
            if ver >= 2 {
                self.hw.msm_clock_accum.state(io);
            }
            self.hw.vblank.state(io);
            self.main_cycle_rem.state(io);
            self.mcu_pixel_accum.state(io);
            self.audio_sample_accum.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Constructs a Fire Trap board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(FiretrapDriver::new(rom_set, config)?))
}
