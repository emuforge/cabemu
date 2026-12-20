//! Data East's Astro Fighter board's ROM sets, from MAME 0.289's `src/mame/dataeast/astrof.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Astro Fighter (set 1).
pub static ASTROF: RomSetDesc = RomSetDesc {
    shortname: "astrof",
    parent: None,
    bios: None,
    description: "Astro Fighter (set 1)",
    year: "1979",
    manufacturer: "Data East",
    driver_id: "astrof",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 56.308461,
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
                rom("afii.6", 0xd000, 0x800, 0xD6CD13A4),
                rom("afii.5", 0xd800, 0x800, 0x6FD3C4DF),
                rom("afii.4", 0xe000, 0x800, 0x9612DAE3),
                rom("afii.3", 0xe800, 0x800, 0x5A0FEF42),
                rom("afii.2", 0xf000, 0x800, 0x69F8A4FC),
                rom("afii.1", 0xf800, 0x800, 0x322C09D2),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("astrf.clr", 0x0, 0x20, 0x61329FD1)]),
    ],
};

/// Tomahawk 777 (rev 5).
pub static TOMAHAWK: RomSetDesc = RomSetDesc {
    shortname: "tomahawk",
    parent: None,
    bios: None,
    description: "Tomahawk 777 (rev 5)",
    year: "1980",
    manufacturer: "Data East",
    driver_id: "astrof",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 56.308461,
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
                rom("thawk.l8", 0xdc00, 0x400, 0xB01DAB4B),
                rom("thawk.l7", 0xe000, 0x400, 0x3A6549E8),
                rom("thawk.l6", 0xe400, 0x400, 0x863E47F7),
                rom("thawk.l5", 0xe800, 0x400, 0xDE0183BC),
                rom("thawk.l4", 0xec00, 0x400, 0x11E9C7EA),
                rom("thawk.l3", 0xf000, 0x400, 0xEC44D388),
                rom("thawk.l2", 0xf400, 0x400, 0xDC0A0F54),
                rom("thawk.l1", 0xf800, 0x400, 0x1D9DAB9C),
                rom("thawk.l0", 0xfc00, 0x400, 0xD21A1EBA),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("t777.clr", 0x0, 0x20, 0xD6A528FD)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&ASTROF, &TOMAHAWK];
