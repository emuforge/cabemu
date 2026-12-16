//! Static ROM set descriptors for the Data East Vapor Trail / Kuhga (`vaportra`)
//! DECO 16-bit 68000 hardware family (4 sets from audited MAME `mame0289`
//! `src/mame/dataeast/vaportra.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::vaportra::DRIVER_ID;

const VAPORTRA_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 240, refresh_hz: 58.0, orientation: Orientation::Rotate270 };

static VAPORTRA_AUDIO: &[RomEntry] = &[RomEntry {
    name: "fj04",
    size: 0x1_0000,
    crc32: 0xe9ae_df9b,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static VAPORTRA_TILES1: &[RomEntry] = &[RomEntry {
    name: "vtmaa00.bin",
    size: 0x8_0000,
    crc32: 0x0330_e13b,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static VAPORTRA_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "vtmaa02.bin",
        size: 0x8_0000,
        crc32: 0x091f_f98e,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vtmaa01.bin",
        size: 0x8_0000,
        crc32: 0xc217_a31b,
        offset: 0x8_0000,
        flags: RomFlags::NONE,
    },
];

static VAPORTRA_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "vtmaa03.bin",
        size: 0x8_0000,
        crc32: 0x1a30_bf81,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vtmaa04.bin",
        size: 0x8_0000,
        crc32: 0xb713_e9cc,
        offset: 0x8_0000,
        flags: RomFlags::NONE,
    },
];

static VAPORTRA_OKI1: &[RomEntry] = &[RomEntry {
    name: "fj06",
    size: 0x2_0000,
    crc32: 0x6e98_a235,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static VAPORTRA_OKI2: &[RomEntry] = &[RomEntry {
    name: "fj05",
    size: 0x2_0000,
    crc32: 0x39cd_a2b5,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static VAPORTRA_PROMS: &[RomEntry] = &[RomEntry {
    name: "fj-27.bin",
    size: 0x0200,
    crc32: 0x6504_5742,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

static VAPORTRA_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "pal16l8a.6l",
        size: 0x0104,
        crc32: 0xee74_8e8f,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16l8b.13g",
        size: 0x0104,
        crc32: 0x6da1_3bda,
        offset: 0x0200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16l8b.13h",
        size: 0x0104,
        crc32: 0x62a9_e098,
        offset: 0x0400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16l8b.14g",
        size: 0x0104,
        crc32: 0x0367_68aa,
        offset: 0x0600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16l8b.14h",
        size: 0x0104,
        crc32: 0xbf42_1fce,
        offset: 0x0800,
        flags: RomFlags::OPTIONAL,
    },
];

// --- vaportra (World revision 1) ---

static VAPORTRA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fl_02-1.bin",
        size: 0x2_0000,
        crc32: 0x9ae3_6095,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl_00-1.bin",
        size: 0x2_0000,
        crc32: 0xc08c_c048,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl_03.bin",
        size: 0x2_0000,
        crc32: 0x80bd_2844,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl_01.bin",
        size: 0x2_0000,
        crc32: 0x9474_b085,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static VAPORTRA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: VAPORTRA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: VAPORTRA_AUDIO,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI2 },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: VAPORTRA_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0a00, fill_byte: 0x00, entries: VAPORTRA_PLDS },
];

static VAPORTRA_DESC: RomSetDesc = RomSetDesc {
    shortname: "vaportra",
    parent: None,
    bios: None,
    description: "Vapor Trail - Hyper Offence Formation (World revision 1)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: VAPORTRA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VAPORTRA_REGIONS,
};

// --- vaportra3 (World revision 3?) ---

static VAPORTRA3_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fl02-3.bin",
        size: 0x2_0000,
        crc32: 0x6c59_be54,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl00-3.bin",
        size: 0x2_0000,
        crc32: 0x69f8_bef4,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl_03.bin",
        size: 0x2_0000,
        crc32: 0x80bd_2844,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl_01.bin",
        size: 0x2_0000,
        crc32: 0x9474_b085,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static VAPORTRA3_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "fl23",
        size: 0x2_0000,
        crc32: 0x6089_f9e7,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl25",
        size: 0x2_0000,
        crc32: 0x3989_290a,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl24",
        size: 0x2_0000,
        crc32: 0x4155_1bfa,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fl26",
        size: 0x2_0000,
        crc32: 0xdc67_fa5c,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static VAPORTRA3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: VAPORTRA3_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: VAPORTRA_AUDIO,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: VAPORTRA3_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI2 },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: VAPORTRA_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0a00, fill_byte: 0x00, entries: VAPORTRA_PLDS },
];

static VAPORTRA3_DESC: RomSetDesc = RomSetDesc {
    shortname: "vaportra3",
    parent: Some("vaportra"),
    bios: None,
    description: "Vapor Trail - Hyper Offence Formation (World revision 3?)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: VAPORTRA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VAPORTRA3_REGIONS,
};

// --- vaportrau (US) ---

static VAPORTRAU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fj02",
        size: 0x2_0000,
        crc32: 0xa2af_fb73,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fj00",
        size: 0x2_0000,
        crc32: 0xef05_e07b,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fj03",
        size: 0x2_0000,
        crc32: 0x4489_3379,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fj01",
        size: 0x2_0000,
        crc32: 0x97fb_c107,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static VAPORTRAU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: VAPORTRAU_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: VAPORTRA_AUDIO,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI2 },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: VAPORTRA_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0a00, fill_byte: 0x00, entries: VAPORTRA_PLDS },
];

static VAPORTRAU_DESC: RomSetDesc = RomSetDesc {
    shortname: "vaportrau",
    parent: Some("vaportra"),
    bios: None,
    description: "Vapor Trail - Hyper Offence Formation (US)",
    year: "1989",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: VAPORTRA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VAPORTRAU_REGIONS,
};

// --- kuhga (Japan revision 3) ---

static KUHGA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fp02-3.bin",
        size: 0x2_0000,
        crc32: 0xd070_5ef4,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fp00-3.bin",
        size: 0x2_0000,
        crc32: 0x1da9_2e48,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fp03.bin",
        size: 0x2_0000,
        crc32: 0xea0d_a0f1,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fp01.bin",
        size: 0x2_0000,
        crc32: 0xe3ec_be86,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static KUHGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8_0000, fill_byte: 0xFF, entries: KUHGA_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: VAPORTRA_AUDIO,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: VAPORTRA_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x4_0000, fill_byte: 0x00, entries: VAPORTRA_OKI2 },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: VAPORTRA_PROMS },
];

static KUHGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "kuhga",
    parent: Some("vaportra"),
    bios: None,
    description: "Kuhga - Operation Code 'Vapor Trail' (Japan revision 3)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: VAPORTRA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KUHGA_REGIONS,
};

/// All registered ROM sets for the Data East Vapor Trail / Kuhga board family.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&VAPORTRA_DESC, &VAPORTRA3_DESC, &VAPORTRAU_DESC, &KUHGA_DESC];
