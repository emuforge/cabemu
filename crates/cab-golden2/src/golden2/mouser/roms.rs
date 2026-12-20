//! Mouser ROM sets, from MAME 0.289's `src/mame/upl/mouser.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Mouser.
pub static MOUSER: RomSetDesc = RomSetDesc {
    shortname: "mouser",
    parent: None,
    bios: None,
    description: "Mouser",
    year: "1983",
    manufacturer: "UPL",
    driver_id: "mouser",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x6000,
            0x00,
            &[
                rom("m0.5e", 0x0, 0x2000, 0xB56E00BC),
                rom("m1.5f", 0x2000, 0x2000, 0xAE375D49),
                rom("m2.5j", 0x4000, 0x2000, 0xEF5817E4),
            ],
        ),
        region("audiocpu", 0x1000, 0x00, &[rom("m5.3v", 0x0, 0x1000, 0x50705EEC)]),
        region(
            "gfx",
            0x4000,
            0x00,
            &[rom("m3.11h", 0x0, 0x2000, 0xACA2834E), rom("m4.11k", 0x2000, 0x2000, 0x943AB2E2)],
        ),
        region(
            "user1",
            0x200,
            0x00,
            &[
                rom("tbp24s10n.4b", 0x0, 0x100, 0xDD233851),
                rom("tbp24s10n.4c", 0x100, 0x100, 0x60AAA686),
            ],
        ),
        region(
            "proms",
            0x40,
            0x00,
            &[
                rom("tbp18s030n.5v", 0x0, 0x20, 0x7F8930B2),
                rom("tbp18s030n.5u", 0x20, 0x20, 0x0086FEED),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&MOUSER];
