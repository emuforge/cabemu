//! Cheeky Mouse ROM sets, from MAME 0.289's `src/mame/universal/cheekyms.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Cheeky Mouse.
pub static CHEEKYMS: RomSetDesc = RomSetDesc {
    shortname: "cheekyms",
    parent: None,
    bios: None,
    description: "Cheeky Mouse",
    year: "1980",
    manufacturer: "Universal",
    driver_id: "cheekyms",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 58.639833,
        orientation: Orientation::Rotate270,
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
                rom("cm03.c5", 0x0, 0x800, 0x1AD0CB40),
                rom("cm04.c6", 0x800, 0x800, 0x2238F607),
                rom("cm05.c7", 0x1000, 0x800, 0x4169EBA8),
                rom("cm06.c8", 0x1800, 0x800, 0x7031660C),
            ],
        ),
        region(
            "chars",
            0x1000,
            0x00,
            &[rom("cm02.c2", 0x0, 0x800, 0x885887C3), rom("cm01.c1", 0x800, 0x800, 0x26F73BD7)],
        ),
        region(
            "sprites",
            0x1000,
            0x00,
            &[rom("cm07.n5", 0x0, 0x800, 0x2738C88D), rom("cm08.n6", 0x800, 0x800, 0xB3FBD4AC)],
        ),
        region(
            "proms",
            0x60,
            0x00,
            &[
                rom("cm.m9", 0x0, 0x20, 0xDB9C59A5),
                rom("cm.m8", 0x20, 0x20, 0x2386BC68),
                rom("cm.p3", 0x40, 0x20, 0x6AC41516),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CHEEKYMS];
