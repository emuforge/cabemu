//! Complete Psikyo SH-2 (`psikyosh.cpp`, PS3v1 / PS5 / PS5v2) ROM set catalog
//! and per-set hardware metadata.
//!
//! ROM checksums, layouts, and hardware configurations are derived from audited
//! MAME `mame0289` (`src/mame/psikyo/psikyosh.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier registered in `cab_drivers::registry`.
pub const DRIVER_ID: &str = "psikyosh";

/// Human-readable family name.
pub const FAMILY_NAME: &str = "Psikyo SH-2 (PS3v1 / PS5 / PS5v2)";

/// Standard horizontal 320x224 @ 60 Hz screen specification.
pub const SCREEN_H224: ScreenSpec =
    ScreenSpec { width: 320, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

/// Standard vertical TATE (270 deg) 320x224 @ 60 Hz screen specification.
pub const SCREEN_V224: ScreenSpec =
    ScreenSpec { width: 320, height: 224, refresh_hz: 60.0, orientation: Orientation::Rotate270 };

/// Horizontal 320x240 @ 61.68 Hz screen specification (`tgm2`, `tgm2p`).
pub const SCREEN_H240: ScreenSpec = ScreenSpec {
    width: 320,
    height: 240,
    refresh_hz: 57_272_727.0 / (8.0 * 443.0 * 262.0),
    orientation: Orientation::Horizontal,
};

/// Hardware revision / memory-map variant for Psikyo SH-2 boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PsikyoshVariant {
    /// PS3v1 hardware (`soldivid`, `s1945ii`, `daraku`, `sbomber`).
    Ps3V1,
    /// Standard PS5 / PS5v2 320x224 hardware (`gunbird2`, `s1945iii`, `dragnblz`, `gnbarich`).
    Ps5,
    /// PS5v2 320x240 @ 61.68 Hz hardware (`tgm2`, `tgm2p`).
    Ps5_240,
    /// PS5v2 mahjong hardware (`mjgtaste`).
    Ps5Mahjong,
    /// Strikers 1945 III bootleg set 1 (`s1945iiibl`, 2 MiB main ROM + inline zoom RAM).
    S1945iiiBl,
    /// Strikers 1945 III bootleg set 2 (`s1945iiibla`, inline zoom RAM + scratch RAM).
    S1945iiiBla,
}

/// Per-set hardware configuration for Psikyo SH-2 games.
#[derive(Clone, Copy, Debug)]
pub struct PsikyoshMeta {
    /// Board variant and memory map.
    pub variant: PsikyoshVariant,
    /// Default JP4 region jumper value in bits 31..0 (ORed with EEPROM DO at bit 28).
    pub jp4_default: u32,
    /// True for 4-button fighting layout (`daraku`: P1/P2 B3 and B4 on bits 15..10).
    pub four_button_daraku: bool,
    /// Visible screen height (`224` or `240`).
    pub screen_height: u32,
}

/// Looks up the hardware metadata for a Psikyo SH-2 shortname.
#[must_use]
pub fn meta_for(shortname: &str) -> PsikyoshMeta {
    match shortname {
        "soldivid" | "s1945ii" | "sbomber" | "sbombera" => PsikyoshMeta {
            variant: PsikyoshVariant::Ps3V1,
            jp4_default: 0x0100_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
        "soldividk" => PsikyoshMeta {
            variant: PsikyoshVariant::Ps3V1,
            jp4_default: 0x0000_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
        "daraku" => PsikyoshMeta {
            variant: PsikyoshVariant::Ps3V1,
            jp4_default: 0x0100_0000,
            four_button_daraku: true,
            screen_height: 224,
        },
        "gunbird2" | "gunbird2a" => PsikyoshMeta {
            variant: PsikyoshVariant::Ps5,
            jp4_default: 0x0200_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
        "s1945iii" | "dragnblz" | "gnbarich" => PsikyoshMeta {
            variant: PsikyoshVariant::Ps5,
            jp4_default: 0x0100_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
        "s1945iiibl" => PsikyoshMeta {
            variant: PsikyoshVariant::S1945iiiBl,
            jp4_default: 0x0100_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
        "s1945iiibla" => PsikyoshMeta {
            variant: PsikyoshVariant::S1945iiiBla,
            jp4_default: 0x0100_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
        "tgm2" | "tgm2p" => PsikyoshMeta {
            variant: PsikyoshVariant::Ps5_240,
            jp4_default: 0x0000_0000,
            four_button_daraku: false,
            screen_height: 240,
        },
        "mjgtaste" => PsikyoshMeta {
            variant: PsikyoshVariant::Ps5Mahjong,
            jp4_default: 0x0000_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
        _ => PsikyoshMeta {
            variant: PsikyoshVariant::Ps5,
            jp4_default: 0x0100_0000,
            four_button_daraku: false,
            screen_height: 224,
        },
    }
}

const W32: RomFlags = RomFlags::GROUP_2_SKIP_2;
const W32_SWAP: RomFlags = RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16);
const W16_SWAP: RomFlags = RomFlags::SWAP_16;
const PLAIN: RomFlags = RomFlags::NONE;

const SOLDIVID_GFX: &[RomEntry] = &[
    RomEntry {
        name: "4l.u10",
        size: 0x40_0000,
        crc32: 0x9eb9_f269,
        offset: 0x200_0000,
        flags: W32_SWAP,
    },
    RomEntry {
        name: "4h.u31",
        size: 0x40_0000,
        crc32: 0x7c76_cfe7,
        offset: 0x200_0002,
        flags: W32_SWAP,
    },
    RomEntry {
        name: "5l.u9",
        size: 0x40_0000,
        crc32: 0xc59c_6858,
        offset: 0x280_0000,
        flags: W32_SWAP,
    },
    RomEntry {
        name: "5h.u30",
        size: 0x40_0000,
        crc32: 0x73bc_66d0,
        offset: 0x280_0002,
        flags: W32_SWAP,
    },
    RomEntry {
        name: "6l.u8",
        size: 0x40_0000,
        crc32: 0xf01b_816e,
        offset: 0x300_0000,
        flags: W32_SWAP,
    },
    RomEntry {
        name: "6h.u37",
        size: 0x40_0000,
        crc32: 0xfdd5_7361,
        offset: 0x300_0002,
        flags: W32_SWAP,
    },
];

const SOLDIVID_YMF: &[RomEntry] = &[RomEntry {
    name: "sound.u32",
    size: 0x40_0000,
    crc32: 0xe98f_8d45,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const SBOMBER_GFX: &[RomEntry] = &[
    RomEntry { name: "0l.u4", size: 0x40_0000, crc32: 0xb7e4_ac51, offset: 0x000_0000, flags: W32 },
    RomEntry {
        name: "0h.u13",
        size: 0x40_0000,
        crc32: 0x235e_6c27,
        offset: 0x000_0002,
        flags: W32,
    },
    RomEntry { name: "1l.u3", size: 0x40_0000, crc32: 0x3c88_c48c, offset: 0x080_0000, flags: W32 },
    RomEntry {
        name: "1h.u12",
        size: 0x40_0000,
        crc32: 0x1562_6a6e,
        offset: 0x080_0002,
        flags: W32,
    },
    RomEntry { name: "2l.u2", size: 0x40_0000, crc32: 0x41e9_2f64, offset: 0x100_0000, flags: W32 },
    RomEntry {
        name: "2h.u20",
        size: 0x40_0000,
        crc32: 0x4ae6_2e84,
        offset: 0x100_0002,
        flags: W32,
    },
    RomEntry { name: "3l.u1", size: 0x40_0000, crc32: 0x43ba_5f0f, offset: 0x180_0000, flags: W32 },
    RomEntry {
        name: "3h.u19",
        size: 0x40_0000,
        crc32: 0xff01_bb12,
        offset: 0x180_0002,
        flags: W32,
    },
    RomEntry {
        name: "4l.u10",
        size: 0x40_0000,
        crc32: 0xe491_d593,
        offset: 0x200_0000,
        flags: W32,
    },
    RomEntry {
        name: "4h.u31",
        size: 0x40_0000,
        crc32: 0x7bdd_377a,
        offset: 0x200_0002,
        flags: W32,
    },
];

const SBOMBER_YMF: &[RomEntry] = &[RomEntry {
    name: "sound.u32",
    size: 0x40_0000,
    crc32: 0x85cb_ff69,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const SBOMBER_EEPROM: &[RomEntry] = &[RomEntry {
    name: "eeprom-sbomber.bin",
    size: 0x0100,
    crc32: 0x7ac3_8846,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

const GUNBIRD2_GFX: &[RomEntry] = &[
    RomEntry { name: "0l.u3", size: 0x80_0000, crc32: 0x5c82_6bc8, offset: 0x000_0000, flags: W32 },
    RomEntry {
        name: "0h.u10",
        size: 0x80_0000,
        crc32: 0x3df0_cb6c,
        offset: 0x000_0002,
        flags: W32,
    },
    RomEntry { name: "1l.u4", size: 0x80_0000, crc32: 0x1558_358d, offset: 0x100_0000, flags: W32 },
    RomEntry {
        name: "1h.u11",
        size: 0x80_0000,
        crc32: 0x4ee0_103b,
        offset: 0x100_0002,
        flags: W32,
    },
    RomEntry { name: "2l.u5", size: 0x80_0000, crc32: 0xe1c7_a7b8, offset: 0x200_0000, flags: W32 },
    RomEntry {
        name: "2h.u12",
        size: 0x80_0000,
        crc32: 0xbc8a_41df,
        offset: 0x200_0002,
        flags: W32,
    },
    RomEntry { name: "3l.u6", size: 0x40_0000, crc32: 0x0229_d37f, offset: 0x300_0000, flags: W32 },
    RomEntry {
        name: "3h.u13",
        size: 0x40_0000,
        crc32: 0xf41b_bf2b,
        offset: 0x300_0002,
        flags: W32,
    },
];

const GUNBIRD2_YMF: &[RomEntry] = &[RomEntry {
    name: "sound.u9",
    size: 0x40_0000,
    crc32: 0xf197_96ab,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const GUNBIRD2_EEPROM: &[RomEntry] = &[RomEntry {
    name: "eeprom-gunbird2.bin",
    size: 0x0100,
    crc32: 0x7ac3_8846,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

const S1945III_GFX: &[RomEntry] = &[
    RomEntry { name: "0l.u3", size: 0x80_0000, crc32: 0x70a0_d52c, offset: 0x000_0000, flags: W32 },
    RomEntry {
        name: "0h.u10",
        size: 0x80_0000,
        crc32: 0x4dcd_22b4,
        offset: 0x000_0002,
        flags: W32,
    },
    RomEntry { name: "1l.u4", size: 0x80_0000, crc32: 0xde10_42ff, offset: 0x100_0000, flags: W32 },
    RomEntry {
        name: "1h.u11",
        size: 0x80_0000,
        crc32: 0xb51a_4430,
        offset: 0x100_0002,
        flags: W32,
    },
    RomEntry { name: "2l.u5", size: 0x80_0000, crc32: 0x23b0_2dca, offset: 0x200_0000, flags: W32 },
    RomEntry {
        name: "2h.u12",
        size: 0x80_0000,
        crc32: 0x9933_ab04,
        offset: 0x200_0002,
        flags: W32,
    },
    RomEntry { name: "3l.u6", size: 0x40_0000, crc32: 0xf693_438c, offset: 0x300_0000, flags: W32 },
    RomEntry {
        name: "3h.u13",
        size: 0x40_0000,
        crc32: 0x2d0c_334f,
        offset: 0x300_0002,
        flags: W32,
    },
];

const S1945III_YMF: &[RomEntry] = &[RomEntry {
    name: "sound.u9",
    size: 0x40_0000,
    crc32: 0xc537_4beb,
    offset: 0x00_0000,
    flags: PLAIN,
}];

const S1945III_EEPROM: &[RomEntry] = &[RomEntry {
    name: "eeprom-s1945iii.bin",
    size: 0x0100,
    crc32: 0xb39f_3604,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

const TGM2_GFX: &[RomEntry] = &[
    RomEntry {
        name: "81ts_3l.u6",
        size: 0x20_0000,
        crc32: 0xd77c_ff9c,
        offset: 0x0c0_0000,
        flags: W32,
    },
    RomEntry {
        name: "82ts_3h.u14",
        size: 0x20_0000,
        crc32: 0xf012_b583,
        offset: 0x0c0_0002,
        flags: W32,
    },
    RomEntry {
        name: "83ts_4l.u7",
        size: 0x20_0000,
        crc32: 0x078c_afc3,
        offset: 0x100_0000,
        flags: W32,
    },
    RomEntry {
        name: "84ts_4h.u15",
        size: 0x20_0000,
        crc32: 0x1f91_446b,
        offset: 0x100_0002,
        flags: W32,
    },
    RomEntry {
        name: "85ts_5l.u8",
        size: 0x20_0000,
        crc32: 0x40fb_d259,
        offset: 0x140_0000,
        flags: W32,
    },
    RomEntry {
        name: "86ts_5h.u16",
        size: 0x20_0000,
        crc32: 0x186c_935f,
        offset: 0x140_0002,
        flags: W32,
    },
    RomEntry {
        name: "87ts_6l.u1",
        size: 0x20_0000,
        crc32: 0xc17d_c48a,
        offset: 0x180_0000,
        flags: W32,
    },
    RomEntry {
        name: "88ts_6h.u2",
        size: 0x20_0000,
        crc32: 0xe4db_a5da,
        offset: 0x180_0002,
        flags: W32,
    },
    RomEntry {
        name: "89ts_7l.u19",
        size: 0x20_0000,
        crc32: 0xdab1_b2c5,
        offset: 0x1c0_0000,
        flags: W32,
    },
    RomEntry {
        name: "90ts_7h.u20",
        size: 0x20_0000,
        crc32: 0xaae6_96b3,
        offset: 0x1c0_0002,
        flags: W32,
    },
    RomEntry {
        name: "91ts_8l.u28",
        size: 0x20_0000,
        crc32: 0xe953_ace1,
        offset: 0x200_0000,
        flags: W32,
    },
    RomEntry {
        name: "92ts_8h.u29",
        size: 0x20_0000,
        crc32: 0x9da3_b976,
        offset: 0x200_0002,
        flags: W32,
    },
    RomEntry {
        name: "93ts_9l.u41",
        size: 0x20_0000,
        crc32: 0x2330_87fe,
        offset: 0x240_0000,
        flags: W32,
    },
    RomEntry {
        name: "94ts_9h.u42",
        size: 0x20_0000,
        crc32: 0x9da8_31c7,
        offset: 0x240_0002,
        flags: W32,
    },
    RomEntry {
        name: "95ts_10l.u58",
        size: 0x20_0000,
        crc32: 0x303a_5240,
        offset: 0x280_0000,
        flags: W32,
    },
    RomEntry {
        name: "96ts_10h.u59",
        size: 0x20_0000,
        crc32: 0x2240_ebf6,
        offset: 0x280_0002,
        flags: W32,
    },
];

const TGM2_YMF: &[RomEntry] = &[RomEntry {
    name: "97ts_snd.u52",
    size: 0x40_0000,
    crc32: 0x9155_eca6,
    offset: 0x00_0000,
    flags: PLAIN,
}];

// =========================================================================
// All 16 audited MAME 0.289 Psikyo SH-2 sets (10 parents, 6 clones)
// =========================================================================

static SOLDIVID_SET: RomSetDesc = RomSetDesc {
    shortname: "soldivid",
    parent: None,
    bios: None,
    description: "Sol Divide: Sword Of Darkness",
    year: "1997",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_H224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2-prog_l.u18",
                    size: 0x08_0000,
                    crc32: 0xcf17_9b04,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1-prog_h.u17",
                    size: 0x08_0000,
                    crc32: 0xf467_d1c4,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x380_0000,
            fill_byte: 0x00,
            entries: SOLDIVID_GFX,
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: SOLDIVID_YMF,
        },
    ],
};

static SOLDIVIDK_SET: RomSetDesc = RomSetDesc {
    shortname: "soldividk",
    parent: Some("soldivid"),
    bios: None,
    description: "Sol Divide: Sword Of Darkness (Korea)",
    year: "1997",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_H224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "9-prog_lk.u18",
                    size: 0x08_0000,
                    crc32: 0xb534_029d,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "8-prog_hk.u17",
                    size: 0x08_0000,
                    crc32: 0xa48e_3206,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x380_0000,
            fill_byte: 0x00,
            entries: SOLDIVID_GFX,
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: SOLDIVID_YMF,
        },
    ],
};

static S1945II_SET: RomSetDesc = RomSetDesc {
    shortname: "s1945ii",
    parent: None,
    bios: None,
    description: "Strikers 1945 II",
    year: "1997",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2_prog_l.u18",
                    size: 0x08_0000,
                    crc32: 0x20a9_11b8,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1_prog_h.u17",
                    size: 0x08_0000,
                    crc32: 0x4c0f_e85e,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x200_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "0l.u4",
                    size: 0x40_0000,
                    crc32: 0xbfac_f98d,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u13",
                    size: 0x40_0000,
                    crc32: 0x1266_f67c,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x40_0000,
                    crc32: 0x2d33_32c9,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x40_0000,
                    crc32: 0x27b3_2c3e,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u2",
                    size: 0x40_0000,
                    crc32: 0x91ba_6d23,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u20",
                    size: 0x40_0000,
                    crc32: 0xfabf_4334,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u1",
                    size: 0x40_0000,
                    crc32: 0xa6c3_704e,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u19",
                    size: 0x40_0000,
                    crc32: 0x4cd3_ca70,
                    offset: 0x180_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "sound.u32",
                size: 0x40_0000,
                crc32: 0xba68_0ca7,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "eeprom-s1945ii.bin",
                size: 0x0100,
                crc32: 0x7ac3_8846,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            }],
        },
    ],
};

static DARAKU_SET: RomSetDesc = RomSetDesc {
    shortname: "daraku",
    parent: None,
    bios: None,
    description: "The Fallen Angels (World) / Daraku Tenshi: The Fallen Angels (Japan)",
    year: "1998",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_H224,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "4_prog_l.u18",
                    size: 0x08_0000,
                    crc32: 0x660b_4609,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "3_prog_h.u17",
                    size: 0x08_0000,
                    crc32: 0x7a9c_f601,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "prog.u16",
                    size: 0x10_0000,
                    crc32: 0x3742_e990,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x340_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "0l.u4",
                    size: 0x40_0000,
                    crc32: 0x565d_8427,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h.u13",
                    size: 0x40_0000,
                    crc32: 0x9a60_2630,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l.u3",
                    size: 0x40_0000,
                    crc32: 0xac5c_e8e1,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x40_0000,
                    crc32: 0xb0a5_9f7b,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u2",
                    size: 0x40_0000,
                    crc32: 0x2daa_03b2,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u20",
                    size: 0x40_0000,
                    crc32: 0xe98e_185a,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u1",
                    size: 0x40_0000,
                    crc32: 0x1d37_2aa1,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u19",
                    size: 0x40_0000,
                    crc32: 0x597f_3f15,
                    offset: 0x180_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u10",
                    size: 0x40_0000,
                    crc32: 0xe3d5_8cd8,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u31",
                    size: 0x40_0000,
                    crc32: 0xaebc_9cd0,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "5l.u9",
                    size: 0x40_0000,
                    crc32: 0xeab5_a50b,
                    offset: 0x280_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "5h.u30",
                    size: 0x40_0000,
                    crc32: 0xf157_474f,
                    offset: 0x280_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "6l.u8",
                    size: 0x20_0000,
                    crc32: 0x9f00_8d1b,
                    offset: 0x300_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "6h.u37",
                    size: 0x20_0000,
                    crc32: 0xacd2_d0e3,
                    offset: 0x300_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "sound.u32",
                size: 0x40_0000,
                crc32: 0xef2c_781d,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "eeprom-daraku.bin",
                size: 0x0100,
                crc32: 0xa971_5297,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            }],
        },
    ],
};

static SBOMBER_SET: RomSetDesc = RomSetDesc {
    shortname: "sbomber",
    parent: None,
    bios: None,
    description: "Space Bomber (ver. B)",
    year: "1998",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "1-b_pr_l.u18",
                    size: 0x08_0000,
                    crc32: 0x52d1_2225,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1-b_pr_h.u17",
                    size: 0x08_0000,
                    crc32: 0x1bbd_0345,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x280_0000,
            fill_byte: 0x00,
            entries: SBOMBER_GFX,
        },
        RomRegionDesc { name: "ymf", total_size: 0x40_0000, fill_byte: 0x00, entries: SBOMBER_YMF },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: SBOMBER_EEPROM,
        },
    ],
};

static SBOMBERA_SET: RomSetDesc = RomSetDesc {
    shortname: "sbombera",
    parent: Some("sbomber"),
    bios: None,
    description: "Space Bomber",
    year: "1998",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x20_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2.u18",
                    size: 0x08_0000,
                    crc32: 0x5781_9a26,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1.u17",
                    size: 0x08_0000,
                    crc32: 0xc388_e847,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x280_0000,
            fill_byte: 0x00,
            entries: SBOMBER_GFX,
        },
        RomRegionDesc { name: "ymf", total_size: 0x40_0000, fill_byte: 0x00, entries: SBOMBER_YMF },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: SBOMBER_EEPROM,
        },
    ],
};

static GUNBIRD2_SET: RomSetDesc = RomSetDesc {
    shortname: "gunbird2",
    parent: None,
    bios: None,
    description: "Gunbird 2 (set 1)",
    year: "1998",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2_prog_l.u16",
                    size: 0x08_0000,
                    crc32: 0x76f9_34f0,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1_prog_h.u17",
                    size: 0x08_0000,
                    crc32: 0x7328_d8bf,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "3_pdata.u1",
                    size: 0x08_0000,
                    crc32: 0xa5b6_97e6,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x380_0000,
            fill_byte: 0x00,
            entries: GUNBIRD2_GFX,
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GUNBIRD2_YMF,
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: GUNBIRD2_EEPROM,
        },
    ],
};

static GUNBIRD2A_SET: RomSetDesc = RomSetDesc {
    shortname: "gunbird2a",
    parent: Some("gunbird2"),
    bios: None,
    description: "Gunbird 2 (set 2)",
    year: "1998",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "prog_l.u16",
                    size: 0x08_0000,
                    crc32: 0x974f_85ba,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "prog_h.u17",
                    size: 0x08_0000,
                    crc32: 0xcb0c_b826,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "pdata.u1",
                    size: 0x08_0000,
                    crc32: 0x2375_1839,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x380_0000,
            fill_byte: 0x00,
            entries: GUNBIRD2_GFX,
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: GUNBIRD2_YMF,
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: GUNBIRD2_EEPROM,
        },
    ],
};

static S1945III_SET: RomSetDesc = RomSetDesc {
    shortname: "s1945iii",
    parent: None,
    bios: None,
    description: "Strikers 1945 III (World) / Strikers 1999 (Japan)",
    year: "1999",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2_progl.u16",
                    size: 0x08_0000,
                    crc32: 0x5d5d_385f,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1_progh.u17",
                    size: 0x08_0000,
                    crc32: 0x1b8a_5a18,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "3_data.u1",
                    size: 0x08_0000,
                    crc32: 0x8ff5_f7d3,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x380_0000,
            fill_byte: 0x00,
            entries: S1945III_GFX,
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: S1945III_YMF,
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: S1945III_EEPROM,
        },
    ],
};

// Note: u1/u2 are 2 MiB dumps with 1 MiB ROM_IGNORE; loading into a 0x48_0000 staging
// region lets GROUP_2_SKIP_2 place all words cleanly before the driver compacts 0x40_0000
// (u3 data) down to 0x20_0000.
static S1945IIIBL_SET: RomSetDesc = RomSetDesc {
    shortname: "s1945iiibl",
    parent: Some("s1945iii"),
    bios: None,
    description: "Strikers 1945 III (World) / Strikers 1999 (Japan) (bootleg, set 1)",
    year: "1999",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x48_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "strikers1945.u2",
                    size: 0x20_0000,
                    crc32: 0xef3f_8857,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "strikers1945.u1",
                    size: 0x20_0000,
                    crc32: 0x470d_909b,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "083351_10-01-13.u3",
                    size: 0x08_0000,
                    crc32: 0xf76e_b183,
                    offset: 0x40_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x380_0000,
            fill_byte: 0x00,
            entries: S1945III_GFX,
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: S1945III_YMF,
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: S1945III_EEPROM,
        },
    ],
};

static S1945IIIBLA_SET: RomSetDesc = RomSetDesc {
    shortname: "s1945iiibla",
    parent: Some("s1945iii"),
    bios: None,
    description: "Strikers 1945 III (World) / Strikers 1999 (Japan) (bootleg, set 2)",
    year: "1999",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "u3",
                    size: 0x08_0000,
                    crc32: 0xc111_ed1a,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "u1",
                    size: 0x08_0000,
                    crc32: 0xf670_16d0,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "u2",
                    size: 0x08_0000,
                    crc32: 0x4922_685b,
                    offset: 0x10_0000,
                    flags: W16_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x380_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "0l",
                    size: 0x80_0000,
                    crc32: 0x70a0_d52c,
                    offset: 0x000_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "0h",
                    size: 0x80_0000,
                    crc32: 0x4dcd_22b4,
                    offset: 0x000_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "1l",
                    size: 0x80_0000,
                    crc32: 0xde10_42ff,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h",
                    size: 0x80_0000,
                    crc32: 0xb51a_4430,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l",
                    size: 0x80_0000,
                    crc32: 0x23b0_2dca,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h",
                    size: 0x80_0000,
                    crc32: 0x9933_ab04,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3ll",
                    size: 0x40_0000,
                    crc32: 0xf693_438c,
                    offset: 0x300_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3hl",
                    size: 0x40_0000,
                    crc32: 0x2d0c_334f,
                    offset: 0x300_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: S1945III_YMF,
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: S1945III_EEPROM,
        },
    ],
};

static DRAGNBLZ_SET: RomSetDesc = RomSetDesc {
    shortname: "dragnblz",
    parent: None,
    bios: None,
    description: "Dragon Blaze",
    year: "2000",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2prog_h.u21",
                    size: 0x08_0000,
                    crc32: 0xfc5e_ade8,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1prog_l.u22",
                    size: 0x08_0000,
                    crc32: 0x95d6_fd02,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x2c0_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "1l.u4",
                    size: 0x20_0000,
                    crc32: 0xc2eb_565c,
                    offset: 0x040_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x20_0000,
                    crc32: 0x23cb_46b7,
                    offset: 0x040_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u5",
                    size: 0x20_0000,
                    crc32: 0xbc25_6aea,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x20_0000,
                    crc32: 0xb75f_59ec,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u6",
                    size: 0x20_0000,
                    crc32: 0x4284_f008,
                    offset: 0x0c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u14",
                    size: 0x20_0000,
                    crc32: 0xabe5_cbbf,
                    offset: 0x0c0_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u7",
                    size: 0x20_0000,
                    crc32: 0xc9fc_f2e5,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u15",
                    size: 0x20_0000,
                    crc32: 0x0ab0_a12a,
                    offset: 0x100_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "5l.u8",
                    size: 0x20_0000,
                    crc32: 0x68d0_3ccf,
                    offset: 0x140_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "5h.u16",
                    size: 0x20_0000,
                    crc32: 0x5450_fbca,
                    offset: 0x140_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "6l.u1",
                    size: 0x20_0000,
                    crc32: 0x8b52_c90b,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "6h.u2",
                    size: 0x20_0000,
                    crc32: 0x7362_f929,
                    offset: 0x180_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "7l.u19",
                    size: 0x20_0000,
                    crc32: 0xb4f4_d86e,
                    offset: 0x1c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "7h.u20",
                    size: 0x20_0000,
                    crc32: 0x44b7_b9cc,
                    offset: 0x1c0_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "8l.u28",
                    size: 0x20_0000,
                    crc32: 0xcd07_9f89,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "8h.u29",
                    size: 0x20_0000,
                    crc32: 0x3edb_508a,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "9l.u41",
                    size: 0x20_0000,
                    crc32: 0x0b53_cd78,
                    offset: 0x240_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "9h.u42",
                    size: 0x20_0000,
                    crc32: 0xbc61_998a,
                    offset: 0x240_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "10l.u58",
                    size: 0x20_0000,
                    crc32: 0xa3f5_c7f8,
                    offset: 0x280_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "10h.u59",
                    size: 0x20_0000,
                    crc32: 0x30e3_04c4,
                    offset: 0x280_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "snd0.u52",
                size: 0x20_0000,
                crc32: 0x7fd1_b225,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "eeprom-dragnblz.u44",
                size: 0x0100,
                crc32: 0x46e8_5da9,
                offset: 0x0000,
                flags: W16_SWAP.with(RomFlags::OPTIONAL),
            }],
        },
    ],
};

static TGM2_SET: RomSetDesc = RomSetDesc {
    shortname: "tgm2",
    parent: None,
    bios: None,
    description: "Tetris: The Absolute - The Grand Master 2",
    year: "2000",
    manufacturer: "Arika",
    driver_id: DRIVER_ID,
    screen: SCREEN_H240,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2.u21",
                    size: 0x08_0000,
                    crc32: 0xb19f_6c31,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1.u22",
                    size: 0x08_0000,
                    crc32: 0xc521_bf24,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc { name: "gfx", total_size: 0x300_0000, fill_byte: 0x00, entries: TGM2_GFX },
        RomRegionDesc { name: "ymf", total_size: 0x40_0000, fill_byte: 0x00, entries: TGM2_YMF },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "tgm2.default.nv",
                size: 0x0100,
                crc32: 0x50e2_348c,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            }],
        },
    ],
};

static TGM2P_SET: RomSetDesc = RomSetDesc {
    shortname: "tgm2p",
    parent: Some("tgm2"),
    bios: None,
    description: "Tetris: The Absolute - The Grand Master 2 Plus",
    year: "2000",
    manufacturer: "Arika",
    driver_id: DRIVER_ID,
    screen: SCREEN_H240,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2b.u21",
                    size: 0x08_0000,
                    crc32: 0x38bc_626c,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1b.u22",
                    size: 0x08_0000,
                    crc32: 0x7599_fb19,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc { name: "gfx", total_size: 0x300_0000, fill_byte: 0x00, entries: TGM2_GFX },
        RomRegionDesc { name: "ymf", total_size: 0x40_0000, fill_byte: 0x00, entries: TGM2_YMF },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "tgm2p.default.nv",
                size: 0x0100,
                crc32: 0xb232_8b40,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            }],
        },
    ],
};

static GNBARICH_SET: RomSetDesc = RomSetDesc {
    shortname: "gnbarich",
    parent: None,
    bios: None,
    description: "Gunbarich",
    year: "2001",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_V224,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2-prog_l.u21",
                    size: 0x08_0000,
                    crc32: 0xc136_cd9c,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1-prog_h.u22",
                    size: 0x08_0000,
                    crc32: 0x6588_fc96,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x2c0_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "6l.u1",
                    size: 0x20_0000,
                    crc32: 0x0432_e1a8,
                    offset: 0x180_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "6h.u2",
                    size: 0x20_0000,
                    crc32: 0xf90f_a3ea,
                    offset: 0x180_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "7l.u19",
                    size: 0x20_0000,
                    crc32: 0x36bf_9a58,
                    offset: 0x1c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "7h.u20",
                    size: 0x20_0000,
                    crc32: 0x4b3e_afd8,
                    offset: 0x1c0_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "8l.u28",
                    size: 0x20_0000,
                    crc32: 0x0267_54da,
                    offset: 0x200_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "8h.u29",
                    size: 0x20_0000,
                    crc32: 0x8cd7_aaa0,
                    offset: 0x200_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "9l.u41",
                    size: 0x20_0000,
                    crc32: 0x02c0_66fe,
                    offset: 0x240_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "9h.u42",
                    size: 0x20_0000,
                    crc32: 0x5433_385a,
                    offset: 0x240_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "snd0.u52",
                size: 0x20_0000,
                crc32: 0x7b10_436b,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "eeprom-gnbarich.bin",
                size: 0x0100,
                crc32: 0x0f5b_f42f,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            }],
        },
    ],
};

static MJGTASTE_SET: RomSetDesc = RomSetDesc {
    shortname: "mjgtaste",
    parent: None,
    bios: None,
    description: "Mahjong G-Taste",
    year: "2002",
    manufacturer: "Psikyo",
    driver_id: DRIVER_ID,
    screen: SCREEN_H224,
    players: 1,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x18_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "2.u21",
                    size: 0x08_0000,
                    crc32: 0x5f20_41dc,
                    offset: 0x00_0000,
                    flags: W32_SWAP,
                },
                RomEntry {
                    name: "1.u22",
                    size: 0x08_0000,
                    crc32: 0xf5ff_7876,
                    offset: 0x00_0002,
                    flags: W32_SWAP,
                },
            ],
        },
        RomRegionDesc {
            name: "gfx",
            total_size: 0x2c0_0000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "1l.u4",
                    size: 0x20_0000,
                    crc32: 0x30da_42b1,
                    offset: 0x040_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "1h.u12",
                    size: 0x20_0000,
                    crc32: 0x629c_1d44,
                    offset: 0x040_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "2l.u5",
                    size: 0x20_0000,
                    crc32: 0x1f61_26ab,
                    offset: 0x080_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "2h.u13",
                    size: 0x20_0000,
                    crc32: 0xdba3_4e46,
                    offset: 0x080_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "3l.u6",
                    size: 0x20_0000,
                    crc32: 0x1023_e35e,
                    offset: 0x0c0_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "3h.u14",
                    size: 0x20_0000,
                    crc32: 0x8aeb_ec7f,
                    offset: 0x0c0_0002,
                    flags: W32,
                },
                RomEntry {
                    name: "4l.u7",
                    size: 0x20_0000,
                    crc32: 0x9acf_018b,
                    offset: 0x100_0000,
                    flags: W32,
                },
                RomEntry {
                    name: "4h.u15",
                    size: 0x20_0000,
                    crc32: 0xf93e_154c,
                    offset: 0x100_0002,
                    flags: W32,
                },
            ],
        },
        RomRegionDesc {
            name: "ymf",
            total_size: 0x40_0000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "snd0.u52",
                size: 0x40_0000,
                crc32: 0x0179_f018,
                offset: 0x00_0000,
                flags: PLAIN,
            }],
        },
        RomRegionDesc {
            name: "eeprom",
            total_size: 0x0100,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "eeprom-mjgtaste.u44",
                size: 0x0100,
                crc32: 0xd355_86f2,
                offset: 0x0000,
                flags: W16_SWAP.with(RomFlags::OPTIONAL),
            }],
        },
    ],
};

/// Complete audited MAME 0.289 ROM set catalog for `psikyosh` (16 sets: 10 parents, 6 clones).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SOLDIVID_SET,
    &SOLDIVIDK_SET,
    &S1945II_SET,
    &DARAKU_SET,
    &SBOMBER_SET,
    &SBOMBERA_SET,
    &GUNBIRD2_SET,
    &GUNBIRD2A_SET,
    &S1945III_SET,
    &S1945IIIBL_SET,
    &S1945IIIBLA_SET,
    &DRAGNBLZ_SET,
    &TGM2_SET,
    &TGM2P_SET,
    &GNBARICH_SET,
    &MJGTASTE_SET,
];
