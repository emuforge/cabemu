//! ROM sets, from MAME 0.289's `src/mame/taito/gladiatr.cpp` (BSD-3-Clause).

use cab_rom::RomSetDesc;

use crate::eighties::common::roms::{Orientation, Parts, ScreenSpec, region, rom};

/// Ping-Pong King.
pub static PPKING: RomSetDesc = RomSetDesc {
    shortname: "ppking",
    parent: None,
    bios: None,
    description: "Ping-Pong King",
    year: "1985",
    manufacturer: "Taito America",
    driver_id: "gladiatr",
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
            0x10000,
            0x00,
            &[
                rom("q1_1.a1", 0x0, 0x2000, 0xB74B2718),
                rom("q1_2.b1", 0x2000, 0x2000, 0x1B1E4CD4),
                rom("q0_3.c1", 0x4000, 0x2000, 0x6A7ACF8E),
                rom("q0_4.d1", 0x6000, 0x2000, 0xB83EB6D5),
                rom("q0_5.e1", 0x8000, 0x4000, 0x4D2007E2),
            ],
        ),
        region(
            "sub",
            0x10000,
            0x00,
            &[
                rom("q0_17.6f", 0x0, 0x2000, 0xF7FE0D24),
                rom("q0_16.6e", 0x4000, 0x2000, 0xB1E32588),
            ],
        ),
        region(
            "audiocpu",
            0x4000,
            0x00,
            &[
                rom("q0_19.5n", 0x0, 0x2000, 0x4BCF896D),
                rom("q0_18.5m", 0x2000, 0x2000, 0x89BA64F8),
            ],
        ),
        region("tx_tiles", 0x2000, 0x00, &[rom("q0_15.1r", 0x0, 0x2000, 0xFBD33219)]),
        region(
            "bg_tiles",
            0x8000,
            0x00,
            &[
                rom("q0_12.1j", 0x0, 0x2000, 0xB1A44482),
                rom("q0_13.1k", 0x4000, 0x2000, 0x468F35E6),
                rom("q0_14.1m", 0x6000, 0x2000, 0xEED04A7F),
            ],
        ),
        region(
            "sprites",
            0x10000,
            0x00,
            &[
                rom("q0_6.k1", 0x0, 0x2000, 0xBB3D666C),
                rom("q0_7.l1", 0x2000, 0x2000, 0x16A2550E),
                rom("q0_8.m1", 0x8000, 0x2000, 0x41235B22),
                rom("q0_9.p1", 0xa000, 0x2000, 0x74CC94B2),
                rom("q0_10.r1", 0xc000, 0x2000, 0xAF438CC6),
            ],
        ),
        region(
            "proms",
            0x40,
            0x00,
            &[rom("q1", 0x0, 0x20, 0xCCA9AE7B), rom("q2", 0x20, 0x20, 0xDA952B5E)],
        ),
    ],
};

/// Gladiator (US).
pub static GLADIATR: RomSetDesc = RomSetDesc {
    shortname: "gladiatr",
    parent: None,
    bios: None,
    description: "Gladiator (US)",
    year: "1986",
    manufacturer: "Allumer / Taito America",
    driver_id: "gladiatr",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x12000,
            0x00,
            &[
                rom("qb0_5", 0x0, 0x4000, 0x25B19EFB),
                rom("qb0_4", 0x4000, 0x2000, 0x347EC794),
                rom("qb0_1", 0x6000, 0x4000, 0x040C9839),
                rom("qc0_3", 0xa000, 0x8000, 0x8D182326),
            ],
        ),
        region("sub", 0x10000, 0x00, &[rom("qb0_17", 0x0, 0x4000, 0xE78BE010)]),
        region(
            "audiocpu",
            0x18000,
            0x00,
            &[
                rom("qb0_20", 0x0, 0x8000, 0x15916EDA),
                rom("qb0_19", 0x8000, 0x8000, 0x79CAA7ED),
                rom("qb0_18", 0x10000, 0x8000, 0xE9591260),
            ],
        ),
        region("tx_tiles", 0x2000, 0x00, &[rom("qc0_15", 0x0, 0x2000, 0xA7EFA340)]),
        region(
            "bg_tiles",
            0x20000,
            0x00,
            &[
                rom("qb0_12", 0x0, 0x8000, 0x0585D9AC),
                rom("qb0_13", 0x10000, 0x8000, 0xA6BB797B),
                rom("qb0_14", 0x18000, 0x8000, 0x85B71211),
            ],
        ),
        region(
            "sprites",
            0x30000,
            0x00,
            &[
                rom("qc1_6", 0x0, 0x4000, 0x651E6E44),
                rom("qc2_7", 0x4000, 0x8000, 0xC992C4F7),
                rom("qc0_8", 0x18000, 0x4000, 0x1C7FFDAD),
                rom("qc1_9", 0x1c000, 0x4000, 0x01043E03),
                rom("qc1_10", 0x20000, 0x8000, 0x364CDB58),
                rom("qc2_11", 0x28000, 0x8000, 0xC9FECFFF),
            ],
        ),
        region(
            "proms",
            0x40,
            0x00,
            &[rom("q3.2b", 0x0, 0x20, 0x6A7C3C60), rom("q4.5s", 0x20, 0x20, 0xE325808E)],
        ),
        region("cctl", 0x400, 0x00, &[rom("aq_002.9b", 0x0, 0x400, 0xB30D225F)]),
        region("ccpu", 0x400, 0x00, &[rom("aq_003.xx", 0x0, 0x400, 0x1D02CD5F)]),
        region("ucpu", 0x400, 0x00, &[rom("aq_006.3a", 0x0, 0x400, 0x3C5CA4C6)]),
        region("csnd", 0x800, 0x00, &[rom("aq_007.6c", 0x0, 0x800, 0xF19AF04D)]),
    ],
};

/// Where the parts of [`PPKING`]'s `audiocpu` chips sit.
pub static PPKING_AUDIOCPU: Parts = Parts {
    size: 0x10000,
    fill: 0x00,
    parts: &[
        (0xa000, 0x0, 0x2000),
        (0x8000, 0x0, 0x2000),
        (0xe000, 0x2000, 0x2000),
        (0xc000, 0x2000, 0x2000),
    ],
};

/// Where the parts of [`GLADIATR`]'s `maincpu` chips sit.
pub static GLADIATR_MAINCPU: Parts = Parts {
    size: 0x1c000,
    fill: 0x00,
    parts: &[
        (0x0, 0x0, 0x4000),
        (0x4000, 0x4000, 0x2000),
        (0x10000, 0x6000, 0x2000),
        (0x16000, 0x8000, 0x2000),
        (0x12000, 0xa000, 0x4000),
        (0x18000, 0xe000, 0x4000),
    ],
};

/// Where the parts of [`GLADIATR`]'s `audiocpu` chips sit.
pub static GLADIATR_AUDIOCPU: Parts = Parts {
    size: 0x28000,
    fill: 0x00,
    parts: &[
        (0x10000, 0x0, 0x4000),
        (0x1c000, 0x4000, 0x4000),
        (0x14000, 0x8000, 0x4000),
        (0x20000, 0xc000, 0x4000),
        (0x18000, 0x10000, 0x4000),
        (0x24000, 0x14000, 0x4000),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[&PPKING, &GLADIATR];
