//! Static ROM manifest for the Mitchell / Data East `mirage` board family (`mirage`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `mirage.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::mirage::DRIVER_ID;

static MIRAGE_DESC: RomSetDesc = RomSetDesc {
    shortname: "mirage",
    parent: None,
    bios: None,
    description: "Mirage Youjuu Mahjongden (Japan)",
    year: "1994",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 58.0,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "mr_00-.2a",
                    size: 0x40000,
                    crc32: 0x3A53F33D,
                    offset: 0x00000,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "mr_01-.3a",
                    size: 0x40000,
                    crc32: 0xA0B758AA,
                    offset: 0x00001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "mbl-00.7a",
                size: 0x100000,
                crc32: 0x2E258B7B,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x400000,
            fill_byte: 0x00,
            entries: &[
                RomEntry {
                    name: "mbl-01.11a",
                    size: 0x200000,
                    crc32: 0x895BE69A,
                    offset: 0x200000,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "mbl-02.12a",
                    size: 0x200000,
                    crc32: 0x474F6104,
                    offset: 0x000000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki_bgm_raw",
            total_size: 0x200000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "mbl-03.10a",
                size: 0x200000,
                crc32: 0x4A599703,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "oki_sfx",
            total_size: 0x100000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "mbl-04.12k",
                size: 0x100000,
                crc32: 0xB533123D,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

/// All ROM sets supported by the `deco_mirage` driver.
pub static ROM_SETS: &[&RomSetDesc] = &[&MIRAGE_DESC];
