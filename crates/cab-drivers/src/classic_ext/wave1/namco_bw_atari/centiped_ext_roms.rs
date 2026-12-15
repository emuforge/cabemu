//! Static ROM set manifests for remaining Atari Centipede-family boards
//! (`milliped`, `millipdd`, `warlords`, `mazeinv`, and Centipede variants).
//!
//! Ported from audited BSD-3-Clause MAME `mame0289` `src/mame/atari/centiped.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static CENTIPED2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-207.d1",
                size: 0x800,
                crc32: 0xB2909E2F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-208.e1",
                size: 0x800,
                crc32: 0x110E04FF,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-209.fh1",
                size: 0x800,
                crc32: 0xCC2EDB26,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-210.j1",
                size: 0x800,
                crc32: 0x93999153,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-211.f7",
                size: 0x800,
                crc32: 0x880ACFB9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-212.hj7",
                size: 0x800,
                crc32: 0xB1397029,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.p4",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centiped2`.
pub static CENTIPED2_DESC: RomSetDesc = RomSetDesc {
    shortname: "centiped2",
    parent: Some("centiped"),
    bios: None,
    description: "Centipede (revision 2)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CENTIPED2_REGIONS,
};

static CENTIPED1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-107.d1",
                size: 0x800,
                crc32: 0x674AB844,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-108.e1",
                size: 0x800,
                crc32: 0x47CEDDC9,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-109.fh1",
                size: 0x800,
                crc32: 0x7EE80952,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-110.j1",
                size: 0x800,
                crc32: 0x93B33DCE,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-111.f7",
                size: 0x800,
                crc32: 0x880ACFB9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-112.hj7",
                size: 0x800,
                crc32: 0xB1397029,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-113.p4",
            size: 0x100,
            crc32: 0x4CD24C85,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centiped1`.
pub static CENTIPED1_DESC: RomSetDesc = RomSetDesc {
    shortname: "centiped1",
    parent: Some("centiped"),
    bios: None,
    description: "Centipede (revision 1)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CENTIPED1_REGIONS,
};

static CENTIPEDJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cen-00.8e",
            size: 0x2000,
            crc32: 0x7F174187,
            offset: 0x2000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cen-20.3b",
                size: 0x1000,
                crc32: 0x28ACC45F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cen-21.3c",
                size: 0x1000,
                crc32: 0x064A6B8B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cen_60.1h",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centipedj`.
pub static CENTIPEDJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "centipedj",
    parent: Some("centiped"),
    bios: None,
    description: "Centipede (Japan, revision 3)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: CENTIPEDJ_REGIONS,
};

static CENTIPDB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d1",
                size: 0x800,
                crc32: 0xB17B8E0B,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e1",
                size: 0x800,
                crc32: 0x7684398E,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "h1",
                size: 0x800,
                crc32: 0x74580FE4,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "j1",
                size: 0x800,
                crc32: 0x84600161,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "k1",
                size: 0x800,
                crc32: 0xF1AA329B,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-211.f7",
                size: 0x800,
                crc32: 0x880ACFB9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-212.hj7",
                size: 0x800,
                crc32: 0xB1397029,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.p4",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centipdb`.
pub static CENTIPDB_DESC: RomSetDesc = RomSetDesc {
    shortname: "centipdb",
    parent: Some("centiped"),
    bios: None,
    description: "Centipede (bootleg, set 1)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CENTIPDB_REGIONS,
};

static CENTIPDB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mp1.d1",
                size: 0x800,
                crc32: 0xB17B8E0B,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp2.e1",
                size: 0x800,
                crc32: 0x7684398E,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp3.h1",
                size: 0x800,
                crc32: 0x74580FE4,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp4.j1",
                size: 0x800,
                crc32: 0x849B1614,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp5.k1",
                size: 0x800,
                crc32: 0x9D3AD0E5,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mp6.f7",
                size: 0x800,
                crc32: 0x880ACFB9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mp7.j7",
                size: 0x800,
                crc32: 0xB1397029,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s129.p4",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centipdb2`.
pub static CENTIPDB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "centipdb2",
    parent: Some("centiped"),
    bios: None,
    description: "Centipede (bootleg, set 2)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CENTIPDB2_REGIONS,
};

static CENTIPDD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136001-307.d1",
                size: 0x800,
                crc32: 0x5AB0D9DE,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-308.e1",
                size: 0x800,
                crc32: 0x4C07FD3E,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-309.fh1",
                size: 0x800,
                crc32: 0xFF69B424,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136001-310.j1",
                size: 0x800,
                crc32: 0x44E40FA4,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "dux-211.f7",
                size: 0x800,
                crc32: 0xFEE15594,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dux-212.hj7",
                size: 0x800,
                crc32: 0xF980C777,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.p4",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `centipdd`.
pub static CENTIPDD_DESC: RomSetDesc = RomSetDesc {
    shortname: "centipdd",
    parent: Some("centiped"),
    bios: None,
    description: "Centipede Dux (hack)",
    year: "1989",
    manufacturer: "hack (Two-Bit Score)",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CENTIPDD_REGIONS,
};

static CATERPLR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "olympia.c28",
                size: 0x800,
                crc32: 0x8A744E57,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "olympia.c29",
                size: 0x800,
                crc32: 0xBB897B10,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "olympia.c30",
                size: 0x800,
                crc32: 0x2297C2AC,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "olympia.c31",
                size: 0x800,
                crc32: 0xCC529D6B,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "olympia.c32",
                size: 0x800,
                crc32: 0xD91B9724,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "olympia.c33",
                size: 0x800,
                crc32: 0xC2B08489,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.p4",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `caterplr`.
pub static CATERPLR_DESC: RomSetDesc = RomSetDesc {
    shortname: "caterplr",
    parent: Some("centiped"),
    bios: None,
    description: "Caterpillar (bootleg of Centipede)",
    year: "1980",
    manufacturer: "bootleg (Olympia)",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: CATERPLR_REGIONS,
};

static MILLPAC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "millpac1.1d",
                size: 0x800,
                crc32: 0x4DD6913D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "millpac2.1e",
                size: 0x800,
                crc32: 0x411C81F1,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "millpac3.1h",
                size: 0x800,
                crc32: 0x577076CC,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "millpac4.1j",
                size: 0x800,
                crc32: 0x89AEDD75,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "millpac5.1k",
                size: 0x800,
                crc32: 0x67AC481B,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "millpac6.7f",
                size: 0x800,
                crc32: 0x79F05520,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "millpac7.7j",
                size: 0x800,
                crc32: 0x4880B2BD,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "millpac.4p",
            size: 0x100,
            crc32: 0xBA40E1A9,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `millpac`.
pub static MILLPAC_DESC: RomSetDesc = RomSetDesc {
    shortname: "millpac",
    parent: Some("centiped"),
    bios: None,
    description: "Millpac (bootleg of Centipede)",
    year: "1980",
    manufacturer: "bootleg? (Valadon Automation)",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: MILLPAC_REGIONS,
};

static MAGWORM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "11005-0.k0",
                size: 0x800,
                crc32: 0xA88E970A,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11005-1.k1",
                size: 0x800,
                crc32: 0x7A04047E,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11005-2.k2",
                size: 0x800,
                crc32: 0xF127F1C3,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11005-3p.k3",
                size: 0x800,
                crc32: 0x478D92B4,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "11005-4.c4",
                size: 0x800,
                crc32: 0xCEA64E1A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11005-5.c5",
                size: 0x800,
                crc32: 0x24558EA5,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `magworm`.
pub static MAGWORM_DESC: RomSetDesc = RomSetDesc {
    shortname: "magworm",
    parent: Some("centiped"),
    bios: None,
    description: "Magic Worm (bootleg of Centipede, set 1)",
    year: "1980",
    manufacturer: "bootleg (Sidam)",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: MAGWORM_REGIONS,
};

static MAGWORMA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "h41.1d",
                size: 0x800,
                crc32: 0x773A3DA6,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "h42.1e",
                size: 0x800,
                crc32: 0x482C7808,
                offset: 0x2800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "h43.1fh",
                size: 0x800,
                crc32: 0x1C46F769,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "h44.1j",
                size: 0x800,
                crc32: 0x19A79E26,
                offset: 0x3800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "h45.7hj",
                size: 0x800,
                crc32: 0xCEA64E1A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "h45.7f",
                size: 0x800,
                crc32: 0x24558EA5,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "prom.4p",
            size: 0x200,
            crc32: 0xA5101624,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `magworma`.
pub static MAGWORMA_DESC: RomSetDesc = RomSetDesc {
    shortname: "magworma",
    parent: Some("centiped"),
    bios: None,
    description: "Magic Worm (bootleg of Centipede, set 2)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: MAGWORMA_REGIONS,
};

static MILLIPED_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136013-104.mn1",
                size: 0x1000,
                crc32: 0x40711675,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136013-103.l1",
                size: 0x1000,
                crc32: 0xFB01BAF2,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136013-102.jk1",
                size: 0x1000,
                crc32: 0x62E137E0,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136013-101.h1",
                size: 0x1000,
                crc32: 0x46752C7D,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136013-107.r5",
                size: 0x800,
                crc32: 0x68C3437A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136013-106.p5",
                size: 0x800,
                crc32: 0xF4468045,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.e7",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `milliped`.
pub static MILLIPED_DESC: RomSetDesc = RomSetDesc {
    shortname: "milliped",
    parent: None,
    bios: None,
    description: "Millipede",
    year: "1982",
    manufacturer: "Atari",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: MILLIPED_REGIONS,
};

static MILLIPDD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136013-104.1mn",
                size: 0x1000,
                crc32: 0x40711675,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136013-103.1l",
                size: 0x1000,
                crc32: 0xFB01BAF2,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136013-102.1jk",
                size: 0x1000,
                crc32: 0x62E137E0,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136013-101.1h",
                size: 0x1000,
                crc32: 0x46752C7D,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mil-dux.5r",
                size: 0x800,
                crc32: 0xB6C617B6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mil-dux.5p",
                size: 0x800,
                crc32: 0x2A6EF4B0,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.7e",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `millipdd`.
pub static MILLIPDD_DESC: RomSetDesc = RomSetDesc {
    shortname: "millipdd",
    parent: Some("milliped"),
    bios: None,
    description: "Millipede Dux (hack)",
    year: "1989",
    manufacturer: "hack (Two-Bit Score)",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: MILLIPDD_REGIONS,
};

static MULTIPED_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "user1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cm_12a.bin",
            size: 0x10000,
            crc32: 0x8248D42C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cm_5r.bin",
                size: 0x2000,
                crc32: 0x45613F22,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cm_5p.bin",
                size: 0x2000,
                crc32: 0xCFBC3622,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "136001-213.7e",
            size: 0x100,
            crc32: 0x6FA3093A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `multiped`.
pub static MULTIPED_DESC: RomSetDesc = RomSetDesc {
    shortname: "multiped",
    parent: None,
    bios: None,
    description: "Multipede (Centipede/Millipede multigame kit)",
    year: "2002",
    manufacturer: "hack (Braze Technologies)",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: MULTIPED_REGIONS,
};

static WARLORDS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "037154-01.m1",
                size: 0x800,
                crc32: 0x18006C87,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "037153-01.k1",
                size: 0x800,
                crc32: 0x67758F4C,
                offset: 0x5800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "037158-01.j1",
                size: 0x800,
                crc32: 0x1F043A86,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "037157-01.h1",
                size: 0x800,
                crc32: 0x1A639100,
                offset: 0x6800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "037156-01.e1",
                size: 0x800,
                crc32: 0x534F34B4,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "037155-01.d1",
                size: 0x800,
                crc32: 0x23B94210,
                offset: 0x7800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "037159-01.e6",
            size: 0x800,
            crc32: 0xFF979A08,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "037235-01.n7",
                size: 0x100,
                crc32: 0xA2C5C277,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "037161-01.m6",
                size: 0x100,
                crc32: 0x6FA3093A,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `warlords`.
pub static WARLORDS_DESC: RomSetDesc = RomSetDesc {
    shortname: "warlords",
    parent: None,
    bios: None,
    description: "Warlords",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: WARLORDS_REGIONS,
};

static MAZEINV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136011-005.p1",
                size: 0x1000,
                crc32: 0x37129536,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136011-004.mn1",
                size: 0x1000,
                crc32: 0x2D0FBF2F,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136011-003.l1",
                size: 0x1000,
                crc32: 0x0FF3747C,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136011-002.k1",
                size: 0x1000,
                crc32: 0x96478E07,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136011-001.hj1",
                size: 0x1000,
                crc32: 0xD5C29A01,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136011-007.hj6",
                size: 0x800,
                crc32: 0x16E738F4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136011-006.f6",
                size: 0x800,
                crc32: 0xD4705E4E,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "136011-009.c11",
                size: 0x20,
                crc32: 0xDCC48DE5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "136011-008.c10",
                size: 0x100,
                crc32: 0x6FA3093A,
                offset: 0x20,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `mazeinv`.
pub static MAZEINV_DESC: RomSetDesc = RomSetDesc {
    shortname: "mazeinv",
    parent: None,
    bios: None,
    description: "Maze Invaders (prototype)",
    year: "1981",
    manufacturer: "Atari",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: MAZEINV_REGIONS,
};

static BULLSDRT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "27128.bin",
            size: 0x4000,
            crc32: 0x2729F585,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2764_b.bin",
                size: 0x2000,
                crc32: 0x49A19ABA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2764_a.bin",
                size: 0x2000,
                crc32: 0x361FF09D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s147.bin",
            size: 0x200,
            crc32: 0xD841B7E0,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `bullsdrt`.
pub static BULLSDRT_DESC: RomSetDesc = RomSetDesc {
    shortname: "bullsdrt",
    parent: None,
    bios: None,
    description: "Bulls Eye Darts",
    year: "1985",
    manufacturer: "Shinkai Inc. (Magic Electronics Inc. license)",
    driver_id: "centiped_ext",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: BULLSDRT_REGIONS,
};

/// All registered extended Atari Centipede-family ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &CENTIPED2_DESC,
    &CENTIPED1_DESC,
    &CENTIPEDJ_DESC,
    &CENTIPDB_DESC,
    &CENTIPDB2_DESC,
    &CENTIPDD_DESC,
    &CATERPLR_DESC,
    &MILLPAC_DESC,
    &MAGWORM_DESC,
    &MAGWORMA_DESC,
    &MILLIPED_DESC,
    &MILLIPDD_DESC,
    &MULTIPED_DESC,
    &WARLORDS_DESC,
    &MAZEINV_DESC,
    &BULLSDRT_DESC,
];
