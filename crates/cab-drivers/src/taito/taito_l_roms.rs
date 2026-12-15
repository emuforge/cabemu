//! Static ROM set manifests for Taito L-System (`taito_l`) games and clones.
//!
//! Extracted from audited MAME `mame0289` BSD-3-Clause source files.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static RAIMAIS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36_11-1.ic7",
                size: 0x20000,
                crc32: 0xF19FB0D5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b36_09.ic13",
                size: 0x20000,
                crc32: 0x9C466E43,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36_06.ic24",
            size: 0x10000,
            crc32: 0x29BBC4F8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36_07.ic2",
            size: 0x10000,
            crc32: 0x4F3737E6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36-01.ic6",
                size: 0x80000,
                crc32: 0x89355CB2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b36-02.ic12",
                size: 0x80000,
                crc32: 0xE71DA5DB,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "ymsnd:adpcma",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36-03.ic28",
            size: 0x80000,
            crc32: 0x96166516,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22E,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36-04.ic3",
                size: 0x117,
                crc32: 0x59847B86,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "b36-05.ic11",
                size: 0x117,
                crc32: 0x57342384,
                offset: 0x117,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `raimais`.
pub static RAIMAIS_DESC: RomSetDesc = RomSetDesc {
    shortname: "raimais",
    parent: None,
    bios: None,
    description: "Raimais (World, rev 1)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RAIMAIS_REGIONS,
};

static RAIMAISJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36_08-1.ic7",
                size: 0x20000,
                crc32: 0x6CC8F79F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b36_09.ic13",
                size: 0x20000,
                crc32: 0x9C466E43,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36_06.ic24",
            size: 0x10000,
            crc32: 0x29BBC4F8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36_07.ic2",
            size: 0x10000,
            crc32: 0x4F3737E6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36-01.ic6",
                size: 0x80000,
                crc32: 0x89355CB2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b36-02.ic12",
                size: 0x80000,
                crc32: 0xE71DA5DB,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "ymsnd:adpcma",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36-03.ic28",
            size: 0x80000,
            crc32: 0x96166516,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22E,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36-04.ic3",
                size: 0x117,
                crc32: 0x59847B86,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "b36-05.ic11",
                size: 0x117,
                crc32: 0x57342384,
                offset: 0x117,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `raimaisj`.
pub static RAIMAISJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "raimaisj",
    parent: Some("raimais"),
    bios: None,
    description: "Raimais (Japan, rev 1)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RAIMAISJ_REGIONS,
};

static RAIMAISJO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36_08.ic7",
                size: 0x20000,
                crc32: 0xF40B9178,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b36_09.ic13",
                size: 0x20000,
                crc32: 0x9C466E43,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36_06.ic24",
            size: 0x10000,
            crc32: 0x29BBC4F8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36_07.ic2",
            size: 0x10000,
            crc32: 0x4F3737E6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36-01.ic6",
                size: 0x80000,
                crc32: 0x89355CB2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b36-02.ic12",
                size: 0x80000,
                crc32: 0xE71DA5DB,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "ymsnd:adpcma",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b36-03.ic28",
            size: 0x80000,
            crc32: 0x96166516,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22E,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b36-04.ic3",
                size: 0x117,
                crc32: 0x59847B86,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "b36-05.ic11",
                size: 0x117,
                crc32: 0x57342384,
                offset: 0x117,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `raimaisjo`.
pub static RAIMAISJO_DESC: RomSetDesc = RomSetDesc {
    shortname: "raimaisjo",
    parent: Some("raimais"),
    bios: None,
    description: "Raimais (Japan)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RAIMAISJO_REGIONS,
};

static FHAWK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "b70-11.ic3",
                size: 0x20000,
                crc32: 0x7D9F7583,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b70-03.ic2",
                size: 0x80000,
                crc32: 0x42D5A9B8,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b70-09.ic31",
            size: 0x10000,
            crc32: 0x85CCCAA2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b70-08.ic12",
            size: 0x20000,
            crc32: 0x4D795F48,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b70-01.ic1",
                size: 0x80000,
                crc32: 0xFCDF67E2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b70-02.ic2",
                size: 0x80000,
                crc32: 0x35F7172E,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `fhawk`.
pub static FHAWK_DESC: RomSetDesc = RomSetDesc {
    shortname: "fhawk",
    parent: None,
    bios: None,
    description: "Fighting Hawk (World)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: FHAWK_REGIONS,
};

static FHAWKJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "b70-07.ic3",
                size: 0x20000,
                crc32: 0x939114AF,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b70-03.ic2",
                size: 0x80000,
                crc32: 0x42D5A9B8,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b70-09.ic31",
            size: 0x10000,
            crc32: 0x85CCCAA2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b70-08.ic12",
            size: 0x20000,
            crc32: 0x4D795F48,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b70-01.ic1",
                size: 0x80000,
                crc32: 0xFCDF67E2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b70-02.ic2",
                size: 0x80000,
                crc32: 0x35F7172E,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `fhawkj`.
pub static FHAWKJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "fhawkj",
    parent: Some("fhawk"),
    bios: None,
    description: "Fighting Hawk (Japan)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: FHAWKJ_REGIONS,
};

static CHAMPWR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c01-13.rom",
                size: 0x20000,
                crc32: 0x7EF47525,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-04.rom",
                size: 0x20000,
                crc32: 0x358BD076,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-08.rom",
            size: 0x10000,
            crc32: 0x810EFFF8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-07.rom",
            size: 0x20000,
            crc32: 0x5117C98F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x180000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c01-01.rom",
                size: 0x80000,
                crc32: 0xF302E6E9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-02.rom",
                size: 0x80000,
                crc32: 0x1E0476C4,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-03.rom",
                size: 0x80000,
                crc32: 0x2A142DBC,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-05.rom",
            size: 0x20000,
            crc32: 0x22EFAD4A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `champwr`.
pub static CHAMPWR_DESC: RomSetDesc = RomSetDesc {
    shortname: "champwr",
    parent: None,
    bios: None,
    description: "Champion Wrestler (World)",
    year: "1989",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CHAMPWR_REGIONS,
};

static CHAMPWRU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c01-12.rom",
                size: 0x20000,
                crc32: 0x09F345B3,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-04.rom",
                size: 0x20000,
                crc32: 0x358BD076,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-08.rom",
            size: 0x10000,
            crc32: 0x810EFFF8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-07.rom",
            size: 0x20000,
            crc32: 0x5117C98F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x180000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c01-01.rom",
                size: 0x80000,
                crc32: 0xF302E6E9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-02.rom",
                size: 0x80000,
                crc32: 0x1E0476C4,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-03.rom",
                size: 0x80000,
                crc32: 0x2A142DBC,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-05.rom",
            size: 0x20000,
            crc32: 0x22EFAD4A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `champwru`.
pub static CHAMPWRU_DESC: RomSetDesc = RomSetDesc {
    shortname: "champwru",
    parent: Some("champwr"),
    bios: None,
    description: "Champion Wrestler (US)",
    year: "1989",
    manufacturer: "Taito America",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CHAMPWRU_REGIONS,
};

static CHAMPWRJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c01-06.bin",
                size: 0x20000,
                crc32: 0x90FA1409,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-04.rom",
                size: 0x20000,
                crc32: 0x358BD076,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-08.rom",
            size: 0x10000,
            crc32: 0x810EFFF8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "slave",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-07.rom",
            size: 0x20000,
            crc32: 0x5117C98F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x180000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c01-01.rom",
                size: 0x80000,
                crc32: 0xF302E6E9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-02.rom",
                size: 0x80000,
                crc32: 0x1E0476C4,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c01-03.rom",
                size: 0x80000,
                crc32: 0x2A142DBC,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c01-05.rom",
            size: 0x20000,
            crc32: 0x22EFAD4A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `champwrj`.
pub static CHAMPWRJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "champwrj",
    parent: Some("champwr"),
    bios: None,
    description: "Champion Wrestler (Japan)",
    year: "1989",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CHAMPWRJ_REGIONS,
};

static KURIKINT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-09.ic2",
                size: 0x20000,
                crc32: 0xE97C4394,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-06.ic6",
                size: 0x20000,
                crc32: 0xFA15FD65,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b42-07.ic22",
            size: 0x10000,
            crc32: 0x0F2719C0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-01.ic1",
                size: 0x80000,
                crc32: 0x7D1A1FEC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-02.ic5",
                size: 0x80000,
                crc32: 0x1A52E65C,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22E,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gal16v8-b42-03.ic4.bin",
                size: 0x117,
                crc32: 0xF7150D37,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "gal16v8-b42-04.ic21.bin",
                size: 0x117,
                crc32: 0xB57B806C,
                offset: 0x117,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `kurikint`.
pub static KURIKINT_DESC: RomSetDesc = RomSetDesc {
    shortname: "kurikint",
    parent: None,
    bios: None,
    description: "Kuri Kinton (World)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KURIKINT_REGIONS,
};

static KURIKINTW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-10.ic2",
                size: 0x20000,
                crc32: 0x87460109,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-06.ic6",
                size: 0x20000,
                crc32: 0xFA15FD65,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b42-07.ic22",
            size: 0x10000,
            crc32: 0x0F2719C0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-01.ic1",
                size: 0x80000,
                crc32: 0x7D1A1FEC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-02.ic5",
                size: 0x80000,
                crc32: 0x1A52E65C,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22E,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gal16v8-b42-03.ic4.bin",
                size: 0x117,
                crc32: 0xF7150D37,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "gal16v8-b42-04.ic21.bin",
                size: 0x117,
                crc32: 0xB57B806C,
                offset: 0x117,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `kurikintw`.
pub static KURIKINTW_DESC: RomSetDesc = RomSetDesc {
    shortname: "kurikintw",
    parent: Some("kurikint"),
    bios: None,
    description: "Kuri Kinton (US, World Games license)",
    year: "1988",
    manufacturer: "Taito (World Games license)",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KURIKINTW_REGIONS,
};

static KURIKINTU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-08.ic2",
                size: 0x20000,
                crc32: 0x7075122E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-06.ic6",
                size: 0x20000,
                crc32: 0xFA15FD65,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b42-07.ic22",
            size: 0x10000,
            crc32: 0x0F2719C0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-01.ic1",
                size: 0x80000,
                crc32: 0x7D1A1FEC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-02.ic5",
                size: 0x80000,
                crc32: 0x1A52E65C,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22E,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gal16v8-b42-03.ic4.bin",
                size: 0x117,
                crc32: 0xF7150D37,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "gal16v8-b42-04.ic21.bin",
                size: 0x117,
                crc32: 0xB57B806C,
                offset: 0x117,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `kurikintu`.
pub static KURIKINTU_DESC: RomSetDesc = RomSetDesc {
    shortname: "kurikintu",
    parent: Some("kurikint"),
    bios: None,
    description: "Kuri Kinton (US)",
    year: "1988",
    manufacturer: "Taito America",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KURIKINTU_REGIONS,
};

static KURIKINTJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-05.ic2",
                size: 0x20000,
                crc32: 0x077222B8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-06.ic6",
                size: 0x20000,
                crc32: 0xFA15FD65,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b42-07.ic22",
            size: 0x10000,
            crc32: 0x0F2719C0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b42-01.ic1",
                size: 0x80000,
                crc32: 0x7D1A1FEC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b42-02.ic5",
                size: 0x80000,
                crc32: 0x1A52E65C,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x22E,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gal16v8-b42-03.ic4.bin",
                size: 0x117,
                crc32: 0xF7150D37,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "gal16v8-b42-04.ic21.bin",
                size: 0x117,
                crc32: 0xB57B806C,
                offset: 0x117,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `kurikintj`.
pub static KURIKINTJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "kurikintj",
    parent: Some("kurikint"),
    bios: None,
    description: "Kuri Kinton (Japan)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KURIKINTJ_REGIONS,
};

static KURIKINTA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "kk_ic2.ic2",
                size: 0x20000,
                crc32: 0x908603F2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kk_ic6.ic6",
                size: 0x20000,
                crc32: 0xA4A957B1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b42-07.ic22",
            size: 0x10000,
            crc32: 0x0F2719C0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "kk_1-1l.rom",
                size: 0x20000,
                crc32: 0xDF1D4FCD,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "kk_2-2l.rom",
                size: 0x20000,
                crc32: 0xFCA7F647,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "kk_5-3l.rom",
                size: 0x20000,
                crc32: 0xD080FDE1,
                offset: 0x80000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "kk_7-4l.rom",
                size: 0x20000,
                crc32: 0xF5BF6829,
                offset: 0xC0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "kk_3-1h.rom",
                size: 0x20000,
                crc32: 0x71AF848E,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "kk_4-2h.rom",
                size: 0x20000,
                crc32: 0xCEBB5BAC,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "kk_6-3h.rom",
                size: 0x20000,
                crc32: 0x322E3752,
                offset: 0x80001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "kk_8-4h.rom",
                size: 0x20000,
                crc32: 0x117BDE99,
                offset: 0xC0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `kurikinta`.
pub static KURIKINTA_DESC: RomSetDesc = RomSetDesc {
    shortname: "kurikinta",
    parent: Some("kurikint"),
    bios: None,
    description: "Kuri Kinton (World, prototype)",
    year: "1988",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KURIKINTA_REGIONS,
};

static PLOTTING_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic10",
            size: 0x10000,
            crc32: 0xBE240921,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b96-07.ic9",
                size: 0x10000,
                crc32: 0x0713A387,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "b96-08.ic8",
                size: 0x10000,
                crc32: 0x55B8E294,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gal16v8-b86-04.bin",
            size: 0x117,
            crc32: 0xBF8C0EA0,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `plotting`.
pub static PLOTTING_DESC: RomSetDesc = RomSetDesc {
    shortname: "plotting",
    parent: None,
    bios: None,
    description: "Plotting (World set 1)",
    year: "1989",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PLOTTING_REGIONS,
};

static PLOTTINGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "plot01.ic10",
            size: 0x10000,
            crc32: 0x5B30BC25,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b96-02.ic9",
                size: 0x10000,
                crc32: 0x6E0BAD2A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "b96-03.ic8",
                size: 0x10000,
                crc32: 0xFB5F3CA4,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gal16v8-b86-04.bin",
            size: 0x117,
            crc32: 0xBF8C0EA0,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `plottinga`.
pub static PLOTTINGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "plottinga",
    parent: Some("plotting"),
    bios: None,
    description: "Plotting (World set 2, protected)",
    year: "1989",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PLOTTINGA_REGIONS,
};

static PLOTTINGB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b96-06.ic10",
            size: 0x10000,
            crc32: 0xF89A54B1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b96-02.ic9",
                size: 0x10000,
                crc32: 0x6E0BAD2A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "b96-03.ic8",
                size: 0x10000,
                crc32: 0xFB5F3CA4,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gal16v8-b86-04.bin",
            size: 0x117,
            crc32: 0xBF8C0EA0,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `plottingb`.
pub static PLOTTINGB_DESC: RomSetDesc = RomSetDesc {
    shortname: "plottingb",
    parent: Some("plotting"),
    bios: None,
    description: "Plotting (World set 3, earliest version)",
    year: "1989",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PLOTTINGB_REGIONS,
};

static PLOTTINGU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b96-05.ic10",
            size: 0x10000,
            crc32: 0xAFB99D1F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b96-02.ic9",
                size: 0x10000,
                crc32: 0x6E0BAD2A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "b96-03.ic8",
                size: 0x10000,
                crc32: 0xFB5F3CA4,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b96-04.ic12",
            size: 0x104,
            crc32: 0x9390A782,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `plottingu`.
pub static PLOTTINGU_DESC: RomSetDesc = RomSetDesc {
    shortname: "plottingu",
    parent: Some("plotting"),
    bios: None,
    description: "Plotting (US)",
    year: "1989",
    manufacturer: "Taito America",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PLOTTINGU_REGIONS,
};

static FLIPULL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b96-01.ic10",
            size: 0x10000,
            crc32: 0x65993978,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b96-07.ic9",
                size: 0x10000,
                crc32: 0x0713A387,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "b96-08.ic8",
                size: 0x10000,
                crc32: 0x55B8E294,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gal16v8-b86-04.bin",
            size: 0x117,
            crc32: 0xBF8C0EA0,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `flipull`.
pub static FLIPULL_DESC: RomSetDesc = RomSetDesc {
    shortname: "flipull",
    parent: Some("plotting"),
    bios: None,
    description: "Flipull (Japan)",
    year: "1989",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: FLIPULL_REGIONS,
};

static PUZZNIC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-09.ic11",
            size: 0x20000,
            crc32: 0x156D6DE1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-01.ic4",
            size: 0x800,
            crc32: 0x085F68B4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c20-07.ic10",
                size: 0x10000,
                crc32: 0xBE12749A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "c20-06.ic9",
                size: 0x10000,
                crc32: 0xAC85A9C5,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "pals",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-05.ic3",
            size: 0x144,
            crc32: 0xF90E5594,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `puzznic`.
pub static PUZZNIC_DESC: RomSetDesc = RomSetDesc {
    shortname: "puzznic",
    parent: None,
    bios: None,
    description: "Puzznic (World)",
    year: "1989",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PUZZNIC_REGIONS,
};

static PUZZNICU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-10.ic11",
            size: 0x20000,
            crc32: 0x3522D2E5,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-01.ic4",
            size: 0x800,
            crc32: 0x085F68B4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c20-03.ic10",
                size: 0x20000,
                crc32: 0x4264056C,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "c20-02.ic9",
                size: 0x20000,
                crc32: 0x3C115F8B,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "pals",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-05.ic3",
            size: 0x144,
            crc32: 0xF90E5594,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `puzznicu`.
pub static PUZZNICU_DESC: RomSetDesc = RomSetDesc {
    shortname: "puzznicu",
    parent: Some("puzznic"),
    bios: None,
    description: "Puzznic (US)",
    year: "1989",
    manufacturer: "Taito America",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PUZZNICU_REGIONS,
};

static PUZZNICJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-04.ic11",
            size: 0x20000,
            crc32: 0xA4150B6C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-01.ic4",
            size: 0x800,
            crc32: 0x085F68B4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c20-03.ic10",
                size: 0x20000,
                crc32: 0x4264056C,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "c20-02.ic9",
                size: 0x20000,
                crc32: 0x3C115F8B,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "pals",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c20-05.ic3",
            size: 0x144,
            crc32: 0xF90E5594,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `puzznicj`.
pub static PUZZNICJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "puzznicj",
    parent: Some("puzznic"),
    bios: None,
    description: "Puzznic (Japan)",
    year: "1989",
    manufacturer: "Taito / Animation 20",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PUZZNICJ_REGIONS,
};

static PUZZNICI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.ic11",
            size: 0x20000,
            crc32: 0x4612F5E0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "u10.ic10",
                size: 0x20000,
                crc32: 0x4264056C,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.ic9",
                size: 0x20000,
                crc32: 0x2BF5232A,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `puzznici`.
pub static PUZZNICI_DESC: RomSetDesc = RomSetDesc {
    shortname: "puzznici",
    parent: Some("puzznic"),
    bios: None,
    description: "Puzznic (Italian bootleg)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PUZZNICI_REGIONS,
};

static PUZZNICB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic11.bin",
            size: 0x20000,
            crc32: 0x2510DF4D,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic10.bin",
                size: 0x10000,
                crc32: 0xBE12749A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ic9.bin",
                size: 0x10000,
                crc32: 0x0F183340,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `puzznicb`.
pub static PUZZNICB_DESC: RomSetDesc = RomSetDesc {
    shortname: "puzznicb",
    parent: Some("puzznic"),
    bios: None,
    description: "Puzznic (bootleg, set 1)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PUZZNICB_REGIONS,
};

static PUZZNICBA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "18.ic10",
            size: 0x20000,
            crc32: 0x8349EB3B,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "19.ic9",
                size: 0x20000,
                crc32: 0x4264056C,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "20.ic8",
                size: 0x20000,
                crc32: 0x3C115F8B,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `puzznicba`.
pub static PUZZNICBA_DESC: RomSetDesc = RomSetDesc {
    shortname: "puzznicba",
    parent: Some("puzznic"),
    bios: None,
    description: "Puzznic (bootleg, set 2)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PUZZNICBA_REGIONS,
};

static HORSHOES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c47-03.ic6",
            size: 0x20000,
            crc32: 0x37E15B20,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx_raw",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c47-02.ic5",
                size: 0x20000,
                crc32: 0x35F96526,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c47-01.ic11",
                size: 0x20000,
                crc32: 0x031C73D8,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c47-04.ic4",
                size: 0x20000,
                crc32: 0xAEAC7121,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c47-05.ic10",
                size: 0x20000,
                crc32: 0xB2A3DAFE,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c47-06.ic12",
            size: 0x144,
            crc32: 0x4342CA6C,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `horshoes`.
pub static HORSHOES_DESC: RomSetDesc = RomSetDesc {
    shortname: "horshoes",
    parent: None,
    bios: None,
    description: "American Horseshoes (US)",
    year: "1990",
    manufacturer: "Taito America",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: HORSHOES_REGIONS,
};

static PALAMED_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "palamedes_prg_ic6.ic6",
            size: 0x20000,
            crc32: 0xEE957B0E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "chr-l_ic9.ic9",
                size: 0x20000,
                crc32: 0xC7BBE460,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "chr-h_ic7.ic7",
                size: 0x20000,
                crc32: 0xFCD86E44,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `palamed`.
pub static PALAMED_DESC: RomSetDesc = RomSetDesc {
    shortname: "palamed",
    parent: None,
    bios: None,
    description: "Palamedes (US)",
    year: "1990",
    manufacturer: "Hot-B",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PALAMED_REGIONS,
};

static PALAMEDJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c63-02.ic6",
            size: 0x20000,
            crc32: 0x55A82BB2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c63-04.ic9",
                size: 0x20000,
                crc32: 0xC7BBE460,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "c63-03.ic7",
                size: 0x20000,
                crc32: 0xFCD86E44,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `palamedj`.
pub static PALAMEDJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "palamedj",
    parent: Some("palamed"),
    bios: None,
    description: "Palamedes (Japan)",
    year: "1990",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PALAMEDJ_REGIONS,
};

static CACHAT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cac6",
            size: 0x20000,
            crc32: 0x8105CF5F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cac9",
                size: 0x20000,
                crc32: 0xBC462914,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "cac10",
                size: 0x20000,
                crc32: 0xECC64B31,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "cac7",
                size: 0x20000,
                crc32: 0x7FB71578,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "cac8",
                size: 0x20000,
                crc32: 0xD2A63799,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pal20l8b-c63-01.14",
            size: 0x144,
            crc32: 0x14A7DD2A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `cachat`.
pub static CACHAT_DESC: RomSetDesc = RomSetDesc {
    shortname: "cachat",
    parent: None,
    bios: None,
    description: "Cachat (Japan)",
    year: "1993",
    manufacturer: "Taito",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CACHAT_REGIONS,
};

static TUBEIT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "t-i_02.6",
            size: 0x20000,
            crc32: 0x54730669,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "t-i_03.7",
                size: 0x40000,
                crc32: 0xE1C3FED0,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "t-i_04.9",
                size: 0x40000,
                crc32: 0xB4A6E31D,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pal20l8b-c63-01.14",
            size: 0x144,
            crc32: 0x14A7DD2A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `tubeit`.
pub static TUBEIT_DESC: RomSetDesc = RomSetDesc {
    shortname: "tubeit",
    parent: Some("cachat"),
    bios: None,
    description: "Tube-It",
    year: "1993",
    manufacturer: "bootleg",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TUBEIT_REGIONS,
};

static CUBYBOP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cb06.6",
            size: 0x40000,
            crc32: 0x66B89A85,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cb09.9",
                size: 0x40000,
                crc32: 0x5F831E59,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "cb10.10",
                size: 0x40000,
                crc32: 0x430510FC,
                offset: 0x80000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "cb07.7",
                size: 0x40000,
                crc32: 0x3582DE99,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "cb08.8",
                size: 0x40000,
                crc32: 0x09E18A51,
                offset: 0x80001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `cubybop`.
pub static CUBYBOP_DESC: RomSetDesc = RomSetDesc {
    shortname: "cubybop",
    parent: None,
    bios: None,
    description: "Cuby Bop (Japan, location test)",
    year: "199?",
    manufacturer: "Hot-B",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: CUBYBOP_REGIONS,
};

static PLGIRLS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pg03.ic6",
            size: 0x40000,
            crc32: 0x6CA73092,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pg02.ic9",
                size: 0x40000,
                crc32: 0x3CF05CA9,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pg01.ic7",
                size: 0x40000,
                crc32: 0x79E41E74,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `plgirls`.
pub static PLGIRLS_DESC: RomSetDesc = RomSetDesc {
    shortname: "plgirls",
    parent: None,
    bios: None,
    description: "Play Girls",
    year: "1992",
    manufacturer: "Hot-B",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PLGIRLS_REGIONS,
};

static LAGIRL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom1",
            size: 0x40000,
            crc32: 0xBA1ACFDB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom2",
                size: 0x20000,
                crc32: 0x4C739A30,
                offset: 0x3,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "rom3",
                size: 0x20000,
                crc32: 0x4CF22A4B,
                offset: 0x1,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "rom4",
                size: 0x20000,
                crc32: 0x7DCD6696,
                offset: 0x2,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "rom5",
                size: 0x20000,
                crc32: 0xB1782816,
                offset: 0x0,
                flags: RomFlags::SKIP_3,
            },
        ],
    },
];

/// Static ROM set descriptor for `lagirl`.
pub static LAGIRL_DESC: RomSetDesc = RomSetDesc {
    shortname: "lagirl",
    parent: Some("plgirls"),
    bios: None,
    description: "LA Girl",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: LAGIRL_REGIONS,
};

static PLGIRLS2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pg2_1j.ic6",
                size: 0x40000,
                crc32: 0xF924197A,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pg2_1e.ic6",
                size: 0x40000,
                crc32: 0xB279990B,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cho-l.ic9",
                size: 0x80000,
                crc32: 0x956384EC,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "cho-h.ic7",
                size: 0x80000,
                crc32: 0x992F99B1,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
];

/// Static ROM set descriptor for `plgirls2`.
pub static PLGIRLS2_DESC: RomSetDesc = RomSetDesc {
    shortname: "plgirls2",
    parent: None,
    bios: None,
    description: "Play Girls 2 (Europe)",
    year: "1993",
    manufacturer: "Hot-B",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PLGIRLS2_REGIONS,
};

static PLGIRLS2B_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "playgirls2b.d1",
            size: 0x40000,
            crc32: 0xD58159FA,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "playgirls2b.d8",
                size: 0x40000,
                crc32: 0x22DF48B5,
                offset: 0x3,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "playgirls2b.d4",
                size: 0x40000,
                crc32: 0xBC9E2192,
                offset: 0x1,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "playgirls2b.b6",
                size: 0x40000,
                crc32: 0xAAC6C90B,
                offset: 0x0,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "playgirls2b.d3",
                size: 0x40000,
                crc32: 0x75D82FAB,
                offset: 0x2,
                flags: RomFlags::SKIP_3,
            },
        ],
    },
];

/// Static ROM set descriptor for `plgirls2b`.
pub static PLGIRLS2B_DESC: RomSetDesc = RomSetDesc {
    shortname: "plgirls2b",
    parent: Some("plgirls2"),
    bios: None,
    description: "Play Girls 2 (bootleg)",
    year: "1993",
    manufacturer: "bootleg",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PLGIRLS2B_REGIONS,
};

static EVILSTON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c67-03.ic2",
                size: 0x20000,
                crc32: 0x53419982,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c67-04.ic6",
                size: 0x20000,
                crc32: 0x55D57E19,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "c67-05.ic22",
            size: 0x20000,
            crc32: 0x94D3A642,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maincpu:gfx",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "c67-01.ic1",
                size: 0x80000,
                crc32: 0x2F351BF4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c67-02.ic5",
                size: 0x80000,
                crc32: 0xEB4F895C,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `evilston`.
pub static EVILSTON_DESC: RomSetDesc = RomSetDesc {
    shortname: "evilston",
    parent: None,
    bios: None,
    description: "Evil Stone",
    year: "1990",
    manufacturer: "Spacy Industrial",
    driver_id: "taito_l",
    screen: ScreenSpec {
        width: 320,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: EVILSTON_REGIONS,
};

/// All static ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &RAIMAIS_DESC,
    &RAIMAISJ_DESC,
    &RAIMAISJO_DESC,
    &FHAWK_DESC,
    &FHAWKJ_DESC,
    &CHAMPWR_DESC,
    &CHAMPWRU_DESC,
    &CHAMPWRJ_DESC,
    &KURIKINT_DESC,
    &KURIKINTW_DESC,
    &KURIKINTU_DESC,
    &KURIKINTJ_DESC,
    &KURIKINTA_DESC,
    &PLOTTING_DESC,
    &PLOTTINGA_DESC,
    &PLOTTINGB_DESC,
    &PLOTTINGU_DESC,
    &FLIPULL_DESC,
    &PUZZNIC_DESC,
    &PUZZNICU_DESC,
    &PUZZNICJ_DESC,
    &PUZZNICI_DESC,
    &PUZZNICB_DESC,
    &PUZZNICBA_DESC,
    &HORSHOES_DESC,
    &PALAMED_DESC,
    &PALAMEDJ_DESC,
    &CACHAT_DESC,
    &TUBEIT_DESC,
    &CUBYBOP_DESC,
    &PLGIRLS_DESC,
    &LAGIRL_DESC,
    &PLGIRLS2_DESC,
    &PLGIRLS2B_DESC,
    &EVILSTON_DESC,
];
