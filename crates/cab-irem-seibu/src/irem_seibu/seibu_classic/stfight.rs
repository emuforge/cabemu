//! Seibu Kaihatsu *Empire City: 1931* / *Street Fight* (1986) and *Cross Shooter* (2 PCB Stack,
//! 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), with PAL16R4 opcode/operand decryption on
//!   *Empire City: 1931* and *Street Fight* (unencrypted on `empcityubl` and `cshootert`)
//! - Sound CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`) with 120 Hz periodic IM1 IRQ
//! - Protection / Coin / ADPCM MCU: Motorola MC68705P5 @ 3.000 MHz (`750 kHz` E-clock)
//! - Sound chips: 2x Yamaha YM2203 (OPN) @ 1.500 MHz (`12 MHz / 8`, prescaler `$2F` on
//!   *Empire City* / *Street Fight*) + OKI MSM5205 @ 384 kHz (`/48` = 8.000 kHz, 4-bit ADPCM)
//! - Video: 256x224 visible (`256x256` total, 60 Hz):
//!   - *Empire City* / *Street Fight* (`ROT0`, S-0086-002A-A0): ROM-backed BG and FG 16x16
//!     scrolling tilemaps, 16x16 sprites with low/high priority split, 8x8 2bpp text overlay,
//!     4x CLUT PROMs, and 256-entry `xBRG_444` split-byte palette RAM.
//!   - *Cross Shooter* (`cshootert`, `ROT270`, S-0087-807): Air Raid custom video board sharing
//!     [`AirraidVideo`] with `xBRG_444` palette format.
//!
//! Hardware architecture and ROM manifests derived from audited MAME `mame0289`
//! (`src/mame/seibu/stfight.cpp`, `src/mame/seibu/stfight_dev.cpp`,
//! `src/mame/seibu/stfight_dev.h` [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, MSM5205, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::airraid::AirraidVideo;
use super::common::{decode_gfx_layout, rg_b_444_to_rgba};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "seibu_stfight";

/// Static driver factory for *Empire City: 1931* / *Street Fight* / *Cross Shooter (2 PCB)*.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Empire City / Street Fight (Dual Z80 + M68705)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: usize = 16;
const TOTAL_SCANLINES: u32 = 256;
const REFRESH_HZ: f64 = 60.0;

const Z80_CLOCK_HZ: u32 = 3_000_000;
const MCU_E_CLOCK_HZ: u32 = 750_000; // 3 MHz / 4
const YM_CLOCK_HZ: u32 = 1_500_000; // 12 MHz / 8
const MSM_VCK_HZ: f64 = 384_000.0 / 48.0; // 8000 Hz

const SCREEN_SPEC_H: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_SPEC_V: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const NO_DUMP_OPT: RomFlags = RomFlags::NO_DUMP.with(RomFlags::OPTIONAL);
const NO_DUMP_OPT_SKIP1: RomFlags =
    RomFlags::NO_DUMP.with(RomFlags::OPTIONAL).with(RomFlags::SKIP_1);

// --- Shared Street Fight / Empire City ROM tables ---

const SF_AUDIO_EC04: &[RomEntry] = &[RomEntry {
    name: "ec_04.rom",
    size: 0x8000,
    crc32: 0xAA3E_7D1E,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SF_AUDIO_SF03: &[RomEntry] = &[RomEntry {
    name: "sf03.bin",
    size: 0x8000,
    crc32: 0x6A8C_B7A6,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SF_TX_17_2N: &[RomEntry] = &[RomEntry {
    name: "17.2n",
    size: 0x2000,
    crc32: 0x1B37_06B5,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SF_FG_GFX: &[RomEntry] = &[
    RomEntry {
        name: "7.4c",
        size: 0x8000,
        crc32: 0x2C6C_AA5F,
        offset: 0x1_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.5c",
        size: 0x8000,
        crc32: 0xE11D_ED31,
        offset: 0x1_8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.2c",
        size: 0x8000,
        crc32: 0x0C09_9A31,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.3c",
        size: 0x8000,
        crc32: 0x3CC7_7C31,
        offset: 0x0_8000,
        flags: RomFlags::NONE,
    },
];

const SF_BG_GFX: &[RomEntry] = &[
    RomEntry {
        name: "13.4c",
        size: 0x8000,
        crc32: 0x0AE4_8DD3,
        offset: 0x1_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.5j",
        size: 0x8000,
        crc32: 0xDEBF_5D76,
        offset: 0x1_8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.2j",
        size: 0x8000,
        crc32: 0x8261_ECFE,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.3j",
        size: 0x8000,
        crc32: 0x7113_7301,
        offset: 0x0_8000,
        flags: RomFlags::NONE,
    },
];

const SF_SPR_GFX: &[RomEntry] = &[
    RomEntry {
        name: "20.8w",
        size: 0x8000,
        crc32: 0x8299_F247,
        offset: 0x1_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "21.9w",
        size: 0x8000,
        crc32: 0xB57D_C037,
        offset: 0x1_8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "18.6w",
        size: 0x8000,
        crc32: 0x68AC_D627,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.7w",
        size: 0x8000,
        crc32: 0x5170_A057,
        offset: 0x0_8000,
        flags: RomFlags::NONE,
    },
];

const SF_FG_MAP: &[RomEntry] = &[
    RomEntry {
        name: "9.7c",
        size: 0x8000,
        crc32: 0x8CEA_F4FE,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.8c",
        size: 0x8000,
        crc32: 0x5A1A_227A,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

const SF_BG_MAP: &[RomEntry] = &[
    RomEntry {
        name: "15.7j",
        size: 0x8000,
        crc32: 0x27A3_10BC,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.8j",
        size: 0x8000,
        crc32: 0x3D19_CE18,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

const SF_TX_CLUT: &[RomEntry] = &[RomEntry {
    name: "82s129.006",
    size: 0x0100,
    crc32: 0xF942_4B5B,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

// Split nibble PROMs: high nibble at 0x0000..0x0100, low nibble at 0x0100..0x0200.
const SF_FG_CLUT: &[RomEntry] = &[
    RomEntry {
        name: "82s129.002",
        size: 0x0100,
        crc32: 0xC883_D49B,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.003",
        size: 0x0100,
        crc32: 0xAF81_882A,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];

const SF_BG_CLUT: &[RomEntry] = &[
    RomEntry {
        name: "82s129.004",
        size: 0x0100,
        crc32: 0x1831_CE7C,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.005",
        size: 0x0100,
        crc32: 0x96CB_6293,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];

const SF_SPR_CLUT: &[RomEntry] = &[
    RomEntry {
        name: "82s129.052",
        size: 0x0100,
        crc32: 0x3D91_5FFC,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.066",
        size: 0x0100,
        crc32: 0x51E8_832F,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];

const SF_ADPCM: &[RomEntry] = &[RomEntry {
    name: "5j",
    size: 0x8000,
    crc32: 0x1B8D_0C07,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SF_TIMING_PROM: &[RomEntry] = &[RomEntry {
    name: "82s129.015",
    size: 0x0100,
    crc32: 0x0EAF_5158,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

const SF_MCU_EMPCITYU: &[RomEntry] = &[RomEntry {
    name: "empcityu_68705.3j",
    size: 0x0800,
    crc32: 0x182F_7616,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const SF_MCU_STFIGHT: &[RomEntry] = &[RomEntry {
    name: "_68705.3j",
    size: 0x0800,
    crc32: 0xF4CC_50D6,
    offset: 0x0000,
    flags: RomFlags::BAD_DUMP,
}];

macro_rules! stfight_regions {
    ($name:ident, $main:expr, $audio:expr, $mcu:expr, $tx:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x2_0000,
                fill_byte: 0x00,
                entries: $main,
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x1_0000,
                fill_byte: 0x00,
                entries: $audio,
            },
            RomRegionDesc { name: "mcu", total_size: 0x0800, fill_byte: 0x00, entries: $mcu },
            RomRegionDesc {
                name: "stfight_vid:tx_gfx",
                total_size: 0x2000,
                fill_byte: 0x00,
                entries: $tx,
            },
            RomRegionDesc {
                name: "stfight_vid:fg_gfx",
                total_size: 0x2_0000,
                fill_byte: 0x00,
                entries: SF_FG_GFX,
            },
            RomRegionDesc {
                name: "stfight_vid:bg_gfx",
                total_size: 0x2_0000,
                fill_byte: 0x00,
                entries: SF_BG_GFX,
            },
            RomRegionDesc {
                name: "stfight_vid:spr_gfx",
                total_size: 0x2_0000,
                fill_byte: 0x00,
                entries: SF_SPR_GFX,
            },
            RomRegionDesc {
                name: "stfight_vid:fg_map",
                total_size: 0x1_0000,
                fill_byte: 0x00,
                entries: SF_FG_MAP,
            },
            RomRegionDesc {
                name: "stfight_vid:bg_map",
                total_size: 0x1_0000,
                fill_byte: 0x00,
                entries: SF_BG_MAP,
            },
            RomRegionDesc {
                name: "stfight_vid:tx_clut",
                total_size: 0x0100,
                fill_byte: 0x00,
                entries: SF_TX_CLUT,
            },
            RomRegionDesc {
                name: "stfight_vid:fg_clut",
                total_size: 0x0200,
                fill_byte: 0x00,
                entries: SF_FG_CLUT,
            },
            RomRegionDesc {
                name: "stfight_vid:bg_clut",
                total_size: 0x0200,
                fill_byte: 0x00,
                entries: SF_BG_CLUT,
            },
            RomRegionDesc {
                name: "stfight_vid:spr_clut",
                total_size: 0x0200,
                fill_byte: 0x00,
                entries: SF_SPR_CLUT,
            },
            RomRegionDesc {
                name: "proms",
                total_size: 0x0100,
                fill_byte: 0x00,
                entries: SF_TIMING_PROM,
            },
            RomRegionDesc { name: "adpcm", total_size: 0x8000, fill_byte: 0x00, entries: SF_ADPCM },
        ];
    };
}

stfight_regions!(
    EMPCITY_REGIONS,
    &[
        RomEntry {
            name: "ec_01.rom",
            size: 0x8000,
            crc32: 0xFE01_D9B1,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "ec_02.rom",
            size: 0x8000,
            crc32: 0xB3CF_1EF7,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    SF_AUDIO_EC04,
    SF_MCU_EMPCITYU,
    SF_TX_17_2N
);

stfight_regions!(
    EMPCITYU_REGIONS,
    &[
        RomEntry {
            name: "cpu.4u",
            size: 0x8000,
            crc32: 0xE2C4_0EA3,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "cpu.2u",
            size: 0x8000,
            crc32: 0x96EE_8B81,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    SF_AUDIO_EC04,
    SF_MCU_EMPCITYU,
    &[RomEntry {
        name: "vid.2p",
        size: 0x2000,
        crc32: 0x1559_3793,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }]
);

stfight_regions!(
    EMPCITYJ_REGIONS,
    &[
        RomEntry {
            name: "1.bin",
            size: 0x8000,
            crc32: 0x8162_331C,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "2.bin",
            size: 0x8000,
            crc32: 0x960E_DEA6,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    SF_AUDIO_EC04,
    &[RomEntry {
        name: "empcityj_68705.3j",
        size: 0x0800,
        crc32: 0x19BD_B0A9,
        offset: 0x0000,
        flags: RomFlags::BAD_DUMP,
    }],
    SF_TX_17_2N
);

stfight_regions!(
    EMPCITYI_REGIONS,
    &[
        RomEntry {
            name: "1.bin",
            size: 0x8000,
            crc32: 0x3237_8E47,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "2.bin",
            size: 0x8000,
            crc32: 0xD200_10C6,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    SF_AUDIO_SF03,
    &[RomEntry {
        name: "empcityi_68705.3j",
        size: 0x0800,
        crc32: 0xB181_7D44,
        offset: 0x0000,
        flags: RomFlags::BAD_DUMP,
    }],
    SF_TX_17_2N
);

stfight_regions!(
    EMPCITYFR_REGIONS,
    &[
        RomEntry {
            name: "pr.4t",
            size: 0x8000,
            crc32: 0xAA1F_84AC,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "pr.2t",
            size: 0x8000,
            crc32: 0xAF38_1247,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    &[RomEntry {
        name: "092-5c",
        size: 0x8000,
        crc32: 0x6A8C_B7A6,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }],
    &[RomEntry {
        name: "empcityfr_68705.3j",
        size: 0x0800,
        crc32: 0xD66A_C61F,
        offset: 0x0000,
        flags: RomFlags::BAD_DUMP,
    }],
    SF_TX_17_2N
);

stfight_regions!(
    EMPCITYUBL_REGIONS,
    &[
        RomEntry {
            name: "1.4u",
            size: 0x8000,
            crc32: 0x5710_9A70,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "2.2u",
            size: 0x8000,
            crc32: 0xCEC3_BEB8,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    &[RomEntry {
        name: "4.5c",
        size: 0x8000,
        crc32: 0x6A8C_B7A6,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }],
    SF_MCU_EMPCITYU,
    &[RomEntry {
        name: "21.2p",
        size: 0x2000,
        crc32: 0x1D13_0987,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }]
);

stfight_regions!(
    STFIGHT_REGIONS,
    &[
        RomEntry {
            name: "a-1.4q",
            size: 0x8000,
            crc32: 0xFF83_F316,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "sf02.bin",
            size: 0x8000,
            crc32: 0xE626_CE9E,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    SF_AUDIO_SF03,
    SF_MCU_STFIGHT,
    SF_TX_17_2N
);

stfight_regions!(
    STFIGHTA_REGIONS,
    &[
        RomEntry {
            name: "sfight2.bin",
            size: 0x8000,
            crc32: 0x8FB4_DFC9,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "sfight1.bin",
            size: 0x8000,
            crc32: 0x983C_E746,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    SF_AUDIO_SF03,
    SF_MCU_STFIGHT,
    SF_TX_17_2N
);

stfight_regions!(
    STFIGHTGB_REGIONS,
    &[
        RomEntry {
            name: "1.4t",
            size: 0x8000,
            crc32: 0x0CE5_CA11,
            offset: 0x0_0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "2.2t",
            size: 0x8000,
            crc32: 0x936B_A873,
            offset: 0x1_0000,
            flags: RomFlags::NONE,
        },
    ],
    &[RomEntry {
        name: "c5",
        size: 0x8000,
        crc32: 0x6A8C_B7A6,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }],
    &[RomEntry {
        name: "stfightgb_68705.3j",
        size: 0x0800,
        crc32: 0x3B1B_2660,
        offset: 0x0000,
        flags: RomFlags::BAD_DUMP,
    }],
    SF_TX_17_2N
);

static CSHOOTERT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "r1.4u",
                size: 0x8000,
                crc32: 0xFBE8_C518,
                offset: 0x0_0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "r2.2u",
                size: 0x1_0000,
                crc32: 0x5DDF_9F4E,
                offset: 0x1_0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "r4.5c",
            size: 0x8000,
            crc32: 0x84FE_D017,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "crshooter.3j",
            size: 0x0800,
            crc32: 0xAAE6_1CE7,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0220,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "82s129.9s",
                size: 0x0100,
                crc32: 0xCF14_BA30,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s129.4e",
                size: 0x0100,
                crc32: 0x0EAF_5158,
                offset: 0x0100,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s123.7a",
                size: 0x0020,
                crc32: 0x93E2_D292,
                offset: 0x0200,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "r3.11a",
            size: 0x2000,
            crc32: 0x67B5_0A47,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "63s281.16a",
            size: 0x0100,
            crc32: 0x0B8B_914B,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:bg_map",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bg_layouts_even",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0000,
                flags: NO_DUMP_OPT_SKIP1,
            },
            RomEntry {
                name: "bg_layouts_odd",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0001,
                flags: NO_DUMP_OPT_SKIP1,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:bg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bg_tiles_even",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0000,
                flags: NO_DUMP_OPT_SKIP1,
            },
            RomEntry {
                name: "bg_tiles_odd",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0001,
                flags: NO_DUMP_OPT_SKIP1,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:bg_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: &[RomEntry {
            name: "bg_clut",
            size: 0x0100,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:fg_map",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "fg_layouts_even",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0000,
                flags: NO_DUMP_OPT_SKIP1,
            },
            RomEntry {
                name: "fg_layouts_odd",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0001,
                flags: NO_DUMP_OPT_SKIP1,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:fg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "fg_tiles_even",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0000,
                flags: NO_DUMP_OPT_SKIP1,
            },
            RomEntry {
                name: "fg_tiles_odd",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0001,
                flags: NO_DUMP_OPT_SKIP1,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:fg_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: &[RomEntry {
            name: "fg_clut",
            size: 0x0100,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:spr_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sprite_tiles_even",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0000,
                flags: NO_DUMP_OPT_SKIP1,
            },
            RomEntry {
                name: "sprite_tiles_odd",
                size: 0x2_0000,
                crc32: 0,
                offset: 0x0001,
                flags: NO_DUMP_OPT_SKIP1,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:spr_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: &[RomEntry {
            name: "spr_clut",
            size: 0x0100,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
];

static ROM_EMPCITY: RomSetDesc = RomSetDesc {
    shortname: "empcity",
    parent: None,
    bios: None,
    description: "Empire City: 1931 (bootleg?)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EMPCITY_REGIONS,
};

static ROM_EMPCITYU: RomSetDesc = RomSetDesc {
    shortname: "empcityu",
    parent: Some("empcity"),
    bios: None,
    description: "Empire City: 1931 (US)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Taito / Romstar license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EMPCITYU_REGIONS,
};

static ROM_EMPCITYJ: RomSetDesc = RomSetDesc {
    shortname: "empcityj",
    parent: Some("empcity"),
    bios: None,
    description: "Empire City: 1931 (Japan)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EMPCITYJ_REGIONS,
};

static ROM_EMPCITYI: RomSetDesc = RomSetDesc {
    shortname: "empcityi",
    parent: Some("empcity"),
    bios: None,
    description: "Empire City: 1931 (Italy)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Eurobed license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EMPCITYI_REGIONS,
};

static ROM_EMPCITYFR: RomSetDesc = RomSetDesc {
    shortname: "empcityfr",
    parent: Some("empcity"),
    bios: None,
    description: "Empire City: 1931 (France)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Norad license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EMPCITYFR_REGIONS,
};

static ROM_EMPCITYUBL: RomSetDesc = RomSetDesc {
    shortname: "empcityubl",
    parent: Some("empcity"),
    bios: None,
    description: "Empire City: 1931 (US, bootleg)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EMPCITYUBL_REGIONS,
};

static ROM_STFIGHT: RomSetDesc = RomSetDesc {
    shortname: "stfight",
    parent: Some("empcity"),
    bios: None,
    description: "Street Fight (Germany)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Tuning license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STFIGHT_REGIONS,
};

static ROM_STFIGHTA: RomSetDesc = RomSetDesc {
    shortname: "stfighta",
    parent: Some("empcity"),
    bios: None,
    description: "Street Fight (bootleg?)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STFIGHTA_REGIONS,
};

static ROM_STFIGHTGB: RomSetDesc = RomSetDesc {
    shortname: "stfightgb",
    parent: Some("empcity"),
    bios: None,
    description: "Street Fight (Germany - Benelux)",
    year: "1986",
    manufacturer: "Seibu Kaihatsu (Tuning license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_H,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STFIGHTGB_REGIONS,
};

static ROM_CSHOOTERT: RomSetDesc = RomSetDesc {
    shortname: "cshootert",
    parent: Some("airraid"),
    bios: None,
    description: "Cross Shooter (2 PCB Stack)",
    year: "1987",
    manufacturer: "Seibu Kaihatsu (Taito license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC_V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CSHOOTERT_REGIONS,
};

/// All static ROM set manifests supported by the *Empire City* / *Street Fight* driver.
pub const ROM_SETS: &[&RomSetDesc] = &[
    &ROM_EMPCITY,
    &ROM_EMPCITYU,
    &ROM_EMPCITYJ,
    &ROM_EMPCITYI,
    &ROM_EMPCITYFR,
    &ROM_EMPCITYUBL,
    &ROM_STFIGHT,
    &ROM_STFIGHTA,
    &ROM_STFIGHTGB,
    &ROM_CSHOOTERT,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    StfightEncrypted,
    EmpcityBootleg,
    CshooterDualPcb,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "empcityubl" => Self::EmpcityBootleg,
            "cshootert" => Self::CshooterDualPcb,
            _ => Self::StfightEncrypted,
        }
    }

    const fn uses_ym_hack(self) -> bool {
        !matches!(self, Self::CshooterDualPcb)
    }
}

fn decrypt_stfight_main(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let len = raw.len().min(0x8000);
    let mut opcodes = vec![0u8; len];
    let mut data = vec![0u8; len];
    for a in 0..len {
        let src = u32::from(raw[a]);
        let addr = a as u32;
        let op = (src & 0xA6)
            | ((((src << 2) ^ src) << 3) & 0x40)
            | ((!((src ^ (addr >> 1)) >> 2)) & 0x10)
            | ((!(((src << 1) ^ addr) << 2)) & 0x08)
            | (((src ^ (src >> 3)) >> 1) & 0x01);
        let dat = (src & 0xA6)
            | ((!((src ^ (src << 1)) << 5)) & 0x40)
            | (((src ^ (addr << 3)) << 1) & 0x10)
            | (((src ^ addr) >> 1) & 0x08)
            | ((!((src >> 6) ^ addr)) & 0x01);
        opcodes[a] = op as u8;
        data[a] = dat as u8;
    }
    (opcodes, data)
}

fn combine_nibble_clut(raw: &[u8]) -> [u8; 0x100] {
    let mut out = [0u8; 0x100];
    for (i, dst) in out.iter_mut().enumerate() {
        let hi = raw.get(i).copied().unwrap_or(0) & 0x0F;
        let lo = raw.get(0x100 + i).copied().unwrap_or(0) & 0x0F;
        *dst = (hi << 4) | lo;
    }
    out
}

struct StfightVideo {
    tx_tiles: Vec<u8>,
    fg_tiles: Vec<u8>,
    bg_tiles: [Vec<u8>; 2],
    spr_tiles: Vec<u8>,
    fg_map: Vec<u8>,
    bg_map: Vec<u8>,
    tx_clut: [u8; 0x100],
    fg_clut: [u8; 0x100],
    bg_clut: [u8; 0x100],
    spr_clut: [u8; 0x100],

    txram: Vec<u8>,      // 0xD000..=0xD7FF (0x800 bytes)
    vregs: [u8; 0x09],   // 0xD800..=0xD808
    sprite_ram: Vec<u8>, // 0xF000..=0xFFFF (0x1000 bytes)
    sprite_base: u16,

    pal_lo: [u8; 0x100],
    pal_hi: [u8; 0x100],
    palette: [[u8; 4]; 0x100],
    temp_spr: Vec<u16>,
}

impl StfightVideo {
    fn from_rom_set(rom_set: &LoadedRomSet) -> Result<Self, String> {
        let tx_raw = rom_set.require_region("stfight_vid:tx_gfx")?;
        let fg_raw = rom_set.require_region("stfight_vid:fg_gfx")?;
        let bg_raw = rom_set.require_region("stfight_vid:bg_gfx")?;
        let spr_raw = rom_set.require_region("stfight_vid:spr_gfx")?;
        let fg_map = rom_set.require_region("stfight_vid:fg_map")?.to_vec();
        let bg_map = rom_set.require_region("stfight_vid:bg_map")?.to_vec();
        let tx_clut_raw = rom_set.require_region("stfight_vid:tx_clut")?;
        let fg_clut_raw = rom_set.require_region("stfight_vid:fg_clut")?;
        let bg_clut_raw = rom_set.require_region("stfight_vid:bg_clut")?;
        let spr_clut_raw = rom_set.require_region("stfight_vid:spr_clut")?;

        let mut tx_clut = [0u8; 0x100];
        let n = tx_clut_raw.len().min(0x100);
        tx_clut[..n].copy_from_slice(&tx_clut_raw[..n]);

        let tx_tiles = decode_gfx_layout(
            tx_raw,
            8,
            8,
            512,
            &[4, 0],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        let fg_x = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
        let tile_y = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
        let plane_hi = 64 * 1024 * 8;
        let fg_tiles = decode_gfx_layout(
            fg_raw,
            16,
            16,
            1024,
            &[plane_hi, plane_hi + 4, 0, 4],
            &fg_x,
            &tile_y,
            512,
        );
        let spr_tiles = decode_gfx_layout(
            spr_raw,
            16,
            16,
            1024,
            &[plane_hi, plane_hi + 4, 0, 4],
            &fg_x,
            &tile_y,
            512,
        );

        let bg_x = [0, 1, 2, 3, 8, 9, 10, 11, 512, 513, 514, 515, 520, 521, 522, 523];
        let bg_tiles_0 = decode_gfx_layout(
            bg_raw,
            16,
            16,
            512,
            &[plane_hi + 4, plane_hi, 4, 0],
            &bg_x,
            &tile_y,
            1024,
        );
        let bg_slice_1 = if bg_raw.len() > 0x20 { &bg_raw[0x20..] } else { bg_raw };
        let bg_tiles_1 = decode_gfx_layout(
            bg_slice_1,
            16,
            16,
            512,
            &[plane_hi + 4, plane_hi, 4, 0],
            &bg_x,
            &tile_y,
            1024,
        );

        Ok(Self {
            tx_tiles,
            fg_tiles,
            bg_tiles: [bg_tiles_0, bg_tiles_1],
            spr_tiles,
            fg_map,
            bg_map,
            tx_clut,
            fg_clut: combine_nibble_clut(fg_clut_raw),
            bg_clut: combine_nibble_clut(bg_clut_raw),
            spr_clut: combine_nibble_clut(spr_clut_raw),
            txram: vec![0; 0x800],
            vregs: [0; 9],
            sprite_ram: vec![0; 0x1000],
            sprite_base: 0,
            pal_lo: [0; 0x100],
            pal_hi: [0; 0x100],
            palette: [[0, 0, 0, 0xFF]; 0x100],
            temp_spr: vec![0xFFFF; (SCREEN_W * SCREEN_H) as usize],
        })
    }

    fn reset(&mut self) {
        self.txram.fill(0);
        self.vregs.fill(0);
        self.sprite_ram.fill(0);
        self.sprite_base = 0;
        self.pal_lo.fill(0);
        self.pal_hi.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
    }

    fn write_pal_lo(&mut self, idx: usize, val: u8) {
        let i = idx & 0xFF;
        self.pal_lo[i] = val;
        self.palette[i] = rg_b_444_to_rgba(self.pal_lo[i], self.pal_hi[i]);
    }

    fn write_pal_hi(&mut self, idx: usize, val: u8) {
        let i = idx & 0xFF;
        self.pal_hi[i] = val;
        self.palette[i] = rg_b_444_to_rgba(self.pal_lo[i], self.pal_hi[i]);
    }

    fn rebuild_palette(&mut self) {
        for i in 0..0x100 {
            self.palette[i] = rg_b_444_to_rgba(self.pal_lo[i], self.pal_hi[i]);
        }
    }

    #[inline]
    fn fg_scan(col: usize, row: usize) -> usize {
        (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x70) << 4) + ((row & 0xF0) << 7)
    }

    #[inline]
    fn bg_scan(col: usize, row: usize) -> usize {
        ((col & 0x0E) >> 1)
            + ((row & 0x0F) << 3)
            + ((col & 0x70) << 3)
            + ((row & 0x80) << 3)
            + ((row & 0x10) << 7)
            + ((col & 0x01) << 12)
            + ((row & 0x60) << 8)
    }

    fn prepare_sprites(&mut self) {
        self.temp_spr.fill(0xFFFF);
        let fb_w = SCREEN_W as i32;
        let fb_h = SCREEN_H as i32;
        let mut offs = 4096 - 32;
        loop {
            let attr = self.sprite_ram[offs + 1];
            let sy_raw = self.sprite_ram[offs + 2];
            if sy_raw > 0 {
                let mut sx = i32::from(self.sprite_ram[offs + 3]);
                if sx >= 0xF0 && (attr & 0x80) != 0 {
                    sx -= 0x100;
                }
                let sy = i32::from(sy_raw) - VIS_Y0 as i32;
                let flip_x = (attr & 0x10) != 0;
                let color = u16::from((attr & 0x0F) | ((attr & 0x20) >> 1));
                let code =
                    (usize::from(self.sprite_base) + usize::from(self.sprite_ram[offs])) % 1024;
                let src_base = code * 256;
                for py in 0..16usize {
                    let dy = sy + py as i32;
                    if dy < 0 || dy >= fb_h {
                        continue;
                    }
                    let dst_row = (dy as usize) * (SCREEN_W as usize);
                    let src_row = src_base + py * 16;
                    for px in 0..16usize {
                        let dx = sx + px as i32;
                        if dx < 0 || dx >= fb_w {
                            continue;
                        }
                        let tx = if flip_x { 15 - px } else { px };
                        let pen = self.spr_tiles[src_row + tx];
                        if pen != 0x0F {
                            self.temp_spr[dst_row + dx as usize] = (color << 4) | u16::from(pen);
                        }
                    }
                }
            }
            if offs < 32 {
                break;
            }
            offs -= 32;
        }
    }

    fn mix_sprites(&self, fb: &mut Framebuffer, want_pri_bit: u16) {
        let rgba = fb.rgba_mut();
        for (i, &val) in self.temp_spr.iter().enumerate() {
            if val == 0xFFFF || (val & 0x100) != want_pri_bit {
                continue;
            }
            if (val & 0x0F) != 0x0F {
                let real = self.spr_clut[(val & 0xFF) as usize];
                let cidx = (usize::from(real & 0x3F) + 0x80) & 0xFF;
                let off = i * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[cidx]);
            }
        }
    }

    fn render(&mut self, fb: &mut Framebuffer) {
        let fb_w = SCREEN_W as usize;
        let fb_h = SCREEN_H as usize;
        fb.clear(self.palette[0]);

        let ctrl = self.vregs[7];
        let spr_en = (ctrl & 0x40) != 0;
        if spr_en {
            self.prepare_sprites();
        }

        // Layer 1: BG tilemap (enabled when ctrl & 0x20 != 0).
        if (ctrl & 0x20) != 0 && self.bg_map.len() >= 0x1_0000 {
            let scroll_x = usize::from(u16::from(self.vregs[4]) | (u16::from(self.vregs[5]) << 8));
            let scroll_y = usize::from(u16::from(self.vregs[6]) | (u16::from(self.vregs[8]) << 8));
            let rgba = fb.rgba_mut();
            for sy in 0..fb_h {
                let wy = (sy + VIS_Y0 + scroll_y) & 0x0FFF;
                let row = wy >> 4;
                let py = wy & 0x0F;
                let dst_row = sy * fb_w;
                for sx in 0..fb_w {
                    let wx = (sx + scroll_x) & 0x07FF;
                    let col = wx >> 4;
                    let px = wx & 0x0F;
                    let tidx = Self::bg_scan(col, row) & 0x7FFF;
                    let attr = self.bg_map[0x8000 + tidx];
                    let bank = usize::from((attr & 0x20) >> 5);
                    let code =
                        ((usize::from(attr & 0x80) << 1) + usize::from(self.bg_map[tidx])) % 512;
                    let color = usize::from(attr & 7);
                    let pen = self.bg_tiles[bank][code * 256 + py * 16 + px];
                    if pen != 0x0F {
                        let real = self.bg_clut[(color << 4) | usize::from(pen)];
                        let cidx = usize::from(real & 0x3F);
                        let off = (dst_row + sx) * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette[cidx]);
                    }
                }
            }
        }

        // Low-priority sprites (pri bit 0x100 == 0x100).
        if spr_en {
            self.mix_sprites(fb, 0x100);
        }

        // Layer 2: FG tilemap (enabled when ctrl & 0x10 != 0).
        if (ctrl & 0x10) != 0 && self.fg_map.len() >= 0x1_0000 {
            let scroll_x = usize::from(u16::from(self.vregs[0]) | (u16::from(self.vregs[1]) << 8));
            let scroll_y = usize::from(u16::from(self.vregs[2]) | (u16::from(self.vregs[3]) << 8));
            let rgba = fb.rgba_mut();
            for sy in 0..fb_h {
                let wy = (sy + VIS_Y0 + scroll_y) & 0x0FFF;
                let row = wy >> 4;
                let py = wy & 0x0F;
                let dst_row = sy * fb_w;
                for sx in 0..fb_w {
                    let wx = (sx + scroll_x) & 0x07FF;
                    let col = wx >> 4;
                    let px = wx & 0x0F;
                    let tidx = Self::fg_scan(col, row) & 0x7FFF;
                    let attr = self.fg_map[0x8000 + tidx];
                    let tile_base =
                        (usize::from(attr & 0x80) << 2) | (usize::from(attr & 0x20) << 3);
                    let code = (tile_base + usize::from(self.fg_map[tidx])) % 1024;
                    let color = usize::from(attr & 7);
                    let pen = self.fg_tiles[code * 256 + py * 16 + px];
                    if pen != 0x0F {
                        let real = self.fg_clut[(color << 4) | usize::from(pen)];
                        let cidx = (usize::from(real & 0x3F) + 0x40) & 0xFF;
                        let off = (dst_row + sx) * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette[cidx]);
                    }
                }
            }
        }

        // High-priority sprites (pri bit 0x100 == 0x000).
        if spr_en {
            self.mix_sprites(fb, 0x000);
        }

        // Layer 3: Text overlay (enabled when ctrl & 0x80 != 0).
        if (ctrl & 0x80) != 0 {
            let rgba = fb.rgba_mut();
            for row in 0..32usize {
                let sy0 = (row * 8) as i32 - VIS_Y0 as i32;
                if sy0 + 8 <= 0 || sy0 >= fb_h as i32 {
                    continue;
                }
                for col in 0..32usize {
                    let tidx = row * 32 + col;
                    let attr = self.txram[tidx + 0x400];
                    let code =
                        (usize::from(self.txram[tidx]) + (usize::from(attr & 0x80) << 1)) % 512;
                    let color = usize::from(attr & 0x0F);
                    let flip_x = (attr & 0x20) != 0;
                    let flip_y = (attr & 0x40) != 0;
                    let src_base = code * 64;
                    let sx0 = col * 8;
                    for py in 0..8usize {
                        let dy = sy0 + py as i32;
                        if dy < 0 || dy >= fb_h as i32 {
                            continue;
                        }
                        let ty = if flip_y { 7 - py } else { py };
                        let dst_row = (dy as usize) * fb_w;
                        let src_row = src_base + ty * 8;
                        for px in 0..8usize {
                            let dx = sx0 + px;
                            if dx >= fb_w {
                                continue;
                            }
                            let tx = if flip_x { 7 - px } else { px };
                            let pen = self.tx_tiles[src_row + tx] & 3;
                            let real = self.tx_clut[(color << 2) | usize::from(pen)];
                            if (real & 0x0F) != 0x0F {
                                let cidx = (usize::from(real & 0x3F) + 0xC0) & 0xFF;
                                let off = (dst_row + dx) * 4;
                                rgba[off..off + 4].copy_from_slice(&self.palette[cidx]);
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Stateful for StfightVideo {
    fn state(&mut self, io: &mut StateIo) {
        self.txram.state(io);
        self.vregs.state(io);
        self.sprite_ram.state(io);
        self.sprite_base.state(io);
        self.pal_lo.state(io);
        self.pal_hi.state(io);
        if io.loading() {
            self.rebuild_palette();
        }
    }
}

enum VideoBoard {
    Stfight(Box<StfightVideo>),
    Airraid(Box<AirraidVideo>),
}

impl VideoBoard {
    fn reset(&mut self) {
        match self {
            Self::Stfight(v) => v.reset(),
            Self::Airraid(v) => v.reset(),
        }
    }

    fn render(&mut self, fb: &mut Framebuffer) {
        match self {
            Self::Stfight(v) => v.render(fb),
            Self::Airraid(v) => v.render(fb),
        }
    }
}

impl Stateful for VideoBoard {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Stfight(v) => v.state(io),
            Self::Airraid(v) => v.state(io),
        }
    }
}

struct StfightShared {
    variant: Variant,
    main_opcodes: Vec<u8>,
    main_data: Vec<u8>,
    main_bank_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,

    main_ram: Vec<u8>, // 0xE000..=0xEFFF (4 KiB; plus 0xF000..=0xFDFF on cshootert)
    cshooter_ram: Vec<u8>, // 0xF000..=0xFDFF (0xE00 bytes on cshootert)
    audio_ram: Vec<u8>, // 0xF800..=0xFFFF (2 KiB)

    main_bank: u8,
    coin_state: u8,
    fm_data: u8,

    // MC68705P5 MCU interface state.
    cpu_to_mcu_empty: bool,
    cpu_to_mcu_data: u8,
    port_a_out: u8,
    port_c_out: u8,
    mcu_irq: bool,
    main_nmi_pending: bool,

    // MSM5205 ADPCM state.
    vck2: bool,
    adpcm_reset: bool,
    adpcm_data_offs: u16,
    msm: Msm5205,

    // YM2203 dual FM+SSG chips.
    ym0: Ym2203,
    ym1: Ym2203,

    main_irq: Option<u8>,
    audio_irq: bool,

    video: VideoBoard,
    input: FrameInput,
    cfg: DriverConfig,
}

impl StfightShared {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.cshooter_ram.fill(0);
        self.audio_ram.fill(0);
        self.main_bank = 0;
        self.coin_state = 3; // Active low coin latches
        self.fm_data = 0;
        self.cpu_to_mcu_empty = true;
        self.cpu_to_mcu_data = 0x0F;
        self.port_a_out = 0xFF;
        self.port_c_out = 0xFF;
        self.mcu_irq = false;
        self.main_nmi_pending = false;
        self.vck2 = false;
        self.adpcm_reset = true;
        self.adpcm_data_offs = 0;
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_s1_s2(true, false); // /48 = 8 kHz
        self.msm.set_reset(true);
        self.ym0.reset();
        self.ym1.reset();
        if self.variant.uses_ym_hack() {
            // MAME init_ymhack: configure FM /2, SSG /1 prescaler ($2F).
            self.ym0.write_address(0x2F);
            self.ym1.write_address(0x2F);
        }
        self.main_irq = None;
        self.audio_irq = false;
        self.video.reset();
    }

    fn read_player(&self, idx: usize) -> u8 {
        let pad = self.input.pads[idx];
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }

    fn read_start(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x10;
        }
        v
    }

    fn read_dsw0(&self) -> u8 {
        if self.variant == Variant::CshooterDualPcb {
            let mut v = if self.input.dip_b != 0 { self.input.dip_b } else { 0xFF };
            match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy => v = (v & !0x03) | 0x03,
                Difficulty::Normal => v = (v & !0x03) | 0x02,
                Difficulty::Hard => v = (v & !0x03) | 0x01,
                Difficulty::Hardest => v &= !0x03,
            }
            v
        } else {
            // Default: Coin A 1C/1C (0x07), Coin B 1C/1C (0x18), Service off (0x20),
            // Allow Continue Yes (0x00), Bullet Colour Red (0x00) -> 0x3F.
            let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { 0x3F };
            if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                v &= !0x20;
            }
            v
        }
    }

    fn read_dsw1(&self) -> u8 {
        if self.variant == Variant::CshooterDualPcb {
            // Default: 1 coin slot (0x01), Service off (0x02), Demo Sounds On (0x00),
            // Coinage 1C/1C (0x38), unused bits 6..7 high -> 0xFB.
            let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { 0xFB };
            if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                v &= !0x02;
            }
            v
        } else {
            // Default: Upright (0x01), Normal (0x04), 3 Lives (0x08), Bonus 20k/40k (0x40),
            // Demo Sounds On (0x00) -> 0x4D.
            let mut v = if self.input.dip_b != 0 { self.input.dip_b } else { 0x4D };
            match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy => v = (v & !0x06) | 0x06,
                Difficulty::Normal => v = (v & !0x06) | 0x04,
                Difficulty::Hard => v = (v & !0x06) | 0x02,
                Difficulty::Hardest => v &= !0x06,
            }
            v
        }
    }

    fn coin_mech_bits(&self) -> u8 {
        let mut v = 0x03u8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        v
    }

    fn step_adpcm_vck(&mut self) -> i16 {
        self.mcu_irq = self.vck2;
        self.vck2 = !self.vck2;

        if !self.adpcm_reset && !self.adpcm_rom.is_empty() {
            let idx = (usize::from(self.adpcm_data_offs >> 1)) % self.adpcm_rom.len();
            let mut byte = self.adpcm_rom[idx];
            if (self.adpcm_data_offs & 1) == 0 {
                byte >>= 4;
            }
            self.adpcm_data_offs = self.adpcm_data_offs.wrapping_add(1);
            self.msm.write_data(byte & 0x0F);
            self.msm.step_vck()
        } else {
            0
        }
    }
}

struct MainZ80Bus<'a>(&'a mut StfightShared);

impl Z80Bus for MainZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            self.0.main_opcodes.get(usize::from(address)).copied().unwrap_or(0xFF)
        } else {
            self.read(address, at)
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.main_data.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank = usize::from(self.0.main_bank & 3);
                let idx = bank * 0x4000 + usize::from(address - 0x8000);
                self.0.main_bank_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC0FF => {
                let off = usize::from(address - 0xC000);
                match self.0.video {
                    VideoBoard::Stfight(ref v) => v.pal_lo[off],
                    VideoBoard::Airraid(ref v) => v.pal_lo[off],
                }
            }
            0xC100..=0xC1FF => {
                let off = usize::from(address - 0xC100);
                match self.0.video {
                    VideoBoard::Stfight(ref v) => v.pal_hi[off],
                    VideoBoard::Airraid(ref v) => v.pal_hi[off],
                }
            }
            0xC200 => self.0.read_player(0),
            0xC201 => self.0.read_player(1),
            0xC202 => self.0.read_start(),
            0xC203 => self.0.read_dsw0(),
            0xC204 => self.0.read_dsw1(),
            0xC205 => self.0.coin_state,
            0xD000..=0xD7FF => {
                let off = usize::from(address - 0xD000);
                match self.0.video {
                    VideoBoard::Stfight(ref v) => v.txram[off],
                    VideoBoard::Airraid(ref v) => v.txram[off],
                }
            }
            0xD800..=0xD80F => {
                let off = usize::from(address - 0xD800);
                match self.0.video {
                    VideoBoard::Stfight(ref v) => v.vregs.get(off).copied().unwrap_or(0xFF),
                    VideoBoard::Airraid(ref v) => v.vregs[off],
                }
            }
            0xE000..=0xEFFF => self.0.main_ram[usize::from(address - 0xE000)],
            0xF000..=0xFFFF => match self.0.video {
                VideoBoard::Stfight(ref v) => v.sprite_ram[usize::from(address - 0xF000)],
                VideoBoard::Airraid(ref v) => {
                    if address >= 0xFE00 {
                        v.sprite_ram[usize::from(address - 0xFE00)]
                    } else {
                        self.0.cshooter_ram[usize::from(address - 0xF000)]
                    }
                }
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xC0FF => {
                let off = usize::from(address - 0xC000);
                match self.0.video {
                    VideoBoard::Stfight(ref mut v) => v.write_pal_lo(off, value),
                    VideoBoard::Airraid(ref mut v) => v.write_pal_lo(off, value),
                }
            }
            0xC100..=0xC1FF => {
                let off = usize::from(address - 0xC100);
                match self.0.video {
                    VideoBoard::Stfight(ref mut v) => v.write_pal_hi(off, value),
                    VideoBoard::Airraid(ref mut v) => v.write_pal_hi(off, value),
                }
            }
            0xC500 => {
                self.0.fm_data = 0x80 | value;
            }
            0xC600 => {
                self.0.cpu_to_mcu_data = value & 0x0F;
                self.0.cpu_to_mcu_empty = false;
            }
            0xC700 => {
                if (value & 1) == 0 {
                    self.0.coin_state |= 1;
                }
                if (value & 2) == 0 {
                    self.0.coin_state |= 2;
                }
            }
            0xC801 if self.0.variant == Variant::CshooterDualPcb => {
                self.0.main_bank = ((value >> 6) & 2) | ((value >> 2) & 1);
            }
            0xC804 | 0xC806 => {
                // Coin counters / misc output.
            }
            0xC807 => {
                if let VideoBoard::Stfight(ref mut v) = self.0.video {
                    v.sprite_base = (u16::from(value & 0x04) << 7) | (u16::from(value & 0x01) << 8);
                }
            }
            0xD000..=0xD7FF => {
                let off = usize::from(address - 0xD000);
                match self.0.video {
                    VideoBoard::Stfight(ref mut v) => v.txram[off] = value,
                    VideoBoard::Airraid(ref mut v) => v.txram[off] = value,
                }
            }
            0xD800..=0xD80F => {
                let off = usize::from(address - 0xD800);
                match self.0.video {
                    VideoBoard::Stfight(ref mut v) => {
                        if off < v.vregs.len() {
                            v.vregs[off] = value;
                        }
                    }
                    VideoBoard::Airraid(ref mut v) => v.vregs[off] = value,
                }
            }
            0xE000..=0xEFFF => self.0.main_ram[usize::from(address - 0xE000)] = value,
            0xF000..=0xFFFF => match self.0.video {
                VideoBoard::Stfight(ref mut v) => {
                    v.sprite_ram[usize::from(address - 0xF000)] = value;
                }
                VideoBoard::Airraid(ref mut v) => {
                    if address >= 0xFE00 {
                        v.sprite_ram[usize::from(address - 0xFE00)] = value;
                    } else {
                        self.0.cshooter_ram[usize::from(address - 0xF000)] = value;
                    }
                }
            },
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq.is_some()
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq.take().unwrap_or(0xFF)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.main_nmi_pending {
            self.0.main_nmi_pending = false;
            true
        } else {
            false
        }
    }
}

struct AudioZ80Bus<'a>(&'a mut StfightShared);

impl Z80Bus for AudioZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC001 => self.0.ym0.read_port((address & 1) as u8),
            0xC800..=0xC801 => self.0.ym1.read_port((address & 1) as u8),
            0xF000 => {
                let d = self.0.fm_data;
                self.0.fm_data &= !0x80;
                d
            }
            0xF800..=0xFFFF => self.0.audio_ram[usize::from(address - 0xF800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xC001 => self.0.ym0.write_port((address & 1) as u8, value),
            0xC800..=0xC801 => self.0.ym1.write_port((address & 1) as u8, value),
            0xF800..=0xFFFF => self.0.audio_ram[usize::from(address - 0xF800)] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.audio_irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio_irq = false;
        0xFF
    }
}

struct Mcu68705Bus<'a>(&'a mut StfightShared);

impl M6805Bus for Mcu68705Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.mcu_rom.get(usize::from(address & 0x07FF)).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::B => {
                (self.0.coin_mech_bits() << 6)
                    | if self.0.cpu_to_mcu_empty { 0x10 } else { 0x00 }
                    | (self.0.cpu_to_mcu_data & 0x0F)
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        match port {
            m6805_port::A => {
                self.0.port_a_out = value;
            }
            m6805_port::B => {
                if (value & 0x20) == 0 {
                    self.0.cpu_to_mcu_empty = true;
                }
            }
            m6805_port::C => {
                let prev = self.0.port_c_out;
                if (prev & 0x01) != 0 && (value & 0x01) == 0 {
                    self.0.coin_state &= !1;
                }
                if (prev & 0x02) != 0 && (value & 0x02) == 0 {
                    self.0.coin_state &= !2;
                }
                self.0.adpcm_reset = (value & 0x04) != 0;
                if !self.0.adpcm_reset && (prev & 0x04) != 0 {
                    self.0.adpcm_data_offs = u16::from(self.0.port_a_out) << 9;
                }
                self.0.msm.set_reset(self.0.adpcm_reset);
                if (prev & 0x08) != 0 && (value & 0x08) == 0 {
                    self.0.main_nmi_pending = true;
                }
                self.0.port_c_out = value;
            }
            _ => {}
        }
    }

    fn irq(&mut self, _at: u64) -> bool {
        self.0.mcu_irq
    }
}

/// *Empire City: 1931* / *Street Fight* / *Cross Shooter (2 PCB)* arcade board driver.
pub struct StfightBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    mcu: M6805Cpu,
    shared: StfightShared,

    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    msm_buf: Vec<i16>,
    ym_accum: f64,
    msm_accum: f64,
    audio_rem: f64,
    main_rem: f64,
    audio_cpu_rem: f64,
    mcu_rem: f64,
    audio_out: Vec<i16>,
}

impl StfightBoard {
    /// Creates a new *Empire City* / *Street Fight* / *Cross Shooter* board driver.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Variant::from_shortname(rom_set.desc.shortname);
        let main_raw = rom_set.require_region("maincpu")?;
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let mcu_rom = rom_set.require_region("mcu")?.to_vec();
        let adpcm_rom = rom_set.region("adpcm").unwrap_or(&[]).to_vec();

        let (main_opcodes, main_data) = if variant == Variant::StfightEncrypted {
            decrypt_stfight_main(main_raw)
        } else {
            let rom = main_raw[..main_raw.len().min(0x8000)].to_vec();
            (rom.clone(), rom)
        };
        let main_bank_rom = if main_raw.len() > 0x1_0000 {
            main_raw[0x1_0000..].to_vec()
        } else {
            vec![0; 0x1_0000]
        };

        let video = if variant == Variant::CshooterDualPcb {
            let mut v = AirraidVideo::from_rom_set(rom_set, "airraid_vid:")?;
            v.xbrg_palette = true;
            VideoBoard::Airraid(Box::new(v))
        } else {
            VideoBoard::Stfight(Box::new(StfightVideo::from_rom_set(rom_set)?))
        };

        let shared = StfightShared {
            variant,
            main_opcodes,
            main_data,
            main_bank_rom,
            audio_rom,
            mcu_rom,
            adpcm_rom,
            main_ram: vec![0; 0x1000],
            cshooter_ram: vec![0; 0x0E00],
            audio_ram: vec![0; 0x0800],
            main_bank: 0,
            coin_state: 3,
            fm_data: 0,
            cpu_to_mcu_empty: true,
            cpu_to_mcu_data: 0x0F,
            port_a_out: 0xFF,
            port_c_out: 0xFF,
            mcu_irq: false,
            main_nmi_pending: false,
            vck2: false,
            adpcm_reset: true,
            adpcm_data_offs: 0,
            msm: Msm5205::new(),
            ym0: Ym2203::new(),
            ym1: Ym2203::new(),
            main_irq: None,
            audio_irq: false,
            video,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            mcu: M6805Cpu::new(M6805Model::Mc68705P3),
            shared,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(2048),
            msm_buf: Vec::with_capacity(512),
            ym_accum: 0.0,
            msm_accum: 0.0,
            audio_rem: 0.0,
            main_rem: 0.0,
            audio_cpu_rem: 0.0,
            mcu_rem: 0.0,
            audio_out: Vec::new(),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for StfightBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.shared.variant {
            Variant::StfightEncrypted => {
                "Encrypted Z80 + Z80 @ 3 MHz + MC68705P5 MCU + 2x YM2203 + MSM5205".to_string()
            }
            Variant::EmpcityBootleg => {
                "Dual Z80 @ 3 MHz + MC68705P5 MCU + 2x YM2203 + MSM5205".to_string()
            }
            Variant::CshooterDualPcb => {
                "Dual Z80 @ 3 MHz + MC68705P5 MCU + 2x YM2203 + Air Raid Video PCB".to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.shared.input = *input;
        self.ym_buf.clear();
        self.msm_buf.clear();

        let speed_scale = f64::from(self.shared.cfg.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_per_line =
            (f64::from(Z80_CLOCK_HZ) * speed_scale) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));
        let audio_per_line = f64::from(Z80_CLOCK_HZ) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));
        let mcu_per_line = f64::from(MCU_E_CLOCK_HZ) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));
        let dt_line = 1.0 / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));

        for line in 0..TOTAL_SCANLINES {
            if line == 240 {
                // VBlank RST 08h (0xCF).
                self.shared.main_irq = Some(0xCF);
            } else if line == 112 {
                // Mid-frame (~1/120 s after VBlank) RST 10h (0xD7).
                self.shared.main_irq = Some(0xD7);
            }
            if line == 0 || line == 128 {
                // 120 Hz periodic sound Z80 IRQ.
                self.shared.audio_irq = true;
            }

            // Step MSM5205 VCK (which clocks the MC68705P5 /IRQ line and ADPCM samples).
            self.msm_accum += dt_line * MSM_VCK_HZ;
            let msm_steps = self.msm_accum as u32;
            self.msm_accum -= f64::from(msm_steps);
            for _ in 0..msm_steps {
                let s = self.shared.step_adpcm_vck();
                if render_audio {
                    self.msm_buf.push(s);
                }
            }

            // Step MC68705P5 MCU.
            self.mcu_rem += mcu_per_line;
            let mcu_cycles = self.mcu_rem as u64;
            self.mcu_rem -= mcu_cycles as f64;
            if mcu_cycles > 0 {
                let target = self.mcu.cycles().saturating_add(mcu_cycles);
                let mut mcu_bus = Mcu68705Bus(&mut self.shared);
                self.mcu.run(&mut mcu_bus, target);
            }

            // Step main Z80.
            self.main_rem += main_per_line;
            let main_cycles = self.main_rem as u64;
            self.main_rem -= main_cycles as f64;
            if main_cycles > 0 {
                let target = self.main_cpu.cycles().saturating_add(main_cycles);
                let mut main_bus = MainZ80Bus(&mut self.shared);
                self.main_cpu.run(&mut main_bus, target);
            }

            // Step sound Z80.
            self.audio_cpu_rem += audio_per_line;
            let audio_cycles = self.audio_cpu_rem as u64;
            self.audio_cpu_rem -= audio_cycles as f64;
            if audio_cycles > 0 {
                let target = self.audio_cpu.cycles().saturating_add(audio_cycles);
                let mut audio_bus = AudioZ80Bus(&mut self.shared);
                self.audio_cpu.run(&mut audio_bus, target);
            }

            // Step dual YM2203 chips at their native sample rate.
            let ym_rate = f64::from(YM_CLOCK_HZ) / f64::from(self.shared.ym0.clocks_per_sample());
            self.ym_accum += dt_line * ym_rate;
            let ym_steps = self.ym_accum as u32;
            self.ym_accum -= f64::from(ym_steps);
            if ym_steps > 0 {
                if render_audio {
                    for _ in 0..ym_steps {
                        let (fm, ssg) = (route(0.10, YM2203_FM), route(0.15, YM2203_SSG));
                        self.ym_buf.push(half(
                            self.shared.ym0.step_sample_mixed(fm, ssg)
                                + self.shared.ym1.step_sample_mixed(fm, ssg),
                        ));
                    }
                } else {
                    self.shared.ym0.step_timers_only(ym_steps);
                    self.shared.ym1.step_timers_only(ym_steps);
                }
            }
        }

        if render_video {
            self.shared.video.render(&mut self.fb);
        }

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.audio_rem;
        let out_frames = exact_samples as usize;
        self.audio_rem = exact_samples - out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            if !self.ym_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            }
            if !self.msm_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.msm_buf, route(0.50, MSM5205));
            }
        }
        let samples = self.mixer.finish_frame(false);
        self.audio_out.clear();
        self.audio_out.extend_from_slice(samples);
    }

    fn reset(&mut self) {
        self.shared.reset();
        self.main_cpu.reset();
        self.audio_cpu.reset();
        {
            let mut mcu_bus = Mcu68705Bus(&mut self.shared);
            self.mcu.reset(&mut mcu_bus);
        }
        self.mixer.reset();
        self.ym_buf.clear();
        self.msm_buf.clear();
        self.ym_accum = 0.0;
        self.msm_accum = 0.0;
        self.audio_rem = 0.0;
        self.main_rem = 0.0;
        self.audio_cpu_rem = 0.0;
        self.mcu_rem = 0.0;
        self.audio_out.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.shared.cfg = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"STFT", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu.state(io);
            self.shared.main_ram.state(io);
            self.shared.cshooter_ram.state(io);
            self.shared.audio_ram.state(io);
            self.shared.main_bank.state(io);
            self.shared.coin_state.state(io);
            self.shared.fm_data.state(io);
            self.shared.cpu_to_mcu_empty.state(io);
            self.shared.cpu_to_mcu_data.state(io);
            self.shared.port_a_out.state(io);
            self.shared.port_c_out.state(io);
            self.shared.mcu_irq.state(io);
            self.shared.main_nmi_pending.state(io);
            self.shared.vck2.state(io);
            self.shared.adpcm_reset.state(io);
            self.shared.adpcm_data_offs.state(io);
            self.shared.msm.state(io);
            self.shared.ym0.state(io);
            self.shared.ym1.state(io);
            let mut has_irq = self.shared.main_irq.is_some();
            let mut irq_vec = self.shared.main_irq.unwrap_or(0);
            has_irq.state(io);
            irq_vec.state(io);
            if io.loading() {
                self.shared.main_irq = if has_irq { Some(irq_vec) } else { None };
            }
            self.shared.audio_irq.state(io);
            self.shared.video.state(io);
            self.mixer.state(io);
            self.ym_accum.state(io);
            self.msm_accum.state(io);
            self.audio_rem.state(io);
            self.main_rem.state(io);
            self.audio_cpu_rem.state(io);
            self.mcu_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.main_ram)
    }
}

/// Registry constructor for [`StfightBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(StfightBoard::new(rom_set, config)?))
}
