//! Static ROM manifests for the Data East `pktgaldx` board family
//! (`pktgaldx`, `pktgaldxj`, `pktgaldxa`, `pktgaldxb`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `pktgaldx.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::pktgaldx::DRIVER_ID;

const PKTGALDX_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 58.0, orientation: Orientation::Horizontal };

static PKTGALDX_TILES: &[RomEntry] = &[RomEntry {
    name: "maz-02.2h",
    size: 0x100000,
    crc32: 0xC9D35A59,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static PKTGALDX_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "maz-00.1b",
        size: 0x80000,
        crc32: 0xFA3071F4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "maz-01.3b",
        size: 0x80000,
        crc32: 0x4934FE21,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

static PKTGALDX_OKI1: &[RomEntry] = &[RomEntry {
    name: "ke01.14f",
    size: 0x20000,
    crc32: 0x8A106263,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static PKTGALDX_OKI2: &[RomEntry] = &[RomEntry {
    name: "maz-03.13f",
    size: 0x100000,
    crc32: 0xA313C964,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static PKTGALDX_DESC: RomSetDesc = RomSetDesc {
    shortname: "pktgaldx",
    parent: None,
    bios: None,
    description: "Pocket Gal Deluxe (Europe v3.00)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PKTGALDX_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "ke00-2.12a",
                size: 0x80000,
                crc32: 0xB04BAF3A,
                offset: 0x00000,
                flags: RomFlags::SWAP_16,
            }],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_SPRITES,
        },
        RomRegionDesc {
            name: "oki1",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: PKTGALDX_OKI1,
        },
        RomRegionDesc {
            name: "oki2",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_OKI2,
        },
    ],
};

static PKTGALDXJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "pktgaldxj",
    parent: Some("pktgaldx"),
    bios: None,
    description: "Pocket Gal Deluxe (Japan v3.00)",
    year: "1993",
    manufacturer: "Data East Corporation (Nihon System license)",
    driver_id: DRIVER_ID,
    screen: PKTGALDX_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "kg00-2.12a",
                size: 0x80000,
                crc32: 0x62DC4137,
                offset: 0x00000,
                flags: RomFlags::SWAP_16,
            }],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_SPRITES,
        },
        RomRegionDesc {
            name: "oki1",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: PKTGALDX_OKI1,
        },
        RomRegionDesc {
            name: "oki2",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_OKI2,
        },
    ],
};

static PKTGALDXA_DESC: RomSetDesc = RomSetDesc {
    shortname: "pktgaldxa",
    parent: Some("pktgaldx"),
    bios: None,
    description: "Pocket Gal Deluxe (Asia v3.00)",
    year: "1992",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: PKTGALDX_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "rom.12a",
                size: 0x80000,
                crc32: 0xC4C7CC68,
                offset: 0x00000,
                flags: RomFlags::SWAP_16,
            }],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_TILES,
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_SPRITES,
        },
        RomRegionDesc {
            name: "oki1",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: PKTGALDX_OKI1,
        },
        RomRegionDesc {
            name: "oki2",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: PKTGALDX_OKI2,
        },
    ],
};

static PKTGALDXB_DESC: RomSetDesc = RomSetDesc {
    shortname: "pktgaldxb",
    parent: Some("pktgaldx"),
    bios: None,
    description: "Pocket Gal Deluxe (Europe v3.00, bootleg)",
    year: "1993",
    manufacturer: "bootleg (Data West)",
    driver_id: DRIVER_ID,
    screen: PKTGALDX_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "4.bin",
                    size: 0x80000,
                    crc32: 0x67CE30AA,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "5.bin",
                    size: 0x80000,
                    crc32: 0x64CB4C33,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x400000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "11.bin",
                    size: 0x80000,
                    crc32: 0xA8C8F1FD,
                    offset: 0x000000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "6.bin",
                    size: 0x80000,
                    crc32: 0x0E3335A1,
                    offset: 0x000001,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "10.bin",
                    size: 0x80000,
                    crc32: 0x9DD743A9,
                    offset: 0x100000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "7.bin",
                    size: 0x80000,
                    crc32: 0x0EBF12B5,
                    offset: 0x100001,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "9.bin",
                    size: 0x80000,
                    crc32: 0x078F371C,
                    offset: 0x200001,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "8.bin",
                    size: 0x80000,
                    crc32: 0x40F5A032,
                    offset: 0x200000,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "oki1",
            total_size: 0x40000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "1.bin",
                size: 0x20000,
                crc32: 0x8A106263,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "oki2",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "3.bin",
                    size: 0x80000,
                    crc32: 0x4638747B,
                    offset: 0x00000,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "2.bin",
                    size: 0x80000,
                    crc32: 0xF841D995,
                    offset: 0x80000,
                    flags: RomFlags::NONE,
                },
            ],
        },
    ],
};

/// All ROM sets supported by the `deco_pktgaldx` driver.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&PKTGALDX_DESC, &PKTGALDXJ_DESC, &PKTGALDXA_DESC, &PKTGALDXB_DESC];
