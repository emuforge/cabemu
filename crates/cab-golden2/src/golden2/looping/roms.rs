//! Looping ROM sets, from MAME 0.289's `src/mame/videogames/looping.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Looping (Europe).
pub static LOOPING: RomSetDesc = RomSetDesc {
    shortname: "looping",
    parent: None,
    bios: None,
    description: "Looping (Europe)",
    year: "1982",
    manufacturer: "Video Games GmbH",
    driver_id: "looping",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("loop551.bin", 0x0, 0x1000, 0xD6BB6DB6),
                rom("loop552.bin", 0x1000, 0x1000, 0xBC32956D),
                rom("loop553.bin", 0x2000, 0x1000, 0x5F8B9AED),
                rom("loop554b.bin", 0x3000, 0x1000, 0x381A9625),
                rom("loop555.bin", 0x4000, 0x1000, 0x0EF4C922),
                rom("loop556.bin", 0x5000, 0x1000, 0x3419A5D5),
                rom("loop557.bin", 0x6000, 0x1000, 0xD430E287),
            ],
        ),
        region(
            "audiocpu",
            0x3800,
            0x00,
            &[
                rom("loopc13.bin", 0x0, 0x1000, 0xFF9AC4EC),
                rom("loopa13.bin", 0x800, 0x1000, 0x1DE29F25),
                rom("loopa11.bin", 0x2800, 0x1000, 0x61C74C79),
            ],
        ),
        region("mcu", 0x400, 0x00, &[rom("cop420-njd_n", 0x0, 0x400, 0xD47FECEC)]),
        region(
            "gfx",
            0x1000,
            0x00,
            &[
                rom("loopaa8.bin", 0x0, 0x800, 0xEF3284AC),
                rom("loopaa6.bin", 0x800, 0x800, 0xC434C14C),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("loopvp1.bin", 0x0, 0x20, 0x6A0C7D87)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&LOOPING];
