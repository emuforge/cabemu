//! Seibu Kaihatsu *Dead Angle* / *Lead Angle* / *Gang Hunter* (1988) and *Pop'n Run* (1987)
//! arcade board driver.
//!
//! Hardware:
//! - Main CPU: NEC V30 @ 8.000 MHz (`16 MHz / 2`)
//! - Sub CPU: NEC V30 @ 8.000 MHz (`16 MHz / 2`) sharing 4 KiB RAM (`0x04000..=0x04FFF`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz (`14.318181 MHz / 4`) via Seibu Sound System v1.02
//!   with `SEI80BU` decryption:
//!   - *Dead Angle* / *Lead Angle* / *Gang Hunter*: 2x Yamaha YM2203 (OPN) @ 3.579545 MHz
//!     + 2x Seibu ADPCM (OKI MSM5205 @ 375 kHz `/48` = 7.8125 kHz, decrypted)
//!   - *Pop'n Run*: Yamaha YM2151 (OPM) @ 3.579545 MHz
//! - Video: 256x224 visible (`256x256` total, 60 Hz), 3x 16x16 scrolling playfields
//!   (2 ROM-mapped and 1 RAM-mapped), 8x8 text overlay, 16x16 sprites with playfield
//!   priority masking, and 2048-entry `xBGR_444` palette RAM.
//!
//! Hardware architecture and ROM manifests derived from audited MAME `mame0289`
//! (`src/mame/seibu/deadang.cpp` [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};

use super::common::{decode_gfx_layout, read_be_u16, state_u16_slice, xbgr444_to_rgba};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "seibu_deadang";

/// Static driver factory for *Dead Angle* / *Lead Angle* / *Gang Hunter* / *Pop'n Run*.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Dead Angle / Pop'n Run (Dual V30)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const TOTAL_SCANLINES: u32 = 256;
const REFRESH_HZ: f64 = 60.0;

const V30_CLOCK_HZ: u32 = 8_000_000;
const SOUND_CLOCK_HZ: u32 = 3_579_545;
const ADPCM_CLOCK_HZ: u32 = 12_000_000 / 32; // 375_000 Hz
const V30_VEC_VBLANK_OUT: u8 = 0xC4 / 4; // 0x31
const V30_VEC_VBLANK_IN: u8 = 0xC8 / 4; // 0x32

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const NO_DUMP_OPT: RomFlags = RomFlags::NO_DUMP.with(RomFlags::OPTIONAL);

// --- Shared Dead Angle / Lead Angle / Gang Hunter ROM regions ---

const DEADANG_AUDIO_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "13.b1",
        size: 0x2000,
        crc32: 0x13B9_56FB,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.c1",
        size: 0x1_0000,
        crc32: 0x9883_7D57,
        offset: 0x1_0000,
        flags: RomFlags::NONE,
    },
];

const DEADANG_CHARS_US_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7.21j",
        size: 0x4000,
        crc32: 0xFE61_5FCD,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.21l",
        size: 0x4000,
        crc32: 0x905D_6B27,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

const DEADANG_CHARS_JP_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7.22k",
        size: 0x4000,
        crc32: 0x4907_01E7,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.22l",
        size: 0x4000,
        crc32: 0x1802_4C5E,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

const DEADANG_SPRITES_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "l12",
    size: 0x8_0000,
    crc32: 0xC94D_5CD2,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const DEADANG_TILES1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "16n",
        size: 0x8_0000,
        crc32: 0xFD70_E1A5,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16r",
        size: 0x8_0000,
        crc32: 0x92F5_E382,
        offset: 0x8_0000,
        flags: RomFlags::NONE,
    },
];

const DEADANG_TILES2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11m",
    size: 0x4_0000,
    crc32: 0xA366_659A,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const DEADANG_TILES3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11k",
    size: 0x4_0000,
    crc32: 0x9CF5_BCC7,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const DEADANG_BGMAP1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "10.6l",
        size: 0x8000,
        crc32: 0xCA99_176B,
        offset: 0x0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "9.6m",
        size: 0x8000,
        crc32: 0x51D8_68CA,
        offset: 0x0001,
        flags: RomFlags::SKIP_1,
    },
];

const DEADANG_BGMAP2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12.6j",
        size: 0x8000,
        crc32: 0x2674_D23F,
        offset: 0x0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "11.6k",
        size: 0x8000,
        crc32: 0x3DD4_D81D,
        offset: 0x0001,
        flags: RomFlags::SKIP_1,
    },
];

const DEADANG_ADPCM1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "15.b11",
    size: 0x1_0000,
    crc32: 0xFABD_74F2,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const DEADANG_ADPCM2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "16.11a",
    size: 0x1_0000,
    crc32: 0xA8D4_6FC9,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const DEADANG_SUB_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5.6b",
        size: 0x1_0000,
        crc32: 0x9C69_EB35,
        offset: 0xE_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6.9b",
        size: 0x1_0000,
        crc32: 0x34A4_4CE5,
        offset: 0xE_0001,
        flags: RomFlags::SKIP_1,
    },
];

static DEADANG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.18h",
                size: 0x1_0000,
                crc32: 0x1BC0_5B7E,
                offset: 0xC_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.22h",
                size: 0x1_0000,
                crc32: 0x5751_D4E7,
                offset: 0xC_0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1.18f",
                size: 0x1_0000,
                crc32: 0x8E7B_15CC,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.21f",
                size: 0x1_0000,
                crc32: 0xE784_B1FA,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: DEADANG_SUB_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: DEADANG_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: DEADANG_CHARS_US_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: DEADANG_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES1_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP1_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP2_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM1_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM2_ENTRIES,
    },
];

static LEADANG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.18h",
                size: 0x1_0000,
                crc32: 0x6112_47E0,
                offset: 0xC_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.22h",
                size: 0x1_0000,
                crc32: 0x348C_1201,
                offset: 0xC_0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1.18f",
                size: 0x1_0000,
                crc32: 0xFB95_2D71,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.22f",
                size: 0x1_0000,
                crc32: 0x2271_C6DF,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: DEADANG_SUB_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: DEADANG_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: DEADANG_CHARS_JP_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: DEADANG_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES1_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP1_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP2_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM1_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM2_ENTRIES,
    },
];

static GHUNTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.19h",
                size: 0x1_0000,
                crc32: 0x5A51_1500,
                offset: 0xC_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.22h",
                size: 0x1_0000,
                crc32: 0xDF57_04F4,
                offset: 0xC_0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "1.19f",
                size: 0x1_0000,
                crc32: 0x30DE_B018,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.22f",
                size: 0x1_0000,
                crc32: 0x95F5_87C5,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5.6b",
                size: 0x1_0000,
                crc32: 0xC40B_B5E5,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6.10b",
                size: 0x1_0000,
                crc32: 0x373F_86A7,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: DEADANG_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: DEADANG_CHARS_JP_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: DEADANG_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES1_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP1_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP2_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM1_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM2_ENTRIES,
    },
];

static GHUNTERS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ggh-2.h18",
                size: 0x1_0000,
                crc32: 0x7CCC_6FEE,
                offset: 0xC_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ggh-4.h22",
                size: 0x1_0000,
                crc32: 0xD1F2_3AD7,
                offset: 0xC_0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ggh-1.f18",
                size: 0x1_0000,
                crc32: 0x0D6F_F111,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ggh-3.f22",
                size: 0x1_0000,
                crc32: 0x66DE_C38D,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ggh-5.b6",
                size: 0x1_0000,
                crc32: 0x1F61_2F3B,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "ggh-6.b10",
                size: 0x1_0000,
                crc32: 0x63E1_8E56,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: DEADANG_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: DEADANG_CHARS_US_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: DEADANG_SPRITES_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES1_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES2_ENTRIES,
    },
    RomRegionDesc {
        name: "tiles3",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: DEADANG_TILES3_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP1_ENTRIES,
    },
    RomRegionDesc {
        name: "bgmap2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_BGMAP2_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM1_ENTRIES,
    },
    RomRegionDesc {
        name: "adpcm2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: DEADANG_ADPCM2_ENTRIES,
    },
];

// --- Pop'n Run ROM regions ---

const POPNRUN_SUB_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "popnrun-27256-3-17e.bin",
        size: 0x8000,
        crc32: 0x93F8_11AA,
        offset: 0xF_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "popnrun-27256-4-17h.bin",
        size: 0x8000,
        crc32: 0x8FE0_C064,
        offset: 0xF_0000,
        flags: RomFlags::SKIP_1,
    },
];

const POPNRUN_AUDIO_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "popnrun-2764-5-22c.bin",
        size: 0x2000,
        crc32: 0x768A_2EC7,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "popnrun-27512-6-20c.bin",
        size: 0x1_0000,
        crc32: 0x47D1_68CE,
        offset: 0x1_0000,
        flags: RomFlags::NONE,
    },
];

const POPNRUN_CHARS_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "popnrun-2764-7-1a.bin",
    size: 0x2000,
    crc32: 0x5E50_8B8E,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const POPNRUN_PROM_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "popnrun-63s281-9b.bin",
    size: 0x0100,
    crc32: 0x208D_17CA,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

static POPNRUN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "popnrun-27512-1-6e.bin",
                size: 0x1_0000,
                crc32: 0xCF80_0494,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "popnrun-27512-2-6h.bin",
                size: 0x1_0000,
                crc32: 0xBAD4_7DC4,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: POPNRUN_SUB_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: POPNRUN_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: POPNRUN_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8_0000,
        fill_byte: 0x33,
        entries: &[RomEntry {
            name: "gfx2.bin",
            size: 0x8_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx3.bin",
            size: 0x10_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx4.bin",
            size: 0x4_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "tiles3",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx5.bin",
            size: 0x4_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "bgmap1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx6.bin",
            size: 0x1_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "bgmap2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx7.bin",
            size: 0x1_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "prom",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: POPNRUN_PROM_ENTRIES,
    },
];

static POPNRUNA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.e5.27512",
                size: 0x1_0000,
                crc32: 0xFE45_B6C4,
                offset: 0xE_0001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "2.h5.27512",
                size: 0x1_0000,
                crc32: 0x1E32_5398,
                offset: 0xE_0000,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "sub",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: POPNRUN_SUB_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: POPNRUN_AUDIO_ENTRIES,
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: POPNRUN_CHARS_ENTRIES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x8_0000,
        fill_byte: 0x33,
        entries: &[RomEntry {
            name: "gfx2.bin",
            size: 0x8_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx3.bin",
            size: 0x10_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx4.bin",
            size: 0x4_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "tiles3",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx5.bin",
            size: 0x4_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "bgmap1",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx6.bin",
            size: 0x1_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "bgmap2",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "gfx7.bin",
            size: 0x1_0000,
            crc32: 0,
            offset: 0x0000,
            flags: NO_DUMP_OPT,
        }],
    },
    RomRegionDesc {
        name: "prom",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: POPNRUN_PROM_ENTRIES,
    },
];

static ROM_DEADANG: RomSetDesc = RomSetDesc {
    shortname: "deadang",
    parent: None,
    bios: None,
    description: "Dead Angle",
    year: "1988",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DEADANG_REGIONS,
};

static ROM_LEADANG: RomSetDesc = RomSetDesc {
    shortname: "leadang",
    parent: Some("deadang"),
    bios: None,
    description: "Lead Angle (Japan)",
    year: "1988",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LEADANG_REGIONS,
};

static ROM_GHUNTER: RomSetDesc = RomSetDesc {
    shortname: "ghunter",
    parent: Some("deadang"),
    bios: None,
    description: "Gang Hunter / Dead Angle",
    year: "1988",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: false,
    regions: GHUNTER_REGIONS,
};

static ROM_GHUNTERS: RomSetDesc = RomSetDesc {
    shortname: "ghunters",
    parent: Some("deadang"),
    bios: None,
    description: "Gang Hunter / Dead Angle (Spain)",
    year: "1988",
    manufacturer: "Seibu Kaihatsu (SegaSA / Sonic license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: false,
    regions: GHUNTERS_REGIONS,
};

static ROM_POPNRUN: RomSetDesc = RomSetDesc {
    shortname: "popnrun",
    parent: None,
    bios: None,
    description: "Pop'n Run: The Video Game (set 1)",
    year: "1987",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: POPNRUN_REGIONS,
};

static ROM_POPNRUNA: RomSetDesc = RomSetDesc {
    shortname: "popnruna",
    parent: Some("popnrun"),
    bios: None,
    description: "Pop'n Run: The Video Game (set 2)",
    year: "1987",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: POPNRUNA_REGIONS,
};

/// All static ROM set manifests supported by the *Dead Angle* / *Pop'n Run* driver.
pub const ROM_SETS: &[&RomSetDesc] =
    &[&ROM_DEADANG, &ROM_LEADANG, &ROM_GHUNTER, &ROM_GHUNTERS, &ROM_POPNRUN, &ROM_POPNRUNA];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Deadang,
    Ghunter,
    Popnrun,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "ghunter" | "ghunters" => Self::Ghunter,
            "popnrun" | "popnruna" => Self::Popnrun,
            _ => Self::Deadang,
        }
    }
}

struct DeadangShared {
    variant: Variant,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,

    main_ram: Vec<u8>, // 0x00000..=0x03FFF (0x3800..0x3FFF spriteram on deadang, 0x3C00..0x3DFF on popnrun)
    sub_ram: Vec<u8>, // 0x00000..=0x03FFF (0x3800..0x3FFF video_data on deadang, 0x0000..0x03FF on popnrun)
    shared_ram: Vec<u8>, // 0x04000..=0x04FFF (4 KiB)
    videoram: Vec<u16>, // 0x08000..=0x08FFF (up to 2048 words)
    pal_raw: Vec<u16>, // 0x0C000..=0x0CFFF (2048 words)
    palette: Vec<[u8; 4]>,
    scroll_ram: Vec<u16>, // 0x0E000..=0x0E0FF (128 words)

    tilebank: u8,
    track_x: u16,
    track_y: u16,

    main_irq: Option<u8>,
    sub_irq: Option<u8>,

    sound: SeibuSound,
    input: FrameInput,
    cfg: DriverConfig,
}

impl DeadangShared {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.sub_ram.fill(0);
        self.shared_ram.fill(0);
        self.videoram.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.scroll_ram.fill(0);
        self.tilebank = 0;
        self.track_x = 0;
        self.track_y = 0;
        self.main_irq = None;
        self.sub_irq = None;
        self.sound.reset();
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.pal_raw.iter().enumerate() {
            self.palette[i] = xbgr444_to_rgba(w);
        }
    }

    fn update_trackball(&mut self) {
        if self.variant != Variant::Ghunter {
            return;
        }
        let dx = self.input.pointer.dx.round() as i32;
        let dy = self.input.pointer.dy.round() as i32;
        self.track_x = self.track_x.wrapping_add(dx as u16) & 0x0FFF;
        self.track_y = self.track_y.wrapping_add(dy as u16) & 0x0FFF;
    }

    fn read_p1_p2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) || (self.variant == Variant::Ghunter && self.input.pointer.left)
        {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) || (self.variant == Variant::Ghunter && self.input.pointer.right)
        {
            v &= !0x0020;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x4000;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x8000;
        }
        v
    }

    fn read_dsw(&self) -> u16 {
        let lo = if self.input.dip_a != 0 { self.input.dip_a } else { 0xFF };
        let hi_default = if self.variant == Variant::Ghunter && !self.input.pointer.on_screen {
            0xF7 // Select Joystick mode when pointer is inactive so standard arcade sticks work.
        } else {
            0xFF
        };
        let hi = if self.input.dip_b != 0 { self.input.dip_b } else { hi_default };
        let mut v = u16::from(lo) | (u16::from(hi) << 8);
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x0020;
        }
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => v = (v & !0x0300) | 0x0200,
            Difficulty::Normal => v = (v & !0x0300) | 0x0300,
            Difficulty::Hard => v = (v & !0x0300) | 0x0100,
            Difficulty::Hardest => v &= !0x0300,
        }
        v
    }

    #[inline]
    fn read_u16_slice(slice: &[u16], byte_off: usize) -> u8 {
        let w = slice[byte_off >> 1];
        if (byte_off & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
    }

    #[inline]
    fn write_u16_slice(slice: &mut [u16], byte_off: usize, val: u8) {
        let slot = &mut slice[byte_off >> 1];
        if (byte_off & 1) == 0 {
            *slot = (*slot & 0xFF00) | u16::from(val);
        } else {
            *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
        }
    }
}

struct DeadangMainBus<'a>(&'a mut DeadangShared);

impl V30Bus for DeadangMainBus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x03FFF => self.0.main_ram[a],
            0x04000..=0x04FFF => self.0.shared_ram[a - 0x04000],
            0x06000..=0x0600F => {
                if (a & 1) == 0 {
                    self.0.sound.main_r(((a - 0x06000) >> 1) as u8)
                } else {
                    0xFF
                }
            }
            0x08000..=0x08FFF if self.0.variant == Variant::Popnrun => {
                DeadangShared::read_u16_slice(&self.0.videoram, a - 0x08000)
            }
            0x08000..=0x087FF => DeadangShared::read_u16_slice(&self.0.videoram, a - 0x08000),
            0x0A000..=0x0A001 => {
                let w = self.0.read_p1_p2();
                if (a & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0x0A002..=0x0A003 => {
                let w = self.0.read_dsw();
                if (a & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0x0C000..=0x0CFFF => DeadangShared::read_u16_slice(&self.0.pal_raw, a - 0x0C000),
            0x0E000..=0x0E0FF => DeadangShared::read_u16_slice(&self.0.scroll_ram, a - 0x0E000),
            0x80000..=0x80001 if self.0.variant == Variant::Ghunter => {
                let w = (self.0.track_x & 0xFF) | ((self.0.track_y & 0xFF) << 8);
                if (a & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xB0000..=0xB0001 if self.0.variant == Variant::Ghunter => {
                let w = ((self.0.track_x & 0x0F00) >> 4) | (self.0.track_y & 0x0F00);
                if (a & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xC0000..=0xFFFFF => self.0.main_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x03FFF => self.0.main_ram[a] = val,
            0x04000..=0x04FFF => self.0.shared_ram[a - 0x04000] = val,
            0x06000..=0x0600F => {
                if (a & 1) == 0 {
                    self.0.sound.main_w(((a - 0x06000) >> 1) as u8, val);
                }
            }
            0x08000..=0x08FFF if self.0.variant == Variant::Popnrun => {
                DeadangShared::write_u16_slice(&mut self.0.videoram, a - 0x08000, val);
            }
            0x08000..=0x087FF => {
                DeadangShared::write_u16_slice(&mut self.0.videoram, a - 0x08000, val);
            }
            0x0C000..=0x0CFFF => {
                let off = a - 0x0C000;
                DeadangShared::write_u16_slice(&mut self.0.pal_raw, off, val);
                let idx = off >> 1;
                self.0.palette[idx] = xbgr444_to_rgba(self.0.pal_raw[idx]);
            }
            0x0E000..=0x0E0FF => {
                DeadangShared::write_u16_slice(&mut self.0.scroll_ram, a - 0x0E000, val);
            }
            _ => {}
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        self.0.main_irq
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.0.main_irq = None;
    }
}

struct DeadangSubBus<'a>(&'a mut DeadangShared);

impl V30Bus for DeadangSubBus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x03FFF => self.0.sub_ram[a],
            0x04000..=0x04FFF => self.0.shared_ram[a - 0x04000],
            0xE0000..=0xFFFFF => self.0.sub_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x03FFF => self.0.sub_ram[a] = val,
            0x04000..=0x04FFF => self.0.shared_ram[a - 0x04000] = val,
            0x08000 if self.0.variant != Variant::Popnrun => {
                self.0.tilebank = val & 1;
            }
            0x0C000..=0x0C001 => {
                // Watchdog reset.
            }
            _ => {}
        }
    }

    fn poll_irq(&mut self) -> Option<u8> {
        self.0.sub_irq
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.0.sub_irq = None;
    }
}

/// *Dead Angle* / *Lead Angle* / *Gang Hunter* / *Pop'n Run* arcade board driver.
pub struct DeadangBoard {
    desc: &'static RomSetDesc,
    main_cpu: V30,
    sub_cpu: V30,
    shared: DeadangShared,

    chars_tiles: Vec<u8>,
    chars_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,
    tiles1: Vec<u8>,
    tiles1_count: usize,
    tiles2: Vec<u8>,
    tiles2_count: usize,
    tiles3: Vec<u8>,
    tiles3_count: usize,
    bgmap1: Vec<u8>,
    bgmap2: Vec<u8>,

    fb: Framebuffer,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    audio_rem: f64,
    cpu_rem: f64,
    snd_rem: f64,
    audio_out: Vec<i16>,
}

impl DeadangBoard {
    /// Creates a new *Dead Angle* / *Pop'n Run* board driver.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Variant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = rom_set.require_region("sub")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_raw = rom_set.require_region("chars")?;
        let spr_raw = rom_set.require_region("sprites")?;
        let tiles1_raw = rom_set.require_region("tiles1")?;
        let tiles2_raw = rom_set.require_region("tiles2")?;
        let tiles3_raw = rom_set.require_region("tiles3")?;
        let bgmap1 = rom_set.require_region("bgmap1")?.to_vec();
        let bgmap2 = rom_set.require_region("bgmap2")?.to_vec();

        let (chars_tiles, chars_count) = if variant == Variant::Popnrun {
            let cnt = chars_raw.len() / 16;
            let decoded = decode_gfx_layout(
                chars_raw,
                8,
                8,
                cnt,
                &[4, 0],
                &[8, 9, 10, 11, 0, 1, 2, 3],
                &[0, 16, 32, 48, 64, 80, 96, 112],
                128,
            );
            (decoded, cnt)
        } else {
            let half_bits = (chars_raw.len() / 2) * 8;
            let cnt = (chars_raw.len() / 2) / 16;
            let decoded = decode_gfx_layout(
                chars_raw,
                8,
                8,
                cnt,
                &[half_bits, half_bits + 4, 0, 4],
                &[3, 2, 1, 0, 11, 10, 9, 8],
                &[0, 16, 32, 48, 64, 80, 96, 112],
                128,
            );
            (decoded, cnt)
        };

        let tile16_x = [3, 2, 1, 0, 19, 18, 17, 16, 515, 514, 513, 512, 531, 530, 529, 528];
        let tile16_y = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
        let decode16 = |raw: &[u8]| -> (Vec<u8>, usize) {
            let cnt = raw.len() / 128;
            let decoded =
                decode_gfx_layout(raw, 16, 16, cnt, &[8, 12, 0, 4], &tile16_x, &tile16_y, 1024);
            (decoded, cnt)
        };

        let (spr_tiles, spr_count) = decode16(spr_raw);
        let (tiles1, tiles1_count) = decode16(tiles1_raw);
        let (tiles2, tiles2_count) = decode16(tiles2_raw);
        let (tiles3, tiles3_count) = decode16(tiles3_raw);

        let sound = if variant == Variant::Popnrun {
            SeibuSound::new(
                SOUND_CLOCK_HZ,
                audio_rom,
                true,
                false,
                SeibuFm::ym2151(SOUND_CLOCK_HZ),
                SeibuSample::None,
            )
        } else {
            let adpcm1 = rom_set.region("adpcm1").unwrap_or(&[]).to_vec();
            let adpcm2 = rom_set.region("adpcm2").unwrap_or(&[]).to_vec();
            SeibuSound::new(
                SOUND_CLOCK_HZ,
                audio_rom,
                true,
                false,
                SeibuFm::dual_ym2203(SOUND_CLOCK_HZ),
                SeibuSample::dual_adpcm(adpcm1, adpcm2, ADPCM_CLOCK_HZ, 2, true),
            )
        };

        let shared = DeadangShared {
            variant,
            main_rom,
            sub_rom,
            main_ram: vec![0; 0x4000],
            sub_ram: vec![0; 0x4000],
            shared_ram: vec![0; 0x1000],
            videoram: vec![0; 0x800],
            pal_raw: vec![0; 0x800],
            palette: vec![[0, 0, 0, 0xFF]; 0x800],
            scroll_ram: vec![0; 0x80],
            tilebank: 0,
            track_x: 0,
            track_y: 0,
            main_irq: None,
            sub_irq: None,
            sound,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: V30::with_model(V30Model::V30),
            sub_cpu: V30::with_model(V30Model::V30),
            shared,
            chars_tiles,
            chars_count,
            spr_tiles,
            spr_count,
            tiles1,
            tiles1_count,
            tiles2,
            tiles2_count,
            tiles3,
            tiles3_count,
            bgmap1,
            bgmap2,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            pri_buf: vec![0; (SCREEN_W * SCREEN_H) as usize],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_rem: 0.0,
            cpu_rem: 0.0,
            snd_rem: 0.0,
            audio_out: Vec::new(),
        };
        board.reset();
        Ok(board)
    }

    #[inline]
    fn bg_scan(col: usize, row: usize) -> usize {
        (col & 0x0F) | ((row & 0x0F) << 4) | ((col & 0x70) << 4) | ((row & 0xF0) << 7)
    }

    #[inline]
    fn decode_scroll(hi_word: u16, lo_word: u16, hi_mask: u16) -> usize {
        usize::from(
            ((hi_word & hi_mask) << 4)
                .wrapping_add((lo_word & 0x7F) << 1)
                .wrapping_add((lo_word & 0x80) >> 7),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_rom_bg_layer(
        fb: &mut Framebuffer,
        pri_buf: &mut [u8],
        bgmap: &[u8],
        tiles: &[u8],
        tile_count: usize,
        pal_base: usize,
        palette: &[[u8; 4]],
        scroll_x: usize,
        scroll_y: usize,
        flip: bool,
        opaque: bool,
        pri_bit: u8,
    ) {
        if tile_count == 0 || bgmap.len() < 2 {
            return;
        }
        let fb_w = fb.width() as usize;
        let fb_h = fb.height() as usize;
        let rgba = fb.rgba_mut();
        let map_entries = bgmap.len() / 2;

        for sy in 0..fb_h {
            let screen_y = if flip { 255 - (sy + VIS_Y0 as usize) } else { sy + VIS_Y0 as usize };
            let wy = (screen_y + scroll_y) & 0x0FFF; // 256 * 16 = 4096
            let row = wy >> 4;
            let py = wy & 0x0F;
            let dst_row = sy * fb_w;
            for sx in 0..fb_w {
                let screen_x = if flip { 255 - sx } else { sx };
                let wx = (screen_x + scroll_x) & 0x07FF; // 128 * 16 = 2048
                let col = wx >> 4;
                let px = wx & 0x0F;
                let tidx = Self::bg_scan(col, row) % map_entries;
                let word = read_be_u16(bgmap, tidx * 2);
                let code = usize::from(word & 0x07FF) % tile_count;
                let color = usize::from(word >> 12);
                let pen = tiles[code * 256 + py * 16 + px];
                if !opaque && pen == 15 {
                    continue;
                }
                let p_idx = (pal_base + color * 16 + usize::from(pen)) % palette.len();
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&palette[p_idx]);
                pri_buf[dst_row + sx] |= pri_bit;
            }
        }
    }

    fn draw_pf1_layer(&mut self, scroll_x: usize, scroll_y: usize, flip: bool) {
        if self.tiles1_count == 0 {
            return;
        }
        let fb_w = self.fb.width() as usize;
        let fb_h = self.fb.height() as usize;
        let rgba = self.fb.rgba_mut();
        let bank_off = usize::from(self.shared.tilebank) * 0x1000;
        let vram_bytes = &self.shared.sub_ram[0x3800..0x4000];

        for sy in 0..fb_h {
            let screen_y = if flip { 255 - (sy + VIS_Y0 as usize) } else { sy + VIS_Y0 as usize };
            let wy = (screen_y + scroll_y) & 0x01FF; // 32 * 16 = 512
            let row = wy >> 4;
            let py = wy & 0x0F;
            let dst_row = sy * fb_w;
            for sx in 0..fb_w {
                let screen_x = if flip { 255 - sx } else { sx };
                let wx = (screen_x + scroll_x) & 0x01FF;
                let col = wx >> 4;
                let px = wx & 0x0F;
                // TILEMAP_SCAN_COLS: col * 32 + row
                let tidx = col * 32 + row;
                let word = u16::from_le_bytes([vram_bytes[tidx * 2], vram_bytes[tidx * 2 + 1]]);
                let code = (usize::from(word & 0x0FFF) + bank_off) % self.tiles1_count;
                let color = usize::from(word >> 12);
                let pen = self.tiles1[code * 256 + py * 16 + px];
                if pen == 15 {
                    continue;
                }
                let p_idx = (1024 + color * 16 + usize::from(pen)) % self.shared.palette.len();
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&self.shared.palette[p_idx]);
                self.pri_buf[dst_row + sx] |= 2;
            }
        }
    }

    fn draw_deadang_sprites(&mut self, flip: bool) {
        if self.spr_count == 0 {
            return;
        }
        let fb_w = self.fb.width() as i32;
        let fb_h = self.fb.height() as i32;
        let fb_stride = self.fb.width() as usize;
        let rgba = self.fb.rgba_mut();
        let spr_bytes = &self.shared.main_ram[0x3800..0x4000];

        let mut offs = 0usize;
        while offs + 8 <= spr_bytes.len() {
            let w0 = u16::from_le_bytes([spr_bytes[offs], spr_bytes[offs + 1]]);
            let w1 = u16::from_le_bytes([spr_bytes[offs + 2], spr_bytes[offs + 3]]);
            let w2 = u16::from_le_bytes([spr_bytes[offs + 4], spr_bytes[offs + 5]]);
            let w3 = u16::from_le_bytes([spr_bytes[offs + 6], spr_bytes[offs + 7]]);
            offs += 8;

            if (w3 & 0xFF00) != 0x0F00 {
                continue;
            }

            let pri_mask: u8 = match w2 & 0xC000 {
                0x4000 => 4,     // Under top playfield (pf_layer[1])
                0x0000 => 4 | 2, // Under middle and top playfields
                _ => 0,          // Over all playfields
            };

            let mut fx = (w0 & 0x2000) != 0;
            let mut fy = (w0 & 0x4000) == 0;
            let mut y = i32::from(w0 & 0xFF);
            let mut x = i32::from(w2 & 0xFF);
            if (w2 & 0x0100) != 0 {
                x = -(0xFF - x);
            }
            if flip {
                x = 240 - x;
                y = 240 - y;
                fx = !fx;
                fy = !fy;
            }
            y -= VIS_Y0;

            let color = usize::from((w1 >> 12) & 0x0F);
            let code = usize::from(w1 & 0x0FFF) % self.spr_count;
            let src_base = code * 256;

            for py in 0..16usize {
                let dy = y + py as i32;
                if dy < 0 || dy >= fb_h {
                    continue;
                }
                let ty = if fy { 15 - py } else { py };
                let src_row = src_base + ty * 16;
                let dst_row = (dy as usize) * fb_stride;
                for px in 0..16usize {
                    let dx = x + px as i32;
                    if dx < 0 || dx >= fb_w {
                        continue;
                    }
                    let tx = if fx { 15 - px } else { px };
                    let pen = self.spr_tiles[src_row + tx];
                    if pen == 15 {
                        continue;
                    }
                    let pidx = dst_row + dx as usize;
                    if (self.pri_buf[pidx] & pri_mask) != 0 {
                        continue;
                    }
                    let cidx = (768 + color * 16 + usize::from(pen)) % self.shared.palette.len();
                    let off = pidx * 4;
                    rgba[off..off + 4].copy_from_slice(&self.shared.palette[cidx]);
                }
            }
        }
    }

    fn draw_deadang_text(&mut self, flip: bool) {
        if self.chars_count == 0 {
            return;
        }
        let fb_w = self.fb.width() as usize;
        let fb_h = self.fb.height() as usize;
        let rgba = self.fb.rgba_mut();

        for sy in 0..fb_h {
            let screen_y = if flip { 255 - (sy + VIS_Y0 as usize) } else { sy + VIS_Y0 as usize };
            let row = (screen_y >> 3) & 31;
            let py = screen_y & 7;
            let dst_row = sy * fb_w;
            for sx in 0..fb_w {
                let screen_x = if flip { 255 - sx } else { sx };
                let col = (screen_x >> 3) & 31;
                let px = screen_x & 7;
                let word = self.shared.videoram[row * 32 + col];
                let code = (usize::from(word & 0xFF) | usize::from((word >> 6) & 0x300))
                    % self.chars_count;
                let color = usize::from((word >> 8) & 0x0F);
                let pen = self.chars_tiles[code * 64 + py * 8 + px];
                if pen == 15 {
                    continue;
                }
                let p_idx = (512 + color * 16 + usize::from(pen)) % self.shared.palette.len();
                let off = (dst_row + sx) * 4;
                rgba[off..off + 4].copy_from_slice(&self.shared.palette[p_idx]);
            }
        }
    }

    fn render_popnrun(&mut self) {
        self.fb.clear(self.shared.palette[1]);
        let fb_w = self.fb.width() as usize;
        let fb_h = self.fb.height() as usize;

        // Sprites (if enabled in scroll_ram[0x18 / 2] bit 0).
        if (self.shared.scroll_ram[0x0C] & 1) != 0 && self.spr_count > 0 {
            let spr_bytes = &self.shared.main_ram[0x3C00..0x3E00];
            let rgba = self.fb.rgba_mut();
            let mut offs = 0usize;
            while offs + 4 <= spr_bytes.len() {
                let w0 = u16::from_le_bytes([spr_bytes[offs], spr_bytes[offs + 1]]);
                let w1 = u16::from_le_bytes([spr_bytes[offs + 2], spr_bytes[offs + 3]]);
                offs += 4;
                let fx = (w0 & 0x4000) != 0;
                let fy = (w0 & 0x8000) != 0;
                let y = i32::from(w1 & 0xFF) - VIS_Y0;
                let x = i32::from((w1 >> 8) & 0xFF);
                let color = usize::from((w0 >> 12) & 7);
                let code = usize::from(w0 & 0x0FFF) % self.spr_count;
                let src_base = code * 256;
                for py in 0..16usize {
                    let dy = y + py as i32;
                    if dy < 0 || dy >= fb_h as i32 {
                        continue;
                    }
                    let ty = if fy { 15 - py } else { py };
                    let src_row = src_base + ty * 16;
                    let dst_row = (dy as usize) * fb_w;
                    for px in 0..16usize {
                        let dx = x + px as i32;
                        if dx < 0 || dx >= fb_w as i32 {
                            continue;
                        }
                        let tx = if fx { 15 - px } else { px };
                        let pen = self.spr_tiles[src_row + tx];
                        if pen == 0 {
                            continue;
                        }
                        let cidx = (color * 16 + usize::from(pen)) % self.shared.palette.len();
                        let off = (dst_row + dx as usize) * 4;
                        rgba[off..off + 4].copy_from_slice(&self.shared.palette[cidx]);
                    }
                }
            }
        }

        // Text layer (2bpp, 32x32 8x8 tiles).
        if self.chars_count > 0 {
            let rgba = self.fb.rgba_mut();
            for row in 0..32usize {
                let sy0 = (row * 8) as i32 - VIS_Y0;
                if sy0 + 8 <= 0 || sy0 >= fb_h as i32 {
                    continue;
                }
                for col in 0..32usize {
                    let tidx = row * 32 + col;
                    let w0 = self.shared.videoram[tidx * 2];
                    let attr = self.shared.videoram[tidx * 2 + 1];
                    let mut tile = usize::from(w0 & 0xFF) << 1;
                    if (attr & 0x40) != 0 {
                        tile |= 1;
                    }
                    let code = tile % self.chars_count;
                    let color = usize::from((attr & 3) ^ 1);
                    let src_base = code * 64;
                    let sx0 = col * 8;
                    for py in 0..8usize {
                        let dy = sy0 + py as i32;
                        if dy < 0 || dy >= fb_h as i32 {
                            continue;
                        }
                        let src_row = src_base + py * 8;
                        let dst_row = (dy as usize) * fb_w;
                        for px in 0..8usize {
                            let dx = sx0 + px;
                            if dx >= fb_w {
                                continue;
                            }
                            let pen = self.chars_tiles[src_row + px] & 3;
                            if pen == 0 {
                                continue;
                            }
                            let cidx =
                                (0x20 + color * 4 + usize::from(pen)) % self.shared.palette.len();
                            let off = (dst_row + dx) * 4;
                            rgba[off..off + 4].copy_from_slice(&self.shared.palette[cidx]);
                        }
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        if self.shared.variant == Variant::Popnrun {
            self.render_popnrun();
            return;
        }

        self.fb.clear([0, 0, 0, 0xFF]);
        self.pri_buf.fill(0);

        let ctrl = self.shared.scroll_ram[0x34];
        let flip = (ctrl & 0x40) != 0;

        let pf3_sy =
            Self::decode_scroll(self.shared.scroll_ram[0x01], self.shared.scroll_ram[0x02], 0xF0);
        let pf3_sx =
            Self::decode_scroll(self.shared.scroll_ram[0x09], self.shared.scroll_ram[0x0A], 0xF0);
        let pf1_sy =
            Self::decode_scroll(self.shared.scroll_ram[0x11], self.shared.scroll_ram[0x12], 0x10);
        let pf1_sx =
            Self::decode_scroll(self.shared.scroll_ram[0x19], self.shared.scroll_ram[0x1A], 0x10);
        let pf2_sy =
            Self::decode_scroll(self.shared.scroll_ram[0x21], self.shared.scroll_ram[0x22], 0xF0);
        let pf2_sx =
            Self::decode_scroll(self.shared.scroll_ram[0x29], self.shared.scroll_ram[0x2A], 0xF0);

        if (ctrl & 0x01) == 0 {
            Self::draw_rom_bg_layer(
                &mut self.fb,
                &mut self.pri_buf,
                &self.bgmap1,
                &self.tiles3,
                self.tiles3_count,
                0,
                &self.shared.palette,
                pf3_sx,
                pf3_sy,
                flip,
                true,
                1,
            );
        }
        if (ctrl & 0x02) == 0 {
            self.draw_pf1_layer(pf1_sx, pf1_sy, flip);
        }
        if (ctrl & 0x04) == 0 {
            Self::draw_rom_bg_layer(
                &mut self.fb,
                &mut self.pri_buf,
                &self.bgmap2,
                &self.tiles2,
                self.tiles2_count,
                256,
                &self.shared.palette,
                pf2_sx,
                pf2_sy,
                flip,
                false,
                4,
            );
        }
        if (ctrl & 0x10) == 0 {
            self.draw_deadang_sprites(flip);
        }
        if (ctrl & 0x08) == 0 {
            self.draw_deadang_text(flip);
        }
    }
}

impl ArcadeDriver for DeadangBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.shared.variant == Variant::Popnrun {
            "Dual NEC V30 @ 8 MHz + Seibu Sound (Z80 + SEI80BU + YM2151 @ 3.58 MHz)".to_string()
        } else {
            "Dual NEC V30 @ 8 MHz + Seibu Sound (Z80 + SEI80BU + 2x YM2203 + 2x MSM5205 ADPCM)"
                .to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.shared.input = *input;
        self.shared.update_trackball();
        self.shared
            .sound
            .set_coins(input.pads[0].has(ArcadePad::COIN), input.pads[1].has(ArcadePad::COIN));
        self.shared.sound.begin_frame();

        let speed_scale = f64::from(self.shared.cfg.cpu_speed_percent.clamp(25, 400)) / 100.0;
        // 60 Hz frames of 256 lines start at VBLANK (line 240, `deadang.cpp`); the scanline timers
        // first fire at line 0, so line 240 raises nothing at power on. Both V30s run on the grid.
        let v30_hz = (f64::from(V30_CLOCK_HZ) * speed_scale) as u64;
        let (m_start, m_end) = crate::frame::bounds_rate(self.main_cpu.cycles(), v30_hz, 60, 1);
        let (s_start, s_end) = crate::frame::bounds_rate(self.sub_cpu.cycles(), v30_hz, 60, 1);
        let (m_span, s_span) = (m_end as i64 - m_start, s_end as i64 - s_start);
        let lines = i64::from(TOTAL_SCANLINES);
        let snd_per_line = f64::from(SOUND_CLOCK_HZ) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));

        for l in 0..TOTAL_SCANLINES {
            let line = (240 + l) % TOTAL_SCANLINES;
            if line == 0 {
                self.shared.main_irq = Some(V30_VEC_VBLANK_IN);
                self.shared.sub_irq = Some(V30_VEC_VBLANK_IN);
            } else if line == 240 && m_start >= 0 {
                self.shared.main_irq = Some(V30_VEC_VBLANK_OUT);
                self.shared.sub_irq = Some(V30_VEC_VBLANK_OUT);
            }

            let next = i64::from(l) + 1;
            let target = (m_start + m_span * next / lines).max(0) as u64;
            let mut main_bus = DeadangMainBus(&mut self.shared);
            self.main_cpu.run(&mut main_bus, target.saturating_sub(self.main_cpu.cycles()) as u32);
            let target = (s_start + s_span * next / lines).max(0) as u64;
            let mut sub_bus = DeadangSubBus(&mut self.shared);
            self.sub_cpu.run(&mut sub_bus, target.saturating_sub(self.sub_cpu.cycles()) as u32);

            self.snd_rem += snd_per_line;
            let snd_cycles = self.snd_rem as u32;
            self.snd_rem -= f64::from(snd_cycles);
            if snd_cycles > 0 {
                self.shared.sound.step_cycles(snd_cycles, render_audio);
            }
        }

        if render_video {
            self.render_frame();
        }

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.audio_rem;
        let out_frames = exact_samples as usize;
        self.audio_rem = exact_samples - out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            if self.shared.variant == Variant::Popnrun {
                self.shared.sound.mix_into(&mut self.mixer, 0.50, 0.0);
            } else {
                self.shared.sound.mix_into(&mut self.mixer, 0.15, 0.40);
            }
        }
        let samples = self.mixer.finish_frame(false);
        self.audio_out.clear();
        self.audio_out.extend_from_slice(samples);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sub_cpu.reset();
        self.shared.reset();
        self.mixer.reset();
        self.audio_rem = 0.0;
        self.cpu_rem = 0.0;
        self.snd_rem = 0.0;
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
        io.section(*b"DANG", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.shared.main_ram.state(io);
            self.shared.sub_ram.state(io);
            self.shared.shared_ram.state(io);
            state_u16_slice(&mut self.shared.videoram, io);
            state_u16_slice(&mut self.shared.pal_raw, io);
            state_u16_slice(&mut self.shared.scroll_ram, io);
            self.shared.tilebank.state(io);
            self.shared.track_x.state(io);
            self.shared.track_y.state(io);
            let mut m_has = self.shared.main_irq.is_some();
            let mut m_vec = self.shared.main_irq.unwrap_or(0);
            let mut s_has = self.shared.sub_irq.is_some();
            let mut s_vec = self.shared.sub_irq.unwrap_or(0);
            m_has.state(io);
            m_vec.state(io);
            s_has.state(io);
            s_vec.state(io);
            if io.loading() {
                self.shared.main_irq = if m_has { Some(m_vec) } else { None };
                self.shared.sub_irq = if s_has { Some(s_vec) } else { None };
                self.shared.rebuild_palette();
            }
            self.shared.sound.state(io);
            self.mixer.state(io);
            self.audio_rem.state(io);
            self.cpu_rem.state(io);
            self.snd_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.main_ram[..0x3800])
    }
}

/// Registry constructor for [`DeadangBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DeadangBoard::new(rom_set, config)?))
}
