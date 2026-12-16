//! Static ROM set descriptors for the Mitchell / Data East Mad Motor (`madmotor`)
//! DECO 16-bit 68000 arcade prototype board (2 sets from audited MAME `mame0289`
//! `src/mame/dataeast/madmotor.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::madmotor::DRIVER_ID;

const MADMOTOR_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 240, refresh_hz: 58.0, orientation: Orientation::Horizontal };

static MADMOTOR_AUDIO: &[RomEntry] = &[RomEntry {
    name: "14.l7",
    size: 0x1_0000,
    crc32: 0x1c28_a7e5,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static MADMOTOR_CHAR: &[RomEntry] = &[
    RomEntry {
        name: "04.a9",
        size: 0x1_0000,
        crc32: 0x833c_a3ab,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "05.a11",
        size: 0x1_0000,
        crc32: 0xa691_fbfe,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static MADMOTOR_TILES1: &[RomEntry] = &[
    RomEntry {
        name: "10.a19",
        size: 0x2_0000,
        crc32: 0x9dbf_482b,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "11.a21",
        size: 0x2_0000,
        crc32: 0x593c_48a9,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static MADMOTOR_TILES2: &[RomEntry] = &[
    RomEntry {
        name: "06.a13",
        size: 0x2_0000,
        crc32: 0x4488_50e5,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "07.a14",
        size: 0x2_0000,
        crc32: 0xede4_d141,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "08.a16",
        size: 0x2_0000,
        crc32: 0xc380_e5e5,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "09.a18",
        size: 0x2_0000,
        crc32: 0x1ee3_326a,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static MADMOTOR_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "15.h11",
        size: 0x2_0000,
        crc32: 0x90ae_9f74,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "16.h13",
        size: 0x2_0000,
        crc32: 0xe96a_c815,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "17.h14",
        size: 0x2_0000,
        crc32: 0xabad_9a1b,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "18.h16",
        size: 0x2_0000,
        crc32: 0x96d8_d64b,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "19.j13",
        size: 0x2_0000,
        crc32: 0xcbd8_c9b8,
        offset: 0x8_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "20.j14",
        size: 0x2_0000,
        crc32: 0x47f7_06a8,
        offset: 0xc_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "21.j16",
        size: 0x2_0000,
        crc32: 0x9c72_d364,
        offset: 0x8_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "22.j18",
        size: 0x2_0000,
        crc32: 0x1e78_aa60,
        offset: 0xc_0001,
        flags: RomFlags::SKIP_1,
    },
];

static MADMOTOR_OKI1: &[RomEntry] = &[RomEntry {
    name: "12.h1",
    size: 0x2_0000,
    crc32: 0xc202_d200,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static MADMOTOR_OKI2: &[RomEntry] = &[RomEntry {
    name: "13.h3",
    size: 0x2_0000,
    crc32: 0xcc4d_65e9,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static MADMOTOR_PROMS: &[RomEntry] = &[RomEntry {
    name: "fm-23.19h",
    size: 0x0100,
    crc32: 0x6d51_adf8,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL,
}];

// --- madmotor (prototype, set 1) ---

static MADMOTOR_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "02-2.b4",
        size: 0x2_0000,
        crc32: 0x50b5_54e0,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "00-2.b1",
        size: 0x2_0000,
        crc32: 0x2d6a_1b3f,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "03-2.b6",
        size: 0x2_0000,
        crc32: 0x442a_0a52,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "01-2.b3",
        size: 0x2_0000,
        crc32: 0xe246_876e,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static MADMOTOR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: MADMOTOR_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: MADMOTOR_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x2_0000, fill_byte: 0x00, entries: MADMOTOR_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: MADMOTOR_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: MADMOTOR_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: MADMOTOR_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x4_0000, fill_byte: 0x00, entries: MADMOTOR_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x4_0000, fill_byte: 0x00, entries: MADMOTOR_OKI2 },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: MADMOTOR_PROMS },
];

static MADMOTOR_DESC: RomSetDesc = RomSetDesc {
    shortname: "madmotor",
    parent: None,
    bios: None,
    description: "Mad Motor (prototype, set 1)",
    year: "1989",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: MADMOTOR_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MADMOTOR_REGIONS,
};

// --- madmotora (prototype, set 2) ---

static MADMOTORA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "02.b4",
        size: 0x2_0000,
        crc32: 0x18d3_dba8,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "00.b1",
        size: 0x2_0000,
        crc32: 0x6863_42c6,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "03.b6",
        size: 0x2_0000,
        crc32: 0x442a_0a52,
        offset: 0x4_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "01.b3",
        size: 0x2_0000,
        crc32: 0xe246_876e,
        offset: 0x4_0001,
        flags: RomFlags::SKIP_1,
    },
];

static MADMOTORA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: MADMOTORA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: MADMOTOR_AUDIO,
    },
    RomRegionDesc { name: "char", total_size: 0x2_0000, fill_byte: 0x00, entries: MADMOTOR_CHAR },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x4_0000,
        fill_byte: 0x00,
        entries: MADMOTOR_TILES1,
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: MADMOTOR_TILES2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: MADMOTOR_SPRITES,
    },
    RomRegionDesc { name: "oki1", total_size: 0x4_0000, fill_byte: 0x00, entries: MADMOTOR_OKI1 },
    RomRegionDesc { name: "oki2", total_size: 0x4_0000, fill_byte: 0x00, entries: MADMOTOR_OKI2 },
    RomRegionDesc { name: "proms", total_size: 0x0100, fill_byte: 0x00, entries: MADMOTOR_PROMS },
];

static MADMOTORA_DESC: RomSetDesc = RomSetDesc {
    shortname: "madmotora",
    parent: Some("madmotor"),
    bios: None,
    description: "Mad Motor (prototype, set 2)",
    year: "1989",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: MADMOTOR_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MADMOTORA_REGIONS,
};

/// All registered ROM sets for the Mitchell / Data East Mad Motor board family.
pub static ROM_SETS: &[&RomSetDesc] = &[&MADMOTOR_DESC, &MADMOTORA_DESC];
