//! ROM sets, from MAME 0.289's `src/mame/taito/msisaac.cpp` (GPL-2.0+).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Metal Soldier Isaac II.
pub static MSISAAC: RomSetDesc = RomSetDesc {
    shortname: "msisaac",
    parent: None,
    bios: None,
    description: "Metal Soldier Isaac II",
    year: "1985",
    manufacturer: "Taito",
    driver_id: "msisaac",
    screen: ScreenSpec {
        width: 256,
        height: 240,
        refresh_hz: 60.000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("a34_11.bin", 0x0, 0x4000, 0x40819334),
                rom("a34_12.bin", 0x4000, 0x4000, 0x4C50B298),
                rom("a34_13.bin", 0x8000, 0x4000, 0x2E2B09B3),
                rom("a34_10.bin", 0xc000, 0x2000, 0xA2C53DC1),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("a34_01.bin", 0x0, 0x4000, 0x545E45E7)]),
        region(
            "gfx1",
            0x8000,
            0x00,
            &[
                rom("a34_02.bin", 0x0, 0x2000, 0x50DA1A81),
                rom("a34_03.bin", 0x2000, 0x2000, 0x728A549E),
                rom("a34_04.bin", 0x4000, 0x2000, 0xE7D19F1C),
                rom("a34_05.bin", 0x6000, 0x2000, 0xBED2107D),
            ],
        ),
        region(
            "gfx2",
            0x8000,
            0x00,
            &[
                rom("a34_06.bin", 0x0, 0x2000, 0x4EC71687),
                rom("a34_07.bin", 0x2000, 0x2000, 0x24922ABF),
                rom("a34_08.bin", 0x4000, 0x2000, 0x3DDBF4C0),
                rom("a34_09.bin", 0x6000, 0x2000, 0x23EB089D),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&MSISAAC];
