//! ROM sets, from MAME 0.289's `src/mame/taito/jollyjgr.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Jolly Jogger.
pub static JOLLYJGR: RomSetDesc = RomSetDesc {
    shortname: "jollyjgr",
    parent: None,
    bios: None,
    description: "Jolly Jogger",
    year: "1982",
    manufacturer: "Taito",
    driver_id: "jollyjgr",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("kd14.8a", 0x0, 0x1000, 0x404CFA2B),
                rom("kd15.8b", 0x1000, 0x1000, 0x4CDC4C8B),
                rom("kd16.8c", 0x2000, 0x1000, 0xA2FA3500),
                rom("kd17.8d", 0x3000, 0x1000, 0xA5AB8C89),
                rom("kd18.8e", 0x4000, 0x1000, 0x8547C9A7),
                rom("kd19.8f", 0x5000, 0x1000, 0x2D0ED544),
                rom("kd20.8h", 0x6000, 0x1000, 0x017A0E5A),
                rom("kd21.8j", 0x7000, 0x1000, 0xE4FAED01),
            ],
        ),
        region(
            "gfx1",
            0x1000,
            0x00,
            &[rom("kd09.1c", 0x0, 0x800, 0xECAFD535), rom("kd10.2c", 0x800, 0x800, 0xE40FC594)],
        ),
        region(
            "gfx2",
            0x1000,
            0x00,
            &[rom("kd11.5h", 0x0, 0x800, 0xD686245C), rom("kd12.7h", 0x800, 0x800, 0xD69CBB4E)],
        ),
        region("proms", 0x1000, 0x00, &[rom("kd13.1f", 0x0, 0x1000, 0x4F4E4E13)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&JOLLYJGR];
