//! Taito's 8080 boards' ROM sets, from MAME 0.289's `src/mame/midw8080/8080bw.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{nodump, region, rom};

/// Space Invaders Part II (Taito, bigger ROMs).
pub static INVADPT2: RomSetDesc = RomSetDesc {
    shortname: "invadpt2",
    parent: None,
    bios: None,
    description: "Space Invaders Part II (Taito, bigger ROMs)",
    year: "1979",
    manufacturer: "Taito",
    driver_id: "taito8080",
    screen: ScreenSpec {
        width: 260,
        height: 224,
        refresh_hz: 59.541985,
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
                rom("pv01", 0x0, 0x800, 0x7288A511),
                rom("pv02", 0x800, 0x800, 0x097DD8D5),
                rom("pv03", 0x1000, 0x800, 0x1766337E),
                rom("pv04", 0x1800, 0x800, 0x8F0E62E0),
                rom("pv05", 0x4000, 0x800, 0x19B505E9),
            ],
        ),
        region(
            "proms",
            0x800,
            0x00,
            &[rom("pv06.1", 0x0, 0x400, 0xA732810B), rom("pv07.2", 0x400, 0x400, 0x2C5B91CB)],
        ),
    ],
};

/// Lunar Rescue.
pub static LRESCUE: RomSetDesc = RomSetDesc {
    shortname: "lrescue",
    parent: None,
    bios: None,
    description: "Lunar Rescue",
    year: "1979",
    manufacturer: "Taito",
    driver_id: "taito8080",
    screen: ScreenSpec {
        width: 260,
        height: 224,
        refresh_hz: 59.541985,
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
                rom("lrescue.1", 0x0, 0x800, 0x2BBC4778),
                rom("lrescue.2", 0x800, 0x800, 0x49E79706),
                rom("lrescue.3", 0x1000, 0x800, 0x1AC969BE),
                rom("lrescue.4", 0x1800, 0x800, 0x782FEE3C),
                rom("lrescue.5", 0x4000, 0x800, 0x58FDE8BC),
                rom("lrescue.6", 0x4800, 0x800, 0xBFB0F65D),
            ],
        ),
        region(
            "proms",
            0x800,
            0x00,
            &[
                rom("7643-1.cpu", 0x0, 0x400, 0x8B2E38DE),
                rom("7643-1.cpu", 0x400, 0x400, 0x8B2E38DE),
            ],
        ),
    ],
};

/// Space Chaser (set 1).
pub static SCHASER: RomSetDesc = RomSetDesc {
    shortname: "schaser",
    parent: None,
    bios: None,
    description: "Space Chaser (set 1)",
    year: "1979",
    manufacturer: "Taito",
    driver_id: "taito8080",
    screen: ScreenSpec {
        width: 260,
        height: 224,
        refresh_hz: 59.541985,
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
                rom("rt13.bin", 0x0, 0x400, 0x0DFBDE68),
                rom("rt14.bin", 0x400, 0x400, 0x5A508A25),
                rom("rt15.bin", 0x800, 0x400, 0x2AC43A93),
                rom("rt16.bin", 0xc00, 0x400, 0xF5583AFC),
                rom("rt17.bin", 0x1000, 0x400, 0x51CF1155),
                rom("rt18.bin", 0x1400, 0x400, 0x3F0FC73A),
                rom("rt19.bin", 0x1800, 0x400, 0xB66EA369),
                rom("rt20.bin", 0x1c00, 0x400, 0xE3A7466A),
                rom("rt21.bin", 0x4000, 0x400, 0xB368AC98),
                rom("rt22.bin", 0x4400, 0x400, 0x6E060DFB),
            ],
        ),
        region("proms", 0x400, 0x00, &[rom("rt06.ic2", 0x0, 0x400, 0x950CF973)]),
    ],
};

/// Polaris (latest version).
pub static POLARIS: RomSetDesc = RomSetDesc {
    shortname: "polaris",
    parent: None,
    bios: None,
    description: "Polaris (latest version)",
    year: "1980",
    manufacturer: "Taito",
    driver_id: "taito8080",
    screen: ScreenSpec {
        width: 260,
        height: 224,
        refresh_hz: 59.541985,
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
                rom("ps01-1.ic71", 0x0, 0x800, 0x7D41007C),
                rom("ps02-9.ic70", 0x800, 0x800, 0x9A5C8CB2),
                rom("ps03-1.ic69", 0x1000, 0x800, 0x21F32415),
                rom("ps04-18.ic62", 0x1800, 0x800, 0xD717AEF3),
                rom("ps05.ic61", 0x4000, 0x800, 0x772E31F3),
                rom("ps06-10.ic60", 0x4800, 0x800, 0x3DF77BAC),
                rom("ps26.ic60a", 0x5000, 0x800, 0x9D5C3D50),
            ],
        ),
        region("proms", 0x400, 0x00, &[rom("ps08.1b", 0x0, 0x400, 0x164AA05D)]),
        region("user1", 0x100, 0x00, &[rom("ps07.2c", 0x0, 0x100, 0x2953253B)]),
    ],
};

/// Balloon Bomber.
pub static BALLBOMB: RomSetDesc = RomSetDesc {
    shortname: "ballbomb",
    parent: None,
    bios: None,
    description: "Balloon Bomber",
    year: "1980",
    manufacturer: "Taito",
    driver_id: "taito8080",
    screen: ScreenSpec {
        width: 260,
        height: 224,
        refresh_hz: 59.541985,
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
                rom("tn01", 0x0, 0x800, 0x551585B5),
                rom("tn02", 0x800, 0x800, 0x7E1F734F),
                rom("tn03", 0x1000, 0x800, 0xD93E20BC),
                rom("tn04", 0x1800, 0x800, 0xD0689A22),
                rom("tn05-1", 0x4000, 0x800, 0x5D5E94F1),
            ],
        ),
        region(
            "proms",
            0x800,
            0x00,
            &[rom("tn06", 0x0, 0x400, 0x7EC554C4), rom("tn07", 0x400, 0x400, 0xDEB0AC82)],
        ),
        region("user1", 0x100, 0x00, &[nodump("mb7052.2c", 0x0, 0x100, 0x00000000)]),
    ],
};

/// Lupin III (set 1).
pub static LUPIN3: RomSetDesc = RomSetDesc {
    shortname: "lupin3",
    parent: None,
    bios: None,
    description: "Lupin III (set 1)",
    year: "1980",
    manufacturer: "Taito",
    driver_id: "taito8080",
    screen: ScreenSpec {
        width: 260,
        height: 224,
        refresh_hz: 59.541985,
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
                rom("lp01.36", 0x0, 0x800, 0xFD506EE8),
                rom("lp02.35", 0x800, 0x800, 0xEC4225F8),
                rom("lp03.34", 0x1000, 0x800, 0x9307D377),
                rom("lp04.33", 0x1800, 0x800, 0xE41E8B2B),
                rom("lp05.32", 0x4000, 0x800, 0xF5C2FAF4),
                rom("lp06.31", 0x4800, 0x800, 0x66289AB2),
            ],
        ),
        region(
            "proms",
            0x800,
            0x00,
            &[rom("lp08.1", 0x0, 0x400, 0x33DBD03A), rom("lp09.2", 0x400, 0x400, 0x9EAEE652)],
        ),
    ],
};

/// Indian Battle.
pub static INDIANBT: RomSetDesc = RomSetDesc {
    shortname: "indianbt",
    parent: None,
    bios: None,
    description: "Indian Battle",
    year: "1980",
    manufacturer: "Taito",
    driver_id: "taito8080",
    screen: ScreenSpec {
        width: 260,
        height: 224,
        refresh_hz: 59.541985,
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
                rom("1.36", 0x0, 0x800, 0xDDC2B25D),
                rom("2.35", 0x800, 0x800, 0x6499B062),
                rom("3.34", 0x1000, 0x800, 0x5C51675D),
                rom("4.33", 0x1800, 0x800, 0x70EBEC95),
                rom("5.32", 0x4000, 0x800, 0x7B4022F4),
                rom("6.31", 0x4800, 0x800, 0x89BD6F73),
                rom("7.42", 0x5000, 0x800, 0x7060BA0B),
                rom("8.41", 0x5800, 0x800, 0xEACCFC0A),
            ],
        ),
        region(
            "proms",
            0x800,
            0x00,
            &[rom("mb7054.1", 0x0, 0x400, 0x4ACF4DB3), rom("mb7054.2", 0x400, 0x400, 0x62CB3419)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&INVADPT2, &LRESCUE, &SCHASER, &POLARIS, &BALLBOMB, &LUPIN3, &INDIANBT];
