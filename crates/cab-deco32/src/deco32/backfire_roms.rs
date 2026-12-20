//! ROM set of `backfire.rs`, from MAME 0.289's `backfire.cpp` (BSD-3-Clause, David Haywood).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::backfire::DRIVER_ID;

/// The sets.
pub static ROM_SETS: &[RomSetDesc] = &[RomSetDesc {
    shortname: "backfire",
    parent: None,
    bios: None,
    description: "Backfire! (Data East, Japan, set 1)",
    year: "1995",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 640,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: true,
    regions: BACKFIRE_REGIONS,
}];

static BACKFIRE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "ra00-0.2j",
                size: 0x80000,
                crc32: 0x790d_a069,
                offset: 0x2,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
            RomEntry {
                name: "ra01-0.3j",
                size: 0x80000,
                crc32: 0x447c_b57b,
                offset: 0x0,
                flags: RomFlags::GROUP_2_SKIP_2,
            },
        ],
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbz-00.9a",
                size: 0x200000,
                crc32: 0x1098_d504,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbz-01.10a",
                size: 0x200000,
                crc32: 0x19b8_1e5c,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "tiles2",
        total_size: 0x100000,
        fill_byte: 0x0,
        entries: &[RomEntry {
            name: "mbz-02.12a",
            size: 0x100000,
            crc32: 0x2bd2_b0a1,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "sprites1",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbz-03.15a",
                size: 0x200000,
                crc32: 0x2e81_8569,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbz-04.16a",
                size: 0x200000,
                crc32: 0x67bd_afb1,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x400000,
        fill_byte: 0x0,
        entries: &[
            RomEntry {
                name: "mbz-03.18a",
                size: 0x200000,
                crc32: 0x2e81_8569,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbz-04.19a",
                size: 0x200000,
                crc32: 0x67bd_afb1,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "ymz",
        total_size: 0x400000,
        fill_byte: 0xff,
        entries: &[
            RomEntry {
                name: "mbz-05.17l",
                size: 0x200000,
                crc32: 0x947c_1da6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mbz-06.19l",
                size: 0x80000,
                crc32: 0x4a38_c635,
                offset: 0x200000,
                flags: RomFlags::NONE,
            },
        ],
    },
];
