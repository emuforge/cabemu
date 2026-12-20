//! ROM sets, from MAME 0.289's `src/mame/misc/shangkid.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Dynamic Ski.
pub static DYNAMSKI: RomSetDesc = RomSetDesc {
    shortname: "dynamski",
    parent: None,
    bios: None,
    description: "Dynamic Ski",
    year: "1984",
    manufacturer: "Taiyo System (Nichibutsu license)",
    driver_id: "dynamski",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x12000,
            0x00,
            &[
                rom("dynski.1", 0x0, 0x1000, 0x30191160),
                rom("dynski.2", 0x1000, 0x1000, 0x5E08A0B0),
                rom("dynski.3", 0x2000, 0x1000, 0x29CFD740),
                rom("dynski.4", 0x3000, 0x1000, 0xE1D47776),
                rom("dynski.5", 0x4000, 0x1000, 0xE39ABA1B),
                rom("dynski.6", 0x5000, 0x1000, 0x95780608),
                rom("dynski.7", 0x6000, 0x1000, 0xB88D328B),
                rom("dynski.8", 0x7000, 0x1000, 0x8DB5E691),
            ],
        ),
        region(
            "tiles",
            0x4000,
            0x00,
            &[
                rom("dynski8.3e", 0x0, 0x2000, 0x32C354DC),
                rom("dynski9.2e", 0x2000, 0x2000, 0x80A6290C),
            ],
        ),
        region(
            "sprites",
            0x6000,
            0x00,
            &[
                rom("dynski5.14b", 0x0, 0x2000, 0xAA4AC6E2),
                rom("dynski6.15b", 0x2000, 0x2000, 0x47E76886),
                rom("dynski7.14d", 0x4000, 0x2000, 0xA153DFA9),
            ],
        ),
        region(
            "proms",
            0x240,
            0x00,
            &[
                rom("dynskic.15g", 0x0, 0x20, 0x9333A5E4),
                rom("dynskic.15f", 0x20, 0x20, 0x3869514B),
                rom("dynski.4g", 0x40, 0x100, 0x761FE465),
                rom("dynski.11e", 0x140, 0x100, 0xE625AA09),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&DYNAMSKI];
