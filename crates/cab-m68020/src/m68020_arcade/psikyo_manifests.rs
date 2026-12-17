//! ROM set manifests for Psikyo SH201B / KA302C / SH403 / SH404 arcade hardware.
//!
//! Audited against MAME `mame0289` `src/mame/psikyo/psikyo.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const SCREEN_VERT: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: 14_318_181.0 / (2.0 * 456.0 * 262.0),
    orientation: Orientation::Rotate270,
};

const SCREEN_HORIZ: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: 14_318_181.0 / (2.0 * 456.0 * 262.0),
    orientation: Orientation::Horizontal,
};

const SCREEN_BOOTLEG_VERT: ScreenSpec =
    ScreenSpec { width: 320, height: 224, refresh_hz: 59.3, orientation: Orientation::Rotate270 };

const SCREEN_BOOTLEG_HORIZ: ScreenSpec =
    ScreenSpec { width: 320, height: 224, refresh_hz: 59.3, orientation: Orientation::Horizontal };

const WORD32_SWAP: RomFlags = RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16);
const WORD16_SWAP: RomFlags = RomFlags::SWAP_16;
const NO_DUMP_OPT: RomFlags = RomFlags::NO_DUMP.with(RomFlags::OPTIONAL);
const BAD_DUMP: RomFlags = RomFlags::BAD_DUMP;

// ---------------------------------------------------------------------------
// Shared ROM regions across clones
// ---------------------------------------------------------------------------

const SAMURAIA_AUDIO: &[RomEntry] = &[RomEntry {
    name: "3-u58.bin",
    offset: 0x00000,
    size: 0x20000,
    crc32: 0x310f_5c76,
    flags: RomFlags::NONE,
}];

const SAMURAIA_SPRITES: &[RomEntry] = &[RomEntry {
    name: "u14.bin",
    offset: 0x000000,
    size: 0x200000,
    crc32: 0x00a5_46cb,
    flags: WORD16_SWAP,
}];

const SAMURAIA_TILES: &[RomEntry] = &[
    RomEntry {
        name: "u34.bin",
        offset: 0x000000,
        size: 0x100000,
        crc32: 0xe6a7_5bd8,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u35.bin",
        offset: 0x100000,
        size: 0x100000,
        crc32: 0xc4ca_0164,
        flags: WORD16_SWAP,
    },
];

const SAMURAIA_ADPCMA: &[RomEntry] = &[RomEntry {
    name: "u68.bin",
    offset: 0x000000,
    size: 0x100000,
    crc32: 0x9a7f_6c34,
    flags: RomFlags::NONE,
}];

const SAMURAIA_LUT: &[RomEntry] = &[RomEntry {
    name: "u11.bin",
    offset: 0x000000,
    size: 0x040000,
    crc32: 0x11a0_4d91,
    flags: RomFlags::NONE,
}];

const GUNBIRD_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "u14.bin",
        offset: 0x000000,
        size: 0x200000,
        crc32: 0x7d7e_8a00,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u24.bin",
        offset: 0x200000,
        size: 0x200000,
        crc32: 0x5e3f_fc9d,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u15.bin",
        offset: 0x400000,
        size: 0x200000,
        crc32: 0xa827_bfb5,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u25.bin",
        offset: 0x600000,
        size: 0x100000,
        crc32: 0xef65_2e0c,
        flags: WORD16_SWAP,
    },
];

const GUNBIRD_TILES: &[RomEntry] = &[RomEntry {
    name: "u33.bin",
    offset: 0x000000,
    size: 0x200000,
    crc32: 0x5449_4e6b,
    flags: WORD16_SWAP,
}];

const GUNBIRD_ADPCMA: &[RomEntry] = &[RomEntry {
    name: "u56.bin",
    offset: 0x000000,
    size: 0x100000,
    crc32: 0x9e07_104d,
    flags: RomFlags::NONE,
}];

const GUNBIRD_ADPCMB: &[RomEntry] = &[RomEntry {
    name: "u64.bin",
    offset: 0x000000,
    size: 0x080000,
    crc32: 0xe187_ed4f,
    flags: RomFlags::NONE,
}];

const GUNBIRD_LUT: &[RomEntry] = &[RomEntry {
    name: "u3.bin",
    offset: 0x000000,
    size: 0x040000,
    crc32: 0x0905_aeb2,
    flags: RomFlags::NONE,
}];

const BTLKROAD_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "u14.bin",
        offset: 0x000000,
        size: 0x200000,
        crc32: 0x282d_89c3,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u24.bin",
        offset: 0x200000,
        size: 0x200000,
        crc32: 0xbbe9_d3d1,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u15.bin",
        offset: 0x400000,
        size: 0x200000,
        crc32: 0xd4d1_b07c,
        flags: WORD16_SWAP,
    },
];

const BTLKROAD_TILES: &[RomEntry] = &[RomEntry {
    name: "u33.bin",
    offset: 0x000000,
    size: 0x200000,
    crc32: 0x4c85_77f1,
    flags: WORD16_SWAP,
}];

const BTLKROAD_ADPCMA: &[RomEntry] = &[RomEntry {
    name: "u56.bin",
    offset: 0x000000,
    size: 0x100000,
    crc32: 0x51d7_3682,
    flags: RomFlags::NONE,
}];

const BTLKROAD_ADPCMB: &[RomEntry] = &[RomEntry {
    name: "u64.bin",
    offset: 0x000000,
    size: 0x080000,
    crc32: 0x0f33_049f,
    flags: RomFlags::NONE,
}];

const BTLKROAD_LUT: &[RomEntry] = &[RomEntry {
    name: "u3.bin",
    offset: 0x000000,
    size: 0x040000,
    crc32: 0x30d5_41ed,
    flags: RomFlags::NONE,
}];

const S1945_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "u20.bin",
        offset: 0x000000,
        size: 0x200000,
        crc32: 0x28a2_7fee,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u22.bin",
        offset: 0x200000,
        size: 0x200000,
        crc32: 0xca15_2a32,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u21.bin",
        offset: 0x400000,
        size: 0x200000,
        crc32: 0xc5d6_0ea9,
        flags: WORD16_SWAP,
    },
    RomEntry {
        name: "u23.bin",
        offset: 0x600000,
        size: 0x200000,
        crc32: 0x4871_0332,
        flags: WORD16_SWAP,
    },
];

const S1945_TILES: &[RomEntry] = &[RomEntry {
    name: "u34.bin",
    offset: 0x000000,
    size: 0x200000,
    crc32: 0xaaf8_3e23,
    flags: WORD16_SWAP,
}];

const S1945_LUT: &[RomEntry] = &[RomEntry {
    name: "u1.bin",
    offset: 0x000000,
    size: 0x040000,
    crc32: 0xdee2_2654,
    flags: RomFlags::NONE,
}];

const S1945_YMF_AUDIO: &[RomEntry] = &[RomEntry {
    name: "3-u63.bin",
    offset: 0x00000,
    size: 0x20000,
    crc32: 0x42d4_0ae1,
    flags: RomFlags::NONE,
}];

const S1945_YMF_SAMPLES: &[RomEntry] = &[RomEntry {
    name: "u61.bin",
    offset: 0x000000,
    size: 0x200000,
    crc32: 0xa839_cf47,
    flags: RomFlags::NONE,
}];

const S1945_MCU_NODUMP: &[RomEntry] =
    &[RomEntry { name: "4-u59.bin", offset: 0x00000, size: 0x01000, crc32: 0, flags: NO_DUMP_OPT }];

const S1945N_AUDIO: &[RomEntry] = &[RomEntry {
    name: "3-u71.bin",
    offset: 0x00000,
    size: 0x20000,
    crc32: 0xe3e3_66bd,
    flags: RomFlags::NONE,
}];

const S1945N_ADPCMA: &[RomEntry] = &[RomEntry {
    name: "u56.bin",
    offset: 0x000000,
    size: 0x100000,
    crc32: 0xfe13_12c2,
    flags: RomFlags::NONE,
}];

const S1945N_ADPCMB: &[RomEntry] = &[RomEntry {
    name: "u64.bin",
    offset: 0x000000,
    size: 0x080000,
    crc32: 0xa44a_4a9b,
    flags: RomFlags::NONE,
}];

const TENGAI_AUDIO: &[RomEntry] = &[RomEntry {
    name: "1-u63.bin",
    offset: 0x00000,
    size: 0x20000,
    crc32: 0x2025_e387,
    flags: RomFlags::NONE,
}];

const TENGAI_MCU: &[RomEntry] = &[RomEntry {
    name: "4.u59",
    offset: 0x00000,
    size: 0x01000,
    crc32: 0xe563_b054,
    flags: RomFlags::OPTIONAL,
}];

const TENGAI_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "u20.bin",
        offset: 0x000000,
        size: 0x200000,
        crc32: 0xed42_ef73,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u22.bin",
        offset: 0x200000,
        size: 0x200000,
        crc32: 0x8d21_caee,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u21.bin",
        offset: 0x400000,
        size: 0x200000,
        crc32: 0xefe3_4eed,
        flags: RomFlags::NONE,
    },
];

const TENGAI_TILES: &[RomEntry] = &[RomEntry {
    name: "u34.bin",
    offset: 0x000000,
    size: 0x400000,
    crc32: 0x2a2e_2eeb,
    flags: RomFlags::NONE,
}];

const TENGAI_YMF: &[RomEntry] = &[
    RomEntry {
        name: "u61.bin",
        offset: 0x000000,
        size: 0x200000,
        crc32: 0xa636_33c5,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u62.bin",
        offset: 0x200000,
        size: 0x200000,
        crc32: 0x3ad0_c357,
        flags: RomFlags::NONE,
    },
];

const TENGAI_LUT: &[RomEntry] = &[RomEntry {
    name: "u1.bin",
    offset: 0x000000,
    size: 0x040000,
    crc32: 0x681d_7d55,
    flags: RomFlags::NONE,
}];

// ---------------------------------------------------------------------------
// Complete 19-set manifest
// ---------------------------------------------------------------------------

/// All 19 audited `mame0289` `psikyo` ROM set descriptors (5 parents + 14 clones).
pub const ROM_SETS: &[RomSetDesc] = &[
    // 1. Samurai Aces / Sengoku Ace (SH201B)
    RomSetDesc {
        shortname: "samuraia",
        parent: None,
        bios: None,
        driver_id: "psikyo",
        description: "Samurai Aces (World)",
        year: "1993",
        manufacturer: "Psikyo (Banpresto license)",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "4-u127.bin",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x8c99_11ca,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "5-u126.bin",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0xd20c_3ef0,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: SAMURAIA_AUDIO,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: SAMURAIA_ADPCMA,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: SAMURAIA_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "samuraiak",
        parent: Some("samuraia"),
        bios: None,
        driver_id: "psikyo",
        description: "Samurai Aces (Korea?)",
        year: "1993",
        manufacturer: "Psikyo (Banpresto license)",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "u127.bin",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0xed4a_3626,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "u126.bin",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x2180_3147,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: SAMURAIA_AUDIO,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: SAMURAIA_ADPCMA,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: SAMURAIA_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "sngkace",
        parent: Some("samuraia"),
        bios: None,
        driver_id: "psikyo",
        description: "Sengoku Ace (Japan, set 1)",
        year: "1993",
        manufacturer: "Psikyo (Banpresto license)",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "1-u127.bin",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x6c45_b2f8,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "2-u126.bin",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x845a_6760,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: SAMURAIA_AUDIO,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: SAMURAIA_ADPCMA,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: SAMURAIA_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "sngkacea",
        parent: Some("samuraia"),
        bios: None,
        driver_id: "psikyo",
        description: "Sengoku Ace (Japan, set 2)",
        year: "1993",
        manufacturer: "Psikyo (Banpresto license)",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "1.-u127.bin",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x3a43_708d,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "2.-u126.bin",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x7aa5_0c46,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: SAMURAIA_AUDIO,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: SAMURAIA_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: SAMURAIA_ADPCMA,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: SAMURAIA_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    // 2. Gunbird (KA302C)
    RomSetDesc {
        shortname: "gunbird",
        parent: None,
        bios: None,
        driver_id: "psikyo",
        description: "Gunbird (World)",
        year: "1994",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "4.u46",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0xb78e_c99d,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "5.u39",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x925f_095d,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "3.u71",
                    offset: 0x00000,
                    size: 0x20000,
                    crc32: 0x2168_e4ba,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x700000,
                fill_byte: 0,
                entries: GUNBIRD_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: GUNBIRD_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: GUNBIRD_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x080000,
                fill_byte: 0,
                entries: GUNBIRD_ADPCMB,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: GUNBIRD_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "gunbirdk",
        parent: Some("gunbird"),
        bios: None,
        driver_id: "psikyo",
        description: "Gunbird (Korea)",
        year: "1994",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "1k.u46",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x745c_ee52,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "2k.u39",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x6696_32fb,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "k3.u71",
                    offset: 0x00000,
                    size: 0x20000,
                    crc32: 0x1199_4055,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x700000,
                fill_byte: 0,
                entries: GUNBIRD_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: GUNBIRD_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: GUNBIRD_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x080000,
                fill_byte: 0,
                entries: GUNBIRD_ADPCMB,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: GUNBIRD_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "gunbirdj",
        parent: Some("gunbird"),
        bios: None,
        driver_id: "psikyo",
        description: "Gunbird (Japan)",
        year: "1994",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "1.u46",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x474a_bd69,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "2.u39",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x3e3e_661f,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "3.u71",
                    offset: 0x00000,
                    size: 0x20000,
                    crc32: 0x2168_e4ba,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x700000,
                fill_byte: 0,
                entries: GUNBIRD_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: GUNBIRD_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: GUNBIRD_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x080000,
                fill_byte: 0,
                entries: GUNBIRD_ADPCMB,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: GUNBIRD_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    // 3. Battle K-Road (KA302C)
    RomSetDesc {
        shortname: "btlkroad",
        parent: None,
        bios: None,
        driver_id: "psikyo",
        description: "Battle K-Road",
        year: "1994",
        manufacturer: "Psikyo",
        screen: SCREEN_HORIZ,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "4-u46.bin",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x8a7a_28b4,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "5-u39.bin",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x9335_61fa,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "3-u71.bin",
                    offset: 0x00000,
                    size: 0x20000,
                    crc32: 0x2241_1fab,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x700000,
                fill_byte: 0,
                entries: BTLKROAD_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: BTLKROAD_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: BTLKROAD_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x080000,
                fill_byte: 0,
                entries: BTLKROAD_ADPCMB,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: BTLKROAD_LUT,
            },
        ],
        players: 2,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "btlkroadk",
        parent: Some("btlkroad"),
        bios: None,
        driver_id: "psikyo",
        description: "Battle K-Road (Korea)",
        year: "1994",
        manufacturer: "Psikyo",
        screen: SCREEN_HORIZ,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "4,dot.u46",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0xe724_d429,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "5,dot.u39",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0xc0d6_5765,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "3,k.u71",
                    offset: 0x00000,
                    size: 0x20000,
                    crc32: 0xe0f0_c597,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x700000,
                fill_byte: 0,
                entries: BTLKROAD_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: BTLKROAD_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: BTLKROAD_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x080000,
                fill_byte: 0,
                entries: BTLKROAD_ADPCMB,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: BTLKROAD_LUT,
            },
        ],
        players: 2,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
    },
    // 4. Strikers 1945 (SH404 / SH403 / Bootleg)
    RomSetDesc {
        shortname: "s1945",
        parent: None,
        bios: None,
        driver_id: "psikyo",
        description: "Strikers 1945 (World)",
        year: "1995",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "2s.u40",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x9b10_062a,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "3s.u41",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0xf87e_871a,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: S1945_YMF_AUDIO,
            },
            RomRegionDesc {
                name: "mcu",
                total_size: 0x001000,
                fill_byte: 0,
                entries: S1945_MCU_NODUMP,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: S1945_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: S1945_TILES,
            },
            RomRegionDesc {
                name: "ymf",
                total_size: 0x400000,
                fill_byte: 0,
                entries: S1945_YMF_SAMPLES,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: S1945_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "s1945a",
        parent: Some("s1945"),
        bios: None,
        driver_id: "psikyo",
        description: "Strikers 1945 (Japan / World)",
        year: "1995",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "4-u40.bin",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x29ff_c217,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "5-u41.bin",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0xc3d3_fb64,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: S1945_YMF_AUDIO,
            },
            RomRegionDesc {
                name: "mcu",
                total_size: 0x001000,
                fill_byte: 0,
                entries: S1945_MCU_NODUMP,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: S1945_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: S1945_TILES,
            },
            RomRegionDesc {
                name: "ymf",
                total_size: 0x400000,
                fill_byte: 0,
                entries: S1945_YMF_SAMPLES,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: S1945_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "s1945j",
        parent: Some("s1945"),
        bios: None,
        driver_id: "psikyo",
        description: "Strikers 1945 (Japan)",
        year: "1995",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "1-u40.bin",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0xc00e_b012,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "2-u41.bin",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x3f5a_134b,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: S1945_YMF_AUDIO,
            },
            RomRegionDesc {
                name: "mcu",
                total_size: 0x001000,
                fill_byte: 0,
                entries: S1945_MCU_NODUMP,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: S1945_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: S1945_TILES,
            },
            RomRegionDesc {
                name: "ymf",
                total_size: 0x400000,
                fill_byte: 0,
                entries: S1945_YMF_SAMPLES,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: S1945_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "s1945n",
        parent: Some("s1945"),
        bios: None,
        driver_id: "psikyo",
        description: "Strikers 1945 (World, unprotected)",
        year: "1995",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "4.u46",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x28fb_8181,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "5.u39",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x8ca0_5f94,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: S1945N_AUDIO,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: S1945_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: S1945_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: S1945N_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x080000,
                fill_byte: 0,
                entries: S1945N_ADPCMB,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: S1945_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "s1945nj",
        parent: Some("s1945"),
        bios: None,
        driver_id: "psikyo",
        description: "Strikers 1945 (Japan, unprotected)",
        year: "1995",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "1-u46.bin",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x9502_8132,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "2-u39.bin",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x3df7_9a16,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: S1945N_AUDIO,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: S1945_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: S1945_TILES,
            },
            RomRegionDesc {
                name: "ymsnd:adpcma",
                total_size: 0x100000,
                fill_byte: 0,
                entries: S1945N_ADPCMA,
            },
            RomRegionDesc {
                name: "ymsnd:adpcmb",
                total_size: 0x080000,
                fill_byte: 0,
                entries: S1945N_ADPCMB,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: S1945_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "s1945k",
        parent: Some("s1945"),
        bios: None,
        driver_id: "psikyo",
        description: "Strikers 1945 (Korea)",
        year: "1995",
        manufacturer: "Psikyo",
        screen: SCREEN_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "10.u40",
                        offset: 0x000000,
                        size: 0x040000,
                        crc32: 0x5a32_af36,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "9.u41",
                        offset: 0x000002,
                        size: 0x040000,
                        crc32: 0x29cc_6d7d,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: S1945_YMF_AUDIO,
            },
            RomRegionDesc {
                name: "mcu",
                total_size: 0x001000,
                fill_byte: 0,
                entries: S1945_MCU_NODUMP,
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: S1945_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: S1945_TILES,
            },
            RomRegionDesc {
                name: "ymf",
                total_size: 0x400000,
                fill_byte: 0,
                entries: S1945_YMF_SAMPLES,
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: S1945_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "s1945bl",
        parent: Some("s1945"),
        bios: None,
        driver_id: "psikyo",
        description: "Strikers 1945 (Hong Kong, bootleg)",
        year: "1995",
        manufacturer: "bootleg",
        screen: SCREEN_BOOTLEG_VERT,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "27c010-1",
                        offset: 0x000000,
                        size: 0x020000,
                        crc32: 0xd336_1536,
                        flags: RomFlags::SKIP_3,
                    },
                    RomEntry {
                        name: "27c010-2",
                        offset: 0x000001,
                        size: 0x020000,
                        crc32: 0x1d19_16b1,
                        flags: RomFlags::SKIP_3,
                    },
                    RomEntry {
                        name: "27c010-3",
                        offset: 0x000002,
                        size: 0x020000,
                        crc32: 0x391e_0387,
                        flags: RomFlags::SKIP_3,
                    },
                    RomEntry {
                        name: "27c010-4",
                        offset: 0x000003,
                        size: 0x020000,
                        crc32: 0x2aeb_cf6b,
                        flags: RomFlags::SKIP_3,
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "rv27c3200.m4",
                        offset: 0x000000,
                        size: 0x400000,
                        crc32: 0x70c8_f72e,
                        flags: RomFlags::NONE,
                    },
                    RomEntry {
                        name: "rv27c3200.m3",
                        offset: 0x400000,
                        size: 0x400000,
                        crc32: 0x0dec_2a8d,
                        flags: RomFlags::NONE,
                    },
                ],
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "rv27c1600.m1",
                    offset: 0x000000,
                    size: 0x200000,
                    crc32: 0xaaf8_3e23,
                    flags: WORD16_SWAP,
                }],
            },
            RomRegionDesc {
                name: "oki1",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "rv27c040.m6",
                    offset: 0x000000,
                    size: 0x080000,
                    crc32: 0xc22e_5b65,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "27c010-b",
                        offset: 0x000000,
                        size: 0x020000,
                        crc32: 0xe38d_5ab7,
                        flags: RomFlags::SKIP_1,
                    },
                    RomEntry {
                        name: "27c010-a",
                        offset: 0x000001,
                        size: 0x020000,
                        crc32: 0xcb8c_65ec,
                        flags: RomFlags::SKIP_1,
                    },
                ],
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    // 5. Tengai / Sengoku Blade (SH404 / Bootleg)
    RomSetDesc {
        shortname: "tengai",
        parent: None,
        bios: None,
        driver_id: "psikyo",
        description: "Tengai (World)",
        year: "1996",
        manufacturer: "Psikyo",
        screen: SCREEN_HORIZ,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "5-u40.bin",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x9008_8195,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "4-u41.bin",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x0d53_196c,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: TENGAI_AUDIO,
            },
            RomRegionDesc { name: "mcu", total_size: 0x001000, fill_byte: 0, entries: TENGAI_MCU },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x600000,
                fill_byte: 0,
                entries: TENGAI_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x400000,
                fill_byte: 0,
                entries: TENGAI_TILES,
            },
            RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: TENGAI_YMF },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: TENGAI_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "tengaij",
        parent: Some("tengai"),
        bios: None,
        driver_id: "psikyo",
        description: "Sengoku Blade: Sengoku Ace Episode II (Japan) / Tengai (World)",
        year: "1996",
        manufacturer: "Psikyo",
        screen: SCREEN_HORIZ,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "2-u40.bin",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0xab6f_e58a,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "3-u41.bin",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x02e4_2e39,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x020000,
                fill_byte: 0,
                entries: TENGAI_AUDIO,
            },
            RomRegionDesc { name: "mcu", total_size: 0x001000, fill_byte: 0, entries: TENGAI_MCU },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x600000,
                fill_byte: 0,
                entries: TENGAI_SPRITES,
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x400000,
                fill_byte: 0,
                entries: TENGAI_TILES,
            },
            RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: TENGAI_YMF },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: TENGAI_LUT,
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
    RomSetDesc {
        shortname: "tengaibl",
        parent: Some("tengai"),
        bios: None,
        driver_id: "psikyo",
        description: "Tengai (bootleg)",
        year: "1996",
        manufacturer: "Psikyo",
        screen: SCREEN_BOOTLEG_HORIZ,
        regions: &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "4_sk000701-upd27c4096.bin",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x1519_c1c4,
                        flags: WORD32_SWAP,
                    },
                    RomEntry {
                        name: "5_sk000701-upd27c4096.bin",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x4f63_8dca,
                        flags: WORD32_SWAP,
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x600000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "u20.bin",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0xed42_ef73,
                        flags: BAD_DUMP,
                    },
                    RomEntry {
                        name: "u22.bin",
                        offset: 0x200000,
                        size: 0x200000,
                        crc32: 0x8d21_caee,
                        flags: BAD_DUMP,
                    },
                    RomEntry {
                        name: "u21.bin",
                        offset: 0x400000,
                        size: 0x200000,
                        crc32: 0xefe3_4eed,
                        flags: BAD_DUMP,
                    },
                ],
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "u34.bin",
                    offset: 0x000000,
                    size: 0x400000,
                    crc32: 0x2a2e_2eeb,
                    flags: BAD_DUMP,
                }],
            },
            RomRegionDesc {
                name: "oki1",
                total_size: 0x080000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "1_sk000701-mx27c4000.bin",
                    offset: 0x00000,
                    size: 0x80000,
                    crc32: 0x769f_4c92,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "oki2",
                total_size: 0x080000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "2_sk000701-mx27c4000.bin",
                    offset: 0x00000,
                    size: 0x80000,
                    crc32: 0xf06f_0a00,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "spritelut",
                total_size: 0x040000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "3_sk000701-tms27c240.bin",
                    offset: 0x00000,
                    size: 0x40000,
                    crc32: 0xcf44_d2ba,
                    flags: RomFlags::NONE,
                }],
            },
        ],
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
    },
];
