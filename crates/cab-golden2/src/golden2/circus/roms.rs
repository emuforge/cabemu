//! Circus, Robot Bowl, Trapeze, Crash and Rip Cord ROM sets, from MAME 0.289's `src/mame/exidy/circus.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{nodump, region, rom};

/// Circus / Acrobat TV.
pub static CIRCUS: RomSetDesc = RomSetDesc {
    shortname: "circus",
    parent: None,
    bios: None,
    description: "Circus / Acrobat TV",
    year: "1977",
    manufacturer: "Exidy / Taito",
    driver_id: "circus",
    screen: ScreenSpec {
        width: 248,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 0,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x1000,
            0x00,
            &[
                rom("9004a.1a", 0x0, 0x200, 0x7654EA75),
                rom("9005.2a", 0x200, 0x200, 0xB8ACDBC5),
                rom("9006.3a", 0x400, 0x200, 0x901DFFF6),
                rom("9007.5a", 0x600, 0x200, 0x9DFDAE38),
                rom("9008.6a", 0x800, 0x200, 0xC8681CF6),
                rom("9009.7a", 0xa00, 0x200, 0x585F633E),
                rom("9010.8a", 0xc00, 0x200, 0x69CC409F),
                rom("9011.9a", 0xe00, 0x200, 0xAFF835EB),
            ],
        ),
        region(
            "gfx1",
            0x800,
            0x00,
            &[
                rom("9003.4c", 0x0, 0x200, 0x6EFC315A),
                rom("9002.3c", 0x200, 0x200, 0x30D72EF5),
                rom("9001.2c", 0x400, 0x200, 0x361DA7EE),
                rom("9000.1c", 0x600, 0x200, 0x1F954BB3),
            ],
        ),
        region("gfx2", 0x200, 0x00, &[rom("9012.14d", 0x0, 0x200, 0x2FDE3930)]),
        region(
            "proms",
            0x400,
            0x00,
            &[
                rom("dm74s570-d4.4d", 0x0, 0x200, 0xAAD8DA33),
                rom("dm74s570-d5.5d", 0x200, 0x200, 0xED2493FA),
            ],
        ),
    ],
};

/// Robot Bowl.
pub static ROBOTBWL: RomSetDesc = RomSetDesc {
    shortname: "robotbwl",
    parent: None,
    bios: None,
    description: "Robot Bowl",
    year: "1977",
    manufacturer: "Exidy",
    driver_id: "circus",
    screen: ScreenSpec {
        width: 248,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x1000,
            0x00,
            &[
                rom("4020.1a", 0x0, 0x200, 0xDF387A0B),
                rom("4021.2a", 0x200, 0x200, 0xC948274D),
                rom("4022.3a", 0x400, 0x200, 0x8FDB3EC5),
                rom("4023.5a", 0x600, 0x200, 0xBA9A6929),
                rom("4024.6a", 0x800, 0x200, 0x16FD8480),
                rom("4025.7a", 0xa00, 0x200, 0x4CADBF06),
                rom("4026a.8a", 0xc00, 0x200, 0xBC809ED3),
                rom("4027b.9a", 0xe00, 0x200, 0x07487E27),
            ],
        ),
        region(
            "gfx1",
            0x800,
            0x00,
            &[
                rom("4010.4c", 0x0, 0x200, 0xA5F7ACB9),
                rom("4011.3c", 0x200, 0x200, 0xD5380C9B),
                rom("4012.2c", 0x400, 0x200, 0x47B3E39C),
                rom("4013.1c", 0x600, 0x200, 0xB2991E7E),
            ],
        ),
        region("gfx2", 0x20, 0x00, &[rom("6000.14d", 0x0, 0x20, 0xA402AC06)]),
        region(
            "proms",
            0x400,
            0x00,
            &[
                nodump("5000.4d", 0x0, 0x200, 0x00000000),
                nodump("5001.5d", 0x200, 0x200, 0x00000000),
            ],
        ),
    ],
};

/// Crash (set 1).
pub static CRASH: RomSetDesc = RomSetDesc {
    shortname: "crash",
    parent: None,
    bios: None,
    description: "Crash (set 1)",
    year: "1979",
    manufacturer: "Exidy",
    driver_id: "circus",
    screen: ScreenSpec {
        width: 248,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x1000,
            0x00,
            &[
                rom("crash.a1", 0x0, 0x200, 0xB9571203),
                rom("crash.a2", 0x200, 0x200, 0xB4581A95),
                rom("crash.a3", 0x400, 0x200, 0x597555AE),
                rom("crash.a4", 0x600, 0x200, 0x0A15D69F),
                rom("crash.a5", 0x800, 0x200, 0xA9C7A328),
                rom("crash.a6", 0xa00, 0x200, 0xC7D62D27),
                rom("crash.a7", 0xc00, 0x200, 0x5E5AF244),
                rom("crash.a8", 0xe00, 0x200, 0x3DC50839),
            ],
        ),
        region(
            "gfx1",
            0x800,
            0x00,
            &[
                rom("crash.c4", 0x0, 0x200, 0xBA16F9E8),
                rom("crash.c3", 0x200, 0x200, 0x3C8F7560),
                rom("crash.c2", 0x400, 0x200, 0x38F3E4ED),
                rom("crash.c1", 0x600, 0x200, 0xE9ADF1E1),
            ],
        ),
        region("gfx2", 0x200, 0x00, &[rom("crash.d14", 0x0, 0x200, 0x833F81E4)]),
    ],
};

/// Rip Cord.
pub static RIPCORD: RomSetDesc = RomSetDesc {
    shortname: "ripcord",
    parent: None,
    bios: None,
    description: "Rip Cord",
    year: "1979",
    manufacturer: "Exidy",
    driver_id: "circus",
    screen: ScreenSpec {
        width: 248,
        height: 256,
        refresh_hz: 59.996811,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &[
        region(
            "maincpu",
            0x1000,
            0x00,
            &[
                rom("9027.1a", 0x0, 0x200, 0x56B8DC06),
                rom("9028.2a", 0x200, 0x200, 0xA8A78A30),
                rom("9029.4a", 0x400, 0x200, 0xFC5C8E07),
                rom("9030.5a", 0x600, 0x200, 0xB496263C),
                rom("9031.6a", 0x800, 0x200, 0xCDC7D46E),
                rom("9032.7a", 0xa00, 0x200, 0xA6588BEC),
                rom("9033.8a", 0xc00, 0x200, 0xFD49B806),
                rom("9034.9a", 0xe00, 0x200, 0x7CAF926D),
            ],
        ),
        region(
            "gfx1",
            0x800,
            0x00,
            &[
                rom("9026.5c", 0x0, 0x200, 0x06E7ADBB),
                rom("9025.4c", 0x200, 0x200, 0x3129527E),
                rom("9024.2c", 0x400, 0x200, 0xBCB88396),
                rom("9023.1c", 0x600, 0x200, 0x9F86ED5B),
            ],
        ),
        region("gfx2", 0x200, 0x00, &[rom("9035.14d", 0x0, 0x200, 0xC9979802)]),
        region(
            "proms",
            0x400,
            0x00,
            &[
                nodump("82s131.4d", 0x0, 0x200, 0x00000000),
                nodump("82s131.5d", 0x200, 0x200, 0x00000000),
            ],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&CIRCUS, &ROBOTBWL, &CRASH, &RIPCORD];
