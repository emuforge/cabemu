//! Static ROM set manifests for the Irem `m90` arcade board family.
//!
//! Derived from MAME `src/mame/irem/m90.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static ROM_HASAMU_R0: &[RomEntry] = &[
    RomEntry {
        name: "hasc-p1.ic62",
        size: 0x20000,
        crc32: 0x53DF9834,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hasc-p0.ic65",
        size: 0x20000,
        crc32: 0xDFF0BA6E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HASAMU_R1: &[RomEntry] = &[RomEntry {
    name: "hasc-sp.ic23",
    size: 0x10000,
    crc32: 0x259B1687,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HASAMU_R2: &[RomEntry] = &[
    RomEntry {
        name: "hasc-c0.ic66",
        size: 0x20000,
        crc32: 0xDD5A2174,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hasc-c1.ic67",
        size: 0x20000,
        crc32: 0x76B8217C,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hasc-c2.ic68",
        size: 0x20000,
        crc32: 0xD90F9A68,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hasc-c3.ic69",
        size: 0x20000,
        crc32: 0x6CFE0D39,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_HASAMU_R3: &[RomEntry] = &[];
static REGIONS_HASAMU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_HASAMU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_HASAMU_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: ROM_HASAMU_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_HASAMU_R3 },
];
/// ROM set descriptor for `hasamu` (Hasamu (Japan)).
pub static SET_HASAMU: RomSetDesc = RomSetDesc {
    shortname: "hasamu",
    parent: None,
    bios: None,
    description: "Hasamu (Japan)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HASAMU,
};

static ROM_DYNABLST_R0: &[RomEntry] = &[
    RomEntry {
        name: "bbm-cp1e.ic62",
        size: 0x20000,
        crc32: 0x27667681,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bbm-cp0e.ic65",
        size: 0x20000,
        crc32: 0x95DB7A67,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DYNABLST_R1: &[RomEntry] = &[RomEntry {
    name: "bbm-sp.ic23",
    size: 0x10000,
    crc32: 0x251090CD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DYNABLST_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm-c0.ic66",
        size: 0x40000,
        crc32: 0x695D2019,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c1.ic67",
        size: 0x40000,
        crc32: 0x4C7C8BBC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c2.ic68",
        size: 0x40000,
        crc32: 0x0700D406,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c3.ic69",
        size: 0x40000,
        crc32: 0x3C3613AF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_DYNABLST_R3: &[RomEntry] = &[RomEntry {
    name: "bbm-v0.ic20",
    size: 0x20000,
    crc32: 0x0FA803FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DYNABLST: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLST_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DYNABLST_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_DYNABLST_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_DYNABLST_R3 },
];
/// ROM set descriptor for `dynablst` (Dynablaster / Bomber Man).
pub static SET_DYNABLST: RomSetDesc = RomSetDesc {
    shortname: "dynablst",
    parent: None,
    bios: None,
    description: "Dynablaster / Bomber Man",
    year: "1991",
    manufacturer: "Irem (licensed from Hudson Soft)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DYNABLST,
};

static ROM_BOMBRMAN_R0: &[RomEntry] = &[
    RomEntry {
        name: "bbm-p1.ic62",
        size: 0x20000,
        crc32: 0x982BD166,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bbm-p0.ic65",
        size: 0x20000,
        crc32: 0x0A20AFCC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BOMBRMAN_R1: &[RomEntry] = &[RomEntry {
    name: "bbm-sp.ic23",
    size: 0x10000,
    crc32: 0x251090CD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BOMBRMAN_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm-c0.ic66",
        size: 0x40000,
        crc32: 0x695D2019,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c1.ic67",
        size: 0x40000,
        crc32: 0x4C7C8BBC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c2.ic68",
        size: 0x40000,
        crc32: 0x0700D406,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c3.ic69",
        size: 0x40000,
        crc32: 0x3C3613AF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_BOMBRMAN_R3: &[RomEntry] = &[RomEntry {
    name: "bbm-v0.ic20",
    size: 0x20000,
    crc32: 0x0FA803FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_BOMBRMAN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_BOMBRMAN_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_BOMBRMAN_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_BOMBRMAN_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_BOMBRMAN_R3 },
];
/// ROM set descriptor for `bombrman` (Bomber Man (Japan)).
pub static SET_BOMBRMAN: RomSetDesc = RomSetDesc {
    shortname: "bombrman",
    parent: Some("dynablst"),
    bios: None,
    description: "Bomber Man (Japan)",
    year: "1991",
    manufacturer: "Irem (licensed from Hudson Soft)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_BOMBRMAN,
};

static ROM_ATOMPUNK_R0: &[RomEntry] = &[
    RomEntry {
        name: "bbm-cp0d.ic65",
        size: 0x20000,
        crc32: 0x860C0479,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bbm-cp1d.ic62",
        size: 0x20000,
        crc32: 0xBE57BF74,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_ATOMPUNK_R1: &[RomEntry] = &[RomEntry {
    name: "bbm-sp.ic23",
    size: 0x10000,
    crc32: 0x251090CD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_ATOMPUNK_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm-c0.ic66",
        size: 0x40000,
        crc32: 0x695D2019,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c1.ic67",
        size: 0x40000,
        crc32: 0x4C7C8BBC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c2.ic68",
        size: 0x40000,
        crc32: 0x0700D406,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c3.ic69",
        size: 0x40000,
        crc32: 0x3C3613AF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_ATOMPUNK_R3: &[RomEntry] = &[RomEntry {
    name: "bbm-v0.20",
    size: 0x20000,
    crc32: 0x0FA803FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_ATOMPUNK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_ATOMPUNK_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_ATOMPUNK_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_ATOMPUNK_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_ATOMPUNK_R3 },
];
/// ROM set descriptor for `atompunk` (Atomic Punk (US)).
pub static SET_ATOMPUNK: RomSetDesc = RomSetDesc {
    shortname: "atompunk",
    parent: Some("dynablst"),
    bios: None,
    description: "Atomic Punk (US)",
    year: "1991",
    manufacturer: "Irem America (licensed from Hudson Soft)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ATOMPUNK,
};

static ROM_DYNABLSTB_R0: &[RomEntry] = &[
    RomEntry {
        name: "db2-26.ic26",
        size: 0x20000,
        crc32: 0xA78C72F8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "db3-25.ic25",
        size: 0x20000,
        crc32: 0xBF3137C3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DYNABLSTB_R1: &[RomEntry] = &[RomEntry {
    name: "db1-17.ic17",
    size: 0x10000,
    crc32: 0xE693C32F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DYNABLSTB_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm-c0.ic66",
        size: 0x40000,
        crc32: 0x695D2019,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c1.ic67",
        size: 0x40000,
        crc32: 0x4C7C8BBC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c2.ic68",
        size: 0x40000,
        crc32: 0x0700D406,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm-c3.ic69",
        size: 0x40000,
        crc32: 0x3C3613AF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_DYNABLSTB_R3: &[RomEntry] = &[];
static REGIONS_DYNABLSTB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB_R2,
    },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_DYNABLSTB_R3 },
];
/// ROM set descriptor for `dynablstb` (Dynablaster / Bomber Man (bootleg, set 1)).
pub static SET_DYNABLSTB: RomSetDesc = RomSetDesc {
    shortname: "dynablstb",
    parent: Some("dynablst"),
    bios: None,
    description: "Dynablaster / Bomber Man (bootleg, set 1)",
    year: "1992",
    manufacturer: "bootleg (Seitu)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DYNABLSTB,
};

static ROM_DYNABLSTB2_R0: &[RomEntry] = &[
    RomEntry {
        name: "2.bin",
        size: 0x20000,
        crc32: 0x9C3E996A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3.bin",
        size: 0x20000,
        crc32: 0x697A2ED9,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DYNABLSTB2_R1: &[RomEntry] = &[RomEntry {
    name: "1.ic17",
    size: 0x10000,
    crc32: 0xE693C32F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DYNABLSTB2_R2: &[RomEntry] = &[
    RomEntry {
        name: "7.ic104",
        size: 0x40000,
        crc32: 0x695D2019,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.ic105",
        size: 0x40000,
        crc32: 0x4C7C8BBC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic108",
        size: 0x40000,
        crc32: 0x0700D406,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic107",
        size: 0x40000,
        crc32: 0x3C3613AF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_DYNABLSTB2_R3: &[RomEntry] = &[];
static REGIONS_DYNABLSTB2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB2_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB2_R2,
    },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_DYNABLSTB2_R3 },
];
/// ROM set descriptor for `dynablstb2` (Dynablaster / Bomber Man (bootleg, set 2)).
pub static SET_DYNABLSTB2: RomSetDesc = RomSetDesc {
    shortname: "dynablstb2",
    parent: Some("dynablst"),
    bios: None,
    description: "Dynablaster / Bomber Man (bootleg, set 2)",
    year: "1992",
    manufacturer: "bootleg (Seitu)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DYNABLSTB2,
};

static ROM_DYNABLSTB3_R0: &[RomEntry] = &[
    RomEntry {
        name: "2.ic26",
        size: 0x20000,
        crc32: 0x08B1573E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "3.ic25",
        size: 0x20000,
        crc32: 0xBBF540AD,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DYNABLSTB3_R1: &[RomEntry] = &[RomEntry {
    name: "1.ic17",
    size: 0x10000,
    crc32: 0xE693C32F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DYNABLSTB3_R2: &[RomEntry] = &[
    RomEntry {
        name: "7.ic104",
        size: 0x40000,
        crc32: 0x695D2019,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.ic105",
        size: 0x40000,
        crc32: 0x4C7C8BBC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.ic108",
        size: 0x40000,
        crc32: 0x0700D406,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.ic107",
        size: 0x40000,
        crc32: 0x3C3613AF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_DYNABLSTB3_R3: &[RomEntry] = &[];
static REGIONS_DYNABLSTB3: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB3_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB3_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB3_R2,
    },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_DYNABLSTB3_R3 },
];
/// ROM set descriptor for `dynablstb3` (Dynablaster / Bomber Man (bootleg, set 3)).
pub static SET_DYNABLSTB3: RomSetDesc = RomSetDesc {
    shortname: "dynablstb3",
    parent: Some("dynablst"),
    bios: None,
    description: "Dynablaster / Bomber Man (bootleg, set 3)",
    year: "1992",
    manufacturer: "bootleg (Seitu)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DYNABLSTB3,
};

static ROM_DYNABLSTB4_R0: &[RomEntry] = &[
    RomEntry { name: "2", size: 0x20000, crc32: 0xE89027CF, offset: 0x1, flags: RomFlags::SKIP_1 },
    RomEntry { name: "3", size: 0x20000, crc32: 0xD123A2E2, offset: 0x0, flags: RomFlags::SKIP_1 },
];
static ROM_DYNABLSTB4_R1: &[RomEntry] =
    &[RomEntry { name: "1", size: 0x10000, crc32: 0xE693C32F, offset: 0x0, flags: RomFlags::NONE }];
static ROM_DYNABLSTB4_R2: &[RomEntry] = &[
    RomEntry { name: "7", size: 0x40000, crc32: 0x695D2019, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6",
        size: 0x40000,
        crc32: 0x4C7C8BBC,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5",
        size: 0x40000,
        crc32: 0x0700D406,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4",
        size: 0x40000,
        crc32: 0x3C3613AF,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_DYNABLSTB4_R3: &[RomEntry] = &[];
static REGIONS_DYNABLSTB4: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB4_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB4_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DYNABLSTB4_R2,
    },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_DYNABLSTB4_R3 },
];
/// ROM set descriptor for `dynablstb4` (Dynablaster / Bomber Man (bootleg, set 4)).
pub static SET_DYNABLSTB4: RomSetDesc = RomSetDesc {
    shortname: "dynablstb4",
    parent: Some("dynablst"),
    bios: None,
    description: "Dynablaster / Bomber Man (bootleg, set 4)",
    year: "1992",
    manufacturer: "bootleg (Seitu)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DYNABLSTB4,
};

static ROM_DICEGAME_R0: &[RomEntry] = &[
    RomEntry {
        name: "dice-p1.ic61",
        size: 0x20000,
        crc32: 0x8F2257D8,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dice-p0.ic65",
        size: 0x20000,
        crc32: 0x9C191D18,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DICEGAME_R1: &[RomEntry] = &[RomEntry {
    name: "dice-sp.ic23",
    size: 0x20000,
    crc32: 0x73E8796E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DICEGAME_R2: &[RomEntry] = &[
    RomEntry {
        name: "dice-c0.ic66",
        size: 0x20000,
        crc32: 0xA1EDA342,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dice-c1.ic67",
        size: 0x20000,
        crc32: 0x20850A15,
        offset: 0x20000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dice-c2.ic68",
        size: 0x20000,
        crc32: 0x6C39915F,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dice-c3.ic69",
        size: 0x20000,
        crc32: 0x81D58E68,
        offset: 0x60000,
        flags: RomFlags::NONE,
    },
];
static ROM_DICEGAME_R3: &[RomEntry] = &[RomEntry {
    name: "dice-v0.ic20",
    size: 0x20000,
    crc32: 0x04DC9196,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DICEGAME: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DICEGAME_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DICEGAME_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x80000, fill_byte: 0x00, entries: ROM_DICEGAME_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_DICEGAME_R3 },
];
/// ROM set descriptor for `dicegame` (Dice - The Dice Game!).
pub static SET_DICEGAME: RomSetDesc = RomSetDesc {
    shortname: "dicegame",
    parent: None,
    bios: None,
    description: "Dice - The Dice Game!",
    year: "1991",
    manufacturer: "bootleg (Tuning)",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DICEGAME,
};

static ROM_BBMANW_R0: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-h0-b.ic77",
        size: 0x40000,
        crc32: 0x567D3709,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bbm2-l0-b.ic79",
        size: 0x40000,
        crc32: 0xE762C22B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BBMANW_R1: &[RomEntry] = &[RomEntry {
    name: "bbm2-sp.ic33",
    size: 0x10000,
    crc32: 0x6BC1689E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BBMANW_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-c0.ic81",
        size: 0x40000,
        crc32: 0xE7CE058A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c1.ic82",
        size: 0x40000,
        crc32: 0x636A78A9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c2.ic83",
        size: 0x40000,
        crc32: 0x9AC2142F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c3.ic84",
        size: 0x40000,
        crc32: 0x47AF1750,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_BBMANW_R3: &[RomEntry] = &[RomEntry {
    name: "bbm2-v0.ic30",
    size: 0x20000,
    crc32: 0x4AD889ED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_BBMANW: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_BBMANW_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_BBMANW_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_BBMANW_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_BBMANW_R3 },
];
/// ROM set descriptor for `bbmanw` (Bomber Man World / New Dyna Blaster - Global Quest).
pub static SET_BBMANW: RomSetDesc = RomSetDesc {
    shortname: "bbmanw",
    parent: None,
    bios: None,
    description: "Bomber Man World / New Dyna Blaster - Global Quest",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_BBMANW,
};

static ROM_BBMANWJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-h0.ic77",
        size: 0x40000,
        crc32: 0xE1407B91,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bbm2-l0.ic79",
        size: 0x40000,
        crc32: 0x20873B49,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BBMANWJ_R1: &[RomEntry] = &[RomEntry {
    name: "bbm2-sp-a.ic33",
    size: 0x10000,
    crc32: 0xA4B0A66E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BBMANWJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-c0.ic81",
        size: 0x40000,
        crc32: 0xE7CE058A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c1.ic82",
        size: 0x40000,
        crc32: 0x636A78A9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c2.ic83",
        size: 0x40000,
        crc32: 0x9AC2142F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c3.ic84",
        size: 0x40000,
        crc32: 0x47AF1750,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_BBMANWJ_R3: &[RomEntry] = &[RomEntry {
    name: "bbm2-v0-b.ic30",
    size: 0x20000,
    crc32: 0x0AE655FF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_BBMANWJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_BBMANWJ_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_BBMANWJ_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_BBMANWJ_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_BBMANWJ_R3 },
];
/// ROM set descriptor for `bbmanwj` (Bomber Man World (Japan)).
pub static SET_BBMANWJ: RomSetDesc = RomSetDesc {
    shortname: "bbmanwj",
    parent: Some("bbmanw"),
    bios: None,
    description: "Bomber Man World (Japan)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_BBMANWJ,
};

static ROM_BBMANWJA_R0: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-h0.ic77",
        size: 0x40000,
        crc32: 0xE1407B91,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bbm2-l0.ic79",
        size: 0x40000,
        crc32: 0x20873B49,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BBMANWJA_R1: &[RomEntry] = &[RomEntry {
    name: "bbm2-sp-b.ic33",
    size: 0x10000,
    crc32: 0xB8D8108C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BBMANWJA_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-c0.ic81",
        size: 0x40000,
        crc32: 0xE7CE058A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c1.ic82",
        size: 0x40000,
        crc32: 0x636A78A9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c2.ic83",
        size: 0x40000,
        crc32: 0x9AC2142F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c3.ic84",
        size: 0x40000,
        crc32: 0x47AF1750,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_BBMANWJA_R3: &[RomEntry] = &[RomEntry {
    name: "bbm2-v0-b.ic30",
    size: 0x20000,
    crc32: 0x0AE655FF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_BBMANWJA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_BBMANWJA_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_BBMANWJA_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_BBMANWJA_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_BBMANWJA_R3 },
];
/// ROM set descriptor for `bbmanwja` (Bomber Man World (Japan, revised sound hardware)).
pub static SET_BBMANWJA: RomSetDesc = RomSetDesc {
    shortname: "bbmanwja",
    parent: Some("bbmanw"),
    bios: None,
    description: "Bomber Man World (Japan, revised sound hardware)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_BBMANWJA,
};

static ROM_NEWAPUNK_R0: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-h0-a.ic77",
        size: 0x40000,
        crc32: 0x7D858682,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bbm2-l0-a.ic79",
        size: 0x40000,
        crc32: 0xC7568031,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_NEWAPUNK_R1: &[RomEntry] = &[RomEntry {
    name: "bbm2-sp.ic33",
    size: 0x10000,
    crc32: 0x6BC1689E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NEWAPUNK_R2: &[RomEntry] = &[
    RomEntry {
        name: "bbm2-c0.ic81",
        size: 0x40000,
        crc32: 0xE7CE058A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c1.ic82",
        size: 0x40000,
        crc32: 0x636A78A9,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c2.ic83",
        size: 0x40000,
        crc32: 0x9AC2142F,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bbm2-c3.ic84",
        size: 0x40000,
        crc32: 0x47AF1750,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_NEWAPUNK_R3: &[RomEntry] = &[RomEntry {
    name: "bbm2-v0.ic30",
    size: 0x20000,
    crc32: 0x4AD889ED,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_NEWAPUNK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_NEWAPUNK_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_NEWAPUNK_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_NEWAPUNK_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_NEWAPUNK_R3 },
];
/// ROM set descriptor for `newapunk` (New Atomic Punk - Global Quest (US)).
pub static SET_NEWAPUNK: RomSetDesc = RomSetDesc {
    shortname: "newapunk",
    parent: Some("bbmanw"),
    bios: None,
    description: "New Atomic Punk - Global Quest (US)",
    year: "1992",
    manufacturer: "Irem America",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_NEWAPUNK,
};

static ROM_BOMBLORD_R0: &[RomEntry] = &[
    RomEntry {
        name: "27c020_3.u6",
        size: 0x40000,
        crc32: 0x65D5C54A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27c020_4.u5",
        size: 0x40000,
        crc32: 0xCFE65F81,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BOMBLORD_R1: &[RomEntry] = &[RomEntry {
    name: "27c512_1.u100",
    size: 0x10000,
    crc32: 0x6BC1689E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BOMBLORD_R2: &[RomEntry] = &[
    RomEntry {
        name: "27c020_5.u69",
        size: 0x40000,
        crc32: 0x3DED3278,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c020_6.u70",
        size: 0x40000,
        crc32: 0x1C489632,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c020_7.u71",
        size: 0x40000,
        crc32: 0xCC2B6237,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c020_8.u72",
        size: 0x40000,
        crc32: 0x6A423B24,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_BOMBLORD_R3: &[RomEntry] = &[RomEntry {
    name: "27c010_2.u104",
    size: 0x20000,
    crc32: 0x37D356BD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BOMBLORD_R4: &[RomEntry] = &[
    RomEntry {
        name: "palce16v8h.u45",
        size: 0x117,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "palce16v8h.u119",
        size: 0x117,
        crc32: 0x00000000,
        offset: 0x200,
        flags: RomFlags::NO_DUMP,
    },
    RomEntry {
        name: "palce22v10h.u105",
        size: 0x2DD,
        crc32: 0x00000000,
        offset: 0x400,
        flags: RomFlags::NO_DUMP,
    },
];
static REGIONS_BOMBLORD: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_BOMBLORD_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_BOMBLORD_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_BOMBLORD_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_BOMBLORD_R3 },
    RomRegionDesc { name: "plds", total_size: 0x700, fill_byte: 0x00, entries: ROM_BOMBLORD_R4 },
];
/// ROM set descriptor for `bomblord` (Bomber Lord (bootleg)).
pub static SET_BOMBLORD: RomSetDesc = RomSetDesc {
    shortname: "bomblord",
    parent: Some("bbmanw"),
    bios: None,
    description: "Bomber Lord (bootleg)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_BOMBLORD,
};

static ROM_QUIZF1_R0: &[RomEntry] = &[
    RomEntry {
        name: "qf1-h0-.ic77",
        size: 0x40000,
        crc32: 0x280E3049,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "qf1-l0-.ic79",
        size: 0x40000,
        crc32: 0x94588A6F,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_QUIZF1_R1: &[RomEntry] = &[
    RomEntry {
        name: "qf1-h1-.ic78",
        size: 0x80000,
        crc32: 0xC6C2EB2B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "qf1-l1-.ic80",
        size: 0x80000,
        crc32: 0x3132C144,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_QUIZF1_R2: &[RomEntry] = &[RomEntry {
    name: "qf1-sp-.ic33",
    size: 0x10000,
    crc32: 0x0664FA9F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_QUIZF1_R3: &[RomEntry] = &[
    RomEntry {
        name: "qf1-c0-.ic81",
        size: 0x80000,
        crc32: 0xC26B521E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qf1-c1-.ic82",
        size: 0x80000,
        crc32: 0xDB9D7394,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qf1-c2-.ic83",
        size: 0x80000,
        crc32: 0x0B1460AE,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qf1-c3-.ic84",
        size: 0x80000,
        crc32: 0x2D32FF37,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_QUIZF1_R4: &[RomEntry] = &[RomEntry {
    name: "qf1-v0-.ic30",
    size: 0x40000,
    crc32: 0xB8D16E7C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_QUIZF1: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_QUIZF1_R0,
    },
    RomRegionDesc { name: "user1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_QUIZF1_R1 },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_QUIZF1_R2,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_QUIZF1_R3 },
    RomRegionDesc { name: "m72", total_size: 0x40000, fill_byte: 0x00, entries: ROM_QUIZF1_R4 },
];
/// ROM set descriptor for `quizf1` (Quiz F1 1-2 Finish (Japan)).
pub static SET_QUIZF1: RomSetDesc = RomSetDesc {
    shortname: "quizf1",
    parent: None,
    bios: None,
    description: "Quiz F1 1-2 Finish (Japan)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_QUIZF1,
};

static ROM_RISKCHAL_R0: &[RomEntry] = &[
    RomEntry {
        name: "l4-a-h0-b.ic77",
        size: 0x40000,
        crc32: 0x4C9B5344,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "l4-a-l0-b.ic79",
        size: 0x40000,
        crc32: 0x0455895A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RISKCHAL_R1: &[RomEntry] = &[RomEntry {
    name: "l4_a-sp.ic33",
    size: 0x10000,
    crc32: 0xBB80094E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RISKCHAL_R2: &[RomEntry] = &[
    RomEntry {
        name: "rc_c0.ic81",
        size: 0x80000,
        crc32: 0x84D0B907,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rc_c1.ic82",
        size: 0x80000,
        crc32: 0xCB3784EF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rc_c2.ic83",
        size: 0x80000,
        crc32: 0x687164D7,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rc_c3.ic84",
        size: 0x80000,
        crc32: 0xC86BE6AF,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_RISKCHAL_R3: &[RomEntry] = &[RomEntry {
    name: "rc_v0.ic30",
    size: 0x40000,
    crc32: 0xCDDAC360,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_RISKCHAL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RISKCHAL_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_RISKCHAL_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_RISKCHAL_R2 },
    RomRegionDesc { name: "m72", total_size: 0x40000, fill_byte: 0x00, entries: ROM_RISKCHAL_R3 },
];
/// ROM set descriptor for `riskchal` (Risky Challenge).
pub static SET_RISKCHAL: RomSetDesc = RomSetDesc {
    shortname: "riskchal",
    parent: None,
    bios: None,
    description: "Risky Challenge",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RISKCHAL,
};

static ROM_GUSSUN_R0: &[RomEntry] = &[
    RomEntry {
        name: "l4_a-h0.ic77",
        size: 0x40000,
        crc32: 0x9D585E61,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "l4_a-l0.ic79",
        size: 0x40000,
        crc32: 0xC7B4C519,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUSSUN_R1: &[RomEntry] = &[RomEntry {
    name: "l4_a-sp.ic33",
    size: 0x10000,
    crc32: 0xBB80094E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GUSSUN_R2: &[RomEntry] = &[
    RomEntry {
        name: "rc_c0.ic81",
        size: 0x80000,
        crc32: 0x84D0B907,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rc_c1.ic82",
        size: 0x80000,
        crc32: 0xCB3784EF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rc_c2.ic83",
        size: 0x80000,
        crc32: 0x687164D7,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rc_c3.ic84",
        size: 0x80000,
        crc32: 0xC86BE6AF,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUSSUN_R3: &[RomEntry] = &[RomEntry {
    name: "rc_v0.ic30",
    size: 0x40000,
    crc32: 0xCDDAC360,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_GUSSUN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUSSUN_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_GUSSUN_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_GUSSUN_R2 },
    RomRegionDesc { name: "m72", total_size: 0x40000, fill_byte: 0x00, entries: ROM_GUSSUN_R3 },
];
/// ROM set descriptor for `gussun` (Gussun Oyoyo (Japan)).
pub static SET_GUSSUN: RomSetDesc = RomSetDesc {
    shortname: "gussun",
    parent: Some("riskchal"),
    bios: None,
    description: "Gussun Oyoyo (Japan)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GUSSUN,
};

static ROM_MATCHIT2_R0: &[RomEntry] = &[
    RomEntry {
        name: "sis2-h0-b.ic77",
        size: 0x40000,
        crc32: 0x9A2556AC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sis2-l0-b.ic79",
        size: 0x40000,
        crc32: 0xD35D948A,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MATCHIT2_R1: &[RomEntry] = &[RomEntry {
    name: "sis2-sp-.ic33",
    size: 0x10000,
    crc32: 0x6FC0FF3A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MATCHIT2_R2: &[RomEntry] = &[
    RomEntry {
        name: "sis2_c0.ic81",
        size: 0x80000,
        crc32: 0x5A7CB88F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sis2_c1.ic82",
        size: 0x80000,
        crc32: 0x54A7852C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sis2_c2.ic83",
        size: 0x80000,
        crc32: 0x2BD65DC6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sis2_c3.ic84",
        size: 0x80000,
        crc32: 0x876D5FDB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_MATCHIT2_R3: &[RomEntry] = &[];
static REGIONS_MATCHIT2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MATCHIT2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_MATCHIT2_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_MATCHIT2_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_MATCHIT2_R3 },
];
/// ROM set descriptor for `matchit2` (Match It II).
pub static SET_MATCHIT2: RomSetDesc = RomSetDesc {
    shortname: "matchit2",
    parent: None,
    bios: None,
    description: "Match It II",
    year: "1993",
    manufacturer: "Tamtex",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MATCHIT2,
};

static ROM_SHISEN2_R0: &[RomEntry] = &[
    RomEntry {
        name: "sis2-h0-.rom",
        size: 0x40000,
        crc32: 0x6FAE0AEA,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sis2-l0-.rom",
        size: 0x40000,
        crc32: 0x2AF25182,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SHISEN2_R1: &[RomEntry] = &[RomEntry {
    name: "sis2-sp-.rom",
    size: 0x10000,
    crc32: 0x6FC0FF3A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_SHISEN2_R2: &[RomEntry] = &[
    RomEntry {
        name: "sis2_c0.ic81",
        size: 0x80000,
        crc32: 0x5A7CB88F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sis2_c1.ic82",
        size: 0x80000,
        crc32: 0x54A7852C,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sis2_c2.ic83",
        size: 0x80000,
        crc32: 0x2BD65DC6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sis2_c3.ic84",
        size: 0x80000,
        crc32: 0x876D5FDB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_SHISEN2_R3: &[RomEntry] = &[];
static REGIONS_SHISEN2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_SHISEN2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROM_SHISEN2_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_SHISEN2_R2 },
    RomRegionDesc { name: "m72", total_size: 0x20000, fill_byte: 0x00, entries: ROM_SHISEN2_R3 },
];
/// ROM set descriptor for `shisen2` (Shisensho II).
pub static SET_SHISEN2: RomSetDesc = RomSetDesc {
    shortname: "shisen2",
    parent: Some("matchit2"),
    bios: None,
    description: "Shisensho II",
    year: "1993",
    manufacturer: "Tamtex",
    driver_id: "m90",
    screen: ScreenSpec {
        width: 384,
        height: 256,
        refresh_hz: 60.000000000000,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SHISEN2,
};

/// All static ROM set descriptors for the Irem `m90` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_HASAMU,
    &SET_DYNABLST,
    &SET_BOMBRMAN,
    &SET_ATOMPUNK,
    &SET_DYNABLSTB,
    &SET_DYNABLSTB2,
    &SET_DYNABLSTB3,
    &SET_DYNABLSTB4,
    &SET_DICEGAME,
    &SET_BBMANW,
    &SET_BBMANWJ,
    &SET_BBMANWJA,
    &SET_NEWAPUNK,
    &SET_BOMBLORD,
    &SET_QUIZF1,
    &SET_RISKCHAL,
    &SET_GUSSUN,
    &SET_MATCHIT2,
    &SET_SHISEN2,
];
