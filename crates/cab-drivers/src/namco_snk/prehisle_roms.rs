//! Static ROM set manifests for SNK Prehistoric Isle (`prehisle`) games and clones.
//!
//! Extracted from audited MAME `mame0289` (`src/mame/snk/prehisle.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const PREHISLE_SCREEN: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 6_000_000.0 / (384.0 * 264.0),
    orientation: Orientation::Horizontal,
};

const SHARED_AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "gt1.1",
        size: 0x10000,
        crc32: 0x80A4_C093,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const SHARED_CHARS_REGION: RomRegionDesc = RomRegionDesc {
    name: "chars",
    total_size: 0x08000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "gt15.b15",
        size: 0x08000,
        crc32: 0xAC65_2412,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const SHARED_BGTILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "bgtiles",
    total_size: 0x40000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "pi8914.b14",
        size: 0x40000,
        crc32: 0x207D_6187,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const SHARED_FGTILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "fgtiles",
    total_size: 0x40000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "pi8916.h16",
        size: 0x40000,
        crc32: 0x7CFF_E0F6,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const SHARED_SPRITES_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0xA0000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "pi8910.k14",
            size: 0x80000,
            crc32: 0x5A10_1B0B,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "gt5.5",
            size: 0x20000,
            crc32: 0x3D3A_B273,
            offset: 0x80000,
            flags: RomFlags::NONE,
        },
    ],
};

const SHARED_BGTILEMAP_REGION: RomRegionDesc = RomRegionDesc {
    name: "bgtilemap",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "gt11.11",
        size: 0x10000,
        crc32: 0xB4F0_FCF0,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const SHARED_UPD_REGION: RomRegionDesc = RomRegionDesc {
    name: "upd",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "gt4.4",
        size: 0x20000,
        crc32: 0x85DF_B9EC,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

static PREHISLE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gt-e2.2h",
                size: 0x20000,
                crc32: 0x7083_245A,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "gt-e3.3h",
                size: 0x20000,
                crc32: 0x6D8C_DF58,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    SHARED_AUDIO_REGION,
    SHARED_CHARS_REGION,
    SHARED_BGTILES_REGION,
    SHARED_FGTILES_REGION,
    SHARED_SPRITES_REGION,
    SHARED_BGTILEMAP_REGION,
    SHARED_UPD_REGION,
];

static PREHISLE_DESC: RomSetDesc = RomSetDesc {
    shortname: "prehisle",
    parent: None,
    bios: None,
    description: "Prehistoric Isle in 1930 (World)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "prehisle",
    screen: PREHISLE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PREHISLE_REGIONS,
};

static PREHISLEU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gt-u2.2h",
                size: 0x20000,
                crc32: 0xA14F_49BB,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "gt-u3.3h",
                size: 0x20000,
                crc32: 0xF165_757E,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    SHARED_AUDIO_REGION,
    SHARED_CHARS_REGION,
    SHARED_BGTILES_REGION,
    SHARED_FGTILES_REGION,
    SHARED_SPRITES_REGION,
    SHARED_BGTILEMAP_REGION,
    SHARED_UPD_REGION,
];

static PREHISLEU_DESC: RomSetDesc = RomSetDesc {
    shortname: "prehisleu",
    parent: Some("prehisle"),
    bios: None,
    description: "Prehistoric Isle in 1930 (US)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "prehisle",
    screen: PREHISLE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PREHISLEU_REGIONS,
};

static PREHISLEK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gt-k2.2h",
                size: 0x20000,
                crc32: 0xF2D3_544D,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "gt-k3.3h",
                size: 0x20000,
                crc32: 0xEBF7_439B,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    SHARED_AUDIO_REGION,
    RomRegionDesc {
        name: "chars",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gt15k.b15",
            size: 0x08000,
            crc32: 0x4CAD_1451,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    SHARED_BGTILES_REGION,
    SHARED_FGTILES_REGION,
    SHARED_SPRITES_REGION,
    SHARED_BGTILEMAP_REGION,
    SHARED_UPD_REGION,
];

static PREHISLEK_DESC: RomSetDesc = RomSetDesc {
    shortname: "prehislek",
    parent: Some("prehisle"),
    bios: None,
    description: "Wonsido 1930's (Korea)",
    year: "1989",
    manufacturer: "SNK (Victor license)",
    driver_id: "prehisle",
    screen: PREHISLE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PREHISLEK_REGIONS,
};

static GENSITOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "gt-j2.2h",
                size: 0x20000,
                crc32: 0xA2DA_0B6B,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "gt-j3.3h",
                size: 0x20000,
                crc32: 0xC1A0_AE8E,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    SHARED_AUDIO_REGION,
    SHARED_CHARS_REGION,
    SHARED_BGTILES_REGION,
    SHARED_FGTILES_REGION,
    SHARED_SPRITES_REGION,
    SHARED_BGTILEMAP_REGION,
    SHARED_UPD_REGION,
];

static GENSITOU_DESC: RomSetDesc = RomSetDesc {
    shortname: "gensitou",
    parent: Some("prehisle"),
    bios: None,
    description: "Genshitou 1930's (Japan)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "prehisle",
    screen: PREHISLE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GENSITOU_REGIONS,
};

static PREHISLEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "u_h1.bin",
                size: 0x10000,
                crc32: 0x04C1_703B,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "u_h3.bin",
                size: 0x10000,
                crc32: 0x62F0_4CD1,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "u_j2.bin",
                size: 0x10000,
                crc32: 0x7B12_501D,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "u_j3.bin",
                size: 0x10000,
                crc32: 0x2A86_F7C4,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "u_e12.bin",
            size: 0x10000,
            crc32: 0x80A4_C093,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "l_a17.bin",
            size: 0x08000,
            crc32: 0xAC65_2412,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_b17.bin",
                size: 0x10000,
                crc32: 0x65A2_2FFC,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_b16.bin",
                size: 0x10000,
                crc32: 0xB1E1_F527,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_b14.bin",
                size: 0x10000,
                crc32: 0x28E9_4D40,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_b13.bin",
                size: 0x10000,
                crc32: 0x4DBB_557A,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "l_h17.bin",
                size: 0x10000,
                crc32: 0x79C4_2316,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_h15.bin",
                size: 0x10000,
                crc32: 0x50E3_1FB0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_f17.bin",
                size: 0x10000,
                crc32: 0x2AF1_739D,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l_f15.bin",
                size: 0x10000,
                crc32: 0xCAC1_1327,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0xA0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "u_k12.bin",
                size: 0x10000,
                crc32: 0x4B02_15F0,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_k13.bin",
                size: 0x10000,
                crc32: 0x68B8_A698,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j4.bin",
                size: 0x10000,
                crc32: 0x06CE_7B57,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j5.bin",
                size: 0x10000,
                crc32: 0x2EE8_B401,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j7.bin",
                size: 0x10000,
                crc32: 0x3565_6CBC,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j8.bin",
                size: 0x10000,
                crc32: 0x1E7E_9336,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j10.bin",
                size: 0x10000,
                crc32: 0x785B_F046,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j11.bin",
                size: 0x10000,
                crc32: 0xC306_B9FA,
                offset: 0x70000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j12.bin",
                size: 0x10000,
                crc32: 0x5BA5_BBED,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j13.bin",
                size: 0x10000,
                crc32: 0x007D_EE47,
                offset: 0x90000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "l_a6.bin",
            size: 0x10000,
            crc32: 0xE2B9_A44B,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "upd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "u_f14.bin",
                size: 0x10000,
                crc32: 0x2FB3_2933,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u_j14.bin",
                size: 0x10000,
                crc32: 0x32D5_F7C9,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static PREHISLEB_DESC: RomSetDesc = RomSetDesc {
    shortname: "prehisleb",
    parent: Some("prehisle"),
    bios: None,
    description: "Prehistoric Isle in 1930 (World, bootleg)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "prehisle",
    screen: PREHISLE_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: PREHISLEB_REGIONS,
};

/// All parent and clone ROM set manifests for SNK Prehistoric Isle hardware (5 sets).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&PREHISLE_DESC, &PREHISLEU_DESC, &PREHISLEK_DESC, &GENSITOU_DESC, &PREHISLEB_DESC];
