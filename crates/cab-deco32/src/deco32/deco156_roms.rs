//! ROM sets of `deco156.rs`, from MAME 0.289's `simpl156.cpp` and `hvysmsh.cpp` (BSD-3-Clause, David
//! Haywood, Bryan McPhail).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::deco156::{HVYSMSH_ID, SIMPLE_ID};

const JOEMACR: RomSetDesc = RomSetDesc {
    shortname: "joemacr",
    parent: None,
    bios: None,
    description: "Joe & Mac Returns (World, Master Version 1.1, 1994.05.27)",
    year: "1994",
    manufacturer: "Data East Corporation",
    driver_id: SIMPLE_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JOEMACR_REGIONS,
};

const CHAINREC: RomSetDesc = RomSetDesc {
    shortname: "chainrec",
    description: "Chain Reaction (World, Master Version 2.2, 1995.09.25)",
    year: "1995",
    regions: CHAINREC_REGIONS,
    ..JOEMACR
};

const OSMAN: RomSetDesc = RomSetDesc {
    shortname: "osman",
    description: "Osman (World)",
    year: "1996",
    manufacturer: "Mitchell",
    buttons: 3,
    regions: OSMAN_REGIONS,
    ..JOEMACR
};

const PRTYTIME: RomSetDesc = RomSetDesc {
    shortname: "prtytime",
    description: "Party Time: Gonta the Diver II / Ganbare! Gonta!! 2 (World Release)",
    year: "1995",
    screen: ScreenSpec { orientation: Orientation::Rotate90, ..JOEMACR.screen },
    buttons: 2,
    regions: PRTYTIME_REGIONS,
    ..OSMAN
};

/// The boards' sets.
pub static ROM_SETS: &[RomSetDesc] = &[
    JOEMACR,
    RomSetDesc {
        shortname: "joemacra",
        parent: Some("joemacr"),
        description: "Joe & Mac Returns (World, Master Version 1.0, 1994.05.19)",
        regions: JOEMACRA_REGIONS,
        ..JOEMACR
    },
    CHAINREC,
    RomSetDesc {
        shortname: "magdrop",
        parent: Some("chainrec"),
        description: "Magical Drop (Japan, Master Version 1.5, 1995.06.21)",
        regions: MAGDROP_REGIONS,
        ..CHAINREC
    },
    RomSetDesc {
        shortname: "magdropp",
        parent: Some("chainrec"),
        description: "Magical Drop Plus 1 (Japan, Master Version 2.1, 1995.09.12)",
        regions: MAGDROPP_REGIONS,
        ..CHAINREC
    },
    RomSetDesc {
        shortname: "charlien",
        description: "Charlie Ninja",
        year: "1995",
        buttons: 2,
        regions: CHARLIEN_REGIONS,
        ..OSMAN
    },
    PRTYTIME,
    RomSetDesc {
        shortname: "gangonta",
        parent: Some("prtytime"),
        description: "Ganbare! Gonta!! 2 / Party Time: Gonta the Diver II (Japan Release)",
        regions: GANGONTA_REGIONS,
        ..PRTYTIME
    },
    OSMAN,
    RomSetDesc {
        shortname: "candance",
        parent: Some("osman"),
        description: "Cannon Dancer (Japan)",
        manufacturer: "Mitchell (Atlus license)",
        regions: CANDANCE_REGIONS,
        ..OSMAN
    },
    RomSetDesc {
        shortname: "hvysmsh",
        description: "Heavy Smash (Europe version -2, 1993/06/30)",
        year: "1993",
        driver_id: HVYSMSH_ID,
        buttons: 2,
        regions: HVYSMSH_REGIONS,
        ..JOEMACR
    },
    RomSetDesc {
        shortname: "wcvol95",
        description: "World Cup Volleyball '95 (Asia Ver. 1.0)",
        year: "1995",
        driver_id: HVYSMSH_ID,
        buttons: 3,
        regions: WCVOL95_REGIONS,
        ..JOEMACR
    },
];

static JOEMACR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "05.u29",
            size: 0x80000,
            crc32: 0x74e9_a158,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "01.u8l",
                size: 0x80000,
                crc32: 0x4da4_a2c1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "02.u8h",
                size: 0x80000,
                crc32: 0x642c_08db,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbn01",
                size: 0x80000,
                crc32: 0xa3a3_7353,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbn02",
                size: 0x80000,
                crc32: 0xaa22_30c5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbn04",
            size: 0x40000,
            crc32: 0xdcbd_4771,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbn03",
            size: 0x200000,
            crc32: 0x70b7_1a2a,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static JOEMACRA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mw00",
            size: 0x80000,
            crc32: 0xe1b7_8f40,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbn00",
            size: 0x100000,
            crc32: 0x11b2_dac7,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbn01",
                size: 0x80000,
                crc32: 0xa3a3_7353,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbn02",
                size: 0x80000,
                crc32: 0xaa22_30c5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbn04",
            size: 0x40000,
            crc32: 0xdcbd_4771,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbn03",
            size: 0x200000,
            crc32: 0x70b7_1a2a,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static CHAINREC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "e1",
            size: 0x80000,
            crc32: 0x8a83_40ef,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-00",
            size: 0x100000,
            crc32: 0x646b_03ec,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "u3",
                size: 0x80000,
                crc32: 0x9265_9721,
                offset: 0x0,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "u4",
                size: 0x80000,
                crc32: 0xe304_eb32,
                offset: 0x1,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "u5",
                size: 0x80000,
                crc32: 0x1b6f_01ea,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "u6",
                size: 0x80000,
                crc32: 0x531a_56f2,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-04",
            size: 0x40000,
            crc32: 0x86ee_6ade,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-03",
            size: 0x100000,
            crc32: 0xda2e_bba0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "eeprom-chainrec.bin",
            size: 0x80,
            crc32: 0xb6da_3fbf,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static MAGDROP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "re00-2.e1",
            size: 0x80000,
            crc32: 0x7138_f10f,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-00",
            size: 0x100000,
            crc32: 0x646b_03ec,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcc-01.a13",
                size: 0x100000,
                crc32: 0x13d8_8745,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcc-02.a14",
                size: 0x100000,
                crc32: 0xd0f9_7126,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-04",
            size: 0x40000,
            crc32: 0x86ee_6ade,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-03",
            size: 0x100000,
            crc32: 0xda2e_bba0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "93c45.2h",
            size: 0x80,
            crc32: 0x16ce_8d2d,
            offset: 0x0,
            flags: RomFlags::SWAP_16,
        }],
    },
];

static MAGDROPP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "rz00-1.e1",
            size: 0x80000,
            crc32: 0x28ca_f639,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-00",
            size: 0x100000,
            crc32: 0x646b_03ec,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcc-01.a13",
                size: 0x100000,
                crc32: 0x13d8_8745,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcc-02.a14",
                size: 0x100000,
                crc32: 0xd0f9_7126,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-04",
            size: 0x40000,
            crc32: 0x86ee_6ade,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcc-03",
            size: 0x100000,
            crc32: 0xda2e_bba0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "eeprom.2h",
            size: 0x80,
            crc32: 0xd13d_9edd,
            offset: 0x0,
            flags: RomFlags::SWAP_16,
        }],
    },
];

static CHARLIEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "nd00-1.1e",
            size: 0x80000,
            crc32: 0xf18f_4b23,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbr-00.9a",
            size: 0x200000,
            crc32: 0xecf2_c7f0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbr-01.14a",
                size: 0x100000,
                crc32: 0x46c9_0215,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbr-03.14h",
                size: 0x100000,
                crc32: 0xc448_a68a,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "nd01-0.13h",
            size: 0x40000,
            crc32: 0x635a_100a,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbr-02.12f",
            size: 0x100000,
            crc32: 0x4f67_d333,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static PRTYTIME_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "pz_00-0.1e",
            size: 0x80000,
            crc32: 0xec71_5c87,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcb-00.9a",
            size: 0x200000,
            crc32: 0xc48a_4f2b,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcb-01.13a",
                size: 0x200000,
                crc32: 0x06f4_0a57,
                offset: 0x600000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcb-02.14a",
                size: 0x200000,
                crc32: 0x423c_fb38,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcb-03.14d",
                size: 0x200000,
                crc32: 0x0aef_73af,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcb-05.14h",
                size: 0x200000,
                crc32: 0x8154_0cfb,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "pz_01-0.13h",
            size: 0x40000,
            crc32: 0x8925_bce2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcb-04.12f",
            size: 0x200000,
            crc32: 0xe23d_3590,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "eeprom-prtytime.bin",
            size: 0x80,
            crc32: 0x1057_00da,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static GANGONTA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "rd_00-0.1e",
            size: 0x80000,
            crc32: 0xf80f_43bb,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcb-00.9a",
            size: 0x200000,
            crc32: 0xc48a_4f2b,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcb-01.13a",
                size: 0x200000,
                crc32: 0x06f4_0a57,
                offset: 0x600000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcb-02.14a",
                size: 0x200000,
                crc32: 0x423c_fb38,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcb-03.14d",
                size: 0x200000,
                crc32: 0x0aef_73af,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcb-05.14h",
                size: 0x200000,
                crc32: 0x8154_0cfb,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "rd_01-0.13h",
            size: 0x40000,
            crc32: 0x70fd_18c6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcb-04.12f",
            size: 0x200000,
            crc32: 0xe23d_3590,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "eeprom-gangonta.bin",
            size: 0x80,
            crc32: 0x27ba_60a5,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static OSMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "sa00-0.1e",
            size: 0x80000,
            crc32: 0xec6b_3257,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcf-00.9a",
            size: 0x200000,
            crc32: 0x2477_12dc,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcf-01.13a",
                size: 0x200000,
                crc32: 0x8388_1e25,
                offset: 0x600000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcf-02.14a",
                size: 0x200000,
                crc32: 0x2125_1b33,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcf-03.14d",
                size: 0x200000,
                crc32: 0xfaf1_d51d,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcf-04.14h",
                size: 0x200000,
                crc32: 0x4fa5_5577,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "sa01-0.13h",
            size: 0x40000,
            crc32: 0xcea8_368e,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcf-05.12f",
            size: 0x200000,
            crc32: 0xf007_d376,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "eeprom-osman.bin",
            size: 0x80,
            crc32: 0x5095_52b2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static CANDANCE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "sa00-0.1e",
            size: 0x80000,
            crc32: 0xec6b_3257,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcf-00.9a",
            size: 0x200000,
            crc32: 0x2477_12dc,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mcf-01.13a",
                size: 0x200000,
                crc32: 0x8388_1e25,
                offset: 0x600000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcf-02.14a",
                size: 0x200000,
                crc32: 0x2125_1b33,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcf-03.14d",
                size: 0x200000,
                crc32: 0xfaf1_d51d,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mcf-04.14h",
                size: 0x200000,
                crc32: 0x4fa5_5577,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "okisfx",
        total_size: 0x40000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "sa01-0.13h",
            size: 0x40000,
            crc32: 0xcea8_368e,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "okimusic",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mcf-05.12f",
            size: 0x200000,
            crc32: 0xf007_d376,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x80,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "eeprom-candance.bin",
            size: 0x80,
            crc32: 0x0a0a_8f6b,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static HVYSMSH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "lt00-2.2j",
                size: 0x80000,
                crc32: 0xf6e1_0fc0,
                offset: 0x2,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
            RomEntry {
                name: "lt01-2.3j",
                size: 0x80000,
                crc32: 0xce2a_75e2,
                offset: 0x0,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
        ],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbg-00.9a",
            size: 0x200000,
            crc32: 0x7d94_eb16,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x800000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbg-01.10a",
                size: 0x200000,
                crc32: 0xbcd7_fb29,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbg-02.11a",
                size: 0x200000,
                crc32: 0x0cc1_6440,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbg-03.10k",
            size: 0x80000,
            crc32: 0x4b80_9420,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbg-04.11k",
            size: 0x200000,
            crc32: 0x2281_c758,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static WCVOL95_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "pw00-0.2f",
                size: 0x80000,
                crc32: 0x8676_5209,
                offset: 0x2,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
            RomEntry {
                name: "pw01-0.4f",
                size: 0x80000,
                crc32: 0x3a0e_e861,
                offset: 0x0,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
        ],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbx-00.9a",
            size: 0x80000,
            crc32: 0xa0b2_4204,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbx-01.12a",
                size: 0x100000,
                crc32: 0x73de_b3f1,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbx-02.13a",
                size: 0x100000,
                crc32: 0x3204_d324,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x200000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbx-03.13j",
            size: 0x200000,
            crc32: 0x0616_32bc,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];
