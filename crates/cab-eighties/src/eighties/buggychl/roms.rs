//! ROM sets, from MAME 0.289's `src/mame/taito/buggychl.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Buggy Challenge.
pub static BUGGYCHL: RomSetDesc = RomSetDesc {
    shortname: "buggychl",
    parent: None,
    bios: None,
    description: "Buggy Challenge",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "buggychl",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Rotate270,
    },
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x1c000,
            0x00,
            &[
                rom("a22-04-2.23", 0x0, 0x4000, 0x16445A6A),
                rom("a22-05-2.22", 0x4000, 0x4000, 0xD57430B2),
                rom("a22-01.3", 0x10000, 0x4000, 0xAF3B7554),
                rom("a22-02.2", 0x14000, 0x4000, 0xB8A645FB),
                rom("a22-03.1", 0x18000, 0x4000, 0x5F45D469),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("a22-24.28", 0x0, 0x4000, 0x1E7F841F)]),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a22-19.31", 0x0, 0x800, 0x06A71DF0)]),
        region(
            "sprites",
            0x20000,
            0x00,
            &[
                rom("a22-06.111", 0x0, 0x4000, 0x1DF91B17),
                rom("a22-07.110", 0x4000, 0x4000, 0x2F0AB9B7),
                rom("a22-08.109", 0x8000, 0x4000, 0x49CB2134),
                rom("a22-09.108", 0xc000, 0x4000, 0xE682E200),
                rom("a22-10.107", 0x10000, 0x4000, 0x653B7E25),
                rom("a22-11.106", 0x14000, 0x4000, 0x8057B55C),
                rom("a22-12.105", 0x18000, 0x4000, 0x8B365B24),
                rom("a22-13.104", 0x1c000, 0x4000, 0x2C6D68FE),
            ],
        ),
        region(
            "sprite_zoom_table",
            0x4000,
            0x00,
            &[
                rom("a22-14.59", 0x0, 0x2000, 0xA450B3EF),
                rom("a22-15.115", 0x2000, 0x1000, 0x337A0C14),
                rom("a22-16.116", 0x3000, 0x1000, 0x337A0C14),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BUGGYCHL];
