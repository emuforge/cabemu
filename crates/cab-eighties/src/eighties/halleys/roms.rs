//! ROM sets, from MAME 0.289's `src/mame/taito/halleys.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Halley's Comet (US).
pub static HALLEYSC: RomSetDesc = RomSetDesc {
    shortname: "halleysc",
    parent: None,
    bios: None,
    description: "Halley's Comet (US)",
    year: "1986",
    manufacturer: "Taito America (Coin-It license)",
    driver_id: "halleys",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 59.500000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("a62_01.30", 0x0, 0x4000, 0xA5E82B3E),
                rom("a62_02.31", 0x4000, 0x4000, 0x25F5BCD3),
                rom("a62-15.52", 0x8000, 0x4000, 0xE65D8312),
                rom("a62_04.50", 0xc000, 0x4000, 0xFAD74DFE),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("a62_13.5", 0x0, 0x2000, 0x7CE290DB),
                rom("a62_14.4", 0x2000, 0x2000, 0xEA74B1A2),
            ],
        ),
        region(
            "gfx1",
            0x20000,
            0x00,
            &[
                rom("a62_12.78", 0x0, 0x4000, 0xC5834A7A),
                rom("a62_10.77", 0x4000, 0x4000, 0x3AE7231E),
                rom("a62_08.80", 0x8000, 0x4000, 0xB9210DBE),
                rom("a62-16.79", 0xc000, 0x4000, 0x1165A622),
                rom("a62_11.89", 0x10000, 0x4000, 0xD0E9974E),
                rom("a62_09.88", 0x14000, 0x4000, 0xE93EF281),
                rom("a62_07.91", 0x18000, 0x4000, 0x64C95E8B),
                rom("a62_05.90", 0x1c000, 0x4000, 0xC3C877EF),
            ],
        ),
        region(
            "proms",
            0x60,
            0x00,
            &[
                rom("a26-13.109", 0x0, 0x20, 0xEC449AEE),
                rom("a26-13.110", 0x20, 0x20, 0xEC449AEE),
                rom("a26-13.111", 0x40, 0x20, 0xEC449AEE),
            ],
        ),
    ],
};

/// Ben Bero Beh (Japan).
pub static BENBEROB: RomSetDesc = RomSetDesc {
    shortname: "benberob",
    parent: None,
    bios: None,
    description: "Ben Bero Beh (Japan)",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "halleys",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 59.500000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("a26_01.31", 0x4000, 0x4000, 0x9ED566BA),
                rom("a26_02.52", 0x8000, 0x4000, 0xA563A033),
                rom("a26_03.50", 0xc000, 0x4000, 0x975849EF),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("a26_12.5", 0x0, 0x4000, 0x7FD728F3)]),
        region(
            "gfx1",
            0x20000,
            0x00,
            &[
                rom("a26_06.78", 0x0, 0x4000, 0x79AE2E58),
                rom("a26_07.77", 0x4000, 0x4000, 0xFE976343),
                rom("a26_04.80", 0x8000, 0x4000, 0x77D10723),
                rom("a26_05.79", 0xc000, 0x4000, 0x098EEBCC),
                rom("a26_10.89", 0x10000, 0x4000, 0x3D406060),
                rom("a26_11.88", 0x14000, 0x4000, 0x4561836A),
                rom("a26_08.91", 0x18000, 0x4000, 0x7E63059D),
                rom("a26_09.90", 0x1c000, 0x4000, 0xEBD9A16C),
            ],
        ),
        region(
            "proms",
            0x60,
            0x00,
            &[
                rom("a26_13.r", 0x0, 0x20, 0xEC449AEE),
                rom("a26_13.g", 0x20, 0x20, 0xEC449AEE),
                rom("a26_13.b", 0x40, 0x20, 0xEC449AEE),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&HALLEYSC, &BENBEROB];
