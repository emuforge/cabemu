//! Static ROM set manifests for Namco System NB-1 / NB-2 (`namconb1`, 10 parents + 11 clones).
//!
//! Generated verbatim from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namconb1.cpp`
//! - `src/mame/namco/namcomcu.cpp`

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Native vertical refresh rate (`(48.384 MHz / 8) / (384 * 264) = 59.6591 Hz`).
pub const REFRESH_HZ: f64 = (48_384_000.0 / 8.0) / (384.0 * 264.0);

const SCREEN_H: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_V: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

const C75_REGION: RomRegionDesc = RomRegionDesc {
    name: "mcu",
    total_size: 0x4000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "c75.bin",
        size: 0x4000,
        crc32: 0x42F5_39A5,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    }],
};

const fn plain(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

const fn w32(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::GROUP_2_SKIP_2 }
}

const fn b32(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_3 }
}

const fn swap16(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SWAP_16 }
}

const PTBLANK_SPR: RomRegionDesc = RomRegionDesc {
    name: "c355spr",
    total_size: 0x800000,
    fill_byte: 0x00,
    entries: &[
        w32("gn1obj0l.ic1", 0x000000, 0x200000, 0x0672_2DC8),
        w32("gn1obj0u.ic2", 0x000002, 0x200000, 0xFCEF_C909),
        w32("gn1obj1l.ic3", 0x400000, 0x200000, 0x4846_8DF7),
        w32("gn1obj1u.ic4", 0x400002, 0x200000, 0x3109_A071),
    ],
};

const PTBLANK_TMAP: RomRegionDesc = RomRegionDesc {
    name: "c123tmap",
    total_size: 0x400000,
    fill_byte: 0x00,
    entries: &[
        plain("gn1-chr0.8j", 0x000000, 0x100000, 0xA5C6_1246),
        plain("gn1-chr1.9j", 0x100000, 0x100000, 0xC8C5_9772),
        plain("gn1-chr2.10j", 0x200000, 0x100000, 0xDC96_D999),
        plain("gn1-chr3.11j", 0x300000, 0x100000, 0x4352_C308),
    ],
};

const PTBLANK_MASK: RomRegionDesc = RomRegionDesc {
    name: "c123tmap:mask",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[plain("gn1-sha0.5m", 0x00000, 0x80000, 0x86D4_FF85)],
};

const PTBLANK_C352: RomRegionDesc = RomRegionDesc {
    name: "c352",
    total_size: 0x1000000,
    fill_byte: 0x00,
    entries: &[plain("gn1-voi0.5j", 0x000000, 0x200000, 0x0547_7EB7)],
};

const PTBLANK_EEPROM: RomRegionDesc = RomRegionDesc {
    name: "eeprom",
    total_size: 0x0800,
    fill_byte: 0xFF,
    entries: &[RomEntry {
        name: "eeprom",
        size: 0x0800,
        crc32: 0x9576_0D0F,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    }],
};

static REGIONS_PTBLANK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("gn2_mprlb.15b", 0x00002, 0x80000, 0xFE2D_9425),
            w32("gn2_mprub.13b", 0x00000, 0x80000, 0x3BF4_985A),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("gn1-spr0.5b", 0x00000, 0x80000, 0x7177_3811)],
    },
    PTBLANK_C352,
    PTBLANK_SPR,
    PTBLANK_TMAP,
    PTBLANK_MASK,
    PTBLANK_EEPROM,
    C75_REGION,
];

static REGIONS_PTBLANKA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("nr3_spr0.15b", 0x00002, 0x80000, 0xFE2D_9425),
            w32("nr2_spr0.13b", 0x00000, 0x80000, 0x3BF4_985A),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("nr1_spr0.5b", 0x00000, 0x80000, 0xA0BD_E3FB)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("nr4_spr0.5j", 0x000000, 0x200000, 0x0547_7EB7)],
    },
    PTBLANK_SPR,
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("nr5_spr0.8j", 0x000000, 0x100000, 0xA5C6_1246),
            plain("nr6_spr0.9j", 0x100000, 0x100000, 0xC8C5_9772),
            plain("nr7_spr0.10j", 0x200000, 0x100000, 0xDC96_D999),
            plain("nr8_spr0.11j", 0x300000, 0x100000, 0x4352_C308),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("nr9_spr0.5m", 0x00000, 0x80000, 0x86D4_FF85)],
    },
    PTBLANK_EEPROM,
    C75_REGION,
];

static REGIONS_GUNBULETW: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("gn3_mprlb.15b", 0x00002, 0x80000, 0x9260_FCE5),
            w32("gn3_mprub.13b", 0x00000, 0x80000, 0x6C1A_C697),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("gn1-spr0.5b", 0x00000, 0x80000, 0x7177_3811)],
    },
    PTBLANK_C352,
    PTBLANK_SPR,
    PTBLANK_TMAP,
    PTBLANK_MASK,
    PTBLANK_EEPROM,
    C75_REGION,
];

static REGIONS_GUNBULETJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("gn1_mprl.15b", 0x00002, 0x80000, 0xF99E_309E),
            w32("gn1_mpru.13b", 0x00000, 0x80000, 0x72A4_DB07),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("gn1_spr0.5b", 0x00000, 0x20000, 0x6836_BA38)],
    },
    PTBLANK_C352,
    PTBLANK_SPR,
    PTBLANK_TMAP,
    PTBLANK_MASK,
    PTBLANK_EEPROM,
    C75_REGION,
];

const NEBULRAY_C75DATA: RomRegionDesc = RomRegionDesc {
    name: "c75data",
    total_size: 0x80000,
    fill_byte: 0xFF,
    entries: &[plain("nr1-spr0", 0x00000, 0x20000, 0x1CC2_B44B)],
};

const NEBULRAY_C352: RomRegionDesc = RomRegionDesc {
    name: "c352",
    total_size: 0x1000000,
    fill_byte: 0x00,
    entries: &[plain("nr1-voi0", 0x000000, 0x200000, 0x332D_5E26)],
};

const NEBULRAY_SPR: RomRegionDesc = RomRegionDesc {
    name: "c355spr",
    total_size: 0x1000000,
    fill_byte: 0x00,
    entries: &[
        w32("nr1obj0l", 0x000000, 0x200000, 0x0E99_EF46),
        w32("nr1obj0u", 0x000002, 0x200000, 0xFB82_A881),
        w32("nr1obj1l", 0x400000, 0x200000, 0xF7A8_98F0),
        w32("nr1obj1u", 0x400002, 0x200000, 0x49D9_DBD7),
        w32("nr1obj2l", 0x800000, 0x200000, 0xB398_71D1),
        w32("nr1obj2u", 0x800002, 0x200000, 0x8C82_05B1),
        w32("nr1obj3l", 0xC00000, 0x200000, 0xC90D_13AE),
        w32("nr1obj3u", 0xC00002, 0x200000, 0xD591_8C9E),
    ],
};

const NEBULRAY_TMAP: RomRegionDesc = RomRegionDesc {
    name: "c123tmap",
    total_size: 0x400000,
    fill_byte: 0x00,
    entries: &[
        plain("nr1-chr0", 0x000000, 0x100000, 0x8D5B_54EA),
        plain("nr1-chr1", 0x100000, 0x100000, 0xCD21_630C),
        plain("nr1-chr2", 0x200000, 0x100000, 0x70A1_1023),
        plain("nr1-chr3", 0x300000, 0x100000, 0x8F4B_1D51),
    ],
};

const NEBULRAY_MASK: RomRegionDesc = RomRegionDesc {
    name: "c123tmap:mask",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[plain("nr1-sha0", 0x00000, 0x80000, 0xCA66_7E13)],
};

static REGIONS_NEBULRAY: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("nr2_mprl.15b", 0x00002, 0x80000, 0x0431_B6D4),
            w32("nr2_mpru.13b", 0x00000, 0x80000, 0x049B_97CB),
        ],
    },
    NEBULRAY_C75DATA,
    NEBULRAY_C352,
    NEBULRAY_SPR,
    NEBULRAY_TMAP,
    NEBULRAY_MASK,
    C75_REGION,
];

static REGIONS_NEBULRAYJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("nr1_mprl.15b", 0x00002, 0x80000, 0xFAE5_F62C),
            w32("nr1_mpru.13b", 0x00000, 0x80000, 0x42EF_71F9),
        ],
    },
    NEBULRAY_C75DATA,
    NEBULRAY_C352,
    NEBULRAY_SPR,
    NEBULRAY_TMAP,
    NEBULRAY_MASK,
    C75_REGION,
];

static REGIONS_NEBULRAYP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("prgl_1-17.15b", 0x00002, 0x80000, 0x9066_AA9E),
            w32("prgu_1-17.13b", 0x00000, 0x80000, 0xC77F_06D3),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("sprg.5b", 0x00000, 0x80000, 0xE32C_099F)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[
            plain("rom0_e-30.ic5", 0x000000, 0x80000, 0xBEEE_81E6),
            plain("rom1_a1.ic6", 0x080000, 0x80000, 0x91A8_8946),
            plain("rom2_22.ic7", 0x100000, 0x80000, 0xEF49_2D2B),
            plain("rom3_w3.ic8", 0x180000, 0x80000, 0x5D49_00E1),
        ],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[
            b32("a0.1a", 0x000000, 0x80000, 0xE6EC_CA1A),
            b32("b0.1b", 0x000001, 0x80000, 0x004F_6665),
            b32("c0.1c", 0x000002, 0x80000, 0x58CE_8745),
            b32("d0.1d", 0x000003, 0x80000, 0x9491_3C00),
            b32("a1.2a", 0x200000, 0x80000, 0x4681_329B),
            b32("b1.2b", 0x200001, 0x80000, 0x8464_608D),
            b32("c1.2c", 0x200002, 0x80000, 0x8D82_B485),
            b32("d1.2d", 0x200003, 0x80000, 0xF0B1_0FA7),
            b32("a2.3a", 0x400000, 0x80000, 0x0390_8666),
            b32("b2.3b", 0x400001, 0x80000, 0xEBFE_B8D6),
            b32("c2.3c", 0x400002, 0x80000, 0x9B3C_02DC),
            b32("d2.3d", 0x400003, 0x80000, 0x0776_7B77),
            b32("a3.4a", 0x600000, 0x80000, 0xAC65_02A0),
            b32("b3.4b", 0x600001, 0x80000, 0x73EC_A091),
            b32("c3.4c", 0x600002, 0x80000, 0xEA71_8267),
            b32("d3.4d", 0x600003, 0x80000, 0xB22D_1D10),
            b32("a4.5a", 0x800000, 0x80000, 0xC1DA_92B6),
            b32("b4.5b", 0x800001, 0x80000, 0x7B00_567D),
            b32("c4.5c", 0x800002, 0x80000, 0xD46E_F578),
            b32("d4.5d", 0x800003, 0x80000, 0xFFFF_82D9),
            b32("a5.6a", 0xA00000, 0x80000, 0x6B17_1A66),
            b32("b5.6b", 0xA00001, 0x80000, 0xCE57_6891),
            b32("c5.6c", 0xA00002, 0x80000, 0xD04E_BB7A),
            b32("d5.6d", 0xA00003, 0x80000, 0x96AA_1D38),
            b32("a6.7a", 0xC00000, 0x80000, 0xC423_DDD4),
            b32("b6.7b", 0xC00001, 0x80000, 0x4F51_FC57),
            b32("c6.7c", 0xC00002, 0x80000, 0x0C76_3FDB),
            b32("d6.7d", 0xC00003, 0x80000, 0x82D6_CEF2),
            b32("a7.8a", 0xE00000, 0x80000, 0x811C_CD6B),
            b32("b7.8b", 0xE00001, 0x80000, 0x2EE7_5FC6),
            b32("c7.8c", 0xE00002, 0x80000, 0xE221_94FD),
            b32("d7.8d", 0xE00003, 0x80000, 0x4B68_2344),
        ],
    },
    NEBULRAY_TMAP,
    NEBULRAY_MASK,
    C75_REGION,
];

static REGIONS_GSLGR94U: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("gse2mprl.15b", 0x00002, 0x80000, 0xA514_349C),
            w32("gse2mpru.13b", 0x00000, 0x80000, 0xB6AF_D238),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("gse2spr0.bin", 0x00000, 0x20000, 0x17E8_7CFC)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("gse-voi0.bin", 0x000000, 0x200000, 0xD348_0574)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            w32("gseobj0l.bin", 0x000000, 0x200000, 0x5315_20CA),
            w32("gseobj0u.bin", 0x000002, 0x200000, 0xFCC1_283C),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("gse-chr0.bin", 0x000000, 0x100000, 0x9314_085D),
            plain("gse-chr1.bin", 0x100000, 0x100000, 0xC128_A887),
            plain("gse-chr2.bin", 0x200000, 0x100000, 0x48F0_A311),
            plain("gse-chr3.bin", 0x300000, 0x100000, 0xADBD_1F88),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("gse-sha0.bin", 0x00000, 0x80000, 0x6B2B_EABB)],
    },
    C75_REGION,
];

static REGIONS_GSLGR94UA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("prg_l.15b", 0x00002, 0x80000, 0xD41B_1692),
            w32("prg_u.13b", 0x00000, 0x80000, 0x7982_76A0),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("snd_prg_3.bin", 0x00000, 0x80000, 0xD987_1F03)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("voice_3.bin", 0x000000, 0x200000, 0xD348_0574)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            b32("obj_a1_3.1a", 0x000000, 0x80000, 0x19CB_42A0),
            b32("obj_b1_3.1b", 0x000001, 0x80000, 0x3D17_9F07),
            b32("obj_c1_3.1c", 0x000002, 0x80000, 0x9092_2CB0),
            b32("obj_d1_3.1d", 0x000003, 0x80000, 0x5FFB_D032),
            b32("obj_a2_3.2a", 0x200000, 0x80000, 0x9DE6_3C10),
            b32("obj_b2_3.2b", 0x200001, 0x80000, 0x5635_48A0),
            b32("obj_c2.2c", 0x200002, 0x80000, 0x022C_2101),
            b32("obj_d2.2d", 0x200003, 0x80000, 0x1D84_F241),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("chr0.bin", 0x000000, 0x100000, 0x9314_085D),
            plain("chr1.bin", 0x100000, 0x100000, 0xC128_A887),
            plain("chr2.bin", 0x200000, 0x100000, 0x48F0_A311),
            plain("chr3.bin", 0x300000, 0x100000, 0xADBD_1F88),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("shape_3", 0x00000, 0x80000, 0x6B2B_EABB)],
    },
    C75_REGION,
];

static REGIONS_GSLGR94J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("gs41mprl.15b", 0x00002, 0x80000, 0x5759_BDB5),
            w32("gs41mpru.13b", 0x00000, 0x80000, 0x78BD_E1E7),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("gs41spr0.5b", 0x00000, 0x80000, 0x3E2B_6D55)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("gs4voi0.5j", 0x000000, 0x200000, 0xC305_3A90)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            w32("gs4obj0l.bin", 0x000000, 0x200000, 0x3B49_9DA0),
            w32("gs4obj0u.bin", 0x000002, 0x200000, 0x8001_6B50),
            w32("gs4obj1l.bin", 0x400000, 0x200000, 0x1F48_47A7),
            w32("gs4obj1u.bin", 0x400002, 0x200000, 0x49BC_48CD),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("gs4chr0.8j", 0x000000, 0x100000, 0x8C6C_682E),
            plain("gs4chr1.9j", 0x100000, 0x100000, 0x5239_89F7),
            plain("gs4chr2.10j", 0x200000, 0x100000, 0x3756_9559),
            plain("gs4chr3.11j", 0x300000, 0x100000, 0x73CA_58F6),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("gs4sha0.5m", 0x00000, 0x80000, 0x40E7_E6A5)],
    },
    C75_REGION,
];

static REGIONS_GSLUGRSJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("gs1mprl.15b", 0x00002, 0x80000, 0x1E6C_3626),
            w32("gs1mpru.13b", 0x00000, 0x80000, 0xEF35_5179),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("gs1spr0.5b", 0x00000, 0x80000, 0x561E_A20F)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("gs1voi-0.5j", 0x000000, 0x200000, 0x6F82_62AA)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            w32("gs1obj-0.ic1", 0x000000, 0x200000, 0x9A55_238F),
            w32("gs1obj-1.ic2", 0x000002, 0x200000, 0x31C6_6F76),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("gs1chr-0.8j", 0x000000, 0x100000, 0xE7CE_D86A),
            plain("gs1chr-1.9j", 0x100000, 0x100000, 0x1FE4_6749),
            plain("gs1chr-2.10j", 0x200000, 0x100000, 0xF53A_FA20),
            plain("gs1chr-3.11j", 0x300000, 0x100000, 0xB149_D7DA),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("gs1sha-0.5m", 0x00000, 0x80000, 0x8A28_32FE)],
    },
    C75_REGION,
];

static REGIONS_SWS95: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("ss51mprl.bin", 0x00002, 0x80000, 0xC9E0_107D),
            w32("ss51mpru.bin", 0x00000, 0x80000, 0x0D93_D261),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("ss51spr0.bin", 0x00000, 0x80000, 0x71CB_12F5)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("ss51voi0.bin", 0x000000, 0x200000, 0x2740_EC72)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            w32("ss51ob0l.bin", 0x000000, 0x200000, 0xE039_5694),
            w32("ss51ob0u.bin", 0x000002, 0x200000, 0xB074_5CA0),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("ss51chr0.bin", 0x000000, 0x100000, 0x86DD_3280),
            plain("ss51chr1.bin", 0x100000, 0x100000, 0x2BA0_FB9E),
            plain("ss51chr2.bin", 0x200000, 0x100000, 0xCA0E_6C1A),
            plain("ss51chr3.bin", 0x300000, 0x100000, 0x73CA_58F6),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("ss51sha0.bin", 0x00000, 0x80000, 0x3BF4_D081)],
    },
    C75_REGION,
];

static REGIONS_SWS96: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("ss61mprl.bin", 0x00002, 0x80000, 0x06F5_5E73),
            w32("ss61mpru.bin", 0x00000, 0x80000, 0x0ABD_BB83),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("ss61spr0.bin", 0x00000, 0x80000, 0x71CB_12F5)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("ss61voi0.bin", 0x000000, 0x200000, 0x2740_EC72)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            w32("ss61ob0l.bin", 0x000000, 0x200000, 0x579B_19D4),
            w32("ss61ob0u.bin", 0x000002, 0x200000, 0xA69B_BD9E),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("ss61chr0.bin", 0x000000, 0x100000, 0x9D2A_E07B),
            plain("ss61chr1.bin", 0x100000, 0x100000, 0x4DC7_5DA6),
            plain("ss61chr2.bin", 0x200000, 0x100000, 0x1240_704B),
            plain("ss61chr3.bin", 0x300000, 0x100000, 0x0665_81D4),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("ss61sha0.bin", 0x00000, 0x80000, 0xFCEA_A19C)],
    },
    C75_REGION,
];

static REGIONS_SWS97: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("ss71mprl.bin", 0x00002, 0x80000, 0xBD60_B50E),
            w32("ss71mpru.bin", 0x00000, 0x80000, 0x3444_F5A8),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("ss71spr0.bin", 0x00000, 0x80000, 0x71CB_12F5)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("ss71voi0.bin", 0x000000, 0x200000, 0x2740_EC72)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            w32("ss71ob0l.bin", 0x000000, 0x200000, 0x9559_AD44),
            w32("ss71ob0u.bin", 0x000002, 0x200000, 0x4DF4_A722),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("ss71chr0.bin", 0x000000, 0x100000, 0xBD60_6356),
            plain("ss71chr1.bin", 0x100000, 0x100000, 0x4DC7_5DA6),
            plain("ss71chr2.bin", 0x200000, 0x100000, 0x1240_704B),
            plain("ss71chr3.bin", 0x300000, 0x100000, 0x0665_81D4),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("ss71sha0.bin", 0x00000, 0x80000, 0xBE8C_2758)],
    },
    C75_REGION,
];

static REGIONS_VSHOOT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("vsj1mprl.15b", 0x00002, 0x80000, 0x83A6_0D92),
            w32("vsj1mpru.13b", 0x00000, 0x80000, 0xC63E_B92D),
        ],
    },
    RomRegionDesc {
        name: "c75data",
        total_size: 0x80000,
        fill_byte: 0xFF,
        entries: &[plain("vsj1spr0.5b", 0x00000, 0x80000, 0xB0C7_1AA6)],
    },
    RomRegionDesc {
        name: "c352",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: &[plain("vsjvoi-0.5j", 0x000000, 0x200000, 0x0528_C9ED)],
    },
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: &[
            w32("vsjobj0l.ic1", 0x000000, 0x200000, 0xE134_FAA7),
            w32("vsjobj0u.ic2", 0x000002, 0x200000, 0x974D_0714),
            w32("vsjobj1l.ic3", 0x400000, 0x200000, 0xBA46_F967),
            w32("vsjobj1u.ic4", 0x400002, 0x200000, 0x09DA_7E9C),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: &[
            plain("vsjchr-0.8j", 0x000000, 0x100000, 0x2AF8_BA7C),
            plain("vsjchr-1.9j", 0x100000, 0x100000, 0xB789_D53E),
            plain("vsjchr-2.10j", 0x200000, 0x100000, 0x7EF8_0758),
            plain("vsjchr-3.11j", 0x300000, 0x100000, 0x73CA_58F6),
        ],
    },
    RomRegionDesc {
        name: "c123tmap:mask",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[plain("vsjsha-0.5m", 0x00000, 0x80000, 0x7833_5EA4)],
    },
    C75_REGION,
];

// NB-2: The Outfoxies shared regions
const OUTFXIES_C75DATA: RomRegionDesc = RomRegionDesc {
    name: "c75data",
    total_size: 0x80000,
    fill_byte: 0xFF,
    entries: &[plain("ou1spr0.5b", 0x00000, 0x80000, 0x60CE_E566)],
};

const OUTFXIES_C352: RomRegionDesc = RomRegionDesc {
    name: "c352",
    total_size: 0x1000000,
    fill_byte: 0x00,
    entries: &[plain("ou1voi0.6n", 0x000000, 0x200000, 0x2D8F_B271)],
};

const OUTFXIES_TMAP_MASK: RomRegionDesc = RomRegionDesc {
    name: "c123tmap:mask",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[plain("ou1shas.12s", 0x000000, 0x200000, 0x9BCB_0397)],
};

const OUTFXIES_ROZ_MASK: RomRegionDesc = RomRegionDesc {
    name: "c169roz:mask",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[plain("ou1shar.18s", 0x000000, 0x200000, 0xFBB4_8194)],
};

const OUTFXIES_SPR: RomRegionDesc = RomRegionDesc {
    name: "c355spr",
    total_size: 0x2000000,
    fill_byte: 0x00,
    entries: &[
        w32("ou1obj0l.4c", 0x0000000, 0x200000, 0x1B4F_7184),
        w32("ou1obj0u.8c", 0x0000002, 0x200000, 0xD0A6_9794),
        w32("ou1obj1l.4b", 0x0400000, 0x200000, 0x48A9_3E84),
        w32("ou1obj1u.8b", 0x0400002, 0x200000, 0x999D_E386),
        w32("ou1obj2l.4a", 0x0800000, 0x200000, 0x3038_6CD0),
        w32("ou1obj2u.8a", 0x0800002, 0x200000, 0xCCAD_A5F8),
        w32("ou1obj3l.6c", 0x0C00000, 0x200000, 0x5F41_B44E),
        w32("ou1obj3u.9c", 0x0C00002, 0x200000, 0xBC85_2C8E),
        w32("ou1obj4l.6b", 0x1000000, 0x200000, 0x99A5_F9D7),
        w32("ou1obj4u.9b", 0x1000002, 0x200000, 0x70EC_AABB),
    ],
};

const OUTFXIES_ROZ: RomRegionDesc = RomRegionDesc {
    name: "c169roz",
    total_size: 0x600000,
    fill_byte: 0x00,
    entries: &[
        plain("ou1-rot0.3d", 0x000000, 0x200000, 0xA50C_67C8),
        plain("ou1-rot1.3c", 0x200000, 0x200000, 0x1486_6780),
        plain("ou1-rot2.3b", 0x400000, 0x200000, 0x55CC_F3AF),
    ],
};

const OUTFXIES_TMAP: RomRegionDesc = RomRegionDesc {
    name: "c123tmap",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[plain("ou1-scr0.1d", 0x000000, 0x200000, 0xB3B3_F2E9)],
};

const OUTFXIES_DATA: RomRegionDesc = RomRegionDesc {
    name: "data",
    total_size: 0x100000,
    fill_byte: 0x00,
    entries: &[
        swap16("ou1dat0.20a", 0x00000, 0x80000, 0x1A49_AEAD),
        swap16("ou1dat1.20b", 0x80000, 0x80000, 0x63BB_119D),
    ],
};

static REGIONS_OUTFXIES: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("ou2_mprl.11c", 0x00002, 0x80000, 0xF414_A32E),
            w32("ou2_mpru.11d", 0x00000, 0x80000, 0xAB50_83FB),
        ],
    },
    OUTFXIES_C75DATA,
    OUTFXIES_C352,
    OUTFXIES_TMAP_MASK,
    OUTFXIES_ROZ_MASK,
    OUTFXIES_SPR,
    OUTFXIES_ROZ,
    OUTFXIES_TMAP,
    OUTFXIES_DATA,
    C75_REGION,
];

static REGIONS_OUTFXIESJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("ou1_mprl.11c", 0x00002, 0x80000, 0xD3B9_E530),
            w32("ou1_mpru.11d", 0x00000, 0x80000, 0xD983_08FB),
        ],
    },
    OUTFXIES_C75DATA,
    OUTFXIES_C352,
    OUTFXIES_TMAP_MASK,
    OUTFXIES_ROZ_MASK,
    OUTFXIES_SPR,
    OUTFXIES_ROZ,
    OUTFXIES_TMAP,
    OUTFXIES_DATA,
    C75_REGION,
];

static REGIONS_OUTFXIESJA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("ou1_mprl.11c", 0x00002, 0x80000, 0xD3B9_E530),
            w32("ou1_mpru.11d", 0x00000, 0x80000, 0xD983_08FB),
        ],
    },
    OUTFXIES_C75DATA,
    OUTFXIES_C352,
    OUTFXIES_TMAP_MASK,
    OUTFXIES_ROZ_MASK,
    RomRegionDesc {
        name: "c355spr",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: &[
            w32("ou1obj0l.4c", 0x0000000, 0x200000, 0xECF1_35E4),
            w32("ou1obj0u.8c", 0x0000002, 0x200000, 0x229F_E774),
            w32("ou1obj1l.4b", 0x0400000, 0x200000, 0x0B9D_060E),
            w32("ou1obj1u.8b", 0x0400002, 0x200000, 0x34A0_FECA),
            w32("ou1obj2l.4a", 0x0800000, 0x200000, 0x1281_19C4),
            w32("ou1obj2u.8a", 0x0800002, 0x200000, 0xCE74_C385),
            w32("ou1obj3l.6c", 0x0C00000, 0x200000, 0x39D9_AA54),
            w32("ou1obj3u.9c", 0x0C00002, 0x200000, 0x022F_4A73),
            w32("ou1obj4l.6b", 0x1000000, 0x200000, 0xB26F_BB92),
            w32("ou1obj4u.9b", 0x1000002, 0x200000, 0xAD99_607D),
        ],
    },
    RomRegionDesc {
        name: "c169roz",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: &[
            plain("ou1-rot0.3d", 0x000000, 0x200000, 0x3051_1FFB),
            plain("ou1-rot1.3c", 0x200000, 0x200000, 0xF4B6_1C22),
            plain("ou1-rot2.3b", 0x400000, 0x200000, 0xD48B_29D8),
        ],
    },
    RomRegionDesc {
        name: "c123tmap",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: &[plain("ou1-scr0.1d", 0x000000, 0x200000, 0x692B_63F8)],
    },
    OUTFXIES_DATA,
    C75_REGION,
];

static REGIONS_OUTFXIESA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("mprl.11c", 0x00002, 0x80000, 0x22CD_638D),
            w32("mpru.11d", 0x00000, 0x80000, 0xA50F_1CF9),
        ],
    },
    OUTFXIES_C75DATA,
    OUTFXIES_C352,
    OUTFXIES_TMAP_MASK,
    OUTFXIES_ROZ_MASK,
    OUTFXIES_SPR,
    OUTFXIES_ROZ,
    OUTFXIES_TMAP,
    OUTFXIES_DATA,
    C75_REGION,
];

// NB-2: Mach Breakers shared regions
const MACHBRKR_C75DATA: RomRegionDesc = RomRegionDesc {
    name: "c75data",
    total_size: 0x80000,
    fill_byte: 0xFF,
    entries: &[plain("mb1_spr0.5b", 0x00000, 0x80000, 0xD10F_6272)],
};

const MACHBRKR_C352: RomRegionDesc = RomRegionDesc {
    name: "c352",
    total_size: 0x1000000,
    fill_byte: 0x00,
    entries: &[
        plain("mb1_voi0.6n", 0x000000, 0x200000, 0xD363_CA3B),
        plain("mb1_voi0.6n", 0x400000, 0x200000, 0xD363_CA3B),
        plain("mb1_voi1.6p", 0x800000, 0x200000, 0x7E1C_2603),
        plain("mb1_voi1.6p", 0xC00000, 0x200000, 0x7E1C_2603),
    ],
};

const MACHBRKR_TMAP_MASK: RomRegionDesc = RomRegionDesc {
    name: "c123tmap:mask",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[plain("mb1_shas.12s", 0x000000, 0x100000, 0xC51C_614B)],
};

const MACHBRKR_ROZ_MASK: RomRegionDesc = RomRegionDesc {
    name: "c169roz:mask",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[plain("mb1_shar.18s", 0x000000, 0x080000, 0xD932_9B10)],
};

const MACHBRKR_SPR: RomRegionDesc = RomRegionDesc {
    name: "c355spr",
    total_size: 0x2000000,
    fill_byte: 0x00,
    entries: &[
        w32("mb1obj0l.4c", 0x0000000, 0x200000, 0x056E_6B1C),
        w32("mb1obj0u.8c", 0x0000002, 0x200000, 0xE19B_1714),
        w32("mb1obj1l.4b", 0x0400000, 0x200000, 0xAF69_F7F1),
        w32("mb1obj1u.8b", 0x0400002, 0x200000, 0xE8FF_9082),
        w32("mb1obj2l.4a", 0x0800000, 0x200000, 0x3A5C_7379),
        w32("mb1obj2u.8a", 0x0800002, 0x200000, 0xB59C_F5E0),
        w32("mb1obj3l.6c", 0x0C00000, 0x200000, 0x9A76_5D58),
        w32("mb1obj3u.9c", 0x0C00002, 0x200000, 0x5329_C693),
        w32("mb1obj4l.6b", 0x1000000, 0x200000, 0xA650_B05E),
        w32("mb1obj4u.9b", 0x1000002, 0x200000, 0x6D0C_37E9),
    ],
};

const MACHBRKR_ROZ: RomRegionDesc = RomRegionDesc {
    name: "c169roz",
    total_size: 0x400000,
    fill_byte: 0x00,
    entries: &[
        plain("mb1_rot0.3d", 0x000000, 0x200000, 0xBC35_3630),
        plain("mb1_rot1.3c", 0x200000, 0x200000, 0xCF76_88CB),
    ],
};

const MACHBRKR_TMAP: RomRegionDesc = RomRegionDesc {
    name: "c123tmap",
    total_size: 0x600000,
    fill_byte: 0x00,
    entries: &[
        plain("mb1_scr0.1d", 0x000000, 0x200000, 0xC678_D5F3),
        plain("mb1_scr1.1c", 0x200000, 0x200000, 0xFB2B_1939),
        plain("mb1_scr2.1b", 0x400000, 0x200000, 0x0E60_97A5),
    ],
};

const MACHBRKR_DATA: RomRegionDesc = RomRegionDesc {
    name: "data",
    total_size: 0x100000,
    fill_byte: 0x00,
    entries: &[swap16("mb1_dat0.20a", 0x00000, 0x80000, 0xFB2E_3CD1)],
};

static REGIONS_MACHBRKR: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("mb2_mprl.11c", 0x00002, 0x80000, 0x81E2_C566),
            w32("mb2_mpru.11d", 0x00000, 0x80000, 0xE8CC_EC89),
        ],
    },
    MACHBRKR_C75DATA,
    MACHBRKR_C352,
    MACHBRKR_TMAP_MASK,
    MACHBRKR_ROZ_MASK,
    MACHBRKR_SPR,
    MACHBRKR_ROZ,
    MACHBRKR_TMAP,
    MACHBRKR_DATA,
    C75_REGION,
];

static REGIONS_MACHBRKRJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            w32("mb1_mprl.11c", 0x00002, 0x80000, 0x86CF_0644),
            w32("mb1_mpru.11d", 0x00000, 0x80000, 0xFB1F_F916),
        ],
    },
    MACHBRKR_C75DATA,
    MACHBRKR_C352,
    MACHBRKR_TMAP_MASK,
    MACHBRKR_ROZ_MASK,
    MACHBRKR_SPR,
    MACHBRKR_ROZ,
    MACHBRKR_TMAP,
    MACHBRKR_DATA,
    C75_REGION,
];

macro_rules! nb1_set {
    ($short:expr, $parent:expr, $desc:expr, $year:expr, $scr:expr, $players:expr, $buttons:expr, $ptr:expr, $reg:expr) => {
        RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: Some("namcoc75"),
            description: $desc,
            year: $year,
            manufacturer: "Namco",
            driver_id: "namconb1",
            screen: $scr,
            players: $players,
            buttons: $buttons,
            uses_pointer: $ptr,
            uses_analog: $ptr,
            regions: $reg,
        }
    };
}

/// All static ROM set descriptors for Namco System NB-1 / NB-2 (`namconb1`).
pub static ROM_SETS: &[RomSetDesc] = &[
    nb1_set!(
        "nebulray",
        None,
        "Nebulas Ray (World, NR2)",
        "1994",
        SCREEN_V,
        2,
        2,
        false,
        REGIONS_NEBULRAY
    ),
    nb1_set!(
        "nebulrayj",
        Some("nebulray"),
        "Nebulas Ray (Japan, NR1)",
        "1994",
        SCREEN_V,
        2,
        2,
        false,
        REGIONS_NEBULRAYJ
    ),
    nb1_set!(
        "nebulrayp",
        Some("nebulray"),
        "Nebulas Ray (prototype)",
        "1994",
        SCREEN_V,
        2,
        2,
        false,
        REGIONS_NEBULRAYP
    ),
    nb1_set!(
        "ptblank",
        None,
        "Point Blank (World, GN2 Rev B, set 1)",
        "1994",
        SCREEN_H,
        2,
        1,
        true,
        REGIONS_PTBLANK
    ),
    nb1_set!(
        "ptblanka",
        Some("ptblank"),
        "Point Blank (World, GN2 Rev B, set 2)",
        "1994",
        SCREEN_H,
        2,
        1,
        true,
        REGIONS_PTBLANKA
    ),
    nb1_set!(
        "gunbuletj",
        Some("ptblank"),
        "Gun Bullet (Japan, GN1)",
        "1994",
        SCREEN_H,
        2,
        1,
        true,
        REGIONS_GUNBULETJ
    ),
    nb1_set!(
        "gunbuletw",
        Some("ptblank"),
        "Gun Bullet (World, GN3 Rev B)",
        "1994",
        SCREEN_H,
        2,
        1,
        true,
        REGIONS_GUNBULETW
    ),
    nb1_set!(
        "gslugrsj",
        None,
        "Great Sluggers (Japan)",
        "1993",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_GSLUGRSJ
    ),
    nb1_set!(
        "gslgr94u",
        None,
        "Great Sluggers '94",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_GSLGR94U
    ),
    nb1_set!(
        "gslgr94ua",
        Some("gslgr94u"),
        "Great Sluggers '94 (prototype?)",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_GSLGR94UA
    ),
    nb1_set!(
        "gslgr94j",
        Some("gslgr94u"),
        "Great Sluggers '94 (Japan)",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_GSLGR94J
    ),
    nb1_set!(
        "sws95",
        None,
        "Super World Stadium '95 (Japan)",
        "1995",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_SWS95
    ),
    nb1_set!(
        "sws96",
        None,
        "Super World Stadium '96 (Japan)",
        "1996",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_SWS96
    ),
    nb1_set!(
        "sws97",
        None,
        "Super World Stadium '97 (Japan)",
        "1997",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_SWS97
    ),
    nb1_set!(
        "vshoot",
        None,
        "J-League Soccer V-Shoot (Japan)",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_VSHOOT
    ),
    nb1_set!(
        "outfxies",
        None,
        "The Outfoxies (World, OU2)",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_OUTFXIES
    ),
    nb1_set!(
        "outfxiesj",
        Some("outfxies"),
        "The Outfoxies (Japan, OU1)",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_OUTFXIESJ
    ),
    nb1_set!(
        "outfxiesja",
        Some("outfxies"),
        "The Outfoxies (Japan, OU1, alternate GFX ROMs)",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_OUTFXIESJA
    ),
    nb1_set!(
        "outfxiesa",
        Some("outfxies"),
        "The Outfoxies (Korea?)",
        "1994",
        SCREEN_H,
        2,
        3,
        false,
        REGIONS_OUTFXIESA
    ),
    nb1_set!(
        "machbrkr",
        None,
        "Mach Breakers (World, MB2)",
        "1995",
        SCREEN_H,
        4,
        3,
        false,
        REGIONS_MACHBRKR
    ),
    nb1_set!(
        "machbrkrj",
        Some("machbrkr"),
        "Mach Breakers - Numan Athletics 2 (Japan, MB1)",
        "1995",
        SCREEN_H,
        4,
        3,
        false,
        REGIONS_MACHBRKRJ
    ),
];
