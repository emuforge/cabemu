//! Super Breakout ROM sets, from MAME 0.289's `src/mame/atari/sbrkout.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Super Breakout (rev 04).
pub static SBRKOUT: RomSetDesc = RomSetDesc {
    shortname: "sbrkout",
    parent: None,
    bios: None,
    description: "Super Breakout (rev 04)",
    year: "1978",
    manufacturer: "Atari",
    driver_id: "sbrkout",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.114504,
        orientation: Orientation::Rotate270,
    },
    players: 1,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x4000,
            0x00,
            &[
                rom("033453.c1", 0x2800, 0x800, 0xA35D00E3),
                rom("033454.d1", 0x3000, 0x800, 0xD42EA79A),
                rom("033455.e1", 0x3800, 0x800, 0xE0A6871C),
            ],
        ),
        region(
            "gfx1",
            0x400,
            0x00,
            &[rom("033280.p4", 0x0, 0x200, 0x5A69CE85), rom("033281.r4", 0x200, 0x200, 0x066BD624)],
        ),
        region("gfx2", 0x20, 0x00, &[rom("033282.k6", 0x0, 0x20, 0x6228736B)]),
        region(
            "proms",
            0x120,
            0x00,
            &[rom("006400.m2", 0x0, 0x100, 0xB8094B4C), rom("006401.e2", 0x100, 0x20, 0x857DF8DB)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SBRKOUT];
