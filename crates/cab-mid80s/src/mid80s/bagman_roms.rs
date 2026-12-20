//! The ROM sets of Valadon Automation's board, from `valadon/bagman.cpp` (MAME 0.289,
//! BSD-3-Clause, Nicola Salmoria).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{region, rom, screen};

use super::bagman::{DRIVER_ID, RATE};

const ROT270: ScreenSpec = screen(256, 224, RATE, Orientation::Rotate270);
const ROT90: ScreenSpec = screen(256, 224, RATE, Orientation::Rotate90);
const ROT0: ScreenSpec = screen(256, 224, RATE, Orientation::Horizontal);

static BAGMAN_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("e9_b05.bin", 0x1000, 0xe015_6191, 0x0),
            rom("f9_b06.bin", 0x1000, 0x7b75_8982, 0x1000),
            rom("f9_b07.bin", 0x1000, 0x302a_077b, 0x2000),
            rom("k9_b08.bin", 0x1000, 0xf042_93cb, 0x3000),
            rom("m9_b09s.bin", 0x1000, 0x68e8_3e4f, 0x4000),
            rom("n9_b10.bin", 0x1000, 0x1d65_79f7, 0x5000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[
            rom("e1_b02.bin", 0x1000, 0x4a0a_6b55, 0x0),
            rom("j1_b04.bin", 0x1000, 0xc680_ef04, 0x1000),
        ],
    ),
    region(
        "gfx2",
        0x2000,
        &[
            rom("c1_b01.bin", 0x1000, 0x7051_93b2, 0x0),
            rom("f1_b03s.bin", 0x1000, 0xdba1_eda7, 0x1000),
        ],
    ),
    region(
        "proms",
        0x40,
        &[rom("p3.bin", 0x20, 0x2a85_5523, 0x0), rom("r3.bin", 0x20, 0xae6f_1019, 0x20)],
    ),
    region("5110ctrl", 0x20, &[rom("r6.bin", 0x20, 0xc58a_4f6a, 0x0)]),
    region(
        "tmsprom",
        0x2000,
        &[
            rom("r9_b11.bin", 0x1000, 0x2e00_57ff, 0x0),
            rom("t9_b12.bin", 0x1000, 0xb212_0edd, 0x1000),
        ],
    ),
];
/// Bagman.
pub static BAGMAN: RomSetDesc = RomSetDesc {
    shortname: "bagman",
    parent: None,
    bios: None,
    description: "Bagman",
    year: "1982",
    manufacturer: "Valadon Automation",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BAGMAN_REGIONS,
};

static SBAGMAN_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("sb5v5.9e", 0x1000, 0xb610_29ea, 0x0),
            rom("sb6v4.9f", 0x1000, 0xbb6a_6883, 0x1000),
            rom("sb7v4.9j", 0x1000, 0xa62b_6b77, 0x2000),
            rom("sb8v3.9k", 0x1000, 0xb94f_bb73, 0x3000),
            rom("sb9v3.9m", 0x1000, 0x601f_34ba, 0x4000),
            rom("sb10v3.9n", 0x1000, 0x5f75_0918, 0x5000),
            rom("sb13v5.8d", 0x1000, 0xe0e9_20f6, 0xc000),
            rom("sb14v3.8f", 0x1000, 0x83b1_0139, 0xd000),
            rom("sb15v3.8j", 0x1000, 0xfe92_4879, 0xe000),
            rom("sb16v3.8k", 0x1000, 0xb77e_b1f5, 0xf000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("sb2v3.1e", 0x1000, 0xf4d3_d4e6, 0x0), rom("sb4v3.1j", 0x1000, 0x2c6a_510d, 0x1000)],
    ),
    region(
        "gfx2",
        0x2000,
        &[rom("sb1v3.1c", 0x1000, 0xa046_ff44, 0x0), rom("sb3v3.1f", 0x1000, 0xa442_2da4, 0x1000)],
    ),
    region(
        "proms",
        0x40,
        &[rom("p3.bin", 0x20, 0x2a85_5523, 0x0), rom("r3.bin", 0x20, 0xae6f_1019, 0x20)],
    ),
    region("5110ctrl", 0x20, &[rom("r6.bin", 0x20, 0xc58a_4f6a, 0x0)]),
    region(
        "tmsprom",
        0x2000,
        &[rom("b11v3.9r", 0x1000, 0x2e00_57ff, 0x0), rom("b12v3.9t", 0x1000, 0xb212_0edd, 0x1000)],
    ),
];
/// Super Bagman (version 5).
pub static SBAGMAN: RomSetDesc = RomSetDesc {
    shortname: "sbagman",
    parent: None,
    bios: None,
    description: "Super Bagman (version 5)",
    year: "1984",
    manufacturer: "Valadon Automation",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SBAGMAN_REGIONS,
};

static PICKIN_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("9e", 0x1000, 0xefd0_bd43, 0x0),
            rom("9f", 0x1000, 0xb578_5a23, 0x1000),
            rom("9j", 0x1000, 0x65ee_9fd4, 0x2000),
            rom("9k", 0x1000, 0x7b23_350e, 0x3000),
            rom("9m", 0x1000, 0x935a_7248, 0x4000),
            rom("9n", 0x1000, 0x5248_5d1d, 0x5000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("1f", 0x1000, 0xc5e9_6ac6, 0x0), rom("1j", 0x1000, 0x41c4_ac1c, 0x1000)],
    ),
    region(
        "proms",
        0x40,
        &[rom("6331-1.3p", 0x20, 0xfac8_1668, 0x0), rom("6331-1.3r", 0x20, 0x14ee_1603, 0x20)],
    ),
];
/// Pickin'.
pub static PICKIN: RomSetDesc = RomSetDesc {
    shortname: "pickin",
    parent: None,
    bios: None,
    description: "Pickin'",
    year: "1983",
    manufacturer: "Valadon Automation",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PICKIN_REGIONS,
};

static BOTANIC_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("5.9e", 0x1000, 0x907f_01c7, 0x0),
            rom("06.9f", 0x1000, 0xff25_33fb, 0x1000),
            rom("07.9j", 0x1000, 0xb7c5_44ef, 0x2000),
            rom("08.9k", 0x1000, 0x2df2_2793, 0x3000),
            rom("09.9m", 0x1000, 0xf7d9_08ec, 0x4000),
            rom("10.9n", 0x1000, 0x7ce9_fbc8, 0x5000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("2.1e", 0x1000, 0xbea4_49a6, 0x0), rom("4.1j", 0x1000, 0xa5de_b8ed, 0x1000)],
    ),
    region(
        "gfx2",
        0x2000,
        &[rom("1.1c", 0x1000, 0xa114_8d89, 0x0), rom("3.1f", 0x1000, 0x70be_5565, 0x1000)],
    ),
    region(
        "proms",
        0x40,
        &[rom("prom.3p", 0x20, 0xa8a2_ddd2, 0x0), rom("prom.3r", 0x20, 0xedf8_8f34, 0x20)],
    ),
];
/// Botanic (English / Spanish).
pub static BOTANIC: RomSetDesc = RomSetDesc {
    shortname: "botanic",
    parent: None,
    bios: None,
    description: "Botanic (English / Spanish)",
    year: "1983",
    manufacturer: "Itisa",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BOTANIC_REGIONS,
};

static SQUAITSA_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("sq5.3.9e", 0x1000, 0x0412_8d92, 0x0),
            rom("sq6.4.9f", 0x1000, 0x4ff7_dd56, 0x1000),
            rom("sq7.5.9j", 0x1000, 0xe46e_cda6, 0x2000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("sq2.1.1e", 0x1000, 0x0eb6_ecad, 0x0), rom("sq4.2.1j", 0x1000, 0x8d87_5b0e, 0x1000)],
    ),
    region(
        "gfx2",
        0x2000,
        &[rom("sq1.1c", 0x1000, 0xb6d5_63e5, 0x0), rom("sq3.1f", 0x1000, 0x0d9d_87e6, 0x1000)],
    ),
    region(
        "proms",
        0x40,
        &[rom("mmi6331.3p", 0x20, 0x06ea_b7ce, 0x0), rom("mmi6331.3r", 0x20, 0x86c1_e7db, 0x20)],
    ),
];
/// Squash (Itisa).
pub static SQUAITSA: RomSetDesc = RomSetDesc {
    shortname: "squaitsa",
    parent: None,
    bios: None,
    description: "Squash (Itisa)",
    year: "1984",
    manufacturer: "Itisa",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 1,
    uses_pointer: true,
    uses_analog: true,
    regions: SQUAITSA_REGIONS,
};
