//! Static ROM set descriptors for Jaleco MegaSystem 32 (`jaleco_ms32`) and
//! Vs. Janshi Brandnew Stars (`jaleco_bnstars`).
//!
//! Extracted from audited MAME `mame0289` (`src/mame/jaleco/ms32.cpp`,
//! `src/mame/jaleco/bnstars.cpp`, both `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Board driver identifier for Jaleco MegaSystem 32.
pub const DRIVER_ID_MS32: &str = "jaleco_ms32";

/// Board driver identifier for Jaleco Vs. Janshi Brandnew Stars (dual-screen board).
pub const DRIVER_ID_BNSTARS: &str = "jaleco_bnstars";

const MS32_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 263.0);

const SCREEN_H: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: MS32_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_V270: ScreenSpec = ScreenSpec {
    width: 320,
    height: 224,
    refresh_hz: MS32_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

/// Hardware encryption ASIC variant for MS32 text and background ROMs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ms32Crypt {
    /// `SS91022-10` (`desertwr`, `gametngk`, `gratiaa`, `kirarasta`, `tp2m32`).
    Ss91022_10,
    /// `SS92046-01` (`bbbxing`, `f1superb`, `tetrisp`, `hayaosi2`, `hayaosi3*`, `bnstars*`, `wpksocv2`).
    Ss92046_01,
    /// `SS92047-01` (`gratia`, `kirarast`, `akiss`).
    Ss92047_01,
    /// `SS92048-01` (`p47aces*`, `suchie2*`, `akissa`).
    Ss92048_01,
}

/// Input cabinet type for an MS32 / BnStars ROM set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ms32InputKind {
    /// Standard 2-player joystick + buttons cabinet.
    Standard,
    /// Single-player mahjong matrix (`suchie2`, `akiss`, `kirarast`, `bnstars`).
    Mahjong1P,
    /// Dual-player mahjong matrix (`bnstars1`).
    Mahjong2P,
    /// Driving cabinet (`f1superb`).
    Driving,
}

/// Per-set hardware options derived from audited MAME `ms32.cpp` / `bnstars.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ms32Variant {
    /// TX/BG decryption ASIC.
    pub crypt: Ms32Crypt,
    /// Whether VBlank/Field IRQ lines (vectors 10 and 9) are inverted (`tp2m32`, `wpksocv2`).
    pub invert_vblank_lines: bool,
    /// Whether this set uses the F-1 Super Battle extended memory map.
    pub is_f1superb: bool,
    /// Cabinet control type.
    pub input_kind: Ms32InputKind,
}

/// Returns the hardware variant options for any MS32 or BnStars shortname.
#[must_use]
pub fn variant_for(shortname: &str) -> Ms32Variant {
    match shortname {
        "desertwr" | "gametngk" | "gratiaa" => Ms32Variant {
            crypt: Ms32Crypt::Ss91022_10,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Standard,
        },
        "kirarasta" => Ms32Variant {
            crypt: Ms32Crypt::Ss91022_10,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Mahjong1P,
        },
        "tp2m32" => Ms32Variant {
            crypt: Ms32Crypt::Ss91022_10,
            invert_vblank_lines: true,
            is_f1superb: false,
            input_kind: Ms32InputKind::Standard,
        },
        "wpksocv2" => Ms32Variant {
            crypt: Ms32Crypt::Ss92046_01,
            invert_vblank_lines: true,
            is_f1superb: false,
            input_kind: Ms32InputKind::Standard,
        },
        "f1superb" => Ms32Variant {
            crypt: Ms32Crypt::Ss92046_01,
            invert_vblank_lines: false,
            is_f1superb: true,
            input_kind: Ms32InputKind::Driving,
        },
        "bnstars" => Ms32Variant {
            crypt: Ms32Crypt::Ss92046_01,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Mahjong1P,
        },
        "bnstars1" => Ms32Variant {
            crypt: Ms32Crypt::Ss92046_01,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Mahjong2P,
        },
        "gratia" => Ms32Variant {
            crypt: Ms32Crypt::Ss92047_01,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Standard,
        },
        "kirarast" | "akiss" => Ms32Variant {
            crypt: Ms32Crypt::Ss92047_01,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Mahjong1P,
        },
        "p47aces" | "p47acesa" => Ms32Variant {
            crypt: Ms32Crypt::Ss92048_01,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Standard,
        },
        "suchie2" | "suchie2o" | "akissa" => Ms32Variant {
            crypt: Ms32Crypt::Ss92048_01,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Mahjong1P,
        },
        // hayaosi2, hayaosi3, hayaosi3a, bbbxing, tetrisp
        _ => Ms32Variant {
            crypt: Ms32Crypt::Ss92046_01,
            invert_vblank_lines: false,
            is_f1superb: false,
            input_kind: Ms32InputKind::Standard,
        },
    }
}

macro_rules! load32_byte {
    ($name:expr, $off:expr, $size:expr, $crc:expr) => {
        RomEntry { name: $name, size: $size, crc32: $crc, offset: $off, flags: RomFlags::SKIP_3 }
    };
}
macro_rules! load32_word {
    ($name:expr, $off:expr, $size:expr, $crc:expr) => {
        RomEntry {
            name: $name,
            size: $size,
            crc32: $crc,
            offset: $off,
            flags: RomFlags::GROUP_2_SKIP_2,
        }
    };
}
macro_rules! load_plain {
    ($name:expr, $off:expr, $size:expr, $crc:expr) => {
        RomEntry { name: $name, size: $size, crc32: $crc, offset: $off, flags: RomFlags::NONE }
    };
}

// ---------------------------------------------------------------------------
// Per-set ROM region tables
// ---------------------------------------------------------------------------

static REG_BBBXING: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb93138a_25_ver1.3.25", 0x000003, 0x80000, 0xb526b41e),
            load32_byte!("mb93138a_27_ver1.3.27", 0x000002, 0x80000, 0x45b27ad8),
            load32_byte!("mb93138a_29_ver1.3.29", 0x000001, 0x80000, 0x85bbbe79),
            load32_byte!("mb93138a_31_ver1.3.31", 0x000000, 0x80000, 0xe0c865ed),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x1100000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr92042-07.1", 0x0000002, 0x200000, 0xc1c10c3b),
            load32_word!("mr92042-06.13", 0x0000000, 0x200000, 0x4b8c1574),
            load32_word!("mr92042-09.2", 0x0400002, 0x200000, 0x03b77c1e),
            load32_word!("mr92042-08.14", 0x0400000, 0x200000, 0xe9cfd83b),
            load32_word!("mr92042-11.3", 0x0800002, 0x200000, 0xbba0d1a4),
            load32_word!("mr92042-10.15", 0x0800000, 0x200000, 0x6ab64a10),
            load32_word!("mr92042-13.4", 0x0c00002, 0x200000, 0x97f97e3a),
            load32_word!("mr92042-12.16", 0x0c00000, 0x200000, 0xe001d6cb),
            load32_word!("mb93138a_5_ver1.0.5", 0x1000002, 0x080000, 0x64989edf),
            load32_word!("mb93138a_17_ver1.0.17", 0x1000000, 0x080000, 0x1d7ebaf0),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr92042-05.9", 0, 0x200000, 0xa41cb650)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr92042-04.11", 0, 0x200000, 0x85238ca9)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mr92042-01.32", 0, 0x080000, 0x3ffdae75)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93138a_21_ver1.0.21", 0, 0x040000, 0x5f3ea01f)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr92042-01.22", 0x000000, 0x200000, 0x0fa26f65),
            load_plain!("mr92042-02.23", 0x200000, 0x200000, 0xb7875a23),
        ],
    },
];

const SUCHIE2_SPR: &[RomEntry] = &[
    load32_word!("mb94019-02.1", 0x000002, 0x200000, 0xf9d692f2),
    load32_word!("mb94019-01.13", 0x000000, 0x200000, 0x1ddfe825),
    load32_word!("mb94019-04.2", 0x400002, 0x200000, 0x24ca77ec),
    load32_word!("mb94019-03.14", 0x400000, 0x200000, 0xb26426c4),
    load32_word!("mb94019-06.3", 0x800002, 0x200000, 0xc8aa4b57),
    load32_word!("mb94019-05.15", 0x800000, 0x200000, 0x1da63eb4),
    load32_word!("mb94019-08.4", 0xc00002, 0x200000, 0x4b07edc9),
    load32_word!("mb94019-07.16", 0xc00000, 0x200000, 0x34f471a8),
];
const SUCHIE2_YMF: &[RomEntry] = &[
    load_plain!("mb94019-10.22", 0x000000, 0x200000, 0x745d41ec),
    load_plain!("mb94019-11.23", 0x200000, 0x200000, 0x021dc350),
];

static REG_SUCHIE2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb-93166-26_ver1.1.26", 0x000003, 0x80000, 0xe4e62134),
            load32_byte!("mb-93166-27_ver1.1.27", 0x000002, 0x80000, 0x7bd00919),
            load32_byte!("mb-93166-28_ver1.1.28", 0x000001, 0x80000, 0xaa49eec2),
            load32_byte!("mb-93166-29_ver1.1.29", 0x000000, 0x80000, 0x92763e41),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: SUCHIE2_SPR },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("94019-09.11", 0, 0x200000, 0xcde7bb6f)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &[load_plain!("mb94019-12.10", 0, 0x100000, 0x15ae05d9)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb-93166-30_ver1.0.30", 0, 0x080000, 0x0c738883)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb-93166-21_ver1.0.21", 0, 0x040000, 0xe7fd1bf4)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: SUCHIE2_YMF },
];

static REG_SUCHIE2O: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb-93166-26_ver1.0.26", 0x000003, 0x80000, 0x21dc94dd),
            load32_byte!("mb-93166-27_ver1.0.27", 0x000002, 0x80000, 0x5bf18a7d),
            load32_byte!("mb-93166-28_ver1.0.28", 0x000001, 0x80000, 0xb1261d51),
            load32_byte!("mb-93166-29_ver1.0.29", 0x000000, 0x80000, 0x9211c82a),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: SUCHIE2_SPR },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mb94019-09.11", 0, 0x200000, 0xcde7bb6f)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &[load_plain!("mb94019-12.10", 0, 0x100000, 0x15ae05d9)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb-93166-30_ver1.0.30", 0, 0x080000, 0x0c738883)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb-93166-21_ver1.0.21", 0, 0x040000, 0xe7fd1bf4)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: SUCHIE2_YMF },
];

static REG_DESERTWR: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb93166_ver1.0-26.26", 0x000003, 0x80000, 0x582b9584),
            load32_byte!("mb93166_ver1.0-27.27", 0x000002, 0x80000, 0xcb60dda3),
            load32_byte!("mb93166_ver1.0-28.28", 0x000001, 0x80000, 0x0de40efb),
            load32_byte!("mb93166_ver1.0-29.29", 0x000000, 0x80000, 0xfc25eae2),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x1000000,
        fill_byte: 0,
        entries: &[
            load32_word!("mb94038-01.13", 0x000000, 0x200000, 0xf11f83e2),
            load32_word!("mb94038-02.1", 0x000002, 0x200000, 0x3d1fa710),
            load32_word!("mb94038-03.14", 0x400000, 0x200000, 0x84fd5790),
            load32_word!("mb94038-04.2", 0x400002, 0x200000, 0xb9ef5b78),
            load32_word!("mb94038-05.15", 0x800000, 0x200000, 0xfeee1b8d),
            load32_word!("mb94038-06.3", 0x800002, 0x200000, 0xd417f289),
            load32_word!("mb94038-07.16", 0xc00000, 0x200000, 0x426f4193),
            load32_word!("mb94038-08.4", 0xc00002, 0x200000, 0xf4088399),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mb94038-11.11", 0x000000, 0x200000, 0xbf2ec3a3),
            load_plain!("mb94038-12.12", 0x200000, 0x200000, 0xd0e113da),
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mb94038-09.10", 0x000000, 0x200000, 0x72ec1ce7),
            load_plain!("mb94038-10.9", 0x200000, 0x200000, 0x1e17f2a9),
        ],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-29.30", 0, 0x080000, 0x980ab89c)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-21.21", 0, 0x040000, 0x9300be4c)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mb92042-01.22", 0x000000, 0x200000, 0x0fa26f65),
            load_plain!("mb94038-13.23", 0x200000, 0x200000, 0xb0cac8f2),
        ],
    },
];

static REG_F1SUPERB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("f1sb26.bin", 0x000003, 0x80000, 0x042fccd5),
            load32_byte!("f1sb27.bin", 0x000002, 0x80000, 0x5f96cf32),
            load32_byte!("f1sb28.bin", 0x000001, 0x80000, 0xcfda8003),
            load32_byte!("f1sb29.bin", 0x000000, 0x80000, 0xf21f1481),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x2000000,
        fill_byte: 0,
        entries: &[
            load32_word!("f1sb1.bin", 0x0000002, 0x200000, 0x53a3a97b),
            load32_word!("f1sb13.bin", 0x0000000, 0x200000, 0x36565a99),
            load32_word!("f1sb2.bin", 0x0400002, 0x200000, 0xa452f50a),
            load32_word!("f1sb14.bin", 0x0400000, 0x200000, 0xc0c20490),
            load32_word!("f1sb3.bin", 0x0800002, 0x200000, 0x265d068c),
            load32_word!("f1sb15.bin", 0x0800000, 0x200000, 0x575a146e),
            load32_word!("f1sb4.bin", 0x0c00002, 0x200000, 0x0ccc66fd),
            load32_word!("f1sb16.bin", 0x0c00000, 0x200000, 0xa2d017a1),
            load32_word!("f1sb5.bin", 0x1000002, 0x200000, 0xbff4271b),
            load32_word!("f1sb17.bin", 0x1000000, 0x200000, 0x2b9739d5),
            load32_word!("f1sb6.bin", 0x1400002, 0x200000, 0x6caf48ec),
            load32_word!("f1sb18.bin", 0x1400000, 0x200000, 0xc49055ff),
            load32_word!("f1sb7.bin", 0x1800002, 0x200000, 0xa5458947),
            load32_word!("f1sb19.bin", 0x1800000, 0x200000, 0xb7cacf0d),
            load32_word!("f1sb8.bin", 0x1c00002, 0x200000, 0xba3f1533),
            load32_word!("f1sb20.bin", 0x1c00000, 0x200000, 0xfa349897),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x800000,
        fill_byte: 0,
        entries: &[
            load_plain!("f1sb9.bin", 0x000000, 0x200000, 0x66b12e1f),
            load_plain!("f1sb10.bin", 0x200000, 0x200000, 0x893d7f4b),
            load_plain!("f1sb11.bin", 0x400000, 0x200000, 0x0b848bb5),
            load_plain!("f1sb12.bin", 0x600000, 0x200000, 0xedecd5f4),
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("f1sb31.bin", 0, 0x200000, 0x1d0d2efd)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("f1sb32.bin", 0, 0x080000, 0x1b31fcce)],
    },
    RomRegionDesc {
        name: "gfx5",
        total_size: 0x800000,
        fill_byte: 0,
        entries: &[
            load_plain!("f1sb2b.bin", 0x000000, 0x200000, 0x18d73b16),
            load_plain!("f1sb3b.bin", 0x200000, 0x200000, 0xce728fe0),
            load_plain!("f1sb4b.bin", 0x400000, 0x200000, 0x077180c5),
            load_plain!("f1sb5b.bin", 0x600000, 0x200000, 0xefabc47d),
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("f1sb21.bin", 0, 0x040000, 0xe131e1c7)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr92042-01.22", 0x000000, 0x200000, 0x0fa26f65),
            load_plain!("f1sb23.bin", 0x200000, 0x200000, 0xbfefa3ab),
        ],
    },
];

const GRATIA_MAIN: &[RomEntry] = &[
    load32_byte!("94019_26_ver1.0.26", 0x000003, 0x80000, 0xf398cba5),
    load32_byte!("94019_27_ver1.0.27", 0x000002, 0x80000, 0xba3318c5),
    load32_byte!("94019_28_ver1.0.28", 0x000001, 0x80000, 0xe0762e89),
    load32_byte!("94019_29_ver1.0.29", 0x000000, 0x80000, 0x8059800b),
];
const GRATIA_SPR: &[RomEntry] = &[
    load32_word!("mr94019-01.13", 0x000000, 0x200000, 0x92d8ae9b),
    load32_word!("mr94019-02.1", 0x000002, 0x200000, 0xf7bd9cc4),
    load32_word!("mr94019-03.14", 0x400000, 0x200000, 0x62a69590),
    load32_word!("mr94019-04.2", 0x400002, 0x200000, 0x5a76a39b),
    load32_word!("mr94019-05.15", 0x800000, 0x200000, 0xa16994df),
    load32_word!("mr94019-06.3", 0x800002, 0x200000, 0x01d52ef1),
];
const GRATIA_ROZ: &[RomEntry] = &[
    load_plain!("mr94019-08.11", 0x000000, 0x200000, 0xabd124e0),
    load_plain!("mr94019-09.12", 0x200000, 0x200000, 0x711ab08b),
];
const GRATIA_AUDIO: &[RomEntry] = &[load_plain!("94019_21ver1.0.21", 0, 0x040000, 0x6e8dd039)];
const GRATIA_YMF: &[RomEntry] = &[
    load_plain!("mr92042-01.22", 0x000000, 0x200000, 0x0fa26f65),
    load_plain!("mr94019-10.23", 0x200000, 0x200000, 0xa751e316),
];

static REG_GRATIA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: GRATIA_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0xc00000, fill_byte: 0, entries: GRATIA_SPR },
    RomRegionDesc { name: "roztiles", total_size: 0x400000, fill_byte: 0, entries: GRATIA_ROZ },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("94019_2.07", 0, 0x200000, 0x043f969b)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("94019_2.030", 0, 0x080000, 0xf9543fcf)],
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x040000, fill_byte: 0, entries: GRATIA_AUDIO },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: GRATIA_YMF },
];

static REG_GRATIAA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: GRATIA_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0xc00000, fill_byte: 0, entries: GRATIA_SPR },
    RomRegionDesc { name: "roztiles", total_size: 0x400000, fill_byte: 0, entries: GRATIA_ROZ },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr94019-07.10", 0, 0x200000, 0x561a786b)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("94019_30ver1.0.30", 0, 0x080000, 0x026b5379)],
    },
    RomRegionDesc { name: "audiocpu", total_size: 0x040000, fill_byte: 0, entries: GRATIA_AUDIO },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: GRATIA_YMF },
];

static REG_GAMETNGK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb94166_ver1.0-26.26", 0x000003, 0x80000, 0xe622e774),
            load32_byte!("mb94166_ver1.0-27.27", 0x000002, 0x80000, 0xda862b9c),
            load32_byte!("mb94166_ver1.0-28.28", 0x000001, 0x80000, 0xb3738934),
            load32_byte!("mb94166_ver1.0-29.29", 0x000000, 0x80000, 0x45154a45),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x1000000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr94041-01.13", 0x0000000, 0x200000, 0x3f99adf7),
            load32_word!("mr94041-02.1", 0x0000002, 0x200000, 0xc3c5ae69),
            load32_word!("mr94041-03.14", 0x0400000, 0x200000, 0xd858b6de),
            load32_word!("mr94041-04.2", 0x0400002, 0x200000, 0x8c96ca20),
            load32_word!("mr94041-05.15", 0x0800000, 0x200000, 0xac664a0b),
            load32_word!("mr94041-06.3", 0x0800002, 0x200000, 0x70dd0dd4),
            load32_word!("mr94041-07.16", 0x0c00000, 0x200000, 0xa6966af5),
            load32_word!("mr94041-08.4", 0x0c00002, 0x200000, 0xd7d2f73a),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr94041-11.11", 0x000000, 0x200000, 0x00dcdbc3),
            load_plain!("mr94041-12.12", 0x200000, 0x200000, 0x0ce48329),
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr94041-09.10", 0x000000, 0x200000, 0xa33e6051),
            load_plain!("mr94041-10.9", 0x200000, 0x200000, 0xb3497147),
        ],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb94166_ver1.0-30.30", 0, 0x080000, 0xc0f27b7f)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb94166_ver1.0-21.21", 0, 0x040000, 0x38dcb837)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr94041-13.22", 0x000000, 0x200000, 0xfba84caf),
            load_plain!("mr94041-14.23", 0x200000, 0x200000, 0x2d6308bd),
        ],
    },
];

static REG_HAYAOSI2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb93138a.25", 0x000003, 0x80000, 0x563c6f2f),
            load32_byte!("mb93138a.27", 0x000002, 0x80000, 0xfe8e283a),
            load32_byte!("mb93138a.29", 0x000001, 0x80000, 0xe6fe3d0d),
            load32_byte!("mb93138a.31", 0x000000, 0x80000, 0xd944bf8c),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x900000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr93038.04", 0x000000, 0x200000, 0xab5edb11),
            load32_word!("mr93038.05", 0x000002, 0x200000, 0x274522f1),
            load32_word!("mr93038.06", 0x400000, 0x200000, 0xf9961ebf),
            load32_word!("mr93038.07", 0x400002, 0x200000, 0x1abef1c5),
            load32_word!("mb93138a.15", 0x800000, 0x080000, 0xa5f64d87),
            load32_word!("mb93138a.3", 0x800002, 0x080000, 0xa2ae2b21),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr93038.03", 0, 0x200000, 0x6999dec9)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &[load_plain!("mr93038.08", 0, 0x100000, 0x21282cb0)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93138a.32", 0, 0x080000, 0xf563a144)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93138a.21", 0, 0x040000, 0x8e8048b0)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr92042.01", 0x000000, 0x200000, 0x0fa26f65),
            load_plain!("mr93038.01", 0x200000, 0x200000, 0xb8a38bfc),
        ],
    },
];

const HAYAOSI3_SPR: &[RomEntry] = &[
    load32_word!("mr94027.01", 0x000000, 0x200000, 0xc72e5c6e),
    load32_word!("mr94027.02", 0x000002, 0x200000, 0x59976568),
    load32_word!("mr94027.03", 0x400000, 0x200000, 0x3ff68f4f),
    load32_word!("mr94027.04", 0x400002, 0x200000, 0x6a16d13a),
    load32_word!("mr94027.05", 0x800000, 0x200000, 0x59545977),
    load32_word!("mr94027.06", 0x800002, 0x200000, 0x1618785a),
    load32_word!("mr94027.07", 0xc00000, 0x200000, 0xc66099c4),
    load32_word!("mr94027.08", 0xc00002, 0x200000, 0x753b05e0),
];
const HAYAOSI3_YMF: &[RomEntry] = &[
    load_plain!("mr92042.01", 0x000000, 0x200000, 0x0fa26f65),
    load_plain!("mr94027.10", 0x200000, 0x200000, 0xe7cabe41),
];

static REG_HAYAOSI3: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb93138_25_ver1.5.25", 0x000003, 0x80000, 0xba8cec03),
            load32_byte!("mb93138_27_ver1.5.27", 0x000002, 0x80000, 0x571725df),
            load32_byte!("mb93138_29_ver1.5.29", 0x000001, 0x80000, 0xda891976),
            load32_byte!("mb93138_31_ver1.5.31", 0x000000, 0x80000, 0x2d17bb06),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: HAYAOSI3_SPR },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr94027.09", 0, 0x200000, 0x32ead437)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr94027.11", 0, 0x200000, 0xb65d5096)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93138_32_ver1.0.32", 0, 0x080000, 0xdf5d00b4)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93138.21", 0, 0x040000, 0x008bc217)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: HAYAOSI3_YMF },
];

static REG_HAYAOSI3A: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb93138_25_ver1.2.25", 0x000003, 0x80000, 0x71b1f51b),
            load32_byte!("mb93138_27_ver1.2.27", 0x000002, 0x80000, 0x2657e8dc),
            load32_byte!("mb93138_29_ver1.2.29", 0x000001, 0x80000, 0x8999b41b),
            load32_byte!("mb93138_31_ver1.2.31", 0x000000, 0x80000, 0xf5d4ef54),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: HAYAOSI3_SPR },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr94027.09", 0, 0x200000, 0x32ead437)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr94027.11", 0, 0x200000, 0xb65d5096)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93138_32_ver1.0.32", 0, 0x080000, 0xdf5d00b4)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93138_21_ver1.0.21", 0, 0x040000, 0x008bc217)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: HAYAOSI3_YMF },
];

const KIRARA_SPR: &[RomEntry] = &[
    load32_word!("mr95025.01", 0x000000, 0x200000, 0x02279069),
    load32_word!("mr95025.02", 0x000002, 0x200000, 0x885161d4),
    load32_word!("mr95025.03", 0x400000, 0x200000, 0x1ae06df9),
    load32_word!("mr95025.04", 0x400002, 0x200000, 0x91ab7006),
    load32_word!("mr95025.05", 0x800000, 0x200000, 0xe61af029),
    load32_word!("mr95025.06", 0x800002, 0x200000, 0x63f64ffc),
    load32_word!("mr95025.07", 0xc00000, 0x200000, 0x0263a010),
    load32_word!("mr95025.08", 0xc00002, 0x200000, 0x8efc00d6),
];
const KIRARA_ROZ: &[RomEntry] = &[
    load_plain!("mr95025.10", 0x000000, 0x200000, 0xba7ad413),
    load_plain!("mr95025.11", 0x200000, 0x200000, 0x11557299),
];
const KIRARA_YMF: &[RomEntry] = &[
    load_plain!("mr95025.12", 0x000000, 0x200000, 0x1dd4f766),
    load_plain!("mr95025.13", 0x200000, 0x200000, 0x0adfe5b8),
];

static REG_KIRARAST: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mr95025.26", 0x000003, 0x80000, 0xeb7faf5f),
            load32_byte!("mr95025.27", 0x000002, 0x80000, 0x80644d05),
            load32_byte!("mr95025.28", 0x000001, 0x80000, 0x6df8c384),
            load32_byte!("mr95025.29", 0x000000, 0x80000, 0x3b6e681b),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: KIRARA_SPR },
    RomRegionDesc { name: "roztiles", total_size: 0x400000, fill_byte: 0, entries: KIRARA_ROZ },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr95025.09", 0, 0x200000, 0xca6cbd17)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mr95025.30", 0, 0x080000, 0xaee6e0c2)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mr95025.21", 0, 0x040000, 0xa6c70c7f)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: KIRARA_YMF },
];

static REG_KIRARASTA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb93166_ver1.0-26.26", 0x000003, 0x80000, 0xeb7faf5f),
            load32_byte!("mb93166_ver1.0-27.27", 0x000002, 0x80000, 0x80644d05),
            load32_byte!("mb93166_ver1.0-28.28", 0x000001, 0x80000, 0x6df8c384),
            load32_byte!("mb93166_ver1.0-29.29", 0x000000, 0x80000, 0x3b6e681b),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: KIRARA_SPR },
    RomRegionDesc { name: "roztiles", total_size: 0x400000, fill_byte: 0, entries: KIRARA_ROZ },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr95025-14-10.10", 0, 0x200000, 0x6b62d346)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-30-10.30", 0, 0x080000, 0x331e6365)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-21.21", 0, 0x040000, 0xa6c70c7f)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: KIRARA_YMF },
];

const AKISS_MAIN: &[RomEntry] = &[
    load32_byte!("mb93166_ver1.0-26.26", 0x000003, 0x80000, 0x5bdd01ee),
    load32_byte!("mb93166_ver1.0-27.27", 0x000002, 0x80000, 0xbb11b2c9),
    load32_byte!("mb93166_ver1.0-28.28", 0x000001, 0x80000, 0x20565478),
    load32_byte!("mb93166_ver1.0-29.29", 0x000000, 0x80000, 0xff454f0d),
];
const AKISS_SPR: &[RomEntry] = &[
    load32_word!("mb95008-01.13", 0x000000, 0x200000, 0x1be66420),
    load32_word!("mb95008-02.1", 0x000002, 0x200000, 0x1cc4808e),
    load32_word!("mb95008-03.14", 0x400000, 0x200000, 0x4045f0dc),
    load32_word!("mb95008-04.2", 0x400002, 0x200000, 0xef3c139d),
    load32_word!("mb95008-05.15", 0x800000, 0x200000, 0x43ea4a84),
    load32_word!("mb95008-06.3", 0x800002, 0x200000, 0x24f23d4e),
    load32_word!("mb95008-07.16", 0xc00000, 0x200000, 0xbf47747e),
    load32_word!("mb95008-08.4", 0xc00002, 0x200000, 0x34829a09),
];
const AKISS_YMF: &[RomEntry] = &[
    load_plain!("mb95008-11.22", 0x000000, 0x200000, 0x23b9af76),
    load_plain!("mb95008-12.23", 0x200000, 0x200000, 0x780a2f45),
];

static REG_AKISS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: AKISS_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: AKISS_SPR },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mb95008-10.11", 0, 0x200000, 0x52da2e9e)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mb95008-09.10", 0, 0x200000, 0x7236f6a0)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-30.30", 0, 0x080000, 0x1807c1ea)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-21.21", 0, 0x040000, 0x01a03687)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: AKISS_YMF },
];

static REG_AKISSA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0, entries: AKISS_MAIN },
    RomRegionDesc { name: "sprite", total_size: 0x1000000, fill_byte: 0, entries: AKISS_SPR },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mb95008-10.11", 0, 0x200000, 0x52da2e9e)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x100000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.1-10.10", 0, 0x100000, 0xaf0753be)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.1-30.30", 0, 0x080000, 0xe658f120)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-21.21", 0, 0x040000, 0x01a03687)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: AKISS_YMF },
];

const P47ACES_SPR: &[RomEntry] = &[
    load32_word!("mr94020-02.1", 0x000002, 0x200000, 0x28732d3c),
    load32_word!("mr94020-01.13", 0x000000, 0x200000, 0xa6ccf999),
    load32_word!("mr94020-04.2", 0x400002, 0x200000, 0x128db576),
    load32_word!("mr94020-03.14", 0x400000, 0x200000, 0xefc52b38),
    load32_word!("mr94020-06.3", 0x800002, 0x200000, 0x324cd504),
    load32_word!("mr94020-05.15", 0x800000, 0x200000, 0xca164b17),
    load32_word!("mr94020-08.4", 0xc00002, 0x100000, 0x4b3372be),
    load32_word!("mr94020-07.16", 0xc00000, 0x100000, 0xc23c5467),
];
const P47ACES_ROZ: &[RomEntry] = &[
    load_plain!("mr94020-11.11", 0x000000, 0x200000, 0xc1fe16b3),
    load_plain!("mr94020-12.12", 0x200000, 0x200000, 0x75871325),
];
const P47ACES_BG: &[RomEntry] = &[
    load_plain!("mr94020-10.10", 0x000000, 0x200000, 0xa44e9e06),
    load_plain!("mr94020-09.9", 0x200000, 0x200000, 0x226014a6),
];
const P47ACES_YMF: &[RomEntry] = &[
    load_plain!("mr92042-01.22", 0x000000, 0x200000, 0x0fa26f65),
    load_plain!("mr94020-13.23", 0x200000, 0x200000, 0x547fa4d4),
];

static REG_P47ACES: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("p-47_aces_3-31_rom_26_ver1.1.26", 0x000003, 0x80000, 0x99c0e211),
            load32_byte!("p-47_aces_3-31_rom_27_ver1.1.27", 0x000002, 0x80000, 0x2a0c107a),
            load32_byte!("p-47_aces_3-31_rom_28_ver1.1.28", 0x000001, 0x80000, 0x53509d28),
            load32_byte!("p-47_aces_3-31_rom_29_ver1.1.29", 0x000000, 0x80000, 0x91e7b7da),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0xe00000, fill_byte: 0, entries: P47ACES_SPR },
    RomRegionDesc { name: "roztiles", total_size: 0x400000, fill_byte: 0, entries: P47ACES_ROZ },
    RomRegionDesc { name: "bgtiles", total_size: 0x400000, fill_byte: 0, entries: P47ACES_BG },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("p-47_ver1.0-30.30", 0, 0x080000, 0x7ba90fad)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("p-47_ver1.0-21.21", 0, 0x040000, 0xf2d43927)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: P47ACES_YMF },
];

static REG_P47ACESA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("p47_ver1.0-26.26", 0x000003, 0x80000, 0xe017b819),
            load32_byte!("p47_ver1.0-27.27", 0x000002, 0x80000, 0xbd1b81e0),
            load32_byte!("p47_ver1.0-28.28", 0x000001, 0x80000, 0x4742a5f7),
            load32_byte!("p47_ver1.0-29.29", 0x000000, 0x80000, 0x86e17d8b),
        ],
    },
    RomRegionDesc { name: "sprite", total_size: 0xe00000, fill_byte: 0, entries: P47ACES_SPR },
    RomRegionDesc { name: "roztiles", total_size: 0x400000, fill_byte: 0, entries: P47ACES_ROZ },
    RomRegionDesc { name: "bgtiles", total_size: 0x400000, fill_byte: 0, entries: P47ACES_BG },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("p-47_ver1.0-30.30", 0, 0x080000, 0x7ba90fad)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("p-47_ver1.0-21.21", 0, 0x040000, 0xf2d43927)],
    },
    RomRegionDesc { name: "ymf", total_size: 0x400000, fill_byte: 0, entries: P47ACES_YMF },
];

static REG_TETRISP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb93166_ver1.0-26.26", 0x000003, 0x80000, 0xd318a9ba),
            load32_byte!("mb93166_ver1.0-27.27", 0x000002, 0x80000, 0x2d69b6d3),
            load32_byte!("mb93166_ver1.0-28.28", 0x000001, 0x80000, 0x87522e16),
            load32_byte!("mb93166_ver1.0-29.29", 0x000000, 0x80000, 0x43a61941),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr95024-01.01", 0x000002, 0x200000, 0xcb0e92b9),
            load32_word!("mr95024-02.13", 0x000000, 0x200000, 0x4a825990),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr95024-04.11", 0, 0x200000, 0xc0d5246f)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr95024-03.10", 0, 0x200000, 0xa03e4a8d)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-30.30", 0, 0x080000, 0xcea7002d)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93166_ver1.0-21.21", 0, 0x040000, 0x5c565e3b)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr92042-01.22", 0x000000, 0x200000, 0x0fa26f65),
            load_plain!("mr95024-05.23", 0x200000, 0x200000, 0x57502a17),
        ],
    },
];

static REG_TP2M32: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mp2_26.ver1.0.26", 0x000003, 0x80000, 0x152f0ccf),
            load32_byte!("mp2_27.ver1.0.27", 0x000002, 0x80000, 0xd89468d0),
            load32_byte!("mp2_28.ver1.0.28", 0x000001, 0x80000, 0x041aac23),
            load32_byte!("mp2_29.ver1.0.29", 0x000000, 0x80000, 0x4e83b2ca),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x800000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr96019-01.13", 0x000000, 0x400000, 0x06f7dc64),
            load32_word!("mr96019-02.1", 0x000002, 0x400000, 0x3e613bed),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr96019-04.11", 0, 0x200000, 0xb5a03129)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96019-03.10", 0, 0x400000, 0x94af8057)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("mp2_30.ver1.0.30", 0, 0x080000, 0x6845e476)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mp2_21.ver1.0.21", 0, 0x040000, 0x2bcc4176)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96019-05.22", 0, 0x200000, 0x74aa5c31)],
    },
];

static REG_BNSTARS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("vsjanshi_26_ver1.1.26", 0x000003, 0x80000, 0x75eeec8f),
            load32_byte!("vsjanshi_27_ver1.1.27", 0x000002, 0x80000, 0x69f24ab9),
            load32_byte!("vsjanshi_28_ver1.1.28", 0x000001, 0x80000, 0xd075cfb6),
            load32_byte!("vsjanshi_29_ver1.1.29", 0x000000, 0x80000, 0xbc395b50),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x1000000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr96004-01.13", 0x000000, 0x200000, 0x3366d104),
            load32_word!("mr96004-02.1", 0x000002, 0x200000, 0xad556664),
            load32_word!("mr96004-03.14", 0x400000, 0x200000, 0xb399e2b1),
            load32_word!("mr96004-04.2", 0x400002, 0x200000, 0xf4f4cf4a),
            load32_word!("mr96004-05.15", 0x800000, 0x200000, 0xcd6c357e),
            load32_word!("mr96004-06.3", 0x800002, 0x200000, 0xfc6daad7),
            load32_word!("mr96004-07.16", 0xc00000, 0x200000, 0x177e32fa),
            load32_word!("mr96004-08.4", 0xc00002, 0x200000, 0xf6df27b2),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-09.11", 0, 0x400000, 0x7f8ea9f0)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-11.10", 0, 0x200000, 0xe6da552c)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("vsjanshi_30_ver1.0.30", 0, 0x080000, 0xfdbbac21)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("vsjanshi_21_ver1.0.21", 0, 0x040000, 0xd622bce1)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-10.22", 0, 0x400000, 0x83f4303a)],
    },
];

static REG_WPKSOCV2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("pk_soccer_v2_rom_25_ver._1.1.25", 0x000003, 0x80000, 0x6c22a56c),
            load32_byte!("pk_soccer_v2_rom_27_ver._1.1.27", 0x000002, 0x80000, 0x50c594a8),
            load32_byte!("pk_soccer_v2_rom_29_ver._1.1.29", 0x000001, 0x80000, 0x22acd835),
            load32_byte!("pk_soccer_v2_rom_31_ver._1.1.31", 0x000000, 0x80000, 0xf25e50f5),
        ],
    },
    RomRegionDesc {
        name: "sprite",
        total_size: 0xc00000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr95033-01.13", 0x000000, 0x200000, 0x1f76ed57),
            load32_word!("mr95033-02.1", 0x000002, 0x200000, 0x5b119910),
            load32_word!("mr95033-03.14", 0x400000, 0x200000, 0x8b6099ed),
            load32_word!("mr95033-04.2", 0x400002, 0x200000, 0x59144dc6),
            load32_word!("mr95033-05.15", 0x800000, 0x200000, 0xcc5b8d0b),
            load32_word!("mr95033-06.3", 0x800002, 0x200000, 0x2f79942f),
        ],
    },
    RomRegionDesc {
        name: "roztiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr95033-07.9", 0, 0x200000, 0x76cd2e0b)],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr95033-09.11", 0, 0x200000, 0x8a6dae81)],
    },
    RomRegionDesc {
        name: "txtiles",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("pk_soccer_v2_rom_32_ver._1.1.32", 0, 0x080000, 0xbecc25c2)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("mb93139_ver1.0_ws-21.21", 0, 0x040000, 0xbdeff5d6)],
    },
    RomRegionDesc {
        name: "ymf",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[
            load_plain!("mr92042-01.22", 0x000000, 0x200000, 0x0fa26f65),
            load_plain!("mr95033-08.23", 0x200000, 0x200000, 0x89a291fa),
        ],
    },
];

static REG_BNSTARS1: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[
            load32_byte!("mb-93142.36", 0x000003, 0x80000, 0x2eb6a503),
            load32_byte!("mb-93142.37", 0x000002, 0x80000, 0x49f60882),
            load32_byte!("mb-93142.38", 0x000001, 0x80000, 0x6e1312cd),
            load32_byte!("mb-93142.39", 0x000000, 0x80000, 0x56b98539),
        ],
    },
    RomRegionDesc {
        name: "sprite.0",
        total_size: 0x1000000,
        fill_byte: 0,
        entries: &[
            load32_word!("mr96004-01.20", 0x0000000, 0x200000, 0x3366d104),
            load32_word!("mr96004-02.28", 0x0000002, 0x200000, 0xad556664),
            load32_word!("mr96004-03.21", 0x0400000, 0x200000, 0xb399e2b1),
            load32_word!("mr96004-04.29", 0x0400002, 0x200000, 0xf4f4cf4a),
            load32_word!("mr96004-05.22", 0x0800000, 0x200000, 0xcd6c357e),
            load32_word!("mr96004-06.30", 0x0800002, 0x200000, 0xfc6daad7),
            load32_word!("mr96004-07.23", 0x0c00000, 0x200000, 0x177e32fa),
            load32_word!("mr96004-08.31", 0x0c00002, 0x200000, 0xf6df27b2),
        ],
    },
    RomRegionDesc {
        name: "roztiles_l",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-09.1", 0, 0x400000, 0x7f8ea9f0)],
    },
    RomRegionDesc {
        name: "roztiles_r",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-09.7", 0, 0x400000, 0x7f8ea9f0)],
    },
    RomRegionDesc {
        name: "bgtiles_l",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-11.11", 0, 0x200000, 0xe6da552c)],
    },
    RomRegionDesc {
        name: "txtiles_l",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("vsjanshi6.5", 0, 0x080000, 0xfdbbac21)],
    },
    RomRegionDesc {
        name: "bgtiles_r",
        total_size: 0x200000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-11.13", 0, 0x200000, 0xe6da552c)],
    },
    RomRegionDesc {
        name: "txtiles_r",
        total_size: 0x080000,
        fill_byte: 0,
        entries: &[load_plain!("vsjanshi5.6", 0, 0x080000, 0xfdbbac21)],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x040000,
        fill_byte: 0,
        entries: &[load_plain!("sb93145.5", 0, 0x040000, 0x0424e899)],
    },
    RomRegionDesc {
        name: "ymf.1",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-10.1", 0, 0x400000, 0x83f4303a)],
    },
    RomRegionDesc {
        name: "ymf.2",
        total_size: 0x400000,
        fill_byte: 0,
        entries: &[load_plain!("mr96004-10.1", 0, 0x400000, 0x83f4303a)],
    },
];

/// Static ROM set descriptors for Jaleco MegaSystem 32 (`jaleco_ms32`).
pub static MS32_ROM_SETS: &[&RomSetDesc] = &[
    &RomSetDesc {
        shortname: "hayaosi2",
        parent: None,
        bios: None,
        description: "Hayaoshi Quiz Grand Champion Taikai",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HAYAOSI2,
    },
    &RomSetDesc {
        shortname: "hayaosi3",
        parent: None,
        bios: None,
        description: "Hayaoshi Quiz Nettou Namahousou (ver 1.5)",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HAYAOSI3,
    },
    &RomSetDesc {
        shortname: "hayaosi3a",
        parent: Some("hayaosi3"),
        bios: None,
        description: "Hayaoshi Quiz Nettou Namahousou (ver 1.2)",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HAYAOSI3A,
    },
    &RomSetDesc {
        shortname: "bbbxing",
        parent: None,
        bios: None,
        description: "Best Bout Boxing (ver 1.3)",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_BBBXING,
    },
    &RomSetDesc {
        shortname: "suchie2",
        parent: None,
        bios: None,
        description: "Idol Janshi Suchie-Pai II (ver 1.1)",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_SUCHIE2,
    },
    &RomSetDesc {
        shortname: "suchie2o",
        parent: Some("suchie2"),
        bios: None,
        description: "Idol Janshi Suchie-Pai II (ver 1.0)",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_SUCHIE2O,
    },
    &RomSetDesc {
        shortname: "desertwr",
        parent: None,
        bios: None,
        description: "Desert War / Wangan Sensou (ver 1.0)",
        year: "1995",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_V270,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_DESERTWR,
    },
    &RomSetDesc {
        shortname: "gametngk",
        parent: None,
        bios: None,
        description: "The Game Paradise - Master of Shooting! / Game Tengoku - The Game Paradise (ver 1.0)",
        year: "1995",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_V270,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_GAMETNGK,
    },
    &RomSetDesc {
        shortname: "tetrisp",
        parent: None,
        bios: None,
        description: "Tetris Plus (ver 1.0)",
        year: "1995",
        manufacturer: "Jaleco / BPS",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_TETRISP,
    },
    &RomSetDesc {
        shortname: "p47aces",
        parent: None,
        bios: None,
        description: "P-47 Aces (ver 1.1)",
        year: "1995",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_P47ACES,
    },
    &RomSetDesc {
        shortname: "p47acesa",
        parent: Some("p47aces"),
        bios: None,
        description: "P-47 Aces (ver 1.0)",
        year: "1995",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_P47ACESA,
    },
    &RomSetDesc {
        shortname: "akiss",
        parent: None,
        bios: None,
        description: "Mahjong Angel Kiss (ver 1.0, 92047-01 version)",
        year: "1995",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_AKISS,
    },
    &RomSetDesc {
        shortname: "akissa",
        parent: Some("akiss"),
        bios: None,
        description: "Mahjong Angel Kiss (ver 1.0, 92048-01 version)",
        year: "1995",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_AKISSA,
    },
    &RomSetDesc {
        shortname: "gratia",
        parent: None,
        bios: None,
        description: "Gratia - Second Earth (ver 1.0, 92047-01 version)",
        year: "1996",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_GRATIA,
    },
    &RomSetDesc {
        shortname: "gratiaa",
        parent: Some("gratia"),
        bios: None,
        description: "Gratia - Second Earth (ver 1.0, 91022-10 version)",
        year: "1996",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_GRATIAA,
    },
    &RomSetDesc {
        shortname: "kirarast",
        parent: None,
        bios: None,
        description: "Ryuusei Janshi Kirara Star (ver 1.0, 92047-01 version)",
        year: "1996",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_KIRARAST,
    },
    &RomSetDesc {
        shortname: "kirarasta",
        parent: Some("kirarast"),
        bios: None,
        description: "Ryuusei Janshi Kirara Star (ver 1.0, 91022-10 version)",
        year: "1996",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_KIRARASTA,
    },
    &RomSetDesc {
        shortname: "tp2m32",
        parent: Some("tetrisp2"),
        bios: None,
        description: "Tetris Plus 2 (ver 1.0, MegaSystem 32 Version)",
        year: "1997",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_TP2M32,
    },
    &RomSetDesc {
        shortname: "bnstars",
        parent: Some("bnstars1"),
        bios: None,
        description: "Vs. Janshi Brandnew Stars (Ver 1.1, MegaSystem 32 Version)",
        year: "1997",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_BNSTARS,
    },
    &RomSetDesc {
        shortname: "wpksocv2",
        parent: None,
        bios: None,
        description: "World PK Soccer V2 (ver 1.1)",
        year: "1996",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_WPKSOCV2,
    },
    &RomSetDesc {
        shortname: "f1superb",
        parent: None,
        bios: None,
        description: "F-1 Super Battle",
        year: "1994",
        manufacturer: "Jaleco",
        driver_id: DRIVER_ID_MS32,
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: REG_F1SUPERB,
    },
];

/// Static ROM set descriptors for Jaleco Vs. Janshi Brandnew Stars (`jaleco_bnstars`).
pub static BNSTARS_ROM_SETS: &[&RomSetDesc] = &[&RomSetDesc {
    shortname: "bnstars1",
    parent: None,
    bios: None,
    description: "Vs. Janshi Brandnew Stars",
    year: "1997",
    manufacturer: "Jaleco",
    driver_id: DRIVER_ID_BNSTARS,
    screen: SCREEN_H,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REG_BNSTARS1,
}];
