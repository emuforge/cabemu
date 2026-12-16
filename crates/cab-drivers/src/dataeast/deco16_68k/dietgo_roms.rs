//! Static ROM set descriptors for the Data East Diet Go Go (`dietgo`) DECO 16-bit
//! 68000 hardware family (6 sets from audited MAME `mame0289` `src/mame/dataeast/dietgo.cpp`,
//! `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::dietgo::DRIVER_ID;

const DIETGO_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 58.0, orientation: Orientation::Horizontal };

static DIETGO_TILES: &[RomEntry] = &[RomEntry {
    name: "may-00.10a",
    size: 0x10_0000,
    crc32: 0x234d_1f8d,
    offset: 0x00_0000,
    flags: RomFlags::NONE,
}];

static DIETGO_SPRITES_NEW: &[RomEntry] = &[
    RomEntry {
        name: "may-04_w78_9235kd011.14a",
        size: 0x10_0000,
        crc32: 0xdedd_2dd3,
        offset: 0x00_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "may-05_w79_9235kd019.16a",
        size: 0x10_0000,
        crc32: 0xcb23_835f,
        offset: 0x10_0000,
        flags: RomFlags::NONE,
    },
];

static DIETGO_SPRITES_OLD: &[RomEntry] = &[
    RomEntry {
        name: "may-01.14a",
        size: 0x10_0000,
        crc32: 0x2da5_7d04,
        offset: 0x00_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "may-02.16a",
        size: 0x10_0000,
        crc32: 0x3a66_a713,
        offset: 0x10_0000,
        flags: RomFlags::NONE,
    },
];

static DIETGO_OKI: &[RomEntry] = &[RomEntry {
    name: "may-03.11l",
    size: 0x8_0000,
    crc32: 0xb6e4_2bae,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static DIETGO_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "pal16l8b_vd-00.6h",
        size: 0x0104,
        crc32: 0,
        offset: 0x0000,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "pal16l8b_vd-01.7h",
        size: 0x0104,
        crc32: 0,
        offset: 0x0200,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "pal16r6a_vd-02.11h",
        size: 0x0104,
        crc32: 0,
        offset: 0x0400,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
];

// --- dietgo (Europe v1.1 1992.09.26, set 1) ---

static DIETGO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jy_00-3.4h",
        size: 0x4_0000,
        crc32: 0xa863_ad0c,
        offset: 0x00_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jy_01-3.5h",
        size: 0x4_0000,
        crc32: 0xef24_3eda,
        offset: 0x00_0000,
        flags: RomFlags::SKIP_1,
    },
];

static DIETGO_AUDIO_EU: &[RomEntry] = &[RomEntry {
    name: "jy_02.14m",
    size: 0x1_0000,
    crc32: 0x4e34_92a5,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static DIETGO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8_0000, fill_byte: 0xFF, entries: DIETGO_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: DIETGO_AUDIO_EU,
    },
    RomRegionDesc { name: "tiles", total_size: 0x10_0000, fill_byte: 0x00, entries: DIETGO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20_0000,
        fill_byte: 0x00,
        entries: DIETGO_SPRITES_NEW,
    },
    RomRegionDesc { name: "oki", total_size: 0x8_0000, fill_byte: 0x00, entries: DIETGO_OKI },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: DIETGO_PLDS },
];

static DIETGO_DESC: RomSetDesc = RomSetDesc {
    shortname: "dietgo",
    parent: None,
    bios: None,
    description: "Diet Go Go (Europe v1.1 1992.09.26, set 1)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DIETGO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DIETGO_REGIONS,
};

// --- dietgoe (Europe v1.1 1992.09.26, set 2) ---

static DIETGOE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8_0000, fill_byte: 0xFF, entries: DIETGO_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: DIETGO_AUDIO_EU,
    },
    RomRegionDesc { name: "tiles", total_size: 0x10_0000, fill_byte: 0x00, entries: DIETGO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20_0000,
        fill_byte: 0x00,
        entries: DIETGO_SPRITES_OLD,
    },
    RomRegionDesc { name: "oki", total_size: 0x8_0000, fill_byte: 0x00, entries: DIETGO_OKI },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: DIETGO_PLDS },
];

static DIETGOE_DESC: RomSetDesc = RomSetDesc {
    shortname: "dietgoe",
    parent: Some("dietgo"),
    bios: None,
    description: "Diet Go Go (Europe v1.1 1992.09.26, set 2)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DIETGO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DIETGOE_REGIONS,
};

// --- dietgoea (Europe v1.1 1992.09.26, set 3) ---

static DIETGOEA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jy_00-2.4h",
        size: 0x4_0000,
        crc32: 0x014d_cf62,
        offset: 0x00_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jy_01-2.5h",
        size: 0x4_0000,
        crc32: 0x793e_bd83,
        offset: 0x00_0000,
        flags: RomFlags::SKIP_1,
    },
];

static DIETGOEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: DIETGOEA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: DIETGO_AUDIO_EU,
    },
    RomRegionDesc { name: "tiles", total_size: 0x10_0000, fill_byte: 0x00, entries: DIETGO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20_0000,
        fill_byte: 0x00,
        entries: DIETGO_SPRITES_OLD,
    },
    RomRegionDesc { name: "oki", total_size: 0x8_0000, fill_byte: 0x00, entries: DIETGO_OKI },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: DIETGO_PLDS },
];

static DIETGOEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "dietgoea",
    parent: Some("dietgo"),
    bios: None,
    description: "Diet Go Go (Europe v1.1 1992.09.26, set 3)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DIETGO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DIETGOEA_REGIONS,
};

// --- dietgoeb (Europe v1.1 1992.08.04) ---

static DIETGOEB_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jy_00-1.4h",
        size: 0x4_0000,
        crc32: 0x8bce_137d,
        offset: 0x00_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jy_01-1.5h",
        size: 0x4_0000,
        crc32: 0xeca5_0450,
        offset: 0x00_0000,
        flags: RomFlags::SKIP_1,
    },
];

static DIETGOEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: DIETGOEB_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: DIETGO_AUDIO_EU,
    },
    RomRegionDesc { name: "tiles", total_size: 0x10_0000, fill_byte: 0x00, entries: DIETGO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20_0000,
        fill_byte: 0x00,
        entries: DIETGO_SPRITES_OLD,
    },
    RomRegionDesc { name: "oki", total_size: 0x8_0000, fill_byte: 0x00, entries: DIETGO_OKI },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: DIETGO_PLDS },
];

static DIETGOEB_DESC: RomSetDesc = RomSetDesc {
    shortname: "dietgoeb",
    parent: Some("dietgo"),
    bios: None,
    description: "Diet Go Go (Europe v1.1 1992.08.04)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DIETGO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DIETGOEB_REGIONS,
};

// --- dietgou (USA v1.1 1992.09.26) ---

static DIETGOU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jx_00-.4h",
        size: 0x4_0000,
        crc32: 0x1a9d_e04f,
        offset: 0x00_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jx_01-.5h",
        size: 0x4_0000,
        crc32: 0x79c0_97c8,
        offset: 0x00_0000,
        flags: RomFlags::SKIP_1,
    },
];

static DIETGOU_AUDIO: &[RomEntry] = &[RomEntry {
    name: "jx_02.14m",
    size: 0x1_0000,
    crc32: 0x4e34_92a5,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static DIETGOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8_0000, fill_byte: 0xFF, entries: DIETGOU_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: DIETGOU_AUDIO,
    },
    RomRegionDesc { name: "tiles", total_size: 0x10_0000, fill_byte: 0x00, entries: DIETGO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20_0000,
        fill_byte: 0x00,
        entries: DIETGO_SPRITES_OLD,
    },
    RomRegionDesc { name: "oki", total_size: 0x8_0000, fill_byte: 0x00, entries: DIETGO_OKI },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: DIETGO_PLDS },
];

static DIETGOU_DESC: RomSetDesc = RomSetDesc {
    shortname: "dietgou",
    parent: Some("dietgo"),
    bios: None,
    description: "Diet Go Go (USA v1.1 1992.09.26)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DIETGO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DIETGOU_REGIONS,
};

// --- dietgoj (Japan v1.1 1992.09.26) ---

static DIETGOJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jw_00-2.4h",
        size: 0x4_0000,
        crc32: 0xe6ba_6c49,
        offset: 0x00_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jw_01-2.5h",
        size: 0x4_0000,
        crc32: 0x684a_3d57,
        offset: 0x00_0000,
        flags: RomFlags::SKIP_1,
    },
];

static DIETGOJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "jw_02.14m",
    size: 0x1_0000,
    crc32: 0x4e34_92a5,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static DIETGOJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x8_0000, fill_byte: 0xFF, entries: DIETGOJ_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: DIETGOJ_AUDIO,
    },
    RomRegionDesc { name: "tiles", total_size: 0x10_0000, fill_byte: 0x00, entries: DIETGO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20_0000,
        fill_byte: 0x00,
        entries: DIETGO_SPRITES_OLD,
    },
    RomRegionDesc { name: "oki", total_size: 0x8_0000, fill_byte: 0x00, entries: DIETGO_OKI },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: DIETGO_PLDS },
];

static DIETGOJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "dietgoj",
    parent: Some("dietgo"),
    bios: None,
    description: "Diet Go Go (Japan v1.1 1992.09.26)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: DIETGO_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: DIETGOJ_REGIONS,
};

/// All registered ROM sets for the Data East Diet Go Go board family.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&DIETGO_DESC, &DIETGOE_DESC, &DIETGOEA_DESC, &DIETGOEB_DESC, &DIETGOU_DESC, &DIETGOJ_DESC];
