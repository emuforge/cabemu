//! ROM sets, from MAME 0.289's `src/mame/taito/chaknpop.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Chack'n Pop.
pub static CHAKNPOP: RomSetDesc = RomSetDesc {
    shortname: "chaknpop",
    parent: None,
    bios: None,
    description: "Chack'n Pop",
    year: "1983",
    manufacturer: "Taito",
    driver_id: "chaknpop",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.182800,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0xc000,
            0x00,
            &[
                rom("ao4_01.ic28", 0x0, 0x2000, 0x386FE1C8),
                rom("ao4_02.ic27", 0x2000, 0x2000, 0x5562A6A7),
                rom("ao4_03.ic26", 0x4000, 0x2000, 0x3E2F0A9C),
                rom("ao4_04.ic25", 0x6000, 0x2000, 0x5209C7D4),
                rom("ao4_05.ic3", 0xa000, 0x2000, 0x8720E024),
            ],
        ),
        region("bmcu:mcu", 0x800, 0x00, &[rom("ao4_06.ic23", 0x0, 0x800, 0x9C78C24C)]),
        region(
            "sprites",
            0x4000,
            0x00,
            &[
                rom("ao4_08.ic14", 0x0, 0x2000, 0x5575A021),
                rom("ao4_07.ic15", 0x2000, 0x2000, 0xAE687C18),
            ],
        ),
        region(
            "chars",
            0x4000,
            0x00,
            &[
                rom("ao4_09.ic98", 0x0, 0x2000, 0x757A723A),
                rom("ao4_10.ic97", 0x2000, 0x2000, 0x3E3FD608),
            ],
        ),
        region(
            "proms",
            0x800,
            0x00,
            &[
                rom("ao4-11.ic96", 0x0, 0x400, 0x9BF0E85F),
                rom("ao4-12.ic95", 0x400, 0x400, 0x954CE8FC),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CHAKNPOP];
