//! Static ROM manifests for the Data East `supbtime` board family
//! (`supbtime`, `supbtimea`, `supbtimej`, `chinatwn`, `tumblep`, `tumblepj`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `supbtime.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::supbtime::DRIVER_ID;

const SUPBTIME_SCREEN: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: 28_000_000.0 / 4.0 / (442.0 * 274.0),
    orientation: Orientation::Horizontal,
};

static SUPBTIME_AUDIO: &[RomEntry] = &[RomEntry {
    name: "gc06.bin",
    size: 0x10000,
    crc32: 0xE0E6C0F4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SUPBTIME_TILES: &[RomEntry] = &[RomEntry {
    name: "mae02.bin",
    size: 0x80000,
    crc32: 0xA715CCA0,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SUPBTIME_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "mae00.bin",
        size: 0x80000,
        crc32: 0x30043094,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mae01.bin",
        size: 0x80000,
        crc32: 0x434AF3FB,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
];

static SUPBTIME_OKI: &[RomEntry] = &[RomEntry {
    name: "gc05.bin",
    size: 0x20000,
    crc32: 0x2F2246FF,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static SUPBTIME_DESC: RomSetDesc = RomSetDesc {
    shortname: "supbtime",
    parent: None,
    bios: None,
    description: "Super Burger Time (World, set 1)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SUPBTIME_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gk03",
                    size: 0x20000,
                    crc32: 0xAEAEED61,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "gk04",
                    size: 0x20000,
                    crc32: 0x2BC5A4EB,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: SUPBTIME_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: SUPBTIME_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: SUPBTIME_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x20000, fill_byte: 0x00, entries: SUPBTIME_OKI },
    ],
};

static SUPBTIMEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "supbtimea",
    parent: Some("supbtime"),
    bios: None,
    description: "Super Burger Time (World, set 2)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SUPBTIME_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "3.11f",
                    size: 0x20000,
                    crc32: 0x98B5F263,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "4.12f",
                    size: 0x20000,
                    crc32: 0x937E68B9,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: SUPBTIME_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: SUPBTIME_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: SUPBTIME_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x20000, fill_byte: 0x00, entries: SUPBTIME_OKI },
    ],
};

static SUPBTIMEJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "supbtimej",
    parent: Some("supbtime"),
    bios: None,
    description: "Super Burger Time (Japan)",
    year: "1990",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SUPBTIME_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gc03.bin",
                    size: 0x20000,
                    crc32: 0xB5621F6A,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "gc04.bin",
                    size: 0x20000,
                    crc32: 0x551B2A0C,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: SUPBTIME_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: SUPBTIME_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: SUPBTIME_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x20000, fill_byte: 0x00, entries: SUPBTIME_OKI },
    ],
};

static CHINATWN_DESC: RomSetDesc = RomSetDesc {
    shortname: "chinatwn",
    parent: None,
    bios: None,
    description: "China Town (Japan)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SUPBTIME_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gv_00-.f11",
                    size: 0x20000,
                    crc32: 0x2EA7EA5D,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "gv_01-.f13",
                    size: 0x20000,
                    crc32: 0xBCAB03C7,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gv_02-.f16",
                size: 0x10000,
                crc32: 0x95151D84,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "mak-02.h2",
                size: 0x80000,
                crc32: 0x745B2C50,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "mak-00.a2",
                    size: 0x80000,
                    crc32: 0x18E8CC1B,
                    offset: 0x80000,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "mak-01.a4",
                    size: 0x80000,
                    crc32: 0xD88EBDA8,
                    offset: 0x00000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x20000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gv_03-.j14",
                size: 0x20000,
                crc32: 0x948FAF92,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static TUMBLEP_AUDIO: &[RomEntry] = &[RomEntry {
    name: "hl02-.f16",
    size: 0x10000,
    crc32: 0xA5CAB888,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TUMBLEP_TILES: &[RomEntry] = &[RomEntry {
    name: "map-02.rom",
    size: 0x80000,
    crc32: 0xDFCEAA26,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TUMBLEP_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "map-01.rom",
        size: 0x80000,
        crc32: 0xE81FFA09,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "map-00.rom",
        size: 0x80000,
        crc32: 0x8C879CFE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static TUMBLEP_OKI: &[RomEntry] = &[RomEntry {
    name: "hl03-.j15",
    size: 0x20000,
    crc32: 0x01B81DA0,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TUMBLEP_DESC: RomSetDesc = RomSetDesc {
    shortname: "tumblep",
    parent: None,
    bios: None,
    description: "Tumble Pop (World)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SUPBTIME_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "hl00-1.f12",
                    size: 0x40000,
                    crc32: 0xFD697C1B,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "hl01-1.f13",
                    size: 0x40000,
                    crc32: 0xD5A62A3F,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: TUMBLEP_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: TUMBLEP_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: TUMBLEP_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x20000, fill_byte: 0x00, entries: TUMBLEP_OKI },
    ],
};

static TUMBLEPJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "tumblepj",
    parent: Some("tumblep"),
    bios: None,
    description: "Tumble Pop (Japan)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SUPBTIME_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "hk00-1.f12",
                    size: 0x40000,
                    crc32: 0x2D3E4D3D,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "hk01-1.f13",
                    size: 0x40000,
                    crc32: 0x56912A00,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "audiocpu",
            total_size: 0x10000,
            fill_byte: 0x00,
            entries: TUMBLEP_AUDIO,
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: TUMBLEP_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: TUMBLEP_SPRITES,
        },
        RomRegionDesc { name: "oki", total_size: 0x20000, fill_byte: 0x00, entries: TUMBLEP_OKI },
    ],
};

/// All ROM sets supported by the `deco_supbtime` driver.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SUPBTIME_DESC,
    &SUPBTIMEA_DESC,
    &SUPBTIMEJ_DESC,
    &CHINATWN_DESC,
    &TUMBLEP_DESC,
    &TUMBLEPJ_DESC,
];
