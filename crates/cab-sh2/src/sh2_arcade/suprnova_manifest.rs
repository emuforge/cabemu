//! Complete Super Kaneko Nova System (`suprnova.cpp`) ROM set catalog and per-set
//! hardware metadata.
//!
//! ROM checksums, layouts, sprite kludges, and regions are derived from audited
//! MAME `mame0289` (`src/mame/kaneko/suprnova.cpp`, BSD-3-Clause).
//!
//! All SKNS sets mark their regional BIOS ROM as [`RomFlags::BIOS_OPTIONAL`] because
//! `cab-sh2` provides a clean-room built-in SKNS BIOS HLE bootstrap when `skns.zip`
//! is not present, while still loading an authentic `skns.zip` BIOS if supplied.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier registered in `cab_drivers::registry`.
pub const DRIVER_ID: &str = "suprnova";

/// Human-readable family name.
pub const FAMILY_NAME: &str = "Super Kaneko Nova System (SH-2)";

/// Native SuperNova horizontal 320x240 @ 59.5971 Hz screen specification.
pub const SKNS_SCREEN_H: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: 59.5971,
    orientation: Orientation::Horizontal,
};

/// Native SuperNova vertical (90 deg) 320x240 @ 59.5971 Hz screen specification.
pub const SKNS_SCREEN_V90: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 59.5971, orientation: Orientation::Rotate90 };

/// Control wiring variant on Super Kaneko Nova System games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SknsInputKind {
    /// Standard 2-player, 3-button joystick (`sengekis`, `senknow`, `gutsn`).
    Standard,
    /// 1-player, 2-button layout (`jjparads`, `jjparad2`, `ryouran`, `teljan`).
    OnePlayer,
    /// 2-player, 2+1 button layout (`cyvern`, `galpani4`).
    Cyvern,
    /// 2-player, 1-button layout (`galpanis`, `galpans2`, `galpans3`, `panicstr`).
    Galpanis,
    /// 2-player, 2-button + dual rotary paddle (`puzzloop*`).
    Puzzloop,
    /// 2-player, 3-button + dual rotary paddle (`vblokbrk*`, `sarukani`).
    Vblokbrk,
}

/// Per-set hardware metadata for Super Kaneko Nova System boards.
#[derive(Clone, Copy, Debug)]
pub struct SknsMeta {
    /// Native board region byte (`b'J'`, `b'E'`, `b'U'`, `b'A'`, or `b'K'`).
    pub region: u8,
    /// Input control wiring variant.
    pub input_kind: SknsInputKind,
    /// Per-game RLE sprite X offset kludge (pixels, shifted `<< 6` internally).
    pub sprite_kludge_x: i32,
    /// Per-game RLE sprite Y offset kludge (pixels, shifted `<< 6` internally).
    pub sprite_kludge_y: i32,
}

/// Returns per-set hardware metadata for `shortname`.
#[must_use]
pub fn meta_for(shortname: &str) -> SknsMeta {
    match shortname {
        "galpani4" => SknsMeta {
            region: b'E',
            input_kind: SknsInputKind::Cyvern,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "galpani4j" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Cyvern,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "galpani4a" | "galpaniex" | "galpanidx" => SknsMeta {
            region: b'A',
            input_kind: SknsInputKind::Cyvern,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "galpani4k" | "galpanisu" => SknsMeta {
            region: b'K',
            input_kind: SknsInputKind::Cyvern,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "jjparads" | "jjparad2" | "ryouran" | "ryourano" | "teljan" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::OnePlayer,
            sprite_kludge_x: 5,
            sprite_kludge_y: 1,
        },
        "galpanis" | "galpanise" => SknsMeta {
            region: b'E',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "galpanisj" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "galpanisa" => SknsMeta {
            region: b'A',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "galpanisk" | "galpaniska" => SknsMeta {
            region: b'K',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -5,
            sprite_kludge_y: -1,
        },
        "sengekis" => SknsMeta {
            region: b'A',
            input_kind: SknsInputKind::Standard,
            sprite_kludge_x: -192,
            sprite_kludge_y: -272,
        },
        "sengekisj" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Standard,
            sprite_kludge_x: -192,
            sprite_kludge_y: -272,
        },
        "vblokbrk" => SknsMeta {
            region: b'E',
            input_kind: SknsInputKind::Vblokbrk,
            sprite_kludge_x: -1,
            sprite_kludge_y: -1,
        },
        "vblokbrka" => SknsMeta {
            region: b'A',
            input_kind: SknsInputKind::Vblokbrk,
            sprite_kludge_x: -1,
            sprite_kludge_y: -1,
        },
        "sarukani" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Vblokbrk,
            sprite_kludge_x: -1,
            sprite_kludge_y: -1,
        },
        "cyvern" => SknsMeta {
            region: b'U',
            input_kind: SknsInputKind::Cyvern,
            sprite_kludge_x: 0,
            sprite_kludge_y: 2,
        },
        "cyvernj" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Cyvern,
            sprite_kludge_x: 0,
            sprite_kludge_y: 2,
        },
        "puzzloop" | "puzzloope" => SknsMeta {
            region: b'E',
            input_kind: SknsInputKind::Puzzloop,
            sprite_kludge_x: -9,
            sprite_kludge_y: -1,
        },
        "puzzloopj" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Puzzloop,
            sprite_kludge_x: -9,
            sprite_kludge_y: -1,
        },
        "puzzloopa" => SknsMeta {
            region: b'A',
            input_kind: SknsInputKind::Puzzloop,
            sprite_kludge_x: -9,
            sprite_kludge_y: -1,
        },
        "puzzloopk" | "puzzloopkbl" => SknsMeta {
            region: b'K',
            input_kind: SknsInputKind::Puzzloop,
            sprite_kludge_x: -9,
            sprite_kludge_y: -1,
        },
        "puzzloopu" => SknsMeta {
            region: b'U',
            input_kind: SknsInputKind::Puzzloop,
            sprite_kludge_x: -9,
            sprite_kludge_y: -1,
        },
        "galpans2" => SknsMeta {
            region: b'E',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -1,
            sprite_kludge_y: -1,
        },
        "galpans2j" | "panicstr" | "galpans3" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -1,
            sprite_kludge_y: -1,
        },
        "galpans2a" => SknsMeta {
            region: b'A',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -1,
            sprite_kludge_y: -1,
        },
        "galpansu" | "galpansua" => SknsMeta {
            region: b'K',
            input_kind: SknsInputKind::Galpanis,
            sprite_kludge_x: -1,
            sprite_kludge_y: -1,
        },
        "senknow" => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Standard,
            sprite_kludge_x: 1,
            sprite_kludge_y: 1,
        },
        _ => SknsMeta {
            region: b'J',
            input_kind: SknsInputKind::Standard,
            sprite_kludge_x: 0,
            sprite_kludge_y: 0,
        },
    }
}

const B16: RomFlags = RomFlags::SKIP_1;
const W16_SWAP: RomFlags = RomFlags::SWAP_16;
const PLAIN: RomFlags = RomFlags::NONE;
const BIOS_OPT: RomFlags = RomFlags::BIOS_OPTIONAL;

// =========================================================================
// Regional SKNS BIOS optional regions (clean-room HLE runs when omitted)
// =========================================================================

const BIOS_J: RomRegionDesc = RomRegionDesc {
    name: "maincpu",
    total_size: 0x10_0000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "sknsj1.u10",
        size: 0x08_0000,
        crc32: 0x7e2b_836c,
        offset: 0x00_0000,
        flags: BIOS_OPT,
    }],
};

const BIOS_E: RomRegionDesc = RomRegionDesc {
    name: "maincpu",
    total_size: 0x10_0000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "sknse2.u10",
        size: 0x08_0000,
        crc32: 0xe2b9_d7d1,
        offset: 0x00_0000,
        flags: BIOS_OPT,
    }],
};

const BIOS_A: RomRegionDesc = RomRegionDesc {
    name: "maincpu",
    total_size: 0x10_0000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "sknsa1.u10",
        size: 0x08_0000,
        crc32: 0x745e_5212,
        offset: 0x00_0000,
        flags: BIOS_OPT,
    }],
};

const BIOS_U: RomRegionDesc = RomRegionDesc {
    name: "maincpu",
    total_size: 0x10_0000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "sknsu1.u10",
        size: 0x08_0000,
        crc32: 0x384d_21ec,
        offset: 0x00_0000,
        flags: BIOS_OPT,
    }],
};

const BIOS_K: RomRegionDesc = RomRegionDesc {
    name: "maincpu",
    total_size: 0x10_0000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "sknsk1.u10",
        size: 0x08_0000,
        crc32: 0xff1c_9f79,
        offset: 0x00_0000,
        flags: BIOS_OPT,
    }],
};

const EMPTY_TILES1_8M: RomRegionDesc =
    RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: &[] };

const EMPTY_TILES1_4M: RomRegionDesc =
    RomRegionDesc { name: "tiles1", total_size: 0x40_0000, fill_byte: 0x00, entries: &[] };

// =========================================================================
// Shared asset slices
// =========================================================================

const CYVERN_SPR: &[RomEntry] = &[
    RomEntry {
        name: "cv100-00.u24",
        size: 0x40_0000,
        crc32: 0xcd4a_e88a,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "cv101-00.u20",
        size: 0x40_0000,
        crc32: 0xa6cb_3f0b,
        offset: 0x40_0000,
        flags: PLAIN,
    },
];

const CYVERN_T0: &[RomEntry] = &[
    RomEntry {
        name: "cv200-00.u16",
        size: 0x40_0000,
        crc32: 0xddc8_c67e,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "cv201-00.u13",
        size: 0x40_0000,
        crc32: 0x6586_3321,
        offset: 0x40_0000,
        flags: PLAIN,
    },
];

const CYVERN_T1: &[RomEntry] = &[RomEntry {
    name: "cv210-00.u18",
    size: 0x40_0000,
    crc32: 0x7486_bf3a,
    offset: 0x40_0000,
    flags: PLAIN,
}];

const CYVERN_YMZ: &[RomEntry] = &[RomEntry {
    name: "cv300-00.u4",
    size: 0x40_0000,
    crc32: 0xfbed_a465,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const GP4_SPR: &[RomEntry] = &[
    RomEntry {
        name: "gp4-100-00.u24",
        size: 0x20_0000,
        crc32: 0x1df6_1f01,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gp4-101-00.u20",
        size: 0x10_0000,
        crc32: 0x8e2c_9349,
        offset: 0x20_0000,
        flags: PLAIN,
    },
];

const GP4_T0: &[RomEntry] = &[
    RomEntry {
        name: "gp4-200-00.u16",
        size: 0x20_0000,
        crc32: 0xf078_1376,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gp4-201-00.u18",
        size: 0x20_0000,
        crc32: 0x10c4_b183,
        offset: 0x20_0000,
        flags: PLAIN,
    },
];

const GP4_YMZ_EA: &[RomEntry] = &[
    RomEntry {
        name: "gp4-300-00.u4",
        size: 0x20_0000,
        crc32: 0x8374_663a,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gp4-301-00.u7",
        size: 0x20_0000,
        crc32: 0x53e9_f8fb,
        offset: 0x20_0000,
        flags: PLAIN,
    },
];

const GP4_YMZ_K: &[RomEntry] = &[
    RomEntry {
        name: "gp4-300-00.u4",
        size: 0x20_0000,
        crc32: 0x8374_663a,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gp4-301-01.u7",
        size: 0x20_0000,
        crc32: 0x886e_f77f,
        offset: 0x20_0000,
        flags: PLAIN,
    },
];

const GPS_SPR: &[RomEntry] = &[
    RomEntry {
        name: "gps-100-00.u24",
        size: 0x40_0000,
        crc32: 0xa1a7_acf2,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gps-101-00.u20",
        size: 0x40_0000,
        crc32: 0x49f7_64b6,
        offset: 0x40_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gps-102-00.u17",
        size: 0x40_0000,
        crc32: 0x5198_0272,
        offset: 0x80_0000,
        flags: PLAIN,
    },
];

const GPS_T0: &[RomEntry] = &[
    RomEntry {
        name: "gps-200-00.u16",
        size: 0x40_0000,
        crc32: 0xc146_a09e,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gps-201-00.u13",
        size: 0x40_0000,
        crc32: 0x9dfa_2dc6,
        offset: 0x40_0000,
        flags: PLAIN,
    },
];

const GPS_YMZ: &[RomEntry] = &[RomEntry {
    name: "gps-300-00.u4",
    size: 0x40_0000,
    crc32: 0x9e4d_a8e3,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const GS2_SPR: &[RomEntry] = &[
    RomEntry {
        name: "gs210000.u21",
        size: 0x40_0000,
        crc32: 0x294b_2f14,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gs210100.u20",
        size: 0x40_0000,
        crc32: 0xf75c_5a9a,
        offset: 0x40_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gs210200.u8",
        size: 0x40_0000,
        crc32: 0x25b4_f56b,
        offset: 0x80_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gs210300.u32",
        size: 0x40_0000,
        crc32: 0xdb6d_4424,
        offset: 0xc0_0000,
        flags: PLAIN,
    },
];

const GS2_T0: &[RomEntry] = &[
    RomEntry {
        name: "gs220000.u17",
        size: 0x40_0000,
        crc32: 0x5caa_e1c0,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "gs220100.u9",
        size: 0x40_0000,
        crc32: 0x8d51_f197,
        offset: 0x40_0000,
        flags: PLAIN,
    },
];

const GS2_T1: &[RomEntry] = &[RomEntry {
    name: "gs221000.u3",
    size: 0x40_0000,
    crc32: 0x5880_0a18,
    offset: 0x40_0000,
    flags: PLAIN,
}];

const GS2_YMZ: &[RomEntry] = &[RomEntry {
    name: "gs230000.u1",
    size: 0x40_0000,
    crc32: 0x0348_e8e1,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const PZL_SPR: &[RomEntry] = &[RomEntry {
    name: "pzl10000.u24",
    size: 0x40_0000,
    crc32: 0x35bf_6897,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const PZL_T0: &[RomEntry] = &[RomEntry {
    name: "pzl20000.u16",
    size: 0x40_0000,
    crc32: 0xff55_8e68,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const PZL_T1: &[RomEntry] = &[RomEntry {
    name: "pzl21000.u18",
    size: 0x40_0000,
    crc32: 0xc8b3_be64,
    offset: 0x40_0000,
    flags: PLAIN,
}];

const PZL_YMZ: &[RomEntry] = &[RomEntry {
    name: "pzl30000.u4",
    size: 0x40_0000,
    crc32: 0x3860_4b8d,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const SENGEKI_SPR: &[RomEntry] = &[
    RomEntry {
        name: "ss100-00.u21",
        size: 0x40_0000,
        crc32: 0xbc7b_3dfa,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "ss101-00.u20",
        size: 0x40_0000,
        crc32: 0xab2d_f280,
        offset: 0x40_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "ss102-00.u8",
        size: 0x40_0000,
        crc32: 0x0845_eafe,
        offset: 0x80_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "ss103-00.u32",
        size: 0x40_0000,
        crc32: 0xee45_1ac9,
        offset: 0xc0_0000,
        flags: PLAIN,
    },
];

const SENGEKI_T0: &[RomEntry] = &[
    RomEntry {
        name: "ss200-00.u17",
        size: 0x40_0000,
        crc32: 0xcd77_3976,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "ss201-00.u9",
        size: 0x40_0000,
        crc32: 0x301f_ad4c,
        offset: 0x40_0000,
        flags: PLAIN,
    },
];

const SENGEKI_T1: &[RomEntry] = &[RomEntry {
    name: "ss210-00.u3",
    size: 0x20_0000,
    crc32: 0xc369_7805,
    offset: 0x40_0000,
    flags: PLAIN,
}];

const SENGEKI_YMZ: &[RomEntry] = &[RomEntry {
    name: "ss300-00.u1",
    size: 0x40_0000,
    crc32: 0x35b0_4b18,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const RYOURAN_SPR: &[RomEntry] = &[
    RomEntry {
        name: "or100-00.u24",
        size: 0x40_0000,
        crc32: 0xe9c7_695b,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "or101-00.u20",
        size: 0x40_0000,
        crc32: 0xfe06_bf12,
        offset: 0x40_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "or102-00.u17",
        size: 0x40_0000,
        crc32: 0xf2a5_237b,
        offset: 0x80_0000,
        flags: PLAIN,
    },
];

const RYOURAN_T0: &[RomEntry] = &[
    RomEntry {
        name: "or200-00.u16",
        size: 0x40_0000,
        crc32: 0x4c47_01a8,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "or201-00.u13",
        size: 0x40_0000,
        crc32: 0xa940_64aa,
        offset: 0x40_0000,
        flags: PLAIN,
    },
];

const RYOURAN_YMZ: &[RomEntry] = &[RomEntry {
    name: "or300-00.u4",
    size: 0x40_0000,
    crc32: 0xa3f6_4b79,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const VBLOK_SPR: &[RomEntry] = &[
    RomEntry {
        name: "sk-100-00.u24",
        size: 0x20_0000,
        crc32: 0x151d_d88a,
        offset: 0x00_0000,
        flags: PLAIN,
    },
    RomEntry {
        name: "sk-101.u20",
        size: 0x10_0000,
        crc32: 0x779c_ce23,
        offset: 0x20_0000,
        flags: PLAIN,
    },
];

const VBLOK_T0: &[RomEntry] = &[RomEntry {
    name: "sk-200-00.u16",
    size: 0x20_0000,
    crc32: 0x2e29_7c61,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const VBLOK_YMZ: &[RomEntry] = &[RomEntry {
    name: "sk-300-00.u4",
    size: 0x20_0000,
    crc32: 0xe653_5c05,
    offset: 0x00_0000,
    flags: PLAIN,
}];

// =========================================================================
// All 41 audited MAME 0.289 Super Kaneko Nova System sets (15 parents, 26 clones)
// =========================================================================

// --- Gals Panic 4 family (7 sets) ---

static GALPANI4_SET: RomSetDesc = RomSetDesc {
    shortname: "galpani4",
    parent: None,
    bios: Some("skns"),
    description: "Gals Panic 4 (Europe)",
    year: "1996",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_E,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gp4-000-e0.u10",
                    size: 0x08_0000,
                    crc32: 0x7464_cc28,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gp4-001-e0.u8",
                    size: 0x08_0000,
                    crc32: 0x8d16_2069,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GP4_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_YMZ_EA },
    ],
};

static GALPANI4J_SET: RomSetDesc = RomSetDesc {
    shortname: "galpani4j",
    parent: Some("galpani4"),
    bios: Some("skns"),
    description: "Gals Panic 4 (Japan)",
    year: "1996",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gp4j1.u10",
                    size: 0x08_0000,
                    crc32: 0x919a_3893,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gp4j1.u8",
                    size: 0x08_0000,
                    crc32: 0x94cb_1fb7,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GP4_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gp4-300-00.u4",
                size: 0x20_0000,
                crc32: 0x8374_663a,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

static GALPANI4A_SET: RomSetDesc = RomSetDesc {
    shortname: "galpani4a",
    parent: Some("galpani4"),
    bios: Some("skns"),
    description: "Gals Panic 4 (Asia)",
    year: "1996",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gp4a1_u10.u10",
                    size: 0x08_0000,
                    crc32: 0xb14a_dfbb,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gp4a1_u8.u8",
                    size: 0x08_0000,
                    crc32: 0x77fe_1f40,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GP4_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_YMZ_EA },
    ],
};

static GALPANI4K_SET: RomSetDesc = RomSetDesc {
    shortname: "galpani4k",
    parent: Some("galpani4"),
    bios: Some("skns"),
    description: "Gals Panic 4 (Korea)",
    year: "1996",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_K,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gp4k1.u10",
                    size: 0x08_0000,
                    crc32: 0xcbd5_c3a0,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gp4k1.u8",
                    size: 0x08_0000,
                    crc32: 0x7a95_bfe2,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GP4_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_YMZ_K },
    ],
};

static GALPANIEX_SET: RomSetDesc = RomSetDesc {
    shortname: "galpaniex",
    parent: Some("galpani4"),
    bios: Some("skns"),
    description: "Gals Panic EX (Korea)",
    year: "2000",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gpex_even_u10_d804_2001-2-6.u10",
                    size: 0x10_0000,
                    crc32: 0xd3b5_04e6,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gpex_odd_u8_14c6_2001-2-6.u8",
                    size: 0x10_0000,
                    crc32: 0xf3fe_305a,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GP4_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_YMZ_K },
    ],
};

static GALPANISU_SET: RomSetDesc = RomSetDesc {
    shortname: "galpanisu",
    parent: Some("galpani4"),
    bios: Some("skns"),
    description: "Gals Panic SU (Korea, Gals Panic 4 re-release)",
    year: "2000",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_K,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gpsu_e_1q07_00.6.5.u10",
                    size: 0x10_0000,
                    crc32: 0x3bf4_c440,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gpsu_o_16d1_00.6.5.u8",
                    size: 0x10_0000,
                    crc32: 0xd4fe_f828,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GP4_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_YMZ_K },
    ],
};

static GALPANIDX_SET: RomSetDesc = RomSetDesc {
    shortname: "galpanidx",
    parent: Some("galpani4"),
    bios: Some("skns"),
    description: "Gals Panic DX (Asia)",
    year: "2001",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gpdx.u10",
                    size: 0x10_0000,
                    crc32: 0x8eca_883d,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gpdx.u8",
                    size: 0x10_0000,
                    crc32: 0xb008_8d8f,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GP4_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GP4_YMZ_K },
    ],
};

// --- Jan Jan Paradise ---

static JJPARADS_SET: RomSetDesc = RomSetDesc {
    shortname: "jjparads",
    parent: None,
    bios: Some("skns"),
    description: "Jan Jan Paradise",
    year: "1996",
    manufacturer: "Electro Design",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "jp1j1.u10",
                    size: 0x08_0000,
                    crc32: 0xde2f_b669,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "jp1j1.u8",
                    size: 0x08_0000,
                    crc32: 0x7276_efb1,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "jp100-00.u24",
                    size: 0x40_0000,
                    crc32: 0xf31b_2e95,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "jp101-00.u20",
                    size: 0x40_0000,
                    crc32: 0x70cc_8c24,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "jp102-00.u17",
                    size: 0x40_0000,
                    crc32: 0x3540_1c1e,
                    offset: 0x80_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "jp200-00.u16",
                size: 0x20_0000,
                crc32: 0x493d_63db,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        EMPTY_TILES1_4M,
        RomRegionDesc {
            name: "ymz",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "jp300-00.u4",
                size: 0x20_0000,
                crc32: 0x7023_fe46,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

// --- Gals Panic S family (6 sets) ---

static GALPANIS_SET: RomSetDesc = RomSetDesc {
    shortname: "galpanis",
    parent: None,
    bios: Some("skns"),
    description: "Gals Panic S - Extra Edition (Europe, revision 1)",
    year: "1997",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_E,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps-000-e1.u10",
                    size: 0x10_0000,
                    crc32: 0xb9ea_3c44,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps-001-e1.u8",
                    size: 0x10_0000,
                    crc32: 0xded5_7bd0,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GPS_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GPS_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GPS_YMZ },
    ],
};

static GALPANISE_SET: RomSetDesc = RomSetDesc {
    shortname: "galpanise",
    parent: Some("galpanis"),
    bios: Some("skns"),
    description: "Gals Panic S - Extra Edition (Europe, set 2)",
    year: "1997",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_E,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "u10",
                    size: 0x10_0000,
                    crc32: 0xe78e_1623,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "u8",
                    size: 0x10_0000,
                    crc32: 0x098e_ff7c,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GPS_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GPS_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GPS_YMZ },
    ],
};

static GALPANISJ_SET: RomSetDesc = RomSetDesc {
    shortname: "galpanisj",
    parent: Some("galpanis"),
    bios: Some("skns"),
    description: "Gals Panic S - Extra Edition (Japan, revision 1)",
    year: "1997",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps-000-j1.u10",
                    size: 0x10_0000,
                    crc32: 0xc693_8c3f,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps-001-j1.u8",
                    size: 0x10_0000,
                    crc32: 0xe764_177a,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GPS_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GPS_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GPS_YMZ },
    ],
};

static GALPANISA_SET: RomSetDesc = RomSetDesc {
    shortname: "galpanisa",
    parent: Some("galpanis"),
    bios: Some("skns"),
    description: "Gals Panic S - Extra Edition (Asia)",
    year: "1997",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps-000-a0_9abc.u10",
                    size: 0x10_0000,
                    crc32: 0x4e24_b799,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps-001-a0_bd64.u8",
                    size: 0x10_0000,
                    crc32: 0xaa4d_b8af,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GPS_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GPS_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GPS_YMZ },
    ],
};

static GALPANISK_SET: RomSetDesc = RomSetDesc {
    shortname: "galpanisk",
    parent: Some("galpanis"),
    bios: Some("skns"),
    description: "Gals Panic S - Extra Edition (Korea, revision 1)",
    year: "1997",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_K,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps-000-k1.u10",
                    size: 0x10_0000,
                    crc32: 0xc9ff_3d8a,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps-001-k1.u8",
                    size: 0x10_0000,
                    crc32: 0x354e_601d,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GPS_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GPS_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GPS_YMZ },
    ],
};

static GALPANISKA_SET: RomSetDesc = RomSetDesc {
    shortname: "galpaniska",
    parent: Some("galpanis"),
    bios: Some("skns"),
    description: "Gals Panic S - Extra Edition (Korea)",
    year: "1997",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_K,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps-000-k0.u10",
                    size: 0x10_0000,
                    crc32: 0xbe74_128c,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps-001-k0.u8",
                    size: 0x10_0000,
                    crc32: 0x701f_793d,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GPS_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GPS_T0 },
        EMPTY_TILES1_8M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GPS_YMZ },
    ],
};

// --- Jan Jan Paradise 2 ---

static JJPARAD2_SET: RomSetDesc = RomSetDesc {
    shortname: "jjparad2",
    parent: None,
    bios: Some("skns"),
    description: "Jan Jan Paradise 2",
    year: "1997",
    manufacturer: "Electro Design",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "jp2000j1.u6",
                    size: 0x08_0000,
                    crc32: 0x5d75_e765,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "jp2001j1.u4",
                    size: 0x08_0000,
                    crc32: 0x1771_910a,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "jp210000.u21",
                    size: 0x40_0000,
                    crc32: 0x79a7_e3d7,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "jp210100.u20",
                    size: 0x40_0000,
                    crc32: 0x4241_5e0c,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "jp210200.u8",
                    size: 0x40_0000,
                    crc32: 0x2673_1745,
                    offset: 0x80_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "jp220000.u17",
                    size: 0x40_0000,
                    crc32: 0xd0e7_1873,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "jp220100.u9",
                    size: 0x40_0000,
                    crc32: 0x4c7d_964d,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
        EMPTY_TILES1_4M,
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "jp230000.u1",
                size: 0x40_0000,
                crc32: 0x73e3_0d7f,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

// --- Sengeki Striker (2 sets) ---

static SENGEKIS_SET: RomSetDesc = RomSetDesc {
    shortname: "sengekis",
    parent: None,
    bios: Some("skns"),
    description: "Sengeki Striker (Asia)",
    year: "1997",
    manufacturer: "Kaneko / Warashi",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_V90,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "ss01a.u6",
                    size: 0x08_0000,
                    crc32: 0x962f_e857,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "ss01a.u4",
                    size: 0x08_0000,
                    crc32: 0xee85_3c23,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: SENGEKI_SPR,
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: SENGEKI_T0,
        },
        RomRegionDesc {
            name: "tiles1",
            total_size: 0x60_0000,
            fill_byte: 0x00,
            entries: SENGEKI_T1,
        },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: SENGEKI_YMZ },
    ],
};

static SENGEKISJ_SET: RomSetDesc = RomSetDesc {
    shortname: "sengekisj",
    parent: Some("sengekis"),
    bios: Some("skns"),
    description: "Sengeki Striker (Japan)",
    year: "1997",
    manufacturer: "Kaneko / Warashi",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_V90,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "ss01j.u6",
                    size: 0x08_0000,
                    crc32: 0x9efd_cd5a,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "ss01j.u4",
                    size: 0x08_0000,
                    crc32: 0x92c3_f45e,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: SENGEKI_SPR,
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: SENGEKI_T0,
        },
        RomRegionDesc {
            name: "tiles1",
            total_size: 0x60_0000,
            fill_byte: 0x00,
            entries: SENGEKI_T1,
        },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: SENGEKI_YMZ },
    ],
};

// --- VS Block Breaker / Sarukani (3 sets) ---

static VBLOKBRK_SET: RomSetDesc = RomSetDesc {
    shortname: "vblokbrk",
    parent: None,
    bios: Some("skns"),
    description: "VS Block Breaker (Europe)",
    year: "1997",
    manufacturer: "Kaneko / Mediaworks",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_E,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "sk000e2-e.u10",
                    size: 0x08_0000,
                    crc32: 0x5a27_8f10,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "sk000e-o.u8",
                    size: 0x08_0000,
                    crc32: 0xaecf_0647,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: VBLOK_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x20_0000, fill_byte: 0x00, entries: VBLOK_T0 },
        EMPTY_TILES1_4M,
        RomRegionDesc { name: "ymz", total_size: 0x20_0000, fill_byte: 0x00, entries: VBLOK_YMZ },
    ],
};

static VBLOKBRKA_SET: RomSetDesc = RomSetDesc {
    shortname: "vblokbrka",
    parent: Some("vblokbrk"),
    bios: Some("skns"),
    description: "VS Block Breaker (Asia)",
    year: "1997",
    manufacturer: "Kaneko / Mediaworks",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "sk01a.u10",
                    size: 0x08_0000,
                    crc32: 0x4d1b_e53e,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "sk01a.u8",
                    size: 0x08_0000,
                    crc32: 0x461e_0197,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: VBLOK_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x20_0000, fill_byte: 0x00, entries: VBLOK_T0 },
        EMPTY_TILES1_4M,
        RomRegionDesc { name: "ymz", total_size: 0x20_0000, fill_byte: 0x00, entries: VBLOK_YMZ },
    ],
};

static SARUKANI_SET: RomSetDesc = RomSetDesc {
    shortname: "sarukani",
    parent: Some("vblokbrk"),
    bios: Some("skns"),
    description: "Saru-Kani-Hamu-Zou (Japan)",
    year: "1997",
    manufacturer: "Kaneko / Mediaworks",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "sk1j1.u10",
                    size: 0x08_0000,
                    crc32: 0xfcc1_31b6,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "sk1j1.u8",
                    size: 0x08_0000,
                    crc32: 0x3b6a_a343,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: VBLOK_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x20_0000, fill_byte: 0x00, entries: VBLOK_T0 },
        EMPTY_TILES1_4M,
        RomRegionDesc { name: "ymz", total_size: 0x20_0000, fill_byte: 0x00, entries: VBLOK_YMZ },
    ],
};

// --- Cyvern (2 sets) ---

static CYVERN_SET: RomSetDesc = RomSetDesc {
    shortname: "cyvern",
    parent: None,
    bios: Some("skns"),
    description: "Cyvern - The Dragon Weapons (US)",
    year: "1998",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_V90,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_U,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "cv-usa.u10",
                    size: 0x10_0000,
                    crc32: 0x1023_ddca,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "cv-usa.u8",
                    size: 0x10_0000,
                    crc32: 0xf696_f6be,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: CYVERN_SPR,
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: CYVERN_T0,
        },
        RomRegionDesc {
            name: "tiles1",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: CYVERN_T1,
        },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: CYVERN_YMZ },
    ],
};

static CYVERNJ_SET: RomSetDesc = RomSetDesc {
    shortname: "cyvernj",
    parent: Some("cyvern"),
    bios: Some("skns"),
    description: "Cyvern - The Dragon Weapons (Japan)",
    year: "1998",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_V90,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "cvj-even.u10",
                    size: 0x10_0000,
                    crc32: 0x802f_adb4,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "cvj-odd.u8",
                    size: 0x10_0000,
                    crc32: 0xf8a0_fbdd,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: CYVERN_SPR,
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: CYVERN_T0,
        },
        RomRegionDesc {
            name: "tiles1",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: CYVERN_T1,
        },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: CYVERN_YMZ },
    ],
};

// --- Puzz Loop family (7 sets) ---

static PUZZLOOP_SET: RomSetDesc = RomSetDesc {
    shortname: "puzzloop",
    parent: None,
    bios: Some("skns"),
    description: "Puzz Loop (Europe, v0.94)",
    year: "1998",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_E,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "pl00e4.u6",
                    size: 0x08_0000,
                    crc32: 0x7d31_31a5,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "pl00e4.u4",
                    size: 0x08_0000,
                    crc32: 0x40dc_3291,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: PZL_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: PZL_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_YMZ },
    ],
};

static PUZZLOOPE_SET: RomSetDesc = RomSetDesc {
    shortname: "puzzloope",
    parent: Some("puzzloop"),
    bios: Some("skns"),
    description: "Puzz Loop (Europe, v0.93)",
    year: "1998",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_E,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "pl00e1.u6",
                    size: 0x08_0000,
                    crc32: 0x273a_dc38,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "pl00e1.u4",
                    size: 0x08_0000,
                    crc32: 0x14ac_2870,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: PZL_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: PZL_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_YMZ },
    ],
};

static PUZZLOOPJ_SET: RomSetDesc = RomSetDesc {
    shortname: "puzzloopj",
    parent: Some("puzzloop"),
    bios: Some("skns"),
    description: "Puzz Loop (Japan)",
    year: "1998",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "pl0j2.u6",
                    size: 0x08_0000,
                    crc32: 0x23c3_bf97,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "pl0j2.u4",
                    size: 0x08_0000,
                    crc32: 0x55b2_a3cb,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: PZL_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: PZL_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_YMZ },
    ],
};

static PUZZLOOPA_SET: RomSetDesc = RomSetDesc {
    shortname: "puzzloopa",
    parent: Some("puzzloop"),
    bios: Some("skns"),
    description: "Puzz Loop (Asia)",
    year: "1998",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "pl0a3.u6",
                    size: 0x08_0000,
                    crc32: 0x4e86_73b8,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "pl0a3.u4",
                    size: 0x08_0000,
                    crc32: 0xe08a_1a07,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: PZL_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: PZL_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_YMZ },
    ],
};

static PUZZLOOPK_SET: RomSetDesc = RomSetDesc {
    shortname: "puzzloopk",
    parent: Some("puzzloop"),
    bios: Some("skns"),
    description: "Puzz Loop (Korea)",
    year: "1998",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_K,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "pl0k4.u6",
                    size: 0x08_0000,
                    crc32: 0x8d81_f20c,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "pl0k4.u4",
                    size: 0x08_0000,
                    crc32: 0x17c7_8e41,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: PZL_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: PZL_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_YMZ },
    ],
};

static PUZZLOOPKBL_SET: RomSetDesc = RomSetDesc {
    shortname: "puzzloopkbl",
    parent: Some("puzzloop"),
    bios: None,
    description: "Puzz Loop (Korea, bootleg)",
    year: "1998",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x10_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "u42",
                size: 0x08_0000,
                crc32: 0xbc26_a491,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "u86",
                size: 0x10_0000,
                crc32: 0x64c3_e2b1,
                offset: 0x00_0000,
                flags: W16_SWAP,
            }],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "l1.u10",
                size: 0x40_0000,
                crc32: 0x35bf_6897,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "l2.u98",
                size: 0x40_0000,
                crc32: 0xff55_8e68,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "tiles1",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "l3.u99",
                size: 0x40_0000,
                crc32: 0xc8b3_be64,
                offset: 0x40_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "l4.u14",
                size: 0x40_0000,
                crc32: 0x3860_4b8d,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

static PUZZLOOPU_SET: RomSetDesc = RomSetDesc {
    shortname: "puzzloopu",
    parent: Some("puzzloop"),
    bios: Some("skns"),
    description: "Puzz Loop (USA)",
    year: "1998",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        BIOS_U,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "plue5.u6",
                    size: 0x08_0000,
                    crc32: 0xe6f3_f82f,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "plue5.u4",
                    size: 0x08_0000,
                    crc32: 0x0d08_1d30,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: PZL_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: PZL_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: PZL_YMZ },
    ],
};

// --- VS Mahjong Otome Ryouran (2 sets) ---

static RYOURAN_SET: RomSetDesc = RomSetDesc {
    shortname: "ryouran",
    parent: None,
    bios: Some("skns"),
    description: "VS Mahjong Otome Ryouran (revision 2)",
    year: "1998",
    manufacturer: "Electro Design",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "or-000-j2.u10",
                    size: 0x08_0000,
                    crc32: 0xcba8_ca4e,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "or-001-j2.u8",
                    size: 0x08_0000,
                    crc32: 0x8e79_c6b7,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: RYOURAN_SPR,
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: RYOURAN_T0,
        },
        EMPTY_TILES1_4M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: RYOURAN_YMZ },
    ],
};

static RYOURANO_SET: RomSetDesc = RomSetDesc {
    shortname: "ryourano",
    parent: Some("ryouran"),
    bios: Some("skns"),
    description: "VS Mahjong Otome Ryouran (revision 1)",
    year: "1998",
    manufacturer: "Electro Design",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "or000j1.u10",
                    size: 0x08_0000,
                    crc32: 0xd93a_a491,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "or001j1.u8",
                    size: 0x08_0000,
                    crc32: 0xf466_e5e9,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: RYOURAN_SPR,
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: RYOURAN_T0,
        },
        EMPTY_TILES1_4M,
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: RYOURAN_YMZ },
    ],
};

// --- Gals Panic S2 family (5 sets) ---

static GALPANS2_SET: RomSetDesc = RomSetDesc {
    shortname: "galpans2",
    parent: None,
    bios: Some("skns"),
    description: "Gals Panic S2 (Europe, version 3)",
    year: "1999",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_E,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps2e_u6__ver.3.u6",
                    size: 0x10_0000,
                    crc32: 0x72ff_f5d1,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps2e_u4__ver.3.u4",
                    size: 0x10_0000,
                    crc32: 0x9506_1601,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GS2_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GS2_YMZ },
    ],
};

static GALPANS2J_SET: RomSetDesc = RomSetDesc {
    shortname: "galpans2j",
    parent: Some("galpans2"),
    bios: Some("skns"),
    description: "Gals Panic S2 (Japan)",
    year: "1999",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps2j.u6",
                    size: 0x10_0000,
                    crc32: 0x6e74_005b,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps2j.u4",
                    size: 0x10_0000,
                    crc32: 0x9b4b_2304,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GS2_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GS2_YMZ },
    ],
};

static GALPANS2A_SET: RomSetDesc = RomSetDesc {
    shortname: "galpans2a",
    parent: Some("galpans2"),
    bios: Some("skns"),
    description: "Gals Panic S2 (Asia, version 1.1)",
    year: "1999",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_A,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps2av11.u6",
                    size: 0x10_0000,
                    crc32: 0x61c0_5d5f,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps2av11.u4",
                    size: 0x10_0000,
                    crc32: 0x2e8c_0ac2,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GS2_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GS2_YMZ },
    ],
};

static GALPANSU_SET: RomSetDesc = RomSetDesc {
    shortname: "galpansu",
    parent: Some("galpans2"),
    bios: Some("skns"),
    description: "Gals Panic SU (Korea, version 5)",
    year: "1999",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_K,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gps2k_u6_ver.5.u6",
                    size: 0x10_0000,
                    crc32: 0x18ff_b6d3,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gps2k_u4_ver.5.u4",
                    size: 0x10_0000,
                    crc32: 0x211f_3c7c,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: GS2_SPR,
        },
        RomRegionDesc { name: "tiles0", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T0 },
        RomRegionDesc { name: "tiles1", total_size: 0x80_0000, fill_byte: 0x00, entries: GS2_T1 },
        RomRegionDesc { name: "ymz", total_size: 0x40_0000, fill_byte: 0x00, entries: GS2_YMZ },
    ],
};

static GALPANSUA_SET: RomSetDesc = RomSetDesc {
    shortname: "galpansua",
    parent: Some("galpans2"),
    bios: Some("skns"),
    description: "Gals Panic SU (Korea)",
    year: "1999",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_K,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "su.u10",
                    size: 0x10_0000,
                    crc32: 0x5ae6_6218,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "su.u8",
                    size: 0x10_0000,
                    crc32: 0x1097_7a03,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "24",
                    size: 0x40_0000,
                    crc32: 0x294b_2f14,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "20",
                    size: 0x40_0000,
                    crc32: 0xf75c_5a9a,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "17",
                    size: 0x40_0000,
                    crc32: 0x25b4_f56b,
                    offset: 0x80_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "32",
                    size: 0x40_0000,
                    crc32: 0xdb6d_4424,
                    offset: 0xc0_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "16",
                    size: 0x40_0000,
                    crc32: 0x5caa_e1c0,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "13",
                    size: 0x40_0000,
                    crc32: 0x8d51_f197,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles1",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "7",
                size: 0x40_0000,
                crc32: 0x5880_0a18,
                offset: 0x40_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "4",
                size: 0x40_0000,
                crc32: 0x0348_e8e1,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

// --- Standalone parents (5 sets) ---

static PANICSTR_SET: RomSetDesc = RomSetDesc {
    shortname: "panicstr",
    parent: None,
    bios: Some("skns"),
    description: "Panic Street (Japan)",
    year: "1999",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "ps1000j0.u10",
                    size: 0x10_0000,
                    crc32: 0x5964_5f89,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "ps1001j0.u8",
                    size: 0x10_0000,
                    crc32: 0xc472_2be9,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "ps-10000.u24",
                    size: 0x40_0000,
                    crc32: 0x294b_2f14,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "ps110100.u20",
                    size: 0x40_0000,
                    crc32: 0xe292_f393,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "ps120000.u16",
                size: 0x40_0000,
                crc32: 0xd772_ac15,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        EMPTY_TILES1_4M,
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "ps-30000.u4",
                size: 0x40_0000,
                crc32: 0x2262_e263,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

static SENKNOW_SET: RomSetDesc = RomSetDesc {
    shortname: "senknow",
    parent: None,
    bios: Some("skns"),
    description: "Sen-Know (Japan)",
    year: "1999",
    manufacturer: "Kaneko / Kouyousha",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "snw000j1.u6",
                    size: 0x08_0000,
                    crc32: 0x0d61_36f6,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "snw001j1.u4",
                    size: 0x08_0000,
                    crc32: 0x4a10_ec3d,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "snw10000.u21",
                    size: 0x40_0000,
                    crc32: 0x5133_c69c,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "snw10100.u20",
                    size: 0x40_0000,
                    crc32: 0x9daf_e03f,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "snw20000.u17",
                    size: 0x40_0000,
                    crc32: 0xd5fe_5f8c,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "snw20100.u9",
                    size: 0x40_0000,
                    crc32: 0xc003_7846,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles1",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "snw21000.u3",
                size: 0x40_0000,
                crc32: 0xf5c2_3e79,
                offset: 0x40_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "snw30000.u1",
                size: 0x40_0000,
                crc32: 0xec9e_ef40,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

static TELJAN_SET: RomSetDesc = RomSetDesc {
    shortname: "teljan",
    parent: None,
    bios: Some("skns"),
    description: "Tel Jan",
    year: "1999",
    manufacturer: "Electro Design",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "tel1j.u10",
                    size: 0x08_0000,
                    crc32: 0x09b5_52fe,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "tel1j.u8",
                    size: 0x08_0000,
                    crc32: 0x070b_4345,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "tj100-00.u24",
                    size: 0x40_0000,
                    crc32: 0x8101_44f1,
                    offset: 0x00_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "tj101-00.u20",
                    size: 0x40_0000,
                    crc32: 0x82f5_70e1,
                    offset: 0x40_0000,
                    flags: PLAIN,
                },
                RomEntry {
                    name: "tj102-00.u17",
                    size: 0x40_0000,
                    crc32: 0xace8_75dc,
                    offset: 0x80_0000,
                    flags: PLAIN,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "tj200-00.u16",
                size: 0x40_0000,
                crc32: 0xbe0f_90b2,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        EMPTY_TILES1_4M,
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "tj300-00.u4",
                size: 0x40_0000,
                crc32: 0x6854_95c4,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

static GUTSN_SET: RomSetDesc = RomSetDesc {
    shortname: "gutsn",
    parent: None,
    bios: Some("skns"),
    description: "Guts'n (Japan)",
    year: "2000",
    manufacturer: "Kaneko / Kouyousha",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gts000j0.u6",
                    size: 0x08_0000,
                    crc32: 0x8ee9_1310,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gts001j0.u4",
                    size: 0x08_0000,
                    crc32: 0x80b8_ee66,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gts10000.u24",
                size: 0x40_0000,
                crc32: 0x1959_979e,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gts20000.u16",
                size: 0x40_0000,
                crc32: 0xc443_aac3,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        EMPTY_TILES1_4M,
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "gts30000.u4",
                size: 0x40_0000,
                crc32: 0x8c16_9141,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

static GALPANS3_SET: RomSetDesc = RomSetDesc {
    shortname: "galpans3",
    parent: None,
    bios: Some("skns"),
    description: "Gals Panic S3 (Japan)",
    year: "2002",
    manufacturer: "Kaneko",
    driver_id: DRIVER_ID,
    screen: SKNS_SCREEN_H,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        BIOS_J,
        RomRegionDesc {
            name: "game",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "gpss3.u10",
                    size: 0x10_0000,
                    crc32: 0xc144_9a72,
                    offset: 0x00_0000,
                    flags: B16,
                },
                RomEntry {
                    name: "gpss3.u8",
                    size: 0x10_0000,
                    crc32: 0x11eb_44cf,
                    offset: 0x00_0001,
                    flags: B16,
                },
            ],
        },
        RomRegionDesc {
            name: "spritegen",
            total_size: 0x100_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "u24.bin",
                size: 0x80_0000,
                crc32: 0x7061_3168,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "tiles0",
            total_size: 0x80_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "u16.bin",
                size: 0x80_0000,
                crc32: 0xa96d_af2a,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        EMPTY_TILES1_8M,
        RomRegionDesc {
            name: "ymz",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "u4.bin",
                size: 0x40_0000,
                crc32: 0xbf57_36c6,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
    ],
};

/// Complete audited MAME 0.289 ROM set catalog for `suprnova` (41 sets: 15 parents, 26 clones).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &GALPANI4_SET,
    &GALPANI4J_SET,
    &GALPANI4A_SET,
    &GALPANI4K_SET,
    &GALPANIEX_SET,
    &GALPANISU_SET,
    &GALPANIDX_SET,
    &JJPARADS_SET,
    &GALPANIS_SET,
    &GALPANISE_SET,
    &GALPANISJ_SET,
    &GALPANISA_SET,
    &GALPANISK_SET,
    &GALPANISKA_SET,
    &JJPARAD2_SET,
    &SENGEKIS_SET,
    &SENGEKISJ_SET,
    &VBLOKBRK_SET,
    &VBLOKBRKA_SET,
    &SARUKANI_SET,
    &CYVERN_SET,
    &CYVERNJ_SET,
    &PUZZLOOP_SET,
    &PUZZLOOPE_SET,
    &PUZZLOOPJ_SET,
    &PUZZLOOPA_SET,
    &PUZZLOOPK_SET,
    &PUZZLOOPKBL_SET,
    &PUZZLOOPU_SET,
    &RYOURAN_SET,
    &RYOURANO_SET,
    &GALPANS2_SET,
    &GALPANS2J_SET,
    &GALPANS2A_SET,
    &GALPANSU_SET,
    &GALPANSUA_SET,
    &PANICSTR_SET,
    &SENKNOW_SET,
    &TELJAN_SET,
    &GUTSN_SET,
    &GALPANS3_SET,
];
