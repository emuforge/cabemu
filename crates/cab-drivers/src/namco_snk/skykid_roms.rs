//! Static ROM set manifests for Namco Sky Kid / Dragon Buster (`skykid`) games and clones.
//!
//! Extracted from audited MAME `mame0289` (`src/mame/namco/skykid.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static DRGNBSTR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "db1_2b.6c",
                size: 0x4000,
                crc32: 0x0F11CD17,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db1_1.6b",
                size: 0x4000,
                crc32: 0x1C7C1821,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db1_3.6d",
                size: 0x4000,
                crc32: 0x6DA169AE,
                offset: 0x10000,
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
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "db1_4.3c",
            size: 0x2000,
            crc32: 0x8A0B1FC1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "db1_6.6l",
            size: 0x2000,
            crc32: 0xC080B66C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "db1_5.7e",
            size: 0x2000,
            crc32: 0x28129AED,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "db1_8.10n",
                size: 0x4000,
                crc32: 0x11942C61,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db1_7.10m",
                size: 0x4000,
                crc32: 0xCC130FE2,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "",
                size: 0x4000,
                crc32: 0x00000000,
                offset: 0xC000,
                flags: RomFlags::FILL,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x700,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "db1-1.2n",
                size: 0x100,
                crc32: 0x3F8CCE97,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db1-2.2p",
                size: 0x100,
                crc32: 0xAFE32436,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db1-3.2r",
                size: 0x100,
                crc32: 0xC95FF576,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db1-4.5n",
                size: 0x200,
                crc32: 0xB2180C21,
                offset: 0x300,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "db1-5.6n",
                size: 0x200,
                crc32: 0x5E2B3F74,
                offset: 0x500,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `drgnbstr`.
pub static DRGNBSTR_DESC: RomSetDesc = RomSetDesc {
    shortname: "drgnbstr",
    parent: None,
    bios: None,
    description: "Dragon Buster",
    year: "1984",
    manufacturer: "Namco",
    driver_id: "skykid",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DRGNBSTR_REGIONS,
};

static SKYKID_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk2_2.6c",
                size: 0x4000,
                crc32: 0xEA8A5822,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-1c.6b",
                size: 0x4000,
                crc32: 0x7ABE6C6C,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_3.6d",
                size: 0x4000,
                crc32: 0x314B8765,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cus63-63a1.mcu",
            size: 0x1000,
            crc32: 0x6EF08FB3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcusub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk2_4.3c",
            size: 0x2000,
            crc32: 0xA460D0E0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_6.6l",
            size: 0x2000,
            crc32: 0x58B731B9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_5.7e",
            size: 0x2000,
            crc32: 0xC33A498E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1_8.10n",
                size: 0x4000,
                crc32: 0x44BB7375,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_7.10m",
                size: 0x4000,
                crc32: 0x3454671D,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "",
                size: 0x4000,
                crc32: 0x00000000,
                offset: 0xC000,
                flags: RomFlags::FILL,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x700,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1-1.2n",
                size: 0x100,
                crc32: 0x0218E726,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-2.2p",
                size: 0x100,
                crc32: 0xFC0D5B85,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-3.2r",
                size: 0x100,
                crc32: 0xD06B620B,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-4.5n",
                size: 0x200,
                crc32: 0xC697AC72,
                offset: 0x300,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-5.6n",
                size: 0x200,
                crc32: 0x161514A4,
                offset: 0x500,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `skykid`.
pub static SKYKID_DESC: RomSetDesc = RomSetDesc {
    shortname: "skykid",
    parent: None,
    bios: None,
    description: "Sky Kid (new version)",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "skykid",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate180,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYKID_REGIONS,
};

static SKYKIDO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk2_2.6c",
                size: 0x4000,
                crc32: 0xEA8A5822,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_1.6b",
                size: 0x4000,
                crc32: 0x070A49D4,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_3.6d",
                size: 0x4000,
                crc32: 0x314B8765,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cus63-63a1.mcu",
            size: 0x1000,
            crc32: 0x6EF08FB3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcusub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk2_4.3c",
            size: 0x2000,
            crc32: 0xA460D0E0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_6.6l",
            size: 0x2000,
            crc32: 0x58B731B9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_5.7e",
            size: 0x2000,
            crc32: 0xC33A498E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1_8.10n",
                size: 0x4000,
                crc32: 0x44BB7375,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_7.10m",
                size: 0x4000,
                crc32: 0x3454671D,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "",
                size: 0x4000,
                crc32: 0x00000000,
                offset: 0xC000,
                flags: RomFlags::FILL,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x700,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1-1.2n",
                size: 0x100,
                crc32: 0x0218E726,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-2.2p",
                size: 0x100,
                crc32: 0xFC0D5B85,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-3.2r",
                size: 0x100,
                crc32: 0xD06B620B,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-4.5n",
                size: 0x200,
                crc32: 0xC697AC72,
                offset: 0x300,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-5.6n",
                size: 0x200,
                crc32: 0x161514A4,
                offset: 0x500,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `skykido`.
pub static SKYKIDO_DESC: RomSetDesc = RomSetDesc {
    shortname: "skykido",
    parent: Some("skykid"),
    bios: None,
    description: "Sky Kid (old version)",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "skykid",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate180,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYKIDO_REGIONS,
};

static SKYKIDD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1_2.6c",
                size: 0x4000,
                crc32: 0x8370671A,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_1.6b",
                size: 0x4000,
                crc32: 0x070A49D4,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_3.6d",
                size: 0x4000,
                crc32: 0x314B8765,
                offset: 0x10000,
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
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_4.3c",
            size: 0x2000,
            crc32: 0x887137CC,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_6.6l",
            size: 0x2000,
            crc32: 0x58B731B9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_5.7e",
            size: 0x2000,
            crc32: 0xC33A498E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1_8.10n",
                size: 0x4000,
                crc32: 0x44BB7375,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_7.10m",
                size: 0x4000,
                crc32: 0x3454671D,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "",
                size: 0x4000,
                crc32: 0x00000000,
                offset: 0xC000,
                flags: RomFlags::FILL,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x700,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1-1.2n",
                size: 0x100,
                crc32: 0x0218E726,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-2.2p",
                size: 0x100,
                crc32: 0xFC0D5B85,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-3.2r",
                size: 0x100,
                crc32: 0xD06B620B,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-4.5n",
                size: 0x200,
                crc32: 0xC697AC72,
                offset: 0x300,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-5.6n",
                size: 0x200,
                crc32: 0x161514A4,
                offset: 0x500,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `skykidd`.
pub static SKYKIDD_DESC: RomSetDesc = RomSetDesc {
    shortname: "skykidd",
    parent: Some("skykid"),
    bios: None,
    description: "Sky Kid (CUS60 version)",
    year: "1985",
    manufacturer: "Namco",
    driver_id: "skykid",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate180,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYKIDD_REGIONS,
};

static SKYKIDS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk2a.6c",
                size: 0x4000,
                crc32: 0x68492672,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1a.6b",
                size: 0x4000,
                crc32: 0xE16ABE25,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_3.6d",
                size: 0x4000,
                crc32: 0x314B8765,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "cus63-63a1.mcu",
            size: 0x1000,
            crc32: 0x6EF08FB3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcusub",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk2_4.3c",
            size: 0x2000,
            crc32: 0xA460D0E0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_6.6l",
            size: 0x2000,
            crc32: 0x58B731B9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sk1_5.7e",
            size: 0x2000,
            crc32: 0xC33A498E,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1_8.10n",
                size: 0x4000,
                crc32: 0x44BB7375,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1_7.10m",
                size: 0x4000,
                crc32: 0x3454671D,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "",
                size: 0x4000,
                crc32: 0x00000000,
                offset: 0xC000,
                flags: RomFlags::FILL,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x700,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sk1-1.2n",
                size: 0x100,
                crc32: 0x0218E726,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-2.2p",
                size: 0x100,
                crc32: 0xFC0D5B85,
                offset: 0x100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-3.2r",
                size: 0x100,
                crc32: 0xD06B620B,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-4.5n",
                size: 0x200,
                crc32: 0xC697AC72,
                offset: 0x300,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sk1-5.6n",
                size: 0x200,
                crc32: 0x161514A4,
                offset: 0x500,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `skykids`.
pub static SKYKIDS_DESC: RomSetDesc = RomSetDesc {
    shortname: "skykids",
    parent: Some("skykid"),
    bios: None,
    description: "Sky Kid (Sipem)",
    year: "1985",
    manufacturer: "Namco (Sipem license)",
    driver_id: "skykid",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.60606060606061,
        orientation: Orientation::Rotate180,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SKYKIDS_REGIONS,
};

/// All static ROM set manifests for `skykid`.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&DRGNBSTR_DESC, &SKYKID_DESC, &SKYKIDO_DESC, &SKYKIDD_DESC, &SKYKIDS_DESC];
