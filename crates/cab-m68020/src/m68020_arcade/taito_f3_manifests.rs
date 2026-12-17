//! ROM set manifests for Taito F3 Package System (`taito_f3`).
//!
//! Audited against MAME `mame0289` `src/mame/taito/taito_f3.cpp` (BSD-3-Clause).
//! All 100 sets (35 parents + 65 clones, including `spcinvdj` whose parent
//! `spacedx` lives in `cab-taito`) are registered with exact ROM filenames,
//! sizes, offsets, load flags, and CRC-32 checksums.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const REFRESH_HZ: f64 = 58.97;

const SCREEN_232_H: ScreenSpec = ScreenSpec {
    width: 320,
    height: 232,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_224_H: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_224_ROT90: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

const SCREEN_224_ROT270: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const SCREEN_232_ROT270: ScreenSpec = ScreenSpec {
    width: 320,
    height: 232,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const NONE: RomFlags = RomFlags::NONE;
const SKIP1: RomFlags = RomFlags::SKIP_1;
const SKIP3: RomFlags = RomFlags::SKIP_3;
const G2S2: RomFlags = RomFlags::GROUP_2_SKIP_2;
const SWAP16: RomFlags = RomFlags::SWAP_16;
const FILL: RomFlags = RomFlags::FILL;
const OPT: RomFlags = RomFlags::OPTIONAL;

macro_rules! main4 {
    ($n0:expr, $c0:expr, $n1:expr, $c1:expr, $n2:expr, $c2:expr, $n3:expr, $c3:expr, $sz:expr) => {
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x200000,
            fill_byte: 0,
            entries: &[
                RomEntry { name: $n0, offset: 0x000000, size: $sz, crc32: $c0, flags: SKIP3 },
                RomEntry { name: $n1, offset: 0x000001, size: $sz, crc32: $c1, flags: SKIP3 },
                RomEntry { name: $n2, offset: 0x000002, size: $sz, crc32: $c2, flags: SKIP3 },
                RomEntry { name: $n3, offset: 0x000003, size: $sz, crc32: $c3, flags: SKIP3 },
            ],
        }
    };
}

macro_rules! aud2 {
    ($total:expr, $n0:expr, $c0:expr, $n1:expr, $c1:expr, $sz:expr) => {
        RomRegionDesc {
            name: "taito_en:audiocpu",
            total_size: $total,
            fill_byte: 0,
            entries: &[
                RomEntry { name: $n0, offset: 0x100000, size: $sz, crc32: $c0, flags: SKIP1 },
                RomEntry { name: $n1, offset: 0x100001, size: $sz, crc32: $c1, flags: SKIP1 },
            ],
        }
    };
}

// ---------------------------------------------------------------------------
// Shared GFX / Audio / EEPROM region slices
// ---------------------------------------------------------------------------

const RINGRAGE_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d21-02.66",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xfacd_3a02,
            flags: SKIP1,
        },
        RomEntry {
            name: "d21-03.67",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0x6f65_3e68,
            flags: SKIP1,
        },
    ],
};
const RINGRAGE_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d21-04.68",
        offset: 0,
        size: 0x200000,
        crc32: 0x9dcd_ceca,
        flags: NONE,
    }],
};
const RINGRAGE_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d21-06.49",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0x92d4_a720,
            flags: G2S2,
        },
        RomEntry {
            name: "d21-07.50",
            offset: 0x000002,
            size: 0x080000,
            crc32: 0x6da6_96e9,
            flags: G2S2,
        },
    ],
};
const RINGRAGE_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x080000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d21-08.51",
        offset: 0,
        size: 0x080000,
        crc32: 0xa0d9_5be9,
        flags: NONE,
    }],
};
const RINGRAGE_AUD: RomRegionDesc =
    aud2!(0x140000, "d21-18.5", 0x133b_55d0, "d21-19.6", 0x1f98_908f, 0x20000);
const RINGRAGE_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d21-01.17",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x1fb6_f07d,
            flags: SKIP1,
        },
        RomEntry {
            name: "d21-05.18",
            offset: 0x600000,
            size: 0x100000,
            crc32: 0xed89_4fe1,
            flags: SKIP1,
        },
    ],
};

const ARABIANM_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d29-03.ic66",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xaeaf_f456,
            flags: SKIP1,
        },
        RomEntry {
            name: "d29-04.ic67",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0x0171_1cfe,
            flags: SKIP1,
        },
    ],
};
const ARABIANM_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d29-05.ic68",
        offset: 0,
        size: 0x100000,
        crc32: 0x9b5f_7a17,
        flags: NONE,
    }],
};
const ARABIANM_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d29-06.ic49",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0xeea0_7bf3,
            flags: G2S2,
        },
        RomEntry {
            name: "d29-07.ic50",
            offset: 0x000002,
            size: 0x080000,
            crc32: 0xdb3c_094d,
            flags: G2S2,
        },
    ],
};
const ARABIANM_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x080000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d29-08.ic51",
        offset: 0,
        size: 0x080000,
        crc32: 0xd756_2851,
        flags: NONE,
    }],
};
const ARABIANM_AUD: RomRegionDesc =
    aud2!(0x140000, "d29-18.ic5", 0xd977_80df, "d29-19.ic6", 0xb1ad_365c, 0x20000);
const ARABIANM_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d29-01.ic17",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x545a_c4b3,
            flags: SKIP1,
        },
        RomEntry {
            name: "d29-02.ic18",
            offset: 0x600000,
            size: 0x100000,
            crc32: 0xed89_4fe1,
            flags: SKIP1,
        },
    ],
};

const RIDINGF_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d34-01.66",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x7974_e6aa,
            flags: SKIP1,
        },
        RomEntry {
            name: "d34-02.67",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0xf442_2370,
            flags: SKIP1,
        },
    ],
};
const RIDINGF_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d34-05.49",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0x72e3_ee4b,
            flags: G2S2,
        },
        RomEntry {
            name: "d34-06.50",
            offset: 0x000002,
            size: 0x080000,
            crc32: 0xedc9_b9f3,
            flags: G2S2,
        },
    ],
};
const RIDINGF_AUD: RomRegionDesc =
    aud2!(0x140000, "d34-07.5", 0x6723_9e2b, "d34-08.6", 0x2cf2_0323, 0x20000);
const RIDINGF_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d34-03.17",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xe534_ef74,
            flags: SKIP1,
        },
        RomEntry {
            name: "d34-04.18",
            offset: 0x600000,
            size: 0x100000,
            crc32: 0xed89_4fe1,
            flags: SKIP1,
        },
    ],
};

// Grid Seeker: d40_04.rom is loaded intact into sprites_patch so its 1 MiB CRC matches,
// and TaitoF3Driver::new overlays its first 512 KiB into odd bytes sprites[0x100001..0x1FFFFF].
const GSEEKER_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d40_03.rom",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xbcd7_0efc,
            flags: SKIP1,
        },
        RomEntry {
            name: "d40_15.rom",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0x5055_5125,
            flags: SKIP1,
        },
        RomEntry {
            name: "d40_16.rom",
            offset: 0x000001,
            size: 0x080000,
            crc32: 0x3f9b_be1e,
            flags: SKIP1,
        },
    ],
};
const GSEEKER_SPR_PATCH: RomRegionDesc = RomRegionDesc {
    name: "sprites_patch",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d40_04.rom",
        offset: 0,
        size: 0x100000,
        crc32: 0xcd2a_c666,
        flags: NONE,
    }],
};
const GSEEKER_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d40_05.rom",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xbe6e_ec8f,
            flags: G2S2,
        },
        RomEntry {
            name: "d40_06.rom",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0xa822_abe4,
            flags: G2S2,
        },
    ],
};
const GSEEKER_AUD: RomRegionDesc =
    aud2!(0x140000, "d40_07.rom", 0x7e9b_26c2, "d40_08.rom", 0x9c92_6a28, 0x20000);
const GSEEKER_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d40_01.rom",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xee31_2e95,
            flags: SKIP1,
        },
        RomEntry {
            name: "d40_02.rom",
            offset: 0x600000,
            size: 0x100000,
            crc32: 0xed89_4fe1,
            flags: SKIP1,
        },
    ],
};
const GSEEKER_NV: RomRegionDesc = RomRegionDesc {
    name: "eeprom",
    total_size: 0x80,
    fill_byte: 0xFF,
    entries: &[RomEntry {
        name: "gseeker.nv",
        offset: 0,
        size: 0x80,
        crc32: 0x3e24_cc80,
        flags: OPT,
    }],
};

// Shared D49 Football GFX/Audio (cupfinal, hthero93*, scfinals*, intcup94, hthero94)
const D49_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x600000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d49-01.12",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x1dc8_9f1c,
            flags: SKIP1,
        },
        RomEntry {
            name: "d49-02.8",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0x1e4c_374f,
            flags: SKIP1,
        },
        RomEntry {
            name: "d49-06.11",
            offset: 0x400000,
            size: 0x100000,
            crc32: 0x71ef_4ee1,
            flags: SKIP1,
        },
        RomEntry {
            name: "d49-07.7",
            offset: 0x400001,
            size: 0x100000,
            crc32: 0xe565_5b8f,
            flags: SKIP1,
        },
    ],
};
const D49_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x300000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d49-03.4",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xcf9a_8727,
            flags: NONE,
        },
        RomEntry {
            name: "d49-08.3",
            offset: 0x200000,
            size: 0x100000,
            crc32: 0x7d3c_6536,
            flags: NONE,
        },
    ],
};
const D49_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d49-09.47",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0x257e_de01,
            flags: G2S2,
        },
        RomEntry {
            name: "d49-10.45",
            offset: 0x000002,
            size: 0x080000,
            crc32: 0xf587_b787,
            flags: G2S2,
        },
    ],
};
const D49_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x080000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d49-11.43",
        offset: 0,
        size: 0x080000,
        crc32: 0x1131_8b26,
        flags: NONE,
    }],
};
const D49_AUD: RomRegionDesc =
    aud2!(0x140000, "d49-17.32", 0xf205_8eba, "d49-18.33", 0xa0fd_d270, 0x20000);
const D49_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d49-04.38",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x44b3_65a9,
            flags: SKIP1,
        },
        RomEntry {
            name: "d49-05.41",
            offset: 0x600000,
            size: 0x100000,
            crc32: 0xed89_4fe1,
            flags: SKIP1,
        },
    ],
};

const TRSTAR_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x600000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d53-03.45",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x91b6_6145,
            flags: SKIP1,
        },
        RomEntry {
            name: "d53-04.46",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0xac3a_5e80,
            flags: SKIP1,
        },
        RomEntry {
            name: "d53-06.64",
            offset: 0x400000,
            size: 0x100000,
            crc32: 0xf4ba_c410,
            flags: SKIP1,
        },
        RomEntry {
            name: "d53-07.65",
            offset: 0x400001,
            size: 0x100000,
            crc32: 0x2f47_73c3,
            flags: SKIP1,
        },
    ],
};
const TRSTAR_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x300000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d53-05.47",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xb9b6_8b15,
            flags: NONE,
        },
        RomEntry {
            name: "d53-08.66",
            offset: 0x200000,
            size: 0x100000,
            crc32: 0xad13_a1ee,
            flags: NONE,
        },
    ],
};
const TRSTAR_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d53-09.48",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x6905_54d3,
            flags: G2S2,
        },
        RomEntry {
            name: "d53-10.49",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0x0ec0_5dc5,
            flags: G2S2,
        },
    ],
};
const TRSTAR_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d53-11.50",
        offset: 0,
        size: 0x100000,
        crc32: 0x39c0_a546,
        flags: NONE,
    }],
};
const TRSTAR_AUD: RomRegionDesc =
    aud2!(0x140000, "d53-13.10", 0x877f_0361, "d53-14.23", 0xa866_4867, 0x20000);
const TRSTAR_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d53-01.2",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x28fd_2d9b,
            flags: SKIP1,
        },
        RomEntry {
            name: "d53-02.3",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0x8bd4_367a,
            flags: SKIP1,
        },
    ],
};

const GUNLOCK_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d66-03.ic45",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xe7a4_a491,
            flags: SKIP1,
        },
        RomEntry {
            name: "d66-04.ic46",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0xc1c7_aaa7,
            flags: SKIP1,
        },
    ],
};
const GUNLOCK_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d66-05.ic47",
        offset: 0,
        size: 0x100000,
        crc32: 0xa3ce_fe04,
        flags: NONE,
    }],
};
const GUNLOCK_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d66-06.ic48",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xb3d8_126d,
            flags: G2S2,
        },
        RomEntry {
            name: "d66-07.ic49",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0xa6da_9be7,
            flags: G2S2,
        },
    ],
};
const GUNLOCK_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d66-08.ic50",
        offset: 0,
        size: 0x100000,
        crc32: 0x9959_f30b,
        flags: NONE,
    }],
};
const GUNLOCK_AUD: RomRegionDesc =
    aud2!(0x180000, "d66-23.ic10", 0x57fb_7c49, "d66-22.ic23", 0x83dd_7f9b, 0x40000);
const GUNLOCK_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d66-01.ic2",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x58c9_2efa,
            flags: SKIP1,
        },
        RomEntry {
            name: "d66-02.ic3",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xdcda_faab,
            flags: SKIP1,
        },
    ],
};

const LIGHTBR_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x600000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d69-06.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xcb4a_ac81,
            flags: SKIP1,
        },
        RomEntry {
            name: "d69-07.bin",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0xb749_f984,
            flags: SKIP1,
        },
        RomEntry {
            name: "d69-09.bin",
            offset: 0x400000,
            size: 0x100000,
            crc32: 0xa96c_19b8,
            flags: SKIP1,
        },
        RomEntry {
            name: "d69-10.bin",
            offset: 0x400001,
            size: 0x100000,
            crc32: 0x36aa_80c6,
            flags: SKIP1,
        },
    ],
};
const LIGHTBR_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x300000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d69-08.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x5b68_d7d8,
            flags: NONE,
        },
        RomEntry {
            name: "d69-11.bin",
            offset: 0x200000,
            size: 0x100000,
            crc32: 0xc11a_df92,
            flags: NONE,
        },
    ],
};
const LIGHTBR_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d69-03.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x6999_c86f,
            flags: G2S2,
        },
        RomEntry {
            name: "d69-04.bin",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0xcc91_dcb7,
            flags: G2S2,
        },
    ],
};
const LIGHTBR_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d69-05.bin",
        offset: 0,
        size: 0x200000,
        crc32: 0xf9f5_433c,
        flags: NONE,
    }],
};
const LIGHTBR_AUD: RomRegionDesc =
    aud2!(0x140000, "d69-18.bin", 0x0460_0d7b, "d69-19.bin", 0x1484_e853, 0x20000);
const LIGHTBR_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d69-01.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x9ac9_3ac2,
            flags: SKIP1,
        },
        RomEntry {
            name: "d69-02.bin",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xdce2_8dd7,
            flags: SKIP1,
        },
    ],
};

const INTCUP94_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d78-01.47",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0x543f_8967,
            flags: G2S2,
        },
        RomEntry {
            name: "d78-02.45",
            offset: 0x000002,
            size: 0x080000,
            crc32: 0xe828_9394,
            flags: G2S2,
        },
    ],
};
const INTCUP94_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x080000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d78-03.43",
        offset: 0,
        size: 0x080000,
        crc32: 0xa8bc_36e5,
        flags: NONE,
    }],
};
const INTCUP94_AUD: RomRegionDesc =
    aud2!(0x180000, "d78-08.32", 0xa629_d07c, "d78-09.33", 0x1f0e_fe01, 0x20000);

const KAISERKN_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0xd00000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d84-03.rom",
            offset: 0x0000000,
            size: 0x200000,
            crc32: 0xd786_f552,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-04.rom",
            offset: 0x0000001,
            size: 0x200000,
            crc32: 0xd1f3_2b5d,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-06.rom",
            offset: 0x0400000,
            size: 0x200000,
            crc32: 0xfa92_4dab,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-07.rom",
            offset: 0x0400001,
            size: 0x200000,
            crc32: 0x5451_7a6b,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-09.rom",
            offset: 0x0800000,
            size: 0x200000,
            crc32: 0xfaa7_8d98,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-10.rom",
            offset: 0x0800001,
            size: 0x200000,
            crc32: 0xb84b_7320,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-19.rom",
            offset: 0x0c00000,
            size: 0x080000,
            crc32: 0x6ddf_77e5,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-20.rom",
            offset: 0x0c00001,
            size: 0x080000,
            crc32: 0xf850_41e5,
            flags: SKIP1,
        },
    ],
};
const KAISERKN_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x680000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d84-05.rom",
            offset: 0x0000000,
            size: 0x200000,
            crc32: 0x31a3_c75d,
            flags: NONE,
        },
        RomEntry {
            name: "d84-08.rom",
            offset: 0x0200000,
            size: 0x200000,
            crc32: 0x0734_7bf1,
            flags: NONE,
        },
        RomEntry {
            name: "d84-11.rom",
            offset: 0x0400000,
            size: 0x200000,
            crc32: 0xa062_c1d4,
            flags: NONE,
        },
        RomEntry {
            name: "d84-21.rom",
            offset: 0x0600000,
            size: 0x080000,
            crc32: 0x89f6_8b66,
            flags: NONE,
        },
    ],
};
const KAISERKN_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x600000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d84-12.rom",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x66a7_a9aa,
            flags: G2S2,
        },
        RomEntry {
            name: "d84-13.rom",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0xae12_5516,
            flags: G2S2,
        },
        RomEntry {
            name: "d84-16.rom",
            offset: 0x400000,
            size: 0x100000,
            crc32: 0xbcff_9b2d,
            flags: G2S2,
        },
        RomEntry {
            name: "d84-17.rom",
            offset: 0x400002,
            size: 0x100000,
            crc32: 0x0be3_7cc3,
            flags: G2S2,
        },
    ],
};
const KAISERKN_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x300000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d84-14.rom",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x2b2e_693e,
            flags: NONE,
        },
        RomEntry {
            name: "d84-18.rom",
            offset: 0x200000,
            size: 0x100000,
            crc32: 0xe812_bcc5,
            flags: NONE,
        },
    ],
};
const KAISERKN_AUD: RomRegionDesc =
    aud2!(0x180000, "d84-26.32", 0x4f5b_8563, "d84-27.33", 0xfb0c_b1ba, 0x40000);
const KAISERKN_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x1000000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d84-01.rom",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0x9ad2_2149,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-02.rom",
            offset: 0x800000,
            size: 0x200000,
            crc32: 0x9e18_27e4,
            flags: SKIP1,
        },
        RomEntry {
            name: "d84-15.rom",
            offset: 0xe00000,
            size: 0x100000,
            crc32: 0x31ce_b152,
            flags: SKIP1,
        },
    ],
};

const DARIUSG_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d87-03.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x4be1_666e,
            flags: SKIP1,
        },
        RomEntry {
            name: "d87-04.bin",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0x2616_002c,
            flags: SKIP1,
        },
    ],
};
const DARIUSG_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d87-05.bin",
        offset: 0,
        size: 0x200000,
        crc32: 0x4e58_91a9,
        flags: NONE,
    }],
};
const DARIUSG_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d87-06.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x3b97_a07c,
            flags: G2S2,
        },
        RomEntry {
            name: "d87-17.bin",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0xe601_d63e,
            flags: G2S2,
        },
    ],
};
const DARIUSG_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d87-08.bin",
        offset: 0,
        size: 0x200000,
        crc32: 0x76d2_3602,
        flags: NONE,
    }],
};
const DARIUSG_AUD: RomRegionDesc =
    aud2!(0x180000, "d87-13.bin", 0x15b1_fff4, "d87-14.bin", 0xeecd_a29a, 0x40000);
const DARIUSG_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d87-01.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x3848_a110,
            flags: SKIP1,
        },
        RomEntry {
            name: "d87-02.bin",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0x9250_abae,
            flags: SKIP1,
        },
    ],
};

const BUBLBOB2_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d90-03",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x6fa8_94a1,
            flags: SKIP1,
        },
        RomEntry {
            name: "d90-02",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0x5ab0_4ca2,
            flags: SKIP1,
        },
    ],
};
const BUBLBOB2_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d90-01",
        offset: 0,
        size: 0x100000,
        crc32: 0x8aed_b9e5,
        flags: NONE,
    }],
};
const BUBLBOB2_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d90-08",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x25a4_fb2c,
            flags: G2S2,
        },
        RomEntry {
            name: "d90-07",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0xb436_b42d,
            flags: G2S2,
        },
    ],
};
const BUBLBOB2_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d90-06",
        offset: 0,
        size: 0x100000,
        crc32: 0x166a_72b8,
        flags: NONE,
    }],
};
const BUBLBOB2_AUD: RomRegionDesc =
    aud2!(0x180000, "d90-13.ic32", 0x6762_bd90, "d90-14.ic33", 0x8e33_357e, 0x40000);
const BUBLBOB2_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d90-04",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xfeee_5fda,
            flags: SKIP1,
        },
        RomEntry {
            name: "d90-05",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xc192_331f,
            flags: SKIP1,
        },
    ],
};

const PWRGOAL_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0xc00000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d94-09.bin",
            offset: 0x0000000,
            size: 0x200000,
            crc32: 0x425e_6bec,
            flags: SKIP1,
        },
        RomEntry {
            name: "d94-08.bin",
            offset: 0x0400000,
            size: 0x200000,
            crc32: 0xbd90_9caf,
            flags: SKIP1,
        },
        RomEntry {
            name: "d94-07.bin",
            offset: 0x0800000,
            size: 0x200000,
            crc32: 0xc8c9_5e49,
            flags: SKIP1,
        },
        RomEntry {
            name: "d94-06.bin",
            offset: 0x0000001,
            size: 0x200000,
            crc32: 0x0ed1_df55,
            flags: SKIP1,
        },
        RomEntry {
            name: "d94-05.bin",
            offset: 0x0400001,
            size: 0x200000,
            crc32: 0x121c_8542,
            flags: SKIP1,
        },
        RomEntry {
            name: "d94-04.bin",
            offset: 0x0800001,
            size: 0x200000,
            crc32: 0x2495_8b50,
            flags: SKIP1,
        },
    ],
};
const PWRGOAL_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x600000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d94-03.bin",
            offset: 0x0000000,
            size: 0x200000,
            crc32: 0x95e3_2072,
            flags: NONE,
        },
        RomEntry {
            name: "d94-02.bin",
            offset: 0x0200000,
            size: 0x200000,
            crc32: 0xf460_b9ac,
            flags: NONE,
        },
        RomEntry {
            name: "d94-01.bin",
            offset: 0x0400000,
            size: 0x200000,
            crc32: 0x410f_fccd,
            flags: NONE,
        },
    ],
};
const PWRGOAL_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d94-14.bin",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xb8ba_5761,
            flags: G2S2,
        },
        RomEntry {
            name: "d94-13.bin",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0xcafc_68ce,
            flags: G2S2,
        },
    ],
};
const PWRGOAL_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "d94-12.bin",
        offset: 0,
        size: 0x100000,
        crc32: 0x4706_4189,
        flags: NONE,
    }],
};
const PWRGOAL_AUD: RomRegionDesc =
    aud2!(0x180000, "d94-19.bin", 0xc93d_bcf4, "d94-20.bin", 0xf232_bf64, 0x40000);
const PWRGOAL_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "d94-10.bin",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xa225_63ae,
            flags: SKIP1,
        },
        RomEntry {
            name: "d94-11.bin",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0x61ed_83fa,
            flags: SKIP1,
        },
    ],
};

const SPCINV95_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e06-03",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xa240_70ef,
            flags: SKIP1,
        },
        RomEntry {
            name: "e06-02",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0x8f64_6dea,
            flags: SKIP1,
        },
    ],
};
const SPCINV95_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e06-01",
        offset: 0,
        size: 0x100000,
        crc32: 0x5172_1b15,
        flags: NONE,
    }],
};
const SPCINV95_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e06-08",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x72ae_2fbf,
            flags: G2S2,
        },
        RomEntry {
            name: "e06-07",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0x4b02_e8f5,
            flags: G2S2,
        },
    ],
};
const SPCINV95_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e06-06",
        offset: 0,
        size: 0x100000,
        crc32: 0x9380_db3c,
        flags: NONE,
    }],
};
const SPCINV95_AUD: RomRegionDesc =
    aud2!(0x180000, "e06-09.32", 0x9bca_fc87, "e06-10.33", 0xb752_b61f, 0x40000);
const SPCINV95_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e06-04",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x1dac_29df,
            flags: SKIP1,
        },
        RomEntry {
            name: "e06-05",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xf370_ff15,
            flags: SKIP1,
        },
    ],
};

const ELVACTR_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e02-03.12",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xc884_ebb5,
            flags: SKIP1,
        },
        RomEntry {
            name: "e02-02.8",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0xc8e0_6cfb,
            flags: SKIP1,
        },
    ],
};
const ELVACTR_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e02-01.4",
        offset: 0,
        size: 0x200000,
        crc32: 0x2ba9_4726,
        flags: NONE,
    }],
};
const ELVACTR_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e02-08.47",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x29c9_bd02,
            flags: G2S2,
        },
        RomEntry {
            name: "e02-07.45",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0x5eee_e925,
            flags: G2S2,
        },
    ],
};
const ELVACTR_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e02-06.43",
        offset: 0,
        size: 0x200000,
        crc32: 0x4c87_26e9,
        flags: NONE,
    }],
};
const ELVACTR_AUD: RomRegionDesc =
    aud2!(0x180000, "e02-13.32", 0x8093_2702, "e02-14.33", 0x7066_71a5, 0x40000);
const ELVACTR_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e02-04.38",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xb743_07af,
            flags: SKIP1,
        },
        RomEntry {
            name: "e02-05.39",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xeb72_9855,
            flags: SKIP1,
        },
    ],
};

const PBOBBLE2_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e10-02.rom",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xc056_4490,
            flags: SKIP1,
        },
        RomEntry {
            name: "e10-01.rom",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0x8c26_ff49,
            flags: SKIP1,
        },
    ],
};
const PBOBBLE2_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e10-07.rom",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xdcb3_c29b,
            flags: G2S2,
        },
        RomEntry {
            name: "e10-06.rom",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0x1b0f_20e2,
            flags: G2S2,
        },
    ],
};
const PBOBBLE2_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e10-05.rom",
        offset: 0,
        size: 0x100000,
        crc32: 0x8126_6151,
        flags: NONE,
    }],
};
const PBOBBLE2_AUD: RomRegionDesc =
    aud2!(0x180000, "e10-12.32", 0xb92d_c8ad, "e10-13.33", 0x8784_2c13, 0x40000);
const PBOBBLE2_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e10-04.rom",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x5c08_62a6,
            flags: SKIP1,
        },
        RomEntry {
            name: "e10-03.rom",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0x46d6_8ac8,
            flags: SKIP1,
        },
    ],
};

const GEKIRIDN_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e11-03.ic12",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xf738_77c5,
            flags: SKIP1,
        },
        RomEntry {
            name: "e11-02.ic8",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0x5722_a83b,
            flags: SKIP1,
        },
    ],
};
const GEKIRIDN_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e11-01.ic4",
        offset: 0,
        size: 0x200000,
        crc32: 0xc2cd_1069,
        flags: NONE,
    }],
};
const GEKIRIDN_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e11-08.ic47",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x907f_69d3,
            flags: G2S2,
        },
        RomEntry {
            name: "e11-07.ic45",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0xef01_8607,
            flags: G2S2,
        },
    ],
};
const GEKIRIDN_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e11-06.ic43",
        offset: 0,
        size: 0x200000,
        crc32: 0x200c_e305,
        flags: NONE,
    }],
};
const GEKIRIDN_AUD: RomRegionDesc =
    aud2!(0x180000, "e11-13.ic32", 0xf5c5_486a, "e11-14.ic33", 0x7fa1_0f96, 0x40000);
const GEKIRIDN_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e11-04.ic38",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xe0ff_4fb1,
            flags: SKIP1,
        },
        RomEntry {
            name: "e11-05.ic41",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xa4d0_8cf1,
            flags: SKIP1,
        },
    ],
};

const TCOBRA2_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x600000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e15-04.ic12",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x6ea8_d9bd,
            flags: SKIP1,
        },
        RomEntry {
            name: "e15-02.ic8",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0xbf12_32aa,
            flags: SKIP1,
        },
        RomEntry {
            name: "e15-03.ic11",
            offset: 0x400000,
            size: 0x100000,
            crc32: 0xbe45_a52f,
            flags: SKIP1,
        },
        RomEntry {
            name: "e15-01.ic7",
            offset: 0x400001,
            size: 0x100000,
            crc32: 0x8542_1aac,
            flags: SKIP1,
        },
    ],
};
const TCOBRA2_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x600000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e15-10.ic47",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xd8c9_6b00,
            flags: G2S2,
        },
        RomEntry {
            name: "e15-08.ic45",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0x4bdb_2bf3,
            flags: G2S2,
        },
        RomEntry {
            name: "e15-09.ic46",
            offset: 0x400000,
            size: 0x100000,
            crc32: 0x07c2_9f60,
            flags: G2S2,
        },
        RomEntry {
            name: "e15-07.ic44",
            offset: 0x400002,
            size: 0x100000,
            crc32: 0x8164_f7ee,
            flags: G2S2,
        },
    ],
};
const TCOBRA2_AUD: RomRegionDesc =
    aud2!(0x140000, "e15-15.ic32", 0x2212_6dfb, "e15-16.ic33", 0xf8b5_8ea0, 0x20000);
const TCOBRA2_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e15-05.ic38",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x3e5d_a5f6,
            flags: SKIP1,
        },
        RomEntry {
            name: "e15-06.ic41",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xb182_a3e1,
            flags: SKIP1,
        },
    ],
};

const BUBBLEM_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e21-02.rom",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xb7cb_9232,
            flags: SKIP1,
        },
        RomEntry {
            name: "e21-01.rom",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0xa11f_2f99,
            flags: SKIP1,
        },
    ],
};
const BUBBLEM_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e21-07.rom",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x7789_bf7c,
            flags: G2S2,
        },
        RomEntry {
            name: "e21-06.rom",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0x997f_c0d7,
            flags: G2S2,
        },
    ],
};
const BUBBLEM_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e21-05.rom",
        offset: 0,
        size: 0x100000,
        crc32: 0x07ea_b58f,
        flags: NONE,
    }],
};
const BUBBLEM_AUD: RomRegionDesc =
    aud2!(0x180000, "e21-12.32", 0x3409_3de1, "e21-13.33", 0x9e9e_c437, 0x40000);
const BUBBLEM_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e21-03.rom",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x54c5_f83d,
            flags: SKIP1,
        },
        RomEntry {
            name: "e21-04.rom",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xe5af_2a2d,
            flags: SKIP1,
        },
    ],
};

const CLEOPATR_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e28-02.bin",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0xb20d_47cb,
            flags: SKIP1,
        },
        RomEntry {
            name: "e28-01.bin",
            offset: 0x000001,
            size: 0x080000,
            crc32: 0x4440_e659,
            flags: SKIP1,
        },
    ],
};
const CLEOPATR_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e28-06.bin",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x21d0_c454,
            flags: G2S2,
        },
        RomEntry {
            name: "e28-05.bin",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0x2870_dbbc,
            flags: G2S2,
        },
    ],
};
const CLEOPATR_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e28-04.bin",
        offset: 0,
        size: 0x100000,
        crc32: 0x57ae_f029,
        flags: NONE,
    }],
};
const CLEOPATR_AUD: RomRegionDesc =
    aud2!(0x140000, "e28-11.bin", 0x01a0_6950, "e28-12.bin", 0xdc19_260f, 0x20000);
const CLEOPATR_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e28-03.bin",
        offset: 0x000000,
        size: 0x200000,
        crc32: 0x15c7_989d,
        flags: SKIP1,
    }],
};

const PBOBBLE3_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e29-02.rom",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x4373_91d3,
            flags: SKIP1,
        },
        RomEntry {
            name: "e29-01.rom",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0x5254_7c77,
            flags: SKIP1,
        },
    ],
};
const PBOBBLE3_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e29-08.rom",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x7040_a3d5,
            flags: G2S2,
        },
        RomEntry {
            name: "e29-07.rom",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0xfca2_ea9b,
            flags: G2S2,
        },
    ],
};
const PBOBBLE3_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e29-06.rom",
        offset: 0,
        size: 0x100000,
        crc32: 0xc161_84f8,
        flags: NONE,
    }],
};
const PBOBBLE3_AUD: RomRegionDesc =
    aud2!(0x180000, "e29-13.rom", 0x1ef5_51ef, "e29-14.rom", 0x7ee7_e688, 0x40000);
const PBOBBLE3_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x1000000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e29-03.rom",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xa437_1658,
            flags: SKIP1,
        },
        RomEntry {
            name: "e29-04.rom",
            offset: 0x800000,
            size: 0x200000,
            crc32: 0xd1f4_2457,
            flags: SKIP1,
        },
        RomEntry {
            name: "e29-05.rom",
            offset: 0xc00000,
            size: 0x200000,
            crc32: 0xe33c_1234,
            flags: SKIP1,
        },
    ],
};

const ARKRETRN_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x080000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e36-03.12",
            offset: 0x000000,
            size: 0x040000,
            crc32: 0x1ea8_558b,
            flags: SKIP1,
        },
        RomEntry {
            name: "e36-02.8",
            offset: 0x000001,
            size: 0x040000,
            crc32: 0x694e_da31,
            flags: SKIP1,
        },
    ],
};
const ARKRETRN_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x040000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e36-01.4",
        offset: 0,
        size: 0x040000,
        crc32: 0x54b9_b2cd,
        flags: NONE,
    }],
};
const ARKRETRN_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e36-07.47",
            offset: 0x000000,
            size: 0x080000,
            crc32: 0x266b_f1c1,
            flags: G2S2,
        },
        RomEntry {
            name: "e36-06.45",
            offset: 0x000002,
            size: 0x080000,
            crc32: 0x110a_b729,
            flags: G2S2,
        },
    ],
};
const ARKRETRN_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x080000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e36-05.43",
        offset: 0,
        size: 0x080000,
        crc32: 0xdb18_bce2,
        flags: NONE,
    }],
};
const ARKRETRN_AUD: RomRegionDesc =
    aud2!(0x180000, "e36-12.32", 0x3bae_39be, "e36-13.33", 0x9444_8e82, 0x40000);
const ARKRETRN_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e36-04.38",
        offset: 0x000000,
        size: 0x200000,
        crc32: 0x2250_959b,
        flags: SKIP1,
    }],
};

const PUCHICAR_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e46-06.ic12",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xb743_36f2,
            flags: SKIP1,
        },
        RomEntry {
            name: "e46-04.ic8",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0x463e_cc4c,
            flags: SKIP1,
        },
        RomEntry {
            name: "e46-05.ic11",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0x83a3_2eee,
            flags: SKIP1,
        },
        RomEntry {
            name: "e46-03.ic7",
            offset: 0x400001,
            size: 0x200000,
            crc32: 0xeb76_8193,
            flags: SKIP1,
        },
    ],
};
const PUCHICAR_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e46-02.ic4",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xfb04_6018,
            flags: NONE,
        },
        RomEntry {
            name: "e46-01.ic3",
            offset: 0x200000,
            size: 0x200000,
            crc32: 0x34fc_2103,
            flags: NONE,
        },
    ],
};
const PUCHICAR_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e46-12.ic47",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x1f3a_9851,
            flags: G2S2,
        },
        RomEntry {
            name: "e46-11.ic45",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0xe9f1_0bf1,
            flags: G2S2,
        },
    ],
};
const PUCHICAR_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e46-10.ic43",
        offset: 0,
        size: 0x100000,
        crc32: 0x1999_b76a,
        flags: NONE,
    }],
};
const PUCHICAR_AUD: RomRegionDesc =
    aud2!(0x180000, "e46-21.ic32", 0xb466_cff6, "e46-22.ic33", 0xc67b_767e, 0x40000);
const PUCHICAR_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x1000000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e46-07.ic38",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xf20a_f91e,
            flags: SKIP1,
        },
        RomEntry {
            name: "e46-08.ic39",
            offset: 0x800000,
            size: 0x200000,
            crc32: 0xf7f9_6e1d,
            flags: SKIP1,
        },
        RomEntry {
            name: "e46-09.ic40",
            offset: 0xc00000,
            size: 0x200000,
            crc32: 0x8241_35f8,
            flags: SKIP1,
        },
    ],
};

const PBOBBLE4_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e49-02",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xc7d2_f40b,
            flags: SKIP1,
        },
        RomEntry {
            name: "e49-01",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0xa3dd_5f85,
            flags: SKIP1,
        },
    ],
};
const PBOBBLE4_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e49-08",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0x8740_8106,
            flags: G2S2,
        },
        RomEntry {
            name: "e49-07",
            offset: 0x000002,
            size: 0x100000,
            crc32: 0x1e1e_8e1c,
            flags: G2S2,
        },
    ],
};
const PBOBBLE4_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e49-06",
        offset: 0,
        size: 0x100000,
        crc32: 0xec85_f7ce,
        flags: NONE,
    }],
};
const PBOBBLE4_AUD: RomRegionDesc =
    aud2!(0x180000, "e49-13.32", 0x8353_6f7f, "e49-14.33", 0x1981_5bdb, 0x40000);
const PBOBBLE4_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x1000000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e49-03",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xf643_03e0,
            flags: SKIP1,
        },
        RomEntry {
            name: "e49-04",
            offset: 0x800000,
            size: 0x200000,
            crc32: 0x09be_229c,
            flags: SKIP1,
        },
        RomEntry {
            name: "e49-05",
            offset: 0xc00000,
            size: 0x200000,
            crc32: 0x5ce9_0ee2,
            flags: SKIP1,
        },
    ],
};

const POPNPOP_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e51-03.12",
            offset: 0x000000,
            size: 0x100000,
            crc32: 0xa24c_4607,
            flags: SKIP1,
        },
        RomEntry {
            name: "e51-02.8",
            offset: 0x000001,
            size: 0x100000,
            crc32: 0x6aa8_b96c,
            flags: SKIP1,
        },
    ],
};
const POPNPOP_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x100000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e51-01.4",
        offset: 0,
        size: 0x100000,
        crc32: 0x7034_7e24,
        flags: NONE,
    }],
};
const POPNPOP_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e51-08.47",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x3ad4_1f02,
            flags: G2S2,
        },
        RomEntry {
            name: "e51-07.45",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0x9587_3e46,
            flags: G2S2,
        },
    ],
};
const POPNPOP_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e51-06.43",
        offset: 0,
        size: 0x200000,
        crc32: 0xc240_d6c8,
        flags: NONE,
    }],
};
const POPNPOP_AUD: RomRegionDesc =
    aud2!(0x180000, "e51-13.32", 0x3b9e_3986, "e51-14.33", 0x1f9a_5015, 0x40000);
const POPNPOP_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x800000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e51-04.38",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x6679_0f55,
            flags: SKIP1,
        },
        RomEntry {
            name: "e51-05.41",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0x4d08_b26d,
            flags: SKIP1,
        },
    ],
};

const LANDMAKR_SPR: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e61-03.12",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0xe8ab_fc46,
            flags: SKIP1,
        },
        RomEntry {
            name: "e61-02.08",
            offset: 0x000001,
            size: 0x200000,
            crc32: 0x1dc4_a164,
            flags: SKIP1,
        },
    ],
};
const LANDMAKR_SPR_HI: RomRegionDesc = RomRegionDesc {
    name: "sprites_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e61-01.04",
        offset: 0,
        size: 0x200000,
        crc32: 0x6cdd_8311,
        flags: NONE,
    }],
};
const LANDMAKR_TM: RomRegionDesc = RomRegionDesc {
    name: "tilemap",
    total_size: 0x400000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e61-09.47",
            offset: 0x000000,
            size: 0x200000,
            crc32: 0x6ba2_9987,
            flags: G2S2,
        },
        RomEntry {
            name: "e61-08.45",
            offset: 0x000002,
            size: 0x200000,
            crc32: 0x76c9_8e14,
            flags: G2S2,
        },
    ],
};
const LANDMAKR_TM_HI: RomRegionDesc = RomRegionDesc {
    name: "tilemap_hi",
    total_size: 0x200000,
    fill_byte: 0,
    entries: &[RomEntry {
        name: "e61-07.43",
        offset: 0,
        size: 0x200000,
        crc32: 0x4a57_965d,
        flags: NONE,
    }],
};
const LANDMAKR_AUD: RomRegionDesc =
    aud2!(0x180000, "e61-14.32", 0x1896_1bbb, "e61-15.33", 0x2c64_557a, 0x40000);
const LANDMAKR_EN: RomRegionDesc = RomRegionDesc {
    name: "taito_en:ensoniq",
    total_size: 0x1000000,
    fill_byte: 0,
    entries: &[
        RomEntry {
            name: "e61-04.38",
            offset: 0x400000,
            size: 0x200000,
            crc32: 0xc27a_ec0c,
            flags: SKIP1,
        },
        RomEntry {
            name: "e61-05.39",
            offset: 0x800000,
            size: 0x200000,
            crc32: 0x8392_0d9d,
            flags: SKIP1,
        },
        RomEntry {
            name: "e61-06.40",
            offset: 0xc00000,
            size: 0x200000,
            crc32: 0x2e71_7bfe,
            flags: SKIP1,
        },
    ],
};

const fn bytes_starts_with(s: &str, prefix: &str) -> bool {
    let sb = s.as_bytes();
    let pb = prefix.as_bytes();
    if sb.len() < pb.len() {
        return false;
    }
    let mut i = 0;
    while i < pb.len() {
        if sb[i] != pb[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn f3_players(short: &str) -> u8 {
    if bytes_starts_with(short, "arabianm")
        || bytes_starts_with(short, "lightbr")
        || bytes_starts_with(short, "dungeonm")
        || bytes_starts_with(short, "cupfinal")
        || bytes_starts_with(short, "scfinals")
        || bytes_starts_with(short, "hthero")
        || bytes_starts_with(short, "intcup94")
        || bytes_starts_with(short, "pwrgoal")
        || bytes_starts_with(short, "ringrage")
    {
        4
    } else {
        2
    }
}

const fn f3_buttons(short: &str) -> u8 {
    if bytes_starts_with(short, "kaiserkn")
        || bytes_starts_with(short, "gblchmp")
        || bytes_starts_with(short, "dankuga")
    {
        6
    } else if bytes_starts_with(short, "kirameki")
        || bytes_starts_with(short, "qtheater")
        || bytes_starts_with(short, "quizhuhu")
    {
        4
    } else {
        3
    }
}

macro_rules! f3_set {
    ($short:expr, $parent:expr, $title:expr, $year:expr, $mfr:expr, $scr:expr, $ptr:expr, $regions:expr) => {
        RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            driver_id: "taito_f3",
            description: $title,
            year: $year,
            manufacturer: $mfr,
            screen: $scr,
            players: f3_players($short),
            buttons: f3_buttons($short),
            uses_pointer: $ptr,
            uses_analog: $ptr,
            regions: $regions,
        }
    };
}

/// All 100 Taito F3 ROM sets audited against MAME `mame0289` `src/mame/taito/taito_f3.cpp`.
pub const ROM_SETS: &[RomSetDesc] = &[
    // --- Ring Rage (3) ---
    f3_set!(
        "ringrage",
        None,
        "Ring Rage (Ver 2.3O 1992/08/09)",
        "1992",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d21-23.40",
                0x14e9_ed65,
                "d21-22.38",
                0x6f8b_65b0,
                "d21-21.36",
                0xbf72_34bc,
                "d21-25.34",
                0xaeff_6e19,
                0x40000
            ),
            RINGRAGE_SPR,
            RINGRAGE_SPR_HI,
            RINGRAGE_TM,
            RINGRAGE_TM_HI,
            RINGRAGE_AUD,
            RINGRAGE_EN,
        ]
    ),
    f3_set!(
        "ringragej",
        Some("ringrage"),
        "Ring Rage (Ver 2.3J 1992/08/09)",
        "1992",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d21-23.40",
                0x14e9_ed65,
                "d21-22.38",
                0x6f8b_65b0,
                "d21-21.36",
                0xbf72_34bc,
                "d21-20.34",
                0xa8eb_68a4,
                0x40000
            ),
            RINGRAGE_SPR,
            RINGRAGE_SPR_HI,
            RINGRAGE_TM,
            RINGRAGE_TM_HI,
            RINGRAGE_AUD,
            RINGRAGE_EN,
        ]
    ),
    f3_set!(
        "ringrageu",
        Some("ringrage"),
        "Ring Rage (Ver 2.3A 1992/08/09)",
        "1992",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d21-23.40",
                0x14e9_ed65,
                "d21-22.38",
                0x6f8b_65b0,
                "d21-21.36",
                0xbf72_34bc,
                "d21-24.34",
                0x404d_ee67,
                0x40000
            ),
            RINGRAGE_SPR,
            RINGRAGE_SPR_HI,
            RINGRAGE_TM,
            RINGRAGE_TM_HI,
            RINGRAGE_AUD,
            RINGRAGE_EN,
        ]
    ),
    // --- Arabian Magic (3) ---
    f3_set!(
        "arabianm",
        None,
        "Arabian Magic (Ver 1.0O 1992/07/06)",
        "1992",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d29-23.ic40",
                0x89a0_c706,
                "d29-22.ic38",
                0x4afc_22a4,
                "d29-21.ic36",
                0xac32_eb38,
                "d29-25.ic34",
                0xb9b6_52ed,
                0x40000
            ),
            ARABIANM_SPR,
            ARABIANM_SPR_HI,
            ARABIANM_TM,
            ARABIANM_TM_HI,
            ARABIANM_AUD,
            ARABIANM_EN,
        ]
    ),
    f3_set!(
        "arabianmj",
        Some("arabianm"),
        "Arabian Magic (Ver 1.0J 1992/07/06)",
        "1992",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d29-23.ic40",
                0x89a0_c706,
                "d29-22.ic38",
                0x4afc_22a4,
                "d29-21.ic36",
                0xac32_eb38,
                "d29-20.ic34",
                0x57b8_33c1,
                0x40000
            ),
            ARABIANM_SPR,
            ARABIANM_SPR_HI,
            ARABIANM_TM,
            ARABIANM_TM_HI,
            ARABIANM_AUD,
            ARABIANM_EN,
        ]
    ),
    f3_set!(
        "arabianmu",
        Some("arabianm"),
        "Arabian Magic (Ver 1.0A 1992/07/06)",
        "1992",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d29-23.ic40",
                0x89a0_c706,
                "d29-22.ic38",
                0x4afc_22a4,
                "d29-21.ic36",
                0xac32_eb38,
                "d29-24.ic34",
                0xceb1_627b,
                0x40000
            ),
            ARABIANM_SPR,
            ARABIANM_SPR_HI,
            ARABIANM_TM,
            ARABIANM_TM_HI,
            ARABIANM_AUD,
            ARABIANM_EN,
        ]
    ),
    // --- Riding Fight (3) ---
    f3_set!(
        "ridingf",
        None,
        "Riding Fight (Ver 1.0O)",
        "1992",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d34-12.40",
                0xe67e_69d4,
                "d34-11.38",
                0x7d24_0a88,
                "d34-10.36",
                0x8aa3_f4ac,
                "d34_14.34",
                0xe000_198e,
                0x40000
            ),
            RIDINGF_SPR,
            RIDINGF_TM,
            RIDINGF_AUD,
            RIDINGF_EN,
        ]
    ),
    f3_set!(
        "ridingfj",
        Some("ridingf"),
        "Riding Fight (Ver 1.0J)",
        "1992",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d34-12.40",
                0xe67e_69d4,
                "d34-11.38",
                0x7d24_0a88,
                "d34-10.36",
                0x8aa3_f4ac,
                "d34-09.34",
                0x0e0e_78a2,
                0x40000
            ),
            RIDINGF_SPR,
            RIDINGF_TM,
            RIDINGF_AUD,
            RIDINGF_EN,
        ]
    ),
    f3_set!(
        "ridingfu",
        Some("ridingf"),
        "Riding Fight (Ver 1.0A)",
        "1992",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d34-12.40",
                0xe67e_69d4,
                "d34-11.38",
                0x7d24_0a88,
                "d34-10.36",
                0x8aa3_f4ac,
                "d34_13.34",
                0x9707_2918,
                0x40000
            ),
            RIDINGF_SPR,
            RIDINGF_TM,
            RIDINGF_AUD,
            RIDINGF_EN,
        ]
    ),
    // --- Grid Seeker (3, ROT90) ---
    f3_set!(
        "gseeker",
        None,
        "Grid Seeker: Project Storm Hammer (Ver 1.3O)",
        "1992",
        "Taito",
        SCREEN_224_ROT90,
        false,
        &[
            main4!(
                "d40_12.rom",
                0x8840_55fb,
                "d40_11.rom",
                0x85e7_01d2,
                "d40_10.rom",
                0x1e65_9ac5,
                "d40_14.rom",
                0xd9a7_6bd9,
                0x40000
            ),
            GSEEKER_SPR,
            GSEEKER_SPR_PATCH,
            GSEEKER_TM,
            GSEEKER_AUD,
            GSEEKER_EN,
            GSEEKER_NV,
        ]
    ),
    f3_set!(
        "gseekerj",
        Some("gseeker"),
        "Grid Seeker: Project Storm Hammer (Ver 1.3J)",
        "1992",
        "Taito",
        SCREEN_224_ROT90,
        false,
        &[
            main4!(
                "d40_12.rom",
                0x8840_55fb,
                "d40_11.rom",
                0x85e7_01d2,
                "d40_10.rom",
                0x1e65_9ac5,
                "d40-09.34",
                0x37a9_0af5,
                0x40000
            ),
            GSEEKER_SPR,
            GSEEKER_SPR_PATCH,
            GSEEKER_TM,
            GSEEKER_AUD,
            GSEEKER_EN,
            GSEEKER_NV,
        ]
    ),
    f3_set!(
        "gseekeru",
        Some("gseeker"),
        "Grid Seeker: Project Storm Hammer (Ver 1.3A)",
        "1992",
        "Taito America",
        SCREEN_224_ROT90,
        false,
        &[
            main4!(
                "d40_12.rom",
                0x8840_55fb,
                "d40_11.rom",
                0x85e7_01d2,
                "d40_10.rom",
                0x1e65_9ac5,
                "d40-13.bin",
                0xaea0_5b4f,
                0x40000
            ),
            GSEEKER_SPR,
            GSEEKER_SPR_PATCH,
            GSEEKER_TM,
            GSEEKER_AUD,
            GSEEKER_EN,
            GSEEKER_NV,
        ]
    ),
    // --- Command War (1) ---
    f3_set!(
        "commandw",
        None,
        "Command War - Super Special Battle & War Game (Ver 0.0J, prototype)",
        "1992",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "cw_mpr3.bin",
                0x6369_44fc,
                "cw_mpr2.bin",
                0x1151_a42b,
                "cw_mpr1.bin",
                0x9366_9389,
                "cw_mpr0.bin",
                0x0468_df52,
                0x40000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x800000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "cw_objl0.bin",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x9822_102e,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cw_objm0.bin",
                        offset: 0x000001,
                        size: 0x200000,
                        crc32: 0xf768_7684,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cw_objl1.bin",
                        offset: 0x400000,
                        size: 0x200000,
                        crc32: 0xca3a_d7f6,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cw_objm1.bin",
                        offset: 0x400001,
                        size: 0x200000,
                        crc32: 0x504b_1bf5,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites_hi",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "cw_objh0.bin",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x83d7_e0ae,
                        flags: NONE
                    },
                    RomEntry {
                        name: "cw_objh1.bin",
                        offset: 0x200000,
                        size: 0x200000,
                        crc32: 0x324f_5832,
                        flags: NONE
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "cw_scr_l.bin",
                        offset: 0x000000,
                        size: 0x100000,
                        crc32: 0x4d20_2323,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "cw_scr_m.bin",
                        offset: 0x000002,
                        size: 0x100000,
                        crc32: 0x537b_1c7d,
                        flags: G2S2
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "cw_scr_h.bin",
                    offset: 0,
                    size: 0x100000,
                    crc32: 0x001f_85dd,
                    flags: NONE
                }],
            },
            aud2!(0x140000, "cw_spr1.bin", 0xc8f8_1c25, "cw_spr0.bin", 0x2aaa_9dfb, 0x20000),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x800000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "cw_pcm_0.bin",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0xa1e2_6629,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cw_pcm_1.bin",
                        offset: 0x400000,
                        size: 0x200000,
                        crc32: 0x39fc_6cf4,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    // --- Taito Cup Finals / Hat Trick Hero '93 (3) ---
    f3_set!(
        "cupfinal",
        None,
        "Taito Cup Finals (Ver 1.0O 1993/02/28)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d49-13.20",
                0xccee_5e73,
                "d49-14.19",
                0x2323_bf2e,
                "d49-16.18",
                0x8e73_f739,
                "d49-20.17",
                0x1e9c_392c,
                0x20000
            ),
            D49_SPR,
            D49_SPR_HI,
            D49_TM,
            D49_TM_HI,
            D49_AUD,
            D49_EN,
        ]
    ),
    f3_set!(
        "hthero93",
        Some("cupfinal"),
        "Hat Trick Hero '93 (Ver 1.0J 1993/02/28)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d49-13.20",
                0xccee_5e73,
                "d49-14.19",
                0x2323_bf2e,
                "d49-16.18",
                0x8e73_f739,
                "d49-19.17",
                0xf092_5800,
                0x20000
            ),
            D49_SPR,
            D49_SPR_HI,
            D49_TM,
            D49_TM_HI,
            D49_AUD,
            D49_EN,
        ]
    ),
    f3_set!(
        "hthero93u",
        Some("cupfinal"),
        "Hat Trick Hero '93 (Ver 1.0A 1993/02/28)",
        "1993",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d49-13.24",
                0xccee_5e73,
                "d49-14.26",
                0x2323_bf2e,
                "d49-16.37",
                0x8e73_f739,
                "d49-19.35",
                0x699b_09ba,
                0x20000
            ),
            D49_SPR,
            D49_SPR_HI,
            D49_TM,
            D49_TM_HI,
            D49_AUD,
            D49_EN,
        ]
    ),
    // --- Top Ranking Stars / Prime Time Fighter (6) ---
    f3_set!(
        "trstar",
        None,
        "Top Ranking Stars (Ver 2.1O 1993/05/21) (New Version)",
        "1993",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d53-15-1.24",
                0x098b_ba94,
                "d53-16-1.26",
                0x4fa8_b15c,
                "d53-18-1.37",
                0xaa71_cfcc,
                "d53-20-1.35",
                0x4de1_e287,
                0x40000
            ),
            TRSTAR_SPR,
            TRSTAR_SPR_HI,
            TRSTAR_TM,
            TRSTAR_TM_HI,
            TRSTAR_AUD,
            TRSTAR_EN,
        ]
    ),
    f3_set!(
        "trstarj",
        Some("trstar"),
        "Top Ranking Stars (Ver 2.1J 1993/05/21) (New Version)",
        "1993",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d53-15-1.24",
                0x098b_ba94,
                "d53-16-1.26",
                0x4fa8_b15c,
                "d53-18-1.37",
                0xaa71_cfcc,
                "d53-17-1.35",
                0xa3ef_83ab,
                0x40000
            ),
            TRSTAR_SPR,
            TRSTAR_SPR_HI,
            TRSTAR_TM,
            TRSTAR_TM_HI,
            TRSTAR_AUD,
            TRSTAR_EN,
        ]
    ),
    f3_set!(
        "trstaro",
        Some("trstar"),
        "Top Ranking Stars (Ver 2.1O 1993/05/21) (Old Version)",
        "1993",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d53-15.24",
                0xf24d_e51b,
                "d53-16.26",
                0xffc8_4429,
                "d53-18.37",
                0xea2d_6e13,
                "d53-20.35",
                0x77e1_f267,
                0x40000
            ),
            TRSTAR_SPR,
            TRSTAR_SPR_HI,
            TRSTAR_TM,
            TRSTAR_TM_HI,
            TRSTAR_AUD,
            TRSTAR_EN,
        ]
    ),
    f3_set!(
        "trstaroj",
        Some("trstar"),
        "Top Ranking Stars (Ver 2.1J 1993/05/21) (Old Version)",
        "1993",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d53-15.24",
                0xf24d_e51b,
                "d53-16.26",
                0xffc8_4429,
                "d53-18.37",
                0xea2d_6e13,
                "d53-17.35",
                0x99ef_934b,
                0x40000
            ),
            TRSTAR_SPR,
            TRSTAR_SPR_HI,
            TRSTAR_TM,
            TRSTAR_TM_HI,
            TRSTAR_AUD,
            TRSTAR_EN,
        ]
    ),
    f3_set!(
        "prmtmfgt",
        Some("trstar"),
        "Prime Time Fighter (Ver 2.1A 1993/05/21) (New Version)",
        "1993",
        "Taito America",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d53-15-1.24",
                0x098b_ba94,
                "d53-16-1.26",
                0x4fa8_b15c,
                "d53-18-1.37",
                0xaa71_cfcc,
                "d53-19-1.35",
                0x3ae6_d211,
                0x40000
            ),
            TRSTAR_SPR,
            TRSTAR_SPR_HI,
            TRSTAR_TM,
            TRSTAR_TM_HI,
            TRSTAR_AUD,
            TRSTAR_EN,
        ]
    ),
    f3_set!(
        "prmtmfgto",
        Some("trstar"),
        "Prime Time Fighter (Ver 2.1A 1993/05/21) (Old Version)",
        "1993",
        "Taito America",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d53-15.24",
                0xf24d_e51b,
                "d53-16.26",
                0xffc8_4429,
                "d53-18.37",
                0xea2d_6e13,
                "d53-19.35",
                0x00e6_c2f1,
                0x40000
            ),
            TRSTAR_SPR,
            TRSTAR_SPR_HI,
            TRSTAR_TM,
            TRSTAR_TM_HI,
            TRSTAR_AUD,
            TRSTAR_EN,
        ]
    ),
    // --- Gunlock / RayForce (4, vertical TATE) ---
    f3_set!(
        "gunlock",
        None,
        "Gunlock (Ver 2.3O 1994/01/20)",
        "1993",
        "Taito",
        SCREEN_224_ROT90,
        false,
        &[
            main4!(
                "d66-18.ic24",
                0x8418_513e,
                "d66-19.ic26",
                0x9573_1473,
                "d66-21.ic37",
                0xbd0d_60f2,
                "d66-24.ic35",
                0x9781_6378,
                0x40000
            ),
            GUNLOCK_SPR,
            GUNLOCK_SPR_HI,
            GUNLOCK_TM,
            GUNLOCK_TM_HI,
            GUNLOCK_AUD,
            GUNLOCK_EN,
        ]
    ),
    f3_set!(
        "gunlocko",
        Some("gunlock"),
        "Gunlock (Ver 2.0O 1993/12/15)",
        "1993",
        "Taito",
        SCREEN_224_ROT270,
        false,
        &[
            main4!(
                "ic24.ic24",
                0xc6a8_9434,
                "ic26.ic26",
                0x0d1d_d41d,
                "ic37.ic37",
                0x94bc_17fe,
                "ic35.ic35",
                0xca47_e1cd,
                0x40000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "lobj0-l.ic33",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x5fde_6dbb,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "lobj0-m.ic25",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0xd308_db27,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "lobj1-l.ic32",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0x83d7_6f4b,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "lobj1-m.ic24",
                        offset: 0x100001,
                        size: 0x080000,
                        crc32: 0x5034_a854,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites_hi",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "lobj0-h.ic16",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x8899_db2e,
                        flags: NONE
                    },
                    RomEntry {
                        name: "lobj1-h.ic15",
                        offset: 0x080000,
                        size: 0x080000,
                        crc32: 0x0607_fd85,
                        flags: NONE
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "scr0-0.ic40",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x1c42_9d92,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-1.ic46",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0x5f0c_b8bf,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-2.ic38",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0xe023_c0f0,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-3.ic44",
                        offset: 0x000003,
                        size: 0x080000,
                        crc32: 0x37bb_dbb9,
                        flags: SKIP3
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "scr0-4.ic36",
                    offset: 0,
                    size: 0x080000,
                    crc32: 0x4f07_3d71,
                    flags: SKIP1
                }],
            },
            GUNLOCK_AUD,
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x800000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "snd0.ic8",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x6a46_8f69,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd1.ic7",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0x3328_27b5,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd2.ic6",
                        offset: 0x200000,
                        size: 0x080000,
                        crc32: 0xb5e7_37dd,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd3.ic5",
                        offset: 0x300000,
                        size: 0x080000,
                        crc32: 0x2ed5_4463,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd4.ic4",
                        offset: 0x400000,
                        size: 0x080000,
                        crc32: 0x1026_ca37,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd5.ic3",
                        offset: 0x500000,
                        size: 0x080000,
                        crc32: 0xa916_ac40,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd6.ic2",
                        offset: 0x600000,
                        size: 0x080000,
                        crc32: 0x2631_2451,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd7.ic1",
                        offset: 0x700000,
                        size: 0x080000,
                        crc32: 0x2eda_a9dc,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    f3_set!(
        "rayforce",
        Some("gunlock"),
        "RayForce (Ver 2.3A 1994/01/20)",
        "1993",
        "Taito America",
        SCREEN_224_ROT90,
        false,
        &[
            main4!(
                "d66-18.ic24",
                0x8418_513e,
                "d66-19.ic26",
                0x9573_1473,
                "d66-21.ic37",
                0xbd0d_60f2,
                "d66-25.ic35",
                0xe086_53ee,
                0x40000
            ),
            GUNLOCK_SPR,
            GUNLOCK_SPR_HI,
            GUNLOCK_TM,
            GUNLOCK_TM_HI,
            GUNLOCK_AUD,
            GUNLOCK_EN,
        ]
    ),
    f3_set!(
        "rayforcej",
        Some("gunlock"),
        "RayForce (Ver 2.3J 1994/01/20)",
        "1993",
        "Taito",
        SCREEN_224_ROT90,
        false,
        &[
            main4!(
                "d66-18.ic24",
                0x8418_513e,
                "d66-19.ic26",
                0x9573_1473,
                "d66-21.ic37",
                0xbd0d_60f2,
                "d66-20.ic35",
                0x798f_0254,
                0x40000
            ),
            GUNLOCK_SPR,
            GUNLOCK_SPR_HI,
            GUNLOCK_TM,
            GUNLOCK_TM_HI,
            GUNLOCK_AUD,
            GUNLOCK_EN,
        ]
    ),
    // --- Super Cup Finals (3) ---
    f3_set!(
        "scfinals",
        None,
        "Super Cup Finals (Ver 2.2O 1994/01/13, single PCB)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d68-09.ic40",
                0x2819_3b3f,
                "d68-10.ic38",
                0x6748_1bad,
                "d68-11.ic36",
                0xd456_c124,
                "d68-12.ic34",
                0xdec4_1397,
                0x40000
            ),
            D49_SPR,
            D49_SPR_HI,
            D49_TM,
            D49_TM_HI,
            aud2!(0x140000, "d49-17.ic5", 0xf205_8eba, "d49-18.ic6", 0xa0fd_d270, 0x20000),
            D49_EN,
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x80,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: "scfinals.nv",
                    offset: 0,
                    size: 0x80,
                    crc32: 0xf259_45fc,
                    flags: OPT
                }]
            },
        ]
    ),
    f3_set!(
        "scfinalso",
        Some("scfinals"),
        "Super Cup Finals (Ver 2.1O 1993/11/19, single PCB)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "s-final_rom_24_071293.ic24",
                0x4667_00c8,
                "s-final_rom_26_071293.ic26",
                0x8240_92de,
                "s-final_rom_37_071293.ic37",
                0x9aa0_cca4,
                "s-final_rom_35_071293.ic35",
                0xe7a2_98fa,
                0x20000
            ),
            D49_SPR,
            D49_SPR_HI,
            D49_TM,
            D49_TM_HI,
            D49_AUD,
            D49_EN,
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x80,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: "scfinalso.nv",
                    offset: 0,
                    size: 0x80,
                    crc32: 0x1319_752e,
                    flags: OPT
                }]
            },
        ]
    ),
    f3_set!(
        "scfinalsoc",
        Some("scfinals"),
        "Super Cup Finals (Ver 2.1O 1993/11/19, F3 Cartridge)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d68-01.20",
                0xcb95_1856,
                "d68-02.19",
                0x4f94_413a,
                "d68-04.18",
                0x4a4e_4972,
                "d68-03.17",
                0xa40b_e699,
                0x40000
            ),
            D49_SPR,
            D49_SPR_HI,
            D49_TM,
            D49_TM_HI,
            D49_AUD,
            D49_EN,
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x80,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: "scfinalso.nv",
                    offset: 0,
                    size: 0x80,
                    crc32: 0x1319_752e,
                    flags: OPT
                }]
            },
        ]
    ),
    // --- Light Bringer / Dungeon Magic (4) ---
    f3_set!(
        "lightbr",
        None,
        "Light Bringer (Ver 2.2O 1994/04/08)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d69-25.ic40",
                0x27f1_b8be,
                "d69-26.ic38",
                0x2ff7_dba6,
                "d69-28.ic36",
                0xa554_6162,
                "d69-27.ic34",
                0xe232_a949,
                0x80000
            ),
            LIGHTBR_SPR,
            LIGHTBR_SPR_HI,
            LIGHTBR_TM,
            LIGHTBR_TM_HI,
            LIGHTBR_AUD,
            LIGHTBR_EN,
        ]
    ),
    f3_set!(
        "lightbrj",
        Some("lightbr"),
        "Light Bringer (Ver 2.1J 1994/02/18)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d69-20.bin",
                0x3365_0fe4,
                "d69-13.bin",
                0xdec2_ec17,
                "d69-15.bin",
                0x323e_1955,
                "d69-14.bin",
                0x990b_f945,
                0x80000
            ),
            LIGHTBR_SPR,
            LIGHTBR_SPR_HI,
            LIGHTBR_TM,
            LIGHTBR_TM_HI,
            LIGHTBR_AUD,
            LIGHTBR_EN,
        ]
    ),
    f3_set!(
        "dungeonm",
        Some("lightbr"),
        "Dungeon Magic (Ver 2.1O 1994/02/18)",
        "1993",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d69-20.bin",
                0x3365_0fe4,
                "d69-13.bin",
                0xdec2_ec17,
                "d69-15.bin",
                0x323e_1955,
                "d69-22.bin",
                0xf99e_175d,
                0x80000
            ),
            LIGHTBR_SPR,
            LIGHTBR_SPR_HI,
            LIGHTBR_TM,
            LIGHTBR_TM_HI,
            LIGHTBR_AUD,
            LIGHTBR_EN,
        ]
    ),
    f3_set!(
        "dungeonmu",
        Some("lightbr"),
        "Dungeon Magic (Ver 2.1A 1994/02/18)",
        "1993",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d69-20.bin",
                0x3365_0fe4,
                "d69-13.bin",
                0xdec2_ec17,
                "d69-15.bin",
                0x323e_1955,
                "d69-21.bin",
                0xc9d4_e051,
                0x80000
            ),
            LIGHTBR_SPR,
            LIGHTBR_SPR_HI,
            LIGHTBR_TM,
            LIGHTBR_TM_HI,
            LIGHTBR_AUD,
            LIGHTBR_EN,
        ]
    ),
    // --- International Cup '94 / Hat Trick Hero '94 (2) ---
    f3_set!(
        "intcup94",
        None,
        "International Cup '94 (Ver 2.2O 1994/05/26)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d78-07.20",
                0x8525_d990,
                "d78-06.19",
                0x42db_1d41,
                "d78-05.18",
                0x5f7f_bbbc,
                "d78-11.17",
                0xbb9d_2987,
                0x20000
            ),
            D49_SPR,
            D49_SPR_HI,
            INTCUP94_TM,
            INTCUP94_TM_HI,
            INTCUP94_AUD,
            D49_EN,
        ]
    ),
    f3_set!(
        "hthero94",
        Some("intcup94"),
        "Hat Trick Hero '94 (Ver 2.2A 1994/05/26)",
        "1994",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d78-07.20",
                0x8525_d990,
                "d78-06.19",
                0x42db_1d41,
                "d78-05.18",
                0x5f7f_bbbc,
                "d78-10.17",
                0xcc9a_1911,
                0x20000
            ),
            D49_SPR,
            D49_SPR_HI,
            INTCUP94_TM,
            INTCUP94_TM_HI,
            INTCUP94_AUD,
            D49_EN,
        ]
    ),
    // --- Kaiser Knuckle / Global Champion / Dan-Ku-Ga (4) ---
    f3_set!(
        "kaiserkn",
        None,
        "Kaiser Knuckle (Ver 2.1O 1994/07/29)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d84-25.20",
                0x2840_893f,
                "d84-24.19",
                0xbf20_c755,
                "d84-23.18",
                0x39f1_2a9b,
                "d84-29.17",
                0x9821_f17a,
                0x80000
            ),
            KAISERKN_SPR,
            KAISERKN_SPR_HI,
            KAISERKN_TM,
            KAISERKN_TM_HI,
            KAISERKN_AUD,
            KAISERKN_EN,
        ]
    ),
    f3_set!(
        "kaiserknj",
        Some("kaiserkn"),
        "Kaiser Knuckle (Ver 2.1J 1994/07/29)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d84-25.20",
                0x2840_893f,
                "d84-24.19",
                0xbf20_c755,
                "d84-23.18",
                0x39f1_2a9b,
                "d84-22.17",
                0x762f_9056,
                0x80000
            ),
            KAISERKN_SPR,
            KAISERKN_SPR_HI,
            KAISERKN_TM,
            KAISERKN_TM_HI,
            KAISERKN_AUD,
            KAISERKN_EN,
        ]
    ),
    f3_set!(
        "gblchmp",
        Some("kaiserkn"),
        "Global Champion (Ver 2.1A 1994/07/29)",
        "1994",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d84-25.20",
                0x2840_893f,
                "d84-24.19",
                0xbf20_c755,
                "d84-23.18",
                0x39f1_2a9b,
                "d84-28.17",
                0xef26_c1ec,
                0x80000
            ),
            KAISERKN_SPR,
            KAISERKN_SPR_HI,
            KAISERKN_TM,
            KAISERKN_TM_HI,
            KAISERKN_AUD,
            KAISERKN_EN,
        ]
    ),
    f3_set!(
        "dankuga",
        None,
        "Dan-Ku-Ga (Ver 0.0J 1994/12/13, prototype)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "dkg_mpr3.20",
                0xee15_31ca,
                "dkg_mpr2.19",
                0x18a4_748b,
                "dkg_mpr1.18",
                0x9756_6f69,
                "dkg_mpr0.17",
                0xad6a_da07,
                0x80000
            ),
            KAISERKN_SPR,
            KAISERKN_SPR_HI,
            KAISERKN_TM,
            KAISERKN_TM_HI,
            KAISERKN_AUD,
            KAISERKN_EN,
        ]
    ),
    // --- Darius Gaiden (4) ---
    f3_set!(
        "dariusg",
        None,
        "Darius Gaiden - Silver Hawk (Ver 2.5O 1994/09/19)",
        "1994",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d87-12.bin",
                0xde78_f328,
                "d87-11.bin",
                0xf7be_d18e,
                "d87-10.bin",
                0x4149_f66f,
                "d87-16.bin",
                0x8f7e_5901,
                0x80000
            ),
            DARIUSG_SPR,
            DARIUSG_SPR_HI,
            DARIUSG_TM,
            DARIUSG_TM_HI,
            DARIUSG_AUD,
            DARIUSG_EN,
        ]
    ),
    f3_set!(
        "dariusgj",
        Some("dariusg"),
        "Darius Gaiden - Silver Hawk (Ver 2.5J 1994/09/19)",
        "1994",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d87-12.bin",
                0xde78_f328,
                "d87-11.bin",
                0xf7be_d18e,
                "d87-10.bin",
                0x4149_f66f,
                "d87-09.bin",
                0x6170_382d,
                0x80000
            ),
            DARIUSG_SPR,
            DARIUSG_SPR_HI,
            DARIUSG_TM,
            DARIUSG_TM_HI,
            DARIUSG_AUD,
            DARIUSG_EN,
        ]
    ),
    f3_set!(
        "dariusgu",
        Some("dariusg"),
        "Darius Gaiden - Silver Hawk (Ver 2.5A 1994/09/19)",
        "1994",
        "Taito America",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d87-12.bin",
                0xde78_f328,
                "d87-11.bin",
                0xf7be_d18e,
                "d87-10.bin",
                0x4149_f66f,
                "d87-15.bin",
                0xf879_6997,
                0x80000
            ),
            DARIUSG_SPR,
            DARIUSG_SPR_HI,
            DARIUSG_TM,
            DARIUSG_TM_HI,
            DARIUSG_AUD,
            DARIUSG_EN,
        ]
    ),
    f3_set!(
        "dariusgx",
        None,
        "Darius Gaiden - Silver Hawk Extra Version (Ver 2.7J 1995/03/06) (Official Hack)",
        "1994",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "dge_mpr3.bin",
                0x1c1e_24a7,
                "dge_mpr2.bin",
                0x7be2_3e23,
                "dge_mpr1.bin",
                0xbc03_0f6f,
                "dge_mpr0.bin",
                0xc5bd_135c,
                0x80000
            ),
            DARIUSG_SPR,
            DARIUSG_SPR_HI,
            DARIUSG_TM,
            DARIUSG_TM_HI,
            DARIUSG_AUD,
            DARIUSG_EN,
        ]
    ),
    // --- Bubble Bobble II / Bubble Symphony (8) ---
    f3_set!(
        "bublbob2",
        None,
        "Bubble Bobble II (Ver 2.6O 1994/12/16)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d90-21.ic20",
                0x2a2b_771a,
                "d90-20.ic19",
                0xf01f_63b6,
                "d90-19.ic18",
                0x86ee_f19a,
                "d90-18.ic17",
                0xf5b8_cdce,
                0x40000
            ),
            BUBLBOB2_SPR,
            BUBLBOB2_SPR_HI,
            BUBLBOB2_TM,
            BUBLBOB2_TM_HI,
            BUBLBOB2_AUD,
            BUBLBOB2_EN,
        ]
    ),
    f3_set!(
        "bublbob2o",
        Some("bublbob2"),
        "Bubble Bobble II (Ver 2.5O 1994/10/05)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d90-12",
                0x9e52_3996,
                "d90-11",
                0xedfd_bb7f,
                "d90-10",
                0x8e95_7d3d,
                "d90-17",
                0x711f_1894,
                0x40000
            ),
            BUBLBOB2_SPR,
            BUBLBOB2_SPR_HI,
            BUBLBOB2_TM,
            BUBLBOB2_TM_HI,
            BUBLBOB2_AUD,
            BUBLBOB2_EN,
        ]
    ),
    f3_set!(
        "bublbob2p",
        Some("bublbob2"),
        "Bubble Bobble II (Ver 0.0J 1993/12/13, prototype)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "soft-3-8c9b.ic60",
                0x15d0_594e,
                "soft-2-0587.ic61",
                0xd1a5_231f,
                "soft-1-9a9c.ic62",
                0xc11a_4d26,
                "soft-0-a523.ic63",
                0x5813_1f9e,
                0x40000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "cq80-obj-0l-c166.ic8",
                        offset: 0x000000,
                        size: 0x80000,
                        crc32: 0x9bff_223b,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cq80-obj-0m-24f4.ic30",
                        offset: 0x000001,
                        size: 0x80000,
                        crc32: 0xee71_f643,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites_hi",
                total_size: 0x080000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "cq80-obj-0h-990d.ic32",
                    offset: 0,
                    size: 0x80000,
                    crc32: 0x4d3a_78e0,
                    flags: NONE
                }],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "cq80-scr0-5ba4.ic7",
                        offset: 0x000000,
                        size: 0x80000,
                        crc32: 0x044d_c38b,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "cq80-scr1-a5f3.ic6",
                        offset: 0x000001,
                        size: 0x80000,
                        crc32: 0x3cf3_a3ba,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "cq80-scr2-cc11.ic5",
                        offset: 0x000002,
                        size: 0x80000,
                        crc32: 0xb81a_a2c7,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "cq80-scr3-4266.ic4",
                        offset: 0x000003,
                        size: 0x80000,
                        crc32: 0xc114_583f,
                        flags: SKIP3
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "cq80-scr4-7fe1.ic3",
                    offset: 0,
                    size: 0x80000,
                    crc32: 0x2bba_1728,
                    flags: SKIP1
                }],
            },
            aud2!(
                0x180000,
                "snd-h-348f.ic66",
                0xf66e_60f2,
                "snd-l-4ec1.ic65",
                0xd302_d8bc,
                0x20000
            ),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x800000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "cq80-snd-data0-7b5f.ic43",
                        offset: 0x000000,
                        size: 0x80000,
                        crc32: 0xbf8f_26d3,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cq80-snd-data1-933b.ic44",
                        offset: 0x100000,
                        size: 0x80000,
                        crc32: 0x62b0_0475,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cq80-snd3-std5-3a9c.ic10",
                        offset: 0x600000,
                        size: 0x80000,
                        crc32: 0x2631_2451,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "cq80-snd2-std6-a148.ic11",
                        offset: 0x700000,
                        size: 0x80000,
                        crc32: 0x2eda_a9dc,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    f3_set!(
        "bubsymphe",
        Some("bublbob2"),
        "Bubble Symphony (Ver 2.5O 1994/10/05)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d90-12",
                0x9e52_3996,
                "d90-11",
                0xedfd_bb7f,
                "d90-10",
                0x8e95_7d3d,
                "d90-16",
                0xd12e_f19b,
                0x40000
            ),
            BUBLBOB2_SPR,
            BUBLBOB2_SPR_HI,
            BUBLBOB2_TM,
            BUBLBOB2_TM_HI,
            BUBLBOB2_AUD,
            BUBLBOB2_EN,
        ]
    ),
    f3_set!(
        "bubsymphu",
        Some("bublbob2"),
        "Bubble Symphony (Ver 2.5A 1994/10/05)",
        "1994",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d90-12",
                0x9e52_3996,
                "d90-11",
                0xedfd_bb7f,
                "d90-10",
                0x8e95_7d3d,
                "d90-15",
                0x0618_2802,
                0x40000
            ),
            BUBLBOB2_SPR,
            BUBLBOB2_SPR_HI,
            BUBLBOB2_TM,
            BUBLBOB2_TM_HI,
            BUBLBOB2_AUD,
            BUBLBOB2_EN,
        ]
    ),
    f3_set!(
        "bubsymphj",
        Some("bublbob2"),
        "Bubble Symphony (Ver 2.5J 1994/10/05)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d90-12",
                0x9e52_3996,
                "d90-11",
                0xedfd_bb7f,
                "d90-10",
                0x8e95_7d3d,
                "d90-09",
                0x3f20_90b7,
                0x40000
            ),
            BUBLBOB2_SPR,
            BUBLBOB2_SPR_HI,
            BUBLBOB2_TM,
            BUBLBOB2_TM_HI,
            BUBLBOB2_AUD,
            BUBLBOB2_EN,
        ]
    ),
    f3_set!(
        "bubsymphb",
        Some("bublbob2"),
        "Bubble Symphony (bootleg with OKI6295)",
        "1994",
        "bootleg",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "bsb_d12.bin",
                0xd051_60fc,
                "bsb_d13.bin",
                0x83fc_0d2c,
                "bsb_d14.bin",
                0xe6d4_9bb7,
                "bsb_d15.bin",
                0x014c_f8e0,
                0x40000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x300000,
                fill_byte: 0,
                entries: &[
                    RomEntry { name: "", offset: 0x000000, size: 0x080000, crc32: 0, flags: FILL },
                    RomEntry {
                        name: "bsb_d18.bin",
                        offset: 0x080000,
                        size: 0x080000,
                        crc32: 0x22d7_eeb5,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "bsb_d19.bin",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0xd368_01fd,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "bsb_d20.bin",
                        offset: 0x180000,
                        size: 0x080000,
                        crc32: 0x2022_2e15,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "bsb_d17.bin",
                        offset: 0x200000,
                        size: 0x080000,
                        crc32: 0xea2e_adfc,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "bsb_d16.bin",
                        offset: 0x280000,
                        size: 0x080000,
                        crc32: 0xedcc_d4e0,
                        flags: SWAP16
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "bsb_d15b.bin",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x7464_4ad4,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "bsb_d14b.bin",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0xc006_e832,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "bsb_d13b.bin",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x430a_f2aa,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "bsb_d12b.bin",
                        offset: 0x000003,
                        size: 0x080000,
                        crc32: 0xcb2e_2abb,
                        flags: SKIP3
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x080000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "bsb_d11b.bin",
                    offset: 0,
                    size: 0x080000,
                    crc32: 0xd060_7829,
                    flags: NONE
                }],
            },
            RomRegionDesc {
                name: "oki",
                total_size: 0x080000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "bsb_d11.bin",
                    offset: 0,
                    size: 0x080000,
                    crc32: 0x26bd_c617,
                    flags: NONE
                }],
            },
        ]
    ),
    f3_set!(
        "bubsymphba",
        Some("bublbob2"),
        "Seoul Symphony (Bubble Symphony bootleg with OKI6295)",
        "1994",
        "bootleg (SOFTV)",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "2-27c2000.bin",
                0xb267_28fa,
                "3-27c2000.bin",
                0xd740_6de1,
                "4-27c2000.bin",
                0x5a45_a291,
                "5-27c2000.bin",
                0xaad3_806b,
                0x40000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x300000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "8-27c4000.bin",
                        offset: 0x080000,
                        size: 0x080000,
                        crc32: 0x22d7_eeb5,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "9-27c4000.bin",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0xb8f7_b1c6,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "10-27c4000.bin",
                        offset: 0x180000,
                        size: 0x080000,
                        crc32: 0xd498_1f73,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "7-27c4000.bin",
                        offset: 0x200000,
                        size: 0x080000,
                        crc32: 0xc1c3_5f7b,
                        flags: SWAP16
                    },
                    RomEntry {
                        name: "6-27c4000.bin",
                        offset: 0x280000,
                        size: 0x080000,
                        crc32: 0x35a6_0e28,
                        flags: SWAP16
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "11-27c4000.bin",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x69f8_14b1,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "12-27c4000.bin",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0x95ad_d6ec,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "13-27c4000.bin",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x5d87_b202,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "14-27c4000.bin",
                        offset: 0x000003,
                        size: 0x080000,
                        crc32: 0x8be5_1e5a,
                        flags: SKIP3
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x080000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "15-27c4000.bin",
                    offset: 0,
                    size: 0x080000,
                    crc32: 0x45b3_cf43,
                    flags: NONE
                }],
            },
            RomRegionDesc {
                name: "oki",
                total_size: 0x080000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "1-27c4000.bin",
                    offset: 0,
                    size: 0x080000,
                    crc32: 0x26bd_c617,
                    flags: NONE
                }],
            },
        ]
    ),
    // --- Space Invaders DX F3 (1, cross-crate parent `spacedx` in `cab-taito`) ---
    f3_set!(
        "spcinvdj",
        Some("spacedx"),
        "Space Invaders DX (Ver 2.6J 1994/09/14) (F3 Version)",
        "1994",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "d93-04.bin",
                0xcd9a_4e5c,
                "d93-03.bin",
                0x0174_bfc1,
                "d93-02.bin",
                0x0192_2b31,
                "d93-01.bin",
                0x4a74_ab1c,
                0x20000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "d93-07.12",
                        offset: 0x000000,
                        size: 0x80000,
                        crc32: 0x8cf5_b972,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "d93-08.08",
                        offset: 0x000001,
                        size: 0x80000,
                        crc32: 0x4c11_af2b,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x040000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "d93-09.47",
                        offset: 0x000000,
                        size: 0x20000,
                        crc32: 0x9076_f663,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "d93-10.45",
                        offset: 0x000002,
                        size: 0x20000,
                        crc32: 0x8a3f_531b,
                        flags: G2S2
                    },
                ],
            },
            aud2!(0x140000, "d93-05.bin", 0xff36_5596, "d93-06.bin", 0xef7a_d400, 0x20000),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "d93-11.38",
                        offset: 0x000000,
                        size: 0x80000,
                        crc32: 0xdf58_53de,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "d93-12.39",
                        offset: 0x100000,
                        size: 0x80000,
                        crc32: 0xb0f7_1d60,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "d93-13.40",
                        offset: 0x200000,
                        size: 0x80000,
                        crc32: 0x2631_2451,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "d93-14.41",
                        offset: 0x300000,
                        size: 0x80000,
                        crc32: 0x2eda_a9dc,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    // --- Taito Power Goal / Hat Trick Hero '95 (4) ---
    f3_set!(
        "pwrgoal",
        None,
        "Taito Power Goal (Ver 2.5O 1994/11/03)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d94-18.20",
                0xb926_81c3,
                "d94-17.19",
                0x6009_333e,
                "d94-16.18",
                0xc6db_c9c8,
                "d94-22.17",
                0xf672_e487,
                0x40000
            ),
            PWRGOAL_SPR,
            PWRGOAL_SPR_HI,
            PWRGOAL_TM,
            PWRGOAL_TM_HI,
            PWRGOAL_AUD,
            PWRGOAL_EN,
        ]
    ),
    f3_set!(
        "hthero95",
        Some("pwrgoal"),
        "Hat Trick Hero '95 (Ver 2.5J 1994/11/03)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d94-18.20",
                0xb926_81c3,
                "d94-17.19",
                0x6009_333e,
                "d94-16.18",
                0xc6db_c9c8,
                "d94-15.17",
                0x187c_85ab,
                0x40000
            ),
            PWRGOAL_SPR,
            PWRGOAL_SPR_HI,
            PWRGOAL_TM,
            PWRGOAL_TM_HI,
            PWRGOAL_AUD,
            PWRGOAL_EN,
        ]
    ),
    f3_set!(
        "hthero95u",
        Some("pwrgoal"),
        "Hat Trick Hero '95 (Ver 2.5A 1994/11/03)",
        "1994",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d94-18.20",
                0xb926_81c3,
                "d94-17.19",
                0x6009_333e,
                "d94-16.18",
                0xc6db_c9c8,
                "d94-21.17",
                0x8175_d411,
                0x40000
            ),
            PWRGOAL_SPR,
            PWRGOAL_SPR_HI,
            PWRGOAL_TM,
            PWRGOAL_TM_HI,
            PWRGOAL_AUD,
            PWRGOAL_EN,
        ]
    ),
    f3_set!(
        "hthero95a",
        Some("pwrgoal"),
        "Hat Trick Hero '95 (Ver 2.6Asia 1994/11/17)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d94-26.20",
                0x3170_fa0b,
                "d94-25.19",
                0xdfd5_cbf9,
                "d94-24.18",
                0xd972_69cc,
                "d94-23.17",
                0x7109_2708,
                0x40000
            ),
            PWRGOAL_SPR,
            PWRGOAL_SPR_HI,
            PWRGOAL_TM,
            PWRGOAL_TM_HI,
            PWRGOAL_AUD,
            PWRGOAL_EN,
        ]
    ),
    // --- Quiz Theater (1) ---
    f3_set!(
        "qtheater",
        None,
        "Quiz Theater - 3tsu no Monogatari (Ver 2.3J 1994/11/10)",
        "1994",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "d95-12.20",
                0xfcee_76ee,
                "d95-11.19",
                0xb3c2_b8d5,
                "d95-10.18",
                0x8523_6e40,
                "d95-09.17",
                0xf456_519c,
                0x80000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "d95-02.12",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x74ce_6f3e,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "d95-01.8",
                        offset: 0x000001,
                        size: 0x200000,
                        crc32: 0x141b_eb7d,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "d95-06.47",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x70a0_dcbb,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "d95-05.45",
                        offset: 0x000002,
                        size: 0x200000,
                        crc32: 0x1a1a_852b,
                        flags: G2S2
                    },
                ],
            },
            aud2!(0x180000, "d95-07.32", 0x3c20_1d70, "d95-08.33", 0x01c2_3354, 0x40000),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x800000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "d95-03.38",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x4149_ea67,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "d95-04.41",
                        offset: 0x400000,
                        size: 0x200000,
                        crc32: 0xe904_9d16,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    // --- Elevator Action Returns / II (3) ---
    f3_set!(
        "elvactr",
        None,
        "Elevator Action Returns (Ver 2.2O 1995/02/20)",
        "1994",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e02-12.20",
                0xea5f_5a32,
                "e02-11.19",
                0xbcce_d8ff,
                "e02-10.18",
                0x72f1_b952,
                "e02-16.17",
                0xcd97_182b,
                0x80000
            ),
            ELVACTR_SPR,
            ELVACTR_SPR_HI,
            ELVACTR_TM,
            ELVACTR_TM_HI,
            ELVACTR_AUD,
            ELVACTR_EN,
        ]
    ),
    f3_set!(
        "elvactrj",
        Some("elvactr"),
        "Elevator Action Returns (Ver 2.2J 1995/02/20)",
        "1994",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e02-12.20",
                0xea5f_5a32,
                "e02-11.19",
                0xbcce_d8ff,
                "e02-10.18",
                0x72f1_b952,
                "e02-09.17",
                0x2399_7907,
                0x80000
            ),
            ELVACTR_SPR,
            ELVACTR_SPR_HI,
            ELVACTR_TM,
            ELVACTR_TM_HI,
            ELVACTR_AUD,
            ELVACTR_EN,
        ]
    ),
    f3_set!(
        "elvact2u",
        Some("elvactr"),
        "Elevator Action II (Ver 2.2A 1995/02/20)",
        "1994",
        "Taito America",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e02-12.20",
                0xea5f_5a32,
                "e02-11.19",
                0xbcce_d8ff,
                "e02-10.18",
                0x72f1_b952,
                "e02-15.17",
                0xba90_28bd,
                0x80000
            ),
            ELVACTR_SPR,
            ELVACTR_SPR_HI,
            ELVACTR_TM,
            ELVACTR_TM_HI,
            ELVACTR_AUD,
            ELVACTR_EN,
        ]
    ),
    // --- Recalhorn (1) ---
    f3_set!(
        "recalh",
        None,
        "Recalhorn (Ver 1.42J 1994/5/11, prototype)",
        "1994",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "rh_mpr3.bin",
                0x6520_2dd4,
                "rh_mpr2.bin",
                0x3eda_66db,
                "rh_mpr1.bin",
                0x536e_74ca,
                "rh_mpr0.bin",
                0x3802_5817,
                0x80000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "rh_objl.bin",
                        offset: 0x000000,
                        size: 0x100000,
                        crc32: 0xc177_2b55,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "rh_objm.bin",
                        offset: 0x000001,
                        size: 0x100000,
                        crc32: 0xef87_c0fd,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "rh_scrl.bin",
                        offset: 0x000000,
                        size: 0x100000,
                        crc32: 0x1e3f_6b79,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "rh_scrm.bin",
                        offset: 0x000002,
                        size: 0x100000,
                        crc32: 0x3720_0968,
                        flags: G2S2
                    },
                ],
            },
            aud2!(0x140000, "rh_spr1.bin", 0x504c_bc1d, "rh_spr0.bin", 0x78fb_a467, 0x20000),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x800000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "rh_snd0.bin",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x386f_5e1b,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "rh_snd1.bin",
                        offset: 0x600000,
                        size: 0x100000,
                        crc32: 0xed89_4fe1,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x80,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: "recalh.nv",
                    offset: 0,
                    size: 0x80,
                    crc32: 0x3e24_cc80,
                    flags: OPT
                }]
            },
        ]
    ),
    // --- Space Invaders '95 / Akkanvader (3, ROT270) ---
    f3_set!(
        "spcinv95",
        None,
        "Space Invaders '95: The Attack Of Lunar Loonies (Ver 2.5O 1995/06/14)",
        "1995",
        "Taito",
        SCREEN_224_ROT270,
        false,
        &[
            main4!(
                "e06-14.20",
                0x71ba_7f00,
                "e06-13.19",
                0xf506_ba4b,
                "e06-12.18",
                0x06cb_d72b,
                "e06-16.17",
                0xd1eb_3195,
                0x20000
            ),
            SPCINV95_SPR,
            SPCINV95_SPR_HI,
            SPCINV95_TM,
            SPCINV95_TM_HI,
            SPCINV95_AUD,
            SPCINV95_EN,
        ]
    ),
    f3_set!(
        "spcinv95u",
        Some("spcinv95"),
        "Space Invaders '95: The Attack Of Lunar Loonies (Ver 2.5A 1995/06/14)",
        "1995",
        "Taito America",
        SCREEN_224_ROT270,
        false,
        &[
            main4!(
                "e06-14.20",
                0x71ba_7f00,
                "e06-13.19",
                0xf506_ba4b,
                "e06-12.18",
                0x06cb_d72b,
                "e06-15.17",
                0xa6ec_0103,
                0x20000
            ),
            SPCINV95_SPR,
            SPCINV95_SPR_HI,
            SPCINV95_TM,
            SPCINV95_TM_HI,
            SPCINV95_AUD,
            SPCINV95_EN,
        ]
    ),
    f3_set!(
        "akkanvdr",
        Some("spcinv95"),
        "Akkanvader (Ver 2.5J 1995/06/14)",
        "1995",
        "Taito",
        SCREEN_224_ROT270,
        false,
        &[
            main4!(
                "e06-14.20",
                0x71ba_7f00,
                "e06-13.19",
                0xf506_ba4b,
                "e06-12.18",
                0x06cb_d72b,
                "e06-11.17",
                0x3fe5_50b9,
                0x20000
            ),
            SPCINV95_SPR,
            SPCINV95_SPR_HI,
            SPCINV95_TM,
            SPCINV95_TM_HI,
            SPCINV95_AUD,
            SPCINV95_EN,
        ]
    ),
    // --- Twin Qix (1) ---
    f3_set!(
        "twinqix",
        None,
        "Twin Qix (Ver 1.0A 1995/01/17, prototype)",
        "1995",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "mpr0-3.b60",
                0x1a63_d0de,
                "mpr0-2.b61",
                0x45a7_0987,
                "mpr0-1.b62",
                0x531f_9447,
                "mpr0-0.b63",
                0xa4c4_4c11,
                0x40000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "obj0-0.a08",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0xc6ea_845c,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj0-1.a20",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0x8c12_b7fb,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "scr0-0.b07",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x9a1b_9b34,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-1.b06",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0xe9be_f879,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-2.b05",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0xcac6_854b,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-3.b04",
                        offset: 0x000003,
                        size: 0x080000,
                        crc32: 0xce06_3034,
                        flags: SKIP3
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "scr0-4.b03",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0xd322_80fe,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "scr0-5.b02",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0xfdd1_a85b,
                        flags: SKIP1
                    },
                ],
            },
            aud2!(0x180000, "spr0-1.b66", 0x4b20_e99d, "spr0-0.b65", 0x2569_eb30, 0x40000),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "snd-0.b43",
                        offset: 0x000000,
                        size: 0x80000,
                        crc32: 0xad54_05a9,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-1.b44",
                        offset: 0x100000,
                        size: 0x80000,
                        crc32: 0x2748_64af,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-14.b10",
                        offset: 0x200000,
                        size: 0x80000,
                        crc32: 0x2631_2451,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-15.b11",
                        offset: 0x300000,
                        size: 0x80000,
                        crc32: 0x2eda_a9dc,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    // --- Quiz de Hyuu!Hyuu! (1) ---
    f3_set!(
        "quizhuhu",
        None,
        "Moriguchi Hiroko no Quiz de Hyuu!Hyuu! (Ver 2.2J 1995/05/25)",
        "1995",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e08-16.20",
                0xfaa8_f373,
                "e08-15.19",
                0x23ac_f231,
                "e08-14.18",
                0x33a4_951d,
                "e08-13.17",
                0x0936_fd2a,
                0x80000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x600000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e08-06.12",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x8dad_c9ac,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e08-04.8",
                        offset: 0x000001,
                        size: 0x200000,
                        crc32: 0x5423_721d,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e08-05.11",
                        offset: 0x400000,
                        size: 0x100000,
                        crc32: 0x79d2_e516,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e08-03.7",
                        offset: 0x400001,
                        size: 0x100000,
                        crc32: 0x07b9_ab6a,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites_hi",
                total_size: 0x300000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e08-02.4",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0xd89e_b067,
                        flags: NONE
                    },
                    RomEntry {
                        name: "e08-01.3",
                        offset: 0x200000,
                        size: 0x100000,
                        crc32: 0x9022_3c06,
                        flags: NONE
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e08-12.47",
                        offset: 0x000000,
                        size: 0x100000,
                        crc32: 0x6c71_1d36,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "e08-11.45",
                        offset: 0x000002,
                        size: 0x100000,
                        crc32: 0x5677_5a60,
                        flags: G2S2
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x100000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "e08-10.43",
                    offset: 0,
                    size: 0x100000,
                    crc32: 0x60ab_c71b,
                    flags: NONE
                }],
            },
            aud2!(0x140000, "e08-18.32", 0xe695_497e, "e08-17.33", 0xfafc_7e4e, 0x20000),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x1000000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e08-07.38",
                        offset: 0x400000,
                        size: 0x200000,
                        crc32: 0xc05d_c85b,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e08-08.39",
                        offset: 0x800000,
                        size: 0x200000,
                        crc32: 0x3eb9_4a99,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e08-09.41",
                        offset: 0xc00000,
                        size: 0x200000,
                        crc32: 0x200b_26ee,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    // --- Puzzle Bobble 2 / 2X / Bust-A-Move Again (5) ---
    f3_set!(
        "pbobble2",
        None,
        "Puzzle Bobble 2 (Ver 2.3O 1995/07/31)",
        "1995",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e10-24.bin",
                0xf9d0_794b,
                "e10-23.bin",
                0x56a6_6435,
                "e10-22.bin",
                0x7b12_105d,
                "e10-25.bin",
                0xff04_07d3,
                0x40000
            ),
            PBOBBLE2_SPR,
            PBOBBLE2_TM,
            PBOBBLE2_TM_HI,
            PBOBBLE2_AUD,
            PBOBBLE2_EN,
        ]
    ),
    f3_set!(
        "pbobble2o",
        Some("pbobble2"),
        "Puzzle Bobble 2 (Ver 2.2O 1995/07/20)",
        "1995",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e10-11.20",
                0xb82f_81da,
                "e10-10.19",
                0xf432_267a,
                "e10-09.18",
                0xe0b1_b599,
                "e10-15.17",
                0xa2c0_a268,
                0x40000
            ),
            PBOBBLE2_SPR,
            PBOBBLE2_TM,
            PBOBBLE2_TM_HI,
            PBOBBLE2_AUD,
            PBOBBLE2_EN,
        ]
    ),
    f3_set!(
        "pbobble2j",
        Some("pbobble2"),
        "Puzzle Bobble 2 (Ver 2.2J 1995/07/20)",
        "1995",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e10-11.20",
                0xb82f_81da,
                "e10-10.19",
                0xf432_267a,
                "e10-09.18",
                0xe0b1_b599,
                "e10-08.17",
                0x4cce_c344,
                0x40000
            ),
            PBOBBLE2_SPR,
            PBOBBLE2_TM,
            PBOBBLE2_TM_HI,
            PBOBBLE2_AUD,
            PBOBBLE2_EN,
        ]
    ),
    f3_set!(
        "pbobble2u",
        Some("pbobble2"),
        "Bust-A-Move Again (Ver 2.3A 1995/07/31)",
        "1995",
        "Taito America",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e10-20.20",
                0x97eb_15c6,
                "e10-19.19",
                0x7082_d796,
                "e10-18.18",
                0x2ffa_3ef2,
                "e10-14.17",
                0x4a19_ed67,
                0x40000
            ),
            PBOBBLE2_SPR,
            PBOBBLE2_TM,
            PBOBBLE2_TM_HI,
            aud2!(0x180000, "e10-16.32", 0x765c_e77a, "e10-17.33", 0x0aec_3b1e, 0x40000),
            PBOBBLE2_EN,
        ]
    ),
    f3_set!(
        "pbobble2x",
        Some("pbobble2"),
        "Puzzle Bobble 2X (Ver 2.2J 1995/11/11)",
        "1995",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e10-29.20",
                0xf1e9_ad3f,
                "e10-28.19",
                0x412a_3602,
                "e10-27.18",
                0x88cc_0b5c,
                "e10-26.17",
                0xa5c2_4047,
                0x40000
            ),
            PBOBBLE2_SPR,
            PBOBBLE2_TM,
            PBOBBLE2_TM_HI,
            aud2!(0x180000, "e10-30.32", 0xbb09_0c1e, "e10-31.33", 0xf4b8_8d65, 0x40000),
            PBOBBLE2_EN,
        ]
    ),
    // --- Gekirindan (2, ROT270) ---
    f3_set!(
        "gekiridn",
        None,
        "Gekirindan (Ver 2.3O 1995/09/21)",
        "1995",
        "Taito",
        SCREEN_232_ROT270,
        false,
        &[
            main4!(
                "e11-12.ic20",
                0x6a7a_aacf,
                "e11-11.ic19",
                0x2284_a08e,
                "e11-10.ic18",
                0x8795_e6ba,
                "e11-15.ic17",
                0x5aef_1fd8,
                0x40000
            ),
            GEKIRIDN_SPR,
            GEKIRIDN_SPR_HI,
            GEKIRIDN_TM,
            GEKIRIDN_TM_HI,
            GEKIRIDN_AUD,
            GEKIRIDN_EN,
        ]
    ),
    f3_set!(
        "gekiridnj",
        Some("gekiridn"),
        "Gekirindan (Ver 2.3J 1995/09/21)",
        "1995",
        "Taito",
        SCREEN_232_ROT270,
        false,
        &[
            main4!(
                "e11-12.ic20",
                0x6a7a_aacf,
                "e11-11.ic19",
                0x2284_a08e,
                "e11-10.ic18",
                0x8795_e6ba,
                "e11-09.ic17",
                0xb4e1_7ef4,
                0x40000
            ),
            GEKIRIDN_SPR,
            GEKIRIDN_SPR_HI,
            GEKIRIDN_TM,
            GEKIRIDN_TM_HI,
            GEKIRIDN_AUD,
            GEKIRIDN_EN,
        ]
    ),
    // --- Twin Cobra II / Kyukyoku Tiger II (3, ROT270) ---
    f3_set!(
        "tcobra2",
        None,
        "Twin Cobra II (Ver 2.1O 1995/11/30)",
        "1995",
        "Takumi / Taito",
        SCREEN_232_ROT270,
        false,
        &[
            main4!(
                "e15-14.ic20",
                0xb527_b733,
                "e15-13.ic19",
                0x0f03_daf7,
                "e15-12.ic18",
                0x59d8_32f2,
                "e15-18.ic17",
                0x4908_c3aa,
                0x40000
            ),
            TCOBRA2_SPR,
            TCOBRA2_TM,
            TCOBRA2_AUD,
            TCOBRA2_EN,
        ]
    ),
    f3_set!(
        "tcobra2u",
        Some("tcobra2"),
        "Twin Cobra II (Ver 2.1A 1995/11/30)",
        "1995",
        "Takumi / Taito America",
        SCREEN_232_ROT270,
        false,
        &[
            main4!(
                "e15-14.ic20",
                0xb527_b733,
                "e15-13.ic19",
                0x0f03_daf7,
                "e15-12.ic18",
                0x59d8_32f2,
                "e15-17.ic17",
                0x3e0f_f33c,
                0x40000
            ),
            TCOBRA2_SPR,
            TCOBRA2_TM,
            TCOBRA2_AUD,
            TCOBRA2_EN,
        ]
    ),
    f3_set!(
        "ktiger2",
        Some("tcobra2"),
        "Kyukyoku Tiger II (Ver 2.1J 1995/11/30)",
        "1995",
        "Takumi / Taito",
        SCREEN_232_ROT270,
        false,
        &[
            main4!(
                "e15-14.ic20",
                0xb527_b733,
                "e15-13.ic19",
                0x0f03_daf7,
                "e15-12.ic18",
                0x59d8_32f2,
                "e15-11.ic17",
                0xa706_a286,
                0x40000
            ),
            TCOBRA2_SPR,
            TCOBRA2_TM,
            TCOBRA2_AUD,
            TCOBRA2_EN,
        ]
    ),
    // --- Bubble Memories (3) ---
    f3_set!(
        "bubblem",
        None,
        "Bubble Memories: The Story Of Bubble Bobble III (Ver 2.4O 1996/02/15)",
        "1995",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "e21-21.20",
                0xcac4_169c,
                "e21-20.19",
                0x7727_c673,
                "e21-19.18",
                0xbe0b_907d,
                "e21-18.17",
                0xd14e_313a,
                0x80000
            ),
            BUBBLEM_SPR,
            BUBBLEM_TM,
            BUBBLEM_TM_HI,
            BUBBLEM_AUD,
            BUBBLEM_EN,
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x80,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: "bubblem.nv",
                    offset: 0,
                    size: 0x80,
                    crc32: 0x9a59_326e,
                    flags: OPT
                }]
            },
        ]
    ),
    f3_set!(
        "bubblemu",
        Some("bubblem"),
        "Bubble Memories: The Story Of Bubble Bobble III (Ver 2.5A 1996/02/21)",
        "1995",
        "Taito America",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "e21-17.20",
                0x0b72_e8f1,
                "e21-16.19",
                0xb473_54cc,
                "e21-15.18",
                0x64bf_2c24,
                "e21-14.17",
                0x48ae_cd47,
                0x80000
            ),
            BUBBLEM_SPR,
            BUBBLEM_TM,
            BUBBLEM_TM_HI,
            BUBBLEM_AUD,
            BUBBLEM_EN,
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x80,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: "bubblemu.nv",
                    offset: 0,
                    size: 0x80,
                    crc32: 0xa503_276c,
                    flags: OPT
                }]
            },
        ]
    ),
    f3_set!(
        "bubblemj",
        Some("bubblem"),
        "Bubble Memories: The Story Of Bubble Bobble III (Ver 2.3J 1996/02/07)",
        "1995",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "e21-11.20",
                0xdf0e_eae4,
                "e21-10.19",
                0xcdfb_58f6,
                "e21-09.18",
                0x6c30_5f17,
                "e21-08.17",
                0x2738_1ae2,
                0x80000
            ),
            BUBBLEM_SPR,
            BUBBLEM_TM,
            BUBBLEM_TM_HI,
            BUBBLEM_AUD,
            BUBBLEM_EN,
            RomRegionDesc {
                name: "eeprom",
                total_size: 0x80,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: "bubblemj.nv",
                    offset: 0,
                    size: 0x80,
                    crc32: 0xcb4e_f35c,
                    flags: OPT
                }]
            },
        ]
    ),
    // --- Cleopatra Fortune (2) ---
    f3_set!(
        "cleopatr",
        None,
        "Cleopatra Fortune (Ver 2.1J 1996/09/05)",
        "1996",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "e28-10.bin",
                0x013f_bc39,
                "e28-09.bin",
                0x1c48_a1f9,
                "e28-08.bin",
                0x7564_f199,
                "e28-07.bin",
                0xa507_797b,
                0x80000
            ),
            CLEOPATR_SPR,
            CLEOPATR_TM,
            CLEOPATR_TM_HI,
            CLEOPATR_AUD,
            CLEOPATR_EN,
        ]
    ),
    f3_set!(
        "cleopatro",
        Some("cleopatr"),
        "Cleopatra Fortune (Ver 2.1O 1996/09/05, bootleg)",
        "1996",
        "bootleg",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "ic20.bin",
                0x80df_c893,
                "ic19.bin",
                0x666e_8ca6,
                "ic18.bin",
                0x9f2d_4f69,
                "ic17.bin",
                0xf892_f60e,
                0x20000
            ),
            CLEOPATR_SPR,
            CLEOPATR_TM,
            CLEOPATR_TM_HI,
            CLEOPATR_AUD,
            CLEOPATR_EN,
        ]
    ),
    // --- Puzzle Bobble 3 (3) ---
    f3_set!(
        "pbobble3",
        None,
        "Puzzle Bobble 3 (Ver 2.1O 1996/09/27)",
        "1996",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e29-12.rom",
                0x9eb1_9a00,
                "e29-11.rom",
                0xe54a_da97,
                "e29-10.rom",
                0x1502_a122,
                "e29-16.rom",
                0xaac2_93da,
                0x80000
            ),
            PBOBBLE3_SPR,
            PBOBBLE3_TM,
            PBOBBLE3_TM_HI,
            PBOBBLE3_AUD,
            PBOBBLE3_EN,
        ]
    ),
    f3_set!(
        "pbobble3u",
        Some("pbobble3"),
        "Puzzle Bobble 3 (Ver 2.1A 1996/09/27)",
        "1996",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e29-12.rom",
                0x9eb1_9a00,
                "e29-11.rom",
                0xe54a_da97,
                "e29-10.rom",
                0x1502_a122,
                "e29-15.bin",
                0xddc5_a34c,
                0x80000
            ),
            PBOBBLE3_SPR,
            PBOBBLE3_TM,
            PBOBBLE3_TM_HI,
            PBOBBLE3_AUD,
            PBOBBLE3_EN,
        ]
    ),
    f3_set!(
        "pbobble3j",
        Some("pbobble3"),
        "Puzzle Bobble 3 (Ver 2.1J 1996/09/27)",
        "1996",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e29-12.ic20",
                0x9eb1_9a00,
                "e29-11.ic19",
                0xe54a_da97,
                "e29-10.ic18",
                0x1502_a122,
                "e29-09.ic17",
                0x44cc_f2f6,
                0x80000
            ),
            PBOBBLE3_SPR,
            PBOBBLE3_TM,
            PBOBBLE3_TM_HI,
            PBOBBLE3_AUD,
            PBOBBLE3_EN,
        ]
    ),
    // --- Arkanoid Returns (3, spinner/dial -> uses_pointer: true) ---
    f3_set!(
        "arkretrn",
        None,
        "Arkanoid Returns (Ver 2.02O 1997/02/10)",
        "1997",
        "Taito",
        SCREEN_232_H,
        true,
        &[
            main4!(
                "e36-11.20",
                0xb50c_fb92,
                "e36-10.19",
                0xc940_dba1,
                "e36-09.18",
                0xf169_85e0,
                "e36-15.17",
                0x4467_ff37,
                0x40000
            ),
            ARKRETRN_SPR,
            ARKRETRN_SPR_HI,
            ARKRETRN_TM,
            ARKRETRN_TM_HI,
            ARKRETRN_AUD,
            ARKRETRN_EN,
        ]
    ),
    f3_set!(
        "arkretrnu",
        Some("arkretrn"),
        "Arkanoid Returns (Ver 2.02A 1997/02/10)",
        "1997",
        "Taito",
        SCREEN_232_H,
        true,
        &[
            main4!(
                "e36-11.20",
                0xb50c_fb92,
                "e36-10.19",
                0xc940_dba1,
                "e36-09.18",
                0xf169_85e0,
                "e36-14.17",
                0x3360_cfa1,
                0x40000
            ),
            ARKRETRN_SPR,
            ARKRETRN_SPR_HI,
            ARKRETRN_TM,
            ARKRETRN_TM_HI,
            ARKRETRN_AUD,
            ARKRETRN_EN,
        ]
    ),
    f3_set!(
        "arkretrnj",
        Some("arkretrn"),
        "Arkanoid Returns (Ver 2.02J 1997/02/10)",
        "1997",
        "Taito",
        SCREEN_232_H,
        true,
        &[
            main4!(
                "e36-11.20",
                0xb50c_fb92,
                "e36-10.19",
                0xc940_dba1,
                "e36-09.18",
                0xf169_85e0,
                "e36-08.17",
                0xaa69_9e1b,
                0x40000
            ),
            ARKRETRN_SPR,
            ARKRETRN_SPR_HI,
            ARKRETRN_TM,
            ARKRETRN_TM_HI,
            ARKRETRN_AUD,
            ARKRETRN_EN,
        ]
    ),
    // --- Kirameki Star Road (1, banked sound ROM) ---
    f3_set!(
        "kirameki",
        None,
        "Kirameki Star Road (Ver 2.10J 1997/08/29)",
        "1997",
        "Taito",
        SCREEN_224_H,
        false,
        &[
            main4!(
                "e44-19.20",
                0x2f3b_239a,
                "e44-18.19",
                0x3137_c8bc,
                "e44-17.18",
                0x5905_cd20,
                "e44-16.17",
                0x5e9a_c3fd,
                0x80000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0xc00000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e44-06.12",
                        offset: 0x0000000,
                        size: 0x400000,
                        crc32: 0x8052_6d58,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e44-04.8",
                        offset: 0x0000001,
                        size: 0x400000,
                        crc32: 0x28c7_c295,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e44-05.11",
                        offset: 0x0800000,
                        size: 0x200000,
                        crc32: 0x0fbc_2b26,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e44-03.7",
                        offset: 0x0800001,
                        size: 0x200000,
                        crc32: 0xd9e6_3fb0,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites_hi",
                total_size: 0x600000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e44-02.4",
                        offset: 0x0000000,
                        size: 0x400000,
                        crc32: 0x5481_efde,
                        flags: NONE
                    },
                    RomEntry {
                        name: "e44-01.3",
                        offset: 0x0400000,
                        size: 0x200000,
                        crc32: 0xc4bd_f727,
                        flags: NONE
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x600000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e44-14.47",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x4597_c034,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "e44-12.45",
                        offset: 0x000002,
                        size: 0x200000,
                        crc32: 0x7160_a181,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "e44-13.46",
                        offset: 0x400000,
                        size: 0x100000,
                        crc32: 0x0b01_6c4e,
                        flags: G2S2
                    },
                    RomEntry {
                        name: "e44-11.44",
                        offset: 0x400002,
                        size: 0x100000,
                        crc32: 0x34d8_4143,
                        flags: G2S2
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x300000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e44-10.43",
                        offset: 0x000000,
                        size: 0x200000,
                        crc32: 0x326f_738e,
                        flags: NONE
                    },
                    RomEntry {
                        name: "e44-09.42",
                        offset: 0x200000,
                        size: 0x100000,
                        crc32: 0xa8e6_8eb7,
                        flags: NONE
                    },
                ],
            },
            RomRegionDesc {
                name: "taito_en:audiocpu",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e44-20.51",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0x4df7_e051,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e44-21.52",
                        offset: 0x100001,
                        size: 0x080000,
                        crc32: 0xd31b_94b8,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e44-15.53",
                        offset: 0x200000,
                        size: 0x200000,
                        crc32: 0x5043_b608,
                        flags: SWAP16
                    },
                ],
            },
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x1000000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "e44-07.38",
                        offset: 0x000000,
                        size: 0x400000,
                        crc32: 0xa9e2_8544,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "e44-08.39",
                        offset: 0x800000,
                        size: 0x400000,
                        crc32: 0x33ba_3037,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
    // --- Puchi Carat (3, spinner/dial -> uses_pointer: true) ---
    f3_set!(
        "puchicar",
        None,
        "Puchi Carat (Ver 2.02O 1997/10/29)",
        "1997",
        "Taito",
        SCREEN_232_H,
        true,
        &[
            main4!(
                "e46-16.ic20",
                0xcf2a_ccdf,
                "e46-15.ic19",
                0xc32c_6ed8,
                "e46-14.ic18",
                0xa154_c300,
                "e46-18.ic17",
                0x396e_3122,
                0x80000
            ),
            PUCHICAR_SPR,
            PUCHICAR_SPR_HI,
            PUCHICAR_TM,
            PUCHICAR_TM_HI,
            PUCHICAR_AUD,
            PUCHICAR_EN,
        ]
    ),
    f3_set!(
        "puchicaru",
        Some("puchicar"),
        "Puchi Carat (Ver 2.04A 1997/11/08)",
        "1997",
        "Taito America",
        SCREEN_232_H,
        true,
        &[
            main4!(
                "e46-29.ic20",
                0x6df3_9fc3,
                "e46-28.ic19",
                0x06a2_9747,
                "e46-27.ic18",
                0x9441_cc7c,
                "e46-17.ic17",
                0xa0ff_0e8c,
                0x80000
            ),
            PUCHICAR_SPR,
            PUCHICAR_SPR_HI,
            PUCHICAR_TM,
            PUCHICAR_TM_HI,
            PUCHICAR_AUD,
            PUCHICAR_EN,
        ]
    ),
    f3_set!(
        "puchicarj",
        Some("puchicar"),
        "Puchi Carat (Ver 2.02J 1997/10/29)",
        "1997",
        "Taito",
        SCREEN_232_H,
        true,
        &[
            main4!(
                "e46-16.ic20",
                0xcf2a_ccdf,
                "e46-15.ic19",
                0xc32c_6ed8,
                "e46-14.ic18",
                0xa154_c300,
                "e46-13.ic17",
                0x59fb_df3a,
                0x80000
            ),
            PUCHICAR_SPR,
            PUCHICAR_SPR_HI,
            PUCHICAR_TM,
            PUCHICAR_TM_HI,
            aud2!(0x180000, "e46-19.ic32", 0x2624_eba0, "e46-20.ic33", 0x065e_934f, 0x40000),
            PUCHICAR_EN,
        ]
    ),
    // --- Puzzle Bobble 4 (3) ---
    f3_set!(
        "pbobble4",
        None,
        "Puzzle Bobble 4 (Ver 2.04O 1997/12/19)",
        "1997",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e49-12.20",
                0xfffe_a203,
                "e49-11.19",
                0xbf69_a087,
                "e49-10.18",
                0x0307_460b,
                "e49-16.17",
                0x0a02_1624,
                0x80000
            ),
            PBOBBLE4_SPR,
            PBOBBLE4_TM,
            PBOBBLE4_TM_HI,
            PBOBBLE4_AUD,
            PBOBBLE4_EN,
        ]
    ),
    f3_set!(
        "pbobble4j",
        Some("pbobble4"),
        "Puzzle Bobble 4 (Ver 2.04J 1997/12/19)",
        "1997",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e49-12.20",
                0xfffe_a203,
                "e49-11.19",
                0xbf69_a087,
                "e49-10.18",
                0x0307_460b,
                "e49-09.17",
                0xe40c_7708,
                0x80000
            ),
            PBOBBLE4_SPR,
            PBOBBLE4_TM,
            PBOBBLE4_TM_HI,
            PBOBBLE4_AUD,
            PBOBBLE4_EN,
        ]
    ),
    f3_set!(
        "pbobble4u",
        Some("pbobble4"),
        "Puzzle Bobble 4 (Ver 2.04A 1997/12/19)",
        "1997",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e49-12.20",
                0xfffe_a203,
                "e49-11.19",
                0xbf69_a087,
                "e49-10.18",
                0x0307_460b,
                "e49-15.17",
                0x7d05_26b2,
                0x80000
            ),
            PBOBBLE4_SPR,
            PBOBBLE4_TM,
            PBOBBLE4_TM_HI,
            PBOBBLE4_AUD,
            PBOBBLE4_EN,
        ]
    ),
    // --- Pop'n Pop (3) ---
    f3_set!(
        "popnpop",
        None,
        "Pop'n Pop (Ver 2.07O 1998/02/09)",
        "1997",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e51-12.20",
                0x86a2_37d5,
                "e51-11.19",
                0x8a49_f34f,
                "e51-10.18",
                0x4bce_68f8,
                "e51-16.17",
                0x2a9d_8e0f,
                0x80000
            ),
            POPNPOP_SPR,
            POPNPOP_SPR_HI,
            POPNPOP_TM,
            POPNPOP_TM_HI,
            POPNPOP_AUD,
            POPNPOP_EN,
        ]
    ),
    f3_set!(
        "popnpopj",
        Some("popnpop"),
        "Pop'n Pop (Ver 2.07J 1998/02/09)",
        "1997",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e51-12.20",
                0x86a2_37d5,
                "e51-11.19",
                0x8a49_f34f,
                "e51-10.18",
                0x4bce_68f8,
                "e51-09.17",
                0x4a08_6017,
                0x80000
            ),
            POPNPOP_SPR,
            POPNPOP_SPR_HI,
            POPNPOP_TM,
            POPNPOP_TM_HI,
            POPNPOP_AUD,
            POPNPOP_EN,
        ]
    ),
    f3_set!(
        "popnpopu",
        Some("popnpop"),
        "Pop'n Pop (Ver 2.07A 1998/02/09)",
        "1997",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e51-12.20",
                0x86a2_37d5,
                "e51-11.19",
                0x8a49_f34f,
                "e51-10.18",
                0x4bce_68f8,
                "e51-15.17",
                0x1ad7_7903,
                0x80000
            ),
            POPNPOP_SPR,
            POPNPOP_SPR_HI,
            POPNPOP_TM,
            POPNPOP_TM_HI,
            POPNPOP_AUD,
            POPNPOP_EN,
        ]
    ),
    // --- Land Maker (3) ---
    f3_set!(
        "landmakr",
        None,
        "Land Maker (Ver 2.02O 1998/06/02)",
        "1998",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e61-19.20",
                0xf92e_ccd0,
                "e61-18.19",
                0x5a26_c9e0,
                "e61-17.18",
                0x7107_76a8,
                "e61-16.17",
                0xb073_cda9,
                0x80000
            ),
            LANDMAKR_SPR,
            LANDMAKR_SPR_HI,
            LANDMAKR_TM,
            LANDMAKR_TM_HI,
            LANDMAKR_AUD,
            LANDMAKR_EN,
        ]
    ),
    f3_set!(
        "landmakrj",
        Some("landmakr"),
        "Land Maker (Ver 2.01J 1998/06/01)",
        "1998",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "e61-13.20",
                0x0af7_56a2,
                "e61-12.19",
                0x636b_3df9,
                "e61-11.18",
                0x279a_0ee4,
                "e61-10.17",
                0xdaab_f2b2,
                0x80000
            ),
            LANDMAKR_SPR,
            LANDMAKR_SPR_HI,
            LANDMAKR_TM,
            LANDMAKR_TM_HI,
            LANDMAKR_AUD,
            LANDMAKR_EN,
        ]
    ),
    f3_set!(
        "landmakrp",
        Some("landmakr"),
        "Land Maker (Ver 2.02O 1998/06/02, prototype)",
        "1998",
        "Taito",
        SCREEN_232_H,
        false,
        &[
            main4!(
                "mpro-3.60",
                0xf92e_ccd0,
                "mpro-2.61",
                0x5a26_c9e0,
                "mpro-1.62",
                0x7107_76a8,
                "mpro-0.63",
                0xbc71_dd2f,
                0x80000
            ),
            RomRegionDesc {
                name: "sprites",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "obj0-0.8",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x4b86_2c1b,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj1-0.7",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0x9050_2355,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj2-0.6",
                        offset: 0x200000,
                        size: 0x080000,
                        crc32: 0x3bff_e4b2,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj3-0.5",
                        offset: 0x300000,
                        size: 0x080000,
                        crc32: 0x3a0e_1479,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj0-1.20",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0x1dc6_e1ae,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj1-1.19",
                        offset: 0x100001,
                        size: 0x080000,
                        crc32: 0xa24e_db24,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj2-1.18",
                        offset: 0x200001,
                        size: 0x080000,
                        crc32: 0x1b2a_87f3,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "obj3-1.17",
                        offset: 0x300001,
                        size: 0x080000,
                        crc32: 0xc7e9_1180,
                        flags: SKIP1
                    },
                ],
            },
            RomRegionDesc {
                name: "sprites_hi",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "obj0-2.32",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x94cc_01d0,
                        flags: NONE
                    },
                    RomEntry {
                        name: "obj1-2.31",
                        offset: 0x080000,
                        size: 0x080000,
                        crc32: 0xc275_7722,
                        flags: NONE
                    },
                    RomEntry {
                        name: "obj2-2.30",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0x9345_56ff,
                        flags: NONE
                    },
                    RomEntry {
                        name: "obj3-2.29",
                        offset: 0x180000,
                        size: 0x080000,
                        crc32: 0x97f0_f777,
                        flags: NONE
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap",
                total_size: 0x400000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "scr0-0.7",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0xda6b_a562,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-1.6",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0x8c20_1d27,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-2.5",
                        offset: 0x000002,
                        size: 0x080000,
                        crc32: 0x3675_6b9c,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr0-3.4",
                        offset: 0x000003,
                        size: 0x080000,
                        crc32: 0x4e02_74f3,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr1-0.19",
                        offset: 0x200000,
                        size: 0x080000,
                        crc32: 0x2689_f716,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr1-1.18",
                        offset: 0x200001,
                        size: 0x080000,
                        crc32: 0xf308_6949,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr1-2.17",
                        offset: 0x200002,
                        size: 0x080000,
                        crc32: 0x7841_468a,
                        flags: SKIP3
                    },
                    RomEntry {
                        name: "scr1-3.16",
                        offset: 0x200003,
                        size: 0x080000,
                        crc32: 0x926a_d229,
                        flags: SKIP3
                    },
                ],
            },
            RomRegionDesc {
                name: "tilemap_hi",
                total_size: 0x200000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "scr0-4.3",
                        offset: 0x000000,
                        size: 0x080000,
                        crc32: 0x5b3c_f564,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "scr0-5.2",
                        offset: 0x000001,
                        size: 0x080000,
                        crc32: 0x8e1e_a0fe,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "scr1-4.15",
                        offset: 0x100000,
                        size: 0x080000,
                        crc32: 0x783b_6d10,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "scr1-5.14",
                        offset: 0x100001,
                        size: 0x080000,
                        crc32: 0x24ab_a128,
                        flags: SKIP1
                    },
                ],
            },
            aud2!(0x180000, "spro-1.66", 0x1896_1bbb, "spro-0.65", 0x2c64_557a, 0x40000),
            RomRegionDesc {
                name: "taito_en:ensoniq",
                total_size: 0x1000000,
                fill_byte: 0,
                entries: &[
                    RomEntry {
                        name: "snd-0.43",
                        offset: 0x400000,
                        size: 0x80000,
                        crc32: 0x0e5e_f5c8,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-1.44",
                        offset: 0x500000,
                        size: 0x80000,
                        crc32: 0x2998_fd65,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-2.45",
                        offset: 0x600000,
                        size: 0x80000,
                        crc32: 0xda74_77ad,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-3.46",
                        offset: 0x700000,
                        size: 0x80000,
                        crc32: 0x1416_70b9,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-4.32",
                        offset: 0x800000,
                        size: 0x80000,
                        crc32: 0xe9dc_18f6,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-5.33",
                        offset: 0x900000,
                        size: 0x80000,
                        crc32: 0x8af9_1ca8,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-6.34",
                        offset: 0xa00000,
                        size: 0x80000,
                        crc32: 0x6f52_0b82,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-7.35",
                        offset: 0xb00000,
                        size: 0x80000,
                        crc32: 0x6941_0f0f,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-8.20",
                        offset: 0xc00000,
                        size: 0x80000,
                        crc32: 0xd98c_275e,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-9.21",
                        offset: 0xd00000,
                        size: 0x80000,
                        crc32: 0x82a7_6cfc,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-10.22",
                        offset: 0xe00000,
                        size: 0x80000,
                        crc32: 0x0345_f585,
                        flags: SKIP1
                    },
                    RomEntry {
                        name: "snd-11.23",
                        offset: 0xf00000,
                        size: 0x80000,
                        crc32: 0x4caf_571a,
                        flags: SKIP1
                    },
                ],
            },
        ]
    ),
];
