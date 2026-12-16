//! Static ROM set manifests for mid-80s Technos Japan 6809/6502 arcade boards:
//! Renegade / Kunio-kun, Mat Mania / Exciting Hour / Mania Challenge,
//! Xain'd Sleena / Solar-Warrior, U.S. Championship V'ball, and Super Dodge Ball.
//!
//! Extracted from audited MAME `mame0289` BSD-3-Clause sources
//! (`src/mame/technos/renegade.cpp`, `matmania.cpp`, `xain.cpp`, `vball.cpp`,
//! and `spdodgeb.cpp`).
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Common 12 MHz / 2 pixel clock, 384x272 raster refresh rate (~57.4449 Hz).
const TECHNOS_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0);

/// Renegade visible display (`256 x 238`, horizontal).
const SCREEN_RENEGADE: ScreenSpec = ScreenSpec {
    width: 256,
    height: 238,
    refresh_hz: TECHNOS_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

/// Mat Mania / Mania Challenge visible display (`256 x 240`, rotated 270 degrees).
const SCREEN_MATMANIA: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: TECHNOS_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

/// Standard horizontal Technos display (`256 x 240`: Xain'd Sleena, V'ball, Super Dodge Ball).
const SCREEN_HORIZ_240: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: TECHNOS_REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ============================================================================
// 1. Renegade / Nekketsu Kouha Kunio-kun (renegade.cpp) - 4 sets
// ============================================================================

const RENEGADE_AUDIO_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "n0-5.ic13",
    size: 0x8000,
    crc32: 0x3587_DE3B,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const KUNIOKUN_AUDIO_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "n0-5.bin",
    size: 0x8000,
    crc32: 0x3587_DE3B,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const RENEGADE_CHARS_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "nc-5.bin",
    size: 0x8000,
    crc32: 0x9ADF_AA5D,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const RENEGADE_TILES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n1-5.ic1",
        size: 0x8000,
        crc32: 0x4A9F_47F3,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n6-5.ic28",
        size: 0x8000,
        crc32: 0xD62A_0AA8,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n7-5.ic27",
        size: 0x8000,
        crc32: 0x7CA5_A532,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n2-5.ic14",
        size: 0x8000,
        crc32: 0x8D2E_7982,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n8-5.ic26",
        size: 0x8000,
        crc32: 0x0DBA_31D3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n9-5.ic25",
        size: 0x8000,
        crc32: 0x5B62_1B6A,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];

const RENEGADE_SPRITES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "nh-5.bin",
        size: 0x8000,
        crc32: 0xDCD7_857C,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nd-5.bin",
        size: 0x8000,
        crc32: 0x2DE1_717C,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nj-5.bin",
        size: 0x8000,
        crc32: 0x0F96_A18E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nn-5.bin",
        size: 0x8000,
        crc32: 0x1BF1_5787,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ne-5.bin",
        size: 0x8000,
        crc32: 0x924C_7388,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nk-5.bin",
        size: 0x8000,
        crc32: 0x6949_9A94,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ni-5.bin",
        size: 0x8000,
        crc32: 0x6F59_7ED2,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nf-5.bin",
        size: 0x8000,
        crc32: 0x0EFC_8D45,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nl-5.bin",
        size: 0x8000,
        crc32: 0x1477_8336,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "no-5.bin",
        size: 0x8000,
        crc32: 0x147D_D23B,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ng-5.bin",
        size: 0x8000,
        crc32: 0xA8EE_3720,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nm-5.bin",
        size: 0x8000,
        crc32: 0xC100_258E,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];

const RENEGADE_ADPCM_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "n3-5.ic33",
        size: 0x8000,
        crc32: 0x78FD_6190,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n4-5.ic32",
        size: 0x8000,
        crc32: 0x6557_564C,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n5-5.ic31",
        size: 0x8000,
        crc32: 0x7EE4_3A3C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

const KUNIOKUN_CHARS_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ta18-25.bin",
    size: 0x8000,
    crc32: 0x9BD2_BEA3,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const KUNIOKUN_TILES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ta18-01.bin",
        size: 0x8000,
        crc32: 0xDAF1_5024,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-06.bin",
        size: 0x8000,
        crc32: 0x1F59_A248,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "n7-5.bin",
        size: 0x8000,
        crc32: 0x7CA5_A532,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-02.bin",
        size: 0x8000,
        crc32: 0x994C_0021,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-04.bin",
        size: 0x8000,
        crc32: 0x55B9_E8AA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-03.bin",
        size: 0x8000,
        crc32: 0x0475_C99A,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];

const KUNIOKUN_SPRITES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ta18-20.bin",
        size: 0x8000,
        crc32: 0xC7D5_4139,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-24.bin",
        size: 0x8000,
        crc32: 0x8467_7D45,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-18.bin",
        size: 0x8000,
        crc32: 0x1C77_0853,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-14.bin",
        size: 0x8000,
        crc32: 0xAF65_6017,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-23.bin",
        size: 0x8000,
        crc32: 0x3FD1_9CF7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-17.bin",
        size: 0x8000,
        crc32: 0x74C6_4C6E,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-19.bin",
        size: 0x8000,
        crc32: 0xC879_5FD7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-22.bin",
        size: 0x8000,
        crc32: 0xDF3A_2FF5,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-16.bin",
        size: 0x8000,
        crc32: 0x7244_BAD0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-13.bin",
        size: 0x8000,
        crc32: 0xB6B1_4D46,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-21.bin",
        size: 0x8000,
        crc32: 0xC95E_009B,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-15.bin",
        size: 0x8000,
        crc32: 0xA5D6_1D01,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];

const KUNIOKUN_ADPCM_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ta18-09.bin",
        size: 0x8000,
        crc32: 0x07ED_4705,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-08.bin",
        size: 0x8000,
        crc32: 0xC931_2613,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ta18-07.bin",
        size: 0x8000,
        crc32: 0x02E3_F3ED,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static RENEGADE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "na-5.ic52",
                size: 0x8000,
                crc32: 0xDE7E_7DF4,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nb-5.ic51",
                size: 0x8000,
                crc32: 0xBA68_3DDF,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: RENEGADE_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x0800,
        fill_byte: 0xFF,
        entries: &[RomEntry {
            name: "nz-5.ic97",
            size: 0x0800,
            crc32: 0x32E4_7560,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: RENEGADE_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: RENEGADE_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: RENEGADE_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: RENEGADE_ADPCM_ENTRIES,
    },
];

static RENEGADEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "na-5.ic52",
                size: 0x8000,
                crc32: 0xDE7E_7DF4,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "40.ic51",
                size: 0x8000,
                crc32: 0x3DBA_AC11,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: RENEGADE_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: RENEGADE_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: RENEGADE_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: RENEGADE_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: RENEGADE_ADPCM_ENTRIES,
    },
];

static KUNIOKUN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ta18-11.bin",
                size: 0x8000,
                crc32: 0xF240_F5CD,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "nb-01.bin",
                size: 0x8000,
                crc32: 0x93FC_FDF5,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: KUNIOKUN_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x0800,
        fill_byte: 0xFF,
        entries: &[RomEntry {
            name: "nz-0.bin",
            size: 0x0800,
            crc32: 0x98A3_9880,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: KUNIOKUN_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: KUNIOKUN_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: KUNIOKUN_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KUNIOKUN_ADPCM_ENTRIES,
    },
];

static KUNIOKUNB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ta18-11.bin",
                size: 0x8000,
                crc32: 0xF240_F5CD,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta18-10.bin",
                size: 0x8000,
                crc32: 0xA90C_F44A,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: KUNIOKUN_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: KUNIOKUN_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: KUNIOKUN_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: KUNIOKUN_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KUNIOKUN_ADPCM_ENTRIES,
    },
];

/// ROM set descriptor for `renegade`.
pub static ROM_RENEGADE: RomSetDesc = RomSetDesc {
    shortname: "renegade",
    parent: None,
    bios: None,
    description: "Renegade (US)",
    year: "1986",
    manufacturer: "Technos Japan (Taito America license)",
    driver_id: "technos_renegade",
    screen: SCREEN_RENEGADE,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RENEGADE_REGIONS,
};

/// ROM set descriptor for `renegadeb`.
pub static ROM_RENEGADEB: RomSetDesc = RomSetDesc {
    shortname: "renegadeb",
    parent: Some("renegade"),
    bios: None,
    description: "Renegade (US bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "technos_renegade",
    screen: SCREEN_RENEGADE,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RENEGADEB_REGIONS,
};

/// ROM set descriptor for `kuniokun`.
pub static ROM_KUNIOKUN: RomSetDesc = RomSetDesc {
    shortname: "kuniokun",
    parent: Some("renegade"),
    bios: None,
    description: "Nekketsu Kouha Kunio-kun (Japan)",
    year: "1986",
    manufacturer: "Technos Japan",
    driver_id: "technos_renegade",
    screen: SCREEN_RENEGADE,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KUNIOKUN_REGIONS,
};

/// ROM set descriptor for `kuniokunb`.
pub static ROM_KUNIOKUNB: RomSetDesc = RomSetDesc {
    shortname: "kuniokunb",
    parent: Some("renegade"),
    bios: None,
    description: "Nekketsu Kouha Kunio-kun (Japan bootleg)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "technos_renegade",
    screen: SCREEN_RENEGADE,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KUNIOKUNB_REGIONS,
};

// ============================================================================
// 2. Mat Mania / Exciting Hour / Mania Challenge (matmania.cpp) - 4 sets
// ============================================================================

const MATMANIA_AUDIO_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k4-0",
        size: 0x4000,
        crc32: 0x86DA_B489,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k5-0",
        size: 0x4000,
        crc32: 0x4C41_CDBA,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];

const MATMANIA_SPRITES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k6-00",
        size: 0x4000,
        crc32: 0x294D_0878,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k7-00",
        size: 0x4000,
        crc32: 0x0908_C2F5,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k8-00",
        size: 0x4000,
        crc32: 0xAE83_41E1,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k9-00",
        size: 0x4000,
        crc32: 0x752A_C2C6,
        offset: 0x0C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ka-00",
        size: 0x4000,
        crc32: 0x46A9_CB16,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kb-00",
        size: 0x4000,
        crc32: 0xBF01_6772,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kc-00",
        size: 0x4000,
        crc32: 0x8D08_BCE7,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kd-00",
        size: 0x4000,
        crc32: 0xAF1D_6A60,
        offset: 0x1C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ke-00",
        size: 0x4000,
        crc32: 0x614F_19B0,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kf-00",
        size: 0x4000,
        crc32: 0xBDF5_8C18,
        offset: 0x24000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kg-00",
        size: 0x4000,
        crc32: 0x2189_F5CF,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kh-00",
        size: 0x4000,
        crc32: 0x6B11_ED1F,
        offset: 0x2C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ki-00",
        size: 0x4000,
        crc32: 0xD7AC_4EC5,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kj-00",
        size: 0x4000,
        crc32: 0x2CAE_E05D,
        offset: 0x34000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kk-00",
        size: 0x4000,
        crc32: 0xEB54_F010,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kl-00",
        size: 0x4000,
        crc32: 0xFA4C_7E0C,
        offset: 0x3C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "km-00",
        size: 0x4000,
        crc32: 0x6D23_69B6,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kn-00",
        size: 0x4000,
        crc32: 0xC557_33E2,
        offset: 0x44000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ko-00",
        size: 0x4000,
        crc32: 0xED3C_3476,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kp-00",
        size: 0x4000,
        crc32: 0x9C84_A969,
        offset: 0x4C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "kq-00",
        size: 0x4000,
        crc32: 0xFA2F_0003,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];

const MATMANIA_PROMS_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "matmania.1",
        size: 0x0020,
        crc32: 0x1B58_F01F,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "matmania.5",
        size: 0x0020,
        crc32: 0x2029_F85F,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "matmania.2",
        size: 0x0020,
        crc32: 0xB6AC_1FD5,
        offset: 0x0040,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "matmania.16",
        size: 0x0020,
        crc32: 0x0932_5DC2,
        offset: 0x0060,
        flags: RomFlags::NONE,
    },
];

static MATMANIA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "k0-03",
                size: 0x4000,
                crc32: 0x314A_B8A4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "k1-03",
                size: 0x4000,
                crc32: 0x3B3C_3F08,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "k2-03",
                size: 0x4000,
                crc32: 0x286C_0917,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MATMANIA_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x06000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ku-02",
                size: 0x2000,
                crc32: 0x613C_8698,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kv-02",
                size: 0x2000,
                crc32: 0x274C_E14B,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kw-02",
                size: 0x2000,
                crc32: 0x7588_A9C4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x0C000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "kt-02",
                size: 0x4000,
                crc32: 0x5D81_7C70,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ks-02",
                size: 0x4000,
                crc32: 0x2E9F_3BA0,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "kr-02",
                size: 0x4000,
                crc32: 0xB057_D3E3,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x54000,
        fill_byte: 0x00,
        entries: MATMANIA_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0080,
        fill_byte: 0x00,
        entries: MATMANIA_PROMS_ENTRIES,
    },
];

static EXCTHOUR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "e29",
                size: 0x4000,
                crc32: 0xC453_E855,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e28",
                size: 0x4000,
                crc32: 0x17B6_3708,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e27",
                size: 0x4000,
                crc32: 0x269A_B3BC,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MATMANIA_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x06000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "e30",
                size: 0x2000,
                crc32: 0xB287_5329,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e31",
                size: 0x2000,
                crc32: 0xC950_6DE8,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e32",
                size: 0x2000,
                crc32: 0x00D1_635F,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x0C000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "e5",
                size: 0x4000,
                crc32: 0x0604_DC55,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ks-02",
                size: 0x4000,
                crc32: 0x2E9F_3BA0,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e3",
                size: 0x4000,
                crc32: 0xEBD2_73C6,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x54000,
        fill_byte: 0x00,
        entries: MATMANIA_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0080,
        fill_byte: 0x00,
        entries: MATMANIA_PROMS_ENTRIES,
    },
];

const MANIACH_AUDIO_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc-m50.bin",
        size: 0x4000,
        crc32: 0xBA41_5D68,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-m40.bin",
        size: 0x4000,
        crc32: 0x2A21_7ED0,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-m30.bin",
        size: 0x4000,
        crc32: 0x95AF_1723,
        offset: 0xC000,
        flags: RomFlags::NONE,
    },
];

const MANIACH_MCU_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "01",
    size: 0x0800,
    crc32: 0x00C7_F80C,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const MANIACH_CHARS_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc-m60.bin",
        size: 0x2000,
        crc32: 0x1CDB_B117,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-m70.bin",
        size: 0x2000,
        crc32: 0x553F_0780,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-m80.bin",
        size: 0x2000,
        crc32: 0x9392_ECB7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

const MANIACH_TILES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc-m01.bin",
        size: 0x8000,
        crc32: 0xDA55_8E4D,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-m10.bin",
        size: 0x8000,
        crc32: 0x619A_02F8,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-m20.bin",
        size: 0x8000,
        crc32: 0xA617_C6C1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

const MANIACH_SPRITES_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mc-mc0.bin",
        size: 0x4000,
        crc32: 0x133D_644F,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-md0.bin",
        size: 0x4000,
        crc32: 0xE387_B036,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-me0.bin",
        size: 0x4000,
        crc32: 0xB36B_1283,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mf0.bin",
        size: 0x4000,
        crc32: 0x2584_D8A9,
        offset: 0x0C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mg0.bin",
        size: 0x4000,
        crc32: 0xCF31_A714,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mh0.bin",
        size: 0x4000,
        crc32: 0x6292_D589,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mi0.bin",
        size: 0x4000,
        crc32: 0xEE2E_06E3,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mj0.bin",
        size: 0x4000,
        crc32: 0x7E73_895B,
        offset: 0x1C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mk0.bin",
        size: 0x4000,
        crc32: 0x66C8_BF75,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-ml0.bin",
        size: 0x4000,
        crc32: 0x8813_8A1D,
        offset: 0x24000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mm0.bin",
        size: 0x4000,
        crc32: 0xA1A4_260D,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mn0.bin",
        size: 0x4000,
        crc32: 0x6BC6_1B58,
        offset: 0x2C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mo0.bin",
        size: 0x4000,
        crc32: 0xF96E_F600,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mp0.bin",
        size: 0x4000,
        crc32: 0x1259_618E,
        offset: 0x34000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mq0.bin",
        size: 0x4000,
        crc32: 0x102A_1666,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mr0.bin",
        size: 0x4000,
        crc32: 0x1E85_4453,
        offset: 0x3C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-ms0.bin",
        size: 0x4000,
        crc32: 0x7BC9_D878,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mt0.bin",
        size: 0x4000,
        crc32: 0x09CE_A985,
        offset: 0x44000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mu0.bin",
        size: 0x4000,
        crc32: 0x5421_769E,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mv0.bin",
        size: 0x4000,
        crc32: 0x36FC_3E2D,
        offset: 0x4C000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mc-mw0.bin",
        size: 0x4000,
        crc32: 0x135D_CE4C,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
];

const MANIACH_PROMS_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom.2",
        size: 0x0020,
        crc32: 0x32DB_2CF4,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom.16",
        size: 0x0020,
        crc32: 0x1883_6D26,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom.3",
        size: 0x0020,
        crc32: 0xC792_5311,
        offset: 0x0040,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom.17",
        size: 0x0020,
        crc32: 0x41F5_1D49,
        offset: 0x0060,
        flags: RomFlags::NONE,
    },
];

const MANIACH_PLDS_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pal10l8.51",
        size: 0x002C,
        crc32: 0x4245_47AF,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal10l8.56",
        size: 0x002C,
        crc32: 0x5F6F_DF22,
        offset: 0x0100,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4a.117",
        size: 0x0104,
        crc32: 0x7664_0DAA,
        offset: 0x0200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4a.118",
        size: 0x0104,
        crc32: 0xBCA7_CAE2,
        offset: 0x0400,
        flags: RomFlags::OPTIONAL,
    },
];

static MANIACH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mc-mb2.bin",
                size: 0x4000,
                crc32: 0xA6DA_1BA8,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc-ma2.bin",
                size: 0x4000,
                crc32: 0x8458_3323,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mc-m92.bin",
                size: 0x4000,
                crc32: 0xE209_A500,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANIACH_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x0800,
        fill_byte: 0xFF,
        entries: MANIACH_MCU_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x06000,
        fill_byte: 0x00,
        entries: MANIACH_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: MANIACH_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x54000,
        fill_byte: 0x00,
        entries: MANIACH_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0080,
        fill_byte: 0x00,
        entries: MANIACH_PROMS_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x0600,
        fill_byte: 0x00,
        entries: MANIACH_PLDS_ENTRIES,
    },
];

static MANIACH2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic40-mb1",
                size: 0x4000,
                crc32: 0xB337_A867,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic41-ma1",
                size: 0x4000,
                crc32: 0x85EC_8279,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic42-m91",
                size: 0x4000,
                crc32: 0xA14B_86DD,
                offset: 0xC000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MANIACH_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x0800,
        fill_byte: 0xFF,
        entries: MANIACH_MCU_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x06000,
        fill_byte: 0x00,
        entries: MANIACH_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: MANIACH_TILES_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x54000,
        fill_byte: 0x00,
        entries: MANIACH_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0080,
        fill_byte: 0x00,
        entries: MANIACH_PROMS_ENTRIES,
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x0600,
        fill_byte: 0x00,
        entries: MANIACH_PLDS_ENTRIES,
    },
];

/// ROM set descriptor for `matmania`.
pub static ROM_MATMANIA: RomSetDesc = RomSetDesc {
    shortname: "matmania",
    parent: None,
    bios: None,
    description: "Mat Mania",
    year: "1985",
    manufacturer: "Technos Japan (Taito America license)",
    driver_id: "technos_matmania",
    screen: SCREEN_MATMANIA,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MATMANIA_REGIONS,
};

/// ROM set descriptor for `excthour`.
pub static ROM_EXCTHOUR: RomSetDesc = RomSetDesc {
    shortname: "excthour",
    parent: Some("matmania"),
    bios: None,
    description: "Exciting Hour",
    year: "1985",
    manufacturer: "Technos Japan (Taito license)",
    driver_id: "technos_matmania",
    screen: SCREEN_MATMANIA,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EXCTHOUR_REGIONS,
};

/// ROM set descriptor for `maniach`.
pub static ROM_MANIACH: RomSetDesc = RomSetDesc {
    shortname: "maniach",
    parent: None,
    bios: None,
    description: "Mania Challenge (set 1)",
    year: "1986",
    manufacturer: "Technos Japan (Taito America license)",
    driver_id: "technos_matmania",
    screen: SCREEN_MATMANIA,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANIACH_REGIONS,
};

/// ROM set descriptor for `maniach2`.
pub static ROM_MANIACH2: RomSetDesc = RomSetDesc {
    shortname: "maniach2",
    parent: Some("maniach"),
    bios: None,
    description: "Mania Challenge (set 2)",
    year: "1986",
    manufacturer: "Technos Japan (Taito America license)",
    driver_id: "technos_matmania",
    screen: SCREEN_MATMANIA,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MANIACH2_REGIONS,
};

// ============================================================================
// 3. Xain'd Sleena / Solar-Warrior (xain.cpp) - 6 sets
// ============================================================================
// Note: The 32 KiB banked ROM (`pa-*.ic65` / `p0-*.ic15`) is loaded contiguously
// at `0x00000..0x08000` (bank 0 = `0x0000..0x4000`, bank 1 = `0x4000..0x8000`)
// alongside the 32 KiB fixed ROM at `0x08000..0x10000`.

const XAIN_SUB_COMMON_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p0-0.ic15",
        size: 0x8000,
        crc32: 0x948B_9757,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p1-0.ic29",
        size: 0x8000,
        crc32: 0xA1A8_60E2,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

const XAIN_AUDIO_COMMON_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "p2-0.ic49",
    size: 0x8000,
    crc32: 0xA531_8CB8,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

const XAIN_MCU_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pz-0.113",
    size: 0x0800,
    crc32: 0xA432_A907,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const XAIN_GFX1_COMMON_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pb-0.ic24",
    size: 0x8000,
    crc32: 0x83C0_0DD8,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const XAIN_GFX2_COMMON_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pk-0.ic136",
        size: 0x8000,
        crc32: 0x11EB_4247,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pl-0.ic135",
        size: 0x8000,
        crc32: 0x422B_536E,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-0.ic134",
        size: 0x8000,
        crc32: 0x828C_1B0C,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pn-0.ic133",
        size: 0x8000,
        crc32: 0xD379_39E0,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pc-0.ic114",
        size: 0x8000,
        crc32: 0x8F0A_A1A7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pd-0.ic113",
        size: 0x8000,
        crc32: 0x4568_1910,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pe-0.ic112",
        size: 0x8000,
        crc32: 0xA8EE_ABC8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pf-0.ic111",
        size: 0x8000,
        crc32: 0xE59A_2F27,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];

const XAIN_GFX3_COMMON_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p5-0.ic44",
        size: 0x8000,
        crc32: 0x5C6C_453C,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4-0.ic45",
        size: 0x8000,
        crc32: 0x59D8_7A9A,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3-0.ic46",
        size: 0x8000,
        crc32: 0x8488_4A2E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6-0.ic43",
        size: 0x8000,
        crc32: 0x8D63_7639,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p7-0.ic42",
        size: 0x8000,
        crc32: 0x71EE_C4E6,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p8-0.ic41",
        size: 0x8000,
        crc32: 0x7FC9_704F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

const XAIN_GFX4_COMMON_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "po-0.ic131",
        size: 0x8000,
        crc32: 0x2529_76AE,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pp-0.ic130",
        size: 0x8000,
        crc32: 0xE6F1_E8D5,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pq-0.ic129",
        size: 0x8000,
        crc32: 0x7853_81ED,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr-0.ic128",
        size: 0x8000,
        crc32: 0x5975_4E3D,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pg-0.ic109",
        size: 0x8000,
        crc32: 0x4D97_7F33,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ph-0.ic108",
        size: 0x8000,
        crc32: 0x3F3B_62A0,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pi-0.ic107",
        size: 0x8000,
        crc32: 0x7664_1EE3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pj-0.ic106",
        size: 0x8000,
        crc32: 0x3767_1F36,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
];

const XAIN_PROMS_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pt-0.ic59",
    size: 0x0100,
    crc32: 0xFED3_2888,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

static XSLEENA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pa-09.ic65",
                size: 0x8000,
                crc32: 0x10A7_C800,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p9-08.ic66",
                size: 0x8000,
                crc32: 0x5179_AE3F,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_SUB_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_AUDIO_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x0800,
        fill_byte: 0xFF,
        entries: XAIN_MCU_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: XAIN_GFX1_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX2_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX3_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX4_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: XAIN_PROMS_ENTRIES,
    },
];

static XSLEENAJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pa-0.ic65",
                size: 0x8000,
                crc32: 0xD22B_F859,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p9-01.ic66",
                size: 0x8000,
                crc32: 0x3701_64BE,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_SUB_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_AUDIO_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x0800,
        fill_byte: 0xFF,
        entries: XAIN_MCU_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: XAIN_GFX1_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX2_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX3_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX4_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: XAIN_PROMS_ENTRIES,
    },
];

static SOLRWARR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pa-03.ic65",
                size: 0x8000,
                crc32: 0x154F_946F,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p9-02.ic66",
                size: 0x8000,
                crc32: 0x8FF3_72A8,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "p0-02.ic133",
                size: 0x8000,
                crc32: 0x51AE_95AE,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p1-02.ic29",
                size: 0x8000,
                crc32: 0xF5F2_35A3,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_AUDIO_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu:mcu",
        total_size: 0x0800,
        fill_byte: 0xFF,
        entries: XAIN_MCU_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: XAIN_GFX1_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pk-0.ic136",
                size: 0x8000,
                crc32: 0x11EB_4247,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pl-0.ic135",
                size: 0x8000,
                crc32: 0x422B_536E,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pm-0.ic134",
                size: 0x8000,
                crc32: 0x828C_1B0C,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pn-02.ic133",
                size: 0x8000,
                crc32: 0xD2ED_6F94,
                offset: 0x18000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pc-0.ic114",
                size: 0x8000,
                crc32: 0x8F0A_A1A7,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pd-0.ic113",
                size: 0x8000,
                crc32: 0x4568_1910,
                offset: 0x28000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pe-0.ic112",
                size: 0x8000,
                crc32: 0xA8EE_ABC8,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "pf-02.ic111",
                size: 0x8000,
                crc32: 0x6E62_7A77,
                offset: 0x38000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX3_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX4_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: XAIN_PROMS_ENTRIES,
    },
];

static XSLEENAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "pa-0.ic65",
                size: 0x8000,
                crc32: 0xD22B_F859,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "1.rom",
                size: 0x8000,
                crc32: 0x79F5_15A7,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_SUB_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_AUDIO_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: XAIN_GFX1_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX2_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX3_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX4_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: XAIN_PROMS_ENTRIES,
    },
];

static XSLEENABA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "xs87b-11.7c",
                size: 0x8000,
                crc32: 0x81C8_0D54,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "xs87b-10.7d",
                size: 0x8000,
                crc32: 0x3D5F_9FB4,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_SUB_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: XAIN_AUDIO_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: XAIN_GFX1_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX2_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX3_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: XAIN_GFX4_COMMON_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: XAIN_PROMS_ENTRIES,
    },
];

static XSLEENABB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic65",
                size: 0x8000,
                crc32: 0xD22B_F859,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic66",
                size: 0x8000,
                crc32: 0xF91C_AE92,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic15",
                size: 0x8000,
                crc32: 0x948B_9757,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic29",
                size: 0x8000,
                crc32: 0xA1A8_60E2,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic49",
            size: 0x8000,
            crc32: 0xA531_8CB8,
            offset: 0x8000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic24",
            size: 0x8000,
            crc32: 0x83C0_0DD8,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic136",
                size: 0x8000,
                crc32: 0x11EB_4247,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic135",
                size: 0x8000,
                crc32: 0x422B_536E,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic134",
                size: 0x8000,
                crc32: 0x828C_1B0C,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic133",
                size: 0x8000,
                crc32: 0xD379_39E0,
                offset: 0x18000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic114",
                size: 0x8000,
                crc32: 0x8F0A_A1A7,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic113",
                size: 0x8000,
                crc32: 0x4568_1910,
                offset: 0x28000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic112",
                size: 0x8000,
                crc32: 0xA8EE_ABC8,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic111",
                size: 0x8000,
                crc32: 0xE59A_2F27,
                offset: 0x38000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx3",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic44",
                size: 0x8000,
                crc32: 0x5C6C_453C,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic45",
                size: 0x8000,
                crc32: 0x59D8_7A9A,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic46",
                size: 0x8000,
                crc32: 0x8488_4A2E,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic43",
                size: 0x8000,
                crc32: 0x8D63_7639,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic42",
                size: 0x8000,
                crc32: 0x71EE_C4E6,
                offset: 0x28000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic41",
                size: 0x8000,
                crc32: 0x7FC9_704F,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "gfx4",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic131",
                size: 0x8000,
                crc32: 0x2529_76AE,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic130",
                size: 0x8000,
                crc32: 0xE6F1_E8D5,
                offset: 0x08000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic129",
                size: 0x8000,
                crc32: 0x7853_81ED,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic128",
                size: 0x8000,
                crc32: 0x5975_4E3D,
                offset: 0x18000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic109",
                size: 0x8000,
                crc32: 0x4D97_7F33,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic108",
                size: 0x8000,
                crc32: 0x3F3B_62A0,
                offset: 0x28000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic107",
                size: 0x8000,
                crc32: 0x7664_1EE3,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic106",
                size: 0x8000,
                crc32: 0x3767_1F36,
                offset: 0x38000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: XAIN_PROMS_ENTRIES,
    },
];

/// ROM set descriptor for `xsleena`.
pub static ROM_XSLEENA: RomSetDesc = RomSetDesc {
    shortname: "xsleena",
    parent: None,
    bios: None,
    description: "Xain'd Sleena (World)",
    year: "1986",
    manufacturer: "Technos Japan (Taito license)",
    driver_id: "technos_xain",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: XSLEENA_REGIONS,
};

/// ROM set descriptor for `xsleenaj`.
pub static ROM_XSLEENAJ: RomSetDesc = RomSetDesc {
    shortname: "xsleenaj",
    parent: Some("xsleena"),
    bios: None,
    description: "Xain'd Sleena (Japan)",
    year: "1986",
    manufacturer: "Technos Japan",
    driver_id: "technos_xain",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: XSLEENAJ_REGIONS,
};

/// ROM set descriptor for `solrwarr`.
pub static ROM_SOLRWARR: RomSetDesc = RomSetDesc {
    shortname: "solrwarr",
    parent: Some("xsleena"),
    bios: None,
    description: "Solar-Warrior (US)",
    year: "1986",
    manufacturer: "Technos Japan (Taito / Memetron license)",
    driver_id: "technos_xain",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SOLRWARR_REGIONS,
};

/// ROM set descriptor for `xsleenab`.
pub static ROM_XSLEENAB: RomSetDesc = RomSetDesc {
    shortname: "xsleenab",
    parent: Some("xsleena"),
    bios: None,
    description: "Xain'd Sleena (bootleg, set 1)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: "technos_xain",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: XSLEENAB_REGIONS,
};

/// ROM set descriptor for `xsleenaba`.
pub static ROM_XSLEENABA: RomSetDesc = RomSetDesc {
    shortname: "xsleenaba",
    parent: Some("xsleena"),
    bios: None,
    description: "Xain'd Sleena (bootleg, bugfixed)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "technos_xain",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: XSLEENABA_REGIONS,
};

/// ROM set descriptor for `xsleenabb`.
pub static ROM_XSLEENABB: RomSetDesc = RomSetDesc {
    shortname: "xsleenabb",
    parent: Some("xsleena"),
    bios: None,
    description: "Xain'd Sleena (bootleg, set 2)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "technos_xain",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: XSLEENABB_REGIONS,
};

// ============================================================================
// 4. U.S. Championship V'ball (vball.cpp) - 4 sets
// ============================================================================
// Note: `color_proms` holds the three 2 KiB nibble PROMs back-to-back:
//   0x0000..0x0800 = red nibble (25j5-0.144)
//   0x0800..0x1000 = green nibble (25j6-0.143)
//   0x1000..0x1800 = blue nibble (25j7-0.160)

const VBALL_AUDIO_ORIG_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "25j1-0.47",
    size: 0x8000,
    crc32: 0x10CA_79AD,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const VBALL_FG_ORIG_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "trj-101.96",
    size: 0x80000,
    crc32: 0xF343_EEE4,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const VBALL_FG_BOOTLEG_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "13",
        size: 0x10000,
        crc32: 0xF26D_F8E1,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14",
        size: 0x10000,
        crc32: 0xC979_8D0E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15",
        size: 0x10000,
        crc32: 0x68E6_9C4B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16",
        size: 0x10000,
        crc32: 0x9364_57BA,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9",
        size: 0x10000,
        crc32: 0x4287_4924,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10",
        size: 0x10000,
        crc32: 0x6CC6_76EE,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11",
        size: 0x10000,
        crc32: 0x4754_B303,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12",
        size: 0x10000,
        crc32: 0x2129_4A84,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];

const VBALL_SPRITES_ORIG_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "25j4-0.35",
        size: 0x20000,
        crc32: 0x8778_26D8,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25j3-0.5",
        size: 0x20000,
        crc32: 0xC6AF_B4FA,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

const VBALL_OKI_ORIG_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "25j0-0.78",
    size: 0x20000,
    crc32: 0x8E04_BDBF,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const VBALL_PROMS_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "25j5-0.144",
        size: 0x0800,
        crc32: 0xA317_240F,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25j6-0.143",
        size: 0x0800,
        crc32: 0x1FF7_0B4F,
        offset: 0x0800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "25j7-0.160",
        size: 0x0800,
        crc32: 0x2FFB_68B3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static VBALL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "25a2-4.124",
            size: 0x10000,
            crc32: 0xBE04_C2B5,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: VBALL_AUDIO_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "fg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: VBALL_FG_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: VBALL_SPRITES_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: VBALL_OKI_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "color_proms",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: VBALL_PROMS_ENTRIES,
    },
];

static VBALL2PJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "25j2-2-5.124",
            size: 0x10000,
            crc32: 0x4325_09C4,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: VBALL_AUDIO_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "fg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: VBALL_FG_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: VBALL_SPRITES_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: VBALL_OKI_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "color_proms",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: VBALL_PROMS_ENTRIES,
    },
];

static VBALLB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vball.124",
            size: 0x10000,
            crc32: 0xBE04_C2B5,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: VBALL_AUDIO_ORIG_ENTRIES,
    },
    RomRegionDesc {
        name: "fg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: VBALL_FG_BOOTLEG_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vball.35",
                size: 0x20000,
                crc32: 0x8778_26D8,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vball.5",
                size: 0x20000,
                crc32: 0xC6AF_B4FA,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vball.78a",
                size: 0x10000,
                crc32: 0xF3E6_3B76,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vball.78b",
                size: 0x10000,
                crc32: 0x7AD9_D338,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "color_proms",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: VBALL_PROMS_ENTRIES,
    },
];

static VBALL2PJB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.124",
            size: 0x10000,
            crc32: 0x4325_09C4,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "4.ic47",
            size: 0x8000,
            crc32: 0x534D_FBD9,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "fg_tiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: VBALL_FG_BOOTLEG_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8",
                size: 0x10000,
                crc32: 0xB18D_083C,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7",
                size: 0x10000,
                crc32: 0x79A3_5321,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6",
                size: 0x10000,
                crc32: 0x49C6_AAD7,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5",
                size: 0x10000,
                crc32: 0x9BB9_5651,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vball.78a",
                size: 0x10000,
                crc32: 0xF3E6_3B76,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.ic79",
                size: 0x08000,
                crc32: 0xD773_49BA,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "color_proms",
        total_size: 0x1800,
        fill_byte: 0x00,
        entries: VBALL_PROMS_ENTRIES,
    },
];

/// ROM set descriptor for `vball`.
pub static ROM_VBALL: RomSetDesc = RomSetDesc {
    shortname: "vball",
    parent: None,
    bios: None,
    description: "U.S. Championship V'ball (US)",
    year: "1988",
    manufacturer: "Technos Japan",
    driver_id: "technos_vball",
    screen: SCREEN_HORIZ_240,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VBALL_REGIONS,
};

/// ROM set descriptor for `vball2pj`.
pub static ROM_VBALL2PJ: RomSetDesc = RomSetDesc {
    shortname: "vball2pj",
    parent: Some("vball"),
    bios: None,
    description: "U.S. Championship V'ball (Japan)",
    year: "1988",
    manufacturer: "Technos Japan",
    driver_id: "technos_vball",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VBALL2PJ_REGIONS,
};

/// ROM set descriptor for `vballb`.
pub static ROM_VBALLB: RomSetDesc = RomSetDesc {
    shortname: "vballb",
    parent: Some("vball"),
    bios: None,
    description: "U.S. Championship V'ball (bootleg of US set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "technos_vball",
    screen: SCREEN_HORIZ_240,
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VBALLB_REGIONS,
};

/// ROM set descriptor for `vball2pjb`.
pub static ROM_VBALL2PJB: RomSetDesc = RomSetDesc {
    shortname: "vball2pjb",
    parent: Some("vball"),
    bios: None,
    description: "U.S. Championship V'ball (bootleg of Japan set)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: "technos_vball",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VBALL2PJB_REGIONS,
};

// ============================================================================
// 5. Super Dodge Ball / Nekketsu Koukou Dodgeball Bu (spdodgeb.cpp) - 3 sets
// ============================================================================

const SPDODGEB_AUDIO_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "22j5-0.33",
    size: 0x8000,
    crc32: 0xC31E_264E,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const SPDODGEB_MCU_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "22ja-0.162",
    size: 0x4000,
    crc32: 0x7162_A97B,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SPDODGEB_ADPCM_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "22j6-0.83",
        size: 0x10000,
        crc32: 0x744A_26E3,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "22j7-0.82",
        size: 0x10000,
        crc32: 0x2FA1_DE21,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static SPDODGEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "22a-04.139",
            size: 0x10000,
            crc32: 0x6607_1FDA,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: SPDODGEB_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x04000,
        fill_byte: 0xFF,
        entries: SPDODGEB_MCU_ENTRIES,
    },
    RomRegionDesc {
        name: "text",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "22a-4.121",
                size: 0x20000,
                crc32: 0xACC2_6051,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "22a-3.107",
                size: 0x20000,
                crc32: 0x10BB_800D,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "22a-1.2",
                size: 0x20000,
                crc32: 0x3BD1_C3EC,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "22a-2.35",
                size: 0x20000,
                crc32: 0x409E_1BE1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SPDODGEB_ADPCM_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mb7132e.158",
                size: 0x0400,
                crc32: 0x7E62_3722,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mb7122e.159",
                size: 0x0400,
                crc32: 0x6970_6E8D,
                offset: 0x0400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static NKDODGE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "22j4-0.139",
            size: 0x10000,
            crc32: 0xAA67_4FD8,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: SPDODGEB_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x04000,
        fill_byte: 0xFF,
        entries: SPDODGEB_MCU_ENTRIES,
    },
    RomRegionDesc {
        name: "text",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "tj22j4-0.121",
                size: 0x20000,
                crc32: 0xD292_2B3F,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tj22j3-0.107",
                size: 0x20000,
                crc32: 0x79CD_1315,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "tj22j1-0.2",
                size: 0x20000,
                crc32: 0x9ED2_7A8D,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tj22j2-0.35",
                size: 0x20000,
                crc32: 0x7689_34F9,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SPDODGEB_ADPCM_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "22j8-0.158",
                size: 0x0400,
                crc32: 0xC368_440F,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "22j9-0.159",
                size: 0x0400,
                crc32: 0x6059_F401,
                offset: 0x0400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static NKDODGEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "12.bin",
            size: 0x10000,
            crc32: 0xAA67_4FD8,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: SPDODGEB_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x04000,
        fill_byte: 0xFF,
        entries: &[RomEntry {
            name: "hd63701y0p.n12",
            size: 0x4000,
            crc32: 0x7162_A97B,
            offset: 0x0000,
            flags: RomFlags::BAD_DUMP,
        }],
    },
    RomRegionDesc {
        name: "text",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "10.bin",
                size: 0x10000,
                crc32: 0x4423_26FD,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11.bin",
                size: 0x10000,
                crc32: 0x2140_B070,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.bin",
                size: 0x10000,
                crc32: 0x1866_0AC1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.bin",
                size: 0x10000,
                crc32: 0x5CAA_E3C9,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.bin",
                size: 0x10000,
                crc32: 0x1271_583E,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "1.bin",
                size: 0x10000,
                crc32: 0x5AE6_CCCF,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.bin",
                size: 0x10000,
                crc32: 0xF502_2822,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.bin",
                size: 0x10000,
                crc32: 0x05A7_1179,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "adpcm",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: SPDODGEB_ADPCM_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "27s191.bin",
                size: 0x0800,
                crc32: 0x317E_42EA,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "82s137.bin",
                size: 0x0400,
                crc32: 0x6059_F401,
                offset: 0x0400,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// ROM set descriptor for `spdodgeb`.
pub static ROM_SPDODGEB: RomSetDesc = RomSetDesc {
    shortname: "spdodgeb",
    parent: None,
    bios: None,
    description: "Super Dodge Ball (US)",
    year: "1987",
    manufacturer: "Technos Japan",
    driver_id: "technos_spdodgeb",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPDODGEB_REGIONS,
};

/// ROM set descriptor for `nkdodge`.
pub static ROM_NKDODGE: RomSetDesc = RomSetDesc {
    shortname: "nkdodge",
    parent: Some("spdodgeb"),
    bios: None,
    description: "Nekketsu Koukou Dodgeball Bu (Japan)",
    year: "1987",
    manufacturer: "Technos Japan",
    driver_id: "technos_spdodgeb",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NKDODGE_REGIONS,
};

/// ROM set descriptor for `nkdodgeb`.
pub static ROM_NKDODGEB: RomSetDesc = RomSetDesc {
    shortname: "nkdodgeb",
    parent: Some("spdodgeb"),
    bios: None,
    description: "Nekketsu Koukou Dodgeball Bu (Japan, bootleg)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "technos_spdodgeb",
    screen: SCREEN_HORIZ_240,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NKDODGEB_REGIONS,
};

/// All 21 static ROM set manifests across the 5 mid-80s Technos 6809/6502 board families.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ROM_RENEGADE,
    &ROM_RENEGADEB,
    &ROM_KUNIOKUN,
    &ROM_KUNIOKUNB,
    &ROM_MATMANIA,
    &ROM_EXCTHOUR,
    &ROM_MANIACH,
    &ROM_MANIACH2,
    &ROM_XSLEENA,
    &ROM_XSLEENAJ,
    &ROM_SOLRWARR,
    &ROM_XSLEENAB,
    &ROM_XSLEENABA,
    &ROM_XSLEENABB,
    &ROM_VBALL,
    &ROM_VBALL2PJ,
    &ROM_VBALLB,
    &ROM_VBALL2PJB,
    &ROM_SPDODGEB,
    &ROM_NKDODGE,
    &ROM_NKDODGEB,
];
