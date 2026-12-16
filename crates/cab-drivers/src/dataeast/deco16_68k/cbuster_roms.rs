//! Static ROM set descriptors for Data East Crude Buster / Two Crude (`cbuster.cpp`).
//!
//! Covers all 5 sets from audited MAME `mame0289` (`src/mame/dataeast/cbuster.cpp`,
//! `BSD-3-Clause`): `cbuster` (parent), `cbusterw`, `cbusterj`, `twocrude`, and `twocrudea`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::cbuster::DRIVER_ID;

const CBUSTER_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 240, refresh_hz: 58.0, orientation: Orientation::Horizontal };

// --- Shared ROM tables ---

static AUDIO_FU: &[RomEntry] = &[RomEntry {
    name: "fu11-.19h",
    size: 0x10000,
    crc32: 0x65f2_0f10,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static AUDIO_FT: &[RomEntry] = &[RomEntry {
    name: "ft11-.19h",
    size: 0x10000,
    crc32: 0x65f2_0f10,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TILES1_FU: &[RomEntry] = &[
    RomEntry {
        name: "mab-00.4c",
        size: 0x80000,
        crc32: 0x660e_aabd,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fu05-.6c",
        size: 0x10000,
        crc32: 0x8134_d412,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fu06-.7c",
        size: 0x10000,
        crc32: 0x2f91_4a45,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static TILES1_FR: &[RomEntry] = &[
    RomEntry {
        name: "mab-00.4c",
        size: 0x80000,
        crc32: 0x660e_aabd,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fr05-1.6c",
        size: 0x10000,
        crc32: 0xb1f0_d910,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fr06-1.7c",
        size: 0x10000,
        crc32: 0x2f91_4a45,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static TILES1_FT1: &[RomEntry] = &[
    RomEntry {
        name: "mab-00.4c",
        size: 0x80000,
        crc32: 0x660e_aabd,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ft05-1.6c",
        size: 0x10000,
        crc32: 0xb1f0_d910,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft06-1.7c",
        size: 0x10000,
        crc32: 0x2f91_4a45,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static TILES1_FT0: &[RomEntry] = &[
    RomEntry {
        name: "mab-00.4c",
        size: 0x80000,
        crc32: 0x660e_aabd,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ft05-.6c",
        size: 0x10000,
        crc32: 0x8134_d412,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft06-.7c",
        size: 0x10000,
        crc32: 0x2f91_4a45,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
];

static TILES2_SHARED: &[RomEntry] = &[RomEntry {
    name: "mab-01.19a",
    size: 0x80000,
    crc32: 0x1080_d619,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SPRITES_FU: &[RomEntry] = &[
    RomEntry {
        name: "mab-02.10a",
        size: 0x80000,
        crc32: 0x58b7_231d,
        offset: 0x000000,
        flags: RomFlags::GROUP_2_SKIP_2,
    },
    RomEntry {
        name: "mab-03.11a",
        size: 0x80000,
        crc32: 0x7605_3b9d,
        offset: 0x000002,
        flags: RomFlags::GROUP_2_SKIP_2,
    },
    RomEntry {
        name: "fu07-.4a",
        size: 0x10000,
        crc32: 0xca8d_0bb3,
        offset: 0x100000,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "fu08-.5a",
        size: 0x10000,
        crc32: 0xc6af_c5c8,
        offset: 0x100001,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "fu09-.7a",
        size: 0x10000,
        crc32: 0x5268_09ca,
        offset: 0x100002,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "fu10-.8a",
        size: 0x10000,
        crc32: 0x6be6_d50e,
        offset: 0x100003,
        flags: RomFlags::SKIP_3,
    },
];

static SPRITES_FR: &[RomEntry] = &[
    RomEntry {
        name: "mab-02.10a",
        size: 0x80000,
        crc32: 0x58b7_231d,
        offset: 0x000000,
        flags: RomFlags::GROUP_2_SKIP_2,
    },
    RomEntry {
        name: "mab-03.11a",
        size: 0x80000,
        crc32: 0x7605_3b9d,
        offset: 0x000002,
        flags: RomFlags::GROUP_2_SKIP_2,
    },
    RomEntry {
        name: "fr07.4a",
        size: 0x10000,
        crc32: 0x52c8_5318,
        offset: 0x100000,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "fr08.5a",
        size: 0x10000,
        crc32: 0xea25_fbac,
        offset: 0x100001,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "fr09.7a",
        size: 0x10000,
        crc32: 0xf836_3424,
        offset: 0x100002,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "fr10.8a",
        size: 0x10000,
        crc32: 0x241d_5760,
        offset: 0x100003,
        flags: RomFlags::SKIP_3,
    },
];

static SPRITES_FT: &[RomEntry] = &[
    RomEntry {
        name: "mab-02.10a",
        size: 0x80000,
        crc32: 0x58b7_231d,
        offset: 0x000000,
        flags: RomFlags::GROUP_2_SKIP_2,
    },
    RomEntry {
        name: "mab-03.11a",
        size: 0x80000,
        crc32: 0x7605_3b9d,
        offset: 0x000002,
        flags: RomFlags::GROUP_2_SKIP_2,
    },
    RomEntry {
        name: "ft07-.4a",
        size: 0x10000,
        crc32: 0xe346_5c25,
        offset: 0x100000,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "ft08-.5a",
        size: 0x10000,
        crc32: 0xc7f1_d565,
        offset: 0x100001,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "ft09-.7a",
        size: 0x10000,
        crc32: 0x6e36_57b9,
        offset: 0x100002,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "ft10-.8a",
        size: 0x10000,
        crc32: 0xcdb8_3560,
        offset: 0x100003,
        flags: RomFlags::SKIP_3,
    },
];

static OKI1_FU: &[RomEntry] = &[RomEntry {
    name: "fu12-.16k",
    size: 0x20000,
    crc32: 0x2d1d_65f2,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI2_FU: &[RomEntry] = &[RomEntry {
    name: "fu13-.21e",
    size: 0x20000,
    crc32: 0xb852_5622,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI1_FT: &[RomEntry] = &[RomEntry {
    name: "ft12-.16k",
    size: 0x20000,
    crc32: 0x2d1d_65f2,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OKI2_FT: &[RomEntry] = &[RomEntry {
    name: "ft13-.21e",
    size: 0x20000,
    crc32: 0xb852_5622,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static PROMS_SHARED: &[RomEntry] = &[RomEntry {
    name: "mb7114h.18e",
    size: 0x0100,
    crc32: 0x3645_b70f,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

// --- cbuster (parent) ---

static CBUSTER_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fx01.7l",
        size: 0x20000,
        crc32: 0xddae_6d83,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fx00.4l",
        size: 0x20000,
        crc32: 0x5bc2_c0de,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fx03.9l",
        size: 0x20000,
        crc32: 0xc3d6_5bf9,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fx02.6l",
        size: 0x20000,
        crc32: 0xb875_266b,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static CBUSTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: CBUSTER_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_FU },
    RomRegionDesc { name: "tiles1", total_size: 0x100000, fill_byte: 0x00, entries: TILES1_FU },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "sprites", total_size: 0x140000, fill_byte: 0x00, entries: SPRITES_FU },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_FU },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_FU },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: PROMS_SHARED },
];

static CBUSTER_DESC: RomSetDesc = RomSetDesc {
    shortname: "cbuster",
    parent: None,
    bios: None,
    description: "Crude Buster (World FX version)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: CBUSTER_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CBUSTER_REGIONS,
};

// --- cbusterw ---

static CBUSTERW_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fu01-.7l",
        size: 0x20000,
        crc32: 0x0203_e0f8,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fu00-.4l",
        size: 0x20000,
        crc32: 0x9c58_626d,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fu03-.9l",
        size: 0x20000,
        crc32: 0xdef4_6956,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fu02-.6l",
        size: 0x20000,
        crc32: 0x649c_3338,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static CBUSTERW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: CBUSTERW_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_FU },
    RomRegionDesc { name: "tiles1", total_size: 0x100000, fill_byte: 0x00, entries: TILES1_FU },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "sprites", total_size: 0x140000, fill_byte: 0x00, entries: SPRITES_FU },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_FU },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_FU },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: PROMS_SHARED },
];

static CBUSTERW_DESC: RomSetDesc = RomSetDesc {
    shortname: "cbusterw",
    parent: Some("cbuster"),
    bios: None,
    description: "Crude Buster (World FU version)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: CBUSTER_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CBUSTERW_REGIONS,
};

// --- cbusterj ---

static CBUSTERJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fr01-1.7l",
        size: 0x20000,
        crc32: 0xaf3c_014f,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fr00-1.4l",
        size: 0x20000,
        crc32: 0xf666_ad52,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fr03.9l",
        size: 0x20000,
        crc32: 0x02c0_6118,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "fr02.6l",
        size: 0x20000,
        crc32: 0xb6c3_4332,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static CBUSTERJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: CBUSTERJ_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_FU },
    RomRegionDesc { name: "tiles1", total_size: 0x100000, fill_byte: 0x00, entries: TILES1_FR },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "sprites", total_size: 0x140000, fill_byte: 0x00, entries: SPRITES_FR },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_FU },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_FU },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: PROMS_SHARED },
];

static CBUSTERJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "cbusterj",
    parent: Some("cbuster"),
    bios: None,
    description: "Crude Buster (Japan FR revision 1)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: CBUSTER_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CBUSTERJ_REGIONS,
};

// --- twocrude ---

static TWOCRUDE_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ft01-1.7l",
        size: 0x20000,
        crc32: 0x7342_ffc4,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft00-1.4l",
        size: 0x20000,
        crc32: 0x3f5f_535f,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft03.9l",
        size: 0x20000,
        crc32: 0x2800_2c99,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft02.6l",
        size: 0x20000,
        crc32: 0x37ea_0626,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static TWOCRUDE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0xFF, entries: TWOCRUDE_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_FT },
    RomRegionDesc { name: "tiles1", total_size: 0x100000, fill_byte: 0x00, entries: TILES1_FT1 },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "sprites", total_size: 0x140000, fill_byte: 0x00, entries: SPRITES_FT },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_FT },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_FT },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: PROMS_SHARED },
];

static TWOCRUDE_DESC: RomSetDesc = RomSetDesc {
    shortname: "twocrude",
    parent: Some("cbuster"),
    bios: None,
    description: "Two Crude (US FT revision 1)",
    year: "1990",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: CBUSTER_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TWOCRUDE_REGIONS,
};

// --- twocrudea ---

static TWOCRUDEA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ft01.7l",
        size: 0x20000,
        crc32: 0x08e9_6489,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft00.4l",
        size: 0x20000,
        crc32: 0x6765_c445,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft03.9l",
        size: 0x20000,
        crc32: 0x2800_2c99,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ft02.6l",
        size: 0x20000,
        crc32: 0x37ea_0626,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
];

static TWOCRUDEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: TWOCRUDEA_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_FT },
    RomRegionDesc { name: "tiles1", total_size: 0x100000, fill_byte: 0x00, entries: TILES1_FT0 },
    RomRegionDesc { name: "tiles2", total_size: 0x80000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "sprites", total_size: 0x140000, fill_byte: 0x00, entries: SPRITES_FT },
    RomRegionDesc { name: "oki1", total_size: 0x40000, fill_byte: 0x00, entries: OKI1_FT },
    RomRegionDesc { name: "oki2", total_size: 0x40000, fill_byte: 0x00, entries: OKI2_FT },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: PROMS_SHARED },
];

static TWOCRUDEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "twocrudea",
    parent: Some("cbuster"),
    bios: None,
    description: "Two Crude (US FT version)",
    year: "1990",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: CBUSTER_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TWOCRUDEA_REGIONS,
};

/// Static ROM set descriptors for the Crude Buster / Two Crude board family (5 sets).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&CBUSTER_DESC, &CBUSTERW_DESC, &CBUSTERJ_DESC, &TWOCRUDE_DESC, &TWOCRUDEA_DESC];
