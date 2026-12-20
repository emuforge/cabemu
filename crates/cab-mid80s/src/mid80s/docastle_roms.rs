//! The ROM sets of the Mr. Do's Castle boards, from `universal/docastle.cpp` (MAME 0.289, BSD-3-Clause,
//! Brad Oliver).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{region, rom, screen};

use super::docastle::{DRIVER_ID, RATE};

const ROT0: ScreenSpec = screen(240, 192, RATE, Orientation::Horizontal);
const ROT270: ScreenSpec = screen(240, 192, RATE, Orientation::Rotate270);

static DOCASTLE_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("01p_a1.bin", 0x2000, 0x17c6_fc24, 0x0),
            rom("01n_a2.bin", 0x2000, 0x1d2f_c7f4, 0x2000),
            rom("01l_a3.bin", 0x2000, 0x71a7_0ba9, 0x4000),
            rom("01k_a4.bin", 0x2000, 0x479a_745e, 0x6000),
        ],
    ),
    region("subcpu", 0x10000, &[rom("07n_a0.bin", 0x4000, 0xf23b_5cdb, 0x0)]),
    region("spritecpu", 0x10000, &[rom("01d.bin", 0x200, 0x2747_ca77, 0x0)]),
    region("gfx1", 0x4000, &[rom("03a_a5.bin", 0x4000, 0x0636_b8f4, 0x0)]),
    region(
        "gfx2",
        0x8000,
        &[
            rom("04m_a6.bin", 0x2000, 0x3bbc_9b26, 0x0),
            rom("04l_a7.bin", 0x2000, 0x3dfa_a9d1, 0x2000),
            rom("04j_a8.bin", 0x2000, 0x9afb_16e9, 0x4000),
            rom("04h_a9.bin", 0x2000, 0xaf24_bce0, 0x6000),
        ],
    ),
    region("proms", 0x200, &[rom("09c.bin", 0x200, 0x066f_52bc, 0x0)]),
];
/// Mr. Do's Castle (set 1).
pub static DOCASTLE: RomSetDesc = RomSetDesc {
    shortname: "docastle",
    parent: None,
    bios: None,
    description: "Mr. Do's Castle (set 1)",
    year: "1983",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DOCASTLE_REGIONS,
};

static DORUNRUN_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("2764.p1", 0x2000, 0x95c8_6f8e, 0x0),
            rom("2764.l1", 0x2000, 0xe9a6_5ba7, 0x4000),
            rom("2764.k1", 0x2000, 0xb119_5d3d, 0x6000),
            rom("2764.n1", 0x2000, 0x6a81_60d1, 0x8000),
        ],
    ),
    region("subcpu", 0x10000, &[rom("27128.p7", 0x4000, 0x8b06_d461, 0x0)]),
    region("spritecpu", 0x10000, &[rom("bprom2.bin", 0x200, 0x2747_ca77, 0x0)]),
    region("gfx1", 0x4000, &[rom("27128.a3", 0x4000, 0x4be9_6dcf, 0x0)]),
    region(
        "gfx2",
        0x8000,
        &[
            rom("2764.m4", 0x2000, 0x4bb2_31a0, 0x0),
            rom("2764.l4", 0x2000, 0x0c08_508a, 0x2000),
            rom("2764.j4", 0x2000, 0x7928_7039, 0x4000),
            rom("2764.h4", 0x2000, 0x523a_a999, 0x6000),
        ],
    ),
    region("proms", 0x100, &[rom("dorunrun.clr", 0x100, 0xd5ba_b5d5, 0x0)]),
];
/// Do! Run Run (set 1).
pub static DORUNRUN: RomSetDesc = RomSetDesc {
    shortname: "dorunrun",
    parent: None,
    bios: None,
    description: "Do! Run Run (set 1)",
    year: "1984",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DORUNRUN_REGIONS,
};

static SPIERO_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("sp1.bin", 0x2000, 0x08d2_3e38, 0x0),
            rom("sp3.bin", 0x2000, 0xfaa0_c18c, 0x4000),
            rom("sp4.bin", 0x2000, 0x639b_4e5d, 0x6000),
            rom("sp2.bin", 0x2000, 0x3a29_ccb0, 0x8000),
        ],
    ),
    region("subcpu", 0x10000, &[rom("27128.p7", 0x4000, 0x8b06_d461, 0x0)]),
    region("spritecpu", 0x10000, &[rom("bprom2.bin", 0x200, 0x2747_ca77, 0x0)]),
    region("gfx1", 0x4000, &[rom("sp5.bin", 0x4000, 0x1b70_4bb0, 0x0)]),
    region(
        "gfx2",
        0x8000,
        &[
            rom("sp6.bin", 0x2000, 0x00f8_93a7, 0x0),
            rom("sp7.bin", 0x2000, 0x173e_5c6a, 0x2000),
            rom("sp8.bin", 0x2000, 0x2e66_525a, 0x4000),
            rom("sp9.bin", 0x2000, 0x9c57_1525, 0x6000),
        ],
    ),
    region("proms", 0x200, &[rom("bprom1.bin", 0x200, 0xfc1b_66ff, 0x0)]),
];
/// Super Pierrot (Japan).
pub static SPIERO: RomSetDesc = RomSetDesc {
    shortname: "spiero",
    parent: Some("dorunrun"),
    bios: None,
    description: "Super Pierrot (Japan)",
    year: "1987",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPIERO_REGIONS,
};

static DOWILD_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("w1", 0x2000, 0x097d_e78b, 0x0),
            rom("w3", 0x2000, 0xfc6a_1cbb, 0x4000),
            rom("w4", 0x2000, 0x8aac_1d30, 0x6000),
            rom("w2", 0x2000, 0x0914_ab69, 0x8000),
        ],
    ),
    region("subcpu", 0x10000, &[rom("w10", 0x4000, 0xd1f3_7fba, 0x0)]),
    region("spritecpu", 0x10000, &[rom("8300b-2", 0x200, 0x2747_ca77, 0x0)]),
    region("gfx1", 0x4000, &[rom("w5", 0x4000, 0xb294_b151, 0x0)]),
    region(
        "gfx2",
        0x8000,
        &[
            rom("w6", 0x2000, 0x57e0_208b, 0x0),
            rom("w7", 0x2000, 0x5001_a6f7, 0x2000),
            rom("w8", 0x2000, 0xec50_3251, 0x4000),
            rom("w9", 0x2000, 0xaf7b_d7eb, 0x6000),
        ],
    ),
    region("proms", 0x100, &[rom("dowild.clr", 0x100, 0xa703_dea5, 0x0)]),
];
/// Mr. Do's Wild Ride.
pub static DOWILD: RomSetDesc = RomSetDesc {
    shortname: "dowild",
    parent: None,
    bios: None,
    description: "Mr. Do's Wild Ride",
    year: "1984",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DOWILD_REGIONS,
};

static JJACK_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("j1.bin", 0x2000, 0x87f2_9bd2, 0x0),
            rom("j3.bin", 0x2000, 0x35b0_517e, 0x4000),
            rom("j4.bin", 0x2000, 0x35bb_316a, 0x6000),
            rom("j2.bin", 0x2000, 0xdec5_2e80, 0x8000),
        ],
    ),
    region("subcpu", 0x10000, &[rom("j0.bin", 0x4000, 0xab04_2f04, 0x0)]),
    region("spritecpu", 0x10000, &[rom("bprom2.bin", 0x200, 0x2747_ca77, 0x0)]),
    region("gfx1", 0x4000, &[rom("j5.bin", 0x4000, 0x7503_8ff9, 0x0)]),
    region(
        "gfx2",
        0x8000,
        &[
            rom("j6.bin", 0x2000, 0x5937_bd7b, 0x0),
            rom("j7.bin", 0x2000, 0xcf8a_e8e7, 0x2000),
            rom("j8.bin", 0x2000, 0x84f6_fc8c, 0x4000),
            rom("j9.bin", 0x2000, 0x3f9b_b09f, 0x6000),
        ],
    ),
    region("proms", 0x200, &[rom("bprom1.bin", 0x200, 0x2f09_55f2, 0x0)]),
];
/// Jumping Jack.
pub static JJACK: RomSetDesc = RomSetDesc {
    shortname: "jjack",
    parent: None,
    bios: None,
    description: "Jumping Jack",
    year: "1984",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JJACK_REGIONS,
};

static KICKRIDR_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("k1", 0x2000, 0xdfdd_1ab4, 0x0),
            rom("k3", 0x2000, 0x4122_44da, 0x4000),
            rom("k4", 0x2000, 0xa67d_d2ec, 0x6000),
            rom("k2", 0x2000, 0xe193_fb5c, 0x8000),
        ],
    ),
    region("subcpu", 0x10000, &[rom("k10", 0x4000, 0x6843_dbc0, 0x0)]),
    region("spritecpu", 0x10000, &[rom("8300b-2", 0x200, 0x2747_ca77, 0x0)]),
    region("gfx1", 0x4000, &[rom("k5", 0x4000, 0x3f7d_7e49, 0x0)]),
    region(
        "gfx2",
        0x8000,
        &[
            rom("k6", 0x2000, 0x9425_2ed3, 0x0),
            rom("k7", 0x2000, 0x7ef2_420e, 0x2000),
            rom("k8", 0x2000, 0x29be_d201, 0x4000),
            rom("k9", 0x2000, 0x8475_84d3, 0x6000),
        ],
    ),
    region("proms", 0x100, &[rom("kickridr.clr", 0x100, 0x73ec_281c, 0x0)]),
];
/// Kick Rider.
pub static KICKRIDR: RomSetDesc = RomSetDesc {
    shortname: "kickridr",
    parent: None,
    bios: None,
    description: "Kick Rider",
    year: "1984",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KICKRIDR_REGIONS,
};

static IDSOCCER_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("id01", 0x2000, 0xf1c3_bf09, 0x0),
            rom("id02", 0x2000, 0x184e_6af0, 0x2000),
            rom("id03", 0x2000, 0x2252_4661, 0x6000),
            rom("id04", 0x2000, 0xe8cd_95fd, 0x8000),
        ],
    ),
    region("subcpu", 0x10000, &[rom("id10", 0x4000, 0x6c8b_2037, 0x0)]),
    region("spritecpu", 0x10000, &[rom("id_8p", 0x200, 0x2747_ca77, 0x0)]),
    region("gfx1", 0x8000, &[rom("id05", 0x4000, 0xa57c_7a11, 0x0)]),
    region(
        "gfx2",
        0x20000,
        &[
            rom("id06", 0x8000, 0xb42a_6f4a, 0x0),
            rom("id07", 0x8000, 0xfa2b_1c77, 0x8000),
            rom("id08", 0x8000, 0x5e97_eab9, 0x10000),
            rom("id09", 0x8000, 0xa2a6_9223, 0x18000),
        ],
    ),
    region(
        "adpcm",
        0x10000,
        &[
            rom("is1", 0x4000, 0x9eb7_6196, 0x0),
            rom("is3", 0x4000, 0x27be_bba3, 0x8000),
            rom("is4", 0x4000, 0xdd5f_faa2, 0xc000),
        ],
    ),
    region("proms", 0x200, &[rom("id_3d.clr", 0x200, 0xa433_ff62, 0x0)]),
];
/// Indoor Soccer (set 1).
pub static IDSOCCER: RomSetDesc = RomSetDesc {
    shortname: "idsoccer",
    parent: None,
    bios: None,
    description: "Indoor Soccer (set 1)",
    year: "1985",
    manufacturer: "Universal",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: IDSOCCER_REGIONS,
};
