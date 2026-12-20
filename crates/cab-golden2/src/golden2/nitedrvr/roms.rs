//! Night Driver ROM sets, from MAME 0.289's `src/mame/atari/nitedrvr.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Night Driver.
pub static NITEDRVR: RomSetDesc = RomSetDesc {
    shortname: "nitedrvr",
    parent: None,
    bios: None,
    description: "Night Driver",
    year: "1976",
    manufacturer: "Atari",
    driver_id: "nitedrvr",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.114504,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 6,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("006569-01.d2", 0x9000, 0x800, 0x7AFA7542),
                rom("006570-01.f2", 0x9800, 0x800, 0xBF5D77B1),
                rom("006570-01.f2", 0xf800, 0x800, 0xBF5D77B1),
            ],
        ),
        region("gfx", 0x200, 0x00, &[rom("006568-01.p2", 0x0, 0x200, 0xF80D8889)]),
        region("sync_prom", 0x100, 0x00, &[rom("006559-01.h7", 0x0, 0x100, 0x5A8D0E42)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&NITEDRVR];
