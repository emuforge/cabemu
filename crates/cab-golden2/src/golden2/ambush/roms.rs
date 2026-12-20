//! Ambush ROM sets, from MAME 0.289's `src/mame/tecfri/ambush.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Ambush.
pub static AMBUSH: RomSetDesc = RomSetDesc {
    shortname: "ambush",
    parent: None,
    bios: None,
    description: "Ambush",
    year: "1983",
    manufacturer: "Tecfri",
    driver_id: "ambush",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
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
                rom("a1.i7", 0x0, 0x2000, 0x31B85D9D),
                rom("a2.g7", 0x2000, 0x2000, 0x8328D88A),
                rom("a3.f7", 0x4000, 0x2000, 0x8DB57AB5),
                rom("a4.e7", 0x6000, 0x2000, 0x4A34D2A4),
            ],
        ),
        region(
            "gfx1",
            0x4000,
            0x00,
            &[rom("fa1.m4", 0x0, 0x2000, 0xAD10969E), rom("fa2.n4", 0x2000, 0x2000, 0xE7F134BA)],
        ),
        region(
            "colors",
            0x200,
            0x00,
            &[rom("a.bpr", 0x0, 0x100, 0x5F27F511), rom("b.bpr", 0x100, 0x100, 0x1B03FD3B)],
        ),
        region(
            "proms",
            0x200,
            0x00,
            &[rom("13.bpr", 0x0, 0x100, 0x547E970F), rom("14.bpr", 0x100, 0x100, 0x622A8CE7)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&AMBUSH];
