//! Static ROM set manifests for Galaxian, Galaga, and clones.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static ASTRIANS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astrians.7h",
        size: 0x800,
        crc32: 0x21EBA3D0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astrians.7j",
        size: 0x800,
        crc32: 0xF3A436CD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astrians.7k",
        size: 0x800,
        crc32: 0x2915E38B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astrians.7l",
        size: 0x800,
        crc32: 0x2DB56B2F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astrians.7m",
        size: 0x800,
        crc32: 0x41075EFB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ASTRIANS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "astrians.1h",
        size: 0x800,
        crc32: 0x77C074B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "astrians.1k",
        size: 0x800,
        crc32: 0xC30FCC46,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ASTRIANS_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6l",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ASTRIANS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ASTRIANS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ASTRIANS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ASTRIANS_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `astrians`.
pub static ASTRIANS_DESC: RomSetDesc = RomSetDesc {
    shortname: "astrians",
    parent: Some("galaxian"),
    bios: None,
    description: "Astrians (clone of Swarm)",
    year: "1980",
    manufacturer: "bootleg (BGV Ltd.)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ASTRIANS_REGIONS,
};

static GALAGA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg1_1b.3p",
        size: 0x1000,
        crc32: 0xAB036C9F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1_2b.3m",
        size: 0x1000,
        crc32: 0xD9232240,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1_3.2m",
        size: 0x1000,
        crc32: 0x753CE503,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1_4b.2l",
        size: 0x1000,
        crc32: 0x499FCC76,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GALAGA_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1_5b.3f",
    size: 0x1000,
    crc32: 0xBB5CAAE3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1_7b.2c",
    size: 0x1000,
    crc32: 0xD016686B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1_9.4l",
    size: 0x1000,
    crc32: 0x58B2F47C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGA_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg1_11.4d",
        size: 0x1000,
        crc32: 0xAD447C80,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1_10.4f",
        size: 0x1000,
        crc32: 0xDD6F1AFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static GALAGA_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-5.5n",
        size: 0x20,
        crc32: 0x54603C6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-4.2n",
        size: 0x100,
        crc32: 0x59B6EDAB,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-3.1c",
        size: 0x100,
        crc32: 0x4A04BB6B,
        offset: 0x120,
        flags: RomFlags::NONE,
    },
];

static GALAGA_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-1.1d",
        size: 0x100,
        crc32: 0x7A2815B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-2.5c",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static GALAGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAGA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALAGA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: GALAGA_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: GALAGA_REG_6_ENTRIES,
    },
];

/// ROM set descriptor for `galaga`.
pub static GALAGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaga",
    parent: None,
    bios: None,
    description: "Galaga (Namco rev. B)",
    year: "1981",
    manufacturer: "Namco",
    driver_id: "galaga",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAGA_REGIONS,
};

static GALAGAMF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3200a.bin",
        size: 0x1000,
        crc32: 0x3EF0B053,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3300b.bin",
        size: 0x1000,
        crc32: 0x1B280831,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3400c.bin",
        size: 0x1000,
        crc32: 0x16233D33,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3500d.bin",
        size: 0x1000,
        crc32: 0x0AAF5C23,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GALAGAMF_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "3600fast.bin",
    size: 0x1000,
    crc32: 0x23D586E5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMF_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "3700g.bin",
    size: 0x1000,
    crc32: 0xB07F0AA4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2600j.bin",
    size: 0x1000,
    crc32: 0x58B2F47C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMF_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2800l.bin",
        size: 0x1000,
        crc32: 0xAD447C80,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2700k.bin",
        size: 0x1000,
        crc32: 0xDD6F1AFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static GALAGAMF_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-5.5n",
        size: 0x20,
        crc32: 0x54603C6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-4.2n",
        size: 0x100,
        crc32: 0x59B6EDAB,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-3.1c",
        size: 0x100,
        crc32: 0x4A04BB6B,
        offset: 0x120,
        flags: RomFlags::NONE,
    },
];

static GALAGAMF_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-1.1d",
        size: 0x100,
        crc32: 0x7A2815B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-2.5c",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static GALAGAMF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAGAMF_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALAGAMF_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: GALAGAMF_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: GALAGAMF_REG_6_ENTRIES,
    },
];

/// ROM set descriptor for `galagamf`.
pub static GALAGAMF_DESC: RomSetDesc = RomSetDesc {
    shortname: "galagamf",
    parent: Some("galaga"),
    bios: None,
    description: "Galaga (Midway set 1 with fast shoot hack)",
    year: "1981",
    manufacturer: "Namco (Midway license)",
    driver_id: "galaga",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAGAMF_REGIONS,
};

static GALAGAMK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "mk2-1", size: 0x1000, crc32: 0x23CEA1E2, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mk2-2",
        size: 0x1000,
        crc32: 0x89695B1A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3400c.bin",
        size: 0x1000,
        crc32: 0x16233D33,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mk2-4",
        size: 0x1000,
        crc32: 0x24B767F5,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GALAGAMK_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-5.3f",
    size: 0x1000,
    crc32: 0x3102FCCD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMK_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-7b.2c",
    size: 0x1000,
    crc32: 0xD016686B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-9.4l",
    size: 0x1000,
    crc32: 0x58B2F47C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMK_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg1-11.4d",
        size: 0x1000,
        crc32: 0xAD447C80,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1-10.4f",
        size: 0x1000,
        crc32: 0xDD6F1AFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static GALAGAMK_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-5.5n",
        size: 0x20,
        crc32: 0x54603C6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-4.2n",
        size: 0x100,
        crc32: 0x59B6EDAB,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-3.1c",
        size: 0x100,
        crc32: 0x4A04BB6B,
        offset: 0x120,
        flags: RomFlags::NONE,
    },
];

static GALAGAMK_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-1.1d",
        size: 0x100,
        crc32: 0x7A2815B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-2.5c",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static GALAGAMK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAGAMK_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALAGAMK_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: GALAGAMK_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: GALAGAMK_REG_6_ENTRIES,
    },
];

/// ROM set descriptor for `galagamk`.
pub static GALAGAMK_DESC: RomSetDesc = RomSetDesc {
    shortname: "galagamk",
    parent: Some("galaga"),
    bios: None,
    description: "Galaga (Midway set 2)",
    year: "1981",
    manufacturer: "Namco (Midway license)",
    driver_id: "galaga",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAGAMK_REGIONS,
};

static GALAGAMW_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "3200a.bin",
        size: 0x1000,
        crc32: 0x3EF0B053,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3300b.bin",
        size: 0x1000,
        crc32: 0x1B280831,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3400c.bin",
        size: 0x1000,
        crc32: 0x16233D33,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3500d.bin",
        size: 0x1000,
        crc32: 0x0AAF5C23,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GALAGAMW_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "3600e.bin",
    size: 0x1000,
    crc32: 0xBC556E76,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMW_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "3700g.bin",
    size: 0x1000,
    crc32: 0xB07F0AA4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMW_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2600j.bin",
    size: 0x1000,
    crc32: 0x58B2F47C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAMW_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2800l.bin",
        size: 0x1000,
        crc32: 0xAD447C80,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2700k.bin",
        size: 0x1000,
        crc32: 0xDD6F1AFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static GALAGAMW_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-5.5n",
        size: 0x20,
        crc32: 0x54603C6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-4.2n",
        size: 0x100,
        crc32: 0x59B6EDAB,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-3.1c",
        size: 0x100,
        crc32: 0x4A04BB6B,
        offset: 0x120,
        flags: RomFlags::NONE,
    },
];

static GALAGAMW_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-1.1d",
        size: 0x100,
        crc32: 0x7A2815B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-2.5c",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static GALAGAMW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMW_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMW_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAMW_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAGAMW_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALAGAMW_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: GALAGAMW_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: GALAGAMW_REG_6_ENTRIES,
    },
];

/// ROM set descriptor for `galagamw`.
pub static GALAGAMW_DESC: RomSetDesc = RomSetDesc {
    shortname: "galagamw",
    parent: Some("galaga"),
    bios: None,
    description: "Galaga (Midway set 1)",
    year: "1981",
    manufacturer: "Namco (Midway license)",
    driver_id: "galaga",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAGAMW_REGIONS,
};

static GALAGAO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg1-1.3p",
        size: 0x1000,
        crc32: 0xA3A0F743,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1-2.3m",
        size: 0x1000,
        crc32: 0x43BB0D5C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1-3.2m",
        size: 0x1000,
        crc32: 0x753CE503,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1-4.2l",
        size: 0x1000,
        crc32: 0x83874442,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GALAGAO_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-5.3f",
    size: 0x1000,
    crc32: 0x3102FCCD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-7.2c",
    size: 0x1000,
    crc32: 0x8995088D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAO_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-9.4l",
    size: 0x1000,
    crc32: 0x58B2F47C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAGAO_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg1-11.4d",
        size: 0x1000,
        crc32: 0xAD447C80,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1-10.4f",
        size: 0x1000,
        crc32: 0xDD6F1AFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static GALAGAO_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-5.5n",
        size: 0x20,
        crc32: 0x54603C6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-4.2n",
        size: 0x100,
        crc32: 0x59B6EDAB,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-3.1c",
        size: 0x100,
        crc32: 0x4A04BB6B,
        offset: 0x120,
        flags: RomFlags::NONE,
    },
];

static GALAGAO_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-1.1d",
        size: 0x100,
        crc32: 0x7A2815B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-2.5c",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static GALAGAO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALAGAO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAGAO_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALAGAO_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: GALAGAO_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: GALAGAO_REG_6_ENTRIES,
    },
];

/// ROM set descriptor for `galagao`.
pub static GALAGAO_DESC: RomSetDesc = RomSetDesc {
    shortname: "galagao",
    parent: Some("galaga"),
    bios: None,
    description: "Galaga (Namco)",
    year: "1981",
    manufacturer: "Namco",
    driver_id: "galaga",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAGAO_REGIONS,
};

static GALAKTRON_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galaktron_g1.bin",
        size: 0x800,
        crc32: 0xAC64AABE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaktron_g2.bin",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaktron_g3.bin",
        size: 0x800,
        crc32: 0xAAF038D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaktron_g4.bin",
        size: 0x800,
        crc32: 0x786D690A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaktron_g5.bin",
        size: 0x800,
        crc32: 0x9C1821BB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAKTRON_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galaktron_c2.bin",
        size: 0x800,
        crc32: 0x1B13CA05,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaktron_c1.bin",
        size: 0x800,
        crc32: 0x5CD7DF03,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAKTRON_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "galaktron_pr.bin",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAKTRON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAKTRON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAKTRON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAKTRON_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaktron`.
pub static GALAKTRON_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaktron",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaktron (Petaco S.A.)",
    year: "1979",
    manufacturer: "bootleg (Petaco S.A.)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAKTRON_REGIONS,
};

static GALAKTRONS3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1b.1b", size: 0x400, crc32: 0x7FA16C70, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2b.2b",
        size: 0x400,
        crc32: 0xAFEC8ADB,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3b.3b",
        size: 0x400,
        crc32: 0x770988B5,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4b.4b",
        size: 0x400,
        crc32: 0xDE7E7770,
        offset: 0xC00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5b.5b",
        size: 0x400,
        crc32: 0x8718391E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6b.6b",
        size: 0x400,
        crc32: 0x9175882B,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7a.7a",
        size: 0x400,
        crc32: 0x6A57F9E8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8a.8a",
        size: 0x400,
        crc32: 0x8EEB4C6F,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9a.9a",
        size: 0x400,
        crc32: 0x7BD2BEFA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10a.10a",
        size: 0x400,
        crc32: 0x05BF58ED,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
];

static GALAKTRONS3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.7a", size: 0x800, crc32: 0x833E112C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "9.9a", size: 0x800, crc32: 0xECA21395, offset: 0x800, flags: RomFlags::NONE },
];

static GALAKTRONS3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ims5610.bin",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAKTRONS3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAKTRONS3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAKTRONS3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAKTRONS3_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaktrons3`.
pub static GALAKTRONS3_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaktrons3",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaktron (Sede 3)",
    year: "1979",
    manufacturer: "bootleg (Sede 3)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAKTRONS3_REGIONS,
};

static GALAP1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7f.bin",
        size: 0x1000,
        crc32: 0x4335B1DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.w",
        size: 0x800,
        crc32: 0x4C7031C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx_1_4.rom",
        size: 0x800,
        crc32: 0xE71E1D9E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx_1_5.rom",
        size: 0x800,
        crc32: 0x6E65A3B2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAP1_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galmidw.1j",
        size: 0x800,
        crc32: 0x84DECF98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.1k",
        size: 0x800,
        crc32: 0xC31ADA9E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAP1_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAP1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAP1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAP1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAP1_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galap1`.
pub static GALAP1_DESC: RomSetDesc = RomSetDesc {
    shortname: "galap1",
    parent: Some("galaxian"),
    bios: None,
    description: "Space Invaders Galactica (hack of 'Galaxian (Namco set 2)')",
    year: "1979",
    manufacturer: "hack",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAP1_REGIONS,
};

static GALAP2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p2-1.1", size: 0x800, crc32: 0xACFDE501, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p2-2.2",
        size: 0x800,
        crc32: 0x65CF3C77,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2-3.3",
        size: 0x800,
        crc32: 0x9EEF9AE6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2-4.4",
        size: 0x800,
        crc32: 0x56A5DDD1,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2-5.5",
        size: 0x800,
        crc32: 0xF4BC7262,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAP2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galii.1j",
        size: 0x800,
        crc32: 0x3DCDB3D2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galii.1k",
        size: 0x800,
        crc32: 0x25789C21,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAP2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAP2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAP2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAP2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAP2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galap2`.
pub static GALAP2_DESC: RomSetDesc = RomSetDesc {
    shortname: "galap2",
    parent: Some("galaxian"),
    bios: None,
    description: "GX Part 2 (hack of Galaxian)",
    year: "1979",
    manufacturer: "hack (International Scientific)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAP2_REGIONS,
};

static GALAP4_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galnamco.u",
        size: 0x800,
        crc32: 0xACFDE501,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galnamco.v",
        size: 0x800,
        crc32: 0x65CF3C77,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galnamco.w",
        size: 0x800,
        crc32: 0x9EEF9AE6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galnamco.y",
        size: 0x800,
        crc32: 0x56A5DDD1,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galnamco.z",
        size: 0x800,
        crc32: 0xF4BC7262,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAP4_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galx_4c1.rom",
        size: 0x800,
        crc32: 0xD5E88AB4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx_4c2.rom",
        size: 0x800,
        crc32: 0xA57B83E4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAP4_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAP4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAP4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAP4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAP4_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galap4`.
pub static GALAP4_DESC: RomSetDesc = RomSetDesc {
    shortname: "galap4",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian Part 4 (hack)",
    year: "1979",
    manufacturer: "hack (G.G.I)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAP4_REGIONS,
};

static GALAPX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "galx.u", size: 0x800, crc32: 0x79E4007D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "galx.v",
        size: 0x800,
        crc32: 0xBC16064E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx.w",
        size: 0x800,
        crc32: 0x72D2D3EE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx.y",
        size: 0x800,
        crc32: 0xAFE397F3,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx.z",
        size: 0x800,
        crc32: 0x778C0D3C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAPX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galx.1h",
        size: 0x800,
        crc32: 0xE8810654,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx.1k",
        size: 0x800,
        crc32: 0xCBE84A76,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAPX_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAPX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAPX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAPX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAPX_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galapx`.
pub static GALAPX_DESC: RomSetDesc = RomSetDesc {
    shortname: "galapx",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian Part X (hack of 'Moon Alien')",
    year: "1979",
    manufacturer: "hack",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAPX_REGIONS,
};

static GALAXBSF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bn", size: 0x400, crc32: 0xCC37B774, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.bn", size: 0x400, crc32: 0xC6D21F03, offset: 0x400, flags: RomFlags::NONE },
    RomEntry { name: "3.bn", size: 0x400, crc32: 0x30E28016, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "4.bn", size: 0x400, crc32: 0xDE7E7770, offset: 0xC00, flags: RomFlags::NONE },
    RomEntry {
        name: "5.bn",
        size: 0x400,
        crc32: 0xA916C919,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.bn",
        size: 0x400,
        crc32: 0x9175882B,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.bn",
        size: 0x400,
        crc32: 0x1237B9DA,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bn",
        size: 0x400,
        crc32: 0x78C53607,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.bn",
        size: 0x400,
        crc32: 0x901894CC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.bn",
        size: 0x400,
        crc32: 0x5876F695,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
];

static GALAXBSF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "11.bn", size: 0x800, crc32: 0x39FB43A4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "12.bn",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXBSF_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXBSF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXBSF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXBSF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXBSF_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxbsf`.
pub static GALAXBSF_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxbsf",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (bootleg, set 1)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXBSF_REGIONS,
};

static GALAXBSF2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gal00eg.ic41",
        size: 0x400,
        crc32: 0x7C44510C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal01eg.ic5",
        size: 0x400,
        crc32: 0x2A426500,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal02.ic6",
        size: 0x400,
        crc32: 0x30E28016,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal03.ic7",
        size: 0x400,
        crc32: 0xDE7E7770,
        offset: 0xC00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal04.ic8",
        size: 0x400,
        crc32: 0xA916C919,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal05.ic9",
        size: 0x400,
        crc32: 0x9175882B,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal06.ic10",
        size: 0x400,
        crc32: 0x1237B9DA,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal07eg.ic11",
        size: 0x400,
        crc32: 0x16144658,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal08.ic12",
        size: 0x400,
        crc32: 0x901894CC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal09.ic13",
        size: 0x400,
        crc32: 0x5876F695,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
];

static GALAXBSF2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gal00eg.ic4",
    size: 0x400,
    crc32: 0x1038467F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXBSF2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galaxian.1h",
        size: 0x800,
        crc32: 0x39FB43A4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.1k",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXBSF2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXBSF2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXBSF2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "unknown",
        total_size: 0x400,
        fill_byte: 0x00,
        entries: GALAXBSF2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXBSF2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXBSF2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `galaxbsf2`.
pub static GALAXBSF2_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxbsf2",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (bootleg, set 3)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXBSF2_REGIONS,
};

static GALAXCIRSA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cirsagal.1",
        size: 0x800,
        crc32: 0xAC64AABE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cirsagal.2",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cirsagal.3",
        size: 0x800,
        crc32: 0x7C86FC8A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cirsagal.4",
        size: 0x800,
        crc32: 0x786D690A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cirsagal.5",
        size: 0x800,
        crc32: 0x863A688F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXCIRSA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cirsagal.h",
        size: 0x800,
        crc32: 0x6BABD14E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cirsagal.i",
        size: 0x800,
        crc32: 0x0997E81B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXCIRSA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6113_1.bin",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXCIRSA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXCIRSA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXCIRSA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXCIRSA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxcirsa`.
pub static GALAXCIRSA_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxcirsa",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Cirsa Spanish bootleg)",
    year: "1979",
    manufacturer: "bootleg (Cirsa)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXCIRSA_REGIONS,
};

static GALAXIAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galmidw.u",
        size: 0x800,
        crc32: 0x745E2D61,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.v",
        size: 0x800,
        crc32: 0x9C999A40,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.w",
        size: 0x800,
        crc32: 0xB5894925,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.y",
        size: 0x800,
        crc32: 0x6B3CA10B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "7l", size: 0x800, crc32: 0x1B933207, offset: 0x2000, flags: RomFlags::NONE },
];

static GALAXIAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1h.bin", size: 0x800, crc32: 0x39FB43A4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "1k.bin",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIAN_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIAN_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxian`.
pub static GALAXIAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxian",
    parent: None,
    bios: None,
    description: "Galaxian (Namco set 1)",
    year: "1979",
    manufacturer: "Namco",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIAN_REGIONS,
};

static GALAXIANA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7f.bin",
        size: 0x1000,
        crc32: 0x4335B1DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7j.bin",
        size: 0x1000,
        crc32: 0x4E6F66A1,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7l.bin",
        size: 0x800,
        crc32: 0x5341D75A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1h.bin", size: 0x800, crc32: 0x39FB43A4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "1k.bin",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxiana`.
pub static GALAXIANA_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxiana",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Namco set 2)",
    year: "1979",
    manufacturer: "Namco",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANA_REGIONS,
};

static GALAXIANBL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gal00eg.ic4",
        size: 0x400,
        crc32: 0x7C44510C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal01eg.ic5",
        size: 0x400,
        crc32: 0x2A426500,
        offset: 0x400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal02.ic6",
        size: 0x400,
        crc32: 0x30E28016,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal03.ic7",
        size: 0x400,
        crc32: 0xDE7E7770,
        offset: 0xC00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal04.ic8",
        size: 0x400,
        crc32: 0xA916C919,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal05.ic9",
        size: 0x400,
        crc32: 0x9175882B,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal06.ic10",
        size: 0x400,
        crc32: 0x1237B9DA,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal07eg.ic11",
        size: 0x400,
        crc32: 0x16144658,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal08.ic12",
        size: 0x400,
        crc32: 0x901894CC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gal09.ic13",
        size: 0x400,
        crc32: 0x5876F695,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
];

static GALAXIANBL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galaxian.1h",
        size: 0x800,
        crc32: 0x39FB43A4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.1k",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANBL_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANBL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANBL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANBL_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianbl`.
pub static GALAXIANBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianbl",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (bootleg, set 2)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANBL_REGIONS,
};

static GALAXIANBL2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "h7.7h", size: 0x800, crc32: 0xD09B9F1A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "j7.7j",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k7.7k",
        size: 0x800,
        crc32: 0x4C7031C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "l7.7l",
        size: 0x800,
        crc32: 0x9471CDD3,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m7.7m",
        size: 0x800,
        crc32: 0x5766C95B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANBL2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "kl1.1kl",
        size: 0x800,
        crc32: 0x977E37CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hj1.1hj",
        size: 0x800,
        crc32: 0xD0BA22C9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANBL2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331-1j.6l",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANBL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANBL2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANBL2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANBL2_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianbl2`.
pub static GALAXIANBL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianbl2",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (bootleg, set 4)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANBL2_REGIONS,
};

static GALAXIANBL3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1r.bin", size: 0x800, crc32: 0xAC64AABE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2r.bin",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3r.bin",
        size: 0x800,
        crc32: 0xAAF038D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4r.bin",
        size: 0x800,
        crc32: 0x89B76CA0,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5r.bin",
        size: 0x800,
        crc32: 0x863A688F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANBL3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1kl.bin",
        size: 0x800,
        crc32: 0x977E37CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2hj.bin",
        size: 0x800,
        crc32: 0xD0BA22C9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANBL3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "im8610.6l",
    size: 0x20,
    crc32: 0x4A3C88A5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANBL3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANBL3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANBL3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANBL3_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianbl3`.
pub static GALAXIANBL3_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianbl3",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Spanish bootleg)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANBL3_REGIONS,
};

static GALAXIANEM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "fg1.bin",
        size: 0x800,
        crc32: 0x3D5D9BAE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg2.bin",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg3.bin",
        size: 0x800,
        crc32: 0x7C86FC8A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg4.bin",
        size: 0x800,
        crc32: 0xD74BDD2A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg5.bin",
        size: 0x800,
        crc32: 0xF93FDD30,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANEM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "hj.bin", size: 0x800, crc32: 0x5F1B4996, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "kl.bin",
        size: 0x800,
        crc32: 0x18DF5C90,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANEM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "im5610.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANEM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANEM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANEM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANEM_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianem`.
pub static GALAXIANEM_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianem",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Electromar Spanish bootleg)",
    year: "1980",
    manufacturer: "bootleg (Electromar)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANEM_REGIONS,
};

static GALAXIANI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cp-1.8g",
        size: 0x800,
        crc32: 0xE8F3AA67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp-2.8f",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp-3.8e",
        size: 0x800,
        crc32: 0x4C7031C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp-4.8d",
        size: 0x800,
        crc32: 0x097D92A2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp-5.8c",
        size: 0x800,
        crc32: 0x5341D75A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cp-7.1k",
        size: 0x800,
        crc32: 0x287159B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cp-6.1j",
        size: 0x800,
        crc32: 0x6FB54CB1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANI_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANI_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxiani`.
pub static GALAXIANI_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxiani",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Irem)",
    year: "1979",
    manufacturer: "Namco (Irem license)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANI_REGIONS,
};

static GALAXIANIII_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galiii_u.u",
        size: 0x800,
        crc32: 0xE8F3AA67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galiii_v.v",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galiii_x.x",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galiii_y.y",
        size: 0x800,
        crc32: 0x87B24AB8,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galiii_z.z",
        size: 0x800,
        crc32: 0xB960ABBD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANIII_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1h", size: 0x800, crc32: 0x84DECF98, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "1k", size: 0x800, crc32: 0xC31ADA9E, offset: 0x800, flags: RomFlags::NONE },
];

static GALAXIANIII_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANIII_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANIII_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANIII_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANIII_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianiii`.
pub static GALAXIANIII_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianiii",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian III (bootleg of Galaxian)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANIII_REGIONS,
};

static GALAXIANM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galmidw.u",
        size: 0x800,
        crc32: 0x745E2D61,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.v",
        size: 0x800,
        crc32: 0x9C999A40,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.w",
        size: 0x800,
        crc32: 0xB5894925,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.y",
        size: 0x800,
        crc32: 0x6B3CA10B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.z",
        size: 0x800,
        crc32: 0xCB24F797,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galaxian.j1",
        size: 0x800,
        crc32: 0x84DECF98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.l1",
        size: 0x800,
        crc32: 0xC31ADA9E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANM_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianm`.
pub static GALAXIANM_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianm",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Midway set 1)",
    year: "1979",
    manufacturer: "Namco (Midway license)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANM_REGIONS,
};

static GALAXIANMO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galaxian.u",
        size: 0x800,
        crc32: 0xFAC42D34,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.v",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.w",
        size: 0x800,
        crc32: 0x4C7031C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.y",
        size: 0x800,
        crc32: 0x96A7AC94,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7l.bin",
        size: 0x800,
        crc32: 0x5341D75A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANMO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galaxian.j1",
        size: 0x800,
        crc32: 0x84DECF98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galaxian.l1",
        size: 0x800,
        crc32: 0xC31ADA9E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANMO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANMO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANMO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANMO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANMO_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianmo`.
pub static GALAXIANMO_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianmo",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Midway set 2)",
    year: "1979",
    manufacturer: "Namco (Midway license)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANMO_REGIONS,
};

static GALAXIANRP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4.7k", size: 0x800, crc32: 0xE8F3AA67, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5.7j", size: 0x800, crc32: 0xF58283E3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "6.7h",
        size: 0x800,
        crc32: 0x4C7031C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.7f",
        size: 0x800,
        crc32: 0x097D92A2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.7l",
        size: 0x800,
        crc32: 0x5341D75A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANRP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2.1j", size: 0x800, crc32: 0xB8629CC6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "1.1l", size: 0x800, crc32: 0x6D42351C, offset: 0x800, flags: RomFlags::NONE },
];

static GALAXIANRP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static GALAXIANRP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANRP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANRP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANRP_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxianrp`.
pub static GALAXIANRP_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxianrp",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Rene Pierre bootleg)",
    year: "1979",
    manufacturer: "bootleg (Valadon Automation / Rene Pierre)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANRP_REGIONS,
};

static GALAXIANT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-03.8g",
        size: 0x800,
        crc32: 0xE8F3AA67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gl-04.8f",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gl-05.8e",
        size: 0x800,
        crc32: 0x4C7031C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gl-06.8d",
        size: 0x800,
        crc32: 0x097D92A2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gl-07.8c",
        size: 0x800,
        crc32: 0x5341D75A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXIANT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gl-02.1k",
        size: 0x800,
        crc32: 0xD14F7510,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gl-01.1j",
        size: 0x800,
        crc32: 0x968B6016,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXIANT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXIANT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXIANT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXIANT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXIANT_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxiant`.
pub static GALAXIANT_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxiant",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Taito)",
    year: "1979",
    manufacturer: "Namco (Taito license)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXIANT_REGIONS,
};

static GALAXRCGG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7f.bin",
        size: 0x1000,
        crc32: 0xC06EEB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7j.bin",
        size: 0x1000,
        crc32: 0x182FF334,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7l.bin",
        size: 0x1000,
        crc32: 0x420DBBF6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXRCGG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1hj.bin",
        size: 0x800,
        crc32: 0x23E627FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1kl.bin",
        size: 0x800,
        crc32: 0x0DBCEE5B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXRCGG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gxrf.6l",
    size: 0x20,
    crc32: 0x992350E5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXRCGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXRCGG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXRCGG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXRCGG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxrcgg`.
pub static GALAXRCGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxrcgg",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian Growing Galaxip / Galaxian Nave Creciente (Recreativos Covadonga Spanish bootleg)",
    year: "1980",
    manufacturer: "bootleg (Recreativos Covadonga)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXRCGG_REGIONS,
};

static GALAXRF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "princip1.u",
        size: 0x800,
        crc32: 0x3D5D9BAE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "princip2.v",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "princip3.w",
        size: 0x800,
        crc32: 0xAAF038D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "princip4.y",
        size: 0x800,
        crc32: 0xD74BDD2A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "princip5.z",
        size: 0x800,
        crc32: 0x7EEB9E63,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXRF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "graphhj.j1",
        size: 0x800,
        crc32: 0x39FB43A4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "graphkl.l1",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXRF_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXRF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXRF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXRF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXRF_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxrf`.
pub static GALAXRF_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxrf",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian (Recreativos Franco S.A. Spanish bootleg)",
    year: "1980",
    manufacturer: "bootleg (Recreativos Franco S.A.)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXRF_REGIONS,
};

static GALAXRFGG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gxrf.7f",
        size: 0x1000,
        crc32: 0xC06EEB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gxrf.7j",
        size: 0x1000,
        crc32: 0x182FF334,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gxrf.7l",
        size: 0x800,
        crc32: 0xEE827E75,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXRFGG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gxrf.1jh",
        size: 0x800,
        crc32: 0x23E627FF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gxrf.1lk",
        size: 0x800,
        crc32: 0x0DBCEE5B,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXRFGG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gxrf.6l",
    size: 0x20,
    crc32: 0x992350E5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXRFGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXRFGG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXRFGG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXRFGG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxrfgg`.
pub static GALAXRFGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxrfgg",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian Growing Galaxip / Galaxian Nave Creciente (Recreativos Franco S.A. Spanish bootleg)",
    year: "1980",
    manufacturer: "bootleg (Recreativos Franco S.A.)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXRFGG_REGIONS,
};

static GALAXYX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sg1", size: 0x800, crc32: 0xD493CFD1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "sg2", size: 0x800, crc32: 0xF58283E3, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "sg3", size: 0x800, crc32: 0x4C7031C0, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "sg4", size: 0x800, crc32: 0x04329E33, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry {
        name: "sg5.7l",
        size: 0x800,
        crc32: 0x878DE26D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALAXYX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sg6.1h", size: 0x800, crc32: 0x39FB43A4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "sg7.1k",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALAXYX_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sgprom.6l",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALAXYX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALAXYX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALAXYX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALAXYX_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galaxyx`.
pub static GALAXYX_DESC: RomSetDesc = RomSetDesc {
    shortname: "galaxyx",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxy X (bootleg of Galaxian)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALAXYX_REGIONS,
};

static GALKAMIKA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3.bin", size: 0x800, crc32: 0x51BA70AC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.bin",
        size: 0x800,
        crc32: 0xAAF038D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x786D690A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0xB1A8DFEA,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALKAMIKA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "hj.bin", size: 0x800, crc32: 0x5F1B4996, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "kl.bin",
        size: 0x800,
        crc32: 0x5CD7DF03,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
];

static GALKAMIKA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "m866l_im5610.6l",
    size: 0x20,
    crc32: 0xB549AD5A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALKAMIKA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALKAMIKA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALKAMIKA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALKAMIKA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galkamika`.
pub static GALKAMIKA_DESC: RomSetDesc = RomSetDesc {
    shortname: "galkamika",
    parent: Some("galaxian"),
    bios: None,
    description: "Kamikaze (Electrogame, Spanish bootleg of Galaxian)",
    year: "1979",
    manufacturer: "bootleg (Electrogame)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALKAMIKA_REGIONS,
};

static GALLAG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gallag.1",
        size: 0x1000,
        crc32: 0xA3A0F743,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gallag.2",
        size: 0x1000,
        crc32: 0x5EDA60A7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gallag.3",
        size: 0x1000,
        crc32: 0x753CE503,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gallag.4",
        size: 0x1000,
        crc32: 0x83874442,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static GALLAG_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gallag.5",
    size: 0x1000,
    crc32: 0x3102FCCD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALLAG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gallag.7",
    size: 0x1000,
    crc32: 0x8995088D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALLAG_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gallag.8",
    size: 0x1000,
    crc32: 0x169A98A4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALLAG_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gallag.a",
        size: 0x1000,
        crc32: 0xAD447C80,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gallag.9",
        size: 0x1000,
        crc32: 0xDD6F1AFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static GALLAG_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-5.5n",
        size: 0x20,
        crc32: 0x54603C6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-4.2n",
        size: 0x100,
        crc32: 0x59B6EDAB,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-3.1c",
        size: 0x100,
        crc32: 0x4A04BB6B,
        offset: 0x120,
        flags: RomFlags::NONE,
    },
];

static GALLAG_REG_7_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-1.1d",
        size: 0x100,
        crc32: 0x7A2815B4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom-2.5c",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static GALLAG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALLAG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALLAG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: GALLAG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALLAG_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: GALLAG_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: GALLAG_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: GALLAG_REG_7_ENTRIES,
    },
];

/// ROM set descriptor for `gallag`.
pub static GALLAG_DESC: RomSetDesc = RomSetDesc {
    shortname: "gallag",
    parent: Some("galaga"),
    bios: None,
    description: "Gallag",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "galaga",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALLAG_REGIONS,
};

static GALTURBO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galturbo.u",
        size: 0x800,
        crc32: 0xE8F3AA67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galx.v",
        size: 0x800,
        crc32: 0xBC16064E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "superg.w",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galturbo.y",
        size: 0x800,
        crc32: 0xA44F450F,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galturbo.z",
        size: 0x800,
        crc32: 0x3247F3D4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static GALTURBO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galturbo.1h",
        size: 0x800,
        crc32: 0xA713FD1A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galturbo.1k",
        size: 0x800,
        crc32: 0x28511790,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static GALTURBO_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static GALTURBO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: GALTURBO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: GALTURBO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: GALTURBO_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `galturbo`.
pub static GALTURBO_DESC: RomSetDesc = RomSetDesc {
    shortname: "galturbo",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian Turbo (hack of 'Super Galaxians')",
    year: "1979",
    manufacturer: "hack",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: GALTURBO_REGIONS,
};

static KAMAKAZI3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "f_r_a.bin",
        size: 0x800,
        crc32: 0xE8F3AA67,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_a.bin",
        size: 0x800,
        crc32: 0xF58283E3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_b.bin",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_r_c.bin",
        size: 0x800,
        crc32: 0xC8530A88,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f_r_d.bin",
        size: 0x800,
        crc32: 0xDA2D77E0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static KAMAKAZI3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "r_b.bin",
        size: 0x800,
        crc32: 0x977E37CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r_a.bin",
        size: 0x800,
        crc32: 0xD0BA22C9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static KAMAKAZI3_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KAMAKAZI3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: KAMAKAZI3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KAMAKAZI3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KAMAKAZI3_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `kamakazi3`.
pub static KAMAKAZI3_DESC: RomSetDesc = RomSetDesc {
    shortname: "kamakazi3",
    parent: Some("galaxian"),
    bios: None,
    description: "Kamakazi III (hack of 'Super Galaxians')",
    year: "1979",
    manufacturer: "hack",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: KAMAKAZI3_REGIONS,
};

static MOONALN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "galx.u", size: 0x800, crc32: 0x79E4007D, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "prg2.bin",
        size: 0x800,
        crc32: 0x59580B30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg3.bin",
        size: 0x800,
        crc32: 0xB64E9D12,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "superg.y",
        size: 0x800,
        crc32: 0x9463F753,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prg5.bin",
        size: 0x800,
        crc32: 0x8BB78987,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MOONALN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ca1.bin",
        size: 0x800,
        crc32: 0x074271DD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ca2.bin",
        size: 0x800,
        crc32: 0x84D90397,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MOONALN_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MOONALN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MOONALN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MOONALN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MOONALN_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `moonaln`.
pub static MOONALN_DESC: RomSetDesc = RomSetDesc {
    shortname: "moonaln",
    parent: Some("galaxian"),
    bios: None,
    description: "Moon Alien",
    year: "1979",
    manufacturer: "Namco / Nichibutsu (Karateco license?)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MOONALN_REGIONS,
};

static NEBULBEE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "nebulbee.01",
        size: 0x1000,
        crc32: 0xF405F2C4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nebulbee.02",
        size: 0x1000,
        crc32: 0x31022B60,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1_3.2m",
        size: 0x1000,
        crc32: 0x753CE503,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nebulbee.04",
        size: 0x1000,
        crc32: 0xD76788A5,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static NEBULBEE_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-5",
    size: 0x1000,
    crc32: 0x3102FCCD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NEBULBEE_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1-7",
    size: 0x1000,
    crc32: 0x8995088D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NEBULBEE_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "gg1_9.4l",
    size: 0x1000,
    crc32: 0x58B2F47C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NEBULBEE_REG_5_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "gg1_11.4d",
        size: 0x1000,
        crc32: 0xAD447C80,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gg1_10.4f",
        size: 0x1000,
        crc32: 0xDD6F1AFC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static NEBULBEE_REG_6_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom-5.5n",
        size: 0x20,
        crc32: 0x54603C6B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2n.bin",
        size: 0x100,
        crc32: 0xA547D33B,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1c.bin",
        size: 0x100,
        crc32: 0xB6F585FB,
        offset: 0x120,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5c.bin",
        size: 0x100,
        crc32: 0x8BD565F6,
        offset: 0x220,
        flags: RomFlags::NONE,
    },
];

static NEBULBEE_REG_7_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1d.bin",
    size: 0x100,
    crc32: 0x86D92B24,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NEBULBEE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEBULBEE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEBULBEE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEBULBEE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: NEBULBEE_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NEBULBEE_REG_5_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x320,
        fill_byte: 0x00,
        entries: NEBULBEE_REG_6_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: NEBULBEE_REG_7_ENTRIES,
    },
];

/// ROM set descriptor for `nebulbee`.
pub static NEBULBEE_DESC: RomSetDesc = RomSetDesc {
    shortname: "nebulbee",
    parent: Some("galaga"),
    bios: None,
    description: "Nebulous Bee",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "galaga",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: NEBULBEE_REGIONS,
};

static STARFGHT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ja.1", size: 0x400, crc32: 0xC6AB558B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "jb.2", size: 0x400, crc32: 0x34B99FED, offset: 0x400, flags: RomFlags::NONE },
    RomEntry { name: "jc.3", size: 0x400, crc32: 0x30E28016, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "jd.4", size: 0x400, crc32: 0xDE7E7770, offset: 0xC00, flags: RomFlags::NONE },
    RomEntry {
        name: "je.5",
        size: 0x400,
        crc32: 0xA916C919,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jf.6",
        size: 0x400,
        crc32: 0x9175882B,
        offset: 0x1400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jg.7",
        size: 0x400,
        crc32: 0x707C0F02,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jh.8",
        size: 0x400,
        crc32: 0x5DD26461,
        offset: 0x1C00,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ji.9",
        size: 0x400,
        crc32: 0x6651FE93,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jj.10",
        size: 0x400,
        crc32: 0x12C721B9,
        offset: 0x2400,
        flags: RomFlags::NONE,
    },
];

static STARFGHT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "k1.7a", size: 0x800, crc32: 0x977E37CF, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "k2.9a",
        size: 0x800,
        crc32: 0x15E387CE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static STARFGHT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mmi6331.7f",
    size: 0x20,
    crc32: 0x24652BC4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STARFGHT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: STARFGHT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STARFGHT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STARFGHT_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `starfght`.
pub static STARFGHT_DESC: RomSetDesc = RomSetDesc {
    shortname: "starfght",
    parent: Some("galaxian"),
    bios: None,
    description: "Star Fighter",
    year: "1979",
    manufacturer: "bootleg (Jeutel)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: STARFGHT_REGIONS,
};

static SUPERG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7f.bin",
        size: 0x1000,
        crc32: 0x4335B1DE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "superg.w",
        size: 0x800,
        crc32: 0xDDEABDAE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "superg.y",
        size: 0x800,
        crc32: 0x9463F753,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "superg.z",
        size: 0x800,
        crc32: 0xE6312E35,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SUPERG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "galmidw.1j",
        size: 0x800,
        crc32: 0x84DECF98,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.1k",
        size: 0x800,
        crc32: 0xC31ADA9E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SUPERG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SUPERG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SUPERG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SUPERG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `superg`.
pub static SUPERG_DESC: RomSetDesc = RomSetDesc {
    shortname: "superg",
    parent: Some("galaxian"),
    bios: None,
    description: "Super Galaxians (hack of 'Galaxian (Namco set 2)')",
    year: "1979",
    manufacturer: "hack",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERG_REGIONS,
};

static SUPERGX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sg1", size: 0x800, crc32: 0xB83F4578, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "sg2", size: 0x800, crc32: 0xD12CA054, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "sg3", size: 0x800, crc32: 0x53714CB1, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "sg4", size: 0x800, crc32: 0x2F36FC69, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "sg5", size: 0x800, crc32: 0x1E0ED4FD, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry {
        name: "sg6",
        size: 0x800,
        crc32: 0x4F3D97A8,
        offset: 0x2800,
        flags: RomFlags::BAD_DUMP,
    },
];

static SUPERGX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "sgg1", size: 0x800, crc32: 0xA1287BF6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "sgg1", size: 0x800, crc32: 0xA1287BF6, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "sgg2",
        size: 0x800,
        crc32: 0x528F1481,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sgg2",
        size: 0x800,
        crc32: 0x528F1481,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static SUPERGX_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "supergx.prm",
    size: 0x20,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];

static SUPERGX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SUPERGX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: SUPERGX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SUPERGX_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `supergx`.
pub static SUPERGX_DESC: RomSetDesc = RomSetDesc {
    shortname: "supergx",
    parent: Some("galaxian"),
    bios: None,
    description: "Super GX",
    year: "1980",
    manufacturer: "Namco / Nichibutsu",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERGX_REGIONS,
};

static SWARM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "swarm1.bin",
        size: 0x800,
        crc32: 0x21EBA3D0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "swarm2.bin",
        size: 0x800,
        crc32: 0xF3A436CD,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "swarm3.bin",
        size: 0x800,
        crc32: 0x2915E38B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "swarm4.bin",
        size: 0x800,
        crc32: 0x8BBBF486,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "swarm5.bin",
        size: 0x800,
        crc32: 0xF1B1987E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static SWARM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "swarma.bin",
        size: 0x800,
        crc32: 0xEF8657BB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "swarmb.bin",
        size: 0x800,
        crc32: 0x60C4BD31,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SWARM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SWARM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: SWARM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SWARM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SWARM_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `swarm`.
pub static SWARM_DESC: RomSetDesc = RomSetDesc {
    shortname: "swarm",
    parent: Some("galaxian"),
    bios: None,
    description: "Swarm (bootleg?)",
    year: "1979",
    manufacturer: "bootleg? (Subelectro)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SWARM_REGIONS,
};

static TST_GALX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "test.u", size: 0x800, crc32: 0x0614CD7F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "galmidw.v",
        size: 0x800,
        crc32: 0x9C999A40,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.w",
        size: 0x800,
        crc32: 0xB5894925,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "galmidw.y",
        size: 0x800,
        crc32: 0x6B3CA10B,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "7l", size: 0x800, crc32: 0x1B933207, offset: 0x2000, flags: RomFlags::NONE },
];

static TST_GALX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1h.bin", size: 0x800, crc32: 0x39FB43A4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "1k.bin",
        size: 0x800,
        crc32: 0x7E3F56A2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TST_GALX_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TST_GALX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: TST_GALX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TST_GALX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TST_GALX_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `tst_galx`.
pub static TST_GALX_DESC: RomSetDesc = RomSetDesc {
    shortname: "tst_galx",
    parent: Some("galaxian"),
    bios: None,
    description: "Galaxian Test ROM",
    year: "19??",
    manufacturer: "<unknown>",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: TST_GALX_REGIONS,
};

static ZEROTIME_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "zt-p01c.016",
        size: 0x800,
        crc32: 0x90A2BC61,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zt-2.016",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zt-3.016",
        size: 0x800,
        crc32: 0xAAF038D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zt-4.016",
        size: 0x800,
        crc32: 0x786D690A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "zt-5.016",
        size: 0x800,
        crc32: 0xAF9260D7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ZEROTIME_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ztc-2.016",
        size: 0x800,
        crc32: 0x1B13CA05,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ztc-1.016",
        size: 0x800,
        crc32: 0x5CD7DF03,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ZEROTIME_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZEROTIME_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ZEROTIME_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZEROTIME_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ZEROTIME_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `zerotime`.
pub static ZEROTIME_DESC: RomSetDesc = RomSetDesc {
    shortname: "zerotime",
    parent: Some("galaxian"),
    bios: None,
    description: "Zero Time (Petaco S.A.)",
    year: "1979",
    manufacturer: "bootleg? (Petaco S.A.)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ZEROTIME_REGIONS,
};

static ZEROTIMEA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x800, crc32: 0xAC64AABE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x800,
        crc32: 0xAAF038D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x800,
        crc32: 0x786D690A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.bin",
        size: 0x800,
        crc32: 0xAF9260D7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ZEROTIMEA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "hj.bin", size: 0x800, crc32: 0x84DECF98, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "kl.bin",
        size: 0x800,
        crc32: 0x18DF5C90,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ZEROTIMEA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.bin",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZEROTIMEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ZEROTIMEA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZEROTIMEA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ZEROTIMEA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `zerotimea`.
pub static ZEROTIMEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "zerotimea",
    parent: Some("galaxian"),
    bios: None,
    description: "Zero Time (Spanish bootleg, set 1)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ZEROTIMEA_REGIONS,
};

static ZEROTIMEB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p01-6b52-2716.bin",
        size: 0x800,
        crc32: 0x90A2BC61,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p02-f499-2716.bin",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p03a-eh61-2716.bin",
        size: 0x800,
        crc32: 0xAAF038D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p04-17c7-2716.bin",
        size: 0x800,
        crc32: 0x786D690A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p05-07fe-2716.bin",
        size: 0x800,
        crc32: 0xAF9260D7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ZEROTIMEB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7-2716.bin",
        size: 0x800,
        crc32: 0x39546539,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6-2716.bin",
        size: 0x800,
        crc32: 0xD10337C3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ZEROTIMEB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mb7051.6l",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZEROTIMEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ZEROTIMEB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZEROTIMEB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ZEROTIMEB_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `zerotimeb`.
pub static ZEROTIMEB_DESC: RomSetDesc = RomSetDesc {
    shortname: "zerotimeb",
    parent: Some("galaxian"),
    bios: None,
    description: "Zero Time (Spanish bootleg, set 2)",
    year: "1979",
    manufacturer: "bootleg",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ZEROTIMEB_REGIONS,
};

static ZEROTIMED_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "zerotime_datamat.bin",
    size: 0x4000,
    crc32: 0xBE60834B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZEROTIMED_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ztc-2.016",
        size: 0x800,
        crc32: 0x1B13CA05,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ztc-1.016",
        size: 0x800,
        crc32: 0x5CD7DF03,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ZEROTIMED_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZEROTIMED_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ZEROTIMED_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZEROTIMED_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ZEROTIMED_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `zerotimed`.
pub static ZEROTIMED_DESC: RomSetDesc = RomSetDesc {
    shortname: "zerotimed",
    parent: Some("galaxian"),
    bios: None,
    description: "Zero Time (Datamat)",
    year: "1979",
    manufacturer: "bootleg (Datamat)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ZEROTIMED_REGIONS,
};

static ZEROTIMEMC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "4_7k.bin",
        size: 0x800,
        crc32: 0xAC64AABE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_7j.bin",
        size: 0x800,
        crc32: 0xA433067E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6_7h.bin",
        size: 0x800,
        crc32: 0x7C86FC8A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7_7f.bin",
        size: 0x800,
        crc32: 0x786D690A,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3_7l.bin",
        size: 0x800,
        crc32: 0xAF9260D7,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ZEROTIMEMC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2_1hj.bin",
        size: 0x800,
        crc32: 0xBC7D0985,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1_1kl.bin",
        size: 0x800,
        crc32: 0xC48B88D0,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static ZEROTIMEMC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6l.bpr",
    size: 0x20,
    crc32: 0xC3AC9467,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static ZEROTIMEMC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ZEROTIMEMC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: ZEROTIMEMC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: ZEROTIMEMC_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `zerotimemc`.
pub static ZEROTIMEMC_DESC: RomSetDesc = RomSetDesc {
    shortname: "zerotimemc",
    parent: Some("galaxian"),
    bios: None,
    description: "Zero Time (Marti Colls)",
    year: "1979",
    manufacturer: "bootleg (Marti Colls)",
    driver_id: "galaxian",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ZEROTIMEMC_REGIONS,
};

/// All registered ROM sets in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ASTRIANS_DESC,
    &GALAGA_DESC,
    &GALAGAMF_DESC,
    &GALAGAMK_DESC,
    &GALAGAMW_DESC,
    &GALAGAO_DESC,
    &GALAKTRON_DESC,
    &GALAKTRONS3_DESC,
    &GALAP1_DESC,
    &GALAP2_DESC,
    &GALAP4_DESC,
    &GALAPX_DESC,
    &GALAXBSF_DESC,
    &GALAXBSF2_DESC,
    &GALAXCIRSA_DESC,
    &GALAXIAN_DESC,
    &GALAXIANA_DESC,
    &GALAXIANBL_DESC,
    &GALAXIANBL2_DESC,
    &GALAXIANBL3_DESC,
    &GALAXIANEM_DESC,
    &GALAXIANI_DESC,
    &GALAXIANIII_DESC,
    &GALAXIANM_DESC,
    &GALAXIANMO_DESC,
    &GALAXIANRP_DESC,
    &GALAXIANT_DESC,
    &GALAXRCGG_DESC,
    &GALAXRF_DESC,
    &GALAXRFGG_DESC,
    &GALAXYX_DESC,
    &GALKAMIKA_DESC,
    &GALLAG_DESC,
    &GALTURBO_DESC,
    &KAMAKAZI3_DESC,
    &MOONALN_DESC,
    &NEBULBEE_DESC,
    &STARFGHT_DESC,
    &SUPERG_DESC,
    &SUPERGX_DESC,
    &SWARM_DESC,
    &TST_GALX_DESC,
    &ZEROTIME_DESC,
    &ZEROTIMEA_DESC,
    &ZEROTIMEB_DESC,
    &ZEROTIMED_DESC,
    &ZEROTIMEMC_DESC,
];
