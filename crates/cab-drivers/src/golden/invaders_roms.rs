//! Static ROM set manifests for Space Invaders (`mw8080bw`) and clones.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static INVADERS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "9316b-0869_m739h.h1",
        size: 0x800,
        crc32: 0x734F5AD8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9316b-0856_m739g.g1",
        size: 0x800,
        crc32: 0x6BFACA4A,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9316b-0855_m739f.f1",
        size: 0x800,
        crc32: 0x0CCEAD96,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9316b-0854_m739e.e1",
        size: 0x800,
        crc32: 0x14E538B0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static INVADERS_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "maincpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: INVADERS_REG_0_ENTRIES,
}];

/// ROM set descriptor for `invaders`.
pub static INVADERS_DESC: RomSetDesc = RomSetDesc {
    shortname: "invaders",
    parent: None,
    bios: None,
    description: "Space Invaders / Space Invaders M",
    year: "1978",
    manufacturer: "Taito / Midway",
    driver_id: "mw8080bw",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: INVADERS_REGIONS,
};

static SISV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sv0h.36",
        size: 0x400,
        crc32: 0x86BB8CB6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv11.35",
        size: 0x400,
        crc32: 0xFEBE6D1A,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv12.34",
        size: 0x400,
        crc32: 0xA08E7202,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv04.31",
        size: 0x400,
        crc32: 0x1293B826,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv13.42",
        size: 0x400,
        crc32: 0xA9011634,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv14.41",
        size: 0x400,
        crc32: 0x58730370,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
];

static SISV_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "maincpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: SISV_REG_0_ENTRIES,
}];

/// ROM set descriptor for `sisv`.
pub static SISV_DESC: RomSetDesc = RomSetDesc {
    shortname: "sisv",
    parent: Some("invaders"),
    bios: None,
    description: "Space Invaders (SV Version rev 4)",
    year: "1978",
    manufacturer: "Taito",
    driver_id: "mw8080bw",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SISV_REGIONS,
};

static SISV1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sv01.36",
        size: 0x400,
        crc32: 0xD0C32D72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv02.35",
        size: 0x400,
        crc32: 0x0E159534,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv03.34",
        size: 0x400,
        crc32: 0x00000000,
        offset: 0x800,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "sv04.31",
        size: 0x400,
        crc32: 0x1293B826,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv05.42",
        size: 0x400,
        crc32: 0x00000000,
        offset: 0x1800,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "sv06.41",
        size: 0x400,
        crc32: 0x2C68E0B4,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
];

static SISV1_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "maincpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: SISV1_REG_0_ENTRIES,
}];

/// ROM set descriptor for `sisv1`.
pub static SISV1_DESC: RomSetDesc = RomSetDesc {
    shortname: "sisv1",
    parent: Some("invaders"),
    bios: None,
    description: "Space Invaders (SV Version rev 1)",
    year: "1978",
    manufacturer: "Taito",
    driver_id: "mw8080bw",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SISV1_REGIONS,
};

static SISV2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sv01.36",
        size: 0x400,
        crc32: 0xD0C32D72,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv02.35",
        size: 0x400,
        crc32: 0x0E159534,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv10.34",
        size: 0x400,
        crc32: 0x483E651E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv04.31",
        size: 0x400,
        crc32: 0x1293B826,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv09.42",
        size: 0x400,
        crc32: 0xCD80B13F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv06.41",
        size: 0x400,
        crc32: 0x2C68E0B4,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
];

static SISV2_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "maincpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: SISV2_REG_0_ENTRIES,
}];

/// ROM set descriptor for `sisv2`.
pub static SISV2_DESC: RomSetDesc = RomSetDesc {
    shortname: "sisv2",
    parent: Some("invaders"),
    bios: None,
    description: "Space Invaders (SV Version rev 2)",
    year: "1978",
    manufacturer: "Taito",
    driver_id: "mw8080bw",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SISV2_REGIONS,
};

static SISV3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sv0h.36",
        size: 0x400,
        crc32: 0x86BB8CB6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv02.35",
        size: 0x400,
        crc32: 0x0E159534,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv10.34",
        size: 0x400,
        crc32: 0x483E651E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv04.31",
        size: 0x400,
        crc32: 0x1293B826,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv09.42",
        size: 0x400,
        crc32: 0xCD80B13F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sv06.41",
        size: 0x400,
        crc32: 0x2C68E0B4,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
];

static SISV3_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "maincpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: SISV3_REG_0_ENTRIES,
}];

/// ROM set descriptor for `sisv3`.
pub static SISV3_DESC: RomSetDesc = RomSetDesc {
    shortname: "sisv3",
    parent: Some("invaders"),
    bios: None,
    description: "Space Invaders (SV Version rev 3)",
    year: "1978",
    manufacturer: "Taito",
    driver_id: "mw8080bw",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SISV3_REGIONS,
};

static SITV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tv0h.s1",
        size: 0x800,
        crc32: 0xFEF18AAD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tv02.rp1",
        size: 0x800,
        crc32: 0x3C759A90,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tv03.n1",
        size: 0x800,
        crc32: 0x0AD3657F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tv04.m1",
        size: 0x800,
        crc32: 0xCD2C67F6,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SITV_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "maincpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: SITV_REG_0_ENTRIES,
}];

/// ROM set descriptor for `sitv`.
pub static SITV_DESC: RomSetDesc = RomSetDesc {
    shortname: "sitv",
    parent: Some("invaders"),
    bios: None,
    description: "Space Invaders (TV Version rev 2)",
    year: "1978",
    manufacturer: "Taito",
    driver_id: "mw8080bw",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SITV_REGIONS,
};

static SITV1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tv01.s1",
        size: 0x800,
        crc32: 0x9F37B146,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tv02.rp1",
        size: 0x800,
        crc32: 0x3C759A90,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tv03.n1",
        size: 0x800,
        crc32: 0x0AD3657F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tv04.m1",
        size: 0x800,
        crc32: 0xCD2C67F6,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SITV1_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "maincpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: SITV1_REG_0_ENTRIES,
}];

/// ROM set descriptor for `sitv1`.
pub static SITV1_DESC: RomSetDesc = RomSetDesc {
    shortname: "sitv1",
    parent: Some("invaders"),
    bios: None,
    description: "Space Invaders (TV Version rev 1)",
    year: "1978",
    manufacturer: "Taito",
    driver_id: "mw8080bw",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SITV1_REGIONS,
};

/// All registered ROM sets in this module.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&INVADERS_DESC, &SISV_DESC, &SISV1_DESC, &SISV2_DESC, &SISV3_DESC, &SITV_DESC, &SITV1_DESC];
