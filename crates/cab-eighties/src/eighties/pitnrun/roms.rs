//! ROM sets, from MAME 0.289's `src/mame/taito/pitnrun.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Pit & Run - F-1 Race (rev 1).
pub static PITNRUN: RomSetDesc = RomSetDesc {
    shortname: "pitnrun",
    parent: None,
    bios: None,
    description: "Pit & Run - F-1 Race (rev 1)",
    year: "1984",
    manufacturer: "Taito",
    driver_id: "pitnrun",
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
            0x8000,
            0x00,
            &[
                rom("pr_12-1.5d", 0x0, 0x2000, 0x2539AEC3),
                rom("pr_11-1.5c", 0x2000, 0x2000, 0x818A49F8),
                rom("pr_10-1.5b", 0x4000, 0x2000, 0x69B3A864),
                rom("pr_9-1.5a", 0x6000, 0x2000, 0xBA0C4093),
            ],
        ),
        region("audiocpu", 0x2000, 0x00, &[rom("pr-13", 0x0, 0x1000, 0x32A18D3B)]),
        region("mcu", 0x800, 0x00, &[rom("a11_17.3a", 0x0, 0x800, 0xE7D5D6E1)]),
        region(
            "sprites",
            0x6000,
            0x00,
            &[
                rom("pr-1.1k", 0x0, 0x2000, 0xC3B3131E),
                rom("pr-2.1m", 0x2000, 0x2000, 0x2FA1682A),
                rom("pr-3.1n", 0x4000, 0x2000, 0xE678FE39),
            ],
        ),
        region(
            "bgtiles",
            0x4000,
            0x00,
            &[rom("pr-4.6d", 0x0, 0x2000, 0xFBAE3504), rom("pr-5.6f", 0x2000, 0x2000, 0xC9177180)],
        ),
        region(
            "fgtiles",
            0x2000,
            0x00,
            &[rom("pr-6.3m", 0x0, 0x1000, 0xC53CB897), rom("pr-7.3p", 0x1000, 0x1000, 0x7CDF9A55)],
        ),
        region("spot", 0x2000, 0x00, &[rom("pr-8.4j", 0x0, 0x2000, 0x8E346D10)]),
        region(
            "proms",
            0x60,
            0x00,
            &[
                rom("clr.1", 0x0, 0x20, 0x643012F4),
                rom("clr.2", 0x20, 0x20, 0x50705F02),
                rom("clr.3", 0x40, 0x20, 0x25E70E5E),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&PITNRUN];
