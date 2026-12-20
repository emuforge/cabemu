//! Nintendo's 8080 boards' ROM sets, from MAME 0.289's `src/mame/nintendo/n8080.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Sheriff.
pub static SHERIFF: RomSetDesc = RomSetDesc {
    shortname: "sheriff",
    parent: None,
    bios: None,
    description: "Sheriff",
    year: "1979",
    manufacturer: "Nintendo",
    driver_id: "n8080",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 61.523438,
        orientation: Orientation::Rotate270,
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
                rom("sh.f1", 0x0, 0x400, 0xE79DF6E8),
                rom("sh.f2", 0x400, 0x400, 0xDA67721A),
                rom("sh.g1", 0x800, 0x400, 0x3FB7888E),
                rom("sh.g2", 0xc00, 0x400, 0x585FCFEE),
                rom("sh.h1", 0x1000, 0x400, 0xE59EAB52),
                rom("sh.h2", 0x1400, 0x400, 0x79E69A6A),
                rom("sh.i1", 0x1800, 0x400, 0xDDA7D1E8),
                rom("sh.i2", 0x1c00, 0x400, 0x5C5F3F86),
                rom("sh.j1", 0x2000, 0x400, 0x0AA8B79A),
            ],
        ),
        region("soundboard:cpu", 0x400, 0x00, &[rom("sh.snd", 0x0, 0x400, 0x75731745)]),
        region("proms", 0x400, 0x00, &[rom("82s137.3l", 0x0, 0x400, 0x820F8CDD)]),
    ],
};

/// HeliFire (set 1).
pub static HELIFIRE: RomSetDesc = RomSetDesc {
    shortname: "helifire",
    parent: None,
    bios: None,
    description: "HeliFire (set 1)",
    year: "1980",
    manufacturer: "Nintendo",
    driver_id: "n8080",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 61.523438,
        orientation: Orientation::Rotate270,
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
                rom("tub_f1_b", 0x0, 0x400, 0x032F89CA),
                rom("tub_f2_b", 0x400, 0x400, 0x2774E70F),
                rom("tub_g1_b", 0x800, 0x400, 0xB5AD6E8A),
                rom("tub_g2_b", 0xc00, 0x400, 0x5E015BF4),
                rom("tub_h1_b", 0x1000, 0x400, 0x23BB4E5A),
                rom("tub_h2_b", 0x1400, 0x400, 0x358227C6),
                rom("tub_i1_b", 0x1800, 0x400, 0x0C679F44),
                rom("tub_i2_b", 0x1c00, 0x400, 0xD8B7A398),
                rom("tub_j1_b", 0x2000, 0x400, 0x98EF24DB),
                rom("tub_j2_b", 0x2400, 0x400, 0x5E2B5877),
            ],
        ),
        region("soundboard:cpu", 0x400, 0x00, &[rom("tub-e_ic5-a", 0x0, 0x400, 0x9D77A31F)]),
    ],
};

/// Space Fever (new version).
pub static SPACEFEV: RomSetDesc = RomSetDesc {
    shortname: "spacefev",
    parent: None,
    bios: None,
    description: "Space Fever (new version)",
    year: "1979",
    manufacturer: "Nintendo",
    driver_id: "n8080",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 61.523438,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("f1-ro-.bin", 0x0, 0x400, 0x35F295BD),
                rom("f2-ro-.bin", 0x400, 0x400, 0x0C633F4C),
                rom("g1-ro-.bin", 0x800, 0x400, 0xF3D851CB),
                rom("g2-ro-.bin", 0xc00, 0x400, 0x1FAEF63A),
                rom("h1-ro-.bin", 0x1000, 0x400, 0xB365389D),
                rom("h2-ro-.bin", 0x1400, 0x400, 0xA163E800),
                rom("i1-ro-p.bin", 0x1800, 0x400, 0x756B5582),
            ],
        ),
        region("soundboard:cpu", 0x400, 0x00, &[rom("ss3.ic2", 0x0, 0x400, 0x95C2C1EE)]),
        region("proms", 0x20, 0x00, &[rom("f5-i-.bin", 0x0, 0x20, 0xC5914EC1)]),
    ],
};

/// SF-HiSplitter (set 1).
pub static HIGHSPLT: RomSetDesc = RomSetDesc {
    shortname: "highsplt",
    parent: None,
    bios: None,
    description: "SF-HiSplitter (set 1)",
    year: "1979",
    manufacturer: "Nintendo",
    driver_id: "n8080",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 61.523438,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("f1-ha-.bin", 0x0, 0x400, 0xB8887351),
                rom("f2-ha-.bin", 0x400, 0x400, 0xCDA933A7),
                rom("g1-ha-.bin", 0x800, 0x400, 0xDE17578A),
                rom("g2-ha-.bin", 0xc00, 0x400, 0xF1A90948),
                rom("hs.h1", 0x1000, 0x400, 0xEEFB4273),
                rom("h2-ha-.bin", 0x1400, 0x400, 0xE91703E8),
                rom("hs.i1", 0x1800, 0x400, 0x41E18DF9),
                rom("i2-ha-.bin", 0x1c00, 0x400, 0xEFF9F82D),
            ],
        ),
        region("soundboard:cpu", 0x400, 0x00, &[rom("ss4.bin", 0x0, 0x400, 0x939E01D4)]),
        region("proms", 0x20, 0x00, &[rom("f5-i-.bin", 0x0, 0x20, 0xC5914EC1)]),
    ],
};

/// Space Launcher.
pub static SPACELNC: RomSetDesc = RomSetDesc {
    shortname: "spacelnc",
    parent: None,
    bios: None,
    description: "Space Launcher",
    year: "1979",
    manufacturer: "Nintendo",
    driver_id: "n8080",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 61.523438,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x8000,
            0x00,
            &[
                rom("sl.f1", 0x0, 0x400, 0x6AD59E40),
                rom("sl.f2", 0x400, 0x400, 0x2DE568E2),
                rom("sl.g1", 0x800, 0x400, 0x06D0AB36),
                rom("sl.g2", 0xc00, 0x400, 0x73AC4FE6),
                rom("sl.h1", 0x1000, 0x400, 0x7F42A94B),
                rom("sl.h2", 0x1400, 0x400, 0x04B7A5F9),
                rom("sl.i1", 0x1800, 0x400, 0xD30007A3),
                rom("sl.i2", 0x1c00, 0x400, 0x640FFD2F),
            ],
        ),
        region("soundboard:cpu", 0x400, 0x00, &[rom("sl.snd", 0x0, 0x400, 0x8E1FF929)]),
        region("proms", 0x20, 0x00, &[rom("sf.prm", 0x0, 0x20, 0xC5914EC1)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SHERIFF, &HELIFIRE, &SPACEFEV, &HIGHSPLT, &SPACELNC];
