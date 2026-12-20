//! Kangaroo, Funky Fish and Arabian ROM sets, from MAME 0.289's `src/mame/sunelectronics/arabian.cpp`, `src/mame/sunelectronics/kangaroo.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Kangaroo.
pub static KANGAROO: RomSetDesc = RomSetDesc {
    shortname: "kangaroo",
    parent: None,
    bios: None,
    description: "Kangaroo",
    year: "1982",
    manufacturer: "Sun Electronics",
    driver_id: "kangaroo",
    screen: ScreenSpec {
        width: 512,
        height: 240,
        refresh_hz: 60.096154,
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
                rom("tvg_75.0", 0x0, 0x1000, 0x0D18C581),
                rom("tvg_76.1", 0x1000, 0x1000, 0x5978D37A),
                rom("tvg_77.2", 0x2000, 0x1000, 0x522D1097),
                rom("tvg_78.3", 0x3000, 0x1000, 0x063DA970),
                rom("tvg_79.4", 0x4000, 0x1000, 0x9E5CF8CA),
                rom("tvg_80.5", 0x5000, 0x1000, 0x2FC18049),
            ],
        ),
        region("audiocpu", 0x1000, 0x00, &[rom("tvg_81.8", 0x0, 0x1000, 0xFB449BFD)]),
        region("mcu", 0x800, 0x00, &[rom("mb8841_477m.ic29", 0x0, 0x800, 0x04CA58EE)]),
        region("prot", 0x800, 0x00, &[rom("tvg_82.12", 0x0, 0x800, 0x57766F69)]),
        region(
            "blitter",
            0x4000,
            0x00,
            &[
                rom("tvg_83.v0", 0x0, 0x1000, 0xC0446CA6),
                rom("tvg_85.v2", 0x1000, 0x1000, 0x72C52695),
                rom("tvg_84.v1", 0x2000, 0x1000, 0xE4CB26C2),
                rom("tvg_86.v3", 0x3000, 0x1000, 0x9E6A599F),
            ],
        ),
    ],
};

/// Funky Fish.
pub static FNKYFISH: RomSetDesc = RomSetDesc {
    shortname: "fnkyfish",
    parent: None,
    bios: None,
    description: "Funky Fish",
    year: "1981",
    manufacturer: "Sun Electronics",
    driver_id: "kangaroo",
    screen: ScreenSpec {
        width: 512,
        height: 240,
        refresh_hz: 60.096154,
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
                rom("tvg_64.0", 0x0, 0x1000, 0xAF728803),
                rom("tvg_65.1", 0x1000, 0x1000, 0x71959E6B),
                rom("tvg_66.2", 0x2000, 0x1000, 0x5CCF68D4),
                rom("tvg_67.3", 0x3000, 0x1000, 0x938FF36F),
            ],
        ),
        region("audiocpu", 0x1000, 0x00, &[rom("tvg_68.8", 0x0, 0x1000, 0xD36BB2BE)]),
        region(
            "blitter",
            0x4000,
            0x00,
            &[
                rom("tvg_69.v0", 0x0, 0x1000, 0xCD532D0B),
                rom("tvg_71.v2", 0x1000, 0x1000, 0xA59C9713),
                rom("tvg_70.v1", 0x2000, 0x1000, 0xFD308EF1),
                rom("tvg_72.v3", 0x3000, 0x1000, 0x6AE9B584),
            ],
        ),
    ],
};

/// Arabian.
pub static ARABIAN: RomSetDesc = RomSetDesc {
    shortname: "arabian",
    parent: None,
    bios: None,
    description: "Arabian",
    year: "1983",
    manufacturer: "Sun Electronics",
    driver_id: "arabian",
    screen: ScreenSpec {
        width: 256,
        height: 234,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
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
                rom("ic1rev2.87", 0x0, 0x2000, 0x5E1C98B8),
                rom("ic2rev2.88", 0x2000, 0x2000, 0x092F587E),
                rom("ic3rev2.89", 0x4000, 0x2000, 0x15145F23),
                rom("ic4rev2.90", 0x6000, 0x2000, 0x32B77B44),
            ],
        ),
        region(
            "gfx1",
            0x10000,
            0x00,
            &[
                rom("tvg-91.ic84", 0x0, 0x2000, 0xC4637822),
                rom("tvg-92.ic85", 0x2000, 0x2000, 0xF7C6866D),
                rom("tvg-93.ic86", 0x4000, 0x2000, 0x71ACD48D),
                rom("tvg-94.ic87", 0x6000, 0x2000, 0x82160B9A),
            ],
        ),
        region("mcu", 0x800, 0x00, &[rom("sun-8212.ic3", 0x0, 0x800, 0x8869611E)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&KANGAROO, &FNKYFISH, &ARABIAN];
