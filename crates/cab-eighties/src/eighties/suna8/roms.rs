//! ROM sets, from MAME 0.289's `src/mame/suna/suna8.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, Parts, ScreenSpec, region, rom};

/// Hard Head.
pub static HARDHEAD: RomSetDesc = RomSetDesc {
    shortname: "hardhead",
    parent: None,
    bios: None,
    description: "Hard Head",
    year: "1988",
    manufacturer: "SunA",
    driver_id: "suna8",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x48000,
            0x00,
            &[
                rom("p1", 0x0, 0x8000, 0xC6147926),
                rom("p2", 0x10000, 0x8000, 0xFAA2CF9A),
                rom("p3", 0x18000, 0x8000, 0x3D24755E),
                rom("p4", 0x20000, 0x8000, 0x0241AC79),
                rom("p7", 0x28000, 0x8000, 0xBEBA8313),
                rom("p8", 0x30000, 0x8000, 0x211A9342),
                rom("p9", 0x38000, 0x8000, 0x2AD430C4),
                rom("p10", 0x40000, 0x8000, 0xB6894517),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("p13", 0x0, 0x8000, 0x493C0B41)]),
        region(
            "gfx1",
            0x20000,
            0x00,
            &[
                rom("p5", 0x0, 0x8000, 0xE9AA6FBA),
                rom("p6", 0x8000, 0x8000, 0x15D5F5DD),
                rom("p11", 0x10000, 0x8000, 0x055F4C29),
                rom("p12", 0x18000, 0x8000, 0x9582E6DB),
            ],
        ),
        region("samples", 0x8000, 0x00, &[rom("p14", 0x0, 0x8000, 0x41314AC1)]),
    ],
};

/// Hard Head 2 (v2.0, Music Program v2.4).
pub static HARDHEA2: RomSetDesc = RomSetDesc {
    shortname: "hardhea2",
    parent: None,
    bios: None,
    description: "Hard Head 2 (v2.0, Music Program v2.4)",
    year: "1991",
    manufacturer: "SunA",
    driver_id: "suna8",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x50000,
            0x00,
            &[
                rom("hrd-hd9", 0x0, 0x8000, 0x69C4C307),
                rom("hrd-hd10", 0x10000, 0x10000, 0x77EC5B0A),
                rom("hrd-hd11", 0x20000, 0x10000, 0x12AF8F8E),
                rom("hrd-hd12", 0x30000, 0x10000, 0x35D13212),
                rom("hrd-hd13", 0x40000, 0x10000, 0x3225E7D7),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("hrd-hd14", 0x0, 0x8000, 0x79A3BE51)]),
        region("pcm", 0x10000, 0x00, &[rom("hrd-hd15", 0x0, 0x10000, 0xBCBD88C3)]),
        region(
            "gfx1",
            0x80000,
            0x00,
            &[
                rom("hrd-hd1", 0x0, 0x10000, 0x7E7B7A58),
                rom("hrd-hd2", 0x10000, 0x10000, 0x303EC802),
                rom("hrd-hd3", 0x20000, 0x10000, 0x3353B2C7),
                rom("hrd-hd4", 0x30000, 0x10000, 0xDBC1F9C1),
                rom("hrd-hd5", 0x40000, 0x10000, 0xF738C0AF),
                rom("hrd-hd6", 0x50000, 0x10000, 0xBF90D3CA),
                rom("hrd-hd7", 0x60000, 0x10000, 0x992CE8CB),
                rom("hrd-hd8", 0x70000, 0x10000, 0x359597A4),
            ],
        ),
    ],
};

/// Spark Man (v2.0, set 1).
pub static SPARKMAN: RomSetDesc = RomSetDesc {
    shortname: "sparkman",
    parent: None,
    bios: None,
    description: "Spark Man (v2.0, set 1)",
    year: "1989",
    manufacturer: "SunA",
    driver_id: "suna8",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x50000,
            0x00,
            &[
                rom("sparkman.e7", 0x0, 0x8000, 0xD89C5780),
                rom("10.g7", 0x10000, 0x10000, 0x48B4A31E),
                rom("12.g8", 0x20000, 0x10000, 0xB8A4A557),
                rom("11.i7", 0x30000, 0x10000, 0xF5F38E1F),
                rom("13.i8", 0x40000, 0x10000, 0xE54EEA25),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("14.h11", 0x0, 0x8000, 0x06822F3D)]),
        region(
            "gfx1",
            0x100000,
            0xff,
            &[
                rom("p3.u1", 0x0, 0x10000, 0x39DBD414),
                rom("p2.t1", 0x10000, 0x10000, 0x2E474203),
                rom("p1.r1", 0x40000, 0x8000, 0x7115CFE7),
                rom("p6.u2", 0x80000, 0x10000, 0xE6551DB9),
                rom("p5.t2", 0x90000, 0x10000, 0x0DF5DA2A),
                rom("p4.r2", 0xc0000, 0x8000, 0x6904BDE2),
            ],
        ),
        region(
            "gfx2",
            0x100000,
            0xff,
            &[rom("p7.u4", 0x0, 0x10000, 0x17C16CE4), rom("p8.u6", 0x80000, 0x10000, 0x414222EA)],
        ),
        region(
            "samples",
            0x10000,
            0x00,
            &[rom("15.b10", 0x0, 0x8000, 0x46C7D4D8), rom("16.b11", 0x8000, 0x8000, 0xD6823A62)],
        ),
    ],
};

/// Star Fighter (v1).
pub static STARFIGH: RomSetDesc = RomSetDesc {
    shortname: "starfigh",
    parent: None,
    bios: None,
    description: "Star Fighter (v1)",
    year: "1990",
    manufacturer: "SunA",
    driver_id: "suna8",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x50000,
            0x00,
            &[
                rom("starfgtr.l1", 0x0, 0x8000, 0xF93802C6),
                rom("starfgtr.j1", 0x10000, 0x10000, 0xFCFCF08A),
                rom("starfgtr.i1", 0x20000, 0x10000, 0x6935FCDB),
                rom("starfgtr.l3", 0x30000, 0x10000, 0x50C072A4),
                rom("starfgtr.j3", 0x40000, 0x10000, 0x3FE3C714),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("starfgtr.m8", 0x0, 0x8000, 0xAE3B0691)]),
        region("samples", 0x8000, 0x00, &[rom("starfgtr.q10", 0x0, 0x8000, 0xFA510E94)]),
        region(
            "gfx1",
            0x100000,
            0x00,
            &[
                rom("starfgtr.e4", 0x0, 0x10000, 0x54C0CA3D),
                rom("starfgtr.d4", 0x10000, 0x10000, 0x4313BA40),
                rom("starfgtr.b4", 0x40000, 0x10000, 0xAD8D0F21),
                rom("starfgtr.a4", 0x50000, 0x10000, 0x6D8F74C8),
                rom("starfgtr.e6", 0x80000, 0x10000, 0xCEFF00FF),
                rom("starfgtr.d6", 0x90000, 0x10000, 0x7AAA358A),
                rom("starfgtr.b6", 0xc0000, 0x10000, 0x47D6049C),
                rom("starfgtr.a6", 0xd0000, 0x10000, 0x4A33F6F3),
            ],
        ),
        region("proms", 0x100, 0x00, &[rom("82s129.5q", 0x0, 0x100, 0x10BFCEBB)]),
    ],
};

/// Brick Zone (v6.0, Joystick).
pub static BRICKZN: RomSetDesc = RomSetDesc {
    shortname: "brickzn",
    parent: None,
    bios: None,
    description: "Brick Zone (v6.0, Joystick)",
    year: "1992",
    manufacturer: "SunA",
    driver_id: "suna8",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.185606,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x90000,
            0x00,
            &[
                rom("p9.m7", 0x0, 0x8000, 0xBD7A3C01),
                rom("p8.k7", 0x10000, 0x20000, 0xEC3E266D),
                rom("p7.i7", 0x30000, 0x20000, 0x4DD88631),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("10.o8", 0x0, 0x10000, 0x4EBA8178)]),
        region("pcm", 0x10000, 0x00, &[rom("11.n10", 0x0, 0x10000, 0x6C54161A)]),
        region(
            "gfx1",
            0xc0000,
            0x00,
            &[
                rom("p5.m5", 0x0, 0x20000, 0xCA59E2F7),
                rom("p4.l5", 0x20000, 0x20000, 0xCC8FB330),
                rom("p3.k5", 0x40000, 0x20000, 0x2E4F194B),
                rom("p2.i5", 0x60000, 0x20000, 0x592D45CE),
                rom("p1.h5", 0x80000, 0x20000, 0x7A6BB583),
                rom("p6.h7", 0xa0000, 0x20000, 0xBBF31081),
            ],
        ),
    ],
};

/// Where the parts of [`HARDHEAD`]'s `gfx1` chips sit.
pub static HARDHEAD_GFX1: Parts = Parts {
    size: 0x40000,
    fill: 0x00,
    parts: &[
        (0x0, 0x0, 0x8000),
        (0x8000, 0x0, 0x8000),
        (0x10000, 0x8000, 0x8000),
        (0x18000, 0x8000, 0x8000),
        (0x20000, 0x10000, 0x8000),
        (0x28000, 0x10000, 0x8000),
        (0x30000, 0x18000, 0x8000),
        (0x38000, 0x18000, 0x8000),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&HARDHEAD, &HARDHEA2, &SPARKMAN, &STARFIGH, &BRICKZN];
