//! Data East Express Raider / Western Express (`exprraid`, `exprraidu`, `exprraidi`,
//! `wexpress`, `wexpressb1`, `wexpressb2`, `wexpressb3`) arcade board family driver.
//!
//! Hardware overview derived from audited MAME `mame0289` (`src/mame/dataeast/exprraid.cpp`,
//! `BSD-3-Clause`, copyright Ernesto Corvi):
//! - Main CPU: Data East DECO CPU-16 @ 1.500 MHz (`12 MHz / 8`) with `AS_IO` port `0x01`
//!   VBlank input and big-endian vectors at `$FFF0..=$FFF7` (`exprraid`, `exprraidu`,
//!   `exprraidi`, `wexpress`), DECO16 with standard 6502 LE vectors (`wexpressb1`), or plain
//!   MOS 6502 with memory-mapped VBlank at `$3800` (`wexpressb2`) / `$FFC0` (`wexpressb3`).
//! - Protection: DECO 291 counter chip (`$2800` data read, `$2801` status `0x02`, `$2807` command
//!   `0x80` increment / `0x90` reset).
//! - Slave (Sound) CPU: Motorola MC6809 @ 1.500 MHz E-clock (`12 MHz / 2 / 4`), soundlatch NMI,
//!   YM3526 IRQ.
//! - Audio chips: Yamaha YM2203 (OPN) @ 1.500 MHz (`$2000..=$2001`) + Yamaha YM3526 (OPL)
//!   @ 3.000 MHz (`$4000..=$4001`), mixed mono via native-rate resampling.
//! - Video: 256x240 visible (`0..256`, `8..248` of 384x262 @ 59.637 Hz), 256-entry RGB444 PROM
//!   palette, 4-quadrant 32x32 16x16x3bpp split-row-scroll ROM-based background tilemap with
//!   category 0/1 sprite priority, 128 16x16x3bpp sprites with double-height, and 32x32 8x8x2bpp
//!   foreground text layer.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_deco16::{
    Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, CustomOpAction, DecryptorConfig,
    TrapInfo,
};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{DecoScreen, DecodedGfx};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East Express Raider / Western Express hardware.
pub const DRIVER_ID: &str = "deco_exprraid";

/// Static driver factory registered in `cab-drivers`.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East Express Raider / Western Express",
    create: create_driver,
};

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y0: i32 = 8;
const TOTAL_SCANLINES: usize = 262;
const VBLANK_START_LINE: usize = 248;
const PIXEL_CLK_HZ: f64 = 6_000_000.0;
const REFRESH_HZ: f64 = PIXEL_CLK_HZ / (384.0 * 262.0); // 59.63740458015267 Hz
const MAIN_HZ: u64 = 1_500_000;
const SLAVE_E_HZ: u64 = 1_500_000;
const YM1_CLK_HZ: u64 = 1_500_000;
const YM2_CLK_HZ: u64 = 3_000_000;

const EXPRRAID_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

// ---------------------------------------------------------------------------
// ROM Set Descriptors (7 sets)
// ---------------------------------------------------------------------------

static EXPRRAID_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cz01-2e.16b",
        size: 0x4000,
        crc32: 0xa0ae_6756,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz00-4e.15a",
        size: 0x8000,
        crc32: 0x910f_6ccc,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static EXPRRAID_SLAVE: &[RomEntry] = &[RomEntry {
    name: "cz02-1.2a",
    size: 0x8000,
    crc32: 0x552e_6112,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static EXPRRAID_CHARS: &[RomEntry] = &[RomEntry {
    name: "cz07.5b",
    size: 0x4000,
    crc32: 0x686b_ac23,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static EXPRRAID_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "cz09.16h",
        size: 0x8000,
        crc32: 0x1ed2_50d1,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz08.14h",
        size: 0x8000,
        crc32: 0x2293_fc61,
        offset: 0x08000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz13.16k",
        size: 0x8000,
        crc32: 0x7c3b_fd00,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz12.14k",
        size: 0x8000,
        crc32: 0xea22_94c8,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz11.13k",
        size: 0x8000,
        crc32: 0xb741_8335,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz10.11k",
        size: 0x8000,
        crc32: 0x2f61_1978,
        offset: 0x28000,
        flags: RomFlags::NONE,
    },
];
static EXPRRAID_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "cz04.8e",
        size: 0x8000,
        crc32: 0x643a_1bd3,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz05.8f",
        size: 0x8000,
        crc32: 0xc445_70bf,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz06.8h",
        size: 0x8000,
        crc32: 0xb9bb_448b,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static EXPRRAID_BGTILEMAP: &[RomEntry] = &[RomEntry {
    name: "cz03.12f",
    size: 0x8000,
    crc32: 0x6ce1_1971,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static EXPRRAID_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "cy-17.5b",
        size: 0x0100,
        crc32: 0xda31_dfbc,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cy-16.6b",
        size: 0x0100,
        crc32: 0x51f2_5b4c,
        offset: 0x0100,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cy-15.7b",
        size: 0x0100,
        crc32: 0xa616_8d7f,
        offset: 0x0200,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cy-14.9b",
        size: 0x0100,
        crc32: 0x52aa_d300,
        offset: 0x0300,
        flags: RomFlags::NONE,
    },
];
static EXPRRAID_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "pal16r4a.5c",
        size: 0x0104,
        crc32: 0xd66a_aa87,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4a.5e",
        size: 0x0104,
        crc32: 0x9a87_66a7,
        offset: 0x0200,
        flags: RomFlags::OPTIONAL,
    },
];
static EXPRRAID_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: EXPRRAID_MAIN },
    RomRegionDesc { name: "slave", total_size: 0x10000, fill_byte: 0xFF, entries: EXPRRAID_SLAVE },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: EXPRRAID_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: EXPRRAID_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EXPRRAID_BGTILES,
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: EXPRRAID_BGTILEMAP,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PLDS },
];
static EXPRRAID_DESC: RomSetDesc = RomSetDesc {
    shortname: "exprraid",
    parent: None,
    bios: None,
    description: "Express Raider (World, Rev 4)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: EXPRRAID_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EXPRRAID_REGIONS,
};

static EXPRRAIDU_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cz01-5a.16b",
        size: 0x4000,
        crc32: 0xdc8f_9fba,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cz00-5.15a",
        size: 0x8000,
        crc32: 0xa812_90bc,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static EXPRRAIDU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: EXPRRAIDU_MAIN,
    },
    RomRegionDesc { name: "slave", total_size: 0x10000, fill_byte: 0xFF, entries: EXPRRAID_SLAVE },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: EXPRRAID_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: EXPRRAID_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EXPRRAID_BGTILES,
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: EXPRRAID_BGTILEMAP,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PLDS },
];
static EXPRRAIDU_DESC: RomSetDesc = RomSetDesc {
    shortname: "exprraidu",
    parent: Some("exprraid"),
    bios: None,
    description: "Express Raider (US, rev 5)",
    year: "1986",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: EXPRRAID_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EXPRRAIDU_REGIONS,
};

static EXPRRAIDI_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cz01-2e.16b",
        size: 0x4000,
        crc32: 0xa0ae_6756,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "exraidi6.15a",
        size: 0x8000,
        crc32: 0xa3d9_8118,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static EXPRRAIDI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: EXPRRAIDI_MAIN,
    },
    RomRegionDesc { name: "slave", total_size: 0x10000, fill_byte: 0xFF, entries: EXPRRAID_SLAVE },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: EXPRRAID_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: EXPRRAID_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: EXPRRAID_BGTILES,
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: EXPRRAID_BGTILEMAP,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PLDS },
];
static EXPRRAIDI_DESC: RomSetDesc = RomSetDesc {
    shortname: "exprraidi",
    parent: Some("exprraid"),
    bios: None,
    description: "Express Raider (Italy)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: EXPRRAID_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: EXPRRAIDI_REGIONS,
};

static WEXPRESS_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "cy01-2.16b",
        size: 0x4000,
        crc32: 0xa0ae_6756,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cy00-4.15a",
        size: 0x8000,
        crc32: 0xc66d_4dd3,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static WEXPRESS_SLAVE: &[RomEntry] = &[RomEntry {
    name: "cy02-1.2a",
    size: 0x8000,
    crc32: 0x552e_6112,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];
static WEXPRESS_BGTILES: &[RomEntry] = &[
    RomEntry {
        name: "cy04.8e",
        size: 0x8000,
        crc32: 0xf2e9_3ff0,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cy05.8f",
        size: 0x8000,
        crc32: 0xc445_70bf,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cy06.8h",
        size: 0x8000,
        crc32: 0xc3a5_6de5,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static WEXPRESS_BGTILEMAP: &[RomEntry] = &[RomEntry {
    name: "cy03.12f",
    size: 0x8000,
    crc32: 0x242e_3e64,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static WEXPRESS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: WEXPRESS_MAIN },
    RomRegionDesc { name: "slave", total_size: 0x10000, fill_byte: 0xFF, entries: WEXPRESS_SLAVE },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: EXPRRAID_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: EXPRRAID_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: WEXPRESS_BGTILES,
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: WEXPRESS_BGTILEMAP,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PLDS },
];
static WEXPRESS_DESC: RomSetDesc = RomSetDesc {
    shortname: "wexpress",
    parent: Some("exprraid"),
    bios: None,
    description: "Western Express (Japan, rev 4)",
    year: "1986",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: EXPRRAID_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WEXPRESS_REGIONS,
};

static WEXPRESSB1_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "2.16b",
        size: 0x4000,
        crc32: 0xea5e_5a8f,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.15a",
        size: 0x8000,
        crc32: 0xa7da_ae12,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static WEXPRESSB1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: WEXPRESSB1_MAIN,
    },
    RomRegionDesc { name: "slave", total_size: 0x10000, fill_byte: 0xFF, entries: WEXPRESS_SLAVE },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: EXPRRAID_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: EXPRRAID_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: WEXPRESS_BGTILES,
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: WEXPRESS_BGTILEMAP,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PROMS },
    RomRegionDesc { name: "plds", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PLDS },
];
static WEXPRESSB1_DESC: RomSetDesc = RomSetDesc {
    shortname: "wexpressb1",
    parent: Some("exprraid"),
    bios: None,
    description: "Western Express (bootleg set 1)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: EXPRRAID_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WEXPRESSB1_REGIONS,
};

static WEXPRESSB2_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "wexpress.3",
        size: 0x4000,
        crc32: 0xb4dd_0fa4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wexpress.1",
        size: 0x8000,
        crc32: 0xe846_6596,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static WEXPRESSB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: WEXPRESSB2_MAIN,
    },
    RomRegionDesc { name: "slave", total_size: 0x10000, fill_byte: 0xFF, entries: WEXPRESS_SLAVE },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: EXPRRAID_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: EXPRRAID_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: WEXPRESS_BGTILES,
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: WEXPRESS_BGTILEMAP,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PROMS },
];
static WEXPRESSB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "wexpressb2",
    parent: Some("exprraid"),
    bios: None,
    description: "Western Express (bootleg set 2)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: EXPRRAID_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WEXPRESSB2_REGIONS,
};

static WEXPRESSB3_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "s2.16b",
        size: 0x4000,
        crc32: 0x40d7_0fcb,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s1.15a",
        size: 0x8000,
        crc32: 0x7c57_3824,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];
static WEXPRESSB3_BGTILEMAP: &[RomEntry] = &[RomEntry {
    name: "3.12f",
    size: 0x8000,
    crc32: 0x242e_3e64,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static WEXPRESSB3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: WEXPRESSB3_MAIN,
    },
    RomRegionDesc { name: "slave", total_size: 0x10000, fill_byte: 0xFF, entries: WEXPRESS_SLAVE },
    RomRegionDesc { name: "chars", total_size: 0x04000, fill_byte: 0x00, entries: EXPRRAID_CHARS },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: EXPRRAID_SPRITES,
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: WEXPRESS_BGTILES,
    },
    RomRegionDesc {
        name: "bgtilemap",
        total_size: 0x08000,
        fill_byte: 0x00,
        entries: WEXPRESSB3_BGTILEMAP,
    },
    RomRegionDesc { name: "proms", total_size: 0x00400, fill_byte: 0x00, entries: EXPRRAID_PROMS },
];
static WEXPRESSB3_DESC: RomSetDesc = RomSetDesc {
    shortname: "wexpressb3",
    parent: Some("exprraid"),
    bios: None,
    description: "Western Express (bootleg set 3)",
    year: "1986",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: EXPRRAID_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WEXPRESSB3_REGIONS,
};

/// All static ROM set descriptors for the `exprraid` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &EXPRRAID_DESC,
    &EXPRRAIDU_DESC,
    &EXPRRAIDI_DESC,
    &WEXPRESS_DESC,
    &WEXPRESSB1_DESC,
    &WEXPRESSB2_DESC,
    &WEXPRESSB3_DESC,
];

// ---------------------------------------------------------------------------
// Palette & Graphics Decoding Helpers
// ---------------------------------------------------------------------------

#[inline]
const fn pal4bit(v: u8) -> u8 {
    let c = v & 0x0F;
    (c << 4) | c
}

/// Decodes MAME `palette_device::RGB_444_PROMS` (3 separate 256-byte R, G, B PROMs).
fn build_exprraid_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    for i in 0..256usize {
        let r = pal4bit(proms.get(i).copied().unwrap_or(0));
        let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
        let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
        pal.set_rgb(i, r, g, b);
    }
    pal
}

#[allow(clippy::too_many_arguments)]
fn decode_gfx_count(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    let planes = plane_offsets.len();
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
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

/// Expands the first 32 KiB of `bgtiles` into 64 KiB (`exprraid_state::gfx_expand`).
fn expand_bgtiles(bgtiles: &mut [u8]) {
    if bgtiles.len() < 0x10000 {
        return;
    }
    let mut offs = 0x10000 - 0x1000;
    let mut i = 0x8000 - 0x1000;
    loop {
        bgtiles.copy_within(i..i + 0x1000, offs);
        offs -= 0x1000;
        bgtiles.copy_within(i..i + 0x1000, offs);
        if i == 0 {
            break;
        }
        offs -= 0x1000;
        i -= 0x1000;
    }
}

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    let planes = [0, 4];
    let xoff = [0x2000 * 8, 0x2000 * 8 + 1, 0x2000 * 8 + 2, 0x2000 * 8 + 3, 0, 1, 2, 3];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    decode_gfx_count(rom, 8, 8, 1024, &planes, &xoff, &yoff, 8 * 8)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let planes = [2 * 2048 * 32 * 8, 2048 * 32 * 8, 0];
    let xoff = [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    decode_gfx_count(rom, 16, 16, 2048, &planes, &xoff, &yoff, 32 * 8)
}

fn decode_bg_banks(expanded_bgtiles: &[u8]) -> Vec<DecodedGfx> {
    let xoff = [
        0,
        1,
        2,
        3,
        1024 * 32 * 2,
        1024 * 32 * 2 + 1,
        1024 * 32 * 2 + 2,
        1024 * 32 * 2 + 3,
        128,
        129,
        130,
        131,
        128 + 1024 * 32 * 2,
        128 + 1024 * 32 * 2 + 1,
        128 + 1024 * 32 * 2 + 2,
        128 + 1024 * 32 * 2 + 3,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let planes1 = [4, 0x10000 * 8, 0x10000 * 8 + 4];
    let planes2 = [0, 0x11000 * 8, 0x11000 * 8 + 4];

    let mut banks = Vec::with_capacity(8);
    for quad in 0..4usize {
        let base = quad * 0x4000;
        let slice = expanded_bgtiles.get(base..).unwrap_or(&[]);
        banks.push(decode_gfx_count(slice, 16, 16, 128, &planes1, &xoff, &yoff, 32 * 8));
        banks.push(decode_gfx_count(slice, 16, 16, 128, &planes2, &xoff, &yoff, 32 * 8));
    }
    banks
}

#[inline]
fn pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    const DEADZONE: i16 = 8192;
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

#[inline]
fn scale_cycles(base: u64, pct: u32) -> u64 {
    ((base * u64::from(pct.clamp(25, 400))) / 100).max(1)
}

#[inline]
fn frame_audio_samples(sample_rate: u32, refresh_hz: f64, frac_num: &mut u64) -> usize {
    let denom = (refresh_hz * 1_000_000.0).round().max(1.0) as u64;
    let total = u64::from(sample_rate) * 1_000_000 + *frac_num;
    let count = total / denom;
    *frac_num = total % denom;
    count as usize
}

// ---------------------------------------------------------------------------
// Hardware State & Bus Adapters
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExprraidVariant {
    /// Original DECO16 hardware with big-endian vectors at `$FFF0..=$FFF7`.
    Deco16Original,
    /// `wexpressb1`: DECO16 opcodes with standard 6502 LE vectors at `$FFFA..=$FFFF`.
    WexpressB1,
    /// `wexpressb2`: Plain 6502 bootleg with VBlank mapped at `$3800` and NMI coins.
    WexpressB2,
    /// `wexpressb3`: Plain 6502 bootleg with VBlank mapped at `$FFC0` and NMI coins.
    WexpressB3,
}

struct ExprraidHw {
    desc: &'static RomSetDesc,
    variant: ExprraidVariant,

    main_rom: Vec<u8>,
    slave_rom: Vec<u8>,
    bgtilemap: Vec<u8>,
    chars: DecodedGfx,
    sprites: DecodedGfx,
    bg_banks: Vec<DecodedGfx>,
    palette: Palette,

    main_ram: [u8; 0x600],
    spriteram: [u8; 0x200],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    slave_ram: [u8; 0x2000],

    prot_value: u8,
    bg_index: [u8; 4],
    scroll_x: [u8; 2],
    scroll_y: u8,
    flip_screen: bool,
    main_irq: bool,
    sound_latch: u8,
    slave_nmi_pending: bool,
    vblank: bool,
    prev_coin_mask: u8,

    ym1: Ym2203,
    ym2: Opl,
    ym1_clk_acc: u64,
    ym2_clk_acc: u64,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    mixer: AudioMixer,
    audio_frac: u64,

    input: FrameInput,
    dsw0_base: u8,
    dsw1_base: u8,
    cpu_speed_percent: u32,
    screen: DecoScreen,
}

impl ExprraidHw {
    fn remap_deco16_vectors(&self) -> bool {
        self.variant == ExprraidVariant::Deco16Original
    }

    fn vblank_mem_addr(&self) -> Option<u16> {
        match self.variant {
            ExprraidVariant::WexpressB2 => Some(0x3800),
            ExprraidVariant::WexpressB3 => Some(0xFFC0),
            _ => None,
        }
    }

    fn bootleg_coin_nmi(&self) -> bool {
        matches!(self.variant, ExprraidVariant::WexpressB2 | ExprraidVariant::WexpressB3)
    }

    fn read_in0(&self) -> u8 {
        if self.vblank { 0x02 } else { 0x00 }
    }

    fn read_dsw0(&self) -> u8 {
        if self.input.dip_a != 0 { self.input.dip_a } else { self.dsw0_base }
    }

    fn read_in1(&self) -> u8 {
        let p1 = pad_with_stick(&self.input, 0);
        let p2 = self.input.pads[1].0;
        let mut v = 0xFFu8;
        if (p1 & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (p1 & ArcadePad::UP) != 0 {
            v &= !0x04;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v &= !0x08;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if (p1 & ArcadePad::START) != 0 {
            v &= !0x40;
        }
        if (p2 & ArcadePad::START) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_in2(&self) -> u8 {
        let p2 = pad_with_stick(&self.input, 1);
        let p1_raw = self.input.pads[0].0;
        let p2_raw = self.input.pads[1].0;
        let mut v = 0xFFu8;
        if (p2 & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (p2 & ArcadePad::UP) != 0 {
            v &= !0x04;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            v &= !0x08;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        if (p1_raw & ArcadePad::COIN) != 0 {
            v &= !0x40;
        }
        if (p2_raw & ArcadePad::COIN) != 0 {
            v &= !0x80;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        let mut v = if self.input.dip_b != 0 { self.input.dip_b } else { self.dsw1_base };
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x40;
        }
        v
    }

    fn current_coin_irq_mask(&self) -> u8 {
        let p1 = self.input.pads[0].0;
        let p2 = self.input.pads[1].0;
        let mut m = 0u8;
        if !self.bootleg_coin_nmi() {
            if (p1 & ArcadePad::COIN) != 0 {
                m |= 0x01;
            }
            if (p2 & ArcadePad::COIN) != 0 {
                m |= 0x02;
            }
        }
        if (p1 & ArcadePad::SERVICE) != 0 || self.input.service_active {
            m |= 0x04;
        }
        m
    }

    fn bootleg_nmi_active(&self) -> bool {
        self.bootleg_coin_nmi()
            && (self.input.pads[0].has(ArcadePad::COIN) || self.input.pads[1].has(ArcadePad::COIN))
    }

    fn main_read(&self, addr: u16) -> u8 {
        if self.vblank_mem_addr() == Some(addr) {
            return self.read_in0();
        }
        if self.remap_deco16_vectors() && addr >= 0xFFFA {
            // DECO CPU-16 big-endian vectors: RESET=$FFF0/$FFF1, IRQ=$FFF2/$FFF3, NMI=$FFF6/$FFF7
            let mapped = match addr {
                0xFFFA => 0xFFF7,
                0xFFFB => 0xFFF6,
                0xFFFC => 0xFFF1,
                0xFFFD => 0xFFF0,
                0xFFFE => 0xFFF3,
                0xFFFF => 0xFFF2,
                _ => addr,
            };
            return self.main_rom.get(usize::from(mapped)).copied().unwrap_or(0xFF);
        }
        match addr {
            0x0000..=0x05FF => self.main_ram[usize::from(addr)],
            0x0600..=0x07FF => self.spriteram[usize::from(addr - 0x0600)],
            0x0800..=0x0BFF => self.videoram[usize::from(addr - 0x0800)],
            0x0C00..=0x0FFF => self.colorram[usize::from(addr - 0x0C00)],
            0x1800 => self.read_dsw0(),
            0x1801 => self.read_in1(),
            0x1802 => self.read_in2(),
            0x1803 => self.read_dsw1(),
            0x2800 => self.prot_value,
            0x2801 => 0x02,
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x05FF => self.main_ram[usize::from(addr)] = val,
            0x0600..=0x07FF => self.spriteram[usize::from(addr - 0x0600)] = val,
            0x0800..=0x0BFF => self.videoram[usize::from(addr - 0x0800)] = val,
            0x0C00..=0x0FFF => self.colorram[usize::from(addr - 0x0C00)] = val,
            0x2000 => self.main_irq = false,
            0x2001 => {
                self.sound_latch = val;
                self.slave_nmi_pending = true;
            }
            0x2002 => self.flip_screen = (val & 0x01) != 0,
            0x2003 => {} // DMA swap
            0x2800..=0x2803 => self.bg_index[usize::from(addr - 0x2800)] = val,
            0x2804 => self.scroll_y = val,
            0x2805..=0x2806 => self.scroll_x[usize::from(addr - 0x2805)] = val,
            0x2807 => match val {
                0x80 => self.prot_value = self.prot_value.wrapping_add(1),
                0x90 => self.prot_value = 0,
                _ => {}
            },
            _ => {}
        }
    }

    fn slave_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.slave_ram[usize::from(addr)],
            0x2000..=0x2001 => self.ym1.read_port((addr & 1) as u8),
            0x4000..=0x4001 => self.ym2.read_port((addr & 1) as u8),
            0x6000 => {
                self.slave_nmi_pending = false;
                self.sound_latch
            }
            0x8000..=0xFFFF => self.slave_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn slave_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.slave_ram[usize::from(addr)] = val,
            0x2000..=0x2001 => self.ym1.write_port((addr & 1) as u8, val),
            0x4000..=0x4001 => self.ym2.write_port((addr & 1) as u8, val),
            _ => {}
        }
    }

    fn step_sound_chips(&mut self, ym1_clks: u64, ym2_clks: u64, render_audio: bool) {
        self.ym1_clk_acc += ym1_clks;
        loop {
            let cps = u64::from(self.ym1.clocks_per_sample());
            if self.ym1_clk_acc < cps {
                break;
            }
            self.ym1_clk_acc -= cps;
            if render_audio {
                self.ym1_buf.push(half(
                    self.ym1.step_sample_mixed(route(0.30, YM2203_FM), route(0.30, YM2203_SSG)),
                ));
            } else {
                self.ym1.step_timers_only(1);
            }
        }

        self.ym2_clk_acc += ym2_clks;
        let opl_cps = u64::from(self.ym2.clocks_per_sample());
        while self.ym2_clk_acc >= opl_cps {
            self.ym2_clk_acc -= opl_cps;
            if render_audio {
                self.ym2_buf.push(self.ym2.step_sample());
            } else {
                self.ym2.step_timers_only(1);
            }
        }
    }

    fn draw_bg_category(&mut self, want_cat1: bool) {
        let flip = self.flip_screen;
        let scrolly = i32::from(self.scroll_y);

        for sy in 0..SCREEN_H as i32 {
            let crt_y = sy + VIS_Y0;
            let map_y = if flip {
                (511 - ((crt_y + scrolly) & 511)) as usize
            } else {
                ((crt_y + scrolly) & 511) as usize
            };
            let scroll_row = (map_y >> 8) & 1;
            let scrollx = i32::from(self.scroll_x[scroll_row]);
            let tile_row = (map_y >> 4) & 0x1F;
            let py = map_y & 0x0F;

            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip {
                    (511 - ((sx + scrollx) & 511)) as usize
                } else {
                    ((sx + scrollx) & 511) as usize
                };
                let tile_col = (map_x >> 4) & 0x1F;
                let mut px = map_x & 0x0F;

                let quadrant =
                    (if tile_col >= 16 { 1 } else { 0 }) + (if tile_row >= 16 { 2 } else { 0 });
                let offs = (tile_row & 0x0F) * 16
                    + (tile_col & 0x0F)
                    + usize::from(self.bg_index[quadrant] & 0x3F) * 0x100;

                let data = self.bgtilemap.get(offs).copied().unwrap_or(0);
                let attr = self.bgtilemap.get(offs + 0x4000).copied().unwrap_or(0);
                let is_cat1 = (attr & 0x80) != 0;
                if is_cat1 != want_cat1 {
                    continue;
                }

                let bank = (2 * usize::from(attr & 0x03) + usize::from((data & 0x80) >> 7)) & 7;
                let code = usize::from(data & 0x7F);
                let color = usize::from((attr & 0x18) >> 3);
                if (attr & 0x04) != 0 {
                    px = 15 - px;
                }
                let pen = self.bg_banks[bank].tile(code)[py * 16 + px];
                let pal_idx = (color << 3) + usize::from(pen);
                self.screen.set_pixel(sx as u32, sy as u32, self.palette.get(pal_idx));
            }
        }
    }

    fn draw_sprites(&mut self) {
        let flip = self.flip_screen;
        for offs in (0..0x200usize).step_by(4) {
            let attr = self.spriteram[offs + 1];
            let code = usize::from(self.spriteram[offs + 3]) + (usize::from(attr & 0xE0) << 3);
            let color = usize::from((attr & 0x03) + ((attr & 0x08) >> 1));
            let mut fx = (attr & 0x04) != 0;
            let mut fy = false;
            let mut sx = ((248 - i32::from(self.spriteram[offs + 2])) & 0xFF) - 8;
            let mut sy = i32::from(self.spriteram[offs]);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                fx = !fx;
                fy = !fy;
            }

            self.blit_sprite(code, color, fx, fy, sx, sy);
            if (attr & 0x10) != 0 {
                let sy2 = sy + if flip { -16 } else { 16 };
                self.blit_sprite(code + 1, color, fx, fy, sx, sy2);
            }
        }
    }

    fn blit_sprite(&mut self, code: usize, color: usize, fx: bool, fy: bool, sx: i32, sy: i32) {
        let tile = self.sprites.tile(code);
        if tile.is_empty() {
            return;
        }
        let pal_base = 64 + ((color & 7) << 3);
        for py in 0..16i32 {
            let screen_y = sy + py - VIS_Y0;
            if !(0..SCREEN_H as i32).contains(&screen_y) {
                continue;
            }
            let src_y = if fy { (15 - py) as usize } else { py as usize };
            let src_row = src_y * 16;
            for px in 0..16i32 {
                let screen_x = sx + px;
                if !(0..SCREEN_W as i32).contains(&screen_x) {
                    continue;
                }
                let src_x = if fx { (15 - px) as usize } else { px as usize };
                let pen = tile[src_row + src_x];
                if pen != 0 {
                    self.screen.set_pixel(
                        screen_x as u32,
                        screen_y as u32,
                        self.palette.get(pal_base + usize::from(pen)),
                    );
                }
            }
        }
    }

    fn draw_fg(&mut self) {
        let flip = self.flip_screen;
        for sy in 0..SCREEN_H as i32 {
            let crt_y = sy + VIS_Y0;
            let map_y = if flip { 255 - crt_y } else { crt_y } as usize;
            let row = (map_y >> 3) & 0x1F;
            let py = map_y & 7;
            for sx in 0..SCREEN_W as i32 {
                let map_x = if flip { 255 - sx } else { sx } as usize;
                let col = (map_x >> 3) & 0x1F;
                let px = map_x & 7;
                let ti = row * 32 + col;
                let attr = self.colorram[ti];
                let code = usize::from(self.videoram[ti]) + (usize::from(attr & 0x07) << 8);
                let color = usize::from((attr & 0x10) >> 4);
                let pen = self.chars.tile(code)[py * 8 + px];
                if pen != 0 {
                    let pal_idx = 128 + (color << 2) + usize::from(pen);
                    self.screen.set_pixel(sx as u32, sy as u32, self.palette.get(pal_idx));
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.screen.clear(self.palette.get(0));
        self.draw_bg_category(false);
        self.draw_sprites();
        self.draw_bg_category(true);
        self.draw_fg();
    }
}

struct MainBus<'a>(&'a mut ExprraidHw);

impl Deco16Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }

    fn read_io(&mut self, addr: u16) -> u8 {
        if (addr & 1) == 1 { self.0.read_in0() } else { 0xFF }
    }

    fn deco_custom_op(&mut self, info: TrapInfo) -> CustomOpAction {
        match info.opcode {
            // DECO16 $67 imm8: reads AS_IO port 0 into A.
            0x67 => {
                let v = self.read_io(0);
                CustomOpAction::Complete { set_a: Some(v), extra_bytes: 1, extra_cycles: 1 }
            }
            // DECO16 $4B imm8: reads AS_IO port 1 (IN0 / VBlank) into A.
            0x4B | 0xBB => CustomOpAction::Complete {
                set_a: Some(self.0.read_in0()),
                extra_bytes: 1,
                extra_cycles: 1,
            },
            0x87 => CustomOpAction::Default,
            0x0B | 0x2B => {
                CustomOpAction::Complete { set_a: None, extra_bytes: 1, extra_cycles: 1 }
            }
            0x3F => CustomOpAction::Complete { set_a: None, extra_bytes: 2, extra_cycles: 2 },
            _ => CustomOpAction::Default,
        }
    }

    fn illegal_opcode(&mut self, info: TrapInfo) -> forge_deco16::TrapAction {
        match info.opcode {
            // DECO16 $8F imm8 (VBL): 2-byte I/O write instruction.
            0x8F => forge_deco16::TrapAction::Handled { extra_bytes: 1, extra_cycles: 2 },
            _ => forge_deco16::TrapAction::Default,
        }
    }

    fn nmi(&mut self) -> bool {
        self.0.bootleg_nmi_active()
    }

    fn irq(&mut self) -> bool {
        self.0.main_irq
    }
}

struct SlaveBus<'a>(&'a mut ExprraidHw);

impl M6809Bus for SlaveBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.slave_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.0.slave_write(addr, val);
    }
}

// ---------------------------------------------------------------------------
// Driver Struct & Trait Implementation
// ---------------------------------------------------------------------------

/// Complete Data East Express Raider / Western Express arcade board driver.
pub struct ExprraidDriver {
    main_cpu: Deco16Cpu,
    slave_cpu: M6809Cpu,
    hw: ExprraidHw,
}

impl ExprraidDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = match desc.shortname {
            "wexpressb1" => ExprraidVariant::WexpressB1,
            "wexpressb2" => ExprraidVariant::WexpressB2,
            "wexpressb3" => ExprraidVariant::WexpressB3,
            _ => ExprraidVariant::Deco16Original,
        };

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let slave_rom = rom_set.require_region("slave")?.to_vec();
        let bgtilemap = rom_set.require_region("bgtilemap")?.to_vec();
        let chars_raw = rom_set.require_region("chars")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let mut bgtiles_raw = rom_set.require_region("bgtiles")?.to_vec();
        let proms_raw = rom_set.require_region("proms")?;

        expand_bgtiles(&mut bgtiles_raw);
        let chars = decode_chars(chars_raw);
        let sprites = decode_sprites(sprites_raw);
        let bg_banks = decode_bg_banks(&bgtiles_raw);
        let palette = build_exprraid_palette(proms_raw);

        let main_cfg = match variant {
            ExprraidVariant::Deco16Original | ExprraidVariant::WexpressB1 => {
                Deco16Config::deco16().with_vbl_opcode(false)
            }
            ExprraidVariant::WexpressB2 | ExprraidVariant::WexpressB3 => {
                Deco16Config::encrypted_6502(DecryptorConfig::identity())
            }
        };

        let hw = ExprraidHw {
            desc,
            variant,
            main_rom,
            slave_rom,
            bgtilemap,
            chars,
            sprites,
            bg_banks,
            palette,
            main_ram: [0; 0x600],
            spriteram: [0; 0x200],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            slave_ram: [0; 0x2000],
            prot_value: 0,
            bg_index: [0; 4],
            scroll_x: [0; 2],
            scroll_y: 0,
            flip_screen: false,
            main_irq: false,
            sound_latch: 0,
            slave_nmi_pending: false,
            vblank: false,
            prev_coin_mask: 0,
            ym1: Ym2203::new(),
            ym2: Opl::ym3526(),
            ym1_clk_acc: 0,
            ym2_clk_acc: 0,
            ym1_buf: Vec::with_capacity(512),
            ym2_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
            input: FrameInput::default(),
            dsw0_base: 0xBF,
            dsw1_base: 0xFF,
            cpu_speed_percent: config.cpu_speed_percent,
            screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        };

        let mut driver =
            Self { main_cpu: Deco16Cpu::with_config(main_cfg), slave_cpu: M6809Cpu::new(), hw };
        driver.apply_config(config);
        driver.reset();
        Ok(driver)
    }
}

/// Instantiates a Data East Express Raider / Western Express board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ExprraidDriver::new(rom_set, config)?))
}

impl ArcadeDriver for ExprraidDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        match self.hw.variant {
            ExprraidVariant::Deco16Original | ExprraidVariant::WexpressB1 => {
                "DECO CPU-16 @ 1.50 MHz + MC6809 @ 1.50 MHz, YM2203 + YM3526, 256x240".to_string()
            }
            ExprraidVariant::WexpressB2 | ExprraidVariant::WexpressB3 => {
                "6502 @ 1.50 MHz + MC6809 @ 1.50 MHz, YM2203 + YM3526, 256x240 (bootleg)"
                    .to_string()
            }
        }
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent;
        // DSW0 default: 0xBF (1C/1C Mode 1, flip off, upright)
        let dsw0 = 0xBFu8;
        // DSW1 default: 0xFF (3 lives, 50k bonus, easy, demo sounds on, service inactive)
        let diff_bits: u8 = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Default => 0x18,
            Difficulty::Normal => 0x10,
            Difficulty::Hard => 0x08,
            Difficulty::Hardest => 0x00,
        };
        let dsw1 = 0xE7 | diff_bits;
        self.hw.dsw0_base = if config.dip_a != 0 { config.dip_a } else { dsw0 };
        self.hw.dsw1_base = if config.dip_b != 0 { config.dip_b } else { dsw1 };
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.colorram.fill(0);
        self.hw.slave_ram.fill(0);
        self.hw.prot_value = 0;
        self.hw.bg_index = [0; 4];
        self.hw.scroll_x = [0; 2];
        self.hw.scroll_y = 0;
        self.hw.flip_screen = false;
        self.hw.main_irq = false;
        self.hw.sound_latch = 0;
        self.hw.slave_nmi_pending = false;
        self.hw.vblank = false;
        self.hw.prev_coin_mask = 0;
        self.hw.ym1.reset();
        self.hw.ym2.reset();
        self.hw.ym1_clk_acc = 0;
        self.hw.ym2_clk_acc = 0;
        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();
        self.hw.mixer.reset();
        self.hw.audio_frac = 0;

        self.main_cpu.reset();
        self.slave_cpu.set_irq(false);
        self.slave_cpu.set_firq(false);
        self.slave_cpu.set_nmi(false);
        let mut bus = SlaveBus(&mut self.hw);
        self.slave_cpu.reset(&mut bus);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;

        let coin_mask = self.hw.current_coin_irq_mask();
        let newly_pressed = coin_mask & !self.hw.prev_coin_mask;
        self.hw.prev_coin_mask = coin_mask;
        if newly_pressed != 0 {
            self.hw.main_irq = true;
        }

        self.hw.ym1_buf.clear();
        self.hw.ym2_buf.clear();

        let main_frame_cyc =
            scale_cycles((MAIN_HZ as f64 / REFRESH_HZ).round() as u64, self.hw.cpu_speed_percent);
        let slave_frame_cyc = (SLAVE_E_HZ as f64 / REFRESH_HZ).round() as u64;
        let ym1_frame_clk = (YM1_CLK_HZ as f64 / REFRESH_HZ).round() as u64;
        let ym2_frame_clk = (YM2_CLK_HZ as f64 / REFRESH_HZ).round() as u64;

        // 384x262 pixels at 6 MHz (`exprraid.cpp` `set_raw`): frames start at VBLANK (line 248), each
        // CPU on its own clock.
        let (main_start, _) = crate::frame::bounds(self.main_cpu.cycles(), main_frame_cyc);
        let (slave_start, _) = crate::frame::bounds(self.slave_cpu.cycles(), slave_frame_cyc);
        let mut ym1_done = 0u64;
        let mut ym2_done = 0u64;

        for l in 0..TOTAL_SCANLINES {
            let line = (VBLANK_START_LINE + l) % TOTAL_SCANLINES;
            self.hw.vblank = !(VIS_Y0 as usize..VBLANK_START_LINE).contains(&line);

            let step_idx = (l + 1) as u64;
            let main_target =
                (main_start + (main_frame_cyc * step_idx / TOTAL_SCANLINES as u64) as i64) as u64;
            let slave_target =
                (slave_start + (slave_frame_cyc * step_idx / TOTAL_SCANLINES as u64) as i64) as u64;
            let ym1_target = (ym1_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);
            let ym2_target = (ym2_frame_clk * step_idx) / (TOTAL_SCANLINES as u64);

            while self.main_cpu.cycles() < main_target {
                let mut bus = MainBus(&mut self.hw);
                self.main_cpu.step(&mut bus);
            }

            self.hw.step_sound_chips(ym1_target - ym1_done, ym2_target - ym2_done, render_audio);
            ym1_done = ym1_target;
            ym2_done = ym2_target;

            while self.slave_cpu.cycles() < slave_target {
                // Only assert NMI once 6809 has initialized S (armed NMI), so an early boot
                // soundlatch write does not consume the edge while NMI is still disarmed.
                let nmi_line = self.hw.slave_nmi_pending && self.slave_cpu.s != 0;
                self.slave_cpu.set_nmi(nmi_line);
                self.slave_cpu.set_irq(self.hw.ym2.irq());
                let mut bus = SlaveBus(&mut self.hw);
                self.slave_cpu.step(&mut bus);
            }
        }

        if render_video {
            self.hw.render_frame();
        }

        let out_frames =
            frame_audio_samples(self.hw.mixer.sample_rate(), REFRESH_HZ, &mut self.hw.audio_frac);
        self.hw.mixer.begin_frame(out_frames);
        if render_audio {
            self.hw.mixer.mix_resampled_mono(&self.hw.ym1_buf, DOUBLE);
            self.hw.mixer.mix_resampled_mono(&self.hw.ym2_buf, route(0.60, OPL));
        }
        self.hw.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.hw.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"EXRD", 1, |io, _| {
            self.main_cpu.state(io);
            self.slave_cpu.state(io);
            self.hw.main_ram.state(io);
            self.hw.spriteram.state(io);
            self.hw.videoram.state(io);
            self.hw.colorram.state(io);
            self.hw.slave_ram.state(io);
            self.hw.prot_value.state(io);
            self.hw.bg_index.state(io);
            self.hw.scroll_x.state(io);
            self.hw.scroll_y.state(io);
            self.hw.flip_screen.state(io);
            self.hw.main_irq.state(io);
            self.hw.sound_latch.state(io);
            self.hw.slave_nmi_pending.state(io);
            self.hw.vblank.state(io);
            self.hw.prev_coin_mask.state(io);
            self.hw.ym1.state(io);
            self.hw.ym2.state(io);
            self.hw.ym1_clk_acc.state(io);
            self.hw.ym2_clk_acc.state(io);
            self.hw.mixer.state(io);
            self.hw.audio_frac.state(io);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_sets_count_and_driver_id() {
        assert_eq!(ROM_SETS.len(), 7);
        for desc in ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
        }
    }

    #[test]
    fn bgtiles_expand_duplicates_4k_blocks() {
        let mut buf = vec![0u8; 0x20000];
        for blk in 0..8usize {
            buf[blk * 0x1000] = (blk + 1) as u8;
        }
        expand_bgtiles(&mut buf);
        for blk in 0..8usize {
            assert_eq!(buf[(blk * 2) * 0x1000], (blk + 1) as u8);
            assert_eq!(buf[(blk * 2 + 1) * 0x1000], (blk + 1) as u8);
        }
    }
}
