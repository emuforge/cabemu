//! Irem's Red Alert ROM sets, from MAME 0.289's `src/mame/irem/redalert.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Red Alert.
pub static REDALERT: RomSetDesc = RomSetDesc {
    shortname: "redalert",
    parent: None,
    bios: None,
    description: "Red Alert",
    year: "1981",
    manufacturer: "Irem (GDI license)",
    driver_id: "redalert",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.0,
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
                rom("rag5", 0x5000, 0x1000, 0xD7C9CDD6),
                rom("rag6", 0x6000, 0x1000, 0xCB2A308C),
                rom("rag7n", 0x7000, 0x1000, 0x82AB2DAE),
                rom("rag8n", 0x8000, 0x1000, 0xB80EECE9),
                rom("rag9", 0x9000, 0x1000, 0x2B7D1295),
                rom("ragab", 0xa000, 0x1000, 0xAB99F5ED),
                rom("ragb", 0xb000, 0x1000, 0x8E0D1661),
            ],
        ),
        region("soundboard:audiocpu", 0x10000, 0x00, &[rom("w3s1", 0x7000, 0x800, 0x4AF956A5)]),
        region(
            "soundboard:voice",
            0x10000,
            0x00,
            &[
                rom("ras1b", 0x0, 0x1000, 0xEC690845),
                rom("ras2", 0x1000, 0x1000, 0xFAE94CFC),
                rom("ras3", 0x2000, 0x1000, 0x20D56F3E),
                rom("ras4", 0x3000, 0x1000, 0x130E66DB),
            ],
        ),
        region("proms", 0x200, 0x00, &[rom("m-257sc.1a", 0x0, 0x200, 0xB1ACA792)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&REDALERT];
