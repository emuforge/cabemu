//! Static ROM set manifests for Namco NA-1 / NA-2 (`namcona1`, 13 parents + 13 clones).
//!
//! Generated verbatim from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namcona1.cpp`
//! - `src/mame/namco/namcomcu.cpp`

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Native vertical refresh rate (`60.0 Hz`).
pub const REFRESH_HZ: f64 = 60.0;

const SCREEN_H: ScreenSpec = ScreenSpec {
    width: 304,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_V: ScreenSpec = ScreenSpec {
    width: 304,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

const C69_REGION: RomRegionDesc = RomRegionDesc {
    name: "mcu",
    total_size: 0x4000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "c69.bin",
        size: 0x4000,
        crc32: 0x3491_34D9,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    }],
};

const C70_REGION: RomRegionDesc = RomRegionDesc {
    name: "mcu",
    total_size: 0x4000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "c70.bin",
        size: 0x4000,
        crc32: 0xB401_5F23,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    }],
};

const EMPTY_MASKROM: RomRegionDesc =
    RomRegionDesc { name: "maskrom", total_size: 0x800000, fill_byte: 0x00, entries: &[] };

const fn b16(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_1 }
}

macro_rules! opt_eeprom {
    ($name:expr, $crc32:expr) => {
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0800,
            fill_byte: 0xFF,
            entries: &[RomEntry {
                name: $name,
                size: 0x0800,
                crc32: $crc32,
                offset: 0x0,
                flags: RomFlags::OPTIONAL,
            }],
        }
    };
}

static REGIONS_BKRTMAQ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("mq1-ep0l.bin", 0x000001, 0x080000, 0xF029_BC57),
            b16("mq1-ep0u.bin", 0x000000, 0x080000, 0x4CFF_62B8),
            b16("mq1-ep1l.bin", 0x100001, 0x080000, 0xE3BE_6F4B),
            b16("mq1-ep1u.bin", 0x100000, 0x080000, 0xB44E_31B2),
        ],
    },
    RomRegionDesc {
        name: "maskrom",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            b16("mq1-ma0l.bin", 0x000001, 0x100000, 0x11FE_D35F),
            b16("mq1-ma0u.bin", 0x000000, 0x100000, 0x2344_2AC0),
            b16("mq1-ma1l.bin", 0x200001, 0x100000, 0xFE82_205F),
            b16("mq1-ma1u.bin", 0x200000, 0x100000, 0x0CDB_6BD0),
        ],
    },
    C69_REGION,
];

static REGIONS_CGANGPZL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("cp2-ep0l.4c", 0x000001, 0x080000, 0x8F5C_DCC5),
            b16("cp2-ep0u.4f", 0x000000, 0x080000, 0x3A81_6140),
        ],
    },
    EMPTY_MASKROM,
    opt_eeprom!("eeprom_cgangpzl", 0x5F8D_FE9E),
    C69_REGION,
];

static REGIONS_CGANGPZLJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("cp1-ep0l.4c", 0x000001, 0x080000, 0x2825_F7BA),
            b16("cp1-ep0u.4f", 0x000000, 0x080000, 0x94D7_D6FC),
        ],
    },
    EMPTY_MASKROM,
    opt_eeprom!("eeprom_cgangpzlj", 0xEF5D_DFF2),
    C69_REGION,
];

static REGIONS_EMERALDAJB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("em1-ep0lb.6c", 0x000001, 0x080000, 0xFCD5_5293),
            b16("em1-ep0ub.6f", 0x000000, 0x080000, 0xA52F_00D5),
            b16("em1-ep1l.7c", 0x100001, 0x080000, 0x373C_1C59),
            b16("em1-ep1u.7f", 0x100000, 0x080000, 0x4E96_9152),
        ],
    },
    EMPTY_MASKROM,
    C69_REGION,
];

static REGIONS_EMERALDAJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("em1-ep0l.6c", 0x000001, 0x080000, 0x443F_3FCE),
            b16("em1-ep0u.6f", 0x000000, 0x080000, 0x484A_2A81),
            b16("em1-ep1l.7c", 0x100001, 0x080000, 0x373C_1C59),
            b16("em1-ep1u.7c", 0x100000, 0x080000, 0x4E96_9152),
        ],
    },
    EMPTY_MASKROM,
    C69_REGION,
];

static EXVANIA_MASKROM: RomRegionDesc = RomRegionDesc {
    name: "maskrom",
    total_size: 0x800000,
    fill_byte: 0x00,
    entries: &[
        b16("ex1-ma0l.2c", 0x000001, 0x100000, 0x1792_2CD4),
        b16("ex1-ma0u.2f", 0x000000, 0x100000, 0x93D6_6106),
        b16("ex1-ma1l.3c", 0x200001, 0x100000, 0xE4BB_A6ED),
        b16("ex1-ma1u.3f", 0x200000, 0x100000, 0x04E7_C4B0),
    ],
};

static REGIONS_EXVANIA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("ex2-ep0l.4c", 0x000001, 0x080000, 0xCCF4_6677),
            b16("ex2-ep0u.4f", 0x000000, 0x080000, 0x37B8_D890),
        ],
    },
    EXVANIA_MASKROM,
    opt_eeprom!("eeprom", 0x0F46_389D),
    C69_REGION,
];

static REGIONS_EXVANIAJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("ex1-ep0l.4c", 0x000001, 0x080000, 0x18C1_2015),
            b16("ex1-ep0u.4f", 0x000000, 0x080000, 0x07D0_54D1),
        ],
    },
    EXVANIA_MASKROM,
    opt_eeprom!("eeprom", 0x0F46_389D),
    C69_REGION,
];

static FA_MASKROM: RomRegionDesc = RomRegionDesc {
    name: "maskrom",
    total_size: 0x800000,
    fill_byte: 0x00,
    entries: &[
        b16("fa1-ma0l.2c", 0x000001, 0x100000, 0xA0A9_5E54),
        b16("fa1-ma0u.2f", 0x000000, 0x100000, 0x1D01_35BD),
        b16("fa1-ma1l.3c", 0x200001, 0x100000, 0xC4AD_F0A2),
        b16("fa1-ma1u.3f", 0x200000, 0x100000, 0x9002_97BE),
    ],
};

static REGIONS_FGHTATCK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("fa2-ep0l.4c", 0x000001, 0x080000, 0x8996_DB9C),
            b16("fa2-ep0u.4f", 0x000000, 0x080000, 0x58D5_E090),
            b16("fa1-ep1l.5c", 0x100001, 0x080000, 0xB23A_5B01),
            b16("fa1-ep1u.5f", 0x100000, 0x080000, 0xDE2E_B129),
        ],
    },
    FA_MASKROM,
    C69_REGION,
];

static REGIONS_FA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("fa1-ep0l.4c", 0x000001, 0x080000, 0x182E_EE5C),
            b16("fa1-ep0u.4f", 0x000000, 0x080000, 0x7EA7_830E),
            b16("fa1-ep1l.5c", 0x100001, 0x080000, 0xB23A_5B01),
            b16("fa1-ep1u.5f", 0x100000, 0x080000, 0xDE2E_B129),
        ],
    },
    FA_MASKROM,
    C69_REGION,
];

static SWCOURT_MASKROM: RomRegionDesc = RomRegionDesc {
    name: "maskrom",
    total_size: 0x800000,
    fill_byte: 0x00,
    entries: &[
        b16("sc1-ma0l.2c", 0x000001, 0x100000, 0x3E53_1F5E),
        b16("sc1-ma0u.2f", 0x000000, 0x100000, 0x31E7_6A45),
        b16("sc1-ma1l.3c", 0x200001, 0x100000, 0x8BA3_A4EC),
        b16("sc1-ma1u.3f", 0x200000, 0x100000, 0x252D_C4B7),
    ],
};

static REGIONS_SWCOURT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("sc2-ep0l.4c", 0x000001, 0x080000, 0x5053_A02E),
            b16("sc2-ep0u.4f", 0x000000, 0x080000, 0x7B3F_C7FA),
            b16("sc1-ep1l.5c", 0x100001, 0x080000, 0xFB45_CF5F),
            b16("sc1-ep1u.5f", 0x100000, 0x080000, 0x1CE0_7B15),
        ],
    },
    SWCOURT_MASKROM,
    C69_REGION,
];

static REGIONS_SWCOURTJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("sc1-ep0l.4c", 0x000001, 0x080000, 0x1451_11DD),
            b16("sc1-ep0u.4f", 0x000000, 0x080000, 0xC721_C138),
            b16("sc1-ep1l.5c", 0x100001, 0x080000, 0xFB45_CF5F),
            b16("sc1-ep1u.5f", 0x100000, 0x080000, 0x1CE0_7B15),
        ],
    },
    SWCOURT_MASKROM,
    C69_REGION,
];

static REGIONS_SWCOURTB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("0l0l.4c", 0x000001, 0x080000, 0x669C_9B10),
            b16("0u0u.4f", 0x000000, 0x080000, 0x742F_3DA1),
            b16("1l1l.5c", 0x100001, 0x080000, 0xFB45_CF5F),
            b16("1u.1u.5f", 0x100000, 0x080000, 0x1CE0_7B15),
        ],
    },
    RomRegionDesc {
        name: "maskrom",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            b16("oll.ol.2c", 0x000001, 0x080000, 0xDF09_20EF),
            b16("oul.ou.2f", 0x000000, 0x080000, 0x844C_6A1C),
            b16("olh.ol.2c", 0x100001, 0x080000, 0x0A21_ABEA),
            b16("ouh.ou.2f", 0x100000, 0x080000, 0x6B7C_93F9),
            b16("1ll.1l.3c", 0x200001, 0x080000, 0xF7E3_0277),
            b16("1ul.1u.3f", 0x200000, 0x080000, 0x5F03_C51A),
            b16("1lh.1l.3c", 0x300001, 0x080000, 0x6531_236E),
            b16("1uh.1u.3f", 0x300000, 0x080000, 0xACAE_6746),
        ],
    },
    C69_REGION,
];

static REGIONS_TINKLPIT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("tk1-ep0l.6c", 0x000001, 0x080000, 0xFDCC_AE42),
            b16("tk1-ep0u.6f", 0x000000, 0x080000, 0x62CD_B48C),
            b16("tk1-ep1l.7c", 0x100001, 0x080000, 0x7E90_F104),
            b16("tk1-ep1u.7f", 0x100000, 0x080000, 0x9C0B_70D6),
        ],
    },
    RomRegionDesc {
        name: "maskrom",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            b16("tk1-ma0l.2c", 0x000001, 0x100000, 0xC6B4_E15D),
            b16("tk1-ma0u.2f", 0x000000, 0x100000, 0xA3AD_6F67),
            b16("tk1-ma1l.3c", 0x200001, 0x100000, 0x61CF_B92A),
            b16("tk1-ma1u.3f", 0x200000, 0x100000, 0x54B7_7816),
            b16("tk1-ma2l.4c", 0x400001, 0x100000, 0x0873_11D2),
            b16("tk1-ma2u.4f", 0x400000, 0x100000, 0x5CE2_0C2C),
        ],
    },
    C69_REGION,
];

static REGIONS_EMERALDA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("em2-ep0l.6c", 0x000001, 0x080000, 0xFF14_79DC),
            b16("em2-ep0u.6f", 0x000000, 0x080000, 0xFFE7_50A2),
            b16("em2-ep1l.7c", 0x100001, 0x080000, 0x6C3E_5B53),
            b16("em2-ep1u.7f", 0x100000, 0x080000, 0xDEE1_5A81),
        ],
    },
    EMPTY_MASKROM,
    C70_REGION,
];

static REGIONS_EMERALDAJD: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("em1-ep0ld.6c", 0x000001, 0x080000, 0x988E_B1CB),
            b16("em1-ep0ud.6f", 0x000000, 0x080000, 0x6A16_9B8C),
            b16("em1-ep1l.7c", 0x100001, 0x080000, 0x373C_1C59),
            b16("em1-ep1u.7f", 0x100000, 0x080000, 0x4E96_9152),
        ],
    },
    EMPTY_MASKROM,
    C70_REGION,
];

static KNCKHEAD_MASKROM: RomRegionDesc = RomRegionDesc {
    name: "maskrom",
    total_size: 0x800000,
    fill_byte: 0x00,
    entries: &[
        b16("kh1-ma0l.2c", 0x000001, 0x100000, 0x7B2D_B5DF),
        b16("kh1-ma0u.2f", 0x000000, 0x100000, 0x6983_228B),
        b16("kh1-ma1l.3c", 0x200001, 0x100000, 0xB24F_93E6),
        b16("kh1-ma1u.3f", 0x200000, 0x100000, 0x18A6_0348),
        b16("kh1-ma2l.4c", 0x400001, 0x100000, 0x8206_4EE9),
        b16("kh1-ma2u.4f", 0x400000, 0x100000, 0x17FE_8C3D),
        b16("kh1-ma3l.5c", 0x600001, 0x100000, 0xAD9A_7807),
        b16("kh1-ma3u.5f", 0x600000, 0x100000, 0xEFEB_768D),
    ],
};

static REGIONS_KNCKHEAD: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("kh2-ep0l.6c", 0x000001, 0x080000, 0xB4B8_8077),
            b16("kh2-ep0u.6f", 0x000000, 0x080000, 0xA578_D97E),
            b16("kh1-ep1l.7c", 0x100001, 0x080000, 0x27E6_AB4E),
            b16("kh1-ep1u.7f", 0x100000, 0x080000, 0x487B_2434),
        ],
    },
    KNCKHEAD_MASKROM,
    C70_REGION,
];

static REGIONS_KNCKHEADJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("kh1-ep0l.6c", 0x000001, 0x080000, 0x9466_0BEC),
            b16("kh1-ep0u.6f", 0x000000, 0x080000, 0xAD64_0D69),
            b16("kh1-ep1l.7c", 0x100001, 0x080000, 0x27E6_AB4E),
            b16("kh1-ep1u.7f", 0x100000, 0x080000, 0x487B_2434),
        ],
    },
    KNCKHEAD_MASKROM,
    C70_REGION,
];

static REGIONS_KNCKHEADJP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("2-10_9o.6c", 0x000001, 0x080000, 0x600F_AF17),
            b16("2-10_9e.6f", 0x000000, 0x080000, 0x16CC_C0B0),
            b16("2-10_8o.7c", 0x100001, 0x080000, 0x27E6_AB4E),
            b16("2-10_8e.7f", 0x100000, 0x080000, 0x487B_2434),
        ],
    },
    KNCKHEAD_MASKROM,
    opt_eeprom!("eeprom", 0x9887_5A23),
    C70_REGION,
];

static NUMANATH_MASKROM: RomRegionDesc = RomRegionDesc {
    name: "maskrom",
    total_size: 0x800000,
    fill_byte: 0x00,
    entries: &[
        b16("nm1-ma0l.2c", 0x000001, 0x100000, 0x20FA_AA57),
        b16("nm1-ma0u.2f", 0x000000, 0x100000, 0xED7C_37F2),
        b16("nm1-ma1l.3c", 0x200001, 0x100000, 0x2232_E3B4),
        b16("nm1-ma1u.3f", 0x200000, 0x100000, 0x6CC9_675C),
        b16("nm1-ma2l.4c", 0x400001, 0x100000, 0x208A_BB39),
        b16("nm1-ma2u.4f", 0x400000, 0x100000, 0x03A3_F204),
        b16("nm1-ma3l.5c", 0x600001, 0x100000, 0x42A5_39E9),
        b16("nm1-ma3u.5f", 0x600000, 0x100000, 0xF79E_2112),
    ],
};

static REGIONS_NUMANATH: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("nm2-ep0l.6c", 0x000001, 0x080000, 0xF244_14BB),
            b16("nm2-ep0u.6f", 0x000000, 0x080000, 0x25C4_1616),
            b16("nm1-ep1l.7c", 0x100001, 0x080000, 0x4581_DCB4),
            b16("nm1-ep1u.7f", 0x100000, 0x080000, 0x30CD_589A),
        ],
    },
    NUMANATH_MASKROM,
    C70_REGION,
];

static REGIONS_NUMANATHJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("nm1-ep0l.6c", 0x000001, 0x080000, 0x4398_B898),
            b16("nm1-ep0u.6f", 0x000000, 0x080000, 0xBE90_AA79),
            b16("nm1-ep1l.7c", 0x100001, 0x080000, 0x4581_DCB4),
            b16("nm1-ep1u.7f", 0x100000, 0x080000, 0x30CD_589A),
        ],
    },
    NUMANATH_MASKROM,
    C70_REGION,
];

static REGIONS_QUIZTOU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("qt1ep0l.6c", 0x000001, 0x080000, 0xB680_E543),
            b16("qt1ep0u.6f", 0x000000, 0x080000, 0x143C_5E4D),
            b16("qt1ep1l.7c", 0x100001, 0x080000, 0x33A7_2242),
            b16("qt1ep1u.7f", 0x100000, 0x080000, 0x69F8_76CB),
        ],
    },
    RomRegionDesc {
        name: "maskrom",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            b16("qt1ma0l.2c", 0x000001, 0x100000, 0x5597_F2B9),
            b16("qt1ma0u.2f", 0x000000, 0x100000, 0xF0A4_CB7D),
            b16("qt1ma1l.3c", 0x200001, 0x100000, 0x1B9C_E7A6),
            b16("qt1ma1u.3f", 0x200000, 0x100000, 0x5891_0872),
            b16("qt1ma2l.4c", 0x400001, 0x100000, 0x9473_9917),
            b16("qt1ma2u.4f", 0x400000, 0x100000, 0x6BA5_B893),
            b16("qt1ma3l.5c", 0x600001, 0x100000, 0xAA9D_C6FF),
            b16("qt1ma3u.5f", 0x600000, 0x100000, 0x14A5_A163),
        ],
    },
    opt_eeprom!("eeprom", 0x57A4_78A6),
    C70_REGION,
];

static REGIONS_XDAY2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[
            b16("xds1-mpr0.4b", 0x000001, 0x080000, 0x8353_9AAA),
            b16("xds1-mpr1.8b", 0x000000, 0x080000, 0x468B_36DE),
        ],
    },
    RomRegionDesc {
        name: "maskrom",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            b16("xds1-dat0.4b", 0x000001, 0x200000, 0x42CE_CC8B),
            b16("xds1-dat1.8b", 0x000000, 0x200000, 0xD250_B7E8),
            b16("xds1-dat2.4c", 0x400001, 0x200000, 0x99D7_2A08),
            b16("xds1-dat3.8c", 0x400000, 0x200000, 0x8980_ACC4),
        ],
    },
    C70_REGION,
];

static REGIONS_ZELOS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0xFF,
        entries: &[
            b16("zs1 slp 1b.6c", 0x000001, 0x080000, 0xD71D_F137),
            b16("zs1 slp 0b.6f", 0x000000, 0x080000, 0x5807_EF9E),
        ],
    },
    EMPTY_MASKROM,
    C70_REGION,
];

static REGIONS_ZELOST: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0xFF,
        entries: &[
            b16("zs1 stp 1e.3e", 0x000001, 0x080000, 0x3A59_3D12),
            b16("zs1 stp 0e.6e", 0x000000, 0x080000, 0xE331_F84C),
        ],
    },
    EMPTY_MASKROM,
    opt_eeprom!("eeprom", 0xAC11_7ACC),
    C70_REGION,
];

static REGIONS_BBBINGO: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0xFF,
        entries: &[
            b16("bi1-slp1.6c", 0x000001, 0x080000, 0x07A9_A78D),
            b16("bi1-slp0.6f", 0x000000, 0x080000, 0x9642_B4FA),
        ],
    },
    RomRegionDesc {
        name: "maskrom",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            b16("bi1-slp5.2c", 0x000001, 0x080000, 0xFB3D_BCF2),
            b16("bi1-slp4.2f", 0x000000, 0x080000, 0x82D3_4C59),
            b16("bi1-slp3.3c", 0x200001, 0x080000, 0x4C1F_16C4),
            b16("bi1-slp2.3f", 0x200000, 0x080000, 0xA09C_EF53),
        ],
    },
    C70_REGION,
];

static REGIONS_BBBINGOT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0xFF,
        entries: &[
            b16("bi1 msp1.3e", 0x000001, 0x080000, 0xEA5B_F674),
            b16("bi1 msp0.6e", 0x000000, 0x080000, 0x3E5C_275D),
        ],
    },
    RomRegionDesc {
        name: "maskrom",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            b16("bi1 msp5.3b", 0x000001, 0x080000, 0xFB3D_BCF2),
            b16("bi1 msp4.6b", 0x000000, 0x080000, 0x82D3_4C59),
            b16("bi1 msp3.3c", 0x200001, 0x080000, 0x4C1F_16C4),
            b16("bi1 msp2.6c", 0x200000, 0x080000, 0xA09C_EF53),
        ],
    },
    C70_REGION,
];

macro_rules! na1_set {
    ($short:expr, $parent:expr, $bios:expr, $desc:expr, $year:expr, $mfr:expr, $scr:expr, $players:expr, $buttons:expr, $reg:expr) => {
        RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: $bios,
            description: $desc,
            year: $year,
            manufacturer: $mfr,
            driver_id: "namcona1",
            screen: $scr,
            players: $players,
            buttons: $buttons,
            uses_pointer: false,
            uses_analog: false,
            regions: $reg,
        }
    };
}

/// All static ROM set descriptors for Namco NA-1 / NA-2 (`namcona1`).
pub static ROM_SETS: &[RomSetDesc] = &[
    // NA-1 (C69)
    na1_set!(
        "bkrtmaq",
        None,
        Some("namcoc69"),
        "Bakuretsu Quiz Ma-Q Dai Bouken (Japan)",
        "1992",
        "Namco",
        SCREEN_H,
        2,
        4,
        REGIONS_BKRTMAQ
    ),
    na1_set!(
        "cgangpzl",
        None,
        Some("namcoc69"),
        "Cosmo Gang the Puzzle (US)",
        "1992",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_CGANGPZL
    ),
    na1_set!(
        "cgangpzlj",
        Some("cgangpzl"),
        Some("namcoc69"),
        "Cosmo Gang the Puzzle (Japan)",
        "1992",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_CGANGPZLJ
    ),
    na1_set!(
        "exvania",
        None,
        Some("namcoc69"),
        "Exvania (World)",
        "1992",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_EXVANIA
    ),
    na1_set!(
        "exvaniaj",
        Some("exvania"),
        Some("namcoc69"),
        "Exvania (Japan)",
        "1992",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_EXVANIAJ
    ),
    na1_set!(
        "fghtatck",
        None,
        Some("namcoc69"),
        "Fighter & Attacker (US)",
        "1992",
        "Namco",
        SCREEN_V,
        2,
        3,
        REGIONS_FGHTATCK
    ),
    na1_set!(
        "fa",
        Some("fghtatck"),
        Some("namcoc69"),
        "F/A (Japan)",
        "1992",
        "Namco",
        SCREEN_V,
        2,
        3,
        REGIONS_FA
    ),
    na1_set!(
        "swcourt",
        None,
        Some("namcoc69"),
        "Super World Court (World)",
        "1992",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_SWCOURT
    ),
    na1_set!(
        "swcourtj",
        Some("swcourt"),
        Some("namcoc69"),
        "Super World Court (Japan)",
        "1992",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_SWCOURTJ
    ),
    na1_set!(
        "swcourtb",
        Some("swcourt"),
        Some("namcoc69"),
        "Super World Court (World, bootleg)",
        "1994",
        "bootleg (Playmark?)",
        SCREEN_H,
        4,
        3,
        REGIONS_SWCOURTB
    ),
    na1_set!(
        "emeraldajb",
        Some("emeralda"),
        Some("namcoc69"),
        "Emeraldia (Japan Version B)",
        "1993",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_EMERALDAJB
    ),
    na1_set!(
        "emeraldaj",
        Some("emeralda"),
        Some("namcoc69"),
        "Emeraldia (Japan)",
        "1993",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_EMERALDAJ
    ),
    na1_set!(
        "tinklpit",
        None,
        Some("namcoc69"),
        "Tinkle Pit (Japan)",
        "1993",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_TINKLPIT
    ),
    // NA-2 (C70)
    na1_set!(
        "knckhead",
        None,
        Some("namcoc70"),
        "Knuckle Heads (World)",
        "1992",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_KNCKHEAD
    ),
    na1_set!(
        "knckheadj",
        Some("knckhead"),
        Some("namcoc70"),
        "Knuckle Heads (Japan)",
        "1992",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_KNCKHEADJ
    ),
    na1_set!(
        "knckheadjp",
        Some("knckhead"),
        Some("namcoc70"),
        "Knuckle Heads (Japan, Prototype?)",
        "1992",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_KNCKHEADJP
    ),
    na1_set!(
        "emeralda",
        None,
        Some("namcoc70"),
        "Emeraldia (World)",
        "1993",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_EMERALDA
    ),
    na1_set!(
        "emeraldajd",
        Some("emeralda"),
        Some("namcoc70"),
        "Emeraldia (Japan Version D)",
        "1993",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_EMERALDAJD
    ),
    na1_set!(
        "numanath",
        None,
        Some("namcoc70"),
        "Numan Athletics (World)",
        "1993",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_NUMANATH
    ),
    na1_set!(
        "numanathj",
        Some("numanath"),
        Some("namcoc70"),
        "Numan Athletics (Japan)",
        "1993",
        "Namco",
        SCREEN_H,
        4,
        3,
        REGIONS_NUMANATHJ
    ),
    na1_set!(
        "quiztou",
        None,
        Some("namcoc70"),
        "Nettou! Gekitou! Quiztou!! (Japan)",
        "1993",
        "Namco",
        SCREEN_H,
        4,
        4,
        REGIONS_QUIZTOU
    ),
    na1_set!(
        "xday2",
        None,
        Some("namcoc70"),
        "X-Day 2 (Japan)",
        "1995",
        "Namco",
        SCREEN_H,
        2,
        3,
        REGIONS_XDAY2
    ),
    na1_set!(
        "zelos",
        None,
        Some("namcoc70"),
        "Zelos (Japan, main unit)",
        "1994",
        "Namco",
        SCREEN_H,
        2,
        4,
        REGIONS_ZELOS
    ),
    na1_set!(
        "zelost",
        Some("zelos"),
        Some("namcoc70"),
        "Zelos (Japan, terminal)",
        "1994",
        "Namco",
        SCREEN_H,
        2,
        4,
        REGIONS_ZELOST
    ),
    na1_set!(
        "bbbingo",
        None,
        Some("namcoc70"),
        "Bin Bin Bingo (Japan, main unit)",
        "1996",
        "Namco",
        SCREEN_H,
        2,
        4,
        REGIONS_BBBINGO
    ),
    na1_set!(
        "bbbingot",
        Some("bbbingo"),
        Some("namcoc70"),
        "Bin Bin Bingo (Japan, terminal)",
        "1996",
        "Namco",
        SCREEN_H,
        2,
        4,
        REGIONS_BBBINGOT
    ),
];
