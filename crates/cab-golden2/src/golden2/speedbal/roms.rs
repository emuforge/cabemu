//! Speed Ball ROM sets, from MAME 0.289's `src/mame/tecfri/speedbal.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Speed Ball (set 1).
pub static SPEEDBAL: RomSetDesc = RomSetDesc {
    shortname: "speedbal",
    parent: None,
    bios: None,
    description: "Speed Ball (set 1)",
    year: "1987",
    manufacturer: "Tecfri / Desystem S.A.",
    driver_id: "speedbal",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 56.4,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[rom("1.u14", 0x0, 0x8000, 0x94C6F107), rom("3.u15", 0x8000, 0x8000, 0xA036687F)],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("2.u100", 0x0, 0x8000, 0xE6A6D9B7)]),
        region("chars", 0x8000, 0x00, &[rom("10.u50", 0x0, 0x8000, 0x36DEA4BF)]),
        region(
            "bgtiles",
            0x20000,
            0x00,
            &[
                rom("9.u45", 0x0, 0x8000, 0xB567E85E),
                rom("5.u46", 0x8000, 0x8000, 0xB0EAE4BA),
                rom("8.u47", 0x10000, 0x8000, 0xD2BFBDB6),
                rom("4.u48", 0x18000, 0x8000, 0x1D23A130),
            ],
        ),
        region(
            "sprites",
            0x10000,
            0x00,
            &[rom("7.u67", 0x0, 0x8000, 0x9F1B33D1), rom("6.u68", 0x8000, 0x8000, 0x0E2506EB)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SPEEDBAL];
