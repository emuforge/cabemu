//! The ROM sets of Nihon System's boards, from `misc/freekick.cpp` (MAME 0.289, BSD-3-Clause, Tomasz
//! Slanina and David Haywood).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{region, rom, screen};

use super::freekick::{DRIVER_ID, OMEGA_RATE, RATE};

const ROT0: ScreenSpec = screen(256, 224, RATE, Orientation::Horizontal);
const OMEGA_SCREEN: ScreenSpec = screen(256, 224, OMEGA_RATE, Orientation::Rotate270);
const ROT270: ScreenSpec = screen(256, 224, RATE, Orientation::Rotate270);

static FREEKICK_REGIONS: &[RomRegionDesc] = &[
    region("maincpu", 0xd000, &[rom("ns6201-a_1987.10_free_kick.cpu", 0xd000, 0x6d17_2850, 0x0)]),
    region("sound_data", 0x8000, &[rom("11.1e", 0x8000, 0xa603_0ba9, 0x0)]),
    region(
        "tiles",
        0xc000,
        &[
            rom("12.1h", 0x4000, 0xfb82_e486, 0x0),
            rom("13.1j", 0x4000, 0x3ad7_8ee2, 0x4000),
            rom("14.1l", 0x4000, 0x0185_695f, 0x8000),
        ],
    ),
    region(
        "sprites",
        0xc000,
        &[
            rom("15.1m", 0x4000, 0x0fa7_c13c, 0x0),
            rom("16.1p", 0x4000, 0x2b99_6e89, 0x4000),
            rom("17.1r", 0x4000, 0xe789_4def, 0x8000),
        ],
    ),
    region(
        "proms",
        0x600,
        &[
            rom("24s10n.8j", 0x100, 0x53a6_bc21, 0x0),
            rom("24s10n.7j", 0x100, 0x38dd_97d8, 0x100),
            rom("24s10n.8k", 0x100, 0x18e6_6087, 0x200),
            rom("24s10n.7k", 0x100, 0xbc21_797a, 0x300),
            rom("24s10n.8h", 0x100, 0x8aac_5fd0, 0x400),
            rom("24s10n.7h", 0x100, 0xa507_f941, 0x500),
        ],
    ),
];
/// Free Kick (NS6201-A 1987.10).
pub static FREEKICK: RomSetDesc = RomSetDesc {
    shortname: "freekick",
    parent: None,
    bios: None,
    description: "Free Kick (NS6201-A 1987.10)",
    year: "1987",
    manufacturer: "Nihon System (Merit license)",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: FREEKICK_REGIONS,
};

static GIGAS_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[rom("8.8n", 0x4000, 0x34ea_8262, 0x0), rom("7.8r", 0x8000, 0x4365_3909, 0x4000)],
    ),
    region("maincpu:key", 0x2000, &[rom("317-5002.key", 0x2000, 0x86a7_e5f6, 0x0)]),
    region(
        "tiles",
        0xc000,
        &[
            rom("4.3k", 0x4000, 0x8ed7_8981, 0x0),
            rom("5.3h", 0x4000, 0x0645_ec2d, 0x4000),
            rom("6.3g", 0x4000, 0x99e9_cb27, 0x8000),
        ],
    ),
    region(
        "sprites",
        0xc000,
        &[
            rom("1.3p", 0x4000, 0xd78f_ae6e, 0x0),
            rom("3.3l", 0x4000, 0x37df_4a4c, 0x4000),
            rom("2.3n", 0x4000, 0x3a46_e354, 0x8000),
        ],
    ),
    region(
        "proms",
        0x600,
        &[
            rom("tbp24s10n.3a", 0x100, 0xa784_e71f, 0x0),
            rom("tbp24s10n.4d", 0x100, 0x376d_f30c, 0x100),
            rom("tbp24s10n.4a", 0x100, 0x4edf_f5bd, 0x200),
            rom("tbp24s10n.3d", 0x100, 0xfe20_1a4e, 0x300),
            rom("tbp24s10n.3b", 0x100, 0x5796_cc4a, 0x400),
            rom("tbp24s10n.3c", 0x100, 0x28b5_ee4c, 0x500),
        ],
    ),
];
/// Gigas (MC-8123, 317-5002).
pub static GIGAS: RomSetDesc = RomSetDesc {
    shortname: "gigas",
    parent: None,
    bios: None,
    description: "Gigas (MC-8123, 317-5002)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: GIGAS_REGIONS,
};

static GIGASM2_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[rom("18.8n", 0x4000, 0x32e8_3d80, 0x0), rom("17.8r", 0x8000, 0x460d_add2, 0x4000)],
    ),
    region("maincpu:key", 0x2000, &[rom("317-5002.key", 0x2000, 0x86a7_e5f6, 0x0)]),
    region(
        "tiles",
        0xc000,
        &[
            rom("14.3k", 0x4000, 0x20b3_405f, 0x0),
            rom("15.3h", 0x4000, 0xd04e_cfa8, 0x4000),
            rom("16.3g", 0x4000, 0x3377_6801, 0x8000),
        ],
    ),
    region(
        "sprites",
        0xc000,
        &[
            rom("11.3p", 0x4000, 0xf64c_bd1e, 0x0),
            rom("13.3l", 0x4000, 0xc228_df19, 0x4000),
            rom("12.3n", 0x4000, 0xa6ad_9ce2, 0x8000),
        ],
    ),
    region(
        "proms",
        0x600,
        &[
            rom("tbp24s10n.3a", 0x100, 0xa784_e71f, 0x0),
            rom("tbp24s10n.4d", 0x100, 0x376d_f30c, 0x100),
            rom("tbp24s10n.4a", 0x100, 0x4edf_f5bd, 0x200),
            rom("tbp24s10n.3d", 0x100, 0xfe20_1a4e, 0x300),
            rom("tbp24s10n.3b", 0x100, 0x5796_cc4a, 0x400),
            rom("tbp24s10n.3c", 0x100, 0x28b5_ee4c, 0x500),
        ],
    ),
];
/// Gigas Mark II (MC-8123, 317-5002).
pub static GIGASM2: RomSetDesc = RomSetDesc {
    shortname: "gigasm2",
    parent: None,
    bios: None,
    description: "Gigas Mark II (MC-8123, 317-5002)",
    year: "1986",
    manufacturer: "Sega",
    driver_id: DRIVER_ID,
    screen: ROT270,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: GIGASM2_REGIONS,
};

static PBILLRD_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("pb.18", 0x4000, 0x9e62_75ac, 0x0),
            rom("pb.7", 0x8000, 0xdd43_8431, 0x4000),
            rom("pb.9", 0x4000, 0x089c_e80a, 0xc000),
        ],
    ),
    region(
        "tiles",
        0xc000,
        &[
            rom("pb.4", 0x4000, 0x2f4d_4dd3, 0x0),
            rom("pb.5", 0x4000, 0x9dfc_cbd3, 0x4000),
            rom("pb.6", 0x4000, 0xb5c3_f6f6, 0x8000),
        ],
    ),
    region(
        "sprites",
        0x6000,
        &[
            rom("10619.3r", 0x2000, 0x3296_b9d9, 0x0),
            rom("10621.3m", 0x2000, 0x3dca_8e4b, 0x2000),
            rom("10620.3n", 0x2000, 0xee76_b079, 0x4000),
        ],
    ),
    region(
        "proms",
        0x600,
        &[
            rom("82s129.3a", 0x100, 0x4480_2169, 0x0),
            rom("82s129.4d", 0x100, 0x69ca_07cc, 0x100),
            rom("82s129.4a", 0x100, 0x145f_950a, 0x200),
            rom("82s129.3d", 0x100, 0x43d2_4e17, 0x300),
            rom("82s129.3b", 0x100, 0x7fdc_872c, 0x400),
            rom("82s129.3c", 0x100, 0xcc16_57e5, 0x500),
        ],
    ),
];
/// Perfect Billiard.
pub static PBILLRD: RomSetDesc = RomSetDesc {
    shortname: "pbillrd",
    parent: None,
    bios: None,
    description: "Perfect Billiard",
    year: "1987",
    manufacturer: "Nihon System (United Artists license)",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: PBILLRD_REGIONS,
};

static COUNTRUNB_REGIONS: &[RomRegionDesc] = &[
    region("maincpu", 0x10000, &[rom("rom_cpu.bin", 0x10000, 0xf656_39ae, 0x0)]),
    region("sound_data", 0x8000, &[rom("c-run.e1", 0x8000, 0x2c3b_6f8f, 0x0)]),
    region(
        "tiles",
        0xc000,
        &[
            rom("c-run.h1", 0x4000, 0x3385_b7b5, 0x0),
            rom("c-run.j1", 0x4000, 0x58dc_148d, 0x4000),
            rom("c-run.l1", 0x4000, 0x3201_f1e9, 0x8000),
        ],
    ),
    region(
        "sprites",
        0xc000,
        &[
            rom("c-run.m1", 0x4000, 0x1efa_b3b4, 0x0),
            rom("c-run.p1", 0x4000, 0xd0bf_8d42, 0x4000),
            rom("c-run.r1", 0x4000, 0x4bb4_a3e3, 0x8000),
        ],
    ),
    region(
        "proms",
        0x600,
        &[
            rom("24s10n.8j", 0x100, 0x63c1_14ad, 0x0),
            rom("24s10n.7j", 0x100, 0xd16f_95cc, 0x100),
            rom("24s10n.8k", 0x100, 0x217d_b2c1, 0x200),
            rom("24s10n.7k", 0x100, 0x8d98_3949, 0x300),
            rom("24s10n.8h", 0x100, 0x33e8_7550, 0x400),
            rom("24s10n.7h", 0x100, 0xc77d_0077, 0x500),
        ],
    ),
];
/// Counter Run (bootleg set 1).
pub static COUNTRUNB: RomSetDesc = RomSetDesc {
    shortname: "countrunb",
    parent: None,
    bios: None,
    description: "Counter Run (bootleg set 1)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: ROT0,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: COUNTRUNB_REGIONS,
};

static OMEGA_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0xc000,
        &[rom("17.m10", 0x4000, 0xc7de_0993, 0x0), rom("8.n10", 0x8000, 0x9bb6_1910, 0x4000)],
    ),
    region("maincpu:key", 0x2000, &[rom("omega.key", 0x2000, 0x0a63_943f, 0x0)]),
    region(
        "tiles",
        0xc000,
        &[
            rom("4.f10", 0x4000, 0xbf78_0a8e, 0x0),
            rom("5.h10", 0x4000, 0xb491_647f, 0x4000),
            rom("6.j10", 0x4000, 0x65be_ba5b, 0x8000),
        ],
    ),
    region(
        "sprites",
        0xc000,
        &[
            rom("3.d10", 0x4000, 0xc678_b202, 0x0),
            rom("1.a10", 0x4000, 0xe0ae_ada9, 0x4000),
            rom("2.c10", 0x4000, 0xdbc0_a47f, 0x8000),
        ],
    ),
    region(
        "proms",
        0x600,
        &[
            rom("tbp24s10n.3f", 0x100, 0x75ec_7472, 0x0),
            rom("tbp24s10n.4f", 0x100, 0x5113_a114, 0x100),
            rom("tbp24s10n.3g", 0x100, 0xb6b5_d4a0, 0x200),
            rom("tbp24s10n.4g", 0x100, 0x931b_c299, 0x300),
            rom("tbp24s10n.3e", 0x100, 0x899e_089d, 0x400),
            rom("tbp24s10n.4e", 0x100, 0x2832_1dd8, 0x500),
        ],
    ),
];
/// Omega.
pub static OMEGA: RomSetDesc = RomSetDesc {
    shortname: "omega",
    parent: None,
    bios: None,
    description: "Omega",
    year: "1986",
    manufacturer: "Nihon System",
    driver_id: DRIVER_ID,
    screen: OMEGA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: OMEGA_REGIONS,
};
