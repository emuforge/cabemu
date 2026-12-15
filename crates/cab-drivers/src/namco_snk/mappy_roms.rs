//! Static ROM set manifests for Namco Super Pac-Man / Mappy / Dig Dug II / Tower of Druaga / Motos / Phozon / Grobda (`mappy`) games and clones.
//!
//! Extracted from audited MAME `mame0289` (`src/mame/namco/mappy.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static SUPERPAC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sp1-2.1c",
                size: 0x2000,
                crc32: 0x4BB33D9C,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sp1-1.1b",
                size: 0x2000,
                crc32: 0x846FBB4A,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spc-3.1k",
            size: 0x1000,
            crc32: 0x04445DDB,
            offset: 0xF000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sp1-6.3c",
            size: 0x1000,
            crc32: 0x91C5935C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spv-2.3f",
            size: 0x2000,
            crc32: 0x670A42F2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "superpac.4c",
                size: 0x20,
                crc32: 0x9CE22C46,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "superpac.4e",
                size: 0x100,
                crc32: 0x1253C5C1,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "superpac.3l",
                size: 0x100,
                crc32: 0xD4D7026F,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "superpac.3m",
            size: 0x100,
            crc32: 0xAD43688F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `superpac`.
pub static SUPERPAC_DESC: RomSetDesc = RomSetDesc {
    shortname: "superpac",
    parent: None,
    bios: None,
    description: "Super Pac-Man",
    year: "1982",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERPAC_REGIONS,
};

static SUPERPACM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "spc-2.1c",
                size: 0x2000,
                crc32: 0x1A38C30E,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spc-1.1b",
                size: 0x2000,
                crc32: 0x730E95A9,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spc-3.1k",
            size: 0x1000,
            crc32: 0x04445DDB,
            offset: 0xF000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spv-1.3c",
            size: 0x1000,
            crc32: 0x78337E74,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spv-2.3f",
            size: 0x2000,
            crc32: 0x670A42F2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "superpac.4c",
                size: 0x20,
                crc32: 0x9CE22C46,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "superpac.4e",
                size: 0x100,
                crc32: 0x1253C5C1,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "superpac.3l",
                size: 0x100,
                crc32: 0xD4D7026F,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "superpac.3m",
            size: 0x100,
            crc32: 0xAD43688F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `superpacm`.
pub static SUPERPACM_DESC: RomSetDesc = RomSetDesc {
    shortname: "superpacm",
    parent: Some("superpac"),
    bios: None,
    description: "Super Pac-Man (Midway)",
    year: "1982",
    manufacturer: "Namco (Bally Midway license)",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPERPACM_REGIONS,
};

static PACNPAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pap1-3b.1d",
                size: 0x2000,
                crc32: 0xED64A565,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap1-2b.1c",
                size: 0x2000,
                crc32: 0x15308BCF,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap3-1.1b",
                size: 0x2000,
                crc32: 0x3CAC401C,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-4.1k",
            size: 0x1000,
            crc32: 0x330E20DE,
            offset: 0xF000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-6.3c",
            size: 0x1000,
            crc32: 0xA36B96CB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-5.3f",
            size: 0x2000,
            crc32: 0xFB6F56E3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pap1-6.4c",
                size: 0x20,
                crc32: 0x52634B41,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap1-5.4e",
                size: 0x100,
                crc32: 0xAC46203C,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap1-4.3l",
                size: 0x100,
                crc32: 0x686BDE84,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-3.3m",
            size: 0x100,
            crc32: 0x94782DB5,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pacnpal`.
pub static PACNPAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacnpal",
    parent: None,
    bios: None,
    description: "Pac & Pal",
    year: "1983",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PACNPAL_REGIONS,
};

static PACNPAL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pap1-3.1d",
                size: 0x2000,
                crc32: 0xD7EC2719,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap1-2.1c",
                size: 0x2000,
                crc32: 0x0245396E,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap1-1.1b",
                size: 0x2000,
                crc32: 0x7F046B58,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-4.1k",
            size: 0x1000,
            crc32: 0x330E20DE,
            offset: 0xF000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-6.3c",
            size: 0x1000,
            crc32: 0xA36B96CB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-5.3f",
            size: 0x2000,
            crc32: 0xFB6F56E3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pap1-6.4c",
                size: 0x20,
                crc32: 0x52634B41,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap1-5.4e",
                size: 0x100,
                crc32: 0xAC46203C,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap1-4.3l",
                size: 0x100,
                crc32: 0x686BDE84,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-3.3m",
            size: 0x100,
            crc32: 0x94782DB5,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pacnpal2`.
pub static PACNPAL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacnpal2",
    parent: Some("pacnpal"),
    bios: None,
    description: "Pac & Pal (older)",
    year: "1983",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PACNPAL2_REGIONS,
};

static PACNCHMP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pap3-3.1d",
                size: 0x2000,
                crc32: 0x20A07D3D,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap3-2.1c",
                size: 0x2000,
                crc32: 0x505BAE56,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap3-1.1b",
                size: 0x2000,
                crc32: 0x3CAC401C,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-4.1k",
            size: 0x1000,
            crc32: 0x330E20DE,
            offset: 0xF000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap2-6.3c",
            size: 0x1000,
            crc32: 0x93D15C30,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap2-5.3f",
            size: 0x2000,
            crc32: 0x39F44AA4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pap2-6.4c",
                size: 0x20,
                crc32: 0x18C3DB79,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap2-5.4e",
                size: 0x100,
                crc32: 0x875B49BB,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pap2-4.3l",
                size: 0x100,
                crc32: 0x23701566,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pap1-3.3m",
            size: 0x100,
            crc32: 0x94782DB5,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pacnchmp`.
pub static PACNCHMP_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacnchmp",
    parent: Some("pacnpal"),
    bios: None,
    description: "Pac-Man & Chomp Chomp",
    year: "1983",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PACNCHMP_REGIONS,
};

static GROBDA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr2-3.1d",
                size: 0x2000,
                crc32: 0x8E3A23BE,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr2-2.1c",
                size: 0x2000,
                crc32: 0x19FFA83D,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr2-1.1b",
                size: 0x2000,
                crc32: 0x0089B13A,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-4.1k",
            size: 0x2000,
            crc32: 0x3FE78C08,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-7.3c",
            size: 0x1000,
            crc32: 0x4EBFABFD,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-5.3f",
                size: 0x2000,
                crc32: 0xEED43487,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-6.3e",
                size: 0x2000,
                crc32: 0xCEBB7362,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-6.4c",
                size: 0x20,
                crc32: 0xC65EFA77,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-5.4e",
                size: 0x100,
                crc32: 0xA0F66911,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-4.3l",
                size: 0x100,
                crc32: 0xF1F2C234,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-3.3m",
            size: 0x100,
            crc32: 0x66EB1467,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `grobda`.
pub static GROBDA_DESC: RomSetDesc = RomSetDesc {
    shortname: "grobda",
    parent: None,
    bios: None,
    description: "Grobda (New Ver.)",
    year: "1984",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GROBDA_REGIONS,
};

static GROBDA2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-3.1d",
                size: 0x2000,
                crc32: 0x4EF4A7C1,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr2-2a.1c",
                size: 0x2000,
                crc32: 0xF93E82AE,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-1.1b",
                size: 0x2000,
                crc32: 0x32D42F22,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-4.1k",
            size: 0x2000,
            crc32: 0x3FE78C08,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-7.3c",
            size: 0x1000,
            crc32: 0x4EBFABFD,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-5.3f",
                size: 0x2000,
                crc32: 0xEED43487,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-6.3e",
                size: 0x2000,
                crc32: 0xCEBB7362,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-6.4c",
                size: 0x20,
                crc32: 0xC65EFA77,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-5.4e",
                size: 0x100,
                crc32: 0xA0F66911,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-4.3l",
                size: 0x100,
                crc32: 0xF1F2C234,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-3.3m",
            size: 0x100,
            crc32: 0x66EB1467,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `grobda2`.
pub static GROBDA2_DESC: RomSetDesc = RomSetDesc {
    shortname: "grobda2",
    parent: Some("grobda"),
    bios: None,
    description: "Grobda (Old Ver. set 1)",
    year: "1984",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GROBDA2_REGIONS,
};

static GROBDA3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-3.1d",
                size: 0x2000,
                crc32: 0x4EF4A7C1,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-2.1c",
                size: 0x2000,
                crc32: 0x7DCC6E8E,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-1.1b",
                size: 0x2000,
                crc32: 0x32D42F22,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-4.1k",
            size: 0x2000,
            crc32: 0x3FE78C08,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-7.3c",
            size: 0x1000,
            crc32: 0x4EBFABFD,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-5.3f",
                size: 0x2000,
                crc32: 0xEED43487,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-6.3e",
                size: 0x2000,
                crc32: 0xCEBB7362,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gr1-6.4c",
                size: 0x20,
                crc32: 0xC65EFA77,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-5.4e",
                size: 0x100,
                crc32: 0xA0F66911,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "gr1-4.3l",
                size: 0x100,
                crc32: 0xF1F2C234,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gr1-3.3m",
            size: 0x100,
            crc32: 0x66EB1467,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `grobda3`.
pub static GROBDA3_DESC: RomSetDesc = RomSetDesc {
    shortname: "grobda3",
    parent: Some("grobda"),
    bios: None,
    description: "Grobda (Old Ver. set 2)",
    year: "1984",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GROBDA3_REGIONS,
};

static PHOZON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "6e.rom",
                size: 0x2000,
                crc32: 0xA6686AF1,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6h.rom",
                size: 0x2000,
                crc32: 0x72A65BA0,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6c.rom",
                size: 0x2000,
                crc32: 0xF1FDA22E,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6d.rom",
                size: 0x2000,
                crc32: 0xF40E6DF0,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3b.rom",
            size: 0x2000,
            crc32: 0x5A4B3A79,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "9r.rom",
            size: 0x2000,
            crc32: 0x5D9F0A28,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7j.rom",
                size: 0x1000,
                crc32: 0x27F9DB5B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8j.rom",
                size: 0x1000,
                crc32: 0x15B12EF8,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "5t.rom",
            size: 0x2000,
            crc32: 0xD50F08F8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x520,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "red.prm",
                size: 0x100,
                crc32: 0xA2880667,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "green.prm",
                size: 0x100,
                crc32: 0xD6E08BEF,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "blue.prm",
                size: 0x100,
                crc32: 0xB2D69C72,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chr.prm",
                size: 0x100,
                crc32: 0x429E8FEE,
                offset: 0x300,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sprite.prm",
                size: 0x100,
                crc32: 0x9061DB07,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "palette.prm",
                size: 0x20,
                crc32: 0x60E856ED,
                offset: 0x500,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sound.prm",
            size: 0x100,
            crc32: 0xAD43688F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ph1-7.7b",
                size: 0x117,
                crc32: 0x9A00AF9A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-8.4b",
                size: 0x117,
                crc32: 0xFB180F00,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-9.7r",
                size: 0x117,
                crc32: 0x3B21D560,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `phozon`.
pub static PHOZON_DESC: RomSetDesc = RomSetDesc {
    shortname: "phozon",
    parent: None,
    bios: None,
    description: "Phozon (Japan)",
    year: "1983",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PHOZON_REGIONS,
};

static PHOZONS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "6e.bin",
                size: 0x2000,
                crc32: 0xEF822900,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6h.bin",
                size: 0x2000,
                crc32: 0xACB7869E,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6c.bin",
                size: 0x2000,
                crc32: 0x8FFA3E0E,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6d.bin",
                size: 0x2000,
                crc32: 0x8E6800B3,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3b.rom",
            size: 0x2000,
            crc32: 0x5A4B3A79,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sub2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "9r.rom",
            size: 0x2000,
            crc32: 0x5D9F0A28,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7j.bin",
                size: 0x1000,
                crc32: 0x312B3ECE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8j.bin",
                size: 0x1000,
                crc32: 0xD21422A2,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "5t.rom",
            size: 0x2000,
            crc32: 0xD50F08F8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x500,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ph1-2.1r",
                size: 0x100,
                crc32: 0xA2880667,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-1.1s",
                size: 0x100,
                crc32: 0xD6E08BEF,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-3.1p",
                size: 0x100,
                crc32: 0xB2D69C72,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-5.5l",
                size: 0x100,
                crc32: 0x429E8FEE,
                offset: 0x300,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-6.6r",
                size: 0x100,
                crc32: 0x9061DB07,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ph1-4.3e",
            size: 0x100,
            crc32: 0xAD43688F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ph1-7.7b",
                size: 0x117,
                crc32: 0x9A00AF9A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-8.4b",
                size: 0x117,
                crc32: 0xFB180F00,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ph1-9.7r",
                size: 0x117,
                crc32: 0x3B21D560,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `phozons`.
pub static PHOZONS_DESC: RomSetDesc = RomSetDesc {
    shortname: "phozons",
    parent: Some("phozon"),
    bios: None,
    description: "Phozon (Sidam)",
    year: "1983",
    manufacturer: "Namco (Sidam license)",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PHOZONS_REGIONS,
};

static MAPPY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpx_3.1d",
                size: 0x2000,
                crc32: 0x52E6C708,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp1_2.1c",
                size: 0x2000,
                crc32: 0xA958A61C,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpx_1.1b",
                size: 0x2000,
                crc32: 0x203766D4,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp1_4.1k",
            size: 0x2000,
            crc32: 0x8182DD5B,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp1_5.3b",
            size: 0x1000,
            crc32: 0x16498B9F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mp1_6.3m",
                size: 0x2000,
                crc32: 0xF2D9647A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mp1_7.3n",
                size: 0x2000,
                crc32: 0x757CF2B6,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mp1-5.5b",
                size: 0x20,
                crc32: 0x56531268,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp1-6.4c",
                size: 0x100,
                crc32: 0x50765082,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp1-7.5k",
                size: 0x100,
                crc32: 0x5396BD78,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp1-3.3m",
            size: 0x100,
            crc32: 0x16A9166A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `mappy`.
pub static MAPPY_DESC: RomSetDesc = RomSetDesc {
    shortname: "mappy",
    parent: None,
    bios: None,
    description: "Mappy (US)",
    year: "1983",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MAPPY_REGIONS,
};

static MAPPYJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mp1_3.1d",
                size: 0x2000,
                crc32: 0xDB9D5AB5,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp1_2.1c",
                size: 0x2000,
                crc32: 0xA958A61C,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp1_1.1b",
                size: 0x2000,
                crc32: 0x77C0B492,
                offset: 0xE000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp1_4.1k",
            size: 0x2000,
            crc32: 0x8182DD5B,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp1_5.3b",
            size: 0x1000,
            crc32: 0x16498B9F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mp1_6.3m",
                size: 0x2000,
                crc32: 0xF2D9647A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mp1_7.3n",
                size: 0x2000,
                crc32: 0x757CF2B6,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mp1-5.5b",
                size: 0x20,
                crc32: 0x56531268,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp1-6.4c",
                size: 0x100,
                crc32: 0x50765082,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp1-7.5k",
                size: 0x100,
                crc32: 0x5396BD78,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp1-3.3m",
            size: 0x100,
            crc32: 0x16A9166A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `mappyj`.
pub static MAPPYJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "mappyj",
    parent: Some("mappy"),
    bios: None,
    description: "Mappy (Japan)",
    year: "1983",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MAPPYJ_REGIONS,
};

static TODRUAGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td2_3.1d",
                size: 0x4000,
                crc32: 0xFBF16299,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td2_1.1b",
                size: 0x4000,
                crc32: 0xB238D723,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1_4.1k",
            size: 0x2000,
            crc32: 0xAE9D06D9,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1_5.3b",
            size: 0x1000,
            crc32: 0xD32B249F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td1_6.3m",
                size: 0x2000,
                crc32: 0xE827E787,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "td1_7.3n",
                size: 0x2000,
                crc32: 0x962BD060,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x520,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td1-5.5b",
                size: 0x20,
                crc32: 0x122CC395,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td1-6.4c",
                size: 0x100,
                crc32: 0x8C661D6A,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td1-7.5k",
                size: 0x400,
                crc32: 0xA86C74DD,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1-3.3m",
            size: 0x100,
            crc32: 0x07104C40,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `todruaga`.
pub static TODRUAGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "todruaga",
    parent: None,
    bios: None,
    description: "The Tower of Druaga (New Ver.)",
    year: "1984",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: TODRUAGA_REGIONS,
};

static TODRUAGAO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td1_3.1d",
                size: 0x4000,
                crc32: 0x7AB4F5B2,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td1_1.1b",
                size: 0x4000,
                crc32: 0x8C20EF10,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1_4.1k",
            size: 0x2000,
            crc32: 0xAE9D06D9,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1_5.3b",
            size: 0x1000,
            crc32: 0xD32B249F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td1_6.3m",
                size: 0x2000,
                crc32: 0xE827E787,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "td1_7.3n",
                size: 0x2000,
                crc32: 0x962BD060,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x520,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td1-5.5b",
                size: 0x20,
                crc32: 0x122CC395,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td1-6.4c",
                size: 0x100,
                crc32: 0x8C661D6A,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td1-7.5k",
                size: 0x400,
                crc32: 0xA86C74DD,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1-3.3m",
            size: 0x100,
            crc32: 0x07104C40,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `todruagao`.
pub static TODRUAGAO_DESC: RomSetDesc = RomSetDesc {
    shortname: "todruagao",
    parent: Some("todruaga"),
    bios: None,
    description: "The Tower of Druaga (Old Ver.)",
    year: "1984",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: TODRUAGAO_REGIONS,
};

static TODRUAGAS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "3b.bin",
                size: 0x4000,
                crc32: 0x85D052D9,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "1b.bin",
                size: 0x4000,
                crc32: 0xA5DB267A,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1_4.1k",
            size: 0x2000,
            crc32: 0xAE9D06D9,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1_5.3b",
            size: 0x1000,
            crc32: 0xD32B249F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td1_6.3m",
                size: 0x2000,
                crc32: 0xE827E787,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "td1_7.3n",
                size: 0x2000,
                crc32: 0x962BD060,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x520,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "td1-5.5b",
                size: 0x20,
                crc32: 0x122CC395,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td1-6.4c",
                size: 0x100,
                crc32: 0x8C661D6A,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "td1-7.5k",
                size: 0x400,
                crc32: 0xA86C74DD,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "td1-3.3m",
            size: 0x100,
            crc32: 0x07104C40,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `todruagas`.
pub static TODRUAGAS_DESC: RomSetDesc = RomSetDesc {
    shortname: "todruagas",
    parent: Some("todruaga"),
    bios: None,
    description: "The Tower of Druaga (Sidam)",
    year: "1984",
    manufacturer: "bootleg? (Sidam)",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: TODRUAGAS_REGIONS,
};

static DIGDUG2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d23_3.1d",
                size: 0x4000,
                crc32: 0xCC155338,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d23_1.1b",
                size: 0x4000,
                crc32: 0x40E46AF8,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "d21_4.1k",
            size: 0x2000,
            crc32: 0x737443B1,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "d21_5.3b",
            size: 0x1000,
            crc32: 0xAFCB4509,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d21_6.3m",
                size: 0x4000,
                crc32: 0xDF1F4AD8,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "d21_7.3n",
                size: 0x4000,
                crc32: 0xCCADB3EA,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d21-5.5b",
                size: 0x20,
                crc32: 0x9B169DB5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d21-6.4c",
                size: 0x100,
                crc32: 0x55A88695,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d21-7.5k",
                size: 0x100,
                crc32: 0x9C55FEDA,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "d21-3.3m",
            size: 0x100,
            crc32: 0xE0074EE2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `digdug2`.
pub static DIGDUG2_DESC: RomSetDesc = RomSetDesc {
    shortname: "digdug2",
    parent: None,
    bios: None,
    description: "Dig Dug II (New Ver.)",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DIGDUG2_REGIONS,
};

static DIGDUG2O_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d21_3.1d",
                size: 0x4000,
                crc32: 0xBE7EC80B,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d21_1.1b",
                size: 0x4000,
                crc32: 0x5C77C0D4,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "d21_4.1k",
            size: 0x2000,
            crc32: 0x737443B1,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "d21_5.3b",
            size: 0x1000,
            crc32: 0xAFCB4509,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d21_6.3m",
                size: 0x4000,
                crc32: 0xDF1F4AD8,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "d21_7.3n",
                size: 0x4000,
                crc32: 0xCCADB3EA,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d21-5.5b",
                size: 0x20,
                crc32: 0x9B169DB5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d21-6.4c",
                size: 0x100,
                crc32: 0x55A88695,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d2x-7.5k",
                size: 0x100,
                crc32: 0x1525A4D1,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "d21-3.3m",
            size: 0x100,
            crc32: 0xE0074EE2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `digdug2o`.
pub static DIGDUG2O_DESC: RomSetDesc = RomSetDesc {
    shortname: "digdug2o",
    parent: Some("digdug2"),
    bios: None,
    description: "Dig Dug II (Old Ver.)",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DIGDUG2O_REGIONS,
};

static MOTOS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mo1_3.1d",
                size: 0x4000,
                crc32: 0x1104ABB2,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mo1_1.1b",
                size: 0x4000,
                crc32: 0x57B157E2,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mo1_4.1k",
            size: 0x2000,
            crc32: 0x55E45D21,
            offset: 0xE000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mo1_5.3b",
            size: 0x1000,
            crc32: 0x5D4A2A22,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mo1_6.3m",
                size: 0x4000,
                crc32: 0x2F0E396E,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "mo1_7.3n",
                size: 0x4000,
                crc32: 0xCF8A3B86,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mo1-5.5b",
                size: 0x20,
                crc32: 0x71972383,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mo1-6.4c",
                size: 0x100,
                crc32: 0x730BA7FB,
                offset: 0x20,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mo1-7.5k",
                size: 0x100,
                crc32: 0x7721275D,
                offset: 0x120,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mo1-3.3m",
            size: 0x100,
            crc32: 0x2ACCDFB4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `motos`.
pub static MOTOS_DESC: RomSetDesc = RomSetDesc {
    shortname: "motos",
    parent: None,
    bios: None,
    description: "Motos",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "mappy",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MOTOS_REGIONS,
};

/// All static ROM set manifests for `mappy`.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SUPERPAC_DESC,
    &SUPERPACM_DESC,
    &PACNPAL_DESC,
    &PACNPAL2_DESC,
    &PACNCHMP_DESC,
    &GROBDA_DESC,
    &GROBDA2_DESC,
    &GROBDA3_DESC,
    &PHOZON_DESC,
    &PHOZONS_DESC,
    &MAPPY_DESC,
    &MAPPYJ_DESC,
    &TODRUAGA_DESC,
    &TODRUAGAO_DESC,
    &TODRUAGAS_DESC,
    &DIGDUG2_DESC,
    &DIGDUG2O_DESC,
    &MOTOS_DESC,
];
