//! Static ROM set manifests for Konami Nemesis, Salamander, and Bubble System boards.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static NEMESIS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "456-d01.12a",
                size: 0x8000,
                crc32: 0x35FF1AAA,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-d05.12c",
                size: 0x8000,
                crc32: 0x23155FAA,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-d02.13a",
                size: 0x8000,
                crc32: 0xAC0CF163,
                offset: 0x10000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-d06.13c",
                size: 0x8000,
                crc32: 0x023F22A9,
                offset: 0x10001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-d03.14a",
                size: 0x8000,
                crc32: 0x8CEFB25F,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-d07.14c",
                size: 0x8000,
                crc32: 0xD50B82CB,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-d04.15a",
                size: 0x8000,
                crc32: 0x9CA75592,
                offset: 0x30000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-d08.15c",
                size: 0x8000,
                crc32: 0x03C0B7F5,
                offset: 0x30001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "456-d09.9c",
            size: 0x4000,
            crc32: 0x26BF9636,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a01.fse",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "400-a02.fse",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static NEMESIS_SET: RomSetDesc = RomSetDesc {
    shortname: "nemesis",
    parent: None,
    bios: None,
    description: "Nemesis (ROM version)",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: NEMESIS_REGIONS,
};

static NEMESISUK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "456-e01.12a",
                size: 0x8000,
                crc32: 0xE1993F91,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-e05.12c",
                size: 0x8000,
                crc32: 0xC9761C78,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-e02.13a",
                size: 0x8000,
                crc32: 0xF6169C4B,
                offset: 0x10000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-e06.13c",
                size: 0x8000,
                crc32: 0xAF58C548,
                offset: 0x10001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-e03.14a",
                size: 0x8000,
                crc32: 0x8CEFB25F,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-e07.14c",
                size: 0x8000,
                crc32: 0xD50B82CB,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-e04.15a",
                size: 0x8000,
                crc32: 0x322423D0,
                offset: 0x30000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-e08.15c",
                size: 0x8000,
                crc32: 0xEB656266,
                offset: 0x30001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "456-b09.9c",
            size: 0x4000,
            crc32: 0x26BF9636,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a01.fse",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "400-a02.fse",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static NEMESISUK_SET: RomSetDesc = RomSetDesc {
    shortname: "nemesisuk",
    parent: Some("nemesis"),
    bios: None,
    description: "Nemesis (World?, ROM version)",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: NEMESISUK_REGIONS,
};

static KONAMIGT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "561-c01.12a",
                size: 0x8000,
                crc32: 0x56245BFD,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-c05.12c",
                size: 0x8000,
                crc32: 0x8D651F44,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-c02.13a",
                size: 0x8000,
                crc32: 0x3407B7CB,
                offset: 0x10000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-c06.13c",
                size: 0x8000,
                crc32: 0x209942D4,
                offset: 0x10001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-b03.14a",
                size: 0x8000,
                crc32: 0xAEF7DF48,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-b07.14c",
                size: 0x8000,
                crc32: 0xE9BD6250,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-b04.15a",
                size: 0x8000,
                crc32: 0x94BD4BD7,
                offset: 0x30000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-b08.15c",
                size: 0x8000,
                crc32: 0xB7236567,
                offset: 0x30001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "561-b09.9c",
            size: 0x4000,
            crc32: 0x539D0C49,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a01.fse",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "400-a02.fse",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static KONAMIGT_SET: RomSetDesc = RomSetDesc {
    shortname: "konamigt",
    parent: None,
    bios: None,
    description: "Konami GT",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KONAMIGT_REGIONS,
};

static RF2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a06.15l",
                size: 0x8000,
                crc32: 0xB99D8CFF,
                offset: 0x0,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
            RomEntry {
                name: "400-a04.10l",
                size: 0x8000,
                crc32: 0xD02C9552,
                offset: 0x1,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "561-a07.17l",
                size: 0x20000,
                crc32: 0xED6E7098,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "561-a05.12l",
                size: 0x20000,
                crc32: 0xDFE04425,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "400-e03.5l",
            size: 0x2000,
            crc32: 0xA5A8E57D,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a01.fse",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "400-a02.fse",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static RF2_SET: RomSetDesc = RomSetDesc {
    shortname: "rf2",
    parent: Some("konamigt"),
    bios: Some("bubsys"),
    description: "Konami RF2: Red Fighter",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RF2_REGIONS,
};

static TWINBEE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a06.15l",
                size: 0x8000,
                crc32: 0xB99D8CFF,
                offset: 0x0,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
            RomEntry {
                name: "400-a04.10l",
                size: 0x8000,
                crc32: 0xD02C9552,
                offset: 0x1,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "412-a07.17l",
                size: 0x20000,
                crc32: 0xD93C5499,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "412-a05.12l",
                size: 0x20000,
                crc32: 0x2B357069,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "400-e03.5l",
            size: 0x2000,
            crc32: 0xA5A8E57D,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a01.fse",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "400-a02.fse",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static TWINBEE_SET: RomSetDesc = RomSetDesc {
    shortname: "twinbee",
    parent: None,
    bios: Some("bubsys"),
    description: "TwinBee (ROM version)",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TWINBEE_REGIONS,
};

static GRADIUS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a06.15l",
                size: 0x8000,
                crc32: 0xB99D8CFF,
                offset: 0x0,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
            RomEntry {
                name: "400-a04.10l",
                size: 0x8000,
                crc32: 0xD02C9552,
                offset: 0x1,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "456-a07.17l",
                size: 0x20000,
                crc32: 0x92DF792C,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "456-a05.12l",
                size: 0x20000,
                crc32: 0x5CAFB263,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "400-e03.5l",
            size: 0x2000,
            crc32: 0xA5A8E57D,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a01.fse",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "400-a02.fse",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static GRADIUS_SET: RomSetDesc = RomSetDesc {
    shortname: "gradius",
    parent: Some("nemesis"),
    bios: Some("bubsys"),
    description: "Gradius (Japan, ROM version)",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GRADIUS_REGIONS,
};

static GWARRIOR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a06.15l",
                size: 0x8000,
                crc32: 0xB99D8CFF,
                offset: 0x0,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
            RomEntry {
                name: "400-a04.10l",
                size: 0x8000,
                crc32: 0xD02C9552,
                offset: 0x1,
                flags: RomFlags::SKIP_1.with(RomFlags::BIOS_OPTIONAL),
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "578-a07.17l",
                size: 0x20000,
                crc32: 0x0AEDACB5,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "578-a05.12l",
                size: 0x20000,
                crc32: 0x76240E2E,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "400-e03.5l",
            size: 0x2000,
            crc32: 0xA5A8E57D,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400-a01.fse",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "400-a02.fse",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static GWARRIOR_SET: RomSetDesc = RomSetDesc {
    shortname: "gwarrior",
    parent: None,
    bios: Some("bubsys"),
    description: "Galactic Warriors",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GWARRIOR_REGIONS,
};

static SALAMAND_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "587-d02.18b",
                size: 0x10000,
                crc32: 0xA42297F9,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-d05.18c",
                size: 0x10000,
                crc32: 0xF9130B0A,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-c03.17b",
                size: 0x20000,
                crc32: 0xE5CAF6E6,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-c06.17c",
                size: 0x20000,
                crc32: 0xC2F567EA,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-d09.11j",
            size: 0x8000,
            crc32: 0x5020972C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "vlm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-d08.8g",
            size: 0x4000,
            crc32: 0xF9AC6B82,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-c01.10a",
            size: 0x20000,
            crc32: 0x09FE0632,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static SALAMAND_SET: RomSetDesc = RomSetDesc {
    shortname: "salamand",
    parent: None,
    bios: None,
    description: "Salamander (version D)",
    year: "1986",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SALAMAND_REGIONS,
};

static SALAMANDJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "587-j02.18b",
                size: 0x10000,
                crc32: 0xF68EE99A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-j05.18c",
                size: 0x10000,
                crc32: 0x72C16128,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-c03.17b",
                size: 0x20000,
                crc32: 0xE5CAF6E6,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-c06.17c",
                size: 0x20000,
                crc32: 0xC2F567EA,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-d09.11j",
            size: 0x8000,
            crc32: 0x5020972C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "vlm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-d08.8g",
            size: 0x4000,
            crc32: 0xF9AC6B82,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-c01.10a",
            size: 0x20000,
            crc32: 0x09FE0632,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static SALAMANDJ_SET: RomSetDesc = RomSetDesc {
    shortname: "salamandj",
    parent: Some("salamand"),
    bios: None,
    description: "Salamander (version J)",
    year: "1986",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SALAMANDJ_REGIONS,
};

static SALAMANDT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5_27512.18b",
                size: 0x10000,
                crc32: 0xA42297F9,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6_27512.18c",
                size: 0x10000,
                crc32: 0xF9130B0A,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "10_27512.17b",
                size: 0x10000,
                crc32: 0xB83E8724,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4_27512.17c",
                size: 0x10000,
                crc32: 0xA6EF6DC4,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "9_27512.17b",
                size: 0x10000,
                crc32: 0xB4D2FEC9,
                offset: 0x60000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3_27512.17c",
                size: 0x10000,
                crc32: 0x6EA59643,
                offset: 0x60001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "2_tmm24256ap.11j",
            size: 0x8000,
            crc32: 0x7EB8BB88,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "vlm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1_27128.8g",
            size: 0x4000,
            crc32: 0xF9AC6B82,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8_27512.10a",
                size: 0x10000,
                crc32: 0xCF477DA4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7_27512.10a",
                size: 0x10000,
                crc32: 0x52384E79,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "pld",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "007366_pal8l14a.19d",
            size: 0x20,
            crc32: 0x77304735,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static SALAMANDT_SET: RomSetDesc = RomSetDesc {
    shortname: "salamandt",
    parent: Some("salamand"),
    bios: None,
    description: "Salamander (Tecfri license)",
    year: "1986",
    manufacturer: "Konami (Tecfri license)",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SALAMANDT_REGIONS,
};

static LIFEFRCE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "587-l02.18b",
                size: 0x10000,
                crc32: 0x4A44DA18,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-l05.18c",
                size: 0x10000,
                crc32: 0x2F8C1CBD,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6107.17b",
                size: 0x20000,
                crc32: 0xE5CAF6E6,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6108.17c",
                size: 0x20000,
                crc32: 0xC2F567EA,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-k09.11j",
            size: 0x8000,
            crc32: 0x2255FE8C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "vlm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-k08.8g",
            size: 0x4000,
            crc32: 0x7F0E9B41,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "6106.10a",
            size: 0x20000,
            crc32: 0x09FE0632,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static LIFEFRCE_SET: RomSetDesc = RomSetDesc {
    shortname: "lifefrce",
    parent: Some("salamand"),
    bios: None,
    description: "Lifeforce (US)",
    year: "1986",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LIFEFRCE_REGIONS,
};

static LIFEFRCEJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "587-n02.18b",
                size: 0x10000,
                crc32: 0x235DBA71,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-n05.18c",
                size: 0x10000,
                crc32: 0x054E569F,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-n03.17b",
                size: 0x20000,
                crc32: 0x9041F850,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "587-n06.17c",
                size: 0x20000,
                crc32: 0xFBA8B6AA,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-n09.11j",
            size: 0x8000,
            crc32: 0xE8496150,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "vlm",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-n08.8g",
            size: 0x4000,
            crc32: 0x7F0E9B41,
            offset: 0x0,
            flags: RomFlags::BAD_DUMP,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "587-c01.10a",
            size: 0x20000,
            crc32: 0x09FE0632,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static LIFEFRCEJ_SET: RomSetDesc = RomSetDesc {
    shortname: "lifefrcej",
    parent: Some("salamand"),
    bios: None,
    description: "Lifeforce (Japan)",
    year: "1987",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LIFEFRCEJ_REGIONS,
};

static BLKPNTHR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "604-f02.18b",
                size: 0x10000,
                crc32: 0x487BF8DA,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "604-f05.18c",
                size: 0x10000,
                crc32: 0xB08F8CA2,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "604-c03.17b",
                size: 0x20000,
                crc32: 0x815BC3B0,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "604-c06.17c",
                size: 0x20000,
                crc32: 0x4AF6BF7F,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "604-a08.11j",
            size: 0x8000,
            crc32: 0xAFF88A2B,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "604-a01.10a",
            size: 0x20000,
            crc32: 0xECEB64A6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static BLKPNTHR_SET: RomSetDesc = RomSetDesc {
    shortname: "blkpnthr",
    parent: None,
    bios: None,
    description: "Black Panther",
    year: "1987",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BLKPNTHR_REGIONS,
};

static CITYBOMB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "787-g10.15k",
                size: 0x10000,
                crc32: 0x26207530,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-g09.15h",
                size: 0x10000,
                crc32: 0xCE7DE262,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0xC0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "787-g08.15f",
                size: 0x20000,
                crc32: 0x6242EF35,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-g07.15d",
                size: 0x20000,
                crc32: 0x21BE5E9E,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-e06.14f",
                size: 0x20000,
                crc32: 0xC251154A,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-e05.14d",
                size: 0x20000,
                crc32: 0x0781E22D,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-g04.13f",
                size: 0x20000,
                crc32: 0x137CF39F,
                offset: 0x80000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-g03.13d",
                size: 0x20000,
                crc32: 0x0CC704DC,
                offset: 0x80001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "787-e02.4h",
            size: 0x8000,
            crc32: 0xF4591E46,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "787-e01.1k",
            size: 0x80000,
            crc32: 0xEDC34D01,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static CITYBOMB_SET: RomSetDesc = RomSetDesc {
    shortname: "citybomb",
    parent: None,
    bios: None,
    description: "City Bomber (World)",
    year: "1987",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CITYBOMB_REGIONS,
};

static CITYBOMBJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "787-h10.15k",
                size: 0x10000,
                crc32: 0x66FECF69,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-h09.15h",
                size: 0x10000,
                crc32: 0xA0E29468,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0xC0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "787-g08.15f",
                size: 0x20000,
                crc32: 0x6242EF35,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-g07.15d",
                size: 0x20000,
                crc32: 0x21BE5E9E,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-e06.14f",
                size: 0x20000,
                crc32: 0xC251154A,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-e05.14d",
                size: 0x20000,
                crc32: 0x0781E22D,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-g04.13f",
                size: 0x20000,
                crc32: 0x137CF39F,
                offset: 0x80000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "787-g03.13d",
                size: 0x20000,
                crc32: 0x0CC704DC,
                offset: 0x80001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "787-e02.4h",
            size: 0x8000,
            crc32: 0xF4591E46,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "787-e01.1k",
            size: 0x80000,
            crc32: 0xEDC34D01,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static CITYBOMBJ_SET: RomSetDesc = RomSetDesc {
    shortname: "citybombj",
    parent: Some("citybomb"),
    bios: None,
    description: "City Bomber (Japan)",
    year: "1987",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CITYBOMBJ_REGIONS,
};

static HCRASH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "790-d03.t9",
                size: 0x8000,
                crc32: 0x10177DCE,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "790-d06.t7",
                size: 0x8000,
                crc32: 0xFCA5AB3E,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "790-c02.s9",
                size: 0x10000,
                crc32: 0x8AE6318F,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "790-c05.s7",
                size: 0x10000,
                crc32: 0xC214F77B,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "790-c09.n2",
            size: 0x8000,
            crc32: 0xA68A8CCE,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "vlm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "790-c08.j4",
            size: 0x8000,
            crc32: 0xCFB844BC,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "790-c01.m10",
            size: 0x20000,
            crc32: 0x07976BC3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static HCRASH_SET: RomSetDesc = RomSetDesc {
    shortname: "hcrash",
    parent: None,
    bios: None,
    description: "Hyper Crash (version D)",
    year: "1987",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: HCRASH_REGIONS,
};

static HCRASHC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "790-c03.t9",
                size: 0x8000,
                crc32: 0xD98EC625,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "790-c06.t7",
                size: 0x8000,
                crc32: 0x1D641A86,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "790-c02.s9",
                size: 0x10000,
                crc32: 0x8AE6318F,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "790-c05.s7",
                size: 0x10000,
                crc32: 0xC214F77B,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "790-c09.n2",
            size: 0x8000,
            crc32: 0xA68A8CCE,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "vlm",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "790-c08.j4",
            size: 0x8000,
            crc32: 0xCFB844BC,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "790-c01.m10",
            size: 0x20000,
            crc32: 0x07976BC3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static HCRASHC_SET: RomSetDesc = RomSetDesc {
    shortname: "hcrashc",
    parent: Some("hcrash"),
    bios: None,
    description: "Hyper Crash (version C)",
    year: "1987",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: HCRASHC_REGIONS,
};

static KITTENK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "712-b10.15k",
                size: 0x10000,
                crc32: 0x8267CB2B,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "712-b09.15h",
                size: 0x10000,
                crc32: 0xEB41CFA5,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "712-b08.15f",
                size: 0x20000,
                crc32: 0xE6D71611,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "712-b07.15d",
                size: 0x20000,
                crc32: 0x30F75C9F,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "712-e02.4h",
            size: 0x8000,
            crc32: 0xBA76F310,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "712-b01.1k",
            size: 0x80000,
            crc32: 0xF65B5D95,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static KITTENK_SET: RomSetDesc = RomSetDesc {
    shortname: "kittenk",
    parent: None,
    bios: None,
    description: "Kitten Kaboodle",
    year: "1988",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KITTENK_REGIONS,
};

static NYANPANI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "712-j10.15k",
                size: 0x10000,
                crc32: 0x924B27EC,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "712-j09.15h",
                size: 0x10000,
                crc32: 0xA9862EA1,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "712-b08.15f",
                size: 0x20000,
                crc32: 0xE6D71611,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "712-b07.15d",
                size: 0x20000,
                crc32: 0x30F75C9F,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "712-e02.4h",
            size: 0x8000,
            crc32: 0xBA76F310,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "k007232",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "712-b01.1k",
            size: 0x80000,
            crc32: 0xF65B5D95,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static NYANPANI_SET: RomSetDesc = RomSetDesc {
    shortname: "nyanpani",
    parent: Some("kittenk"),
    bios: None,
    description: "Nyan Nyan Panic (Japan)",
    year: "1988",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: NYANPANI_REGIONS,
};

static BUBSYS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "boot.bin",
            size: 0x1E0,
            crc32: 0xF0774FC2,
            offset: 0x0,
            flags: RomFlags::BIOS_OPTIONAL,
        }],
    },
    RomRegionDesc { name: "diagnostic", total_size: 0x8000, fill_byte: 0x00, entries: &[] },
    RomRegionDesc { name: "bubblememory", total_size: 0x49000, fill_byte: 0x00, entries: &[] },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "400b03.8g",
            size: 0x2000,
            crc32: 0x85C2AFC5,
            offset: 0x0,
            flags: RomFlags::BIOS_OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "k005289",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "400a1.2b",
                size: 0x100,
                crc32: 0x5827B1E8,
                offset: 0x0,
                flags: RomFlags::BIOS_OPTIONAL,
            },
            RomEntry {
                name: "400a2.1b",
                size: 0x100,
                crc32: 0x2F44F970,
                offset: 0x100,
                flags: RomFlags::BIOS_OPTIONAL,
            },
        ],
    },
];

static BUBSYS_SET: RomSetDesc = RomSetDesc {
    shortname: "bubsys",
    parent: None,
    bios: None,
    description: "Bubble System BIOS",
    year: "1985",
    manufacturer: "Konami",
    driver_id: "nemesis",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BUBSYS_REGIONS,
};

/// All static ROM set descriptors in this manifest module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &NEMESIS_SET,
    &NEMESISUK_SET,
    &KONAMIGT_SET,
    &RF2_SET,
    &TWINBEE_SET,
    &GRADIUS_SET,
    &GWARRIOR_SET,
    &SALAMAND_SET,
    &SALAMANDJ_SET,
    &SALAMANDT_SET,
    &LIFEFRCE_SET,
    &LIFEFRCEJ_SET,
    &BLKPNTHR_SET,
    &CITYBOMB_SET,
    &CITYBOMBJ_SET,
    &HCRASH_SET,
    &HCRASHC_SET,
    &KITTENK_SET,
    &NYANPANI_SET,
    &BUBSYS_SET,
];
