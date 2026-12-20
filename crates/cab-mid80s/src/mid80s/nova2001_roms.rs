//! The ROM sets of UPL's Nova 2001 boards, from `upl/nova2001.cpp` (MAME 0.289, BSD-3-Clause, Howie
//! Cohen, Frank Palazzolo, Alex Pasadyn, David Haywood, Phil Stroffolino, Uki and Stephane Humbert).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{half, region, rom, screen};

use super::nova2001::{DRIVER_ID, RATE};

const ROT0: ScreenSpec = screen(256, 192, RATE, Orientation::Horizontal);

static NOVA2001_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("1.6c", 0x2000, 0x368c_ffc0, 0x0),
            rom("2.6d", 0x2000, 0xbc4e_442b, 0x2000),
            rom("3.6f", 0x2000, 0xb284_9038, 0x4000),
            rom("4.6g", 0x1000, 0x6b5b_b12d, 0x6000),
            rom("4.6g", 0x1000, 0x6b5b_b12d, 0x7000),
        ],
    ),
    region(
        "gfx1",
        0x8000,
        &[
            half("5.12s", 0x2000, 0x5419_8941, 0x0),
            half("6.12p", 0x2000, 0xcbd9_0dca, 0x1),
            half("7.12n", 0x2000, 0x9ebd_8806, 0x4000),
            half("8.12l", 0x2000, 0xd1b1_8389, 0x4001),
        ],
    ),
    region("proms", 0x20, &[rom("nova2001.clr", 0x20, 0xa2fa_c5cd, 0x0)]),
];
/// Nova 2001 (Japan).
pub static NOVA2001: RomSetDesc = RomSetDesc {
    shortname: "nova2001",
    parent: None,
    bios: None,
    description: "Nova 2001 (Japan)",
    year: "1983",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NOVA2001_REGIONS,
};

static NINJAKUN_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("ninja-1.7a", 0x2000, 0x1c1d_c141, 0x0),
            rom("ninja-2.7b", 0x2000, 0x39cc_7d37, 0x2000),
            rom("ninja-3.7d", 0x2000, 0xd542_bfe3, 0x4000),
            rom("ninja-4.7e", 0x2000, 0xa573_85c6, 0x6000),
        ],
    ),
    region("sub", 0x2000, &[rom("ninja-5.7h", 0x2000, 0x164a_42c4, 0x0)]),
    region(
        "gfx1",
        0x8000,
        &[
            half("ninja-6.7n", 0x2000, 0xa74c_4297, 0x0),
            half("ninja-7.7p", 0x2000, 0x53a7_2039, 0x1),
            half("ninja-8.7s", 0x2000, 0x4a99_d857, 0x4000),
            half("ninja-9.7t", 0x2000, 0xdede_49e4, 0x4001),
        ],
    ),
    region(
        "gfx2",
        0x8000,
        &[
            half("ninja-10.2c", 0x2000, 0x0d55_664a, 0x0),
            half("ninja-11.2d", 0x2000, 0x12ff_9597, 0x1),
            half("ninja-12.4c", 0x2000, 0xe9b7_5807, 0x4000),
            half("ninja-13.4d", 0x2000, 0x1760_ed2c, 0x4001),
        ],
    ),
];
/// Ninjakun Majou no Bouken.
pub static NINJAKUN: RomSetDesc = RomSetDesc {
    shortname: "ninjakun",
    parent: None,
    bios: None,
    description: "Ninjakun Majou no Bouken",
    year: "1984",
    manufacturer: "UPL (Taito license)",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NINJAKUN_REGIONS,
};

static PKUNWAR_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("pkwar.01r", 0x4000, 0xce2d_2c7b, 0x0),
            rom("pkwar.02r", 0x4000, 0xabc1_f661, 0x4000),
            rom("pkwar.03r", 0x2000, 0x56fa_ebea, 0xe000),
        ],
    ),
    region(
        "gfx1",
        0x10000,
        &[
            rom("pkwar.01y", 0x4000, 0x428d_3b92, 0x0),
            rom("pkwar.02y", 0x4000, 0xce1d_a7bc, 0x4000),
            rom("pkwar.03y", 0x4000, 0x6320_4400, 0x8000),
            rom("pkwar.04y", 0x4000, 0x061d_fca8, 0xc000),
        ],
    ),
    region("proms", 0x20, &[rom("pkwar.col", 0x20, 0xaf0f_c5e2, 0x0)]),
];
/// Penguin-Kun Wars (US).
pub static PKUNWAR: RomSetDesc = RomSetDesc {
    shortname: "pkunwar",
    parent: None,
    bios: None,
    description: "Penguin-Kun Wars (US)",
    year: "1985",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PKUNWAR_REGIONS,
};

static RAIDERS5_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("raiders5.1", 0x4000, 0x47ce_a11f, 0x0),
            rom("raiders5.2", 0x4000, 0xeb2f_f410, 0x4000),
        ],
    ),
    region(
        "gfx1",
        0x8000,
        &[
            rom("raiders3.11f", 0x4000, 0x3004_1d58, 0x0),
            rom("raiders4.11g", 0x4000, 0xe441_931c, 0x4000),
        ],
    ),
    region("gfx2", 0x4000, &[rom("raiders5.11n", 0x4000, 0xc089_5090, 0x0)]),
];
/// Raiders5.
pub static RAIDERS5: RomSetDesc = RomSetDesc {
    shortname: "raiders5",
    parent: None,
    bios: None,
    description: "Raiders5",
    year: "1985",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: RAIDERS5_REGIONS,
};
