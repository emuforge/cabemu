//! ROM sets of `captaven.rs`, from MAME 0.289's `captaven.cpp` (BSD-3-Clause, Bryan McPhail).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::captaven::DRIVER_ID;

/// The board's sets.
pub static ROM_SETS: &[RomSetDesc] = &[RomSetDesc {
    shortname: "captaven",
    parent: None,
    bios: None,
    description: "Captain America and The Avengers (Asia Version 1.4)",
    year: "1991",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 7_000_000.0 / (442.0 * 274.0),
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CAPTAVEN_REGIONS,
}];

static CAPTAVEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "hn_00-4.1e",
                size: 0x20000,
                crc32: 0x147f_b094,
                offset: 0x0,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "hn_01-4.1h",
                size: 0x20000,
                crc32: 0x11ec_db95,
                offset: 0x1,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "hn_02-4.1k",
                size: 0x20000,
                crc32: 0x35d2_681f,
                offset: 0x2,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "hn_03-4.1m",
                size: 0x20000,
                crc32: 0x3b59_ba05,
                offset: 0x3,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "man-12.3e",
                size: 0x20000,
                crc32: 0xd626_1e98,
                offset: 0x80000,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "man-13.3h",
                size: 0x20000,
                crc32: 0x40f0_764d,
                offset: 0x80001,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "man-14.3k",
                size: 0x20000,
                crc32: 0x7cb9_a4bd,
                offset: 0x80002,
                flags: RomFlags::SKIP_3,
            },
            RomEntry {
                name: "man-15.3m",
                size: 0x20000,
                crc32: 0xc785_4fe8,
                offset: 0x80003,
                flags: RomFlags::SKIP_3,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "hj_08.17k",
            size: 0x10000,
            crc32: 0x361f_bd16,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "man-00.8a",
            size: 0x80000,
            crc32: 0x7855_a607,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x500000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "man-05.16a",
                size: 0x100000,
                crc32: 0xd44d_1995,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "man-04.14a",
                size: 0x100000,
                crc32: 0x5414_92a1,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "man-03.12a",
                size: 0x100000,
                crc32: 0x2d9c_52b2,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "man-02.11a",
                size: 0x100000,
                crc32: 0x0767_4c05,
                offset: 0x300000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "man-01.10a",
                size: 0x100000,
                crc32: 0xae71_4ada,
                offset: 0x400000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "man-06.17a",
                size: 0x100000,
                crc32: 0xa9a6_4297,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "man-07.18a",
                size: 0x100000,
                crc32: 0xb1db_200c,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "man-08.17c",
                size: 0x100000,
                crc32: 0x28e9_8e66,
                offset: 0x300000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "man-09.21c",
                size: 0x100000,
                crc32: 0x1921_245d,
                offset: 0x100000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "oki2",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "man-10.14k",
            size: 0x80000,
            crc32: 0x0132_c578,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "oki1",
        total_size: 0x80000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "man-11.16k",
            size: 0x80000,
            crc32: 0x0dc6_0a4c,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x600,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "ts-00.4h",
                size: 0x117,
                crc32: 0xebc2_908e,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ts-01.5h",
                size: 0x117,
                crc32: 0xc776_a980,
                offset: 0x200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ts-02.12l",
                size: 0x1bf,
                crc32: 0x6f26_528c,
                offset: 0x400,
                flags: RomFlags::NONE,
            },
        ],
    },
];
