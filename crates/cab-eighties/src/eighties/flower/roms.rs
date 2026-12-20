//! ROM sets, from MAME 0.289's `src/mame/misc/flower.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Flower (US).
pub static FLOWER: RomSetDesc = RomSetDesc {
    shortname: "flower",
    parent: None,
    bios: None,
    description: "Flower (US)",
    year: "1986",
    manufacturer: "Clarue (Komax license)",
    driver_id: "flower",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region("mastercpu", 0x10000, 0x00, &[rom("1.5j", 0x0, 0x8000, 0xA4C3AF78)]),
        region("slavecpu", 0x10000, 0x00, &[rom("2.5f", 0x0, 0x8000, 0x7C7EE2D8)]),
        region("audiocpu", 0x10000, 0x00, &[rom("3.10d", 0x0, 0x4000, 0x8866C2B0)]),
        region("text", 0x2000, 0x00, &[rom("10.13e", 0x0, 0x2000, 0x62F9B28C)]),
        region(
            "tiles",
            0x8000,
            0x00,
            &[
                rom("8.10e", 0x0, 0x2000, 0xF85EB20F),
                rom("6.7e", 0x2000, 0x2000, 0x3E97843F),
                rom("9.12e", 0x4000, 0x2000, 0xF1D9915E),
                rom("15.9e", 0x6000, 0x2000, 0x1CAD9F72),
            ],
        ),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("14.19e", 0x0, 0x2000, 0x11B491C5),
                rom("13.17e", 0x2000, 0x2000, 0xEA743986),
                rom("12.16e", 0x4000, 0x2000, 0xE3779F7F),
                rom("11.14e", 0x6000, 0x2000, 0x8801B34F),
            ],
        ),
        region("flower:samples", 0x8000, 0x00, &[rom("4.12a", 0x0, 0x8000, 0x851ED9FD)]),
        region("flower:soundvol", 0x4000, 0x00, &[rom("5.16a", 0x0, 0x4000, 0x42FA2853)]),
        region(
            "proms",
            0x300,
            0x00,
            &[
                rom("82s129.k3", 0x0, 0x100, 0x5AAB7B41),
                rom("82s129.k2", 0x100, 0x100, 0xABABB072),
                rom("82s129.k1", 0x200, 0x100, 0xD311ED0D),
            ],
        ),
        region(
            "user1",
            0x520,
            0x00,
            &[
                rom("82s147.d7", 0x0, 0x200, 0xF0DBB2A7),
                rom("82s147.j18", 0x200, 0x200, 0xD7DE0860),
                rom("82s123.k7", 0x400, 0x20, 0xEA9C65E4),
                rom("82s129.a1", 0x420, 0x100, 0xC8DAD3FC),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&FLOWER];
