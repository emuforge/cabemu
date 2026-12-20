//! Mr. Do!'s ROM sets, from `universal/mrdo.cpp` (MAME 0.289, BSD-3-Clause, Nicola Salmoria).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{opt, region, rom, screen};

use super::mrdo::{DRIVER_ID, RATE};

const ROT270: ScreenSpec = screen(240, 192, RATE, Orientation::Rotate270);

static MRDO_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("a4-01.bin", 0x2000, 0x03dc_fba2, 0x0),
            rom("c4-02.bin", 0x2000, 0x0ecd_d39c, 0x2000),
            rom("e4-03.bin", 0x2000, 0x358f_5dc2, 0x4000),
            rom("f4-04.bin", 0x2000, 0xf419_0cfc, 0x6000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[
            rom("s8-09.bin", 0x1000, 0xaa80_c5b6, 0x0),
            rom("u8-10.bin", 0x1000, 0xd20e_c85b, 0x1000),
        ],
    ),
    region(
        "gfx2",
        0x2000,
        &[
            rom("r8-08.bin", 0x1000, 0xdbdc_9ffa, 0x0),
            rom("n8-07.bin", 0x1000, 0x4b99_73db, 0x1000),
        ],
    ),
    region(
        "gfx3",
        0x2000,
        &[
            rom("h5-05.bin", 0x1000, 0xe121_8cc5, 0x0),
            rom("k5-06.bin", 0x1000, 0xb1f6_8b04, 0x1000),
        ],
    ),
    region(
        "proms",
        0x80,
        &[
            rom("u02--2.bin", 0x20, 0x238a_65d7, 0x0),
            rom("t02--3.bin", 0x20, 0xae26_3dc0, 0x20),
            rom("f10--1.bin", 0x20, 0x16ee_4ca2, 0x40),
            rom("j10--4.bin", 0x20, 0xff7f_e284, 0x60),
        ],
    ),
    region("pal16r6", 0x200, &[opt("u001_pal16r6cn.j2", 0x104, 0x84db_e498, 0x0)]),
];
/// Mr. Do!.
pub static MRDO: RomSetDesc = RomSetDesc {
    shortname: "mrdo",
    parent: None,
    bios: None,
    description: "Mr. Do!",
    year: "1982",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MRDO_REGIONS,
};

static MRDOT_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("d1", 0x2000, 0x3dcd_9359, 0x0),
            rom("d2", 0x2000, 0x7100_58d8, 0x2000),
            rom("d3", 0x2000, 0x467d_12d8, 0x4000),
            rom("d4", 0x2000, 0xfce9_afeb, 0x6000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("d9", 0x1000, 0xde4c_fe66, 0x0), rom("d10", 0x1000, 0xa6c2_f38b, 0x1000)],
    ),
    region(
        "gfx2",
        0x2000,
        &[
            rom("r8-08.bin", 0x1000, 0xdbdc_9ffa, 0x0),
            rom("n8-07.bin", 0x1000, 0x4b99_73db, 0x1000),
        ],
    ),
    region(
        "gfx3",
        0x2000,
        &[
            rom("h5-05.bin", 0x1000, 0xe121_8cc5, 0x0),
            rom("k5-06.bin", 0x1000, 0xb1f6_8b04, 0x1000),
        ],
    ),
    region(
        "proms",
        0x80,
        &[
            rom("u02--2.bin", 0x20, 0x238a_65d7, 0x0),
            rom("t02--3.bin", 0x20, 0xae26_3dc0, 0x20),
            rom("f10--1.bin", 0x20, 0x16ee_4ca2, 0x40),
            rom("j10--4.bin", 0x20, 0xff7f_e284, 0x60),
        ],
    ),
    region("pal16r6", 0x200, &[opt("j2-u001.bin", 0x117, 0xbadf_5876, 0x0)]),
];
/// Mr. Do! (Taito).
pub static MRDOT: RomSetDesc = RomSetDesc {
    shortname: "mrdot",
    parent: Some("mrdo"),
    bios: None,
    description: "Mr. Do! (Taito)",
    year: "1982",
    manufacturer: "Universal (Taito license)",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MRDOT_REGIONS,
};

static MRDOFIX_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("d1", 0x2000, 0x3dcd_9359, 0x0),
            rom("d2", 0x2000, 0x7100_58d8, 0x2000),
            rom("dofix.d3", 0x2000, 0x3a7d_039b, 0x4000),
            rom("dofix.d4", 0x2000, 0x32db_845f, 0x6000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[rom("d9", 0x1000, 0xde4c_fe66, 0x0), rom("d10", 0x1000, 0xa6c2_f38b, 0x1000)],
    ),
    region(
        "gfx2",
        0x2000,
        &[
            rom("r8-08.bin", 0x1000, 0xdbdc_9ffa, 0x0),
            rom("n8-07.bin", 0x1000, 0x4b99_73db, 0x1000),
        ],
    ),
    region(
        "gfx3",
        0x2000,
        &[
            rom("h5-05.bin", 0x1000, 0xe121_8cc5, 0x0),
            rom("k5-06.bin", 0x1000, 0xb1f6_8b04, 0x1000),
        ],
    ),
    region(
        "proms",
        0x80,
        &[
            rom("u02--2.bin", 0x20, 0x238a_65d7, 0x0),
            rom("t02--3.bin", 0x20, 0xae26_3dc0, 0x20),
            rom("f10--1.bin", 0x20, 0x16ee_4ca2, 0x40),
            rom("j10--4.bin", 0x20, 0xff7f_e284, 0x60),
        ],
    ),
    region("pal16r6", 0x200, &[opt("j2-u001.bin", 0x117, 0xbadf_5876, 0x0)]),
];
/// Mr. Do! (bugfixed).
pub static MRDOFIX: RomSetDesc = RomSetDesc {
    shortname: "mrdofix",
    parent: Some("mrdo"),
    bios: None,
    description: "Mr. Do! (bugfixed)",
    year: "1982",
    manufacturer: "Universal (Taito license)",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MRDOFIX_REGIONS,
};
