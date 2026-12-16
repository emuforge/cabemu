//! Static ROM set manifests for Taito Arkanoid (`arkanoid`) hardware games and clones.
//!
//! Extracted from audited MAME `mame0289` BSD-3-Clause source files.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static ARKANOID_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__01-1.ic17",
                size: 0x8000,
                crc32: 0x5BCDA3B0,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__11.ic16",
                size: 0x8000,
                crc32: 0xEAFD7191,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__06.ic14",
            size: 0x800,
            crc32: 0x0BE83647,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__03.ic64",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__04.ic63",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__05.ic62",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.ic24",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.ic23",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.ic22",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
    RomRegionDesc {
        name: "alt_mcus",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "arkanoid_mcu.ic14",
                size: 0x800,
                crc32: 0x4E44B50A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-06__bootleg_68705.ic14",
                size: 0x800,
                crc32: 0x515D77B6,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "arkanoid1_68705p3.ic14",
                size: 0x800,
                crc32: 0x1B68E2D8,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoid`.
pub static ARKANOID_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoid",
    parent: None,
    bios: None,
    description: "Arkanoid (World, older)",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOID_REGIONS,
};

static ARKANOIDU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__19.ic17",
                size: 0x8000,
                crc32: 0xD3AD37D7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__18.ic16",
                size: 0x8000,
                crc32: 0xCDC08301,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__20.ic14",
            size: 0x800,
            crc32: 0x3994EE92,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__03.ic64",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__04.ic63",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__05.ic62",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.ic24",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.ic23",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.ic22",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoidu`.
pub static ARKANOIDU_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoidu",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (US, newer)",
    year: "1986",
    manufacturer: "Taito America (Romstar license)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDU_REGIONS,
};

static ARKANOIDUO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__01-1.ic17",
                size: 0x8000,
                crc32: 0x5BCDA3B0,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__10.ic16",
                size: 0x8000,
                crc32: 0xA1769E15,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__06.ic14",
            size: 0x800,
            crc32: 0x0BE83647,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__03.ic64",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__04.ic63",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__05.ic62",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.ic24",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.ic23",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.ic22",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
    RomRegionDesc {
        name: "altgfx",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__03_alternate.ic64",
            size: 0x8000,
            crc32: 0x983D4485,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `arkanoiduo`.
pub static ARKANOIDUO_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoiduo",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (US, older)",
    year: "1986",
    manufacturer: "Taito America (Romstar license)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDUO_REGIONS,
};

static ARKANOIDJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__24.ic17",
                size: 0x8000,
                crc32: 0x3F2B27E9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__25.ic16",
                size: 0x8000,
                crc32: 0xC13B2038,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__26.ic14",
            size: 0x800,
            crc32: 0x1C4D212B,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__03.ic64",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__04.ic63",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__05.ic62",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.ic24",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.ic23",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.ic22",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoidj`.
pub static ARKANOIDJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoidj",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Japan, newer)",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDJ_REGIONS,
};

static ARKANOIDJA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__21.ic17",
                size: 0x8000,
                crc32: 0xBF0455FC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__22.ic16",
                size: 0x8000,
                crc32: 0x3A2688D3,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__23.ic14",
            size: 0x800,
            crc32: 0x35938431,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__03.ic64",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__04.ic63",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__05.ic62",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.ic24",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.ic23",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.ic22",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoidja`.
pub static ARKANOIDJA_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoidja",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Japan, newer w/level select)",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDJA_REGIONS,
};

static ARKANOIDJB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__01-1.ic17",
                size: 0x8000,
                crc32: 0x5BCDA3B0,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__02.ic16",
                size: 0x8000,
                crc32: 0xBBC33CEB,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__06.ic14",
            size: 0x800,
            crc32: 0x0BE83647,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__03.ic64",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__04.ic63",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__05.ic62",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.ic24",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.ic23",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.ic22",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoidjb`.
pub static ARKANOIDJB_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoidjb",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Japan, older)",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDJB_REGIONS,
};

static ARKANOIDPE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "21.ic17",
                size: 0x8000,
                crc32: 0x746DE487,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "22.ic16",
                size: 0x8000,
                crc32: 0xBF784501,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__15.ic14",
            size: 0x800,
            crc32: 0xD45327A9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "23.ic64",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "24.ic63",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "25.ic62",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.ic24",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.ic23",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.ic22",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoidpe`.
pub static ARKANOIDPE_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoidpe",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Phoenix Electronics license)",
    year: "1986",
    manufacturer: "Taito (Phoenix Electronics license)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDPE_REGIONS,
};

static ARKANOIDJBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "e1.6d",
                size: 0x8000,
                crc32: 0xDD4F2B72,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e2.6f",
                size: 0x8000,
                crc32: 0xBBC33CEB,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "68705p3.6i",
            size: 0x800,
            crc32: 0x389A8CFB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-03.rom",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-04.rom",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-05.rom",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoidjbl`.
pub static ARKANOIDJBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoidjbl",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (bootleg with MCU, set 1)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDJBL_REGIONS,
};

static ARKANOIDJBL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.ic81",
                size: 0x8000,
                crc32: 0x9FF93DC2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.ic82",
                size: 0x8000,
                crc32: 0xBBC33CEB,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75-06__bootleg_68705.ic14",
            size: 0x800,
            crc32: 0x515D77B6,
            offset: 0x0,
            flags: RomFlags::BAD_DUMP,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "3.ic33",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.ic34",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.ic35",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkanoidjbl2`.
pub static ARKANOIDJBL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkanoidjbl2",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (bootleg with MCU, set 2)",
    year: "1986",
    manufacturer: "bootleg (Beta)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANOIDJBL2_REGIONS,
};

static ARK1BALL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a-1.7d",
                size: 0x8000,
                crc32: 0xDD4F2B72,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ark_2__1_palline.7f",
                size: 0x8000,
                crc32: 0xED6B62AB,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75-06__bootleg_68705.ic14",
            size: 0x800,
            crc32: 0x515D77B6,
            offset: 0x0,
            flags: RomFlags::BAD_DUMP,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a-3.3a",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a-4.3d",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a-5.3f",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ark1ball`.
pub static ARK1BALL_DESC: RomSetDesc = RomSetDesc {
    shortname: "ark1ball",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (bootleg with MCU, harder)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARK1BALL_REGIONS,
};

static ARKANGC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "arkgc.1",
                size: 0x8000,
                crc32: 0xC54232E6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "arkgc.2",
                size: 0x8000,
                crc32: 0x9F0D4754,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-03.rom",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-04.rom",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-05.rom",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkangc`.
pub static ARKANGC_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkangc",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Game Corporation bootleg, set 1)",
    year: "1986",
    manufacturer: "bootleg (Game Corporation)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANGC_REGIONS,
};

static ARKANGC2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.81",
                size: 0x8000,
                crc32: 0xBD6EB996,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.82",
                size: 0x8000,
                crc32: 0x29DBE452,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-03.rom",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-04.rom",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-05.rom",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkangc2`.
pub static ARKANGC2_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkangc2",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Game Corporation bootleg, set 2)",
    year: "1986",
    manufacturer: "bootleg (Game Corporation)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKANGC2_REGIONS,
};

static ARKBLOCK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ark-6.bin",
                size: 0x8000,
                crc32: 0x0BE015DE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "arkgc.2",
                size: 0x8000,
                crc32: 0x9F0D4754,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-03.rom",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-04.rom",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-05.rom",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkblock`.
pub static ARKBLOCK_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkblock",
    parent: Some("arkanoid"),
    bios: None,
    description: "Block (Game Corporation bootleg, set 1)",
    year: "1986",
    manufacturer: "bootleg (Game Corporation)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKBLOCK_REGIONS,
};

static ARKBLOC2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "block01.bin",
                size: 0x8000,
                crc32: 0x5BE667E1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "block02.bin",
                size: 0x8000,
                crc32: 0x4F883EF1,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-03.rom",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-04.rom",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-05.rom",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkbloc2`.
pub static ARKBLOC2_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkbloc2",
    parent: Some("arkanoid"),
    bios: None,
    description: "Block (Game Corporation bootleg, set 2)",
    year: "1986",
    manufacturer: "bootleg (Game Corporation)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKBLOC2_REGIONS,
};

static ARKGCBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "electric__16.6e",
                size: 0x8000,
                crc32: 0xB0F73900,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "electric__17.6f",
                size: 0x8000,
                crc32: 0x9827F297,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "electric__18.3a",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "electric__19.3c",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "electric__20.3d",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "82s129.5k",
                size: 0x100,
                crc32: 0xFA70B64D,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5jk",
                size: 0x100,
                crc32: 0xCCA69884,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5l",
                size: 0x100,
                crc32: 0x3E4D2BF5,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5kl",
                size: 0x100,
                crc32: 0x085D625A,
                offset: 0x300,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5mn",
                size: 0x100,
                crc32: 0x0FE0B108,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "63s141.5m",
                size: 0x100,
                crc32: 0x5553F675,
                offset: 0x500,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pal16r8.5f",
            size: 0x104,
            crc32: 0x36471917,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `arkgcbl`.
pub static ARKGCBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkgcbl",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (bootleg on Block hardware, set 1)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKGCBL_REGIONS,
};

static ARKGCBLA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "k101.e7",
                size: 0x8000,
                crc32: 0x892A556E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "k102.f7",
                size: 0x8000,
                crc32: 0xD208D05C,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-03.rom",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-04.rom",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-05.rom",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "82s129.5k",
                size: 0x100,
                crc32: 0xFA70B64D,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5jk",
                size: 0x100,
                crc32: 0xCCA69884,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5l",
                size: 0x100,
                crc32: 0x3E4D2BF5,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5kl",
                size: 0x100,
                crc32: 0x085D625A,
                offset: 0x300,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.5mn",
                size: 0x100,
                crc32: 0x0FE0B108,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "63s141.5m",
                size: 0x100,
                crc32: 0x5553F675,
                offset: 0x500,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
    RomRegionDesc {
        name: "pal",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pal16r8.5f",
            size: 0x104,
            crc32: 0x36471917,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `arkgcbla`.
pub static ARKGCBLA_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkgcbla",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (bootleg on Block hardware, set 2)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKGCBLA_REGIONS,
};

static PADDLE2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "paddle2.16",
                size: 0x8000,
                crc32: 0xA286333C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "paddle2.17",
                size: 0x8000,
                crc32: 0x04C2ACB5,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-03.rom",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-04.rom",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75-05.rom",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `paddle2`.
pub static PADDLE2_DESC: RomSetDesc = RomSetDesc {
    shortname: "paddle2",
    parent: Some("arkanoid"),
    bios: None,
    description: "Paddle 2 (bootleg on Block hardware)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: PADDLE2_REGIONS,
};

static ARKATAYT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic81-v.3f",
                size: 0x8000,
                crc32: 0x154E2C6F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic82-w.5f",
                size: 0x8000,
                crc32: 0x4FA8CEFA,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1-ic33.2c",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2-ic34.3c",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3-ic35.5c",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic73.11e",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "ic74.12e",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "ic75.13e",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkatayt`.
pub static ARKATAYT_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkatayt",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Tayto bootleg)",
    year: "1986",
    manufacturer: "bootleg (Tayto)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKATAYT_REGIONS,
};

static ARKTAYT2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic81.3f",
                size: 0x8000,
                crc32: 0x6E0A2B6F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic82.5f",
                size: 0x8000,
                crc32: 0x5A97DD56,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1-ic33.2c",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2-ic34.3c",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3-ic35.5c",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic73.11e",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "ic74.12e",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "ic75.13e",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arktayt2`.
pub static ARKTAYT2_DESC: RomSetDesc = RomSetDesc {
    shortname: "arktayt2",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (Tayto bootleg, harder)",
    year: "1986",
    manufacturer: "bootleg (Tayto)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKTAYT2_REGIONS,
};

static ARKABOOT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1",
                size: 0x8000,
                crc32: 0x3234917C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2",
                size: 0x8000,
                crc32: 0xD57C6BFF,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "3",
                size: 0x8000,
                crc32: 0x038B74BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4",
                size: 0x8000,
                crc32: 0x71FAE199,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5",
                size: 0x8000,
                crc32: 0xC76374E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic73.11e",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "ic74.12e",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "ic75.13e",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkaboot`.
pub static ARKABOOT_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkaboot",
    parent: Some("arkanoid"),
    bios: None,
    description: "Arkanoid (bootleg of version Japan, older)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKABOOT_REGIONS,
};

static ARKATOUR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__27.ic17",
                size: 0x8000,
                crc32: 0xE3B8FAF5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__28.ic16",
                size: 0x8000,
                crc32: 0x326ACA4D,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__32.ic14",
            size: 0x800,
            crc32: 0x8C20D15C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__29.ic64",
                size: 0x8000,
                crc32: 0x5DDEA3CF,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__30.ic63",
                size: 0x8000,
                crc32: 0x5FCF2E85,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__31.ic62",
                size: 0x8000,
                crc32: 0x7B76B192,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-33.ic24",
                size: 0x200,
                crc32: 0xB4BF3C81,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-34.ic23",
                size: 0x200,
                crc32: 0xDE85A803,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-35.ic22",
                size: 0x200,
                crc32: 0x38ACFD3B,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkatour`.
pub static ARKATOUR_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkatour",
    parent: None,
    bios: None,
    description: "Tournament Arkanoid (US, older)",
    year: "1987",
    manufacturer: "Taito America (Romstar license)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKATOUR_REGIONS,
};

static ARKATOUR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__36.ic17",
                size: 0x8000,
                crc32: 0xF3B1923E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__37.ic16",
                size: 0x8000,
                crc32: 0x7C74987B,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a75__38.ic14",
            size: 0x800,
            crc32: 0x00000000,
            offset: 0x0,
            flags: RomFlags::NO_DUMP,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75__29.ic64",
                size: 0x8000,
                crc32: 0x5DDEA3CF,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__30.ic63",
                size: 0x8000,
                crc32: 0x5FCF2E85,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a75__31.ic62",
                size: 0x8000,
                crc32: 0x7B76B192,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-33.ic24",
                size: 0x200,
                crc32: 0xB4BF3C81,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-34.ic23",
                size: 0x200,
                crc32: 0xDE85A803,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-35.ic22",
                size: 0x200,
                crc32: 0x38ACFD3B,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `arkatour2`.
pub static ARKATOUR2_DESC: RomSetDesc = RomSetDesc {
    shortname: "arkatour2",
    parent: Some("arkatour"),
    bios: None,
    description: "Tournament Arkanoid (US, newer)",
    year: "1987",
    manufacturer: "Taito America (Romstar license)",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: ARKATOUR2_REGIONS,
};

static TETRSARK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic17.1",
                size: 0x8000,
                crc32: 0x1A505EDA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic16.2",
                size: 0x8000,
                crc32: 0x157BC4DF,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "14_mc68705p5_rom.bin",
            size: 0x800,
            crc32: 0xDFBC4239,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic64.3",
                size: 0x8000,
                crc32: 0xC3E9B290,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic63.4",
                size: 0x8000,
                crc32: 0xDE9A368F,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic62.5",
                size: 0x8000,
                crc32: 0xC8E80A00,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `tetrsark`.
pub static TETRSARK_DESC: RomSetDesc = RomSetDesc {
    shortname: "tetrsark",
    parent: None,
    bios: None,
    description: "Tetris (D.R. Korea, set 1, encrypted)",
    year: "19??",
    manufacturer: "D.R. Korea",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TETRSARK_REGIONS,
};

static TETRSARK2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1",
                size: 0x8000,
                crc32: 0x3782809C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2",
                size: 0x8000,
                crc32: 0x6EF1F8DC,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "14_mc68705p5_rom.bin",
            size: 0x800,
            crc32: 0xDFBC4239,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "3",
                size: 0x8000,
                crc32: 0xC3E9B290,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4",
                size: 0x8000,
                crc32: 0xDE9A368F,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5",
                size: 0x8000,
                crc32: 0xC8E80A00,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a75-07.bpr",
                size: 0x200,
                crc32: 0x0AF8B289,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-08.bpr",
                size: 0x200,
                crc32: 0xABB002FB,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a75-09.bpr",
                size: 0x200,
                crc32: 0xA7C6C277,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `tetrsark2`.
pub static TETRSARK2_DESC: RomSetDesc = RomSetDesc {
    shortname: "tetrsark2",
    parent: Some("tetrsark"),
    bios: None,
    description: "Tetris (D.R. Korea, set 2)",
    year: "19??",
    manufacturer: "D.R. Korea",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: TETRSARK2_REGIONS,
};

static HEXA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "hexa.20",
                size: 0x8000,
                crc32: 0x98B00586,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "hexa.21",
                size: 0x8000,
                crc32: 0x3D5D006C,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "hexa.17",
                size: 0x8000,
                crc32: 0xF6911DD6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "hexa.18",
                size: 0x8000,
                crc32: 0x6E3D95D2,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "hexa.19",
                size: 0x8000,
                crc32: 0xFFE97A31,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x300,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "hexa.001",
                size: 0x100,
                crc32: 0x88A055B4,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "hexa.003",
                size: 0x100,
                crc32: 0x3E9D4932,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "hexa.002",
                size: 0x100,
                crc32: 0xFF15366C,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `hexa`.
pub static HEXA_DESC: RomSetDesc = RomSetDesc {
    shortname: "hexa",
    parent: None,
    bios: None,
    description: "Hexa",
    year: "1990",
    manufacturer: "D.R. Korea",
    driver_id: "arkanoid",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.1856,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: HEXA_REGIONS,
};

/// All static ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ARKANOID_DESC,
    &ARKANOIDU_DESC,
    &ARKANOIDUO_DESC,
    &ARKANOIDJ_DESC,
    &ARKANOIDJA_DESC,
    &ARKANOIDJB_DESC,
    &ARKANOIDPE_DESC,
    &ARKANOIDJBL_DESC,
    &ARKANOIDJBL2_DESC,
    &ARK1BALL_DESC,
    &ARKANGC_DESC,
    &ARKANGC2_DESC,
    &ARKBLOCK_DESC,
    &ARKBLOC2_DESC,
    &ARKGCBL_DESC,
    &ARKGCBLA_DESC,
    &PADDLE2_DESC,
    &ARKATAYT_DESC,
    &ARKTAYT2_DESC,
    &ARKABOOT_DESC,
    &ARKATOUR_DESC,
    &ARKATOUR2_DESC,
    &TETRSARK_DESC,
    &TETRSARK2_DESC,
    &HEXA_DESC,
];
