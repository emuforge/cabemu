//! Allied Leisure's Killer Comet board's ROM sets, from MAME 0.289's `src/mame/alliedleisure/killcom.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Killer Comet.
pub static KILLCOM: RomSetDesc = RomSetDesc {
    shortname: "killcom",
    parent: None,
    bios: None,
    description: "Killer Comet",
    year: "1980",
    manufacturer: "Centuri (Game Plan license)",
    driver_id: "killcom",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.196429,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("killcom.e2", 0xc000, 0x800, 0xA01CBB9A),
                rom("killcom.f2", 0xc800, 0x800, 0xBB3B4A93),
                rom("killcom.g2", 0xd000, 0x800, 0x86EC68B2),
                rom("killcom.j2", 0xd800, 0x800, 0x28D8C6A1),
                rom("killcom.j1", 0xe000, 0x800, 0x33EF5AC5),
                rom("killcom.g1", 0xe800, 0x800, 0x49CB13E2),
                rom("killcom.f1", 0xf000, 0x800, 0xEF652762),
                rom("killcom.e1", 0xf800, 0x800, 0xBC19DCB7),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("killsnd.e1", 0xe000, 0x800, 0x77D4890D)]),
    ],
};

/// Megatack (set 1).
pub static MEGATACK: RomSetDesc = RomSetDesc {
    shortname: "megatack",
    parent: None,
    bios: None,
    description: "Megatack (set 1)",
    year: "1980",
    manufacturer: "Centuri (Game Plan license)",
    driver_id: "killcom",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.196429,
        orientation: Orientation::Horizontal,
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
                rom("megattac.e2", 0xc000, 0x800, 0x33FA5104),
                rom("megattac.f2", 0xc800, 0x800, 0xAF5E96B1),
                rom("megattac.g2", 0xd000, 0x800, 0x670103EA),
                rom("megattac.j2", 0xd800, 0x800, 0x4573B798),
                rom("megattac.j1", 0xe000, 0x800, 0x3B1D01A1),
                rom("megattac.g1", 0xe800, 0x800, 0xEED75EF4),
                rom("megattac.f1", 0xf000, 0x800, 0xC93A8ED4),
                rom("megattac.e1", 0xf800, 0x800, 0xD9996B9F),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("megatsnd.e1", 0xe000, 0x800, 0x0C186BDB)]),
    ],
};

/// Kaos.
pub static KAOS: RomSetDesc = RomSetDesc {
    shortname: "kaos",
    parent: None,
    bios: None,
    description: "Kaos",
    year: "1981",
    manufacturer: "Pacific Polytechnical Corp. (Game Plan license)",
    driver_id: "killcom",
    screen: ScreenSpec {
        width: 256,
        height: 256,
        refresh_hz: 59.196429,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("kaosab.g2", 0x0, 0x1000, 0xB23D858F),
                rom("kaosab.j2", 0x1000, 0x1000, 0x4861E5DC),
                rom("kaosab.j1", 0x2000, 0x1000, 0xE055DB3F),
                rom("kaosab.g1", 0x3000, 0x1000, 0x35D7C467),
                rom("kaosab.f1", 0x4000, 0x1000, 0x995B9260),
                rom("kaosab.e1", 0x5000, 0x1000, 0x3DA5202A),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("kaossnd.e1", 0xe000, 0x800, 0xAB23D52A)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&KILLCOM, &MEGATACK, &KAOS];
