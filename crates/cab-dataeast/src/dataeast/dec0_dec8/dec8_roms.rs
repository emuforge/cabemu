//! Static ROM set descriptors for the Data East DEC8 arcade hardware family.
//!
//! Covers all 30 sets (10 parents, 20 clones) derived from audited MAME `mame0289`
//! (`src/mame/dataeast/dec8.cpp`, `BSD-3-Clause`):
//! - `lastmisn` (+ `lastmisnu6`, `lastmisnu5`, `lastmisnj`)
//! - `shackled` (+ `breywood`)
//! - `gondo` (+ `gondou`, `makyosen`)
//! - `garyoret`
//! - `ghostb` (+ `ghostb2a`, `ghostb3`, `ghostb3a`)
//! - `meikyuh` (+ `meikyuhbl`)
//! - `csilver` (+ `csilverj`, `csilverja`)
//! - `oscar` (+ `oscaru`, `oscarj1`, `oscarj2`)
//! - `srdarwin` (+ `srdarwinj`)
//! - `cobracom` (+ `cobracoma`, `cobracomb`, `cobracomj`, `cobracomjb`)

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::dec8::DRIVER_ID;

const DEC8_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0);

const SCREEN_H: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DEC8_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_V: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DEC8_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const OPT: RomFlags = RomFlags::OPTIONAL;
const BAD: RomFlags = RomFlags::BAD_DUMP;
const NODUMP_OPT: RomFlags = RomFlags::NO_DUMP.with(RomFlags::OPTIONAL);

// ============================================================================
// Last Mission (lastmisn, lastmisnu6, lastmisnu5, lastmisnj)
// ============================================================================

static LASTMISN_MAIN: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl03-8.13h",
    size: 0x8000,
    crc32: 0xa4f8_d54b,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static LASTMISN_MAINBANK: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl04-5.7h",
    size: 0x10000,
    crc32: 0x7dea_1552,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static LASTMISN_SUB: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl02-5.18h",
    size: 0x10000,
    crc32: 0xec9b_5daf,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static LASTMISN_AUDIO: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl05-.5h",
    size: 0x8000,
    crc32: 0x1a5d_f8c0,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static LASTMISN_MCU: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl00-e.18a",
    size: 0x1000,
    crc32: 0xe974_81c6,
    offset: 0x0000,
    flags: BAD,
}];

static LASTMISNU_MCU: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl00-a.18a",
    size: 0x1000,
    crc32: 0xe974_81c6,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

// Loaded contiguously (0x8000 bytes) and rearranged in dec8.rs to match MAME ROM_CONTINUE
// (0x0000, 0x6000, 0x4000, 0x2000).
static LASTMISN_CHAR: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl01-.2a",
    size: 0x8000,
    crc32: 0xf378_7a5d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static LASTMISN_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "last_mission_dl11-.13f",
        size: 0x8000,
        crc32: 0x3657_9d3b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "last_mission_dl12-.9f",
        size: 0x8000,
        crc32: 0x2ba6_737e,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "last_mission_dl13-.8f",
        size: 0x8000,
        crc32: 0x39a7_dc93,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "last_mission_dl10-.16f",
        size: 0x8000,
        crc32: 0xfe27_5ea8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static LASTMISN_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "last_mission_dl09-.12k",
        size: 0x10000,
        crc32: 0x6a5a_0c5d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "last_mission_dl08-.14k",
        size: 0x10000,
        crc32: 0x3b38_cfce,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "last_mission_dl07-.15k",
        size: 0x10000,
        crc32: 0x1b60_604d,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "last_mission_dl06-.17k",
        size: 0x10000,
        crc32: 0xc43c_26a7,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static LASTMISN_PROMS: &[RomEntry] =
    &[RomEntry { name: "dl-14.9c", size: 0x0100, crc32: 0x2e55_aa12, offset: 0x0000, flags: OPT }];

static LASTMISN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: LASTMISN_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISN_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: LASTMISN_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISN_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: LASTMISN_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: LASTMISN_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: LASTMISN_PROMS },
];

static LASTMISN_DESC: RomSetDesc = RomSetDesc {
    shortname: "lastmisn",
    parent: None,
    bios: None,
    description: "Last Mission (World revision 8)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LASTMISN_REGIONS,
};

static LASTMISNU6_MAIN: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl03-6.13h",
    size: 0x8000,
    crc32: 0x4775_1a5e,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static LASTMISNU6_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISNU6_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISN_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: LASTMISN_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISN_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: LASTMISNU_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: LASTMISN_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: LASTMISN_PROMS },
];

static LASTMISNU6_DESC: RomSetDesc = RomSetDesc {
    shortname: "lastmisnu6",
    parent: Some("lastmisn"),
    bios: None,
    description: "Last Mission (US revision 6)",
    year: "1986",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LASTMISNU6_REGIONS,
};

static LASTMISNU5_MAIN: &[RomEntry] = &[RomEntry {
    name: "last_mission_dl03-5.13h",
    size: 0x8000,
    crc32: 0x357f_5f6b,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static LASTMISNU5_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISNU5_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISN_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: LASTMISN_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISN_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: LASTMISNU_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: LASTMISN_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: LASTMISN_PROMS },
];

static LASTMISNU5_DESC: RomSetDesc = RomSetDesc {
    shortname: "lastmisnu5",
    parent: Some("lastmisn"),
    bios: None,
    description: "Last Mission (US revision 5)",
    year: "1986",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LASTMISNU5_REGIONS,
};

static LASTMISNJ_MAIN: &[RomEntry] = &[RomEntry {
    name: "dl03-.13h",
    size: 0x8000,
    crc32: 0x4be5_e7e1,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static LASTMISNJ_MAINBANK: &[RomEntry] = &[RomEntry {
    name: "dl04-.7h",
    size: 0x10000,
    crc32: 0xf026_adf9,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static LASTMISNJ_SUB: &[RomEntry] = &[RomEntry {
    name: "dl02-.18h",
    size: 0x10000,
    crc32: 0xd0de_2b5d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static LASTMISNJ_MCU: &[RomEntry] = &[RomEntry {
    name: "last_mission_japan.18a",
    size: 0x1000,
    crc32: 0x0d58_c3a1,
    offset: 0x0000,
    flags: BAD,
}];

static LASTMISNJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISNJ_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISNJ_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: LASTMISNJ_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LASTMISN_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: LASTMISNJ_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: LASTMISN_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: LASTMISN_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: LASTMISN_PROMS },
];

static LASTMISNJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "lastmisnj",
    parent: Some("lastmisn"),
    bios: None,
    description: "Last Mission (Japan)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LASTMISNJ_REGIONS,
};

// ============================================================================
// Shackled / Breywood (shackled, breywood)
// ============================================================================

static SHACKLED_MAIN: &[RomEntry] = &[RomEntry {
    name: "dk-02.13h",
    size: 0x8000,
    crc32: 0x87f8_fa85,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

// dk-03.11h is mirrored at 0x38000 in dec8.rs (matching MAME ROM_RELOAD).
static SHACKLED_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dk-06.7h",
        size: 0x10000,
        crc32: 0x69ad_62d1,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-05.9h",
        size: 0x10000,
        crc32: 0x598d_d128,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-04.10h",
        size: 0x10000,
        crc32: 0x36d3_05d4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-03.11h",
        size: 0x8000,
        crc32: 0x6fd9_0fd1,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static SHACKLED_SUB: &[RomEntry] = &[RomEntry {
    name: "dk-01.18h",
    size: 0x10000,
    crc32: 0x71fe_3bda,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SHACKLED_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dk-07.5h",
    size: 0x8000,
    crc32: 0x887e_4bcc,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static SHACKLED_MCU: &[RomEntry] =
    &[RomEntry { name: "dk-e.18a", size: 0x1000, crc32: 0x1af0_6149, offset: 0x0000, flags: BAD }];

static SHACKLED_CHAR: &[RomEntry] = &[RomEntry {
    name: "dk-00.2a",
    size: 0x8000,
    crc32: 0x69b9_75aa,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SHACKLED_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dk-12.15k",
        size: 0x10000,
        crc32: 0x615c_2371,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-13.14k",
        size: 0x10000,
        crc32: 0x479a_a503,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-14.13k",
        size: 0x10000,
        crc32: 0xcdc2_4246,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-15.11k",
        size: 0x10000,
        crc32: 0x88db_811b,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-16.10k",
        size: 0x10000,
        crc32: 0x061a_76bd,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-17.9k",
        size: 0x10000,
        crc32: 0xa6c5_d8af,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-18.8k",
        size: 0x10000,
        crc32: 0x4d46_6757,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-19.6k",
        size: 0x10000,
        crc32: 0x1911_e83e,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static SHACKLED_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dk-11.12k",
        size: 0x10000,
        crc32: 0x5cf5_719f,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-10.14k",
        size: 0x10000,
        crc32: 0x408e_6d08,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-09.15k",
        size: 0x10000,
        crc32: 0xc155_7fac,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dk-08.17k",
        size: 0x10000,
        crc32: 0x5e54_e9f5,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static SHACKLED_PROMS: &[RomEntry] =
    &[RomEntry { name: "dk-20.9c", size: 0x0100, crc32: 0xff3c_d588, offset: 0x0000, flags: OPT }];

static SHACKLED_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: SHACKLED_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: SHACKLED_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: SHACKLED_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SHACKLED_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: SHACKLED_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: SHACKLED_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SHACKLED_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: SHACKLED_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: SHACKLED_PROMS },
];

static SHACKLED_DESC: RomSetDesc = RomSetDesc {
    shortname: "shackled",
    parent: None,
    bios: None,
    description: "Shackled (US)",
    year: "1986",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SHACKLED_REGIONS,
};

static BREYWOOD_MAIN: &[RomEntry] = &[RomEntry {
    name: "dj02-2.13h",
    size: 0x8000,
    crc32: 0xc198_56b9,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BREYWOOD_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dj06-2.7h",
        size: 0x10000,
        crc32: 0x2860_ea02,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj05-2.9h",
        size: 0x10000,
        crc32: 0x0fdd_915e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj04-2.10h",
        size: 0x10000,
        crc32: 0x7103_6579,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj03-2.11h",
        size: 0x8000,
        crc32: 0x308f_4893,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static BREYWOOD_SUB: &[RomEntry] = &[RomEntry {
    name: "dj1-2y.18h",
    size: 0x10000,
    crc32: 0x3d9f_b623,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BREYWOOD_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dj07-1.5h",
    size: 0x8000,
    crc32: 0x4a47_1c38,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static BREYWOOD_MCU: &[RomEntry] = &[RomEntry {
    name: "dj.18a",
    size: 0x1000,
    crc32: 0x4cb2_0332,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BREYWOOD_CHAR: &[RomEntry] = &[RomEntry {
    name: "dj-00.2a",
    size: 0x8000,
    crc32: 0x815a_891a,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BREYWOOD_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dj12.15k",
        size: 0x10000,
        crc32: 0x2b76_34f2,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj13.14k",
        size: 0x10000,
        crc32: 0x4530_a952,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj14.13k",
        size: 0x10000,
        crc32: 0x87c2_8833,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj15.11k",
        size: 0x10000,
        crc32: 0xbfb4_3a4d,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj16.10k",
        size: 0x10000,
        crc32: 0xf984_8cc4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj17.9k",
        size: 0x10000,
        crc32: 0xbaa3_d218,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj18.8k",
        size: 0x10000,
        crc32: 0x12af_e533,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj19.6k",
        size: 0x10000,
        crc32: 0x0337_3755,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static BREYWOOD_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dj11.12k",
        size: 0x10000,
        crc32: 0x067e_2a43,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj10.14k",
        size: 0x10000,
        crc32: 0xc197_33aa,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj09.15k",
        size: 0x10000,
        crc32: 0xe37d_5dbe,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dj08.17k",
        size: 0x10000,
        crc32: 0xbeee_880f,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static BREYWOOD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BREYWOOD_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: BREYWOOD_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: BREYWOOD_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BREYWOOD_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: BREYWOOD_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: BREYWOOD_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BREYWOOD_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: BREYWOOD_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: SHACKLED_PROMS },
];

static BREYWOOD_DESC: RomSetDesc = RomSetDesc {
    shortname: "breywood",
    parent: Some("shackled"),
    bios: None,
    description: "Breywood (Japan revision 2)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BREYWOOD_REGIONS,
};

// ============================================================================
// Gondomania / Makyou Senshi (gondo, gondou, makyosen)
// ============================================================================

static GONDO_MAIN: &[RomEntry] = &[RomEntry {
    name: "dt00-e.f3",
    size: 0x8000,
    crc32: 0x912a_7eee,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GONDO_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dt01.f5",
        size: 0x10000,
        crc32: 0xc39b_b877,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt02.f6",
        size: 0x10000,
        crc32: 0x9253_07a4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt03-e.f7",
        size: 0x10000,
        crc32: 0xee74_75eb,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static GONDO_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dt05-e.h5",
    size: 0x8000,
    crc32: 0xec08_aa29,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GONDO_MCU: &[RomEntry] =
    &[RomEntry { name: "dt-e.b1", size: 0x1000, crc32: 0x0d05_32ec, offset: 0x0000, flags: BAD }];

static GONDO_CHAR: &[RomEntry] = &[RomEntry {
    name: "dt14-e.b18",
    size: 0x8000,
    crc32: 0x00cb_e9c8,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GONDO_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dt19.f13",
        size: 0x10000,
        crc32: 0xda2a_be4b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt20-e.f15",
        size: 0x8000,
        crc32: 0x0eef_7f56,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt16.f9",
        size: 0x10000,
        crc32: 0xe995_5d8f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt18-e.f12",
        size: 0x8000,
        crc32: 0x2b2d_1468,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt15.f8",
        size: 0x10000,
        crc32: 0xa54b_2eb6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt17-e.f11",
        size: 0x8000,
        crc32: 0x75ae_349a,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt21.f16",
        size: 0x10000,
        crc32: 0x1c5f_682d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt22-e.f18",
        size: 0x8000,
        crc32: 0xc8ff_b148,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

// Each 0x20000 plane loads a 0x10000 ROM at +0x00000 and a 0x8000 ROM at +0x10000;
// dec8.rs swaps +0x08000..+0x10000 with +0x10000..+0x18000 to match MAME ROM_CONTINUE.
static GONDO_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dt08.h10",
        size: 0x10000,
        crc32: 0xaec4_83f5,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt09.h12",
        size: 0x8000,
        crc32: 0x446f_0ce0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt06.h7",
        size: 0x10000,
        crc32: 0x3fe1_527f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt07.h9",
        size: 0x8000,
        crc32: 0x61f9_bce5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt12.h16",
        size: 0x10000,
        crc32: 0x1a72_ca8d,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt13.h18",
        size: 0x8000,
        crc32: 0xccb8_1aec,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt10.h13",
        size: 0x10000,
        crc32: 0xcfcf_c9ed,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt11.h15",
        size: 0x8000,
        crc32: 0x53e9_cf17,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static GONDO_PROMS: &[RomEntry] =
    &[RomEntry { name: "ds-23.b10", size: 0x0400, crc32: 0xdcbf_ec4e, offset: 0x0000, flags: OPT }];

static GONDO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: GONDO_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: GONDO_MAINBANK,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: GONDO_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: GONDO_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: GONDO_CHAR },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: GONDO_SPRITES },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: GONDO_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: GONDO_PROMS },
];

static GONDO_DESC: RomSetDesc = RomSetDesc {
    shortname: "gondo",
    parent: None,
    bios: None,
    description: "Gondomania (World)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: GONDO_REGIONS,
};

static GONDOU_MAIN: &[RomEntry] = &[RomEntry {
    name: "dt00.f3",
    size: 0x8000,
    crc32: 0xa8cf_9118,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GONDOU_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dt01.f5",
        size: 0x10000,
        crc32: 0xc39b_b877,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt02.f6",
        size: 0x10000,
        crc32: 0xbb5e_674b,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt03.f7",
        size: 0x10000,
        crc32: 0x99c3_2b13,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static GONDOU_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dt05.h5",
    size: 0x8000,
    crc32: 0xec08_aa29,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GONDOU_MCU: &[RomEntry] = &[RomEntry {
    name: "dt-a.b1",
    size: 0x1000,
    crc32: 0x03ab_ceeb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GONDOU_CHAR: &[RomEntry] = &[RomEntry {
    name: "dt14.b18",
    size: 0x8000,
    crc32: 0x4bef_16e1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GONDOU_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dt19.f13",
        size: 0x10000,
        crc32: 0xda2a_be4b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt20.f15",
        size: 0x8000,
        crc32: 0x42d0_1002,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt16.f9",
        size: 0x10000,
        crc32: 0xe995_5d8f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt18.f12",
        size: 0x8000,
        crc32: 0xc0c5_df1c,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt15.f8",
        size: 0x10000,
        crc32: 0xa54b_2eb6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt17.f11",
        size: 0x8000,
        crc32: 0x3bbc_ff0d,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt21.f16",
        size: 0x10000,
        crc32: 0x1c5f_682d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dt22.f18",
        size: 0x8000,
        crc32: 0xc187_6a5f,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static GONDOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: GONDOU_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: GONDOU_MAINBANK,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: GONDOU_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: GONDOU_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: GONDOU_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: GONDOU_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: GONDO_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: GONDO_PROMS },
];

static GONDOU_DESC: RomSetDesc = RomSetDesc {
    shortname: "gondou",
    parent: Some("gondo"),
    bios: None,
    description: "Gondomania (US)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: GONDOU_REGIONS,
};

static MAKYOSEN_MAIN: &[RomEntry] = &[RomEntry {
    name: "ds00.f3",
    size: 0x8000,
    crc32: 0x33bb_16fe,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static MAKYOSEN_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "ds01.f5",
        size: 0x10000,
        crc32: 0xc39b_b877,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds02.f6",
        size: 0x10000,
        crc32: 0x9253_07a4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds03.f7",
        size: 0x10000,
        crc32: 0x9c0f_cbf6,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static MAKYOSEN_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ds05.h5",
    size: 0x8000,
    crc32: 0xe6e2_8ca9,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static MAKYOSEN_MCU: &[RomEntry] = &[RomEntry {
    name: "ds.b1",
    size: 0x1000,
    crc32: 0x08f3_6e35,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MAKYOSEN_CHAR: &[RomEntry] = &[RomEntry {
    name: "ds14.b18",
    size: 0x8000,
    crc32: 0x00cb_e9c8,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MAKYOSEN_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ds19.f13",
        size: 0x10000,
        crc32: 0xda2a_be4b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds20.f15",
        size: 0x8000,
        crc32: 0x0eef_7f56,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds16.f9",
        size: 0x10000,
        crc32: 0xe995_5d8f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds18.f12",
        size: 0x8000,
        crc32: 0x2b2d_1468,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds15.f8",
        size: 0x10000,
        crc32: 0xa54b_2eb6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds17.f11",
        size: 0x8000,
        crc32: 0x75ae_349a,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds21.f16",
        size: 0x10000,
        crc32: 0x1c5f_682d,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds22.f18",
        size: 0x8000,
        crc32: 0xc8ff_b148,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static MAKYOSEN_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "ds08.h10",
        size: 0x10000,
        crc32: 0xaec4_83f5,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds09.h12",
        size: 0x8000,
        crc32: 0x446f_0ce0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds06.h7",
        size: 0x10000,
        crc32: 0x3fe1_527f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds07.h9",
        size: 0x8000,
        crc32: 0x61f9_bce5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds12.h16",
        size: 0x10000,
        crc32: 0x1a72_ca8d,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds13.h18",
        size: 0x8000,
        crc32: 0xccb8_1aec,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds10.h13",
        size: 0x10000,
        crc32: 0xcfcf_c9ed,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds11.h15",
        size: 0x8000,
        crc32: 0x53e9_cf17,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static MAKYOSEN_PLDS: &[RomEntry] = &[
    RomEntry { name: "pal16r4nc.u10", size: 0x0104, crc32: 0, offset: 0x0000, flags: NODUMP_OPT },
    RomEntry { name: "pal16r4nc.g11", size: 0x0104, crc32: 0, offset: 0x0200, flags: NODUMP_OPT },
    RomEntry { name: "pal16r4nc.s1", size: 0x0104, crc32: 0, offset: 0x0400, flags: NODUMP_OPT },
];

static MAKYOSEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: MAKYOSEN_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: MAKYOSEN_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MAKYOSEN_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: MAKYOSEN_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: MAKYOSEN_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAKYOSEN_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MAKYOSEN_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: GONDO_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0xFF, entries: MAKYOSEN_PLDS },
];

static MAKYOSEN_DESC: RomSetDesc = RomSetDesc {
    shortname: "makyosen",
    parent: Some("gondo"),
    bios: None,
    description: "Makyou Senshi (Japan)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: MAKYOSEN_REGIONS,
};

// ============================================================================
// Garyo Retsuden (garyoret)
// ============================================================================

static GARYORET_MAIN: &[RomEntry] = &[RomEntry {
    name: "dv00",
    size: 0x8000,
    crc32: 0xccea_af05,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GARYORET_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dv01",
        size: 0x10000,
        crc32: 0xc33f_c18a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv02",
        size: 0x10000,
        crc32: 0xf9e2_6ce7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv03",
        size: 0x10000,
        crc32: 0x55d8_d699,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv04",
        size: 0x10000,
        crc32: 0xed3d_00ee,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static GARYORET_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dv05",
    size: 0x8000,
    crc32: 0xc97c_347f,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GARYORET_MCU: &[RomEntry] =
    &[RomEntry { name: "dv__.mcu", size: 0x1000, crc32: 0x37ca_cec6, offset: 0x0000, flags: BAD }];

static GARYORET_CHAR: &[RomEntry] = &[RomEntry {
    name: "dv14",
    size: 0x8000,
    crc32: 0xfb2b_c581,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GARYORET_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dv22",
        size: 0x10000,
        crc32: 0xcef0_367e,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv21",
        size: 0x8000,
        crc32: 0x9004_2fb7,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv20",
        size: 0x10000,
        crc32: 0x451a_2d8c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv19",
        size: 0x8000,
        crc32: 0x14e1_475b,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv18",
        size: 0x10000,
        crc32: 0x7043_bead,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv17",
        size: 0x8000,
        crc32: 0x28f4_49d7,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv16",
        size: 0x10000,
        crc32: 0x37e4_971e,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv15",
        size: 0x8000,
        crc32: 0xca41_b6ac,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

// Each 0x20000 plane loads two 0x10000 ROMs contiguously; dec8.rs swaps middle 0x8000 halves.
static GARYORET_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dv08",
        size: 0x10000,
        crc32: 0x89c1_3e15,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv09",
        size: 0x10000,
        crc32: 0x6a34_5a23,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv06",
        size: 0x10000,
        crc32: 0x1eb5_2a20,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv07",
        size: 0x10000,
        crc32: 0xe734_6ef8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv12",
        size: 0x10000,
        crc32: 0x46ba_5af4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv13",
        size: 0x10000,
        crc32: 0xa7af_6dfd,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv10",
        size: 0x10000,
        crc32: 0x68b6_d75c,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dv11",
        size: 0x10000,
        crc32: 0xb594_8aee,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static GARYORET_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: GARYORET_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: GARYORET_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: GARYORET_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: GARYORET_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: GARYORET_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: GARYORET_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: GARYORET_TILES1,
    },
];

static GARYORET_DESC: RomSetDesc = RomSetDesc {
    shortname: "garyoret",
    parent: None,
    bios: None,
    description: "Garyo Retsuden (Japan)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GARYORET_REGIONS,
};

// ============================================================================
// The Real Ghostbusters (ghostb, ghostb2a, ghostb3, ghostb3a)
// ============================================================================

static GHOSTB_MAIN: &[RomEntry] = &[RomEntry {
    name: "dz01-22.1d",
    size: 0x8000,
    crc32: 0xfc65_fdf2,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GHOSTB_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dz02.3d",
        size: 0x10000,
        crc32: 0x8e11_7541,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz03.4d",
        size: 0x10000,
        crc32: 0x5606_a8f4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz04-21.6d",
        size: 0x10000,
        crc32: 0x7d46_582f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz05-21.7d",
        size: 0x10000,
        crc32: 0x23e1_c758,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static GHOSTB_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dz06.5f",
    size: 0x8000,
    crc32: 0x798f_56df,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GHOSTB_MCU: &[RomEntry] = &[RomEntry {
    name: "dz-1.1b",
    size: 0x1000,
    crc32: 0x9f5f_3cb5,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GHOSTB_CHAR: &[RomEntry] = &[RomEntry {
    name: "dz00.16b",
    size: 0x8000,
    crc32: 0x992b_4f31,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static GHOSTB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dz15.14f",
        size: 0x10000,
        crc32: 0xa01a_5fd9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz16.15f",
        size: 0x10000,
        crc32: 0x5a9a_344a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz12.9f",
        size: 0x10000,
        crc32: 0x817f_ae99,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz14.12f",
        size: 0x10000,
        crc32: 0x0abb_f76d,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz11.8f",
        size: 0x10000,
        crc32: 0xa5e1_9c24,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz13.1f",
        size: 0x10000,
        crc32: 0x3e7c_0405,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz17.17f",
        size: 0x10000,
        crc32: 0x4036_1b8b,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz18.18f",
        size: 0x10000,
        crc32: 0x8d21_9489,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static GHOSTB_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dz07.12f",
        size: 0x10000,
        crc32: 0xe745_5167,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz08.14f",
        size: 0x10000,
        crc32: 0x32f9_ddfe,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz09.15f",
        size: 0x10000,
        crc32: 0xbb6e_fc02,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz10.17f",
        size: 0x10000,
        crc32: 0x6ef9_963b,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static GHOSTB_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "dz19a.10d",
        size: 0x0400,
        crc32: 0x47e1_f83b,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz20a.11d",
        size: 0x0400,
        crc32: 0xd8fe_2d99,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
];

static GHOSTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: GHOSTB_MAINBANK,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: GHOSTB_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: GHOSTB_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: GHOSTB_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: GHOSTB_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0800, fill_byte: 0x00, entries: GHOSTB_PROMS },
];

static GHOSTB_DESC: RomSetDesc = RomSetDesc {
    shortname: "ghostb",
    parent: None,
    bios: None,
    description: "The Real Ghostbusters (US 2 Players, revision 2)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GHOSTB_REGIONS,
};

static GHOSTB2A_MAIN: &[RomEntry] = &[RomEntry {
    name: "dz01.1d",
    size: 0x8000,
    crc32: 0x7c5b_b4b1,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GHOSTB2A_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dz02.3d",
        size: 0x10000,
        crc32: 0x8e11_7541,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz03.4d",
        size: 0x10000,
        crc32: 0x5606_a8f4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz04.6d",
        size: 0x10000,
        crc32: 0xd09b_ad99,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz05.7d",
        size: 0x10000,
        crc32: 0x0315_f691,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static GHOSTB2A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB2A_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: GHOSTB2A_MAINBANK,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: GHOSTB_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: GHOSTB_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: GHOSTB_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: GHOSTB_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0800, fill_byte: 0x00, entries: GHOSTB_PROMS },
];

static GHOSTB2A_DESC: RomSetDesc = RomSetDesc {
    shortname: "ghostb2a",
    parent: Some("ghostb"),
    bios: None,
    description: "The Real Ghostbusters (US 2 Players)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GHOSTB2A_REGIONS,
};

static GHOSTB3_MAIN: &[RomEntry] = &[RomEntry {
    name: "dz01-3b.1d",
    size: 0x8000,
    crc32: 0xc8cc_862a,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GHOSTB3_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dz02.3d",
        size: 0x10000,
        crc32: 0x8e11_7541,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz03.4d",
        size: 0x10000,
        crc32: 0x5606_a8f4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz04-1.6d",
        size: 0x10000,
        crc32: 0x3c3e_b09f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz05-1.7d",
        size: 0x10000,
        crc32: 0xb497_1d33,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static GHOSTB3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB3_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: GHOSTB3_MAINBANK,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: GHOSTB_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: GHOSTB_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: GHOSTB_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: GHOSTB_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0800, fill_byte: 0x00, entries: GHOSTB_PROMS },
];

static GHOSTB3_DESC: RomSetDesc = RomSetDesc {
    shortname: "ghostb3",
    parent: Some("ghostb"),
    bios: None,
    description: "The Real Ghostbusters (US 3 Players, revision 3B?)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GHOSTB3_REGIONS,
};

static GHOSTB3A_MAIN: &[RomEntry] = &[RomEntry {
    name: "dz01-2.1d",
    size: 0x8000,
    crc32: 0x1b16_890e,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static GHOSTB3A_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dz02-.3d",
        size: 0x10000,
        crc32: 0x8e11_7541,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz03-.4d",
        size: 0x10000,
        crc32: 0x5606_a8f4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz04-.6d",
        size: 0x10000,
        crc32: 0x490b_4525,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dz05-.7d",
        size: 0x10000,
        crc32: 0xb497_1d33,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static GHOSTB3A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB3A_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: GHOSTB3A_MAINBANK,
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: GHOSTB_AUDIO },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: GHOSTB_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: GHOSTB_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: GHOSTB_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: GHOSTB_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0800, fill_byte: 0x00, entries: GHOSTB_PROMS },
];

static GHOSTB3A_DESC: RomSetDesc = RomSetDesc {
    shortname: "ghostb3a",
    parent: Some("ghostb"),
    bios: None,
    description: "The Real Ghostbusters (US 3 Players, revision 2)",
    year: "1987",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GHOSTB3A_REGIONS,
};

// ============================================================================
// Meikyuu Hunter G (meikyuh, meikyuhbl)
// ============================================================================

static MEIKYUH_MAIN: &[RomEntry] = &[RomEntry {
    name: "dw01-5.1d",
    size: 0x8000,
    crc32: 0x8761_0c39,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static MEIKYUH_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dw02.3d",
        size: 0x10000,
        crc32: 0x40c9_b0b8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw03.4d",
        size: 0x10000,
        crc32: 0x5606_a8f4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw04.6d",
        size: 0x10000,
        crc32: 0x235c_0c36,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static MEIKYUH_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dw05.5f",
    size: 0x8000,
    crc32: 0xc28c_4d82,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static MEIKYUH_MCU: &[RomEntry] = &[RomEntry {
    name: "dw.1b",
    size: 0x1000,
    crc32: 0x28e9_ced9,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MEIKYUH_CHAR: &[RomEntry] = &[RomEntry {
    name: "dw00.16b",
    size: 0x8000,
    crc32: 0x3d25_f15c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MEIKYUH_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dw14.14f",
        size: 0x10000,
        crc32: 0x9b0d_bfa9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw15.15f",
        size: 0x10000,
        crc32: 0x9568_3fda,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw11.9f",
        size: 0x10000,
        crc32: 0x1b1f_cca7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw13.12f",
        size: 0x10000,
        crc32: 0xe741_3056,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw10.8f",
        size: 0x10000,
        crc32: 0x5766_7546,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw12.1f",
        size: 0x10000,
        crc32: 0x4c54_8db8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw16.17f",
        size: 0x10000,
        crc32: 0xe5bc_f927,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw17.18f",
        size: 0x10000,
        crc32: 0x9e10_f723,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static MEIKYUH_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dw06.12f",
        size: 0x10000,
        crc32: 0xb65e_029d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw07.14f",
        size: 0x10000,
        crc32: 0x668d_995d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw08.15f",
        size: 0x10000,
        crc32: 0xbb2c_f4a0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw09.17f",
        size: 0x10000,
        crc32: 0x6a52_8d13,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static MEIKYUH_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "dw18.9d",
        size: 0x0400,
        crc32: 0x75f1_945f,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw19.10d",
        size: 0x0400,
        crc32: 0xcc16_f3fa,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
];

static MEIKYUH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: MEIKYUH_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: MEIKYUH_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MEIKYUH_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: MEIKYUH_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: MEIKYUH_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MEIKYUH_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: MEIKYUH_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0800, fill_byte: 0x00, entries: MEIKYUH_PROMS },
];

static MEIKYUH_DESC: RomSetDesc = RomSetDesc {
    shortname: "meikyuh",
    parent: None,
    bios: None,
    description: "Meikyuu Hunter G (Japan)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MEIKYUH_REGIONS,
};

static MEIKYUHBL_MAIN: &[RomEntry] = &[RomEntry {
    name: "27256.1d",
    size: 0x8000,
    crc32: 0xd5b5_e8a2,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static MEIKYUHBL_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "24512.3d",
        size: 0x10000,
        crc32: 0x40c9_b0b8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "24512.4d",
        size: 0x10000,
        crc32: 0x5606_a8f4,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27512.6d",
        size: 0x10000,
        crc32: 0x8ca6_055d,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static MEIKYUHBL_AUDIO: &[RomEntry] = &[RomEntry {
    name: "27256.5f",
    size: 0x8000,
    crc32: 0xc28c_4d82,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static MEIKYUHBL_CHAR: &[RomEntry] = &[RomEntry {
    name: "27256.16b",
    size: 0x8000,
    crc32: 0x3d25_f15c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static MEIKYUHBL_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "92.6m",
        size: 0x10000,
        crc32: 0x9b0d_bfa9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "93.6o",
        size: 0x10000,
        crc32: 0x9568_3fda,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "89.6i",
        size: 0x10000,
        crc32: 0x1b1f_cca7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "91.6l",
        size: 0x10000,
        crc32: 0xe741_3056,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "88.6h",
        size: 0x10000,
        crc32: 0x5766_7546,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "90.6k",
        size: 0x10000,
        crc32: 0x4c54_8db8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "94.6p",
        size: 0x10000,
        crc32: 0xe5bc_f927,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "95.6r",
        size: 0x10000,
        crc32: 0x9e10_f723,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

static MEIKYUHBL_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "27512.12f",
        size: 0x10000,
        crc32: 0xb65e_029d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27512.14f",
        size: 0x10000,
        crc32: 0x668d_995d,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27512.15f",
        size: 0x10000,
        crc32: 0xbb2c_f4a0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27512.17f",
        size: 0x10000,
        crc32: 0x6a52_8d13,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

// 82s137.12d (low nibble) at 0x0000, 82s137.10d (blue) at 0x0400, 82s137.13d (high nibble) at 0x0800;
// dec8.rs merges low/high nibbles and applies init_meikyuhbl high-nibble bit reversal.
static MEIKYUHBL_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "82s137.12d",
        size: 0x0400,
        crc32: 0xbf92_2733,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s137.10d",
        size: 0x0400,
        crc32: 0xcc16_f3fa,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s137.13d",
        size: 0x0400,
        crc32: 0x4ccc_328e,
        offset: 0x0800,
        flags: RomFlags::NONE,
    },
];

static MEIKYUHBL_PLDS: &[RomEntry] = &[
    RomEntry { name: "pal16r4anc.16", size: 0x0104, crc32: 0, offset: 0x0000, flags: NODUMP_OPT },
    RomEntry { name: "pal16r4anc.158", size: 0x0104, crc32: 0, offset: 0x0200, flags: NODUMP_OPT },
    RomEntry { name: "pal16r4anc.165", size: 0x0104, crc32: 0, offset: 0x0400, flags: NODUMP_OPT },
];

static MEIKYUHBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MEIKYUHBL_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: MEIKYUHBL_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MEIKYUHBL_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: MEIKYUH_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: MEIKYUHBL_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: MEIKYUHBL_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: MEIKYUHBL_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0C00, fill_byte: 0x00, entries: MEIKYUHBL_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0xFF, entries: MEIKYUHBL_PLDS },
];

static MEIKYUHBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "meikyuhbl",
    parent: Some("meikyuh"),
    bios: None,
    description: "Meikyuu Hunter G (Japan, bootleg)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MEIKYUHBL_REGIONS,
};

// ============================================================================
// Captain Silver (csilver, csilverj, csilverja)
// ============================================================================

static CSILVER_MAIN: &[RomEntry] = &[RomEntry {
    name: "dx03-12.18d",
    size: 0x8000,
    crc32: 0x2d92_6e7c,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static CSILVER_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dx01.12d",
        size: 0x10000,
        crc32: 0x570f_b50c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx02.13d",
        size: 0x10000,
        crc32: 0x5862_5890,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static CSILVER_SUB: &[RomEntry] = &[RomEntry {
    name: "dx04-1.19d",
    size: 0x10000,
    crc32: 0x2943_2691,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CSILVER_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dx05.3f",
    size: 0x10000,
    crc32: 0xeb32_cf25,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CSILVER_MCU: &[RomEntry] = &[RomEntry {
    name: "dx-8.19a",
    size: 0x1000,
    crc32: 0xc026_6263,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CSILVERJ_MCU: &[RomEntry] = &[RomEntry {
    name: "id8751h_japan.mcu",
    size: 0x1000,
    crc32: 0x6e80_1217,
    offset: 0x0000,
    flags: BAD,
}];

static CSILVER_CHAR: &[RomEntry] = &[RomEntry {
    name: "dx00.3d",
    size: 0x8000,
    crc32: 0xf01e_f985,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static CSILVER_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dx14.15k",
        size: 0x10000,
        crc32: 0x80f0_7915,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx13.13k",
        size: 0x10000,
        crc32: 0xd32c_02e7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx12.10k",
        size: 0x10000,
        crc32: 0xac78_b76b,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
];

static CSILVER_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dx06.5f",
        size: 0x10000,
        crc32: 0xb6fb_208c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx07.7f",
        size: 0x10000,
        crc32: 0xee3e_1817,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx08.8f",
        size: 0x10000,
        crc32: 0x7059_00fe,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx09.10f",
        size: 0x10000,
        crc32: 0x3192_571d,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx10.12f",
        size: 0x10000,
        crc32: 0x3ef7_7a32,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dx11.13f",
        size: 0x10000,
        crc32: 0x9cf3_d5b8,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];

static CSILVER_PROMS: &[RomEntry] =
    &[RomEntry { name: "dx-15.b10", size: 0x0400, crc32: 0xdcbf_ec4e, offset: 0x0000, flags: OPT }];

static CSILVER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: CSILVER_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: CSILVER_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: CSILVER_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: CSILVER_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: CSILVER_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: CSILVER_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CSILVER_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: CSILVER_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: CSILVER_PROMS },
];

static CSILVER_DESC: RomSetDesc = RomSetDesc {
    shortname: "csilver",
    parent: None,
    bios: None,
    description: "Captain Silver (World)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CSILVER_REGIONS,
};

static CSILVERJ_MAIN: &[RomEntry] = &[RomEntry {
    name: "dx03-2.18d",
    size: 0x8000,
    crc32: 0x02dd_8cfc,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static CSILVERJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: CSILVERJ_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: CSILVER_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: CSILVER_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: CSILVER_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: CSILVERJ_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: CSILVER_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CSILVER_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: CSILVER_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: CSILVER_PROMS },
];

static CSILVERJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "csilverj",
    parent: Some("csilver"),
    bios: None,
    description: "Captain Silver (Japan, revision 2)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CSILVERJ_REGIONS,
};

static CSILVERJA_MAIN: &[RomEntry] = &[RomEntry {
    name: "dx03-1.18d",
    size: 0x8000,
    crc32: 0xd429_05be,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static CSILVERJA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: CSILVERJA_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: CSILVER_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: CSILVER_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: CSILVER_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: CSILVERJ_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: CSILVER_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: CSILVER_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: CSILVER_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0400, fill_byte: 0x00, entries: CSILVER_PROMS },
];

static CSILVERJA_DESC: RomSetDesc = RomSetDesc {
    shortname: "csilverja",
    parent: Some("csilver"),
    bios: None,
    description: "Captain Silver (Japan, revision 1)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CSILVERJA_REGIONS,
};

// ============================================================================
// Psycho-Nics Oscar (oscar, oscaru, oscarj1, oscarj2)
// ============================================================================

static OSCAR_MAIN: &[RomEntry] = &[RomEntry {
    name: "du10",
    size: 0x8000,
    crc32: 0x1200_40d8,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static OSCAR_MAINBANK: &[RomEntry] = &[RomEntry {
    name: "ed09",
    size: 0x10000,
    crc32: 0xe2d4_bba9,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OSCAR_SUB: &[RomEntry] = &[RomEntry {
    name: "du11",
    size: 0x10000,
    crc32: 0xff45_c440,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static OSCAR_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ed12",
    size: 0x8000,
    crc32: 0x4320_31c5,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static OSCAR_CHAR: &[RomEntry] = &[RomEntry {
    name: "ed08",
    size: 0x4000,
    crc32: 0x308a_c264,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static OSCAR_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ed04",
        size: 0x10000,
        crc32: 0x416a_791b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ed05",
        size: 0x10000,
        crc32: 0xfcdb_a431,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ed06",
        size: 0x10000,
        crc32: 0x7d50_bebc,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ed07",
        size: 0x10000,
        crc32: 0x8fdf_0fa5,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static OSCAR_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "ed01",
        size: 0x10000,
        crc32: 0xd3a5_8e9e,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ed03",
        size: 0x10000,
        crc32: 0x4fc4_fb0f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ed00",
        size: 0x10000,
        crc32: 0xac20_1f2d,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ed02",
        size: 0x10000,
        crc32: 0x7ddc_5651,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static OSCAR_PROMS: &[RomEntry] =
    &[RomEntry { name: "du-13.bin", size: 0x0200, crc32: 0xbea1_f87e, offset: 0x0000, flags: OPT }];

static OSCAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: OSCAR_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: OSCAR_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: OSCAR_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: OSCAR_AUDIO },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: OSCAR_CHAR },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: OSCAR_SPRITES },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: OSCAR_TILES1 },
];

static OSCAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "oscar",
    parent: None,
    bios: None,
    description: "Psycho-Nics Oscar (World revision 0)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: OSCAR_REGIONS,
};

static OSCARU_MAIN: &[RomEntry] = &[RomEntry {
    name: "ed10",
    size: 0x8000,
    crc32: 0xf9b0_d4d4,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static OSCARU_SUB: &[RomEntry] = &[RomEntry {
    name: "ed11",
    size: 0x10000,
    crc32: 0x10e5_d919,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static OSCARU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: OSCARU_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: OSCAR_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: OSCARU_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: OSCAR_AUDIO },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: OSCAR_CHAR },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: OSCAR_SPRITES },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: OSCAR_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: OSCAR_PROMS },
];

static OSCARU_DESC: RomSetDesc = RomSetDesc {
    shortname: "oscaru",
    parent: Some("oscar"),
    bios: None,
    description: "Psycho-Nics Oscar (US)",
    year: "1988",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: OSCARU_REGIONS,
};

static OSCARJ1_MAIN: &[RomEntry] = &[RomEntry {
    name: "du10-1",
    size: 0x8000,
    crc32: 0x4ebc_9f7a,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static OSCARJ1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: OSCARJ1_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: OSCAR_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: OSCAR_SUB },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: OSCAR_AUDIO },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: OSCAR_CHAR },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: OSCAR_SPRITES },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: OSCAR_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: OSCAR_PROMS },
];

static OSCARJ1_DESC: RomSetDesc = RomSetDesc {
    shortname: "oscarj1",
    parent: Some("oscar"),
    bios: None,
    description: "Psycho-Nics Oscar (Japan revision 1)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: OSCARJ1_REGIONS,
};

static OSCARJ2_MAIN: &[RomEntry] = &[RomEntry {
    name: "du10-2.h12",
    size: 0x8000,
    crc32: 0x114e_898d,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static OSCARJ2_MAINBANK: &[RomEntry] = &[RomEntry {
    name: "du09.h10",
    size: 0x10000,
    crc32: 0xe2d4_bba9,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static OSCARJ2_SUB: &[RomEntry] = &[RomEntry {
    name: "du11.h16",
    size: 0x10000,
    crc32: 0xff45_c440,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static OSCARJ2_AUDIO: &[RomEntry] = &[RomEntry {
    name: "du12.k5",
    size: 0x8000,
    crc32: 0x4320_31c5,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static OSCARJ2_CHAR: &[RomEntry] = &[RomEntry {
    name: "du08.e5",
    size: 0x4000,
    crc32: 0x308a_c264,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static OSCARJ2_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "du04.a11",
        size: 0x10000,
        crc32: 0x416a_791b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "du05.a14",
        size: 0x10000,
        crc32: 0xfcdb_a431,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "du06.a16",
        size: 0x10000,
        crc32: 0x7d50_bebc,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "du07.a20",
        size: 0x10000,
        crc32: 0x8fdf_0fa5,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static OSCARJ2_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "du01.a3",
        size: 0x10000,
        crc32: 0xd3a5_8e9e,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "du03.a6",
        size: 0x10000,
        crc32: 0x4fc4_fb0f,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "du00.a1",
        size: 0x10000,
        crc32: 0xac20_1f2d,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "du02.a5",
        size: 0x10000,
        crc32: 0x7ddc_5651,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static OSCARJ2_PROMS: &[RomEntry] =
    &[RomEntry { name: "du-13.c8", size: 0x0200, crc32: 0xbea1_f87e, offset: 0x0000, flags: OPT }];

static OSCARJ2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: OSCARJ2_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: OSCARJ2_MAINBANK,
    },
    RomRegionDesc { name: "sub", total_size: 0x10000, fill_byte: 0xFF, entries: OSCARJ2_SUB },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: OSCARJ2_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: OSCARJ2_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: OSCARJ2_SPRITES,
    },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0x00, entries: OSCARJ2_TILES1 },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: OSCARJ2_PROMS },
];

static OSCARJ2_DESC: RomSetDesc = RomSetDesc {
    shortname: "oscarj2",
    parent: Some("oscar"),
    bios: None,
    description: "Psycho-Nics Oscar (Japan revision 2)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: OSCARJ2_REGIONS,
};

// ============================================================================
// SRD: Super Real Darwin (srdarwin, srdarwinj)
// ============================================================================

static SRDARWIN_MAIN: &[RomEntry] = &[RomEntry {
    name: "dy_01-e.b14",
    size: 0x10000,
    crc32: 0x176e_9299,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SRDARWIN_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dy_00.b16",
        size: 0x10000,
        crc32: 0x2bf6_b461,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_01-e.b14",
        size: 0x10000,
        crc32: 0x176e_9299,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SRDARWIN_AUDIO: &[RomEntry] = &[RomEntry {
    name: "dy_04.d7",
    size: 0x8000,
    crc32: 0x2ae3_591c,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static SRDARWIN_MCU: &[RomEntry] = &[RomEntry {
    name: "dy-e.d11",
    size: 0x1000,
    crc32: 0x11cd_6ca4,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SRDARWIN_CHAR: &[RomEntry] = &[RomEntry {
    name: "dy_05.b6",
    size: 0x4000,
    crc32: 0x8780_e8a3,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SRDARWIN_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "dy_07.h16",
        size: 0x8000,
        crc32: 0x97ea_ba60,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_06.h14",
        size: 0x8000,
        crc32: 0xc279_541b,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_09.k13",
        size: 0x8000,
        crc32: 0xd30d_1745,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_08.k11",
        size: 0x8000,
        crc32: 0x71d6_45fd,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_11.k16",
        size: 0x8000,
        crc32: 0xfd9c_cc5b,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_10.k14",
        size: 0x8000,
        crc32: 0x8877_0ab8,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];

// Loaded contiguously (dy_03 at 0x00000, dy_02 at 0x10000); dec8.rs unpacks 4x 0x4000 banks
// into 0x00000/0x10000/0x20000/0x30000 and +0x8000 to match MAME ROM_CONTINUE.
static SRDARWIN_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "dy_03.b4",
        size: 0x10000,
        crc32: 0x44f2_a4f9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_02.b5",
        size: 0x10000,
        crc32: 0x522d_9a9e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SRDARWIN_PROMS: &[RomEntry] =
    &[RomEntry { name: "dy_12.f4", size: 0x0100, crc32: 0xebfa_aed9, offset: 0x0000, flags: OPT }];

static SRDARWIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: SRDARWIN_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: SRDARWIN_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SRDARWIN_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: SRDARWIN_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: SRDARWIN_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: SRDARWIN_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SRDARWIN_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: SRDARWIN_PROMS },
];

static SRDARWIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "srdarwin",
    parent: None,
    bios: None,
    description: "SRD: Super Real Darwin (World)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SRDARWIN_REGIONS,
};

static SRDARWINJ_MAIN: &[RomEntry] = &[RomEntry {
    name: "dy_01.b14",
    size: 0x10000,
    crc32: 0x1eee_e4ff,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static SRDARWINJ_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "dy_00.b16",
        size: 0x10000,
        crc32: 0x2bf6_b461,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dy_01.b14",
        size: 0x10000,
        crc32: 0x1eee_e4ff,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SRDARWINJ_MCU: &[RomEntry] =
    &[RomEntry { name: "dy.d11", size: 0x1000, crc32: 0x4ac2_ca9d, offset: 0x0000, flags: BAD }];

static SRDARWINJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SRDARWINJ_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: SRDARWINJ_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: SRDARWIN_AUDIO,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0xFF, entries: SRDARWINJ_MCU },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: SRDARWIN_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: SRDARWIN_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: SRDARWIN_TILES1,
    },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: SRDARWIN_PROMS },
];

static SRDARWINJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "srdarwinj",
    parent: Some("srdarwin"),
    bios: None,
    description: "SRD: Super Real Darwin (Japan)",
    year: "1987",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SRDARWINJ_REGIONS,
};

// ============================================================================
// Cobra-Command (cobracom, cobracoma, cobracomb, cobracomj, cobracomjb)
// ============================================================================

static COBRACOM_MAIN: &[RomEntry] = &[RomEntry {
    name: "el11-5.5j",
    size: 0x8000,
    crc32: 0xaf0a_8b05,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOM_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "el12-4.7j",
        size: 0x10000,
        crc32: 0x7a44_ef38,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el13.9j",
        size: 0x10000,
        crc32: 0x0450_5acb,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static COBRACOM_AUDIO: &[RomEntry] = &[RomEntry {
    name: "el10-4.1f",
    size: 0x8000,
    crc32: 0xedfa_d118,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOM_CHAR: &[RomEntry] = &[RomEntry {
    name: "el14.14j",
    size: 0x8000,
    crc32: 0x4724_6177,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COBRACOM_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "el00-4.2a",
        size: 0x10000,
        crc32: 0x122d_a2a8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el01-4.3a",
        size: 0x10000,
        crc32: 0x27bf_705b,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el02-4.5a",
        size: 0x10000,
        crc32: 0xc86f_ede6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el03-4.6a",
        size: 0x10000,
        crc32: 0x1d8a_855b,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static COBRACOM_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "el05.15a",
        size: 0x10000,
        crc32: 0x1c4f_6033,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el06.16a",
        size: 0x10000,
        crc32: 0xd24b_a794,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el04.13a",
        size: 0x10000,
        crc32: 0xd80a_49ce,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el07.18a",
        size: 0x10000,
        crc32: 0x6d77_1fc3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

// el08.7d and el09.9d are 0x10000 each; dec8.rs moves their upper 0x8000 halves to
// 0x40000 and 0x60000 to match MAME ROM_CONTINUE.
static COBRACOM_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "el08.7d",
        size: 0x10000,
        crc32: 0xcb0d_cf4c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el09.9d",
        size: 0x10000,
        crc32: 0x1fae_5be7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static COBRACOM_PROMS: &[RomEntry] =
    &[RomEntry { name: "eh15.12f", size: 0x0200, crc32: 0x279e_540c, offset: 0x0000, flags: OPT }];

static COBRACOM_PLDS: &[RomEntry] =
    &[RomEntry { name: "pt-0.16h", size: 0x0117, crc32: 0xadd5_074f, offset: 0x0000, flags: OPT }];

static COBRACOM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: COBRACOM_MAIN },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: COBRACOM_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOM_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: COBRACOM_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_TILES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: COBRACOM_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0200, fill_byte: 0xFF, entries: COBRACOM_PLDS },
];

static COBRACOM_DESC: RomSetDesc = RomSetDesc {
    shortname: "cobracom",
    parent: None,
    bios: None,
    description: "Cobra-Command (World/US revision 5)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COBRACOM_REGIONS,
};

static COBRACOMA_MAIN: &[RomEntry] = &[RomEntry {
    name: "el11-4.5j",
    size: 0x8000,
    crc32: 0x6dca_6734,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOMA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOMA_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: COBRACOM_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOM_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: COBRACOM_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_TILES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: COBRACOM_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0200, fill_byte: 0xFF, entries: COBRACOM_PLDS },
];

static COBRACOMA_DESC: RomSetDesc = RomSetDesc {
    shortname: "cobracoma",
    parent: Some("cobracom"),
    bios: None,
    description: "Cobra-Command (World/US revision 4)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COBRACOMA_REGIONS,
};

static COBRACOMB_MAIN: &[RomEntry] = &[RomEntry {
    name: "el11.5j",
    size: 0x8000,
    crc32: 0xc6a1_02e3,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOMB_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "el12.7j",
        size: 0x10000,
        crc32: 0x72b2_dab4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el13.9j",
        size: 0x10000,
        crc32: 0x0450_5acb,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMB_AUDIO: &[RomEntry] = &[RomEntry {
    name: "el10.1f",
    size: 0x8000,
    crc32: 0x62ca_5e89,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOMB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "el00.2a",
        size: 0x10000,
        crc32: 0xd96b_6797,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el01.3a",
        size: 0x10000,
        crc32: 0x3fef_9c02,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el02.5a",
        size: 0x10000,
        crc32: 0xbfae_6c34,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el03.6a",
        size: 0x10000,
        crc32: 0xd567_90f8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOMB_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: COBRACOMB_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOMB_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: COBRACOM_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOMB_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOM_TILES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: COBRACOM_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0200, fill_byte: 0xFF, entries: COBRACOM_PLDS },
];

static COBRACOMB_DESC: RomSetDesc = RomSetDesc {
    shortname: "cobracomb",
    parent: Some("cobracom"),
    bios: None,
    description: "Cobra-Command (World/US)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COBRACOMB_REGIONS,
};

static COBRACOMJ_MAIN: &[RomEntry] = &[RomEntry {
    name: "eh11.5j",
    size: 0x8000,
    crc32: 0x8686_37e1,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOMJ_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "eh12.7j",
        size: 0x10000,
        crc32: 0x7c87_8a83,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "el13.9j",
        size: 0x10000,
        crc32: 0x0450_5acb,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "eh10.1f",
    size: 0x8000,
    crc32: 0x62ca_5e89,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOMJ_CHAR: &[RomEntry] = &[RomEntry {
    name: "eh14.14j",
    size: 0x8000,
    crc32: 0x4724_6177,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COBRACOMJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "eh00.2a",
        size: 0x10000,
        crc32: 0xd96b_6797,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eh01.3a",
        size: 0x10000,
        crc32: 0x3fef_9c02,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eh02.5a",
        size: 0x10000,
        crc32: 0xbfae_6c34,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eh03.6a",
        size: 0x10000,
        crc32: 0xd567_90f8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJ_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "eh05.15a",
        size: 0x10000,
        crc32: 0x1c4f_6033,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eh06.16a",
        size: 0x10000,
        crc32: 0xd24b_a794,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eh04.13a",
        size: 0x10000,
        crc32: 0xd80a_49ce,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eh07.18a",
        size: 0x10000,
        crc32: 0x6d77_1fc3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJ_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "eh08.7d",
        size: 0x10000,
        crc32: 0xcb0d_cf4c,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "eh09.9d",
        size: 0x10000,
        crc32: 0x1fae_5be7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOMJ_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: COBRACOMJ_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOMJ_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: COBRACOMJ_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOMJ_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOMJ_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOMJ_TILES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: COBRACOM_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0200, fill_byte: 0xFF, entries: COBRACOM_PLDS },
];

static COBRACOMJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "cobracomj",
    parent: Some("cobracom"),
    bios: None,
    description: "Cobra-Command (Japan)",
    year: "1988",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COBRACOMJ_REGIONS,
};

static COBRACOMJB_MAIN: &[RomEntry] = &[RomEntry {
    name: "cobra4.bin",
    size: 0x8000,
    crc32: 0x8686_37e1,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOMJB_MAINBANK: &[RomEntry] = &[
    RomEntry {
        name: "cobra3.bin",
        size: 0x10000,
        crc32: 0x7c87_8a83,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cobra2.bin",
        size: 0x10000,
        crc32: 0x0450_5acb,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJB_AUDIO: &[RomEntry] = &[RomEntry {
    name: "cobra5.bin",
    size: 0x8000,
    crc32: 0x62ca_5e89,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static COBRACOMJB_CHAR: &[RomEntry] = &[RomEntry {
    name: "cobra1.bin",
    size: 0x8000,
    crc32: 0x4724_6177,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static COBRACOMJB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cob17.bin",
        size: 0x10000,
        crc32: 0xd96b_6797,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cob16.bin",
        size: 0x10000,
        crc32: 0x3fef_9c02,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cob15.bin",
        size: 0x10000,
        crc32: 0xbfae_6c34,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cob14.bin",
        size: 0x10000,
        crc32: 0xd567_90f8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJB_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "cob13.bin",
        size: 0x10000,
        crc32: 0x1c4f_6033,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cob12.bin",
        size: 0x10000,
        crc32: 0xd24b_a794,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cob11.bin",
        size: 0x10000,
        crc32: 0xd80a_49ce,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cob10.bin",
        size: 0x10000,
        crc32: 0x6d77_1fc3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJB_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "cobra6.bin",
        size: 0x8000,
        crc32: 0xc991_298f,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cobra8.bin",
        size: 0x8000,
        crc32: 0x6bcc_5982,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cobra7.bin",
        size: 0x8000,
        crc32: 0xf5e2_67e5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cobra9.bin",
        size: 0x8000,
        crc32: 0xc904_43b5,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];

static COBRACOMJB_PROMS: &[RomEntry] = &[
    RomEntry { name: "63s481n.3", size: 0x0200, crc32: 0x279e_540c, offset: 0x0000, flags: OPT },
    RomEntry { name: "am27s21pc.1", size: 0x0100, crc32: 0x9f6a_a3e5, offset: 0x0200, flags: OPT },
    RomEntry { name: "am27s21pc.2", size: 0x0100, crc32: 0xaf46_d1ee, offset: 0x0300, flags: OPT },
    RomEntry { name: "am27s21pc.3", size: 0x0100, crc32: 0x1e41_89e8, offset: 0x0400, flags: OPT },
];

static COBRACOMJB_PLDS: &[RomEntry] = &[RomEntry {
    name: "pal16l8a-2cn.bin",
    size: 0x0104,
    crc32: 0x3ef8_cf68,
    offset: 0x0000,
    flags: OPT,
}];

static COBRACOMJB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOMJB_MAIN,
    },
    RomRegionDesc {
        name: "mainbank",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: COBRACOMJB_MAINBANK,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: COBRACOMJB_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x8000, fill_byte: 0x00, entries: COBRACOMJB_CHAR },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOMJB_SPRITES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOMJB_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: COBRACOMJB_TILES2,
    },
    RomRegionDesc { name: "proms", total_size: 0x0500, fill_byte: 0x00, entries: COBRACOMJB_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0104, fill_byte: 0xFF, entries: COBRACOMJB_PLDS },
];

static COBRACOMJB_DESC: RomSetDesc = RomSetDesc {
    shortname: "cobracomjb",
    parent: Some("cobracom"),
    bios: None,
    description: "Cobra-Command (Japan, bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COBRACOMJB_REGIONS,
};

/// All 30 static ROM set descriptors for the Data East DEC8 hardware family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &LASTMISN_DESC,
    &LASTMISNU6_DESC,
    &LASTMISNU5_DESC,
    &LASTMISNJ_DESC,
    &SHACKLED_DESC,
    &BREYWOOD_DESC,
    &GONDO_DESC,
    &GONDOU_DESC,
    &MAKYOSEN_DESC,
    &GARYORET_DESC,
    &GHOSTB_DESC,
    &GHOSTB2A_DESC,
    &GHOSTB3_DESC,
    &GHOSTB3A_DESC,
    &MEIKYUH_DESC,
    &MEIKYUHBL_DESC,
    &CSILVER_DESC,
    &CSILVERJ_DESC,
    &CSILVERJA_DESC,
    &OSCAR_DESC,
    &OSCARU_DESC,
    &OSCARJ1_DESC,
    &OSCARJ2_DESC,
    &SRDARWIN_DESC,
    &SRDARWINJ_DESC,
    &COBRACOM_DESC,
    &COBRACOMA_DESC,
    &COBRACOMB_DESC,
    &COBRACOMJ_DESC,
    &COBRACOMJB_DESC,
];
