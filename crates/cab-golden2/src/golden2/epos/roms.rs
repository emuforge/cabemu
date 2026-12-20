//! Epos's Tristar 8000 ROM sets, from MAME 0.289's `src/mame/misc/epos.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Super Glob.
pub static SUPRGLOB: RomSetDesc = RomSetDesc {
    shortname: "suprglob",
    parent: None,
    bios: None,
    description: "Super Glob",
    year: "1983",
    manufacturer: "Epos Corporation",
    driver_id: "epos",
    screen: ScreenSpec {
        width: 272,
        height: 236,
        refresh_hz: 60.562016,
        orientation: Orientation::Rotate270,
    },
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("u10", 0x0, 0x1000, 0xC0141324),
                rom("u9", 0x1000, 0x1000, 0x58BE8128),
                rom("u8", 0x2000, 0x1000, 0x6D088C16),
                rom("u7", 0x3000, 0x1000, 0xB2768203),
                rom("u6", 0x4000, 0x1000, 0x976C8F46),
                rom("u5", 0x5000, 0x1000, 0x340F5290),
                rom("u4", 0x6000, 0x1000, 0x173BD589),
                rom("u11", 0x7000, 0x800, 0xD45B740D),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("82s123.u66", 0x0, 0x20, 0xF4F6DDC5)]),
    ],
};

/// Megadon.
pub static MEGADON: RomSetDesc = RomSetDesc {
    shortname: "megadon",
    parent: None,
    bios: None,
    description: "Megadon",
    year: "1982",
    manufacturer: "Epos Corporation (Photar Industries license)",
    driver_id: "epos",
    screen: ScreenSpec {
        width: 272,
        height: 236,
        refresh_hz: 60.562016,
        orientation: Orientation::Rotate270,
    },
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("2732u10b.bin", 0x0, 0x1000, 0xAF8FBE80),
                rom("2732u09b.bin", 0x1000, 0x1000, 0x097D1E73),
                rom("2732u08b.bin", 0x2000, 0x1000, 0x526784DA),
                rom("2732u07b.bin", 0x3000, 0x1000, 0x5B060910),
                rom("2732u06b.bin", 0x4000, 0x1000, 0x8AC8AF6D),
                rom("2732u05b.bin", 0x5000, 0x1000, 0x052BB603),
                rom("2732u04b.bin", 0x6000, 0x1000, 0x9B8B7E92),
                rom("2716u11b.bin", 0x7000, 0x800, 0x599B8B61),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("74s288.bin", 0x0, 0x20, 0xC779EA99)]),
    ],
};

/// IGMO.
pub static IGMO: RomSetDesc = RomSetDesc {
    shortname: "igmo",
    parent: None,
    bios: None,
    description: "IGMO",
    year: "1984",
    manufacturer: "Epos Corporation",
    driver_id: "epos",
    screen: ScreenSpec {
        width: 272,
        height: 236,
        refresh_hz: 60.562016,
        orientation: Orientation::Rotate270,
    },
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("u10_igmo_i05134.u10", 0x0, 0x1000, 0xA9F691A4),
                rom("u9_igmo_i05134.u9", 0x1000, 0x1000, 0x3C133C97),
                rom("u8_igmo_i05134.u8", 0x2000, 0x1000, 0x5692F8D8),
                rom("u7_igmo_i05134.u7", 0x3000, 0x1000, 0x630AE2ED),
                rom("u6_igmo_i05134.u6", 0x4000, 0x1000, 0xD3F20E1D),
                rom("u5_igmo_i05134.u5", 0x5000, 0x1000, 0xE26BB391),
                rom("u4_igmo_i05134.u4", 0x6000, 0x1000, 0x762A4417),
                rom("u11_igmo_i05134.u11", 0x7000, 0x800, 0x8C675837),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("82s123.u66", 0x0, 0x20, 0x1BA03FFE)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&SUPRGLOB, &MEGADON, &IGMO];
