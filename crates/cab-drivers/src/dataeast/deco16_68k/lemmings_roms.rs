//! Static ROM set descriptors for the Data East Lemmings (`lemmings`) DECO 16-bit
//! 68000 arcade prototype board (1 set from audited MAME `mame0289`
//! `src/mame/dataeast/lemmings.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::lemmings::DRIVER_ID;

const LEMMINGS_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

static LEMMINGS_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "lemmings.5",
        size: 0x2_0000,
        crc32: 0xe9a2_b439,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lemmings.1",
        size: 0x2_0000,
        crc32: 0xbf52_293b,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lemmings.6",
        size: 0x2_0000,
        crc32: 0x0e3d_c0ea,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lemmings.2",
        size: 0x2_0000,
        crc32: 0x0cf3_d7ce,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lemmings.7",
        size: 0x2_0000,
        crc32: 0xd020_219c,
        offset: 0x8_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lemmings.3",
        size: 0x2_0000,
        crc32: 0xc635_494a,
        offset: 0x8_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lemmings.8",
        size: 0x2_0000,
        crc32: 0x9166_ce09,
        offset: 0xc_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lemmings.4",
        size: 0x2_0000,
        crc32: 0xaa84_5488,
        offset: 0xc_0001,
        flags: RomFlags::SKIP_1,
    },
];

static LEMMINGS_AUDIO: &[RomEntry] = &[RomEntry {
    name: "lemmings.15",
    size: 0x1_0000,
    crc32: 0xf0b2_4a35,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static LEMMINGS_SPRITES1: &[RomEntry] = &[
    RomEntry {
        name: "lemmings.9",
        size: 0x1_0000,
        crc32: 0xe064_42f5,
        offset: 0x0_0003,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "lemmings.10",
        size: 0x1_0000,
        crc32: 0x3639_8848,
        offset: 0x0_0002,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "lemmings.11",
        size: 0x1_0000,
        crc32: 0xb46a_54e5,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_3,
    },
];

static LEMMINGS_SPRITES2: &[RomEntry] = &[
    RomEntry {
        name: "lemmings.12",
        size: 0x1_0000,
        crc32: 0xdc90_47ff,
        offset: 0x0_0003,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "lemmings.13",
        size: 0x1_0000,
        crc32: 0x7cc1_5491,
        offset: 0x0_0002,
        flags: RomFlags::SKIP_3,
    },
    RomEntry {
        name: "lemmings.14",
        size: 0x1_0000,
        crc32: 0xc162_788f,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_3,
    },
];

static LEMMINGS_OKI: &[RomEntry] = &[RomEntry {
    name: "lemmings.16",
    size: 0x2_0000,
    crc32: 0xf747_847c,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static LEMMINGS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10_0000,
        fill_byte: 0xFF,
        entries: LEMMINGS_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: LEMMINGS_AUDIO,
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: LEMMINGS_SPRITES1,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: LEMMINGS_SPRITES2,
    },
    RomRegionDesc { name: "oki", total_size: 0x4_0000, fill_byte: 0x00, entries: LEMMINGS_OKI },
];

static LEMMINGS_DESC: RomSetDesc = RomSetDesc {
    shortname: "lemmings",
    parent: None,
    bios: None,
    description: "Lemmings (US prototype)",
    year: "1991",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: LEMMINGS_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: LEMMINGS_REGIONS,
};

/// All registered ROM sets for the Data East Lemmings arcade board family.
pub static ROM_SETS: &[&RomSetDesc] = &[&LEMMINGS_DESC];
