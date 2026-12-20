//! The sets of the Atari vector boards, from MAME 0.289's `src/mame/atari/asteroid.cpp`,
//! `tempest.cpp`, `bzone.cpp`, `bwidow.cpp`, `mhavoc.cpp` and `starwars.cpp` (`BSD-3-Clause`).
//!
//! The mathbox's PROMs (`mathbox`) are its microprogram, which `mathbox.rs` does not run.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// NMIs or IRQs a second on the 12.096 MHz boards.
const GRID: f64 = 12_096_000.0 / 4096.0 / 12.0;

/// A horizontal screen.
const fn wide(refresh_hz: f64) -> ScreenSpec {
    ScreenSpec {
        width: super::WIDTH as u32,
        height: super::HEIGHT as u32,
        refresh_hz,
        orientation: Orientation::Horizontal,
    }
}

/// Tempest's, a tube on its side.
const TALL: ScreenSpec = ScreenSpec {
    width: super::HEIGHT as u32,
    height: super::HEIGHT as u32 * 3 / 4,
    refresh_hz: 60.0,
    orientation: Orientation::Rotate270,
};

const fn rom(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

/// A PROM that nothing here reads.
const fn unread(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::OPTIONAL }
}

const fn region(
    name: &'static str,
    total_size: usize,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte: 0, entries }
}

static ASTEROID_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("035145-04e.ef2", 0x800, 0xB503_EAF7, 0x6800),
            rom("035144-04e.h2", 0x800, 0x2523_3192, 0x7000),
            rom("035143-02.j2", 0x800, 0x312C_AA02, 0x7800),
            rom("035127-02.np3", 0x800, 0x8B71_FD9E, 0x5000),
        ],
    ),
    region("dvg", 0x100, &[rom("034602-01.c8", 0x100, 0x9795_3DB8, 0x0)]),
];

/// `asteroid`.
pub static ASTEROID: RomSetDesc = RomSetDesc {
    shortname: "asteroid",
    parent: None,
    bios: None,
    description: "Asteroids (rev 4)",
    year: "1979",
    manufacturer: "Atari",
    driver_id: "atari_dvg",
    screen: wide(GRID / 4.0),
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ASTEROID_REGIONS,
};

static ASTDELUX_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("036430-02.d1", 0x800, 0xA4D7_A525, 0x6000),
            rom("036431-02.ef1", 0x800, 0xD400_4AAE, 0x6800),
            rom("036432-02.fh1", 0x800, 0x6D72_0C41, 0x7000),
            rom("036433-03.j1", 0x800, 0x0DCC_0BE6, 0x7800),
            rom("036800-02.r2", 0x800, 0xBB8C_ABE1, 0x4800),
            rom("036799-01.np2", 0x800, 0x7D51_1572, 0x5000),
        ],
    ),
    region("dvg", 0x100, &[rom("034602-01.c8", 0x100, 0x9795_3DB8, 0x0)]),
];

/// `astdelux`.
pub static ASTDELUX: RomSetDesc = RomSetDesc {
    shortname: "astdelux",
    parent: None,
    bios: None,
    description: "Asteroids Deluxe (rev 3)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_dvg",
    screen: wide(GRID / 4.0),
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ASTDELUX_REGIONS,
};

static LLANDER_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("034572-02.f1", 0x800, 0xB876_3EEA, 0x6000),
            rom("034571-02.de1", 0x800, 0x77DA_4B2F, 0x6800),
            rom("034570-01.c1", 0x800, 0x2724_E591, 0x7000),
            rom("034569-02.b1", 0x800, 0x7283_7A4E, 0x7800),
            rom("034599-01.r3", 0x800, 0x355A_9371, 0x4800),
            rom("034598-01.np3", 0x800, 0x9C4F_FA68, 0x5000),
            rom("034597-01.m3", 0x800, 0xEBB7_44F2, 0x5800),
        ],
    ),
    region("dvg", 0x100, &[rom("034602-01.c8", 0x100, 0x9795_3DB8, 0x0)]),
];

/// `llander`.
pub static LLANDER: RomSetDesc = RomSetDesc {
    shortname: "llander",
    parent: None,
    bios: None,
    description: "Lunar Lander (rev 2)",
    year: "1979",
    manufacturer: "Atari",
    driver_id: "atari_dvg",
    screen: wide(GRID / 6.0),
    players: 1,
    buttons: 4,
    uses_pointer: false,
    uses_analog: true,
    regions: LLANDER_REGIONS,
};

static TEMPEST_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("136002-133.d1", 0x1000, 0x1D0C_C503, 0x9000),
            rom("136002-134.f1", 0x1000, 0xC88E_3524, 0xA000),
            rom("136002-235.j1", 0x1000, 0xA4B2_CE3F, 0xB000),
            rom("136002-136.lm1", 0x1000, 0x65A9_A9F9, 0xC000),
            rom("136002-237.p1", 0x1000, 0xDE4E_9E34, 0xD000),
        ],
    ),
    region("vectorrom", 0x1000, &[rom("136002-138.np3", 0x1000, 0x9995_256D, 0x0)]),
    region("avg_prom", 0x100, &[rom("136002-125.d7", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "mathbox",
        0x620,
        &[
            unread("136002-126.a1", 0x20, 0x8B04_F921, 0x0),
            unread("136002-132.l1", 0x100, 0x2AF8_2E87, 0x20),
            unread("136002-131.k1", 0x100, 0xB31F_6E24, 0x120),
            unread("136002-130.j1", 0x100, 0x8119_B847, 0x220),
            unread("136002-129.h1", 0x100, 0x09F5_A4D5, 0x320),
            unread("136002-128.f1", 0x100, 0x823B_61AE, 0x420),
            unread("136002-127.e1", 0x100, 0x276E_ADD5, 0x520),
        ],
    ),
];

/// `tempest`.
pub static TEMPEST: RomSetDesc = RomSetDesc {
    shortname: "tempest",
    parent: None,
    bios: None,
    description: "Tempest (rev 3, Revised Hardware)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_tempest",
    screen: TALL,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: TEMPEST_REGIONS,
};

static TEMPEST3_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("136002-113.d1", 0x800, 0x65D6_1FE7, 0x9000),
            rom("136002-114.e1", 0x800, 0x1107_7375, 0x9800),
            rom("136002-115.f1", 0x800, 0xF3E2_827A, 0xA000),
            rom("136002-316.h1", 0x800, 0xAEB0_F7E9, 0xA800),
            rom("136002-217.j1", 0x800, 0xEF2E_B645, 0xB000),
            rom("136002-118.k1", 0x800, 0xBEB3_52AB, 0xB800),
            rom("136002-119.lm1", 0x800, 0xA4DE_050F, 0xC000),
            rom("136002-120.mn1", 0x800, 0x3561_9648, 0xC800),
            rom("136002-121.p1", 0x800, 0x73D3_8E47, 0xD000),
            rom("136002-222.r1", 0x800, 0x707B_D5C3, 0xD800),
        ],
    ),
    region(
        "vectorrom",
        0x1000,
        &[
            rom("136002-123.np3", 0x800, 0x29F7_E937, 0x0),
            rom("136002-124.r3", 0x800, 0xC16E_C351, 0x800),
        ],
    ),
    region("avg_prom", 0x100, &[rom("136002-125.d7", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "mathbox",
        0x620,
        &[
            unread("136002-126.a1", 0x20, 0x8B04_F921, 0x0),
            unread("136002-132.l1", 0x100, 0x2AF8_2E87, 0x20),
            unread("136002-131.k1", 0x100, 0xB31F_6E24, 0x120),
            unread("136002-130.j1", 0x100, 0x8119_B847, 0x220),
            unread("136002-129.h1", 0x100, 0x09F5_A4D5, 0x320),
            unread("136002-128.f1", 0x100, 0x823B_61AE, 0x420),
            unread("136002-127.e1", 0x100, 0x276E_ADD5, 0x520),
        ],
    ),
];

/// `tempest3`.
pub static TEMPEST3: RomSetDesc = RomSetDesc {
    shortname: "tempest3",
    parent: Some("tempest"),
    bios: None,
    description: "Tempest (rev 3)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_tempest",
    screen: TALL,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: TEMPEST3_REGIONS,
};

static TEMPTUBE_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("136002-113.d1", 0x800, 0x65D6_1FE7, 0x9000),
            rom("136002-114.e1", 0x800, 0x1107_7375, 0x9800),
            rom("136002-115.f1", 0x800, 0xF3E2_827A, 0xA000),
            rom("136002-316.h1", 0x800, 0xAEB0_F7E9, 0xA800),
            rom("136002-217.j1", 0x800, 0xEF2E_B645, 0xB000),
            rom("tube-118.k1", 0x800, 0xCEFB_03F0, 0xB800),
            rom("136002-119.lm1", 0x800, 0xA4DE_050F, 0xC000),
            rom("136002-120.mn1", 0x800, 0x3561_9648, 0xC800),
            rom("136002-121.p1", 0x800, 0x73D3_8E47, 0xD000),
            rom("136002-222.r1", 0x800, 0x707B_D5C3, 0xD800),
        ],
    ),
    region(
        "vectorrom",
        0x1000,
        &[
            rom("136002-123.np3", 0x800, 0x29F7_E937, 0x0),
            rom("136002-124.r3", 0x800, 0xC16E_C351, 0x800),
        ],
    ),
    region("avg_prom", 0x100, &[rom("136002-125.d7", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "mathbox",
        0x620,
        &[
            unread("136002-126.a1", 0x20, 0x8B04_F921, 0x0),
            unread("136002-132.l1", 0x100, 0x2AF8_2E87, 0x20),
            unread("136002-131.k1", 0x100, 0xB31F_6E24, 0x120),
            unread("136002-130.j1", 0x100, 0x8119_B847, 0x220),
            unread("136002-129.h1", 0x100, 0x09F5_A4D5, 0x320),
            unread("136002-128.f1", 0x100, 0x823B_61AE, 0x420),
            unread("136002-127.e1", 0x100, 0x276E_ADD5, 0x520),
        ],
    ),
];

/// `temptube`.
pub static TEMPTUBE: RomSetDesc = RomSetDesc {
    shortname: "temptube",
    parent: Some("tempest"),
    bios: None,
    description: "Tempest Tubes",
    year: "1980",
    manufacturer: "hack (Duncan Brown)",
    driver_id: "atari_tempest",
    screen: TALL,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: TEMPTUBE_REGIONS,
};

static BZONE_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("036414-02.e1", 0x800, 0x13DE_36D5, 0x5000),
            rom("036413-01.h1", 0x800, 0x5D9D_9111, 0x5800),
            rom("036412-01.j1", 0x800, 0xAB55_CBD2, 0x6000),
            rom("036411-01.k1", 0x800, 0xAD28_1297, 0x6800),
            rom("036410-01.lm1", 0x800, 0x0B7B_FAA4, 0x7000),
            rom("036409-01.n1", 0x800, 0x1E14_E919, 0x7800),
            rom("036422-01.bc3", 0x800, 0x7414_177B, 0x3000),
            rom("036421-01.a3", 0x800, 0x8EA8_F939, 0x3800),
        ],
    ),
    region("avg_prom", 0x100, &[rom("036408-01.k7", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "mathbox",
        0x620,
        &[
            unread("036174-01.b1", 0x20, 0x8B04_F921, 0x0),
            unread("036175-01.m1", 0x100, 0x2AF8_2E87, 0x20),
            unread("036176-01.l1", 0x100, 0xB31F_6E24, 0x120),
            unread("036177-01.k1", 0x100, 0x8119_B847, 0x220),
            unread("036178-01.j1", 0x100, 0x09F5_A4D5, 0x320),
            unread("036179-01.h1", 0x100, 0x823B_61AE, 0x420),
            unread("036180-01.f1", 0x100, 0x276E_ADD5, 0x520),
        ],
    ),
];

/// `bzone`.
pub static BZONE: RomSetDesc = RomSetDesc {
    shortname: "bzone",
    parent: None,
    bios: None,
    description: "Battlezone (rev 2)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_bzone",
    screen: wide(GRID / 6.0),
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: BZONE_REGIONS,
};

static BRADLEY_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("btc1.bin", 0x800, 0x0BB8_E049, 0x4000),
            rom("btd1.bin", 0x800, 0x9E05_66D4, 0x4800),
            rom("bte1.bin", 0x800, 0x64EE_6A42, 0x5000),
            rom("bth1.bin", 0x800, 0xBAAB_67BE, 0x5800),
            rom("btj1.bin", 0x800, 0x036A_DDE4, 0x6000),
            rom("btk1.bin", 0x800, 0xF5C2_904E, 0x6800),
            rom("btlm.bin", 0x800, 0x7D03_13BF, 0x7000),
            rom("btn1.bin", 0x800, 0x182C_8C64, 0x7800),
            rom("btb3.bin", 0x800, 0x8820_6304, 0x3000),
            rom("bta3.bin", 0x800, 0xD669_D796, 0x3800),
        ],
    ),
    region("avg_prom", 0x100, &[rom("036408-01.k7", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "mathbox",
        0x620,
        &[
            unread("036174-01.b1", 0x20, 0x8B04_F921, 0x0),
            unread("036175-01.m1", 0x100, 0x2AF8_2E87, 0x20),
            unread("036176-01.l1", 0x100, 0xB31F_6E24, 0x120),
            unread("036177-01.k1", 0x100, 0x8119_B847, 0x220),
            unread("036178-01.j1", 0x100, 0x09F5_A4D5, 0x320),
            unread("036179-01.h1", 0x100, 0x823B_61AE, 0x420),
            unread("036180-01.f1", 0x100, 0x276E_ADD5, 0x520),
        ],
    ),
];

/// `bradley`.
pub static BRADLEY: RomSetDesc = RomSetDesc {
    shortname: "bradley",
    parent: None,
    bios: None,
    description: "Bradley Trainer",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_bzone",
    screen: wide(GRID / 6.0),
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: true,
    regions: BRADLEY_REGIONS,
};

static REDBARON_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("037000-01.e1", 0x800, 0x69BE_D808, 0x5000),
            rom("036998-01.j1", 0x800, 0xD110_4DD7, 0x6000),
            rom("036997-01.k1", 0x800, 0x7434_ACB4, 0x6800),
            rom("036996-01.lm1", 0x800, 0xC0E7_589E, 0x7000),
            rom("036995-01.n1", 0x800, 0xAD81_D1DA, 0x7800),
            rom("037006-01.bc3", 0x800, 0x9FCF_FEA0, 0x3000),
            rom("037007-01.a3", 0x800, 0x6025_0EDE, 0x3800),
        ],
    ),
    region("split", 0x1000, &[rom("037587-01.fh1", 0x1000, 0x60F2_3983, 0x0)]),
    region("avg_prom", 0x100, &[rom("036408-01.k7", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "mathbox",
        0x620,
        &[
            unread("036174-01.a1", 0x20, 0x8B04_F921, 0x0),
            unread("036175-01.e1", 0x100, 0x2AF8_2E87, 0x20),
            unread("036176-01.f1", 0x100, 0xB31F_6E24, 0x120),
            unread("036177-01.h1", 0x100, 0x8119_B847, 0x220),
            unread("036178-01.j1", 0x100, 0x09F5_A4D5, 0x320),
            unread("036179-01.k1", 0x100, 0x823B_61AE, 0x420),
            unread("036180-01.l1", 0x100, 0x276E_ADD5, 0x520),
        ],
    ),
    region("prom", 0x640, &[unread("036464-01.a5", 0x20, 0x4287_5B18, 0x0)]),
];

/// `redbaron`.
pub static REDBARON: RomSetDesc = RomSetDesc {
    shortname: "redbaron",
    parent: None,
    bios: None,
    description: "Red Baron (revised hardware)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_bzone",
    screen: wide(GRID / 4.0),
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: REDBARON_REGIONS,
};

static REDBARONA_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x8000,
        &[
            rom("037001-01e.e1", 0x800, 0xB948_6A6A, 0x4800),
            rom("037000-01e.fh1", 0x800, 0x69BE_D808, 0x5000),
            rom("036999-01e.j1", 0x800, 0x48D4_9819, 0x5800),
            rom("036998-01e.k1", 0x800, 0xD110_4DD7, 0x6000),
            rom("036997-01e.lm1", 0x800, 0x7434_ACB4, 0x6800),
            rom("036996-01e.n1", 0x800, 0xC0E7_589E, 0x7000),
            rom("036995-01e.p1", 0x800, 0xAD81_D1DA, 0x7800),
            rom("037006-01e.bc3", 0x800, 0x9FCF_FEA0, 0x3000),
            rom("037007-01e.a3", 0x800, 0x6025_0EDE, 0x3800),
        ],
    ),
    region("avg_prom", 0x100, &[rom("036408-01.k7", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "mathbox",
        0x620,
        &[
            unread("036174-01.a1", 0x20, 0x8B04_F921, 0x0),
            unread("036175-01.e1", 0x100, 0x2AF8_2E87, 0x20),
            unread("036176-01.f1", 0x100, 0xB31F_6E24, 0x120),
            unread("036177-01.h1", 0x100, 0x8119_B847, 0x220),
            unread("036178-01.j1", 0x100, 0x09F5_A4D5, 0x320),
            unread("036179-01.k1", 0x100, 0x823B_61AE, 0x420),
            unread("036180-01.l1", 0x100, 0x276E_ADD5, 0x520),
        ],
    ),
    region("prom", 0x640, &[unread("036464-01.a5", 0x20, 0x4287_5B18, 0x0)]),
];

/// `redbarona`.
pub static REDBARONA: RomSetDesc = RomSetDesc {
    shortname: "redbarona",
    parent: Some("redbaron"),
    bios: None,
    description: "Red Baron",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_bzone",
    screen: wide(GRID / 4.0),
    players: 1,
    buttons: 1,
    uses_pointer: false,
    uses_analog: true,
    regions: REDBARONA_REGIONS,
};

static BWIDOW_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("136017-107.l7", 0x800, 0x97F6_000C, 0x2800),
            rom("136017-108.mn7", 0x1000, 0x3DA3_54ED, 0x3000),
            rom("136017-109.np7", 0x1000, 0x2FC4_CE79, 0x4000),
            rom("136017-110.r7", 0x1000, 0x0DD5_2987, 0x5000),
            rom("136017-101.d1", 0x1000, 0xFE3F_EBB7, 0x9000),
            rom("136017-102.ef1", 0x1000, 0x10AD_0376, 0xA000),
            rom("136017-103.h1", 0x1000, 0x8A14_30EE, 0xB000),
            rom("136017-104.j1", 0x1000, 0x44F9_943F, 0xC000),
            rom("136017-105.kl1", 0x1000, 0x1FDF_801C, 0xD000),
            rom("136017-106.m1", 0x1000, 0xCCC9_B26C, 0xE000),
        ],
    ),
    region("avg_prom", 0x100, &[rom("136002-125.n4", 0x100, 0x5903_AF03, 0x0)]),
];

/// `bwidow`.
pub static BWIDOW: RomSetDesc = RomSetDesc {
    shortname: "bwidow",
    parent: None,
    bios: None,
    description: "Black Widow",
    year: "1982",
    manufacturer: "Atari",
    driver_id: "atari_bwidow",
    screen: wide(GRID / 4.0),
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: BWIDOW_REGIONS,
};

static GRAVITAR_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("136010-210.l7", 0x800, 0xDEBC_B243, 0x2800),
            rom("136010-207.mn7", 0x1000, 0x4135_629A, 0x3000),
            rom("136010-208.np7", 0x1000, 0x358F_25D9, 0x4000),
            rom("136010-309.r7", 0x1000, 0x4AC7_8DF4, 0x5000),
            rom("136010-301.d1", 0x1000, 0xA2A5_5013, 0x9000),
            rom("136010-302.ef1", 0x1000, 0xD370_0B3C, 0xA000),
            rom("136010-303.h1", 0x1000, 0x8E12_E3E0, 0xB000),
            rom("136010-304.j1", 0x1000, 0x467A_D5DA, 0xC000),
            rom("136010-305.kl1", 0x1000, 0x8406_03AF, 0xD000),
            rom("136010-306.m1", 0x1000, 0x3F38_05AD, 0xE000),
        ],
    ),
    region("avg_prom", 0x100, &[rom("136002-125.n4", 0x100, 0x5903_AF03, 0x0)]),
    region(
        "proms",
        0x40,
        &[
            unread("136010-111.r1", 0x20, 0x6BF2_DC46, 0x0),
            unread("136010-112.r2", 0x20, 0xB6AF_29D1, 0x20),
        ],
    ),
];

/// `gravitar`.
pub static GRAVITAR: RomSetDesc = RomSetDesc {
    shortname: "gravitar",
    parent: None,
    bios: None,
    description: "Gravitar (version 3)",
    year: "1982",
    manufacturer: "Atari",
    driver_id: "atari_bwidow",
    screen: wide(GRID / 4.0),
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: GRAVITAR_REGIONS,
};

static SPACDUEL_REGIONS: &[RomRegionDesc] = &[
    region(
        "maincpu",
        0x10000,
        &[
            rom("136006-106.r7", 0x800, 0x6911_22FE, 0x2800),
            rom("136006-107.np7", 0x1000, 0xD8DD_0461, 0x3000),
            rom("136006-201.r1", 0x1000, 0xF403_7B6E, 0x4000),
            rom("136006-102.np1", 0x1000, 0x4C45_1E8A, 0x5000),
            rom("136006-103.m1", 0x1000, 0xEE72_DA63, 0x6000),
            rom("136006-104.kl1", 0x1000, 0xE41B_38A3, 0x7000),
            rom("136006-105.j1", 0x1000, 0x5652_710F, 0x8000),
        ],
    ),
    region("avg_prom", 0x100, &[rom("136002-125.n4", 0x100, 0x5903_AF03, 0x0)]),
];

/// `spacduel`.
pub static SPACDUEL: RomSetDesc = RomSetDesc {
    shortname: "spacduel",
    parent: None,
    bios: None,
    description: "Space Duel (version 2)",
    year: "1980",
    manufacturer: "Atari",
    driver_id: "atari_bwidow",
    screen: wide(GRID / 4.0),
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: SPACDUEL_REGIONS,
};

static MHAVOC_REGIONS: &[RomRegionDesc] = &[
    region("vectorrom", 0x2000, &[rom("136025.210", 0x2000, 0xC672_84CA, 0x0)]),
    region(
        "alpha",
        0x18000,
        &[
            rom("136025.216", 0x4000, 0x522A_9CC0, 0x8000),
            rom("136025.217", 0x4000, 0xEA3D_6877, 0xC000),
            rom("136025.215", 0x4000, 0xA4D3_80CA, 0x10000),
            rom("136025.318", 0x4000, 0xBA93_5067, 0x14000),
        ],
    ),
    region(
        "avg",
        0x8000,
        &[
            rom("136025.106", 0x4000, 0x2CA8_3C76, 0x0),
            rom("136025.107", 0x4000, 0x5F81_C5F3, 0x4000),
        ],
    ),
    region("gamma", 0x4000, &[rom("136025.108", 0x4000, 0x93FA_F210, 0x0)]),
    region("avg_prom", 0x100, &[rom("136002-125.6c", 0x100, 0x5903_AF03, 0x0)]),
];

/// `mhavoc`.
pub static MHAVOC: RomSetDesc = RomSetDesc {
    shortname: "mhavoc",
    parent: None,
    bios: None,
    description: "Major Havoc (rev 3)",
    year: "1983",
    manufacturer: "Atari",
    driver_id: "atari_mhavoc",
    screen: wide(50.0),
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: MHAVOC_REGIONS,
};

const fn star_wars(
    shortname: &'static str,
    description: &'static str,
    year: &'static str,
    driver_regions: &'static [RomRegionDesc],
) -> RomSetDesc {
    RomSetDesc {
        shortname,
        parent: None,
        bios: None,
        description,
        year,
        manufacturer: "Atari",
        driver_id: "atari_starwars",
        screen: wide(GRID / 6.0),
        players: 1,
        buttons: 4,
        uses_pointer: true,
        uses_analog: true,
        regions: driver_regions,
    }
}

/// `starwars`.
pub static STARWARS: RomSetDesc = star_wars(
    "starwars",
    "Star Wars (set 1)",
    "1983",
    &[
        region("paged", 0x4000, &[rom("136021.214.1f", 0x4000, 0x04F1_876E, 0x0)]),
        region(
            "maincpu",
            0x8000,
            &[
                rom("136021.102.1hj", 0x2000, 0xF725_E344, 0x0),
                rom("136021.203.1jk", 0x2000, 0xF6DA_0A00, 0x2000),
                rom("136021.104.1kl", 0x2000, 0x7E40_6703, 0x4000),
                rom("136021.206.1m", 0x2000, 0xC7E5_1237, 0x6000),
            ],
        ),
        region("vectorrom", 0x1000, &[rom("136021-105.1l", 0x1000, 0x538E_7D2F, 0x0)]),
        region(
            "audiocpu",
            0x4000,
            &[
                rom("136021-107.1jk", 0x2000, 0xDBF3_AEA2, 0x0),
                rom("136021-208.1h", 0x2000, 0xE380_70A8, 0x2000),
            ],
        ),
        region("avg_prom", 0x100, &[rom("136021-109.4b", 0x100, 0x82FC_3EB2, 0x0)]),
        region(
            "matrix",
            0x1000,
            &[
                rom("136021-110.7h", 0x400, 0x810E_040E, 0x0),
                rom("136021-111.7j", 0x400, 0xAE69_881C, 0x400),
                rom("136021-112.7k", 0x400, 0xECF2_2628, 0x800),
                rom("136021-113.7l", 0x400, 0x83FE_BFDE, 0xC00),
            ],
        ),
    ],
);

/// `esb`.
pub static ESB: RomSetDesc = star_wars(
    "esb",
    "The Empire Strikes Back",
    "1985",
    &[
        region("paged", 0x4000, &[rom("136031-101.1f", 0x4000, 0xEF1E_3AE5, 0x0)]),
        region(
            "maincpu",
            0xC000,
            &[
                rom("136031-102.1jk", 0x4000, 0x62CE_5C12, 0x0),
                rom("136031-203.1kl", 0x4000, 0x27B0_889B, 0x4000),
                rom("136031-104.1m", 0x4000, 0xFD5C_725E, 0x8000),
            ],
        ),
        region(
            "slapstic",
            0x8000,
            &[
                rom("136031-105.3u", 0x4000, 0xEA9E_4DCE, 0x0),
                rom("136031-106.2u", 0x4000, 0x76D0_7F59, 0x4000),
            ],
        ),
        region("vectorrom", 0x1000, &[rom("136031-111.1l", 0x1000, 0xB1F9_BD12, 0x0)]),
        region(
            "audiocpu",
            0x8000,
            &[
                rom("136031-113.1jk", 0x4000, 0x24AE_3815, 0x0),
                rom("136031-112.1h", 0x4000, 0xCA72_D341, 0x4000),
            ],
        ),
        region("avg_prom", 0x100, &[rom("136021-109.4b", 0x100, 0x82FC_3EB2, 0x0)]),
        region(
            "matrix",
            0x1000,
            &[
                rom("136031-110.7h", 0x400, 0xB8D0_F69D, 0x0),
                rom("136031-109.7j", 0x400, 0x6A2A_4D98, 0x400),
                rom("136031-108.7k", 0x400, 0x6A76_138F, 0x800),
                rom("136031-107.7l", 0x400, 0xAFBF_6E01, 0xC00),
            ],
        ),
    ],
);

/// Every set.
pub static SETS: &[&RomSetDesc] = &[
    &ASTEROID, &ASTDELUX, &LLANDER, &TEMPEST, &TEMPEST3, &TEMPTUBE, &BZONE, &BRADLEY, &REDBARON,
    &REDBARONA, &BWIDOW, &GRAVITAR, &SPACDUEL, &MHAVOC, &STARWARS, &ESB,
];
