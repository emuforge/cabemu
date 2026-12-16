//! Static ROM set manifests for the Irem `m107` arcade board family.
//!
//! Derived from MAME `src/mame/irem/m107.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static ROM_AIRASS_R0: &[RomEntry] = &[
    RomEntry {
        name: "f4-a-h0-etc.h0",
        size: 0x40000,
        crc32: 0x038F2CBD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-a-l0-etc.l0",
        size: 0x40000,
        crc32: 0xD3EB7842,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-a-h1-ss.h1",
        size: 0x20000,
        crc32: 0x4CB1C9AE,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-a-l1-ss.l1",
        size: 0x20000,
        crc32: 0x1DDD192D,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRASS_R1: &[RomEntry] = &[
    RomEntry {
        name: "f4-b-sh0-c.sh0",
        size: 0x10000,
        crc32: 0x31C05C0D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-b-sl0-c.sl0",
        size: 0x10000,
        crc32: 0x60A0D33A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRASS_R2: &[RomEntry] = &[
    RomEntry {
        name: "w45.c00",
        size: 0x100000,
        crc32: 0x2AAB419E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "w46.c10",
        size: 0x100000,
        crc32: 0xD6E5C910,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRASS_R3: &[RomEntry] = &[
    RomEntry {
        name: "w47.000",
        size: 0x100000,
        crc32: 0x72E1A253,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w48.010",
        size: 0x100000,
        crc32: 0x1746B7F6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w49.020",
        size: 0x100000,
        crc32: 0x17B5CAF2,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "w50.030",
        size: 0x100000,
        crc32: 0x63E4BEC3,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRASS_R4: &[RomEntry] = &[
    RomEntry {
        name: "f4-b-drh-.drh",
        size: 0x20000,
        crc32: 0x12001372,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-b-drl-.drl",
        size: 0x20000,
        crc32: 0x08CB7533,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRASS_R5: &[RomEntry] = &[RomEntry {
    name: "w96.da0",
    size: 0x80000,
    crc32: 0x7A493E2E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_AIRASS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_AIRASS_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_AIRASS_R1,
    },
    RomRegionDesc { name: "tiles", total_size: 0x200000, fill_byte: 0x00, entries: ROM_AIRASS_R2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_AIRASS_R3,
    },
    RomRegionDesc {
        name: "sprtable",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_AIRASS_R4,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_AIRASS_R5 },
];
/// ROM set descriptor for `airass` (Air Assault (World)).
pub static SET_AIRASS: RomSetDesc = RomSetDesc {
    shortname: "airass",
    parent: None,
    bios: None,
    description: "Air Assault (World)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m107",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_AIRASS,
};

static ROM_FIREBARR_R0: &[RomEntry] = &[
    RomEntry {
        name: "f4-a-h0-c.h0",
        size: 0x40000,
        crc32: 0x2AA5676E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-a-l0-c.l0",
        size: 0x40000,
        crc32: 0x42F75D59,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-a-h1-c.h1",
        size: 0x20000,
        crc32: 0xBB7F6968,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-a-l1-c.l1",
        size: 0x20000,
        crc32: 0x9D57EDD6,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_FIREBARR_R1: &[RomEntry] = &[
    RomEntry {
        name: "f4-b-sh0-b.sh0",
        size: 0x10000,
        crc32: 0x30A8E232,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-b-sl0-b.sl0",
        size: 0x10000,
        crc32: 0x204B5F1F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_FIREBARR_R2: &[RomEntry] = &[
    RomEntry {
        name: "f4-c00.c00",
        size: 0x80000,
        crc32: 0x50CAB384,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-c10.c10",
        size: 0x80000,
        crc32: 0x330C6DF2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-c01.c01",
        size: 0x80000,
        crc32: 0x12A698C8,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-c11.c11",
        size: 0x80000,
        crc32: 0x3F9ADD18,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_FIREBARR_R3: &[RomEntry] = &[
    RomEntry {
        name: "f4-000.000",
        size: 0x80000,
        crc32: 0x920DEEE9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-001.001",
        size: 0x80000,
        crc32: 0xE5725EAF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-010.010",
        size: 0x80000,
        crc32: 0x3505D185,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-011.011",
        size: 0x80000,
        crc32: 0x1912682F,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-020.020",
        size: 0x80000,
        crc32: 0xEC130B8E,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-021.021",
        size: 0x80000,
        crc32: 0x8DD384DC,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-030.030",
        size: 0x80000,
        crc32: 0x7E7B30CD,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-031.031",
        size: 0x80000,
        crc32: 0x83AC56C5,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_FIREBARR_R4: &[RomEntry] = &[
    RomEntry {
        name: "f4-b-drh-.drh",
        size: 0x20000,
        crc32: 0x12001372,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f4-b-drl-.drl",
        size: 0x20000,
        crc32: 0x08CB7533,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_FIREBARR_R5: &[RomEntry] = &[RomEntry {
    name: "f4-b-da0.da0",
    size: 0x80000,
    crc32: 0x7A493E2E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_FIREBARR: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_FIREBARR_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_FIREBARR_R1,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_FIREBARR_R2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_FIREBARR_R3,
    },
    RomRegionDesc {
        name: "sprtable",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_FIREBARR_R4,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_FIREBARR_R5 },
];
/// ROM set descriptor for `firebarr` (Fire Barrel (Japan)).
pub static SET_FIREBARR: RomSetDesc = RomSetDesc {
    shortname: "firebarr",
    parent: Some("airass"),
    bios: None,
    description: "Fire Barrel (Japan)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m107",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_FIREBARR,
};

static ROM_DSOCCR94_R0: &[RomEntry] = &[
    RomEntry {
        name: "a3-4p_h0-c-0.ic59",
        size: 0x40000,
        crc32: 0xD01D3FD7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3-4p_l0-c-0.ic61",
        size: 0x40000,
        crc32: 0x8AF0AFE2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_h1-c-0.ic60",
        size: 0x40000,
        crc32: 0x6109041B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_l1-c-0.ic62",
        size: 0x40000,
        crc32: 0x97A01F6B,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94_R1: &[RomEntry] = &[
    RomEntry {
        name: "a3-sh0-c-0.ic31",
        size: 0x10000,
        crc32: 0x23FE6FFC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3-sl0-c-0.ic37",
        size: 0x10000,
        crc32: 0x768132E5,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94_R2: &[RomEntry] = &[
    RomEntry {
        name: "ds_c00.ic29",
        size: 0x100000,
        crc32: 0x2D31D418,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ds_c10.ic28",
        size: 0x100000,
        crc32: 0x57F7BCD3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ds_c01.ic21",
        size: 0x100000,
        crc32: 0x9D31A464,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ds_c11.ic20",
        size: 0x100000,
        crc32: 0xA372E79F,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94_R3: &[RomEntry] = &[
    RomEntry {
        name: "ds_000.ic11",
        size: 0x100000,
        crc32: 0x366B3E29,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds_010.ic12",
        size: 0x100000,
        crc32: 0x28A4CC40,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds_020.ic13",
        size: 0x100000,
        crc32: 0x5A310F7F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds_030.ic14",
        size: 0x100000,
        crc32: 0x328B1F45,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_DSOCCR94_R4: &[RomEntry] = &[RomEntry {
    name: "ds_da0.ic24",
    size: 0x100000,
    crc32: 0x67FC52FD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DSOCCR94: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94_R1,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94_R2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x100000, fill_byte: 0x00, entries: ROM_DSOCCR94_R4 },
];
/// ROM set descriptor for `dsoccr94` (Dream Soccer '94 (World, M107 hardware)).
pub static SET_DSOCCR94: RomSetDesc = RomSetDesc {
    shortname: "dsoccr94",
    parent: None,
    bios: None,
    description: "Dream Soccer '94 (World, M107 hardware)",
    year: "1994",
    manufacturer: "Irem (Data East Corporation license)",
    driver_id: "m107",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DSOCCR94,
};

static ROM_DSOCCR94K_R0: &[RomEntry] = &[
    RomEntry {
        name: "ic59_h0.bin",
        size: 0x40000,
        crc32: 0x7B26D8A3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic61_l0.bin",
        size: 0x40000,
        crc32: 0xB13F0FF4,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic60_h1.bin",
        size: 0x40000,
        crc32: 0x6109041B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic62_l1.bin",
        size: 0x40000,
        crc32: 0x97A01F6B,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94K_R1: &[RomEntry] = &[
    RomEntry {
        name: "a3-sh0-c-0.ic31",
        size: 0x10000,
        crc32: 0x23FE6FFC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3-sl0-c-0.ic37",
        size: 0x10000,
        crc32: 0x768132E5,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94K_R2: &[RomEntry] = &[
    RomEntry {
        name: "ds_c00.ic29",
        size: 0x100000,
        crc32: 0x2D31D418,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ds_c10.ic28",
        size: 0x100000,
        crc32: 0x57F7BCD3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ds_c01.ic21",
        size: 0x100000,
        crc32: 0x9D31A464,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ds_c11.ic20",
        size: 0x100000,
        crc32: 0xA372E79F,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94K_R3: &[RomEntry] = &[
    RomEntry {
        name: "ds_000.ic11",
        size: 0x100000,
        crc32: 0x366B3E29,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds_010.ic12",
        size: 0x100000,
        crc32: 0x28A4CC40,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds_020.ic13",
        size: 0x100000,
        crc32: 0x5A310F7F,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ds_030.ic14",
        size: 0x100000,
        crc32: 0x328B1F45,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_DSOCCR94K_R4: &[RomEntry] = &[RomEntry {
    name: "ds_da0.ic24",
    size: 0x100000,
    crc32: 0x67FC52FD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DSOCCR94K: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94K_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94K_R1,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94K_R2,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94K_R3,
    },
    RomRegionDesc {
        name: "irem",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94K_R4,
    },
];
/// ROM set descriptor for `dsoccr94k` (Dream Soccer '94 (Korea, M107 hardware)).
pub static SET_DSOCCR94K: RomSetDesc = RomSetDesc {
    shortname: "dsoccr94k",
    parent: Some("dsoccr94"),
    bios: None,
    description: "Dream Soccer '94 (Korea, M107 hardware)",
    year: "1994",
    manufacturer: "Irem (Data East Corporation license)",
    driver_id: "m107",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DSOCCR94K,
};

static ROM_WPKSOC_R0: &[RomEntry] = &[
    RomEntry {
        name: "pk-h0-eur-d.h0",
        size: 0x40000,
        crc32: 0xB4917788,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-l0-eur-d.l0",
        size: 0x40000,
        crc32: 0x03816BAE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_WPKSOC_R1: &[RomEntry] = &[
    RomEntry {
        name: "pk-sh0.sh0",
        size: 0x10000,
        crc32: 0x1145998C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-sl0.sl0",
        size: 0x10000,
        crc32: 0x542EE1C7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_WPKSOC_R2: &[RomEntry] = &[
    RomEntry {
        name: "pk-c00-os.c00",
        size: 0x80000,
        crc32: 0x42AE3D73,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-c10-os.c10",
        size: 0x80000,
        crc32: 0x86ACF45C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-c01-os.c01",
        size: 0x80000,
        crc32: 0xB0D33F87,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-c11-os.c11",
        size: 0x80000,
        crc32: 0x19DE7D63,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_WPKSOC_R3: &[RomEntry] = &[
    RomEntry {
        name: "pk-000.000",
        size: 0x80000,
        crc32: 0x165CE027,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-001.001",
        size: 0x80000,
        crc32: 0xE2745147,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-010.010",
        size: 0x80000,
        crc32: 0x6C171B73,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-011.011",
        size: 0x80000,
        crc32: 0x471C0BF4,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-020.020",
        size: 0x80000,
        crc32: 0xC886DAD1,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-021.021",
        size: 0x80000,
        crc32: 0x91E877FF,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-030.030",
        size: 0x80000,
        crc32: 0x3390621C,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-031.031",
        size: 0x80000,
        crc32: 0x4D322804,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_WPKSOC_R4: &[RomEntry] = &[RomEntry {
    name: "pk-da0.da0",
    size: 0x80000,
    crc32: 0x26A34CF4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_WPKSOC: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_WPKSOC_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_WPKSOC_R1,
    },
    RomRegionDesc { name: "tiles", total_size: 0x200000, fill_byte: 0x00, entries: ROM_WPKSOC_R2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_WPKSOC_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x100000, fill_byte: 0x00, entries: ROM_WPKSOC_R4 },
];
/// ROM set descriptor for `wpksoc` (World PK Soccer).
pub static SET_WPKSOC: RomSetDesc = RomSetDesc {
    shortname: "wpksoc",
    parent: None,
    bios: None,
    description: "World PK Soccer",
    year: "1995",
    manufacturer: "Jaleco",
    driver_id: "m107",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_WPKSOC,
};

static ROM_KFTGOAL_R0: &[RomEntry] = &[
    RomEntry {
        name: "pk-h0-usa-d.h0",
        size: 0x40000,
        crc32: 0xAED4CDE0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-l0-usa-d.l0",
        size: 0x40000,
        crc32: 0x39FE30D2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KFTGOAL_R1: &[RomEntry] = &[
    RomEntry {
        name: "pk-sh0.sh0",
        size: 0x10000,
        crc32: 0x1145998C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-sl0.sl0",
        size: 0x10000,
        crc32: 0x542EE1C7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KFTGOAL_R2: &[RomEntry] = &[
    RomEntry {
        name: "pk-c00-os.c00",
        size: 0x80000,
        crc32: 0x42AE3D73,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-c10-os.c10",
        size: 0x80000,
        crc32: 0x86ACF45C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-c01-os.c01",
        size: 0x80000,
        crc32: 0xB0D33F87,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-c11-os.c11",
        size: 0x80000,
        crc32: 0x19DE7D63,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KFTGOAL_R3: &[RomEntry] = &[
    RomEntry {
        name: "pk-000-usa.000",
        size: 0x80000,
        crc32: 0x72E905AB,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-001-usa.001",
        size: 0x80000,
        crc32: 0xEEC4F43C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-010-usa.010",
        size: 0x80000,
        crc32: 0xB3339D73,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-011-usa.011",
        size: 0x80000,
        crc32: 0xBAB2B7CF,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-020-usa.020",
        size: 0x80000,
        crc32: 0x740A0BEF,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-021-usa.021",
        size: 0x80000,
        crc32: 0xF44208A6,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-030-usa.030",
        size: 0x80000,
        crc32: 0x8ECEEF50,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pk-031-usa.031",
        size: 0x80000,
        crc32: 0x8AA7DC04,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KFTGOAL_R4: &[RomEntry] = &[RomEntry {
    name: "pk-da0.da0",
    size: 0x80000,
    crc32: 0x26A34CF4,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROM_KFTGOAL_R5: &[RomEntry] = &[RomEntry {
    name: "st-m28c64c.eeprom",
    size: 0x2000,
    crc32: 0x8E0C8B7C,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static REGIONS_KFTGOAL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_KFTGOAL_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_KFTGOAL_R1,
    },
    RomRegionDesc { name: "tiles", total_size: 0x200000, fill_byte: 0x00, entries: ROM_KFTGOAL_R2 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_KFTGOAL_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x100000, fill_byte: 0x00, entries: ROM_KFTGOAL_R4 },
    RomRegionDesc { name: "eeprom", total_size: 0x2000, fill_byte: 0x00, entries: ROM_KFTGOAL_R5 },
];
/// ROM set descriptor for `kftgoal` (Kick for the Goal).
pub static SET_KFTGOAL: RomSetDesc = RomSetDesc {
    shortname: "kftgoal",
    parent: Some("wpksoc"),
    bios: None,
    description: "Kick for the Goal",
    year: "1994",
    manufacturer: "Jaleco",
    driver_id: "m107",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KFTGOAL,
};

/// All static ROM set descriptors for the Irem `m107` board family.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&SET_AIRASS, &SET_FIREBARR, &SET_DSOCCR94, &SET_DSOCCR94K, &SET_WPKSOC, &SET_KFTGOAL];
