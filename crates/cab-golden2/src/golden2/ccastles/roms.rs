//! Crystal Castles ROM sets, from MAME 0.289's `src/mame/atari/ccastles.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Crystal Castles (version 4).
pub static CCASTLES: RomSetDesc = RomSetDesc {
    shortname: "ccastles",
    parent: None,
    bios: None,
    description: "Crystal Castles (version 4)",
    year: "1983",
    manufacturer: "Atari",
    driver_id: "ccastles",
    screen: ScreenSpec {
        width: 256,
        height: 232,
        refresh_hz: 61.035156,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x14000,
            0x00,
            &[
                rom("136022-403.1k", 0xa000, 0x2000, 0x81471AE5),
                rom("136022-404.1l", 0xc000, 0x2000, 0x820DAF29),
                rom("136022-405.1n", 0xe000, 0x2000, 0x4BEFC296),
                rom("136022-102.1h", 0x10000, 0x2000, 0xF6CCFBD4),
                rom("136022-101.1f", 0x12000, 0x2000, 0xE2E17236),
            ],
        ),
        region(
            "gfx",
            0x4000,
            0x00,
            &[
                rom("136022-106.8d", 0x0, 0x2000, 0x9D1D89FC),
                rom("136022-107.8b", 0x2000, 0x2000, 0x39960B7D),
            ],
        ),
        region("syncprom", 0x100, 0x00, &[rom("82s129-136022-108.7k", 0x0, 0x100, 0x6ED31E3B)]),
        region("addressprom", 0x100, 0x00, &[rom("82s129-136022-109.6l", 0x0, 0x100, 0xB3515F1A)]),
        region("wpprom", 0x100, 0x00, &[rom("82s129-136022-110.11l", 0x0, 0x100, 0x068BDC7E)]),
        region("priprom", 0x100, 0x00, &[rom("82s129-136022-111.10k", 0x0, 0x100, 0xC29C18D9)]),
    ],
};

/// Crystal Castles (joystick version).
pub static CCASTLESJ: RomSetDesc = RomSetDesc {
    shortname: "ccastlesj",
    parent: Some("ccastles"),
    bios: None,
    description: "Crystal Castles (joystick version)",
    year: "1983",
    manufacturer: "Atari",
    driver_id: "ccastles",
    screen: ScreenSpec {
        width: 256,
        height: 232,
        refresh_hz: 61.035156,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x14000,
            0x00,
            &[
                rom("a000.12m", 0xa000, 0x2000, 0x0D911EF4),
                rom("c000.13m", 0xc000, 0x2000, 0x246079DE),
                rom("e000.14m", 0xe000, 0x2000, 0x3BEEC4F3),
                rom("136022-102.1h", 0x10000, 0x2000, 0xF6CCFBD4),
                rom("136022-101.1f", 0x12000, 0x2000, 0xE2E17236),
            ],
        ),
        region(
            "gfx",
            0x4000,
            0x00,
            &[
                rom("136022-106.8d", 0x0, 0x2000, 0x9D1D89FC),
                rom("136022-107.8b", 0x2000, 0x2000, 0x39960B7D),
            ],
        ),
        region("syncprom", 0x100, 0x00, &[rom("82s129-136022-108.7k", 0x0, 0x100, 0x6ED31E3B)]),
        region("addressprom", 0x100, 0x00, &[rom("82s129-136022-109.6l", 0x0, 0x100, 0xB3515F1A)]),
        region("wpprom", 0x100, 0x00, &[rom("82s129-136022-110.11l", 0x0, 0x100, 0x068BDC7E)]),
        region("priprom", 0x100, 0x00, &[rom("82s129-136022-111.10k", 0x0, 0x100, 0xC29C18D9)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CCASTLES, &CCASTLESJ];
