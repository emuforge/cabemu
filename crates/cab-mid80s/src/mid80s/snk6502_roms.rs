//! The ROM sets of SNK's 6502 boards, from `snk/snk6502.cpp` (MAME 0.289, BSD-3-Clause, Nicola
//! Salmoria and Dan Boris).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{region, region_ff, rom, screen};

use super::snk6502::{DRIVER_ID, RATE};

const ROT90: ScreenSpec = screen(256, 224, RATE, Orientation::Rotate90);

static VANGUARD_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("sk4_ic07.bin", 0x1000, 0x6a29_e354, 0x4000),
            rom("sk4_ic08.bin", 0x1000, 0x302b_ba54, 0x5000),
            rom("sk4_ic09.bin", 0x1000, 0x4247_55f6, 0x6000),
            rom("sk4_ic10.bin", 0x1000, 0x5460_3274, 0x7000),
            rom("sk4_ic13.bin", 0x1000, 0xfde1_57d0, 0x8000),
            rom("sk4_ic13.bin", 0x1000, 0xfde1_57d0, 0xf000),
            rom("sk4_ic14.bin", 0x1000, 0x0d5b_47d0, 0x9000),
            rom("sk4_ic15.bin", 0x1000, 0x8549_b8f8, 0xa000),
            rom("sk4_ic16.bin", 0x1000, 0x062e_0be2, 0xb000),
        ],
    ),
    region(
        "gfx1",
        0x1000,
        &[
            rom("sk5_ic50.bin", 0x800, 0xe7d4_315b, 0x0),
            rom("sk5_ic51.bin", 0x800, 0x96e8_7858, 0x800),
        ],
    ),
    region(
        "proms",
        0x40,
        &[rom("sk5_ic7.bin", 0x20, 0xad78_2a73, 0x0), rom("sk5_ic6.bin", 0x20, 0x7dc9_d450, 0x20)],
    ),
    region(
        "snk6502",
        0x1000,
        &[
            rom("sk4_ic51.bin", 0x800, 0xd2a6_4006, 0x0),
            rom("sk4_ic52.bin", 0x800, 0xcc4a_0b6f, 0x800),
        ],
    ),
    region(
        "speech",
        0x5800,
        &[
            rom("sk6_ic07.bin", 0x800, 0x2b7c_bae9, 0x4000),
            rom("sk6_ic08.bin", 0x800, 0x3b7e_9d7c, 0x4800),
            rom("sk6_ic11.bin", 0x800, 0xc36d_f041, 0x5000),
        ],
    ),
];
/// Vanguard (SNK, set 1).
pub static VANGUARD: RomSetDesc = RomSetDesc {
    shortname: "vanguard",
    parent: None,
    bios: None,
    description: "Vanguard (SNK, set 1)",
    year: "1981",
    manufacturer: "SNK",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: VANGUARD_REGIONS,
};

static NIBBLER_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("g-0960-52.ic12", 0x1000, 0x6dfa_1be5, 0x3000),
            rom("g-0960-48.ic7", 0x1000, 0x808e_1a03, 0x4000),
            rom("g-0960-49.ic8", 0x1000, 0x1571_d4a2, 0x5000),
            rom("g-0960-50.ic9", 0x1000, 0xa599_df10, 0x6000),
            rom("g-0960-51.ic10", 0x1000, 0xa6b5_abe5, 0x7000),
            rom("g-0960-53.ic14", 0x1000, 0x9f53_7185, 0x8000),
            rom("g-0960-53.ic14", 0x1000, 0x9f53_7185, 0xf000),
            rom("g-0960-54.ic15", 0x1000, 0x7205_fb8d, 0x9000),
            rom("g-0960-55.ic16", 0x1000, 0x4bb3_9815, 0xa000),
            rom("g-0960-56.ic17", 0x1000, 0xed68_0f19, 0xb000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[
            rom("g-0960-57.ic50", 0x1000, 0x01d4_d0c2, 0x0),
            rom("g-0960-58.ic51", 0x1000, 0xfeff_7faf, 0x1000),
        ],
    ),
    region(
        "proms",
        0x40,
        &[
            rom("g-0708-05.ic7", 0x20, 0xa570_9ff3, 0x0),
            rom("g-0708-04.ic6", 0x20, 0xdacd_592d, 0x20),
        ],
    ),
    region_ff(
        "snk6502",
        0x1800,
        &[
            rom("g-0959-44.ic52", 0x800, 0x87d6_7dee, 0x800),
            rom("g-0959-45.ic53", 0x800, 0x3318_9917, 0x1000),
        ],
    ),
];
/// Nibbler (rev 9, set 1).
pub static NIBBLER: RomSetDesc = RomSetDesc {
    shortname: "nibbler",
    parent: None,
    bios: None,
    description: "Nibbler (rev 9, set 1)",
    year: "1982",
    manufacturer: "Rock-Ola",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: NIBBLER_REGIONS,
};

static FANTASYU_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("ic12.cpu", 0x1000, 0x22cb_2249, 0x3000),
            rom("ic07.cpu", 0x1000, 0x0e28_80b6, 0x4000),
            rom("ic08.cpu", 0x1000, 0x4c33_1317, 0x5000),
            rom("ic09.cpu", 0x1000, 0x6ac1_dbfc, 0x6000),
            rom("ic10.cpu", 0x1000, 0xc796_a406, 0x7000),
            rom("ic14.cpu", 0x1000, 0x6f1f_0698, 0x8000),
            rom("ic14.cpu", 0x1000, 0x6f1f_0698, 0xf000),
            rom("ic15.cpu", 0x1000, 0x5534_d57e, 0x9000),
            rom("ic16.cpu", 0x1000, 0x6c2a_eb6e, 0xa000),
            rom("ic17.cpu", 0x1000, 0xf6aa_5de1, 0xb000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[
            rom("fs10ic50.bin", 0x1000, 0x86a8_01c3, 0x0),
            rom("fs11ic51.bin", 0x1000, 0x9dff_f71c, 0x1000),
        ],
    ),
    region(
        "proms",
        0x40,
        &[rom("fantasy.ic7", 0x20, 0x361a_5e99, 0x0), rom("fantasy.ic6", 0x20, 0x33d9_74f7, 0x20)],
    ),
    region(
        "snk6502",
        0x1800,
        &[
            rom("fs_b_51.bin", 0x800, 0x4809_4ec5, 0x0),
            rom("fs_a_52.bin", 0x800, 0x1d03_16e8, 0x800),
            rom("fs_c_53.bin", 0x800, 0x49fd_4ae8, 0x1000),
        ],
    ),
    region(
        "speech",
        0x5800,
        &[
            rom("fs_d_7.bin", 0x800, 0xa7ef_4cc6, 0x4000),
            rom("fs_e_8.bin", 0x800, 0x19b8_fb3e, 0x4800),
            rom("fs_f_11.bin", 0x800, 0x3a35_2e1f, 0x5000),
        ],
    ),
];
/// Fantasy (US).
pub static FANTASYU: RomSetDesc = RomSetDesc {
    shortname: "fantasyu",
    parent: None,
    bios: None,
    description: "Fantasy (US)",
    year: "1981",
    manufacturer: "SNK (Rock-Ola license)",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FANTASYU_REGIONS,
};

static PBALLOON_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("sk7_ic12.bin", 0x1000, 0xdfe2_ae05, 0x3000),
            rom("sk7_ic07.bin", 0x1000, 0x736e_67df, 0x4000),
            rom("sk7_ic08.bin", 0x1000, 0x7a20_32b2, 0x5000),
            rom("sk7_ic09.bin", 0x1000, 0x2d63_cf3a, 0x6000),
            rom("sk7_ic10.bin", 0x1000, 0x7b88_cbd4, 0x7000),
            rom("sk7_ic14.bin", 0x1000, 0x6a88_17a5, 0x8000),
            rom("sk7_ic14.bin", 0x1000, 0x6a88_17a5, 0xf000),
            rom("sk7_ic15.bin", 0x1000, 0x1f78_d814, 0x9000),
        ],
    ),
    region(
        "gfx1",
        0x2000,
        &[
            rom("sk8_ic50.bin", 0x1000, 0x560d_f07f, 0x0),
            rom("sk8_ic51.bin", 0x1000, 0xd415_de51, 0x1000),
        ],
    ),
    region(
        "proms",
        0x40,
        &[rom("sk8_ic7.bin", 0x20, 0xef6c_82a0, 0x0), rom("sk8_ic6.bin", 0x20, 0xeabc_6a00, 0x20)],
    ),
    region(
        "snk6502",
        0x1800,
        &[
            rom("sk7_ic51.bin", 0x800, 0x0345_f8b7, 0x0),
            rom("sk7_ic52.bin", 0x800, 0x5d6d_68ea, 0x800),
            rom("sk7_ic53.bin", 0x800, 0xa4c5_05cd, 0x1000),
        ],
    ),
];
/// Pioneer Balloon.
pub static PBALLOON: RomSetDesc = RomSetDesc {
    shortname: "pballoon",
    parent: None,
    bios: None,
    description: "Pioneer Balloon",
    year: "1982",
    manufacturer: "SNK",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: PBALLOON_REGIONS,
};

static SASUKE_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("sc1", 0x800, 0x34cb_be03, 0x4000),
            rom("sc2", 0x800, 0x38cc_14f0, 0x4800),
            rom("sc3", 0x800, 0x54c4_1285, 0x5000),
            rom("sc4", 0x800, 0x23ed_afcf, 0x5800),
            rom("sc5", 0x800, 0xca41_0e4f, 0x6000),
            rom("sc6", 0x800, 0x8040_6afb, 0x6800),
            rom("sc7", 0x800, 0x04d0_f104, 0x7000),
            rom("sc8", 0x800, 0x0219_104b, 0x7800),
            rom("sc8", 0x800, 0x0219_104b, 0xf800),
            rom("sc9", 0x800, 0xd6ff_889a, 0x8000),
            rom("sc10", 0x800, 0x19df_6b9a, 0x8800),
        ],
    ),
    region(
        "gfx1",
        0x1000,
        &[rom("mcs_c", 0x800, 0xaff9_743d, 0x0), rom("mcs_d", 0x800, 0x9c80_5120, 0x800)],
    ),
    region("proms", 0x20, &[rom("sasuke.clr", 0x20, 0xb70f_34c1, 0x0)]),
    region("snk6502", 0x1000, &[rom("sc11", 0x800, 0x24a0_e121, 0x0)]),
];
/// Sasuke vs. Commander (set 1).
pub static SASUKE: RomSetDesc = RomSetDesc {
    shortname: "sasuke",
    parent: None,
    bios: None,
    description: "Sasuke vs. Commander (set 1)",
    year: "1980",
    manufacturer: "SNK",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SASUKE_REGIONS,
};

static SATANSAT_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("ss1", 0x800, 0x549d_d13a, 0x4000),
            rom("ss2", 0x800, 0x0497_2fa8, 0x4800),
            rom("ss3", 0x800, 0x9caf_9057, 0x5000),
            rom("ss4", 0x800, 0xe1bd_cfe1, 0x5800),
            rom("ss5", 0x800, 0xd454_de19, 0x6000),
            rom("ss6", 0x800, 0x7fbd_5d30, 0x6800),
            rom("zarz128.15", 0x800, 0x93ea_2df9, 0x7000),
            rom("zarz129.16", 0x800, 0xe67e_c873, 0x7800),
            rom("zarz129.16", 0x800, 0xe67e_c873, 0xf800),
            rom("zarz130.22", 0x800, 0x22c4_4650, 0x8000),
            rom("ss10", 0x800, 0x8f1b_313a, 0x8800),
            rom("ss11", 0x800, 0xe74f_98e0, 0x9000),
        ],
    ),
    region(
        "gfx1",
        0x1000,
        &[rom("zarz135.73", 0x800, 0xe837_c62b, 0x0), rom("zarz136.75", 0x800, 0x83f6_1623, 0x800)],
    ),
    region("proms", 0x20, &[rom("zarz138.03", 0x20, 0x5dd6_933a, 0x0)]),
    region(
        "snk6502",
        0x1000,
        &[rom("ss12", 0x800, 0xdee0_1f24, 0x0), rom("zarz134.54", 0x800, 0x5809_34d2, 0x800)],
    ),
];
/// Satan of Saturn (set 1).
pub static SATANSAT: RomSetDesc = RomSetDesc {
    shortname: "satansat",
    parent: None,
    bios: None,
    description: "Satan of Saturn (set 1)",
    year: "1981",
    manufacturer: "SNK",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SATANSAT_REGIONS,
};
