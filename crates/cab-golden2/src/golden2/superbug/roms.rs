//! Super Bug ROM sets, from MAME 0.289's `src/mame/atari/firetrk.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Super Bug.
pub static SUPERBUG: RomSetDesc = RomSetDesc {
    shortname: "superbug",
    parent: None,
    bios: None,
    description: "Super Bug",
    year: "1977",
    manufacturer: "Atari (Kee Games)",
    driver_id: "superbug",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.114504,
        orientation: Orientation::Rotate270,
    },
    players: 1,
    buttons: 6,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x2000,
            0x00,
            &[
                rom("009121.d1", 0x800, 0x800, 0x350DF308),
                rom("009122.c1", 0x1000, 0x800, 0xEB6E3E37),
                rom("009123.a1", 0x1800, 0x800, 0xF42C6BBE),
            ],
        ),
        region(
            "chars",
            0x800,
            0x00,
            &[rom("009124.m3", 0x0, 0x400, 0xF8AF8DD5), rom("009471.n3", 0x400, 0x400, 0x52250698)],
        ),
        region(
            "tiles",
            0x1000,
            0x00,
            &[
                rom("009126.f5", 0x0, 0x400, 0xEE695137),
                rom("009472.h5", 0x400, 0x400, 0x5DDB80AC),
                rom("009127.e5", 0x800, 0x400, 0xBE1386B4),
                rom("009127.e5", 0xc00, 0x400, 0xBE1386B4),
            ],
        ),
        region("cars", 0x400, 0x00, &[rom("009125.k6", 0x0, 0x400, 0xA3C835DF)]),
        region("proms", 0x100, 0x00, &[rom("009114.prm", 0x0, 0x100, 0xB8094B4C)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SUPERBUG];
