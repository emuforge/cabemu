//! Data East Break Thru / Darwin 4078 (`brkthru`, `darwin`) arcade board family driver.
//!
//! Hardware overview derived from audited MAME `mame0289` (`src/mame/dataeast/brkthru.cpp`,
//! `BSD-3-Clause`, copyright Phil Stroffolino):
//! - Main CPU: Motorola MC6809E @ 1.500 MHz E-clock (`12 MHz / 8`), banked 8 KiB window at
//!   `$2000..=$3FFF` (8 banks), VBlank NMI (gated by `int_enable` bit 1), coin/service IRQ
//!   (gated and cleared by `int_enable` bit 0).
//! - Audio CPU: Motorola MC6809 @ 1.500 MHz E-clock (`12 MHz / 2 / 4`), soundlatch NMI,
//!   YM3526 timer IRQ.
//! - Audio chips: Yamaha YM2203 (OPN) @ 1.500 MHz (`12 MHz / 8`) + Yamaha YM3526 (OPL)
//!   @ 3.000 MHz (`12 MHz / 4`), mixed mono via native-rate resampling.
//! - Video: 256x240 visible (`0..256`, `8..248` of 384x272 @ 57.445 Hz), 256-entry DECO RM-C3
//!   resistor-weighted color PROM palette, 32x16 column-major 16x16x3bpp scrolling background
//!   tilemap, 64 16x16x3bpp sprites with double-height and BG priority mask, and 32x32 8x8x3bpp
//!   foreground text tilemap.
//! - `darwin` (`Darwin 4078`): vertical (`ROT270`) PCB with low-8K memory map XORed by `0x1000`.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoScreen, DecodedGfx, init_rmc3_palette_from_prom};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Break Thru / Darwin 4078 hardware.
pub const DRIVER_ID: &str = "deco_brkthru";

/// Static driver factory registered in `cab-drivers`.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Break Thru / Darwin 4078",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y0: i32 = 8;
const TOTAL_SCANLINES: usize = 272;
const VBLANK_START_LINE: usize = 248;
const PIXEL_CLK_HZ: f64 = 6_000_000.0;
const REFRESH_HZ: f64 = PIXEL_CLK_HZ / (384.0 * 272.0); // 57.44485294117647 Hz
const MAIN_E_HZ: u64 = 1_500_000;
const AUDIO_E_HZ: u64 = 1_500_000;
const YM1_CLK_HZ: u64 = 1_500_000;
const YM2_CLK_HZ: u64 = 3_000_000;

const BRKTHRU_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const DARWIN_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// ---------------------------------------------------------------------------
// ROM Set Descriptors (6 sets: brkthru, brkthruu, brkthruj, brkthrut, forcebrk, darwin)
// ---------------------------------------------------------------------------
// Note: Background tile ROMs (`7`, `6`, `8`) are loaded contiguously into a 0x18000 raw region
// and unpacked at driver init to match MAME's exact ROM_CONTINUE scatter layout (0x20000 bytes).

static BRKTHRU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "1.f9",
        size: 0x4000,
        crc32: 0x0f21_b4c5,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.f11",
        size: 0x8000,
        crc32: 0x51c7_c378,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.f14",
        size: 0x8000,
        crc32: 0x2094_84c2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.f12",
        size: 0x8000,
        crc32: 0x2f2c_40c2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRU_CHARS: &[RomEntry] = &[RomEntry {
    name: "12.bin",
    size: 0x2000,
    crc32: 0x58c0_b29b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static BRKTHRU_TILES: &[RomEntry] = &[
    RomEntry {
        name: "7.b6",
        size: 0x8000,
        crc32: 0x920c_c56a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.b4",
        size: 0x8000,
        crc32: 0xfd3c_ee40,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.b7",
        size: 0x8000,
        crc32: 0xf67e_e64e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRU_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "9.bin",
        size: 0x8000,
        crc32: 0xf54e_50a7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bin",
        size: 0x8000,
        crc32: 0xfd15_6945,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x8000,
        crc32: 0xc152_a99b,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRU_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "13.bin",
        size: 0x0100,
        crc32: 0xaae4_4269,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.bin",
        size: 0x0100,
        crc32: 0xf2d4_822a,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];
static BRKTHRU_AUDIO: &[RomEntry] = &[RomEntry {
    name: "5.d6",
    size: 0x8000,
    crc32: 0xc309_435f,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static BRKTHRU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: BRKTHRU_MAIN },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0x00, entries: BRKTHRU_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: BRKTHRU_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BRKTHRU_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: BRKTHRU_PROMS },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BRKTHRU_AUDIO,
    },
];
static BRKTHRU_DESC: RomSetDesc = RomSetDesc {
    shortname: "brkthru",
    parent: None,
    bios: None,
    description: "Break Thru (World)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BRKTHRU_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BRKTHRU_REGIONS,
};

static BRKTHRUU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "brkthru.1",
        size: 0x4000,
        crc32: 0xcfb4_265f,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.2",
        size: 0x8000,
        crc32: 0xfa82_46d9,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.4",
        size: 0x8000,
        crc32: 0x8cab_f252,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.3",
        size: 0x8000,
        crc32: 0x2f2c_40c2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUU_CHARS: &[RomEntry] = &[RomEntry {
    name: "brkthru.12",
    size: 0x2000,
    crc32: 0x58c0_b29b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static BRKTHRUU_TILES: &[RomEntry] = &[
    RomEntry {
        name: "brkthru.7",
        size: 0x8000,
        crc32: 0x920c_c56a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.6",
        size: 0x8000,
        crc32: 0xfd3c_ee40,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.8",
        size: 0x8000,
        crc32: 0xf67e_e64e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUU_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "brkthru.9",
        size: 0x8000,
        crc32: 0xf54e_50a7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.10",
        size: 0x8000,
        crc32: 0xfd15_6945,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.11",
        size: 0x8000,
        crc32: 0xc152_a99b,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUU_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "brkthru.13",
        size: 0x0100,
        crc32: 0xaae4_4269,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.14",
        size: 0x0100,
        crc32: 0xf2d4_822a,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUU_AUDIO: &[RomEntry] = &[RomEntry {
    name: "brkthru.5",
    size: 0x8000,
    crc32: 0xc309_435f,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static BRKTHRUU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: BRKTHRUU_MAIN },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0x00, entries: BRKTHRUU_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: BRKTHRUU_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BRKTHRUU_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: BRKTHRUU_PROMS },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BRKTHRUU_AUDIO,
    },
];
static BRKTHRUU_DESC: RomSetDesc = RomSetDesc {
    shortname: "brkthruu",
    parent: Some("brkthru"),
    bios: None,
    description: "Break Thru (US)",
    year: "1986",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: BRKTHRU_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BRKTHRUU_REGIONS,
};

static BRKTHRUJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "1",
        size: 0x4000,
        crc32: 0x09bd_60ee,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2",
        size: 0x8000,
        crc32: 0xf2b2_cd1c,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4",
        size: 0x8000,
        crc32: 0xb42b_3359,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.3",
        size: 0x8000,
        crc32: 0x2f2c_40c2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUJ_CHARS: &[RomEntry] = &[RomEntry {
    name: "12",
    size: 0x2000,
    crc32: 0x3d9a_7003,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static BRKTHRUJ_TILES: &[RomEntry] = &[
    RomEntry {
        name: "brkthru.7",
        size: 0x8000,
        crc32: 0x920c_c56a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6",
        size: 0x8000,
        crc32: 0xcb47_b395,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8",
        size: 0x8000,
        crc32: 0x5e5a_2cd7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: BRKTHRUJ_MAIN },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0x00, entries: BRKTHRUJ_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: BRKTHRUJ_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BRKTHRUU_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: BRKTHRUU_PROMS },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BRKTHRUU_AUDIO,
    },
];
static BRKTHRUJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "brkthruj",
    parent: Some("brkthru"),
    bios: None,
    description: "Kyoukou Toppa (Japan)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BRKTHRU_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BRKTHRUJ_REGIONS,
};

static BRKTHRUT_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "5_de-0230-2_27128.f9",
        size: 0x4000,
        crc32: 0x158e_660a,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6_de-0230-2_27256.f11",
        size: 0x8000,
        crc32: 0x62db_e49e,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_de-0230-2_27256.f13",
        size: 0x8000,
        crc32: 0x8cab_f252,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7_de-0230-2_27256.f12",
        size: 0x8000,
        crc32: 0x2f2c_40c2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUT_CHARS: &[RomEntry] = &[RomEntry {
    name: "9_de-0231-2_2764.c8",
    size: 0x2000,
    crc32: 0x58c0_b29b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static BRKTHRUT_TILES: &[RomEntry] = &[
    RomEntry {
        name: "2_de-0230-2_27256.a6",
        size: 0x8000,
        crc32: 0x920c_c56a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1_de-0230-2_27256.a5",
        size: 0x8000,
        crc32: 0xfd3c_ee40,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3_de-0230-2_27256.a8",
        size: 0x8000,
        crc32: 0xf67e_e64e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUT_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "10_de-0231-2_27156.h2",
        size: 0x8000,
        crc32: 0xf54e_50a7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11_de-0231-2_27156.h4",
        size: 0x8000,
        crc32: 0xfd15_6945,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12_de-0231-2_27156.h5",
        size: 0x8000,
        crc32: 0xc152_a99b,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
// Tecfri PCB uses a 512-byte 82S147 (`6309.c2`) loaded contiguously and unpacked at init.
static BRKTHRUT_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "6309.c2",
        size: 0x0200,
        crc32: 0xcd97_09be,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301.c1",
        size: 0x0100,
        crc32: 0xf2d4_822a,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];
static BRKTHRUT_AUDIO: &[RomEntry] = &[RomEntry {
    name: "4_de-0230-2_27256.d6",
    size: 0x8000,
    crc32: 0xc309_435f,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static BRKTHRUT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: BRKTHRUT_MAIN },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0x00, entries: BRKTHRUT_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: BRKTHRUT_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BRKTHRUT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00300, fill_byte: 0x00, entries: BRKTHRUT_PROMS },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BRKTHRUT_AUDIO,
    },
];
static BRKTHRUT_DESC: RomSetDesc = RomSetDesc {
    shortname: "brkthrut",
    parent: Some("brkthru"),
    bios: None,
    description: "Break Thru (Tecfri license)",
    year: "1986",
    manufacturer: "Data East Corporation (Tecfri license)",
    driver_id: DRIVER_ID,
    screen: BRKTHRU_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BRKTHRUT_REGIONS,
};

static FORCEBRK_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "1",
        size: 0x4000,
        crc32: 0x09bd_60ee,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2",
        size: 0x8000,
        crc32: 0xf2b2_cd1c,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "forcebrk4",
        size: 0x8000,
        crc32: 0xb483_8c19,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brkthru.3",
        size: 0x8000,
        crc32: 0x2f2c_40c2,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static FORCEBRK_TILES: &[RomEntry] = &[
    RomEntry {
        name: "brkthru.7",
        size: 0x8000,
        crc32: 0x920c_c56a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "forcebrk6",
        size: 0x8000,
        crc32: 0x08bc_a16a,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "forcebrk8",
        size: 0x8000,
        crc32: 0xa3a1_131e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static FORCEBRK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: FORCEBRK_MAIN },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0x00, entries: BRKTHRUJ_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: FORCEBRK_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BRKTHRUU_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: BRKTHRUU_PROMS },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BRKTHRUU_AUDIO,
    },
];
static FORCEBRK_DESC: RomSetDesc = RomSetDesc {
    shortname: "forcebrk",
    parent: Some("brkthru"),
    bios: None,
    description: "Force Break (bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: BRKTHRU_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FORCEBRK_REGIONS,
};

static DARWIN_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "darw_04.rom",
        size: 0x4000,
        crc32: 0x0eab_f21c,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "darw_05.rom",
        size: 0x8000,
        crc32: 0xe771_f864,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "darw_07.rom",
        size: 0x8000,
        crc32: 0x97ac_052c,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "darw_06.rom",
        size: 0x8000,
        crc32: 0x2a9f_b208,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static DARWIN_CHARS: &[RomEntry] = &[RomEntry {
    name: "darw_09.rom",
    size: 0x2000,
    crc32: 0x067b_4cf5,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static DARWIN_TILES: &[RomEntry] = &[
    RomEntry {
        name: "darw_03.rom",
        size: 0x8000,
        crc32: 0x57d0_350d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "darw_02.rom",
        size: 0x8000,
        crc32: 0x559a_71ab,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "darw_01.rom",
        size: 0x8000,
        crc32: 0x15a1_6973,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static DARWIN_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "darw_10.rom",
        size: 0x8000,
        crc32: 0x487a_014c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "darw_11.rom",
        size: 0x8000,
        crc32: 0x548c_e2d1,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "darw_12.rom",
        size: 0x8000,
        crc32: 0xfaba_5fef,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static DARWIN_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "df.12",
        size: 0x0100,
        crc32: 0x89b9_52ef,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "df.13",
        size: 0x0100,
        crc32: 0xd595_e91d,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];
static DARWIN_AUDIO: &[RomEntry] = &[RomEntry {
    name: "darw_08.rom",
    size: 0x8000,
    crc32: 0x6b58_0d58,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static DARWIN_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "1-pal16r4pc.bin",
        size: 0x0104,
        crc32: 0xc859_298c,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "2-pal16r4pc.bin",
        size: 0x0104,
        crc32: 0x2266_29c3,
        offset: 0x0200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "3-pal16r4pc.bin",
        size: 0x0104,
        crc32: 0xb3e9_80a0,
        offset: 0x0400,
        flags: RomFlags::OPTIONAL,
    },
];
static DARWIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x20000, fill_byte: 0xFF, entries: DARWIN_MAIN },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0x00, entries: DARWIN_CHARS },
    RomRegionDesc { name: "tiles", total_size: 0x18000, fill_byte: 0x00, entries: DARWIN_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: DARWIN_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00200, fill_byte: 0x00, entries: DARWIN_PROMS },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: DARWIN_AUDIO },
    RomRegionDesc { name: "plds", total_size: 0x00600, fill_byte: 0xFF, entries: DARWIN_PLDS },
];
static DARWIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "darwin",
    parent: None,
    bios: None,
    description: "Darwin 4078 (Japan)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DARWIN_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DARWIN_REGIONS,
};

/// All static ROM set descriptors for the `brkthru` / `darwin` board family.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&BRKTHRU_DESC, &BRKTHRUU_DESC, &BRKTHRUJ_DESC, &BRKTHRUT_DESC, &FORCEBRK_DESC, &DARWIN_DESC];

// ---------------------------------------------------------------------------
// Graphics & ROM Unpacking Helpers
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn decode_gfx_count(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    let planes = plane_offsets.len();
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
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

/// Unpacks the three contiguous 32 KiB background tile ROMs (`7`, `6`, `8`) into MAME's
/// 128 KiB scatter layout matching `brkthru.cpp` `ROM_CONTINUE` blocks.
fn unpack_brkthru_tiles(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x20000];
    if raw.len() < 0x18000 {
        return out;
    }
    // ROM 7 (0x00000..0x08000) -> 0x00000 (0x4000) + 0x08000 (0x4000)
    out[0x00000..0x04000].copy_from_slice(&raw[0x00000..0x04000]);
    out[0x08000..0x0C000].copy_from_slice(&raw[0x04000..0x08000]);
    // ROM 6 (0x08000..0x10000) -> 0x10000 (0x4000) + 0x18000 (0x4000)
    out[0x10000..0x14000].copy_from_slice(&raw[0x08000..0x0C000]);
    out[0x18000..0x1C000].copy_from_slice(&raw[0x0C000..0x10000]);
    // ROM 8 (0x10000..0x18000) -> 8 chunks of 0x1000 scattered to plane 3 slots
    const DESTS: [usize; 8] =
        [0x04000, 0x06000, 0x0C000, 0x0E000, 0x14000, 0x16000, 0x1C000, 0x1E000];
    for (i, &dst) in DESTS.iter().enumerate() {
        let src = 0x10000 + i * 0x1000;
        out[dst..dst + 0x1000].copy_from_slice(&raw[src..src + 0x1000]);
    }
    out
}

/// Unpacks `brkthrut`'s 512-byte 82S147 R/G PROM + 256-byte B PROM into standard 0x200 layout.
fn unpack_brkthru_proms(shortname: &str, raw: &[u8]) -> Vec<u8> {
    if shortname == "brkthrut" && raw.len() >= 0x300 {
        let mut out = vec![0u8; 0x300];
        for k in 0..8usize {
            let src = k * 0x40;
            let dst = k * 0x20;
            out[dst..dst + 0x40].copy_from_slice(&raw[src..src + 0x40]);
        }
        out[0x100..0x200].copy_from_slice(&raw[0x200..0x300]);
        out.truncate(0x200);
        out
    } else {
        raw.to_vec()
    }
}

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    let planes = [512 * 8 * 8 + 4, 0, 4];
    let xoff = [256 * 8 * 8, 256 * 8 * 8 + 1, 256 * 8 * 8 + 2, 256 * 8 * 8 + 3, 0, 1, 2, 3];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_count(rom, 8, 8, 256, &planes, &xoff, &yoff, 8 * 8)
}

fn decode_bg_banks(unpacked_tiles: &[u8]) -> Vec<DecodedGfx> {
    let xoff = [
        0,
        1,
        2,
        3,
        1024 * 64,
        1024 * 64 + 1,
        1024 * 64 + 2,
        1024 * 64 + 3,
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 1024 * 64,
        16 * 8 + 1024 * 64 + 1,
        16 * 8 + 1024 * 64 + 2,
        16 * 8 + 1024 * 64 + 3,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let planes1 = [0x4000 * 8 + 4, 0, 4];
    let planes2 = [0x3000 * 8, 0, 4];
    const BASES: [(usize, bool); 8] = [
        (0x00000, true),
        (0x01000, false),
        (0x08000, true),
        (0x09000, false),
        (0x10000, true),
        (0x11000, false),
        (0x18000, true),
        (0x19000, false),
    ];
    BASES
        .iter()
        .map(|&(base, is_layout1)| {
            let slice = unpacked_tiles.get(base..).unwrap_or(&[]);
            let planes = if is_layout1 { &planes1 } else { &planes2 };
            decode_gfx_count(slice, 16, 16, 128, planes, &xoff, &yoff, 32 * 8)
        })
        .collect()
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let planes = [2 * 1024 * 32 * 8, 1024 * 32 * 8, 0];
    let xoff = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_count(rom, 16, 16, 1024, &planes, &xoff, &yoff, 32 * 8)
}

#[inline]
fn pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8192;
    if lx < -DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx > DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly > DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly < -DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    bits
}

#[inline]
fn scale_cycles(base: u64, pct: u32) -> u64 {
    ((base * u64::from(pct.clamp(25, 400))) / 100).max(1)
}

#[inline]
fn frame_audio_samples(sample_rate: u32, refresh_hz: f64, frac_num: &mut u64) -> usize {
    let denom = (refresh_hz * 1_000_000.0).round().max(1.0) as u64;
    let total = u64::from(sample_rate) * 1_000_000 + *frac_num;
    let count = total / denom;
    *frac_num = total % denom;
    count as usize
}

// ---------------------------------------------------------------------------
// Hardware State & Bus Adapters
// ---------------------------------------------------------------------------

struct BrkthruHw {
    desc: &'static RomSetDesc,
    is_darwin: bool,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    chars: DecodedGfx,
    bg_banks: Vec<DecodedGfx>,
    sprites: DecodedGfx,
    palette: Palette,

    fg_videoram: [u8; 0x400],
    work_ram_lo: [u8; 0x800],
    bg_videoram: [u8; 0x400],
    spriteram: [u8; 0x100],
    work_ram_hi: [u8; 0x700],
    audio_ram: [u8; 0x2000],

    main_bank: u8,
    bg_scroll: u16,
    bg_base_color: u8,
    flip_screen: bool,
    int_enable: u8,
    main_irq: bool,
    sound_latch: u8,
    sound_nmi_pending: bool,
    vblank: bool,
    prev_coin_mask: u8,

    ym1: Ym2203,
    ym2: Opl,
    ym1_clk_acc: u64,
    ym2_clk_acc: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    mixer: AudioMixer,
    audio_frac: u64,

    input: FrameInput,
    dsw1_base: u8,
    dsw2_base: u8,
    cpu_speed_percent: u32,
    screen: DecoScreen,
}

impl BrkthruHw {
    fn read_p1(&self) -> u8 {
        let p1 = pad_with_stick(&self.input, 0);
        let p2 = self.input.pads[1].0;
        let mut v = 0xFFu8;
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x01;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x02;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x04;
        }
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x08;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v &= !0x10;
        }
        if (p1 & ArcadePad::RIGHT) != 0 {
            v &= !0x20;
        }
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x40;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_p2(&self) -> u8 {
        let p2 = pad_with_stick(&self.input, 1);
        let mut v = 0xFFu8;
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x01;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x02;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x04;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x08;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x10;
        }
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x20;
        }
        // Bit 7 active-low VBlank
        if self.vblank {
            v &= !0x80;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw1_base }
    }

    fn current_coin_mask(&self) -> u8 {
        let p1 = self.input.pads[0].0;
        let p2 = self.input.pads[1].0;
        let mut m = 0u8;
        if (p1 & ArcadePad::COIN) != 0 {
            m |= 0x20;
        }
        if (p2 & ArcadePad::COIN) != 0 {
            m |= 0x40;
        }
        if (p1 & ArcadePad::SERVICE) != 0 {
            m |= 0x80;
        }
        m
    }

    fn read_dsw2_coin(&self) -> u8 {
        let mut base = if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw2_base };
        if !self.is_darwin
            && self.desc.shortname != "brkthruu"
            && self.desc.shortname != "brkthrut"
            && (self.input.service_active || self.input.pads[0].has(ArcadePad::TEST))
        {
            base &= !0x10;
        }
        let coins = self.current_coin_mask();
        (base & 0x1F) | (0xE0 & !coins)
    }

    fn io_read(&self, reg: u16) -> u8 {
        match reg & 3 {
            0 => self.read_p1(),
            1 => self.read_p2(),
            2 => self.read_dsw1(),
            _ => self.read_dsw2_coin(),
        }
    }

    fn io_write(&mut self, reg: u16, val: u8) {
        match reg & 3 {
            0 => {
                // bgscroll low 8 bits
                self.bg_scroll = (self.bg_scroll & 0x100) | u16::from(val);
            }
            1 => {
                // control_w
                self.main_bank = val & 0x07;
                self.bg_base_color = (val & 0x38) >> 2;
                self.flip_screen = (val & 0x40) != 0;
                self.bg_scroll = (self.bg_scroll & 0xFF) | (u16::from(val & 0x80) << 1);
            }
            2 => {
                // soundlatch write -> assert audio CPU NMI
                self.sound_latch = val;
                self.sound_nmi_pending = true;
            }
            _ => {
                // int_enable_w: bit 0 = IRQ disable/clear, bit 1 = NMI enable
                self.int_enable = val;
                if (val & 0x01) != 0 {
                    self.main_irq = false;
                }
            }
        }
    }

    fn main_read(&self, addr: u16) -> u8 {
        if addr >= 0x4000 {
            return self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF);
        }
        if addr >= 0x2000 {
            let off =
                0x10000 + usize::from(self.main_bank & 0x07) * 0x2000 + usize::from(addr - 0x2000);
            return self.main_rom.get(off).copied().unwrap_or(0xFF);
        }
        let eff = if self.is_darwin { addr ^ 0x1000 } else { addr };
        match eff {
            0x0000..=0x03FF => self.fg_videoram[usize::from(eff)],
            0x0400..=0x0BFF => self.work_ram_lo[usize::from(eff - 0x0400)],
            0x0C00..=0x0FFF => self.bg_videoram[usize::from(eff - 0x0C00)],
            0x1000..=0x10FF => self.spriteram[usize::from(eff - 0x1000)],
            0x1100..=0x17FF => {
                if self.is_darwin {
                    0xFF
                } else {
                    self.work_ram_hi[usize::from(eff - 0x1100)]
                }
            }
            0x1800..=0x1803 => self.io_read(eff),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        if addr >= 0x2000 {
            return;
        }
        let eff = if self.is_darwin { addr ^ 0x1000 } else { addr };
        match eff {
            0x0000..=0x03FF => self.fg_videoram[usize::from(eff)] = val,
            0x0400..=0x0BFF => self.work_ram_lo[usize::from(eff - 0x0400)] = val,
            0x0C00..=0x0FFF => self.bg_videoram[usize::from(eff - 0x0C00)] = val,
            0x1000..=0x10FF => self.spriteram[usize::from(eff - 0x1000)] = val,
            0x1100..=0x17FF => {
                if !self.is_darwin {
                    self.work_ram_hi[usize::from(eff - 0x1100)] = val;
                }
            }
            0x1800..=0x1803 => self.io_write(eff, val),
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.audio_ram[usize::from(addr)],
            0x4000 => {
                self.sound_nmi_pending = false;
                self.sound_latch
            }
            0x6000..=0x6001 => self.ym1.read_port((addr & 1) as u8),
            0x8000..=0xFFFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.audio_ram[usize::from(addr)] = val,
            0x2000..=0x2001 => self.ym2.write_port((addr & 1) as u8, val),
            0x6000..=0x6001 => self.ym1.write_port((addr & 1) as u8, val),
            _ => {}
        }
    }

    fn step_sound_chips(&mut self, ym1_clks: u64, ym2_clks: u64, render_audio: bool) {
        self.ym1_clk_acc += ym1_clks;
        loop {
            let cps = u64::from(self.ym1.clocks_per_sample());
            if self.ym1_clk_acc < cps {
                break;
            }
            self.ym1_clk_acc -= cps;
            if render_audio {
                let (fm, ssg) = self.ym1.step_sample_parts();
                // Match MAME routing: SSG ~0.10 per channel (0.30 total), FM ~0.50
                let mixed =
                    ((i32::from(fm) * 180 + i32::from(ssg) * 110) >> 8).clamp(-32768, 32767) as i16;
                self.ym1_buf.push(mixed);
            } else {
                self.ym1.step_timers_only(1);
            }
        }

        self.ym2_clk_acc += ym2_clks;
        let opl_cps = u64::from(self.ym2.clocks_per_sample());
        while self.ym2_clk_acc >= opl_cps {
            self.ym2_clk_acc -= opl_cps;
            if render_audio {
                self.ym2_buf.push(self.ym2.step_sample());
            } else {
                self.ym2.step_timers_only(1);
            }
        }
    }

    fn render_frame(&mut self) {
        self.screen.clear([0, 0, 0, 0xFF]);
        let flip = self.flip_screen;
        let bg_scroll = i32::from(self.bg_scroll & 0x1FF);

        // 1. Background tilemap (32x16 16x16 tiles = 512x256, TILEMAP_SCAN_COLS)
        // Pen 0 writes priority 1; pens 1..7 write priority 2 (masks low-priority sprites).
        for sy in 0..SCREEN_H as i32 {
            let crt_y = sy + VIS_Y0;
            let map_y = if flip { 255 - crt_y } else { crt_y } as usize;
            let row = (map_y >> 4) & 0x0F;
            let py = map_y & 0x0F;

            for sx in 0..SCREEN_W as i32 {
                let eff_x = if flip {
                    (511 - (sx + bg_scroll)).rem_euclid(512) as usize
                } else {
                    (sx + bg_scroll).rem_euclid(512) as usize
                };
                let col = (eff_x >> 4) & 0x1F;
                let px = eff_x & 0x0F;

                // TILEMAP_SCAN_COLS for 32x16: tile_index = row + col * 16
                let ti = row + (col << 4);
                let lo = self.bg_videoram[ti * 2];
                let hi = self.bg_videoram[ti * 2 + 1];
                let code = (usize::from(lo) | (usize::from(hi) << 8)) & 0x3FF;
                let bank = (code >> 7) & 7;
                let tile_idx = code & 0x7F;
                let color = usize::from(self.bg_base_color + ((hi >> 2) & 1));
                let tile = self.bg_banks[bank].tile(tile_idx);
                let pen = tile[py * 16 + px];
                let pal_idx = 0x80 + ((color & 0x0F) << 3) + usize::from(pen);
                let prio = if pen == 0 { 1 } else { 2 };
                self.screen.set_pixel_with_prio(
                    sx as u32,
                    sy as u32,
                    self.palette.get(pal_idx),
                    prio,
                    0,
                );
            }
        }

        // 2. Sprites (64 entries, drawn backwards 0xFC..=0x00 step 4)
        for offs in (0..0x100usize).step_by(4).rev() {
            let b0 = self.spriteram[offs];
            if (b0 & 0x01) == 0 {
                continue;
            }
            let behind_bg = (b0 & 0x08) == 0;
            let mut sx = 240 - i32::from(self.spriteram[offs + 3]);
            if sx < -7 {
                sx += 256;
            }
            let mut sy = 240 - i32::from(self.spriteram[offs + 2]);
            let code = usize::from(self.spriteram[offs + 1]) + 128 * usize::from(b0 & 0x06);
            let color = usize::from((b0 & 0xE0) >> 5);
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
            }
            if (b0 & 0x10) != 0 {
                let sy_top = if flip { sy + 16 } else { sy - 16 };
                self.blit_sprite(code & !1, color, flip, flip, sx, sy_top, behind_bg);
                self.blit_sprite(code | 1, color, flip, flip, sx, sy, behind_bg);
                self.blit_sprite(code & !1, color, flip, flip, sx, sy_top + 256, behind_bg);
                self.blit_sprite(code | 1, color, flip, flip, sx, sy + 256, behind_bg);
            } else {
                self.blit_sprite(code, color, flip, flip, sx, sy, behind_bg);
                self.blit_sprite(code, color, flip, flip, sx, sy + 256, behind_bg);
            }
        }

        // 3. Foreground text layer (32x32 8x8 tiles, TILEMAP_SCAN_ROWS, colors 0x00..0x07)
        for sy in 0..SCREEN_H as i32 {
            let crt_y = sy + VIS_Y0;
            let map_y = if flip { 255 - crt_y } else { crt_y } as usize;
            let row = (map_y >> 3) & 0x1F;
            let py = map_y & 7;
            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - sx } else { sx } as usize;
                let col = (map_x >> 3) & 0x1F;
                let px = map_x & 7;
                let code = usize::from(self.fg_videoram[row * 32 + col]);
                let pen = self.chars.tile(code)[py * 8 + px];
                if pen != 0 {
                    self.screen.set_pixel(sx as u32, sy as u32, self.palette.get(usize::from(pen)));
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite(
        &mut self,
        code: usize,
        color: usize,
        fx: bool,
        fy: bool,
        sx: i32,
        sy: i32,
        behind_bg: bool,
    ) {
        let tile = self.sprites.tile(code);
        if tile.is_empty() {
            return;
        }
        let pal_base = 0x40 + ((color & 7) << 3);
        for py in 0..16i32 {
            let screen_y = sy + py - VIS_Y0;
            if !(0..SCREEN_H as i32).contains(&screen_y) {
                continue;
            }
            let src_y = if fy { (15 - py) as usize } else { py as usize };
            let src_row = src_y * 16;
            for px in 0..16i32 {
                let screen_x = sx + px;
                if !(0..SCREEN_W as i32).contains(&screen_x) {
                    continue;
                }
                let src_x = if fx { (15 - px) as usize } else { px as usize };
                let pen = tile[src_row + src_x];
                if pen == 0 {
                    continue;
                }
                if behind_bg && self.screen.priority_at(screen_x as u32, screen_y as u32) >= 2 {
                    continue;
                }
                self.screen.set_pixel(
                    screen_x as u32,
                    screen_y as u32,
                    self.palette.get(pal_base + usize::from(pen)),
                );
            }
        }
    }
}

struct MainBus<'a>(&'a mut BrkthruHw);

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }
}

struct AudioBus<'a>(&'a mut BrkthruHw);

impl M6809Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.audio_write(addr, val);
    }
}

// ---------------------------------------------------------------------------
// Driver Struct & Trait Implementation
// ---------------------------------------------------------------------------

/// Complete Data East Break Thru / Darwin 4078 arcade board driver.
pub struct BrkthruDriver {
    main_cpu: M6809Cpu,
    audio_cpu: M6809Cpu,
    hw: BrkthruHw,
}

impl BrkthruDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let is_darwin = desc.shortname == "darwin";

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_raw = rom_set.require_region("chars")?;
        let tiles_raw = rom_set.require_region("tiles")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let proms_raw = rom_set.require_region("proms")?;

        let unpacked_tiles = unpack_brkthru_tiles(tiles_raw);
        let unpacked_proms = unpack_brkthru_proms(desc.shortname, proms_raw);

        let chars = decode_chars(chars_raw);
        let bg_banks = decode_bg_banks(&unpacked_tiles);
        let sprites = decode_sprites(sprites_raw);

        let mut palette = Palette::new(256);
        init_rmc3_palette_from_prom(&mut palette, &unpacked_proms);

        let hw = BrkthruHw {
            desc,
            is_darwin,
            main_rom,
            audio_rom,
            chars,
            bg_banks,
            sprites,
            palette,
            fg_videoram: [0; 0x400],
            work_ram_lo: [0; 0x800],
            bg_videoram: [0; 0x400],
            spriteram: [0; 0x100],
            work_ram_hi: [0; 0x700],
            audio_ram: [0; 0x2000],
            main_bank: 0,
            bg_scroll: 0,
            bg_base_color: 0,
            flip_screen: false,
            int_enable: 0,
            main_irq: false,
            sound_latch: 0,
            sound_nmi_pending: false,
            vblank: false,
            prev_coin_mask: 0,
            ym1: Ym2203::new(),
            ym2: Opl::ym3526(),
            ym1_clk_acc: 0,
            ym2_clk_acc: 0,
            ym1_buf: Vec::with_capacity(512),
            ym2_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
            input: FrameInput::default(),
            dsw1_base: 0,
            dsw2_base: 0,
            cpu_speed_percent: config.cpu_speed_percent,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        };

        let mut driver = Self { main_cpu: M6809Cpu::new(), audio_cpu: M6809Cpu::new(), hw };
        driver.apply_config(config);
        driver.reset();
        Ok(driver)
    }

    fn default_dips(&self, config: &DriverConfig) -> (u8, u8) {
        if self.hw.is_darwin {
            // Darwin defaults: SW1=0xDF (upright, demo sounds on), SW2=0x1F (3 lives, easy)
            let dsw1 = 0xDFu8;
            let diff_bits: u8 = match config.difficulty {
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Default => 0x0C,
                Difficulty::Normal => 0x08,
                Difficulty::Hard => 0x04,
                Difficulty::Hardest => 0x00,
            };
            let dsw2 = 0x13 | diff_bits;
            (dsw1, dsw2)
        } else {
            // Break Thru defaults: SW1=0x3F (1C/1C, slow vehicles/bullets, 2P panel, upright), SW2=0x1F (3 lives, 20k/30k)
            let mut dsw1 = 0x3Fu8;
            match config.difficulty {
                Difficulty::Hard => dsw1 &= !0x10,
                Difficulty::Hardest => dsw1 &= !0x30,
                _ => {}
            }
            let dsw2 = 0x1Fu8;
            (dsw1, dsw2)
        }
    }
}

/// Instantiates a Data East Break Thru / Darwin 4078 board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BrkthruDriver::new(rom_set, config)?))
}

impl ArcadeDriver for BrkthruDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        if self.hw.is_darwin {
            "Dual MC6809 @ 1.50 MHz, YM2203 + YM3526, 256x240 ROT270".to_string()
        } else {
            "Dual MC6809 @ 1.50 MHz, YM2203 + YM3526, 256x240".to_string()
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent;
        let (d1, d2) = self.default_dips(config);
        self.hw.dsw1_base = if config.dip_a != 0 { config.dip_a } else { d1 };
        self.hw.dsw2_base = if config.dip_b != 0 { config.dip_b } else { d2 };
    }

    fn reset(&mut self) {
        self.hw.fg_videoram.fill(0);
        self.hw.work_ram_lo.fill(0);
        self.hw.bg_videoram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.work_ram_hi.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.main_bank = 0;
        self.hw.bg_scroll = 0;
        self.hw.bg_base_color = 0;
        self.hw.flip_screen = false;
        self.hw.int_enable = 0;
        self.hw.main_irq = false;
        self.hw.sound_latch = 0;
        self.hw.sound_nmi_pending = false;
        self.hw.vblank = false;
        self.hw.prev_coin_mask = 0;
        self.hw.ym1.reset();
        self.hw.ym2.reset();
        self.hw.ym1_clk_acc = 0;
        self.hw.ym2_clk_acc = 0;
        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();
        self.hw.mixer.reset();
        self.hw.audio_frac = 0;

        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
        self.audio_cpu.set_irq(false);
        self.audio_cpu.set_firq(false);
        self.audio_cpu.set_nmi(false);

        {
            let mut bus = MainBus(&mut self.hw);
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = AudioBus(&mut self.hw);
            self.audio_cpu.reset(&mut bus);
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;

        // Coin / service rising edge triggers main CPU IRQ when enabled (int_enable bit 0 == 0).
        let coins = self.hw.current_coin_mask();
        let newly_pressed = coins & !self.hw.prev_coin_mask;
        self.hw.prev_coin_mask = coins;
        if newly_pressed != 0 && (self.hw.int_enable & 0x01) == 0 {
            self.hw.main_irq = true;
        }

        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();

        // 384x272 pixels at 6 MHz (`brkthru.cpp` `set_raw`): 26,112 E cycles a frame. Frames start at
        // VBLANK (line 248), whose rising edge raises NMI when enabled; none at power on. Each CPU
        // runs on its own clock.
        let main_frame_cyc =
            scale_cycles(MAIN_E_HZ * 384 * 272 / 6_000_000, self.hw.cpu_speed_percent);
        let audio_frame_cyc = AUDIO_E_HZ * 384 * 272 / 6_000_000;
        let (main_start, _) = crate::frame::bounds(self.main_cpu.cycles(), main_frame_cyc);
        let (audio_start, _) = crate::frame::bounds(self.audio_cpu.cycles(), audio_frame_cyc);
        let ym1_frame_clk = (YM1_CLK_HZ as f64 / REFRESH_HZ).round() as u64;
        let ym2_frame_clk = (YM2_CLK_HZ as f64 / REFRESH_HZ).round() as u64;

        let mut ym1_done = 0u64;
        let mut ym2_done = 0u64;

        for l in 0..TOTAL_SCANLINES {
            let line = (VBLANK_START_LINE + l) % TOTAL_SCANLINES;
            let in_vblank = !(VIS_Y0 as usize..VBLANK_START_LINE).contains(&line);
            self.hw.vblank = in_vblank;

            if l == 0 && main_start >= 0 && (self.hw.int_enable & 0x02) != 0 {
                self.main_cpu.set_nmi(true);
                self.main_cpu.set_nmi(false);
            }

            let step_idx = (l + 1) as u64;
            let main_target =
                (main_start + (main_frame_cyc * step_idx / TOTAL_SCANLINES as u64) as i64) as u64;
            let audio_target =
                (audio_start + (audio_frame_cyc * step_idx / TOTAL_SCANLINES as u64) as i64) as u64;
            let ym1_target = (ym1_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);
            let ym2_target = (ym2_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);

            while self.main_cpu.cycles() < main_target {
                self.main_cpu.set_irq(self.hw.main_irq);
                let mut bus = MainBus(&mut self.hw);
                self.main_cpu.step(&mut bus);
            }

            self.hw.step_sound_chips(ym1_target - ym1_done, ym2_target - ym2_done, render_audio);
            ym1_done = ym1_target;
            ym2_done = ym2_target;

            while self.audio_cpu.cycles() < audio_target {
                self.audio_cpu.set_nmi(self.hw.sound_nmi_pending);
                self.audio_cpu.set_irq(self.hw.ym2.irq());
                let mut bus = AudioBus(&mut self.hw);
                self.audio_cpu.step(&mut bus);
            }
        }

        if render_video {
            self.hw.render_frame();
        }

        let out_frames =
            frame_audio_samples(self.hw.mixer.sample_rate(), REFRESH_HZ, &mut self.hw.audio_frac);
        self.hw.mixer.begin_frame(out_frames);
        if render_audio {
            self.hw.mixer.mix_resampled_mono(&self.hw.ym1_buf, 128);
            self.hw.mixer.mix_resampled_mono(&self.hw.ym2_buf, 200);
        }
        self.hw.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.work_ram_lo)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BRKT", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.fg_videoram.state(io);
            self.hw.work_ram_lo.state(io);
            self.hw.bg_videoram.state(io);
            self.hw.spriteram.state(io);
            self.hw.work_ram_hi.state(io);
            self.hw.audio_ram.state(io);
            self.hw.main_bank.state(io);
            self.hw.bg_scroll.state(io);
            self.hw.bg_base_color.state(io);
            self.hw.flip_screen.state(io);
            self.hw.int_enable.state(io);
            self.hw.main_irq.state(io);
            self.hw.sound_latch.state(io);
            self.hw.sound_nmi_pending.state(io);
            self.hw.vblank.state(io);
            self.hw.prev_coin_mask.state(io);
            self.hw.ym1.state(io);
            self.hw.ym2.state(io);
            self.hw.ym1_clk_acc.state(io);
            self.hw.ym2_clk_acc.state(io);
            self.hw.mixer.state(io);
            self.hw.audio_frac.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_sets_count_and_driver_id() {
        assert_eq!(ROM_SETS.len(), 6);
        for desc in ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
        }
        assert_eq!(DARWIN_DESC.screen.orientation, Orientation::Rotate270);
    }

    #[test]
    fn tile_unpack_places_chunks_at_expected_offsets() {
        let mut raw = vec![0u8; 0x18000];
        raw[0x00000] = 0x11;
        raw[0x04000] = 0x22;
        raw[0x08000] = 0x33;
        raw[0x0C000] = 0x44;
        raw[0x10000] = 0x55;
        raw[0x17000] = 0xAA;
        let out = unpack_brkthru_tiles(&raw);
        assert_eq!(out[0x00000], 0x11);
        assert_eq!(out[0x08000], 0x22);
        assert_eq!(out[0x10000], 0x33);
        assert_eq!(out[0x18000], 0x44);
        assert_eq!(out[0x04000], 0x55);
        assert_eq!(out[0x1E000], 0xAA);
    }
}
