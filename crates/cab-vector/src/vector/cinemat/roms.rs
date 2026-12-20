//! The sets of the Cinematronics boards, from MAME 0.289's
//! `src/mame/cinematronics/cinemat.cpp` (`BSD-3-Clause`).

use cab_rom::{RomRegionDesc, RomSetDesc};

use super::REFRESH;
use crate::vector::sets::{even, region, rom, tall, wide};

static SPACEWAR_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x1000,
    &[even("spacewar.1l", 0x800, 0xEDF0_FD53, 0x0), even("spacewar.2r", 0x800, 0x4F21_328B, 0x1)],
)];

static BARRIER_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x1000,
    &[even("barrier.t7", 0x800, 0x7C3D_68C8, 0x0), even("barrier.p7", 0x800, 0xAEC1_42B5, 0x1)],
)];

static SPEEDFRK_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x2000,
    &[
        even("speedfrk.t7", 0x800, 0x3552_C03F, 0x0),
        even("speedfrk.p7", 0x800, 0x4B90_CDEC, 0x1),
        even("speedfrk.u7", 0x800, 0x616C_7CF9, 0x1000),
        even("speedfrk.r7", 0x800, 0xFBE9_0D63, 0x1001),
    ],
)];

static STARHAWK_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x1000,
        &[even("u7", 0x800, 0x376E_6C5C, 0x0), even("r7", 0x800, 0xBB71_144F, 0x1)],
    ),
    region("sound:prom", 0x100, &[rom("2085.5e8e", 0x100, 0x9EDB_F536, 0x0)]),
];

static SUNDANCE_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x2000,
    &[
        even("sundance.t7", 0x800, 0xD5B9_CB19, 0x0),
        even("sundance.p7", 0x800, 0x445C_4F20, 0x1),
        even("sundance.u7", 0x800, 0x6788_7D48, 0x1000),
        even("sundance.r7", 0x800, 0x10B7_7EBD, 0x1001),
    ],
)];

static TAILG_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x2000,
    &[
        even("tgunner.t70", 0x800, 0x21EC_9A04, 0x0),
        even("tgunner.p70", 0x800, 0x8D74_10B3, 0x1),
        even("tgunner.t71", 0x800, 0x2C95_4AB6, 0x1000),
        even("tgunner.p71", 0x800, 0x8E2C_8494, 0x1001),
    ],
)];

static WARRIOR_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x2000,
    &[
        even("warrior.t7", 0x800, 0xAC36_46F9, 0x0),
        even("warrior.p7", 0x800, 0x517D_3021, 0x1),
        even("warrior.u7", 0x800, 0x2E39_340F, 0x1000),
        even("warrior.r7", 0x800, 0x8E91_B502, 0x1001),
    ],
)];

static ARMORA_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x4000,
    &[
        even("ar414le.t6", 0x1000, 0xD7E7_1F84, 0x0),
        even("ar414lo.p6", 0x1000, 0xDF1C_2370, 0x1),
        even("ar414ue.u6", 0x1000, 0xB027_6118, 0x2000),
        even("ar414uo.r6", 0x1000, 0x229D_779F, 0x2001),
    ],
)];

static RIPOFF_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x2000,
    &[
        even("ripoff.t7", 0x800, 0x40C2_C5B8, 0x0),
        even("ripoff.p7", 0x800, 0xA920_8AFB, 0x1),
        even("ripoff.u7", 0x800, 0x29C1_3701, 0x1000),
        even("ripoff.r7", 0x800, 0x150B_D4C8, 0x1001),
    ],
)];

static STARCAS_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x2000,
    &[
        even("starcas3.t7", 0x800, 0xB583_8B5D, 0x0),
        even("starcas3.p7", 0x800, 0xF6BC_2F4D, 0x1),
        even("starcas3.u7", 0x800, 0x188C_D97C, 0x1000),
        even("starcas3.r7", 0x800, 0xC367_B69D, 0x1001),
    ],
)];

static SOLARQ_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x4000,
    &[
        even("sq-2_le.6t", 0x1000, 0x1F3C_5333, 0x0),
        even("sq-2_lo.6p", 0x1000, 0xD6C1_6BCC, 0x1),
        even("sq-2_ue.6u", 0x1000, 0xA597_0E5C, 0x2000),
        even("sq-2_uo.6r", 0x1000, 0xB763_FFF2, 0x2001),
    ],
)];

static BOXINGB_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x8000,
    &[
        even("u1a", 0x1000, 0xD311_5B0F, 0x0),
        even("u1b", 0x1000, 0x3A44_268D, 0x1),
        even("u2a", 0x1000, 0xC97A_9CBB, 0x2000),
        even("u2b", 0x1000, 0x98D3_4FF5, 0x2001),
        even("u3a", 0x1000, 0x5BB3_269B, 0x4000),
        even("u3b", 0x1000, 0x85BF_83AD, 0x4001),
        even("u4a", 0x1000, 0x25B5_1799, 0x6000),
        even("u4b", 0x1000, 0x7F41_DE6A, 0x6001),
    ],
)];

static WOTW_REGIONS: &[RomRegionDesc] = &[region(
    "maincpu",
    0x4000,
    &[
        even("wow_le.t7", 0x1000, 0xB164_40F9, 0x0),
        even("wow_lo.p7", 0x1000, 0xBFDF_4A5A, 0x1),
        even("wow_ue.u7", 0x1000, 0x9B5C_EA48, 0x2000),
        even("wow_uo.r7", 0x1000, 0xC9D3_C866, 0x2001),
    ],
)];

/// `spacewar`.
pub static SPACEWAR: RomSetDesc = RomSetDesc {
    shortname: "spacewar",
    parent: None,
    bios: None,
    description: "Space Wars",
    year: "1977",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACEWAR_REGIONS,
};

/// `barrier`.
pub static BARRIER: RomSetDesc = RomSetDesc {
    shortname: "barrier",
    parent: None,
    bios: None,
    description: "Barrier",
    year: "1979",
    manufacturer: "Cinematronics (Vectorbeam license)",
    driver_id: super::DRIVER_ID,
    screen: tall(REFRESH),
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BARRIER_REGIONS,
};

/// `speedfrk`.
pub static SPEEDFRK: RomSetDesc = RomSetDesc {
    shortname: "speedfrk",
    parent: None,
    bios: None,
    description: "Speed Freak",
    year: "1979",
    manufacturer: "Vectorbeam",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 1,
    buttons: 2,
    uses_pointer: false,
    uses_analog: true,
    regions: SPEEDFRK_REGIONS,
};

/// `starhawk`.
pub static STARHAWK: RomSetDesc = RomSetDesc {
    shortname: "starhawk",
    parent: None,
    bios: None,
    description: "Starhawk",
    year: "1979",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: STARHAWK_REGIONS,
};

/// `sundance`.
pub static SUNDANCE: RomSetDesc = RomSetDesc {
    shortname: "sundance",
    parent: None,
    bios: None,
    description: "Sundance",
    year: "1979",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: tall(REFRESH),
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: SUNDANCE_REGIONS,
};

/// `tailg`.
pub static TAILG: RomSetDesc = RomSetDesc {
    shortname: "tailg",
    parent: None,
    bios: None,
    description: "Tailgunner",
    year: "1979",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 1,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: TAILG_REGIONS,
};

/// `warrior`.
pub static WARRIOR: RomSetDesc = RomSetDesc {
    shortname: "warrior",
    parent: None,
    bios: None,
    description: "Warrior",
    year: "1979",
    manufacturer: "Vectorbeam",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: WARRIOR_REGIONS,
};

/// `armora`.
pub static ARMORA: RomSetDesc = RomSetDesc {
    shortname: "armora",
    parent: None,
    bios: None,
    description: "Armor Attack",
    year: "1980",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ARMORA_REGIONS,
};

/// `ripoff`.
pub static RIPOFF: RomSetDesc = RomSetDesc {
    shortname: "ripoff",
    parent: None,
    bios: None,
    description: "Rip Off",
    year: "1980",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RIPOFF_REGIONS,
};

/// `starcas`.
pub static STARCAS: RomSetDesc = RomSetDesc {
    shortname: "starcas",
    parent: None,
    bios: None,
    description: "Star Castle (version 3)",
    year: "1980",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STARCAS_REGIONS,
};

/// `solarq`.
pub static SOLARQ: RomSetDesc = RomSetDesc {
    shortname: "solarq",
    parent: None,
    bios: None,
    description: "Solar Quest (rev 10 8 81)",
    year: "1981",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 1,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: SOLARQ_REGIONS,
};

/// `boxingb`.
pub static BOXINGB: RomSetDesc = RomSetDesc {
    shortname: "boxingb",
    parent: None,
    bios: None,
    description: "Boxing Bugs",
    year: "1981",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 3,
    uses_pointer: true,
    uses_analog: true,
    regions: BOXINGB_REGIONS,
};

/// `wotw`.
pub static WOTW: RomSetDesc = RomSetDesc {
    shortname: "wotw",
    parent: None,
    bios: None,
    description: "War of the Worlds",
    year: "1981",
    manufacturer: "Cinematronics",
    driver_id: super::DRIVER_ID,
    screen: wide(REFRESH),
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: WOTW_REGIONS,
};

/// Every set.
pub static SETS: &[&RomSetDesc] = &[
    &SPACEWAR, &BARRIER, &SPEEDFRK, &STARHAWK, &SUNDANCE, &TAILG, &WARRIOR, &ARMORA, &RIPOFF,
    &STARCAS, &SOLARQ, &BOXINGB, &WOTW,
];
