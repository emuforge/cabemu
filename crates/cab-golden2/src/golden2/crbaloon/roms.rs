//! Crazy Balloon ROM sets, from MAME 0.289's `src/mame/taito/crbaloon.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Crazy Balloon (set 1).
pub static CRBALOON: RomSetDesc = RomSetDesc {
    shortname: "crbaloon",
    parent: None,
    bios: None,
    description: "Crazy Balloon (set 1)",
    year: "1980",
    manufacturer: "Taito",
    driver_id: "crbaloon",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.559876,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("cl01.bin", 0x0, 0x800, 0x9D4EEF0B),
                rom("cl02.bin", 0x800, 0x800, 0x10F7A6F7),
                rom("cl03.bin", 0x1000, 0x800, 0x44ED6030),
                rom("cl04.bin", 0x1800, 0x800, 0x62F66F6C),
                rom("cl05.bin", 0x2000, 0x800, 0xC8F1E2BE),
                rom("cl06.bin", 0x2800, 0x800, 0x7D465691),
            ],
        ),
        region("gfx1", 0x800, 0x00, &[rom("cl07.bin", 0x0, 0x800, 0x2C1FBEA8)]),
        region("gfx2", 0x800, 0x00, &[rom("cl08.bin", 0x0, 0x800, 0xBA898659)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CRBALOON];
