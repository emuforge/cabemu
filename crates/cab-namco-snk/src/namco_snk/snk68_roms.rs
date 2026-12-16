//! Static ROM set manifests for SNK 68000 (`snk68`) games and clones.
//!
//! Extracted from audited MAME `mame0289` (`src/mame/snk/snk68.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const SNK68_SCREEN_H: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 6_000_000.0 / (384.0 * 264.0),
    orientation: Orientation::Horizontal,
};

const SNK68_SCREEN_V: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 6_000_000.0 / (384.0 * 264.0),
    orientation: Orientation::Rotate90,
};

// ---------------------------------------------------------------------------
// Shared ROM regions: P.O.W. - Prisoners of War
// ---------------------------------------------------------------------------

const POW_MAIN_REGION: RomRegionDesc = RomRegionDesc {
    name: "maincpu",
    total_size: 0x40000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "dg1ver1.j14",
            size: 0x20000,
            crc32: 0x8E71_A8AF,
            offset: 0x00000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "dg2ver1.l14",
            size: 0x20000,
            crc32: 0x4287_AFFC,
            offset: 0x00001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const POW_SOUND_REGION: RomRegionDesc = RomRegionDesc {
    name: "soundcpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "dg8.e25",
        size: 0x10000,
        crc32: 0xD1D6_1DA3,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const POW_TILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "dg9.l25",
            size: 0x08000,
            crc32: 0xDF86_4A08,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "dg10.m25",
            size: 0x08000,
            crc32: 0x9E47_0D53,
            offset: 0x08000,
            flags: RomFlags::NONE,
        },
    ],
};

const POW_SPRITES_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "snk88011a.1a",
            size: 0x20000,
            crc32: 0xE70F_D906,
            offset: 0x000000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88015a.2a",
            size: 0x20000,
            crc32: 0x7A90_E957,
            offset: 0x000001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88012a.1b",
            size: 0x20000,
            crc32: 0x628B_1AED,
            offset: 0x040000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88016a.2b",
            size: 0x20000,
            crc32: 0xE40A_6C13,
            offset: 0x040001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88013a.1c",
            size: 0x20000,
            crc32: 0x19DC_8868,
            offset: 0x080000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88017a.2c",
            size: 0x20000,
            crc32: 0xC793_1CC2,
            offset: 0x080001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88014a.1d",
            size: 0x20000,
            crc32: 0x47CD_498B,
            offset: 0x0C0000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88018a.2d",
            size: 0x20000,
            crc32: 0xEED7_2232,
            offset: 0x0C0001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88019a.3a",
            size: 0x20000,
            crc32: 0x1775_B8DD,
            offset: 0x100000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88023a.4a",
            size: 0x20000,
            crc32: 0xADB6_AD68,
            offset: 0x100001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88020a.3b",
            size: 0x20000,
            crc32: 0xF8E7_52EC,
            offset: 0x140000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88024a.4b",
            size: 0x20000,
            crc32: 0xDD41_865A,
            offset: 0x140001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88021a.3c",
            size: 0x20000,
            crc32: 0x27E9_FFFE,
            offset: 0x180000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88025a.4c",
            size: 0x20000,
            crc32: 0x0557_59AD,
            offset: 0x180001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88022a.3d",
            size: 0x20000,
            crc32: 0xAA9C_00D8,
            offset: 0x1C0000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "snk88026a.4d",
            size: 0x20000,
            crc32: 0x9BC2_61C5,
            offset: 0x1C0001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const POW_UPD_REGION: RomRegionDesc = RomRegionDesc {
    name: "upd",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "dg7.d20",
        size: 0x10000,
        crc32: 0xABA9_A9D3,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const POW_PLDS_REGION: RomRegionDesc = RomRegionDesc {
    name: "plds",
    total_size: 0x0100,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "pal20l10.a6",
        size: 0x00CC,
        crc32: 0xC3D9_E729,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    }],
};

static POW_REGIONS: &[RomRegionDesc] = &[
    POW_MAIN_REGION,
    POW_SOUND_REGION,
    POW_TILES_REGION,
    POW_SPRITES_REGION,
    POW_UPD_REGION,
    POW_PLDS_REGION,
];

static POW_DESC: RomSetDesc = RomSetDesc {
    shortname: "pow",
    parent: None,
    bios: None,
    description: "P.O.W. - Prisoners of War (US version 1)",
    year: "1988",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: POW_REGIONS,
};

static POWA_REGIONS: &[RomRegionDesc] = &[
    POW_MAIN_REGION,
    POW_SOUND_REGION,
    POW_TILES_REGION,
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pow8804_w50.4",
                size: 0x80000,
                crc32: 0x18FD_04A3,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow8806_w52.6",
                size: 0x80000,
                crc32: 0x09B6_54E9,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow8803_w49.3",
                size: 0x80000,
                crc32: 0xF687_12A3,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow8805_w51.5",
                size: 0x80000,
                crc32: 0x8595_CF76,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    POW_UPD_REGION,
    POW_PLDS_REGION,
];

static POWA_DESC: RomSetDesc = RomSetDesc {
    shortname: "powa",
    parent: Some("pow"),
    bios: None,
    description: "P.O.W. - Prisoners of War (US version 1, mask ROM sprites)",
    year: "1988",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: POWA_REGIONS,
};

static POWJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1-2",
                size: 0x20000,
                crc32: 0x2F17_BFB0,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2-2",
                size: 0x20000,
                crc32: 0xBAA3_2354,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    POW_SOUND_REGION,
    POW_TILES_REGION,
    POW_SPRITES_REGION,
    POW_UPD_REGION,
    POW_PLDS_REGION,
];

static POWJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "powj",
    parent: Some("pow"),
    bios: None,
    description: "Datsugoku - Prisoners of War (Japan)",
    year: "1988",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: POWJ_REGIONS,
};

static POWBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pow36b.bin",
                size: 0x10000,
                crc32: 0xA4DE_338D,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow35b.bin",
                size: 0x10000,
                crc32: 0xBA40_5691,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow36a.bin",
                size: 0x10000,
                crc32: 0xFA53_460C,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow35a.bin",
                size: 0x10000,
                crc32: 0xA67C_6495,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pow37.bin",
            size: 0x10000,
            crc32: 0x0D22_D25F,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pow34.bin",
                size: 0x08000,
                crc32: 0xDF86_4A08,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pow33.bin",
                size: 0x08000,
                crc32: 0x9E47_0D53,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pow30.bin",
                size: 0x10000,
                crc32: 0x40B4_3C09,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow24.bin",
                size: 0x10000,
                crc32: 0xEFBF_DF59,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow29.bin",
                size: 0x10000,
                crc32: 0x6190_9AA4,
                offset: 0x020000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow23.bin",
                size: 0x10000,
                crc32: 0xEA9A_CA79,
                offset: 0x020001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow28.bin",
                size: 0x10000,
                crc32: 0x81DA_0F09,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow22.bin",
                size: 0x10000,
                crc32: 0x361F_178B,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow27.bin",
                size: 0x10000,
                crc32: 0xF7DB_186C,
                offset: 0x060000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow21.bin",
                size: 0x10000,
                crc32: 0x606F_AB0A,
                offset: 0x060001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow26.bin",
                size: 0x10000,
                crc32: 0xA028_DFDA,
                offset: 0x080000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow20.bin",
                size: 0x10000,
                crc32: 0x06BE_682C,
                offset: 0x080001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow31.bin",
                size: 0x10000,
                crc32: 0xF25E_A217,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow19.bin",
                size: 0x10000,
                crc32: 0x4E7B_2B47,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow25.bin",
                size: 0x10000,
                crc32: 0xA4CF_97D5,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow18.bin",
                size: 0x10000,
                crc32: 0xB70C_603D,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow32.bin",
                size: 0x10000,
                crc32: 0x9FFD_27EA,
                offset: 0x0E0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow17.bin",
                size: 0x10000,
                crc32: 0xC912_91CE,
                offset: 0x0E0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow15.bin",
                size: 0x10000,
                crc32: 0xFFE6_60B2,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow1.bin",
                size: 0x10000,
                crc32: 0x4FC3_1ABE,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow14.bin",
                size: 0x10000,
                crc32: 0x07A0_8711,
                offset: 0x120000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow2.bin",
                size: 0x10000,
                crc32: 0x0BE0_2C0C,
                offset: 0x120001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow13.bin",
                size: 0x10000,
                crc32: 0x3714_7EF2,
                offset: 0x140000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow3.bin",
                size: 0x10000,
                crc32: 0xFE4E_3F95,
                offset: 0x140001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow12.bin",
                size: 0x10000,
                crc32: 0x5708_5EBC,
                offset: 0x160000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow4.bin",
                size: 0x10000,
                crc32: 0x325B_A653,
                offset: 0x160001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow11.bin",
                size: 0x10000,
                crc32: 0x2C90_E2C2,
                offset: 0x180000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow5.bin",
                size: 0x10000,
                crc32: 0x36D6_91E2,
                offset: 0x180001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow10.bin",
                size: 0x10000,
                crc32: 0x6AC5_E036,
                offset: 0x1A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow6.bin",
                size: 0x10000,
                crc32: 0xE6D8_123A,
                offset: 0x1A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow9.bin",
                size: 0x10000,
                crc32: 0x5B1A_1C99,
                offset: 0x1C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow7.bin",
                size: 0x10000,
                crc32: 0x093F_E9C6,
                offset: 0x1C0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow16.bin",
                size: 0x10000,
                crc32: 0xBBC4_D174,
                offset: 0x1E0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "pow8.bin",
                size: 0x10000,
                crc32: 0x7F7C_703E,
                offset: 0x1E0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "msm",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pow38.bin",
            size: 0x10000,
            crc32: 0x72F3_5D38,
            offset: 0x00000,
            flags: RomFlags::OPTIONAL,
        }],
    },
];

static POWBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "powbl",
    parent: Some("pow"),
    bios: None,
    description: "P.O.W. - Prisoners of War (bootleg of US version 1)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: POWBL_REGIONS,
};

// ---------------------------------------------------------------------------
// Shared ROM regions: Street Smart
// ---------------------------------------------------------------------------

const STREETSM_SOUND_REGION: RomRegionDesc = RomRegionDesc {
    name: "soundcpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "s2-5.16c",
        size: 0x10000,
        crc32: 0xCA4B_171E,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const STREETSM_V1_TILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "s2-7.15l",
            size: 0x08000,
            crc32: 0x22BE_DFE5,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "s2-8.15m",
            size: 0x08000,
            crc32: 0x6A1C_70AB,
            offset: 0x08000,
            flags: RomFlags::NONE,
        },
    ],
};

const STREETSM_SPRITES_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "stsmart.900",
            size: 0x80000,
            crc32: 0xA827_9A7E,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "stsmart.902",
            size: 0x80000,
            crc32: 0x2F02_1AA1,
            offset: 0x080000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "stsmart.904",
            size: 0x80000,
            crc32: 0x1673_46F7,
            offset: 0x100000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "stsmart.901",
            size: 0x80000,
            crc32: 0xC305_AF12,
            offset: 0x200000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "stsmart.903",
            size: 0x80000,
            crc32: 0x73C1_6D35,
            offset: 0x280000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "stsmart.905",
            size: 0x80000,
            crc32: 0xA5BE_B4E2,
            offset: 0x300000,
            flags: RomFlags::NONE,
        },
    ],
};

const STREETSM_UPD_REGION: RomRegionDesc = RomRegionDesc {
    name: "upd",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "s2-6.18d",
        size: 0x20000,
        crc32: 0x47DB_1605,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const STREETSM_V1_PLDS_REGION: RomRegionDesc = RomRegionDesc {
    name: "plds",
    total_size: 0x0800,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "a6.1n",
            size: 0x02DD,
            crc32: 0x5869_332C,
            offset: 0x000,
            flags: RomFlags::OPTIONAL,
        },
        RomEntry {
            name: "p-a7.11d",
            size: 0x02DD,
            crc32: 0xE46F_6FCD,
            offset: 0x300,
            flags: RomFlags::OPTIONAL,
        },
        RomEntry {
            name: "p-a8.20m",
            size: 0x0117,
            crc32: 0x6CD7_BEAC,
            offset: 0x600,
            flags: RomFlags::OPTIONAL,
        },
    ],
};

static STREETSM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s2-1ver2.14h",
                size: 0x20000,
                crc32: 0x655F_4773,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "s2-2ver2.14k",
                size: 0x20000,
                crc32: 0xEFAE_4823,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    STREETSM_SOUND_REGION,
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s2-9.25l",
                size: 0x08000,
                crc32: 0x09B6_AC67,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s2-10.25m",
                size: 0x08000,
                crc32: 0x89E4_EE6F,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    STREETSM_SPRITES_REGION,
    STREETSM_UPD_REGION,
    RomRegionDesc {
        name: "plds",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "pl20l10a.1n",
            size: 0x00CC,
            crc32: 0,
            offset: 0x0000,
            flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
        }],
    },
];

static STREETSM_DESC: RomSetDesc = RomSetDesc {
    shortname: "streetsm",
    parent: None,
    bios: None,
    description: "Street Smart (US version 2)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: STREETSM_REGIONS,
};

static STREETSM1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s2-1ver1.9c",
                size: 0x20000,
                crc32: 0xB593_54C5,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "s2-2ver1.10c",
                size: 0x20000,
                crc32: 0xE448_B68B,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    STREETSM_SOUND_REGION,
    STREETSM_V1_TILES_REGION,
    STREETSM_SPRITES_REGION,
    STREETSM_UPD_REGION,
    STREETSM_V1_PLDS_REGION,
];

static STREETSM1_DESC: RomSetDesc = RomSetDesc {
    shortname: "streetsm1",
    parent: Some("streetsm"),
    bios: None,
    description: "Street Smart (US version 1)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: STREETSM1_REGIONS,
};

static STREETSMW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s-smart1.bin",
                size: 0x20000,
                crc32: 0xA1F5_CEAB,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "s-smart2.bin",
                size: 0x20000,
                crc32: 0x263F_615D,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    STREETSM_SOUND_REGION,
    STREETSM_V1_TILES_REGION,
    STREETSM_SPRITES_REGION,
    STREETSM_UPD_REGION,
    STREETSM_V1_PLDS_REGION,
];

static STREETSMW_DESC: RomSetDesc = RomSetDesc {
    shortname: "streetsmw",
    parent: Some("streetsm"),
    bios: None,
    description: "Street Smart (World version 1)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: STREETSMW_REGIONS,
};

static STREETSMJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "s2v1j_01.bin",
                size: 0x20000,
                crc32: 0xF031_413C,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "s2v1j_02.bin",
                size: 0x20000,
                crc32: 0xE403_A40B,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    STREETSM_SOUND_REGION,
    STREETSM_V1_TILES_REGION,
    STREETSM_SPRITES_REGION,
    STREETSM_UPD_REGION,
    STREETSM_V1_PLDS_REGION,
];

static STREETSMJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "streetsmj",
    parent: Some("streetsm"),
    bios: None,
    description: "Street Smart (Japan version 1)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: STREETSMJ_REGIONS,
};

static STREETSMWBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1p.1",
                size: 0x20000,
                crc32: 0xA1F5_CEAB,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2p.2",
                size: 0x20000,
                crc32: 0x263F_615D,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3s.3",
            size: 0x10000,
            crc32: 0xCA4B_171E,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5c.5",
                size: 0x08000,
                crc32: 0x22BE_DFE5,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6c.6",
                size: 0x08000,
                crc32: 0x6A1C_70AB,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "24l.24",
                size: 0x10000,
                crc32: 0x01CD_7AE0,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "15l.15",
                size: 0x10000,
                crc32: 0x9C81_FCBE,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "23l.23",
                size: 0x10000,
                crc32: 0x441C_D7A2,
                offset: 0x020000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "14l.14",
                size: 0x10000,
                crc32: 0x4741_C5AD,
                offset: 0x020001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "22l.22",
                size: 0x10000,
                crc32: 0xE1DA_555C,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "13l.13",
                size: 0x10000,
                crc32: 0x0086_1423,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "21l.21",
                size: 0x10000,
                crc32: 0xF36B_4997,
                offset: 0x060000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "12l.12",
                size: 0x10000,
                crc32: 0xCCAE_D9AA,
                offset: 0x060001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "20l.20",
                size: 0x10000,
                crc32: 0x12BC_66EE,
                offset: 0x080000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "11l.11",
                size: 0x10000,
                crc32: 0x49E5_45A2,
                offset: 0x080001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "19l.19",
                size: 0x10000,
                crc32: 0x8F2F_601D,
                offset: 0x0A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "10l.10",
                size: 0x10000,
                crc32: 0xFE48_6CBF,
                offset: 0x0A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "18l.18",
                size: 0x10000,
                crc32: 0x6AC3_54CB,
                offset: 0x0C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "9l.9",
                size: 0x10000,
                crc32: 0xCF6F_140D,
                offset: 0x0C0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "17l.17",
                size: 0x10000,
                crc32: 0x34AA_51B1,
                offset: 0x0E0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "8l.8",
                size: 0x10000,
                crc32: 0x28F1_BDC4,
                offset: 0x0E0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6l.6",
                size: 0x10000,
                crc32: 0x56EB_C520,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4l.4",
                size: 0x10000,
                crc32: 0x54DC_8DAE,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "5l.5",
                size: 0x10000,
                crc32: 0x9943_CE65,
                offset: 0x120000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3l.3",
                size: 0x10000,
                crc32: 0x596E_388E,
                offset: 0x120001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "16l.16",
                size: 0x10000,
                crc32: 0x7599_DBB5,
                offset: 0x140000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "24r.24",
                size: 0x10000,
                crc32: 0x5809_9EF5,
                offset: 0x140001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "7l.7",
                size: 0x10000,
                crc32: 0xB36D_B591,
                offset: 0x160000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "15r.15",
                size: 0x10000,
                crc32: 0x2E9B_47C5,
                offset: 0x160001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "32r.32",
                size: 0x10000,
                crc32: 0x376F_0976,
                offset: 0x200000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "23r.23",
                size: 0x10000,
                crc32: 0xF5ED_C139,
                offset: 0x200001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "31r.31",
                size: 0x10000,
                crc32: 0x7290_1EA3,
                offset: 0x220000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "22r.22",
                size: 0x10000,
                crc32: 0xF1CD_A176,
                offset: 0x220001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "30r.30",
                size: 0x10000,
                crc32: 0x7084_E2E2,
                offset: 0x240000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "21r.21",
                size: 0x10000,
                crc32: 0x19A6_AD20,
                offset: 0x240001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "29r.29",
                size: 0x10000,
                crc32: 0x9A49_8DAB,
                offset: 0x260000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "20r.20",
                size: 0x10000,
                crc32: 0xEA28_D8E5,
                offset: 0x260001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "28r.28",
                size: 0x10000,
                crc32: 0x3CA4_7063,
                offset: 0x280000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "19r.19",
                size: 0x10000,
                crc32: 0xC108_820F,
                offset: 0x280001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "27r.27",
                size: 0x10000,
                crc32: 0x6986_DB59,
                offset: 0x2A0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "18r.18",
                size: 0x10000,
                crc32: 0xA078_895C,
                offset: 0x2A0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "26r.26",
                size: 0x10000,
                crc32: 0x886A_57EE,
                offset: 0x2C0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "17r.17",
                size: 0x10000,
                crc32: 0xAF1E_58E4,
                offset: 0x2C0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "25r.25",
                size: 0x10000,
                crc32: 0x9FE6_E970,
                offset: 0x2E0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "16r.16",
                size: 0x10000,
                crc32: 0x466B_39B7,
                offset: 0x2E0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "14r.14",
                size: 0x10000,
                crc32: 0xE969_7BD1,
                offset: 0x300000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "12r.12",
                size: 0x10000,
                crc32: 0x8307_F243,
                offset: 0x300001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "13r.13",
                size: 0x10000,
                crc32: 0x3255_AF03,
                offset: 0x320000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "11r.11",
                size: 0x10000,
                crc32: 0x5BAD_15C1,
                offset: 0x320001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "8r.8",
                size: 0x10000,
                crc32: 0x9C52_F1EA,
                offset: 0x340000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "9r.9",
                size: 0x10000,
                crc32: 0x380D_CEE5,
                offset: 0x340001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "7r.7",
                size: 0x10000,
                crc32: 0x0C47_4722,
                offset: 0x360000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "10r.10",
                size: 0x10000,
                crc32: 0x9D61_7689,
                offset: 0x360001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "upd",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "4s.4",
            size: 0x20000,
            crc32: 0x47DB_1605,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pal20l8acns.pal1",
                size: 0x0144,
                crc32: 0xF314_15C9,
                offset: 0x000,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal20l10acns.pal2",
                size: 0x00CC,
                crc32: 0x1CAD_F26D,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal20l10acns.pal3",
                size: 0x00CC,
                crc32: 0xC3D9_E729,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "pal16p8acn.pal4",
                size: 0x0104,
                crc32: 0xE258_B8D6,
                offset: 0x600,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

static STREETSMWBL_DESC: RomSetDesc = RomSetDesc {
    shortname: "streetsmwbl",
    parent: Some("streetsm"),
    bios: None,
    description: "Street Smart (bootleg of World version 1)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: STREETSMWBL_REGIONS,
};

// ---------------------------------------------------------------------------
// Shared ROM regions: Ikari III - The Rescue
// ---------------------------------------------------------------------------

const IKARI3_SOUND_REGION: RomRegionDesc = RomRegionDesc {
    name: "soundcpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "ik3-5.16d",
        size: 0x10000,
        crc32: 0xCE67_06FC,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const IKARI3_TILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "ik3-7.16l",
            size: 0x08000,
            crc32: 0x0B48_04DF,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "ik3-8.16m",
            size: 0x08000,
            crc32: 0x10AB_4E50,
            offset: 0x08000,
            flags: RomFlags::NONE,
        },
    ],
};

const IKARI3_SPRITES_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "ik3-23.bin",
            size: 0x20000,
            crc32: 0xD0FD_5C77,
            offset: 0x000000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-13.bin",
            size: 0x20000,
            crc32: 0x9A56_BD32,
            offset: 0x000001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-22.bin",
            size: 0x20000,
            crc32: 0x4878_D883,
            offset: 0x040000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-12.bin",
            size: 0x20000,
            crc32: 0x0CE6_A10A,
            offset: 0x040001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-21.bin",
            size: 0x20000,
            crc32: 0x50D0_FBF0,
            offset: 0x080000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-11.bin",
            size: 0x20000,
            crc32: 0xE4E2_BE43,
            offset: 0x080001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-20.bin",
            size: 0x20000,
            crc32: 0x9A85_1EFC,
            offset: 0x0C0000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-10.bin",
            size: 0x20000,
            crc32: 0xAC22_2372,
            offset: 0x0C0001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-19.bin",
            size: 0x20000,
            crc32: 0x4EBD_BA89,
            offset: 0x100000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-9.bin",
            size: 0x20000,
            crc32: 0xC339_71C2,
            offset: 0x100001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-14.bin",
            size: 0x20000,
            crc32: 0x453B_EA77,
            offset: 0x200000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-24.bin",
            size: 0x20000,
            crc32: 0xE9B2_6D68,
            offset: 0x200001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-15.bin",
            size: 0x20000,
            crc32: 0x781A_81FC,
            offset: 0x240000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-25.bin",
            size: 0x20000,
            crc32: 0x073B_03F1,
            offset: 0x240001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-16.bin",
            size: 0x20000,
            crc32: 0x80BA_400B,
            offset: 0x280000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-26.bin",
            size: 0x20000,
            crc32: 0x9C61_3561,
            offset: 0x280001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-17.bin",
            size: 0x20000,
            crc32: 0x0CC3_CE4A,
            offset: 0x2C0000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-27.bin",
            size: 0x20000,
            crc32: 0x16DD_227E,
            offset: 0x2C0001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-18.bin",
            size: 0x20000,
            crc32: 0xBA10_6245,
            offset: 0x300000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "ik3-28.bin",
            size: 0x20000,
            crc32: 0x7117_15AE,
            offset: 0x300001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const IKARI3_UPD_REGION: RomRegionDesc = RomRegionDesc {
    name: "upd",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "ik3-6.18e",
        size: 0x20000,
        crc32: 0x59D2_56A4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

static IKARI3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ik3-2-ver1.c10",
                size: 0x20000,
                crc32: 0x1BAE_8023,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-3-ver1.c9",
                size: 0x20000,
                crc32: 0x10E3_8B66,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-1.c8",
                size: 0x10000,
                crc32: 0x47E4_D256,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-4.c12",
                size: 0x10000,
                crc32: 0xA43A_F6B5,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    IKARI3_SOUND_REGION,
    IKARI3_TILES_REGION,
    IKARI3_SPRITES_REGION,
    IKARI3_UPD_REGION,
];

static IKARI3_DESC: RomSetDesc = RomSetDesc {
    shortname: "ikari3",
    parent: None,
    bios: None,
    description: "Ikari III - The Rescue (World version 1, 8-Way Joystick)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: IKARI3_REGIONS,
};

static IKARI3W_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ik_e2.c10",
                size: 0x20000,
                crc32: 0xD0B6_90D3,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik_e3.c9",
                size: 0x20000,
                crc32: 0x11A9_E664,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-1.c8",
                size: 0x10000,
                crc32: 0x47E4_D256,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-4.c12",
                size: 0x10000,
                crc32: 0xA43A_F6B5,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    IKARI3_SOUND_REGION,
    IKARI3_TILES_REGION,
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ikari-880d_t53.d2",
                size: 0x80000,
                crc32: 0x5855_D95E,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ikari-880c_t54.c2",
                size: 0x80000,
                crc32: 0x6D72_8362,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik_12.d1",
                size: 0x20000,
                crc32: 0x4EBD_BA89,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik_11.c1",
                size: 0x20000,
                crc32: 0xC339_71C2,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ikari-880b_t51.b2",
                size: 0x80000,
                crc32: 0xE253_80E6,
                offset: 0x200000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ikari-880a_t52.a2",
                size: 0x80000,
                crc32: 0x8760_7772,
                offset: 0x200001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik_10.b1",
                size: 0x20000,
                crc32: 0xBA10_6245,
                offset: 0x300000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik_9.a1",
                size: 0x20000,
                crc32: 0x7117_15AE,
                offset: 0x300001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    IKARI3_UPD_REGION,
    RomRegionDesc {
        name: "plds",
        total_size: 0x0600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a_pal20l10a.ic1",
                size: 0x00CC,
                crc32: 0x1CAD_F26D,
                offset: 0x000,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "b_pal20l10a.ic3",
                size: 0x00CC,
                crc32: 0xC3D9_E729,
                offset: 0x200,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "c_pal16l8a.ic2",
                size: 0x0104,
                crc32: 0xE258_B8D6,
                offset: 0x400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

static IKARI3W_DESC: RomSetDesc = RomSetDesc {
    shortname: "ikari3w",
    parent: Some("ikari3"),
    bios: None,
    description: "Ikari III - The Rescue (World, Rotary Joystick)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: IKARI3W_REGIONS,
};

static IKARI3U_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ik3-2.c10",
                size: 0x20000,
                crc32: 0xA7B3_4DCD,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-3.c9",
                size: 0x20000,
                crc32: 0x50F2_B83D,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-1.c8",
                size: 0x10000,
                crc32: 0x47E4_D256,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-4.c12",
                size: 0x10000,
                crc32: 0xA43A_F6B5,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ik3-5.15d",
            size: 0x10000,
            crc32: 0xCE67_06FC,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    IKARI3_TILES_REGION,
    IKARI3_SPRITES_REGION,
    IKARI3_UPD_REGION,
];

static IKARI3U_DESC: RomSetDesc = RomSetDesc {
    shortname: "ikari3u",
    parent: Some("ikari3"),
    bios: None,
    description: "Ikari III - The Rescue (US, Rotary Joystick)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: IKARI3U_REGIONS,
};

static IKARI3J_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ik3-2-j.c10",
                size: 0x20000,
                crc32: 0x7B1B_4BE4,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-3-j.c9",
                size: 0x20000,
                crc32: 0x8E6E_2AA9,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-1.c8",
                size: 0x10000,
                crc32: 0x47E4_D256,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-4.c12",
                size: 0x10000,
                crc32: 0xA43A_F6B5,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    IKARI3_SOUND_REGION,
    IKARI3_TILES_REGION,
    IKARI3_SPRITES_REGION,
    IKARI3_UPD_REGION,
];

static IKARI3J_DESC: RomSetDesc = RomSetDesc {
    shortname: "ikari3j",
    parent: Some("ikari3"),
    bios: None,
    description: "Ikari Three (Japan, Rotary Joystick)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: IKARI3J_REGIONS,
};

static IKARI3K_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ik3-2k.c10",
                size: 0x20000,
                crc32: 0xA15D_2222,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-3k.c9",
                size: 0x20000,
                crc32: 0xE3FC_006E,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-1.c8",
                size: 0x10000,
                crc32: 0x47E4_D256,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik3-4.c12",
                size: 0x10000,
                crc32: 0xA43A_F6B5,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    IKARI3_SOUND_REGION,
    RomRegionDesc {
        name: "tiles",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ik3-7k.16l",
                size: 0x08000,
                crc32: 0x8BFB_399B,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ik3-8k.16m",
                size: 0x08000,
                crc32: 0x3F0F_E576,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ikari-880d_t53.d2",
                size: 0x80000,
                crc32: 0x5855_D95E,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ikari-880c_t54.c2",
                size: 0x80000,
                crc32: 0x6D72_8362,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik12.d1",
                size: 0x20000,
                crc32: 0x4EBD_BA89,
                offset: 0x100000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik11.c1",
                size: 0x20000,
                crc32: 0xC339_71C2,
                offset: 0x100001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ikari-880d_t52.b2",
                size: 0x80000,
                crc32: 0xE253_80E6,
                offset: 0x200000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ikari-880c_t51.a2",
                size: 0x80000,
                crc32: 0x8760_7772,
                offset: 0x200001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik10.b1",
                size: 0x20000,
                crc32: 0xBA10_6245,
                offset: 0x300000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ik9.a1",
                size: 0x20000,
                crc32: 0x7117_15AE,
                offset: 0x300001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    IKARI3_UPD_REGION,
];

static IKARI3K_DESC: RomSetDesc = RomSetDesc {
    shortname: "ikari3k",
    parent: Some("ikari3"),
    bios: None,
    description: "Ikari Three (Korea, 8-Way Joystick)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_H,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: IKARI3K_REGIONS,
};

// ---------------------------------------------------------------------------
// Shared ROM regions: SAR - Search And Rescue
// ---------------------------------------------------------------------------

const SEARCHAR_SOUND_REGION: RomRegionDesc = RomRegionDesc {
    name: "soundcpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bh.5",
        size: 0x10000,
        crc32: 0x53E2_FA76,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const SEARCHAR_TILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bh.7",
            size: 0x08000,
            crc32: 0xB0F1_B049,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bh.8",
            size: 0x08000,
            crc32: 0x174D_DBA7,
            offset: 0x08000,
            flags: RomFlags::NONE,
        },
    ],
};

const SEARCHAR_SPRITES_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bh.c1",
            size: 0x80000,
            crc32: 0x1FB8_F0AE,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bh.c3",
            size: 0x80000,
            crc32: 0xFD8B_C407,
            offset: 0x080000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bh.c5",
            size: 0x80000,
            crc32: 0x1D30_ACC3,
            offset: 0x100000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bh.c2",
            size: 0x80000,
            crc32: 0x7C80_3767,
            offset: 0x200000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bh.c4",
            size: 0x80000,
            crc32: 0xEEDE_7C43,
            offset: 0x280000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bh.c6",
            size: 0x80000,
            crc32: 0x9F78_5CD9,
            offset: 0x300000,
            flags: RomFlags::NONE,
        },
    ],
};

const SEARCHAR_UPD_REGION: RomRegionDesc = RomRegionDesc {
    name: "upd",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bh.v1",
        size: 0x20000,
        crc32: 0x07A6_114B,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

static SEARCHAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bhw.2",
                size: 0x20000,
                crc32: 0xE143_0138,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bhw.3",
                size: 0x20000,
                crc32: 0xEE1F_9374,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bhw.1",
                size: 0x20000,
                crc32: 0x62B6_0066,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bhw.4",
                size: 0x20000,
                crc32: 0x16D8_525C,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    SEARCHAR_SOUND_REGION,
    SEARCHAR_TILES_REGION,
    SEARCHAR_SPRITES_REGION,
    SEARCHAR_UPD_REGION,
];

static SEARCHAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "searchar",
    parent: None,
    bios: None,
    description: "SAR - Search And Rescue (World)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: SEARCHAR_REGIONS,
};

static SEARCHARU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bh.2",
                size: 0x20000,
                crc32: 0xC852_E2E2,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bh.3",
                size: 0x20000,
                crc32: 0xBC04_A4A1,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bh.1",
                size: 0x20000,
                crc32: 0xBA9C_A70B,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bh.4",
                size: 0x20000,
                crc32: 0xEABC_5DDF,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    SEARCHAR_SOUND_REGION,
    SEARCHAR_TILES_REGION,
    SEARCHAR_SPRITES_REGION,
    SEARCHAR_UPD_REGION,
];

static SEARCHARU_DESC: RomSetDesc = RomSetDesc {
    shortname: "searcharu",
    parent: Some("searchar"),
    bios: None,
    description: "SAR - Search And Rescue (US)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: SEARCHARU_REGIONS,
};

static SEARCHARJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bh2ver3j.9c",
                size: 0x20000,
                crc32: 0x7EF7_B172,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bh3ver3j.10c",
                size: 0x20000,
                crc32: 0x3FDE_A793,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bhw.1",
                size: 0x20000,
                crc32: 0x62B6_0066,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bhw.4",
                size: 0x20000,
                crc32: 0x16D8_525C,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    SEARCHAR_SOUND_REGION,
    SEARCHAR_TILES_REGION,
    SEARCHAR_SPRITES_REGION,
    SEARCHAR_UPD_REGION,
];

static SEARCHARJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "searcharj",
    parent: Some("searchar"),
    bios: None,
    description: "SAR - Search And Rescue (Japan version 3)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "snk68",
    screen: SNK68_SCREEN_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: SEARCHARJ_REGIONS,
};

/// All parent and clone ROM set manifests for SNK 68000 hardware (17 sets).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &POW_DESC,
    &POWA_DESC,
    &POWJ_DESC,
    &POWBL_DESC,
    &STREETSM_DESC,
    &STREETSM1_DESC,
    &STREETSMW_DESC,
    &STREETSMJ_DESC,
    &STREETSMWBL_DESC,
    &IKARI3_DESC,
    &IKARI3W_DESC,
    &IKARI3U_DESC,
    &IKARI3J_DESC,
    &IKARI3K_DESC,
    &SEARCHAR_DESC,
    &SEARCHARU_DESC,
    &SEARCHARJ_DESC,
];
