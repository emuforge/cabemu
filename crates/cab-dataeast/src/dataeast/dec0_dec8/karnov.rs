//! Data East Karnov, Wonder Planet, and Atomic Runner Chelnov (`deco_karnov`)
//! arcade board family driver.
//!
//! Hardware (Main board `DE-0248-1`/`DE-0248-3`, Video board `DE-0249-0`):
//! - Main CPU: Motorola MC68000 @ 10 MHz (`20 MHz / 2`)
//! - Protection/Coin MCU: Intel i8751 @ 8 MHz (`forge-mcs51`)
//! - Sound CPU: MOS 6502 @ 1.5 MHz (`12 MHz / 8`)
//! - Sound Chips: Yamaha YM2203 @ 1.5 MHz + Yamaha YM3526 (OPL) @ 3.0 MHz
//! - Video: 32x32 16x16 4bpp scrolling background, 32x32 8x8 3bpp foreground
//!   (row-major on `karnov`/`chelnov`, column-major on `wndrplnt`),
//!   [`DecoKarnSprites`] 16x16 4bpp buffered sprites, and 1024-entry DECO RM-C3
//!   resistor-weighted PROM palette (`256x240` @ 60 Hz).
//!
//! Covers 7 ROM sets (3 parents, 4 clones) derived from audited MAME `mame0289`
//! (`src/mame/dataeast/karnov.cpp`, `decrmc3.cpp`, `deckarn.cpp`, `BSD-3-Clause`):
//! - `karnov` (US rev 6) + clones `karnova` (US rev 5), `karnovj` (Japan)
//! - `wndrplnt` (Wonder Planet, Japan, `Rotate270`)
//! - `chelnov` (World) + clones `chelnovu` (US), `chelnovj` (Japan)

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_opl::{OPL_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{
    DecoKarnSprites, DecoScreen, DecodedGfx, init_rmc3_palette_from_prom,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "deco_karnov";

/// Static driver factory for the Data East Karnov hardware family.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Karnov / Chelnov (68000 + i8751 + 6502)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const Y_CLIP_TOP: i32 = 8;
const REFRESH_HZ: f64 = 60.0;

const M68K_HZ: u64 = 10_000_000; // 20 MHz / 2
const MCU_OSC_HZ: u64 = 8_000_000; // 8 MHz (/12 machine cycles)
const AUDIO_HZ: u64 = 1_500_000; // 12 MHz / 8
const YM2203_HZ: u64 = 1_500_000; // 12 MHz / 8
const YM3526_HZ: u64 = 3_000_000; // 12 MHz / 4

const SCANLINES_PER_FRAME: u32 = 262;
const SUB_SLICES_PER_LINE: u32 = 4;
const TOTAL_SLICES: u32 = SCANLINES_PER_FRAME * SUB_SLICES_PER_LINE;

const HORIZ_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const VERT_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// ============================================================================
// ROM Set Manifests (7 sets)
// ============================================================================

static KARNOV_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "dn08-6.j15",
        size: 0x10000,
        crc32: 0x4c60_837f,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn11-6.j20",
        size: 0x10000,
        crc32: 0xcd4a_bb99,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn07-.j14",
        size: 0x10000,
        crc32: 0xfc14_291b,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn10-.j18",
        size: 0x10000,
        crc32: 0xa4a3_4e37,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn06-5.j13",
        size: 0x10000,
        crc32: 0x29d6_4e42,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn09-5.j17",
        size: 0x10000,
        crc32: 0x072d_7c49,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static KARNOVA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "dn08-5.j15",
        size: 0x10000,
        crc32: 0xdb92_c264,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn11-5.j20",
        size: 0x10000,
        crc32: 0x0566_9b4b,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn07-.j14",
        size: 0x10000,
        crc32: 0xfc14_291b,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn10-.j18",
        size: 0x10000,
        crc32: 0xa4a3_4e37,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn06-5.j13",
        size: 0x10000,
        crc32: 0x29d6_4e42,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn09-5.j17",
        size: 0x10000,
        crc32: 0x072d_7c49,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static KARNOVJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "dn08-.j15",
        size: 0x10000,
        crc32: 0x3e17_e268,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn11-.j20",
        size: 0x10000,
        crc32: 0x417c_936d,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn07-.j14",
        size: 0x10000,
        crc32: 0xfc14_291b,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn10-.j18",
        size: 0x10000,
        crc32: 0xa4a3_4e37,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn06-.j13",
        size: 0x10000,
        crc32: 0xc641_e195,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dn09-.j17",
        size: 0x10000,
        crc32: 0xd420_658d,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static KARNOV_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dn05-5.f3",
    size: 0x08000,
    crc32: 0xfa1a_31a8,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static KARNOVJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dn05-.f3",
    size: 0x08000,
    crc32: 0x7c91_58f1,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static KARNOV_MCU: &[RomEntry] = &[RomEntry {
    name: "dn-5.k14",
    size: 0x01000,
    crc32: 0xd056_de4e,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static KARNOVJ_MCU: &[RomEntry] = &[RomEntry {
    name: "dn-1.k14",
    size: 0x01000,
    crc32: 0x24a8_261b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static KARNOV_CHAR: &[RomEntry] = &[RomEntry {
    name: "dn00-.c5",
    size: 0x08000,
    crc32: 0x0ed7_7c6d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static KARNOV_TILES: &[RomEntry] = &[
    RomEntry {
        name: "dn04-.d18",
        size: 0x10000,
        crc32: 0xa912_1653,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn01-.c15",
        size: 0x10000,
        crc32: 0x1869_7c9e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn03-.d15",
        size: 0x10000,
        crc32: 0x90d9_dd9c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn02-.c18",
        size: 0x10000,
        crc32: 0x1e04_d7b9,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static KARNOV_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dn12-.f8",
        size: 0x10000,
        crc32: 0x9806_772c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn14-5.f11",
        size: 0x08000,
        crc32: 0xac9e_6732,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn13-.f9",
        size: 0x10000,
        crc32: 0xa033_08f9,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn15-5.f12",
        size: 0x08000,
        crc32: 0x8933_fcb8,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn16-.f13",
        size: 0x10000,
        crc32: 0x55e6_3a11,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn17-5.f15",
        size: 0x08000,
        crc32: 0xb70a_e950,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn18-.f16",
        size: 0x10000,
        crc32: 0x2ad5_3213,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn19-5.f18",
        size: 0x08000,
        crc32: 0x8fd4_fa40,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];

static KARNOVJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dn12-.f8",
        size: 0x10000,
        crc32: 0x9806_772c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kar14.f11",
        size: 0x08000,
        crc32: 0xc6b3_9595,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn13-.f9",
        size: 0x10000,
        crc32: 0xa033_08f9,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kar15.f12",
        size: 0x08000,
        crc32: 0x2f72_cac0,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn16-.f13",
        size: 0x10000,
        crc32: 0x55e6_3a11,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kar17.f15",
        size: 0x08000,
        crc32: 0x7851_c70f,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn18-.f16",
        size: 0x10000,
        crc32: 0x2ad5_3213,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kar19.f18",
        size: 0x08000,
        crc32: 0x7bc1_74bb,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];

static KARNOV_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "dn-21.k8",
        size: 0x0400,
        crc32: 0xaab0_bb93,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dn-20.l6",
        size: 0x0400,
        crc32: 0x02f7_8ffb,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
];

static KARNOV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: KARNOV_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: KARNOV_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: KARNOV_MCU },
    RomRegionDesc { name: "char", total_size: 0x08000, fill_byte: 0x00, entries: KARNOV_CHAR },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: KARNOV_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: KARNOV_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00800, fill_byte: 0x00, entries: KARNOV_PROMS },
];

static KARNOVA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: KARNOVA_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: KARNOV_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: KARNOV_MCU },
    RomRegionDesc { name: "char", total_size: 0x08000, fill_byte: 0x00, entries: KARNOV_CHAR },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: KARNOV_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: KARNOV_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00800, fill_byte: 0x00, entries: KARNOV_PROMS },
];

static KARNOVJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: KARNOVJ_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KARNOVJ_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: KARNOVJ_MCU },
    RomRegionDesc { name: "char", total_size: 0x08000, fill_byte: 0x00, entries: KARNOV_CHAR },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: KARNOV_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: KARNOVJ_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00800, fill_byte: 0x00, entries: KARNOV_PROMS },
];

static KARNOV_DESC: RomSetDesc = RomSetDesc {
    shortname: "karnov",
    parent: None,
    bios: None,
    description: "Karnov (US, rev 6)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: HORIZ_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KARNOV_REGIONS,
};

static KARNOVA_DESC: RomSetDesc = RomSetDesc {
    shortname: "karnova",
    parent: Some("karnov"),
    bios: None,
    description: "Karnov (US, rev 5)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: HORIZ_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KARNOVA_REGIONS,
};

static KARNOVJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "karnovj",
    parent: Some("karnov"),
    bios: None,
    description: "Karnov (Japan)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: HORIZ_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KARNOVJ_REGIONS,
};

static WNDRPLNT_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ea08.j16",
        size: 0x10000,
        crc32: 0xb057_8a14,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ea11.j19",
        size: 0x10000,
        crc32: 0x271e_dc6c,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ea07.j14",
        size: 0x10000,
        crc32: 0x7095_a7d5,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ea10.j18",
        size: 0x10000,
        crc32: 0x81a9_6475,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ea06.j13",
        size: 0x10000,
        crc32: 0x5951_add3,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ea09.j17",
        size: 0x10000,
        crc32: 0xc4b3_cb1e,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static WNDRPLNT_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ea05.f3",
    size: 0x08000,
    crc32: 0x8dbb_6231,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static WNDRPLNT_MCU: &[RomEntry] = &[RomEntry {
    name: "ea.k14",
    size: 0x01000,
    crc32: 0xb481_f6a9,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static WNDRPLNT_CHAR: &[RomEntry] = &[RomEntry {
    name: "ea00.c5",
    size: 0x08000,
    crc32: 0x9f3c_ac4c,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static WNDRPLNT_TILES: &[RomEntry] = &[
    RomEntry {
        name: "ea04.d18",
        size: 0x10000,
        crc32: 0x7d70_1344,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea01.c18",
        size: 0x10000,
        crc32: 0x18df_55fb,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea03.d15",
        size: 0x10000,
        crc32: 0x922e_f050,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea02.c18",
        size: 0x10000,
        crc32: 0x700f_de70,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static WNDRPLNT_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ea12.f8",
        size: 0x10000,
        crc32: 0xa6d4_e99d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea14.f9",
        size: 0x10000,
        crc32: 0x915f_fdc9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea13.f13",
        size: 0x10000,
        crc32: 0xcd83_9f3a,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea15.f15",
        size: 0x10000,
        crc32: 0xa1f1_4f16,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea16.bin",
        size: 0x10000,
        crc32: 0x7a1d_8a9c,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea17.bin",
        size: 0x10000,
        crc32: 0x21a3_223d,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea18.bin",
        size: 0x10000,
        crc32: 0x3fb2_cec7,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea19.bin",
        size: 0x10000,
        crc32: 0x87cf_03b5,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static WNDRPLNT_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "ea-21.k8",
        size: 0x0400,
        crc32: 0xc8be_ab49,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ea-20.l6",
        size: 0x0400,
        crc32: 0x619f_9d1e,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
];

static WNDRPLNT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: WNDRPLNT_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: WNDRPLNT_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: WNDRPLNT_MCU },
    RomRegionDesc { name: "char", total_size: 0x08000, fill_byte: 0x00, entries: WNDRPLNT_CHAR },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: WNDRPLNT_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: WNDRPLNT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00800, fill_byte: 0x00, entries: WNDRPLNT_PROMS },
];

static WNDRPLNT_DESC: RomSetDesc = RomSetDesc {
    shortname: "wndrplnt",
    parent: None,
    bios: None,
    description: "Wonder Planet (Japan)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: VERT_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WNDRPLNT_REGIONS,
};

static CHELNOV_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ee08-e.j16",
        size: 0x10000,
        crc32: 0x8275_cc3a,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee11-e.j19",
        size: 0x10000,
        crc32: 0x889e_40a0,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee07.j14",
        size: 0x10000,
        crc32: 0x5146_5486,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee10.j18",
        size: 0x10000,
        crc32: 0xd09d_da33,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee06-e.j13",
        size: 0x10000,
        crc32: 0x55ac_afdb,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee09-e.j17",
        size: 0x10000,
        crc32: 0x303e_252c,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static CHELNOVU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ee08-a.j15",
        size: 0x10000,
        crc32: 0x2f2f_b37b,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee11-a.j20",
        size: 0x10000,
        crc32: 0xf306_d05f,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee07-a.j14",
        size: 0x10000,
        crc32: 0x9c69_ed56,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee10-a.j18",
        size: 0x10000,
        crc32: 0xd5c5_fe4b,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee06-e.j13",
        size: 0x10000,
        crc32: 0x55ac_afdb,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee09-e.j17",
        size: 0x10000,
        crc32: 0x303e_252c,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static CHELNOVJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ee08-1.j15",
        size: 0x10000,
        crc32: 0x1978_cb52,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee11-1.j20",
        size: 0x10000,
        crc32: 0xe0ed_3d99,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee07.j14",
        size: 0x10000,
        crc32: 0x5146_5486,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee10.j18",
        size: 0x10000,
        crc32: 0xd09d_da33,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee06.j13",
        size: 0x10000,
        crc32: 0xcd99_1507,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ee09.j17",
        size: 0x10000,
        crc32: 0x977f_601c,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static CHELNOV_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ee05-.f3",
    size: 0x08000,
    crc32: 0x6a89_36b4,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static CHELNOVJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ee05.f3",
    size: 0x08000,
    crc32: 0x6a89_36b4,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static CHELNOV_MCU: &[RomEntry] = &[RomEntry {
    name: "ee-e.k14",
    size: 0x01000,
    crc32: 0xb704_5395,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CHELNOVU_MCU: &[RomEntry] = &[RomEntry {
    name: "ee-a.k14",
    size: 0x01000,
    crc32: 0x95ea_1e7b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CHELNOVJ_MCU: &[RomEntry] = &[RomEntry {
    name: "ee.k14",
    size: 0x01000,
    crc32: 0xb3dc_380c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CHELNOV_CHAR: &[RomEntry] = &[RomEntry {
    name: "ee00-e.c5",
    size: 0x08000,
    crc32: 0xe06e_5c6b,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CHELNOVJ_CHAR: &[RomEntry] = &[RomEntry {
    name: "ee00.c5",
    size: 0x08000,
    crc32: 0x1abf_2c6d,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static CHELNOV_TILES: &[RomEntry] = &[
    RomEntry {
        name: "ee04-.d18",
        size: 0x10000,
        crc32: 0x9688_4f95,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ee01-.c15",
        size: 0x10000,
        crc32: 0xf4b5_4057,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ee03-.d15",
        size: 0x10000,
        crc32: 0x7178_e182,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ee02-.c18",
        size: 0x10000,
        crc32: 0x9d7c_45ae,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static CHELNOV_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ee12-.f8",
        size: 0x10000,
        crc32: 0x9b1c_53a5,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ee13-.f9",
        size: 0x10000,
        crc32: 0x72b8_ae3e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ee14-.f13",
        size: 0x10000,
        crc32: 0xd8f4_bbde,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ee15-.f15",
        size: 0x10000,
        crc32: 0x81e3_e68b,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static CHELNOV_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "ee-17.k8",
        size: 0x0400,
        crc32: 0xb1db_6586,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ee-16.l6",
        size: 0x0400,
        crc32: 0x4181_6132,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
];

static CHELNOV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: CHELNOV_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: CHELNOV_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: CHELNOV_MCU },
    RomRegionDesc { name: "char", total_size: 0x08000, fill_byte: 0x00, entries: CHELNOV_CHAR },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: CHELNOV_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CHELNOV_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00800, fill_byte: 0x00, entries: CHELNOV_PROMS },
];

static CHELNOVU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: CHELNOVU_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: CHELNOV_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: CHELNOVU_MCU },
    RomRegionDesc { name: "char", total_size: 0x08000, fill_byte: 0x00, entries: CHELNOV_CHAR },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: CHELNOV_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CHELNOV_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00800, fill_byte: 0x00, entries: CHELNOV_PROMS },
];

static CHELNOVJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x60000, fill_byte: 0xFF, entries: CHELNOVJ_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: CHELNOVJ_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x01000, fill_byte: 0xFF, entries: CHELNOVJ_MCU },
    RomRegionDesc { name: "char", total_size: 0x08000, fill_byte: 0x00, entries: CHELNOVJ_CHAR },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: CHELNOV_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: CHELNOV_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x00800, fill_byte: 0x00, entries: CHELNOV_PROMS },
];

static CHELNOV_DESC: RomSetDesc = RomSetDesc {
    shortname: "chelnov",
    parent: None,
    bios: None,
    description: "Atomic Runner Chelnov (World)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: HORIZ_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CHELNOV_REGIONS,
};

static CHELNOVU_DESC: RomSetDesc = RomSetDesc {
    shortname: "chelnovu",
    parent: Some("chelnov"),
    bios: None,
    description: "Atomic Runner Chelnov (US)",
    year: "1988",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: HORIZ_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CHELNOVU_REGIONS,
};

static CHELNOVJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "chelnovj",
    parent: Some("chelnov"),
    bios: None,
    description: "Atomic Runner Chelnov (Japan)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: HORIZ_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CHELNOVJ_REGIONS,
};

/// All ROM set descriptors belonging to the Data East Karnov family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &KARNOV_DESC,
    &KARNOVA_DESC,
    &KARNOVJ_DESC,
    &WNDRPLNT_DESC,
    &CHELNOV_DESC,
    &CHELNOVU_DESC,
    &CHELNOVJ_DESC,
];

// ============================================================================
// Game Variants & Helpers
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KarnovVariant {
    Karnov,
    Wndrplnt,
    Chelnov,
}

impl KarnovVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "wndrplnt" => Self::Wndrplnt,
            "chelnov" | "chelnovu" | "chelnovj" => Self::Chelnov,
            _ => Self::Karnov,
        }
    }
}

fn read_pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8_192;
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

fn decode_karnov_chars(rom: &[u8]) -> DecodedGfx {
    let q = (rom.len() * 8) / 4;
    let planes = [3 * q, 2 * q, q];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    DecodedGfx::decode_layout(rom, 8, 8, &planes, &xoff, &yoff, 64)
}

fn decode_karnov_tiles(rom: &[u8]) -> DecodedGfx {
    let q = (rom.len() * 8) / 4;
    let planes = [3 * q, 0, q, 2 * q];
    let xoff = [
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 4,
        16 * 8 + 5,
        16 * 8 + 6,
        16 * 8 + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    DecodedGfx::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 256)
}

// ============================================================================
// Board State & Buses
// ============================================================================

struct KarnovState {
    variant: KarnovVariant,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    char_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,
    palette: Palette,

    // Main 68000 RAM & video memory.
    main_ram: Vec<u8>,            // 0x060000..=0x063FFF (16 KiB)
    spriteram: Vec<u16>,          // 0x080000..=0x080FFF (0x800 words)
    buffered_spriteram: Vec<u16>, // 0x800 words snapshot
    tx_vram: Vec<u16>,            // 0x0A0000..=0x0A07FF (0x400 words)
    bg_vram: Vec<u16>,            // 0x0A1000..=0x0A17FF (0x400 words)
    scroll: [u16; 2],             // 0x0C0008..=0x0C000B
    spritegen: DecoKarnSprites,

    // Interrupt & vblank state.
    in_vblank: bool,
    vint_en: bool,
    irq6: bool,
    irq7: bool,

    // i8751 protection / coin MCU latches.
    mcu_p0: u8,
    mcu_p1: u8,
    mcu_p2: u8,
    mcu_to_maincpu: u16,
    maincpu_to_mcu: u16,
    mcu_int0: bool,
    mcu_int1: bool,
    coin_state: bool,

    // 6502 audio subsystem.
    audio_ram: Vec<u8>, // 0x0000..=0x05FF (1536 bytes)
    soundlatch: u8,
    soundlatch_nmi: bool,
    ym1: Ym2203,
    ym2: Opl,
    ym1_rem: u64,
    ym2_rem: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,

    // Host inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl KarnovState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.buffered_spriteram.fill(0);
        self.tx_vram.fill(0);
        self.bg_vram.fill(0);
        self.scroll = [0; 2];
        self.spritegen.reset();

        self.in_vblank = false;
        self.vint_en = false;
        self.irq6 = false;
        self.irq7 = false;

        self.mcu_p0 = 0xFF;
        self.mcu_p1 = 0xFF;
        self.mcu_p2 = 0xFF;
        self.mcu_to_maincpu = 0;
        self.maincpu_to_mcu = 0;
        self.mcu_int0 = false;
        self.mcu_int1 = false;
        self.coin_state = false;

        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch_nmi = false;
        self.ym1.reset();
        self.ym2.reset();
        self.ym1_rem = 0;
        self.ym2_rem = 0;
        self.ym1_buf.clear();
        self.ym2_buf.clear();
    }

    fn read_p1_p2(&self) -> u16 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        let mut v = 0xFFFFu16;
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x0001;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x0002;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v &= !0x0004;
        }
        if (p1 & ArcadePad::RIGHT) != 0 {
            v &= !0x0008;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x0010;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x0020;
        }
        if self.variant != KarnovVariant::Wndrplnt && (p1 & ArcadePad::BTN3) != 0 {
            v &= !0x0040;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x0100;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x0200;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x0400;
        }
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x0800;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x1000;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x2000;
        }
        if self.variant != KarnovVariant::Wndrplnt && (p2 & ArcadePad::BTN3) != 0 {
            v &= !0x4000;
        }
        v
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0x7Fu8; // bits 0..6 active low, bit 7 = vblank active high
        if p1.has(ArcadePad::START) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.in_vblank {
            v |= 0x80;
        }
        v
    }

    fn read_coin_port(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x80;
        }
        v
    }

    fn update_coin_irq(&mut self) {
        let coin = self.read_coin_port();
        let any_low = (coin & 0xE0) != 0xE0;
        if any_low && !self.coin_state {
            self.mcu_int0 = true;
        }
        self.coin_state = any_low;
    }

    fn read_dsw(&self) -> u16 {
        let mut sw1: u8 = match self.variant {
            KarnovVariant::Karnov => 0xBF, // Upright (bit 6 = 0), 1C_1C, Flip Off
            KarnovVariant::Wndrplnt => 0x7F, // Upright (bit 7 = 0), Demo Sounds On, 1C_1C
            KarnovVariant::Chelnov => 0x7F, // Upright (bit 7 = 0), Demo Sounds On
        };
        let mut sw2: u8 = 0xFF;

        if self.input.dip_a != 0 {
            sw1 = self.input.dip_a;
        } else if self.cfg.dip_a != 0 {
            sw1 = self.cfg.dip_a;
        }
        if self.input.dip_b != 0 {
            sw2 = self.input.dip_b;
        } else if self.cfg.dip_b != 0 {
            sw2 = self.cfg.dip_b;
        }

        match self.variant {
            KarnovVariant::Karnov => {
                let diff_bits = match self.cfg.difficulty {
                    Difficulty::Default | Difficulty::Normal => Some(0x30),
                    Difficulty::Easiest | Difficulty::Easy => Some(0x20),
                    Difficulty::Hard => Some(0x10),
                    Difficulty::Hardest => Some(0x00),
                };
                if let Some(bits) = diff_bits {
                    sw2 = (sw2 & !0x30) | bits;
                }
            }
            KarnovVariant::Wndrplnt | KarnovVariant::Chelnov => {
                let diff_bits = match self.cfg.difficulty {
                    Difficulty::Default | Difficulty::Normal => Some(0x0C),
                    Difficulty::Easiest | Difficulty::Easy => Some(0x08),
                    Difficulty::Hard => Some(0x04),
                    Difficulty::Hardest => Some(0x00),
                };
                if let Some(bits) = diff_bits {
                    sw2 = (sw2 & !0x0C) | bits;
                }
            }
        }

        (u16::from(sw2) << 8) | u16::from(sw1)
    }

    fn write_word_masked(slice: &mut [u16], idx: usize, val: u16, mask: u16) {
        if let Some(slot) = slice.get_mut(idx) {
            *slot = (*slot & !mask) | (val & mask);
        }
    }

    fn write_m68k_masked(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x060000..=0x063FFE => {
                let off = (a - 0x060000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.main_ram[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.main_ram[off + 1] = val as u8;
                }
            }
            0x080000..=0x080FFE => {
                let idx = ((a - 0x080000) >> 1) as usize;
                Self::write_word_masked(&mut self.spriteram, idx, val, mask);
            }
            0x0A0000..=0x0A0FFE => {
                let idx = ((a & 0x07FE) >> 1) as usize;
                Self::write_word_masked(&mut self.tx_vram, idx, val, mask);
            }
            0x0A1000..=0x0A17FE => {
                let idx = ((a - 0x0A1000) >> 1) as usize;
                Self::write_word_masked(&mut self.bg_vram, idx, val, mask);
            }
            0x0A1800..=0x0A1FFE => {
                let offset = ((a - 0x0A1800) >> 1) as usize;
                let idx = ((offset & 0x1F) << 5) | ((offset & 0x3E0) >> 5);
                Self::write_word_masked(&mut self.bg_vram, idx, val, mask);
            }
            0x0C0000 => {
                self.irq6 = false;
            }
            0x0C0002 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch = val as u8;
                    self.soundlatch_nmi = true;
                }
            }
            0x0C0004 => {
                self.buffered_spriteram.copy_from_slice(&self.spriteram);
            }
            0x0C0006 => {
                self.maincpu_to_mcu = (self.maincpu_to_mcu & !mask) | (val & mask);
                self.mcu_int1 = true;
            }
            0x0C0008..=0x0C000A => {
                let idx = ((a - 0x0C0008) >> 1) as usize;
                self.scroll[idx] = (self.scroll[idx] & !mask) | (val & mask);
            }
            0x0C000C..=0x0C000E => {
                self.vint_en = ((a >> 1) & 1) != 0;
                self.irq7 = false;
            }
            _ => {}
        }
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x05FFFE => {
                let off = a as usize;
                if off + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                } else {
                    0xFFFF
                }
            }
            0x060000..=0x063FFE => {
                let off = (a - 0x060000) as usize;
                u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
            }
            0x080000..=0x080FFE => {
                let idx = ((a - 0x080000) >> 1) as usize;
                self.spriteram[idx]
            }
            0x0A0000..=0x0A0FFE => {
                let idx = ((a & 0x07FE) >> 1) as usize;
                self.tx_vram[idx]
            }
            0x0A1000..=0x0A17FE => {
                let idx = ((a - 0x0A1000) >> 1) as usize;
                self.bg_vram[idx]
            }
            0x0C0000 => self.read_p1_p2(),
            0x0C0002 => u16::from(self.read_system()),
            0x0C0004 => self.read_dsw(),
            0x0C0006 => self.mcu_to_maincpu,
            0x0C000C..=0x0C000E => 0,
            _ => 0xFFFF,
        }
    }

    fn step_sound_chips(&mut self, elapsed_audio_cycles: u64, render_audio: bool) {
        // YM2203 clocked at 1.5 MHz (1:1 with 6502 audio CPU).
        let div1 = u64::from(self.ym1.clocks_per_sample().max(1));
        let total1 = self.ym1_rem + elapsed_audio_cycles * (YM2203_HZ / AUDIO_HZ);
        let n1 = total1 / div1;
        self.ym1_rem = total1 % div1;
        if n1 > 0 {
            if render_audio {
                for _ in 0..n1 {
                    self.ym1_buf.push(half(
                        self.ym1.step_sample_mixed(route(0.25, YM2203_FM), route(0.25, YM2203_SSG)),
                    ));
                }
            } else {
                self.ym1.step_timers_only(n1 as u32);
            }
        }

        // YM3526 clocked at 3.0 MHz (2x audio CPU).
        let div2 = u64::from(OPL_CLOCKS_PER_SAMPLE);
        let total2 = self.ym2_rem + elapsed_audio_cycles * (YM3526_HZ / AUDIO_HZ);
        let n2 = total2 / div2;
        self.ym2_rem = total2 % div2;
        if n2 > 0 {
            if render_audio {
                for _ in 0..n2 {
                    self.ym2_buf.push(self.ym2.step_sample());
                }
            } else {
                self.ym2.step_timers_only(n2 as u32);
            }
        }
    }

    fn render(&mut self, screen: &mut DecoScreen) {
        let flip = (self.scroll[0] & 0x8000) != 0;
        let scrollx = i32::from(self.scroll[0] & 0x01FF);
        let scrolly = i32::from(self.scroll[1] & 0x01FF);

        // 1. Background 32x32 16x16 4bpp tilemap (opaque, palette 512..767).
        for sy in 0..SCREEN_H as i32 {
            let sy_full = sy + Y_CLIP_TOP;
            let map_y =
                if flip { (255 - sy_full + scrolly) & 0x1FF } else { (sy_full + scrolly) & 0x1FF }
                    as usize;
            let tile_row = (map_y >> 4) * 32;
            let py = map_y & 15;

            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { (255 - sx + scrollx) & 0x1FF } else { (sx + scrollx) & 0x1FF }
                    as usize;
                let tile_col = map_x >> 4;
                let px = map_x & 15;

                let raw = self.bg_vram[tile_row + tile_col];
                let code = usize::from(raw & 0x07FF);
                let colour = usize::from(raw >> 12);
                let pen = self.bg_gfx.tile(code)[py * 16 + px];
                let pal_idx = 512 + (colour << 4) + usize::from(pen);
                screen.set_pixel(sx as u32, sy as u32, self.palette.get(pal_idx));
            }
        }

        // 2. Karnov-format sprites (palette 256..511).
        self.spritegen.flip_screen = flip;
        self.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
            screen,
            &self.palette,
            &self.spr_gfx,
            &self.buffered_spriteram,
            256,
            Y_CLIP_TOP,
            None,
        );

        // 3. Fixed 32x32 8x8 3bpp foreground tilemap (transparent pen 0, palette 0..31).
        let col_major = self.variant == KarnovVariant::Wndrplnt;
        for sy in 0..SCREEN_H as i32 {
            let sy_full = sy + Y_CLIP_TOP;
            let map_y = if flip { 255 - sy_full } else { sy_full } as usize;
            let row = map_y >> 3;
            let py = map_y & 7;

            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - sx } else { sx } as usize;
                let col = map_x >> 3;
                let px = map_x & 7;

                let tile_idx = if col_major { col * 32 + row } else { row * 32 + col };
                let raw = self.tx_vram[tile_idx & 0x3FF];
                let code = usize::from(raw & 0x0FFF);
                let colour = usize::from(raw >> 14);
                let pen = self.char_gfx.tile(code)[py * 8 + px];
                if pen != 0 {
                    let pal_idx = (colour << 3) + usize::from(pen);
                    screen.set_pixel(sx as u32, sy as u32, self.palette.get(pal_idx));
                }
            }
        }
    }
}

struct KarnovM68kBus<'a>(&'a mut KarnovState);

impl M68kBus for KarnovM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let word = self.0.read_m68k_word(addr);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_masked(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_masked(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq7 {
            7
        } else if self.0.irq6 {
            6
        } else {
            0
        }
    }
}

struct KarnovMcuBus<'a>(&'a mut KarnovState);

impl Mcs51Bus for KarnovMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            0 => self.0.mcu_p0,
            1 => self.0.mcu_p1,
            2 => latch,
            3 => {
                let mut v = (self.0.read_coin_port() & 0xE0) | (latch & 0x1F);
                if self.0.mcu_int0 {
                    v &= !0x04;
                }
                if self.0.mcu_int1 {
                    v &= !0x08;
                }
                v
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            0 => self.0.mcu_p0 = value,
            1 => self.0.mcu_p1 = value,
            2 => {
                let fall = !value & self.0.mcu_p2;
                self.0.mcu_p2 = value;

                if (fall & 0x01) != 0 {
                    self.0.mcu_int0 = false;
                }
                if (fall & 0x02) != 0 {
                    self.0.mcu_int1 = false;
                }
                if (fall & 0x04) != 0 {
                    self.0.irq6 = true;
                }
                if (fall & 0x10) != 0 {
                    self.0.mcu_p0 = (self.0.maincpu_to_mcu & 0xFF) as u8;
                }
                if (fall & 0x20) != 0 {
                    self.0.mcu_p1 = (self.0.maincpu_to_mcu >> 8) as u8;
                }
                if (fall & 0x40) != 0 {
                    self.0.mcu_to_maincpu =
                        (self.0.mcu_to_maincpu & 0xFF00) | u16::from(self.0.mcu_p0);
                }
                if (fall & 0x80) != 0 {
                    self.0.mcu_to_maincpu =
                        (self.0.mcu_to_maincpu & 0x00FF) | (u16::from(self.0.mcu_p1) << 8);
                }
            }
            _ => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.mcu_int0
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.0.mcu_int1
    }
}

struct KarnovAudioBus<'a>(&'a mut KarnovState);

impl Bus6502 for KarnovAudioBus<'_> {
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0x0000..=0x05FF => self.0.audio_ram[usize::from(address)],
            0x0800 => {
                self.0.soundlatch_nmi = false;
                self.0.soundlatch
            }
            0x1000..=0x1001 => self.0.ym1.read_port((address & 1) as u8),
            0x1800..=0x1801 => self.0.ym2.read_port((address & 1) as u8),
            0x8000..=0xFFFF => {
                let idx = usize::from(address);
                self.0.audio_rom.get(idx).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x05FF => self.0.audio_ram[usize::from(address)] = value,
            0x1000..=0x1001 => self.0.ym1.write_port((address & 1) as u8, value),
            0x1800..=0x1801 => self.0.ym2.write_port((address & 1) as u8, value),
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.0.soundlatch_nmi
    }

    fn irq(&mut self) -> bool {
        self.0.ym2.irq()
    }
}

// ============================================================================
// Driver Implementation
// ============================================================================

/// Data East Karnov / Wonder Planet / Chelnov arcade board driver.
pub struct KarnovBoard {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    mcu: Mcs51Cpu,
    audio_cpu: Cpu6502,
    state: KarnovState,
    screen: DecoScreen,
    mixer: AudioMixer,
    audio_sample_frac: u64,
    m68k_rem: u64,
    mcu_rem: u64,
    audio_rem: u64,
}

impl KarnovBoard {
    /// Creates a new Karnov hardware board instance from `rom_set` and `config`.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let mcu_rom = rom_set.require_region("mcu")?.to_vec();
        let char_rom = rom_set.require_region("char")?;
        let tile_rom = rom_set.require_region("tiles")?;
        let spr_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;

        let char_gfx = decode_karnov_chars(char_rom);
        let bg_gfx = decode_karnov_tiles(tile_rom);
        let spr_gfx = decode_karnov_tiles(spr_rom);

        let mut palette = Palette::new(1024);
        init_rmc3_palette_from_prom(&mut palette, proms);

        let variant = KarnovVariant::from_shortname(rom_set.desc.shortname);

        let state = KarnovState {
            variant,
            main_rom,
            audio_rom,
            mcu_rom,
            char_gfx,
            bg_gfx,
            spr_gfx,
            palette,
            main_ram: vec![0; 0x4000],
            spriteram: vec![0; 0x800],
            buffered_spriteram: vec![0; 0x800],
            tx_vram: vec![0; 0x400],
            bg_vram: vec![0; 0x400],
            scroll: [0; 2],
            spritegen: DecoKarnSprites::new(),
            in_vblank: false,
            vint_en: false,
            irq6: false,
            irq7: false,
            mcu_p0: 0xFF,
            mcu_p1: 0xFF,
            mcu_p2: 0xFF,
            mcu_to_maincpu: 0,
            maincpu_to_mcu: 0,
            mcu_int0: false,
            mcu_int1: false,
            coin_state: false,
            audio_ram: vec![0; 0x600],
            soundlatch: 0,
            soundlatch_nmi: false,
            ym1: Ym2203::new(),
            ym2: Opl::ym3526(),
            ym1_rem: 0,
            ym2_rem: 0,
            ym1_buf: Vec::with_capacity(1024),
            ym2_buf: Vec::with_capacity(1024),
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: M68kCpu::new(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8751),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            state,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_frac: 0,
            m68k_rem: 0,
            mcu_rem: 0,
            audio_rem: 0,
        };
        board.reset();
        Ok(board)
    }
}

/// Registry constructor for [`KarnovBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(KarnovBoard::new(rom_set, config)?))
}

impl ArcadeDriver for KarnovBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC68000 @ 10 MHz | i8751 @ 8 MHz | 6502 @ 1.5 MHz | YM2203 + YM3526 | RM-C3".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.update_coin_irq();
        self.state.ym1_buf.clear();
        self.state.ym2_buf.clear();

        let speed_pct = u64::from(self.state.cfg.cpu_speed_percent.clamp(25, 400));
        // 60 Hz frames start at VBLANK, which lasts 2500 us (`karnov.cpp`); its rising edge raises
        // IRQ7 when enabled, not at power on. The 68000 runs on the frame grid.
        let (m68k_start, m68k_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), (M68K_HZ * speed_pct) / 100, 60, 1);
        let m68k_span = m68k_end as i64 - m68k_start;
        let slices = i64::from(TOTAL_SLICES);
        let vblank_slices = i64::from(TOTAL_SLICES) * 2500 * 60 / 1_000_000;
        if m68k_start >= 0 && self.state.vint_en {
            self.state.irq7 = true;
        }
        let denom = u64::from(TOTAL_SLICES) * 60;
        let mcu_denom = denom * 12;

        for slice in 0..TOTAL_SLICES {
            self.state.in_vblank = i64::from(slice) < vblank_slices;

            // Advance M68000.
            let m68k_target = (m68k_start + m68k_span * (i64::from(slice) + 1) / slices) as u64;
            {
                let mut bus = KarnovM68kBus(&mut self.state);
                self.main_cpu.run(&mut bus, m68k_target);
            }

            // Advance i8751 MCU tightly alongside M68000.
            let mcu_num = MCU_OSC_HZ + self.mcu_rem;
            let mcu_step = mcu_num / mcu_denom;
            self.mcu_rem = mcu_num % mcu_denom;
            let mcu_target = self.mcu.cycles().wrapping_add(mcu_step);
            {
                let mut bus = KarnovMcuBus(&mut self.state);
                self.mcu.run(&mut bus, mcu_target);
            }

            // Advance 6502 audio CPU and sound chips.
            let aud_num = AUDIO_HZ + self.audio_rem;
            let aud_step = aud_num / denom;
            self.audio_rem = aud_num % denom;
            let aud_start = self.audio_cpu.cycles();
            let aud_target = aud_start.wrapping_add(aud_step);
            {
                let mut bus = KarnovAudioBus(&mut self.state);
                while self.audio_cpu.cycles() < aud_target {
                    self.audio_cpu.step(&mut bus);
                }
            }
            let elapsed_audio = self.audio_cpu.cycles().wrapping_sub(aud_start);
            self.state.step_sound_chips(elapsed_audio, render_audio);
        }

        if render_video {
            self.state.render(&mut self.screen);
        }

        // Exact audio frame output sizing.
        let total = u64::from(self.mixer.sample_rate()) + self.audio_sample_frac;
        let out_frames = (total / 60) as usize;
        self.audio_sample_frac = total % 60;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            // Balance per MAME routing: YM2203 0.25, YM3526 1.0.
            self.mixer.mix_resampled_mono(&self.state.ym1_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.state.ym2_buf, route(1.0, OPL));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu = M68kCpu::new();
        {
            let mut bus = KarnovM68kBus(&mut self.state);
            self.main_cpu.reset(&mut bus);
        }
        self.mcu = Mcs51Cpu::new(Mcs51Model::I8751);
        self.audio_cpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.mixer.reset();
        self.audio_sample_frac = 0;
        self.m68k_rem = 0;
        self.mcu_rem = 0;
        self.audio_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KRNV", 1, |io, _| {
            self.main_cpu.state(io);
            self.mcu.state(io);
            self.audio_cpu.state(io);
            self.state.main_ram.state(io);
            self.state.spriteram.state(io);
            self.state.buffered_spriteram.state(io);
            self.state.tx_vram.state(io);
            self.state.bg_vram.state(io);
            self.state.scroll.state(io);
            self.state.spritegen.state(io);
            self.state.in_vblank.state(io);
            self.state.vint_en.state(io);
            self.state.irq6.state(io);
            self.state.irq7.state(io);
            self.state.mcu_p0.state(io);
            self.state.mcu_p1.state(io);
            self.state.mcu_p2.state(io);
            self.state.mcu_to_maincpu.state(io);
            self.state.maincpu_to_mcu.state(io);
            self.state.mcu_int0.state(io);
            self.state.mcu_int1.state(io);
            self.state.coin_state.state(io);
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_nmi.state(io);
            self.state.ym1.state(io);
            self.state.ym2.state(io);
            self.state.ym1_rem.state(io);
            self.state.ym2_rem.state(io);
            self.mixer.state(io);
            self.audio_sample_frac.state(io);
            self.m68k_rem.state(io);
            self.mcu_rem.state(io);
            self.audio_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}
