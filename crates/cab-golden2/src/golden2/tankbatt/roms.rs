//! Tank Battalion ROM sets, from MAME 0.289's `src/mame/namco/tankbatt.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Tank Battalion.
pub static TANKBATT: RomSetDesc = RomSetDesc {
    shortname: "tankbatt",
    parent: None,
    bios: None,
    description: "Tank Battalion",
    year: "1980",
    manufacturer: "Namco",
    driver_id: "tankbatt",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x2000,
            0x00,
            &[
                rom("tb1-1.1a", 0x0, 0x800, 0x278A0B8C),
                rom("tb1-2.1b", 0x800, 0x800, 0xE0923370),
                rom("tb1-3.1c", 0x1000, 0x800, 0x85005EA4),
                rom("tb1-4.1d", 0x1800, 0x800, 0x3DFB5BCF),
            ],
        ),
        region("chars", 0x800, 0x00, &[rom("tb1-5.2k", 0x0, 0x800, 0xAABD4FB1)]),
        region("proms", 0x200, 0x00, &[rom("bct1-1.l3", 0x0, 0x100, 0xD17518BC)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&TANKBATT];
