//! ROM sets, from MAME 0.289's `src/mame/taito/exzisus.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Exzisus (Japan, dedicated).
pub static EXZISUS: RomSetDesc = RomSetDesc {
    shortname: "exzisus",
    parent: None,
    bios: None,
    description: "Exzisus (Japan, dedicated)",
    year: "1987",
    manufacturer: "Taito",
    driver_id: "exzisus",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "cpua",
            0x40000,
            0x00,
            &[
                rom("b12-09.7d", 0x0, 0x10000, 0xE80F49A9),
                rom("b12-11.9d", 0x10000, 0x10000, 0x11FCDA2C),
            ],
        ),
        region(
            "cpub",
            0x40000,
            0x00,
            &[
                rom("b12-10.7f", 0x0, 0x10000, 0xA60227F1),
                rom("b12-12.8f", 0x10000, 0x10000, 0xA662BE67),
                rom("b12-13.10f", 0x20000, 0x10000, 0x04A29633),
            ],
        ),
        region("cpuc", 0x10000, 0x00, &[rom("b12-14.12c", 0x0, 0x8000, 0xB5CE5E75)]),
        region("audiocpu", 0x10000, 0x00, &[rom("b12-21.19f", 0x0, 0x8000, 0xB7E0F00E)]),
        region(
            "bg0",
            0x80000,
            0x00,
            &[
                rom("b12-16.17d", 0x0, 0x10000, 0x6FEC6ACB),
                rom("b12-18.19d", 0x10000, 0x10000, 0x64E358AA),
                rom("b12-20.20d", 0x20000, 0x10000, 0x87F52E89),
                rom("b12-15.17c", 0x40000, 0x10000, 0xD81107C8),
                rom("b12-17.19c", 0x50000, 0x10000, 0xDB1D5A6C),
                rom("b12-19.20c", 0x60000, 0x10000, 0x772B2641),
            ],
        ),
        region(
            "bg1",
            0x80000,
            0x00,
            &[
                rom("b12-05.1c", 0x0, 0x10000, 0xBE5C5CC1),
                rom("b12-07.3c", 0x10000, 0x10000, 0x9353E39F),
                rom("b12-06.1d", 0x40000, 0x10000, 0x8571E6ED),
                rom("b12-08.3d", 0x50000, 0x10000, 0x55EA5CCA),
            ],
        ),
        region(
            "proms",
            0xc00,
            0x00,
            &[
                rom("b12-27.13l", 0x0, 0x100, 0x524C9A01),
                rom("b12-24.6m", 0x100, 0x100, 0x1AA5BDE9),
                rom("b12-26.12l", 0x400, 0x100, 0x65F42C61),
                rom("b12-23.4m", 0x500, 0x100, 0xFAD4DB5F),
                rom("b12-25.11l", 0x800, 0x100, 0x3E30F45B),
                rom("b12-22.2m", 0x900, 0x100, 0x936855D2),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&EXZISUS];
