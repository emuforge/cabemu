//! ROM sets, from MAME 0.289's `src/mame/taito/retofinv.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Return of the Invaders.
pub static RETOFINV: RomSetDesc = RomSetDesc {
    shortname: "retofinv",
    parent: None,
    bios: None,
    description: "Return of the Invaders",
    year: "1985",
    manufacturer: "Taito",
    driver_id: "retofinv",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.580000,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("a37__03.ic70", 0x0, 0x2000, 0xEAE7459D),
                rom("a37__02.ic71", 0x2000, 0x2000, 0x72895E37),
                rom("a37__01.ic72", 0x4000, 0x2000, 0x505DD20B),
            ],
        ),
        region("sub", 0x10000, 0x00, &[rom("a37__04.ic62", 0x0, 0x2000, 0xD2899CC1)]),
        region("audiocpu", 0x10000, 0x00, &[rom("a37__05.ic17", 0x0, 0x2000, 0x9025ABEA)]),
        region("68705:mcu", 0x800, 0x00, &[rom("a37__09.ic37", 0x0, 0x800, 0x6A6D008D)]),
        region("fgtiles", 0x2000, 0x00, &[rom("a37__16.gfxboard.ic61", 0x0, 0x2000, 0x4E3F501C)]),
        region(
            "sprites",
            0x8000,
            0x00,
            &[
                rom("a37__10.gfxboard.ic8", 0x0, 0x2000, 0x6AFDEEC8),
                rom("a37__11.gfxboard.ic9", 0x2000, 0x2000, 0xD3DC9DA3),
                rom("a37__12.gfxboard.ic10", 0x4000, 0x2000, 0xD10B2EED),
                rom("a37__13.gfxboard.ic11", 0x6000, 0x2000, 0x00CA6B3D),
            ],
        ),
        region(
            "bgtiles",
            0x4000,
            0x00,
            &[
                rom("a37__14.gfxboard.ic55", 0x0, 0x2000, 0xEF7F8651),
                rom("a37__15.gfxboard.ic56", 0x2000, 0x2000, 0x03B40905),
            ],
        ),
        region(
            "palette",
            0x300,
            0x00,
            &[
                rom("a37-06.ic13", 0x0, 0x100, 0xE9643B8B),
                rom("a37-07.ic4", 0x100, 0x100, 0xE8F34E11),
                rom("a37-08.ic3", 0x200, 0x100, 0x50030AF0),
            ],
        ),
        region(
            "clut",
            0x1000,
            0x00,
            &[
                rom("a37-17.gfxboard.ic36", 0x0, 0x400, 0xC63CF10E),
                rom("a37-18.gfxboard.ic37", 0x400, 0x400, 0x6DB07BD1),
                rom("a37-19.gfxboard.ic83", 0x800, 0x400, 0xA92AEA27),
                rom("a37-20.gfxboard.ic84", 0xc00, 0x400, 0x77A7AAF6),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&RETOFINV];
