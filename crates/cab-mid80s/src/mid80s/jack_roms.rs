//! The ROM sets of Noma's board, from `cinematronics/jack.cpp` (MAME 0.289, BSD-3-Clause, Brad
//! Oliver).

use cab_rom::{Orientation, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::shared::roms::{region, rom, screen};

use super::jack::{DRIVER_ID, RATE};

const ROT90: ScreenSpec = screen(256, 224, RATE, Orientation::Rotate90);

static JACK_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("j8", 0x1000, 0xc8e7_3998, 0x0),
            rom("jgk.j6", 0x1000, 0x36d7_810e, 0x1000),
            rom("jgk.j7", 0x1000, 0xb15f_f3ee, 0x2000),
            rom("jgk.j5", 0x1000, 0x4a63_d242, 0x3000),
            rom("jgk.j3", 0x1000, 0x6055_14a8, 0xc000),
            rom("jgk.j4", 0x1000, 0xbce4_89b7, 0xd000),
            rom("jgk.j2", 0x1000, 0xdb21_bd55, 0xe000),
            rom("jgk.j1", 0x1000, 0x49ff_fe31, 0xf000),
        ],
    ),
    region("audiocpu", 0x2000, &[rom("jgk.j9", 0x1000, 0xc2dc_1e00, 0x0)]),
    region(
        "gfx",
        0x4000,
        &[
            rom("jgk.j12", 0x1000, 0xce72_6df0, 0x0),
            rom("jgk.j13", 0x1000, 0x6aec_2c8d, 0x1000),
            rom("jgk.j11", 0x1000, 0xfd14_c525, 0x2000),
            rom("jgk.j10", 0x1000, 0xeab8_90b2, 0x3000),
        ],
    ),
];
/// Jack the Giantkiller (set 1).
pub static JACK: RomSetDesc = RomSetDesc {
    shortname: "jack",
    parent: None,
    bios: None,
    description: "Jack the Giantkiller (set 1)",
    year: "1982",
    manufacturer: "Hara Industries (Cinematronics license)",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: JACK_REGIONS,
};

static ZZYZZYXX_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("a.2f", 0x1000, 0xa910_2e34, 0x0),
            rom("zzyzzyxx.b", 0x1000, 0xefa9_d4c6, 0x1000),
            rom("zzyzzyxx.c", 0x1000, 0xb0a3_65b1, 0x2000),
            rom("zzyzzyxx.d", 0x1000, 0x5ed6_dd9a, 0x3000),
            rom("zzyzzyxx.e", 0x1000, 0x5966_fdbf, 0xc000),
            rom("f.7e", 0x1000, 0x12f2_4c68, 0xd000),
            rom("g.6e", 0x1000, 0x408f_2326, 0xe000),
            rom("h.4e", 0x1000, 0xf8bb_abe0, 0xf000),
        ],
    ),
    region(
        "audiocpu",
        0x2000,
        &[rom("i.5a", 0x1000, 0xc774_2460, 0x0), rom("j.6a", 0x1000, 0x7216_6ccd, 0x1000)],
    ),
    region(
        "gfx",
        0x4000,
        &[
            rom("n.1c", 0x1000, 0x4f64_538d, 0x0),
            rom("m.1d", 0x1000, 0x217b_1402, 0x1000),
            rom("k.1b", 0x1000, 0xb8b2_b8cc, 0x2000),
            rom("l.1a", 0x1000, 0xab42_1a83, 0x3000),
        ],
    ),
];
/// Zzyzzyxx (set 1).
pub static ZZYZZYXX: RomSetDesc = RomSetDesc {
    shortname: "zzyzzyxx",
    parent: None,
    bios: None,
    description: "Zzyzzyxx (set 1)",
    year: "1982",
    manufacturer: "Cinematronics / Advanced Microcomputer Systems",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ZZYZZYXX_REGIONS,
};

static FREEZE_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("freeze.f2", 0x1000, 0x0a43_1665, 0x0),
            rom("freeze.f3", 0x1000, 0x1189_b8ad, 0x1000),
            rom("freeze.f4", 0x1000, 0x10c4_a5ea, 0x2000),
            rom("freeze.f5", 0x1000, 0x1602_4c53, 0x3000),
            rom("freeze.f7", 0x1000, 0xea0b_0765, 0xc000),
            rom("freeze.e7", 0x1000, 0x1155_c00b, 0xd000),
            rom("freeze.e5", 0x1000, 0x95c1_8d75, 0xe000),
            rom("freeze.e4", 0x1000, 0x7e8f_5afc, 0xf000),
        ],
    ),
    region("audiocpu", 0x2000, &[rom("freeze.a1", 0x1000, 0x7771_f5b9, 0x0)]),
    region(
        "gfx",
        0x4000,
        &[
            rom("freeze.5a", 0x1000, 0x6c8a_98a0, 0x0),
            rom("freeze.3a", 0x1000, 0x6d21_25e4, 0x1000),
            rom("freeze.1a", 0x1000, 0x3a7f_2fa9, 0x2000),
            rom("freeze.2a", 0x1000, 0xdd70_ddd6, 0x3000),
        ],
    ),
];
/// Freeze.
pub static FREEZE: RomSetDesc = RomSetDesc {
    shortname: "freeze",
    parent: None,
    bios: None,
    description: "Freeze",
    year: "1984",
    manufacturer: "Cinematronics",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FREEZE_REGIONS,
};

static TRIPOOL_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("tri73a.bin", 0x1000, 0x9689_3aa7, 0x0),
            rom("tri62a.bin", 0x1000, 0x3299_dc65, 0x2000),
            rom("tri52b.bin", 0x1000, 0x27ef_765e, 0x3000),
            rom("tri33c.bin", 0x1000, 0xd7ef_061d, 0xc000),
            rom("tri45c.bin", 0x1000, 0x51b8_13b1, 0xd000),
            rom("tri25d.bin", 0x1000, 0x8e64_512d, 0xe000),
            rom("tri13d.bin", 0x1000, 0xad26_8e9b, 0xf000),
        ],
    ),
    region("audiocpu", 0x2000, &[rom("trisnd.bin", 0x1000, 0x945c_4b8b, 0x0)]),
    region(
        "gfx",
        0x4000,
        &[
            rom("tri105a.bin", 0x1000, 0x366a_753c, 0x0),
            rom("tri93a.bin", 0x1000, 0x3521_3782, 0x2000),
        ],
    ),
];
/// Tri-Pool: 3-In-One (Casino Tech).
pub static TRIPOOL: RomSetDesc = RomSetDesc {
    shortname: "tripool",
    parent: None,
    bios: None,
    description: "Tri-Pool: 3-In-One (Casino Tech)",
    year: "1981",
    manufacturer: "Noma (Casino Tech license)",
    driver_id: DRIVER_ID,
    screen: ROT90,
    players: 2,
    buttons: 5,
    uses_pointer: false,
    uses_analog: false,
    regions: TRIPOOL_REGIONS,
};
