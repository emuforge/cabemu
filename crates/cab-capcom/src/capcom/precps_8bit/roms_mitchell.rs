//! Static ROM set manifests for Pre-CPS 8-bit Capcom & Mitchell boards (`roms_mitchell.rs`).
//!
//! Extracted from audited MAME `mame0289` BSD-3-Clause Capcom driver sources.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static MGAKUEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg-1.1j",
                size: 0x8000,
                crc32: 0xBF02EA6B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-2.1l",
                size: 0x20000,
                crc32: 0x64141B0C,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg-1.13h",
                size: 0x80000,
                crc32: 0xFD6A0805,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-2.14h",
                size: 0x80000,
                crc32: 0xE26E871E,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-3.16h",
                size: 0x80000,
                crc32: 0xDD781D9A,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-4.17h",
                size: 0x80000,
                crc32: 0x97AFCC79,
                offset: 0x180000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg-6.4l",
                size: 0x20000,
                crc32: 0x34594E62,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-7.6l",
                size: 0x20000,
                crc32: 0xF304C806,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mg-5.1c",
            size: 0x80000,
            crc32: 0x170332F1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `mgakuen`.
pub static MGAKUEN_DESC: RomSetDesc = RomSetDesc {
    shortname: "mgakuen",
    parent: None,
    bios: None,
    description: "Mahjong Gakuen",
    year: "1988",
    manufacturer: "Yuga",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MGAKUEN_REGIONS,
};

static SET_7TOITSU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc01.1j",
                size: 0x8000,
                crc32: 0x0BEBE45F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc02.1l",
                size: 0x20000,
                crc32: 0x375378B0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg-1.13h",
                size: 0x80000,
                crc32: 0xFD6A0805,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-2.14h",
                size: 0x80000,
                crc32: 0xE26E871E,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-3.16h",
                size: 0x80000,
                crc32: 0xDD781D9A,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg-4.17h",
                size: 0x80000,
                crc32: 0x97AFCC79,
                offset: 0x180000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc06.4l",
                size: 0x20000,
                crc32: 0x0EF83926,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc07.6l",
                size: 0x20000,
                crc32: 0x59F9FFB1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mg-5.1c",
            size: 0x80000,
            crc32: 0x170332F1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `7toitsu`.
pub static SET_7TOITSU_DESC: RomSetDesc = RomSetDesc {
    shortname: "7toitsu",
    parent: Some("mgakuen"),
    bios: None,
    description: "Chi-Toitsu",
    year: "1988",
    manufacturer: "Yuga",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SET_7TOITSU_REGIONS,
};

static MGAKUEN2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg2-xf.1j",
                size: 0x8000,
                crc32: 0xC8165D2D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg2-y.1l",
                size: 0x20000,
                crc32: 0x75BBCC14,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg2-z.3l",
                size: 0x20000,
                crc32: 0xBFDBA961,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg2-a.13h",
                size: 0x80000,
                crc32: 0x31A0C55E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg2-b.14h",
                size: 0x80000,
                crc32: 0xC18488FA,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg2-c.16h",
                size: 0x80000,
                crc32: 0x9425B364,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg2-d.17h",
                size: 0x80000,
                crc32: 0x6CC9EEBA,
                offset: 0x180000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg2-f.4l",
                size: 0x20000,
                crc32: 0x3172C9FE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg2-g.6l",
                size: 0x20000,
                crc32: 0x19B8B61C,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mg2-e.1c",
            size: 0x80000,
            crc32: 0x70FD0809,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `mgakuen2`.
pub static MGAKUEN2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mgakuen2",
    parent: None,
    bios: None,
    description: "Mahjong Gakuen 2 Gakuen-chou no Fukushuu",
    year: "1989",
    manufacturer: "Face",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MGAKUEN2_REGIONS,
};

static PKLADIES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pko-prg1.14f",
                size: 0x8000,
                crc32: 0x86585A94,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pko-prg2.15f",
                size: 0x10000,
                crc32: 0x86CBE82D,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pko-001.8h",
                size: 0x80000,
                crc32: 0x1EAD5D9B,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pko-003.8j",
                size: 0x80000,
                crc32: 0x339AB4E6,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pko-002.9h",
                size: 0x80000,
                crc32: 0x1CF02586,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pko-004.9j",
                size: 0x80000,
                crc32: 0x09CCB442,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pko-chr1.2j",
                size: 0x20000,
                crc32: 0x31CE33CD,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pko-chr2.3j",
                size: 0x20000,
                crc32: 0xAD7E055F,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pko-voi1.2d",
                size: 0x20000,
                crc32: 0x07E0F531,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pko-voi2.3d",
                size: 0x20000,
                crc32: 0x18398BF6,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `pkladies`.
pub static PKLADIES_DESC: RomSetDesc = RomSetDesc {
    shortname: "pkladies",
    parent: None,
    bios: None,
    description: "Poker Ladies",
    year: "1989",
    manufacturer: "Mitchell",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PKLADIES_REGIONS,
};

static PKLADIESL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pk05.14f",
                size: 0x8000,
                crc32: 0xEA1740A6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pk06.15f",
                size: 0x20000,
                crc32: 0x3078FF5E,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pko-001.8h",
                size: 0x80000,
                crc32: 0x1EAD5D9B,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pko-003.8j",
                size: 0x80000,
                crc32: 0x339AB4E6,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pko-002.9h",
                size: 0x80000,
                crc32: 0x1CF02586,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pko-004.9j",
                size: 0x80000,
                crc32: 0x09CCB442,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pko-chr1.2j",
                size: 0x20000,
                crc32: 0x31CE33CD,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pko-chr2.3j",
                size: 0x20000,
                crc32: 0xAD7E055F,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pko-voi1.2d",
                size: 0x20000,
                crc32: 0x07E0F531,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pko-voi2.3d",
                size: 0x20000,
                crc32: 0x18398BF6,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `pkladiesl`.
pub static PKLADIESL_DESC: RomSetDesc = RomSetDesc {
    shortname: "pkladiesl",
    parent: Some("pkladies"),
    bios: None,
    description: "Poker Ladies (Leprechaun ver. 510)",
    year: "1989",
    manufacturer: "Leprechaun",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PKLADIESL_REGIONS,
};

static PKLADIESLA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pk05.14f",
                size: 0x8000,
                crc32: 0xFA18E16A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pk06.15f",
                size: 0x10000,
                crc32: 0xA2FB7646,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pk0-001-t18.8h",
                size: 0x80000,
                crc32: 0x1EAD5D9B,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pk0-003-t20.8j",
                size: 0x80000,
                crc32: 0x339AB4E6,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pk0-002-t19.9h",
                size: 0x80000,
                crc32: 0x1CF02586,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pk0-004-t21.9j",
                size: 0x80000,
                crc32: 0x09CCB442,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pk16.2j",
                size: 0x20000,
                crc32: 0x31CE33CD,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pk17.3j",
                size: 0x20000,
                crc32: 0xAD7E055F,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pk01.2d",
                size: 0x20000,
                crc32: 0x07E0F531,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pk02.3d",
                size: 0x20000,
                crc32: 0x18398BF6,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "93c46.14a",
            size: 0x80,
            crc32: 0x6856C4AA,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "pals",
        total_size: 0x400,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pal16l8cn.poker.10g",
                size: 0x117,
                crc32: 0x8E592F22,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "epl16p8bp.pl-c4.5j",
                size: 0x117,
                crc32: 0x6CAE00F7,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `pkladiesla`.
pub static PKLADIESLA_DESC: RomSetDesc = RomSetDesc {
    shortname: "pkladiesla",
    parent: Some("pkladies"),
    bios: None,
    description: "Poker Ladies (Leprechaun ver. 401)",
    year: "1989",
    manufacturer: "Leprechaun",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PKLADIESLA_REGIONS,
};

static DOKABEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "db_06.11h",
                size: 0x8000,
                crc32: 0x413E0886,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db_07.13h",
                size: 0x20000,
                crc32: 0x8BDCF49E,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db_08.14h",
                size: 0x20000,
                crc32: 0x1643BDD9,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "db_02.1e",
                size: 0x20000,
                crc32: 0x9AA8470C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db_03.2e",
                size: 0x20000,
                crc32: 0x3324E43D,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db_04.1g",
                size: 0x20000,
                crc32: 0xC0C5B6C2,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db_05.2g",
                size: 0x20000,
                crc32: 0xD2AB25F2,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "db_10.2k",
                size: 0x20000,
                crc32: 0x9E70F7AE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db_09.1k",
                size: 0x20000,
                crc32: 0x2D9263F7,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "db_01.1d",
            size: 0x20000,
            crc32: 0x62FA6B81,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `dokaben`.
pub static DOKABEN_DESC: RomSetDesc = RomSetDesc {
    shortname: "dokaben",
    parent: None,
    bios: None,
    description: "Dokaben (Japan)",
    year: "1989",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DOKABEN_REGIONS,
};

static DOKABEN2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d2_06.11h",
                size: 0x8000,
                crc32: 0x9ADCC38C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d2_07.13h",
                size: 0x20000,
                crc32: 0x43076E32,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d2_08.14h",
                size: 0x20000,
                crc32: 0xCB9DEB7A,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "d2_02.1e",
                size: 0x20000,
                crc32: 0x5DD7B941,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d2_03.2e",
                size: 0x20000,
                crc32: 0xB615E696,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d2_04.1g",
                size: 0x20000,
                crc32: 0x56B35605,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d2_05.2g",
                size: 0x20000,
                crc32: 0xCE98FF74,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d2_10.2k",
                size: 0x20000,
                crc32: 0x9B9BFB5F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "d2_09.1k",
                size: 0x20000,
                crc32: 0x84DE2E1D,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "db_01.1d",
            size: 0x20000,
            crc32: 0x62FA6B81,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `dokaben2`.
pub static DOKABEN2_DESC: RomSetDesc = RomSetDesc {
    shortname: "dokaben2",
    parent: None,
    bios: None,
    description: "Dokaben 2 (Japan)",
    year: "1989",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DOKABEN2_REGIONS,
};

static PANG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pwe_06.11h",
                size: 0x8000,
                crc32: 0x68BE52CD,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwe_07.13h",
                size: 0x20000,
                crc32: 0x4A2E70F6,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "pwe_02.1e",
                size: 0x20000,
                crc32: 0x3A5883F5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pw_03.2e",
                size: 0x20000,
                crc32: 0x79A8ED08,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwe_04.1g",
                size: 0x20000,
                crc32: 0x166A16AE,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pw_05.2g",
                size: 0x20000,
                crc32: 0x2FB3DB6C,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pw_10.2k",
                size: 0x20000,
                crc32: 0xFDBA4F6E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pw_9.1k",
                size: 0x20000,
                crc32: 0x39F47A63,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pw_01.1d",
            size: 0x20000,
            crc32: 0xC52E5B8E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pang`.
pub static PANG_DESC: RomSetDesc = RomSetDesc {
    shortname: "pang",
    parent: None,
    bios: None,
    description: "Pang (World)",
    year: "1989",
    manufacturer: "Mitchell",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PANG_REGIONS,
};

static BBROS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pwu_06.11h",
                size: 0x8000,
                crc32: 0xA3041CA4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwu_07.13h",
                size: 0x20000,
                crc32: 0x09231C68,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "pwu_02.1e",
                size: 0x20000,
                crc32: 0x62F29992,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pw_03.2e",
                size: 0x20000,
                crc32: 0x79A8ED08,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwu_04.1g",
                size: 0x20000,
                crc32: 0xF705AA89,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pw_05.2g",
                size: 0x20000,
                crc32: 0x2FB3DB6C,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pw_10.2k",
                size: 0x20000,
                crc32: 0xFDBA4F6E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pw_9.1k",
                size: 0x20000,
                crc32: 0x39F47A63,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pw_01.1d",
            size: 0x20000,
            crc32: 0xC52E5B8E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `bbros`.
pub static BBROS_DESC: RomSetDesc = RomSetDesc {
    shortname: "bbros",
    parent: Some("pang"),
    bios: None,
    description: "Buster Bros. (USA)",
    year: "1989",
    manufacturer: "Mitchell (Capcom license)",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BBROS_REGIONS,
};

static POMPINGW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pwj_06.11h",
                size: 0x8000,
                crc32: 0x4A0A6426,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwj_07.13h",
                size: 0x20000,
                crc32: 0xA9402420,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "pwj_02.1e",
                size: 0x20000,
                crc32: 0x4B5992E4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwj_03.2e",
                size: 0x20000,
                crc32: 0x79A8ED08,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwj_04.1g",
                size: 0x20000,
                crc32: 0x01E49081,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwj_05.2g",
                size: 0x20000,
                crc32: 0x2FB3DB6C,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pwj_10.2k",
                size: 0x20000,
                crc32: 0x83A81C02,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pwj_9.1k",
                size: 0x20000,
                crc32: 0x6B628232,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pwj_01.1d",
            size: 0x20000,
            crc32: 0xC52E5B8E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pompingw`.
pub static POMPINGW_DESC: RomSetDesc = RomSetDesc {
    shortname: "pompingw",
    parent: Some("pang"),
    bios: None,
    description: "Pomping World (Japan)",
    year: "1989",
    manufacturer: "Mitchell",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: POMPINGW_REGIONS,
};

static PANGB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xA0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pang_04.bin",
                size: 0x10000,
                crc32: 0xF68F88A5,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pang_02.bin",
                size: 0x20000,
                crc32: 0x3F15BB61,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pang_03.bin",
                size: 0x20000,
                crc32: 0x0C8477AE,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "pang_9.bin",
                size: 0x20000,
                crc32: 0x3A5883F5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb3.bin",
                size: 0x20000,
                crc32: 0x79A8ED08,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb11.bin",
                size: 0x20000,
                crc32: 0x166A16AE,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb5.bin",
                size: 0x20000,
                crc32: 0x2FB3DB6C,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bb10.bin",
                size: 0x20000,
                crc32: 0xFDBA4F6E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb9.bin",
                size: 0x20000,
                crc32: 0x39F47A63,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bb1.bin",
            size: 0x20000,
            crc32: 0xC52E5B8E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pangb`.
pub static PANGB_DESC: RomSetDesc = RomSetDesc {
    shortname: "pangb",
    parent: Some("pang"),
    bios: None,
    description: "Pang (bootleg, set 1)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PANGB_REGIONS,
};

static PANGBOLD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xA0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "4.6l",
                size: 0x10000,
                crc32: 0xF68F88A5,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.3l",
                size: 0x20000,
                crc32: 0x3F15BB61,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.5l",
                size: 0x20000,
                crc32: 0xCE6375E4,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "9.10o",
                size: 0x20000,
                crc32: 0x3A5883F5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.14o",
                size: 0x20000,
                crc32: 0x79A8ED08,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11.17j",
                size: 0x20000,
                crc32: 0x166A16AE,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "12.20j",
                size: 0x20000,
                crc32: 0x2FB3DB6C,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8.7o",
                size: 0x10000,
                crc32: 0xF3188AA1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7.5o",
                size: 0x10000,
                crc32: 0x011DA14B,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.3o",
                size: 0x10000,
                crc32: 0x0E25E797,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.1o",
                size: 0x10000,
                crc32: 0x6DAA4E27,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.1a",
            size: 0x10000,
            crc32: 0xB6463907,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pangbold`.
pub static PANGBOLD_DESC: RomSetDesc = RomSetDesc {
    shortname: "pangbold",
    parent: Some("pang"),
    bios: None,
    description: "Pang (bootleg, set 2)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PANGBOLD_REGIONS,
};

static PANGB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xA0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "27c512.11h",
                size: 0x10000,
                crc32: 0x369A453E,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "27c020.13h",
                size: 0x40000,
                crc32: 0x5E7F24B1,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "pang_9.bin",
                size: 0x20000,
                crc32: 0x3A5883F5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb3.bin",
                size: 0x20000,
                crc32: 0x79A8ED08,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb11.bin",
                size: 0x20000,
                crc32: 0x166A16AE,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb5.bin",
                size: 0x20000,
                crc32: 0x2FB3DB6C,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bb10.bin",
                size: 0x20000,
                crc32: 0xFDBA4F6E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bb9.bin",
                size: 0x20000,
                crc32: 0x39F47A63,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bb1.bin",
            size: 0x20000,
            crc32: 0xC52E5B8E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `pangb2`.
pub static PANGB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "pangb2",
    parent: Some("pang"),
    bios: None,
    description: "Pang (bootleg, set 4)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PANGB2_REGIONS,
};

static CWORLD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cw05.bin",
                size: 0x8000,
                crc32: 0xD3C1723D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw06.bin",
                size: 0x20000,
                crc32: 0xD71ED4A3,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw07.bin",
                size: 0x20000,
                crc32: 0xD419CE08,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "cw08.bin",
                size: 0x20000,
                crc32: 0x6C80DA3C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw09.bin",
                size: 0x20000,
                crc32: 0x7607DA71,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw10.bin",
                size: 0x20000,
                crc32: 0x6F0E639F,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw11.bin",
                size: 0x20000,
                crc32: 0x130BD7C0,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw18.bin",
                size: 0x20000,
                crc32: 0xBE6EE0C9,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw19.bin",
                size: 0x20000,
                crc32: 0x51FC5532,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw20.bin",
                size: 0x20000,
                crc32: 0x58381D58,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw21.bin",
                size: 0x20000,
                crc32: 0x910CC753,
                offset: 0xE0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cw16.bin",
                size: 0x20000,
                crc32: 0xF90217D1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "cw17.bin",
                size: 0x20000,
                crc32: 0xC953C702,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cw01.bin",
            size: 0x20000,
            crc32: 0xF4368F5B,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `cworld`.
pub static CWORLD_DESC: RomSetDesc = RomSetDesc {
    shortname: "cworld",
    parent: None,
    bios: None,
    description: "Capcom World (Japan)",
    year: "1989",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CWORLD_REGIONS,
};

static HATENA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "q2-05.rom",
                size: 0x8000,
                crc32: 0x66C9E1DA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-06.rom",
                size: 0x20000,
                crc32: 0x5FC39916,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-07.rom",
                size: 0x20000,
                crc32: 0xEC6D5E5E,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "q2-08.rom",
                size: 0x20000,
                crc32: 0x6C80DA3C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-09.rom",
                size: 0x20000,
                crc32: 0xABE3E15C,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-10.rom",
                size: 0x20000,
                crc32: 0x6963450D,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-11.rom",
                size: 0x20000,
                crc32: 0x1E319FA2,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-18.rom",
                size: 0x20000,
                crc32: 0xBE6EE0C9,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-19.rom",
                size: 0x20000,
                crc32: 0x70300445,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-20.rom",
                size: 0x20000,
                crc32: 0x21A6FF42,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-21.rom",
                size: 0x20000,
                crc32: 0x076280C9,
                offset: 0xE0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "q2-16.rom",
                size: 0x20000,
                crc32: 0xEC19B2F0,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q2-17.rom",
                size: 0x20000,
                crc32: 0xECD69D92,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "q2-01.rom",
            size: 0x20000,
            crc32: 0x149E7A89,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `hatena`.
pub static HATENA_DESC: RomSetDesc = RomSetDesc {
    shortname: "hatena",
    parent: None,
    bios: None,
    description: "Adventure Quiz 2 - Hatena? no Daibouken (Japan 900228)",
    year: "1990",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HATENA_REGIONS,
};

static SPANG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "spe_06.11h",
                size: 0x8000,
                crc32: 0x1AF106FB,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spe_07.13h",
                size: 0x20000,
                crc32: 0x208B5F54,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spe_08.14h",
                size: 0x20000,
                crc32: 0x2BC03ADE,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "spe_02.1e",
                size: 0x20000,
                crc32: 0x63C9DFD2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_03.3e",
                size: 0x20000,
                crc32: 0x3AE28BC1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spe_04.1g",
                size: 0x20000,
                crc32: 0x9D7B225B,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_05.2g",
                size: 0x20000,
                crc32: 0x4A060884,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "spj_10.2k",
                size: 0x20000,
                crc32: 0xEEDD0ADE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_09.1k",
                size: 0x20000,
                crc32: 0x04B41B75,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spe_01.1d",
            size: 0x20000,
            crc32: 0x2D19C133,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "eeprom-spang.bin",
            size: 0x80,
            crc32: 0xDEAE1291,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `spang`.
pub static SPANG_DESC: RomSetDesc = RomSetDesc {
    shortname: "spang",
    parent: None,
    bios: None,
    description: "Super Pang (World 900914)",
    year: "1990",
    manufacturer: "Mitchell",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPANG_REGIONS,
};

static SBBROS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "spu_06.11h",
                size: 0x8000,
                crc32: 0x292EEE6A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spu_07.13h",
                size: 0x20000,
                crc32: 0xF46B698D,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spu_08.14h",
                size: 0x20000,
                crc32: 0xA75E7FBE,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "spu_02.1e",
                size: 0x20000,
                crc32: 0x0C22FFC6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_03.3e",
                size: 0x20000,
                crc32: 0x3AE28BC1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spu_04.1g",
                size: 0x20000,
                crc32: 0xBB3DEE5B,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_05.2g",
                size: 0x20000,
                crc32: 0x4A060884,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "spu_10.2k",
                size: 0x20000,
                crc32: 0xD6675D8F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spu_09.1k",
                size: 0x20000,
                crc32: 0x8F678BC8,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spj_01.1d",
            size: 0x20000,
            crc32: 0xB96EA126,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "eeprom-sbbros.bin",
            size: 0x80,
            crc32: 0xED69D3CD,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sbbros`.
pub static SBBROS_DESC: RomSetDesc = RomSetDesc {
    shortname: "sbbros",
    parent: Some("spang"),
    bios: None,
    description: "Super Buster Bros. (USA 901001)",
    year: "1990",
    manufacturer: "Mitchell (Capcom license)",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SBBROS_REGIONS,
};

static SPANGJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "spj_06.11h",
                size: 0x8000,
                crc32: 0x1A548B0B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_07.13h",
                size: 0x20000,
                crc32: 0x14C2B765,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_08.14h",
                size: 0x20000,
                crc32: 0x4BE4E5B7,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "spj_02.1e",
                size: 0x20000,
                crc32: 0x419F69D7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_03.3e",
                size: 0x20000,
                crc32: 0x3AE28BC1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_04.1g",
                size: 0x20000,
                crc32: 0x6870506F,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_05.2g",
                size: 0x20000,
                crc32: 0x4A060884,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "spj_10.2k",
                size: 0x20000,
                crc32: 0xEEDD0ADE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "spj_09.1k",
                size: 0x20000,
                crc32: 0x04B41B75,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "spj_01.1d",
            size: 0x20000,
            crc32: 0xB96EA126,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "eeprom-spangj.bin",
            size: 0x80,
            crc32: 0x237C00EB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `spangj`.
pub static SPANGJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "spangj",
    parent: Some("spang"),
    bios: None,
    description: "Super Pang (Japan 901023)",
    year: "1990",
    manufacturer: "Mitchell",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPANGJ_REGIONS,
};

static MSTWORLD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xA0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mw-1.rom",
            size: 0x80000,
            crc32: 0xC4E51FB4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mw-2.rom",
            size: 0x8000,
            crc32: 0x12C4FEA9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "user2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mw-3.rom",
            size: 0x80000,
            crc32: 0x110C6A68,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: &[] },
    RomRegionDesc {
        name: "chars",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mw-4.rom",
                size: 0x20000,
                crc32: 0x28A3AF15,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw-5.rom",
                size: 0x20000,
                crc32: 0xFFDF7E9F,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw-6.rom",
                size: 0x20000,
                crc32: 0x1ED773A3,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw-7.rom",
                size: 0x20000,
                crc32: 0x8EB7525C,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mw-8.rom",
                size: 0x20000,
                crc32: 0xB9B92A3C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw-9.rom",
                size: 0x20000,
                crc32: 0x75FC3375,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `mstworld`.
pub static MSTWORLD_DESC: RomSetDesc = RomSetDesc {
    shortname: "mstworld",
    parent: None,
    bios: None,
    description: "Monsters World (bootleg of Super Pang)",
    year: "1994",
    manufacturer: "bootleg (TCH)",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MSTWORLD_REGIONS,
};

static MARUKIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg3-01b.9d",
                size: 0x8000,
                crc32: 0x529D4389,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-02b.10d",
                size: 0x20000,
                crc32: 0xE8A8F14E,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg3-a.3k",
                size: 0x80000,
                crc32: 0x420F1DE7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-b.4k",
                size: 0x80000,
                crc32: 0xD8DE13FA,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-c.6k",
                size: 0x80000,
                crc32: 0xFBEB66E8,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-d.7k",
                size: 0x80000,
                crc32: 0x8F6BD831,
                offset: 0x180000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg3-05.2g",
                size: 0x20000,
                crc32: 0x7A738D2D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-04.1g",
                size: 0x20000,
                crc32: 0x56F30515,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mg3-e.1d",
            size: 0x80000,
            crc32: 0x106C2FA9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x400,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mj3c.10f",
                size: 0x117,
                crc32: 0xF59BA8D2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mj3p.14k",
                size: 0x117,
                crc32: 0x2C87BE87,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `marukin`.
pub static MARUKIN_DESC: RomSetDesc = RomSetDesc {
    shortname: "marukin",
    parent: None,
    bios: None,
    description: "Super Marukin-Ban (Japan 911128)",
    year: "1990",
    manufacturer: "Yuga",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MARUKIN_REGIONS,
};

static MARUKINA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg3-01.9d",
                size: 0x8000,
                crc32: 0x04357973,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-02.10d",
                size: 0x20000,
                crc32: 0x50D08DA0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg3-a.3k",
                size: 0x80000,
                crc32: 0x420F1DE7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-b.4k",
                size: 0x80000,
                crc32: 0xD8DE13FA,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-c.6k",
                size: 0x80000,
                crc32: 0xFBEB66E8,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-d.7k",
                size: 0x80000,
                crc32: 0x8F6BD831,
                offset: 0x180000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mg3-05.2g",
                size: 0x20000,
                crc32: 0x7A738D2D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mg3-04.1g",
                size: 0x20000,
                crc32: 0x56F30515,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mg3-e.1d",
            size: 0x80000,
            crc32: 0x106C2FA9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `marukina`.
pub static MARUKINA_DESC: RomSetDesc = RomSetDesc {
    shortname: "marukina",
    parent: Some("marukin"),
    bios: None,
    description: "Super Marukin-Ban (Japan 901017)",
    year: "1990",
    manufacturer: "Yuga",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MARUKINA_REGIONS,
};

static QTONO1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "q3-05.14f",
                size: 0x8000,
                crc32: 0x1DD0A344,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-06.15f",
                size: 0x20000,
                crc32: 0xBD6A2110,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-07.16f",
                size: 0x20000,
                crc32: 0x61E53C4F,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "q3-08.8h",
                size: 0x20000,
                crc32: 0x1533B978,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-09.9h",
                size: 0x20000,
                crc32: 0xA32DB2F2,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-10.10h",
                size: 0x20000,
                crc32: 0xED681AA8,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-11.11h",
                size: 0x20000,
                crc32: 0x38B2FD10,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-18.8j",
                size: 0x20000,
                crc32: 0x9E4292AC,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-19.9j",
                size: 0x20000,
                crc32: 0xB7F6D40F,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-20.10j",
                size: 0x20000,
                crc32: 0x6CD7F38D,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-21.11j",
                size: 0x20000,
                crc32: 0xB4AA6B4B,
                offset: 0xE0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "q3-16.2j",
                size: 0x20000,
                crc32: 0x863D6836,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q3-17.3j",
                size: 0x20000,
                crc32: 0x459BF59C,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "q3-01.2d",
            size: 0x20000,
            crc32: 0x6C1BE591,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `qtono1`.
pub static QTONO1_DESC: RomSetDesc = RomSetDesc {
    shortname: "qtono1",
    parent: None,
    bios: None,
    description: "Quiz Tonosama no Yabou (Japan)",
    year: "1991",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: QTONO1_REGIONS,
};

static QSANGOKU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "q4-05c.14f",
                size: 0x8000,
                crc32: 0xE1D010B4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-06.15f",
                size: 0x20000,
                crc32: 0xA0301849,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-07.16f",
                size: 0x20000,
                crc32: 0x2941EF5B,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "q4-08.8h",
                size: 0x20000,
                crc32: 0xDC84C6CB,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-09.9h",
                size: 0x20000,
                crc32: 0xCBB6234C,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-10.10h",
                size: 0x20000,
                crc32: 0xC20A27A8,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-11.11h",
                size: 0x20000,
                crc32: 0x4FF66AED,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-18.8j",
                size: 0x20000,
                crc32: 0xCA3ACEA5,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-19.9j",
                size: 0x20000,
                crc32: 0x1FD92B7D,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-20.10j",
                size: 0x20000,
                crc32: 0xB02DC6A1,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-21.11j",
                size: 0x20000,
                crc32: 0x432B1DC1,
                offset: 0xE0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "q4-16.2j",
                size: 0x20000,
                crc32: 0x77342320,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "q4-17.3j",
                size: 0x20000,
                crc32: 0x1275C436,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "q4-01.2d",
            size: 0x20000,
            crc32: 0x5D0D07D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `qsangoku`.
pub static QSANGOKU_DESC: RomSetDesc = RomSetDesc {
    shortname: "qsangoku",
    parent: None,
    bios: None,
    description: "Quiz Sangokushi (Japan)",
    year: "1991",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: QSANGOKU_REGIONS,
};

static BLOCK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ble_05b.14f",
                size: 0x8000,
                crc32: 0xFCDB7885,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ble_06b.15f",
                size: 0x20000,
                crc32: 0xE114EBDE,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ble_07b.16f",
                size: 0x20000,
                crc32: 0x61BEF077,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "bl_08.8h",
                size: 0x20000,
                crc32: 0xAA0F4FF1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_09.9h",
                size: 0x20000,
                crc32: 0x6FA8C186,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_18.8j",
                size: 0x20000,
                crc32: 0xC0ACAFAF,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_19.9j",
                size: 0x20000,
                crc32: 0x1AE942F5,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bl_16.2j",
                size: 0x20000,
                crc32: 0xFADCAFF7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_17.3j",
                size: 0x20000,
                crc32: 0x5F8CAB42,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bl_01.2d",
            size: 0x20000,
            crc32: 0xC2EC2ABB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `block`.
pub static BLOCK_DESC: RomSetDesc = RomSetDesc {
    shortname: "block",
    parent: None,
    bios: None,
    description: "Block Block (World 911219 Joystick)",
    year: "1991",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BLOCK_REGIONS,
};

static BLOCKR1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ble_05a.14f",
                size: 0x8000,
                crc32: 0xFA2A4536,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ble_06a.15f",
                size: 0x20000,
                crc32: 0xE114EBDE,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ble_07.16f",
                size: 0x20000,
                crc32: 0x1D114F13,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "bl_08.8h",
                size: 0x20000,
                crc32: 0xAA0F4FF1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_09.9h",
                size: 0x20000,
                crc32: 0x6FA8C186,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_18.8j",
                size: 0x20000,
                crc32: 0xC0ACAFAF,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_19.9j",
                size: 0x20000,
                crc32: 0x1AE942F5,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bl_16.2j",
                size: 0x20000,
                crc32: 0xFADCAFF7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_17.3j",
                size: 0x20000,
                crc32: 0x5F8CAB42,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bl_01.2d",
            size: 0x20000,
            crc32: 0xC2EC2ABB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `blockr1`.
pub static BLOCKR1_DESC: RomSetDesc = RomSetDesc {
    shortname: "blockr1",
    parent: Some("block"),
    bios: None,
    description: "Block Block (World 911106 Joystick)",
    year: "1991",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BLOCKR1_REGIONS,
};

static BLOCKR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ble_05.14f",
                size: 0x8000,
                crc32: 0xC12E7F4C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ble_06.15f",
                size: 0x20000,
                crc32: 0xCDB13D55,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ble_07.16f",
                size: 0x20000,
                crc32: 0x1D114F13,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "bl_08.8h",
                size: 0x20000,
                crc32: 0xAA0F4FF1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_09.9h",
                size: 0x20000,
                crc32: 0x6FA8C186,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_18.8j",
                size: 0x20000,
                crc32: 0xC0ACAFAF,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_19.9j",
                size: 0x20000,
                crc32: 0x1AE942F5,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bl_16.2j",
                size: 0x20000,
                crc32: 0xFADCAFF7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_17.3j",
                size: 0x20000,
                crc32: 0x5F8CAB42,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bl_01.2d",
            size: 0x20000,
            crc32: 0xC2EC2ABB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `blockr2`.
pub static BLOCKR2_DESC: RomSetDesc = RomSetDesc {
    shortname: "blockr2",
    parent: Some("block"),
    bios: None,
    description: "Block Block (World 910910)",
    year: "1991",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BLOCKR2_REGIONS,
};

static BLOCKJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "blj_05.14f",
                size: 0x8000,
                crc32: 0x3B55969A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ble_06.15f",
                size: 0x20000,
                crc32: 0xCDB13D55,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "blj_07.16f",
                size: 0x20000,
                crc32: 0x1723883C,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "bl_08.8h",
                size: 0x20000,
                crc32: 0xAA0F4FF1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_09.9h",
                size: 0x20000,
                crc32: 0x6FA8C186,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_18.8j",
                size: 0x20000,
                crc32: 0xC0ACAFAF,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_19.9j",
                size: 0x20000,
                crc32: 0x1AE942F5,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bl_16.2j",
                size: 0x20000,
                crc32: 0xFADCAFF7,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bl_17.3j",
                size: 0x20000,
                crc32: 0x5F8CAB42,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bl_01.2d",
            size: 0x20000,
            crc32: 0xC2EC2ABB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `blockj`.
pub static BLOCKJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "blockj",
    parent: Some("block"),
    bios: None,
    description: "Block Block (Japan 910910)",
    year: "1991",
    manufacturer: "Capcom",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BLOCKJ_REGIONS,
};

static BLOCKBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0xA0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "m7.l6",
                size: 0x10000,
                crc32: 0x3B576FD9,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m5.l3",
                size: 0x40000,
                crc32: 0x7C988BB7,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m6.l5",
                size: 0x20000,
                crc32: 0x5768D8EB,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x100000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "m12.o10",
                size: 0x20000,
                crc32: 0x963154D9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m13.o14",
                size: 0x20000,
                crc32: 0x069480BB,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m4.j17",
                size: 0x20000,
                crc32: 0x9E3B6F4F,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m3.j20",
                size: 0x20000,
                crc32: 0x629D58FE,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "m11.o7",
                size: 0x10000,
                crc32: 0x255180A5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m10.o5",
                size: 0x10000,
                crc32: 0x3201C088,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m9.o3",
                size: 0x10000,
                crc32: 0x29357FE4,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "m8.o2",
                size: 0x10000,
                crc32: 0xABD665D1,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bl_01.rom",
            size: 0x20000,
            crc32: 0xC2EC2ABB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `blockbl`.
pub static BLOCKBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "blockbl",
    parent: Some("block"),
    bios: None,
    description: "Block Block (bootleg)",
    year: "1991",
    manufacturer: "bootleg",
    driver_id: "mitchell",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BLOCKBL_REGIONS,
};

static EGGHUNT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "prg.bin",
            size: 0x20000,
            crc32: 0xEB647145,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom2.bin",
            size: 0x10000,
            crc32: 0x88A71BC3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom3.bin",
                size: 0x40000,
                crc32: 0x9D51AC49,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom4.bin",
                size: 0x40000,
                crc32: 0x41C63041,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom5.bin",
                size: 0x40000,
                crc32: 0x6F96CB97,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom6.bin",
                size: 0x40000,
                crc32: 0xB5A41D4B,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom7.bin",
                size: 0x20000,
                crc32: 0x1B43FB57,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom8.bin",
                size: 0x20000,
                crc32: 0xF8122D0D,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom9.bin",
                size: 0x20000,
                crc32: 0xDBFA0FFE,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom10.bin",
                size: 0x20000,
                crc32: 0x14F5FC74,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom1.bin",
            size: 0x80000,
            crc32: 0xF03589BC,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `egghunt`.
pub static EGGHUNT_DESC: RomSetDesc = RomSetDesc {
    shortname: "egghunt",
    parent: None,
    bios: None,
    description: "Egg Hunt",
    year: "1995",
    manufacturer: "Invi Image",
    driver_id: "egghunt",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EGGHUNT_REGIONS,
};

static SUPDUCK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5.u16n",
                size: 0x20000,
                crc32: 0x837A559A,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6.u16l",
                size: 0x20000,
                crc32: 0x508E9905,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "4.su6",
            size: 0x8000,
            crc32: 0xD75863EA,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3.cu15",
            size: 0x8000,
            crc32: 0xB1CACCA4,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7.uu29",
                size: 0x20000,
                crc32: 0xF3251B20,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.uu30",
                size: 0x20000,
                crc32: 0x03C60CBD,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.uu31",
                size: 0x20000,
                crc32: 0x9B6D3430,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.uu32",
                size: 0x20000,
                crc32: 0xBEED2616,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "11.ul29",
                size: 0x20000,
                crc32: 0x1B6958A4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "12.ul30",
                size: 0x20000,
                crc32: 0x3E6BD24B,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "13.ul31",
                size: 0x20000,
                crc32: 0xBFF7B7CD,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "14.ul32",
                size: 0x20000,
                crc32: 0x97A7310B,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "spritegen",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "15.u1d",
                size: 0x20000,
                crc32: 0x81BF1F27,
                offset: 0x0,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "16.u2d",
                size: 0x20000,
                crc32: 0x9573D6EC,
                offset: 0x1,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "17.u1c",
                size: 0x20000,
                crc32: 0x21EF14D4,
                offset: 0x2,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "18.u2c",
                size: 0x20000,
                crc32: 0x33DD0674,
                offset: 0x3,
                flags: RomFlags::SKIP_3,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "2.su12",
            size: 0x20000,
            crc32: 0x745D42FB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okibank",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.su13",
            size: 0x80000,
            crc32: 0x7FB1ED42,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `supduck`.
pub static SUPDUCK_DESC: RomSetDesc = RomSetDesc {
    shortname: "supduck",
    parent: None,
    bios: None,
    description: "Super Duck",
    year: "1992",
    manufacturer: "Comad",
    driver_id: "supduck",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.637404580153,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPDUCK_REGIONS,
};

/// All static ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &MGAKUEN_DESC,
    &SET_7TOITSU_DESC,
    &MGAKUEN2_DESC,
    &PKLADIES_DESC,
    &PKLADIESL_DESC,
    &PKLADIESLA_DESC,
    &DOKABEN_DESC,
    &DOKABEN2_DESC,
    &PANG_DESC,
    &BBROS_DESC,
    &POMPINGW_DESC,
    &PANGB_DESC,
    &PANGBOLD_DESC,
    &PANGB2_DESC,
    &CWORLD_DESC,
    &HATENA_DESC,
    &SPANG_DESC,
    &SBBROS_DESC,
    &SPANGJ_DESC,
    &MSTWORLD_DESC,
    &MARUKIN_DESC,
    &MARUKINA_DESC,
    &QTONO1_DESC,
    &QSANGOKU_DESC,
    &BLOCK_DESC,
    &BLOCKR1_DESC,
    &BLOCKR2_DESC,
    &BLOCKJ_DESC,
    &BLOCKBL_DESC,
    &EGGHUNT_DESC,
    &SUPDUCK_DESC,
];
