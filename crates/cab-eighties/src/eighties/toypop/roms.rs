//! ROM sets, from MAME 0.289's `src/mame/namco/toypop.cpp` (BSD-3-Clause).

use cab_rom::{RomEntry, RomFlags, RomSetDesc};

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Libble Rabble.
pub static LIBLRABL: RomSetDesc = RomSetDesc {
    shortname: "liblrabl",
    parent: None,
    bios: None,
    description: "Libble Rabble",
    year: "1983",
    manufacturer: "Namco",
    driver_id: "toypop",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Horizontal,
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
            &[rom("5b.rom", 0x0, 0x4000, 0xDA7A93C2), rom("5c.rom", 0x4000, 0x4000, 0x6CAE25DC)],
        ),
        region("soundcpu", 0x2000, 0x00, &[rom("2c.rom", 0x0, 0x2000, 0x7C09E50A)]),
        region(
            "sub",
            0x8000,
            0x00,
            &[
                RomEntry { flags: RomFlags::SKIP_1, ..rom("8c.rom", 0x0, 0x4000, 0xA00CD959) },
                RomEntry { flags: RomFlags::SKIP_1, ..rom("10c.rom", 0x1, 0x4000, 0x09CE209B) },
            ],
        ),
        region("tiles", 0x2000, 0x00, &[rom("5p.rom", 0x0, 0x2000, 0x3B4937F0)]),
        region("sprites", 0x4000, 0x00, &[rom("9t.rom", 0x0, 0x4000, 0xA88E24CA)]),
        region(
            "proms",
            0x600,
            0x00,
            &[
                rom("lr1-3.1r", 0x0, 0x100, 0xF3EC0D07),
                rom("lr1-2.1s", 0x100, 0x100, 0x2AE4F702),
                rom("lr1-1.1t", 0x200, 0x100, 0x7601F208),
                rom("lr1-5.5l", 0x300, 0x100, 0x940F5397),
                rom("lr1-6.2p", 0x400, 0x200, 0xA6B7F850),
            ],
        ),
        region("namco", 0x100, 0x00, &[rom("lr1-4.3d", 0x0, 0x100, 0x16A9166A)]),
    ],
};

/// Toypop.
pub static TOYPOP: RomSetDesc = RomSetDesc {
    shortname: "toypop",
    parent: None,
    bios: None,
    description: "Toypop",
    year: "1986",
    manufacturer: "Namco",
    driver_id: "toypop",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate180,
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
                rom("tp1-2.5b", 0x0, 0x4000, 0x87469620),
                rom("tp1-1.5c", 0x4000, 0x4000, 0xDEE2FD6E),
            ],
        ),
        region("soundcpu", 0x2000, 0x00, &[rom("tp1-3.2c", 0x0, 0x2000, 0x5F3BF6E2)]),
        region(
            "sub",
            0x8000,
            0x00,
            &[
                RomEntry { flags: RomFlags::SKIP_1, ..rom("tp1-4.8c", 0x0, 0x4000, 0x76997DB3) },
                RomEntry { flags: RomFlags::SKIP_1, ..rom("tp1-5.10c", 0x1, 0x4000, 0x37DE8786) },
            ],
        ),
        region("tiles", 0x2000, 0x00, &[rom("tp1-7.5p", 0x0, 0x2000, 0x95076F9E)]),
        region("sprites", 0x4000, 0x00, &[rom("tp1-6.9t", 0x0, 0x4000, 0x481FFEAF)]),
        region(
            "proms",
            0x600,
            0x00,
            &[
                rom("tp1-3.1r", 0x0, 0x100, 0xCFCE2FA5),
                rom("tp1-2.1s", 0x100, 0x100, 0xAEAF039D),
                rom("tp1-1.1t", 0x200, 0x100, 0x08E7CDE3),
                rom("tp1-4.5l", 0x300, 0x100, 0x74138973),
                rom("tp1-5.2p", 0x400, 0x200, 0x4D77FA5A),
            ],
        ),
        region("namco", 0x100, 0x00, &[rom("tp1-6.3d", 0x0, 0x100, 0x16A9166A)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&LIBLRABL, &TOYPOP];
