//! The ROM sets of Kyugo's boards, from `orca/kyugo.cpp` (MAME 0.289, BSD-3-Clause, Ernesto Corvi).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{opt, region, rom, screen};

use super::kyugo::{DRIVER_ID, RATE};

const ROT0: ScreenSpec = screen(288, 224, RATE, Orientation::Horizontal);
const ROT90: ScreenSpec = screen(288, 224, RATE, Orientation::Rotate90);

static GYRODINE_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("rom2", 0x2000, 0x85dd_ea38, 0x0),
            rom("a21.03", 0x2000, 0x4e93_23bd, 0x2000),
            rom("a21.04", 0x2000, 0x57e6_59d4, 0x4000),
            rom("a21.05", 0x2000, 0x1e72_93f3, 0x6000),
        ],
    ),
    region("sub", 0x10000, &[rom("a21.01", 0x2000, 0xb2ce_0aa2, 0x0)]),
    region("gfx1", 0x1000, &[rom("a21.15", 0x1000, 0xadba_18d0, 0x0)]),
    region(
        "gfx2",
        0x6000,
        &[
            rom("a21.08", 0x2000, 0xa57d_f1c9, 0x0),
            rom("a21.07", 0x2000, 0x6362_3ba3, 0x2000),
            rom("a21.06", 0x2000, 0x4cc9_69a9, 0x4000),
        ],
    ),
    region(
        "gfx3",
        0x18000,
        &[
            rom("a21.14", 0x2000, 0x9c5c_4d5b, 0x0),
            rom("a21.13", 0x2000, 0xd36b_5aad, 0x4000),
            rom("a21.12", 0x2000, 0xf387_aea2, 0x8000),
            rom("a21.11", 0x2000, 0x8796_7d7d, 0xc000),
            rom("a21.10", 0x2000, 0x5964_0ab4, 0x10000),
            rom("a21.09", 0x2000, 0x22ad_88d8, 0x14000),
        ],
    ),
    region(
        "proms",
        0x340,
        &[
            rom("a21.16", 0x100, 0xcc25_fb56, 0x0),
            rom("a21.17", 0x100, 0xca05_4448, 0x100),
            rom("a21.18", 0x100, 0x23c0_c449, 0x200),
            rom("a21.20", 0x20, 0xefc4_985e, 0x300),
            rom("m1.2c", 0x20, 0x83a3_9201, 0x320),
        ],
    ),
];
/// Gyrodine.
pub static GYRODINE: RomSetDesc = RomSetDesc {
    shortname: "gyrodine",
    parent: None,
    bios: None,
    description: "Gyrodine",
    year: "1984",
    manufacturer: "Crux",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: GYRODINE_REGIONS,
};

static REPULSE_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("repulse.b5", 0x2000, 0xfb2b_7c9d, 0x0),
            rom("repulse.b6", 0x2000, 0x9912_9918, 0x2000),
            rom("7.j4", 0x2000, 0x57a8_e900, 0x4000),
        ],
    ),
    region(
        "sub",
        0x10000,
        &[
            rom("1.f2", 0x2000, 0xc485_c621, 0x0),
            rom("2.h2", 0x2000, 0xb3c6_a886, 0x2000),
            rom("3.j2", 0x2000, 0x197e_314c, 0x4000),
            rom("repulse.b4", 0x2000, 0x86b2_67f3, 0x6000),
        ],
    ),
    region("gfx1", 0x1000, &[rom("repulse.a11", 0x1000, 0x8e1d_e90a, 0x0)]),
    region(
        "gfx2",
        0x6000,
        &[
            rom("15.9h", 0x2000, 0xc921_3469, 0x0),
            rom("16.10h", 0x2000, 0x7de5_d39e, 0x2000),
            rom("17.11h", 0x2000, 0x0ba5_f72c, 0x4000),
        ],
    ),
    region(
        "gfx3",
        0x18000,
        &[
            rom("8.6a", 0x4000, 0x0e9f_757e, 0x0),
            rom("9.7a", 0x4000, 0xf7d2_e650, 0x4000),
            rom("10.8a", 0x4000, 0xe717_baf4, 0x8000),
            rom("11.9a", 0x4000, 0x04b2_250b, 0xc000),
            rom("12.10a", 0x4000, 0xd110_e140, 0x10000),
            rom("13.11a", 0x4000, 0x8fdc_713c, 0x14000),
        ],
    ),
    region(
        "proms",
        0x340,
        &[
            rom("b.1j", 0x100, 0x3ea3_5431, 0x0),
            rom("g.1h", 0x100, 0xacd7_a69e, 0x100),
            rom("r.1f", 0x100, 0xb7f4_8b41, 0x200),
            rom("m1.2c", 0x20, 0x83a3_9201, 0x320),
        ],
    ),
];
/// Repulse.
pub static REPULSE: RomSetDesc = RomSetDesc {
    shortname: "repulse",
    parent: None,
    bios: None,
    description: "Repulse",
    year: "1985",
    manufacturer: "Crux / Sega",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REPULSE_REGIONS,
};

static FLASHGAL_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("epr-7167.4f", 0x2000, 0xcf5a_d733, 0x0),
            rom("epr-7168.4h", 0x2000, 0x00c4_851f, 0x2000),
            rom("epr-7169.4j", 0x2000, 0x1ef0_b8f7, 0x4000),
            rom("epr-7170.4k", 0x2000, 0x885d_53de, 0x6000),
        ],
    ),
    region(
        "sub",
        0x10000,
        &[
            rom("epr-7163.2f", 0x2000, 0xeee2_134d, 0x0),
            rom("epr-7164.2h", 0x2000, 0xe5e0_cd22, 0x2000),
            rom("epr-7165.2j", 0x2000, 0x4cd3_fe5e, 0x4000),
            rom("epr-7166.2k", 0x2000, 0x552c_a339, 0x6000),
        ],
    ),
    region("gfx1", 0x1000, &[rom("epr-7177.4a", 0x1000, 0xdca9_052f, 0x0)]),
    region(
        "gfx2",
        0x6000,
        &[
            rom("epr-7178.9h", 0x2000, 0x2f5b_62c0, 0x0),
            rom("epr-7179.10h", 0x2000, 0x8fbb_49b5, 0x2000),
            rom("epr-7180.11h", 0x2000, 0x26a8_e5c3, 0x4000),
        ],
    ),
    region(
        "gfx3",
        0x18000,
        &[
            rom("epr-7171.6a", 0x4000, 0x62ca_f2a1, 0x0),
            rom("epr-7172.7a", 0x4000, 0x10f7_8a10, 0x4000),
            rom("epr-7173.8a", 0x4000, 0x36ea_1d59, 0x8000),
            rom("epr-7174.9a", 0x4000, 0xf527_d837, 0xc000),
            rom("epr-7175.10a", 0x4000, 0xba76_e4c1, 0x10000),
            rom("epr-7176.11a", 0x4000, 0xf095_d619, 0x14000),
        ],
    ),
    region(
        "proms",
        0x340,
        &[
            rom("7161.1j", 0x100, 0x02c4_043f, 0x0),
            rom("7160.1h", 0x100, 0x2259_38d1, 0x100),
            rom("7159.1f", 0x100, 0x1e0a_1cd3, 0x200),
            rom("7162.5j", 0x20, 0xcce2_e29f, 0x300),
            rom("bpr.2c", 0x20, 0x83a3_9201, 0x320),
        ],
    ),
    region(
        "plds",
        0x400,
        &[opt("pal12l6.4m", 0x117, 0xb52f_bcc0, 0x0), opt("pal12l6.5n", 0x117, 0x453c_e64a, 0x200)],
    ),
];
/// Flashgal (set 1).
pub static FLASHGAL: RomSetDesc = RomSetDesc {
    shortname: "flashgal",
    parent: None,
    bios: None,
    description: "Flashgal (set 1)",
    year: "1985",
    manufacturer: "Kyugo / Sega",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FLASHGAL_REGIONS,
};

static FLASHGALA_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("flashgal.5", 0x2000, 0xaa88_9ace, 0x0),
            rom("epr-7168.4h", 0x2000, 0x00c4_851f, 0x2000),
            rom("epr-7169.4j", 0x2000, 0x1ef0_b8f7, 0x4000),
            rom("epr-7170.4k", 0x2000, 0x885d_53de, 0x6000),
        ],
    ),
    region(
        "sub",
        0x10000,
        &[
            rom("flashgal.1", 0x2000, 0x5517_1cc1, 0x0),
            rom("flashgal.2", 0x2000, 0x3fd2_1aac, 0x2000),
            rom("flashgal.3", 0x2000, 0xa122_3b74, 0x4000),
            rom("flashgal.4", 0x2000, 0x04d2_a05f, 0x6000),
        ],
    ),
    region("gfx1", 0x1000, &[rom("epr-7177.4a", 0x1000, 0xdca9_052f, 0x0)]),
    region(
        "gfx2",
        0x6000,
        &[
            rom("epr-7178.9h", 0x2000, 0x2f5b_62c0, 0x0),
            rom("epr-7179.10h", 0x2000, 0x8fbb_49b5, 0x2000),
            rom("epr-7180.11h", 0x2000, 0x26a8_e5c3, 0x4000),
        ],
    ),
    region(
        "gfx3",
        0x18000,
        &[
            rom("epr-7171.6a", 0x4000, 0x62ca_f2a1, 0x0),
            rom("epr-7172.7a", 0x4000, 0x10f7_8a10, 0x4000),
            rom("epr-7173.8a", 0x4000, 0x36ea_1d59, 0x8000),
            rom("epr-7174.9a", 0x4000, 0xf527_d837, 0xc000),
            rom("epr-7175.10a", 0x4000, 0xba76_e4c1, 0x10000),
            rom("epr-7176.11a", 0x4000, 0xf095_d619, 0x14000),
        ],
    ),
    region(
        "proms",
        0x340,
        &[
            rom("7161.1j", 0x100, 0x02c4_043f, 0x0),
            rom("7160.1h", 0x100, 0x2259_38d1, 0x100),
            rom("7159.1f", 0x100, 0x1e0a_1cd3, 0x200),
            rom("7162.5j", 0x20, 0xcce2_e29f, 0x300),
            rom("bpr.2c", 0x20, 0x83a3_9201, 0x320),
        ],
    ),
    region(
        "plds",
        0x400,
        &[opt("pal12l6.4m", 0x117, 0xb52f_bcc0, 0x0), opt("pal12l6.5n", 0x117, 0x453c_e64a, 0x200)],
    ),
];
/// Flashgal (set 2).
pub static FLASHGALA: RomSetDesc = RomSetDesc {
    shortname: "flashgala",
    parent: Some("flashgal"),
    bios: None,
    description: "Flashgal (set 2)",
    year: "1985",
    manufacturer: "Kyugo / Sega",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FLASHGALA_REGIONS,
};

static SRDMISSN_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[rom("5.t2", 0x4000, 0xa682_b48c, 0x0), rom("7.t3", 0x4000, 0x1719_c58c, 0x4000)],
    ),
    region(
        "sub",
        0x10000,
        &[rom("1.t7", 0x4000, 0xdc48_595e, 0x0), rom("3.t8", 0x4000, 0x216b_e1e8, 0x4000)],
    ),
    region("gfx1", 0x1000, &[rom("15.4a", 0x1000, 0x4961_f7fd, 0x0)]),
    region(
        "gfx2",
        0x6000,
        &[
            rom("17.9h", 0x2000, 0x4121_1458, 0x0),
            rom("18.10h", 0x2000, 0x740e_ccd4, 0x2000),
            rom("16.11h", 0x2000, 0xc1f4_a5db, 0x4000),
        ],
    ),
    region(
        "gfx3",
        0x18000,
        &[
            rom("14.6a", 0x4000, 0x3d4c_0447, 0x0),
            rom("13.7a", 0x4000, 0x2241_4a67, 0x4000),
            rom("12.8a", 0x4000, 0x61e3_4283, 0x8000),
            rom("11.9a", 0x4000, 0xbbba_ffef, 0xc000),
            rom("10.10a", 0x4000, 0xde56_4f97, 0x10000),
            rom("9.11a", 0x4000, 0x890d_c815, 0x14000),
        ],
    ),
    region(
        "proms",
        0x340,
        &[
            rom("mr.1j", 0x100, 0x110a_436e, 0x0),
            rom("mg.1h", 0x100, 0x0fbf_d9f0, 0x100),
            rom("mb.1f", 0x100, 0xa342_890c, 0x200),
            rom("m2.5j", 0x20, 0x190a_55ad, 0x300),
            rom("m1.2c", 0x20, 0x83a3_9201, 0x320),
        ],
    ),
];
/// S.R.D. Mission.
pub static SRDMISSN: RomSetDesc = RomSetDesc {
    shortname: "srdmissn",
    parent: None,
    bios: None,
    description: "S.R.D. Mission",
    year: "1986",
    manufacturer: "Kyugo / Taito",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SRDMISSN_REGIONS,
};

static LEGEND_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[rom("a_r2.rom", 0x4000, 0x0cc1_c4f4, 0x0), rom("a_r3.rom", 0x4000, 0x4b27_0c6b, 0x4000)],
    ),
    region(
        "sub",
        0x10000,
        &[
            rom("a_r7.rom", 0x2000, 0xabfe_5eb4, 0x0),
            rom("a_r8.rom", 0x2000, 0x7e7b_9ba9, 0x2000),
            rom("a_r9.rom", 0x2000, 0x6673_7f1e, 0x4000),
            rom("a_n7.rom", 0x2000, 0x1391_5a53, 0x6000),
        ],
    ),
    region("gfx1", 0x1000, &[rom("b_a4.rom", 0x1000, 0xc7dd_3cf7, 0x0)]),
    region(
        "gfx2",
        0x6000,
        &[
            rom("b_h9.rom", 0x2000, 0x1fe8_644a, 0x0),
            rom("b_h10.rom", 0x2000, 0x5f7d_c82e, 0x2000),
            rom("b_h11.rom", 0x2000, 0x4674_1643, 0x4000),
        ],
    ),
    region(
        "gfx3",
        0x18000,
        &[
            rom("b_a6.rom", 0x4000, 0x1689_f21c, 0x0),
            rom("b_a7.rom", 0x4000, 0xf527_c909, 0x4000),
            rom("b_a8.rom", 0x4000, 0x8d61_8629, 0x8000),
            rom("b_a9.rom", 0x4000, 0x7d7e_2d55, 0xc000),
            rom("b_a10.rom", 0x4000, 0xf122_32fe, 0x10000),
            rom("b_a11.rom", 0x4000, 0x8c09_243d, 0x14000),
        ],
    ),
    region(
        "proms",
        0x340,
        &[
            rom("82s129.1j", 0x100, 0x4059_0ac0, 0x0),
            rom("82s129.1h", 0x100, 0xe542_b363, 0x100),
            rom("82s129.1f", 0x100, 0x7553_6fc8, 0x200),
            rom("82s123.5j", 0x20, 0xc98f_0651, 0x300),
            rom("m1.2c", 0x20, 0x83a3_9201, 0x320),
        ],
    ),
    region(
        "plds",
        0x300,
        &[
            opt("epl10p8.2j", 0x2c, 0x8abc_03bf, 0x0),
            opt("epl12p6.9k", 0x34, 0x9b0b_d6f8, 0x100),
            opt("epl12p6.9j", 0x34, 0xdcae_870d, 0x200),
        ],
    ),
];
/// Legend.
pub static LEGEND: RomSetDesc = RomSetDesc {
    shortname: "legend",
    parent: None,
    bios: None,
    description: "Legend",
    year: "1986",
    manufacturer: "Kyugo / Sega",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LEGEND_REGIONS,
};

static AIRWOLF_REGIONS: &[RomRegionDesc] = &[
    region("maincpu", 0x10000, &[rom("b.2s", 0x8000, 0x8c99_3cce, 0x0)]),
    region("sub", 0x10000, &[rom("a.7s", 0x8000, 0xa3c7_af5c, 0x0)]),
    region("gfx1", 0x1000, &[rom("f.4a", 0x1000, 0x4df4_4ce9, 0x0)]),
    region(
        "gfx2",
        0x6000,
        &[
            rom("09h_14.bin", 0x2000, 0x25e5_7e1f, 0x0),
            rom("10h_13.bin", 0x2000, 0xcf0d_e5e9, 0x2000),
            rom("11h_12.bin", 0x2000, 0x4050_c048, 0x4000),
        ],
    ),
    region(
        "gfx3",
        0x18000,
        &[
            rom("e.6a", 0x8000, 0xe8fb_c7d2, 0x0),
            rom("d.8a", 0x8000, 0xc5d4_156b, 0x8000),
            rom("c.10a", 0x8000, 0xde91_dfb1, 0x10000),
        ],
    ),
    region(
        "proms",
        0x340,
        &[
            rom("01j.bin", 0x100, 0x6a94_b2a3, 0x0),
            rom("01h.bin", 0x100, 0xec09_23d3, 0x100),
            rom("01f.bin", 0x100, 0xade9_7052, 0x200),
            rom("74s288-2.bin", 0x20, 0x190a_55ad, 0x300),
            rom("m1.2c", 0x20, 0x83a3_9201, 0x320),
        ],
    ),
    region(
        "plds",
        0x400,
        &[
            opt("pal16l8a.2j", 0x104, 0, 0x0),
            opt("epl12p6a.9j", 0x34, 0x1980_8f14, 0x200),
            opt("epl12p6a.9k", 0x34, 0xf5ac_ad85, 0x300),
        ],
    ),
];
/// Airwolf.
pub static AIRWOLF: RomSetDesc = RomSetDesc {
    shortname: "airwolf",
    parent: None,
    bios: None,
    description: "Airwolf",
    year: "1987",
    manufacturer: "Kyugo",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AIRWOLF_REGIONS,
};
