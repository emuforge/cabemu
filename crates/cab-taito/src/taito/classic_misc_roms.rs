//! Static ROM set manifests for Taito Roundup (`taito_roundup`), Samurai (`tsamurai`), Super Qix (`superqix`), and Legend of Kage (`lkage`).
//!
//! Extracted from audited MAME `mame0289` BSD-3-Clause source files.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static ROUNDUP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "roundup.u38",
                size: 0x1000,
                crc32: 0xD62C3B7A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u39",
                size: 0x1000,
                crc32: 0x37BF554B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u40",
                size: 0x1000,
                crc32: 0x5109D0C5,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u41",
                size: 0x1000,
                crc32: 0x1C5ED660,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u33",
                size: 0x1000,
                crc32: 0x2FA711F3,
                offset: 0x4000,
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
                name: "roundup.u30",
                size: 0x800,
                crc32: 0x1B18FAEE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u31",
                size: 0x800,
                crc32: 0x76CF4394,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "roundup.u9",
                size: 0x800,
                crc32: 0x394676A2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u10",
                size: 0x800,
                crc32: 0xA38D708D,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "roundup.clr",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `roundup`.
pub static ROUNDUP_DESC: RomSetDesc = RomSetDesc {
    shortname: "roundup",
    parent: None,
    bios: None,
    description: "Round-Up",
    year: "1981",
    manufacturer: "Taito (Amenip/Centuri license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROUNDUP_REGIONS,
};

static FITTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic38.bin",
                size: 0x1000,
                crc32: 0x6BF6CCA4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u39",
                size: 0x1000,
                crc32: 0x37BF554B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic40.bin",
                size: 0x1000,
                crc32: 0x572E2157,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u41",
                size: 0x1000,
                crc32: 0x1C5ED660,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic33.bin",
                size: 0x1000,
                crc32: 0xAB47C6C2,
                offset: 0x4000,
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
                name: "ic30.bin",
                size: 0x800,
                crc32: 0x4055B5CA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic31.bin",
                size: 0x800,
                crc32: 0xC9D8C1CC,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic9.bin",
                size: 0x800,
                crc32: 0xA6799A37,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic8.bin",
                size: 0x800,
                crc32: 0xA8256DFE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "roundup.clr",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `fitter`.
pub static FITTER_DESC: RomSetDesc = RomSetDesc {
    shortname: "fitter",
    parent: Some("roundup"),
    bios: None,
    description: "Fitter",
    year: "1981",
    manufacturer: "Taito",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FITTER_REGIONS,
};

static FITTERBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic38.bin",
                size: 0x1000,
                crc32: 0x805C6974,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "roundup.u39",
                size: 0x1000,
                crc32: 0x37BF554B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic40.bin",
                size: 0x1000,
                crc32: 0xC5F7156E,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic41.bin",
                size: 0x1000,
                crc32: 0xA67D5BDA,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic33.bin",
                size: 0x1000,
                crc32: 0x1F3C78EE,
                offset: 0x4000,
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
                name: "ic30.bin",
                size: 0x800,
                crc32: 0x1B18FAEE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic31.bin",
                size: 0x800,
                crc32: 0x76CF4394,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic9.bin",
                size: 0x800,
                crc32: 0x394676A2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic10.bin",
                size: 0x800,
                crc32: 0xA38D708D,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "roundup.clr",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `fitterbl`.
pub static FITTERBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "fitterbl",
    parent: Some("roundup"),
    bios: None,
    description: "Fitter (bootleg of Round-Up)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FITTERBL_REGIONS,
};

static TTFITTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ttfitter.u38",
                size: 0x1000,
                crc32: 0x2CCD60D4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ttfitter.u39",
                size: 0x1000,
                crc32: 0x37BF554B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ttfitter.u40",
                size: 0x1000,
                crc32: 0x572E2157,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ttfitter.u41",
                size: 0x1000,
                crc32: 0x1C5ED660,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ttfitter.u33",
                size: 0x1000,
                crc32: 0xD6FC9D0C,
                offset: 0x4000,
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
                name: "ttfitter.u30",
                size: 0x800,
                crc32: 0x4055B5CA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ttfitter.u31",
                size: 0x800,
                crc32: 0xC9D8C1CC,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ttfitter.u9",
                size: 0x800,
                crc32: 0xA6799A37,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ttfitter.u8",
                size: 0x800,
                crc32: 0xA8256DFE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ttfitter.clr",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `ttfitter`.
pub static TTFITTER_DESC: RomSetDesc = RomSetDesc {
    shortname: "ttfitter",
    parent: Some("roundup"),
    bios: None,
    description: "T.T Fitter (Japan)",
    year: "1981",
    manufacturer: "Taito",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TTFITTER_REGIONS,
};

static THEPIT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pit1.bin",
                size: 0x1000,
                crc32: 0x71AFFECC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit2.bin",
                size: 0x1000,
                crc32: 0x894063CD,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit3.bin",
                size: 0x1000,
                crc32: 0x1B488543,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit4.bin",
                size: 0x1000,
                crc32: 0xE941E848,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit5.bin",
                size: 0x1000,
                crc32: 0xE0643C95,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pit6.bin",
            size: 0x800,
            crc32: 0x1B79DFB6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pit8.bin",
                size: 0x800,
                crc32: 0x69502AFC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit7.bin",
                size: 0x800,
                crc32: 0xD901B353,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `thepit`.
pub static THEPIT_DESC: RomSetDesc = RomSetDesc {
    shortname: "thepit",
    parent: None,
    bios: None,
    description: "The Pit",
    year: "1982",
    manufacturer: "Zilec Electronics",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEPIT_REGIONS,
};

static THEPITU1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "p38b.ic38",
                size: 0x1000,
                crc32: 0x7315E1BC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p39b.ic39",
                size: 0x1000,
                crc32: 0xC9CC30FE,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p40b.ic40",
                size: 0x1000,
                crc32: 0x986738B5,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p41b.ic41",
                size: 0x1000,
                crc32: 0x31CEB0A1,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p33b.ic33",
                size: 0x1000,
                crc32: 0x614EC454,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "p30.ic30",
            size: 0x800,
            crc32: 0x1B79DFB6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "p9.ic9",
                size: 0x800,
                crc32: 0x69502AFC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p8.ic8",
                size: 0x800,
                crc32: 0x2DDD5045,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `thepitu1`.
pub static THEPITU1_DESC: RomSetDesc = RomSetDesc {
    shortname: "thepitu1",
    parent: Some("thepit"),
    bios: None,
    description: "The Pit (US set 1)",
    year: "1982",
    manufacturer: "Zilec Electronics (Centuri license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEPITU1_REGIONS,
};

static THEPITU2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "p38.ic38",
                size: 0x1000,
                crc32: 0x332723E2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p39.ic39",
                size: 0x1000,
                crc32: 0x4FDC11B7,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p40.ic40",
                size: 0x1000,
                crc32: 0xE4327D0E,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p41.ic41",
                size: 0x1000,
                crc32: 0x7D5DF97C,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p33.ic33",
                size: 0x1000,
                crc32: 0x396D9856,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "p30.ic30",
            size: 0x800,
            crc32: 0x1B79DFB6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "p9b.ic9",
                size: 0x800,
                crc32: 0x69502AFC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p8b.ic8",
                size: 0x800,
                crc32: 0x2DDD5045,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `thepitu2`.
pub static THEPITU2_DESC: RomSetDesc = RomSetDesc {
    shortname: "thepitu2",
    parent: Some("thepit"),
    bios: None,
    description: "The Pit (US set 2)",
    year: "1982",
    manufacturer: "Zilec Electronics (Centuri license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEPITU2_REGIONS,
};

static THEPITU3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pi-38.ic38",
                size: 0x1000,
                crc32: 0x71AFFECC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pi-39.ic39",
                size: 0x1000,
                crc32: 0x894063CD,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pi-40.ic40",
                size: 0x1000,
                crc32: 0x1B488543,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pi-41.ic41",
                size: 0x1000,
                crc32: 0xF33AAB67,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pi-33.ic33",
                size: 0x1000,
                crc32: 0x394EF216,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pi-30.ic30",
            size: 0x800,
            crc32: 0x1B79DFB6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pi-9.ic9",
                size: 0x800,
                crc32: 0x69502AFC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pi-8.ic8",
                size: 0x800,
                crc32: 0x2DDD5045,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `thepitu3`.
pub static THEPITU3_DESC: RomSetDesc = RomSetDesc {
    shortname: "thepitu3",
    parent: Some("thepit"),
    bios: None,
    description: "The Pit (US set 3)",
    year: "1982",
    manufacturer: "Zilec Electronics (Centuri license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEPITU3_REGIONS,
};

static THEPITJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pit01.ic38",
                size: 0x1000,
                crc32: 0x87C269BF,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit02.ic39",
                size: 0x1000,
                crc32: 0xE1DFD360,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit03.ic40",
                size: 0x1000,
                crc32: 0x3674CCAC,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit04.ic41",
                size: 0x1000,
                crc32: 0xBDDDE829,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit05.ic33",
                size: 0x1000,
                crc32: 0x584D1546,
                offset: 0x4000,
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
                name: "pit07.ic30",
                size: 0x800,
                crc32: 0x2D4881F9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit06.ic31",
                size: 0x800,
                crc32: 0xC9D8C1CC,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pit08.ic9",
                size: 0x800,
                crc32: 0x00DCE65F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pit09.ic8",
                size: 0x800,
                crc32: 0xA2E2B218,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `thepitj`.
pub static THEPITJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "thepitj",
    parent: Some("thepit"),
    bios: None,
    description: "The Pit (Japan)",
    year: "1982",
    manufacturer: "Zilec Electronics (Taito license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEPITJ_REGIONS,
};

static THEHOLE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.6e",
                size: 0x1000,
                crc32: 0x71AFFECC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.8e",
                size: 0x1000,
                crc32: 0x894063CD,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.9e",
                size: 0x1000,
                crc32: 0x5B2A28DD,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.10e",
                size: 0x1000,
                crc32: 0x61AF8A42,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.10d",
                size: 0x1000,
                crc32: 0xBC03F14D,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "6.6d",
            size: 0x800,
            crc32: 0x1B79DFB6,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8.3l",
                size: 0x800,
                crc32: 0x2FF010CA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7.1l",
                size: 0x800,
                crc32: 0xD901B353,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "74s288.5a",
            size: 0x20,
            crc32: 0xA758B567,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `thehole`.
pub static THEHOLE_DESC: RomSetDesc = RomSetDesc {
    shortname: "thehole",
    parent: Some("thepit"),
    bios: None,
    description: "The Hole (bootleg of The Pit)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THEHOLE_REGIONS,
};

static DOCKMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pe1.19",
                size: 0x1000,
                crc32: 0xEEF2EC54,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe2.18",
                size: 0x1000,
                crc32: 0xBC48D16B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe3.17",
                size: 0x1000,
                crc32: 0x1C923057,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe4.16",
                size: 0x1000,
                crc32: 0x23AF1CBA,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe5.15",
                size: 0x1000,
                crc32: 0x39DBE429,
                offset: 0x4000,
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
                name: "pe7.22",
                size: 0x800,
                crc32: 0xD2094E4A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe6.23",
                size: 0x800,
                crc32: 0x1CF447F4,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pe8.9",
                size: 0x1000,
                crc32: 0x4D8C2974,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe9.8",
                size: 0x1000,
                crc32: 0x4E4EA162,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mb7051.3",
            size: 0x20,
            crc32: 0x6440DC61,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `dockman`.
pub static DOCKMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "dockman",
    parent: None,
    bios: None,
    description: "Dock Man (set 1)",
    year: "1982",
    manufacturer: "Taito",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DOCKMAN_REGIONS,
};

static DOCKMANB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "dm1.38",
                size: 0x1000,
                crc32: 0xE8078549,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm2.39",
                size: 0x1000,
                crc32: 0xF38FD1F7,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm3.40",
                size: 0x1000,
                crc32: 0x759B3937,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm4.41",
                size: 0x1000,
                crc32: 0x23AF1CBA,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm5.33",
                size: 0x1000,
                crc32: 0x04EF6324,
                offset: 0x4000,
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
                name: "dm7.30",
                size: 0x800,
                crc32: 0xD2094E4A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm6.31",
                size: 0x800,
                crc32: 0x1CF447F4,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "dm8.ic9",
                size: 0x1000,
                crc32: 0x4D8C2974,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm9.ic8",
                size: 0x1000,
                crc32: 0x4E4EA162,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "colprom.ic4",
            size: 0x20,
            crc32: 0x6440DC61,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `dockmanb`.
pub static DOCKMANB_DESC: RomSetDesc = RomSetDesc {
    shortname: "dockmanb",
    parent: Some("dockman"),
    bios: None,
    description: "Dock Man (set 2)",
    year: "1982",
    manufacturer: "Taito",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DOCKMANB_REGIONS,
};

static DOCKMANC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "dm1.38",
                size: 0x1000,
                crc32: 0xE8078549,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dockman-ii-2.39",
                size: 0x1000,
                crc32: 0x3E3ECB55,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dockman-ii-3.39",
                size: 0x1000,
                crc32: 0x5F84A2C0,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dockman-ii-4.41",
                size: 0x1000,
                crc32: 0x5BCEC819,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dockman-ii-5.33",
                size: 0x1000,
                crc32: 0xAE03F9AE,
                offset: 0x4000,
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
                name: "dm7.30",
                size: 0x800,
                crc32: 0xD2094E4A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm6.31",
                size: 0x800,
                crc32: 0x1CF447F4,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "dm8.ic9",
                size: 0x1000,
                crc32: 0x4D8C2974,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "dm9.ic8",
                size: 0x1000,
                crc32: 0xE8572572,
                offset: 0x1000,
                flags: RomFlags::BAD_DUMP,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "colprom.ic4",
            size: 0x20,
            crc32: 0x6440DC61,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `dockmanc`.
pub static DOCKMANC_DESC: RomSetDesc = RomSetDesc {
    shortname: "dockmanc",
    parent: Some("dockman"),
    bios: None,
    description: "Dock Man (set 3)",
    year: "1982",
    manufacturer: "Taito",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DOCKMANC_REGIONS,
};

static PORTMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pe1",
                size: 0x1000,
                crc32: 0xA5CF6083,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe2",
                size: 0x1000,
                crc32: 0x0B53D48A,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe3.17",
                size: 0x1000,
                crc32: 0x1C923057,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe4",
                size: 0x1000,
                crc32: 0x555C71EF,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe5",
                size: 0x1000,
                crc32: 0xF749E2D4,
                offset: 0x4000,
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
                name: "pe7.22",
                size: 0x800,
                crc32: 0xD2094E4A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe6.23",
                size: 0x800,
                crc32: 0x1CF447F4,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pe8.9",
                size: 0x1000,
                crc32: 0x4D8C2974,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe9.8",
                size: 0x1000,
                crc32: 0x4E4EA162,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mb7051.3",
            size: 0x20,
            crc32: 0x6440DC61,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `portman`.
pub static PORTMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "portman",
    parent: Some("dockman"),
    bios: None,
    description: "Port Man",
    year: "1982",
    manufacturer: "Taito (Nova Games license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PORTMAN_REGIONS,
};

static PORTMANJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pa1.ic19",
                size: 0x1000,
                crc32: 0xA5CF6083,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pa2.ic18",
                size: 0x1000,
                crc32: 0xBC48D16B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pa3.ic17",
                size: 0x1000,
                crc32: 0x1C923057,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pa4,ic16",
                size: 0x1000,
                crc32: 0x555C71EF,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pa5.ic15",
                size: 0x1000,
                crc32: 0x0A48FF6C,
                offset: 0x4000,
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
                name: "pa7.ic22",
                size: 0x800,
                crc32: 0xD2094E4A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pa6.ic23",
                size: 0x800,
                crc32: 0x1CF447F4,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pa9.ic9",
                size: 0x1000,
                crc32: 0x4D8C2974,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pa8.ic8",
                size: 0x1000,
                crc32: 0x4E4EA162,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mb7051.3",
            size: 0x20,
            crc32: 0x6440DC61,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `portmanj`.
pub static PORTMANJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "portmanj",
    parent: Some("dockman"),
    bios: None,
    description: "Port Man (Japan)",
    year: "1982",
    manufacturer: "Taito",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PORTMANJ_REGIONS,
};

static SUPRMOUS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sm.1",
                size: 0x1000,
                crc32: 0x9DB2B786,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sm.2",
                size: 0x1000,
                crc32: 0x0A3D91D3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sm.3",
                size: 0x1000,
                crc32: 0x32AF6285,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sm.4",
                size: 0x1000,
                crc32: 0x46091524,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sm.5",
                size: 0x1000,
                crc32: 0xF15FD5D2,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sm.6",
            size: 0x1000,
            crc32: 0xFBA71785,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sm.8",
                size: 0x1000,
                crc32: 0x2F81AB5F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sm.9",
                size: 0x1000,
                crc32: 0x8463AF89,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sm.7",
                size: 0x1000,
                crc32: 0x1D476696,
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
                name: "smouse2.clr",
                size: 0x20,
                crc32: 0x8C295553,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "smouse1.clr",
                size: 0x20,
                crc32: 0xD815504B,
                offset: 0x20,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `suprmous`.
pub static SUPRMOUS_DESC: RomSetDesc = RomSetDesc {
    shortname: "suprmous",
    parent: None,
    bios: None,
    description: "Super Mouse",
    year: "1982",
    manufacturer: "Taito",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SUPRMOUS_REGIONS,
};

static FUNNYMOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "fm.1",
                size: 0x1000,
                crc32: 0xAD72B467,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fm.2",
                size: 0x1000,
                crc32: 0x53F5BE5E,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fm.3",
                size: 0x1000,
                crc32: 0xB5B8D34D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fm.4",
                size: 0x1000,
                crc32: 0x603333DF,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fm.5",
                size: 0x1000,
                crc32: 0x2EF9CBF1,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "fm.6",
            size: 0x1000,
            crc32: 0xFBA71785,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "fm.8",
                size: 0x1000,
                crc32: 0xDBEF9DB8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fm.9",
                size: 0x1000,
                crc32: 0x700D996E,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fm.7",
                size: 0x1000,
                crc32: 0xE9295071,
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
                name: "smouse2.clr",
                size: 0x20,
                crc32: 0x8C295553,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "smouse1.clr",
                size: 0x20,
                crc32: 0xD815504B,
                offset: 0x20,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `funnymou`.
pub static FUNNYMOU_DESC: RomSetDesc = RomSetDesc {
    shortname: "funnymou",
    parent: Some("suprmous"),
    bios: None,
    description: "Funny Mouse (Japan)",
    year: "1982",
    manufacturer: "Taito (Chuo license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FUNNYMOU_REGIONS,
};

static MACHOMOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mm1.2g",
                size: 0x1000,
                crc32: 0x91F116BE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mm2.2h",
                size: 0x1000,
                crc32: 0x3AA88C9B,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mm3.2i",
                size: 0x1000,
                crc32: 0x3B66B519,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mm4.2j",
                size: 0x1000,
                crc32: 0xD4F99896,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mm5.3f",
                size: 0x1000,
                crc32: 0x5BFC3874,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mm6.e6",
            size: 0x1000,
            crc32: 0x20816913,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mm8.3c",
                size: 0x1000,
                crc32: 0x062E77CB,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mm9.3a",
                size: 0x1000,
                crc32: 0xA2F0CFB3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mm7.3d",
                size: 0x1000,
                crc32: 0xA6F60ED2,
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
                name: "mm-pr1.1",
                size: 0x20,
                crc32: 0xE4BABC1F,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "mm-pr2.2",
                size: 0x20,
                crc32: 0x9A4919ED,
                offset: 0x20,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `machomou`.
pub static MACHOMOU_DESC: RomSetDesc = RomSetDesc {
    shortname: "machomou",
    parent: None,
    bios: None,
    description: "Macho Mouse",
    year: "1982",
    manufacturer: "Techstar",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MACHOMOU_REGIONS,
};

static DESERTDN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rs5.bin",
                size: 0x1000,
                crc32: 0x3A48F53E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs6.bin",
                size: 0x1000,
                crc32: 0x3B6125E9,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs7.bin",
                size: 0x1000,
                crc32: 0x2F793CA4,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs8.bin",
                size: 0x1000,
                crc32: 0x52674DB3,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs2.bin",
                size: 0x1000,
                crc32: 0xD0B78243,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs3.bin",
                size: 0x1000,
                crc32: 0x54A0D133,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs4.bin",
                size: 0x1000,
                crc32: 0x72D79D62,
                offset: 0x6000,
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
                name: "rs9.bin",
                size: 0x1000,
                crc32: 0x6DAF40CA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs10.bin",
                size: 0x1000,
                crc32: 0xF4FC2C53,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rs0.bin",
                size: 0x1000,
                crc32: 0x8EB856E8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rs1.bin",
                size: 0x1000,
                crc32: 0xC051B090,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mb7051.8j",
            size: 0x20,
            crc32: 0xA14111F4,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `desertdn`.
pub static DESERTDN_DESC: RomSetDesc = RomSetDesc {
    shortname: "desertdn",
    parent: None,
    bios: None,
    description: "Desert Dan",
    year: "1982",
    manufacturer: "Kawakusu (Video Optics license)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DESERTDN_REGIONS,
};

static INTREPID_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic19.1",
                size: 0x1000,
                crc32: 0x7D927B23,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic18.2",
                size: 0x1000,
                crc32: 0xDCC22542,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic17.3",
                size: 0x1000,
                crc32: 0xFD11081E,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic16.4",
                size: 0x1000,
                crc32: 0x74A51841,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic15.5",
                size: 0x1000,
                crc32: 0x4FEF643D,
                offset: 0x4000,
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
                name: "ic22.7",
                size: 0x800,
                crc32: 0x1A7CC392,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic23.6",
                size: 0x800,
                crc32: 0x91CA7097,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic9.9",
                size: 0x1000,
                crc32: 0x8C70D18D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic8.8",
                size: 0x1000,
                crc32: 0x04D067D3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic3.prm",
            size: 0x20,
            crc32: 0x927FF40A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `intrepid`.
pub static INTREPID_DESC: RomSetDesc = RomSetDesc {
    shortname: "intrepid",
    parent: None,
    bios: None,
    description: "Intrepid (set 1)",
    year: "1983",
    manufacturer: "Nova Games",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: INTREPID_REGIONS,
};

static INTREPID2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "intrepid.001",
                size: 0x1000,
                crc32: 0x9505DF1E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "intrepid.002",
                size: 0x1000,
                crc32: 0x27E9F53F,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "intrepid.003",
                size: 0x1000,
                crc32: 0xDA082ED7,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "intrepid.004",
                size: 0x1000,
                crc32: 0x60ACECD9,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "intrepid.005",
                size: 0x1000,
                crc32: 0x7C868725,
                offset: 0x4000,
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
                name: "intrepid.007",
                size: 0x800,
                crc32: 0xF85EAD07,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "intrepid.006",
                size: 0x800,
                crc32: 0x9EB6C61B,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic9.9",
                size: 0x1000,
                crc32: 0x8C70D18D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic8.8",
                size: 0x1000,
                crc32: 0x04D067D3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic3.prm",
            size: 0x20,
            crc32: 0x927FF40A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `intrepid2`.
pub static INTREPID2_DESC: RomSetDesc = RomSetDesc {
    shortname: "intrepid2",
    parent: Some("intrepid"),
    bios: None,
    description: "Intrepid (set 2)",
    year: "1983",
    manufacturer: "Nova Games",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: INTREPID2_REGIONS,
};

static INTREPIDB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic38.bin",
                size: 0x1000,
                crc32: 0xB23E632A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic39.bin",
                size: 0x1000,
                crc32: 0xFD75B90E,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic40.bin",
                size: 0x1000,
                crc32: 0x86A9B6DE,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic41.bin",
                size: 0x1000,
                crc32: 0xFB6373C2,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic33.bin",
                size: 0x1000,
                crc32: 0x7C868725,
                offset: 0x4000,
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
                name: "ic22.bin",
                size: 0x800,
                crc32: 0xF85EAD07,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic23.bin",
                size: 0x800,
                crc32: 0x9EB6C61B,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic9.9",
                size: 0x1000,
                crc32: 0x8C70D18D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic8.8",
                size: 0x1000,
                crc32: 0x04D067D3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xAA1F7F5E,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `intrepidb`.
pub static INTREPIDB_DESC: RomSetDesc = RomSetDesc {
    shortname: "intrepidb",
    parent: Some("intrepid"),
    bios: None,
    description: "Intrepid (Elsys bootleg, set 1)",
    year: "1984",
    manufacturer: "bootleg (Elsys)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: INTREPIDB_REGIONS,
};

static INTREPIDB3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1intrepid.prg",
                size: 0x1000,
                crc32: 0xB23E632A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2intrepid.prg",
                size: 0x1000,
                crc32: 0xFD75B90E,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3intrepid.prg",
                size: 0x1000,
                crc32: 0x86A9B6DE,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4intrepidb.prg",
                size: 0x1000,
                crc32: 0x137D0648,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5intrepid.prg",
                size: 0x1000,
                crc32: 0x7C868725,
                offset: 0x4000,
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
                name: "7intrepid.prg",
                size: 0x800,
                crc32: 0xF85EAD07,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6intrepid.prg",
                size: 0x800,
                crc32: 0x9EB6C61B,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "9intrepid.prg",
                size: 0x1000,
                crc32: 0x8C70D18D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8intrepid.prg",
                size: 0x1000,
                crc32: 0x04D067D3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xAA1F7F5E,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `intrepidb3`.
pub static INTREPIDB3_DESC: RomSetDesc = RomSetDesc {
    shortname: "intrepidb3",
    parent: Some("intrepid"),
    bios: None,
    description: "Intrepid (Elsys bootleg, set 2)",
    year: "1984",
    manufacturer: "bootleg (Elsys)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: INTREPIDB3_REGIONS,
};

static INTREPIDB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1intrepid.prg",
                size: 0x1000,
                crc32: 0xB23E632A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2intrepid.prg",
                size: 0x1000,
                crc32: 0xFD75B90E,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3intrepid.prg",
                size: 0x1000,
                crc32: 0x86A9B6DE,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4intrepid.prg",
                size: 0x1000,
                crc32: 0x28ABF634,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5intrepid.prg",
                size: 0x1000,
                crc32: 0x7C868725,
                offset: 0x4000,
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
                name: "7intrepid.prg",
                size: 0x800,
                crc32: 0xF85EAD07,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6intrepid.prg",
                size: 0x800,
                crc32: 0x9EB6C61B,
                offset: 0x800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "9intrepid.prg",
                size: 0x1000,
                crc32: 0x8C70D18D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8intrepid.prg",
                size: 0x1000,
                crc32: 0x04D067D3,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "82s123.ic4",
            size: 0x20,
            crc32: 0xAA1F7F5E,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `intrepidb2`.
pub static INTREPIDB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "intrepidb2",
    parent: Some("intrepid"),
    bios: None,
    description: "Intrepid (Loris bootleg)",
    year: "1984",
    manufacturer: "bootleg (Loris)",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: INTREPIDB2_REGIONS,
};

static ZARYAVOS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "zv1.rom",
                size: 0x1000,
                crc32: 0xB7EEC75D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zv2.rom",
                size: 0x1000,
                crc32: 0x000AA722,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zv3.rom",
                size: 0x1000,
                crc32: 0x9B8B431A,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zv4.rom",
                size: 0x1000,
                crc32: 0x3636D5BF,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zv5.rom",
                size: 0x1000,
                crc32: 0xC5D405A7,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zv6.rom",
                size: 0x1000,
                crc32: 0xD07778A1,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zv7.rom",
                size: 0x1000,
                crc32: 0x63D75E5E,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zv8.rom",
                size: 0x1000,
                crc32: 0xB87A286A,
                offset: 0x7000,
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
                name: "ic22.7",
                size: 0x800,
                crc32: 0x00000000,
                offset: 0x0,
                flags: RomFlags::NO_DUMP,
            },
            RomEntry {
                name: "ic23.6",
                size: 0x800,
                crc32: 0x00000000,
                offset: 0x800,
                flags: RomFlags::NO_DUMP,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic9.9",
                size: 0x1000,
                crc32: 0x00000000,
                offset: 0x0,
                flags: RomFlags::NO_DUMP,
            },
            RomEntry {
                name: "ic8.8",
                size: 0x1000,
                crc32: 0x00000000,
                offset: 0x1000,
                flags: RomFlags::NO_DUMP,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "zvprom.rom",
            size: 0x20,
            crc32: 0x364E5700,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `zaryavos`.
pub static ZARYAVOS_DESC: RomSetDesc = RomSetDesc {
    shortname: "zaryavos",
    parent: None,
    bios: None,
    description: "Zarya Vostoka",
    year: "1984",
    manufacturer: "Nova Games of Canada",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ZARYAVOS_REGIONS,
};

static RTRIV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rtriv-e.p1",
                size: 0x1000,
                crc32: 0xF3C74F58,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-e.p2",
                size: 0x1000,
                crc32: 0xD6BA213F,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-e.p3",
                size: 0x1000,
                crc32: 0xB8CF20CD,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-i.fc1",
                size: 0x1000,
                crc32: 0xBE5DCA69,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ngames7.22",
            size: 0x800,
            crc32: 0x871E5A03,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ngames8.8",
                size: 0x1000,
                crc32: 0xF7644E1D,
                offset: 0x1000,
                flags: RomFlags::BAD_DUMP,
            },
            RomEntry {
                name: "ngames9.9",
                size: 0x1000,
                crc32: 0xDB553AFC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ngames9.9",
                size: 0x1000,
                crc32: 0xDB553AFC,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "questions",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rtriv-1f.d0",
                size: 0x8000,
                crc32: 0x84787AF0,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-1f.d1",
                size: 0x8000,
                crc32: 0xFF718059,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-1f.l0",
                size: 0x8000,
                crc32: 0xEA43FDEA,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-1f.l1",
                size: 0x8000,
                crc32: 0x6E15F4E2,
                offset: 0x18000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-1f.l2",
                size: 0x8000,
                crc32: 0xECB9FC3C,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-1f.t0",
                size: 0x8000,
                crc32: 0xCA82B8A6,
                offset: 0x28000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-1f.t1",
                size: 0x8000,
                crc32: 0x56C24A9C,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rtriv-1f.t2",
                size: 0x8000,
                crc32: 0xE62917CF,
                offset: 0x38000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rtriv.ic3",
            size: 0x20,
            crc32: 0x927FF40A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `rtriv`.
pub static RTRIV_DESC: RomSetDesc = RomSetDesc {
    shortname: "rtriv",
    parent: None,
    bios: None,
    description: "Romar Triv",
    year: "198?",
    manufacturer: "Romar",
    driver_id: "taito_roundup",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.6061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RTRIV_REGIONS,
};

static VSGONGF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.5a",
                size: 0x2000,
                crc32: 0x2C056DEE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2",
                size: 0x2000,
                crc32: 0x1A634DAF,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.5d",
                size: 0x2000,
                crc32: 0x5AC16861,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.5f",
                size: 0x2000,
                crc32: 0x1D1BAF7B,
                offset: 0x6000,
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
                name: "6.5n",
                size: 0x2000,
                crc32: 0x785B9000,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.5l",
                size: 0x2000,
                crc32: 0x76DBFDE9,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0xFF, entries: &[] },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7.6f",
                size: 0x1000,
                crc32: 0x6EC68692,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.7f",
                size: 0x1000,
                crc32: 0xAFBA16C8,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.8f",
                size: 0x1000,
                crc32: 0x536BF710,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "13.15j",
                size: 0x2000,
                crc32: 0xA2451A31,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "14.15h",
                size: 0x2000,
                crc32: 0xB387403E,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "15.15f",
                size: 0x2000,
                crc32: 0x0E649334,
                offset: 0x4000,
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
                name: "clr.6s",
                size: 0x100,
                crc32: 0x578BFBEA,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "clr.6r",
                size: 0x100,
                crc32: 0x3EC00739,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "clr.6p",
                size: 0x100,
                crc32: 0x0E4FD17A,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `vsgongf`.
pub static VSGONGF_DESC: RomSetDesc = RomSetDesc {
    shortname: "vsgongf",
    parent: None,
    bios: None,
    description: "VS Gong Fight",
    year: "1984",
    manufacturer: "Kaneko",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VSGONGF_REGIONS,
};

static RINGFGT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rft_04-1.5a",
                size: 0x2000,
                crc32: 0x11030866,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_03-1.5c",
                size: 0x2000,
                crc32: 0x357A2085,
                offset: 0x2000,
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
                name: "rft_01.5n",
                size: 0x2000,
                crc32: 0x785B9000,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_02.5l",
                size: 0x2000,
                crc32: 0x76DBFDE9,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc { name: "gfx1", total_size: 0xC000, fill_byte: 0xFF, entries: &[] },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rft_05.6f",
                size: 0x1000,
                crc32: 0xA7B732FD,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_06.7f",
                size: 0x1000,
                crc32: 0xFF2721F7,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_07.8f",
                size: 0x1000,
                crc32: 0xEC1D7BA4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rft_08.15j",
                size: 0x2000,
                crc32: 0x80D67D28,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_09.15h",
                size: 0x2000,
                crc32: 0xEA8F0656,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_10.15f",
                size: 0x2000,
                crc32: 0x833CA89F,
                offset: 0x8000,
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
                name: "rft-11.6s",
                size: 0x100,
                crc32: 0x578BFBEA,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "rft-12.6r",
                size: 0x100,
                crc32: 0x3EC00739,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "rft-13.6p",
                size: 0x100,
                crc32: 0x0E4FD17A,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ringfgt`.
pub static RINGFGT_DESC: RomSetDesc = RomSetDesc {
    shortname: "ringfgt",
    parent: Some("vsgongf"),
    bios: None,
    description: "Ring Fighter (rev 1)",
    year: "1984",
    manufacturer: "Kaneko (Taito license)",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RINGFGT_REGIONS,
};

static RINGFGTA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rft_04.5a",
                size: 0x2000,
                crc32: 0x6B9B3F3D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_03.5c",
                size: 0x2000,
                crc32: 0x1821974B,
                offset: 0x2000,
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
                name: "rft_01.5n",
                size: 0x2000,
                crc32: 0x785B9000,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_02.5l",
                size: 0x2000,
                crc32: 0x76DBFDE9,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc { name: "gfx1", total_size: 0xC000, fill_byte: 0xFF, entries: &[] },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rft_05.6f",
                size: 0x1000,
                crc32: 0xA7B732FD,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_06.7f",
                size: 0x1000,
                crc32: 0xFF2721F7,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_07.8f",
                size: 0x1000,
                crc32: 0xEC1D7BA4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rft_08.15j",
                size: 0x2000,
                crc32: 0x80D67D28,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_09.15h",
                size: 0x2000,
                crc32: 0xEA8F0656,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "rft_10.15f",
                size: 0x2000,
                crc32: 0x833CA89F,
                offset: 0x8000,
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
                name: "rft-11.6s",
                size: 0x100,
                crc32: 0x578BFBEA,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "rft-12.6r",
                size: 0x100,
                crc32: 0x3EC00739,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "rft-13.6p",
                size: 0x100,
                crc32: 0x0E4FD17A,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ringfgta`.
pub static RINGFGTA_DESC: RomSetDesc = RomSetDesc {
    shortname: "ringfgta",
    parent: Some("vsgongf"),
    bios: None,
    description: "Ring Fighter",
    year: "1984",
    manufacturer: "Kaneko (Taito license)",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RINGFGTA_REGIONS,
};

static TSAMURAI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-01-1.3r",
                size: 0x4000,
                crc32: 0xD09C8609,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-02-1.3t",
                size: 0x4000,
                crc32: 0xD0F2221C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35.03-1.3v",
                size: 0x4000,
                crc32: 0xEEE8B0C9,
                offset: 0x8000,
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
                name: "a35-14.4e",
                size: 0x2000,
                crc32: 0x220E9C04,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-15.4c",
                size: 0x2000,
                crc32: 0x1E0D1E33,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a35-13.4j",
            size: 0x2000,
            crc32: 0x73FEB0E2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-04.10a",
                size: 0x2000,
                crc32: 0xB97CE9B1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-05.10b",
                size: 0x2000,
                crc32: 0x55A17B08,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-06.10d",
                size: 0x2000,
                crc32: 0xF5EE6F8F,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-10.11n",
                size: 0x1000,
                crc32: 0x0B5A0C45,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-11.11q",
                size: 0x1000,
                crc32: 0x93346D75,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-12.11r",
                size: 0x1000,
                crc32: 0xF4C69D8A,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-07.12h",
                size: 0x4000,
                crc32: 0x38FC349F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-08.12j",
                size: 0x4000,
                crc32: 0xA07D6DC3,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-09.12k",
                size: 0x4000,
                crc32: 0xC0784A0E,
                offset: 0x8000,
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
                name: "a35-16.2j",
                size: 0x100,
                crc32: 0x72D8B332,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a35-17.2l",
                size: 0x100,
                crc32: 0x9BF1829E,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a35-18.2m",
                size: 0x100,
                crc32: 0x918E4732,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `tsamurai`.
pub static TSAMURAI_DESC: RomSetDesc = RomSetDesc {
    shortname: "tsamurai",
    parent: None,
    bios: None,
    description: "Samurai Nihon-Ichi (rev 1)",
    year: "1985",
    manufacturer: "Kaneko / Taito",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TSAMURAI_REGIONS,
};

static TSAMURAIA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-01.3r",
                size: 0x4000,
                crc32: 0x282D96AD,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-02.3t",
                size: 0x4000,
                crc32: 0xE3FA0CFA,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-03.3v",
                size: 0x4000,
                crc32: 0x2FFF1E0A,
                offset: 0x8000,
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
                name: "a35-14.4e",
                size: 0x2000,
                crc32: 0xF10AEE3B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-15.4c",
                size: 0x2000,
                crc32: 0x1E0D1E33,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a35-13.4j",
            size: 0x2000,
            crc32: 0x3828F4D2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-04.10a",
                size: 0x2000,
                crc32: 0xB97CE9B1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-05.10b",
                size: 0x2000,
                crc32: 0x55A17B08,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-06.10d",
                size: 0x2000,
                crc32: 0xF5EE6F8F,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-10.11n",
                size: 0x1000,
                crc32: 0x0B5A0C45,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-11.11q",
                size: 0x1000,
                crc32: 0x93346D75,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-12.11r",
                size: 0x1000,
                crc32: 0xF4C69D8A,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-07.12h",
                size: 0x4000,
                crc32: 0x38FC349F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-08.12j",
                size: 0x4000,
                crc32: 0xA07D6DC3,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-09.12k",
                size: 0x4000,
                crc32: 0xC0784A0E,
                offset: 0x8000,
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
                name: "a35-16.2j",
                size: 0x100,
                crc32: 0x72D8B332,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a35-17.2l",
                size: 0x100,
                crc32: 0x9BF1829E,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a35-18.2m",
                size: 0x100,
                crc32: 0x918E4732,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `tsamuraia`.
pub static TSAMURAIA_DESC: RomSetDesc = RomSetDesc {
    shortname: "tsamuraia",
    parent: Some("tsamurai"),
    bios: None,
    description: "Samurai Nihon-Ichi",
    year: "1985",
    manufacturer: "Kaneko / Taito",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TSAMURAIA_REGIONS,
};

static TSAMURAIH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-01h.3r",
                size: 0x4000,
                crc32: 0x551E1FD1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-02.3t",
                size: 0x4000,
                crc32: 0xE3FA0CFA,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-03.3v",
                size: 0x4000,
                crc32: 0x2FFF1E0A,
                offset: 0x8000,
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
                name: "a35-14.4e",
                size: 0x2000,
                crc32: 0xF10AEE3B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-15.4c",
                size: 0x2000,
                crc32: 0x1E0D1E33,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a35-13.4j",
            size: 0x2000,
            crc32: 0x3828F4D2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-04.10a",
                size: 0x2000,
                crc32: 0xB97CE9B1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-05.10b",
                size: 0x2000,
                crc32: 0x55A17B08,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-06.10d",
                size: 0x2000,
                crc32: 0xF5EE6F8F,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-10.11n",
                size: 0x1000,
                crc32: 0x0B5A0C45,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-11.11q",
                size: 0x1000,
                crc32: 0x93346D75,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-12.11r",
                size: 0x1000,
                crc32: 0xF4C69D8A,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a35-07.12h",
                size: 0x4000,
                crc32: 0x38FC349F,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-08.12j",
                size: 0x4000,
                crc32: 0xA07D6DC3,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a35-09.12k",
                size: 0x4000,
                crc32: 0xC0784A0E,
                offset: 0x8000,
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
                name: "a35-16.2j",
                size: 0x100,
                crc32: 0x72D8B332,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a35-17.2l",
                size: 0x100,
                crc32: 0x9BF1829E,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a35-18.2m",
                size: 0x100,
                crc32: 0x918E4732,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `tsamuraih`.
pub static TSAMURAIH_DESC: RomSetDesc = RomSetDesc {
    shortname: "tsamuraih",
    parent: Some("tsamurai"),
    bios: None,
    description: "Samurai Nihon-Ichi (bootleg, harder)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TSAMURAIH_REGIONS,
};

static LADYMSTR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-01-1.3r",
                size: 0x4000,
                crc32: 0xACBD0B64,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-02.3t",
                size: 0x4000,
                crc32: 0xB0A9020B,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-03.3v",
                size: 0x4000,
                crc32: 0x641C94ED,
                offset: 0x8000,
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
                name: "a49-14.4e",
                size: 0x2000,
                crc32: 0xD83A3C02,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-15.4c",
                size: 0x2000,
                crc32: 0xD24EE5FD,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a49-13.4j",
            size: 0x2000,
            crc32: 0x7942BD7C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-04.10a",
                size: 0x2000,
                crc32: 0x1FED96E6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-05.10c",
                size: 0x2000,
                crc32: 0xE0FCE676,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-06.10d",
                size: 0x2000,
                crc32: 0xF895672E,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-10.11n",
                size: 0x1000,
                crc32: 0xA7A361BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-11.11q",
                size: 0x1000,
                crc32: 0x801902E3,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-12.11r",
                size: 0x1000,
                crc32: 0xCEF75565,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-07.12h",
                size: 0x4000,
                crc32: 0x8C749828,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-08.12j",
                size: 0x4000,
                crc32: 0x03C10AED,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-09.12k",
                size: 0x4000,
                crc32: 0xF61316D2,
                offset: 0x8000,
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
                name: "a49-16.2j",
                size: 0x100,
                crc32: 0xA7B077D4,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a49-17.2l",
                size: 0x100,
                crc32: 0x1C04C087,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a49-18.2m",
                size: 0x100,
                crc32: 0xF5CE3C45,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ladymstr`.
pub static LADYMSTR_DESC: RomSetDesc = RomSetDesc {
    shortname: "ladymstr",
    parent: None,
    bios: None,
    description: "Lady Master of Kung Fu (rev 1)",
    year: "1985",
    manufacturer: "Kaneko / Taito",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LADYMSTR_REGIONS,
};

static LADYMSTRA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-01.3r",
                size: 0x4000,
                crc32: 0x8729E50E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-02.3t",
                size: 0x4000,
                crc32: 0xB0A9020B,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-03.3v",
                size: 0x4000,
                crc32: 0x641C94ED,
                offset: 0x8000,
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
                name: "a49-14.4e",
                size: 0x2000,
                crc32: 0xD83A3C02,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-15.4c",
                size: 0x2000,
                crc32: 0xD24EE5FD,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a49-13.4j",
            size: 0x2000,
            crc32: 0x7942BD7C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-04.10a",
                size: 0x2000,
                crc32: 0x1FED96E6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-05.10c",
                size: 0x2000,
                crc32: 0xE0FCE676,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-06.10d",
                size: 0x2000,
                crc32: 0xF895672E,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-10.11n",
                size: 0x1000,
                crc32: 0xA7A361BA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-11.11q",
                size: 0x1000,
                crc32: 0x801902E3,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-12.11r",
                size: 0x1000,
                crc32: 0xCEF75565,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a49-07.12h",
                size: 0x4000,
                crc32: 0x8C749828,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-08.12j",
                size: 0x4000,
                crc32: 0x03C10AED,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a49-09.12k",
                size: 0x4000,
                crc32: 0xF61316D2,
                offset: 0x8000,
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
                name: "a49-16.2j",
                size: 0x100,
                crc32: 0xA7B077D4,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a49-17.2l",
                size: 0x100,
                crc32: 0x1C04C087,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a49-18.2m",
                size: 0x100,
                crc32: 0xF5CE3C45,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ladymstra`.
pub static LADYMSTRA_DESC: RomSetDesc = RomSetDesc {
    shortname: "ladymstra",
    parent: Some("ladymstr"),
    bios: None,
    description: "Lady Master of Kung Fu",
    year: "1985",
    manufacturer: "Kaneko / Taito",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LADYMSTRA_REGIONS,
};

static NUNCHAKU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "nunchack.p1",
                size: 0x4000,
                crc32: 0x4385ACA6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.p2",
                size: 0x4000,
                crc32: 0xF9BEB72C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.p3",
                size: 0x4000,
                crc32: 0xCDE5D674,
                offset: 0x8000,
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
                name: "nunchack.m3",
                size: 0x2000,
                crc32: 0x9036C945,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.m4",
                size: 0x2000,
                crc32: 0xE7206724,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "nunchack.m1",
                size: 0x2000,
                crc32: 0xB53D73F6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.m2",
                size: 0x2000,
                crc32: 0xF37D7C49,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "nunchack.b1",
                size: 0x2000,
                crc32: 0x48C88FEA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.b2",
                size: 0x2000,
                crc32: 0xEEC818E4,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.b3",
                size: 0x2000,
                crc32: 0x5F16473F,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "nunchack.v1",
                size: 0x1000,
                crc32: 0x358A3714,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.v2",
                size: 0x1000,
                crc32: 0x54C18D8E,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.v3",
                size: 0x1000,
                crc32: 0xF7AC203A,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "nunchack.c1",
                size: 0x4000,
                crc32: 0x797CBC8A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.c2",
                size: 0x4000,
                crc32: 0x701A0CC3,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nunchack.c3",
                size: 0x4000,
                crc32: 0xFFB841FC,
                offset: 0x8000,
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
                name: "nunchack.016",
                size: 0x100,
                crc32: 0xA7B077D4,
                offset: 0x0,
                flags: RomFlags(RomFlags::BAD_DUMP.0 | RomFlags::OPTIONAL.0),
            },
            RomEntry {
                name: "nunchack.017",
                size: 0x100,
                crc32: 0x1C04C087,
                offset: 0x100,
                flags: RomFlags(RomFlags::BAD_DUMP.0 | RomFlags::OPTIONAL.0),
            },
            RomEntry {
                name: "nunchack.018",
                size: 0x100,
                crc32: 0xF5CE3C45,
                offset: 0x200,
                flags: RomFlags(RomFlags::BAD_DUMP.0 | RomFlags::OPTIONAL.0),
            },
        ],
    },
];

/// Static ROM set descriptor for `nunchaku`.
pub static NUNCHAKU_DESC: RomSetDesc = RomSetDesc {
    shortname: "nunchaku",
    parent: Some("ladymstr"),
    bios: None,
    description: "Nunchackun",
    year: "1985",
    manufacturer: "Kaneko / Taito",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NUNCHAKU_REGIONS,
};

static YAMAGCHI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a38-01.3s",
                size: 0x4000,
                crc32: 0x1A6C8498,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-02.3t",
                size: 0x4000,
                crc32: 0xFA66B396,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-03.3v",
                size: 0x4000,
                crc32: 0x6A4239CF,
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
            name: "a38-14.4e",
            size: 0x2000,
            crc32: 0x5A758992,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a38-13.4j",
            size: 0x2000,
            crc32: 0xA26445BB,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a38-04.10a",
                size: 0x2000,
                crc32: 0x6BC69D4D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-05.10b",
                size: 0x2000,
                crc32: 0x047FB315,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-06.10d",
                size: 0x2000,
                crc32: 0xA636AFB2,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a38-10.11n",
                size: 0x1000,
                crc32: 0x51AB4671,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-11.11p",
                size: 0x1000,
                crc32: 0x27890169,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-12.11r",
                size: 0x1000,
                crc32: 0xC98D5CF2,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a38-07.12h",
                size: 0x4000,
                crc32: 0xA3A521B6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-08.12j",
                size: 0x4000,
                crc32: 0x553AFC66,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a38-09.12l",
                size: 0x4000,
                crc32: 0x574156AE,
                offset: 0x8000,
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
                name: "mb7114e.2k",
                size: 0x100,
                crc32: 0xE7648110,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "mb7114e.2l",
                size: 0x100,
                crc32: 0x7B874EE6,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "mb7114e.2m",
                size: 0x100,
                crc32: 0x938D0FCE,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `yamagchi`.
pub static YAMAGCHI_DESC: RomSetDesc = RomSetDesc {
    shortname: "yamagchi",
    parent: None,
    bios: None,
    description: "Go Go Mr. Yamaguchi / Yuke Yuke Yamaguchi-kun",
    year: "1985",
    manufacturer: "Kaneko / Taito",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: YAMAGCHI_REGIONS,
};

static M660_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "660l.bin",
                size: 0x4000,
                crc32: 0x57C0D1CC,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "660m.bin",
                size: 0x4000,
                crc32: 0x628C6686,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "660n.bin",
                size: 0x4000,
                crc32: 0x1B418A97,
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
            name: "14.4n",
            size: 0x4000,
            crc32: 0x5734DB5A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "13.4j",
            size: 0x4000,
            crc32: 0xFBA51CF7,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "660x.bin",
            size: 0x8000,
            crc32: 0xB82F0CFA,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "4.7k",
                size: 0x4000,
                crc32: 0xE24E431A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.6k",
                size: 0x4000,
                crc32: 0xB2C93D46,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.5k",
                size: 0x4000,
                crc32: 0x763C5983,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "660u.bin",
                size: 0x2000,
                crc32: 0x030AF716,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "660v.bin",
                size: 0x2000,
                crc32: 0x51A6E160,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "660w.bin",
                size: 0x2000,
                crc32: 0x8A45B469,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7.15e",
                size: 0x4000,
                crc32: 0x990C0CEE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.15d",
                size: 0x4000,
                crc32: 0xD9AA7834,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.15b",
                size: 0x4000,
                crc32: 0x27B26905,
                offset: 0x8000,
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
                name: "4r.bpr",
                size: 0x100,
                crc32: 0xCD16D0F1,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "4p.bpr",
                size: 0x100,
                crc32: 0x22E8B22C,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "5r.bpr",
                size: 0x100,
                crc32: 0xB7D6FDB5,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `m660`.
pub static M660_DESC: RomSetDesc = RomSetDesc {
    shortname: "m660",
    parent: None,
    bios: None,
    description: "Mission 660 (US)",
    year: "1986",
    manufacturer: "Wood Place (Taito America license)",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: M660_REGIONS,
};

static M660J_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.3c",
                size: 0x4000,
                crc32: 0x4C8F96AA,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.3d",
                size: 0x4000,
                crc32: 0xE6661504,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.3f",
                size: 0x4000,
                crc32: 0x3A389CCD,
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
            name: "14.4n",
            size: 0x4000,
            crc32: 0x5734DB5A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "13.4j",
            size: 0x4000,
            crc32: 0xFBA51CF7,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d.4e",
                size: 0x4000,
                crc32: 0x93F3D852,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e.4d",
                size: 0x4000,
                crc32: 0x12F5C077,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "4.7k",
                size: 0x4000,
                crc32: 0xE24E431A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.6k",
                size: 0x4000,
                crc32: 0xB2C93D46,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.5k",
                size: 0x4000,
                crc32: 0x763C5983,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a.16j",
                size: 0x2000,
                crc32: 0x06F44C8C,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b.16k",
                size: 0x2000,
                crc32: 0x94B8B69F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c.16m",
                size: 0x2000,
                crc32: 0xD6768C68,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7.15e",
                size: 0x4000,
                crc32: 0x990C0CEE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.15d",
                size: 0x4000,
                crc32: 0xD9AA7834,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.15b",
                size: 0x4000,
                crc32: 0x27B26905,
                offset: 0x8000,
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
                name: "4r.bpr",
                size: 0x100,
                crc32: 0xCD16D0F1,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "4p.bpr",
                size: 0x100,
                crc32: 0x22E8B22C,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "5r.bpr",
                size: 0x100,
                crc32: 0xB7D6FDB5,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `m660j`.
pub static M660J_DESC: RomSetDesc = RomSetDesc {
    shortname: "m660j",
    parent: Some("m660"),
    bios: None,
    description: "Mission 660 (Japan)",
    year: "1986",
    manufacturer: "Wood Place (Taito license)",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: M660J_REGIONS,
};

static M660B_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "m660-1.bin",
                size: 0x4000,
                crc32: 0x18F6C4BE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.3d",
                size: 0x4000,
                crc32: 0xE6661504,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.3f",
                size: 0x4000,
                crc32: 0x3A389CCD,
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
            name: "14.4n",
            size: 0x4000,
            crc32: 0x5734DB5A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "13.4j",
            size: 0x4000,
            crc32: 0xFBA51CF7,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "660x.bin",
            size: 0x8000,
            crc32: 0xB82F0CFA,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "4.7k",
                size: 0x4000,
                crc32: 0xE24E431A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.6k",
                size: 0x4000,
                crc32: 0xB2C93D46,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.5k",
                size: 0x4000,
                crc32: 0x763C5983,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "m660-10.bin",
                size: 0x2000,
                crc32: 0xB11405A6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b.16k",
                size: 0x2000,
                crc32: 0x94B8B69F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "c.16m",
                size: 0x2000,
                crc32: 0xD6768C68,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7.15e",
                size: 0x4000,
                crc32: 0x990C0CEE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.15d",
                size: 0x4000,
                crc32: 0xD9AA7834,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.15b",
                size: 0x4000,
                crc32: 0x27B26905,
                offset: 0x8000,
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
                name: "4r.bpr",
                size: 0x100,
                crc32: 0xCD16D0F1,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "4p.bpr",
                size: 0x100,
                crc32: 0x22E8B22C,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "5r.bpr",
                size: 0x100,
                crc32: 0xB7D6FDB5,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `m660b`.
pub static M660B_DESC: RomSetDesc = RomSetDesc {
    shortname: "m660b",
    parent: Some("m660"),
    bios: None,
    description: "Mission 660 (bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: M660B_REGIONS,
};

static ALPHAXZ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "az-01.bin",
                size: 0x4000,
                crc32: 0x5336F842,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-02.bin",
                size: 0x4000,
                crc32: 0xA0779B6B,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-03.bin",
                size: 0x4000,
                crc32: 0x2797BC7B,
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
            name: "14.4n",
            size: 0x4000,
            crc32: 0x5734DB5A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "13.4j",
            size: 0x4000,
            crc32: 0xFBA51CF7,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "660x.bin",
            size: 0x8000,
            crc32: 0xB82F0CFA,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "az-04.bin",
                size: 0x4000,
                crc32: 0x23DA4E3D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-05.bin",
                size: 0x4000,
                crc32: 0x8746FF69,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-06.bin",
                size: 0x4000,
                crc32: 0x6E494964,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "az-10.bin",
                size: 0x2000,
                crc32: 0x10B499BB,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-11.bin",
                size: 0x2000,
                crc32: 0xD91993F6,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-12.bin",
                size: 0x2000,
                crc32: 0x8EA48EF3,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "az-07.bin",
                size: 0x4000,
                crc32: 0x5F9CC65E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-08.bin",
                size: 0x4000,
                crc32: 0x23E3A6BA,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "az-09.bin",
                size: 0x4000,
                crc32: 0x7096FA71,
                offset: 0x8000,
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
                name: "4r.bpr",
                size: 0x100,
                crc32: 0xCD16D0F1,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "4p.bpr",
                size: 0x100,
                crc32: 0x22E8B22C,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "5r.bpr",
                size: 0x100,
                crc32: 0xB7D6FDB5,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `alphaxz`.
pub static ALPHAXZ_DESC: RomSetDesc = RomSetDesc {
    shortname: "alphaxz",
    parent: None,
    bios: None,
    description: "The Alphax Z (Japan)",
    year: "1986",
    manufacturer: "Ed Co. (Wood Place license)",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ALPHAXZ_REGIONS,
};

static THE26THZ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a72_01.3r",
                size: 0x4000,
                crc32: 0x2BE77520,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_02.3t",
                size: 0x4000,
                crc32: 0xEF2646F2,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_03.3v",
                size: 0x4000,
                crc32: 0xD83B7758,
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
            name: "a72_16.4n",
            size: 0x4000,
            crc32: 0x5734DB5A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio2",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a72_15.4j",
            size: 0x4000,
            crc32: 0xFBA51CF7,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audio3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a72_14.4e",
                size: 0x4000,
                crc32: 0xD078373E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_13.4d",
                size: 0x4000,
                crc32: 0x11980449,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a72_04.10a",
                size: 0x4000,
                crc32: 0x23DA4E3D,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_05.10b",
                size: 0x4000,
                crc32: 0x8746FF69,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_06.10d",
                size: 0x4000,
                crc32: 0x6E494964,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a72_10.11n",
                size: 0x1000,
                crc32: 0xA23E4829,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_11.11q",
                size: 0x1000,
                crc32: 0x9717229F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_12.11r",
                size: 0x1000,
                crc32: 0x7A602979,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a72_07.12h",
                size: 0x4000,
                crc32: 0x5F9CC65E,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_08.12j",
                size: 0x4000,
                crc32: 0x23E3A6BA,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a72_09.12k",
                size: 0x4000,
                crc32: 0x7096FA71,
                offset: 0x8000,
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
                name: "a72_17.2k",
                size: 0x100,
                crc32: 0xCD16D0F1,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a72_18.2l",
                size: 0x100,
                crc32: 0x22E8B22C,
                offset: 0x100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "a72_19.2m",
                size: 0x100,
                crc32: 0xB7D6FDB5,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `the26thz`.
pub static THE26THZ_DESC: RomSetDesc = RomSetDesc {
    shortname: "the26thz",
    parent: Some("alphaxz"),
    bios: None,
    description: "The 26th Z (Japan, location test)",
    year: "1986",
    manufacturer: "Ed Co. (Taito license)",
    driver_id: "tsamurai",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: THE26THZ_REGIONS,
};

static PBILLIAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mitsubishi__electric__1.m5l27256k.6bc",
                size: 0x8000,
                crc32: 0xD379FE23,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mitsubishi__electric__2.m5l27128k.6d",
                size: 0x4000,
                crc32: 0x1AF522BC,
                offset: 0x14000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mitsubishi__electric__7.mc68705p5s.7k",
            size: 0x800,
            crc32: 0x03DE0C74,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mitsubishi__electric__3.m5l27256k.7h",
            size: 0x8000,
            crc32: 0x3F9BC7F1,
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
                name: "mitsubishi__electric__4.m5l27256k.1n",
                size: 0x8000,
                crc32: 0x9C08A072,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mitsubishi__electric__5.m5l27256k.1r",
                size: 0x8000,
                crc32: 0x2DD5B83F,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mitsubishi__electric__6.m5l27256k.1t",
                size: 0x8000,
                crc32: 0x33B855B0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `pbillian`.
pub static PBILLIAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "pbillian",
    parent: None,
    bios: None,
    description: "Prebillian",
    year: "1986",
    manufacturer: "Kaneko / Taito",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PBILLIAN_REGIONS,
};

static PBILLIANB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1",
                size: 0x8000,
                crc32: 0xCD8E34F0,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2",
                size: 0x8000,
                crc32: 0xE60A2CB0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3",
            size: 0x8000,
            crc32: 0x3F9BC7F1,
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
                name: "4",
                size: 0x8000,
                crc32: 0x9C08A072,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5",
                size: 0x8000,
                crc32: 0x63F3437B,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6",
                size: 0x8000,
                crc32: 0x33B855B0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `pbillianb`.
pub static PBILLIANB_DESC: RomSetDesc = RomSetDesc {
    shortname: "pbillianb",
    parent: Some("pbillian"),
    bios: None,
    description: "Prebillian (bootleg)",
    year: "1987",
    manufacturer: "bootleg (Game Corp.)",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PBILLIANB_REGIONS,
};

static HOTSMASH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b18-04.6bc",
            size: 0x8000,
            crc32: 0x981BDE2C,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b18-06.7k",
            size: 0x800,
            crc32: 0x67C0920A,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b18-05.7h",
            size: 0x8000,
            crc32: 0xDAB5E718,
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
                name: "b18-01.1n",
                size: 0x8000,
                crc32: 0x870A4C04,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b18-02.1r",
                size: 0x8000,
                crc32: 0x4E625CAC,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b18-03.1t",
                size: 0x4000,
                crc32: 0x1C82717D,
                offset: 0x14000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `hotsmash`.
pub static HOTSMASH_DESC: RomSetDesc = RomSetDesc {
    shortname: "hotsmash",
    parent: None,
    bios: None,
    description: "Vs. Hot Smash",
    year: "1987",
    manufacturer: "Kaneko / Taito",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: HOTSMASH_REGIONS,
};

static SQIX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b03__01-2.ef3",
                size: 0x8000,
                crc32: 0x5DED636B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03__02.h3",
                size: 0x10000,
                crc32: 0x9C23CB64,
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
            name: "b03__03.l2",
            size: 0x1000,
            crc32: 0xF0C3AF2B,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__04.s8",
            size: 0x8000,
            crc32: 0xF815EF45,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "taito_sq-iu3__lh231041__sharp_japan__8709_d.p8",
            size: 0x20000,
            crc32: 0xB8D0C493,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__05.t8",
            size: 0x10000,
            crc32: 0xDF326540,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sqix`.
pub static SQIX_DESC: RomSetDesc = RomSetDesc {
    shortname: "sqix",
    parent: None,
    bios: None,
    description: "Super Qix (World/Japan, V1.2)",
    year: "1987",
    manufacturer: "Kaneko / Taito",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SQIX_REGIONS,
};

static SQIXR1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b03__01-1.ef3",
                size: 0x8000,
                crc32: 0xAD614117,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03__02.h3",
                size: 0x10000,
                crc32: 0x9C23CB64,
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
            name: "b03__03.l2",
            size: 0x1000,
            crc32: 0xF0C3AF2B,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__04.s8",
            size: 0x8000,
            crc32: 0xF815EF45,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "taito_sq-iu3__lh231041__sharp_japan__8709_d.p8",
            size: 0x20000,
            crc32: 0xB8D0C493,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__05.t8",
            size: 0x10000,
            crc32: 0xDF326540,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sqixr1`.
pub static SQIXR1_DESC: RomSetDesc = RomSetDesc {
    shortname: "sqixr1",
    parent: Some("sqix"),
    bios: None,
    description: "Super Qix (World/Japan, V1.1)",
    year: "1987",
    manufacturer: "Kaneko / Taito",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SQIXR1_REGIONS,
};

static SQIXR0_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b03__01.ef3",
                size: 0x8000,
                crc32: 0x0888B7DE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03__02.h3",
                size: 0x10000,
                crc32: 0x9C23CB64,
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
            name: "b03__03.l2",
            size: 0x1000,
            crc32: 0xF0C3AF2B,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__04.s8",
            size: 0x8000,
            crc32: 0xF815EF45,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "taito_sq-iu3__lh231041__sharp_japan__8709_d.p8",
            size: 0x20000,
            crc32: 0xB8D0C493,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__05.t8",
            size: 0x10000,
            crc32: 0xDF326540,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sqixr0`.
pub static SQIXR0_DESC: RomSetDesc = RomSetDesc {
    shortname: "sqixr0",
    parent: Some("sqix"),
    bios: None,
    description: "Super Qix (World/Japan, V1.0)",
    year: "1987",
    manufacturer: "Kaneko / Taito",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SQIXR0_REGIONS,
};

static SQIXU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b03__06.ef3",
                size: 0x8000,
                crc32: 0x4F59F7AF,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03__07.h3",
                size: 0x10000,
                crc32: 0x4C417D4A,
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
            name: "b03__08.l2",
            size: 0x1000,
            crc32: 0x7C338C0F,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__04.s8",
            size: 0x8000,
            crc32: 0xF815EF45,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "taito_sq-iu3__lh231041__sharp_japan__8709_d.p8",
            size: 0x20000,
            crc32: 0xB8D0C493,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__09.t8",
            size: 0x10000,
            crc32: 0x69D2A84A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sqixu`.
pub static SQIXU_DESC: RomSetDesc = RomSetDesc {
    shortname: "sqixu",
    parent: Some("sqix"),
    bios: None,
    description: "Super Qix (US)",
    year: "1987",
    manufacturer: "Kaneko / Taito (Romstar license)",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SQIXU_REGIONS,
};

static SQIXB1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sq01.97",
                size: 0x8000,
                crc32: 0x0888B7DE,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03__02.h3",
                size: 0x10000,
                crc32: 0x9C23CB64,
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
            name: "sq07.ic108",
            size: 0x1000,
            crc32: 0xD11411FB,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__04.s8",
            size: 0x8000,
            crc32: 0xF815EF45,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b03-03",
                size: 0x10000,
                crc32: 0x6E8B6A67,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03-06",
                size: 0x10000,
                crc32: 0x38154517,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__05.t8",
            size: 0x10000,
            crc32: 0xDF326540,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sqixb1`.
pub static SQIXB1_DESC: RomSetDesc = RomSetDesc {
    shortname: "sqixb1",
    parent: Some("sqix"),
    bios: None,
    description: "Super Qix (bootleg of V1.0, 8031 MCU)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SQIXB1_REGIONS,
};

static SQIXB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "cpu.2",
                size: 0x8000,
                crc32: 0x682E28E3,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03__02.h3",
                size: 0x10000,
                crc32: 0x9C23CB64,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__04.s8",
            size: 0x8000,
            crc32: 0xF815EF45,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "b03-03",
                size: 0x10000,
                crc32: 0x6E8B6A67,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "b03-06",
                size: 0x10000,
                crc32: 0x38154517,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "b03__05.t8",
            size: 0x10000,
            crc32: 0xDF326540,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `sqixb2`.
pub static SQIXB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "sqixb2",
    parent: Some("sqix"),
    bios: None,
    description: "Super Qix (bootleg, No MCU)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SQIXB2_REGIONS,
};

static PERESTRO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom1.bin",
            size: 0x20000,
            crc32: 0x0CBF96C1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom4.bin",
            size: 0x10000,
            crc32: 0xC56122A8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom2.bin",
            size: 0x20000,
            crc32: 0x36F93701,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom3a.bin",
            size: 0x10000,
            crc32: 0x7A2A563F,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `perestro`.
pub static PERESTRO_DESC: RomSetDesc = RomSetDesc {
    shortname: "perestro",
    parent: None,
    bios: None,
    description: "Perestroika Girls",
    year: "1994",
    manufacturer: "Promat",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PERESTRO_REGIONS,
};

static PERESTROF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom1.bin",
            size: 0x20000,
            crc32: 0x0CBF96C1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom4.bin",
            size: 0x10000,
            crc32: 0xC56122A8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom2.bin",
            size: 0x20000,
            crc32: 0x36F93701,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "rom3.bin",
            size: 0x10000,
            crc32: 0x00C91D5A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

/// Static ROM set descriptor for `perestrof`.
pub static PERESTROF_DESC: RomSetDesc = RomSetDesc {
    shortname: "perestrof",
    parent: Some("perestro"),
    bios: None,
    description: "Perestroika Girls (Fuuki license)",
    year: "1993",
    manufacturer: "Promat (Fuuki license)",
    driver_id: "superqix",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PERESTROF_REGIONS,
};

static LKAGE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a54-01-2.37",
                size: 0x8000,
                crc32: 0x60FD9734,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-02-2.38",
                size: 0x8000,
                crc32: 0x878A25CE,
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
            name: "a54-04.54",
            size: 0x8000,
            crc32: 0x541FAF9A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bmcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-09.53",
            size: 0x800,
            crc32: 0x0E8B8846,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-03.51",
            size: 0x4000,
            crc32: 0x493E76D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a54-05-1.84",
                size: 0x4000,
                crc32: 0x0033C06A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-06-1.85",
                size: 0x4000,
                crc32: 0x9F04D9AD,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-07-1.86",
                size: 0x4000,
                crc32: 0xB20561A4,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-08-1.87",
                size: 0x4000,
                crc32: 0x3FF3B230,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-10.2",
            size: 0x200,
            crc32: 0x17DFBD14,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pal16l8-a54-11.34",
                size: 0x104,
                crc32: 0x56232113,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8-a54-12.76",
                size: 0x104,
                crc32: 0xE57C3C89,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8a-a54-13.27",
                size: 0x104,
                crc32: 0xC9B1938E,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8a-a54-14.35",
                size: 0x104,
                crc32: 0xA89C644E,
                offset: 0x600,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `lkage`.
pub static LKAGE_DESC: RomSetDesc = RomSetDesc {
    shortname: "lkage",
    parent: None,
    bios: None,
    description: "The Legend of Kage (rev 2)",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LKAGE_REGIONS,
};

static LKAGEA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a54-01-1.37",
                size: 0x8000,
                crc32: 0x973DA9C5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-02-1.38",
                size: 0x8000,
                crc32: 0x27B509DA,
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
            name: "a54-04.54",
            size: 0x8000,
            crc32: 0x541FAF9A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bmcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-09.53",
            size: 0x800,
            crc32: 0x0E8B8846,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-03.51",
            size: 0x4000,
            crc32: 0x493E76D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a54-05-1.84",
                size: 0x4000,
                crc32: 0x0033C06A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-06-1.85",
                size: 0x4000,
                crc32: 0x9F04D9AD,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-07-1.86",
                size: 0x4000,
                crc32: 0xB20561A4,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-08-1.87",
                size: 0x4000,
                crc32: 0x3FF3B230,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-10.2",
            size: 0x200,
            crc32: 0x17DFBD14,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pal16l8-a54-11.34",
                size: 0x104,
                crc32: 0x56232113,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8-a54-12.76",
                size: 0x104,
                crc32: 0xE57C3C89,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8a-a54-13.27",
                size: 0x104,
                crc32: 0xC9B1938E,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8a-a54-14.35",
                size: 0x104,
                crc32: 0xA89C644E,
                offset: 0x600,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `lkagea`.
pub static LKAGEA_DESC: RomSetDesc = RomSetDesc {
    shortname: "lkagea",
    parent: Some("lkage"),
    bios: None,
    description: "The Legend of Kage (rev 1)",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LKAGEA_REGIONS,
};

static LKAGEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a54-01.37",
                size: 0x8000,
                crc32: 0x34EAB2C5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-02.38",
                size: 0x8000,
                crc32: 0xEA471D8A,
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
            name: "a54-04.54",
            size: 0x8000,
            crc32: 0x541FAF9A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bmcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-09.53",
            size: 0x800,
            crc32: 0x0E8B8846,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-03.51",
            size: 0x4000,
            crc32: 0x493E76D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a54-05.84",
                size: 0x4000,
                crc32: 0x76753E52,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-06.85",
                size: 0x4000,
                crc32: 0xF33C015C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-07.86",
                size: 0x4000,
                crc32: 0x0E02C2E8,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a54-08.87",
                size: 0x4000,
                crc32: 0x4EF5F073,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-10.2",
            size: 0x200,
            crc32: 0x17DFBD14,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pal16l8-a54-11.34",
                size: 0x104,
                crc32: 0x56232113,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8-a54-12.76",
                size: 0x104,
                crc32: 0xE57C3C89,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8a-a54-13.27",
                size: 0x104,
                crc32: 0xC9B1938E,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16l8a-a54-14.35",
                size: 0x104,
                crc32: 0xA89C644E,
                offset: 0x600,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `lkageb`.
pub static LKAGEB_DESC: RomSetDesc = RomSetDesc {
    shortname: "lkageb",
    parent: Some("lkage"),
    bios: None,
    description: "The Legend of Kage",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LKAGEB_REGIONS,
};

static LKAGEBL1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic37_1",
                size: 0x8000,
                crc32: 0x05694F7B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic38_2",
                size: 0x8000,
                crc32: 0x22EFE29E,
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
            name: "a54-04.54",
            size: 0x8000,
            crc32: 0x541FAF9A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-03.51",
            size: 0x4000,
            crc32: 0x493E76D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic93_5",
                size: 0x4000,
                crc32: 0x76753E52,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic94_6",
                size: 0x4000,
                crc32: 0xF33C015C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic95_7",
                size: 0x4000,
                crc32: 0x0E02C2E8,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic96_8",
                size: 0x4000,
                crc32: 0x4EF5F073,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-10.2",
            size: 0x200,
            crc32: 0x17DFBD14,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `lkagebl1`.
pub static LKAGEBL1_DESC: RomSetDesc = RomSetDesc {
    shortname: "lkagebl1",
    parent: Some("lkage"),
    bios: None,
    description: "The Legend of Kage (bootleg set 1)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LKAGEBL1_REGIONS,
};

static LKAGEBL2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "lok.a",
                size: 0x8000,
                crc32: 0x866DF793,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "lok.b",
                size: 0x8000,
                crc32: 0xFBA9400F,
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
            name: "a54-04.54",
            size: 0x8000,
            crc32: 0x541FAF9A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-03.51",
            size: 0x4000,
            crc32: 0x493E76D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic93_5",
                size: 0x4000,
                crc32: 0x76753E52,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic94_6",
                size: 0x4000,
                crc32: 0xF33C015C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic95_7",
                size: 0x4000,
                crc32: 0x0E02C2E8,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic96_8",
                size: 0x4000,
                crc32: 0x4EF5F073,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-10.2",
            size: 0x200,
            crc32: 0x17DFBD14,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `lkagebl2`.
pub static LKAGEBL2_DESC: RomSetDesc = RomSetDesc {
    shortname: "lkagebl2",
    parent: Some("lkage"),
    bios: None,
    description: "The Legend of Kage (bootleg set 2)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LKAGEBL2_REGIONS,
};

static LKAGEBL3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "z1.bin",
                size: 0x8000,
                crc32: 0x60CAC488,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "z2.bin",
                size: 0x8000,
                crc32: 0x22C95F17,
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
            name: "a54-04.54",
            size: 0x8000,
            crc32: 0x541FAF9A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-03.51",
            size: 0x4000,
            crc32: 0x493E76D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic93_5",
                size: 0x4000,
                crc32: 0x76753E52,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic94_6",
                size: 0x4000,
                crc32: 0xF33C015C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic95_7",
                size: 0x4000,
                crc32: 0x0E02C2E8,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic96_8",
                size: 0x4000,
                crc32: 0x4EF5F073,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-10.2",
            size: 0x200,
            crc32: 0x17DFBD14,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `lkagebl3`.
pub static LKAGEBL3_DESC: RomSetDesc = RomSetDesc {
    shortname: "lkagebl3",
    parent: Some("lkage"),
    bios: None,
    description: "The Legend of Kage (bootleg set 3)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LKAGEBL3_REGIONS,
};

static LKAGEBL4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.ic37",
                size: 0x8000,
                crc32: 0xFA20E863,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.ic38",
                size: 0x8000,
                crc32: 0xA5BDD3B4,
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
            name: "4.ic54",
            size: 0x8000,
            crc32: 0x541FAF9A,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-03.51",
            size: 0x4000,
            crc32: 0x493E76D8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5.ic84",
                size: 0x4000,
                crc32: 0x0033C06A,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.ic85",
                size: 0x4000,
                crc32: 0x9F04D9AD,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7.ic86",
                size: 0x4000,
                crc32: 0xB20561A4,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.ic87",
                size: 0x4000,
                crc32: 0x3FF3B230,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `lkagebl4`.
pub static LKAGEBL4_DESC: RomSetDesc = RomSetDesc {
    shortname: "lkagebl4",
    parent: Some("lkage"),
    bios: None,
    description: "The Legend of Kage (bootleg set 4)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LKAGEBL4_REGIONS,
};

static BYGONE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a53_05.ic37",
                size: 0x8000,
                crc32: 0x63A3F08B,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a53_06.ic38",
                size: 0x8000,
                crc32: 0xCB0DCB08,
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
            name: "a53_07.ic54",
            size: 0x8000,
            crc32: 0x72F69A77,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bmcu:mcu",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a51_09.ic53",
            size: 0x800,
            crc32: 0x0E8B8846,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
    RomRegionDesc {
        name: "data",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a53_08.ic51",
            size: 0x4000,
            crc32: 0xF85139F9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a53_01.ic84",
                size: 0x4000,
                crc32: 0x38CF7FB2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a53_02.ic85",
                size: 0x4000,
                crc32: 0xDCA7ADFE,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a53_03.ic86",
                size: 0x4000,
                crc32: 0xAF3EB997,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a53_04.ic87",
                size: 0x4000,
                crc32: 0x65AF72D3,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x400,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "a54-10.ic2",
            size: 0x400,
            crc32: 0x369722D9,
            offset: 0x0,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

/// Static ROM set descriptor for `bygone`.
pub static BYGONE_DESC: RomSetDesc = RomSetDesc {
    shortname: "bygone",
    parent: None,
    bios: None,
    description: "Bygone (prototype)",
    year: "1985",
    manufacturer: "Taito",
    driver_id: "lkage",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BYGONE_REGIONS,
};

/// All static ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ROUNDUP_DESC,
    &FITTER_DESC,
    &FITTERBL_DESC,
    &TTFITTER_DESC,
    &THEPIT_DESC,
    &THEPITU1_DESC,
    &THEPITU2_DESC,
    &THEPITU3_DESC,
    &THEPITJ_DESC,
    &THEHOLE_DESC,
    &DOCKMAN_DESC,
    &DOCKMANB_DESC,
    &DOCKMANC_DESC,
    &PORTMAN_DESC,
    &PORTMANJ_DESC,
    &SUPRMOUS_DESC,
    &FUNNYMOU_DESC,
    &MACHOMOU_DESC,
    &DESERTDN_DESC,
    &INTREPID_DESC,
    &INTREPID2_DESC,
    &INTREPIDB_DESC,
    &INTREPIDB3_DESC,
    &INTREPIDB2_DESC,
    &ZARYAVOS_DESC,
    &RTRIV_DESC,
    &VSGONGF_DESC,
    &RINGFGT_DESC,
    &RINGFGTA_DESC,
    &TSAMURAI_DESC,
    &TSAMURAIA_DESC,
    &TSAMURAIH_DESC,
    &LADYMSTR_DESC,
    &LADYMSTRA_DESC,
    &NUNCHAKU_DESC,
    &YAMAGCHI_DESC,
    &M660_DESC,
    &M660J_DESC,
    &M660B_DESC,
    &ALPHAXZ_DESC,
    &THE26THZ_DESC,
    &PBILLIAN_DESC,
    &PBILLIANB_DESC,
    &HOTSMASH_DESC,
    &SQIX_DESC,
    &SQIXR1_DESC,
    &SQIXR0_DESC,
    &SQIXU_DESC,
    &SQIXB1_DESC,
    &SQIXB2_DESC,
    &PERESTRO_DESC,
    &PERESTROF_DESC,
    &LKAGE_DESC,
    &LKAGEA_DESC,
    &LKAGEB_DESC,
    &LKAGEBL1_DESC,
    &LKAGEBL2_DESC,
    &LKAGEBL3_DESC,
    &LKAGEBL4_DESC,
    &BYGONE_DESC,
];
