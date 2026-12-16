//! Static ROM set manifests for the Irem `m92` arcade board family.
//!
//! Derived from MAME `src/mame/irem/m92.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static ROM_GUNFORCE_R0: &[RomEntry] = &[
    RomEntry {
        name: "gf_b-h0-c.ic28",
        size: 0x20000,
        crc32: 0xC09BB634,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-l0-c.ic25",
        size: 0x20000,
        crc32: 0x1BEF6F7D,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-h1-c.ic27",
        size: 0x20000,
        crc32: 0xC84188B7,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-l1-c.ic26",
        size: 0x20000,
        crc32: 0xB189F72A,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORCE_R1: &[RomEntry] = &[
    RomEntry {
        name: "gf_b-sh0-.ic14",
        size: 0x10000,
        crc32: 0x3F8F16E0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-sl0-.ic17",
        size: 0x10000,
        crc32: 0xDB0B13A3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORCE_R2: &[RomEntry] = &[
    RomEntry {
        name: "gf_c0.ic9",
        size: 0x40000,
        crc32: 0xB3B74979,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c1.ic10",
        size: 0x40000,
        crc32: 0xF5C8590A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c2.ic11",
        size: 0x40000,
        crc32: 0x30F9FB64,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c3.ic12",
        size: 0x40000,
        crc32: 0x87B3E621,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORCE_R3: &[RomEntry] = &[
    RomEntry {
        name: "gf_000.ic38",
        size: 0x40000,
        crc32: 0x209E8E8D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_010.ic39",
        size: 0x40000,
        crc32: 0x6E6E7808,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_020.ic40",
        size: 0x40000,
        crc32: 0x6F5C3CB0,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_030.ic41",
        size: 0x40000,
        crc32: 0x18978A9F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORCE_R4: &[RomEntry] = &[RomEntry {
    name: "gf-da.ic8",
    size: 0x20000,
    crc32: 0x933BA935,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GUNFORCE_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-.ic43",
        size: 0x117,
        crc32: 0x5DE0795B,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GUNFORCE: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCE_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCE_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_GUNFORCE_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: ROM_GUNFORCE_R3 },
    RomRegionDesc { name: "irem", total_size: 0x20000, fill_byte: 0x00, entries: ROM_GUNFORCE_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_GUNFORCE_R5 },
];
/// ROM set descriptor for `gunforce` (Gunforce: Battle Fire Engulfed Terror Island (World)).
pub static SET_GUNFORCE: RomSetDesc = RomSetDesc {
    shortname: "gunforce",
    parent: None,
    bios: None,
    description: "Gunforce: Battle Fire Engulfed Terror Island (World)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GUNFORCE,
};

static ROM_GUNFORCEJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "gf_b-h0-e.ic28",
        size: 0x20000,
        crc32: 0x43C36E0F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-l0-e.ic25",
        size: 0x20000,
        crc32: 0x24A558D8,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-h1-e.ic27",
        size: 0x20000,
        crc32: 0xD9744F5D,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-l1-e.ic26",
        size: 0x20000,
        crc32: 0xA0F7B61B,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORCEJ_R1: &[RomEntry] = &[
    RomEntry {
        name: "gf_b-sh0-.ic14",
        size: 0x10000,
        crc32: 0x3F8F16E0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-sl0-.ic17",
        size: 0x10000,
        crc32: 0xDB0B13A3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORCEJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "gf_c0.ic9",
        size: 0x40000,
        crc32: 0xB3B74979,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c1.ic10",
        size: 0x40000,
        crc32: 0xF5C8590A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c2.ic11",
        size: 0x40000,
        crc32: 0x30F9FB64,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c3.ic12",
        size: 0x40000,
        crc32: 0x87B3E621,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORCEJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "gf_000.ic38",
        size: 0x40000,
        crc32: 0x209E8E8D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_010.ic39",
        size: 0x40000,
        crc32: 0x6E6E7808,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_020.ic40",
        size: 0x40000,
        crc32: 0x6F5C3CB0,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_030.ic41",
        size: 0x40000,
        crc32: 0x18978A9F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORCEJ_R4: &[RomEntry] = &[RomEntry {
    name: "gf-da.ic8",
    size: 0x20000,
    crc32: 0x933BA935,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GUNFORCEJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-.ic43",
        size: 0x117,
        crc32: 0x5DE0795B,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GUNFORCEJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEJ_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEJ_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEJ_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEJ_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x20000, fill_byte: 0x00, entries: ROM_GUNFORCEJ_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_GUNFORCEJ_R5 },
];
/// ROM set descriptor for `gunforcej` (Gunforce: Battle Fire Engulfed Terror Island (Japan)).
pub static SET_GUNFORCEJ: RomSetDesc = RomSetDesc {
    shortname: "gunforcej",
    parent: Some("gunforce"),
    bios: None,
    description: "Gunforce: Battle Fire Engulfed Terror Island (Japan)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GUNFORCEJ,
};

static ROM_GUNFORCEU_R0: &[RomEntry] = &[
    RomEntry {
        name: "gf_b-h0-d.ic28",
        size: 0x20000,
        crc32: 0xA6DB7B5C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-l0-d.ic25",
        size: 0x20000,
        crc32: 0x82CF55F6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-h1-d.ic27",
        size: 0x20000,
        crc32: 0x08A3736C,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-l1-d.ic26",
        size: 0x20000,
        crc32: 0x435F524F,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORCEU_R1: &[RomEntry] = &[
    RomEntry {
        name: "gf_b-sh0-.ic14",
        size: 0x10000,
        crc32: 0x3F8F16E0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "gf_b-sl0-.ic17",
        size: 0x10000,
        crc32: 0xDB0B13A3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORCEU_R2: &[RomEntry] = &[
    RomEntry {
        name: "gf_c0.ic9",
        size: 0x40000,
        crc32: 0xB3B74979,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c1.ic10",
        size: 0x40000,
        crc32: 0xF5C8590A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c2.ic11",
        size: 0x40000,
        crc32: 0x30F9FB64,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_c3.ic12",
        size: 0x40000,
        crc32: 0x87B3E621,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORCEU_R3: &[RomEntry] = &[
    RomEntry {
        name: "gf_000.ic38",
        size: 0x40000,
        crc32: 0x209E8E8D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_010.ic39",
        size: 0x40000,
        crc32: 0x6E6E7808,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_020.ic40",
        size: 0x40000,
        crc32: 0x6F5C3CB0,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "gf_030.ic41",
        size: 0x40000,
        crc32: 0x18978A9F,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORCEU_R4: &[RomEntry] = &[RomEntry {
    name: "gf-da.ic8",
    size: 0x20000,
    crc32: 0x933BA935,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GUNFORCEU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-.ic43",
        size: 0x117,
        crc32: 0x5DE0795B,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GUNFORCEU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEU_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEU_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORCEU_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x20000, fill_byte: 0x00, entries: ROM_GUNFORCEU_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_GUNFORCEU_R5 },
];
/// ROM set descriptor for `gunforceu` (Gunforce: Battle Fire Engulfed Terror Island (US)).
pub static SET_GUNFORCEU: RomSetDesc = RomSetDesc {
    shortname: "gunforceu",
    parent: Some("gunforce"),
    bios: None,
    description: "Gunforce: Battle Fire Engulfed Terror Island (US)",
    year: "1991",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GUNFORCEU,
};

static ROM_BMASTER_R0: &[RomEntry] = &[
    RomEntry {
        name: "bm_d-h0-b.ic28",
        size: 0x40000,
        crc32: 0x49B257C7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-l0-b.ic25",
        size: 0x40000,
        crc32: 0xA873523E,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-h1-b.ic27",
        size: 0x10000,
        crc32: 0x082B7158,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-l1-b.ic26",
        size: 0x10000,
        crc32: 0x6FF0C04E,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BMASTER_R1: &[RomEntry] = &[
    RomEntry {
        name: "bm_d-sh0.ic14",
        size: 0x10000,
        crc32: 0x9F7C075B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-sl0.ic17",
        size: 0x10000,
        crc32: 0x1FA87C89,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_BMASTER_R2: &[RomEntry] = &[
    RomEntry {
        name: "bm_c0.ic9",
        size: 0x40000,
        crc32: 0x2CC966B8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_c1.ic10",
        size: 0x40000,
        crc32: 0x46DF773E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_c2.ic11",
        size: 0x40000,
        crc32: 0x05B867BD,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_c3.ic12",
        size: 0x40000,
        crc32: 0x0A2227A4,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_BMASTER_R3: &[RomEntry] = &[
    RomEntry {
        name: "bm_000.ic38",
        size: 0x80000,
        crc32: 0x339FC9F3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_010.ic39",
        size: 0x80000,
        crc32: 0x6A14377D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_020.ic40",
        size: 0x80000,
        crc32: 0x31532198,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_030.ic41",
        size: 0x80000,
        crc32: 0xD1A041D3,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_BMASTER_R4: &[RomEntry] = &[RomEntry {
    name: "bm_da.ic8",
    size: 0x80000,
    crc32: 0x62CE5798,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_BMASTER_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-a.ic43",
        size: 0x117,
        crc32: 0x29481115,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_BMASTER: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_BMASTER_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_BMASTER_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_BMASTER_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0x00, entries: ROM_BMASTER_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_BMASTER_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_BMASTER_R5 },
];
/// ROM set descriptor for `bmaster` (Blade Master (World)).
pub static SET_BMASTER: RomSetDesc = RomSetDesc {
    shortname: "bmaster",
    parent: None,
    bios: None,
    description: "Blade Master (World)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_BMASTER,
};

static ROM_CROSSBLD_R0: &[RomEntry] = &[
    RomEntry {
        name: "bm_d-h0.ic25",
        size: 0x40000,
        crc32: 0xA28A5821,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-l0.ic38",
        size: 0x40000,
        crc32: 0xA504F1A0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-h1.ic24",
        size: 0x10000,
        crc32: 0x18DA6C47,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-l1.ic37",
        size: 0x10000,
        crc32: 0xA65C1B42,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_CROSSBLD_R1: &[RomEntry] = &[
    RomEntry {
        name: "bm_d-sh0.ic27",
        size: 0x10000,
        crc32: 0x9F7C075B,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "bm_d-sl0.ic28",
        size: 0x10000,
        crc32: 0x1FA87C89,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_CROSSBLD_R2: &[RomEntry] = &[
    RomEntry {
        name: "bm_c0.ic9",
        size: 0x40000,
        crc32: 0x2CC966B8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_c1.ic10",
        size: 0x40000,
        crc32: 0x46DF773E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_c2.ic11",
        size: 0x40000,
        crc32: 0x05B867BD,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_c3.ic12",
        size: 0x40000,
        crc32: 0x0A2227A4,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_CROSSBLD_R3: &[RomEntry] = &[
    RomEntry {
        name: "bm_000.ic33",
        size: 0x80000,
        crc32: 0x339FC9F3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_010.ic34",
        size: 0x80000,
        crc32: 0x6A14377D,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_020.ic35",
        size: 0x80000,
        crc32: 0x31532198,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bm_030.ic36",
        size: 0x80000,
        crc32: 0xD1A041D3,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_CROSSBLD_R4: &[RomEntry] = &[RomEntry {
    name: "bm_da.ic11",
    size: 0x80000,
    crc32: 0x62CE5798,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_CROSSBLD_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3j-c.ic26",
        size: 0x117,
        crc32: 0x9EC35216,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3p-.ic29",
        size: 0x117,
        crc32: 0x3F336904,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_CROSSBLD: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_CROSSBLD_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_CROSSBLD_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_CROSSBLD_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x200000, fill_byte: 0x00, entries: ROM_CROSSBLD_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_CROSSBLD_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_CROSSBLD_R5 },
];
/// ROM set descriptor for `crossbld` (Cross Blades! (Japan)).
pub static SET_CROSSBLD: RomSetDesc = RomSetDesc {
    shortname: "crossbld",
    parent: Some("bmaster"),
    bios: None,
    description: "Cross Blades! (Japan)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_CROSSBLD,
};

static ROM_LETHALTH_R0: &[RomEntry] = &[
    RomEntry {
        name: "lt_d-h0-b.ic25",
        size: 0x20000,
        crc32: 0x20C68935,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_d-l0-b.ic38",
        size: 0x20000,
        crc32: 0xE1432FB3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_d-h1-.ic24",
        size: 0x20000,
        crc32: 0xD7DD3D48,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_d-l1-.ic37",
        size: 0x20000,
        crc32: 0xB94B3BD8,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LETHALTH_R1: &[RomEntry] = &[
    RomEntry {
        name: "lt_d-sh0-.ic27",
        size: 0x10000,
        crc32: 0xAF5B224F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_d-sl0-.ic28",
        size: 0x10000,
        crc32: 0xCB3FAAC3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LETHALTH_R2: &[RomEntry] = &[
    RomEntry {
        name: "lt_c0.ic9",
        size: 0x40000,
        crc32: 0xADA0FD50,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_c1.ic10",
        size: 0x40000,
        crc32: 0xD2596883,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_c2.ic11",
        size: 0x40000,
        crc32: 0x2DE637EF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_c3.ic12",
        size: 0x40000,
        crc32: 0x9F6585CD,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_LETHALTH_R3: &[RomEntry] = &[
    RomEntry {
        name: "lt_000.ic33",
        size: 0x40000,
        crc32: 0xBAF8863E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_010.ic34",
        size: 0x40000,
        crc32: 0x40FD50AF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_020.ic35",
        size: 0x40000,
        crc32: 0xC8E970DF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_030.ic36",
        size: 0x40000,
        crc32: 0xF5436708,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_LETHALTH_R4: &[RomEntry] = &[RomEntry {
    name: "lt_da.ic11",
    size: 0x40000,
    crc32: 0x357762A2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LETHALTH_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3j-c.ic26",
        size: 0x117,
        crc32: 0x9EC35216,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3p-.ic29",
        size: 0x117,
        crc32: 0x3F336904,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_LETHALTH: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_LETHALTH_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_LETHALTH_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_LETHALTH_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: ROM_LETHALTH_R3 },
    RomRegionDesc { name: "irem", total_size: 0x40000, fill_byte: 0x00, entries: ROM_LETHALTH_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_LETHALTH_R5 },
];
/// ROM set descriptor for `lethalth` (Lethal Thunder (World)).
pub static SET_LETHALTH: RomSetDesc = RomSetDesc {
    shortname: "lethalth",
    parent: None,
    bios: None,
    description: "Lethal Thunder (World)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LETHALTH,
};

static ROM_THNDBLST_R0: &[RomEntry] = &[
    RomEntry {
        name: "lt_c-h0-.ic28",
        size: 0x20000,
        crc32: 0xDC218A18,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_c-l0-.ic25",
        size: 0x20000,
        crc32: 0xAE9A3F81,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_c-h1-.ic27",
        size: 0x20000,
        crc32: 0xD7DD3D48,
        offset: 0x40001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_c-l1-.ic26",
        size: 0x20000,
        crc32: 0xB94B3BD8,
        offset: 0x40000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_THNDBLST_R1: &[RomEntry] = &[
    RomEntry {
        name: "lt_c-sh0-a.ic14",
        size: 0x8000,
        crc32: 0xCB76FD08,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "lt_c-sl0-a.ic17",
        size: 0x8000,
        crc32: 0xABEA2071,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_THNDBLST_R2: &[RomEntry] = &[
    RomEntry {
        name: "lt_c0.ic9",
        size: 0x40000,
        crc32: 0xADA0FD50,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_c1.ic10",
        size: 0x40000,
        crc32: 0xD2596883,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_c2.ic11",
        size: 0x40000,
        crc32: 0x2DE637EF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_c3.ic12",
        size: 0x40000,
        crc32: 0x9F6585CD,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_THNDBLST_R3: &[RomEntry] = &[
    RomEntry {
        name: "lt_000.ic38",
        size: 0x40000,
        crc32: 0xBAF8863E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_010.ic39",
        size: 0x40000,
        crc32: 0x40FD50AF,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_020.ic40",
        size: 0x40000,
        crc32: 0xC8E970DF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lt_030.ic41",
        size: 0x40000,
        crc32: 0xF5436708,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_THNDBLST_R4: &[RomEntry] = &[RomEntry {
    name: "lt_da.ic8",
    size: 0x40000,
    crc32: 0x357762A2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_THNDBLST_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_c-2l-.ic7",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_c-7h-c.ic43",
        size: 0x117,
        crc32: 0xEBEA28FE,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_THNDBLST: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_THNDBLST_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_THNDBLST_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_THNDBLST_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x100000, fill_byte: 0x00, entries: ROM_THNDBLST_R3 },
    RomRegionDesc { name: "irem", total_size: 0x40000, fill_byte: 0x00, entries: ROM_THNDBLST_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_THNDBLST_R5 },
];
/// ROM set descriptor for `thndblst` (Thunder Blaster (Japan)).
pub static SET_THNDBLST: RomSetDesc = RomSetDesc {
    shortname: "thndblst",
    parent: Some("lethalth"),
    bios: None,
    description: "Thunder Blaster (Japan)",
    year: "1991",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_THNDBLST,
};

static ROM_UCCOPS_R0: &[RomEntry] = &[
    RomEntry {
        name: "ucc_e-h0.ic28",
        size: 0x40000,
        crc32: 0x240AA5F7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_e-l0.ic39",
        size: 0x40000,
        crc32: 0xDF9A4826,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_h1.ic27",
        size: 0x20000,
        crc32: 0x8D29BCD6,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_l1.ic38",
        size: 0x20000,
        crc32: 0xA8A402D8,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPS_R1: &[RomEntry] = &[
    RomEntry {
        name: "ucc_e-sh0-.ic30",
        size: 0x10000,
        crc32: 0xDF90B198,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_e-sl0-.ic31",
        size: 0x10000,
        crc32: 0x96C11AAC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPS_R2: &[RomEntry] = &[
    RomEntry {
        name: "uc_w38m.ic26",
        size: 0x80000,
        crc32: 0x130A40E5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_w39m.ic25",
        size: 0x80000,
        crc32: 0xE42CA144,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_w40m.ic24",
        size: 0x80000,
        crc32: 0xC2961648,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_w41m.ic23",
        size: 0x80000,
        crc32: 0xF5334B80,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPS_R3: &[RomEntry] = &[
    RomEntry {
        name: "uc_k16m.ic37",
        size: 0x100000,
        crc32: 0x4A225F09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_k17m.ic36",
        size: 0x100000,
        crc32: 0xE4ED9A54,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_k18m.ic35",
        size: 0x100000,
        crc32: 0xA626EB12,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_k19m.ic34",
        size: 0x100000,
        crc32: 0x5DF46549,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPS_R4: &[RomEntry] = &[RomEntry {
    name: "uc_w42.ic9",
    size: 0x80000,
    crc32: 0xD17D3FD6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_UCCOPS_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_UCCOPS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_UCCOPS_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_UCCOPS_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_UCCOPS_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_UCCOPS_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_UCCOPS_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_UCCOPS_R5 },
];
/// ROM set descriptor for `uccops` (Undercover Cops (World)).
pub static SET_UCCOPS: RomSetDesc = RomSetDesc {
    shortname: "uccops",
    parent: None,
    bios: None,
    description: "Undercover Cops (World)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_UCCOPS,
};

static ROM_UCCOPSU_R0: &[RomEntry] = &[
    RomEntry {
        name: "ucc_e-h0.ic28",
        size: 0x40000,
        crc32: 0x240AA5F7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_e-l0.ic39",
        size: 0x40000,
        crc32: 0xDF9A4826,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_h1-g.ic27",
        size: 0x20000,
        crc32: 0x6B8CA2DE,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_l1-g.ic38",
        size: 0x20000,
        crc32: 0x2BDEC7DD,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSU_R1: &[RomEntry] = &[
    RomEntry {
        name: "ucc_e-sh0-.ic30",
        size: 0x10000,
        crc32: 0xDF90B198,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ucc_e-sl0-.ic31",
        size: 0x10000,
        crc32: 0x96C11AAC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSU_R2: &[RomEntry] = &[
    RomEntry {
        name: "uc_w38m.ic26",
        size: 0x80000,
        crc32: 0x130A40E5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_w39m.ic25",
        size: 0x80000,
        crc32: 0xE42CA144,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_w40m.ic24",
        size: 0x80000,
        crc32: 0xC2961648,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_w41m.ic23",
        size: 0x80000,
        crc32: 0xF5334B80,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSU_R3: &[RomEntry] = &[
    RomEntry {
        name: "uc_k16m.ic37",
        size: 0x100000,
        crc32: 0x4A225F09,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_k17m.ic36",
        size: 0x100000,
        crc32: 0xE4ED9A54,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_k18m.ic35",
        size: 0x100000,
        crc32: 0xA626EB12,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_k19m.ic34",
        size: 0x100000,
        crc32: 0x5DF46549,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSU_R4: &[RomEntry] = &[RomEntry {
    name: "uc_w42.ic9",
    size: 0x80000,
    crc32: 0xD17D3FD6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_UCCOPSU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_UCCOPSU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSU_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_UCCOPSU_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_UCCOPSU_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_UCCOPSU_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_UCCOPSU_R5 },
];
/// ROM set descriptor for `uccopsu` (Undercover Cops (US)).
pub static SET_UCCOPSU: RomSetDesc = RomSetDesc {
    shortname: "uccopsu",
    parent: Some("uccops"),
    bios: None,
    description: "Undercover Cops (US)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_UCCOPSU,
};

static ROM_UCCOPSJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "uc_h0_a.ic28",
        size: 0x40000,
        crc32: 0x9E17CADA,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_l0_a.ic39",
        size: 0x40000,
        crc32: 0x4A4E3208,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_h1_a.ic27",
        size: 0x20000,
        crc32: 0x83F78DEA,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_l1_a.ic38",
        size: 0x20000,
        crc32: 0x19628280,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSJ_R1: &[RomEntry] = &[
    RomEntry {
        name: "uc_sh0-.ic30",
        size: 0x10000,
        crc32: 0xF0CA1B03,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_sl0-.ic31",
        size: 0x10000,
        crc32: 0xD1661723,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "uc_c0.ic26",
        size: 0x80000,
        crc32: 0x6A419A36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c1.ic25",
        size: 0x80000,
        crc32: 0xD703ECC7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c2.ic24",
        size: 0x80000,
        crc32: 0x96397AC6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c3.ic23",
        size: 0x80000,
        crc32: 0x5D07D10D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "uc_030.ic37",
        size: 0x100000,
        crc32: 0x97F7775E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_020.ic36",
        size: 0x100000,
        crc32: 0x5E0B1D65,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_010.ic35",
        size: 0x100000,
        crc32: 0xBDC224B3,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_000.ic34",
        size: 0x100000,
        crc32: 0x7526DAEC,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSJ_R4: &[RomEntry] = &[RomEntry {
    name: "uc_da.bin",
    size: 0x80000,
    crc32: 0x0B2855E9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_UCCOPSJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_UCCOPSJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSJ_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSJ_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_UCCOPSJ_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_UCCOPSJ_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_UCCOPSJ_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_UCCOPSJ_R5 },
];
/// ROM set descriptor for `uccopsj` (Undercover Cops (Japan)).
pub static SET_UCCOPSJ: RomSetDesc = RomSetDesc {
    shortname: "uccopsj",
    parent: Some("uccops"),
    bios: None,
    description: "Undercover Cops (Japan)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_UCCOPSJ,
};

static ROM_UCCOPSAR_R0: &[RomEntry] = &[
    RomEntry {
        name: "uca_-h0-.ic28",
        size: 0x40000,
        crc32: 0x9E17CADA,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uca_-l0-.ic39",
        size: 0x40000,
        crc32: 0x4A4E3208,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uca_-h1-b.ic27",
        size: 0x20000,
        crc32: 0x79D79742,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uca_-l1-b.ic38",
        size: 0x20000,
        crc32: 0x37211581,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSAR_R1: &[RomEntry] = &[
    RomEntry {
        name: "uc_sh0-.ic30",
        size: 0x10000,
        crc32: 0xF0CA1B03,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_sl0-.ic31",
        size: 0x10000,
        crc32: 0xD1661723,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSAR_R2: &[RomEntry] = &[
    RomEntry {
        name: "uc_c0.ic26",
        size: 0x80000,
        crc32: 0x6A419A36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c1.ic25",
        size: 0x80000,
        crc32: 0xD703ECC7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c2.ic24",
        size: 0x80000,
        crc32: 0x96397AC6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c3.ic23",
        size: 0x80000,
        crc32: 0x5D07D10D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSAR_R3: &[RomEntry] = &[
    RomEntry {
        name: "uc_030.ic37",
        size: 0x100000,
        crc32: 0x97F7775E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_020.ic36",
        size: 0x100000,
        crc32: 0x5E0B1D65,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_010.ic35",
        size: 0x100000,
        crc32: 0xBDC224B3,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_000.ic34",
        size: 0x100000,
        crc32: 0x7526DAEC,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSAR_R4: &[RomEntry] = &[RomEntry {
    name: "uc_da.bin",
    size: 0x80000,
    crc32: 0x0B2855E9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_UCCOPSAR_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_UCCOPSAR: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSAR_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSAR_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_UCCOPSAR_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_UCCOPSAR_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_UCCOPSAR_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_UCCOPSAR_R5 },
];
/// ROM set descriptor for `uccopsar` (Undercover Cops Alpha: Renewal Version (World)).
pub static SET_UCCOPSAR: RomSetDesc = RomSetDesc {
    shortname: "uccopsar",
    parent: Some("uccops"),
    bios: None,
    description: "Undercover Cops Alpha: Renewal Version (World)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_UCCOPSAR,
};

static ROM_UCCOPSARU_R0: &[RomEntry] = &[
    RomEntry {
        name: "uc_aru_h0.ic28",
        size: 0x40000,
        crc32: 0xE9522DC7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_aru_l0.ic39",
        size: 0x40000,
        crc32: 0x619B6AEE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_aru_h1.ic27",
        size: 0x20000,
        crc32: 0x2130D53B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_aru_l1.ic38",
        size: 0x20000,
        crc32: 0xD768B177,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSARU_R1: &[RomEntry] = &[
    RomEntry {
        name: "uc_sh0-.ic30",
        size: 0x10000,
        crc32: 0xF0CA1B03,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "uc_sl0-.ic31",
        size: 0x10000,
        crc32: 0xD1661723,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_UCCOPSARU_R2: &[RomEntry] = &[
    RomEntry {
        name: "uc_c0.ic26",
        size: 0x80000,
        crc32: 0x6A419A36,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c1.ic25",
        size: 0x80000,
        crc32: 0xD703ECC7,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c2.ic24",
        size: 0x80000,
        crc32: 0x96397AC6,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_c3.ic23",
        size: 0x80000,
        crc32: 0x5D07D10D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSARU_R3: &[RomEntry] = &[
    RomEntry {
        name: "uc_030.ic37",
        size: 0x100000,
        crc32: 0x97F7775E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_020.ic36",
        size: 0x100000,
        crc32: 0x5E0B1D65,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_010.ic35",
        size: 0x100000,
        crc32: 0xBDC224B3,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "uc_000.ic34",
        size: 0x100000,
        crc32: 0x7526DAEC,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_UCCOPSARU_R4: &[RomEntry] = &[RomEntry {
    name: "uc_da.bin",
    size: 0x80000,
    crc32: 0x0B2855E9,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_UCCOPSARU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_UCCOPSARU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSARU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSARU_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSARU_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_UCCOPSARU_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_UCCOPSARU_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_UCCOPSARU_R5 },
];
/// ROM set descriptor for `uccopsaru` (Undercover Cops Alpha: Renewal Version (US)).
pub static SET_UCCOPSARU: RomSetDesc = RomSetDesc {
    shortname: "uccopsaru",
    parent: Some("uccops"),
    bios: None,
    description: "Undercover Cops Alpha: Renewal Version (US)",
    year: "1992",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 3,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_UCCOPSARU,
};

static ROM_MYSTICRI_R0: &[RomEntry] = &[
    RomEntry {
        name: "mr_-h0-b.ic28",
        size: 0x40000,
        crc32: 0xD529F887,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-l0-b.ic25",
        size: 0x40000,
        crc32: 0xA457AB44,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-h1-b.ic27",
        size: 0x10000,
        crc32: 0xE17649B9,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-l1-b.ic26",
        size: 0x10000,
        crc32: 0xA87C62B4,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MYSTICRI_R1: &[RomEntry] = &[
    RomEntry {
        name: "mr_-sh0-.ic14",
        size: 0x10000,
        crc32: 0x50D335E4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-sl0-.ic17",
        size: 0x10000,
        crc32: 0x0FA32721,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MYSTICRI_R2: &[RomEntry] = &[
    RomEntry {
        name: "mr_-c0-.ic9",
        size: 0x40000,
        crc32: 0x872A8FAD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-c1-.ic10",
        size: 0x40000,
        crc32: 0xD2FFB27A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-c2-.ic11",
        size: 0x40000,
        crc32: 0x62BFF287,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-c3-.ic12",
        size: 0x40000,
        crc32: 0xD0DA62AB,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MYSTICRI_R3: &[RomEntry] = &[
    RomEntry {
        name: "mr_-000-.ic38",
        size: 0x80000,
        crc32: 0xA0F9CE16,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-010-.ic39",
        size: 0x80000,
        crc32: 0x4E70A9E9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-020-.ic40",
        size: 0x80000,
        crc32: 0xB9C468FC,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-030-.ic41",
        size: 0x80000,
        crc32: 0xCC32433A,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_MYSTICRI_R4: &[RomEntry] = &[RomEntry {
    name: "mr_-da-.ic8",
    size: 0x40000,
    crc32: 0x1A11FC59,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MYSTICRI_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-a.ic43",
        size: 0x117,
        crc32: 0x29481115,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MYSTICRI: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MYSTICRI_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MYSTICRI_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_MYSTICRI_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_MYSTICRI_R3 },
    RomRegionDesc { name: "irem", total_size: 0x40000, fill_byte: 0x00, entries: ROM_MYSTICRI_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_MYSTICRI_R5 },
];
/// ROM set descriptor for `mysticri` (Mystic Riders (World)).
pub static SET_MYSTICRI: RomSetDesc = RomSetDesc {
    shortname: "mysticri",
    parent: None,
    bios: None,
    description: "Mystic Riders (World)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MYSTICRI,
};

static ROM_GUNHOHKI_R0: &[RomEntry] = &[
    RomEntry {
        name: "mr_-h0-.ic28",
        size: 0x40000,
        crc32: 0x83352270,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-l0-.ic25",
        size: 0x40000,
        crc32: 0x9DB308AE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-h1-.ic27",
        size: 0x10000,
        crc32: 0xC9532B60,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-l1-.ic26",
        size: 0x10000,
        crc32: 0x6349B520,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNHOHKI_R1: &[RomEntry] = &[
    RomEntry {
        name: "mr_-sh0-.ic14",
        size: 0x10000,
        crc32: 0x50D335E4,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mr_-sl0-.ic17",
        size: 0x10000,
        crc32: 0x0FA32721,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNHOHKI_R2: &[RomEntry] = &[
    RomEntry {
        name: "mr_-c0-.ic9",
        size: 0x40000,
        crc32: 0x872A8FAD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-c1-.ic10",
        size: 0x40000,
        crc32: 0xD2FFB27A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-c2-.ic11",
        size: 0x40000,
        crc32: 0x62BFF287,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-c3-.ic12",
        size: 0x40000,
        crc32: 0xD0DA62AB,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNHOHKI_R3: &[RomEntry] = &[
    RomEntry {
        name: "mr_-000-.ic38",
        size: 0x80000,
        crc32: 0xA0F9CE16,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-010-.ic39",
        size: 0x80000,
        crc32: 0x4E70A9E9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-020-.ic40",
        size: 0x80000,
        crc32: 0xB9C468FC,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr_-030-.ic41",
        size: 0x80000,
        crc32: 0xCC32433A,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNHOHKI_R4: &[RomEntry] = &[RomEntry {
    name: "mr_-da-.ic8",
    size: 0x40000,
    crc32: 0x1A11FC59,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GUNHOHKI_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-a.ic43",
        size: 0x117,
        crc32: 0x29481115,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GUNHOHKI: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNHOHKI_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GUNHOHKI_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_GUNHOHKI_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_GUNHOHKI_R3 },
    RomRegionDesc { name: "irem", total_size: 0x40000, fill_byte: 0x00, entries: ROM_GUNHOHKI_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_GUNHOHKI_R5 },
];
/// ROM set descriptor for `gunhohki` (Mahou Keibitai Gun Hohki (Japan)).
pub static SET_GUNHOHKI: RomSetDesc = RomSetDesc {
    shortname: "gunhohki",
    parent: Some("mysticri"),
    bios: None,
    description: "Mahou Keibitai Gun Hohki (Japan)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GUNHOHKI,
};

static ROM_MYSTICRIB_R0: &[RomEntry] = &[
    RomEntry { name: "h0", size: 0x40000, crc32: 0xE38C1F56, offset: 0x1, flags: RomFlags::SKIP_1 },
    RomEntry { name: "l0", size: 0x40000, crc32: 0x77846E48, offset: 0x0, flags: RomFlags::SKIP_1 },
    RomEntry {
        name: "h1",
        size: 0x10000,
        crc32: 0x4DCB085B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "l1",
        size: 0x10000,
        crc32: 0x88DF4F70,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MYSTICRIB_R1: &[RomEntry] = &[
    RomEntry {
        name: "sh0",
        size: 0x10000,
        crc32: 0xFC7221EE,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sl0",
        size: 0x10000,
        crc32: 0x65C809E6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MYSTICRIB_R2: &[RomEntry] = &[
    RomEntry {
        name: "mr-c0.bin",
        size: 0x40000,
        crc32: 0x872A8FAD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr-c1.bin",
        size: 0x40000,
        crc32: 0xD2FFB27A,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr-c2.bin",
        size: 0x40000,
        crc32: 0x62BFF287,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr-c3.bin",
        size: 0x40000,
        crc32: 0xD0DA62AB,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MYSTICRIB_R3: &[RomEntry] = &[
    RomEntry {
        name: "mr-000.bin",
        size: 0x80000,
        crc32: 0xA0F9CE16,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr-010.bin",
        size: 0x80000,
        crc32: 0x4E70A9E9,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr-020.bin",
        size: 0x80000,
        crc32: 0xB9C468FC,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mr-030.bin",
        size: 0x80000,
        crc32: 0xCC32433A,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_MYSTICRIB_R4: &[RomEntry] = &[RomEntry {
    name: "mr-da.bin",
    size: 0x40000,
    crc32: 0x1A11FC59,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_MYSTICRIB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MYSTICRIB_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MYSTICRIB_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MYSTICRIB_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_MYSTICRIB_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x40000, fill_byte: 0x00, entries: ROM_MYSTICRIB_R4 },
];
/// ROM set descriptor for `mysticrib` (Mystic Riders (bootleg?)).
pub static SET_MYSTICRIB: RomSetDesc = RomSetDesc {
    shortname: "mysticrib",
    parent: Some("mysticri"),
    bios: None,
    description: "Mystic Riders (bootleg?)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MYSTICRIB,
};

static ROM_MAJTITL2_R0: &[RomEntry] = &[
    RomEntry {
        name: "mt2_h0-b.ic34",
        size: 0x40000,
        crc32: 0xB163B12E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l0-b.ic31",
        size: 0x40000,
        crc32: 0x6F3B5D9D,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_h1-.ic33",
        size: 0x40000,
        crc32: 0x9BA8E1F2,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l1-.ic32",
        size: 0x40000,
        crc32: 0xE4E00626,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2_R1: &[RomEntry] = &[
    RomEntry {
        name: "mt2_sh0-.ic14",
        size: 0x10000,
        crc32: 0x1ECBEA43,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_sl0-.ic17",
        size: 0x10000,
        crc32: 0x8FD5B531,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2_R2: &[RomEntry] = &[
    RomEntry {
        name: "hr0.ic9",
        size: 0x40000,
        crc32: 0x7E61E4B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr1.ic10",
        size: 0x40000,
        crc32: 0x0A667564,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr2.ic11",
        size: 0x40000,
        crc32: 0x5EB44312,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr3.ic12",
        size: 0x40000,
        crc32: 0xF2866294,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2_R3: &[RomEntry] = &[
    RomEntry {
        name: "k30.ic42",
        size: 0x100000,
        crc32: 0x8C9A2678,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k31.ic43",
        size: 0x100000,
        crc32: 0x5455DF78,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k32.ic44",
        size: 0x100000,
        crc32: 0x3A258C41,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k33.ic45",
        size: 0x100000,
        crc32: 0xC1E91A14,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2_R4: &[RomEntry] = &[RomEntry {
    name: "k0d.ic8",
    size: 0x80000,
    crc32: 0x713B9E9F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITL2_R5: &[RomEntry] = &[RomEntry {
    name: "mt2eep.ic30",
    size: 0x800,
    crc32: 0x208AF971,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
}];
static ROM_MAJTITL2_R6: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MAJTITL2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_MAJTITL2_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_MAJTITL2_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_MAJTITL2_R4 },
    RomRegionDesc { name: "eeprom", total_size: 0x2000, fill_byte: 0x00, entries: ROM_MAJTITL2_R5 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_MAJTITL2_R6 },
];
/// ROM set descriptor for `majtitl2` (Major Title 2 (World, set 1, 017 sound CPU)).
pub static SET_MAJTITL2: RomSetDesc = RomSetDesc {
    shortname: "majtitl2",
    parent: None,
    bios: None,
    description: "Major Title 2 (World, set 1, 017 sound CPU)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MAJTITL2,
};

static ROM_MAJTITL2A_R0: &[RomEntry] = &[
    RomEntry {
        name: "mt2_h0-.ic34",
        size: 0x40000,
        crc32: 0xB163B12E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l0-.ic31",
        size: 0x40000,
        crc32: 0x6F3B5D9D,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_h1-.ic33",
        size: 0x40000,
        crc32: 0x9BA8E1F2,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l1-.ic32",
        size: 0x40000,
        crc32: 0xE4E00626,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2A_R1: &[RomEntry] = &[
    RomEntry {
        name: "mt2_sh0-a.ic14",
        size: 0x10000,
        crc32: 0x50F076E5,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_sl0-a.ic17",
        size: 0x10000,
        crc32: 0xF4ECD7B5,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2A_R2: &[RomEntry] = &[
    RomEntry {
        name: "hr0.ic9",
        size: 0x40000,
        crc32: 0x7E61E4B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr1.ic10",
        size: 0x40000,
        crc32: 0x0A667564,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr2.ic11",
        size: 0x40000,
        crc32: 0x5EB44312,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr3.ic12",
        size: 0x40000,
        crc32: 0xF2866294,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2A_R3: &[RomEntry] = &[
    RomEntry {
        name: "k30.ic42",
        size: 0x100000,
        crc32: 0x8C9A2678,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k31.ic43",
        size: 0x100000,
        crc32: 0x5455DF78,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k32.ic44",
        size: 0x100000,
        crc32: 0x3A258C41,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k33.ic45",
        size: 0x100000,
        crc32: 0xC1E91A14,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2A_R4: &[RomEntry] = &[RomEntry {
    name: "k0d.ic8",
    size: 0x80000,
    crc32: 0x713B9E9F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITL2A_R5: &[RomEntry] = &[RomEntry {
    name: "mt2eep.ic30",
    size: 0x800,
    crc32: 0x208AF971,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
}];
static ROM_MAJTITL2A_R6: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MAJTITL2A: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2A_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2A_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2A_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2A_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_MAJTITL2A_R4 },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2A_R5,
    },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_MAJTITL2A_R6 },
];
/// ROM set descriptor for `majtitl2a` (Major Title 2 (World, set 2, 016 sound CPU)).
pub static SET_MAJTITL2A: RomSetDesc = RomSetDesc {
    shortname: "majtitl2a",
    parent: Some("majtitl2"),
    bios: None,
    description: "Major Title 2 (World, set 2, 016 sound CPU)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MAJTITL2A,
};

static ROM_MAJTITL2B_R0: &[RomEntry] = &[
    RomEntry {
        name: "mt2_h0-e.ic34",
        size: 0x40000,
        crc32: 0xF6C3A28C,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l0-e.ic31",
        size: 0x40000,
        crc32: 0x0A061384,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_h1-.ic33",
        size: 0x40000,
        crc32: 0x9BA8E1F2,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l1-.ic32",
        size: 0x40000,
        crc32: 0xE4E00626,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2B_R1: &[RomEntry] = &[
    RomEntry {
        name: "mt2_sh0-.ic14",
        size: 0x10000,
        crc32: 0x1ECBEA43,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_sl0-.ic17",
        size: 0x10000,
        crc32: 0x8FD5B531,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2B_R2: &[RomEntry] = &[
    RomEntry {
        name: "hr0.ic9",
        size: 0x40000,
        crc32: 0x7E61E4B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr1.ic10",
        size: 0x40000,
        crc32: 0x0A667564,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr2.ic11",
        size: 0x40000,
        crc32: 0x5EB44312,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr3.ic12",
        size: 0x40000,
        crc32: 0xF2866294,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2B_R3: &[RomEntry] = &[
    RomEntry {
        name: "k30.ic42",
        size: 0x100000,
        crc32: 0x8C9A2678,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k31.ic43",
        size: 0x100000,
        crc32: 0x5455DF78,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k32.ic44",
        size: 0x100000,
        crc32: 0x3A258C41,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k33.ic45",
        size: 0x100000,
        crc32: 0xC1E91A14,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2B_R4: &[RomEntry] = &[RomEntry {
    name: "k0d.ic8",
    size: 0x80000,
    crc32: 0x713B9E9F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITL2B_R5: &[RomEntry] = &[RomEntry {
    name: "mt2eep.ic30",
    size: 0x800,
    crc32: 0x208AF971,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
}];
static ROM_MAJTITL2B_R6: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MAJTITL2B: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2B_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2B_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2B_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2B_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_MAJTITL2B_R4 },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2B_R5,
    },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_MAJTITL2B_R6 },
];
/// ROM set descriptor for `majtitl2b` (Major Title 2 (World, set 3)).
pub static SET_MAJTITL2B: RomSetDesc = RomSetDesc {
    shortname: "majtitl2b",
    parent: Some("majtitl2"),
    bios: None,
    description: "Major Title 2 (World, set 3)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MAJTITL2B,
};

static ROM_MAJTITL2J_R0: &[RomEntry] = &[
    RomEntry {
        name: "mt2_h0.ic34",
        size: 0x40000,
        crc32: 0x8A8D71AD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l1.ic31",
        size: 0x40000,
        crc32: 0xDD4FFF51,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_h1-.ic33",
        size: 0x40000,
        crc32: 0x9BA8E1F2,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l1-.ic32",
        size: 0x40000,
        crc32: 0xE4E00626,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2J_R1: &[RomEntry] = &[
    RomEntry {
        name: "mt2_sh0-.ic14",
        size: 0x10000,
        crc32: 0x1ECBEA43,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_sl0-.ic17",
        size: 0x10000,
        crc32: 0x8FD5B531,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_MAJTITL2J_R2: &[RomEntry] = &[
    RomEntry {
        name: "hr0.ic9",
        size: 0x40000,
        crc32: 0x7E61E4B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr1.ic10",
        size: 0x40000,
        crc32: 0x0A667564,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr2.ic11",
        size: 0x40000,
        crc32: 0x5EB44312,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr3.ic12",
        size: 0x40000,
        crc32: 0xF2866294,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2J_R3: &[RomEntry] = &[
    RomEntry {
        name: "k30.ic42",
        size: 0x100000,
        crc32: 0x8C9A2678,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k31.ic43",
        size: 0x100000,
        crc32: 0x5455DF78,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k32.ic44",
        size: 0x100000,
        crc32: 0x3A258C41,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k33.ic45",
        size: 0x100000,
        crc32: 0xC1E91A14,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_MAJTITL2J_R4: &[RomEntry] = &[RomEntry {
    name: "k0d.ic8",
    size: 0x80000,
    crc32: 0x713B9E9F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_MAJTITL2J_R5: &[RomEntry] = &[RomEntry {
    name: "mt2eep.ic30",
    size: 0x800,
    crc32: 0x208AF971,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
}];
static ROM_MAJTITL2J_R6: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_MAJTITL2J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2J_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2J_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2J_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2J_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_MAJTITL2J_R4 },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ROM_MAJTITL2J_R5,
    },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_MAJTITL2J_R6 },
];
/// ROM set descriptor for `majtitl2j` (Major Title 2 (Japan)).
pub static SET_MAJTITL2J: RomSetDesc = RomSetDesc {
    shortname: "majtitl2j",
    parent: Some("majtitl2"),
    bios: None,
    description: "Major Title 2 (Japan)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MAJTITL2J,
};

static ROM_SKINGAME_R0: &[RomEntry] = &[
    RomEntry {
        name: "is-h0-d.ic34",
        size: 0x40000,
        crc32: 0x80940ABB,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "is-l0-d.ic31",
        size: 0x40000,
        crc32: 0xB84BEED6,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "is-h1.ic33",
        size: 0x40000,
        crc32: 0x9BA8E1F2,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "is-l1.ic32",
        size: 0x40000,
        crc32: 0xE4E00626,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SKINGAME_R1: &[RomEntry] = &[
    RomEntry {
        name: "mt2_sh0-.ic14",
        size: 0x10000,
        crc32: 0x1ECBEA43,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_sl0-.ic17",
        size: 0x10000,
        crc32: 0x8FD5B531,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SKINGAME_R2: &[RomEntry] = &[
    RomEntry {
        name: "hr0.ic9",
        size: 0x40000,
        crc32: 0x7E61E4B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr1.ic10",
        size: 0x40000,
        crc32: 0x0A667564,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr2.ic11",
        size: 0x40000,
        crc32: 0x5EB44312,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr3.ic12",
        size: 0x40000,
        crc32: 0xF2866294,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_SKINGAME_R3: &[RomEntry] = &[
    RomEntry {
        name: "k30.ic42",
        size: 0x100000,
        crc32: 0x8C9A2678,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k31.ic43",
        size: 0x100000,
        crc32: 0x5455DF78,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k32.ic44",
        size: 0x100000,
        crc32: 0x3A258C41,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k33.ic45",
        size: 0x100000,
        crc32: 0xC1E91A14,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_SKINGAME_R4: &[RomEntry] = &[RomEntry {
    name: "k0d.ic8",
    size: 0x80000,
    crc32: 0x713B9E9F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_SKINGAME_R5: &[RomEntry] = &[RomEntry {
    name: "mt2eep",
    size: 0x800,
    crc32: 0x208AF971,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
}];
static ROM_SKINGAME_R6: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_SKINGAME: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_SKINGAME_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_SKINGAME_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_SKINGAME_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_SKINGAME_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_SKINGAME_R4 },
    RomRegionDesc { name: "eeprom", total_size: 0x2000, fill_byte: 0x00, entries: ROM_SKINGAME_R5 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_SKINGAME_R6 },
];
/// ROM set descriptor for `skingame` (The Irem Skins Game (US set 1)).
pub static SET_SKINGAME: RomSetDesc = RomSetDesc {
    shortname: "skingame",
    parent: Some("majtitl2"),
    bios: None,
    description: "The Irem Skins Game (US set 1)",
    year: "1992",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SKINGAME,
};

static ROM_SKINGAME2_R0: &[RomEntry] = &[
    RomEntry {
        name: "mt2_h0-a.ic34",
        size: 0x40000,
        crc32: 0x7C6DBBC7,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l0-a.ic31",
        size: 0x40000,
        crc32: 0x9DE5F689,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_h1-.ic33",
        size: 0x40000,
        crc32: 0x9BA8E1F2,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_l1-.ic32",
        size: 0x40000,
        crc32: 0xE4E00626,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SKINGAME2_R1: &[RomEntry] = &[
    RomEntry {
        name: "mt2_sh0-.ic14",
        size: 0x10000,
        crc32: 0x1ECBEA43,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "mt2_sl0-.ic17",
        size: 0x10000,
        crc32: 0x8FD5B531,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SKINGAME2_R2: &[RomEntry] = &[
    RomEntry {
        name: "hr0.ic9",
        size: 0x40000,
        crc32: 0x7E61E4B5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr1.ic10",
        size: 0x40000,
        crc32: 0x0A667564,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr2.ic11",
        size: 0x40000,
        crc32: 0x5EB44312,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hr3.ic12",
        size: 0x40000,
        crc32: 0xF2866294,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_SKINGAME2_R3: &[RomEntry] = &[
    RomEntry {
        name: "k30.ic42",
        size: 0x100000,
        crc32: 0x8C9A2678,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k31.ic43",
        size: 0x100000,
        crc32: 0x5455DF78,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k32.ic44",
        size: 0x100000,
        crc32: 0x3A258C41,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k33.ic45",
        size: 0x100000,
        crc32: 0xC1E91A14,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_SKINGAME2_R4: &[RomEntry] = &[RomEntry {
    name: "k0d.ic8",
    size: 0x80000,
    crc32: 0x713B9E9F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_SKINGAME2_R5: &[RomEntry] = &[RomEntry {
    name: "mt2eep.ic30",
    size: 0x800,
    crc32: 0x208AF971,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP.with(RomFlags::OPTIONAL),
}];
static ROM_SKINGAME2_R6: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_SKINGAME2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_SKINGAME2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_SKINGAME2_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_SKINGAME2_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_SKINGAME2_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_SKINGAME2_R4 },
    RomRegionDesc {
        name: "eeprom",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: ROM_SKINGAME2_R5,
    },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_SKINGAME2_R6 },
];
/// ROM set descriptor for `skingame2` (The Irem Skins Game (US set 2)).
pub static SET_SKINGAME2: RomSetDesc = RomSetDesc {
    shortname: "skingame2",
    parent: Some("majtitl2"),
    bios: None,
    description: "The Irem Skins Game (US set 2)",
    year: "1992",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SKINGAME2,
};

static ROM_HOOK_R0: &[RomEntry] = &[
    RomEntry {
        name: "hook_-h0-d.ic25",
        size: 0x40000,
        crc32: 0x40189FF6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-l0-d.ic38",
        size: 0x40000,
        crc32: 0x14567690,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-h1-.ic24",
        size: 0x20000,
        crc32: 0x264BA1F0,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-l1-.ic37",
        size: 0x20000,
        crc32: 0xF9913731,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HOOK_R1: &[RomEntry] = &[
    RomEntry {
        name: "hook_-sh0-.ic27",
        size: 0x10000,
        crc32: 0x86A4E56E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-sl0-.ic28",
        size: 0x10000,
        crc32: 0x10FD9676,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HOOK_R2: &[RomEntry] = &[
    RomEntry {
        name: "hook_-c0-.ic4",
        size: 0x40000,
        crc32: 0xDEC63DCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c1-.ic3",
        size: 0x40000,
        crc32: 0xE4EB0B92,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c2-.ic2",
        size: 0x40000,
        crc32: 0xA52B320B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c3-.ic1",
        size: 0x40000,
        crc32: 0x7EF67731,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_HOOK_R3: &[RomEntry] = &[
    RomEntry {
        name: "hook_-000-.ic33",
        size: 0x100000,
        crc32: 0xCCCEAC30,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-010-.ic34",
        size: 0x100000,
        crc32: 0x8AC8DA67,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-020-.ic35",
        size: 0x100000,
        crc32: 0x8847AF9A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-030-.ic36",
        size: 0x100000,
        crc32: 0x239E877E,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_HOOK_R4: &[RomEntry] = &[RomEntry {
    name: "hook_-da-.ic11",
    size: 0x80000,
    crc32: 0x88CD0212,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HOOK_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3j-c.ic26",
        size: 0x117,
        crc32: 0x9EC35216,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3p-.ic29",
        size: 0x117,
        crc32: 0x3F336904,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_HOOK: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_HOOK_R0 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: ROM_HOOK_R1 },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_HOOK_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_HOOK_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_HOOK_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_HOOK_R5 },
];
/// ROM set descriptor for `hook` (Hook (World)).
pub static SET_HOOK: RomSetDesc = RomSetDesc {
    shortname: "hook",
    parent: None,
    bios: None,
    description: "Hook (World)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HOOK,
};

static ROM_HOOKU_R0: &[RomEntry] = &[
    RomEntry {
        name: "hook_-h0-c.ic25",
        size: 0x40000,
        crc32: 0x84CC239E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-l0-c.ic38",
        size: 0x40000,
        crc32: 0x45E194FE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-h1-.ic24",
        size: 0x20000,
        crc32: 0x264BA1F0,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-l1-.ic37",
        size: 0x20000,
        crc32: 0xF9913731,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HOOKU_R1: &[RomEntry] = &[
    RomEntry {
        name: "hook_-sh0-.ic27",
        size: 0x10000,
        crc32: 0x86A4E56E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-sl0-.ic28",
        size: 0x10000,
        crc32: 0x10FD9676,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HOOKU_R2: &[RomEntry] = &[
    RomEntry {
        name: "hook_-c0-.ic4",
        size: 0x40000,
        crc32: 0xDEC63DCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c1-.ic3",
        size: 0x40000,
        crc32: 0xE4EB0B92,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c2-.ic2",
        size: 0x40000,
        crc32: 0xA52B320B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c3-.ic1",
        size: 0x40000,
        crc32: 0x7EF67731,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_HOOKU_R3: &[RomEntry] = &[
    RomEntry {
        name: "hook_-000-.ic33",
        size: 0x100000,
        crc32: 0xCCCEAC30,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-010-.ic34",
        size: 0x100000,
        crc32: 0x8AC8DA67,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-020-.ic35",
        size: 0x100000,
        crc32: 0x8847AF9A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-030-.ic36",
        size: 0x100000,
        crc32: 0x239E877E,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_HOOKU_R4: &[RomEntry] = &[RomEntry {
    name: "hook_-da-.ic11",
    size: 0x80000,
    crc32: 0x88CD0212,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HOOKU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3j-c.ic26",
        size: 0x117,
        crc32: 0x9EC35216,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3p-.ic29",
        size: 0x117,
        crc32: 0x3F336904,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_HOOKU: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_HOOKU_R0 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: ROM_HOOKU_R1 },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_HOOKU_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_HOOKU_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_HOOKU_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_HOOKU_R5 },
];
/// ROM set descriptor for `hooku` (Hook (US)).
pub static SET_HOOKU: RomSetDesc = RomSetDesc {
    shortname: "hooku",
    parent: Some("hook"),
    bios: None,
    description: "Hook (US)",
    year: "1992",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HOOKU,
};

static ROM_HOOKJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "hook_-h0-g.ic25",
        size: 0x40000,
        crc32: 0x5964C886,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-l0-g.ic38",
        size: 0x40000,
        crc32: 0x7F7433F2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-h1-.ic24",
        size: 0x20000,
        crc32: 0x264BA1F0,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-l1-.ic37",
        size: 0x20000,
        crc32: 0xF9913731,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HOOKJ_R1: &[RomEntry] = &[
    RomEntry {
        name: "hook_-sh0-a.ic27",
        size: 0x10000,
        crc32: 0xBD3D1F61,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "hook_-sl0-a.ic28",
        size: 0x10000,
        crc32: 0x76371DEF,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_HOOKJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "hook_-c0-.ic4",
        size: 0x40000,
        crc32: 0xDEC63DCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c1-.ic3",
        size: 0x40000,
        crc32: 0xE4EB0B92,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c2-.ic2",
        size: 0x40000,
        crc32: 0xA52B320B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-c3-.ic1",
        size: 0x40000,
        crc32: 0x7EF67731,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_HOOKJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "hook_-000-.ic33",
        size: 0x100000,
        crc32: 0xCCCEAC30,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-010-.ic34",
        size: 0x100000,
        crc32: 0x8AC8DA67,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-020-.ic35",
        size: 0x100000,
        crc32: 0x8847AF9A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hook_-030-.ic36",
        size: 0x100000,
        crc32: 0x239E877E,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_HOOKJ_R4: &[RomEntry] = &[RomEntry {
    name: "hook_-da-.ic11",
    size: 0x80000,
    crc32: 0x88CD0212,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_HOOKJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3j-c.ic26",
        size: 0x117,
        crc32: 0x9EC35216,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_d-3p-.ic29",
        size: 0x117,
        crc32: 0x3F336904,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_HOOKJ: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_HOOKJ_R0 },
    RomRegionDesc { name: "soundcpu", total_size: 0x20000, fill_byte: 0x00, entries: ROM_HOOKJ_R1 },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_HOOKJ_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_HOOKJ_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_HOOKJ_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_HOOKJ_R5 },
];
/// ROM set descriptor for `hookj` (Hook (Japan)).
pub static SET_HOOKJ: RomSetDesc = RomSetDesc {
    shortname: "hookj",
    parent: Some("hook"),
    bios: None,
    description: "Hook (Japan)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HOOKJ,
};

static ROM_PPAN_R0: &[RomEntry] = &[
    RomEntry {
        name: "1.u6",
        size: 0x80000,
        crc32: 0xB135DD6E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2.u5",
        size: 0x80000,
        crc32: 0x7785289C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_PPAN_R1: &[RomEntry] = &[
    RomEntry {
        name: "7.u114",
        size: 0x40000,
        crc32: 0xDEC63DCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.u115",
        size: 0x40000,
        crc32: 0xE4EB0B92,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.u116",
        size: 0x40000,
        crc32: 0xA52B320B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.u117",
        size: 0x40000,
        crc32: 0x7EF67731,
        offset: 0xC0000,
        flags: RomFlags::NONE,
    },
];
static ROM_PPAN_R2: &[RomEntry] = &[
    RomEntry {
        name: "15.u106",
        size: 0x80000,
        crc32: 0xCDFC2F78,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "14.u110",
        size: 0x80000,
        crc32: 0x87E767F0,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.u107",
        size: 0x80000,
        crc32: 0xE07F2ABE,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.u111",
        size: 0x80000,
        crc32: 0xF446150E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.u108",
        size: 0x80000,
        crc32: 0x5C114DAA,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.u112",
        size: 0x80000,
        crc32: 0xFA11FA40,
        offset: 0x280000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9.u109",
        size: 0x80000,
        crc32: 0x9D466B1A,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.u113",
        size: 0x80000,
        crc32: 0xD08A5F6B,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
];
static ROM_PPAN_R3: &[RomEntry] = &[RomEntry {
    name: "3.u122",
    size: 0x80000,
    crc32: 0xD0D37028,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_PPAN_R4: &[RomEntry] = &[];
static REGIONS_PPAN: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: ROM_PPAN_R0 },
    RomRegionDesc { name: "gfx1", total_size: 0x100000, fill_byte: 0x00, entries: ROM_PPAN_R1 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_PPAN_R2 },
    RomRegionDesc { name: "okidata", total_size: 0x80000, fill_byte: 0x00, entries: ROM_PPAN_R3 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: ROM_PPAN_R4 },
];
/// ROM set descriptor for `ppan` (Peter Pan (bootleg of Hook)).
pub static SET_PPAN: RomSetDesc = RomSetDesc {
    shortname: "ppan",
    parent: Some("hook"),
    bios: None,
    description: "Peter Pan (bootleg of Hook)",
    year: "1992",
    manufacturer: "bootleg",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PPAN,
};

static ROM_RTYPELEO_R0: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-h0-c.ic28",
        size: 0x40000,
        crc32: 0x5FEF7FA1,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-l0-c.ic25",
        size: 0x40000,
        crc32: 0x8156456B,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-h1-.ic27",
        size: 0x20000,
        crc32: 0x352FF444,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-l1-.ic26",
        size: 0x20000,
        crc32: 0xFD34EA46,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPELEO_R1: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-sh0-a.ic14",
        size: 0x10000,
        crc32: 0xE518B4E3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-sl0-a.ic17",
        size: 0x10000,
        crc32: 0x896F0D36,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPELEO_R2: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-c0-.ic9",
        size: 0x80000,
        crc32: 0xFB588D7C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-c1-.ic10",
        size: 0x80000,
        crc32: 0xE5541BFF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-c2-.ic11",
        size: 0x80000,
        crc32: 0xFAA9AE27,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-c3-.ic12",
        size: 0x80000,
        crc32: 0x3A2343F6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPELEO_R3: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-000-.ic38",
        size: 0x100000,
        crc32: 0x82A06870,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-010-.ic39",
        size: 0x100000,
        crc32: 0x417E7A56,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-020-.ic40",
        size: 0x100000,
        crc32: 0xF9A3F3A1,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-030-.ic41",
        size: 0x100000,
        crc32: 0x03528D95,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPELEO_R4: &[RomEntry] = &[RomEntry {
    name: "rtl_-da-.ic8",
    size: 0x80000,
    crc32: 0xDBEBD1FF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPELEO_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_c-2l-.ic7",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_c-7h-c.ic43",
        size: 0x117,
        crc32: 0xEBEA28FE,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPELEO: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPELEO_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_RTYPELEO_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_RTYPELEO_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_RTYPELEO_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_RTYPELEO_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_RTYPELEO_R5 },
];
/// ROM set descriptor for `rtypeleo` (R-Type Leo (World)).
pub static SET_RTYPELEO: RomSetDesc = RomSetDesc {
    shortname: "rtypeleo",
    parent: None,
    bios: None,
    description: "R-Type Leo (World)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPELEO,
};

static ROM_RTYPELEOJ_R0: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-h0-d.ic28",
        size: 0x40000,
        crc32: 0x3DBAC89F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-l0-d.ic25",
        size: 0x40000,
        crc32: 0xF85A2537,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-h1-.ic27",
        size: 0x20000,
        crc32: 0x352FF444,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-l1-.ic26",
        size: 0x20000,
        crc32: 0xFD34EA46,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPELEOJ_R1: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-sh0-a.ic14",
        size: 0x10000,
        crc32: 0xE518B4E3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "rtl_-sl0-a.ic17",
        size: 0x10000,
        crc32: 0x896F0D36,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_RTYPELEOJ_R2: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-c0-.ic9",
        size: 0x80000,
        crc32: 0xFB588D7C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-c1-.ic10",
        size: 0x80000,
        crc32: 0xE5541BFF,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-c2-.ic11",
        size: 0x80000,
        crc32: 0xFAA9AE27,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-c3-.ic12",
        size: 0x80000,
        crc32: 0x3A2343F6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPELEOJ_R3: &[RomEntry] = &[
    RomEntry {
        name: "rtl_-000-.ic38",
        size: 0x100000,
        crc32: 0x82A06870,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-010-.ic39",
        size: 0x100000,
        crc32: 0x417E7A56,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-020-.ic40",
        size: 0x100000,
        crc32: 0xF9A3F3A1,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rtl_-030-.ic41",
        size: 0x100000,
        crc32: 0x03528D95,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_RTYPELEOJ_R4: &[RomEntry] = &[RomEntry {
    name: "rtl_-da-.ic8",
    size: 0x80000,
    crc32: 0xDBEBD1FF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_RTYPELEOJ_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_c-2l-.ic7",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_c-7h-c.ic43",
        size: 0x117,
        crc32: 0xEBEA28FE,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_RTYPELEOJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_RTYPELEOJ_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_RTYPELEOJ_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_RTYPELEOJ_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_RTYPELEOJ_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_RTYPELEOJ_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_RTYPELEOJ_R5 },
];
/// ROM set descriptor for `rtypeleoj` (R-Type Leo (Japan)).
pub static SET_RTYPELEOJ: RomSetDesc = RomSetDesc {
    shortname: "rtypeleoj",
    parent: Some("rtypeleo"),
    bios: None,
    description: "R-Type Leo (Japan)",
    year: "1992",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_RTYPELEOJ,
};

static ROM_INTHUNT_R0: &[RomEntry] = &[
    RomEntry {
        name: "ith_-h0-d.ic28",
        size: 0x40000,
        crc32: 0x52F8E7A6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-l0-d.ic39",
        size: 0x40000,
        crc32: 0x5DB79EB7,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-h1-b.ic38",
        size: 0x20000,
        crc32: 0xFC2899DF,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-l1-b.ic27",
        size: 0x20000,
        crc32: 0x955A605A,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_INTHUNT_R1: &[RomEntry] = &[
    RomEntry {
        name: "ith_-sh0-.ic30",
        size: 0x10000,
        crc32: 0x209C8B7F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-sl0-.ic31",
        size: 0x10000,
        crc32: 0x18472D65,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_INTHUNT_R2: &[RomEntry] = &[
    RomEntry {
        name: "ith_-c0-.ic26",
        size: 0x80000,
        crc32: 0x4C1818CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c1-.ic25",
        size: 0x80000,
        crc32: 0x91145BAE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c2-.ic24",
        size: 0x80000,
        crc32: 0xFC03FE3B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c3-.ic23",
        size: 0x80000,
        crc32: 0xEE156A0A,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_INTHUNT_R3: &[RomEntry] = &[
    RomEntry {
        name: "ith_-000-.ic34",
        size: 0x100000,
        crc32: 0xA019766E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-010-.ic35",
        size: 0x100000,
        crc32: 0x3FCA3073,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-020-.ic36",
        size: 0x100000,
        crc32: 0x20D1B28B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-030-.ic37",
        size: 0x100000,
        crc32: 0x90B6FD4B,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_INTHUNT_R4: &[RomEntry] = &[RomEntry {
    name: "ith_-da-.ic9",
    size: 0x80000,
    crc32: 0x318EE71A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_INTHUNT_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3k-.ic20",
        size: 0x117,
        crc32: 0x52ECF083,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0xA00,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_INTHUNT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_INTHUNT_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_INTHUNT_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_INTHUNT_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_INTHUNT_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_INTHUNT_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_INTHUNT_R5 },
];
/// ROM set descriptor for `inthunt` (In The Hunt (World)).
pub static SET_INTHUNT: RomSetDesc = RomSetDesc {
    shortname: "inthunt",
    parent: None,
    bios: None,
    description: "In The Hunt (World)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_INTHUNT,
};

static ROM_INTHUNTU_R0: &[RomEntry] = &[
    RomEntry {
        name: "ith_-h0-c.ic28",
        size: 0x40000,
        crc32: 0x563DCEC0,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-l0-c.ic39",
        size: 0x40000,
        crc32: 0x1638C705,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-h1-a.ic38",
        size: 0x20000,
        crc32: 0x0253065F,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-l1-a.ic27",
        size: 0x20000,
        crc32: 0xA57D688D,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_INTHUNTU_R1: &[RomEntry] = &[
    RomEntry {
        name: "ith_-sh0-.ic30",
        size: 0x10000,
        crc32: 0x209C8B7F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-sl0-.ic31",
        size: 0x10000,
        crc32: 0x18472D65,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_INTHUNTU_R2: &[RomEntry] = &[
    RomEntry {
        name: "ith_-c0-.ic26",
        size: 0x80000,
        crc32: 0x4C1818CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c1-.ic25",
        size: 0x80000,
        crc32: 0x91145BAE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c2-.ic24",
        size: 0x80000,
        crc32: 0xFC03FE3B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c3-.ic23",
        size: 0x80000,
        crc32: 0xEE156A0A,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_INTHUNTU_R3: &[RomEntry] = &[
    RomEntry {
        name: "ith_-000-.ic34",
        size: 0x100000,
        crc32: 0xA019766E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-010-.ic35",
        size: 0x100000,
        crc32: 0x3FCA3073,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-020-.ic36",
        size: 0x100000,
        crc32: 0x20D1B28B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-030-.ic37",
        size: 0x100000,
        crc32: 0x90B6FD4B,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_INTHUNTU_R4: &[RomEntry] = &[RomEntry {
    name: "ith_-da-.ic9",
    size: 0x80000,
    crc32: 0x318EE71A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_INTHUNTU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3k-.ic20",
        size: 0x117,
        crc32: 0x52ECF083,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0xA00,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_INTHUNTU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_INTHUNTU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_INTHUNTU_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_INTHUNTU_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_INTHUNTU_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_INTHUNTU_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_INTHUNTU_R5 },
];
/// ROM set descriptor for `inthuntu` (In The Hunt (US)).
pub static SET_INTHUNTU: RomSetDesc = RomSetDesc {
    shortname: "inthuntu",
    parent: Some("inthunt"),
    bios: None,
    description: "In The Hunt (US)",
    year: "1993",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_INTHUNTU,
};

static ROM_KAITEIDS_R0: &[RomEntry] = &[
    RomEntry {
        name: "ith_-h0-.ic28",
        size: 0x40000,
        crc32: 0xDC1DEC36,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-l0-.ic39",
        size: 0x40000,
        crc32: 0x8835D704,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-h1-.ic38",
        size: 0x20000,
        crc32: 0x5A7B212D,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-l1-.ic27",
        size: 0x20000,
        crc32: 0x4C084494,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KAITEIDS_R1: &[RomEntry] = &[
    RomEntry {
        name: "ith_-sh0.ic30",
        size: 0x10000,
        crc32: 0x209C8B7F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ith_-sl0.ic31",
        size: 0x10000,
        crc32: 0x18472D65,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_KAITEIDS_R2: &[RomEntry] = &[
    RomEntry {
        name: "ith_-c0-.ic26",
        size: 0x80000,
        crc32: 0x4C1818CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c1-.ic25",
        size: 0x80000,
        crc32: 0x91145BAE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c2-.ic24",
        size: 0x80000,
        crc32: 0xFC03FE3B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c3-.ic23",
        size: 0x80000,
        crc32: 0xEE156A0A,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_KAITEIDS_R3: &[RomEntry] = &[
    RomEntry {
        name: "ith_-000-.ic34",
        size: 0x100000,
        crc32: 0xA019766E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-010-.ic35",
        size: 0x100000,
        crc32: 0x3FCA3073,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-020-.ic36",
        size: 0x100000,
        crc32: 0x20D1B28B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-030-.ic37",
        size: 0x100000,
        crc32: 0x90B6FD4B,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_KAITEIDS_R4: &[RomEntry] = &[RomEntry {
    name: "ith_-da-.ic9",
    size: 0x80000,
    crc32: 0x318EE71A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_KAITEIDS_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3k-.ic20",
        size: 0x117,
        crc32: 0x52ECF083,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0xA00,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_KAITEIDS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_KAITEIDS_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_KAITEIDS_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_KAITEIDS_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_KAITEIDS_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_KAITEIDS_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_KAITEIDS_R5 },
];
/// ROM set descriptor for `kaiteids` (Kaitei Daisensou (Japan)).
pub static SET_KAITEIDS: RomSetDesc = RomSetDesc {
    shortname: "kaiteids",
    parent: Some("inthunt"),
    bios: None,
    description: "Kaitei Daisensou (Japan)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KAITEIDS,
};

static ROM_INTHUNTK_R0: &[RomEntry] = &[
    RomEntry {
        name: "ic28",
        size: 0x40000,
        crc32: 0x90F82EA3,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic39",
        size: 0x40000,
        crc32: 0x4BF419C0,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic38",
        size: 0x20000,
        crc32: 0xFC2899DF,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic27",
        size: 0x20000,
        crc32: 0x955A605A,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_INTHUNTK_R1: &[RomEntry] = &[
    RomEntry {
        name: "ic30",
        size: 0x10000,
        crc32: 0x209C8B7F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic31",
        size: 0x10000,
        crc32: 0x18472D65,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_INTHUNTK_R2: &[RomEntry] = &[
    RomEntry {
        name: "ith_-c0-.ic26",
        size: 0x80000,
        crc32: 0x4C1818CF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c1-.ic25",
        size: 0x80000,
        crc32: 0x91145BAE,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c2-.ic24",
        size: 0x80000,
        crc32: 0xFC03FE3B,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-c3-.ic23",
        size: 0x80000,
        crc32: 0xEE156A0A,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_INTHUNTK_R3: &[RomEntry] = &[
    RomEntry {
        name: "ith_-000-.ic34",
        size: 0x100000,
        crc32: 0xA019766E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-010-.ic35",
        size: 0x100000,
        crc32: 0x3FCA3073,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-020-.ic36",
        size: 0x100000,
        crc32: 0x20D1B28B,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ith_-030-.ic37",
        size: 0x100000,
        crc32: 0x90B6FD4B,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_INTHUNTK_R4: &[RomEntry] = &[RomEntry {
    name: "ith_-da-.ic9",
    size: 0x80000,
    crc32: 0x318EE71A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_INTHUNTK_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3k-.ic20",
        size: 0x117,
        crc32: 0x52ECF083,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-3p-.ic21",
        size: 0x117,
        crc32: 0x67A4CC04,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_e-4k-.ic29",
        size: 0x117,
        crc32: 0x506A0E20,
        offset: 0xA00,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_INTHUNTK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_INTHUNTK_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_INTHUNTK_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_INTHUNTK_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_INTHUNTK_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_INTHUNTK_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_INTHUNTK_R5 },
];
/// ROM set descriptor for `inthuntk` (In The Hunt (Korea?)).
pub static SET_INTHUNTK: RomSetDesc = RomSetDesc {
    shortname: "inthuntk",
    parent: Some("inthunt"),
    bios: None,
    description: "In The Hunt (Korea?)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_INTHUNTK,
};

static ROM_NBBATMAN_R0: &[RomEntry] = &[
    RomEntry {
        name: "a1_-h0-c.ic34",
        size: 0x40000,
        crc32: 0x5C4A1E3F,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l0-c.ic31",
        size: 0x40000,
        crc32: 0x3D6D70AE,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-h1-.ic33",
        size: 0x40000,
        crc32: 0x3CE2AAB5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l1-.ic32",
        size: 0x40000,
        crc32: 0x116D9BCC,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_NBBATMAN_R1: &[RomEntry] = &[
    RomEntry {
        name: "a1_-sh0-.ic14",
        size: 0x10000,
        crc32: 0xB7FAE3E6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-sl0-.ic17",
        size: 0x10000,
        crc32: 0xB26D54FC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_NBBATMAN_R2: &[RomEntry] = &[
    RomEntry {
        name: "lh534k0c.ic9",
        size: 0x80000,
        crc32: 0x314A0C6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0e.ic10",
        size: 0x80000,
        crc32: 0xDC31675B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0f.ic11",
        size: 0x80000,
        crc32: 0xE15D8BFB,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0g.ic12",
        size: 0x80000,
        crc32: 0x888D71A3,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_NBBATMAN_R3: &[RomEntry] = &[
    RomEntry {
        name: "lh538393.ic42",
        size: 0x100000,
        crc32: 0x26CDD224,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538394.ic43",
        size: 0x100000,
        crc32: 0x4BBE94FA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538395.ic44",
        size: 0x100000,
        crc32: 0x2A533B5E,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538396.ic45",
        size: 0x100000,
        crc32: 0x863A66FA,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_NBBATMAN_R4: &[RomEntry] = &[RomEntry {
    name: "lh534k0k.ic8",
    size: 0x80000,
    crc32: 0x735E6380,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NBBATMAN_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_NBBATMAN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_NBBATMAN_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_NBBATMAN_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_NBBATMAN_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_NBBATMAN_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_NBBATMAN_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_NBBATMAN_R5 },
];
/// ROM set descriptor for `nbbatman` (Ninja Baseball Bat Man (World)).
pub static SET_NBBATMAN: RomSetDesc = RomSetDesc {
    shortname: "nbbatman",
    parent: None,
    bios: None,
    description: "Ninja Baseball Bat Man (World)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_NBBATMAN,
};

static ROM_NBBATMANU_R0: &[RomEntry] = &[
    RomEntry {
        name: "a1_-h0-a.ic34",
        size: 0x40000,
        crc32: 0x24A9B794,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l0-a.ic31",
        size: 0x40000,
        crc32: 0x846D7716,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-h1-.ic33",
        size: 0x40000,
        crc32: 0x3CE2AAB5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l1-.ic32",
        size: 0x40000,
        crc32: 0x116D9BCC,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_NBBATMANU_R1: &[RomEntry] = &[
    RomEntry {
        name: "a1_-sh0-.ic14",
        size: 0x10000,
        crc32: 0xB7FAE3E6,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-sl0-.ic17",
        size: 0x10000,
        crc32: 0xB26D54FC,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_NBBATMANU_R2: &[RomEntry] = &[
    RomEntry {
        name: "lh534k0c.ic9",
        size: 0x80000,
        crc32: 0x314A0C6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0e.ic10",
        size: 0x80000,
        crc32: 0xDC31675B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0f.ic11",
        size: 0x80000,
        crc32: 0xE15D8BFB,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0g.ic12",
        size: 0x80000,
        crc32: 0x888D71A3,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_NBBATMANU_R3: &[RomEntry] = &[
    RomEntry {
        name: "lh538393.ic42",
        size: 0x100000,
        crc32: 0x26CDD224,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538394.ic43",
        size: 0x100000,
        crc32: 0x4BBE94FA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538395.ic44",
        size: 0x100000,
        crc32: 0x2A533B5E,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538396.ic45",
        size: 0x100000,
        crc32: 0x863A66FA,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_NBBATMANU_R4: &[RomEntry] = &[RomEntry {
    name: "lh534k0k.ic8",
    size: 0x80000,
    crc32: 0x735E6380,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NBBATMANU_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_NBBATMANU: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_NBBATMANU_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_NBBATMANU_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_NBBATMANU_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_NBBATMANU_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_NBBATMANU_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_NBBATMANU_R5 },
];
/// ROM set descriptor for `nbbatmanu` (Ninja Baseball Bat Man (US)).
pub static SET_NBBATMANU: RomSetDesc = RomSetDesc {
    shortname: "nbbatmanu",
    parent: Some("nbbatman"),
    bios: None,
    description: "Ninja Baseball Bat Man (US)",
    year: "1993",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_NBBATMANU,
};

static ROM_LEAGUEMN_R0: &[RomEntry] = &[
    RomEntry {
        name: "a1_-h0-.ic34",
        size: 0x40000,
        crc32: 0x47C54204,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l0-.ic31",
        size: 0x40000,
        crc32: 0x1D062C82,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-h1-.ic33",
        size: 0x40000,
        crc32: 0x3CE2AAB5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l1-.ic32",
        size: 0x40000,
        crc32: 0x116D9BCC,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LEAGUEMN_R1: &[RomEntry] = &[
    RomEntry {
        name: "a1_-sh0-a.ic14",
        size: 0x10000,
        crc32: 0xC4AEF83A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-sl0-a.ic17",
        size: 0x10000,
        crc32: 0xE9ECBED2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LEAGUEMN_R2: &[RomEntry] = &[
    RomEntry {
        name: "lh534k0c.ic9",
        size: 0x80000,
        crc32: 0x314A0C6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0e.ic10",
        size: 0x80000,
        crc32: 0xDC31675B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0f.ic11",
        size: 0x80000,
        crc32: 0xE15D8BFB,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh534k0g.ic12",
        size: 0x80000,
        crc32: 0x888D71A3,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_LEAGUEMN_R3: &[RomEntry] = &[
    RomEntry {
        name: "lh538393.ic42",
        size: 0x100000,
        crc32: 0x26CDD224,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538394.ic43",
        size: 0x100000,
        crc32: 0x4BBE94FA,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538395.ic44",
        size: 0x100000,
        crc32: 0x2A533B5E,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lh538396.ic45",
        size: 0x100000,
        crc32: 0x863A66FA,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_LEAGUEMN_R4: &[RomEntry] = &[RomEntry {
    name: "lh534k0k.ic8",
    size: 0x80000,
    crc32: 0x735E6380,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LEAGUEMN_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "mt2_b-2l-.ic7",
        size: 0x117,
        crc32: 0x3BAB14EE,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7h-d.ic47",
        size: 0x117,
        crc32: 0x59D86225,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_LEAGUEMN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_LEAGUEMN_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_LEAGUEMN_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_LEAGUEMN_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_LEAGUEMN_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_LEAGUEMN_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_LEAGUEMN_R5 },
];
/// ROM set descriptor for `leaguemn` (Yakyuu Kakutou League-Man (Japan, set 1)).
pub static SET_LEAGUEMN: RomSetDesc = RomSetDesc {
    shortname: "leaguemn",
    parent: Some("nbbatman"),
    bios: None,
    description: "Yakyuu Kakutou League-Man (Japan, set 1)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LEAGUEMN,
};

static ROM_LEAGUEMNA_R0: &[RomEntry] = &[
    RomEntry {
        name: "a1_-h0-.ic9",
        size: 0x40000,
        crc32: 0x47C54204,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l0-.ic11",
        size: 0x40000,
        crc32: 0x1D062C82,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-h1-.ic8",
        size: 0x40000,
        crc32: 0x3CE2AAB5,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-l1-.ic10",
        size: 0x40000,
        crc32: 0x116D9BCC,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LEAGUEMNA_R1: &[RomEntry] = &[
    RomEntry {
        name: "a1_-sh0-a.ic4",
        size: 0x10000,
        crc32: 0xC4AEF83A,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-sl0-a.ic2",
        size: 0x10000,
        crc32: 0xE9ECBED2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LEAGUEMNA_R2: &[RomEntry] = &[
    RomEntry {
        name: "a1_-c0-.ic59",
        size: 0x80000,
        crc32: 0x314A0C6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a1_-c1-.ic58",
        size: 0x80000,
        crc32: 0xDC31675B,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a1_-c2-.ic47",
        size: 0x80000,
        crc32: 0xE15D8BFB,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a1_-c3-.ic48",
        size: 0x80000,
        crc32: 0x888D71A3,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_LEAGUEMNA_R3: &[RomEntry] = &[
    RomEntry {
        name: "a1_-000-w.ic54",
        size: 0x80000,
        crc32: 0x437D3C0D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-001-w.ic43",
        size: 0x80000,
        crc32: 0xC2ECD508,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-010-w.ic31",
        size: 0x80000,
        crc32: 0xD4184CCC,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-011-w.ic19",
        size: 0x80000,
        crc32: 0x7752FC95,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-020-w.ic56",
        size: 0x80000,
        crc32: 0x3008822E,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-021-w.ic45",
        size: 0x80000,
        crc32: 0x04272660,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-030-w.ic33",
        size: 0x80000,
        crc32: 0x0D5E744C,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a1_-031-w.ic21",
        size: 0x80000,
        crc32: 0x4AA9994E,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_LEAGUEMNA_R4: &[RomEntry] = &[RomEntry {
    name: "a1_-da-.ic53",
    size: 0x80000,
    crc32: 0x735E6380,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_LEAGUEMNA_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_z-2k-.ic15",
        size: 0x117,
        crc32: 0x0646BE21,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_z-2l-.ic16",
        size: 0x117,
        crc32: 0xA09DF0EE,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_z-2f-.ic64",
        size: 0x117,
        crc32: 0x00000000,
        offset: 0xA00,
        flags: RomFlags::NO_DUMP,
    },
];
static REGIONS_LEAGUEMNA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_LEAGUEMNA_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_LEAGUEMNA_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_LEAGUEMNA_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_LEAGUEMNA_R3,
    },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_LEAGUEMNA_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_LEAGUEMNA_R5 },
];
/// ROM set descriptor for `leaguemna` (Yakyuu Kakutou League-Man (Japan, set 2)).
pub static SET_LEAGUEMNA: RomSetDesc = RomSetDesc {
    shortname: "leaguemna",
    parent: Some("nbbatman"),
    bios: None,
    description: "Yakyuu Kakutou League-Man (Japan, set 2)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_LEAGUEMNA,
};

static ROM_NBBATMAN2BL_R0: &[RomEntry] = &[RomEntry {
    name: "1.sys_rom",
    size: 0x100000,
    crc32: 0x88526580,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NBBATMAN2BL_R1: &[RomEntry] = &[RomEntry {
    name: "at89c4051-24pc.mcu",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP,
}];
static ROM_NBBATMAN2BL_R2: &[RomEntry] = &[RomEntry {
    name: "4.bin",
    size: 0x200000,
    crc32: 0x17148932,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NBBATMAN2BL_R3: &[RomEntry] = &[RomEntry {
    name: "2.bin",
    size: 0x400000,
    crc32: 0xBAE2EB19,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_NBBATMAN2BL_R4: &[RomEntry] = &[RomEntry {
    name: "3.sou_rom",
    size: 0x100000,
    crc32: 0x776ED65D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_NBBATMAN2BL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_NBBATMAN2BL_R0,
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_NBBATMAN2BL_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_NBBATMAN2BL_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_NBBATMAN2BL_R3,
    },
    RomRegionDesc {
        name: "irem",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_NBBATMAN2BL_R4,
    },
];
/// ROM set descriptor for `nbbatman2bl` (Ninja Baseball Bat Man II (bootleg)).
pub static SET_NBBATMAN2BL: RomSetDesc = RomSetDesc {
    shortname: "nbbatman2bl",
    parent: Some("nbbatman"),
    bios: None,
    description: "Ninja Baseball Bat Man II (bootleg)",
    year: "1993",
    manufacturer: "bootleg",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_NBBATMAN2BL,
};

static ROM_SSOLDIER_R0: &[RomEntry] = &[
    RomEntry {
        name: "f3_-h0-h.ic37",
        size: 0x40000,
        crc32: 0xB63FB9DA,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-l0-h.ic49",
        size: 0x40000,
        crc32: 0x419361A2,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-h1-a.ic36",
        size: 0x20000,
        crc32: 0xE3D9F619,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-l1-a.ic48",
        size: 0x20000,
        crc32: 0x8CB5C396,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SSOLDIER_R1: &[RomEntry] = &[
    RomEntry {
        name: "f3_-sh0-.ic24",
        size: 0x10000,
        crc32: 0x90B55E5E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-sl0-.ic31",
        size: 0x10000,
        crc32: 0x77C16D57,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SSOLDIER_R2: &[RomEntry] = &[
    RomEntry {
        name: "f3_w50.c0.ic1",
        size: 0x40000,
        crc32: 0x47E788EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f3_w51.c1.ic2",
        size: 0x40000,
        crc32: 0x8E535E3F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f3_w52.c2.ic16",
        size: 0x40000,
        crc32: 0xA6EB2E56,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f3_w53.c3.ic17",
        size: 0x40000,
        crc32: 0x2F992807,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_SSOLDIER_R3: &[RomEntry] = &[
    RomEntry {
        name: "f3_w37.000.ic44",
        size: 0x100000,
        crc32: 0xFD4CDA03,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w38.001.ic32",
        size: 0x100000,
        crc32: 0x755BAB10,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w39.010.ic45",
        size: 0x100000,
        crc32: 0xB21CED92,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w40.011.ic33",
        size: 0x100000,
        crc32: 0x2E906889,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w41.020.ic46",
        size: 0x100000,
        crc32: 0x02455D10,
        offset: 0x400001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w42.021.ic34",
        size: 0x100000,
        crc32: 0x124589B9,
        offset: 0x400000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w43.030.ic47",
        size: 0x100000,
        crc32: 0xDAE7327A,
        offset: 0x600001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w44.031.ic35",
        size: 0x100000,
        crc32: 0xD0FC84AC,
        offset: 0x600000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_SSOLDIER_R4: &[RomEntry] = &[RomEntry {
    name: "f3_w95.da.ic10",
    size: 0x80000,
    crc32: 0xF7CA432B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_SSOLDIER_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_SSOLDIER: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_SSOLDIER_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_SSOLDIER_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_SSOLDIER_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x800000, fill_byte: 0x00, entries: ROM_SSOLDIER_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_SSOLDIER_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_SSOLDIER_R5 },
];
/// ROM set descriptor for `ssoldier` (Superior Soldiers (US)).
pub static SET_SSOLDIER: RomSetDesc = RomSetDesc {
    shortname: "ssoldier",
    parent: None,
    bios: None,
    description: "Superior Soldiers (US)",
    year: "1993",
    manufacturer: "Irem America",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SSOLDIER,
};

static ROM_PSOLDIER_R0: &[RomEntry] = &[
    RomEntry {
        name: "f3_-h0-d.ic37",
        size: 0x40000,
        crc32: 0x38F131FD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-l0-d.ic49",
        size: 0x40000,
        crc32: 0x1662969C,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-h1-.ic36",
        size: 0x40000,
        crc32: 0xC8D1947C,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-l1-.ic48",
        size: 0x40000,
        crc32: 0x7B9492FC,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_PSOLDIER_R1: &[RomEntry] = &[
    RomEntry {
        name: "f3_-sh0-.ic24",
        size: 0x10000,
        crc32: 0x90B55E5E,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_-sl0-.ic31",
        size: 0x10000,
        crc32: 0x77C16D57,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_PSOLDIER_R2: &[RomEntry] = &[
    RomEntry {
        name: "f3_w50.c0.ic1",
        size: 0x40000,
        crc32: 0x47E788EE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f3_w51.c1.ic2",
        size: 0x40000,
        crc32: 0x8E535E3F,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f3_w52.c2.ic16",
        size: 0x40000,
        crc32: 0xA6EB2E56,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "f3_w53.c3.ic17",
        size: 0x40000,
        crc32: 0x2F992807,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_PSOLDIER_R3: &[RomEntry] = &[
    RomEntry {
        name: "f3_w37.000.ic44",
        size: 0x100000,
        crc32: 0xFD4CDA03,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w38.001.ic32",
        size: 0x100000,
        crc32: 0x755BAB10,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w39.010.ic45",
        size: 0x100000,
        crc32: 0xB21CED92,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w40.011.ic33",
        size: 0x100000,
        crc32: 0x2E906889,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w41.020.ic46",
        size: 0x100000,
        crc32: 0x02455D10,
        offset: 0x400001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w42.021.ic34",
        size: 0x100000,
        crc32: 0x124589B9,
        offset: 0x400000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w43.030.ic47",
        size: 0x100000,
        crc32: 0xDAE7327A,
        offset: 0x600001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "f3_w44.031.ic35",
        size: 0x100000,
        crc32: 0xD0FC84AC,
        offset: 0x600000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_PSOLDIER_R4: &[RomEntry] = &[RomEntry {
    name: "f3_w95.da.ic10",
    size: 0x80000,
    crc32: 0xF7CA432B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_PSOLDIER_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_PSOLDIER: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_PSOLDIER_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_PSOLDIER_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_PSOLDIER_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x800000, fill_byte: 0x00, entries: ROM_PSOLDIER_R3 },
    RomRegionDesc { name: "irem", total_size: 0x80000, fill_byte: 0x00, entries: ROM_PSOLDIER_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_PSOLDIER_R5 },
];
/// ROM set descriptor for `psoldier` (Perfect Soldiers (Japan)).
pub static SET_PSOLDIER: RomSetDesc = RomSetDesc {
    shortname: "psoldier",
    parent: Some("ssoldier"),
    bios: None,
    description: "Perfect Soldiers (Japan)",
    year: "1993",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PSOLDIER,
};

static ROM_DSOCCR94J_R0: &[RomEntry] = &[
    RomEntry {
        name: "a3_-h0-e.ic37",
        size: 0x40000,
        crc32: 0x8DE1DBCD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-l0-e.ic49",
        size: 0x40000,
        crc32: 0xD3DF8BFD,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-h1-c.ic36",
        size: 0x40000,
        crc32: 0x6109041B,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-l1-c.ic48",
        size: 0x40000,
        crc32: 0x97A01F6B,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94J_R1: &[RomEntry] = &[
    RomEntry {
        name: "a3_-sh0-.ic24",
        size: 0x10000,
        crc32: 0x23FE6FFC,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-sl0-.ic31",
        size: 0x10000,
        crc32: 0x768132E5,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94J_R2: &[RomEntry] = &[
    RomEntry {
        name: "a3_-c0-.ic1",
        size: 0x100000,
        crc32: 0x83EA8A47,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a3_-c1-.ic2",
        size: 0x100000,
        crc32: 0x64063E6D,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a3_-c2-.ic16",
        size: 0x100000,
        crc32: 0xCC1F621A,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a3_-c3-.ic17",
        size: 0x100000,
        crc32: 0x515829E1,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_DSOCCR94J_R3: &[RomEntry] = &[
    RomEntry {
        name: "a3_-000-w.ic44",
        size: 0x80000,
        crc32: 0xB094E5AD,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-001-w.ic32",
        size: 0x80000,
        crc32: 0x91F34018,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-010-w.ic45",
        size: 0x80000,
        crc32: 0xEDDDEEF4,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-011-w.ic33",
        size: 0x80000,
        crc32: 0x274A9526,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-020-w.ic46",
        size: 0x80000,
        crc32: 0x32064393,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-021-w.ic34",
        size: 0x80000,
        crc32: 0x57BAE3D9,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-030-w.ic47",
        size: 0x80000,
        crc32: 0xBE838E2F,
        offset: 0x300001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a3_-031-w.ic35",
        size: 0x80000,
        crc32: 0xBF899F0D,
        offset: 0x300000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_DSOCCR94J_R4: &[RomEntry] = &[RomEntry {
    name: "ds_da0.ic10",
    size: 0x100000,
    crc32: 0x67FC52FD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_DSOCCR94J_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_DSOCCR94J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94J_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94J_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94J_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94J_R3,
    },
    RomRegionDesc {
        name: "irem",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_DSOCCR94J_R4,
    },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_DSOCCR94J_R5 },
];
/// ROM set descriptor for `dsoccr94j` (Dream Soccer '94 (Japan, M92 hardware)).
pub static SET_DSOCCR94J: RomSetDesc = RomSetDesc {
    shortname: "dsoccr94j",
    parent: Some("dsoccr94"),
    bios: None,
    description: "Dream Soccer '94 (Japan, M92 hardware)",
    year: "1994",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 4,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DSOCCR94J,
};

static ROM_GUNFORC2_R0: &[RomEntry] = &[
    RomEntry {
        name: "a2_-h0-a.ic37",
        size: 0x40000,
        crc32: 0x49965E22,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-l0-a.ic49",
        size: 0x40000,
        crc32: 0x8C88B278,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-h1-.ic36",
        size: 0x40000,
        crc32: 0x34280B88,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-l1-.ic48",
        size: 0x40000,
        crc32: 0xC8C13F51,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORC2_R1: &[RomEntry] = &[
    RomEntry {
        name: "a2_-sh0-.ic24",
        size: 0x10000,
        crc32: 0x2E2D103D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-sl0-.ic31",
        size: 0x10000,
        crc32: 0x2287E0B3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GUNFORC2_R2: &[RomEntry] = &[
    RomEntry {
        name: "a2_-c0-.ic1",
        size: 0x80000,
        crc32: 0x68B8F574,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c1-.ic2",
        size: 0x80000,
        crc32: 0x0B9EFE67,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c2-.ic16",
        size: 0x80000,
        crc32: 0x7A9E9978,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c3-.ic17",
        size: 0x80000,
        crc32: 0x1395EE6D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORC2_R3: &[RomEntry] = &[
    RomEntry {
        name: "a2_-000-.ic44",
        size: 0x100000,
        crc32: 0x38E03147,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-010-.ic45",
        size: 0x100000,
        crc32: 0x1D5B05F8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-020-.ic46",
        size: 0x100000,
        crc32: 0xF2F461CC,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-030-.ic47",
        size: 0x100000,
        crc32: 0x97609D9D,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_GUNFORC2_R4: &[RomEntry] = &[RomEntry {
    name: "a2_-da-.ic10",
    size: 0x100000,
    crc32: 0x3C8CDB6A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GUNFORC2_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-3f-.ic14",
        size: 0x117,
        crc32: 0x52ECF083,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-4f-.ic21",
        size: 0x117,
        crc32: 0x5E87FD01,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7j-a.ic41",
        size: 0x117,
        crc32: 0x09F57872,
        offset: 0xA00,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GUNFORC2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GUNFORC2_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GUNFORC2_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_GUNFORC2_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_GUNFORC2_R3 },
    RomRegionDesc { name: "irem", total_size: 0x100000, fill_byte: 0x00, entries: ROM_GUNFORC2_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_GUNFORC2_R5 },
];
/// ROM set descriptor for `gunforc2` (Gun Force II (US)).
pub static SET_GUNFORC2: RomSetDesc = RomSetDesc {
    shortname: "gunforc2",
    parent: None,
    bios: None,
    description: "Gun Force II (US)",
    year: "1994",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GUNFORC2,
};

static ROM_GEOSTORM_R0: &[RomEntry] = &[
    RomEntry {
        name: "a2_-h0-.ic37",
        size: 0x40000,
        crc32: 0x9BE58D09,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-l0-.ic49",
        size: 0x40000,
        crc32: 0x59ABB75D,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-h1-.ic36",
        size: 0x40000,
        crc32: 0x34280B88,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-l1-.ic48",
        size: 0x40000,
        crc32: 0xC8C13F51,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GEOSTORM_R1: &[RomEntry] = &[
    RomEntry {
        name: "a2_-sh0-.ic24",
        size: 0x10000,
        crc32: 0x2E2D103D,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "a2_-sl0-.ic31",
        size: 0x10000,
        crc32: 0x2287E0B3,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GEOSTORM_R2: &[RomEntry] = &[
    RomEntry {
        name: "a2_-c0-.ic1",
        size: 0x80000,
        crc32: 0x68B8F574,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c1-.ic2",
        size: 0x80000,
        crc32: 0x0B9EFE67,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c2-.ic16",
        size: 0x80000,
        crc32: 0x7A9E9978,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c3-.ic17",
        size: 0x80000,
        crc32: 0x1395EE6D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_GEOSTORM_R3: &[RomEntry] = &[
    RomEntry {
        name: "a2_-000-.ic44",
        size: 0x100000,
        crc32: 0x38E03147,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-010-.ic45",
        size: 0x100000,
        crc32: 0x1D5B05F8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-020-.ic46",
        size: 0x100000,
        crc32: 0xF2F461CC,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-030-.ic47",
        size: 0x100000,
        crc32: 0x97609D9D,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_GEOSTORM_R4: &[RomEntry] = &[RomEntry {
    name: "a2_-da-.ic10",
    size: 0x100000,
    crc32: 0x3C8CDB6A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GEOSTORM_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-3f-.ic14",
        size: 0x117,
        crc32: 0x52ECF083,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-4f-.ic21",
        size: 0x117,
        crc32: 0x5E87FD01,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7j-a.ic41",
        size: 0x117,
        crc32: 0x09F57872,
        offset: 0xA00,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GEOSTORM: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GEOSTORM_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GEOSTORM_R1,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x200000, fill_byte: 0x00, entries: ROM_GEOSTORM_R2 },
    RomRegionDesc { name: "gfx2", total_size: 0x400000, fill_byte: 0x00, entries: ROM_GEOSTORM_R3 },
    RomRegionDesc { name: "irem", total_size: 0x100000, fill_byte: 0x00, entries: ROM_GEOSTORM_R4 },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_GEOSTORM_R5 },
];
/// ROM set descriptor for `geostorm` (Geo Storm (Japan, 014 sound CPU)).
pub static SET_GEOSTORM: RomSetDesc = RomSetDesc {
    shortname: "geostorm",
    parent: Some("gunforc2"),
    bios: None,
    description: "Geo Storm (Japan, 014 sound CPU)",
    year: "1994",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GEOSTORM,
};

static ROM_GEOSTORMA_R0: &[RomEntry] = &[
    RomEntry {
        name: "ic37",
        size: 0x40000,
        crc32: 0x9BE58D09,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic49",
        size: 0x40000,
        crc32: 0x59ABB75D,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic36",
        size: 0x40000,
        crc32: 0x34280B88,
        offset: 0x80001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic48",
        size: 0x40000,
        crc32: 0xC8C13F51,
        offset: 0x80000,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GEOSTORMA_R1: &[RomEntry] = &[
    RomEntry {
        name: "ic24",
        size: 0x10000,
        crc32: 0x62A13A96,
        offset: 0x1,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "ic31",
        size: 0x10000,
        crc32: 0x16B8B6B5,
        offset: 0x0,
        flags: RomFlags::SKIP_1,
    },
];
static ROM_GEOSTORMA_R2: &[RomEntry] = &[
    RomEntry {
        name: "a2_-c0-.ic1",
        size: 0x80000,
        crc32: 0x68B8F574,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c1-.ic2",
        size: 0x80000,
        crc32: 0x0B9EFE67,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c2-.ic16",
        size: 0x80000,
        crc32: 0x7A9E9978,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-c3-.ic17",
        size: 0x80000,
        crc32: 0x1395EE6D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROM_GEOSTORMA_R3: &[RomEntry] = &[
    RomEntry {
        name: "a2_-000-.ic44",
        size: 0x100000,
        crc32: 0x38E03147,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-010-.ic45",
        size: 0x100000,
        crc32: 0x1D5B05F8,
        offset: 0x100000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-020-.ic46",
        size: 0x100000,
        crc32: 0xF2F461CC,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a2_-030-.ic47",
        size: 0x100000,
        crc32: 0x97609D9D,
        offset: 0x300000,
        flags: RomFlags::NONE,
    },
];
static ROM_GEOSTORMA_R4: &[RomEntry] = &[RomEntry {
    name: "a2_-da-.ic10",
    size: 0x100000,
    crc32: 0x3C8CDB6A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROM_GEOSTORMA_R5: &[RomEntry] = &[
    RomEntry {
        name: "m92_a-3m-.ic11",
        size: 0x117,
        crc32: 0xFC718EFE,
        offset: 0x0,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-7j-.ic41",
        size: 0x117,
        crc32: 0x5730B25A,
        offset: 0x200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_a-9j-.ic51",
        size: 0x117,
        crc32: 0x92D477CF,
        offset: 0x400,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-3f-.ic14",
        size: 0x117,
        crc32: 0x52ECF083,
        offset: 0x600,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-4f-.ic21",
        size: 0x117,
        crc32: 0x5E87FD01,
        offset: 0x800,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "m92_b-7j-a.ic41",
        size: 0x117,
        crc32: 0x09F57872,
        offset: 0xA00,
        flags: RomFlags::OPTIONAL,
    },
];
static REGIONS_GEOSTORMA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GEOSTORMA_R0,
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROM_GEOSTORMA_R1,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROM_GEOSTORMA_R2,
    },
    RomRegionDesc {
        name: "gfx2",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROM_GEOSTORMA_R3,
    },
    RomRegionDesc {
        name: "irem",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: ROM_GEOSTORMA_R4,
    },
    RomRegionDesc { name: "plds", total_size: 0xC00, fill_byte: 0x00, entries: ROM_GEOSTORMA_R5 },
];
/// ROM set descriptor for `geostorma` (Geo Storm (Japan, 026 sound CPU)).
pub static SET_GEOSTORMA: RomSetDesc = RomSetDesc {
    shortname: "geostorma",
    parent: Some("gunforc2"),
    bios: None,
    description: "Geo Storm (Japan, 026 sound CPU)",
    year: "1994",
    manufacturer: "Irem",
    driver_id: "m92",
    screen: ScreenSpec {
        width: 320,
        height: 240,
        refresh_hz: 60.012481096068,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_GEOSTORMA,
};

/// All static ROM set descriptors for the Irem `m92` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &SET_GUNFORCE,
    &SET_GUNFORCEJ,
    &SET_GUNFORCEU,
    &SET_BMASTER,
    &SET_CROSSBLD,
    &SET_LETHALTH,
    &SET_THNDBLST,
    &SET_UCCOPS,
    &SET_UCCOPSU,
    &SET_UCCOPSJ,
    &SET_UCCOPSAR,
    &SET_UCCOPSARU,
    &SET_MYSTICRI,
    &SET_GUNHOHKI,
    &SET_MYSTICRIB,
    &SET_MAJTITL2,
    &SET_MAJTITL2A,
    &SET_MAJTITL2B,
    &SET_MAJTITL2J,
    &SET_SKINGAME,
    &SET_SKINGAME2,
    &SET_HOOK,
    &SET_HOOKU,
    &SET_HOOKJ,
    &SET_PPAN,
    &SET_RTYPELEO,
    &SET_RTYPELEOJ,
    &SET_INTHUNT,
    &SET_INTHUNTU,
    &SET_KAITEIDS,
    &SET_INTHUNTK,
    &SET_NBBATMAN,
    &SET_NBBATMANU,
    &SET_LEAGUEMN,
    &SET_LEAGUEMNA,
    &SET_NBBATMAN2BL,
    &SET_SSOLDIER,
    &SET_PSOLDIER,
    &SET_DSOCCR94J,
    &SET_GUNFORC2,
    &SET_GEOSTORM,
    &SET_GEOSTORMA,
];
