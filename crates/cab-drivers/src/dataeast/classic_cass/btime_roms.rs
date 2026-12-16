//! Static ROM set descriptors for the classic Data East Burger Time (`btime`)
//! hardware family (16 sets from audited MAME `mame0289` `src/mame/dataeast/btime.cpp`,
//! `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::btime::DRIVER_ID;

const BTIME_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0);

const SCREEN_240X240: ScreenSpec = ScreenSpec {
    width: 240,
    height: 240,
    refresh_hz: BTIME_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

const SCREEN_256X240: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: BTIME_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// --- btime (Burger Time set 1) ---

static BTIME_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "aa04.9b",
        size: 0x1000,
        crc32: 0x368a_25b5,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aa06.13b",
        size: 0x1000,
        crc32: 0xb4ba_400d,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aa05.10b",
        size: 0x1000,
        crc32: 0x8005_bffa,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aa07.15b",
        size: 0x1000,
        crc32: 0x0864_40ad,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static BTIME_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ab14.12h",
    size: 0x1000,
    crc32: 0xf55e_5211,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static BTIME_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "aa12.7k",
        size: 0x1000,
        crc32: 0xc461_7243,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab13.9k",
        size: 0x1000,
        crc32: 0xac01_042f,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab10.10k",
        size: 0x1000,
        crc32: 0x854a_872a,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab11.12k",
        size: 0x1000,
        crc32: 0xd484_8014,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aa8.13k",
        size: 0x1000,
        crc32: 0x8650_c788,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab9.15k",
        size: 0x1000,
        crc32: 0x8dec_15e6,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static BTIME_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "ab00.1b",
        size: 0x0800,
        crc32: 0xc7a1_4485,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab01.3b",
        size: 0x0800,
        crc32: 0x25b4_9078,
        offset: 0x0800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab02.4b",
        size: 0x0800,
        crc32: 0xb8ef_56c3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BTIME_BGMAP: &[RomEntry] = &[RomEntry {
    name: "ab03.6b",
    size: 0x0800,
    crc32: 0xd26b_c1f3,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BTIME_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIME_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIME_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: BTIME_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x1800, fill_byte: 0x00, entries: BTIME_GFX2 },
    RomRegionDesc { name: "bg_map", total_size: 0x0800, fill_byte: 0x00, entries: BTIME_BGMAP },
];

static BTIME_DESC: RomSetDesc = RomSetDesc {
    shortname: "btime",
    parent: None,
    bios: None,
    description: "Burger Time (Data East set 1)",
    year: "1982",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BTIME_REGIONS,
};

// --- btime2 ---

static BTIME2_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "aa04.9b2",
        size: 0x1000,
        crc32: 0xa041_e25b,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aa06.13b",
        size: 0x1000,
        crc32: 0xb4ba_400d,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aa05.10b",
        size: 0x1000,
        crc32: 0x8005_bffa,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aa07.15b",
        size: 0x1000,
        crc32: 0x0864_40ad,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static BTIME2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIME2_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIME_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: BTIME_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x1800, fill_byte: 0x00, entries: BTIME_GFX2 },
    RomRegionDesc { name: "bg_map", total_size: 0x0800, fill_byte: 0x00, entries: BTIME_BGMAP },
];

static BTIME2_DESC: RomSetDesc = RomSetDesc {
    shortname: "btime2",
    parent: Some("btime"),
    bios: None,
    description: "Burger Time (Data East set 2)",
    year: "1982",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BTIME2_REGIONS,
};

// --- btime3 ---

static BTIME3_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ab05a-3.12b",
        size: 0x1000,
        crc32: 0x12e9_f58c,
        offset: 0xb000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab04-3.9b",
        size: 0x1000,
        crc32: 0x5d90_c696,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab06-3.13b",
        size: 0x1000,
        crc32: 0xe0b9_93ad,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab05-3.10b",
        size: 0x1000,
        crc32: 0xc2b4_4b7f,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab07-3.15b",
        size: 0x1000,
        crc32: 0x9198_6594,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static BTIME3_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ab14-1.12h",
    size: 0x1000,
    crc32: 0xf55e_5211,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static BTIME3_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "ab12-1.7k",
        size: 0x1000,
        crc32: 0x6c79_f79f,
        offset: 0x0000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ab13-1.9k",
        size: 0x1000,
        crc32: 0xac01_042f,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ab10-1.10k",
        size: 0x1000,
        crc32: 0x854a_872a,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab11-1.12k",
        size: 0x1000,
        crc32: 0xd484_8014,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab8-1.13k",
        size: 0x1000,
        crc32: 0x70b3_5bbe,
        offset: 0x4000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ab9-1.15k",
        size: 0x1000,
        crc32: 0x8dec_15e6,
        offset: 0x5000,
        flags: RomFlags::BAD_DUMP,
    },
];

static BTIME3_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "ab00-1.1b",
        size: 0x0800,
        crc32: 0xc7a1_4485,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab01-1.3b",
        size: 0x0800,
        crc32: 0x25b4_9078,
        offset: 0x0800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ab02-1.4b",
        size: 0x0800,
        crc32: 0xb8ef_56c3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BTIME3_BGMAP: &[RomEntry] = &[RomEntry {
    name: "ab03-3.6b",
    size: 0x0800,
    crc32: 0xf699_d797,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BTIME3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIME3_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIME3_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: BTIME3_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x1800, fill_byte: 0x00, entries: BTIME3_GFX2 },
    RomRegionDesc { name: "bg_map", total_size: 0x0800, fill_byte: 0x00, entries: BTIME3_BGMAP },
];

static BTIME3_DESC: RomSetDesc = RomSetDesc {
    shortname: "btime3",
    parent: Some("btime"),
    bios: None,
    description: "Burger Time (Data East USA)",
    year: "1982",
    manufacturer: "Data East USA Inc.",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BTIME3_REGIONS,
};

// --- btimem ---

static BTIMEM_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ab05a1.12b",
        size: 0x1000,
        crc32: 0x0a98_b230,
        offset: 0xb000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab04.9b",
        size: 0x1000,
        crc32: 0x797e_5f75,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab06.13b",
        size: 0x1000,
        crc32: 0xc77f_3f64,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab05.10b",
        size: 0x1000,
        crc32: 0xb0d3_640f,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab07.15b",
        size: 0x1000,
        crc32: 0xa142_f862,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static BTIMEM_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "ab12.7k",
        size: 0x1000,
        crc32: 0x6c79_f79f,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab13.9k",
        size: 0x1000,
        crc32: 0xac01_042f,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab10.10k",
        size: 0x1000,
        crc32: 0x854a_872a,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab11.12k",
        size: 0x1000,
        crc32: 0xd484_8014,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab8.13k",
        size: 0x1000,
        crc32: 0x70b3_5bbe,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ab9.15k",
        size: 0x1000,
        crc32: 0x8dec_15e6,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static BTIMEM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIMEM_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: BTIME_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: BTIMEM_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x1800, fill_byte: 0x00, entries: BTIME_GFX2 },
    RomRegionDesc { name: "bg_map", total_size: 0x0800, fill_byte: 0x00, entries: BTIME_BGMAP },
];

static BTIMEM_DESC: RomSetDesc = RomSetDesc {
    shortname: "btimem",
    parent: Some("btime"),
    bios: None,
    description: "Burger Time (Midway)",
    year: "1982",
    manufacturer: "Data East (Bally Midway license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BTIMEM_REGIONS,
};

// --- lnc (Lock'n'Chase) ---

static LNC_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "s3-3d",
        size: 0x1000,
        crc32: 0x1ab4_f2c2,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2-3c",
        size: 0x1000,
        crc32: 0x5e46_b789,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s1-3b",
        size: 0x1000,
        crc32: 0x1308_a32e,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s0-3a",
        size: 0x1000,
        crc32: 0xbeb4_b1fc,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static LNC_AUDIO: &[RomEntry] = &[RomEntry {
    name: "sa-1h",
    size: 0x1000,
    crc32: 0x3793_87ec,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static LNC_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "s4-11l",
        size: 0x1000,
        crc32: 0xa216_2a9e,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s5-11m",
        size: 0x1000,
        crc32: 0x12f1_c2db,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s6-13l",
        size: 0x1000,
        crc32: 0xd21e_2a57,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s7-13m",
        size: 0x1000,
        crc32: 0xc4f2_47cd,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s8-15l",
        size: 0x1000,
        crc32: 0x672a_92d0,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s9-15m",
        size: 0x1000,
        crc32: 0x87c8_ee9a,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static LNC_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "sc-5m",
        size: 0x0020,
        crc32: 0x2a97_6ebe,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sb-4c",
        size: 0x0020,
        crc32: 0xa29b_4204,
        offset: 0x0020,
        flags: RomFlags::OPTIONAL,
    },
];

static LNC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: LNC_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: LNC_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: LNC_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: LNC_PROMS },
];

static LNC_DESC: RomSetDesc = RomSetDesc {
    shortname: "lnc",
    parent: None,
    bios: None,
    description: "Lock'n'Chase",
    year: "1981",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: LNC_REGIONS,
};

// --- mmonkey (Minky Monkey) ---

static MMONKEY_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "mmonkey.e4",
        size: 0x1000,
        crc32: 0x8d31_bf6a,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.d4",
        size: 0x1000,
        crc32: 0xe54f_584a,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.b4",
        size: 0x1000,
        crc32: 0x399a_161e,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.a4",
        size: 0x1000,
        crc32: 0xf7d3_d1e3,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static MMONKEY_AUDIO: &[RomEntry] = &[RomEntry {
    name: "mmonkey.h1",
    size: 0x1000,
    crc32: 0x5bcb_2e81,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static MMONKEY_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "mmonkey.l11",
        size: 0x1000,
        crc32: 0xb6aa_8566,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.m11",
        size: 0x1000,
        crc32: 0x6cc4_d0c4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.l13",
        size: 0x1000,
        crc32: 0x2a34_3b7e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.m13",
        size: 0x1000,
        crc32: 0x0230_b50d,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.l14",
        size: 0x1000,
        crc32: 0x922b_b3e1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmonkey.m14",
        size: 0x1000,
        crc32: 0xf943_e28c,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static MMONKEY_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "mmi6331.m5",
        size: 0x0020,
        crc32: 0x55e2_8b32,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sb-4c",
        size: 0x0020,
        crc32: 0xa29b_4204,
        offset: 0x0020,
        flags: RomFlags::OPTIONAL,
    },
];

static MMONKEY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: MMONKEY_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MMONKEY_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: MMONKEY_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: MMONKEY_PROMS },
];

static MMONKEY_DESC: RomSetDesc = RomSetDesc {
    shortname: "mmonkey",
    parent: None,
    bios: None,
    description: "Minky Monkey",
    year: "1982",
    manufacturer: "Technos Japan / Roller Tron",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MMONKEY_REGIONS,
};

// --- mmonkeyj ---

static MMONKEYJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "b00.e4",
        size: 0x1000,
        crc32: 0x8d31_bf6a,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b10.d4",
        size: 0x1000,
        crc32: 0xe54f_584a,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b20.b4",
        size: 0x1000,
        crc32: 0x9f60_6767,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b30.a4",
        size: 0x1000,
        crc32: 0xa4e8_5439,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static MMONKEYJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "b40.h1",
    size: 0x1000,
    crc32: 0x5bcb_2e81,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static MMONKEYJ_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "b50.l11",
        size: 0x1000,
        crc32: 0xb6aa_8566,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b60.m11",
        size: 0x1000,
        crc32: 0x6cc4_d0c4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b70.l13",
        size: 0x1000,
        crc32: 0x2a34_3b7e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b80.m13",
        size: 0x1000,
        crc32: 0x0230_b50d,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b90.l14",
        size: 0x1000,
        crc32: 0x922b_b3e1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ba0.m14",
        size: 0x1000,
        crc32: 0xf943_e28c,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static MMONKEYJ_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "bc0.m5",
        size: 0x0020,
        crc32: 0x55e2_8b32,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "m3-7603-5.c4",
        size: 0x0020,
        crc32: 0xa29b_4204,
        offset: 0x0020,
        flags: RomFlags::OPTIONAL,
    },
];

static MMONKEYJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: MMONKEYJ_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MMONKEYJ_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: MMONKEYJ_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: MMONKEYJ_PROMS },
];

static MMONKEYJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "mmonkeyj",
    parent: Some("mmonkey"),
    bios: None,
    description: "Minky Monkey (Japan)",
    year: "1982",
    manufacturer: "Technos Japan / Roller Tron",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MMONKEYJ_REGIONS,
};

// --- brubber (Burnin' Rubber) ---

static BRUBBER_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "brubber.12c",
        size: 0x2000,
        crc32: 0xb527_9c70,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "brubber.12d",
        size: 0x2000,
        crc32: 0xb2ce_51f5,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BRUBBER_AUDIO: &[RomEntry] = &[RomEntry {
    name: "bnj6c.bin",
    size: 0x1000,
    crc32: 0x8c02_f662,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static BRUBBER_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bnj4e.bin",
        size: 0x2000,
        crc32: 0xb864_d082,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnj4f.bin",
        size: 0x2000,
        crc32: 0x6c31_d77a,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnj4h.bin",
        size: 0x2000,
        crc32: 0x5824_e6fb,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static BRUBBER_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bnj10e.bin",
        size: 0x1000,
        crc32: 0xf4e9_eb49,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bnj10f.bin",
        size: 0x1000,
        crc32: 0xa9ff_acb4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BRUBBER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BRUBBER_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BRUBBER_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: BRUBBER_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x2000, fill_byte: 0x00, entries: BRUBBER_GFX2 },
];

static BRUBBER_DESC: RomSetDesc = RomSetDesc {
    shortname: "brubber",
    parent: None,
    bios: None,
    description: "Burnin' Rubber",
    year: "1982",
    manufacturer: "Data East",
    driver_id: DRIVER_ID,
    screen: SCREEN_256X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BRUBBER_REGIONS,
};

// --- bnj (Bump 'n' Jump) ---

static BNJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "ad08.12b",
        size: 0x2000,
        crc32: 0x8d64_9bd5,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad07.12c",
        size: 0x2000,
        crc32: 0x7a27_f5f4,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad06.12d",
        size: 0x2000,
        crc32: 0xf855_a2d2,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BNJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "ad05.6c",
    size: 0x1000,
    crc32: 0x8c02_f662,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static BNJ_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "ad00.4e",
        size: 0x2000,
        crc32: 0xb864_d082,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad01.4f",
        size: 0x2000,
        crc32: 0x6c31_d77a,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad02.4h",
        size: 0x2000,
        crc32: 0x5824_e6fb,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static BNJ_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "ad03.10e",
        size: 0x1000,
        crc32: 0xf4e9_eb49,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad04.10f",
        size: 0x1000,
        crc32: 0xa9ff_acb4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static BNJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BNJ_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: BNJ_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: BNJ_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x2000, fill_byte: 0x00, entries: BNJ_GFX2 },
];

static BNJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "bnj",
    parent: Some("brubber"),
    bios: None,
    description: "Bump 'n' Jump",
    year: "1982",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_256X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: BNJ_REGIONS,
};

// --- zoar ---

static ZOAR_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "z15.12b",
        size: 0x1000,
        crc32: 0x1f0c_fdb7,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z16.13b",
        size: 0x1000,
        crc32: 0x7685_999c,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z17.15b",
        size: 0x1000,
        crc32: 0x619e_a867,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static ZOAR_AUDIO: &[RomEntry] = &[RomEntry {
    name: "z09.13c",
    size: 0x1000,
    crc32: 0x18d9_6ff1,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static ZOAR_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "z00.3l",
        size: 0x1000,
        crc32: 0xfd2d_cb64,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z01.5l",
        size: 0x1000,
        crc32: 0x74d3_ca48,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z03.8l",
        size: 0x1000,
        crc32: 0x77b7_df14,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z04.9l",
        size: 0x1000,
        crc32: 0x9be7_86de,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z06.12l",
        size: 0x1000,
        crc32: 0x0763_8c71,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z07.14l",
        size: 0x1000,
        crc32: 0xf471_0f25,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static ZOAR_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "z10.1b",
        size: 0x0800,
        crc32: 0xaa8b_cab8,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z11.3b",
        size: 0x0800,
        crc32: 0xdcda_d357,
        offset: 0x0800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z12.4b",
        size: 0x0800,
        crc32: 0xed31_7e40,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static ZOAR_GFX3: &[RomEntry] = &[
    RomEntry {
        name: "z02.6l",
        size: 0x1000,
        crc32: 0xd8c3_c122,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z05.14l",
        size: 0x1000,
        crc32: 0x05dc_6b09,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z08.15l",
        size: 0x1000,
        crc32: 0x9a14_8551,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static ZOAR_BGMAP: &[RomEntry] = &[RomEntry {
    name: "z13.6b",
    size: 0x1000,
    crc32: 0x8fef_a960,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static ZOAR_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "z20.1l",
        size: 0x0020,
        crc32: 0xa63f_0a07,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z21.2l",
        size: 0x0020,
        crc32: 0x5e1e_5788,
        offset: 0x0020,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "z19.7b",
        size: 0x0020,
        crc32: 0x03ee_3a96,
        offset: 0x0040,
        flags: RomFlags::OPTIONAL,
    },
];

static ZOAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: ZOAR_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: ZOAR_AUDIO },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: ZOAR_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x1800, fill_byte: 0x00, entries: ZOAR_GFX2 },
    RomRegionDesc { name: "gfx3", total_size: 0x3000, fill_byte: 0x00, entries: ZOAR_GFX3 },
    RomRegionDesc { name: "bg_map", total_size: 0x1000, fill_byte: 0x00, entries: ZOAR_BGMAP },
    RomRegionDesc { name: "proms", total_size: 0x0060, fill_byte: 0x00, entries: ZOAR_PROMS },
];

static ZOAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "zoar",
    parent: None,
    bios: None,
    description: "Zoar",
    year: "1982",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: SCREEN_256X240,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: ZOAR_REGIONS,
};

// --- disco (Disco No.1) ---

static DISCO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "disco.w5",
        size: 0x1000,
        crc32: 0xb2c8_7b78,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "disco.w4",
        size: 0x1000,
        crc32: 0xad70_40ee,
        offset: 0xb000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "disco.w3",
        size: 0x1000,
        crc32: 0x12fb_4f08,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "disco.w2",
        size: 0x1000,
        crc32: 0x73f6_fb2f,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "disco.w1",
        size: 0x1000,
        crc32: 0xee7b_536b,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "disco.w0",
        size: 0x1000,
        crc32: 0x7c26_e76b,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static DISCO_AUDIO: &[RomEntry] = &[RomEntry {
    name: "disco.w6",
    size: 0x1000,
    crc32: 0xd81e_781e,
    offset: 0xf000,
    flags: RomFlags::NONE,
}];

static DISCO_PROMS: &[RomEntry] = &[RomEntry {
    name: "disco.clr",
    size: 0x0020,
    crc32: 0xa393_f913,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static DISCO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: DISCO_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: DISCO_AUDIO },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: DISCO_PROMS },
];

static DISCO_DESC: RomSetDesc = RomSetDesc {
    shortname: "disco",
    parent: None,
    bios: None,
    description: "Disco No.1",
    year: "1982",
    manufacturer: "Data East",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DISCO_REGIONS,
};

// --- discof ---

static DISCOF_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "w5-f.1a",
        size: 0x1000,
        crc32: 0x9d53_c71c,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w4-f.2a",
        size: 0x1000,
        crc32: 0xc1f8_d747,
        offset: 0xb000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w3-f.4a",
        size: 0x1000,
        crc32: 0x9aad_d252,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w2-f.6a",
        size: 0x1000,
        crc32: 0xf131_a5bb,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w1-f.9a",
        size: 0x1000,
        crc32: 0xa6ce_9a19,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w0-f.9a",
        size: 0x1000,
        crc32: 0xb378_7a92,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static DISCOF_AUDIO: &[RomEntry] = &[RomEntry {
    name: "w6-.1b",
    size: 0x1000,
    crc32: 0xd81e_781e,
    offset: 0xf000,
    flags: RomFlags::NONE,
}];

static DISCOF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: DISCOF_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0xFF, entries: DISCOF_AUDIO },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: DISCO_PROMS },
];

static DISCOF_DESC: RomSetDesc = RomSetDesc {
    shortname: "discof",
    parent: Some("disco"),
    bios: None,
    description: "Disco No.1 (Rev.F)",
    year: "1982",
    manufacturer: "Data East",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DISCOF_REGIONS,
};

// --- dommy ---

static DOMMY_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "dommy.e01",
        size: 0x2000,
        crc32: 0x9ae0_64ed,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dommy.e11",
        size: 0x2000,
        crc32: 0x7c4f_ad5c,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dommy.e21",
        size: 0x2000,
        crc32: 0xcd1a_4d55,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static DOMMY_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "dommy.e50",
        size: 0x2000,
        crc32: 0x5e9d_b0a4,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dommy.e40",
        size: 0x2000,
        crc32: 0x4d1c_36fb,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dommy.e30",
        size: 0x2000,
        crc32: 0x4e68_bb12,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static DOMMY_PROMS: &[RomEntry] = &[
    // Loaded contiguously at 0x0000 and rotated left by 8 bytes at driver init to match MAME ROM_CONTINUE.
    RomEntry {
        name: "dommy.e70",
        size: 0x0020,
        crc32: 0x50c1_d86e,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dommy.e60",
        size: 0x0020,
        crc32: 0x24da_2b63,
        offset: 0x0020,
        flags: RomFlags::OPTIONAL,
    },
];

static DOMMY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: DOMMY_MAIN },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: DOMMY_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: DOMMY_PROMS },
];

static DOMMY_DESC: RomSetDesc = RomSetDesc {
    shortname: "dommy",
    parent: None,
    bios: None,
    description: "Dommy",
    year: "1983",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: DOMMY_REGIONS,
};

// --- scregg (Scrambled Egg) ---

static SCREGG_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "d00.e14",
        size: 0x1000,
        crc32: 0x2922_6d77,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d10.d14",
        size: 0x1000,
        crc32: 0xeb14_3880,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d20.c14",
        size: 0x1000,
        crc32: 0x4455_f262,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d30.b14",
        size: 0x1000,
        crc32: 0x044a_c5d2,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d40.a14",
        size: 0x1000,
        crc32: 0xb5a0_814a,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];

static SCREGG_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "d50.j12",
        size: 0x1000,
        crc32: 0xa485_c10c,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d60.j10",
        size: 0x1000,
        crc32: 0x1fd4_e539,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d70.h12",
        size: 0x1000,
        crc32: 0x8454_f4b2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d80.h10",
        size: 0x1000,
        crc32: 0x72bd_89ee,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d90.g12",
        size: 0x1000,
        crc32: 0xff3c_2894,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "da0.g10",
        size: 0x1000,
        crc32: 0x9c20_214a,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static SCREGG_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "dc0.c6",
        size: 0x0020,
        crc32: 0xff23_bdd6,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db1.b4",
        size: 0x0020,
        crc32: 0x7cc4_824b,
        offset: 0x0020,
        flags: RomFlags::OPTIONAL,
    },
];

static SCREGG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: SCREGG_MAIN },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: SCREGG_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: SCREGG_PROMS },
];

static SCREGG_DESC: RomSetDesc = RomSetDesc {
    shortname: "scregg",
    parent: None,
    bios: None,
    description: "Scrambled Egg",
    year: "1983",
    manufacturer: "Technos Japan",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: SCREGG_REGIONS,
};

// --- eggs ---

static EGGS_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "d0a.e14",
        size: 0x1000,
        crc32: 0x4e21_6f9d,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d1b.d14",
        size: 0x1000,
        crc32: 0x4edb_267f,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d2b.c14",
        size: 0x1000,
        crc32: 0x15a5_c48c,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d3a.b14",
        size: 0x1000,
        crc32: 0x5c11_c00e,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d4b.a14",
        size: 0x1000,
        crc32: 0x953f_af07,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];

static EGGS_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "d5a.j12",
        size: 0x1000,
        crc32: 0xce4a_2e46,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d6a.j10",
        size: 0x1000,
        crc32: 0xa1bc_affc,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d7a.h12",
        size: 0x1000,
        crc32: 0x9562_836d,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d8a.h10",
        size: 0x1000,
        crc32: 0x3cfb_3a8e,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "d9a.g12",
        size: 0x1000,
        crc32: 0x679f_8af7,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "daa.g10",
        size: 0x1000,
        crc32: 0x5b58_d3b5,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static EGGS_PROMS: &[RomEntry] = &[
    RomEntry {
        name: "dca.c6",
        size: 0x0020,
        crc32: 0xe840_8c81,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db1.b4",
        size: 0x0020,
        crc32: 0x7cc4_824b,
        offset: 0x0020,
        flags: RomFlags::OPTIONAL,
    },
];

static EGGS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: EGGS_MAIN },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: EGGS_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: EGGS_PROMS },
];

static EGGS_DESC: RomSetDesc = RomSetDesc {
    shortname: "eggs",
    parent: Some("scregg"),
    bios: None,
    description: "Eggs (USA)",
    year: "1983",
    manufacturer: "Technos Japan (Universal USA license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: EGGS_REGIONS,
};

// --- rockduck ---

static ROCKDUCK_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "rde.bin",
        size: 0x2000,
        crc32: 0x56e2_a030,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rdc.bin",
        size: 0x2000,
        crc32: 0x482d_9a0c,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rdb.bin",
        size: 0x2000,
        crc32: 0x9746_26f2,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static ROCKDUCK_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "rd3.rdg",
        size: 0x2000,
        crc32: 0x8a3f_1e53,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rd2.rdh",
        size: 0x2000,
        crc32: 0xe94e_673e,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rd1.rdj",
        size: 0x2000,
        crc32: 0x654a_fff2,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static ROCKDUCK_PROMS: &[RomEntry] = &[RomEntry {
    name: "eggs.c6",
    size: 0x0020,
    crc32: 0xe840_8c81,
    offset: 0x0000,
    flags: RomFlags::OPTIONAL.with(RomFlags::BAD_DUMP),
}];

static ROCKDUCK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: ROCKDUCK_MAIN },
    RomRegionDesc { name: "gfx1", total_size: 0x6000, fill_byte: 0x00, entries: ROCKDUCK_GFX1 },
    RomRegionDesc { name: "proms", total_size: 0x0040, fill_byte: 0x00, entries: ROCKDUCK_PROMS },
];

static ROCKDUCK_DESC: RomSetDesc = RomSetDesc {
    shortname: "rockduck",
    parent: None,
    bios: None,
    description: "Rock Duck (prototype?)",
    year: "1983",
    manufacturer: "Datel SAS",
    driver_id: DRIVER_ID,
    screen: SCREEN_240X240,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: ROCKDUCK_REGIONS,
};

/// All 16 ROM set descriptors for the `btime` hardware family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &BTIME_DESC,
    &BTIME2_DESC,
    &BTIME3_DESC,
    &BTIMEM_DESC,
    &LNC_DESC,
    &MMONKEY_DESC,
    &MMONKEYJ_DESC,
    &BRUBBER_DESC,
    &BNJ_DESC,
    &ZOAR_DESC,
    &DISCO_DESC,
    &DISCOF_DESC,
    &DOMMY_DESC,
    &SCREGG_DESC,
    &EGGS_DESC,
    &ROCKDUCK_DESC,
];
