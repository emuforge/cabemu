//! Data East / Wood Place King of Boxer / Ring King (`kingofb`) arcade board driver.
//!
//! Hardware summary (from audited MAME `mame0289` `src/mame/dataeast/kingofb.cpp` and
//! `src/emu/video/resnet.cpp`, `BSD-3-Clause`):
//! - Four Zilog Z80 CPUs @ 4.0 MHz (`maincpu`, `video`, `sprite`, `audiocpu`) with shared RAM
//!   windows (`main_video`, `main_sprite`), VBlank-gated shared NMI, and hold-line IRQs.
//! - Sound hardware: General Instrument AY-3-8910 @ 1.5 MHz (`forge-ym2149`) with command latch
//!   on Port A + 8-bit R2R DAC driven by a 6000 Hz audio NMI clock.
//! - Video: 256x224 visible (`256x256` raw, Y `16..240`, 60 Hz, `ROT90`), 16x16 3bpp vertically
//!   scrolling background tilemap, 256 16x16 3bpp sprites, 32x32 8x8 1bpp foreground text layer,
//!   and resistor-weighted 256-entry color PROM palette + 8 direct RGB foreground colors.
//! - Covers all 6 sets across both PCB revisions:
//!   - `KingOfB` hardware: `kingofb`, `kingofbj`, `ringkingw`, `ringking3`
//!   - `RingKing` hardware: `ringking`, `ringking2`

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as BusZ80, Cpu as CpuZ80};

use crate::dataeast::shared::{DecodedGfx, bitswap16};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East / Wood Place King of Boxer / Ring King hardware.
pub const DRIVER_ID: &str = "deco_kingofb";

/// Driver factory registered in the static `cab-drivers` catalog.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East / Wood Place King of Boxer / Ring King (4x Z80 + AY-3-8910 + DAC)",
    create: create_driver,
};

const CPU_HZ: u64 = 4_000_000;
const AY_HZ: u64 = 1_500_000;
const AUDIO_NMI_HZ: u32 = 6_000;
const REFRESH_HZ: u32 = 60;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y_START: i32 = 16;

// One sub-slice per 44.1 kHz audio output sample (735 slices per 60 Hz frame):
// gives 90-cycle lockstep sync across all 4 Z80s and exact 44.1 kHz AY + DAC sampling.
const SLICES_PER_FRAME: u32 = DEFAULT_SAMPLE_RATE / REFRESH_HZ; // 735
// MAME VBlank time is 2500 us out of 16667 us (~110 slices at 735 slices/frame).
const VBLANK_START_SLICE: u32 = SLICES_PER_FRAME - 110; // 625

const KINGOFB_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ as f64,
    orientation: Orientation::Rotate90,
};

// ---------------------------------------------------------------------------
// ROM set manifests (6 sets: kingofb, kingofbj, ringkingw, ringking, ringking2, ringking3)
// ---------------------------------------------------------------------------

static KINGOFB_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "22.d9",
        size: 0x4000,
        crc32: 0x6220_bfa2,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "23.e9",
        size: 0x4000,
        crc32: 0x5782_fdd8,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
];

static KINGOFB_VIDEO: &[RomEntry] = &[RomEntry {
    name: "21.b9",
    size: 0x4000,
    crc32: 0x3fb3_9489,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static KINGOFB_SPRITE_CPU: &[RomEntry] = &[RomEntry {
    name: "17.j9",
    size: 0x2000,
    crc32: 0x379f_4f84,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static KINGOFB_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "18.f4",
        size: 0x4000,
        crc32: 0xc057_e28e,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "19.h4",
        size: 0x4000,
        crc32: 0x0602_53dd,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.j4",
        size: 0x4000,
        crc32: 0x64c1_37a4,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static KINGOFB_CHARS: &[RomEntry] = &[RomEntry {
    name: "13.d14",
    size: 0x2000,
    crc32: 0xe36d_4f4f,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static KINGOFBJ_CHARS: &[RomEntry] = &[RomEntry {
    name: "13.d14",
    size: 0x2000,
    crc32: 0x988a_77bf,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static KINGOFB_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "1.b1",
        size: 0x4000,
        crc32: 0xce65_80af,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.b4",
        size: 0x4000,
        crc32: 0xcf74_ea50,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.b7",
        size: 0x4000,
        crc32: 0xd8b5_3975,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.b3",
        size: 0x4000,
        crc32: 0x4ab5_06d2,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.b5",
        size: 0x4000,
        crc32: 0xecf9_5a2c,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.b8",
        size: 0x4000,
        crc32: 0x8200_cb2b,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
];

static KINGOFBJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "1.b1",
        size: 0x4000,
        crc32: 0x7b6f_390e,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.b4",
        size: 0x4000,
        crc32: 0xcf74_ea50,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.b7",
        size: 0x4000,
        crc32: 0xd8b5_3975,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2.b3",
        size: 0x4000,
        crc32: 0x4ab5_06d2,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.b5",
        size: 0x4000,
        crc32: 0xecf9_5a2c,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.b8",
        size: 0x4000,
        crc32: 0x8200_cb2b,
        offset: 0x14000,
        flags: RomFlags::NONE,
    },
];

static KINGOFB_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "7.d1",
        size: 0x2000,
        crc32: 0x3d47_2a22,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.d4",
        size: 0x2000,
        crc32: 0xcc00_2ea9,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.d7",
        size: 0x2000,
        crc32: 0x23c1_b3ee,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.d3",
        size: 0x2000,
        crc32: 0xd6b1_b8fe,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.d5",
        size: 0x2000,
        crc32: 0xfce7_1e5a,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.d8",
        size: 0x2000,
        crc32: 0x3f68_b991,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
];

static RINGKINGW_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "7.d1",
        size: 0x2000,
        crc32: 0x019a_88b0,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.d4",
        size: 0x2000,
        crc32: 0xbfdc_741a,
        offset: 0x02000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.d7",
        size: 0x2000,
        crc32: 0x3cc7_bdc5,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.d3",
        size: 0x2000,
        crc32: 0x65f1_281b,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.d5",
        size: 0x2000,
        crc32: 0xaf50_13e7,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.d8",
        size: 0x2000,
        crc32: 0x1f66_54d6,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
];

static KINGOFB_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "vb14_col.bin",
        size: 0x0100,
        crc32: 0xc58e_5121,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vb15_col.bin",
        size: 0x0100,
        crc32: 0x5ab0_6f25,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vb16_col.bin",
        size: 0x0100,
        crc32: 0x1171_743f,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KINGOFB_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "pal12h6-vh02.bin",
        size: 0x0034,
        crc32: 0x6cc0_fdf2,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal14h4-vh07.bin",
        size: 0x003c,
        crc32: 0x7e59_d45a,
        offset: 0x0100,
        flags: RomFlags::OPTIONAL,
    },
];

static RINGKINGW_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "15.d9",
        size: 0x4000,
        crc32: 0x8263_f517,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.e9",
        size: 0x4000,
        crc32: 0xdaad_d700,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
];

static RINGKINGW_VIDEO: &[RomEntry] = &[RomEntry {
    name: "14.b9",
    size: 0x4000,
    crc32: 0x76a7_3c95,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKINGW_USER1: &[RomEntry] = &[
    RomEntry {
        name: "prom2.bin",
        size: 0x0400,
        crc32: 0x8ce3_4029,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom3.bin",
        size: 0x0400,
        crc32: 0x54cf_e913,
        offset: 0x0400,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "prom1.bin",
        size: 0x0400,
        crc32: 0x913f_5975,
        offset: 0x0800,
        flags: RomFlags::NONE,
    },
];

static RINGKING_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cx13.9f",
        size: 0x8000,
        crc32: 0x93e3_8c02,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx14.11f",
        size: 0x4000,
        crc32: 0xa435_acb0,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static RINGKING_VIDEO: &[RomEntry] = &[RomEntry {
    name: "cx07.10c",
    size: 0x4000,
    crc32: 0x9f07_4746,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKING_SPRITE_CPU: &[RomEntry] = &[RomEntry {
    name: "cx00.4c",
    size: 0x2000,
    crc32: 0x880b_8aa7,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKING_AUDIO: &[RomEntry] = &[
    RomEntry {
        name: "cx12.4ef",
        size: 0x8000,
        crc32: 0x1d5d_6c6b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "20.j4",
        size: 0x4000,
        crc32: 0x64c1_37a4,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static RINGKING_CHARS: &[RomEntry] = &[RomEntry {
    name: "cx08.13b",
    size: 0x2000,
    crc32: 0xdbd7_c1c2,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKING_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cx04.11j",
        size: 0x8000,
        crc32: 0x506a_2ed9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx02.8j",
        size: 0x8000,
        crc32: 0x009d_de6a,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx06.13j",
        size: 0x8000,
        crc32: 0xd819_a3b2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static RINGKING_SPRITES2: &[RomEntry] = &[
    RomEntry {
        name: "cx03.9j",
        size: 0x4000,
        crc32: 0x682f_d1c4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx01.7j",
        size: 0x4000,
        crc32: 0x8513_0b46,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx05.12j",
        size: 0x4000,
        crc32: 0xf7c4_f3dc,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static RINGKING_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "cx09.17d",
        size: 0x4000,
        crc32: 0x37a0_82cf,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx10.17e",
        size: 0x4000,
        crc32: 0xab94_46c5,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
];

static RINGKING_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "82s135.2a",
        size: 0x0100,
        crc32: 0x0e72_3a83,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.1a",
        size: 0x0100,
        crc32: 0xd345_cbb3,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
];

static RINGKING2_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "rkngm1.bin",
        size: 0x8000,
        crc32: 0x0869_21ea,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rkngm2.bin",
        size: 0x4000,
        crc32: 0xc0b6_36a4,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static RINGKING2_VIDEO: &[RomEntry] = &[RomEntry {
    name: "rkngtram.bin",
    size: 0x4000,
    crc32: 0xd9dc_1a0a,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKING3_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "14.d9",
        size: 0x4000,
        crc32: 0x6362_7b8b,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15.e9",
        size: 0x4000,
        crc32: 0xe755_7489,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16.f9",
        size: 0x4000,
        crc32: 0xa3b3_bb16,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
];

static RINGKING3_VIDEO: &[RomEntry] = &[RomEntry {
    name: "13.b9",
    size: 0x4000,
    crc32: 0xf33f_94a2,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKING3_SPRITE_CPU: &[RomEntry] = &[RomEntry {
    name: "j09_dcr.bin",
    size: 0x2000,
    crc32: 0x379f_4f84,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKING3_CHARS: &[RomEntry] = &[RomEntry {
    name: "12.d15",
    size: 0x2000,
    crc32: 0x988a_77bf,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static RINGKING3_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "82s135.2a",
        size: 0x0100,
        crc32: 0x0e72_3a83,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.1a",
        size: 0x0100,
        crc32: 0xd345_cbb3,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
];

static KINGOFB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KINGOFB_MAIN },
    RomRegionDesc { name: "video", total_size: 0x10000, fill_byte: 0xFF, entries: KINGOFB_VIDEO },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KINGOFB_SPRITE_CPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KINGOFB_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: KINGOFB_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KINGOFB_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: KINGOFB_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: KINGOFB_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0200, fill_byte: 0x00, entries: KINGOFB_PLDS },
];

static KINGOFBJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KINGOFB_MAIN },
    RomRegionDesc { name: "video", total_size: 0x10000, fill_byte: 0xFF, entries: KINGOFB_VIDEO },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KINGOFB_SPRITE_CPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KINGOFB_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: KINGOFBJ_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KINGOFBJ_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: KINGOFB_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: KINGOFB_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x0200, fill_byte: 0x00, entries: KINGOFB_PLDS },
];

static RINGKINGW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKINGW_MAIN,
    },
    RomRegionDesc { name: "video", total_size: 0x10000, fill_byte: 0xFF, entries: RINGKINGW_VIDEO },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KINGOFB_SPRITE_CPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KINGOFB_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: KINGOFB_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KINGOFB_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: RINGKINGW_BGTILES,
    },
    RomRegionDesc { name: "user1", total_size: 0x0c00, fill_byte: 0x00, entries: RINGKINGW_USER1 },
];

static RINGKING_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: RINGKING_MAIN },
    RomRegionDesc { name: "video", total_size: 0x10000, fill_byte: 0xFF, entries: RINGKING_VIDEO },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKING_SPRITE_CPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKING_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: RINGKING_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: RINGKING_SPRITES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: RINGKING_SPRITES2,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: RINGKING_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: RINGKING_PROMS },
];

static RINGKING2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKING2_MAIN,
    },
    RomRegionDesc { name: "video", total_size: 0x10000, fill_byte: 0xFF, entries: RINGKING2_VIDEO },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKING_SPRITE_CPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKING_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: RINGKING_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: RINGKING_SPRITES,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: RINGKING_SPRITES2,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: RINGKING_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0200, fill_byte: 0x00, entries: RINGKING_PROMS },
];

static RINGKING3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKING3_MAIN,
    },
    RomRegionDesc { name: "video", total_size: 0x10000, fill_byte: 0xFF, entries: RINGKING3_VIDEO },
    RomRegionDesc {
        name: "sprite",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RINGKING3_SPRITE_CPU,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KINGOFB_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x2000, fill_byte: 0x00, entries: RINGKING3_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x18000,
        fill_byte: 0x00,
        entries: KINGOFB_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x0c000,
        fill_byte: 0x00,
        entries: RINGKINGW_BGTILES,
    },
    RomRegionDesc { name: "proms", total_size: 0x0300, fill_byte: 0x00, entries: RINGKING3_PROMS },
];

static KINGOFB_DESC: RomSetDesc = RomSetDesc {
    shortname: "kingofb",
    parent: None,
    bios: None,
    description: "King of Boxer (World)",
    year: "1985",
    manufacturer: "Wood Place",
    driver_id: DRIVER_ID,
    screen: KINGOFB_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KINGOFB_REGIONS,
};

static KINGOFBJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "kingofbj",
    parent: Some("kingofb"),
    bios: None,
    description: "King of Boxer (Japan)",
    year: "1985",
    manufacturer: "Wood Place",
    driver_id: DRIVER_ID,
    screen: KINGOFB_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: KINGOFBJ_REGIONS,
};

static RINGKINGW_DESC: RomSetDesc = RomSetDesc {
    shortname: "ringkingw",
    parent: Some("kingofb"),
    bios: None,
    description: "Ring King (US, Woodplace Inc.)",
    year: "1985",
    manufacturer: "Wood Place",
    driver_id: DRIVER_ID,
    screen: KINGOFB_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RINGKINGW_REGIONS,
};

static RINGKING_DESC: RomSetDesc = RomSetDesc {
    shortname: "ringking",
    parent: Some("kingofb"),
    bios: None,
    description: "Ring King (US set 1)",
    year: "1985",
    manufacturer: "Wood Place (Data East USA license)",
    driver_id: DRIVER_ID,
    screen: KINGOFB_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RINGKING_REGIONS,
};

static RINGKING2_DESC: RomSetDesc = RomSetDesc {
    shortname: "ringking2",
    parent: Some("kingofb"),
    bios: None,
    description: "Ring King (US set 2)",
    year: "1985",
    manufacturer: "Wood Place (Data East USA license)",
    driver_id: DRIVER_ID,
    screen: KINGOFB_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RINGKING2_REGIONS,
};

static RINGKING3_DESC: RomSetDesc = RomSetDesc {
    shortname: "ringking3",
    parent: Some("kingofb"),
    bios: None,
    description: "Ring King (US set 3)",
    year: "1985",
    manufacturer: "Wood Place (Data East USA license)",
    driver_id: DRIVER_ID,
    screen: KINGOFB_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: RINGKING3_REGIONS,
};

/// All static ROM set descriptors for the King of Boxer / Ring King board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &KINGOFB_DESC,
    &KINGOFBJ_DESC,
    &RINGKINGW_DESC,
    &RINGKING_DESC,
    &RINGKING2_DESC,
    &RINGKING3_DESC,
];

// ---------------------------------------------------------------------------
// Palette and graphics decoding helpers
// ---------------------------------------------------------------------------

/// Builds the 272-entry palette (256 PROM colors + 8x2 direct FG primary colors)
/// using the exact resistor ladder weights (`1500, 750, 360, 180` ohm with `470` ohm pulldown,
/// scaled against the `51` ohm foreground output).
fn build_palette(prom: &[u8], is_ringking: bool) -> Palette {
    // Compute foreground scaler (51 ohm, no pulldown/pullup -> Vout = 255 * 1e12 / (51 + 1e12)).
    let r0_fg = 1.0e12_f64;
    let r1_fg = 51.0_f64;
    let vout_fg = 255.0 * r0_fg / (r1_fg + r0_fg);
    let scale = 255.0 / vout_fg;
    let fg_weight = (vout_fg * scale + 0.5).clamp(0.0, 255.0) as u8;

    // 4-bit PROM resistor ladder: [1500, 750, 360, 180] ohm with 470 ohm pulldown.
    let res = [1500.0_f64, 750.0, 360.0, 180.0];
    let mut weights = [0.0_f64; 4];
    for (n, w) in weights.iter_mut().enumerate() {
        let mut g0 = 1.0 / 470.0_f64;
        let mut g1 = 1.0 / 1.0e12_f64;
        for (j, &rj) in res.iter().enumerate() {
            if j == n {
                g1 += 1.0 / rj;
            } else {
                g0 += 1.0 / rj;
            }
        }
        let r0 = 1.0 / g0;
        let r1 = 1.0 / g1;
        let vout = (255.0 * r0 / (r1 + r0)).clamp(0.0, 255.0);
        *w = vout * scale;
    }

    let combine = |nib: u8| -> u8 {
        let mut sum = 0.0_f64;
        for (bit, &w) in weights.iter().enumerate() {
            if ((nib >> bit) & 1) != 0 {
                sum += w;
            }
        }
        (sum + 0.5).clamp(0.0, 255.0) as u8
    };

    let mut palette = Palette::new(256 + 16);
    for i in 0..256usize {
        let (r_nib, g_nib, b_nib) = if is_ringking {
            let rg = prom.get(i).copied().unwrap_or(0);
            let b = prom.get(i + 0x100).copied().unwrap_or(0);
            ((rg >> 4) & 0x0F, rg & 0x0F, b & 0x0F)
        } else {
            let r = prom.get(i).copied().unwrap_or(0) & 0x0F;
            let g = prom.get(i + 0x100).copied().unwrap_or(0) & 0x0F;
            let b = prom.get(i + 0x200).copied().unwrap_or(0) & 0x0F;
            (r, g, b)
        };
        palette.set_rgb(i, combine(r_nib), combine(g_nib), combine(b_nib));
    }

    // Direct 3-bit foreground primary colors at pens 0x101, 0x103, ..., 0x10F (even pens = pen 0).
    for c in 0..8usize {
        let r = if (c & 4) != 0 { fg_weight } else { 0 };
        let g = if (c & 2) != 0 { fg_weight } else { 0 };
        let b = if (c & 1) != 0 { fg_weight } else { 0 };
        palette.set_rgb(0x100 + c * 2, 0, 0, 0);
        palette.set_rgb(0x100 + c * 2 + 1, r, g, b);
    }

    palette
}

#[allow(clippy::too_many_arguments)]
fn decode_gfx_exact(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    let planes = plane_offsets.len();
    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }
    DecodedGfx { width, height, count, pixels }
}

fn decode_kingofb_gfx(chars: &[u8], sprites: &[u8], bgtiles: &[u8]) -> [DecodedGfx; 5] {
    let char_planes = [0usize];
    let char_x = [0, 1, 2, 3, 4, 5, 6, 7];
    let char_y = [0, 8, 16, 24, 32, 40, 48, 56];
    let gfx0 = decode_gfx_exact(
        &chars[..chars.len().min(0x1000)],
        8,
        8,
        512,
        &char_planes,
        &char_x,
        &char_y,
        64,
    );
    let chars_hi = if chars.len() >= 0x2000 { &chars[0x1000..0x2000] } else { &[] };
    let gfx1 = decode_gfx_exact(chars_hi, 8, 8, 512, &char_planes, &char_x, &char_y, 64);

    let spr_step = 0x4000 * 8;
    let spr_planes = [2 * spr_step, spr_step, 0];
    let spr_x = [
        3 * spr_step,
        3 * spr_step + 1,
        3 * spr_step + 2,
        3 * spr_step + 3,
        3 * spr_step + 4,
        3 * spr_step + 5,
        3 * spr_step + 6,
        3 * spr_step + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let spr_y = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let gfx2 = decode_gfx_exact(sprites, 16, 16, 1024, &spr_planes, &spr_x, &spr_y, 16 * 8);

    let bg_step = 0x2000 * 8;
    let bg_planes = [2 * bg_step, bg_step, 0];
    let bg_x = [
        3 * bg_step,
        3 * bg_step + 1,
        3 * bg_step + 2,
        3 * bg_step + 3,
        3 * bg_step + 4,
        3 * bg_step + 5,
        3 * bg_step + 6,
        3 * bg_step + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let gfx3 = decode_gfx_exact(bgtiles, 16, 16, 512, &bg_planes, &bg_x, &spr_y, 16 * 8);

    [gfx0, gfx1, gfx2, gfx3, DecodedGfx::default()]
}

fn decode_ringking_gfx(
    chars: &[u8],
    sprites: &[u8],
    sprites2: &[u8],
    bgtiles: &[u8],
) -> [DecodedGfx; 5] {
    let char_planes = [0usize];
    let h = 0x1000 * 8;
    let char_y = [7 * 8, 6 * 8, 5 * 8, 4 * 8, 3 * 8, 2 * 8, 8, 0];
    let char_x1 = [7, 6, 5, 4, h + 7, h + 6, h + 5, h + 4];
    let char_x2 = [3, 2, 1, 0, h + 3, h + 2, h + 1, h];
    let gfx0 = decode_gfx_exact(chars, 8, 8, 512, &char_planes, &char_x1, &char_y, 64);
    let gfx1 = decode_gfx_exact(chars, 8, 8, 512, &char_planes, &char_x2, &char_y, 64);

    let spr_x = [
        7,
        6,
        5,
        4,
        3,
        2,
        1,
        0,
        16 * 8 + 7,
        16 * 8 + 6,
        16 * 8 + 5,
        16 * 8 + 4,
        16 * 8 + 3,
        16 * 8 + 2,
        16 * 8 + 1,
        16 * 8,
    ];
    let spr_y = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let s1 = 0x8000 * 8;
    let gfx2 = decode_gfx_exact(sprites, 16, 16, 1024, &[0, s1, 2 * s1], &spr_x, &spr_y, 32 * 8);

    let s2 = 0x4000 * 8;
    let gfx3 = decode_gfx_exact(sprites2, 16, 16, 512, &[0, s2, 2 * s2], &spr_x, &spr_y, 32 * 8);

    let bg_planes = [0x4000 * 8 + 4, 0, 4];
    let bg_x = [
        16 * 8 + 3,
        16 * 8 + 2,
        16 * 8 + 1,
        16 * 8,
        0x2000 * 8 + 3,
        0x2000 * 8 + 2,
        0x2000 * 8 + 1,
        0x2000 * 8,
        3,
        2,
        1,
        0,
        0x2010 * 8 + 3,
        0x2010 * 8 + 2,
        0x2010 * 8 + 1,
        0x2010 * 8,
    ];
    let bg_y = [
        15 * 8,
        14 * 8,
        13 * 8,
        12 * 8,
        11 * 8,
        10 * 8,
        9 * 8,
        8 * 8,
        7 * 8,
        6 * 8,
        5 * 8,
        4 * 8,
        3 * 8,
        2 * 8,
        8,
        0,
    ];
    let gfx4 = decode_gfx_exact(bgtiles, 16, 16, 256, &bg_planes, &bg_x, &bg_y, 32 * 8);

    [gfx0, gfx1, gfx2, gfx3, gfx4]
}

// ---------------------------------------------------------------------------
// Hardware state
// ---------------------------------------------------------------------------

struct KingofbHw {
    desc: &'static RomSetDesc,
    is_ringking: bool,

    // Immutable ROMs and decoded graphics
    main_rom: Vec<u8>,
    video_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx: [DecodedGfx; 5],
    palette: Palette,

    // Work RAM, shared RAM, and video RAM
    main_ram: Vec<u8>,       // 0x0400 (0xC000..=0xC3FF)
    main_extra_ram: Vec<u8>, // 0x0800 (0xF000..=0xF7FF)
    shared_sprite: Vec<u8>,  // 0x0800
    shared_video: Vec<u8>,   // 0x0800
    video_ram: Vec<u8>,      // 0x0800 (0x8000..=0x87FF)
    sprite_ram: Vec<u8>,     // 0x0800 (0x8000..=0x87FF)
    sprite_extra: Vec<u8>,   // 0x0040
    audio_ram: Vec<u8>,      // 0x0400 (0xC000..=0xC3FF)
    bg_videoram: Vec<u8>,    // 0x0100
    bg_colorram: Vec<u8>,    // 0x0100
    fg_videoram: Vec<u8>,    // 0x0400
    fg_colorram: Vec<u8>,    // 0x0400
    spriteram: Vec<u8>,      // 0x0400

    // Control, scrolling, and interrupt state
    scroll_y: u8,
    palette_bank: u8,
    flip_screen: bool,
    nmi_enable: bool,
    vblank: bool,
    nmi_gate_prev: bool,
    nmi_pulse_pending: bool,
    video_irq: bool,
    sprite_irq: bool,
    audio_irq: bool,
    sound_latch: u8,

    // Sound state (AY-3-8910 + 8-bit R2R DAC)
    ay: Ym2149,
    ay_addr: u8,
    dac_value: u8,
    dc_prev_in: i32,
    dc_prev_out: i32,

    // Inputs, DIPs, and framebuffer
    input: FrameInput,
    dsw1_base: u8,
    dsw2_base: u8,
    cpu_speed_percent: u32,
    fb: Framebuffer,
}

impl KingofbHw {
    fn update_nmi_gate(&mut self) {
        let gate = self.vblank && self.nmi_enable;
        if gate && !self.nmi_gate_prev {
            self.nmi_pulse_pending = true;
        }
        self.nmi_gate_prev = gate;
    }

    fn control_w(&mut self, data: u8) {
        self.nmi_enable = (data & 0x20) != 0;
        self.palette_bank = (data & 0x18) >> 3;
        self.flip_screen = (data & 0x80) != 0;
        self.update_nmi_gate();
    }

    fn read_dsw1(&self) -> u8 {
        let mut v = if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw1_base };
        let service = self.input.service_active || self.input.pads[0].has(ArcadePad::TEST);
        if self.is_ringking {
            if service {
                v &= !0x80; // active low
            }
        } else if service {
            v |= 0x80; // active high
        }
        v
    }

    fn read_dsw2(&self) -> u8 {
        if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw2_base }
    }

    fn read_player(&self, player: usize) -> u8 {
        let pad = self.input.pads[player.min(3)];
        let mut active = 0u8;
        if pad.has(ArcadePad::UP) {
            active |= 0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            active |= 0x02;
        }
        if pad.has(ArcadePad::RIGHT) {
            active |= 0x04;
        }
        if pad.has(ArcadePad::LEFT) {
            active |= 0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            active |= 0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            active |= 0x20;
        }
        if self.is_ringking { !active } else { active }
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if self.is_ringking {
            // Active low; bit 5 = VBlank (active low: 0 during VBlank).
            let mut val = 0xFFu8;
            if p1.has(ArcadePad::COIN) {
                val &= !0x01;
            }
            if p1.has(ArcadePad::SERVICE) {
                val &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                val &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                val &= !0x08;
            }
            if self.vblank {
                val &= !0x20;
            }
            val
        } else {
            // Active high.
            let mut val = 0x00u8;
            if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
                val |= 0x01;
            }
            if p1.has(ArcadePad::START) {
                val |= 0x04;
            }
            if p2.has(ArcadePad::START) {
                val |= 0x08;
            }
            val
        }
    }

    fn read_extra(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if self.is_ringking {
            let mut val = 0xFFu8;
            if p1.has(ArcadePad::BTN3) {
                val &= !0x01;
            }
            if p2.has(ArcadePad::BTN3) {
                val &= !0x02;
            }
            if p2.has(ArcadePad::COIN) {
                val &= !0x08;
            }
            val
        } else {
            let mut val = 0x00u8;
            if p1.has(ArcadePad::BTN3) {
                val |= 0x01;
            }
            if p2.has(ArcadePad::BTN3) {
                val |= 0x02;
            }
            val
        }
    }

    fn main_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        if self.is_ringking {
            match addr {
                0x0000..=0xBFFF => self.main_rom[a],
                0xC000..=0xC3FF => self.main_ram[a - 0xC000],
                0xC800..=0xCFFF => self.shared_sprite[a - 0xC800],
                0xD000..=0xD7FF => self.shared_video[a - 0xD000],
                0xE000 => self.read_dsw1(),
                0xE001 => self.read_dsw2(),
                0xE002 => self.read_player(0),
                0xE003 => self.read_player(1),
                0xE004 => self.read_system(),
                0xE005 => self.read_extra(),
                0xF000..=0xF7FF => self.main_extra_ram[a - 0xF000],
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0xBFFF => self.main_rom[a],
                0xC000..=0xC3FF => self.main_ram[a - 0xC000],
                0xE000..=0xE7FF => self.shared_sprite[a - 0xE000],
                0xE800..=0xEFFF => self.shared_video[a - 0xE800],
                0xF000..=0xF7FF => self.main_extra_ram[a - 0xF000],
                0xFC00 => self.read_dsw1(),
                0xFC01 => self.read_dsw2(),
                0xFC02 => self.read_player(0),
                0xFC03 => self.read_player(1),
                0xFC04 => self.read_system(),
                0xFC05 => self.read_extra(),
                _ => 0xFF,
            }
        }
    }

    fn main_write(&mut self, addr: u16, data: u8) {
        let a = usize::from(addr);
        if self.is_ringking {
            match addr {
                0xC000..=0xC3FF => self.main_ram[a - 0xC000] = data,
                0xC800..=0xCFFF => self.shared_sprite[a - 0xC800] = data,
                0xD000..=0xD7FF => self.shared_video[a - 0xD000] = data,
                0xD800 => self.control_w(data),
                0xD801 => self.sprite_irq = true,
                0xD802 => self.video_irq = true,
                0xD803 => {
                    self.sound_latch = data;
                    self.ay.set_port_a(data);
                    self.audio_irq = true;
                }
                0xE800 => self.scroll_y = data,
                0xF000..=0xF7FF => self.main_extra_ram[a - 0xF000] = data,
                _ => {}
            }
        } else {
            match addr {
                0xC000..=0xC3FF => self.main_ram[a - 0xC000] = data,
                0xE000..=0xE7FF => self.shared_sprite[a - 0xE000] = data,
                0xE800..=0xEFFF => self.shared_video[a - 0xE800] = data,
                0xF000..=0xF7FF => self.main_extra_ram[a - 0xF000] = data,
                0xF800 => self.control_w(data),
                0xF802 => self.scroll_y = data,
                0xF803 => {
                    self.sprite_irq = true;
                    self.scroll_y = data;
                }
                0xF804 => self.video_irq = true,
                0xF807 => {
                    self.sound_latch = data;
                    self.ay.set_port_a(data);
                    self.audio_irq = true;
                }
                _ => {}
            }
        }
    }

    fn video_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        if self.is_ringking {
            match addr {
                0x0000..=0x3FFF => self.video_rom[a],
                0x8000..=0x87FF => self.video_ram[a - 0x8000],
                0xA000..=0xA3FF => self.fg_videoram[a - 0xA000],
                0xA400..=0xA7FF => self.fg_colorram[a - 0xA400],
                0xA800..=0xA8FF => self.bg_videoram[a - 0xA800],
                0xAC00..=0xACFF => self.bg_colorram[a - 0xAC00],
                0xC000..=0xC7FF => self.shared_video[a - 0xC000],
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x3FFF => self.video_rom[a],
                0x8000..=0x87FF => self.video_ram[a - 0x8000],
                0xA000..=0xA7FF => self.shared_video[a - 0xA000],
                0xC000..=0xC0FF => self.bg_videoram[a - 0xC000],
                0xC400..=0xC4FF => self.bg_colorram[a - 0xC400],
                0xC800..=0xCBFF => self.fg_videoram[a - 0xC800],
                0xCC00..=0xCFFF => self.fg_colorram[a - 0xCC00],
                _ => 0xFF,
            }
        }
    }

    fn video_write(&mut self, addr: u16, data: u8) {
        let a = usize::from(addr);
        if self.is_ringking {
            match addr {
                0x8000..=0x87FF => self.video_ram[a - 0x8000] = data,
                0xA000..=0xA3FF => self.fg_videoram[a - 0xA000] = data,
                0xA400..=0xA7FF => self.fg_colorram[a - 0xA400] = data,
                0xA800..=0xA8FF => self.bg_videoram[a - 0xA800] = data,
                0xAC00..=0xACFF => self.bg_colorram[a - 0xAC00] = data,
                0xC000..=0xC7FF => self.shared_video[a - 0xC000] = data,
                _ => {}
            }
        } else {
            match addr {
                0x8000..=0x87FF => self.video_ram[a - 0x8000] = data,
                0xA000..=0xA7FF => self.shared_video[a - 0xA000] = data,
                0xC000..=0xC0FF => self.bg_videoram[a - 0xC000] = data,
                0xC400..=0xC4FF => self.bg_colorram[a - 0xC400] = data,
                0xC800..=0xCBFF => self.fg_videoram[a - 0xC800] = data,
                0xCC00..=0xCFFF => self.fg_colorram[a - 0xCC00] = data,
                _ => {}
            }
        }
    }

    fn sprite_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        if self.is_ringking {
            match addr {
                0x0000..=0x1FFF => self.sprite_rom[a],
                0x8000..=0x87FF => self.sprite_ram[a - 0x8000],
                0xA000..=0xA3FF => self.spriteram[a - 0xA000],
                0xA400..=0xA43F => self.sprite_extra[a - 0xA400],
                0xC800..=0xCFFF => self.shared_sprite[a - 0xC800],
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x1FFF => self.sprite_rom[a],
                0x8000..=0x87FF => self.sprite_ram[a - 0x8000],
                0xA000..=0xA7FF => self.shared_sprite[a - 0xA000],
                0xC000..=0xC3FF => self.spriteram[a - 0xC000],
                0xC400..=0xC43F => self.sprite_extra[a - 0xC400],
                _ => 0xFF,
            }
        }
    }

    fn sprite_write(&mut self, addr: u16, data: u8) {
        let a = usize::from(addr);
        if self.is_ringking {
            match addr {
                0x8000..=0x87FF => self.sprite_ram[a - 0x8000] = data,
                0xA000..=0xA3FF => self.spriteram[a - 0xA000] = data,
                0xA400..=0xA43F => self.sprite_extra[a - 0xA400] = data,
                0xC800..=0xCFFF => self.shared_sprite[a - 0xC800] = data,
                _ => {}
            }
        } else {
            match addr {
                0x8000..=0x87FF => self.sprite_ram[a - 0x8000] = data,
                0xA000..=0xA7FF => self.shared_sprite[a - 0xA000] = data,
                0xC000..=0xC3FF => self.spriteram[a - 0xC000] = data,
                0xC400..=0xC43F => self.sprite_extra[a - 0xC400] = data,
                _ => {}
            }
        }
    }

    fn audio_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0xBFFF => self.audio_rom[a],
            0xC000..=0xC3FF => self.audio_ram[a - 0xC000],
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, data: u8) {
        if (0xC000..=0xC3FF).contains(&addr) {
            self.audio_ram[usize::from(addr - 0xC000)] = data;
        }
    }

    fn audio_io_read(&self, port: u16) -> u8 {
        let p = (port & 0xFF) as u8;
        if self.is_ringking {
            if p == 0x02 { self.ay.read(self.ay_addr) } else { 0xFF }
        } else if p == 0x08 {
            self.ay.read(self.ay_addr)
        } else {
            0xFF
        }
    }

    fn audio_io_write(&mut self, port: u16, data: u8) {
        let p = (port & 0xFF) as u8;
        if self.is_ringking {
            match p {
                0x00 => self.dac_value = data,
                0x02 => self.ay.write(self.ay_addr, data),
                0x03 => self.ay_addr = data & 0x0F,
                _ => {}
            }
        } else {
            match p {
                0x00 => self.dac_value = data,
                0x08 => self.ay.write(self.ay_addr, data),
                0x0C => self.ay_addr = data & 0x0F,
                _ => {}
            }
        }
    }

    fn sample_audio(&mut self) -> i16 {
        // AY-3-8910 output is 0.0..=3.0; DAC is 8-bit unsigned R2R.
        let ay_s = (self.ay.output() * 4_500.0) as i32;
        let dac_s = (i32::from(self.dac_value) - 128) * 48;
        let raw = ay_s + dac_s;
        // Single-pole DC blocker (~18 Hz cutoff at 44.1 kHz).
        let y = raw - self.dc_prev_in + ((self.dc_prev_out * 253) >> 8);
        self.dc_prev_in = raw;
        self.dc_prev_out = y;
        y.clamp(-32768, 32767) as i16
    }

    fn render_bg(&mut self) {
        let flip = self.flip_screen;
        let scrolly = i32::from(self.scroll_y);
        let pal_bank_off = 8 * usize::from(self.palette_bank);
        let dst = self.fb.rgba_mut();

        for vis_y in 0..SCREEN_H as i32 {
            let screen_y = vis_y + VIS_Y_START;
            let map_y =
                if flip { (255 - screen_y - scrolly) & 255 } else { (screen_y - scrolly) & 255 };
            let row = (map_y >> 4) as usize;
            let ty = (map_y & 15) as usize;
            let dst_row = (vis_y as usize) * (SCREEN_W as usize);

            for screen_x in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - screen_x } else { screen_x };
                let col = (map_x >> 4) as usize;
                let tx = (map_x & 15) as usize;

                // TILEMAP_SCAN_COLS_FLIP_Y for 16x16 tiles.
                let tile_index = col * 16 + (15 - row);
                let attr = self.bg_colorram[tile_index];
                let color = usize::from((attr & 0x70) >> 4) + pal_bank_off;

                let (gfx_idx, code) = if self.is_ringking {
                    let c = if (tile_index / 16) != 0 {
                        usize::from(self.bg_videoram[tile_index])
                    } else {
                        0
                    };
                    (4usize, c)
                } else {
                    let bank = usize::from((attr & 0x04) >> 2) + 2;
                    let c = if (tile_index / 16) != 0 {
                        usize::from(self.bg_videoram[tile_index]) + (usize::from(attr & 0x03) << 8)
                    } else {
                        0
                    };
                    (bank, c)
                };

                let tile_pixels = self.gfx[gfx_idx].tile(code);
                if tile_pixels.is_empty() {
                    continue;
                }
                let pen = tile_pixels[ty * 16 + tx];
                let rgba = self.palette.get(color * 8 + usize::from(pen));
                let off = (dst_row + screen_x as usize) * 4;
                dst[off..off + 4].copy_from_slice(&rgba);
            }
        }
    }

    fn render_sprites(&mut self) {
        let flip_scr = self.flip_screen;
        let pal_bank_off = 8 * usize::from(self.palette_bank);

        for offs in (0..self.spriteram.len()).step_by(4) {
            let (bank, code, color, mut flipx, mut flipy, mut sx, mut sy) = if self.is_ringking {
                let attr = self.spriteram[offs + 1];
                let b = usize::from((attr & 0x04) >> 2);
                let c = usize::from(self.spriteram[offs + 3]) + (usize::from(attr & 0x03) << 8);
                let col = usize::from((attr & 0x70) >> 4) + pal_bank_off;
                let fy = (attr & 0x80) == 0;
                let x = i32::from(self.spriteram[offs + 2]);
                let y = i32::from(self.spriteram[offs]);
                (b, c, col, false, fy, x, y)
            } else {
                let mut roffs =
                    bitswap16(offs as u16, &[15, 14, 13, 12, 11, 10, 4, 7, 6, 5, 9, 8, 3, 2, 1, 0])
                        ^ 0x3C;
                if (roffs & 0x200) != 0 {
                    roffs ^= 0x1C0;
                }
                let r = usize::from(roffs);
                let attr = self.spriteram[r + 3];
                let b = usize::from((attr & 0x04) >> 2);
                let c = usize::from(self.spriteram[r + 2]) + (usize::from(attr & 0x03) << 8);
                let col = usize::from((attr & 0x70) >> 4) + pal_bank_off;
                let fy = (attr & 0x80) != 0;
                let x = i32::from(self.spriteram[r + 1]);
                let y = i32::from(self.spriteram[r]);
                (b, c, col, false, fy, x, y)
            };

            if flip_scr {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pix = self.gfx[2 + bank].tile(code);
            self.fb.blit_indexed(
                sx,
                sy - VIS_Y_START,
                16,
                16,
                pix,
                &self.palette,
                color * 8,
                Some(0),
                flipx,
                flipy,
                0,
            );
        }
    }

    fn render_fg(&mut self) {
        let flip = self.flip_screen;
        let dst = self.fb.rgba_mut();

        for vis_y in 0..SCREEN_H as i32 {
            let screen_y = vis_y + VIS_Y_START;
            let map_y = if flip { 255 - screen_y } else { screen_y };
            let row = (map_y >> 3) as usize;
            let ty = (map_y & 7) as usize;
            let dst_row = (vis_y as usize) * (SCREEN_W as usize);

            for screen_x in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - screen_x } else { screen_x };
                let col = (map_x >> 3) as usize;
                let tx = (map_x & 7) as usize;

                // TILEMAP_SCAN_COLS_FLIP_Y for 32x32 tiles.
                let tile_index = col * 32 + (31 - row);
                let attr = self.fg_colorram[tile_index];
                let bank = usize::from((attr & 0x02) >> 1);
                let code =
                    usize::from(self.fg_videoram[tile_index]) + (usize::from(attr & 0x01) << 8);
                let color = usize::from((attr & 0x38) >> 3);

                let tile_pixels = self.gfx[bank].tile(code);
                if tile_pixels.is_empty() {
                    continue;
                }
                let pen = tile_pixels[ty * 8 + tx];
                if pen == 0 {
                    continue;
                }
                let rgba = self.palette.get(0x100 + color * 2 + usize::from(pen));
                let off = (dst_row + screen_x as usize) * 4;
                dst[off..off + 4].copy_from_slice(&rgba);
            }
        }
    }

    fn render_frame(&mut self) {
        self.render_bg();
        self.render_sprites();
        self.render_fg();
    }
}

// ---------------------------------------------------------------------------
// Z80 bus adapters (4 CPUs: main, video, sprite, audio)
// ---------------------------------------------------------------------------

struct MainBus<'a>(&'a mut KingofbHw);

impl BusZ80 for MainBus<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
    }

    #[inline]
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    #[inline]
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

struct VideoBus<'a>(&'a mut KingofbHw);

impl BusZ80 for VideoBus<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.video_read(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.video_write(address, value);
    }

    #[inline]
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    #[inline]
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.0.video_irq
    }

    #[inline]
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.video_irq = false;
        0xFF
    }
}

struct SpriteBus<'a>(&'a mut KingofbHw);

impl BusZ80 for SpriteBus<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.sprite_read(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.sprite_write(address, value);
    }

    #[inline]
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    #[inline]
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.0.sprite_irq
    }

    #[inline]
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sprite_irq = false;
        0xFF
    }
}

struct AudioBus<'a>(&'a mut KingofbHw);

impl BusZ80 for AudioBus<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.audio_read(address)
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.audio_write(address, value);
    }

    #[inline]
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        self.0.audio_io_read(port)
    }

    #[inline]
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        self.0.audio_io_write(port, value);
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.0.audio_irq
    }

    #[inline]
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio_irq = false;
        0xFF
    }
}

// ---------------------------------------------------------------------------
// Complete King of Boxer / Ring King board driver
// ---------------------------------------------------------------------------

/// Complete King of Boxer / Ring King arcade board driver.
pub struct KingofbDriver {
    main_cpu: CpuZ80,
    video_cpu: CpuZ80,
    sprite_cpu: CpuZ80,
    audio_cpu: CpuZ80,
    hw: KingofbHw,
    mixer: AudioMixer,
    mono_buf: Vec<i16>,
    main_cycle_rem: u64,
    sub_cycle_rem: u64,
    ay_clock_rem: u64,
    audio_nmi_accum: u32,
}

impl KingofbDriver {
    /// Creates a new King of Boxer / Ring King board driver from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let is_ringking = matches!(desc.shortname, "ringking" | "ringking2");

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x10000 {
            main_rom.resize(0x10000, 0xFF);
        }
        let mut video_rom = rom_set.require_region("video")?.to_vec();
        if video_rom.len() < 0x10000 {
            video_rom.resize(0x10000, 0xFF);
        }
        let mut sprite_rom = rom_set.require_region("sprite")?.to_vec();
        if sprite_rom.len() < 0x10000 {
            sprite_rom.resize(0x10000, 0xFF);
        }
        let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        if audio_rom.len() < 0x10000 {
            audio_rom.resize(0x10000, 0xFF);
        }

        let chars = rom_set.require_region("chars")?;
        let sprites = rom_set.require_region("sprites")?;
        let bgtiles = rom_set.require_region("bgtiles")?;

        let gfx = if is_ringking {
            let sprites2 = rom_set.require_region("sprites2")?;
            decode_ringking_gfx(chars, sprites, sprites2, bgtiles)
        } else {
            decode_kingofb_gfx(chars, sprites, bgtiles)
        };

        // Prepare color PROM bytes, applying per-set PROM transforms (`ringkingw`, `ringking3`).
        let prom_bytes = if desc.shortname == "ringkingw" {
            let user1 = rom_set.require_region("user1")?;
            let mut proms = vec![0u8; 0x300];
            let mut i = 0usize;
            for j in 0..0x40usize {
                if (i & 0x0F) == 8 {
                    i += 8;
                }
                for k in 0..4usize {
                    if i + 0x800 + 0x100 * k < user1.len() {
                        proms[j + 0x40 * k] = user1[i + 0x100 * k];
                        proms[j + 0x100 + 0x40 * k] = user1[i + 0x400 + 0x100 * k];
                        proms[j + 0x200 + 0x40 * k] = user1[i + 0x800 + 0x100 * k];
                    }
                }
                i += 1;
            }
            proms
        } else if desc.shortname == "ringking3" {
            let mut proms = rom_set.require_region("proms")?.to_vec();
            if proms.len() < 0x300 {
                proms.resize(0x300, 0);
            }
            for i in 0..0x100usize {
                proms[i] = proms[i + 0x100] >> 4;
            }
            proms
        } else {
            rom_set.require_region("proms")?.to_vec()
        };

        let palette = build_palette(&prom_bytes, is_ringking);

        let (dsw1_default, dsw2_default) =
            if is_ringking { (0xD7u8, 0xDFu8) } else { (0x21u8, 0x00u8) };

        let hw = KingofbHw {
            desc,
            is_ringking,
            main_rom,
            video_rom,
            sprite_rom,
            audio_rom,
            gfx,
            palette,
            main_ram: vec![0; 0x0400],
            main_extra_ram: vec![0; 0x0800],
            shared_sprite: vec![0; 0x0800],
            shared_video: vec![0; 0x0800],
            video_ram: vec![0; 0x0800],
            sprite_ram: vec![0; 0x0800],
            sprite_extra: vec![0; 0x0040],
            audio_ram: vec![0; 0x0400],
            bg_videoram: vec![0; 0x0100],
            bg_colorram: vec![0; 0x0100],
            fg_videoram: vec![0; 0x0400],
            fg_colorram: vec![0; 0x0400],
            spriteram: vec![0; 0x0400],
            scroll_y: 0,
            palette_bank: 0,
            flip_screen: false,
            nmi_enable: false,
            vblank: false,
            nmi_gate_prev: false,
            nmi_pulse_pending: false,
            video_irq: false,
            sprite_irq: false,
            audio_irq: false,
            sound_latch: 0,
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            dac_value: 0x80,
            dc_prev_in: 0,
            dc_prev_out: 0,
            input: FrameInput::default(),
            dsw1_base: dsw1_default,
            dsw2_base: dsw2_default,
            cpu_speed_percent: 100,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };

        let mut drv = Self {
            main_cpu: crate::z80::power_on(),
            video_cpu: crate::z80::power_on(),
            sprite_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            hw,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            mono_buf: Vec::with_capacity(SLICES_PER_FRAME as usize),
            main_cycle_rem: 0,
            sub_cycle_rem: 0,
            ay_clock_rem: 0,
            audio_nmi_accum: 0,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn flush_nmi_pulse(&mut self) {
        if self.hw.nmi_pulse_pending {
            self.hw.nmi_pulse_pending = false;
            self.main_cpu.nmi();
            self.video_cpu.nmi();
            self.sprite_cpu.nmi();
        }
    }
}

impl ArcadeDriver for KingofbDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        let rev = if self.hw.is_ringking { "Ring King PCB" } else { "King of Boxer PCB" };
        format!("4x Z80 @ 4 MHz + AY-3-8910 @ 1.5 MHz + 8-bit DAC ({rev})")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.mono_buf.clear();

        let rate = u64::from(DEFAULT_SAMPLE_RATE);
        let speed = u64::from(self.hw.cpu_speed_percent);

        // 60 Hz frames start at VBLANK, which lasts 2500 us (`kingofb.cpp`); at power on the screen
        // is in VBLANK but no edge has reached the NMI gate. Each Z80 runs on its own clock.
        let slices = i64::from(SLICES_PER_FRAME);
        let grid = |cycles: u64, clock: u64| {
            let (s, e) = crate::frame::bounds_rate(cycles, clock, 60, 1);
            (s, e as i64 - s)
        };
        let main = grid(self.main_cpu.cycles(), CPU_HZ * speed / 100);
        let video = grid(self.video_cpu.cycles(), CPU_HZ);
        let sprite = grid(self.sprite_cpu.cycles(), CPU_HZ);
        let audio = grid(self.audio_cpu.cycles(), CPU_HZ);
        let at =
            |(s, span): (i64, i64), slice: u32| (s + span * (i64::from(slice) + 1) / slices) as u64;
        for slice in 0..SLICES_PER_FRAME {
            let new_vblank = slice < SLICES_PER_FRAME - VBLANK_START_SLICE;
            if new_vblank != self.hw.vblank {
                self.hw.vblank = new_vblank;
                if main.0 >= 0 || !new_vblank {
                    self.hw.update_nmi_gate();
                    self.flush_nmi_pulse();
                }
            }

            // 6000 Hz audio NMI clock driving DAC PCM playback.
            self.audio_nmi_accum += AUDIO_NMI_HZ;
            if self.audio_nmi_accum >= DEFAULT_SAMPLE_RATE {
                self.audio_nmi_accum -= DEFAULT_SAMPLE_RATE;
                self.audio_cpu.nmi();
            }

            // Main Z80 slice (scaled by cpu_speed_percent).
            let main_target = at(main, slice);
            {
                let mut bus = MainBus(&mut self.hw);
                self.main_cpu.run(&mut bus, main_target);
            }
            self.flush_nmi_pulse();

            // Sub Z80 slices (video, sprite, audio at exact 4.0 MHz).
            let video_target = at(video, slice);
            {
                let mut bus = VideoBus(&mut self.hw);
                self.video_cpu.run(&mut bus, video_target);
            }

            let sprite_target = at(sprite, slice);
            {
                let mut bus = SpriteBus(&mut self.hw);
                self.sprite_cpu.run(&mut bus, sprite_target);
            }

            let audio_target = at(audio, slice);
            {
                let mut bus = AudioBus(&mut self.hw);
                self.audio_cpu.run(&mut bus, audio_target);
            }

            // Advance AY-3-8910 at 1.5 MHz and capture 44.1 kHz mixed sample.
            let ay_num = AY_HZ + self.ay_clock_rem;
            let ay_clocks = (ay_num / rate) as u32;
            self.ay_clock_rem = ay_num % rate;
            self.hw.ay.clock_many(ay_clocks);
            if render_audio {
                self.mono_buf.push(self.hw.sample_audio());
            }
        }

        self.mixer.begin_frame(SLICES_PER_FRAME as usize);
        if render_audio {
            self.mixer.mix_mono(&self.mono_buf, 256);
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.hw.render_frame();
        }
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.main_extra_ram.fill(0);
        self.hw.shared_sprite.fill(0);
        self.hw.shared_video.fill(0);
        self.hw.video_ram.fill(0);
        self.hw.sprite_ram.fill(0);
        self.hw.sprite_extra.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.bg_videoram.fill(0);
        self.hw.bg_colorram.fill(0);
        self.hw.fg_videoram.fill(0);
        self.hw.fg_colorram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.scroll_y = 0;
        self.hw.palette_bank = 0;
        self.hw.flip_screen = false;
        self.hw.nmi_enable = false;
        self.hw.vblank = false;
        self.hw.nmi_gate_prev = false;
        self.hw.nmi_pulse_pending = false;
        self.hw.video_irq = false;
        self.hw.sprite_irq = false;
        self.hw.audio_irq = false;
        self.hw.sound_latch = 0;
        self.hw.ay = Ym2149::ay38910();
        self.hw.ay.set_port_a(0);
        self.hw.ay_addr = 0;
        self.hw.dac_value = 0x80;
        self.hw.dc_prev_in = 0;
        self.hw.dc_prev_out = 0;
        self.hw.fb.clear([0, 0, 0, 0xFF]);

        self.main_cpu.reset();
        self.video_cpu.reset();
        self.sprite_cpu.reset();
        self.audio_cpu.reset();
        self.mixer.reset();
        self.mono_buf.clear();
        self.main_cycle_rem = 0;
        self.sub_cycle_rem = 0;
        self.ay_clock_rem = 0;
        self.audio_nmi_accum = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.hw.fb.width(),
            height: self.hw.fb.height(),
            rgba: self.hw.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        if self.hw.is_ringking {
            let mut dsw1 = if config.dip_a != 0 { config.dip_a } else { 0xD7 };
            let mut dsw2 = if config.dip_b != 0 { config.dip_b } else { 0xDF };
            if config.dip_a == 0 {
                let diff_2p = match config.difficulty {
                    Difficulty::Default | Difficulty::Normal => 0x10,
                    Difficulty::Easiest | Difficulty::Easy => 0x18,
                    Difficulty::Hard => 0x08,
                    Difficulty::Hardest => 0x00,
                };
                dsw1 = (dsw1 & !0x18) | diff_2p;
            }
            if config.dip_b == 0 {
                let diff_1p = match config.difficulty {
                    Difficulty::Default | Difficulty::Normal => 0x10,
                    Difficulty::Easiest | Difficulty::Easy => 0x30,
                    Difficulty::Hard => 0x20,
                    Difficulty::Hardest => 0x00,
                };
                dsw2 = (dsw2 & !0x30) | diff_1p;
            }
            self.hw.dsw1_base = dsw1;
            self.hw.dsw2_base = dsw2;
        } else {
            let mut dsw1 = if config.dip_a != 0 { config.dip_a } else { 0x21 };
            if config.dip_a == 0 {
                let diff = match config.difficulty {
                    Difficulty::Default | Difficulty::Easiest | Difficulty::Easy => 0x00,
                    Difficulty::Normal => 0x08,
                    Difficulty::Hard => 0x10,
                    Difficulty::Hardest => 0x18,
                };
                dsw1 = (dsw1 & !0x18) | diff;
            }
            self.hw.dsw1_base = dsw1;
            self.hw.dsw2_base = config.dip_b;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KOFB", 1, |io, _| {
            self.main_cpu.state(io);
            self.video_cpu.state(io);
            self.sprite_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.ay.state(io);
            self.mixer.state(io);
            self.hw.main_ram.state(io);
            self.hw.main_extra_ram.state(io);
            self.hw.shared_sprite.state(io);
            self.hw.shared_video.state(io);
            self.hw.video_ram.state(io);
            self.hw.sprite_ram.state(io);
            self.hw.sprite_extra.state(io);
            self.hw.audio_ram.state(io);
            self.hw.bg_videoram.state(io);
            self.hw.bg_colorram.state(io);
            self.hw.fg_videoram.state(io);
            self.hw.fg_colorram.state(io);
            self.hw.spriteram.state(io);
            self.hw.scroll_y.state(io);
            self.hw.palette_bank.state(io);
            self.hw.flip_screen.state(io);
            self.hw.nmi_enable.state(io);
            self.hw.vblank.state(io);
            self.hw.nmi_gate_prev.state(io);
            self.hw.nmi_pulse_pending.state(io);
            self.hw.video_irq.state(io);
            self.hw.sprite_irq.state(io);
            self.hw.audio_irq.state(io);
            self.hw.sound_latch.state(io);
            self.hw.ay_addr.state(io);
            self.hw.dac_value.state(io);
            self.hw.dc_prev_in.state(io);
            self.hw.dc_prev_out.state(io);
            self.main_cycle_rem.state(io);
            self.sub_cycle_rem.state(io);
            self.ay_clock_rem.state(io);
            self.audio_nmi_accum.state(io);
            if io.loading() {
                self.hw.ay.set_port_a(self.hw.sound_latch);
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Constructs a King of Boxer / Ring King board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(KingofbDriver::new(rom_set, config)?))
}
