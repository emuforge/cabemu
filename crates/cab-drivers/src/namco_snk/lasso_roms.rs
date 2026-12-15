//! Static ROM set manifests for SNK / Jaleco Lasso (`lasso`) games and clones.
//!
//! Covers all 4 hardware variants and 7 sets (`lasso`, `chameleo`, `wwjgtin`,
//! `photof`, `pinbo`, `pinboa`, and `pinbos`), extracted from audited MAME
//! `mame0289` (`src/mame/snk/lasso.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const LASSO_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 61.0, orientation: Orientation::Rotate90 };

const CHAMELEO_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 59.0, orientation: Orientation::Horizontal };

const PINBO_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 59.0, orientation: Orientation::Rotate90 };

static LASSO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "wm3",
                size: 0x2000,
                crc32: 0xF93ADDD6,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "wm4",
                size: 0x2000,
                crc32: 0x77719859,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "wmc",
                size: 0x1000,
                crc32: 0x8B4EB242,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "wmb",
                size: 0x1000,
                crc32: 0x4658BCB9,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "wma",
                size: 0x1000,
                crc32: 0x2E7DE3E9,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "blitter",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "wm5",
            size: 0x1000,
            crc32: 0x7DC3FF07,
            offset: 0x8000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "wm1",
                size: 0x2000,
                crc32: 0x7DB77256,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "wm2",
                size: 0x2000,
                crc32: 0x9E7D0B6F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x40,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "82s123.69",
                size: 0x20,
                crc32: 0x1EABB04D,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "82s123.70",
                size: 0x20,
                crc32: 0x09060F8C,
                offset: 0x0020,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static CHAMELEO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "chamel4.bin",
                size: 0x2000,
                crc32: 0x97379C47,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chamel5.bin",
                size: 0x2000,
                crc32: 0x0A2CADFD,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chamel6.bin",
                size: 0x2000,
                crc32: 0xB023C354,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chamel7.bin",
                size: 0x2000,
                crc32: 0xA5A03375,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "chamel3.bin",
                size: 0x1000,
                crc32: 0x52EAB9EC,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chamel2.bin",
                size: 0x1000,
                crc32: 0x81DCC49C,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chamel1.bin",
                size: 0x1000,
                crc32: 0x96031D3B,
                offset: 0x7000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "chamel8.bin",
                size: 0x2000,
                crc32: 0xDC67916B,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chamel9.bin",
                size: 0x2000,
                crc32: 0x6B559BF1,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x40,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "chambprm.bin",
                size: 0x20,
                crc32: 0xE3AD76DF,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "chamaprm.bin",
                size: 0x20,
                crc32: 0xC7063B54,
                offset: 0x0020,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static WWJGTIN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic2.6",
                size: 0x4000,
                crc32: 0x744BA45B,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic5.5",
                size: 0x4000,
                crc32: 0xAF751614,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic59.9",
            size: 0x4000,
            crc32: 0x2ECB4D98,
            offset: 0x4000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic81.7",
                size: 0x4000,
                crc32: 0xA27F1A63,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic82.8",
                size: 0x4000,
                crc32: 0xEA2862B3,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic47.3",
                size: 0x2000,
                crc32: 0x40594C59,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic46.4",
                size: 0x2000,
                crc32: 0xD1921348,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic48.2",
                size: 0x2000,
                crc32: 0xA4A7DF77,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic49.1",
                size: 0x2000,
                crc32: 0xE480FBBA,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x40,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.bpr",
                size: 0x20,
                crc32: 0x79ADDA5D,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "1.bpr",
                size: 0x20,
                crc32: 0xC1A93CC8,
                offset: 0x0020,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static PHOTOF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic2.bin",
                size: 0x4000,
                crc32: 0x4D960B54,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic6.bin",
                size: 0x4000,
                crc32: 0xA4AD21DC,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic59.bin",
            size: 0x4000,
            crc32: 0x2ECB4D98,
            offset: 0x4000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic81.bin",
                size: 0x4000,
                crc32: 0x0F170253,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic82.bin",
                size: 0x4000,
                crc32: 0xC4CADEE9,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "3-ic47.bin",
                size: 0x2000,
                crc32: 0x40594C59,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4-ic46.bin",
                size: 0x2000,
                crc32: 0xD1921348,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2-ic48.bin",
                size: 0x2000,
                crc32: 0xA4A7DF77,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "1-ic49.bin",
                size: 0x2000,
                crc32: 0xE480FBBA,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x40,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.bpr",
                size: 0x20,
                crc32: 0x79ADDA5D,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "1.bpr",
                size: 0x20,
                crc32: 0xC1A93CC8,
                offset: 0x0020,
                flags: RomFlags::NONE,
            },
        ],
    },
];

const PINBO_PROMS_REGION: RomRegionDesc = RomRegionDesc {
    name: "proms",
    total_size: 0x300,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "red.l10",
            size: 0x100,
            crc32: 0xE6C9BA52,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "green.k10",
            size: 0x100,
            crc32: 0x1BF2D335,
            offset: 0x0100,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "blue.n10",
            size: 0x100,
            crc32: 0xE41250AD,
            offset: 0x0200,
            flags: RomFlags::NONE,
        },
    ],
};

static PINBO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom2.b7",
                size: 0x2000,
                crc32: 0x9A185338,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom3.e7",
                size: 0x2000,
                crc32: 0x1CD1B3BD,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom4.h7",
                size: 0x2000,
                crc32: 0xBA043FA7,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom5.j7",
                size: 0x2000,
                crc32: 0xE71046C4,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom1.s8",
            size: 0x2000,
            crc32: 0xCA45A1BE,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom6.a1",
                size: 0x4000,
                crc32: 0x74FE8E98,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom8.c1",
                size: 0x4000,
                crc32: 0x5A800FE7,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom7.d1",
                size: 0x4000,
                crc32: 0x327A3C21,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    PINBO_PROMS_REGION,
];

static PINBOA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom2.b7",
                size: 0x2000,
                crc32: 0x9A185338,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.bin",
                size: 0x2000,
                crc32: 0xF80B204C,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.bin",
                size: 0x2000,
                crc32: 0xC57FE503,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.bin",
                size: 0x2000,
                crc32: 0xD632B598,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "8.bin",
            size: 0x2000,
            crc32: 0x32D1DF14,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom6.a1",
                size: 0x4000,
                crc32: 0x74FE8E98,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom8.c1",
                size: 0x4000,
                crc32: 0x5A800FE7,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.bin",
                size: 0x4000,
                crc32: 0x33CAC92E,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    PINBO_PROMS_REGION,
];

static PINBOS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b4.bin",
                size: 0x2000,
                crc32: 0xD9452D4F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b5.bin",
                size: 0x2000,
                crc32: 0xF80B204C,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b6.bin",
                size: 0x2000,
                crc32: 0xAE967D83,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b7.bin",
                size: 0x2000,
                crc32: 0x7A584B4E,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b8.bin",
            size: 0x2000,
            crc32: 0x32D1DF14,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rom6.a1",
                size: 0x4000,
                crc32: 0x74FE8E98,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom8.c1",
                size: 0x4000,
                crc32: 0x5A800FE7,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rom7.d1",
                size: 0x4000,
                crc32: 0x327A3C21,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    PINBO_PROMS_REGION,
];

/// Lasso (SNK, 1982) parent set.
static LASSO: RomSetDesc = RomSetDesc {
    shortname: "lasso",
    parent: None,
    bios: None,
    description: "Lasso",
    year: "1982",
    manufacturer: "SNK",
    driver_id: "lasso",
    screen: LASSO_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LASSO_REGIONS,
};

/// Chameleon (Jaleco, 1983) parent set.
static CHAMELEO: RomSetDesc = RomSetDesc {
    shortname: "chameleo",
    parent: None,
    bios: None,
    description: "Chameleon",
    year: "1983",
    manufacturer: "Jaleco",
    driver_id: "lasso",
    screen: CHAMELEO_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: CHAMELEO_REGIONS,
};

/// Wai Wai Jockey Gate-In! (Jaleco / Casio, 1984) parent set.
static WWJGTIN: RomSetDesc = RomSetDesc {
    shortname: "wwjgtin",
    parent: None,
    bios: None,
    description: "Wai Wai Jockey Gate-In!",
    year: "1984",
    manufacturer: "Jaleco / Casio",
    driver_id: "lasso",
    screen: CHAMELEO_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WWJGTIN_REGIONS,
};

/// Photo Finish (bootleg?) clone of Wai Wai Jockey Gate-In!.
static PHOTOF: RomSetDesc = RomSetDesc {
    shortname: "photof",
    parent: Some("wwjgtin"),
    bios: None,
    description: "Photo Finish (bootleg?)",
    year: "1991",
    manufacturer: "Jaleco / Casio",
    driver_id: "lasso",
    screen: CHAMELEO_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PHOTOF_REGIONS,
};

/// Pinbo (set 1) parent set.
static PINBO: RomSetDesc = RomSetDesc {
    shortname: "pinbo",
    parent: None,
    bios: None,
    description: "Pinbo (set 1)",
    year: "1984",
    manufacturer: "Jaleco",
    driver_id: "lasso",
    screen: PINBO_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PINBO_REGIONS,
};

/// Pinbo (set 2) clone set.
static PINBOA: RomSetDesc = RomSetDesc {
    shortname: "pinboa",
    parent: Some("pinbo"),
    bios: None,
    description: "Pinbo (set 2)",
    year: "1984",
    manufacturer: "Jaleco",
    driver_id: "lasso",
    screen: PINBO_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PINBOA_REGIONS,
};

/// Pinbo (bootleg) clone set.
static PINBOS: RomSetDesc = RomSetDesc {
    shortname: "pinbos",
    parent: Some("pinbo"),
    bios: None,
    description: "Pinbo (bootleg)",
    year: "1985",
    manufacturer: "bootleg (Strike)",
    driver_id: "lasso",
    screen: PINBO_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PINBOS_REGIONS,
};

/// All parent and clone ROM set manifests for Lasso hardware (7 sets: 4 parents + 3 clones).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&LASSO, &CHAMELEO, &WWJGTIN, &PHOTOF, &PINBO, &PINBOA, &PINBOS];
