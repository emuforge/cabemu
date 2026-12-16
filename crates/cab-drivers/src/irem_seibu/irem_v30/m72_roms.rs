//! Static ROM set manifests for the Irem `m72` arcade board family.
//!
//! Derived from MAME `src/mame/irem/m72.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static ROM_RTYPE_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-h0-b.1b",
        size: 0x10000,
        crc32: 0x591C7754,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l0-b.3b",
        size: 0x10000,
        crc32: 0xA1928DF0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-h1-b.1c",
        size: 0x10000,
        crc32: 0xA9D71ECA,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-h1-b.1c",
        size: 0x10000,
        crc32: 0xA9D71ECA,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l1-b.3c",
        size: 0x10000,
        crc32: 0x0DF3573D,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l1-b.3c",
        size: 0x10000,
        crc32: 0x0DF3573D,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPE_R1: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-00.1h",
        size: 0x10000,
        crc32: 0xDAD53BC0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-10.1k",
        size: 0x10000,
        crc32: 0xD6A66298,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-20.3h",
        size: 0x10000,
        crc32: 0xFC247C8A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-30.3k",
        size: 0x10000,
        crc32: 0xEB02A1CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x78000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-a0.ic20",
        size: 0x8000,
        crc32: 0x4E212FB0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a1.ic22",
        size: 0x8000,
        crc32: 0x8A65BDFF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a2.ic20",
        size: 0x8000,
        crc32: 0x5A4AE5B9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a3.ic23",
        size: 0x8000,
        crc32: 0x73327606,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-b0.ic26",
        size: 0x8000,
        crc32: 0xA7B17491,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b1.ic27",
        size: 0x8000,
        crc32: 0xB9709686,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b2.ic25",
        size: 0x8000,
        crc32: 0x433B229A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b3.ic24",
        size: 0x8000,
        crc32: 0xAD89B072,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE_R4: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_RTYPE_R5: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_r-3a-.3a",
        size: 0x117,
        crc32: 0x055AF779,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPE: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_RTYPE_R0 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_RTYPE_R1 },
    RomRegionDesc { name: "tiles0", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPE_R2 },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPE_R3 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_RTYPE_R4 },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0x00, entries: ROM_RTYPE_R5 },
];
/// ROM set descriptor for `rtype` (R-Type (World)).
pub static SET_RTYPE: RomSetDesc = RomSetDesc {
    shortname: "rtype",
    parent: None,
    bios: None,
    description: "R-Type (World)",
    year: "1987",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPE,
};

static ROM_RTYPEJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-h0-.1b",
        size: 0x10000,
        crc32: 0xC2940DF2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l0-.3b",
        size: 0x10000,
        crc32: 0x858CC0F6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-h1-.1c",
        size: 0x10000,
        crc32: 0x5BCEDEDA,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-h1-.1c",
        size: 0x10000,
        crc32: 0x5BCEDEDA,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l1-.3c",
        size: 0x10000,
        crc32: 0x4821141C,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l1-.3c",
        size: 0x10000,
        crc32: 0x4821141C,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPEJ_R1: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-00.1h",
        size: 0x10000,
        crc32: 0xDAD53BC0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-10.1k",
        size: 0x10000,
        crc32: 0xD6A66298,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-20.3h",
        size: 0x10000,
        crc32: 0xFC247C8A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-30.3k",
        size: 0x10000,
        crc32: 0xEB02A1CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x78000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-a0.ic20",
        size: 0x8000,
        crc32: 0x4E212FB0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a1.ic22",
        size: 0x8000,
        crc32: 0x8A65BDFF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a2.ic20",
        size: 0x8000,
        crc32: 0x5A4AE5B9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a3.ic23",
        size: 0x8000,
        crc32: 0x73327606,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-b0.ic26",
        size: 0x8000,
        crc32: 0xA7B17491,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b1.ic27",
        size: 0x8000,
        crc32: 0xB9709686,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b2.ic25",
        size: 0x8000,
        crc32: 0x433B229A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b3.ic24",
        size: 0x8000,
        crc32: 0xAD89B072,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEJ_R4: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_RTYPEJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_r-3a-.3a",
        size: 0x117,
        crc32: 0x055AF779,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPEJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPEJ_R0,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_RTYPEJ_R1 },
    RomRegionDesc { name: "tiles0", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEJ_R2 },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEJ_R3 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_RTYPEJ_R4 },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0x00, entries: ROM_RTYPEJ_R5 },
];
/// ROM set descriptor for `rtypej` (R-Type (Japan)).
pub static SET_RTYPEJ: RomSetDesc = RomSetDesc {
    shortname: "rtypej",
    parent: Some("rtype"),
    bios: None,
    description: "R-Type (Japan)",
    year: "1987",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPEJ,
};

static ROM_RTYPEJP_R0: &[RomEntry] = &[
    RomEntry {
        name: "db_b1.1b",
        size: 0x10000,
        crc32: 0xC1865141,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_a1.3b",
        size: 0x10000,
        crc32: 0x5AD2BD90,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_b2.1c",
        size: 0x10000,
        crc32: 0xB4F6407E,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_b2.1c",
        size: 0x10000,
        crc32: 0xB4F6407E,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_a2.3c",
        size: 0x10000,
        crc32: 0x6098D86F,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_a2.3c",
        size: 0x10000,
        crc32: 0x6098D86F,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPEJP_R1: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-00.1h",
        size: 0x10000,
        crc32: 0xDAD53BC0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-10.1k",
        size: 0x10000,
        crc32: 0xD6A66298,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-20.3h",
        size: 0x10000,
        crc32: 0xFC247C8A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-30.3k",
        size: 0x10000,
        crc32: 0xEB02A1CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x78000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEJP_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-a0.ic20",
        size: 0x8000,
        crc32: 0x4E212FB0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a1.ic22",
        size: 0x8000,
        crc32: 0x8A65BDFF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a2.ic20",
        size: 0x8000,
        crc32: 0x5A4AE5B9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a3.ic23",
        size: 0x8000,
        crc32: 0x73327606,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEJP_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-b0.ic26",
        size: 0x8000,
        crc32: 0xA7B17491,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b1.ic27",
        size: 0x8000,
        crc32: 0xB9709686,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b2.ic25",
        size: 0x8000,
        crc32: 0x433B229A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b3.ic24",
        size: 0x8000,
        crc32: 0xAD89B072,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEJP_R4: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_RTYPEJP_R5: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_r-3a-.3a",
        size: 0x117,
        crc32: 0x055AF779,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPEJP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPEJP_R0,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_RTYPEJP_R1,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEJP_R2 },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEJP_R3 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_RTYPEJP_R4 },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0x00, entries: ROM_RTYPEJP_R5 },
];
/// ROM set descriptor for `rtypejp` (R-Type (Japan prototype)).
pub static SET_RTYPEJP: RomSetDesc = RomSetDesc {
    shortname: "rtypejp",
    parent: Some("rtype"),
    bios: None,
    description: "R-Type (Japan prototype)",
    year: "1987",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPEJP,
};

static ROM_RTYPEU_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-h0-a.1b",
        size: 0x10000,
        crc32: 0x36008A4E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l0-a.3b",
        size: 0x10000,
        crc32: 0x4AAA668E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-h1-a.1c",
        size: 0x10000,
        crc32: 0x7EBB2A53,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-h1-a.1c",
        size: 0x10000,
        crc32: 0x7EBB2A53,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l1-a.3c",
        size: 0x10000,
        crc32: 0xC28B103B,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_r-l1-a.3c",
        size: 0x10000,
        crc32: 0xC28B103B,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPEU_R1: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-00.1h",
        size: 0x10000,
        crc32: 0xDAD53BC0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-10.1k",
        size: 0x10000,
        crc32: 0xD6A66298,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-20.3h",
        size: 0x10000,
        crc32: 0xFC247C8A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-30.3k",
        size: 0x10000,
        crc32: 0xEB02A1CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x78000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEU_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-a0.ic20",
        size: 0x8000,
        crc32: 0x4E212FB0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a1.ic22",
        size: 0x8000,
        crc32: 0x8A65BDFF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a2.ic20",
        size: 0x8000,
        crc32: 0x5A4AE5B9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a3.ic23",
        size: 0x8000,
        crc32: 0x73327606,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEU_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-b0.ic26",
        size: 0x8000,
        crc32: 0xA7B17491,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b1.ic27",
        size: 0x8000,
        crc32: 0xB9709686,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b2.ic25",
        size: 0x8000,
        crc32: 0x433B229A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b3.ic24",
        size: 0x8000,
        crc32: 0xAD89B072,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEU_R4: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_RTYPEU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_r-3a-.3a",
        size: 0x117,
        crc32: 0x055AF779,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPEU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPEU_R0,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_RTYPEU_R1 },
    RomRegionDesc { name: "tiles0", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEU_R2 },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEU_R3 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_RTYPEU_R4 },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0x00, entries: ROM_RTYPEU_R5 },
];
/// ROM set descriptor for `rtypeu` (R-Type (US)).
pub static SET_RTYPEU: RomSetDesc = RomSetDesc {
    shortname: "rtypeu",
    parent: Some("rtype"),
    bios: None,
    description: "R-Type (US)",
    year: "1987",
    manufacturer: "Irem (Nintendo of America license)",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPEU,
};

static ROM_RTYPEB_R0: &[RomEntry] = &[
    RomEntry {
        name: "7.512",
        size: 0x10000,
        crc32: 0xEACC8024,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "1.512",
        size: 0x10000,
        crc32: 0x2E5FE27B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "8.512",
        size: 0x10000,
        crc32: 0x22CC4950,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "8.512",
        size: 0x10000,
        crc32: 0x22CC4950,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2.512",
        size: 0x10000,
        crc32: 0xADA7B90E,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2.512",
        size: 0x10000,
        crc32: 0xADA7B90E,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPEB_R1: &[RomEntry] = &[
    RomEntry {
        name: "rt_r-00.1h",
        size: 0x10000,
        crc32: 0xDAD53BC0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-01.1j",
        size: 0x8000,
        crc32: 0x5E441E7F,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-10.1k",
        size: 0x10000,
        crc32: 0xD6A66298,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-11.1l",
        size: 0x8000,
        crc32: 0x791DF4F8,
        offset: 0x38000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-20.3h",
        size: 0x10000,
        crc32: 0xFC247C8A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-21.3j",
        size: 0x8000,
        crc32: 0xED793841,
        offset: 0x58000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-30.3k",
        size: 0x10000,
        crc32: 0xEB02A1CB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_r-31.3l",
        size: 0x8000,
        crc32: 0x8558355D,
        offset: 0x78000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEB_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-a0.ic20",
        size: 0x8000,
        crc32: 0x4E212FB0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a1.ic22",
        size: 0x8000,
        crc32: 0x8A65BDFF,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a2.ic20",
        size: 0x8000,
        crc32: 0x5A4AE5B9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-a3.ic23",
        size: 0x8000,
        crc32: 0x73327606,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEB_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt_b-b0.ic26",
        size: 0x8000,
        crc32: 0xA7B17491,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b1.ic27",
        size: 0x8000,
        crc32: 0xB9709686,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b2.ic25",
        size: 0x8000,
        crc32: 0x433B229A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_b-b3.ic24",
        size: 0x8000,
        crc32: 0xAD89B072,
        offset: 0x18000,
        flags: RomFlags::NONE,
    },
];
static REGIONS_RTYPEB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPEB_R0,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_RTYPEB_R1 },
    RomRegionDesc { name: "tiles0", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEB_R2 },
    RomRegionDesc { name: "tiles1", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPEB_R3 },
];
/// ROM set descriptor for `rtypeb` (R-Type (World bootleg)).
pub static SET_RTYPEB: RomSetDesc = RomSetDesc {
    shortname: "rtypeb",
    parent: Some("rtype"),
    bios: None,
    description: "R-Type (World bootleg)",
    year: "1987",
    manufacturer: "bootleg",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPEB,
};

static ROM_BCHOPPER_R0: &[RomEntry] = &[
    RomEntry {
        name: "mh_c-h0-b.ic40",
        size: 0x10000,
        crc32: 0xF2FEAB16,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l0-b.ic37",
        size: 0x10000,
        crc32: 0x9F887096,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-h1-b.ic41",
        size: 0x10000,
        crc32: 0xA995D64F,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l1-b.ic36",
        size: 0x10000,
        crc32: 0x41DDA999,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-h3-b.ic43",
        size: 0x10000,
        crc32: 0xAB9451CA,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-h3-b.ic43",
        size: 0x10000,
        crc32: 0xAB9451CA,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l3-b.ic34",
        size: 0x10000,
        crc32: 0x11562221,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l3-b.ic34",
        size: 0x10000,
        crc32: 0x11562221,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BCHOPPER_R1: &[RomEntry] = &[RomEntry {
    name: "mh_c-pr-b.ic1",
    size: 0x1000,
    crc32: 0x9D201FEA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BCHOPPER_R2: &[RomEntry] = &[
    RomEntry {
        name: "mh_c-00-a.ic53",
        size: 0x10000,
        crc32: 0xF6E6E660,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-01-b.ic52",
        size: 0x10000,
        crc32: 0x708CDD37,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-10-a.ic51",
        size: 0x10000,
        crc32: 0x292C8520,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-11-b.ic50",
        size: 0x10000,
        crc32: 0x20904CF3,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-20-a.ic49",
        size: 0x10000,
        crc32: 0x1AB50C23,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-21-b.ic48",
        size: 0x10000,
        crc32: 0xC823D34C,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-30-a.ic47",
        size: 0x10000,
        crc32: 0x11F6C56B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-31-b.ic46",
        size: 0x10000,
        crc32: 0x23134EC5,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_BCHOPPER_R3: &[RomEntry] = &[
    RomEntry {
        name: "mh_b-a0-b.ic21",
        size: 0x10000,
        crc32: 0xE46ED7BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-a1-b.ic22",
        size: 0x10000,
        crc32: 0x590605FF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-a2-b.ic20",
        size: 0x10000,
        crc32: 0xF8158226,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-a3-b.ic23",
        size: 0x10000,
        crc32: 0x0F07B9B7,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_BCHOPPER_R4: &[RomEntry] = &[
    RomEntry {
        name: "mh_b-b0-.ic26",
        size: 0x10000,
        crc32: 0xB5B95776,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-b1-.ic27",
        size: 0x10000,
        crc32: 0x74CA16EE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-b2-.ic25",
        size: 0x10000,
        crc32: 0xB82CCA04,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-b3-.ic24",
        size: 0x10000,
        crc32: 0xA7AFC920,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_BCHOPPER_R5: &[RomEntry] = &[RomEntry {
    name: "mh_c-v0-b.ic44",
    size: 0x10000,
    crc32: 0xD0C27E58,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BCHOPPER_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_BCHOPPER_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mh-c-3f-.ic13",
        size: 0x117,
        crc32: 0x2D774E1E,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_BCHOPPER: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_BCHOPPER_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_BCHOPPER_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_BCHOPPER_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_BCHOPPER_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_BCHOPPER_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_BCHOPPER_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_BCHOPPER_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_BCHOPPER_R7 },
];
/// ROM set descriptor for `bchopper` (Battle Chopper (World)).
pub static SET_BCHOPPER: RomSetDesc = RomSetDesc {
    shortname: "bchopper",
    parent: None,
    bios: None,
    description: "Battle Chopper (World)",
    year: "1987",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_BCHOPPER,
};

static ROM_MRHELI_R0: &[RomEntry] = &[
    RomEntry {
        name: "mh_c-h0-.ic40",
        size: 0x10000,
        crc32: 0xE2CA5646,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l0-.ic37",
        size: 0x10000,
        crc32: 0x643E23CD,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-h1-.ic41",
        size: 0x10000,
        crc32: 0x8974E84D,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l1-.ic36",
        size: 0x10000,
        crc32: 0x5F8BDA69,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-h3-.ic43",
        size: 0x10000,
        crc32: 0x143F596E,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-h3-.ic43",
        size: 0x10000,
        crc32: 0x143F596E,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l3-.ic34",
        size: 0x10000,
        crc32: 0xC0982536,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mh_c-l3-.ic34",
        size: 0x10000,
        crc32: 0xC0982536,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MRHELI_R1: &[RomEntry] = &[RomEntry {
    name: "mh_c-pr-.ic1",
    size: 0x1000,
    crc32: 0x897DC4EE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MRHELI_R2: &[RomEntry] = &[
    RomEntry {
        name: "mh_c-00.ic53",
        size: 0x20000,
        crc32: 0xDEC4E121,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-10.ic51",
        size: 0x20000,
        crc32: 0x7AAA151E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-20.ic49",
        size: 0x20000,
        crc32: 0xEAE0DE74,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_c-30.ic47",
        size: 0x20000,
        crc32: 0x01D5052F,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_MRHELI_R3: &[RomEntry] = &[
    RomEntry {
        name: "mh_b-a0.ic21",
        size: 0x10000,
        crc32: 0x6A0DB256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-a1.ic22",
        size: 0x10000,
        crc32: 0x14EC9795,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-a2.ic20",
        size: 0x10000,
        crc32: 0xDFCB510E,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-a3.ic23",
        size: 0x10000,
        crc32: 0x957E329B,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_MRHELI_R4: &[RomEntry] = &[
    RomEntry {
        name: "mh_b-b0-.ic26",
        size: 0x10000,
        crc32: 0xB5B95776,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-b1-.ic27",
        size: 0x10000,
        crc32: 0x74CA16EE,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-b2-.ic25",
        size: 0x10000,
        crc32: 0xB82CCA04,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mh_b-b3-.ic24",
        size: 0x10000,
        crc32: 0xA7AFC920,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_MRHELI_R5: &[RomEntry] = &[RomEntry {
    name: "mh_c-v0-b.ic44",
    size: 0x10000,
    crc32: 0xD0C27E58,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MRHELI_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_MRHELI_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mh-c-3f-.ic13",
        size: 0x117,
        crc32: 0x2D774E1E,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MRHELI: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MRHELI_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_MRHELI_R1 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_MRHELI_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_MRHELI_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_MRHELI_R4 },
    RomRegionDesc { name: "samples", total_size: 0x10000, fill_byte: 0x00, entries: ROM_MRHELI_R5 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_MRHELI_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_MRHELI_R7 },
];
/// ROM set descriptor for `mrheli` (Mr. HELI no Daibouken (Japan)).
pub static SET_MRHELI: RomSetDesc = RomSetDesc {
    shortname: "mrheli",
    parent: Some("bchopper"),
    bios: None,
    description: "Mr. HELI no Daibouken (Japan)",
    year: "1987",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MRHELI,
};

static ROM_NSPIRIT_R0: &[RomEntry] = &[
    RomEntry {
        name: "nin_c-h0-b.ic40",
        size: 0x10000,
        crc32: 0x035692FA,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l0-b.ic37",
        size: 0x10000,
        crc32: 0x9A405898,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h1-.ic41",
        size: 0x10000,
        crc32: 0xCBC10586,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l1-.ic36",
        size: 0x10000,
        crc32: 0xB75C9A4D,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h2-.ic42",
        size: 0x10000,
        crc32: 0x8AD818FA,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l2-.ic35",
        size: 0x10000,
        crc32: 0xC52CA78C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h3-b.ic43",
        size: 0x10000,
        crc32: 0x501104EF,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h3-b.ic43",
        size: 0x10000,
        crc32: 0x501104EF,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l3-b.ic34",
        size: 0x10000,
        crc32: 0xFD7408B8,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l3-b.ic34",
        size: 0x10000,
        crc32: 0xFD7408B8,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_NSPIRIT_R1: &[RomEntry] = &[RomEntry {
    name: "nin_c-pr-b.ic1",
    size: 0x1000,
    crc32: 0x0F7B2713,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NSPIRIT_R2: &[RomEntry] = &[
    RomEntry {
        name: "nin-r00.ic53",
        size: 0x20000,
        crc32: 0x5F61D30B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin-r10.ic51",
        size: 0x20000,
        crc32: 0x0CAAD107,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin-r20.ic49",
        size: 0x20000,
        crc32: 0xEF3617D3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin-r30.ic47",
        size: 0x20000,
        crc32: 0x175D2A24,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_NSPIRIT_R3: &[RomEntry] = &[
    RomEntry {
        name: "nin_b-a0.ic21",
        size: 0x10000,
        crc32: 0x63F8F658,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin_b-a1.ic22",
        size: 0x10000,
        crc32: 0x75EB8306,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin_b-a2.ic20",
        size: 0x10000,
        crc32: 0xDF532172,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin_b-a3.ic23",
        size: 0x10000,
        crc32: 0x4DEDD64C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_NSPIRIT_R4: &[RomEntry] = &[
    RomEntry {
        name: "b0.ic26",
        size: 0x10000,
        crc32: 0x1B0E08A6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1.ic27",
        size: 0x10000,
        crc32: 0x728727F0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2.ic25",
        size: 0x10000,
        crc32: 0xF87EFD75,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.ic24",
        size: 0x10000,
        crc32: 0x98856CB4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_NSPIRIT_R5: &[RomEntry] = &[RomEntry {
    name: "nin-v0.ic44",
    size: 0x10000,
    crc32: 0xA32E8CAF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NSPIRIT_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_NSPIRIT_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "nin-c-3f.ic13",
        size: 0x117,
        crc32: 0xD1F3A2E2,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_NSPIRIT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_NSPIRIT_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_NSPIRIT_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_NSPIRIT_R2,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_NSPIRIT_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_NSPIRIT_R4 },
    RomRegionDesc {
        name: "samples",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_NSPIRIT_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_NSPIRIT_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_NSPIRIT_R7 },
];
/// ROM set descriptor for `nspirit` (Ninja Spirit (World)).
pub static SET_NSPIRIT: RomSetDesc = RomSetDesc {
    shortname: "nspirit",
    parent: None,
    bios: None,
    description: "Ninja Spirit (World)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_NSPIRIT,
};

static ROM_NSPIRITJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "nin_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x8603FAB2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l0-.ic37",
        size: 0x10000,
        crc32: 0xE520FA35,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h1-.ic41",
        size: 0x10000,
        crc32: 0xCBC10586,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l1-.ic36",
        size: 0x10000,
        crc32: 0xB75C9A4D,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h2-.ic42",
        size: 0x10000,
        crc32: 0x8AD818FA,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l2-.ic35",
        size: 0x10000,
        crc32: 0xC52CA78C,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h3-.ic43",
        size: 0x10000,
        crc32: 0x95B63A61,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-h3-.ic43",
        size: 0x10000,
        crc32: 0x95B63A61,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l3-.ic34",
        size: 0x10000,
        crc32: 0xE754A87A,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "nin_c-l3-.ic34",
        size: 0x10000,
        crc32: 0xE754A87A,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_NSPIRITJ_R1: &[RomEntry] = &[RomEntry {
    name: "nin_c-pr-.ic1",
    size: 0x1000,
    crc32: 0x802D440A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NSPIRITJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "nin-r00.ic53",
        size: 0x20000,
        crc32: 0x5F61D30B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin-r10.ic51",
        size: 0x20000,
        crc32: 0x0CAAD107,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin-r20.ic49",
        size: 0x20000,
        crc32: 0xEF3617D3,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin-r30.ic47",
        size: 0x20000,
        crc32: 0x175D2A24,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_NSPIRITJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "nin_b-a0.ic21",
        size: 0x10000,
        crc32: 0x63F8F658,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin_b-a1.ic22",
        size: 0x10000,
        crc32: 0x75EB8306,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin_b-a2.ic20",
        size: 0x10000,
        crc32: 0xDF532172,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nin_b-a3.ic23",
        size: 0x10000,
        crc32: 0x4DEDD64C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_NSPIRITJ_R4: &[RomEntry] = &[
    RomEntry {
        name: "b0.ic26",
        size: 0x10000,
        crc32: 0x1B0E08A6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1.ic27",
        size: 0x10000,
        crc32: 0x728727F0,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2.ic25",
        size: 0x10000,
        crc32: 0xF87EFD75,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.ic24",
        size: 0x10000,
        crc32: 0x98856CB4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_NSPIRITJ_R5: &[RomEntry] = &[RomEntry {
    name: "nin-v0.ic44",
    size: 0x10000,
    crc32: 0xA32E8CAF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NSPIRITJ_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_NSPIRITJ_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "nin-c-3f.ic13",
        size: 0x117,
        crc32: 0xD1F3A2E2,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_NSPIRITJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_NSPIRITJ_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_NSPIRITJ_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_NSPIRITJ_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_NSPIRITJ_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_NSPIRITJ_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_NSPIRITJ_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_NSPIRITJ_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_NSPIRITJ_R7 },
];
/// ROM set descriptor for `nspiritj` (Saigo no Nindou (Japan)).
pub static SET_NSPIRITJ: RomSetDesc = RomSetDesc {
    shortname: "nspiritj",
    parent: Some("nspirit"),
    bios: None,
    description: "Saigo no Nindou (Japan)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_NSPIRITJ,
};

static ROM_IMGFIGHT_R0: &[RomEntry] = &[
    RomEntry {
        name: "if_c-h0-a.ic40",
        size: 0x10000,
        crc32: 0xF5C94464,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-l0-a.ic37",
        size: 0x10000,
        crc32: 0x87C534FE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-h3-.ic43",
        size: 0x20000,
        crc32: 0xEA030541,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-h3-.ic43",
        size: 0x20000,
        crc32: 0xEA030541,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-l3-.ic34",
        size: 0x20000,
        crc32: 0xC66AE348,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-l3-.ic34",
        size: 0x20000,
        crc32: 0xC66AE348,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_IMGFIGHT_R1: &[RomEntry] = &[RomEntry {
    name: "if_c-pr-a.ic1",
    size: 0x1000,
    crc32: 0x55F10458,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_IMGFIGHT_R2: &[RomEntry] = &[
    RomEntry {
        name: "if-c-00.ic53",
        size: 0x20000,
        crc32: 0x745E6638,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if-c-10.ic51",
        size: 0x20000,
        crc32: 0xB7108449,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if-c-20.ic49",
        size: 0x20000,
        crc32: 0xAEF33CBA,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if-c-30.ic47",
        size: 0x20000,
        crc32: 0x1F98E695,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHT_R3: &[RomEntry] = &[
    RomEntry {
        name: "if_b-a0.ic21",
        size: 0x10000,
        crc32: 0x34EE2D77,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-a1.ic22",
        size: 0x10000,
        crc32: 0x6BD2845B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-a2.ic20",
        size: 0x10000,
        crc32: 0x090D50E5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-a3.ic23",
        size: 0x10000,
        crc32: 0x3A8E3083,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHT_R4: &[RomEntry] = &[
    RomEntry {
        name: "if_b-b0.ic26",
        size: 0x10000,
        crc32: 0xB425C829,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-b1.ic27",
        size: 0x10000,
        crc32: 0xE9BFE23E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-b2.ic25",
        size: 0x10000,
        crc32: 0x256E50F2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-b3.ic24",
        size: 0x10000,
        crc32: 0x4C682785,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHT_R5: &[RomEntry] = &[
    RomEntry {
        name: "if_c-v0.ic44",
        size: 0x10000,
        crc32: 0xCB64A194,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_c-v1.ic45",
        size: 0x10000,
        crc32: 0x45B68BF5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHT_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_IMGFIGHT_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "if-c-3f-.ic13",
        size: 0x117,
        crc32: 0x2D774E1E,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_IMGFIGHT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHT_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_IMGFIGHT_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHT_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHT_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHT_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHT_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_IMGFIGHT_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_IMGFIGHT_R7 },
];
/// ROM set descriptor for `imgfight` (Image Fight (World)).
pub static SET_IMGFIGHT: RomSetDesc = RomSetDesc {
    shortname: "imgfight",
    parent: None,
    bios: None,
    description: "Image Fight (World)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_IMGFIGHT,
};

static ROM_IMGFIGHTJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "if_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x592D2D80,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-l0-.ic37",
        size: 0x10000,
        crc32: 0x61F89056,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-h3-.ic43",
        size: 0x20000,
        crc32: 0xEA030541,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-h3-.ic43",
        size: 0x20000,
        crc32: 0xEA030541,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-l3-.ic34",
        size: 0x20000,
        crc32: 0xC66AE348,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "if_c-l3-.ic34",
        size: 0x20000,
        crc32: 0xC66AE348,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_IMGFIGHTJ_R1: &[RomEntry] = &[RomEntry {
    name: "if_c-pr-.ic1",
    size: 0x1000,
    crc32: 0xEF0D5098,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_IMGFIGHTJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "if-c-00.ic53",
        size: 0x20000,
        crc32: 0x745E6638,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if-c-10.ic51",
        size: 0x20000,
        crc32: 0xB7108449,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if-c-20.ic49",
        size: 0x20000,
        crc32: 0xAEF33CBA,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if-c-30.ic47",
        size: 0x20000,
        crc32: 0x1F98E695,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHTJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "if_b-a0.ic21",
        size: 0x10000,
        crc32: 0x34EE2D77,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-a1.ic22",
        size: 0x10000,
        crc32: 0x6BD2845B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-a2.ic20",
        size: 0x10000,
        crc32: 0x090D50E5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-a3.ic23",
        size: 0x10000,
        crc32: 0x3A8E3083,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHTJ_R4: &[RomEntry] = &[
    RomEntry {
        name: "if_b-b0.ic26",
        size: 0x10000,
        crc32: 0xB425C829,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-b1.ic27",
        size: 0x10000,
        crc32: 0xE9BFE23E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-b2.ic25",
        size: 0x10000,
        crc32: 0x256E50F2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_b-b3.ic24",
        size: 0x10000,
        crc32: 0x4C682785,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHTJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "if_c-v0.ic44",
        size: 0x10000,
        crc32: 0xCB64A194,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "if_c-v1.ic45",
        size: 0x10000,
        crc32: 0x45B68BF5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHTJ_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_IMGFIGHTJ_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "if-c-3f-.ic13",
        size: 0x117,
        crc32: 0x2D774E1E,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_IMGFIGHTJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJ_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_IMGFIGHTJ_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJ_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJ_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJ_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJ_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_IMGFIGHTJ_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_IMGFIGHTJ_R7 },
];
/// ROM set descriptor for `imgfightj` (Image Fight (Japan)).
pub static SET_IMGFIGHTJ: RomSetDesc = RomSetDesc {
    shortname: "imgfightj",
    parent: Some("imgfight"),
    bios: None,
    description: "Image Fight (Japan)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_IMGFIGHTJ,
};

static ROM_IMGFIGHTJB_R0: &[RomEntry] = &[
    RomEntry {
        name: "ic108.9b",
        size: 0x10000,
        crc32: 0x592D2D80,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic89.7b",
        size: 0x10000,
        crc32: 0x61F89056,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic111.9e",
        size: 0x10000,
        crc32: 0x6AAE3A46,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic111.9e",
        size: 0x10000,
        crc32: 0x6AAE3A46,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic110.9d",
        size: 0x10000,
        crc32: 0x0E0AEFCD,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic110.9d",
        size: 0x10000,
        crc32: 0x0E0AEFCD,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic92.7e",
        size: 0x10000,
        crc32: 0x38FCE272,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic92.7e",
        size: 0x10000,
        crc32: 0x38FCE272,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic91.7d",
        size: 0x10000,
        crc32: 0xD69C0722,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic91.7d",
        size: 0x10000,
        crc32: 0xD69C0722,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_IMGFIGHTJB_R1: &[RomEntry] = &[RomEntry {
    name: "25.ic27.2l",
    size: 0x2000,
    crc32: 0xD83359A2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_IMGFIGHTJB_R2: &[RomEntry] = &[
    RomEntry {
        name: "ic96.7k",
        size: 0x10000,
        crc32: 0xD4FEBB03,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic97.7l",
        size: 0x10000,
        crc32: 0x973D7BBC,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic115.9k",
        size: 0x10000,
        crc32: 0x2328880B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic116.9l",
        size: 0x10000,
        crc32: 0x6DA001EA,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic94.7h",
        size: 0x10000,
        crc32: 0x92BC7FDA,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic95.7j",
        size: 0x10000,
        crc32: 0xE63A5918,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic113.9h",
        size: 0x10000,
        crc32: 0x27CAEC8E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic114.9j",
        size: 0x10000,
        crc32: 0x1933EB65,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHTJB_R3: &[RomEntry] = &[
    RomEntry {
        name: "ic30.3d",
        size: 0x10000,
        crc32: 0x34EE2D77,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic31.3e",
        size: 0x10000,
        crc32: 0x6BD2845B,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic29.3c",
        size: 0x10000,
        crc32: 0x090D50E5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic32.3f",
        size: 0x10000,
        crc32: 0x3A8E3083,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHTJB_R4: &[RomEntry] = &[
    RomEntry {
        name: "ic35.3k",
        size: 0x10000,
        crc32: 0xB425C829,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic36.3l",
        size: 0x10000,
        crc32: 0xE9BFE23E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic34.3j",
        size: 0x10000,
        crc32: 0x256E50F2,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic33.3h",
        size: 0x10000,
        crc32: 0x4C682785,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_IMGFIGHTJB_R5: &[RomEntry] = &[
    RomEntry {
        name: "ic28.lower.2n",
        size: 0x10000,
        crc32: 0xCB64A194,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic28.upper.2n",
        size: 0x10000,
        crc32: 0x45B68BF5,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static REGIONS_IMGFIGHTJB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJB_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x2000, fill_byte: 0x00, entries: ROM_IMGFIGHTJB_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJB_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJB_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJB_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_IMGFIGHTJB_R5,
    },
];
/// ROM set descriptor for `imgfightjb` (Image Fight (Japan, bootleg)).
pub static SET_IMGFIGHTJB: RomSetDesc = RomSetDesc {
    shortname: "imgfightjb",
    parent: Some("imgfight"),
    bios: None,
    description: "Image Fight (Japan, bootleg)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_IMGFIGHTJB,
};

static ROM_LOHT_R0: &[RomEntry] = &[
    RomEntry {
        name: "tom_c-h0-b.ic40",
        size: 0x20000,
        crc32: 0xA63204B6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-l0-b.ic37",
        size: 0x20000,
        crc32: 0xE788002F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LOHT_R1: &[RomEntry] = &[RomEntry {
    name: "tom_c-pr-b.ic1",
    size: 0x1000,
    crc32: 0x9C9545F1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHT_R2: &[RomEntry] = &[
    RomEntry {
        name: "tom_m53.ic53",
        size: 0x20000,
        crc32: 0x0B83265F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m51.ic51",
        size: 0x20000,
        crc32: 0x8EC5F6F3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m49.ic49",
        size: 0x20000,
        crc32: 0xA41D3BFD,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m47.ic47",
        size: 0x20000,
        crc32: 0x9D81A25B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHT_R3: &[RomEntry] = &[
    RomEntry {
        name: "tom_m21.ic21",
        size: 0x10000,
        crc32: 0x3CA3E771,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m22.ic22",
        size: 0x10000,
        crc32: 0x7A05EE2F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m20.ic20",
        size: 0x10000,
        crc32: 0x79AA2335,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m23.ic23",
        size: 0x10000,
        crc32: 0x789E8B24,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHT_R4: &[RomEntry] = &[
    RomEntry {
        name: "tom_m26.ic26",
        size: 0x10000,
        crc32: 0x44626BF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m27.ic27",
        size: 0x10000,
        crc32: 0x464952CF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m25.ic25",
        size: 0x10000,
        crc32: 0x3DB9B2C7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tom_m24.ic24",
        size: 0x10000,
        crc32: 0xF01FE899,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHT_R5: &[RomEntry] = &[RomEntry {
    name: "tom_m44.ic44",
    size: 0x10000,
    crc32: 0x3ED51D1F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHT_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_LOHT_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "tom-c-3f.ic13",
        size: 0x117,
        crc32: 0x2D774E1E,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_LOHT: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_LOHT_R0 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_LOHT_R1 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_LOHT_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHT_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHT_R4 },
    RomRegionDesc { name: "samples", total_size: 0x10000, fill_byte: 0x00, entries: ROM_LOHT_R5 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_LOHT_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_LOHT_R7 },
];
/// ROM set descriptor for `loht` (Legend of Hero Tonma (World)).
pub static SET_LOHT: RomSetDesc = RomSetDesc {
    shortname: "loht",
    parent: None,
    bios: None,
    description: "Legend of Hero Tonma (World)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LOHT,
};

static ROM_LOHTJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "tom_c-h0-.ic40",
        size: 0x20000,
        crc32: 0x2A752998,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-l0-.ic37",
        size: 0x20000,
        crc32: 0xA224D928,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "tom_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LOHTJ_R1: &[RomEntry] = &[RomEntry {
    name: "tom_c-pr-.ic1",
    size: 0x1000,
    crc32: 0x9FA9B496,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHTJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "r200.ic53",
        size: 0x20000,
        crc32: 0x0B83265F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r210.ic51",
        size: 0x20000,
        crc32: 0x8EC5F6F3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r220.ic49",
        size: 0x20000,
        crc32: 0xA41D3BFD,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r230.ic47",
        size: 0x20000,
        crc32: 0x9D81A25B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "r2a0.a0.ic21",
        size: 0x10000,
        crc32: 0x3CA3E771,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r2a1.a1.ic22",
        size: 0x10000,
        crc32: 0x7A05EE2F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r2a2.a2.ic20",
        size: 0x10000,
        crc32: 0x79AA2335,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r2a3.a3.ic23",
        size: 0x10000,
        crc32: 0x789E8B24,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTJ_R4: &[RomEntry] = &[
    RomEntry {
        name: "078.b0.ic26",
        size: 0x10000,
        crc32: 0x44626BF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "079.b1.ic27",
        size: 0x10000,
        crc32: 0x464952CF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "080.b2.ic25",
        size: 0x10000,
        crc32: 0x3DB9B2C7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "081.b3.ic24",
        size: 0x10000,
        crc32: 0xF01FE899,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTJ_R5: &[RomEntry] = &[RomEntry {
    name: "082.ic44",
    size: 0x10000,
    crc32: 0x3ED51D1F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHTJ_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_LOHTJ_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "tom-c-3f.ic13",
        size: 0x117,
        crc32: 0x2D774E1E,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_LOHTJ: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_LOHTJ_R0 },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_LOHTJ_R1 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_LOHTJ_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTJ_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTJ_R4 },
    RomRegionDesc { name: "samples", total_size: 0x10000, fill_byte: 0x00, entries: ROM_LOHTJ_R5 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_LOHTJ_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_LOHTJ_R7 },
];
/// ROM set descriptor for `lohtj` (Legend of Hero Tonma (Japan)).
pub static SET_LOHTJ: RomSetDesc = RomSetDesc {
    shortname: "lohtj",
    parent: Some("loht"),
    bios: None,
    description: "Legend of Hero Tonma (Japan)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LOHTJ,
};

static ROM_LOHTB2_R0: &[RomEntry] = &[
    RomEntry {
        name: "loht-a2.bin",
        size: 0x10000,
        crc32: 0xCCC90E54,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a3.bin",
        size: 0x10000,
        crc32: 0xFF8A98DE,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a10.bin",
        size: 0x10000,
        crc32: 0x3AA06730,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a11.bin",
        size: 0x10000,
        crc32: 0xEAB1D7BC,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a5.bin",
        size: 0x10000,
        crc32: 0x79E007EC,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a5.bin",
        size: 0x10000,
        crc32: 0x79E007EC,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a4.bin",
        size: 0x10000,
        crc32: 0x254EA4D5,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a4.bin",
        size: 0x10000,
        crc32: 0x254EA4D5,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a13.bin",
        size: 0x10000,
        crc32: 0xB951346E,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a13.bin",
        size: 0x10000,
        crc32: 0xB951346E,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a12.bin",
        size: 0x10000,
        crc32: 0xCFB0390D,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "loht-a12.bin",
        size: 0x10000,
        crc32: 0xCFB0390D,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LOHTB2_R1: &[RomEntry] = &[RomEntry {
    name: "loht-a26.bin",
    size: 0x2000,
    crc32: 0xAC901E17,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHTB2_R2: &[RomEntry] = &[
    RomEntry {
        name: "loht-a16.bin",
        size: 0x10000,
        crc32: 0xDF5AC5EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a17.bin",
        size: 0x10000,
        crc32: 0xD7ECF849,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a8.bin",
        size: 0x10000,
        crc32: 0x45220B01,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a9.bin",
        size: 0x10000,
        crc32: 0x4AF9BB3C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a14.bin",
        size: 0x10000,
        crc32: 0x25B85CFC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a15.bin",
        size: 0x10000,
        crc32: 0x464D8579,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a6.bin",
        size: 0x10000,
        crc32: 0x763FA4EC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a7.bin",
        size: 0x10000,
        crc32: 0xA73568C7,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB2_R3: &[RomEntry] = &[
    RomEntry {
        name: "loht-a19.bin",
        size: 0x10000,
        crc32: 0x3CA3E771,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a20.bin",
        size: 0x10000,
        crc32: 0x7A05EE2F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a18.bin",
        size: 0x10000,
        crc32: 0x79AA2335,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a21.bin",
        size: 0x10000,
        crc32: 0x789E8B24,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB2_R4: &[RomEntry] = &[
    RomEntry {
        name: "loht-a24.bin",
        size: 0x10000,
        crc32: 0x44626BF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a25.bin",
        size: 0x10000,
        crc32: 0x464952CF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a23.bin",
        size: 0x10000,
        crc32: 0x3DB9B2C7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "loht-a22.bin",
        size: 0x10000,
        crc32: 0xF01FE899,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB2_R5: &[RomEntry] = &[RomEntry {
    name: "loht-a1.bin",
    size: 0x10000,
    crc32: 0x3ED51D1F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_LOHTB2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_LOHTB2_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x2000, fill_byte: 0x00, entries: ROM_LOHTB2_R1 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_LOHTB2_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTB2_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTB2_R4 },
    RomRegionDesc { name: "samples", total_size: 0x10000, fill_byte: 0x00, entries: ROM_LOHTB2_R5 },
];
/// ROM set descriptor for `lohtb2` (Legend of Hero Tonma (Japan, bootleg with i8751)).
pub static SET_LOHTB2: RomSetDesc = RomSetDesc {
    shortname: "lohtb2",
    parent: Some("loht"),
    bios: None,
    description: "Legend of Hero Tonma (Japan, bootleg with i8751)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LOHTB2,
};

static ROM_LOHTB3_R0: &[RomEntry] = &[
    RomEntry {
        name: "9.9",
        size: 0x20000,
        crc32: 0xF1E4EBB7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "1.1",
        size: 0x20000,
        crc32: 0xB9384E93,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-10.10",
        size: 0x10000,
        crc32: 0x79E007EC,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-10.10",
        size: 0x10000,
        crc32: 0x79E007EC,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-11.11",
        size: 0x10000,
        crc32: 0x254EA4D5,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-11.11",
        size: 0x10000,
        crc32: 0x254EA4D5,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-2.2",
        size: 0x10000,
        crc32: 0xB951346E,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-2.2",
        size: 0x10000,
        crc32: 0xB951346E,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-3.3",
        size: 0x10000,
        crc32: 0xCFB0390D,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "i-3.3",
        size: 0x10000,
        crc32: 0xCFB0390D,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LOHTB3_R1: &[RomEntry] = &[RomEntry {
    name: "c8751h.bin",
    size: 0x1000,
    crc32: 0x9C9545F1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHTB3_R2: &[RomEntry] = &[
    RomEntry {
        name: "i-8.8",
        size: 0x10000,
        crc32: 0xDF5AC5EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-7.7",
        size: 0x10000,
        crc32: 0xD7ECF849,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-15.15",
        size: 0x10000,
        crc32: 0x45220B01,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-14.14",
        size: 0x10000,
        crc32: 0x35D1A808,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-6.6",
        size: 0x10000,
        crc32: 0x25B85CFC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-5.5",
        size: 0x10000,
        crc32: 0x464D8579,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-13.13",
        size: 0x10000,
        crc32: 0x763FA4EC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-12.12",
        size: 0x10000,
        crc32: 0xA73568C7,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB3_R3: &[RomEntry] = &[
    RomEntry {
        name: "i-20.20",
        size: 0x10000,
        crc32: 0x3CA3E771,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r-21.21",
        size: 0x10000,
        crc32: 0x7A05EE2F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-19.19",
        size: 0x10000,
        crc32: 0x79AA2335,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-22.22",
        size: 0x10000,
        crc32: 0x789E8B24,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB3_R4: &[RomEntry] = &[
    RomEntry {
        name: "r-25.25",
        size: 0x10000,
        crc32: 0x44626BF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r-26.26",
        size: 0x10000,
        crc32: 0x464952CF,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r-24.24",
        size: 0x10000,
        crc32: 0x3DB9B2C7,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "i-23.23",
        size: 0x10000,
        crc32: 0x2E2A085D,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB3_R5: &[RomEntry] = &[RomEntry {
    name: "i-4.4",
    size: 0x10000,
    crc32: 0x3ED51D1F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_LOHTB3: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_LOHTB3_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_LOHTB3_R1 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_LOHTB3_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTB3_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTB3_R4 },
    RomRegionDesc { name: "samples", total_size: 0x10000, fill_byte: 0x00, entries: ROM_LOHTB3_R5 },
];
/// ROM set descriptor for `lohtb3` (Legend of Hero Tonma (World, bootleg with i8751)).
pub static SET_LOHTB3: RomSetDesc = RomSetDesc {
    shortname: "lohtb3",
    parent: Some("loht"),
    bios: None,
    description: "Legend of Hero Tonma (World, bootleg with i8751)",
    year: "1997",
    manufacturer: "bootleg",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LOHTB3,
};

static ROM_XMULTIPLM72_R0: &[RomEntry] = &[
    RomEntry {
        name: "xm_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x20685021,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x93FDD200,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x9438DD8A,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x9438DD8A,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_c-l0-.ic37",
        size: 0x10000,
        crc32: 0x06A9E213,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_c-l0-.ic37",
        size: 0x10000,
        crc32: 0x06A9E213,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_XMULTIPLM72_R1: &[RomEntry] = &[RomEntry {
    name: "xm_c-pr-.ic1",
    size: 0x1000,
    crc32: 0xC8CEB3CD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_XMULTIPLM72_R2: &[RomEntry] = &[
    RomEntry {
        name: "t44.00.ic53",
        size: 0x20000,
        crc32: 0xDB45186E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t45.01.ic52",
        size: 0x20000,
        crc32: 0x4D0764D4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t46.10.ic51",
        size: 0x20000,
        crc32: 0xF0C465A4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t47.11.ic50",
        size: 0x20000,
        crc32: 0x1263B24B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t48.20.ic49",
        size: 0x20000,
        crc32: 0x4129944F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t49.21.ic48",
        size: 0x20000,
        crc32: 0x2346E6F9,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t50.30.ic47",
        size: 0x20000,
        crc32: 0xE322543E,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t51.31.ic46",
        size: 0x20000,
        crc32: 0x229BF7B1,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static ROM_XMULTIPLM72_R3: &[RomEntry] = &[
    RomEntry {
        name: "t53.a0.ic21",
        size: 0x20000,
        crc32: 0x1A082494,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t54.a1.ic22",
        size: 0x20000,
        crc32: 0x076C16C5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t55.a2.ic20",
        size: 0x20000,
        crc32: 0x25D877A5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t56.a3.ic23",
        size: 0x20000,
        crc32: 0x5B1213F5,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_XMULTIPLM72_R4: &[RomEntry] = &[
    RomEntry {
        name: "t57.b0.ic26",
        size: 0x20000,
        crc32: 0x0A84E0C7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t58.b1.ic27",
        size: 0x20000,
        crc32: 0xA874121D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t59.b2.ic25",
        size: 0x20000,
        crc32: 0x69DEB990,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t60.b3.ic24",
        size: 0x20000,
        crc32: 0x14C69F99,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_XMULTIPLM72_R5: &[RomEntry] = &[RomEntry {
    name: "t52.v0.ic44",
    size: 0x20000,
    crc32: 0x2DB1BD80,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_XMULTIPLM72_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_XMULTIPLM72_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "xm_c-3f-.ic13",
        size: 0x117,
        crc32: 0xF43E91E4,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_XMULTIPLM72: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPLM72_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_XMULTIPLM72_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPLM72_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPLM72_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPLM72_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPLM72_R5,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ROM_XMULTIPLM72_R6,
    },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_XMULTIPLM72_R7 },
];
/// ROM set descriptor for `xmultiplm72` (X Multiply (Japan, M72 hardware)).
pub static SET_XMULTIPLM72: RomSetDesc = RomSetDesc {
    shortname: "xmultiplm72",
    parent: Some("xmultipl"),
    bios: None,
    description: "X Multiply (Japan, M72 hardware)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_XMULTIPLM72,
};

static ROM_DBREEDM72_R0: &[RomEntry] = &[
    RomEntry {
        name: "db_c-h3-b.ic43",
        size: 0x20000,
        crc32: 0x4BF3063C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-l3-b.ic34",
        size: 0x20000,
        crc32: 0xE4B89B79,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x5AA79FB2,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x5AA79FB2,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-l0-.ic37",
        size: 0x10000,
        crc32: 0xED0F5E06,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-l0-.ic37",
        size: 0x10000,
        crc32: 0xED0F5E06,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DBREEDM72_R1: &[RomEntry] = &[RomEntry {
    name: "db_c-pr-b.ic1",
    size: 0x1000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP,
}];
static ROM_DBREEDM72_R2: &[RomEntry] = &[
    RomEntry {
        name: "db_k800m.00.ic53",
        size: 0x20000,
        crc32: 0xC027A8CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k801m.10.ic51",
        size: 0x20000,
        crc32: 0x093FAF33,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k802m.20.ic49",
        size: 0x20000,
        crc32: 0x055B4C59,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k803m.30.ic47",
        size: 0x20000,
        crc32: 0x8ED63922,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREEDM72_R3: &[RomEntry] = &[
    RomEntry {
        name: "db_k804m.a0.ic21",
        size: 0x20000,
        crc32: 0x4C83E92E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k805m.a1.ic22",
        size: 0x20000,
        crc32: 0x835EF268,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k806m.a2.ic20",
        size: 0x20000,
        crc32: 0x5117F114,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k807m.a3.ic23",
        size: 0x20000,
        crc32: 0x8EB0C978,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREEDM72_R4: &[RomEntry] = &[
    RomEntry {
        name: "db_k804m.b0.ic26",
        size: 0x20000,
        crc32: 0x4C83E92E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k805m.b1.ic27",
        size: 0x20000,
        crc32: 0x835EF268,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k806m.b2.ic25",
        size: 0x20000,
        crc32: 0x5117F114,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k807m.b3.ic24",
        size: 0x20000,
        crc32: 0x8EB0C978,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREEDM72_R5: &[RomEntry] = &[RomEntry {
    name: "db_c-v0.ic44",
    size: 0x20000,
    crc32: 0x312F7282,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DBREEDM72_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_DBREEDM72_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "db-c-3f-.ic13",
        size: 0x117,
        crc32: 0x7184D421,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DBREEDM72: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DBREEDM72_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_DBREEDM72_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DBREEDM72_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DBREEDM72_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DBREEDM72_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DBREEDM72_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_DBREEDM72_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_DBREEDM72_R7 },
];
/// ROM set descriptor for `dbreedm72` (Dragon Breed (World, M72 hardware)).
pub static SET_DBREEDM72: RomSetDesc = RomSetDesc {
    shortname: "dbreedm72",
    parent: Some("dbreed"),
    bios: None,
    description: "Dragon Breed (World, M72 hardware)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DBREEDM72,
};

static ROM_DBREEDJM72_R0: &[RomEntry] = &[
    RomEntry {
        name: "db_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x43425D67,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x9C1ABC85,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x5AA79FB2,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-h0-.ic40",
        size: 0x10000,
        crc32: 0x5AA79FB2,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-l0-.ic37",
        size: 0x10000,
        crc32: 0xED0F5E06,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_c-l0-.ic37",
        size: 0x10000,
        crc32: 0xED0F5E06,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DBREEDJM72_R1: &[RomEntry] = &[RomEntry {
    name: "db_c-pr-.ic1",
    size: 0x1000,
    crc32: 0x8BF2910C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DBREEDJM72_R2: &[RomEntry] = &[
    RomEntry {
        name: "db_k800m.00.ic53",
        size: 0x20000,
        crc32: 0xC027A8CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k801m.10.ic51",
        size: 0x20000,
        crc32: 0x093FAF33,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k802m.20.ic49",
        size: 0x20000,
        crc32: 0x055B4C59,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k803m.30.ic47",
        size: 0x20000,
        crc32: 0x8ED63922,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREEDJM72_R3: &[RomEntry] = &[
    RomEntry {
        name: "db_k804m.a0.ic21",
        size: 0x20000,
        crc32: 0x4C83E92E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k805m.a1.ic22",
        size: 0x20000,
        crc32: 0x835EF268,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k806m.a2.ic20",
        size: 0x20000,
        crc32: 0x5117F114,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k807m.a3.ic23",
        size: 0x20000,
        crc32: 0x8EB0C978,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREEDJM72_R4: &[RomEntry] = &[
    RomEntry {
        name: "db_k804m.b0.ic26",
        size: 0x20000,
        crc32: 0x4C83E92E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k805m.b1.ic27",
        size: 0x20000,
        crc32: 0x835EF268,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k806m.b2.ic25",
        size: 0x20000,
        crc32: 0x5117F114,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k807m.b3.ic24",
        size: 0x20000,
        crc32: 0x8EB0C978,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREEDJM72_R5: &[RomEntry] = &[RomEntry {
    name: "db_c-v0.ic44",
    size: 0x20000,
    crc32: 0x312F7282,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DBREEDJM72_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_DBREEDJM72_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "db-c-3f-.ic13",
        size: 0x117,
        crc32: 0x7184D421,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DBREEDJM72: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DBREEDJM72_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_DBREEDJM72_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DBREEDJM72_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DBREEDJM72_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DBREEDJM72_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DBREEDJM72_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_DBREEDJM72_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_DBREEDJM72_R7 },
];
/// ROM set descriptor for `dbreedjm72` (Dragon Breed (Japan, M72 hardware)).
pub static SET_DBREEDJM72: RomSetDesc = RomSetDesc {
    shortname: "dbreedjm72",
    parent: Some("dbreed"),
    bios: None,
    description: "Dragon Breed (Japan, M72 hardware)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DBREEDJM72,
};

static ROM_GALLOPM72_R0: &[RomEntry] = &[
    RomEntry {
        name: "cc_c-h0-.ic40",
        size: 0x20000,
        crc32: 0x2217DCD0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_c-l0-.ic37",
        size: 0x20000,
        crc32: 0xFF39D7FB,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x9B2BBAB9,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x9B2BBAB9,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_c-l3-.ic34",
        size: 0x20000,
        crc32: 0xACD3278E,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_c-l3-.ic34",
        size: 0x20000,
        crc32: 0xACD3278E,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GALLOPM72_R1: &[RomEntry] = &[RomEntry {
    name: "cc_c-pr-.ic1",
    size: 0x1000,
    crc32: 0xAC4421B1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GALLOPM72_R2: &[RomEntry] = &[
    RomEntry {
        name: "cc_c-00.ic53",
        size: 0x20000,
        crc32: 0x9D99DEAA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_c-10.ic51",
        size: 0x20000,
        crc32: 0x7EB083ED,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_c-20.ic49",
        size: 0x20000,
        crc32: 0x9421489E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_c-30.ic47",
        size: 0x20000,
        crc32: 0x920EC735,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_GALLOPM72_R3: &[RomEntry] = &[
    RomEntry {
        name: "cc_b-a0.ic21",
        size: 0x10000,
        crc32: 0xA33472BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-a1.ic22",
        size: 0x10000,
        crc32: 0x118B1F2D,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-a2.ic20",
        size: 0x10000,
        crc32: 0x83CEBF48,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-a3.ic23",
        size: 0x10000,
        crc32: 0x572903FC,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_GALLOPM72_R4: &[RomEntry] = &[
    RomEntry {
        name: "cc_b-b0.ic26",
        size: 0x10000,
        crc32: 0x0DF5B439,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-b1.ic27",
        size: 0x10000,
        crc32: 0x010B778F,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-b2.ic25",
        size: 0x10000,
        crc32: 0xBDA9F6FB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-b3.ic24",
        size: 0x10000,
        crc32: 0xD361BA3F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_GALLOPM72_R5: &[RomEntry] = &[RomEntry {
    name: "cc_c-v0.ic44",
    size: 0x20000,
    crc32: 0x6247BADE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GALLOPM72_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_GALLOPM72_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "cc_c-3f-.ic13",
        size: 0x117,
        crc32: 0x16CA7C50,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GALLOPM72: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GALLOPM72_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_GALLOPM72_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_GALLOPM72_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_GALLOPM72_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_GALLOPM72_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GALLOPM72_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_GALLOPM72_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_GALLOPM72_R7 },
];
/// ROM set descriptor for `gallopm72` (Armed Police Unit Gallop (Japan, M72 hardware)).
pub static SET_GALLOPM72: RomSetDesc = RomSetDesc {
    shortname: "gallopm72",
    parent: Some("cosmccop"),
    bios: None,
    description: "Armed Police Unit Gallop (Japan, M72 hardware)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GALLOPM72,
};

static ROM_AIRDUELM72_R0: &[RomEntry] = &[
    RomEntry {
        name: "ad_c-h0-c.ic40",
        size: 0x20000,
        crc32: 0x6467ED0F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-l0-c.ic37",
        size: 0x20000,
        crc32: 0xB90C4FFD,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x9F7CFCA3,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x9F7CFCA3,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x9DD343F7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x9DD343F7,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRDUELM72_R1: &[RomEntry] = &[RomEntry {
    name: "ad_c-pr-c.ic1",
    size: 0x1000,
    crc32: 0x8785E4E2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUELM72_R2: &[RomEntry] = &[
    RomEntry {
        name: "ad-00.ic53",
        size: 0x20000,
        crc32: 0x2F0D599B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-10.ic51",
        size: 0x20000,
        crc32: 0x9865856B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-20.ic49",
        size: 0x20000,
        crc32: 0xD392AEF2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-30.ic47",
        size: 0x20000,
        crc32: 0x923240C3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELM72_R3: &[RomEntry] = &[
    RomEntry {
        name: "ad-a0.ic21",
        size: 0x20000,
        crc32: 0xCE134B47,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-a1.ic22",
        size: 0x20000,
        crc32: 0x097FD853,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-a2.ic20",
        size: 0x20000,
        crc32: 0x6A94C1B9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-a3.ic23",
        size: 0x20000,
        crc32: 0x6637C349,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELM72_R4: &[RomEntry] = &[
    RomEntry {
        name: "ad-b0.ic26",
        size: 0x20000,
        crc32: 0xCE134B47,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-b1.ic27",
        size: 0x20000,
        crc32: 0x097FD853,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-b2.ic25",
        size: 0x20000,
        crc32: 0x6A94C1B9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-b3.ic24",
        size: 0x20000,
        crc32: 0x6637C349,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELM72_R5: &[RomEntry] = &[RomEntry {
    name: "ad-v0.ic44",
    size: 0x20000,
    crc32: 0x339F474D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUELM72_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_AIRDUELM72_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ad_c-3f-.ic13",
        size: 0x117,
        crc32: 0x9748FA38,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_AIRDUELM72: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELM72_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_AIRDUELM72_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELM72_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELM72_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELM72_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELM72_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_AIRDUELM72_R6 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_AIRDUELM72_R7 },
];
/// ROM set descriptor for `airduelm72` (Air Duel (World, M72 hardware)).
pub static SET_AIRDUELM72: RomSetDesc = RomSetDesc {
    shortname: "airduelm72",
    parent: Some("airduel"),
    bios: None,
    description: "Air Duel (World, M72 hardware)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_AIRDUELM72,
};

static ROM_AIRDUELJM72_R0: &[RomEntry] = &[
    RomEntry {
        name: "ad_c-h0-.ic40",
        size: 0x20000,
        crc32: 0x12140276,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-l0-.ic37",
        size: 0x20000,
        crc32: 0x4AC0B91D,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x9F7CFCA3,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-h3-.ic43",
        size: 0x20000,
        crc32: 0x9F7CFCA3,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x9DD343F7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_c-l3-.ic34",
        size: 0x20000,
        crc32: 0x9DD343F7,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRDUELJM72_R1: &[RomEntry] = &[RomEntry {
    name: "ad_c-pr-.ic1",
    size: 0x1000,
    crc32: 0x45584E52,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUELJM72_R2: &[RomEntry] = &[
    RomEntry {
        name: "ad-00.ic53",
        size: 0x20000,
        crc32: 0x2F0D599B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-10.ic51",
        size: 0x20000,
        crc32: 0x9865856B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-20.ic49",
        size: 0x20000,
        crc32: 0xD392AEF2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-30.ic47",
        size: 0x20000,
        crc32: 0x923240C3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELJM72_R3: &[RomEntry] = &[
    RomEntry {
        name: "ad-a0.ic21",
        size: 0x20000,
        crc32: 0xCE134B47,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-a1.ic22",
        size: 0x20000,
        crc32: 0x097FD853,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-a2.ic20",
        size: 0x20000,
        crc32: 0x6A94C1B9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-a3.ic23",
        size: 0x20000,
        crc32: 0x6637C349,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELJM72_R4: &[RomEntry] = &[
    RomEntry {
        name: "ad-b0.ic26",
        size: 0x20000,
        crc32: 0xCE134B47,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-b1.ic27",
        size: 0x20000,
        crc32: 0x097FD853,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-b2.ic25",
        size: 0x20000,
        crc32: 0x6A94C1B9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad-b3.ic24",
        size: 0x20000,
        crc32: 0x6637C349,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELJM72_R5: &[RomEntry] = &[RomEntry {
    name: "ad-v0.ic44",
    size: 0x20000,
    crc32: 0x339F474D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUELJM72_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_AIRDUELJM72_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ad_c-3f-.ic13",
        size: 0x117,
        crc32: 0x9748FA38,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_AIRDUELJM72: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELJM72_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_AIRDUELJM72_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELJM72_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELJM72_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELJM72_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELJM72_R5,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ROM_AIRDUELJM72_R6,
    },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_AIRDUELJM72_R7 },
];
/// ROM set descriptor for `airdueljm72` (Air Duel (Japan, M72 hardware)).
pub static SET_AIRDUELJM72: RomSetDesc = RomSetDesc {
    shortname: "airdueljm72",
    parent: Some("airduel"),
    bios: None,
    description: "Air Duel (Japan, M72 hardware)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_AIRDUELJM72,
};

static ROM_DKGENSANM72_R0: &[RomEntry] = &[
    RomEntry {
        name: "ge72_h0-.ic40",
        size: 0x20000,
        crc32: 0xA0AD992C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge72_l0-.ic37",
        size: 0x20000,
        crc32: 0x996396F0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge72_h3-.ic43",
        size: 0x10000,
        crc32: 0xD8B86005,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge72_h3-.ic43",
        size: 0x10000,
        crc32: 0xD8B86005,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge72_l3-.ic34",
        size: 0x10000,
        crc32: 0x23D303A5,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ge72_l3-.ic34",
        size: 0x10000,
        crc32: 0x23D303A5,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DKGENSANM72_R1: &[RomEntry] = &[RomEntry {
    name: "dkgenm72_i8751.ic1",
    size: 0x1000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP,
}];
static ROM_DKGENSANM72_R2: &[RomEntry] = &[
    RomEntry {
        name: "hh_00.ic53",
        size: 0x20000,
        crc32: 0xEC5127EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_10.ic51",
        size: 0x20000,
        crc32: 0xDEF65294,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_20.ic49",
        size: 0x20000,
        crc32: 0xBB0D6AD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_30.ic47",
        size: 0x20000,
        crc32: 0x4351044E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANM72_R3: &[RomEntry] = &[
    RomEntry {
        name: "ge72b-a0.ic21",
        size: 0x10000,
        crc32: 0xF5F56B2A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ge72-a1.ic22",
        size: 0x10000,
        crc32: 0xD194EA08,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ge72-a2.ic20",
        size: 0x10000,
        crc32: 0x2B06BCC3,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ge72-a3.ic23",
        size: 0x10000,
        crc32: 0x94B96BFA,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANM72_R4: &[RomEntry] = &[
    RomEntry {
        name: "ge72-b0.ic26",
        size: 0x10000,
        crc32: 0x208796B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ge72-b1.ic27",
        size: 0x10000,
        crc32: 0xB4A7F490,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ge72b-b2.ic25",
        size: 0x10000,
        crc32: 0x34FE8F7F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ge72b-b3.ic24",
        size: 0x10000,
        crc32: 0x4B0E92F4,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANM72_R5: &[RomEntry] = &[RomEntry {
    name: "gen-v0.ic44",
    size: 0x20000,
    crc32: 0xD8595C66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DKGENSANM72_R6: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-8l-.ic66",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-9l-.ic75",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_DKGENSANM72_R7: &[RomEntry] = &[
    RomEntry {
        name: "m72_a-3d-.ic11",
        size: 0x117,
        crc32: 0x8A3732FF,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m72_a-4d-.ic19",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=m72=c-3f-b.ic13",
        size: 0x117,
        crc32: 0x028932A4,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DKGENSANM72: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM72_R0,
    },
    RomRegionDesc { name: "mcu", total_size: 0x1000, fill_byte: 0x00, entries: ROM_DKGENSANM72_R1 },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM72_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM72_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM72_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM72_R5,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM72_R6,
    },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_DKGENSANM72_R7 },
];
/// ROM set descriptor for `dkgensanm72` (Daiku no Gensan (Japan, M72 hardware)).
pub static SET_DKGENSANM72: RomSetDesc = RomSetDesc {
    shortname: "dkgensanm72",
    parent: Some("hharry"),
    bios: None,
    description: "Daiku no Gensan (Japan, M72 hardware)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DKGENSANM72,
};

static ROM_XMULTIPL_R0: &[RomEntry] = &[
    RomEntry {
        name: "xm_a-h1-.ic58",
        size: 0x20000,
        crc32: 0x449048CF,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_a-l1-.ic67",
        size: 0x20000,
        crc32: 0x26CE39B0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_a-h0-.ic59",
        size: 0x10000,
        crc32: 0x509BC970,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_a-h0-.ic59",
        size: 0x10000,
        crc32: 0x509BC970,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_a-l0-.ic68",
        size: 0x10000,
        crc32: 0x490A9EBC,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "xm_a-l0-.ic68",
        size: 0x10000,
        crc32: 0x490A9EBC,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_XMULTIPL_R1: &[RomEntry] = &[RomEntry {
    name: "xm_a-sp-.ic14",
    size: 0x10000,
    crc32: 0x006EEF56,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_XMULTIPL_R2: &[RomEntry] = &[
    RomEntry {
        name: "t44.00.ic3",
        size: 0x20000,
        crc32: 0xDB45186E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t45.01.ic2",
        size: 0x20000,
        crc32: 0x4D0764D4,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t46.10.ic5",
        size: 0x20000,
        crc32: 0xF0C465A4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t47.11.ic4",
        size: 0x20000,
        crc32: 0x1263B24B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t48.20.ic12",
        size: 0x20000,
        crc32: 0x4129944F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t49.21.ic11",
        size: 0x20000,
        crc32: 0x2346E6F9,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t50.30.ic14",
        size: 0x20000,
        crc32: 0xE322543E,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t51.31.ic13",
        size: 0x20000,
        crc32: 0x229BF7B1,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static ROM_XMULTIPL_R3: &[RomEntry] = &[
    RomEntry {
        name: "t53.a0.ic50",
        size: 0x20000,
        crc32: 0x1A082494,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t54.a1.ic49",
        size: 0x20000,
        crc32: 0x076C16C5,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t55.a2.ic51",
        size: 0x20000,
        crc32: 0x25D877A5,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t56.a3.ic52",
        size: 0x20000,
        crc32: 0x5B1213F5,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_XMULTIPL_R4: &[RomEntry] = &[
    RomEntry {
        name: "t57.b0.ic47",
        size: 0x20000,
        crc32: 0x0A84E0C7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t58.b1.ic48",
        size: 0x20000,
        crc32: 0xA874121D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t59.b2.ic46",
        size: 0x20000,
        crc32: 0x69DEB990,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t60.b3.ic45",
        size: 0x20000,
        crc32: 0x14C69F99,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_XMULTIPL_R5: &[RomEntry] = &[RomEntry {
    name: "t52.v0.ic11",
    size: 0x20000,
    crc32: 0x2DB1BD80,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_XMULTIPL_R6: &[RomEntry] = &[
    RomEntry {
        name: "m81_a-9l-.ic72",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-9p-.ic74",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_XMULTIPL_R7: &[RomEntry] = &[
    RomEntry {
        name: "m81_b-9h-.ic94",
        size: 0x117,
        crc32: 0x4BC1D393,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-5l-.ic28",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-2h-.ic2",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "xm_a-7d-.ic48",
        size: 0x117,
        crc32: 0x2EF7AD4E,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_XMULTIPL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPL_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPL_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPL_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPL_R3,
    },
    RomRegionDesc {
        name: "tiles1",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPL_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_XMULTIPL_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_XMULTIPL_R6 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_XMULTIPL_R7 },
];
/// ROM set descriptor for `xmultipl` (X Multiply (World, M81 hardware)).
pub static SET_XMULTIPL: RomSetDesc = RomSetDesc {
    shortname: "xmultipl",
    parent: None,
    bios: None,
    description: "X Multiply (World, M81 hardware)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_XMULTIPL,
};

static ROM_DBREED_R0: &[RomEntry] = &[
    RomEntry {
        name: "db_a-h0-.ic59",
        size: 0x20000,
        crc32: 0xE1177267,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db_a-l0-.ic68",
        size: 0x20000,
        crc32: 0xD82B167E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DBREED_R1: &[RomEntry] = &[RomEntry {
    name: "db_a-sp-.ic14",
    size: 0x10000,
    crc32: 0x54A61560,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DBREED_R2: &[RomEntry] = &[
    RomEntry {
        name: "db_k800m.00.ic2",
        size: 0x20000,
        crc32: 0xC027A8CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k801m.10.ic5",
        size: 0x20000,
        crc32: 0x093FAF33,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k802m.20.ic12",
        size: 0x20000,
        crc32: 0x055B4C59,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k803m.30.ic14",
        size: 0x20000,
        crc32: 0x8ED63922,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREED_R3: &[RomEntry] = &[
    RomEntry {
        name: "db_k804m.a0.ic50",
        size: 0x20000,
        crc32: 0x4C83E92E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k805m.a1.ic49",
        size: 0x20000,
        crc32: 0x835EF268,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k806m.a2.ic51",
        size: 0x20000,
        crc32: 0x5117F114,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "db_k807m.a3.ic52",
        size: 0x20000,
        crc32: 0x8EB0C978,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DBREED_R4: &[RomEntry] = &[];
static ROM_DBREED_R5: &[RomEntry] = &[RomEntry {
    name: "db_a-v0-.ic11",
    size: 0x20000,
    crc32: 0x312F7282,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DBREED_R6: &[RomEntry] = &[
    RomEntry {
        name: "m81_a-9l-.ic72",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-9p-.ic74",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_DBREED_R7: &[RomEntry] = &[
    RomEntry {
        name: "m81_b-9h-.ic94",
        size: 0x117,
        crc32: 0x4BC1D393,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-5l-.ic28",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-2h-.ic2",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "db_a-7d-.ic48",
        size: 0x117,
        crc32: 0x421CECD6,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DBREED: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DBREED_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DBREED_R1,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_DBREED_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0xFF, entries: ROM_DBREED_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0xFF, entries: ROM_DBREED_R4 },
    RomRegionDesc { name: "samples", total_size: 0x20000, fill_byte: 0x00, entries: ROM_DBREED_R5 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_DBREED_R6 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_DBREED_R7 },
];
/// ROM set descriptor for `dbreed` (Dragon Breed (World, M81 hardware)).
pub static SET_DBREED: RomSetDesc = RomSetDesc {
    shortname: "dbreed",
    parent: None,
    bios: None,
    description: "Dragon Breed (World, M81 hardware)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DBREED,
};

static ROM_HHARRY_R0: &[RomEntry] = &[
    RomEntry {
        name: "gen=m81=_a-h0-v.ic59",
        size: 0x20000,
        crc32: 0xC52802A5,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=m81=_a-l0-v.ic68",
        size: 0x20000,
        crc32: 0xF463074C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=m81=_a-h1-0.ic58",
        size: 0x10000,
        crc32: 0x3AE21335,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=m81=_a-h1-0.ic58",
        size: 0x10000,
        crc32: 0x3AE21335,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=m81=_a-l1-0.ic67",
        size: 0x10000,
        crc32: 0xBC6AC5F9,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=m81=_a-l1-0.ic67",
        size: 0x10000,
        crc32: 0xBC6AC5F9,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HHARRY_R1: &[RomEntry] = &[RomEntry {
    name: "gen=m81=_a-sp-0.ic14",
    size: 0x10000,
    crc32: 0x80E210E7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HHARRY_R2: &[RomEntry] = &[
    RomEntry {
        name: "gen=m81=_00.ic3",
        size: 0x20000,
        crc32: 0xEC5127EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen=m81=_10.ic5",
        size: 0x20000,
        crc32: 0xDEF65294,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen=m81=_20.ic12",
        size: 0x20000,
        crc32: 0xBB0D6AD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen=m81=_30.ic14",
        size: 0x20000,
        crc32: 0x4351044E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRY_R3: &[RomEntry] = &[
    RomEntry {
        name: "gen=m81=_a0.ic50",
        size: 0x20000,
        crc32: 0xC577BA5F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen=m81=_a1.ic49",
        size: 0x20000,
        crc32: 0x429D12AB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen=m81=_a2.ic51",
        size: 0x20000,
        crc32: 0xB5B163B0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen=m81=_a3.ic52",
        size: 0x20000,
        crc32: 0x8EF566A1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRY_R4: &[RomEntry] = &[];
static ROM_HHARRY_R5: &[RomEntry] = &[RomEntry {
    name: "gen=m81=_a-v0-0.ic11",
    size: 0x20000,
    crc32: 0xFAAACAFF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HHARRY_R6: &[RomEntry] = &[
    RomEntry {
        name: "m81_a-9l-.ic72",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-9p-.ic74",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_HHARRY_R7: &[RomEntry] = &[
    RomEntry {
        name: "m81_b-9h-.ic94",
        size: 0x117,
        crc32: 0x4BC1D393,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-5l-.ic28",
        size: 0x117,
        crc32: 0x56C29834,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m81_a-2h-.ic2",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=81=_a-7d-a.ic48",
        size: 0x117,
        crc32: 0x92FE9EFF,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_HHARRY: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_HHARRY_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_HHARRY_R1,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_HHARRY_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0xFF, entries: ROM_HHARRY_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x80000, fill_byte: 0xFF, entries: ROM_HHARRY_R4 },
    RomRegionDesc { name: "samples", total_size: 0x20000, fill_byte: 0x00, entries: ROM_HHARRY_R5 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_HHARRY_R6 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_HHARRY_R7 },
];
/// ROM set descriptor for `hharry` (Hammerin' Harry (World, M81 hardware)).
pub static SET_HHARRY: RomSetDesc = RomSetDesc {
    shortname: "hharry",
    parent: None,
    bios: None,
    description: "Hammerin' Harry (World, M81 hardware)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HHARRY,
};

static ROM_MAJTITLE_R0: &[RomEntry] = &[
    RomEntry {
        name: "mt_a-h0-a.ic52",
        size: 0x20000,
        crc32: 0x36AADB67,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-l0-a.ic60",
        size: 0x20000,
        crc32: 0x2E1B6242,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-h1-a.ic51",
        size: 0x20000,
        crc32: 0xE1402A22,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-h1-a.ic51",
        size: 0x20000,
        crc32: 0xE1402A22,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-l1-a.ic59",
        size: 0x20000,
        crc32: 0x0EFA409A,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-l1-a.ic59",
        size: 0x20000,
        crc32: 0x0EFA409A,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITLE_R1: &[RomEntry] = &[RomEntry {
    name: "mt_a-sp.ic15",
    size: 0x10000,
    crc32: 0xE44260A9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITLE_R2: &[RomEntry] = &[
    RomEntry {
        name: "mt_n0.ic44",
        size: 0x40000,
        crc32: 0x5618CDDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_n1.ic45",
        size: 0x40000,
        crc32: 0x483B873B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_n2.ic46",
        size: 0x40000,
        crc32: 0x4F5D665B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_n3.ic36",
        size: 0x40000,
        crc32: 0x83571549,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITLE_R3: &[RomEntry] = &[
    RomEntry {
        name: "mt_c0.ic49",
        size: 0x20000,
        crc32: 0x780E7A02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_c1.ic48",
        size: 0x20000,
        crc32: 0x45AD1381,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_c2.ic57",
        size: 0x20000,
        crc32: 0x5DF5856D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_c3.ic56",
        size: 0x20000,
        crc32: 0xF5316CC8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITLE_R4: &[RomEntry] = &[
    RomEntry {
        name: "mt_f0.ic38",
        size: 0x20000,
        crc32: 0x2D5E05D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f1.ic39",
        size: 0x20000,
        crc32: 0xC68CD65F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f2.ic40",
        size: 0x20000,
        crc32: 0xA71FEB2D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f3.ic41",
        size: 0x20000,
        crc32: 0x179F7562,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITLE_R5: &[RomEntry] = &[RomEntry {
    name: "mt_vo.ic12",
    size: 0x20000,
    crc32: 0xEB24BB2C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITLE_R6: &[RomEntry] = &[
    RomEntry {
        name: "mt_b-6a-.ic37",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "mt_b-7c-.ic47",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x100,
        flags: RomFlags::NO_DUMP,
    },
];
static ROM_MAJTITLE_R7: &[RomEntry] = &[
    RomEntry {
        name: "mt_b-3q-.ic23",
        size: 0x117,
        crc32: 0x8C864543,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-5l-.ic31",
        size: 0x117,
        crc32: 0xE3064BFE,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-7d-.ic43",
        size: 0x117,
        crc32: 0xD7EC1CC6,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MAJTITLE: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLE_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLE_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLE_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLE_R3,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLE_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLE_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_MAJTITLE_R6 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_MAJTITLE_R7 },
];
/// ROM set descriptor for `majtitle` (Major Title (World)).
pub static SET_MAJTITLE: RomSetDesc = RomSetDesc {
    shortname: "majtitle",
    parent: None,
    bios: None,
    description: "Major Title (World)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MAJTITLE,
};

static ROM_MAJTITLEJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "mt_a-h0-.ic52",
        size: 0x20000,
        crc32: 0xB9682C70,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-l0-.ic60",
        size: 0x20000,
        crc32: 0x702C9FD6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-h1-.ic51",
        size: 0x20000,
        crc32: 0xD9E97C30,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-h1-.ic51",
        size: 0x20000,
        crc32: 0xD9E97C30,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-l1-.ic59",
        size: 0x20000,
        crc32: 0x8DBD91B5,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt_a-l1-.ic59",
        size: 0x20000,
        crc32: 0x8DBD91B5,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITLEJ_R1: &[RomEntry] = &[RomEntry {
    name: "mt_a-sp.ic15",
    size: 0x10000,
    crc32: 0xE44260A9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITLEJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "mt_n0.ic44",
        size: 0x40000,
        crc32: 0x5618CDDC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_n1.ic45",
        size: 0x40000,
        crc32: 0x483B873B,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_n2.ic46",
        size: 0x40000,
        crc32: 0x4F5D665B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_n3.ic36",
        size: 0x40000,
        crc32: 0x83571549,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITLEJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "mt_c0.ic49",
        size: 0x20000,
        crc32: 0x780E7A02,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_c1.ic48",
        size: 0x20000,
        crc32: 0x45AD1381,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_c2.ic57",
        size: 0x20000,
        crc32: 0x5DF5856D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_c3.ic56",
        size: 0x20000,
        crc32: 0xF5316CC8,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITLEJ_R4: &[RomEntry] = &[
    RomEntry {
        name: "mt_f0.ic38",
        size: 0x20000,
        crc32: 0x2D5E05D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f1.ic39",
        size: 0x20000,
        crc32: 0xC68CD65F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f2.ic40",
        size: 0x20000,
        crc32: 0xA71FEB2D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f3.ic41",
        size: 0x20000,
        crc32: 0x179F7562,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITLEJ_R5: &[RomEntry] = &[RomEntry {
    name: "mt_vo.ic12",
    size: 0x20000,
    crc32: 0xEB24BB2C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITLEJ_R6: &[RomEntry] = &[
    RomEntry {
        name: "mt_b-6a-.ic37",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "mt_b-7c-.ic47",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x100,
        flags: RomFlags::NO_DUMP,
    },
];
static ROM_MAJTITLEJ_R7: &[RomEntry] = &[
    RomEntry {
        name: "mt_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-5l-.ic31",
        size: 0x117,
        crc32: 0xE3064BFE,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-7d-.ic43",
        size: 0x117,
        crc32: 0xD7EC1CC6,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_b-3q-.ic23",
        size: 0x117,
        crc32: 0x8C864543,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MAJTITLEJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLEJ_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLEJ_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLEJ_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLEJ_R3,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLEJ_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MAJTITLEJ_R5,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_MAJTITLEJ_R6 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_MAJTITLEJ_R7 },
];
/// ROM set descriptor for `majtitlej` (Major Title (Japan)).
pub static SET_MAJTITLEJ: RomSetDesc = RomSetDesc {
    shortname: "majtitlej",
    parent: Some("majtitle"),
    bios: None,
    description: "Major Title (Japan)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MAJTITLEJ,
};

static ROM_AIRDUEL_R0: &[RomEntry] = &[
    RomEntry {
        name: "ad_=m82=_a-h0-d.ic52",
        size: 0x20000,
        crc32: 0xDBECC726,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_=m82=_a-l0-d.ic60",
        size: 0x20000,
        crc32: 0x6A9FCF59,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_=m82=_a-h1-d.ic51",
        size: 0x20000,
        crc32: 0xBAFC152A,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_=m82=_a-h1-d.ic51",
        size: 0x20000,
        crc32: 0xBAFC152A,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_=m82=_a-l1-d.ic59",
        size: 0x20000,
        crc32: 0x9E2B1AE7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ad_=m82=_a-l1-d.ic59",
        size: 0x20000,
        crc32: 0x9E2B1AE7,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRDUEL_R1: &[RomEntry] = &[RomEntry {
    name: "ad_=m82=_a-sp-d.ic15",
    size: 0x10000,
    crc32: 0x16A858A3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUEL_R2: &[RomEntry] = &[
    RomEntry {
        name: "ad_=m82=_b-n0-d.ic44",
        size: 0x20000,
        crc32: 0x2F0D599B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad_=m82=_b-n1-d.ic45",
        size: 0x20000,
        crc32: 0x9865856B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad_=m82=_b-n2-d.ic46",
        size: 0x20000,
        crc32: 0xD392AEF2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad_=m82=_b-n3-d.ic36",
        size: 0x20000,
        crc32: 0x923240C3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUEL_R3: &[RomEntry] = &[
    RomEntry {
        name: "ad_=m82=_a-c0-d.ic49",
        size: 0x20000,
        crc32: 0xCE134B47,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad_=m82=_a-c1-d.ic48",
        size: 0x20000,
        crc32: 0x097FD853,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad_=m82=_a-c2-d.ic57",
        size: 0x20000,
        crc32: 0x6A94C1B9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad_=m82=_a-c3-d.ic56",
        size: 0x20000,
        crc32: 0x6637C349,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUEL_R4: &[RomEntry] = &[
    RomEntry {
        name: "mt_f0.ic38",
        size: 0x20000,
        crc32: 0x2D5E05D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f1.ic39",
        size: 0x20000,
        crc32: 0xC68CD65F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f2.ic40",
        size: 0x20000,
        crc32: 0xA71FEB2D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f3.ic41",
        size: 0x20000,
        crc32: 0x179F7562,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUEL_R5: &[RomEntry] = &[RomEntry {
    name: "ad_=m82=_a-vo-d.ic12",
    size: 0x20000,
    crc32: 0x339F474D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUEL_R6: &[RomEntry] = &[
    RomEntry {
        name: "mt_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-5l-.ic31",
        size: 0x117,
        crc32: 0xE3064BFE,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-7d-.ic43",
        size: 0x117,
        crc32: 0xD7EC1CC6,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_AIRDUEL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_AIRDUEL_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_AIRDUEL_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUEL_R2,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0x00, entries: ROM_AIRDUEL_R3 },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUEL_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_AIRDUEL_R5,
    },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0x00, entries: ROM_AIRDUEL_R6 },
];
/// ROM set descriptor for `airduel` (Air Duel (World, M82 hardware)).
pub static SET_AIRDUEL: RomSetDesc = RomSetDesc {
    shortname: "airduel",
    parent: None,
    bios: None,
    description: "Air Duel (World, M82 hardware)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_AIRDUEL,
};

static ROM_AIRDUELU_R0: &[RomEntry] = &[
    RomEntry {
        name: "r10-m82a-h0.ic52",
        size: 0x20000,
        crc32: 0x17F19965,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "r10-m82a-l0.ic60",
        size: 0x20000,
        crc32: 0xF8B54D6C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "r10-m82-h1.ic51",
        size: 0x20000,
        crc32: 0xBAFC152A,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "r10-m82-h1.ic51",
        size: 0x20000,
        crc32: 0xBAFC152A,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "r10-m82-l1.ic59",
        size: 0x20000,
        crc32: 0x9E2B1AE7,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "r10-m82-l1.ic59",
        size: 0x20000,
        crc32: 0x9E2B1AE7,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_AIRDUELU_R1: &[RomEntry] = &[RomEntry {
    name: "r10-bgm.ic15",
    size: 0x10000,
    crc32: 0x16A858A3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUELU_R2: &[RomEntry] = &[
    RomEntry {
        name: "r10-obj0.ic44",
        size: 0x20000,
        crc32: 0x2F0D599B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r10-obj1.ic45",
        size: 0x20000,
        crc32: 0x9865856B,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r10-obj2.ic46",
        size: 0x20000,
        crc32: 0xD392AEF2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r10-obj3.ic36",
        size: 0x20000,
        crc32: 0x923240C3,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELU_R3: &[RomEntry] = &[
    RomEntry {
        name: "r10-chr0.ic49",
        size: 0x20000,
        crc32: 0xCE134B47,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r10-chr1.ic48",
        size: 0x20000,
        crc32: 0x097FD853,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r10-chr2.ic57",
        size: 0x20000,
        crc32: 0x6A94C1B9,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "r10-chr3.ic56",
        size: 0x20000,
        crc32: 0x6637C349,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELU_R4: &[RomEntry] = &[
    RomEntry {
        name: "mt_f0.ic38",
        size: 0x20000,
        crc32: 0x2D5E05D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f1.ic39",
        size: 0x20000,
        crc32: 0xC68CD65F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f2.ic40",
        size: 0x20000,
        crc32: 0xA71FEB2D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f3.ic41",
        size: 0x20000,
        crc32: 0x179F7562,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_AIRDUELU_R5: &[RomEntry] = &[RomEntry {
    name: "r10-vo.ic12",
    size: 0x20000,
    crc32: 0x339F474D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_AIRDUELU_R6: &[RomEntry] = &[
    RomEntry {
        name: "mt_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-5l-.ic31",
        size: 0x117,
        crc32: 0xE3064BFE,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-7d-.ic43",
        size: 0x117,
        crc32: 0xD7EC1CC6,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_AIRDUELU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELU_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELU_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELU_R3,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELU_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_AIRDUELU_R5,
    },
    RomRegionDesc { name: "plds", total_size: 0x600, fill_byte: 0x00, entries: ROM_AIRDUELU_R6 },
];
/// ROM set descriptor for `airduelu` (Air Duel (US location test, M82 hardware)).
pub static SET_AIRDUELU: RomSetDesc = RomSetDesc {
    shortname: "airduelu",
    parent: Some("airduel"),
    bios: None,
    description: "Air Duel (US location test, M82 hardware)",
    year: "1990",
    manufacturer: "Irem America",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_AIRDUELU,
};

static ROM_DKGENSANM82_R0: &[RomEntry] = &[
    RomEntry {
        name: "gen_=m84=_a-h0-d.ic52",
        size: 0x20000,
        crc32: 0xA1CA8855,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_=m84=_a-l0-d.ic60",
        size: 0x20000,
        crc32: 0x247117B0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_=m84=_a-h1-d.ic51",
        size: 0x10000,
        crc32: 0x54E5B73C,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_=m84=_a-h1-d.ic51",
        size: 0x10000,
        crc32: 0x54E5B73C,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_=m84=_a-l1-d.ic59",
        size: 0x10000,
        crc32: 0x894F8A9F,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_=m84=_a-l1-d.ic59",
        size: 0x10000,
        crc32: 0x894F8A9F,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DKGENSANM82_R1: &[RomEntry] = &[RomEntry {
    name: "gen_=m84=_a-sp-d.ic15",
    size: 0x10000,
    crc32: 0xE83CFC2C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DKGENSANM82_R2: &[RomEntry] = &[
    RomEntry {
        name: "gen_=m72=_c-l0-b.ic44",
        size: 0x20000,
        crc32: 0xEC5127EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen_=m72=_c-l3-b.ic45",
        size: 0x20000,
        crc32: 0xDEF65294,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen_=m72=_c-h0-b.ic46",
        size: 0x20000,
        crc32: 0xBB0D6AD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen_=m72=_c-h3-b.ic36",
        size: 0x20000,
        crc32: 0x4351044E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANM82_R3: &[RomEntry] = &[
    RomEntry {
        name: "gen_=m81=_a-l0-a.ic49",
        size: 0x20000,
        crc32: 0xC577BA5F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen_=m81=_a-l1-a.ic48",
        size: 0x20000,
        crc32: 0x429D12AB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen_=m81=_a-h0-a.ic57",
        size: 0x20000,
        crc32: 0xB5B163B0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gen_=m81=_a-h1-a.ic56",
        size: 0x20000,
        crc32: 0x8EF566A1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANM82_R4: &[RomEntry] = &[
    RomEntry {
        name: "mt_f0.ic38",
        size: 0x20000,
        crc32: 0x2D5E05D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f1.ic39",
        size: 0x20000,
        crc32: 0xC68CD65F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f2.ic40",
        size: 0x20000,
        crc32: 0xA71FEB2D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f3.ic41",
        size: 0x20000,
        crc32: 0x179F7562,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANM82_R5: &[RomEntry] = &[RomEntry {
    name: "gen_=m84=_a-vo-d.ic12",
    size: 0x20000,
    crc32: 0xD8595C66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DKGENSANM82_R6: &[RomEntry] = &[
    RomEntry {
        name: "mt_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt_a-5l-.ic31",
        size: 0x117,
        crc32: 0xE3064BFE,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=m84=a-7d-d.ic43",
        size: 0x117,
        crc32: 0xA3EE35FE,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=m72=c-3f-b.ic23",
        size: 0x117,
        crc32: 0x028932A4,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DKGENSANM82: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM82_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM82_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM82_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM82_R3,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM82_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANM82_R5,
    },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_DKGENSANM82_R6 },
];
/// ROM set descriptor for `dkgensanm82` (Daiku no Gensan (Japan, M82 hardware)).
pub static SET_DKGENSANM82: RomSetDesc = RomSetDesc {
    shortname: "dkgensanm82",
    parent: Some("hharry"),
    bios: None,
    description: "Daiku no Gensan (Japan, M82 hardware)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DKGENSANM82,
};

static ROM_RTYPEM82B_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt_h0.ic52",
        size: 0x20000,
        crc32: 0x5FA5068B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_l0.ic60",
        size: 0x20000,
        crc32: 0xAEE6FAE8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_h1.ic51",
        size: 0x20000,
        crc32: 0x76389DF4,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_h1.ic51",
        size: 0x20000,
        crc32: 0x76389DF4,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_l1.ic59",
        size: 0x20000,
        crc32: 0x6AF66A05,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt_l1.ic59",
        size: 0x20000,
        crc32: 0x6AF66A05,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPEM82B_R1: &[RomEntry] = &[RomEntry {
    name: "rt_sp.ic15",
    size: 0x10000,
    crc32: 0x24FDED65,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPEM82B_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt_n0.ic44",
        size: 0x20000,
        crc32: 0x236E93AD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_n1.ic45",
        size: 0x20000,
        crc32: 0x94E0DA50,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_n2.ic46",
        size: 0x20000,
        crc32: 0x6310DD0E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_n3.ic36",
        size: 0x20000,
        crc32: 0xDD9674FB,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEM82B_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt_c0.ic38",
        size: 0x40000,
        crc32: 0xC2511272,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_c1.ic39",
        size: 0x40000,
        crc32: 0x6DA33DAE,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_c2.ic40",
        size: 0x40000,
        crc32: 0x29322D6E,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt_c3.ic41",
        size: 0x40000,
        crc32: 0x0AB3A8DB,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEM82B_R4: &[RomEntry] = &[
    RomEntry {
        name: "mt_f0.ic38",
        size: 0x20000,
        crc32: 0x2D5E05D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f1.ic39",
        size: 0x20000,
        crc32: 0xC68CD65F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f2.ic40",
        size: 0x20000,
        crc32: 0xA71FEB2D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f3.ic41",
        size: 0x20000,
        crc32: 0x179F7562,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPEM82B_R5: &[RomEntry] = &[RomEntry {
    name: "mt_vo.ic12",
    size: 0x20000,
    crc32: 0xEB24BB2C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_RTYPEM82B: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPEM82B_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_RTYPEM82B_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_RTYPEM82B_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPEM82B_R3,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_RTYPEM82B_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_RTYPEM82B_R5,
    },
];
/// ROM set descriptor for `rtypem82b` (R-Type (Japan, bootleg M82 conversion)).
pub static SET_RTYPEM82B: RomSetDesc = RomSetDesc {
    shortname: "rtypem82b",
    parent: Some("rtype"),
    bios: None,
    description: "R-Type (Japan, bootleg M82 conversion)",
    year: "2009",
    manufacturer: "bootleg",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPEM82B,
};

static ROM_RTYPE2M82B_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt2_h0.ic52",
        size: 0x20000,
        crc32: 0x47639A78,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_l0.ic60",
        size: 0x20000,
        crc32: 0xA1661CDF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_h1.ic51",
        size: 0x20000,
        crc32: 0x4B79840C,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_h1.ic51",
        size: 0x20000,
        crc32: 0x4B79840C,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_l1.ic59",
        size: 0x20000,
        crc32: 0x6AB3AE42,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_l1.ic59",
        size: 0x20000,
        crc32: 0x6AB3AE42,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPE2M82B_R1: &[RomEntry] = &[RomEntry {
    name: "rt2_sp.ic15",
    size: 0x10000,
    crc32: 0x73FFECB4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPE2M82B_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt2_n0.ic44",
        size: 0x20000,
        crc32: 0x2CD8F913,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_n1.ic45",
        size: 0x20000,
        crc32: 0x5033066D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_n2.ic46",
        size: 0x20000,
        crc32: 0xEC3A0450,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_n3.ic36",
        size: 0x20000,
        crc32: 0xDB6176FC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2M82B_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt2_c0.ic38",
        size: 0x40000,
        crc32: 0xF5BAD5F2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_c1.ic39",
        size: 0x40000,
        crc32: 0x71451778,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_c2.ic40",
        size: 0x40000,
        crc32: 0xC6B0C352,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_c3.ic41",
        size: 0x40000,
        crc32: 0x6D530A32,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2M82B_R4: &[RomEntry] = &[
    RomEntry {
        name: "mt_f0.ic38",
        size: 0x20000,
        crc32: 0x2D5E05D5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f1.ic39",
        size: 0x20000,
        crc32: 0xC68CD65F,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f2.ic40",
        size: 0x20000,
        crc32: 0xA71FEB2D,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mt_f3.ic41",
        size: 0x20000,
        crc32: 0x179F7562,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2M82B_R5: &[RomEntry] = &[RomEntry {
    name: "rt2_vo.ic12",
    size: 0x20000,
    crc32: 0x637172D5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_RTYPE2M82B: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2M82B_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2M82B_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2M82B_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2M82B_R3,
    },
    RomRegionDesc {
        name: "sprites2",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2M82B_R4,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2M82B_R5,
    },
];
/// ROM set descriptor for `rtype2m82b` (R-Type II (Japan, bootleg M82 conversion)).
pub static SET_RTYPE2M82B: RomSetDesc = RomSetDesc {
    shortname: "rtype2m82b",
    parent: Some("rtype2"),
    bios: None,
    description: "R-Type II (Japan, bootleg M82 conversion)",
    year: "1997",
    manufacturer: "bootleg",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPE2M82B,
};

static ROM_HHARRYU_R0: &[RomEntry] = &[
    RomEntry {
        name: "gen_a-h0-u.ic54",
        size: 0x20000,
        crc32: 0xEDE7F755,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-l0-u.ic60",
        size: 0x20000,
        crc32: 0xDF0726AE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-h1-f.ic53",
        size: 0x10000,
        crc32: 0x31B741C5,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-h1-f.ic53",
        size: 0x10000,
        crc32: 0x31B741C5,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-l1-f.ic59",
        size: 0x10000,
        crc32: 0xB23E966C,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-l1-f.ic59",
        size: 0x10000,
        crc32: 0xB23E966C,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HHARRYU_R1: &[RomEntry] = &[RomEntry {
    name: "gen=84=_a-sp-0-f.ic14",
    size: 0x10000,
    crc32: 0x80E210E7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HHARRYU_R2: &[RomEntry] = &[
    RomEntry {
        name: "hh_n0.ic33",
        size: 0x20000,
        crc32: 0xEC5127EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n1.ic34",
        size: 0x20000,
        crc32: 0xDEF65294,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n2.ic35",
        size: 0x20000,
        crc32: 0xBB0D6AD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n3.ic36",
        size: 0x20000,
        crc32: 0x4351044E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRYU_R3: &[RomEntry] = &[
    RomEntry {
        name: "hh_a0.ic51",
        size: 0x20000,
        crc32: 0xC577BA5F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a1.ic57",
        size: 0x20000,
        crc32: 0x429D12AB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a2.ic66",
        size: 0x20000,
        crc32: 0xB5B163B0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a3.ic64",
        size: 0x20000,
        crc32: 0x8EF566A1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRYU_R4: &[RomEntry] = &[RomEntry {
    name: "gen=84=_a-vo-f.ic17",
    size: 0x20000,
    crc32: 0xFAAACAFF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HHARRYU_R5: &[RomEntry] = &[
    RomEntry {
        name: "gen=84=_c-4n-.ic21",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_c-4p-.ic22",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_HHARRYU_R6: &[RomEntry] = &[
    RomEntry {
        name: "gen=84=_a-2h.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_a-5l.ic33",
        size: 0x117,
        crc32: 0x579E257D,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_a-7d.ic45",
        size: 0x117,
        crc32: 0x79EF86F2,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_c-3a.ic8",
        size: 0x117,
        crc32: 0xC1E19913,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_HHARRYU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_HHARRYU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_HHARRYU_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_HHARRYU_R2,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0x00, entries: ROM_HHARRYU_R3 },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_HHARRYU_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_HHARRYU_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_HHARRYU_R6 },
];
/// ROM set descriptor for `hharryu` (Hammerin' Harry (US, M84 hardware)).
pub static SET_HHARRYU: RomSetDesc = RomSetDesc {
    shortname: "hharryu",
    parent: Some("hharry"),
    bios: None,
    description: "Hammerin' Harry (US, M84 hardware)",
    year: "1990",
    manufacturer: "Irem America",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HHARRYU,
};

static ROM_DKGENSAN_R0: &[RomEntry] = &[
    RomEntry {
        name: "gen_a-h0-.ic54",
        size: 0x20000,
        crc32: 0x07A45F6D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-l0-.ic60",
        size: 0x20000,
        crc32: 0x46478FEA,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-h1-.ic53",
        size: 0x10000,
        crc32: 0x54E5B73C,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-h1-.ic53",
        size: 0x10000,
        crc32: 0x54E5B73C,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-l1-.ic59",
        size: 0x10000,
        crc32: 0x894F8A9F,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen_a-l1-.ic59",
        size: 0x10000,
        crc32: 0x894F8A9F,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DKGENSAN_R1: &[RomEntry] = &[RomEntry {
    name: "gen_a-sp-.ic17",
    size: 0x10000,
    crc32: 0xE83CFC2C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DKGENSAN_R2: &[RomEntry] = &[
    RomEntry {
        name: "hh_n0.ic33",
        size: 0x20000,
        crc32: 0xEC5127EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n1.ic34",
        size: 0x20000,
        crc32: 0xDEF65294,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n2.ic35",
        size: 0x20000,
        crc32: 0xBB0D6AD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n3.ic36",
        size: 0x20000,
        crc32: 0x4351044E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSAN_R3: &[RomEntry] = &[
    RomEntry {
        name: "hh_a0.ic51",
        size: 0x20000,
        crc32: 0xC577BA5F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a1.ic57",
        size: 0x20000,
        crc32: 0x429D12AB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a2.ic66",
        size: 0x20000,
        crc32: 0xB5B163B0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a3.ic64",
        size: 0x20000,
        crc32: 0x8EF566A1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSAN_R4: &[RomEntry] = &[RomEntry {
    name: "gen_a-vo-.ic14",
    size: 0x20000,
    crc32: 0xD8595C66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DKGENSAN_R5: &[RomEntry] = &[
    RomEntry {
        name: "gen=84=_c-4n-.ic21",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_c-4p-.ic22",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_DKGENSAN_R6: &[RomEntry] = &[
    RomEntry {
        name: "gen=84=_a-2h.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_a-5l.ic33",
        size: 0x117,
        crc32: 0x579E257D,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_a-7d.ic45",
        size: 0x117,
        crc32: 0x79EF86F2,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_c-3a.ic8",
        size: 0x117,
        crc32: 0xC1E19913,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DKGENSAN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DKGENSAN_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DKGENSAN_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSAN_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSAN_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DKGENSAN_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_DKGENSAN_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_DKGENSAN_R6 },
];
/// ROM set descriptor for `dkgensan` (Daiku no Gensan (Japan, M84 hardware, set 1)).
pub static SET_DKGENSAN: RomSetDesc = RomSetDesc {
    shortname: "dkgensan",
    parent: Some("hharry"),
    bios: None,
    description: "Daiku no Gensan (Japan, M84 hardware, set 1)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DKGENSAN,
};

static ROM_DKGENSANA_R0: &[RomEntry] = &[
    RomEntry {
        name: "gen=84=_a-h0-.ic54",
        size: 0x20000,
        crc32: 0x4A2B6524,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=84=_a-l0-.ic60",
        size: 0x20000,
        crc32: 0xA2AA72EF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=84=_a-h1-.ic53",
        size: 0x10000,
        crc32: 0x54E5B73C,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=84=_a-h1-.ic53",
        size: 0x10000,
        crc32: 0x54E5B73C,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=84=_a-l1-.ic59",
        size: 0x10000,
        crc32: 0x894F8A9F,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gen=84=_a-l1-.ic59",
        size: 0x10000,
        crc32: 0x894F8A9F,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DKGENSANA_R1: &[RomEntry] = &[RomEntry {
    name: "gen_a-sp-.ic17",
    size: 0x10000,
    crc32: 0xE83CFC2C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DKGENSANA_R2: &[RomEntry] = &[
    RomEntry {
        name: "hh_n0.ic33",
        size: 0x20000,
        crc32: 0xEC5127EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n1.ic34",
        size: 0x20000,
        crc32: 0xDEF65294,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n2.ic35",
        size: 0x20000,
        crc32: 0xBB0D6AD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_n3.ic36",
        size: 0x20000,
        crc32: 0x4351044E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANA_R3: &[RomEntry] = &[
    RomEntry {
        name: "hh_a0.ic51",
        size: 0x20000,
        crc32: 0xC577BA5F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a1.ic57",
        size: 0x20000,
        crc32: 0x429D12AB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a2.ic66",
        size: 0x20000,
        crc32: 0xB5B163B0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hh_a3.ic64",
        size: 0x20000,
        crc32: 0x8EF566A1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DKGENSANA_R4: &[RomEntry] = &[RomEntry {
    name: "gen_a-vo-.ic14",
    size: 0x20000,
    crc32: 0xD8595C66,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DKGENSANA_R5: &[RomEntry] = &[
    RomEntry {
        name: "gen=84=_c-4n-.ic21",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_c-4p-.ic22",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_DKGENSANA_R6: &[RomEntry] = &[
    RomEntry {
        name: "gen=84=_a-2h.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_a-5l.ic33",
        size: 0x117,
        crc32: 0x579E257D,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_a-7d.ic45",
        size: 0x117,
        crc32: 0x79EF86F2,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "gen=84=_c-3a.ic8",
        size: 0x117,
        crc32: 0xC1E19913,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DKGENSANA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANA_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANA_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANA_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANA_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DKGENSANA_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_DKGENSANA_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_DKGENSANA_R6 },
];
/// ROM set descriptor for `dkgensana` (Daiku no Gensan (Japan, M84 hardware, set 2)).
pub static SET_DKGENSANA: RomSetDesc = RomSetDesc {
    shortname: "dkgensana",
    parent: Some("hharry"),
    bios: None,
    description: "Daiku no Gensan (Japan, M84 hardware, set 2)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DKGENSANA,
};

static ROM_HHARRYB_R0: &[RomEntry] = &[
    RomEntry {
        name: "4-a-27c010a.bin",
        size: 0x20000,
        crc32: 0x755C0874,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6-a-27c010a.bin",
        size: 0x20000,
        crc32: 0xF10FB55C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3-a-27c512.bin",
        size: 0x10000,
        crc32: 0x31B741C5,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3-a-27c512.bin",
        size: 0x10000,
        crc32: 0x31B741C5,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "5-a-27c512.bin",
        size: 0x10000,
        crc32: 0xB23E966C,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "5-a-27c512.bin",
        size: 0x10000,
        crc32: 0xB23E966C,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HHARRYB_R1: &[RomEntry] = &[RomEntry {
    name: "2-a-27c512.bin",
    size: 0x10000,
    crc32: 0x80E210E7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HHARRYB_R2: &[RomEntry] = &[
    RomEntry {
        name: "17-c-27c010a.bin",
        size: 0x20000,
        crc32: 0xEC5127EF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "16-c-27c010a.bin",
        size: 0x20000,
        crc32: 0xDEF65294,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14-c-27c010a.bin",
        size: 0x20000,
        crc32: 0xBB0D6AD4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "15-c-27c010a.bin",
        size: 0x20000,
        crc32: 0x4351044E,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRYB_R3: &[RomEntry] = &[
    RomEntry {
        name: "13-b-27c010a.bin",
        size: 0x20000,
        crc32: 0xC577BA5F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11-b-27c010a.bin",
        size: 0x20000,
        crc32: 0x429D12AB,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9-b-27c010a.bin",
        size: 0x20000,
        crc32: 0xB5B163B0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7-b-27c010a.bin",
        size: 0x20000,
        crc32: 0x8EF566A1,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRYB_R4: &[RomEntry] = &[RomEntry {
    name: "1-a-27c010a.bin",
    size: 0x20000,
    crc32: 0xFAAACAFF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HHARRYB_R5: &[RomEntry] = &[
    RomEntry {
        name: "19-c-82s129.bin",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "18-c-82s129.bin",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_HHARRYB_R6: &[RomEntry] = &[RomEntry {
    name: "a-pal16l8.bin",
    size: 0x104,
    crc32: 0x1358C513,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static REGIONS_HHARRYB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB_R2,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0x00, entries: ROM_HHARRYB_R3 },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_HHARRYB_R5 },
    RomRegionDesc { name: "plds", total_size: 0x104, fill_byte: 0x00, entries: ROM_HHARRYB_R6 },
];
/// ROM set descriptor for `hharryb` (Hammerin' Harry (World, M84 hardware bootleg)).
pub static SET_HHARRYB: RomSetDesc = RomSetDesc {
    shortname: "hharryb",
    parent: Some("hharry"),
    bios: None,
    description: "Hammerin' Harry (World, M84 hardware bootleg)",
    year: "1990",
    manufacturer: "bootleg",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HHARRYB,
};

static ROM_RTYPE2_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-h0-d.ic54",
        size: 0x20000,
        crc32: 0xD8ECE6F4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l0-d.ic60",
        size: 0x20000,
        crc32: 0x32CFB2E4,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-h1-d.ic53",
        size: 0x20000,
        crc32: 0x4F6E9B15,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-h1-d.ic53",
        size: 0x20000,
        crc32: 0x4F6E9B15,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l1-d.ic59",
        size: 0x20000,
        crc32: 0x0FD123BF,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l1-d.ic59",
        size: 0x20000,
        crc32: 0x0FD123BF,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPE2_R1: &[RomEntry] = &[RomEntry {
    name: "rt2_a-sp-.ic17",
    size: 0x10000,
    crc32: 0x73FFECB4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPE2_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt2_b-n0.ic31",
        size: 0x20000,
        crc32: 0x2CD8F913,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n1.ic21",
        size: 0x20000,
        crc32: 0x5033066D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n2.ic32",
        size: 0x20000,
        crc32: 0xEC3A0450,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n3.ic22",
        size: 0x20000,
        crc32: 0xDB6176FC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-g00.ic50",
        size: 0x20000,
        crc32: 0xF3F8736E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g01.ic51",
        size: 0x20000,
        crc32: 0xB4C543AF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g10.ic56",
        size: 0x20000,
        crc32: 0x4CB80D66,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g11.ic57",
        size: 0x20000,
        crc32: 0xBEE128E0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g20.ic65",
        size: 0x20000,
        crc32: 0x2DC9C71A,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g21.ic66",
        size: 0x20000,
        crc32: 0x7533C428,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g30.ic63",
        size: 0x20000,
        crc32: 0xA6AD67F2,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g31.ic64",
        size: 0x20000,
        crc32: 0x3686D555,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2_R4: &[RomEntry] = &[RomEntry {
    name: "rt2_a-vo-.ic14",
    size: 0x20000,
    crc32: 0x637172D5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPE2_R5: &[RomEntry] = &[
    RomEntry {
        name: "rt2_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_b-4p-.ic24",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_RTYPE2_R6: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_a-5l-.ic33",
        size: 0x117,
        crc32: 0x86E87E50,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_a-7d-.ic45",
        size: 0x104,
        crc32: 0x53C1E087,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_b-3a-.ic9",
        size: 0x117,
        crc32: 0x8AD303AA,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPE2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2_R1,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_RTYPE2_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x100000, fill_byte: 0x00, entries: ROM_RTYPE2_R3 },
    RomRegionDesc { name: "samples", total_size: 0x20000, fill_byte: 0x00, entries: ROM_RTYPE2_R4 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_RTYPE2_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_RTYPE2_R6 },
];
/// ROM set descriptor for `rtype2` (R-Type II (World)).
pub static SET_RTYPE2: RomSetDesc = RomSetDesc {
    shortname: "rtype2",
    parent: None,
    bios: None,
    description: "R-Type II (World)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPE2,
};

static ROM_RTYPE2J_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-h0-.ic54",
        size: 0x20000,
        crc32: 0x7857CCF6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l0-.ic60",
        size: 0x20000,
        crc32: 0xCB22CD6E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-h1-.ic53",
        size: 0x20000,
        crc32: 0x49E75D28,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-h1-.ic53",
        size: 0x20000,
        crc32: 0x49E75D28,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l1-.ic59",
        size: 0x20000,
        crc32: 0x12EC1676,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l1-.ic59",
        size: 0x20000,
        crc32: 0x12EC1676,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPE2J_R1: &[RomEntry] = &[RomEntry {
    name: "rt2_a-sp-.ic17",
    size: 0x10000,
    crc32: 0x73FFECB4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPE2J_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt2_b-n0.ic31",
        size: 0x20000,
        crc32: 0x2CD8F913,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n1.ic21",
        size: 0x20000,
        crc32: 0x5033066D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n2.ic32",
        size: 0x20000,
        crc32: 0xEC3A0450,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n3.ic22",
        size: 0x20000,
        crc32: 0xDB6176FC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2J_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-g00.ic50",
        size: 0x20000,
        crc32: 0xF3F8736E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g01.ic51",
        size: 0x20000,
        crc32: 0xB4C543AF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g10.ic56",
        size: 0x20000,
        crc32: 0x4CB80D66,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g11.ic57",
        size: 0x20000,
        crc32: 0xBEE128E0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g20.ic65",
        size: 0x20000,
        crc32: 0x2DC9C71A,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g21.ic66",
        size: 0x20000,
        crc32: 0x7533C428,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g30.ic63",
        size: 0x20000,
        crc32: 0xA6AD67F2,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g31.ic64",
        size: 0x20000,
        crc32: 0x3686D555,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2J_R4: &[RomEntry] = &[RomEntry {
    name: "rt2_a-vo-.ic14",
    size: 0x20000,
    crc32: 0x637172D5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPE2J_R5: &[RomEntry] = &[
    RomEntry {
        name: "rt2_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_b-4p-.ic24",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_RTYPE2J_R6: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_a-5l-.ic33",
        size: 0x117,
        crc32: 0x86E87E50,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_a-7d-.ic45",
        size: 0x104,
        crc32: 0x53C1E087,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_b-3a-.ic9",
        size: 0x117,
        crc32: 0x8AD303AA,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPE2J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2J_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2J_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2J_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2J_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2J_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_RTYPE2J_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_RTYPE2J_R6 },
];
/// ROM set descriptor for `rtype2j` (R-Type II (Japan)).
pub static SET_RTYPE2J: RomSetDesc = RomSetDesc {
    shortname: "rtype2j",
    parent: Some("rtype2"),
    bios: None,
    description: "R-Type II (Japan)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPE2J,
};

static ROM_RTYPE2JC_R0: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-h0-c.ic54",
        size: 0x20000,
        crc32: 0xEF9A9990,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l0-c.ic60",
        size: 0x20000,
        crc32: 0xD8B9DA64,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-h1-c.ic53",
        size: 0x20000,
        crc32: 0x1B1870F4,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-h1-c.ic53",
        size: 0x20000,
        crc32: 0x1B1870F4,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l1-c.ic59",
        size: 0x20000,
        crc32: 0x60FDFF35,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rt2_a-l1-c.ic59",
        size: 0x20000,
        crc32: 0x60FDFF35,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPE2JC_R1: &[RomEntry] = &[RomEntry {
    name: "rt2_a-sp-.ic17",
    size: 0x10000,
    crc32: 0x73FFECB4,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPE2JC_R2: &[RomEntry] = &[
    RomEntry {
        name: "rt2_b-n0.ic31",
        size: 0x20000,
        crc32: 0x2CD8F913,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n1.ic21",
        size: 0x20000,
        crc32: 0x5033066D,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n2.ic32",
        size: 0x20000,
        crc32: 0xEC3A0450,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_b-n3.ic22",
        size: 0x20000,
        crc32: 0xDB6176FC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2JC_R3: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-g00.ic50",
        size: 0x20000,
        crc32: 0xF3F8736E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g01.ic51",
        size: 0x20000,
        crc32: 0xB4C543AF,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g10.ic56",
        size: 0x20000,
        crc32: 0x4CB80D66,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g11.ic57",
        size: 0x20000,
        crc32: 0xBEE128E0,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g20.ic65",
        size: 0x20000,
        crc32: 0x2DC9C71A,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g21.ic66",
        size: 0x20000,
        crc32: 0x7533C428,
        offset: 0xA0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g30.ic63",
        size: 0x20000,
        crc32: 0xA6AD67F2,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rt2_a-g31.ic64",
        size: 0x20000,
        crc32: 0x3686D555,
        offset: 0xE0000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPE2JC_R4: &[RomEntry] = &[RomEntry {
    name: "rt2_a-vo-.ic14",
    size: 0x20000,
    crc32: 0x637172D5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPE2JC_R5: &[RomEntry] = &[
    RomEntry {
        name: "rt2_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_b-4p-.ic24",
        size: 0x100,
        crc32: 0xA4F2C4BC,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_RTYPE2JC_R6: &[RomEntry] = &[
    RomEntry {
        name: "rt2_a-2h-.ic5",
        size: 0x117,
        crc32: 0x21EDE612,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_a-5l-.ic33",
        size: 0x117,
        crc32: 0x86E87E50,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_a-7d-.ic45",
        size: 0x104,
        crc32: 0x53C1E087,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "rt2_b-3a-.ic9",
        size: 0x117,
        crc32: 0x8AD303AA,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPE2JC: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2JC_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2JC_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2JC_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2JC_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_RTYPE2JC_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_RTYPE2JC_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_RTYPE2JC_R6 },
];
/// ROM set descriptor for `rtype2jc` (R-Type II (Japan, revision C)).
pub static SET_RTYPE2JC: RomSetDesc = RomSetDesc {
    shortname: "rtype2jc",
    parent: Some("rtype2"),
    bios: None,
    description: "R-Type II (Japan, revision C)",
    year: "1989",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPE2JC,
};

static ROM_COSMCCOP_R0: &[RomEntry] = &[
    RomEntry {
        name: "cc_d-h0-b.ic55",
        size: 0x40000,
        crc32: 0x38958B01,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_d-h0-b.ic55",
        size: 0x40000,
        crc32: 0x38958B01,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_d-l0-b.ic61",
        size: 0x40000,
        crc32: 0xEFF87F70,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_d-l0-b.ic61",
        size: 0x40000,
        crc32: 0xEFF87F70,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_COSMCCOP_R1: &[RomEntry] = &[RomEntry {
    name: "cc_d-sp-.ic17",
    size: 0x10000,
    crc32: 0x3E3ACE60,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_COSMCCOP_R2: &[RomEntry] = &[
    RomEntry {
        name: "cc_b-n0-.ic31",
        size: 0x20000,
        crc32: 0x9D99DEAA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-n1-.ic21",
        size: 0x20000,
        crc32: 0x7EB083ED,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-n2-.ic32",
        size: 0x20000,
        crc32: 0x9421489E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-n3-.ic22",
        size: 0x20000,
        crc32: 0x920EC735,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_COSMCCOP_R3: &[RomEntry] = &[
    RomEntry {
        name: "cc_d-g00-.ic51",
        size: 0x20000,
        crc32: 0xE7F3D772,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_d-g10-.ic57",
        size: 0x20000,
        crc32: 0x418B4E4C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_d-g20-.ic66",
        size: 0x20000,
        crc32: 0xA4B558EB,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_d-g30-.ic64",
        size: 0x20000,
        crc32: 0xF64A3166,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_COSMCCOP_R4: &[RomEntry] = &[RomEntry {
    name: "cc_d-v0-.ic14",
    size: 0x20000,
    crc32: 0x6247BADE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_COSMCCOP_R5: &[RomEntry] = &[
    RomEntry {
        name: "ken_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-4p-.ic24",
        size: 0x100,
        crc32: 0x526F10CA,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_COSMCCOP_R6: &[RomEntry] = &[
    RomEntry {
        name: "ken_d-2h-.ic5",
        size: 0x117,
        crc32: 0xA83807E9,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-5l-.ic33",
        size: 0x117,
        crc32: 0xC719B8A3,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "cc_d-7b-.ic45",
        size: 0x117,
        crc32: 0x75FF4517,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-3a-.ic9",
        size: 0x117,
        crc32: 0xAD1A7942,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_COSMCCOP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_COSMCCOP_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_COSMCCOP_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_COSMCCOP_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_COSMCCOP_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_COSMCCOP_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_COSMCCOP_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_COSMCCOP_R6 },
];
/// ROM set descriptor for `cosmccop` (Cosmic Cop (World)).
pub static SET_COSMCCOP: RomSetDesc = RomSetDesc {
    shortname: "cosmccop",
    parent: None,
    bios: None,
    description: "Cosmic Cop (World)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_COSMCCOP,
};

static ROM_GALLOP_R0: &[RomEntry] = &[
    RomEntry {
        name: "cc_d-h0-.ic55",
        size: 0x40000,
        crc32: 0xDAC9EEC3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_d-h0-.ic55",
        size: 0x40000,
        crc32: 0xDAC9EEC3,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_d-l0-.ic61",
        size: 0x40000,
        crc32: 0x10E37EE1,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "cc_d-l0-.ic61",
        size: 0x40000,
        crc32: 0x10E37EE1,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GALLOP_R1: &[RomEntry] = &[RomEntry {
    name: "cc_d-sp-.ic17",
    size: 0x10000,
    crc32: 0x3E3ACE60,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GALLOP_R2: &[RomEntry] = &[
    RomEntry {
        name: "cc_b-n0-.ic31",
        size: 0x20000,
        crc32: 0x9D99DEAA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-n1-.ic21",
        size: 0x20000,
        crc32: 0x7EB083ED,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-n2-.ic32",
        size: 0x20000,
        crc32: 0x9421489E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_b-n3-.ic22",
        size: 0x20000,
        crc32: 0x920EC735,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_GALLOP_R3: &[RomEntry] = &[
    RomEntry {
        name: "cc_d-g00-.ic51",
        size: 0x20000,
        crc32: 0xE7F3D772,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_d-g10-.ic57",
        size: 0x20000,
        crc32: 0x418B4E4C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_d-g20-.ic66",
        size: 0x20000,
        crc32: 0xA4B558EB,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cc_d-g30-.ic64",
        size: 0x20000,
        crc32: 0xF64A3166,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_GALLOP_R4: &[RomEntry] = &[RomEntry {
    name: "cc_d-v0-.ic14",
    size: 0x20000,
    crc32: 0x6247BADE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GALLOP_R5: &[RomEntry] = &[
    RomEntry {
        name: "ken_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-4p-.ic24",
        size: 0x100,
        crc32: 0x526F10CA,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_GALLOP_R6: &[RomEntry] = &[
    RomEntry {
        name: "ken_d-2h-.ic5",
        size: 0x117,
        crc32: 0xA83807E9,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-5l-.ic33",
        size: 0x117,
        crc32: 0xC719B8A3,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "cc_d-7b-.ic45",
        size: 0x117,
        crc32: 0x75FF4517,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-3a-.ic9",
        size: 0x117,
        crc32: 0xAD1A7942,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GALLOP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GALLOP_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_GALLOP_R1,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_GALLOP_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0x00, entries: ROM_GALLOP_R3 },
    RomRegionDesc { name: "samples", total_size: 0x20000, fill_byte: 0x00, entries: ROM_GALLOP_R4 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_GALLOP_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_GALLOP_R6 },
];
/// ROM set descriptor for `gallop` (Armed Police Unit Gallop (Japan, M84 hardware)).
pub static SET_GALLOP: RomSetDesc = RomSetDesc {
    shortname: "gallop",
    parent: Some("cosmccop"),
    bios: None,
    description: "Armed Police Unit Gallop (Japan, M84 hardware)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GALLOP,
};

static ROM_LTSWORDS_R0: &[RomEntry] = &[
    RomEntry {
        name: "h0.ic55",
        size: 0x20000,
        crc32: 0x22F342B2,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "h0.ic55",
        size: 0x20000,
        crc32: 0x22F342B2,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "l0.ic61",
        size: 0x20000,
        crc32: 0x0210D592,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "l0.ic61",
        size: 0x20000,
        crc32: 0x0210D592,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LTSWORDS_R1: &[RomEntry] = &[RomEntry {
    name: "ken_d-sp-.ic17",
    size: 0x10000,
    crc32: 0x233CA1CF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LTSWORDS_R2: &[RomEntry] = &[
    RomEntry {
        name: "ken_m31.ic31",
        size: 0x20000,
        crc32: 0xE00B95A6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m21.ic21",
        size: 0x20000,
        crc32: 0xD7722F87,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m32.ic32",
        size: 0x20000,
        crc32: 0x30A844C4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m22.ic22",
        size: 0x20000,
        crc32: 0xA00DAC85,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_LTSWORDS_R3: &[RomEntry] = &[
    RomEntry {
        name: "ken_m51.ic51",
        size: 0x20000,
        crc32: 0x1646CF4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m57.ic57",
        size: 0x20000,
        crc32: 0xA9F88D90,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m66.ic66",
        size: 0x20000,
        crc32: 0xE9D17645,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m64.ic64",
        size: 0x20000,
        crc32: 0xDF46709B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_LTSWORDS_R4: &[RomEntry] = &[RomEntry {
    name: "ken_m14.ic14",
    size: 0x20000,
    crc32: 0x6651E9B7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LTSWORDS_R5: &[RomEntry] = &[
    RomEntry {
        name: "ken_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-4p-.ic24",
        size: 0x100,
        crc32: 0x526F10CA,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_LTSWORDS_R6: &[RomEntry] = &[
    RomEntry {
        name: "ken_d-2h-.ic5",
        size: 0x117,
        crc32: 0xA83807E9,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-5l-.ic33",
        size: 0x117,
        crc32: 0xC719B8A3,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-7b-.ic45",
        size: 0x117,
        crc32: 0xB0558DC5,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-3a-.ic9",
        size: 0x117,
        crc32: 0xAD1A7942,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_LTSWORDS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_LTSWORDS_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_LTSWORDS_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_LTSWORDS_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_LTSWORDS_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_LTSWORDS_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_LTSWORDS_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_LTSWORDS_R6 },
];
/// ROM set descriptor for `ltswords` (Lightning Swords (World)).
pub static SET_LTSWORDS: RomSetDesc = RomSetDesc {
    shortname: "ltswords",
    parent: None,
    bios: None,
    description: "Lightning Swords (World)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LTSWORDS,
};

static ROM_KENGO_R0: &[RomEntry] = &[
    RomEntry {
        name: "ken_d-h0-c.ic55",
        size: 0x20000,
        crc32: 0xF4DDEEA5,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ken_d-h0-c.ic55",
        size: 0x20000,
        crc32: 0xF4DDEEA5,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ken_d-l0-c.ic61",
        size: 0x20000,
        crc32: 0x04DC0F81,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ken_d-l0-c.ic61",
        size: 0x20000,
        crc32: 0x04DC0F81,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KENGO_R1: &[RomEntry] = &[RomEntry {
    name: "ken_d-sp-.ic17",
    size: 0x10000,
    crc32: 0x233CA1CF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_KENGO_R2: &[RomEntry] = &[
    RomEntry {
        name: "ken_m31.ic31",
        size: 0x20000,
        crc32: 0xE00B95A6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m21.ic21",
        size: 0x20000,
        crc32: 0xD7722F87,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m32.ic32",
        size: 0x20000,
        crc32: 0x30A844C4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m22.ic22",
        size: 0x20000,
        crc32: 0xA00DAC85,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_KENGO_R3: &[RomEntry] = &[
    RomEntry {
        name: "ken_m51.ic51",
        size: 0x20000,
        crc32: 0x1646CF4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m57.ic57",
        size: 0x20000,
        crc32: 0xA9F88D90,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m66.ic66",
        size: 0x20000,
        crc32: 0xE9D17645,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m64.ic64",
        size: 0x20000,
        crc32: 0xDF46709B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_KENGO_R4: &[RomEntry] = &[RomEntry {
    name: "ken_m14.ic14",
    size: 0x20000,
    crc32: 0x6651E9B7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_KENGO_R5: &[RomEntry] = &[
    RomEntry {
        name: "ken_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-4p-.ic24",
        size: 0x100,
        crc32: 0x526F10CA,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_KENGO_R6: &[RomEntry] = &[
    RomEntry {
        name: "ken_d-2h-.ic5",
        size: 0x117,
        crc32: 0xA83807E9,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-5l-.ic33",
        size: 0x117,
        crc32: 0xC719B8A3,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-7b-.ic45",
        size: 0x117,
        crc32: 0xB0558DC5,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-3a-.ic9",
        size: 0x117,
        crc32: 0xAD1A7942,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_KENGO: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_KENGO_R0 },
    RomRegionDesc { name: "soundcpu", total_size: 0x10000, fill_byte: 0x00, entries: ROM_KENGO_R1 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_KENGO_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0x00, entries: ROM_KENGO_R3 },
    RomRegionDesc { name: "samples", total_size: 0x20000, fill_byte: 0x00, entries: ROM_KENGO_R4 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_KENGO_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_KENGO_R6 },
];
/// ROM set descriptor for `kengo` (Ken-Go (World)).
pub static SET_KENGO: RomSetDesc = RomSetDesc {
    shortname: "kengo",
    parent: Some("ltswords"),
    bios: None,
    description: "Ken-Go (World)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KENGO,
};

static ROM_KENGOJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "ken_d-h0-.ic55",
        size: 0x20000,
        crc32: 0xED3DA88C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ken_d-h0-.ic55",
        size: 0x20000,
        crc32: 0xED3DA88C,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ken_d-l0-.ic61",
        size: 0x20000,
        crc32: 0x92C57D8E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ken_d-l0-.ic61",
        size: 0x20000,
        crc32: 0x92C57D8E,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KENGOJ_R1: &[RomEntry] = &[RomEntry {
    name: "ken_d-sp.ic17",
    size: 0x10000,
    crc32: 0x233CA1CF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_KENGOJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "ken_m31.ic31",
        size: 0x20000,
        crc32: 0xE00B95A6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m21.ic21",
        size: 0x20000,
        crc32: 0xD7722F87,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m32.ic32",
        size: 0x20000,
        crc32: 0x30A844C4,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m22.ic22",
        size: 0x20000,
        crc32: 0xA00DAC85,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_KENGOJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "ken_m51.ic51",
        size: 0x20000,
        crc32: 0x1646CF4F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m57.ic57",
        size: 0x20000,
        crc32: 0xA9F88D90,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m66.ic66",
        size: 0x20000,
        crc32: 0xE9D17645,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ken_m64.ic64",
        size: 0x20000,
        crc32: 0xDF46709B,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_KENGOJ_R4: &[RomEntry] = &[RomEntry {
    name: "ken_m14.ic14",
    size: 0x20000,
    crc32: 0x6651E9B7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_KENGOJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "ken_b-4n-.ic23",
        size: 0x100,
        crc32: 0xB460C438,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-4p-.ic24",
        size: 0x100,
        crc32: 0x526F10CA,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_KENGOJ_R6: &[RomEntry] = &[
    RomEntry {
        name: "ken_d-2h-.ic5",
        size: 0x117,
        crc32: 0xA83807E9,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-5l-.ic33",
        size: 0x117,
        crc32: 0xC719B8A3,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_d-7b-.ic45",
        size: 0x117,
        crc32: 0xB0558DC5,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "ken_b-3a-.ic9",
        size: 0x117,
        crc32: 0xAD1A7942,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_KENGOJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_KENGOJ_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_KENGOJ_R1,
    },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_KENGOJ_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x80000, fill_byte: 0x00, entries: ROM_KENGOJ_R3 },
    RomRegionDesc { name: "samples", total_size: 0x20000, fill_byte: 0x00, entries: ROM_KENGOJ_R4 },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_KENGOJ_R5 },
    RomRegionDesc { name: "plds", total_size: 0x800, fill_byte: 0x00, entries: ROM_KENGOJ_R6 },
];
/// ROM set descriptor for `kengoj` (Ken-Go (Japan)).
pub static SET_KENGOJ: RomSetDesc = RomSetDesc {
    shortname: "kengoj",
    parent: Some("ltswords"),
    bios: None,
    description: "Ken-Go (Japan)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KENGOJ,
};

static ROM_POUNDFOR_R0: &[RomEntry] = &[
    RomEntry {
        name: "pp-a-h0-b.9e",
        size: 0x20000,
        crc32: 0x50D4A2D8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l0-b.9d",
        size: 0x20000,
        crc32: 0xBD997942,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-h1-.9f",
        size: 0x20000,
        crc32: 0xF6C82F48,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-h1-.9f",
        size: 0x20000,
        crc32: 0xF6C82F48,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l1-.9c",
        size: 0x20000,
        crc32: 0x5B07B087,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l1-.9c",
        size: 0x20000,
        crc32: 0x5B07B087,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_POUNDFOR_R1: &[RomEntry] = &[RomEntry {
    name: "pp-a-sp.4j",
    size: 0x10000,
    crc32: 0x3F458A5B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_POUNDFOR_R2: &[RomEntry] = &[
    RomEntry {
        name: "ppb-n0.ic21",
        size: 0x40000,
        crc32: 0x951A41F8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n1.ic22",
        size: 0x40000,
        crc32: 0xC609B7F2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n2.ic35",
        size: 0x40000,
        crc32: 0x318C0B5F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n3.ic10",
        size: 0x40000,
        crc32: 0x93DC9490,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_POUNDFOR_R3: &[RomEntry] = &[
    RomEntry {
        name: "ppa-g00.ic19",
        size: 0x20000,
        crc32: 0x8A88A174,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g10.ic11",
        size: 0x20000,
        crc32: 0xE48A66AC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g20.ic18",
        size: 0x20000,
        crc32: 0x12B93E79,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g30.ic10",
        size: 0x20000,
        crc32: 0xFAA39AEE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_POUNDFOR_R4: &[RomEntry] = &[RomEntry {
    name: "ppa-v0.ic6",
    size: 0x40000,
    crc32: 0x03321664,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_POUNDFOR_R5: &[RomEntry] = &[
    RomEntry {
        name: "m85_b-1f-.ic5",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "m85_b-3f-.ic12",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x100,
        flags: RomFlags::NO_DUMP,
    },
];
static ROM_POUNDFOR_R6: &[RomEntry] = &[
    RomEntry {
        name: "m85_a-5h-.5h",
        size: 0x117,
        crc32: 0xA7CE2E57,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m85_a-6j-.6j",
        size: 0x117,
        crc32: 0x733ED0F9,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m85_b-1a-.ic1",
        size: 0x117,
        crc32: 0x3CF26744,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_POUNDFOR: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_POUNDFOR_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_POUNDFOR_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_POUNDFOR_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_POUNDFOR_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_POUNDFOR_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_POUNDFOR_R5 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_POUNDFOR_R6 },
];
/// ROM set descriptor for `poundfor` (Pound for Pound (World)).
pub static SET_POUNDFOR: RomSetDesc = RomSetDesc {
    shortname: "poundfor",
    parent: None,
    bios: None,
    description: "Pound for Pound (World)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: false,
    regions: REGIONS_POUNDFOR,
};

static ROM_POUNDFORJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "pp-a-h0-.9e",
        size: 0x20000,
        crc32: 0xF0165E3B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l0-.9d",
        size: 0x20000,
        crc32: 0xF954F99F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-h1-.9f",
        size: 0x20000,
        crc32: 0xF6C82F48,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-h1-.9f",
        size: 0x20000,
        crc32: 0xF6C82F48,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l1-.9c",
        size: 0x20000,
        crc32: 0x5B07B087,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l1-.9c",
        size: 0x20000,
        crc32: 0x5B07B087,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_POUNDFORJ_R1: &[RomEntry] = &[RomEntry {
    name: "pp-a-sp.4j",
    size: 0x10000,
    crc32: 0x3F458A5B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_POUNDFORJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "ppb-n0.ic21",
        size: 0x40000,
        crc32: 0x951A41F8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n1.ic22",
        size: 0x40000,
        crc32: 0xC609B7F2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n2.ic35",
        size: 0x40000,
        crc32: 0x318C0B5F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n3.ic10",
        size: 0x40000,
        crc32: 0x93DC9490,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_POUNDFORJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "ppa-g00.ic19",
        size: 0x20000,
        crc32: 0x8A88A174,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g10.ic11",
        size: 0x20000,
        crc32: 0xE48A66AC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g20.ic18",
        size: 0x20000,
        crc32: 0x12B93E79,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g30.ic10",
        size: 0x20000,
        crc32: 0xFAA39AEE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_POUNDFORJ_R4: &[RomEntry] = &[RomEntry {
    name: "ppa-v0.ic6",
    size: 0x40000,
    crc32: 0x03321664,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_POUNDFORJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "m85_b-1f-.ic5",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "m85_b-3f-.ic12",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x100,
        flags: RomFlags::NO_DUMP,
    },
];
static ROM_POUNDFORJ_R6: &[RomEntry] = &[
    RomEntry {
        name: "m85_a-5h-.5h",
        size: 0x117,
        crc32: 0xA7CE2E57,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m85_a-6j-.6j",
        size: 0x117,
        crc32: 0x733ED0F9,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m85_b-1a-.ic1",
        size: 0x117,
        crc32: 0x3CF26744,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_POUNDFORJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORJ_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORJ_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORJ_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORJ_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORJ_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_POUNDFORJ_R5 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_POUNDFORJ_R6 },
];
/// ROM set descriptor for `poundforj` (Pound for Pound (Japan)).
pub static SET_POUNDFORJ: RomSetDesc = RomSetDesc {
    shortname: "poundforj",
    parent: Some("poundfor"),
    bios: None,
    description: "Pound for Pound (Japan)",
    year: "1990",
    manufacturer: "Irem",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: false,
    regions: REGIONS_POUNDFORJ,
};

static ROM_POUNDFORU_R0: &[RomEntry] = &[
    RomEntry {
        name: "pp-a-h0-a.9e",
        size: 0x20000,
        crc32: 0xFF4C83A4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l0-a.9d",
        size: 0x20000,
        crc32: 0x3374CE8F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-h1-.9f",
        size: 0x20000,
        crc32: 0xF6C82F48,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-h1-.9f",
        size: 0x20000,
        crc32: 0xF6C82F48,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l1-.9c",
        size: 0x20000,
        crc32: 0x5B07B087,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "pp-a-l1-.9c",
        size: 0x20000,
        crc32: 0x5B07B087,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_POUNDFORU_R1: &[RomEntry] = &[RomEntry {
    name: "pp-a-sp.4j",
    size: 0x10000,
    crc32: 0x3F458A5B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_POUNDFORU_R2: &[RomEntry] = &[
    RomEntry {
        name: "ppb-n0.ic21",
        size: 0x40000,
        crc32: 0x951A41F8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n1.ic22",
        size: 0x40000,
        crc32: 0xC609B7F2,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n2.ic35",
        size: 0x40000,
        crc32: 0x318C0B5F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppb-n3.ic10",
        size: 0x40000,
        crc32: 0x93DC9490,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_POUNDFORU_R3: &[RomEntry] = &[
    RomEntry {
        name: "ppa-g00.ic19",
        size: 0x20000,
        crc32: 0x8A88A174,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g10.ic11",
        size: 0x20000,
        crc32: 0xE48A66AC,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g20.ic18",
        size: 0x20000,
        crc32: 0x12B93E79,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ppa-g30.ic10",
        size: 0x20000,
        crc32: 0xFAA39AEE,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_POUNDFORU_R4: &[RomEntry] = &[RomEntry {
    name: "ppa-v0.ic6",
    size: 0x40000,
    crc32: 0x03321664,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_POUNDFORU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m85_b-1f-.ic5",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "m85_b-3f-.ic12",
        size: 0x100,
        crc32: 0x00000000,
        offset: 0x100,
        flags: RomFlags::NO_DUMP,
    },
];
static ROM_POUNDFORU_R6: &[RomEntry] = &[
    RomEntry {
        name: "m85_a-5h-.5h",
        size: 0x117,
        crc32: 0xA7CE2E57,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m85_a-6j-.6j",
        size: 0x117,
        crc32: 0x733ED0F9,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m85_b-1a-.ic1",
        size: 0x117,
        crc32: 0x3CF26744,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_POUNDFORU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORU_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORU_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORU_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: ROM_POUNDFORU_R4,
    },
    RomRegionDesc { name: "proms", total_size: 0x200, fill_byte: 0x00, entries: ROM_POUNDFORU_R5 },
    RomRegionDesc { name: "pals", total_size: 0x600, fill_byte: 0x00, entries: ROM_POUNDFORU_R6 },
];
/// ROM set descriptor for `poundforu` (Pound for Pound (US)).
pub static SET_POUNDFORU: RomSetDesc = RomSetDesc {
    shortname: "poundforu",
    parent: Some("poundfor"),
    bios: None,
    description: "Pound for Pound (US)",
    year: "1990",
    manufacturer: "Irem America",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: false,
    regions: REGIONS_POUNDFORU,
};

static ROM_LOHTB_R0: &[RomEntry] = &[
    RomEntry {
        name: "lohtb03.b",
        size: 0x20000,
        crc32: 0x8B845A70,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lohtb05.d",
        size: 0x20000,
        crc32: 0xE90F7623,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lohtb02.a",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lohtb02.a",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lohtb04.c",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lohtb04.c",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LOHTB_R1: &[RomEntry] = &[RomEntry {
    name: "lohtb01.02",
    size: 0x10000,
    crc32: 0xE4BD8F03,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHTB_R2: &[RomEntry] = &[
    RomEntry {
        name: "lohtb14.11",
        size: 0x10000,
        crc32: 0xDF5AC5EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb15.12",
        size: 0x10000,
        crc32: 0x45220B01,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb16.13",
        size: 0x10000,
        crc32: 0x25B85CFC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb17.14",
        size: 0x10000,
        crc32: 0x763FA4EC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb18.15",
        size: 0x10000,
        crc32: 0xD7ECF849,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb19.16",
        size: 0x10000,
        crc32: 0x35D1A808,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb20.17",
        size: 0x10000,
        crc32: 0x464D8579,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb21.18",
        size: 0x10000,
        crc32: 0xA73568C7,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB_R3: &[RomEntry] = &[
    RomEntry {
        name: "lohtb13.10",
        size: 0x10000,
        crc32: 0x359F17D4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb11.08",
        size: 0x10000,
        crc32: 0x73391E8A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb09.06",
        size: 0x10000,
        crc32: 0x7096D390,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb07.04",
        size: 0x10000,
        crc32: 0x71A27B81,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB_R4: &[RomEntry] = &[
    RomEntry {
        name: "lohtb12.09",
        size: 0x10000,
        crc32: 0x4D5E9B53,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb10.07",
        size: 0x10000,
        crc32: 0x4F75A26A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb08.05",
        size: 0x10000,
        crc32: 0x34854262,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lohtb06.03",
        size: 0x10000,
        crc32: 0xF923183C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHTB_R5: &[RomEntry] = &[];
static ROM_LOHTB_R6: &[RomEntry] = &[RomEntry {
    name: "gal16v8-25qp.ic3",
    size: 0x117,
    crc32: 0x6ACDFAFB,
    offset: 0x0,
    flags: RomFlags::OPTIONAL,
}];
static REGIONS_LOHTB: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_LOHTB_R0 },
    RomRegionDesc { name: "soundcpu", total_size: 0x10000, fill_byte: 0x00, entries: ROM_LOHTB_R1 },
    RomRegionDesc { name: "sprites", total_size: 0x80000, fill_byte: 0x00, entries: ROM_LOHTB_R2 },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTB_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHTB_R4 },
    RomRegionDesc { name: "samples", total_size: 0x10000, fill_byte: 0xFF, entries: ROM_LOHTB_R5 },
    RomRegionDesc { name: "plds", total_size: 0x117, fill_byte: 0x00, entries: ROM_LOHTB_R6 },
];
/// ROM set descriptor for `lohtb` (Legend of Hero Tonma (Playmark unprotected bootleg)).
pub static SET_LOHTB: RomSetDesc = RomSetDesc {
    shortname: "lohtb",
    parent: Some("loht"),
    bios: None,
    description: "Legend of Hero Tonma (Playmark unprotected bootleg)",
    year: "1989",
    manufacturer: "bootleg (Playmark)",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LOHTB,
};

static ROM_LOHT_MS_R0: &[RomEntry] = &[
    RomEntry {
        name: "6_lg_604.ic17",
        size: 0x10000,
        crc32: 0x7E84B6CE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6_lg_605.ic20",
        size: 0x10000,
        crc32: 0xABDCD211,
        offset: 0x20001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6_lg_601.ic8",
        size: 0x10000,
        crc32: 0x7E080CB8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6_lg_602.ic11",
        size: 0x10000,
        crc32: 0x150D1178,
        offset: 0x20000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6_lg_606.ic26",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6_lg_606.ic26",
        size: 0x20000,
        crc32: 0x714778B5,
        offset: 0xC0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6_lg_603.ic25",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "6_lg_603.ic25",
        size: 0x20000,
        crc32: 0x2F049B03,
        offset: 0xC0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LOHT_MS_R1: &[RomEntry] = &[RomEntry {
    name: "1_lg_1.ic12",
    size: 0x10000,
    crc32: 0x7AA26B54,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LOHT_MS_R2: &[RomEntry] = &[
    RomEntry {
        name: "5_lg_501.ic5",
        size: 0x10000,
        crc32: 0xDF5AC5EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_lg_503.ic14",
        size: 0x10000,
        crc32: 0x45220B01,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_lg_505.ic20",
        size: 0x10000,
        crc32: 0x25B85CFC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_lg_507.ic26",
        size: 0x10000,
        crc32: 0x763FA4EC,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_lg_502.ic6",
        size: 0x10000,
        crc32: 0xD7ECF849,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_lg_504.ic15",
        size: 0x10000,
        crc32: 0x35D1A808,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_lg_506.ic21",
        size: 0x10000,
        crc32: 0x464D8579,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5_lg_508.ic27",
        size: 0x10000,
        crc32: 0xA73568C7,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHT_MS_R3: &[RomEntry] = &[
    RomEntry {
        name: "8_lg_801.ic15",
        size: 0x10000,
        crc32: 0x359F17D4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_lg_803.ic22",
        size: 0x10000,
        crc32: 0x73391E8A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_lg_805.ic30",
        size: 0x10000,
        crc32: 0x7096D390,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_lg_807.ic37",
        size: 0x10000,
        crc32: 0x1C113901,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHT_MS_R4: &[RomEntry] = &[
    RomEntry {
        name: "8_lg_802.ic14",
        size: 0x10000,
        crc32: 0x4D5E9B53,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_lg_804.ic21",
        size: 0x10000,
        crc32: 0x4F75A26A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_lg_806.ic29",
        size: 0x10000,
        crc32: 0x34854262,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8_lg_808.ic36",
        size: 0x10000,
        crc32: 0xF923183C,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
];
static ROM_LOHT_MS_R5: &[RomEntry] = &[];
static ROM_LOHT_MS_R6: &[RomEntry] = &[
    RomEntry {
        name: "51_502_82s129n.ic10",
        size: 0x100,
        crc32: 0x15085E44,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "21_204_82s129an.ic4",
        size: 0x100,
        crc32: 0x74470450,
        offset: 0x100,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "21_209_82s129an.ic12",
        size: 0x100,
        crc32: 0x7922A7AB,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "1_105_82s123n.ic20",
        size: 0x20,
        crc32: 0x14D72781,
        offset: 0x300,
        flags: RomFlags::OPTIONAL,
    },
];
static ROM_LOHT_MS_R7: &[RomEntry] = &[
    RomEntry {
        name: "51_p0503_pal16r6.ic46",
        size: 0x104,
        crc32: 0x07EB86D2,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "5_5136_gal16v8-25lp.ic9",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "5_5236_gal16v8-25lp.ic8",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "6_686_gal16v8.ic13",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "6_8638_gal16v8.ic7",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "6_subcpu_8600_gal16v8.ic3",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "7_7136_gal20v8-25lp.ic7",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "7_7236_gal20v8-25lp.ic54",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "7_7336_gal16v8.ic55",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "7_7436_gal16v8.ic9",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "7_7536_gal16v8.ic59",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "7_7636_gal20v8-25lp.ic44",
        size: 0x1,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
];
static REGIONS_LOHT_MS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_LOHT_MS_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_LOHT_MS_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_LOHT_MS_R2,
    },
    RomRegionDesc { name: "tiles0", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHT_MS_R3 },
    RomRegionDesc { name: "tiles1", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LOHT_MS_R4 },
    RomRegionDesc {
        name: "samples",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: ROM_LOHT_MS_R5,
    },
    RomRegionDesc { name: "prom", total_size: 0x320, fill_byte: 0xFF, entries: ROM_LOHT_MS_R6 },
    RomRegionDesc { name: "plds", total_size: 0x104, fill_byte: 0xFF, entries: ROM_LOHT_MS_R7 },
];
/// ROM set descriptor for `loht_ms` (Legend of Hero Tonma (Gaelco bootleg, Modular System)).
pub static SET_LOHT_MS: RomSetDesc = RomSetDesc {
    shortname: "loht_ms",
    parent: Some("loht"),
    bios: None,
    description: "Legend of Hero Tonma (Gaelco bootleg, Modular System)",
    year: "1989",
    manufacturer: "bootleg (Gaelco / Ervisa)",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LOHT_MS,
};

static ROM_HHARRYB2_R0: &[RomEntry] = &[
    RomEntry {
        name: "3.ic30",
        size: 0x20000,
        crc32: 0x026001F0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "1.ic33",
        size: 0x20000,
        crc32: 0x4E0E6EFF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4.ic29",
        size: 0x10000,
        crc32: 0x31B741C5,
        offset: 0x60001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "4.ic29",
        size: 0x10000,
        crc32: 0x31B741C5,
        offset: 0xE0001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2.ic32",
        size: 0x10000,
        crc32: 0xB23E966C,
        offset: 0x60000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2.ic32",
        size: 0x10000,
        crc32: 0xB23E966C,
        offset: 0xE0000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HHARRYB2_R1: &[RomEntry] = &[
    RomEntry {
        name: "5.ic23",
        size: 0x10000,
        crc32: 0x6857913A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.ic22",
        size: 0x10000,
        crc32: 0x812F94A2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRYB2_R2: &[RomEntry] = &[
    RomEntry { name: "ic1", size: 0x10000, crc32: 0xA033002B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ic30",
        size: 0x10000,
        crc32: 0x2F8438E9,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic2",
        size: 0x10000,
        crc32: 0x17D25F87,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic31",
        size: 0x10000,
        crc32: 0xF548C48F,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic3",
        size: 0x10000,
        crc32: 0xAA0256A0,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic32",
        size: 0x10000,
        crc32: 0x85143B72,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic4",
        size: 0x10000,
        crc32: 0x2BE70871,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic33",
        size: 0x10000,
        crc32: 0xEB0AE4A1,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRYB2_R3: &[RomEntry] = &[
    RomEntry {
        name: "8.ic139",
        size: 0x10000,
        crc32: 0x208796B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.ic140",
        size: 0x10000,
        crc32: 0xF5F56B2A,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.ic137",
        size: 0x10000,
        crc32: 0xB4A7F490,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.ic138",
        size: 0x10000,
        crc32: 0xD194EA08,
        offset: 0x30000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.ic135",
        size: 0x10000,
        crc32: 0x34FE8F7F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.ic136",
        size: 0x10000,
        crc32: 0x2B06BCC3,
        offset: 0x50000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.ic133",
        size: 0x10000,
        crc32: 0x4B0E92F4,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.ic134",
        size: 0x10000,
        crc32: 0x94B96BFA,
        offset: 0x70000,
        flags: RomFlags::NONE,
    },
];
static ROM_HHARRYB2_R4: &[RomEntry] = &[];
static REGIONS_HHARRYB2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB2_R1,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB2_R2,
    },
    RomRegionDesc {
        name: "tiles0",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: ROM_HHARRYB2_R3,
    },
    RomRegionDesc {
        name: "samples",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROM_HHARRYB2_R4,
    },
];
/// ROM set descriptor for `hharryb2` (Hammerin' Harry (Playmark bootleg)).
pub static SET_HHARRYB2: RomSetDesc = RomSetDesc {
    shortname: "hharryb2",
    parent: Some("hharry"),
    bios: None,
    description: "Hammerin' Harry (Playmark bootleg)",
    year: "1990",
    manufacturer: "bootleg (Playmark)",
    driver_id: "m72",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 55.017605633803,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HHARRYB2,
};

/// All static ROM set descriptors for the Irem `m72` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_RTYPE,
    &SET_RTYPEJ,
    &SET_RTYPEJP,
    &SET_RTYPEU,
    &SET_RTYPEB,
    &SET_BCHOPPER,
    &SET_MRHELI,
    &SET_NSPIRIT,
    &SET_NSPIRITJ,
    &SET_IMGFIGHT,
    &SET_IMGFIGHTJ,
    &SET_IMGFIGHTJB,
    &SET_LOHT,
    &SET_LOHTJ,
    &SET_LOHTB2,
    &SET_LOHTB3,
    &SET_XMULTIPLM72,
    &SET_DBREEDM72,
    &SET_DBREEDJM72,
    &SET_GALLOPM72,
    &SET_AIRDUELM72,
    &SET_AIRDUELJM72,
    &SET_DKGENSANM72,
    &SET_XMULTIPL,
    &SET_DBREED,
    &SET_HHARRY,
    &SET_MAJTITLE,
    &SET_MAJTITLEJ,
    &SET_AIRDUEL,
    &SET_AIRDUELU,
    &SET_DKGENSANM82,
    &SET_RTYPEM82B,
    &SET_RTYPE2M82B,
    &SET_HHARRYU,
    &SET_DKGENSAN,
    &SET_DKGENSANA,
    &SET_HHARRYB,
    &SET_RTYPE2,
    &SET_RTYPE2J,
    &SET_RTYPE2JC,
    &SET_COSMCCOP,
    &SET_GALLOP,
    &SET_LTSWORDS,
    &SET_KENGO,
    &SET_KENGOJ,
    &SET_POUNDFOR,
    &SET_POUNDFORJ,
    &SET_POUNDFORU,
    &SET_LOHTB,
    &SET_LOHT_MS,
    &SET_HHARRYB2,
];
