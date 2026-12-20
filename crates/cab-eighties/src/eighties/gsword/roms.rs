//! ROM sets, from MAME 0.289's `src/mame/taito/gsword.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Great Swordsman (World?).
pub static GSWORD: RomSetDesc = RomSetDesc {
    shortname: "gsword",
    parent: None,
    bios: None,
    description: "Great Swordsman (World?)",
    year: "1984",
    manufacturer: "Allumer / Taito",
    driver_id: "gsword",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("ac10-01.2c", 0x0, 0x2000, 0x511B9389),
                rom("ac1-2.2d", 0x2000, 0x2000, 0xD772ACCF),
                rom("ac10-03.2e", 0x4000, 0x2000, 0x413A0CE6),
                rom("ac1-4.2f", 0x6000, 0x2000, 0xCA9D206D),
                rom("ac1-5.2h", 0x8000, 0x1000, 0x2A892326),
            ],
        ),
        region(
            "sub",
            0x10000,
            0x00,
            &[
                rom("ac10-15.5h", 0x0, 0x2000, 0xB74E9D43),
                rom("ac0-16.7h", 0x2000, 0x2000, 0x10ACCC10),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[
                rom("ac10-12.3a", 0x0, 0x2000, 0x56EAC59F),
                rom("ac10-13.4a", 0x2000, 0x2000, 0x3A920EAA),
                rom("ac10-14.3d", 0x4000, 0x2000, 0x819DB933),
                rom("ac10-17.4d", 0x6000, 0x2000, 0x87817985),
            ],
        ),
        region("mcu1", 0x400, 0x00, &[rom("aa-013.9.5a", 0x0, 0x400, 0xE546AA52)]),
        region("mcu2", 0x400, 0x00, &[rom("aa-016.9c", 0x0, 0x400, 0xE546AA52)]),
        region("mcu3", 0x400, 0x00, &[rom("aa-017.9g", 0x0, 0x400, 0x8672007D)]),
        region(
            "gfx1",
            0x4000,
            0x00,
            &[
                rom("ac1-10.9n", 0x0, 0x2000, 0x517C571B),
                rom("ac1-11.9p", 0x2000, 0x2000, 0x7A1D8A3A),
            ],
        ),
        region("gfx2", 0x2000, 0x00, &[rom("ac1-6.9e", 0x0, 0x2000, 0x1B0A3CB7)]),
        region(
            "gfx3",
            0x4000,
            0x00,
            &[
                rom("ac0-7.9f", 0x0, 0x2000, 0xEF5F28C6),
                rom("ac0-8.9h", 0x2000, 0x2000, 0x46824B30),
            ],
        ),
        region(
            "proms",
            0x360,
            0x00,
            &[
                rom("ac0-1.11c", 0x0, 0x100, 0x5C4B2ADC),
                rom("ac0-2.11cd", 0x100, 0x100, 0x966BDA66),
                rom("ac0-3.8c", 0x200, 0x100, 0xDAE13F77),
                rom("003.4e", 0x300, 0x20, 0x43A548B8),
                rom("004.4d", 0x320, 0x20, 0x43A548B8),
                rom("005.3h", 0x340, 0x20, 0xE8D6DEC0),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&GSWORD];
