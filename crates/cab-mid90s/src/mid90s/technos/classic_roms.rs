//! Static ROM set descriptors for early Technos Japan arcade board families
//! (14 sets across 6 hardware families from audited MAME `mame0289` BSD-3-Clause
//! sources: `battlane.cpp`, `bogeyman.cpp`, `tagteam.cpp`, `mystston.cpp`,
//! `dogfgt.cpp`, and `ssozumo.cpp`).
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver ID for Battle Lane! Vol. 5 (`battlane.cpp`).
pub const DRIVER_BATTLANE: &str = "technos_battlane";
/// Driver ID for Bogey Manor (`bogeyman.cpp`).
pub const DRIVER_BOGEYMAN: &str = "technos_bogeyman";
/// Driver ID for The Big Pro Wrestling! / Tag Team Wrestling (`tagteam.cpp`).
pub const DRIVER_TAGTEAM: &str = "technos_tagteam";
/// Driver ID for Mysterious Stones (`mystston.cpp`).
pub const DRIVER_MYSTSTON: &str = "technos_mystston";
/// Driver ID for Acrobatic Dog-Fight (`dogfgt.cpp`).
pub const DRIVER_DOGFGT: &str = "technos_dogfgt";
/// Driver ID for Syusse Oozumou (`ssozumo.cpp`).
pub const DRIVER_SSOZUMO: &str = "technos_ssozumo";

/// Exact refresh rate of the 12 MHz / 2 DECO/Technos video CRTC (`384 x 272` total).
pub const DECO_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0);

const SCREEN_BATTLANE: ScreenSpec =
    ScreenSpec { width: 240, height: 256, refresh_hz: 60.0, orientation: Orientation::Rotate90 };

const SCREEN_BOGEYMAN: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DECO_REFRESH_HZ,
    orientation: Orientation::Rotate180,
};

const SCREEN_ROT270_256X240: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DECO_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const SCREEN_DOGFGT: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DECO_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// =============================================================================
// 1. Battle Lane! Vol. 5 (battlane.cpp) - 3 sets
// =============================================================================

static BATTLANE_USER1: &[RomEntry] = &[RomEntry {
    name: "da00-5",
    size: 0x8000,
    crc32: 0x85b4_ed73,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BATTLANE_MAIN: &[RomEntry] = &[RomEntry {
    name: "da01-5",
    size: 0x8000,
    crc32: 0x7a6c_3f02,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BATTLANE_SUB: &[RomEntry] = &[RomEntry {
    name: "da02-2",
    size: 0x8000,
    crc32: 0x69d8_dafe,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BATTLANE_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "da05",
        size: 0x8000,
        crc32: 0x8348_29d4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "da04",
        size: 0x8000,
        crc32: 0xf083_fd4c,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "da03",
        size: 0x8000,
        crc32: 0xcf18_7f25,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BATTLANE_TILES: &[RomEntry] = &[
    RomEntry {
        name: "da06",
        size: 0x8000,
        crc32: 0x9c6a_51b3,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "da07",
        size: 0x4000,
        crc32: 0x56df_4077,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static BATTLANE_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7h",
        size: 0x0020,
        crc32: 0xb993_3663,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s123.9n",
        size: 0x0020,
        crc32: 0x0649_1e53,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
];

static BATTLANE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "user1", total_size: 0x8000, fill_byte: 0xFF, entries: BATTLANE_USER1 },
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BATTLANE_MAIN },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: BATTLANE_SUB },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BATTLANE_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0c000, fill_byte: 0x00, entries: BATTLANE_TILES },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: BATTLANE_PROMS },
];

static BATTLANE_DESC: RomSetDesc = RomSetDesc {
    shortname: "battlane",
    parent: None,
    bios: None,
    description: "Battle Lane! Vol. 5 (set 1)",
    year: "1986",
    manufacturer: "Technos Japan (Taito license)",
    driver_id: DRIVER_BATTLANE,
    screen: SCREEN_BATTLANE,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BATTLANE_REGIONS,
};

static BATTLANE2_USER1: &[RomEntry] = &[RomEntry {
    name: "da00-3",
    size: 0x8000,
    crc32: 0x7a0a_5d58,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BATTLANE2_MAIN: &[RomEntry] = &[RomEntry {
    name: "da01-3",
    size: 0x8000,
    crc32: 0xd9e4_0800,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BATTLANE2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "user1", total_size: 0x8000, fill_byte: 0xFF, entries: BATTLANE2_USER1 },
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BATTLANE2_MAIN,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: BATTLANE_SUB },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BATTLANE_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0c000, fill_byte: 0x00, entries: BATTLANE_TILES },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: BATTLANE_PROMS },
];

static BATTLANE2_DESC: RomSetDesc = RomSetDesc {
    shortname: "battlane2",
    parent: Some("battlane"),
    bios: None,
    description: "Battle Lane! Vol. 5 (set 2)",
    year: "1986",
    manufacturer: "Technos Japan (Taito license)",
    driver_id: DRIVER_BATTLANE,
    screen: SCREEN_BATTLANE,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BATTLANE2_REGIONS,
};

static BATTLANE3_USER1: &[RomEntry] = &[RomEntry {
    name: "bl_04.rom",
    size: 0x8000,
    crc32: 0x5681_564c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BATTLANE3_MAIN: &[RomEntry] = &[RomEntry {
    name: "bl_05.rom",
    size: 0x8000,
    crc32: 0x001c_4bbe,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BATTLANE3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "user1", total_size: 0x8000, fill_byte: 0xFF, entries: BATTLANE3_USER1 },
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BATTLANE3_MAIN,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: BATTLANE_SUB },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: BATTLANE_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x0c000, fill_byte: 0x00, entries: BATTLANE_TILES },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: BATTLANE_PROMS },
];

static BATTLANE3_DESC: RomSetDesc = RomSetDesc {
    shortname: "battlane3",
    parent: Some("battlane"),
    bios: None,
    description: "Battle Lane! Vol. 5 (set 3)",
    year: "1986",
    manufacturer: "Technos Japan (Taito license)",
    driver_id: DRIVER_BATTLANE,
    screen: SCREEN_BATTLANE,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BATTLANE3_REGIONS,
};

// =============================================================================
// 2. Bogey Manor (bogeyman.cpp) - 1 set
// =============================================================================

static BOGEYMAN_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "j20.c14",
        size: 0x4000,
        crc32: 0xea90_d637,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j10.c15",
        size: 0x4000,
        crc32: 0x0a8f_218d,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j00.c17",
        size: 0x4000,
        crc32: 0x5d48_6de9,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

// j60.c17 is 0x2000 bytes on disk; BogeymanBoard unpacks it across 0x8000 and 0xA000 (ROM_CONTINUE).
static BOGEYMAN_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "j70.h15",
        size: 0x4000,
        crc32: 0xfdc7_87bf,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j60.c17",
        size: 0x2000,
        crc32: 0xcc03_ceb2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BOGEYMAN_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "j30.c9",
        size: 0x4000,
        crc32: 0x41af_81c0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j40.c7",
        size: 0x4000,
        crc32: 0x8b43_8421,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j50.c5",
        size: 0x4000,
        crc32: 0xb507_157f,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

// ja0.h10 is 0x4000 bytes on disk; BogeymanBoard unpacks 4x 0x1000 slices to 0x8000/A000/C000/E000.
static BOGEYMAN_TILES: &[RomEntry] = &[
    RomEntry {
        name: "j90.h12",
        size: 0x4000,
        crc32: 0x46b2_d4d0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "j80.h13",
        size: 0x4000,
        crc32: 0x77eb_d0a4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ja0.h10",
        size: 0x4000,
        crc32: 0xf2aa_05ed,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BOGEYMAN_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "82s129.5k",
        size: 0x0100,
        crc32: 0x4a7c_5367,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.6k",
        size: 0x0100,
        crc32: 0xb612_7713,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];

static BOGEYMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BOGEYMAN_MAIN },
    RomRegionDesc { name: "chars", total_size: 0x10000, fill_byte: 0x00, entries: BOGEYMAN_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: BOGEYMAN_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x10000, fill_byte: 0x00, entries: BOGEYMAN_TILES },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: BOGEYMAN_PROMS },
];

static BOGEYMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "bogeyman",
    parent: None,
    bios: None,
    description: "Bogey Manor",
    year: "1985",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_BOGEYMAN,
    screen: SCREEN_BOGEYMAN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOGEYMAN_REGIONS,
};

// =============================================================================
// 3. The Big Pro Wrestling! / Tag Team Wrestling (tagteam.cpp) - 3 sets
// =============================================================================

static BIGPROWR_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bf00-1.20",
        size: 0x2000,
        crc32: 0x8aba_32c9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf01.33",
        size: 0x2000,
        crc32: 0x0a41_f3ae,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf02.34",
        size: 0x2000,
        crc32: 0xa28b_0a0e,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf03.46",
        size: 0x2000,
        crc32: 0xd4cf_7ec7,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BIGPROWR_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "bf4.8",
        size: 0x2000,
        crc32: 0x0558_e1d8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf5.7",
        size: 0x2000,
        crc32: 0xc107_3f24,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf6.6",
        size: 0x2000,
        crc32: 0x208c_d081,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf7.3",
        size: 0x2000,
        crc32: 0x34a0_33dc,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf8.2",
        size: 0x2000,
        crc32: 0xeafe_8056,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf9.1",
        size: 0x2000,
        crc32: 0xd589_ce1b,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BIGPROWR_GFX: &[RomEntry] = &[
    RomEntry {
        name: "bf10.89",
        size: 0x2000,
        crc32: 0xb186_8746,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf11.94",
        size: 0x2000,
        crc32: 0xc3fe_99c1,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf12.103",
        size: 0x2000,
        crc32: 0xc871_7a46,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf13.91",
        size: 0x2000,
        crc32: 0x23ee_34d3,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf14.95",
        size: 0x2000,
        crc32: 0xa672_1142,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf15.105",
        size: 0x2000,
        crc32: 0x60ae_1078,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf16.93",
        size: 0x2000,
        crc32: 0xd33d_c245,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf17.96",
        size: 0x2000,
        crc32: 0xccf4_2380,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf18.107",
        size: 0x2000,
        crc32: 0xfd6f_006d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BIGPROWR_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "fko.8",
        size: 0x0020,
        crc32: 0xb6ee_1483,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fjo.25",
        size: 0x0020,
        crc32: 0x24da_2b63,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
];

static BIGPROWR_PLDS: &[RomEntry] = &[RomEntry {
    name: "pal16r4.ic57",
    size: 0x0104,
    crc32: 0,
    offset: 0x0000,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];

static BIGPROWR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BIGPROWR_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BIGPROWR_AUDIO,
    },
    RomRegionDesc { name: "gfx", total_size: 0x12000, fill_byte: 0x00, entries: BIGPROWR_GFX },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: BIGPROWR_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0104, fill_byte: 0x00, entries: BIGPROWR_PLDS },
];

static BIGPROWR_DESC: RomSetDesc = RomSetDesc {
    shortname: "bigprowr",
    parent: None,
    bios: None,
    description: "The Big Pro Wrestling! (set 1)",
    year: "1983",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_TAGTEAM,
    screen: SCREEN_ROT270_256X240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BIGPROWR_REGIONS,
};

static BIGPROWRA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "xa-0.ic20",
        size: 0x2000,
        crc32: 0x4f71_1b0a,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "xa-1.ic33",
        size: 0x2000,
        crc32: 0x5471_efc3,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "xa-2.ic34",
        size: 0x2000,
        crc32: 0x353e_d84f,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "xa-3.ic46",
        size: 0x2000,
        crc32: 0x4f1b_7203,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BIGPROWRA_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "bf04-.ic8",
        size: 0x2000,
        crc32: 0x0558_e1d8,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf05-.ic7",
        size: 0x2000,
        crc32: 0xc107_3f24,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf06-.ic6",
        size: 0x2000,
        crc32: 0x208c_d081,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf07-.ic3",
        size: 0x2000,
        crc32: 0x34a0_33dc,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf08-.ic2",
        size: 0x2000,
        crc32: 0xeafe_8056,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf09-.ic1",
        size: 0x2000,
        crc32: 0xd589_ce1b,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BIGPROWRA_GFX: &[RomEntry] = &[
    RomEntry {
        name: "x-1.ic89",
        size: 0x2000,
        crc32: 0x4816_5902,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf11-.ic94",
        size: 0x2000,
        crc32: 0xc3fe_99c1,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf12-.ic103",
        size: 0x2000,
        crc32: 0xc871_7a46,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x-2.ic91",
        size: 0x2000,
        crc32: 0xecfa_581d,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf14-.ic95",
        size: 0x2000,
        crc32: 0xa672_1142,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf15-.ic105",
        size: 0x2000,
        crc32: 0x60ae_1078,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x-3.ic93",
        size: 0x2000,
        crc32: 0x75ee_5705,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf17-.ic96",
        size: 0x2000,
        crc32: 0xccf4_2380,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf18-.ic107",
        size: 0x2000,
        crc32: 0xfd6f_006d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static BIGPROWRA_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "fko.ic8",
        size: 0x0020,
        crc32: 0xb6ee_1483,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fjo.ic25",
        size: 0x0020,
        crc32: 0x24da_2b63,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
];

static BIGPROWRA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BIGPROWRA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BIGPROWRA_AUDIO,
    },
    RomRegionDesc { name: "gfx", total_size: 0x12000, fill_byte: 0x00, entries: BIGPROWRA_GFX },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: BIGPROWRA_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0104, fill_byte: 0x00, entries: BIGPROWR_PLDS },
];

static BIGPROWRA_DESC: RomSetDesc = RomSetDesc {
    shortname: "bigprowra",
    parent: Some("bigprowr"),
    bios: None,
    description: "The Big Pro Wrestling! (set 2)",
    year: "1983",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_TAGTEAM,
    screen: SCREEN_ROT270_256X240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BIGPROWRA_REGIONS,
};

static TAGTEAM_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "prowbf0.bin",
        size: 0x2000,
        crc32: 0x6ec3_afae,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf1.bin",
        size: 0x2000,
        crc32: 0xb8fd_d176,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf2.bin",
        size: 0x2000,
        crc32: 0x3d33_a923,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf3.bin",
        size: 0x2000,
        crc32: 0x5184_75d2,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static TAGTEAM_GFX: &[RomEntry] = &[
    RomEntry {
        name: "prowbf10.bin",
        size: 0x2000,
        crc32: 0x4816_5902,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf11.94",
        size: 0x2000,
        crc32: 0xc3fe_99c1,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf12.bin",
        size: 0x2000,
        crc32: 0x69de_1ea2,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf13.bin",
        size: 0x2000,
        crc32: 0xecfa_581d,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf14.95",
        size: 0x2000,
        crc32: 0xa672_1142,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf15.bin",
        size: 0x2000,
        crc32: 0xd0de_7e03,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf16.bin",
        size: 0x2000,
        crc32: 0x75ee_5705,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bf17.96",
        size: 0x2000,
        crc32: 0xccf4_2380,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prowbf18.bin",
        size: 0x2000,
        crc32: 0xe73a_4bba,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static TAGTEAM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: TAGTEAM_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BIGPROWR_AUDIO,
    },
    RomRegionDesc { name: "gfx", total_size: 0x12000, fill_byte: 0x00, entries: TAGTEAM_GFX },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: BIGPROWR_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0104, fill_byte: 0x00, entries: BIGPROWR_PLDS },
];

static TAGTEAM_DESC: RomSetDesc = RomSetDesc {
    shortname: "tagteam",
    parent: Some("bigprowr"),
    bios: None,
    description: "Tag Team Wrestling",
    year: "1983",
    manufacturer: "Technos Japan (Data East license)",
    driver_id: DRIVER_TAGTEAM,
    screen: SCREEN_ROT270_256X240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TAGTEAM_REGIONS,
};

// =============================================================================
// 4. Mysterious Stones (mystston.cpp) - 3 sets
// =============================================================================

static MYSTSTON_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "rom6.bin",
        size: 0x2000,
        crc32: 0x7bd9_c6cd,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom5.bin",
        size: 0x2000,
        crc32: 0xa83f_04a6,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom4.bin",
        size: 0x2000,
        crc32: 0x46c7_3714,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom3.bin",
        size: 0x2000,
        crc32: 0x34f8_b8a3,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom2.bin",
        size: 0x2000,
        crc32: 0xbfd2_2cfc,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom1.bin",
        size: 0x2000,
        crc32: 0xfb16_3e38,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTON_FGTILES: &[RomEntry] = &[
    RomEntry {
        name: "ms6",
        size: 0x2000,
        crc32: 0x85c8_3806,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms9",
        size: 0x2000,
        crc32: 0xb146_c6ab,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms7",
        size: 0x2000,
        crc32: 0xd025_f84d,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms10",
        size: 0x2000,
        crc32: 0xd850_15b5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms8",
        size: 0x2000,
        crc32: 0x5376_5d89,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms11",
        size: 0x2000,
        crc32: 0x919e_e527,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTON_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "ms12",
        size: 0x2000,
        crc32: 0x72d8_331d,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms13",
        size: 0x2000,
        crc32: 0x845a_1f9b,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms14",
        size: 0x2000,
        crc32: 0x8228_74b0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms15",
        size: 0x2000,
        crc32: 0x4594_e53c,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms16",
        size: 0x2000,
        crc32: 0x2f47_0b0f,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ms17",
        size: 0x2000,
        crc32: 0x3896_6d1b,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTON_PROMS: &[RomEntry] = &[RomEntry {
    name: "ic61",
    size: 0x0020,
    crc32: 0xe802_d6cf,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MYSTSTON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: MYSTSTON_MAIN },
    RomRegionDesc {
        name: "fgtiles_sprites",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: MYSTSTON_FGTILES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: MYSTSTON_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: MYSTSTON_PROMS },
];

static MYSTSTON_DESC: RomSetDesc = RomSetDesc {
    shortname: "mystston",
    parent: None,
    bios: None,
    description: "Mysterious Stones: Dr. John's Adventure",
    year: "1984",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_MYSTSTON,
    screen: SCREEN_ROT270_256X240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MYSTSTON_REGIONS,
};

static MYSTSTONO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bb00.ic102",
        size: 0x2000,
        crc32: 0x6dac_c05f,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw01.ic90",
        size: 0x2000,
        crc32: 0xa354_6df7,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw02.ic76",
        size: 0x2000,
        crc32: 0x43bc_6182,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw03.ic75",
        size: 0x2000,
        crc32: 0x9322_222b,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw04.ic62",
        size: 0x2000,
        crc32: 0x47ce_fe9b,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw05.ic61",
        size: 0x2000,
        crc32: 0xb37a_e12b,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTONO_FGTILES: &[RomEntry] = &[
    RomEntry {
        name: "bw06.ic105",
        size: 0x2000,
        crc32: 0x85c8_3806,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw09.ic93",
        size: 0x2000,
        crc32: 0xb146_c6ab,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw07.ic107",
        size: 0x2000,
        crc32: 0xd025_f84d,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw10.ic95",
        size: 0x2000,
        crc32: 0xd850_15b5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw08.ic109",
        size: 0x2000,
        crc32: 0x5376_5d89,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw11.ic97",
        size: 0x2000,
        crc32: 0x919e_e527,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTONO_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "bw12.ic15",
        size: 0x2000,
        crc32: 0x72d8_331d,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw13.ic20",
        size: 0x2000,
        crc32: 0x845a_1f9b,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw14.ic24",
        size: 0x2000,
        crc32: 0x8228_74b0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw15.ic29",
        size: 0x2000,
        crc32: 0x4594_e53c,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw16.ic34",
        size: 0x2000,
        crc32: 0x2f47_0b0f,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bw17.ic38",
        size: 0x2000,
        crc32: 0x3896_6d1b,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTONO_PROMS: &[RomEntry] = &[RomEntry {
    name: "hlo.ic61",
    size: 0x0020,
    crc32: 0xe802_d6cf,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MYSTSTONO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MYSTSTONO_MAIN,
    },
    RomRegionDesc {
        name: "fgtiles_sprites",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: MYSTSTONO_FGTILES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: MYSTSTONO_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: MYSTSTONO_PROMS },
];

static MYSTSTONO_DESC: RomSetDesc = RomSetDesc {
    shortname: "myststono",
    parent: Some("mystston"),
    bios: None,
    description: "Mysterious Stones: Dr. Kick in Adventure",
    year: "1984",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_MYSTSTON,
    screen: SCREEN_ROT270_256X240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MYSTSTONO_REGIONS,
};

static MYSTSTONOI_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "14.bin",
        size: 0x2000,
        crc32: 0x78bf_2a58,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.bin",
        size: 0x2000,
        crc32: 0xa354_6df7,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.bin",
        size: 0x2000,
        crc32: 0x43bc_6182,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.bin",
        size: 0x2000,
        crc32: 0x9322_222b,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x2000,
        crc32: 0x47ce_fe9b,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bin",
        size: 0x2000,
        crc32: 0xb37a_e12b,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTONOI_FGTILES: &[RomEntry] = &[
    RomEntry {
        name: "18.bin",
        size: 0x2000,
        crc32: 0x85c8_3806,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.bin",
        size: 0x2000,
        crc32: 0xb146_c6ab,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.bin",
        size: 0x2000,
        crc32: 0xd025_f84d,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.bin",
        size: 0x2000,
        crc32: 0xd850_15b5,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.bin",
        size: 0x2000,
        crc32: 0x5376_5d89,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "17.bin",
        size: 0x2000,
        crc32: 0x919e_e527,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTONOI_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "1.bin",
        size: 0x2000,
        crc32: 0x72d8_331d,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.bin",
        size: 0x2000,
        crc32: 0x845a_1f9b,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x2000,
        crc32: 0x8228_74b0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x2000,
        crc32: 0x4594_e53c,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x2000,
        crc32: 0x2f47_0b0f,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bin",
        size: 0x2000,
        crc32: 0x3896_6d1b,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static MYSTSTONOI_PROMS: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x0020,
    crc32: 0xe802_d6cf,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MYSTSTONOI_PALS: &[RomEntry] = &[
    RomEntry {
        name: "pal10l8.bin",
        size: 0x002c,
        crc32: 0x2d4d_034c,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4-1.bin",
        size: 0x0104,
        crc32: 0xc575_55d0,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4-2.bin",
        size: 0x0104,
        crc32: 0xc575_55d0,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
];

static MYSTSTONOI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MYSTSTONOI_MAIN,
    },
    RomRegionDesc {
        name: "fgtiles_sprites",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: MYSTSTONOI_FGTILES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: MYSTSTONOI_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: MYSTSTONOI_PROMS },
    RomRegionDesc { name: "pals", total_size: 0x0104, fill_byte: 0x00, entries: MYSTSTONOI_PALS },
];

static MYSTSTONOI_DESC: RomSetDesc = RomSetDesc {
    shortname: "myststonoi",
    parent: Some("mystston"),
    bios: None,
    description: "Mysterious Stones: Dr. Kick in Adventure (Itisa PCB)",
    year: "1984",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_MYSTSTON,
    screen: SCREEN_ROT270_256X240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MYSTSTONOI_REGIONS,
};

// =============================================================================
// 5. Acrobatic Dog-Fight (dogfgt.cpp) - 3 sets
// =============================================================================

static DOGFGT_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bx00.52",
        size: 0x2000,
        crc32: 0xe602_a21c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx01.37",
        size: 0x2000,
        crc32: 0x4921_c4fb,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx02-5.36",
        size: 0x2000,
        crc32: 0xd11b_50c3,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx03-5.22",
        size: 0x2000,
        crc32: 0x0e48_13fb,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static DOGFGT_SUB: &[RomEntry] = &[
    RomEntry {
        name: "bx04.117",
        size: 0x2000,
        crc32: 0xf894_5f9d,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx05.118",
        size: 0x2000,
        crc32: 0x3ade_57ad,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx06.119",
        size: 0x2000,
        crc32: 0x4a3b_34cf,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx07.120",
        size: 0x2000,
        crc32: 0xae21_f907,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static DOGFGT_TILES: &[RomEntry] = &[
    RomEntry {
        name: "bx17.56",
        size: 0x2000,
        crc32: 0xfd32_45d7,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx18.57",
        size: 0x2000,
        crc32: 0x03a5_ef06,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx19.58",
        size: 0x2000,
        crc32: 0xf62a_16f4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static DOGFGT_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "bx08.128",
        size: 0x2000,
        crc32: 0x8bf4_1b27,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx09.127",
        size: 0x2000,
        crc32: 0xc3ea_6509,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx10.126",
        size: 0x2000,
        crc32: 0x474a_1c64,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx11.125",
        size: 0x2000,
        crc32: 0xba67_e382,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx12.124",
        size: 0x2000,
        crc32: 0x102c_0e1c,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx13.123",
        size: 0x2000,
        crc32: 0xca47_de34,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx14.122",
        size: 0x2000,
        crc32: 0x51b9_5bb4,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx15.121",
        size: 0x2000,
        crc32: 0xcf45_d025,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx16.120",
        size: 0x2000,
        crc32: 0xd193_3837,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static DOGFGT_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "bx20.52",
        size: 0x0020,
        crc32: 0x4e47_5f05,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx21.64",
        size: 0x0020,
        crc32: 0x5de4_319f,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
];

static DOGFGT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: DOGFGT_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: DOGFGT_SUB },
    RomRegionDesc { name: "tiles", total_size: 0x06000, fill_byte: 0x00, entries: DOGFGT_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x12000,
        fill_byte: 0x00,
        entries: DOGFGT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: DOGFGT_PROMS },
];

static DOGFGT_DESC: RomSetDesc = RomSetDesc {
    shortname: "dogfgt",
    parent: None,
    bios: None,
    description: "Acrobatic Dog-Fight",
    year: "1984",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_DOGFGT,
    screen: SCREEN_DOGFGT,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DOGFGT_REGIONS,
};

static DOGFGTU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bx00.52",
        size: 0x2000,
        crc32: 0xe602_a21c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx01-6.37",
        size: 0x2000,
        crc32: 0x8bb6_6399,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx02-7.36",
        size: 0x2000,
        crc32: 0xafaf_10e6,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx03-6.33",
        size: 0x2000,
        crc32: 0x51b2_0e8b,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static DOGFGTU_SUB: &[RomEntry] = &[
    RomEntry {
        name: "bx04-7.117",
        size: 0x2000,
        crc32: 0xc4c2_183b,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx05-7.118",
        size: 0x2000,
        crc32: 0xd9a7_05ab,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx06.119",
        size: 0x2000,
        crc32: 0x4a3b_34cf,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx07-7.120",
        size: 0x2000,
        crc32: 0x868d_f3dd,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static DOGFGTU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: DOGFGTU_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: DOGFGTU_SUB },
    RomRegionDesc { name: "tiles", total_size: 0x06000, fill_byte: 0x00, entries: DOGFGT_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x12000,
        fill_byte: 0x00,
        entries: DOGFGT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: DOGFGT_PROMS },
];

static DOGFGTU_DESC: RomSetDesc = RomSetDesc {
    shortname: "dogfgtu",
    parent: Some("dogfgt"),
    bios: None,
    description: "Acrobatic Dog-Fight (USA)",
    year: "1985",
    manufacturer: "Technos Japan (Data East USA license)",
    driver_id: DRIVER_DOGFGT,
    screen: SCREEN_DOGFGT,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DOGFGTU_REGIONS,
};

static DOGFGTJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bx00.52",
        size: 0x2000,
        crc32: 0xe602_a21c,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx01.37",
        size: 0x2000,
        crc32: 0x4921_c4fb,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx02.36",
        size: 0x2000,
        crc32: 0x91f1_b9b3,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bx03.22",
        size: 0x2000,
        crc32: 0x959e_bf93,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static DOGFGTJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: DOGFGTJ_MAIN },
    RomRegionDesc { name: "subcpu", total_size: 0x10000, fill_byte: 0xFF, entries: DOGFGT_SUB },
    RomRegionDesc { name: "tiles", total_size: 0x06000, fill_byte: 0x00, entries: DOGFGT_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x12000,
        fill_byte: 0x00,
        entries: DOGFGT_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: DOGFGT_PROMS },
];

static DOGFGTJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "dogfgtj",
    parent: Some("dogfgt"),
    bios: None,
    description: "But-ten Ohara's Suit-Cha Luck-a Dog-Fight (Japan)",
    year: "1984",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_DOGFGT,
    screen: SCREEN_DOGFGT,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DOGFGTJ_REGIONS,
};

// =============================================================================
// 6. Syusse Oozumou (ssozumo.cpp) - 1 set
// =============================================================================

static SSOZUMO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ic61.g01",
        size: 0x2000,
        crc32: 0x8696_8f46,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic60.g11",
        size: 0x2000,
        crc32: 0x1a51_43dd,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic59.g21",
        size: 0x2000,
        crc32: 0xd3df_04d7,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic58.g31",
        size: 0x2000,
        crc32: 0x0ee4_3a78,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic57.g41",
        size: 0x2000,
        crc32: 0xac77_aa4c,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static SSOZUMO_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "ic47.g50",
        size: 0x2000,
        crc32: 0xb64e_c829,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic46.g60",
        size: 0x2000,
        crc32: 0x630d_7380,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic45.g70",
        size: 0x2000,
        crc32: 0x1854_b657,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic44.g80",
        size: 0x2000,
        crc32: 0x40b9_a0da,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic43.g90",
        size: 0x2000,
        crc32: 0x2026_2064,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic42.ga0",
        size: 0x2000,
        crc32: 0x98d7_e998,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static SSOZUMO_FGTILES: &[RomEntry] = &[
    RomEntry {
        name: "ic22.gq0",
        size: 0x2000,
        crc32: 0xb4c7_e612,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic23.gr0",
        size: 0x2000,
        crc32: 0x90bb_9fda,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic21.gs0",
        size: 0x2000,
        crc32: 0xd8cd_5c78,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static SSOZUMO_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "ic69.gt0",
        size: 0x2000,
        crc32: 0x7711_16ca,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic59.gu0",
        size: 0x2000,
        crc32: 0x6803_5bfd,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic81.gv0",
        size: 0x2000,
        crc32: 0xcdda_1f9f,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static SSOZUMO_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ic06.gg0",
        size: 0x2000,
        crc32: 0xd234_2c50,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic05.gh0",
        size: 0x2000,
        crc32: 0x14a3_cb10,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic04.gi0",
        size: 0x2000,
        crc32: 0x1692_76c1,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic03.gj0",
        size: 0x2000,
        crc32: 0xe71b_9f28,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic02.gk0",
        size: 0x2000,
        crc32: 0x6e94_773c,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic29.gl0",
        size: 0x2000,
        crc32: 0x40f6_7cc4,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic28.gm0",
        size: 0x2000,
        crc32: 0x8c97_b1a2,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic27.gn0",
        size: 0x2000,
        crc32: 0xbe8b_b3dd,
        offset: 0x0e000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic26.go0",
        size: 0x2000,
        crc32: 0x9c09_8a2c,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic25.gp0",
        size: 0x2000,
        crc32: 0xf73f_8a76,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic44.gb0",
        size: 0x2000,
        crc32: 0xcdd7_f2eb,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic43.gc0",
        size: 0x2000,
        crc32: 0x7b4c_632e,
        offset: 0x16000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic42.gd0",
        size: 0x2000,
        crc32: 0xcd1c_8fe6,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic41.ge0",
        size: 0x2000,
        crc32: 0x9355_78d0,
        offset: 0x1a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic40.gf0",
        size: 0x2000,
        crc32: 0x5a3b_f1ba,
        offset: 0x1c000,
        flags: RomFlags::NONE,
    },
];

static SSOZUMO_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "ic33.gz0",
        size: 0x0020,
        crc32: 0x523d_29ad,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic30.gz2",
        size: 0x0020,
        crc32: 0x0de2_02e1,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic32.gz1",
        size: 0x0020,
        crc32: 0x6fbf_f4d2,
        offset: 0x0040,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic31.gz3",
        size: 0x0020,
        crc32: 0x18e7_fe63,
        offset: 0x0060,
        flags: RomFlags::NONE,
    },
];

static SSOZUMO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: SSOZUMO_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SSOZUMO_AUDIO,
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x06000,
        fill_byte: 0x00,
        entries: SSOZUMO_FGTILES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x06000,
        fill_byte: 0x00,
        entries: SSOZUMO_BGTILES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x1e000,
        fill_byte: 0x00,
        entries: SSOZUMO_SPRITES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0080, fill_byte: 0x00, entries: SSOZUMO_PROMS },
];

static SSOZUMO_DESC: RomSetDesc = RomSetDesc {
    shortname: "ssozumo",
    parent: None,
    bios: None,
    description: "Syusse Oozumou (Japan)",
    year: "1984",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_SSOZUMO,
    screen: SCREEN_ROT270_256X240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SSOZUMO_REGIONS,
};

/// All static ROM set descriptors for early Technos Japan classic boards (14 sets across 6 families).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &BATTLANE_DESC,
    &BATTLANE2_DESC,
    &BATTLANE3_DESC,
    &BOGEYMAN_DESC,
    &BIGPROWR_DESC,
    &BIGPROWRA_DESC,
    &TAGTEAM_DESC,
    &MYSTSTON_DESC,
    &MYSTSTONO_DESC,
    &MYSTSTONOI_DESC,
    &DOGFGT_DESC,
    &DOGFGTU_DESC,
    &DOGFGTJ_DESC,
    &SSOZUMO_DESC,
];
