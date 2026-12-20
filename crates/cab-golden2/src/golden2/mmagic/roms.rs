//! Monkey Magic ROM sets, from MAME 0.289's `src/mame/nintendo/mmagic.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Monkey Magic.
pub static MMAGIC: RomSetDesc = RomSetDesc {
    shortname: "mmagic",
    parent: None,
    bios: None,
    description: "Monkey Magic",
    year: "1979",
    manufacturer: "Nintendo",
    driver_id: "mmagic",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x1800,
            0x00,
            &[
                rom("1ai.2a", 0x0, 0x400, 0xEC772E2E),
                rom("2ai.3a", 0x400, 0x400, 0xE5D482CA),
                rom("3ai.4a", 0x800, 0x400, 0xE8D38DEB),
                rom("4ai.45a", 0xc00, 0x400, 0x3048BD6C),
                rom("5ai.5a", 0x1000, 0x400, 0x2CAB8F04),
            ],
        ),
        region(
            "tiles",
            0x800,
            0x00,
            &[
                rom("6h.6hi", 0x0, 0x200, 0xB6321B6F),
                rom("7h.7hi", 0x200, 0x200, 0x9EC0E82C),
                rom("6j.6jk", 0x400, 0x200, 0x7CE83302),
            ],
        ),
        region("colors", 0x200, 0x00, &[rom("7j.7jk", 0x0, 0x200, 0xB7EB8E1C)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&MMAGIC];
