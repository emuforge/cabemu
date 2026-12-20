//! Seibu Kaihatsu *Air Raid* / *Cross Shooter* (Single PCB, 1987) and *Fail Gate* (1991)
//! arcade board driver.
//!
//! Hardware:
//! - Main CPU: Zilog Z80 @ 6.000 MHz (`12 MHz / 2`), with custom opcode/data decryption on
//!   *Air Raid* and *Cross Shooter* (unencrypted on *Fail Gate*)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz (`14.318181 MHz / 4`) via Seibu Sound System v1.02
//!   with `SEI80BU` decryption and Yamaha YM2151 (OPM) @ 3.579545 MHz
//! - Video: 256x224 visible (`256x256` total, `ROT270`), Seibu custom video modules (ROM-backed
//!   BG and FG 16x16 tilemaps, 16x16 sprites, 8x8 2bpp text overlay, per-layer CLUT PROMs, and
//!   256-entry split-byte `xBGR_444` palette RAM)
//!
//! Hardware architecture and ROM manifests derived from audited MAME `mame0289`
//! (`src/mame/seibu/airraid.cpp`, `src/mame/seibu/airraid_dev.cpp`,
//! `src/mame/seibu/airraid_dev.h` [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{CoinImpulse, bitswap8, decode_gfx_layout, rg_b_444_to_rgba, xbgr444_to_rgba};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "seibu_airraid";

/// Static driver factory for *Air Raid* / *Cross Shooter* / *Fail Gate*.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seibu Kaihatsu Air Raid / Cross Shooter / Fail Gate (Z80)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: usize = 16;
const TOTAL_SCANLINES: u32 = 256;
const REFRESH_HZ: f64 = 60.0;

const MAIN_CLOCK_HZ: u32 = 6_000_000;
const SOUND_CLOCK_HZ: u32 = 3_579_545;

const SCREEN_SPEC: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const NO_DUMP_OPT: RomFlags = RomFlags::NO_DUMP.with(RomFlags::OPTIONAL);
const NO_DUMP_OPT_SKIP1: RomFlags =
    RomFlags::NO_DUMP.with(RomFlags::OPTIONAL).with(RomFlags::SKIP_1);

const SHARED_AUDIO_AIRRAID: &[RomEntry] = &[
    RomEntry {
        name: "5.6f",
        size: 0x2000,
        crc32: 0x30BE_398C,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.7f",
        size: 0x8000,
        crc32: 0x3CD7_15B4,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

const SHARED_TX_CLUT_AIRRAID: &[RomEntry] = &[RomEntry {
    name: "63s281.d16",
    size: 0x0100,
    crc32: 0x0B8B_914B,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

const AIRRAID_UNDUMPED_BG_MAP: &[RomEntry] = &[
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
];

const AIRRAID_UNDUMPED_BG_GFX: &[RomEntry] = &[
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
];

const AIRRAID_UNDUMPED_BG_CLUT: &[RomEntry] =
    &[RomEntry { name: "bg_clut", size: 0x0100, crc32: 0, offset: 0x0000, flags: NO_DUMP_OPT }];

const AIRRAID_UNDUMPED_FG_MAP: &[RomEntry] = &[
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
];

const AIRRAID_UNDUMPED_FG_GFX: &[RomEntry] = &[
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
];

const AIRRAID_UNDUMPED_FG_CLUT: &[RomEntry] =
    &[RomEntry { name: "fg_clut", size: 0x0100, crc32: 0, offset: 0x0000, flags: NO_DUMP_OPT }];

const AIRRAID_UNDUMPED_SPR_GFX: &[RomEntry] = &[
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
];

const AIRRAID_UNDUMPED_SPR_CLUT: &[RomEntry] =
    &[RomEntry { name: "spr_clut", size: 0x0100, crc32: 0, offset: 0x0000, flags: NO_DUMP_OPT }];

static AIRRAID_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.16j",
            size: 0x8000,
            crc32: 0x7AC2_CEDF,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "2.19j",
            size: 0x1_0000,
            crc32: 0x842A_E6C2,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: SHARED_AUDIO_AIRRAID,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0200,
        fill_byte: 0x00,
        entries: &[
            RomEntry { name: "pr.c19", size: 0x0100, crc32: 0, offset: 0x0000, flags: NO_DUMP_OPT },
            RomEntry {
                name: "6308.a13",
                size: 0x0100,
                crc32: 0,
                offset: 0x0100,
                flags: NO_DUMP_OPT,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3.13e",
            size: 0x2000,
            crc32: 0x672E_C0E8,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: SHARED_TX_CLUT_AIRRAID,
    },
    RomRegionDesc {
        name: "airraid_vid:bg_map",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_BG_MAP,
    },
    RomRegionDesc {
        name: "airraid_vid:bg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_BG_GFX,
    },
    RomRegionDesc {
        name: "airraid_vid:bg_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: AIRRAID_UNDUMPED_BG_CLUT,
    },
    RomRegionDesc {
        name: "airraid_vid:fg_map",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_FG_MAP,
    },
    RomRegionDesc {
        name: "airraid_vid:fg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_FG_GFX,
    },
    RomRegionDesc {
        name: "airraid_vid:fg_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: AIRRAID_UNDUMPED_FG_CLUT,
    },
    RomRegionDesc {
        name: "airraid_vid:spr_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_SPR_GFX,
    },
    RomRegionDesc {
        name: "airraid_vid:spr_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: AIRRAID_UNDUMPED_SPR_CLUT,
    },
];

static CSHOOTER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.k19",
            size: 0x8000,
            crc32: 0x7141_8952,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "2.k20",
            size: 0x1_0000,
            crc32: 0x5812_FE72,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: SHARED_AUDIO_AIRRAID,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0200,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "82s129.c19",
                size: 0x0100,
                crc32: 0xDCD4_E66D,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "63s281.a13",
                size: 0x0100,
                crc32: 0x208D_17CA,
                offset: 0x0100,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3.13e",
            size: 0x2000,
            crc32: 0x704C_26D7,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: SHARED_TX_CLUT_AIRRAID,
    },
    RomRegionDesc {
        name: "airraid_vid:bg_map",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_BG_MAP,
    },
    RomRegionDesc {
        name: "airraid_vid:bg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_BG_GFX,
    },
    RomRegionDesc {
        name: "airraid_vid:bg_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: AIRRAID_UNDUMPED_BG_CLUT,
    },
    RomRegionDesc {
        name: "airraid_vid:fg_map",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_FG_MAP,
    },
    RomRegionDesc {
        name: "airraid_vid:fg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_FG_GFX,
    },
    RomRegionDesc {
        name: "airraid_vid:fg_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: AIRRAID_UNDUMPED_FG_CLUT,
    },
    RomRegionDesc {
        name: "airraid_vid:spr_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: AIRRAID_UNDUMPED_SPR_GFX,
    },
    RomRegionDesc {
        name: "airraid_vid:spr_clut",
        total_size: 0x0100,
        fill_byte: 0x40,
        entries: AIRRAID_UNDUMPED_SPR_CLUT,
    },
];

static FAILGATE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "fail.k19",
            size: 0x8000,
            crc32: 0xB8ED_4B0D,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "maindata",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "fail.k20",
            size: 0x1_0000,
            crc32: 0x8931_32A0,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "fail.f6",
                size: 0x2000,
                crc32: 0x9CB6_E402,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "fail.f7",
                size: 0x8000,
                crc32: 0x9D74_085E,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_gfx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "fail.f11",
            size: 0x2000,
            crc32: 0x8450_47D0,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:tx_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "fail.d16",
            size: 0x0100,
            crc32: 0xC784_CC55,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:bg_map",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "back1.fail.1c",
            size: 0x4_0000,
            crc32: 0xDE6B_B59B,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:bg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "back1.fail.1b",
            size: 0x4_0000,
            crc32: 0x0421_B0F7,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:bg_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "back1.fail.2b",
            size: 0x0100,
            crc32: 0x36EE_AD99,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:fg_map",
        total_size: 0x1_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "back0.fail.1c",
            size: 0x1_0000,
            crc32: 0x71AA_E804,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:fg_gfx",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "back0.fail.1b",
            size: 0x4_0000,
            crc32: 0xA800_66D6,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:fg_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "back0.fail.2b",
            size: 0x0100,
            crc32: 0xDBB1_709F,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:spr_gfx",
        total_size: 0x2_0000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "obj.fail.1a",
            size: 0x2_0000,
            crc32: 0xB32F_1357,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "airraid_vid:spr_clut",
        total_size: 0x0100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "obj.fail.2a",
            size: 0x0100,
            crc32: 0x5D11_F0DE,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
];

static ROM_AIRRAID: RomSetDesc = RomSetDesc {
    shortname: "airraid",
    parent: None,
    bios: None,
    description: "Air Raid (Single PCB)",
    year: "1987",
    manufacturer: "Seibu Kaihatsu",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AIRRAID_REGIONS,
};

static ROM_CSHOOTER: RomSetDesc = RomSetDesc {
    shortname: "cshooter",
    parent: Some("airraid"),
    bios: None,
    description: "Cross Shooter (Single PCB)",
    year: "1987",
    manufacturer: "Seibu Kaihatsu (J.K.H. license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CSHOOTER_REGIONS,
};

static ROM_FAILGATE: RomSetDesc = RomSetDesc {
    shortname: "failgate",
    parent: None,
    bios: None,
    description: "Fail Gate",
    year: "1991",
    manufacturer: "Success (Seibu Kaihatsu license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_SPEC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FAILGATE_REGIONS,
};

/// All static ROM set manifests supported by the *Air Raid* / *Cross Shooter* / *Fail Gate* driver.
pub const ROM_SETS: &[&RomSetDesc] = &[&ROM_AIRRAID, &ROM_CSHOOTER, &ROM_FAILGATE];

/// Reusable Seibu Air Raid / Cross Shooter custom video hardware (`airraid_dev.cpp`).
///
/// Shared by `airraid.rs` (*Air Raid*, *Cross Shooter*, *Fail Gate*) and
/// `stfight.rs` (*Cross Shooter* on Taito dual-PCB hardware).
pub(crate) struct AirraidVideo {
    tx_tiles: Vec<u8>,
    tx_count: usize,
    bg_tiles: Vec<u8>,
    bg_count: usize,
    fg_tiles: Vec<u8>,
    fg_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,

    bg_map: Vec<u8>,
    fg_map: Vec<u8>,
    tx_clut: [u8; 0x100],
    bg_clut: [u8; 0x100],
    fg_clut: [u8; 0x100],
    spr_clut: [u8; 0x100],

    pub(crate) hw: u8,
    pub(crate) vregs: [u8; 0x10],
    pub(crate) txram: Vec<u8>,      // 0x800 bytes
    pub(crate) sprite_ram: Vec<u8>, // 0x200 bytes
    pub(crate) pal_lo: [u8; 0x100],
    pub(crate) pal_hi: [u8; 0x100],
    pub(crate) xbrg_palette: bool,
    palette: [[u8; 4]; 0x100],
    temp_layer: Vec<u8>,
}

impl AirraidVideo {
    /// Builds an [`AirraidVideo`] instance from loaded ROM regions prefixed with `prefix`
    /// (typically `"airraid_vid:"`).
    pub(crate) fn from_rom_set(rom_set: &LoadedRomSet, prefix: &str) -> Result<Self, String> {
        let get_opt = |suffix: &str, default_len: usize, fill: u8| -> Vec<u8> {
            let name = format!("{prefix}{suffix}");
            rom_set.region(&name).map_or_else(|| vec![fill; default_len], <[u8]>::to_vec)
        };
        let get_clut = |suffix: &str, fill: u8| -> [u8; 0x100] {
            let name = format!("{prefix}{suffix}");
            let mut out = [fill; 0x100];
            if let Some(src) = rom_set.region(&name) {
                let n = src.len().min(0x100);
                out[..n].copy_from_slice(&src[..n]);
            }
            out
        };

        let tx_raw = get_opt("tx_gfx", 0x2000, 0);
        let bg_raw = get_opt("bg_gfx", 0x4_0000, 0);
        let fg_raw = get_opt("fg_gfx", 0x4_0000, 0);
        let spr_raw = get_opt("spr_gfx", 0x4_0000, 0);
        let bg_map = get_opt("bg_map", 0x4_0000, 0);
        let fg_map = get_opt("fg_map", 0x4_0000, 0);

        let tx_count = tx_raw.len() / 16;
        let tx_tiles = decode_gfx_layout(
            &tx_raw,
            8,
            8,
            tx_count,
            &[0, 4],
            &[8, 9, 10, 11, 0, 1, 2, 3],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        let x16 = [0, 1, 2, 3, 16, 17, 18, 19, 512, 513, 514, 515, 528, 529, 530, 531];
        let y16 = [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
        let bg_count = bg_raw.len() / 128;
        let bg_tiles =
            decode_gfx_layout(&bg_raw, 16, 16, bg_count, &[0, 4, 8, 12], &x16, &y16, 1024);

        let fg_count = fg_raw.len() / 128;
        let fg_tiles =
            decode_gfx_layout(&fg_raw, 16, 16, fg_count, &[0, 4, 8, 12], &x16, &y16, 1024);

        let spr_count = spr_raw.len() / 128;
        let spr_tiles =
            decode_gfx_layout(&spr_raw, 16, 16, spr_count, &[0, 4, 8, 12], &x16, &y16, 1024);

        Ok(Self {
            tx_tiles,
            tx_count,
            bg_tiles,
            bg_count,
            fg_tiles,
            fg_count,
            spr_tiles,
            spr_count,
            bg_map,
            fg_map,
            tx_clut: get_clut("tx_clut", 0x40),
            bg_clut: get_clut("bg_clut", 0x40),
            fg_clut: get_clut("fg_clut", 0x40),
            spr_clut: get_clut("spr_clut", 0x40),
            hw: 0x09,
            vregs: [0; 0x10],
            txram: vec![0; 0x800],
            sprite_ram: vec![0; 0x200],
            pal_lo: [0; 0x100],
            pal_hi: [0; 0x100],
            xbrg_palette: false,
            palette: [[0, 0, 0, 0xFF]; 0x100],
            temp_layer: vec![0; (SCREEN_W * SCREEN_H) as usize],
        })
    }

    pub(crate) fn reset(&mut self) {
        self.hw = 0x09;
        self.vregs.fill(0);
        self.txram.fill(0);
        self.sprite_ram.fill(0);
        self.pal_lo.fill(0);
        self.pal_hi.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
    }

    #[inline]
    fn decode_pal_entry(&self, lo: u8, hi: u8) -> [u8; 4] {
        if self.xbrg_palette {
            rg_b_444_to_rgba(lo, hi)
        } else {
            xbgr444_to_rgba(u16::from(lo) | (u16::from(hi) << 8))
        }
    }

    pub(crate) fn write_pal_lo(&mut self, idx: usize, val: u8) {
        let i = idx & 0xFF;
        self.pal_lo[i] = val;
        self.palette[i] = self.decode_pal_entry(self.pal_lo[i], self.pal_hi[i]);
    }

    pub(crate) fn write_pal_hi(&mut self, idx: usize, val: u8) {
        let i = idx & 0xFF;
        self.pal_hi[i] = val;
        self.palette[i] = self.decode_pal_entry(self.pal_lo[i], self.pal_hi[i]);
    }

    pub(crate) fn rebuild_palette(&mut self) {
        for i in 0..0x100 {
            self.palette[i] = self.decode_pal_entry(self.pal_lo[i], self.pal_hi[i]);
        }
    }

    #[inline]
    fn dm_getscroll(&self, n: usize) -> u16 {
        let lo_raw = u16::from(self.vregs[n]);
        let hi_raw = u16::from(self.vregs[n - 1]);
        let lo = ((lo_raw << 1) & 0xFF) + u16::from((lo_raw & 0x80) != 0);
        let hi = ((hi_raw << 4) | (hi_raw << 12)) & 0xFF00;
        lo.wrapping_add(hi)
    }

    #[inline]
    fn bg_scan(col: usize, row: usize) -> usize {
        ((row & 0x0F) * 0x10)
            + (col & 0x0F)
            + (((col & 0x7F0) >> 4) * 0x100)
            + (((row & 0x30) >> 4) * 0x8000)
    }

    #[inline]
    fn fg_scan(col: usize, row: usize) -> usize {
        ((row & 0x0F) * 0x10)
            + (col & 0x0F)
            + (((col & 0x0F0) >> 4) * 0x100)
            + (((row & 0x1F0) >> 4) * 0x1000)
    }

    fn mix_layer(&self, fb: &mut Framebuffer, clut: &[u8; 0x100], base: usize) {
        let rgba = fb.rgba_mut();
        for (i, &pix) in self.temp_layer.iter().enumerate() {
            let real = clut[usize::from(pix)];
            if (real & 0x40) == 0 {
                let cidx = ((usize::from(real & 0x3F)) + base) & 0xFF;
                let off = i * 4;
                rgba[off..off + 4].copy_from_slice(&self.palette[cidx]);
            }
        }
    }

    pub(crate) fn render(&mut self, fb: &mut Framebuffer) {
        let fb_w = SCREEN_W as usize;
        let fb_h = SCREEN_H as usize;
        fb.clear(self.palette[0x80]);

        // Layer 1: BG tilemap (2048x64 tiles, 16x16), enabled when bit 2 == 0.
        if (self.hw & 0x04) == 0 && self.bg_count > 0 && self.bg_map.len() >= 2 {
            let scroll_x = usize::from(self.dm_getscroll(0x02));
            let scroll_y = usize::from(
                self.dm_getscroll(0x06).wrapping_add(u16::from((self.hw & 0xC0) >> 6) * 256),
            );
            let map_entries = self.bg_map.len() / 2;
            for sy in 0..fb_h {
                let wy = (sy + VIS_Y0 + scroll_y) & 0x03FF; // 64 * 16 = 1024
                let row = wy >> 4;
                let py = wy & 0x0F;
                let dst_row = sy * fb_w;
                for sx in 0..fb_w {
                    let wx = (sx + scroll_x) & 0x7FFF; // 2048 * 16 = 32768
                    let col = wx >> 4;
                    let px = wx & 0x0F;
                    let tidx = Self::bg_scan(col, row) % map_entries;
                    let attr = self.bg_map[tidx * 2];
                    let lo = self.bg_map[tidx * 2 + 1];
                    let code = (usize::from(lo) | (usize::from(attr & 0x70) << 4)) % self.bg_count;
                    let color = attr & 0x0F;
                    let pen = self.bg_tiles[code * 256 + py * 16 + px] & 0x0F;
                    self.temp_layer[dst_row + sx] = (color << 4) | pen;
                }
            }
            self.mix_layer(fb, &self.bg_clut, 0x80);
        }

        // Layer 2: FG tilemap (256x128 tiles, 16x16), enabled when bit 1 == 0.
        if (self.hw & 0x02) == 0 && self.fg_count > 0 && self.fg_map.len() >= 2 {
            let scroll_x = usize::from(self.dm_getscroll(0x0A));
            let scroll_y = usize::from(self.dm_getscroll(0x0E));
            let map_entries = self.fg_map.len() / 2;
            for sy in 0..fb_h {
                let wy = (sy + VIS_Y0 + scroll_y) & 0x07FF; // 128 * 16 = 2048
                let row = wy >> 4;
                let py = wy & 0x0F;
                let dst_row = sy * fb_w;
                for sx in 0..fb_w {
                    let wx = (sx + scroll_x) & 0x0FFF; // 256 * 16 = 4096
                    let col = wx >> 4;
                    let px = wx & 0x0F;
                    let tidx = Self::fg_scan(col, row) % map_entries;
                    let attr = self.fg_map[tidx * 2];
                    let lo = self.fg_map[tidx * 2 + 1];
                    let code = (usize::from(lo) | (usize::from(attr & 0x70) << 4)) % self.fg_count;
                    let color = attr & 0x0F;
                    let pen = self.fg_tiles[code * 256 + py * 16 + px] & 0x0F;
                    self.temp_layer[dst_row + sx] = (color << 4) | pen;
                }
            }
            self.mix_layer(fb, &self.fg_clut, 0x00);
        }

        // Layer 3: Sprites (16x16), enabled when bit 0 != 0.
        if (self.hw & 0x01) != 0 && self.spr_count > 0 {
            self.temp_layer.fill(0);
            let mut i = self.sprite_ram.len().saturating_sub(4);
            loop {
                let attr = self.sprite_ram[i + 1];
                if (attr & 0x80) == 0 {
                    let code = (usize::from(self.sprite_ram[i]) | (usize::from(attr & 0x70) << 4))
                        % self.spr_count;
                    let color = attr & 0x0F;
                    let sx = i32::from(self.sprite_ram[i + 3]);
                    let sy = i32::from(self.sprite_ram[i + 2]) - VIS_Y0 as i32;
                    let src_base = code * 256;
                    for py in 0..16usize {
                        let dy = sy + py as i32;
                        if dy < 0 || dy >= fb_h as i32 {
                            continue;
                        }
                        let dst_row = (dy as usize) * fb_w;
                        let src_row = src_base + py * 16;
                        for px in 0..16usize {
                            let dx = sx + px as i32;
                            if dx < 0 || dx >= fb_w as i32 {
                                continue;
                            }
                            let pen = self.spr_tiles[src_row + px] & 0x0F;
                            if pen != 0 {
                                self.temp_layer[dst_row + dx as usize] = (color << 4) | pen;
                            }
                        }
                    }
                }
                if i < 4 {
                    break;
                }
                i -= 4;
            }
            self.mix_layer(fb, &self.spr_clut, 0x40);
        }

        // Layer 4: Text overlay (32x32 8x8 2bpp tiles), enabled when bit 3 != 0.
        if (self.hw & 0x08) != 0 && self.tx_count > 0 {
            self.temp_layer.fill(0);
            for row in 0..32usize {
                let sy0 = (row * 8) as i32 - VIS_Y0 as i32;
                if sy0 + 8 <= 0 || sy0 >= fb_h as i32 {
                    continue;
                }
                for col in 0..32usize {
                    let tidx = row * 32 + col;
                    let code_byte = self.txram[tidx * 2];
                    let attr = self.txram[tidx * 2 + 1];
                    let color = attr & 0x0F;
                    let code = ((usize::from(code_byte) << 1) | usize::from((attr & 0x20) >> 5))
                        % self.tx_count;
                    let src_base = code * 64;
                    let sx0 = col * 8;
                    for py in 0..8usize {
                        let dy = sy0 + py as i32;
                        if dy < 0 || dy >= fb_h as i32 {
                            continue;
                        }
                        let dst_row = (dy as usize) * fb_w;
                        let src_row = src_base + py * 8;
                        for px in 0..8usize {
                            let dx = sx0 + px;
                            if dx < fb_w {
                                let pen = self.tx_tiles[src_row + px] & 0x03;
                                self.temp_layer[dst_row + dx] = (color << 2) | pen;
                            }
                        }
                    }
                }
            }
            self.mix_layer(fb, &self.tx_clut, 0xC0);
        }
    }
}

impl Stateful for AirraidVideo {
    fn state(&mut self, io: &mut StateIo) {
        self.hw.state(io);
        self.vregs.state(io);
        self.txram.state(io);
        self.sprite_ram.state(io);
        self.pal_lo.state(io);
        self.pal_hi.state(io);
        if io.loading() {
            self.rebuild_palette();
        }
    }
}

fn decrypt_airraid_main_rom(raw: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let len = raw.len().min(0x8000);
    let mut opcodes = vec![0u8; len];
    let mut data = vec![0u8; len];
    for a in 0..len {
        let mut op = raw[a];
        if ((a >> 5) & 1) != 0 && ((a >> 3) & 1) == 0 {
            op ^= 0x40;
        }
        if ((a >> 10) & 1) != 0 && ((a >> 9) & 1) == 0 && ((a >> 3) & 1) != 0 {
            op ^= 0x20;
        }
        if (((a >> 10) ^ (a >> 9)) & 1) != 0 && ((a >> 1) & 1) != 0 {
            op ^= 0x02;
        }
        if ((a >> 9) & 1) != 0 || ((a >> 5) & 1) == 0 || ((a >> 3) & 1) != 0 {
            op = bitswap8(op, 7, 6, 1, 4, 3, 2, 5, 0);
        }
        opcodes[a] = op;

        let mut dat = raw[a];
        if ((a >> 5) & 1) != 0 {
            dat ^= 0x40;
        }
        if ((a >> 9) & 1) != 0 || ((a >> 5) & 1) == 0 {
            dat = bitswap8(dat, 7, 6, 1, 4, 3, 2, 5, 0);
        }
        data[a] = dat;
    }
    (opcodes, data)
}

struct AirraidBus {
    is_failgate: bool,
    main_opcodes: Vec<u8>,
    main_data_rom: Vec<u8>,
    bank_rom: Vec<u8>,

    main_ram: Vec<u8>, // 0xE000..=0xFDFF (0x1E00 bytes)
    main_bank: u8,
    pending_irq: Option<u8>,

    video: AirraidVideo,
    sound: SeibuSound,
    coin1: CoinImpulse,
    coin2: CoinImpulse,

    input: FrameInput,
    cfg: DriverConfig,
}

impl AirraidBus {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.main_bank = 0;
        self.pending_irq = None;
        self.video.reset();
        self.sound.reset();
        self.coin1.reset();
        self.coin2.reset();
    }

    fn read_in0(&self, idx: usize) -> u8 {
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

    fn read_in2(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x10;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x20;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.is_failgate {
            let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { 0xFF };
            if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                v &= !0x02;
            }
            v
        } else {
            // Default: 1 coin slot (0x01), Service off (0x02), Demo Sounds On (0x00),
            // Coinage 1C/1C (0x38), unused bits 6..7 high (0xC0) -> 0xFB.
            let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { 0xFB };
            if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                v &= !0x02;
            }
            v
        }
    }

    fn read_dsw2(&self) -> u8 {
        if self.is_failgate {
            if self.input.dip_b != 0 { self.input.dip_b } else { 0xFF }
        } else {
            let mut v = if self.input.dip_b != 0 { self.input.dip_b } else { 0xFF };
            match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy => v = (v & !0x03) | 0x03,
                Difficulty::Normal => v = (v & !0x03) | 0x02,
                Difficulty::Hard => v = (v & !0x03) | 0x01,
                Difficulty::Hardest => v &= !0x03,
            }
            v
        }
    }
}

impl Z80Bus for AirraidBus {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            self.main_opcodes.get(usize::from(address)).copied().unwrap_or(0xFF)
        } else {
            self.read(address, at)
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                self.main_data_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x8000..=0xBFFF => {
                let bank = usize::from(self.main_bank & 3);
                let idx = bank * 0x4000 + usize::from(address - 0x8000);
                self.bank_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xC000 => self.read_in0(0),
            0xC001 => self.read_in0(1),
            0xC002 => self.read_in2(),
            0xC003 => self.read_dsw2(),
            0xC004 => self.read_dsw1(),
            0xD000..=0xD7FF => self.video.txram[usize::from(address - 0xD000)],
            0xD800..=0xD8FF => self.video.pal_lo[usize::from(address - 0xD800)],
            0xDA00..=0xDAFF => self.video.pal_hi[usize::from(address - 0xDA00)],
            0xDC00..=0xDC0F => self.video.vregs[usize::from(address - 0xDC00)],
            0xDE00..=0xDE0F => self.sound.main_r((address - 0xDE00) as u8),
            0xE000..=0xFDFF => self.main_ram[usize::from(address - 0xE000)],
            0xFE00..=0xFFFF => self.video.sprite_ram[usize::from(address - 0xFE00)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xD000..=0xD7FF => self.video.txram[usize::from(address - 0xD000)] = value,
            0xD800..=0xD8FF => self.video.write_pal_lo(usize::from(address - 0xD800), value),
            0xDA00..=0xDAFF => self.video.write_pal_hi(usize::from(address - 0xDA00), value),
            0xDC00..=0xDC0F => self.video.vregs[usize::from(address - 0xDC00)] = value,
            0xDC11 => {
                self.main_bank = (value >> 4) & 3;
                self.video.hw = value & 0xCF;
            }
            0xDE00..=0xDE0F => self.sound.main_w((address - 0xDE00) as u8, value),
            0xE000..=0xFDFF => self.main_ram[usize::from(address - 0xE000)] = value,
            0xFE00..=0xFFFF => self.video.sprite_ram[usize::from(address - 0xFE00)] = value,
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
        self.pending_irq.is_some()
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.pending_irq.take().unwrap_or(0xFF)
    }
}

/// *Air Raid* / *Cross Shooter* / *Fail Gate* arcade board driver.
pub struct AirraidBoard {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    bus: AirraidBus,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_rem: f64,
    cpu_rem: f64,
    snd_rem: f64,
    audio_out: Vec<i16>,
}

impl AirraidBoard {
    /// Creates a new *Air Raid* / *Cross Shooter* / *Fail Gate* board driver.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_failgate = rom_set.desc.shortname == "failgate";
        let main_raw = rom_set.require_region("maincpu")?;
        let bank_rom = rom_set.require_region("maindata")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();

        let (main_opcodes, main_data_rom) = if is_failgate {
            let rom = main_raw[..main_raw.len().min(0x8000)].to_vec();
            (rom.clone(), rom)
        } else {
            decrypt_airraid_main_rom(main_raw)
        };

        let video = AirraidVideo::from_rom_set(rom_set, "airraid_vid:")?;
        let sound = SeibuSound::new(
            SOUND_CLOCK_HZ,
            audio_rom,
            true,
            false,
            SeibuFm::ym2151(SOUND_CLOCK_HZ),
            SeibuSample::None,
        );

        let bus = AirraidBus {
            is_failgate,
            main_opcodes,
            main_data_rom,
            bank_rom,
            main_ram: vec![0; 0x1E00],
            main_bank: 0,
            pending_irq: None,
            video,
            sound,
            coin1: CoinImpulse::default(),
            coin2: CoinImpulse::default(),
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            cpu: crate::z80::power_on(),
            bus,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_rem: 0.0,
            cpu_rem: 0.0,
            snd_rem: 0.0,
            audio_out: Vec::new(),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for AirraidBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.bus.is_failgate {
            "Z80 @ 6 MHz + Seibu Sound (Z80 + SEI80BU + YM2151 @ 3.58 MHz)".to_string()
        } else {
            "Encrypted Z80 @ 6 MHz + Seibu Sound (Z80 + SEI80BU + YM2151 @ 3.58 MHz)".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        let c1 = self.bus.coin1.update(input.pads[0].has(ArcadePad::COIN), 4);
        let c2 = self.bus.coin2.update(input.pads[1].has(ArcadePad::COIN), 4);
        // COIN port bits 0..1 active high, bits 2..7 active low (idle 0xFC).
        self.bus.sound.set_raw_coin_port(0xFC | u8::from(c1) | (u8::from(c2) << 1));
        self.bus.sound.begin_frame();

        let speed_scale = f64::from(self.bus.cfg.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let cpu_per_line =
            (f64::from(MAIN_CLOCK_HZ) * speed_scale) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));
        let snd_per_line = f64::from(SOUND_CLOCK_HZ) / (REFRESH_HZ * f64::from(TOTAL_SCANLINES));

        for line in 0..TOTAL_SCANLINES {
            if line == 0 {
                self.bus.pending_irq = Some(0xCF); // RST 08h
            } else if line == 240 {
                self.bus.pending_irq = Some(0xD7); // RST 10h
            }

            self.cpu_rem += cpu_per_line;
            let cpu_cycles = self.cpu_rem as u64;
            self.cpu_rem -= cpu_cycles as f64;
            if cpu_cycles > 0 {
                let target = self.cpu.cycles().saturating_add(cpu_cycles);
                self.cpu.run(&mut self.bus, target);
            }

            self.snd_rem += snd_per_line;
            let snd_cycles = self.snd_rem as u32;
            self.snd_rem -= f64::from(snd_cycles);
            if snd_cycles > 0 {
                self.bus.sound.step_cycles(snd_cycles, render_audio);
            }
        }

        if render_video {
            self.bus.video.render(&mut self.fb);
        }

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.audio_rem;
        let out_frames = exact_samples as usize;
        self.audio_rem = exact_samples - out_frames as f64;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.bus.sound.mix_into(&mut self.mixer, 0.50, 0.0);
        }
        let samples = self.mixer.finish_frame(false);
        self.audio_out.clear();
        self.audio_out.extend_from_slice(samples);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.bus.reset();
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
        self.bus.cfg = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ARRD", 1, |io, _| {
            self.cpu.state(io);
            self.bus.main_ram.state(io);
            self.bus.main_bank.state(io);
            let mut has_irq = self.bus.pending_irq.is_some();
            let mut irq_vec = self.bus.pending_irq.unwrap_or(0);
            has_irq.state(io);
            irq_vec.state(io);
            if io.loading() {
                self.bus.pending_irq = if has_irq { Some(irq_vec) } else { None };
            }
            self.bus.video.state(io);
            self.bus.sound.state(io);
            self.bus.coin1.state(io);
            self.bus.coin2.state(io);
            self.mixer.state(io);
            self.audio_rem.state(io);
            self.cpu_rem.state(io);
            self.snd_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.main_ram)
    }
}

/// Registry constructor for [`AirraidBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AirraidBoard::new(rom_set, config)?))
}
