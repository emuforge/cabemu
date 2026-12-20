//! ROM sets, from MAME 0.289's `src/mame/taito/nycaptor.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// N.Y. Captor (rev 2).
pub static NYCAPTOR: RomSetDesc = RomSetDesc {
    shortname: "nycaptor",
    parent: None,
    bios: None,
    description: "N.Y. Captor (rev 2)",
    year: "1985",
    manufacturer: "Taito",
    driver_id: "nycaptor",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: true,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x18000,
            0x00,
            &[
                rom("a50_04", 0x0, 0x4000, 0x33D971A3),
                rom("a50_03", 0x4000, 0x4000, 0x8557FA44),
                rom("a50_02", 0x10000, 0x4000, 0x9697B898),
                rom("a50_01", 0x14000, 0x4000, 0x0965F84A),
            ],
        ),
        region(
            "sub",
            0x10000,
            0x00,
            &[rom("a50_05-2", 0x0, 0x4000, 0x7796655A), rom("a50_06", 0x4000, 0x4000, 0x450D6783)],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[rom("a50_15", 0x0, 0x4000, 0xF8A604E5), rom("a50_16", 0x4000, 0x4000, 0xFC24E11D)],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a50_17", 0x0, 0x800, 0x69FE08DC)]),
        region(
            "gfx",
            0x20000,
            0x00,
            &[
                rom("a50_07", 0x0, 0x4000, 0xB3B330CF),
                rom("a50_09", 0x4000, 0x4000, 0x22E2232E),
                rom("a50_11", 0x8000, 0x4000, 0x2C04AD4F),
                rom("a50_13", 0xc000, 0x4000, 0x9940E78D),
                rom("a50_08", 0x10000, 0x4000, 0x3C31BE14),
                rom("a50_10", 0x14000, 0x4000, 0xCE84DC5A),
                rom("a50_12", 0x18000, 0x4000, 0x3FB4CFA3),
                rom("a50_14", 0x1c000, 0x4000, 0x24B2F1BF),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&NYCAPTOR];
