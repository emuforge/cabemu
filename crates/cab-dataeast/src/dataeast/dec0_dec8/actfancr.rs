//! Data East Act-Fancer and Trio The Punch (`deco_actfancr`) arcade board family driver.
//!
//! Hardware:
//! - Main CPU: Hudson Soft HuC6280 @ 7.159 MHz (`21.4772 MHz / 3`)
//! - Sound CPU: MOS 6502 @ 1.5 MHz
//! - Sound Chips: Yamaha YM2203 @ 1.5 MHz + Yamaha YM3812 (OPL2) @ 3.0 MHz +
//!   OKI MSM6295 @ 1.024 MHz (`actfancr`) / 1.056 MHz (`triothep`, `pin7 = HIGH`)
//! - Video: Dual [`DecoBac06`] playfield generators (16x16 4bpp background +
//!   8x8 4bpp foreground), [`DecoMxc06`] 16x16 4bpp sprite generator with buffered
//!   sprite RAM, and 768-entry `xBGR_444` RAM palette (`256x240` @ 60 Hz).
//!
//! Covers 6 ROM sets (2 parents, 4 clones) derived from audited MAME `mame0289`
//! (`src/mame/dataeast/actfancr.cpp`, `decbac06.h`, `BSD-3-Clause`):
//! - `actfancr` (World rev 3) + clones `actfancr2`, `actfancr1`, `actfancrj`
//! - `triothep` (World) + clone `triothepj` (Japan)

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, MSM6295, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_huc6280::{Bus as HucBus, Huc6280, irq as huc_irq};
use forge_oki6295::Oki6295;
use forge_opl::{OPL_CLOCKS_PER_SAMPLE, Opl};
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoBac06, DecoMxc06, DecoScreen, DecodedGfx, DrawFlags};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "deco_actfancr";

/// Static driver factory for the Data East Act-Fancer / Trio The Punch family.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Act-Fancer / Trio The Punch (HuC6280 + 2x BAC06 + MXC06)",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const Y_CLIP_TOP: i32 = 8;
const REFRESH_HZ: f64 = 60.0;
const REFRESH_HZ_INT: u64 = 60;

const HUC_MASTER_HZ_ACTFANCR: u64 = 21_477_200;
const HUC_MASTER_HZ_TRIOTHEP: u64 = 21_477_272;
const AUDIO_HZ: u64 = 1_500_000;
const YM2203_HZ: u64 = 1_500_000;
const YM3812_HZ: u64 = 3_000_000;
const OKI_HZ_ACTFANCR: u64 = 1_024_188;
const OKI_HZ_TRIOTHEP: u64 = 1_056_000;

const SCANLINES_PER_FRAME: u32 = 262;
const VBLANK_START_LINE: u32 = 254; // ~529 us vblank at 60 Hz

const ACTFANCR_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ============================================================================
// ROM Set Manifests (6 sets)
// ============================================================================

static ACTFANCR_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fe08-3.bin",
        size: 0x10000,
        crc32: 0x35f1_999d,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fe09-3.bin",
        size: 0x10000,
        crc32: 0xd214_16ca,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fe10-3.bin",
        size: 0x10000,
        crc32: 0x8553_5fcc,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static ACTFANCR2_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fe08-2.bin",
        size: 0x10000,
        crc32: 0x0d36_fbfa,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fe09-2.bin",
        size: 0x10000,
        crc32: 0x27ce_2bb1,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10",
        size: 0x10000,
        crc32: 0xcaba_d137,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static ACTFANCR1_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "08-1",
        size: 0x10000,
        crc32: 0x3bf2_14a4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "09-1",
        size: 0x10000,
        crc32: 0x13ae_78d5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10",
        size: 0x10000,
        crc32: 0xcaba_d137,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static ACTFANCRJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fd08-1.bin",
        size: 0x10000,
        crc32: 0x6900_4b60,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fd09-1.bin",
        size: 0x10000,
        crc32: 0xa455_ae3e,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10",
        size: 0x10000,
        crc32: 0xcaba_d137,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
];

static ACTFANCR_AUDIO: &[RomEntry] = &[RomEntry {
    name: "17-1",
    size: 0x08000,
    crc32: 0x289a_d106,
    offset: 0x08000,
    flags: RomFlags::NONE,
}];

static ACTFANCR_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "15",
        size: 0x10000,
        crc32: 0xa1ba_f21e,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16",
        size: 0x10000,
        crc32: 0x22e6_4730,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static ACTFANCR_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "02",
        size: 0x10000,
        crc32: 0xb1db_0efc,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "03",
        size: 0x08000,
        crc32: 0xf313_e04f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "06",
        size: 0x10000,
        crc32: 0x8cb6_dd87,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "07",
        size: 0x08000,
        crc32: 0xdd34_5def,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "00",
        size: 0x10000,
        crc32: 0xd50a_9550,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "01",
        size: 0x08000,
        crc32: 0x3493_5e93,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "04",
        size: 0x10000,
        crc32: 0xbcf4_1795,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "05",
        size: 0x08000,
        crc32: 0xd38b_94aa,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];

static ACTFANCR_TILES: &[RomEntry] = &[
    RomEntry {
        name: "14",
        size: 0x10000,
        crc32: 0xd645_7420,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12",
        size: 0x10000,
        crc32: 0x0878_7b7a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13",
        size: 0x10000,
        crc32: 0xc30c_37dc,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11",
        size: 0x10000,
        crc32: 0x1f00_6d9f,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static ACTFANCR_OKI: &[RomEntry] = &[RomEntry {
    name: "18",
    size: 0x10000,
    crc32: 0x5c55_b242,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static ACTFANCR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x30000, fill_byte: 0xFF, entries: ACTFANCR_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ACTFANCR_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: ACTFANCR_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: ACTFANCR_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_TILES },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_OKI },
];

static ACTFANCR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0xFF,
        entries: ACTFANCR2_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ACTFANCR_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: ACTFANCR_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: ACTFANCR_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_TILES },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_OKI },
];

static ACTFANCR1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0xFF,
        entries: ACTFANCR1_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ACTFANCR_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: ACTFANCR_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: ACTFANCR_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_TILES },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_OKI },
];

static ACTFANCRJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0xFF,
        entries: ACTFANCRJ_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ACTFANCR_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: ACTFANCR_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: ACTFANCR_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_TILES },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: ACTFANCR_OKI },
];

static ACTFANCR_DESC: RomSetDesc = RomSetDesc {
    shortname: "actfancr",
    parent: None,
    bios: None,
    description: "Act-Fancer Cybernetick Hyper Weapon (World revision 3)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ACTFANCR_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ACTFANCR_REGIONS,
};

static ACTFANCR2_DESC: RomSetDesc = RomSetDesc {
    shortname: "actfancr2",
    parent: Some("actfancr"),
    bios: None,
    description: "Act-Fancer Cybernetick Hyper Weapon (World revision 2)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ACTFANCR_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ACTFANCR2_REGIONS,
};

static ACTFANCR1_DESC: RomSetDesc = RomSetDesc {
    shortname: "actfancr1",
    parent: Some("actfancr"),
    bios: None,
    description: "Act-Fancer Cybernetick Hyper Weapon (World revision 1)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ACTFANCR_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ACTFANCR1_REGIONS,
};

static ACTFANCRJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "actfancrj",
    parent: Some("actfancr"),
    bios: None,
    description: "Act-Fancer Cybernetick Hyper Weapon (Japan revision 1)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ACTFANCR_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ACTFANCRJ_REGIONS,
};

static TRIOTHEP_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "fg-16.bin",
        size: 0x20000,
        crc32: 0x7238_355a,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-15.bin",
        size: 0x10000,
        crc32: 0x1c05_51ab,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-14.bin",
        size: 0x10000,
        crc32: 0x4ba7_de4a,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEPJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ff-16.bin",
        size: 0x20000,
        crc32: 0x84d7_e1b6,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-15.bin",
        size: 0x10000,
        crc32: 0x6ead_a47c,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-14.bin",
        size: 0x10000,
        crc32: 0x4ba7_de4a,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEP_AUDIO: &[RomEntry] = &[RomEntry {
    name: "fg-18.bin",
    size: 0x10000,
    crc32: 0x9de9_ee63,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TRIOTHEPJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ff-18.bin",
    size: 0x10000,
    crc32: 0x9de9_ee63,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TRIOTHEP_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "fg-12.bin",
        size: 0x10000,
        crc32: 0x15fb_49f2,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-13.bin",
        size: 0x10000,
        crc32: 0xe20c_9623,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEPJ_CHARS: &[RomEntry] = &[
    RomEntry {
        name: "ff-12.bin",
        size: 0x10000,
        crc32: 0x15fb_49f2,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-13.bin",
        size: 0x10000,
        crc32: 0xe20c_9623,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEP_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "fg-11.bin",
        size: 0x10000,
        crc32: 0x1143_ebd7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-10.bin",
        size: 0x08000,
        crc32: 0x4b6b_477a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-09.bin",
        size: 0x10000,
        crc32: 0x6bf6_c803,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-08.bin",
        size: 0x08000,
        crc32: 0x1391_e445,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-03.bin",
        size: 0x10000,
        crc32: 0x3d3c_a9ad,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-02.bin",
        size: 0x08000,
        crc32: 0x6b9d_24ce,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-01.bin",
        size: 0x10000,
        crc32: 0x4987_f7ac,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-00.bin",
        size: 0x08000,
        crc32: 0x4123_2442,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEPJ_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "ff-11.bin",
        size: 0x10000,
        crc32: 0x19e8_85c7,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-10.bin",
        size: 0x08000,
        crc32: 0x4b6b_477a,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-09.bin",
        size: 0x10000,
        crc32: 0x79c6_bc0e,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-08.bin",
        size: 0x08000,
        crc32: 0x1391_e445,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-03.bin",
        size: 0x10000,
        crc32: 0xb36a_d42d,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-02.bin",
        size: 0x08000,
        crc32: 0x6b9d_24ce,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-01.bin",
        size: 0x10000,
        crc32: 0x68d8_0a66,
        offset: 0x48000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-00.bin",
        size: 0x08000,
        crc32: 0x4123_2442,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEP_TILES: &[RomEntry] = &[
    RomEntry {
        name: "fg-04.bin",
        size: 0x10000,
        crc32: 0x7cea_3c87,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-06.bin",
        size: 0x10000,
        crc32: 0x5e7f_3e8f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-05.bin",
        size: 0x10000,
        crc32: 0x8bb1_3f05,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fg-07.bin",
        size: 0x10000,
        crc32: 0x0d7a_ffc3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEPJ_TILES: &[RomEntry] = &[
    RomEntry {
        name: "ff-04.bin",
        size: 0x10000,
        crc32: 0x7cea_3c87,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-06.bin",
        size: 0x10000,
        crc32: 0x5e7f_3e8f,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-05.bin",
        size: 0x10000,
        crc32: 0x8bb1_3f05,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ff-07.bin",
        size: 0x10000,
        crc32: 0x0d7a_ffc3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];

static TRIOTHEP_OKI: &[RomEntry] = &[RomEntry {
    name: "fg-17.bin",
    size: 0x10000,
    crc32: 0xf0ab_0d05,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TRIOTHEPJ_OKI: &[RomEntry] = &[RomEntry {
    name: "ff-17.bin",
    size: 0x10000,
    crc32: 0xf0ab_0d05,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static TRIOTHEP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x40000, fill_byte: 0xFF, entries: TRIOTHEP_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: TRIOTHEP_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: TRIOTHEP_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: TRIOTHEP_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: TRIOTHEP_TILES },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: TRIOTHEP_OKI },
];

static TRIOTHEPJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x40000,
        fill_byte: 0xFF,
        entries: TRIOTHEPJ_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: TRIOTHEPJ_AUDIO,
    },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: TRIOTHEPJ_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x60000,
        fill_byte: 0x00,
        entries: TRIOTHEPJ_SPRITES,
    },
    RomRegionDesc { name: "tiles", total_size: 0x40000, fill_byte: 0x00, entries: TRIOTHEPJ_TILES },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: TRIOTHEPJ_OKI },
];

static TRIOTHEP_DESC: RomSetDesc = RomSetDesc {
    shortname: "triothep",
    parent: None,
    bios: None,
    description: "Trio The Punch - Never Forget Me... (World)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ACTFANCR_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TRIOTHEP_REGIONS,
};

static TRIOTHEPJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "triothepj",
    parent: Some("triothep"),
    bios: None,
    description: "Trio The Punch - Never Forget Me... (Japan)",
    year: "1989",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ACTFANCR_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: TRIOTHEPJ_REGIONS,
};

/// All ROM set descriptors belonging to the Data East Act-Fancer / Trio The Punch family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &ACTFANCR_DESC,
    &ACTFANCR2_DESC,
    &ACTFANCR1_DESC,
    &ACTFANCRJ_DESC,
    &TRIOTHEP_DESC,
    &TRIOTHEPJ_DESC,
];

// ============================================================================
// Helpers
// ============================================================================

#[inline]
const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

fn read_pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8_192;
    if lx < -DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx > DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly > DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly < -DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    bits
}

fn decode_actfancr_chars(rom: &[u8]) -> DecodedGfx {
    let q = (rom.len() * 8) / 4;
    let planes = [q, 3 * q, 0, 2 * q];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    DecodedGfx::decode_layout(rom, 8, 8, &planes, &xoff, &yoff, 64)
}

fn decode_actfancr_16x16(rom: &[u8]) -> DecodedGfx {
    let q = (rom.len() * 8) / 4;
    let planes = [0, q, 2 * q, 3 * q];
    let xoff = [
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 4,
        16 * 8 + 5,
        16 * 8 + 6,
        16 * 8 + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    DecodedGfx::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 256)
}

#[inline]
fn bac_ctrlreg8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    bac.ctrlreg_w(off >> 1, u16::from(data), 0x00FF);
}

#[inline]
fn bac_scrollreg8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    let shift = if off < 4 { (off & 1) << 3 } else { 0 };
    bac.scrollreg_w(off >> 1, u16::from(data) << shift, 0xFF << shift);
}

#[inline]
fn bac_vram8_r(bac: &DecoBac06, off: usize) -> u8 {
    let shift = (off & 1) << 3;
    (bac.vram_r(off >> 1) >> shift) as u8
}

#[inline]
fn bac_vram8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    let shift = (off & 1) << 3;
    bac.vram_w(off >> 1, u16::from(data) << shift, 0xFF << shift);
}

#[inline]
fn bac_rowscroll8_r(bac: &DecoBac06, off: usize) -> u8 {
    let shift = (off & 1) << 3;
    (bac.rowscroll_r(off >> 1) >> shift) as u8
}

#[inline]
fn bac_rowscroll8_w(bac: &mut DecoBac06, off: usize, data: u8) {
    let shift = (off & 1) << 3;
    bac.rowscroll_w(off >> 1, u16::from(data) << shift, 0xFF << shift);
}

// ============================================================================
// Board State & Buses
// ============================================================================

struct ActfancrState {
    is_triothep: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    char_gfx: DecodedGfx,
    tile_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    // Main HuC6280 RAM & video chips.
    main_ram: Vec<u8>,     // 0x1F0000..=0x1F3FFF (16 KiB)
    spriteram: Vec<u8>,    // 0x800 bytes
    spriteram16: Vec<u16>, // 0x400 buffered 16-bit words
    pal_ram: Vec<u8>,      // 0x600 bytes (768 xBGR_444 entries, little-endian)
    palette: Palette,
    tilegen: [DecoBac06; 2],
    spritegen: DecoMxc06,

    // Trio The Punch HuC6280 I/O port multiplexer.
    control_select: u8,

    // Timing & IRQ state.
    in_vblank: bool,
    vblank_irq: bool,
    frame_number: u64,

    // 6502 audio subsystem.
    audio_ram: Vec<u8>, // 0x0000..=0x07FF (2 KiB)
    soundlatch: u8,
    soundlatch_nmi: bool,
    ym1: Ym2203,
    ym2: Opl,
    oki: Oki6295,
    ym1_rem: u64,
    ym2_rem: u64,
    oki_rem: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    oki_buf: Vec<i16>,

    // Host inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl ActfancrState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram16.fill(0);
        self.pal_ram.fill(0);
        self.rebuild_palette();
        self.tilegen[0].reset();
        self.tilegen[1].reset();
        self.spritegen.reset();

        self.control_select = 0;
        self.in_vblank = false;
        self.vblank_irq = false;
        self.frame_number = 0;

        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch_nmi = false;
        self.ym1.reset();
        self.ym2.reset();
        self.oki.reset();
        self.ym1_rem = 0;
        self.ym2_rem = 0;
        self.oki_rem = 0;
        self.ym1_buf.clear();
        self.ym2_buf.clear();
        self.oki_buf.clear();
    }

    fn update_palette_entry(&mut self, idx: usize) {
        let off = idx * 2;
        if off + 1 < self.pal_ram.len() {
            let raw = u16::from_le_bytes([self.pal_ram[off], self.pal_ram[off + 1]]);
            let r = pal4bit((raw & 0x0F) as u8);
            let g = pal4bit(((raw >> 4) & 0x0F) as u8);
            let b = pal4bit(((raw >> 8) & 0x0F) as u8);
            self.palette.set_rgb(idx, r, g, b);
        }
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..768 {
            self.update_palette_entry(idx);
        }
    }

    fn buffer_spriteram(&mut self) {
        for (dst, pair) in self.spriteram16.iter_mut().zip(self.spriteram.as_chunks::<2>().0) {
            *dst = u16::from_le_bytes(*pair);
        }
    }

    fn read_player(&self, player: usize) -> u8 {
        let bits = read_pad_with_stick(&self.input, player);
        let mut v = 0xFFu8;
        if (bits & ArcadePad::UP) != 0 {
            v &= !0x01;
        }
        if (bits & ArcadePad::DOWN) != 0 {
            v &= !0x02;
        }
        if (bits & ArcadePad::LEFT) != 0 {
            v &= !0x04;
        }
        if (bits & ArcadePad::RIGHT) != 0 {
            v &= !0x08;
        }
        if (bits & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (bits & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if self.is_triothep && (bits & ArcadePad::BTN3) != 0 {
            v &= !0x40;
        }
        if (bits & ArcadePad::START) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0x7Fu8; // bits 0..6 active low, bit 7 = vblank active high
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x04;
        }
        if self.in_vblank {
            v |= 0x80;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.cfg.dip_a != 0 {
            self.cfg.dip_a
        } else {
            0x7F // Upright (bit 7 = 0), Flip Off, Demo Sounds On, 1C_1C
        }
    }

    fn read_dsw2(&self) -> u8 {
        let mut v = if self.input.dip_b != 0 {
            self.input.dip_b
        } else if self.cfg.dip_b != 0 {
            self.cfg.dip_b
        } else {
            0xFF
        };

        let diff_bits = if self.is_triothep {
            match self.cfg.difficulty {
                Difficulty::Default | Difficulty::Normal => Some(0x0C),
                Difficulty::Easiest | Difficulty::Easy => Some(0x08),
                Difficulty::Hard => Some(0x04),
                Difficulty::Hardest => Some(0x00),
            }
        } else {
            match self.cfg.difficulty {
                Difficulty::Default | Difficulty::Normal => Some(0x0C),
                Difficulty::Easiest | Difficulty::Easy => Some(0x04),
                Difficulty::Hard => Some(0x08),
                Difficulty::Hardest => Some(0x00),
            }
        };
        if let Some(bits) = diff_bits {
            v = (v & !0x0C) | bits;
        }
        v
    }

    fn step_sound_chips(&mut self, elapsed_audio_cycles: u64, render_audio: bool) {
        let div1 = u64::from(self.ym1.clocks_per_sample().max(1));
        let total1 = self.ym1_rem + elapsed_audio_cycles * (YM2203_HZ / AUDIO_HZ);
        let n1 = total1 / div1;
        self.ym1_rem = total1 % div1;
        if n1 > 0 {
            if render_audio {
                for _ in 0..n1 {
                    self.ym1_buf.push(half(
                        self.ym1.step_sample_mixed(route(0.50, YM2203_FM), route(0.90, YM2203_SSG)),
                    ));
                }
            } else {
                self.ym1.step_timers_only(n1 as u32);
            }
        }

        let div2 = u64::from(OPL_CLOCKS_PER_SAMPLE);
        let total2 = self.ym2_rem + elapsed_audio_cycles * (YM3812_HZ / AUDIO_HZ);
        let n2 = total2 / div2;
        self.ym2_rem = total2 % div2;
        if n2 > 0 {
            if render_audio {
                for _ in 0..n2 {
                    self.ym2_buf.push(self.ym2.step_sample());
                }
            } else {
                self.ym2.step_timers_only(n2 as u32);
            }
        }

        let oki_hz = if self.is_triothep { OKI_HZ_TRIOTHEP } else { OKI_HZ_ACTFANCR };
        let oki_denom = AUDIO_HZ * u64::from(self.oki.clocks_per_sample());
        let oki_total = self.oki_rem + elapsed_audio_cycles * oki_hz;
        let n_oki = oki_total / oki_denom;
        self.oki_rem = oki_total % oki_denom;
        for _ in 0..n_oki {
            let s = self.oki.step_sample(&self.oki_rom);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
    }

    fn render(&mut self, screen: &mut DecoScreen) {
        let flip = (self.tilegen[1].ctrlreg[0] & 0x80) != 0;
        self.tilegen[0].flip_screen = flip;
        self.tilegen[1].flip_screen = flip;
        self.spritegen.flip_screen = flip;

        let (pf0_col_base, spr_col_base) = if self.is_triothep { (512, 256) } else { (256, 512) };

        // 1. BAC06 #0: 16x16 4bpp background (opaque).
        self.tilegen[0].draw(
            screen,
            &self.palette,
            &self.tile_gfx,
            &self.tile_gfx,
            pf0_col_base,
            Y_CLIP_TOP,
            DrawFlags::OPAQUE,
            0,
            0xFF,
            |_, _, _| {},
        );

        // 2. MXC06: 16x16 4bpp sprites.
        self.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
            screen,
            &self.palette,
            &self.spr_gfx,
            &self.spriteram16,
            self.frame_number,
            spr_col_base,
            Y_CLIP_TOP,
            None,
        );

        // 3. BAC06 #1: 8x8 4bpp foreground (transparent pen 0).
        self.tilegen[1].draw(
            screen,
            &self.palette,
            &self.char_gfx,
            &self.char_gfx,
            0,
            Y_CLIP_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _| {},
        );
    }
}

struct ActfancrHucBus<'a>(&'a mut ActfancrState);

impl HucBus for ActfancrHucBus<'_> {
    fn read(&mut self, phys: u32) -> u8 {
        // Acknowledge VBlank HOLD_LINE on IRQ1 vector fetch ($FFF8/$FFF9 in bank 0).
        if self.0.vblank_irq && (phys == 0x00_1FF8 || phys == 0x00_1FF9) {
            self.0.vblank_irq = false;
        }

        if self.0.is_triothep {
            match phys {
                0x00_0000..=0x03_FFFF => {
                    self.0.main_rom.get(phys as usize).copied().unwrap_or(0xFF)
                }
                0x04_4000..=0x04_5FFF => {
                    bac_vram8_r(&self.0.tilegen[1], (phys - 0x04_4000) as usize)
                }
                0x04_6400..=0x04_67FF => {
                    bac_rowscroll8_r(&self.0.tilegen[1], (phys - 0x04_6400) as usize)
                }
                0x06_4000..=0x06_47FF => {
                    bac_vram8_r(&self.0.tilegen[0], (phys - 0x06_4000) as usize)
                }
                0x06_6400..=0x06_67FF => {
                    bac_rowscroll8_r(&self.0.tilegen[0], (phys - 0x06_6400) as usize)
                }
                0x12_0000..=0x12_07FF => self.0.spriteram[(phys - 0x12_0000) as usize],
                0x13_0000..=0x13_05FF => self.0.pal_ram[(phys - 0x13_0000) as usize],
                0x14_0000..=0x14_0001 => 0xFF,
                0x1F_0000..=0x1F_3FFF => self.0.main_ram[(phys - 0x1F_0000) as usize],
                0x1F_F000..=0x1F_F3FF => match self.0.control_select {
                    0 => self.0.read_player(0),
                    1 => self.0.read_player(1),
                    2 => self.0.read_dsw1(),
                    3 => self.0.read_dsw2(),
                    4 => self.0.read_system(),
                    _ => 0xFF,
                },
                _ => 0xFF,
            }
        } else {
            match phys {
                0x00_0000..=0x02_FFFF => {
                    self.0.main_rom.get(phys as usize).copied().unwrap_or(0xFF)
                }
                0x06_2000..=0x06_3FFF => {
                    bac_vram8_r(&self.0.tilegen[0], (phys - 0x06_2000) as usize)
                }
                0x07_2000..=0x07_27FF => {
                    bac_vram8_r(&self.0.tilegen[1], (phys - 0x07_2000) as usize)
                }
                0x10_0000..=0x10_07FF => self.0.spriteram[(phys - 0x10_0000) as usize],
                0x12_0000..=0x12_05FF => self.0.pal_ram[(phys - 0x12_0000) as usize],
                0x13_0000 => self.0.read_player(0),
                0x13_0001 => self.0.read_player(1),
                0x13_0002 => self.0.read_dsw1(),
                0x13_0003 => self.0.read_dsw2(),
                0x14_0000..=0x14_0001 => self.0.read_system(),
                0x1F_0000..=0x1F_3FFF => self.0.main_ram[(phys - 0x1F_0000) as usize],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, phys: u32, val: u8) {
        if self.0.is_triothep {
            match phys {
                0x04_0000..=0x04_0007 => {
                    bac_ctrlreg8_w(&mut self.0.tilegen[1], (phys - 0x04_0000) as usize, val);
                }
                0x04_0010..=0x04_001F => {
                    bac_scrollreg8_w(&mut self.0.tilegen[1], (phys - 0x04_0010) as usize, val);
                }
                0x04_4000..=0x04_5FFF => {
                    bac_vram8_w(&mut self.0.tilegen[1], (phys - 0x04_4000) as usize, val);
                }
                0x04_6400..=0x04_67FF => {
                    bac_rowscroll8_w(&mut self.0.tilegen[1], (phys - 0x04_6400) as usize, val);
                }
                0x06_0000..=0x06_0007 => {
                    bac_ctrlreg8_w(&mut self.0.tilegen[0], (phys - 0x06_0000) as usize, val);
                }
                0x06_0010..=0x06_001F => {
                    bac_scrollreg8_w(&mut self.0.tilegen[0], (phys - 0x06_0010) as usize, val);
                }
                0x06_4000..=0x06_47FF => {
                    bac_vram8_w(&mut self.0.tilegen[0], (phys - 0x06_4000) as usize, val);
                }
                0x06_6400..=0x06_67FF => {
                    bac_rowscroll8_w(&mut self.0.tilegen[0], (phys - 0x06_6400) as usize, val);
                }
                0x10_0000 => {
                    self.0.soundlatch = val;
                    self.0.soundlatch_nmi = true;
                }
                0x11_0000..=0x11_0001 => self.0.buffer_spriteram(),
                0x12_0000..=0x12_07FF => self.0.spriteram[(phys - 0x12_0000) as usize] = val,
                0x13_0000..=0x13_05FF => {
                    let off = (phys - 0x13_0000) as usize;
                    self.0.pal_ram[off] = val;
                    self.0.update_palette_entry(off >> 1);
                }
                0x1F_0000..=0x1F_3FFF => self.0.main_ram[(phys - 0x1F_0000) as usize] = val,
                0x1F_F000..=0x1F_F3FF => self.0.control_select = val,
                _ => {}
            }
        } else {
            match phys {
                0x06_0000..=0x06_0007 => {
                    bac_ctrlreg8_w(&mut self.0.tilegen[0], (phys - 0x06_0000) as usize, val);
                }
                0x06_0010..=0x06_001F => {
                    bac_scrollreg8_w(&mut self.0.tilegen[0], (phys - 0x06_0010) as usize, val);
                }
                0x06_2000..=0x06_3FFF => {
                    bac_vram8_w(&mut self.0.tilegen[0], (phys - 0x06_2000) as usize, val);
                }
                0x07_0000..=0x07_0007 => {
                    bac_ctrlreg8_w(&mut self.0.tilegen[1], (phys - 0x07_0000) as usize, val);
                }
                0x07_0010..=0x07_001F => {
                    bac_scrollreg8_w(&mut self.0.tilegen[1], (phys - 0x07_0010) as usize, val);
                }
                0x07_2000..=0x07_27FF => {
                    bac_vram8_w(&mut self.0.tilegen[1], (phys - 0x07_2000) as usize, val);
                }
                0x10_0000..=0x10_07FF => self.0.spriteram[(phys - 0x10_0000) as usize] = val,
                0x11_0000..=0x11_0001 => self.0.buffer_spriteram(),
                0x12_0000..=0x12_05FF => {
                    let off = (phys - 0x12_0000) as usize;
                    self.0.pal_ram[off] = val;
                    self.0.update_palette_entry(off >> 1);
                }
                0x15_0000 => {
                    self.0.soundlatch = val;
                    self.0.soundlatch_nmi = true;
                }
                0x1F_0000..=0x1F_3FFF => self.0.main_ram[(phys - 0x1F_0000) as usize] = val,
                _ => {}
            }
        }
    }

    fn irq_lines(&self) -> u8 {
        if self.0.vblank_irq { huc_irq::IRQ1 } else { 0 }
    }
}

struct ActfancrAudioBus<'a>(&'a mut ActfancrState);

impl Bus6502 for ActfancrAudioBus<'_> {
    fn read(&mut self, address: u16) -> u8 {
        match address {
            0x0000..=0x07FF => self.0.audio_ram[usize::from(address)],
            0x0800..=0x0801 => self.0.ym1.read_port((address & 1) as u8),
            0x1000..=0x1001 => self.0.ym2.read_port((address & 1) as u8),
            0x3000 => {
                self.0.soundlatch_nmi = false;
                self.0.soundlatch
            }
            0x3800 => self.0.oki.read_status(),
            0x4000..=0xFFFF => {
                let idx = usize::from(address);
                self.0.audio_rom.get(idx).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0x0000..=0x07FF => self.0.audio_ram[usize::from(address)] = value,
            0x0800..=0x0801 => self.0.ym1.write_port((address & 1) as u8, value),
            0x1000..=0x1001 => self.0.ym2.write_port((address & 1) as u8, value),
            0x3800 => self.0.oki.write(value, &self.0.oki_rom),
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.0.soundlatch_nmi
    }

    fn irq(&mut self) -> bool {
        self.0.ym2.irq()
    }
}

// ============================================================================
// Driver Implementation
// ============================================================================

/// Data East Act-Fancer / Trio The Punch arcade board driver.
pub struct ActfancrBoard {
    desc: &'static RomSetDesc,
    main_cpu: Huc6280,
    audio_cpu: Cpu6502,
    state: ActfancrState,
    screen: DecoScreen,
    mixer: AudioMixer,
    audio_sample_frac: u64,
    huc_rem: u64,
    audio_rem: u64,
}

impl ActfancrBoard {
    /// Creates a new Act-Fancer / Trio The Punch board instance.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let oki_rom = rom_set.require_region("oki")?.to_vec();
        let char_rom = rom_set.require_region("chars")?;
        let tile_rom = rom_set.require_region("tiles")?;
        let spr_rom = rom_set.require_region("sprites")?;

        let is_triothep = rom_set.desc.shortname.starts_with("triothep");

        let char_gfx = decode_actfancr_chars(char_rom);
        let tile_gfx = decode_actfancr_16x16(tile_rom);
        let spr_gfx = decode_actfancr_16x16(spr_rom);

        let mut pf0 = DecoBac06::new();
        pf0.wide = if is_triothep { 0 } else { 2 };
        pf0.supports_8x8 = false;

        let mut pf1 = DecoBac06::new();
        pf1.wide = 0;
        pf1.supports_16x16 = false;

        let state = ActfancrState {
            is_triothep,
            main_rom,
            audio_rom,
            oki_rom,
            char_gfx,
            tile_gfx,
            spr_gfx,
            main_ram: vec![0; 0x4000],
            spriteram: vec![0; 0x800],
            spriteram16: vec![0; 0x400],
            pal_ram: vec![0; 0x600],
            palette: Palette::new(768),
            tilegen: [pf0, pf1],
            spritegen: DecoMxc06::new(),
            control_select: 0,
            in_vblank: false,
            vblank_irq: false,
            frame_number: 0,
            audio_ram: vec![0; 0x800],
            soundlatch: 0,
            soundlatch_nmi: false,
            ym1: Ym2203::new(),
            ym2: Opl::ym3812(),
            oki: Oki6295::new(true),
            ym1_rem: 0,
            ym2_rem: 0,
            oki_rem: 0,
            ym1_buf: Vec::with_capacity(1024),
            ym2_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(512),
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: Huc6280::new(),
            audio_cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            state,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_frac: 0,
            huc_rem: 0,
            audio_rem: 0,
        };
        board.reset();
        Ok(board)
    }
}

/// Registry constructor for [`ActfancrBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be loaded.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ActfancrBoard::new(rom_set, config)?))
}

impl ArcadeDriver for ActfancrBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "HuC6280 @ 7.16 MHz | 6502 @ 1.5 MHz | YM2203 + YM3812 + OKI6295 | 2x BAC06 + MXC06"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.ym1_buf.clear();
        self.state.ym2_buf.clear();
        self.state.oki_buf.clear();

        let speed_pct = u64::from(self.state.cfg.cpu_speed_percent.clamp(25, 400));
        let base_master_hz =
            if self.state.is_triothep { HUC_MASTER_HZ_TRIOTHEP } else { HUC_MASTER_HZ_ACTFANCR };
        let master_hz = (base_master_hz * speed_pct) / 100;
        let denom = u64::from(SCANLINES_PER_FRAME) * REFRESH_HZ_INT;

        for line in 0..SCANLINES_PER_FRAME {
            if line == 0 {
                self.state.in_vblank = false;
            } else if line == VBLANK_START_LINE {
                self.state.in_vblank = true;
                self.state.vblank_irq = true;
            }

            // Advance HuC6280 main CPU by one scanline of master cycles.
            let huc_num = master_hz + self.huc_rem;
            let huc_step = (huc_num / denom) as u32;
            self.huc_rem = huc_num % denom;
            {
                let mut bus = ActfancrHucBus(&mut self.state);
                self.main_cpu.run_budget(&mut bus, huc_step.max(1));
            }

            // Advance 6502 audio CPU and sound chips.
            let aud_num = AUDIO_HZ + self.audio_rem;
            let aud_step = aud_num / denom;
            self.audio_rem = aud_num % denom;
            let aud_start = self.audio_cpu.cycles();
            let aud_target = aud_start.wrapping_add(aud_step);
            {
                let mut bus = ActfancrAudioBus(&mut self.state);
                while self.audio_cpu.cycles() < aud_target {
                    self.audio_cpu.step(&mut bus);
                }
            }
            let elapsed_audio = self.audio_cpu.cycles().wrapping_sub(aud_start);
            self.state.step_sound_chips(elapsed_audio, render_audio);
        }

        if render_video {
            self.state.render(&mut self.screen);
        }
        self.state.frame_number = self.state.frame_number.wrapping_add(1);

        let total = u64::from(self.mixer.sample_rate()) + self.audio_sample_frac;
        let out_frames = (total / REFRESH_HZ_INT) as usize;
        self.audio_sample_frac = total % REFRESH_HZ_INT;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.state.ym1_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.state.ym2_buf, route(0.90, OPL));
            self.mixer.mix_resampled_mono(&self.state.oki_buf, route(0.85, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu = Huc6280::new();
        self.main_cpu.internal_io = true;
        {
            let mut bus = ActfancrHucBus(&mut self.state);
            self.main_cpu.reset(&mut bus);
        }
        self.audio_cpu = Cpu6502::new(Cpu6502Variant::Nmos);
        self.mixer.reset();
        self.audio_sample_frac = 0;
        self.huc_rem = 0;
        self.audio_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ACTF", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.state.main_ram.state(io);
            self.state.spriteram.state(io);
            self.state.spriteram16.state(io);
            self.state.pal_ram.state(io);
            if io.loading() {
                self.state.rebuild_palette();
            }
            self.state.tilegen[0].state(io);
            self.state.tilegen[1].state(io);
            self.state.spritegen.state(io);
            self.state.control_select.state(io);
            self.state.in_vblank.state(io);
            self.state.vblank_irq.state(io);
            self.state.frame_number.state(io);
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_nmi.state(io);
            self.state.ym1.state(io);
            self.state.ym2.state(io);
            self.state.oki.state(io);
            self.state.ym1_rem.state(io);
            self.state.ym2_rem.state(io);
            self.state.oki_rem.state(io);
            self.mixer.state(io);
            self.audio_sample_frac.state(io);
            self.huc_rem.state(io);
            self.audio_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}
