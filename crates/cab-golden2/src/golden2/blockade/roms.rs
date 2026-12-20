//! Blockade ROM sets, from MAME 0.289's `src/mame/sega/blockade.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Blockade.
pub static BLOCKADE: RomSetDesc = RomSetDesc {
    shortname: "blockade",
    parent: None,
    bios: None,
    description: "Blockade",
    year: "1976",
    manufacturer: "Gremlin",
    driver_id: "blockade",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.114504,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x800,
            0x00,
            &[
                rom("316-0004.u2", 0x0, 0x400, 0xA93833E9),
                rom("316-0003.u3", 0x400, 0x400, 0x85960D3B),
            ],
        ),
        region(
            "gfx1",
            0x200,
            0x00,
            &[
                rom("316-0002.u29", 0x0, 0x100, 0x409F610F),
                rom("316-0001.u43", 0x100, 0x100, 0x41A00B28),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&BLOCKADE];
