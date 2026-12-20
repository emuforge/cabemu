//! The ROM sets of Universal's 8106 boards, from `universal/ladybug.cpp` (MAME 0.289, BSD-3-Clause,
//! Nicola Salmoria).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{region, rom, screen};

use super::ladybug::{DRIVER_ID, RATE};

const ROT0: ScreenSpec = screen(240, 192, RATE, Orientation::Horizontal);
const ROT270: ScreenSpec = screen(240, 192, RATE, Orientation::Rotate270);

static LADYBUG_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("l1.c4", 0x1000, 0xd09e_0adb, 0x0),
            rom("l2.d4", 0x1000, 0x88bc_4a0a, 0x1000),
            rom("l3.e4", 0x1000, 0x53e9_efce, 0x2000),
            rom("l4.h4", 0x1000, 0xffc4_24d7, 0x3000),
            rom("l5.j4", 0x1000, 0xad6a_f809, 0x4000),
            rom("l6.k4", 0x1000, 0xcf1a_cca4, 0x5000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("l9.f7", 0x1000, 0x77b1_da1e, 0x0), rom("l0.h7", 0x1000, 0xaa82_e00b, 0x1000)],
    ),
    region(
        "gfx2",
        0x2000,
        &[rom("l8.l7", 0x1000, 0x8b99_910b, 0x0), rom("l7.m7", 0x1000, 0x86a5_b448, 0x1000)],
    ),
    region(
        "proms",
        0x60,
        &[
            rom("10-2.k1", 0x20, 0xdf09_1e52, 0x0),
            rom("10-1.f4", 0x20, 0x4064_0d8f, 0x20),
            rom("10-3.c4", 0x20, 0x27fa_3a50, 0x40),
        ],
    ),
];
/// Lady Bug.
pub static LADYBUG: RomSetDesc = RomSetDesc {
    shortname: "ladybug",
    parent: None,
    bios: None,
    description: "Lady Bug",
    year: "1981",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: LADYBUG_REGIONS,
};

static SNAPJACK_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("sj1.c4", 0x1000, 0x6b30_fcda, 0x0),
            rom("sj2.d4", 0x1000, 0x1f10_88d1, 0x1000),
            rom("sj3.e4", 0x1000, 0xedd6_5f3a, 0x2000),
            rom("sj4.h4", 0x1000, 0xf448_1192, 0x3000),
            rom("sj5.j4", 0x1000, 0x1bff_7d05, 0x4000),
            rom("sj6.k4", 0x1000, 0x2179_3edf, 0x5000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("sj9.f7", 0x1000, 0xff20_11c7, 0x0), rom("sj0.h7", 0x1000, 0xf097_babb, 0x1000)],
    ),
    region(
        "gfx2",
        0x2000,
        &[rom("sj8.l7", 0x1000, 0xb7f1_05b6, 0x0), rom("sj7.m7", 0x1000, 0x1cdb_03a8, 0x1000)],
    ),
    region(
        "proms",
        0x60,
        &[
            rom("10-2.k1", 0x20, 0xcbbd_9dd1, 0x0),
            rom("10-1.f4", 0x20, 0x5b16_fbd2, 0x20),
            rom("10-3.c4", 0x20, 0x27fa_3a50, 0x40),
        ],
    ),
];
/// Snap Jack.
pub static SNAPJACK: RomSetDesc = RomSetDesc {
    shortname: "snapjack",
    parent: None,
    bios: None,
    description: "Snap Jack",
    year: "1981",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: SNAPJACK_REGIONS,
};

static CAVENGER_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("1.c4", 0x1000, 0x9e0c_c781, 0x0),
            rom("2.d4", 0x1000, 0x5ce5_b950, 0x1000),
            rom("3.e4", 0x1000, 0xbc28_218d, 0x2000),
            rom("4.h4", 0x1000, 0x2b32_e9f5, 0x3000),
            rom("5.j4", 0x1000, 0xd117_153e, 0x4000),
            rom("6.k4", 0x1000, 0xc7d3_66cb, 0x5000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("9.f7", 0x1000, 0x6335_7785, 0x0), rom("0.h7", 0x1000, 0x52ad_1133, 0x1000)],
    ),
    region("gfx2", 0x2000, &[rom("8.l7", 0x1000, 0xb022_bf2d, 0x0)]),
    region(
        "proms",
        0x60,
        &[
            rom("10-2.k1", 0x20, 0x42a2_4dd5, 0x0),
            rom("10-1.f4", 0x20, 0xd736_b8de, 0x20),
            rom("10-3.c4", 0x20, 0x27fa_3a50, 0x40),
        ],
    ),
];
/// Cosmic Avenger.
pub static CAVENGER: RomSetDesc = RomSetDesc {
    shortname: "cavenger",
    parent: None,
    bios: None,
    description: "Cosmic Avenger",
    year: "1981",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CAVENGER_REGIONS,
};

static DORODON_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("dorodon.0", 0x2000, 0x460a_af26, 0x0),
            rom("dorodon.1", 0x2000, 0xd245_1eb6, 0x2000),
            rom("dorodon.2", 0x2000, 0xd3c6_ee6c, 0x4000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[
            rom("dorodon.5", 0x1000, 0x5eee_2b85, 0x0),
            rom("dorodon.6", 0x1000, 0x395a_c25a, 0x1000),
        ],
    ),
    region(
        "gfx2",
        0x2000,
        &[
            rom("dorodon.4", 0x1000, 0xd70b_b50a, 0x0),
            rom("dorodon.3", 0x1000, 0xe44e_59e6, 0x1000),
        ],
    ),
    region(
        "user1",
        0x200,
        &[
            rom("dorodon.bp4", 0x100, 0xf865_c135, 0x100),
            rom("dorodon.bp3", 0x100, 0x47b2_f0bb, 0x0),
        ],
    ),
    region(
        "proms",
        0x60,
        &[
            rom("dorodon.bp0", 0x20, 0x8fcf_0bc8, 0x0),
            rom("dorodon.bp1", 0x20, 0x3f20_9be4, 0x20),
            rom("dorodon.bp2", 0x20, 0x27fa_3a50, 0x40),
        ],
    ),
];
/// Dorodon (set 1).
pub static DORODON: RomSetDesc = RomSetDesc {
    shortname: "dorodon",
    parent: None,
    bios: None,
    description: "Dorodon (set 1)",
    year: "1982",
    manufacturer: "UPL (Falcon license?)",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: DORODON_REGIONS,
};
