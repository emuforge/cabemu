//! Beezer ROM sets, from MAME 0.289's `src/mame/misc/beezer.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Beezer (version 9.0).
pub static BEEZER: RomSetDesc = RomSetDesc {
    shortname: "beezer",
    parent: None,
    bios: None,
    description: "Beezer (version 9.0)",
    year: "1982",
    manufacturer: "Pacific Polytechnical Corp. / Tong Electronic",
    driver_id: "beezer",
    screen: ScreenSpec {
        width: 288,
        height: 240,
        refresh_hz: 60.096154,
        orientation: Orientation::Rotate90,
    },
    players: 1,
    buttons: 0,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0xc000,
            0x00,
            &[
                rom("g1", 0x0, 0x1000, 0x3467A0EC),
                rom("g3", 0x1000, 0x1000, 0x9950CDF2),
                rom("g5", 0x2000, 0x1000, 0xA4B09879),
            ],
        ),
        region(
            "banked",
            0xe000,
            0x00,
            &[
                rom("f1", 0x0, 0x2000, 0xCE1B0B8B),
                rom("f3", 0x2000, 0x2000, 0x6A11072A),
                rom("e1", 0x4000, 0x1000, 0x21E4CA9B),
                rom("e1", 0x5000, 0x1000, 0x21E4CA9B),
                rom("e3", 0x6000, 0x1000, 0xA4F735D7),
                rom("e3", 0x7000, 0x1000, 0xA4F735D7),
                rom("e5", 0x8000, 0x1000, 0x0485575B),
                rom("e5", 0x9000, 0x1000, 0x0485575B),
                rom("f5", 0xa000, 0x1000, 0x4B11F572),
                rom("f5", 0xb000, 0x1000, 0x4B11F572),
                rom("f7", 0xc000, 0x1000, 0xBEF67473),
                rom("f7", 0xd000, 0x1000, 0xBEF67473),
            ],
        ),
        region("audiocpu", 0x2000, 0x00, &[rom("d7", 0x1000, 0x1000, 0x23B0782E)]),
        region(
            "proms",
            0x200,
            0x00,
            &[rom("d1.cpu", 0x0, 0x100, 0x8DB17A40), rom("e1.cpu", 0x100, 0x100, 0x3C775C5E)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BEEZER];
