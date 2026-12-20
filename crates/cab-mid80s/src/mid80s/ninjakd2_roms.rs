//! The ROM sets of UPL's sprite framebuffer boards, from `upl/ninjakd2.cpp` (MAME 0.289, BSD-3-Clause,
//! Roberto Ventura, Leandro Dardini, Yochizo and Nicola Salmoria).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{opt, region, rom, screen};

use super::ninjakd2::{DRIVER_ID, RATE};

const ROT0: ScreenSpec = screen(256, 192, RATE, Orientation::Horizontal);
const ROT270: ScreenSpec = screen(256, 192, RATE, Orientation::Rotate270);

static NINJAKD2_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x30000,
        &[
            rom("1.3s", 0x8000, 0x3cdb_b906, 0x0),
            rom("2.3q", 0x8000, 0xb5ce_9a1a, 0x10000),
            rom("3.3r", 0x8000, 0xad27_5654, 0x18000),
            rom("4.3p", 0x8000, 0xe769_2a77, 0x20000),
            rom("5.3m", 0x8000, 0x5dac_9426, 0x28000),
        ],
    ),
    region("soundcpu", 0x10000, &[rom("6.3h", 0x10000, 0xd3a1_8a79, 0x0)]),
    region("soundcpu:key", 0x2000, &[rom("ninjakd2.key", 0x2000, 0xec25_318f, 0x0)]),
    region("chars", 0x8000, &[rom("12.5n", 0x8000, 0xdb56_57a9, 0x0)]),
    region(
        "sprites",
        0x20000,
        &[rom("8.6l", 0x10000, 0x1b79_c50a, 0x0), rom("7.6n", 0x10000, 0x0be5_cd13, 0x10000)],
    ),
    region(
        "tiles1",
        0x20000,
        &[rom("11.2n", 0x10000, 0x41a7_14b3, 0x0), rom("10.2r", 0x10000, 0xc913_c4ab, 0x10000)],
    ),
    region("pcm", 0x10000, &[rom("9.6c", 0x10000, 0xc1d2_d170, 0x0)]),
];
/// Ninja-Kid II / NinjaKun Ashura no Shou (set 1).
pub static NINJAKD2: RomSetDesc = RomSetDesc {
    shortname: "ninjakd2",
    parent: None,
    bios: None,
    description: "Ninja-Kid II / NinjaKun Ashura no Shou (set 1)",
    year: "1987",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NINJAKD2_REGIONS,
};

static MNIGHT_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x30000,
        &[
            rom("1.j19", 0x8000, 0x5667_8d14, 0x0),
            rom("2.j17", 0x8000, 0x2a73_f88e, 0x10000),
            rom("3.j16", 0x8000, 0xc5e4_2bb4, 0x18000),
            rom("4.j14", 0x8000, 0xdf6a_4f7a, 0x20000),
            rom("5.j12", 0x8000, 0x9c39_1d1b, 0x28000),
        ],
    ),
    region("soundcpu", 0x10000, &[rom("6.j7", 0x10000, 0xa078_2a31, 0x0)]),
    region("chars", 0x8000, &[rom("13.b10", 0x8000, 0x8c17_7a19, 0x0)]),
    region(
        "sprites",
        0x30000,
        &[
            rom("9.e11", 0x10000, 0x4883_059c, 0x0),
            rom("8.e12", 0x10000, 0x02b9_1445, 0x10000),
            rom("7.e14", 0x10000, 0x9f08_d160, 0x20000),
        ],
    ),
    region(
        "tiles1",
        0x30000,
        &[
            rom("12.b20", 0x10000, 0x4d37_e0f4, 0x0),
            rom("11.b22", 0x10000, 0xb22c_bbd3, 0x10000),
            rom("10.b23", 0x10000, 0x6571_4070, 0x20000),
        ],
    ),
];
/// Mutant Night.
pub static MNIGHT: RomSetDesc = RomSetDesc {
    shortname: "mnight",
    parent: None,
    bios: None,
    description: "Mutant Night",
    year: "1987",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MNIGHT_REGIONS,
};

static ARKAREA_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x30000,
        &[
            rom("arkarea.008", 0x8000, 0x1ce1_b5b9, 0x0),
            rom("arkarea.009", 0x8000, 0xdb1c_81d1, 0x10000),
            rom("arkarea.010", 0x8000, 0x5a46_0dae, 0x18000),
            rom("arkarea.011", 0x8000, 0x63f0_22c9, 0x20000),
            rom("arkarea.012", 0x8000, 0x3c4c_65d5, 0x28000),
        ],
    ),
    region("soundcpu", 0x10000, &[rom("arkarea.013", 0x8000, 0x2d40_9d58, 0x0)]),
    region("chars", 0x8000, &[rom("arkarea.004", 0x8000, 0x69e3_6af2, 0x0)]),
    region(
        "sprites",
        0x30000,
        &[
            rom("arkarea.007", 0x10000, 0xd568_4a27, 0x0),
            rom("arkarea.006", 0x10000, 0x2c05_67d6, 0x10000),
            rom("arkarea.005", 0x10000, 0x9886_004d, 0x20000),
        ],
    ),
    region(
        "tiles1",
        0x30000,
        &[
            rom("arkarea.003", 0x10000, 0x6f45_a308, 0x0),
            rom("arkarea.002", 0x10000, 0x051d_3482, 0x10000),
            rom("arkarea.001", 0x10000, 0x09d1_1ab7, 0x20000),
        ],
    ),
];
/// Ark Area.
pub static ARKAREA: RomSetDesc = RomSetDesc {
    shortname: "arkarea",
    parent: None,
    bios: None,
    description: "Ark Area",
    year: "1988",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ARKAREA_REGIONS,
};

static ROBOKID_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x50000,
        &[
            rom("robokid1.18j", 0x10000, 0x378c_21fc, 0x0),
            rom("robokid1.18j", 0x10000, 0x378c_21fc, 0x10000),
            rom("robokid2.18k", 0x10000, 0xddef_8c5a, 0x20000),
            rom("robokid3.15k", 0x10000, 0x0529_5ec3, 0x30000),
            rom("robokid4.12k", 0x10000, 0x3bc3_977f, 0x40000),
        ],
    ),
    region("maincpu_prom", 0x100, &[opt("prom82s129.cpu", 0x100, 0x4dd9_6f67, 0x0)]),
    region("soundcpu", 0x10000, &[rom("robokid.k7", 0x10000, 0xf490_a2e9, 0x0)]),
    region("chars", 0x8000, &[rom("robokid.b9", 0x8000, 0xfac5_9c3f, 0x0)]),
    region(
        "sprites",
        0x40000,
        &[
            rom("robokid.15f", 0x10000, 0xba61_f5ab, 0x0),
            rom("robokid.16f", 0x10000, 0xd9b3_99ce, 0x10000),
            rom("robokid.17f", 0x10000, 0xafe4_32b9, 0x20000),
            rom("robokid.18f", 0x10000, 0xa0aa_2a84, 0x30000),
        ],
    ),
    region(
        "tiles1",
        0x80000,
        &[
            rom("robokid.19c", 0x10000, 0x0222_0421, 0x0),
            rom("robokid.20c", 0x10000, 0x02d5_9bc2, 0x10000),
            rom("robokid.17d", 0x10000, 0x2fa2_9b99, 0x20000),
            rom("robokid.18d", 0x10000, 0xae15_ce02, 0x30000),
            rom("robokid.19d", 0x10000, 0x784b_089e, 0x40000),
            rom("robokid.20d", 0x10000, 0xb0b3_95ed, 0x50000),
            rom("robokid.19f", 0x10000, 0x0f90_71c6, 0x60000),
        ],
    ),
    region(
        "tiles2",
        0x80000,
        &[
            rom("robokid.12c", 0x10000, 0x0ab4_5f94, 0x0),
            rom("robokid.14c", 0x10000, 0x029b_bd4a, 0x10000),
            rom("robokid.15c", 0x10000, 0x7de6_7ebb, 0x20000),
            rom("robokid.16c", 0x10000, 0x53c0_e582, 0x30000),
            rom("robokid.17c", 0x10000, 0x0cae_5a1e, 0x40000),
            rom("robokid.18c", 0x10000, 0x56ac_7c8a, 0x50000),
            rom("robokid.15d", 0x10000, 0xcd63_2a4d, 0x60000),
            rom("robokid.16d", 0x10000, 0x18d9_2b2b, 0x70000),
        ],
    ),
    region(
        "tiles3",
        0x80000,
        &[
            rom("robokid.12a", 0x10000, 0xe64d_1c10, 0x0),
            rom("robokid.14a", 0x10000, 0x8f93_71e4, 0x10000),
            rom("robokid.15a", 0x10000, 0x4692_04e7, 0x20000),
            rom("robokid.16a", 0x10000, 0x4e34_0815, 0x30000),
            rom("robokid.17a", 0x10000, 0xf086_3106, 0x40000),
            rom("robokid.18a", 0x10000, 0xfdff_7441, 0x50000),
        ],
    ),
];
/// Atomic Robo-kid (World, Type-2).
pub static ROBOKID: RomSetDesc = RomSetDesc {
    shortname: "robokid",
    parent: None,
    bios: None,
    description: "Atomic Robo-kid (World, Type-2)",
    year: "1988",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ROBOKID_REGIONS,
};

static OMEGAF_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x50000,
        &[
            rom("1.5.3l", 0x20000, 0x57a7_fd96, 0x0),
            rom("1.5.3l", 0x20000, 0x57a7_fd96, 0x10000),
            rom("6.4l", 0x20000, 0x6277_735c, 0x30000),
        ],
    ),
    region("soundcpu", 0x10000, &[rom("7.7m", 0x10000, 0xd40f_c8d5, 0x0)]),
    region("chars", 0x8000, &[rom("4.18h", 0x8000, 0x9e2d_8152, 0x0)]),
    region("sprites", 0x20000, &[rom("8.23m", 0x20000, 0x0bd2_a5d1, 0x0)]),
    region("tiles1", 0x80000, &[rom("2back1.27b", 0x80000, 0x21f8_a32e, 0x0)]),
    region("tiles2", 0x80000, &[rom("1back2.15b", 0x80000, 0x6210_ddcc, 0x0)]),
    region("tiles3", 0x80000, &[rom("3back3.5f", 0x80000, 0xc31c_ae56, 0x0)]),
    region(
        "proms",
        0x500,
        &[opt("10.20l", 0x100, 0x89e0_763f, 0x0), opt("11.27n", 0x400, 0x59e4_4236, 0x100)],
    ),
];
/// Omega Fighter (set 1).
pub static OMEGAF: RomSetDesc = RomSetDesc {
    shortname: "omegaf",
    parent: None,
    bios: None,
    description: "Omega Fighter (set 1)",
    year: "1989",
    manufacturer: "UPL",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OMEGAF_REGIONS,
};
