//! ROM sets, from MAME 0.289's `src/mame/taito/lsasquad.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, ScreenSpec, region, rom};

/// Land Sea Air Squad / Riku Kai Kuu Saizensen.
pub static LSASQUAD: RomSetDesc = RomSetDesc {
    shortname: "lsasquad",
    parent: None,
    bios: None,
    description: "Land Sea Air Squad / Riku Kai Kuu Saizensen",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "lsasquad",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x18000,
            0x00,
            &[
                rom("a64-21.4", 0x0, 0x8000, 0x5FF6B017),
                rom("a64-20.3", 0x8000, 0x8000, 0x7F8B4979),
                rom("a64-19.2", 0x10000, 0x8000, 0xBA31D34A),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("a64-04.44", 0x0, 0x8000, 0xC238406A)]),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a64-05.35", 0x0, 0x800, 0x572677B9)]),
        region(
            "gfx1",
            0x20000,
            0x00,
            &[
                rom("a64-10.27", 0x0, 0x8000, 0xBB4F1B37),
                rom("a64-22.28", 0x8000, 0x8000, 0x58E03B89),
                rom("a64-11.40", 0x10000, 0x8000, 0xA3BBC0B3),
                rom("a64-23.41", 0x18000, 0x8000, 0x377A538B),
            ],
        ),
        region(
            "gfx2",
            0x20000,
            0x00,
            &[
                rom("a64-14.2", 0x0, 0x8000, 0xA72E2041),
                rom("a64-16.3", 0x8000, 0x8000, 0x05206333),
                rom("a64-15.25", 0x10000, 0x8000, 0x01ED5851),
                rom("a64-17.26", 0x18000, 0x8000, 0x6EAF3735),
            ],
        ),
        region(
            "proms",
            0x600,
            0x00,
            &[
                rom("a64-07.22", 0x0, 0x200, 0x82802BBB),
                rom("a64-08.23", 0x200, 0x200, 0xAA9E1DBD),
                rom("a64-09.24", 0x400, 0x200, 0xDCA86295),
            ],
        ),
        region("prio_prom", 0x400, 0x00, &[rom("a64-06.9", 0x0, 0x400, 0x7CED30BA)]),
    ],
};

/// Daikaiju no Gyakushu (rev 1).
pub static DAIKAIJU: RomSetDesc = RomSetDesc {
    shortname: "daikaiju",
    parent: None,
    bios: None,
    description: "Daikaiju no Gyakushu (rev 1)",
    year: "1986",
    manufacturer: "Taito",
    driver_id: "lsasquad",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x18000,
            0x00,
            &[
                rom("a74_01-1.ic4", 0x0, 0x8000, 0x89C13D7F),
                rom("a74_02.ic3", 0x8000, 0x8000, 0x8DDF6131),
                rom("a74_03.ic2", 0x10000, 0x8000, 0x3911FFED),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("a74_04.ic44", 0x0, 0x8000, 0x98A6A703)]),
        region("bmcu:mcu", 0x800, 0x00, &[rom("a74_05.ic35", 0x0, 0x800, 0xD66DF06F)]),
        region(
            "gfx1",
            0x20000,
            0x00,
            &[
                rom("a74_10.ic27", 0x0, 0x8000, 0x3123158E),
                rom("a74_12.ic28", 0x8000, 0x8000, 0x8A4E6C3A),
                rom("a74_11.ic40", 0x10000, 0x8000, 0x6432AE38),
                rom("a74_13.ic41", 0x18000, 0x8000, 0x1A1BE4BB),
            ],
        ),
        region(
            "gfx2",
            0x20000,
            0x00,
            &[
                rom("a74_14.ic2", 0x0, 0x8000, 0xC28E9C35),
                rom("a74_16.ic3", 0x8000, 0x8000, 0x4B1C7921),
                rom("a74_16.ic25", 0x10000, 0x8000, 0xEF4D1945),
                rom("a74_17.ic26", 0x18000, 0x8000, 0xD1077878),
            ],
        ),
        region(
            "proms",
            0x600,
            0x00,
            &[
                rom("a74_07.ic22", 0x0, 0x200, 0x66132341),
                rom("a74_08.ic23", 0x200, 0x200, 0xFB3F0273),
                rom("a74_09.ic24", 0x400, 0x200, 0xBED6709D),
            ],
        ),
        region("prio_prom", 0x400, 0x00, &[rom("a74_06.ic9", 0x0, 0x400, 0xCAD554E7)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&LSASQUAD, &DAIKAIJU];
