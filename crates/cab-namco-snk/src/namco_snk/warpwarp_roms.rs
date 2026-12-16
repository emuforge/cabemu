//! Static ROM set manifests for Namco Gee Bee / Bomb Bee / Cutie Q / Warp & Warp / Navarone / Kaitei / SOS (`warpwarp`) games and clones.
//!
//! Extracted from audited MAME `mame0289` (`src/mame/namco/warpwarp.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static GEEBEE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "geebee.1k",
            size: 0x1000,
            crc32: 0x8A5577E0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "geebee.3a",
                size: 0x400,
                crc32: 0xF257B21B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "geebee.3a",
                size: 0x400,
                crc32: 0xF257B21B,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `geebee`.
pub static GEEBEE_DESC: RomSetDesc = RomSetDesc {
    shortname: "geebee",
    parent: None,
    bios: None,
    description: "Gee Bee (Japan)",
    year: "1978",
    manufacturer: "Namco",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: GEEBEE_REGIONS,
};

static GEEBEEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "132",
                size: 0x400,
                crc32: 0x23252FC7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "133",
                size: 0x400,
                crc32: 0x0BC4D4CA,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "134",
                size: 0x400,
                crc32: 0x7899B4C1,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "135",
                size: 0x400,
                crc32: 0x0B6E6FCB,
                offset: 0xC00,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a_136",
                size: 0x400,
                crc32: 0xBD01437D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a_136",
                size: 0x400,
                crc32: 0xBD01437D,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `geebeea`.
pub static GEEBEEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "geebeea",
    parent: Some("geebee"),
    bios: None,
    description: "Gee Bee (UK)",
    year: "1978",
    manufacturer: "Namco (Alca license)",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: GEEBEEA_REGIONS,
};

static GEEBEEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.1m",
                size: 0x400,
                crc32: 0x23252FC7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.1p",
                size: 0x400,
                crc32: 0x0BC4D4CA,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.1s",
                size: 0x400,
                crc32: 0x7899B4C1,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.1t",
                size: 0x400,
                crc32: 0x0B6E6FCB,
                offset: 0xC00,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "geebee.3a",
                size: 0x400,
                crc32: 0xF257B21B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "geebee.3a",
                size: 0x400,
                crc32: 0xF257B21B,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `geebeeb`.
pub static GEEBEEB_DESC: RomSetDesc = RomSetDesc {
    shortname: "geebeeb",
    parent: Some("geebee"),
    bios: None,
    description: "Gee Bee (Europe)",
    year: "1978",
    manufacturer: "Namco (F.lli Bertolino license)",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: GEEBEEB_REGIONS,
};

static GEEBEEG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "geebee.1k",
            size: 0x1000,
            crc32: 0x8A5577E0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "geebeeg.3a",
                size: 0x400,
                crc32: 0xA45932BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "geebeeg.3a",
                size: 0x400,
                crc32: 0xA45932BA,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `geebeeg`.
pub static GEEBEEG_DESC: RomSetDesc = RomSetDesc {
    shortname: "geebeeg",
    parent: Some("geebee"),
    bios: None,
    description: "Gee Bee (US)",
    year: "1978",
    manufacturer: "Namco (Gremlin license)",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: GEEBEEG_REGIONS,
};

static SOS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sos.p1",
                size: 0x800,
                crc32: 0xF70BDAFB,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sos.p2",
                size: 0x800,
                crc32: 0x58E9C480,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sos.chr",
            size: 0x800,
            crc32: 0x66F983E4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sos`.
pub static SOS_DESC: RomSetDesc = RomSetDesc {
    shortname: "sos",
    parent: None,
    bios: None,
    description: "SOS",
    year: "1979",
    manufacturer: "K.K. Tokki (Namco license)",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SOS_REGIONS,
};

static NAVARONE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "navarone.p1",
                size: 0x800,
                crc32: 0x5A32016B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "navarone.p2",
                size: 0x800,
                crc32: 0xB1C86FE3,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "navarone.chr",
            size: 0x800,
            crc32: 0xB26C6170,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `navarone`.
pub static NAVARONE_DESC: RomSetDesc = RomSetDesc {
    shortname: "navarone",
    parent: None,
    bios: None,
    description: "Navarone",
    year: "1980",
    manufacturer: "Namco",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: NAVARONE_REGIONS,
};

static KAITEIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "kaitein.p1",
                size: 0x800,
                crc32: 0xD88E10AE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kaitein.p2",
                size: 0x800,
                crc32: 0xAA9B5763,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "kaitein.chr",
            size: 0x800,
            crc32: 0x3125AF4D,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `kaitein`.
pub static KAITEIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "kaitein",
    parent: Some("kaitei"),
    bios: None,
    description: "Kaitei Takara Sagashi (Namco license)",
    year: "1980",
    manufacturer: "K.K. Tokki (Namco license)",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: KAITEIN_REGIONS,
};

static KAITEI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "kaitei_7.1k",
                size: 0x800,
                crc32: 0x32F70D48,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kaitei_7.1k",
                size: 0x800,
                crc32: 0x32F70D48,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kaitei_1.1m",
                size: 0x400,
                crc32: 0x9A7AB3B9,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kaitei_2.1p",
                size: 0x400,
                crc32: 0x5EEB0FFF,
                offset: 0x1400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kaitei_3.1s",
                size: 0x400,
                crc32: 0x5DFF4DF7,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kaitei_4.1t",
                size: 0x400,
                crc32: 0xE5F303D6,
                offset: 0x1C00,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "kaitei_5.bin",
                size: 0x400,
                crc32: 0x60FDB795,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kaitei_6.bin",
                size: 0x400,
                crc32: 0x21399ACE,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `kaitei`.
pub static KAITEI_DESC: RomSetDesc = RomSetDesc {
    shortname: "kaitei",
    parent: None,
    bios: None,
    description: "Kaitei Takara Sagashi",
    year: "1980",
    manufacturer: "K.K. Tokki",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: KAITEI_REGIONS,
};

static BOMBBEE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "tmm333.2k",
                size: 0x1000,
                crc32: 0xA442F22B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tmm333.1k",
                size: 0x1000,
                crc32: 0x81F805B3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "tmm334.4c",
            size: 0x800,
            crc32: 0x5F37D569,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `bombbee`.
pub static BOMBBEE_DESC: RomSetDesc = RomSetDesc {
    shortname: "bombbee",
    parent: None,
    bios: None,
    description: "Bomb Bee",
    year: "1979",
    manufacturer: "Namco",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: BOMBBEE_REGIONS,
};

static CUTIEQ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cutieq.1k",
            size: 0x2000,
            crc32: 0x6486CDCA,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cutieq.4c",
            size: 0x800,
            crc32: 0x0E1618C9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `cutieq`.
pub static CUTIEQ_DESC: RomSetDesc = RomSetDesc {
    shortname: "cutieq",
    parent: None,
    bios: None,
    description: "Cutie Q",
    year: "1979",
    manufacturer: "Namco",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CUTIEQ_REGIONS,
};

static WARPWARP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ww1_prg1.s10",
                size: 0x1000,
                crc32: 0xF5262F38,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ww1_prg2.s8",
                size: 0x1000,
                crc32: 0xDE8355DD,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ww1_prg3.s4",
                size: 0x1000,
                crc32: 0xBDD1DEC5,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ww1_chg1.s12",
            size: 0x800,
            crc32: 0x380994C8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `warpwarp`.
pub static WARPWARP_DESC: RomSetDesc = RomSetDesc {
    shortname: "warpwarp",
    parent: None,
    bios: None,
    description: "Warp & Warp",
    year: "1981",
    manufacturer: "Namco",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: WARPWARP_REGIONS,
};

static WARPWARPR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "g-09601.2r",
                size: 0x1000,
                crc32: 0x916FFA35,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "g-09602.2m",
                size: 0x1000,
                crc32: 0x398BB87B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "g-09603.1p",
                size: 0x1000,
                crc32: 0x6B962FC4,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "g-09613.1t",
                size: 0x800,
                crc32: 0x60A67E76,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "g-9611.4c",
            size: 0x800,
            crc32: 0x00E6A326,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `warpwarpr`.
pub static WARPWARPR_DESC: RomSetDesc = RomSetDesc {
    shortname: "warpwarpr",
    parent: Some("warpwarp"),
    bios: None,
    description: "Warp Warp (Rock-Ola set 1)",
    year: "1981",
    manufacturer: "Namco (Rock-Ola license)",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: WARPWARPR_REGIONS,
};

static WARPWARPR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "g-09601.2r",
                size: 0x1000,
                crc32: 0x916FFA35,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "g-09602.2m",
                size: 0x1000,
                crc32: 0x398BB87B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "g-09603.1p",
                size: 0x1000,
                crc32: 0x6B962FC4,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "g-09612.1t",
                size: 0x800,
                crc32: 0xB91E9E79,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "g-9611.4c",
            size: 0x800,
            crc32: 0x00E6A326,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `warpwarpr2`.
pub static WARPWARPR2_DESC: RomSetDesc = RomSetDesc {
    shortname: "warpwarpr2",
    parent: Some("warpwarp"),
    bios: None,
    description: "Warp Warp (Rock-Ola set 2)",
    year: "1981",
    manufacturer: "Namco (Rock-Ola license)",
    driver_id: "warpwarp",
    screen: ScreenSpec {
        width: 272,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: WARPWARPR2_REGIONS,
};

/// All static ROM set manifests for `warpwarp`.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &GEEBEE_DESC,
    &GEEBEEA_DESC,
    &GEEBEEB_DESC,
    &GEEBEEG_DESC,
    &SOS_DESC,
    &NAVARONE_DESC,
    &KAITEIN_DESC,
    &KAITEI_DESC,
    &BOMBBEE_DESC,
    &CUTIEQ_DESC,
    &WARPWARP_DESC,
    &WARPWARPR_DESC,
    &WARPWARPR2_DESC,
];
