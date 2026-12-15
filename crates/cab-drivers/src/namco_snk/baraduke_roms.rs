//! Static ROM set manifests for Namco Baraduke / Alien Sector / Metro-Cross (`baraduke`) games and clones.
//!
//! Extracted from audited MAME `mame0289` (`src/mame/namco/baraduke.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static METROCRS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc1-3.9c",
                size: 0x2000,
                crc32: 0x3390B33C,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-1.9a",
                size: 0x4000,
                crc32: 0x10B0977E,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-2.9b",
                size: 0x4000,
                crc32: 0x5C846F35,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cus60-60a1.mcu",
            size: 0x1000,
            crc32: 0x076EA82A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcusub",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mc1-4.3b",
            size: 0x2000,
            crc32: 0x9C88F898,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mc1-5.3j",
            size: 0x2000,
            crc32: 0x9B5EA33A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "mc1-7.4p",
                size: 0x4000,
                crc32: 0xC9DFA003,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-6.4n",
                size: 0x4000,
                crc32: 0x9686DC3C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "",
                size: 0x4000,
                crc32: 0x00000000,
                offset: 0x8000,
                flags: RomFlags::FILL,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc1-8.8k",
                size: 0x4000,
                crc32: 0x265B31FA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-9.8l",
                size: 0x4000,
                crc32: 0x541EC029,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc1-1.1n",
                size: 0x800,
                crc32: 0x32A78A8B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-2.2m",
                size: 0x800,
                crc32: 0x6F4DCA7B,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `metrocrs`.
pub static METROCRS_DESC: RomSetDesc = RomSetDesc {
    shortname: "metrocrs",
    parent: None,
    bios: None,
    description: "Metro-Cross (set 1)",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "baraduke",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: METROCRS_REGIONS,
};

static METROCRSA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc2-3.9b",
                size: 0x2000,
                crc32: 0xFFE08075,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc2-1.9a",
                size: 0x4000,
                crc32: 0x05A239EA,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc2-2.9a",
                size: 0x4000,
                crc32: 0xDB9B0E6D,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cus60-60a1.mcu",
            size: 0x1000,
            crc32: 0x076EA82A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcusub",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mc1-4.3b",
            size: 0x2000,
            crc32: 0x9C88F898,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mc1-5.3j",
            size: 0x2000,
            crc32: 0x9B5EA33A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "mc1-7.4p",
                size: 0x4000,
                crc32: 0xC9DFA003,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-6.4n",
                size: 0x4000,
                crc32: 0x9686DC3C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "",
                size: 0x4000,
                crc32: 0x00000000,
                offset: 0x8000,
                flags: RomFlags::FILL,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc1-8.8k",
                size: 0x4000,
                crc32: 0x265B31FA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-9.8l",
                size: 0x4000,
                crc32: 0x541EC029,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc1-1.1n",
                size: 0x800,
                crc32: 0x32A78A8B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc1-2.2m",
                size: 0x800,
                crc32: 0x6F4DCA7B,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `metrocrsa`.
pub static METROCRSA_DESC: RomSetDesc = RomSetDesc {
    shortname: "metrocrsa",
    parent: Some("metrocrs"),
    bios: None,
    description: "Metro-Cross (set 2)",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "baraduke",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: METROCRSA_REGIONS,
};

static ALIENSEC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd1_3.9c",
                size: 0x2000,
                crc32: 0xEA2EA790,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd2_1.9a",
                size: 0x4000,
                crc32: 0x9A0A9A87,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd2_2.9b",
                size: 0x4000,
                crc32: 0x383E5458,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cus60-60a1.mcu",
            size: 0x1000,
            crc32: 0x076EA82A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcusub",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bd1_4.3b",
            size: 0x4000,
            crc32: 0xABDA0FE7,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bd1_5.3j",
            size: 0x2000,
            crc32: 0x706B7FEE,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd2_8.4p",
                size: 0x4000,
                crc32: 0x432BD7D9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_7.4n",
                size: 0x4000,
                crc32: 0x0D7EBEC9,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd2_6.4m",
                size: 0x4000,
                crc32: 0xF4C1DF60,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd1_9.8k",
                size: 0x4000,
                crc32: 0x87A29ACC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_10.8l",
                size: 0x4000,
                crc32: 0x72B6D20C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_11.8m",
                size: 0x4000,
                crc32: 0x3076AF9C,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_12.8n",
                size: 0x4000,
                crc32: 0x8B4C09A3,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd1-1.1n",
                size: 0x800,
                crc32: 0x0D78EBC6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1-2.2m",
                size: 0x800,
                crc32: 0x03F7241F,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `aliensec`.
pub static ALIENSEC_DESC: RomSetDesc = RomSetDesc {
    shortname: "aliensec",
    parent: None,
    bios: None,
    description: "Alien Sector",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "baraduke",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ALIENSEC_REGIONS,
};

static BARADUKE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd1_3.9c",
                size: 0x2000,
                crc32: 0xEA2EA790,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_1.9a",
                size: 0x4000,
                crc32: 0x4E9F2BDC,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_2.9b",
                size: 0x4000,
                crc32: 0x40617FCD,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cus60-60a1.mcu",
            size: 0x1000,
            crc32: 0x076EA82A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcusub",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bd1_4b.3b",
            size: 0x4000,
            crc32: 0xA47ECD32,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bd1_5.3j",
            size: 0x2000,
            crc32: 0x706B7FEE,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd1_8.4p",
                size: 0x4000,
                crc32: 0xB0BB0710,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_7.4n",
                size: 0x4000,
                crc32: 0x0D7EBEC9,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_6.4m",
                size: 0x4000,
                crc32: 0xE5DA0896,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd1_9.8k",
                size: 0x4000,
                crc32: 0x87A29ACC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_10.8l",
                size: 0x4000,
                crc32: 0x72B6D20C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_11.8m",
                size: 0x4000,
                crc32: 0x3076AF9C,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1_12.8n",
                size: 0x4000,
                crc32: 0x8B4C09A3,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bd1-1.1n",
                size: 0x800,
                crc32: 0x0D78EBC6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bd1-2.2m",
                size: 0x800,
                crc32: 0x03F7241F,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `baraduke`.
pub static BARADUKE_DESC: RomSetDesc = RomSetDesc {
    shortname: "baraduke",
    parent: Some("aliensec"),
    bios: None,
    description: "Baraduke",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "baraduke",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BARADUKE_REGIONS,
};

/// All static ROM set manifests for `baraduke`.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&METROCRS_DESC, &METROCRSA_DESC, &ALIENSEC_DESC, &BARADUKE_DESC];
