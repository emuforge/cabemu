//! Universal's Z80 boards' ROM sets, from MAME 0.289's `src/mame/universal/cosmic.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Space Panic (version E).
pub static PANIC: RomSetDesc = RomSetDesc {
    shortname: "panic",
    parent: None,
    bios: None,
    description: "Space Panic (version E)",
    year: "1980",
    manufacturer: "Universal",
    driver_id: "cosmic",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 58.639833,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("spe1", 0x0, 0x800, 0x70AC0888),
                rom("spe2", 0x800, 0x800, 0x2B910C48),
                rom("spe3", 0x1000, 0x800, 0x03810148),
                rom("spe4", 0x1800, 0x800, 0x119BBBFD),
                rom("spcpanic.5", 0x2000, 0x800, 0x5B80F277),
                rom("spcpanic.6", 0x2800, 0x800, 0xB73BABF0),
                rom("spe7", 0x3000, 0x800, 0x2894106E),
            ],
        ),
        region(
            "gfx1",
            0x2000,
            0x00,
            &[
                rom("spcpanic.11", 0x0, 0x800, 0xACEA9DF4),
                rom("spcpanic.12", 0x800, 0x800, 0xE83423D0),
                rom("spcpanic.10", 0x1000, 0x800, 0xC9631C2D),
                rom("spcpanic.9", 0x1800, 0x800, 0xEEC78B4C),
            ],
        ),
        region("proms", 0x20, 0x00, &[rom("82s123.sp", 0x0, 0x20, 0x35D43D2F)]),
        region("user1", 0x800, 0x00, &[rom("spcpanic.8", 0x0, 0x800, 0x7DA0B321)]),
    ],
};

/// Cosmic Alien (version II, set 1).
pub static COSMICA: RomSetDesc = RomSetDesc {
    shortname: "cosmica",
    parent: None,
    bios: None,
    description: "Cosmic Alien (version II, set 1)",
    year: "1979",
    manufacturer: "Universal",
    driver_id: "cosmic",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 58.639833,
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
                rom("ii-1.e3", 0x0, 0x800, 0x535EE0C5),
                rom("ii-2.e4", 0x800, 0x800, 0xED3CF8F7),
                rom("ii-3.e5", 0x1000, 0x800, 0x6A111E5E),
                rom("ii-4.e6", 0x1800, 0x800, 0xC9B5CA2A),
                rom("ii-5.e7", 0x2000, 0x800, 0x43666D68),
            ],
        ),
        region(
            "gfx1",
            0x1000,
            0x00,
            &[rom("ii-7.n2", 0x0, 0x800, 0xAA6C6079), rom("ii-6.n1", 0x800, 0x800, 0x431E866C)],
        ),
        region("proms", 0x20, 0x00, &[rom("u7910.d9", 0x0, 0x20, 0xDFB60F19)]),
        region("user1", 0x400, 0x00, &[rom("9.e2", 0x0, 0x400, 0xEA4EE931)]),
        region("user2", 0x400, 0x00, &[rom("8.k3", 0x0, 0x400, 0xACBD4E98)]),
    ],
};

/// Magical Spot.
pub static MAGSPOT: RomSetDesc = RomSetDesc {
    shortname: "magspot",
    parent: None,
    bios: None,
    description: "Magical Spot",
    year: "1980",
    manufacturer: "Universal",
    driver_id: "cosmic",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 58.639833,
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
                rom("ms1.bin", 0x0, 0x800, 0x59E9019D),
                rom("ms2.bin", 0x800, 0x800, 0x98B913B1),
                rom("ms3.bin", 0x1000, 0x800, 0xEA58C124),
                rom("ms5.bin", 0x1800, 0x800, 0x4302A658),
                rom("ms4.bin", 0x2000, 0x800, 0x088582AB),
                rom("ms6.bin", 0x2800, 0x800, 0xE6BF492C),
            ],
        ),
        region(
            "gfx1",
            0x1000,
            0x00,
            &[rom("ms8.bin", 0x0, 0x800, 0x9E1D63A2), rom("ms7.bin", 0x800, 0x800, 0x1AB338D3)],
        ),
        region("proms", 0x20, 0x00, &[rom("ms.d9", 0x0, 0x20, 0x36E2AA2A)]),
        region("user1", 0x400, 0x00, &[rom("ms.e2", 0x0, 0x400, 0x89F23EBD)]),
    ],
};

/// Devil Zone.
pub static DEVZONE: RomSetDesc = RomSetDesc {
    shortname: "devzone",
    parent: None,
    bios: None,
    description: "Devil Zone",
    year: "1980",
    manufacturer: "Universal",
    driver_id: "cosmic",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 58.639833,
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
                rom("dv1.e3", 0x0, 0x800, 0xC70FAF00),
                rom("dv2.e4", 0x800, 0x800, 0xEACFED61),
                rom("dv3.e5", 0x1000, 0x800, 0x7973317E),
                rom("dv5.e7", 0x1800, 0x800, 0xB71A3989),
                rom("dv4.e6", 0x2000, 0x800, 0xA58C5B8C),
                rom("dv6.e8", 0x2800, 0x800, 0x3930FB67),
            ],
        ),
        region(
            "gfx1",
            0x1000,
            0x00,
            &[rom("dv8.n2", 0x0, 0x800, 0xDA1CBEC1), rom("dv7.n1", 0x800, 0x800, 0xE7562FCF)],
        ),
        region("proms", 0x20, 0x00, &[rom("m13.d9", 0x0, 0x20, 0x36E2AA2A)]),
        region("user1", 0x400, 0x00, &[rom("db9.e2", 0x0, 0x400, 0x693855B6)]),
        region("user2", 0x800, 0x00, &[rom("dv9.ic12", 0x0, 0x800, 0xF61C1C45)]),
        region("user3", 0x20, 0x00, &[rom("22.ic1", 0x0, 0x20, 0xDF974878)]),
    ],
};

/// Sengoku no Jieitai.
pub static NOMNLND: RomSetDesc = RomSetDesc {
    shortname: "nomnlnd",
    parent: None,
    bios: None,
    description: "Sengoku no Jieitai",
    year: "1980",
    manufacturer: "Universal",
    driver_id: "cosmic",
    screen: ScreenSpec {
        width: 256,
        height: 192,
        refresh_hz: 58.639833,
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
                rom("1.bin", 0x0, 0x800, 0xBA117BA6),
                rom("2.bin", 0x800, 0x800, 0xE5ED654F),
                rom("3.bin", 0x1000, 0x800, 0x7FC42724),
                rom("5.bin", 0x1800, 0x800, 0x9CC2F1D9),
                rom("4.bin", 0x2000, 0x800, 0x0E8CD46A),
                rom("6.bin", 0x2800, 0x800, 0xBA472BA5),
            ],
        ),
        region(
            "gfx1",
            0x1000,
            0x00,
            &[rom("nml8.n2", 0x0, 0x800, 0x739009B4), rom("nml7.n1", 0x800, 0x800, 0xD08ED22F)],
        ),
        region("proms", 0x20, 0x00, &[rom("nml.d9", 0x0, 0x20, 0x65E911F9)]),
        region("user1", 0x400, 0x00, &[rom("nl9.e2", 0x0, 0x400, 0x9E05F14E)]),
        region(
            "user2",
            0x800,
            0x00,
            &[rom("nl10.ic4", 0x0, 0x400, 0x5B13F64E), rom("nl11.ic7", 0x400, 0x400, 0xE717B241)],
        ),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&PANIC, &COSMICA, &MAGSPOT, &DEVZONE, &NOMNLND];
