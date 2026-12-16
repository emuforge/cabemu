//! Static ROM set descriptors for Data East Boogie Wings / The Great Ragtime Show (`boogwing.cpp`).
//!
//! Covers all 5 sets from audited MAME `mame0289` (`src/mame/dataeast/boogwing.cpp`,
//! `BSD-3-Clause`): `boogwing` (parent), `boogwingu`, `boogwinga`, `ragtime`, and `ragtimea`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::boogwing::DRIVER_ID;

const BOOGWING_REFRESH_HZ: f64 = 7_000_000.0 / (442.0 * 274.0);

const BOOGWING_SCREEN: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: BOOGWING_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// --- Shared ROM tables ---

static AUDIO_KM: &[RomEntry] = &[RomEntry {
    name: "km06.18p",
    size: 0x10000,
    crc32: 0x3e8b_c4e1,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static AUDIO_KL: &[RomEntry] = &[RomEntry {
    name: "kl06.18p",
    size: 0x10000,
    crc32: 0x3e8b_c4e1,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TILES1_KM: &[RomEntry] = &[
    RomEntry {
        name: "km05.9e",
        size: 0x10000,
        crc32: 0xd10a_ef95,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "km04.8e",
        size: 0x10000,
        crc32: 0x3293_23a8,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static TILES1_KL: &[RomEntry] = &[
    RomEntry {
        name: "kl05.9e",
        size: 0x10000,
        crc32: 0xd10a_ef95,
        offset: 0x00000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kl04.8e",
        size: 0x10000,
        crc32: 0x3293_23a8,
        offset: 0x00001,
        flags: RomFlags::SKIP_1,
    },
];

static TILES2_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "mbd-01.9b",
        size: 0x100000,
        crc32: 0xd7de_4f4b,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbd-00.8b",
        size: 0x100000,
        crc32: 0xadb2_0ba9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static TILES3_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "mbd-03.13b",
        size: 0x100000,
        crc32: 0xcf79_8f2c,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbd-04.14b",
        size: 0x100000,
        crc32: 0xd976_4d0b,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
];

static SPRITES1_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "mbd-05.16b",
        size: 0x200000,
        crc32: 0x1768_c66a,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbd-06.17b",
        size: 0x200000,
        crc32: 0x7750_847a,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
];

static SPRITES2_SHARED: &[RomEntry] = &[
    RomEntry {
        name: "mbd-07.18b",
        size: 0x200000,
        crc32: 0x241f_aac1,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mbd-08.19b",
        size: 0x200000,
        crc32: 0xf13b_1e56,
        offset: 0x000000,
        flags: RomFlags::NONE,
    },
];

static TILES2_HI_SHARED: &[RomEntry] = &[RomEntry {
    name: "mbd-02.10e",
    size: 0x80000,
    crc32: 0xb25a_a721,
    offset: 0x000000,
    flags: RomFlags::SKIP_1,
}];

static OKI1_SHARED: &[RomEntry] = &[RomEntry {
    name: "mbd-10.17p",
    size: 0x80000,
    crc32: 0xf159_f76a,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];

static OKI2_SHARED: &[RomEntry] = &[RomEntry {
    name: "mbd-09.16p",
    size: 0x80000,
    crc32: 0xf44f_2f87,
    offset: 0x000000,
    flags: RomFlags::NONE,
}];

static PROMS_SHARED: &[RomEntry] = &[RomEntry {
    name: "kj-00.15n",
    size: 0x0400,
    crc32: 0xadd4_d50b,
    offset: 0x000000,
    flags: RomFlags::OPTIONAL,
}];

// --- boogwing (parent) ---

static BOOGWING_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "kn_00-2.2b",
        size: 0x40000,
        crc32: 0xe388_92b9,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kn_02-2.2e",
        size: 0x40000,
        crc32: 0x8426_efef,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kn_01-2.4b",
        size: 0x40000,
        crc32: 0x3ad4_b54c,
        offset: 0x080000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kn_03-2.4e",
        size: 0x40000,
        crc32: 0x10b6_1f4a,
        offset: 0x080001,
        flags: RomFlags::SKIP_1,
    },
];

static BOOGWING_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: BOOGWING_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_KM },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: TILES1_KM },
    RomRegionDesc { name: "tiles2", total_size: 0x300000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "tiles3", total_size: 0x200000, fill_byte: 0x00, entries: TILES3_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES2_SHARED,
    },
    RomRegionDesc {
        name: "tiles2_hi",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: TILES2_HI_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x80000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: PROMS_SHARED },
];

static BOOGWING_DESC: RomSetDesc = RomSetDesc {
    shortname: "boogwing",
    parent: None,
    bios: None,
    description: "Boogie Wings (Europe v1.5, 92.12.07)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BOOGWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BOOGWING_REGIONS,
};

// --- boogwingu ---

static BOOGWINGU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "kl_00.2b",
        size: 0x40000,
        crc32: 0x4dc1_4798,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kl_02.2e",
        size: 0x40000,
        crc32: 0x3bb3_b0a0,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kl_01.4b",
        size: 0x40000,
        crc32: 0xd109_ba13,
        offset: 0x080000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kl_03.4e",
        size: 0x40000,
        crc32: 0xfef2_a176,
        offset: 0x080001,
        flags: RomFlags::SKIP_1,
    },
];

static BOOGWINGU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: BOOGWINGU_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_KL },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: TILES1_KL },
    RomRegionDesc { name: "tiles2", total_size: 0x300000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "tiles3", total_size: 0x200000, fill_byte: 0x00, entries: TILES3_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES2_SHARED,
    },
    RomRegionDesc {
        name: "tiles2_hi",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: TILES2_HI_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x80000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: PROMS_SHARED },
];

static BOOGWINGU_DESC: RomSetDesc = RomSetDesc {
    shortname: "boogwingu",
    parent: Some("boogwing"),
    bios: None,
    description: "Boogie Wings (USA v1.7, 92.12.14)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BOOGWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BOOGWINGU_REGIONS,
};

// --- boogwinga ---

static BOOGWINGA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "km_00-2.2b",
        size: 0x40000,
        crc32: 0x71ab_71c6,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "km_02-2.2e",
        size: 0x40000,
        crc32: 0xe90f_07f9,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "km_01-2.4b",
        size: 0x40000,
        crc32: 0x7fdc_e2d3,
        offset: 0x080000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "km_03-2.4e",
        size: 0x40000,
        crc32: 0x0b58_2de3,
        offset: 0x080001,
        flags: RomFlags::SKIP_1,
    },
];

static BOOGWINGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: BOOGWINGA_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_KM },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: TILES1_KM },
    RomRegionDesc { name: "tiles2", total_size: 0x300000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "tiles3", total_size: 0x200000, fill_byte: 0x00, entries: TILES3_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES2_SHARED,
    },
    RomRegionDesc {
        name: "tiles2_hi",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: TILES2_HI_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x80000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: PROMS_SHARED },
];

static BOOGWINGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "boogwinga",
    parent: Some("boogwing"),
    bios: None,
    description: "Boogie Wings (Asia v1.5, 92.12.07)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BOOGWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BOOGWINGA_REGIONS,
};

// --- ragtime ---

static RAGTIME_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "kh_00-2.2b",
        size: 0x40000,
        crc32: 0x553e_179f,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kh_02-2.2e",
        size: 0x40000,
        crc32: 0x6c75_9ec0,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kh_01-2.4b",
        size: 0x40000,
        crc32: 0x12df_ee70,
        offset: 0x080000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kh_03-2.4e",
        size: 0x40000,
        crc32: 0x076f_ea18,
        offset: 0x080001,
        flags: RomFlags::SKIP_1,
    },
];

static RAGTIME_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0xFF, entries: RAGTIME_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_KM },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: TILES1_KM },
    RomRegionDesc { name: "tiles2", total_size: 0x300000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "tiles3", total_size: 0x200000, fill_byte: 0x00, entries: TILES3_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES2_SHARED,
    },
    RomRegionDesc {
        name: "tiles2_hi",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: TILES2_HI_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x80000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: PROMS_SHARED },
];

static RAGTIME_DESC: RomSetDesc = RomSetDesc {
    shortname: "ragtime",
    parent: Some("boogwing"),
    bios: None,
    description: "The Great Ragtime Show (Japan v1.5, 92.12.07)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BOOGWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RAGTIME_REGIONS,
};

// --- ragtimea ---

static RAGTIMEA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "kh_00-1.2b",
        size: 0x40000,
        crc32: 0x88f0_155a,
        offset: 0x000000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kh_02-1.2e",
        size: 0x40000,
        crc32: 0x8811_b41b,
        offset: 0x000001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kh_01-1.4b",
        size: 0x40000,
        crc32: 0x4dab_63ad,
        offset: 0x080000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kh_03-1.4e",
        size: 0x40000,
        crc32: 0x8a4c_bb18,
        offset: 0x080001,
        flags: RomFlags::SKIP_1,
    },
];

static RAGTIMEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: RAGTIMEA_MAIN,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: AUDIO_KM },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: TILES1_KM },
    RomRegionDesc { name: "tiles2", total_size: 0x300000, fill_byte: 0x00, entries: TILES2_SHARED },
    RomRegionDesc { name: "tiles3", total_size: 0x200000, fill_byte: 0x00, entries: TILES3_SHARED },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES1_SHARED,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: SPRITES2_SHARED,
    },
    RomRegionDesc {
        name: "tiles2_hi",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: TILES2_HI_SHARED,
    },
    RomRegionDesc { name: "oki1", total_size: 0x80000, fill_byte: 0x00, entries: OKI1_SHARED },
    RomRegionDesc { name: "oki2", total_size: 0x80000, fill_byte: 0x00, entries: OKI2_SHARED },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: PROMS_SHARED },
];

static RAGTIMEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "ragtimea",
    parent: Some("boogwing"),
    bios: None,
    description: "The Great Ragtime Show (Japan v1.3, 92.11.26)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: BOOGWING_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RAGTIMEA_REGIONS,
};

/// Static ROM set descriptors for the Boogie Wings / The Great Ragtime Show board family (5 sets).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&BOOGWING_DESC, &BOOGWINGU_DESC, &BOOGWINGA_DESC, &RAGTIME_DESC, &RAGTIMEA_DESC];
