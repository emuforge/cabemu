//! Static ROM manifest for the NDK / Data East `dreambal` board family (`dreambal`).
//!
//! Derived from audited MAME `mame0289` (`BSD-3-Clause`): `dreambal.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::dreambal::DRIVER_ID;

static DREAMBAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "dreambal",
    parent: None,
    bios: None,
    description: "Dream Ball (Japan V2.4)",
    year: "1993",
    manufacturer: "NDK / Data East",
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
            entries: &[RomEntry {
                name: "mm_00-2.1c",
                size: 0x20000,
                crc32: 0x257F6AD1,
                offset: 0x00000,
                flags: RomFlags::SWAP_16,
            }],
        },
        RomRegionDesc {
            name: "tiles",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "mm_01-1.12b",
                size: 0x80000,
                crc32: 0xDC9CC708,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x80000,
            fill_byte: 0x00,
            entries: &[RomEntry {
                name: "mm_01-1.12f",
                size: 0x20000,
                crc32: 0x4F134BE7,
                offset: 0x00000,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

/// All ROM sets supported by the `deco_dreambal` driver.
pub static ROM_SETS: &[&RomSetDesc] = &[&DREAMBAL_DESC];
