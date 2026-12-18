//! Static ROM set manifests for extended Scramble and Super Cobra sets (from audited MAME BSD-3-Clause `galaxian/scramble.cpp` and `galaxian/scobra.cpp`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::meta::{GameMeta, RomPatchOp};

static TRIPLEP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "triplep.2g",
        size: 0x1000,
        crc32: 0xC583A93D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "triplep.2h",
        size: 0x1000,
        crc32: 0xC03DDC49,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "triplep.2k",
        size: 0x1000,
        crc32: 0xE83CA6B5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "triplep.2l",
        size: 0x1000,
        crc32: 0x982CC3B9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TRIPLEP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "triplep.5f",
        size: 0x800,
        crc32: 0xD51CBD6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "triplep.5h",
        size: 0x800,
        crc32: 0xF21C0059,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TRIPLEP_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tripprom.6e",
    size: 0x20,
    crc32: 0x624F75DF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TRIPLEP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TRIPLEP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TRIPLEP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TRIPLEP_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `triplep`.
pub static TRIPLEP_DESC: RomSetDesc = RomSetDesc {
    shortname: "triplep",
    parent: None,
    bios: None,
    description: "Triple Punch (set 1)",
    year: "1982",
    manufacturer: "K.K. International",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TRIPLEP_REGIONS,
};

static TRIPLEPA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "td4.2h",
        size: 0x1000,
        crc32: 0x15A6D46A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tc3.2k",
        size: 0x1000,
        crc32: 0xBC26D2C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "te2.2l",
        size: 0x1000,
        crc32: 0x02025C10,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "td1.2m",
        size: 0x1000,
        crc32: 0xE9ABC42B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static TRIPLEPA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ta6.5f", size: 0x800, crc32: 0xD51CBD6F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ta7.5h",
        size: 0x800,
        crc32: 0xF21C0059,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TRIPLEPA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ta.6e",
    size: 0x20,
    crc32: 0x624F75DF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TRIPLEPA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TRIPLEPA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TRIPLEPA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TRIPLEPA_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `triplepa`.
pub static TRIPLEPA_DESC: RomSetDesc = RomSetDesc {
    shortname: "triplepa",
    parent: Some("triplep"),
    bios: None,
    description: "Triple Punch (set 2)",
    year: "1982",
    manufacturer: "K.K. International",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TRIPLEPA_REGIONS,
};

static KNOCKOUT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "knockout.2h",
        size: 0x1000,
        crc32: 0xEAAA848E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knockout.2k",
        size: 0x1000,
        crc32: 0xBC26D2C0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knockout.2l",
        size: 0x1000,
        crc32: 0x02025C10,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "knockout.2m",
        size: 0x1000,
        crc32: 0xE9ABC42B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static KNOCKOUT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "triplep.5f",
        size: 0x800,
        crc32: 0xD51CBD6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "triplep.5h",
        size: 0x800,
        crc32: 0xF21C0059,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static KNOCKOUT_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tripprom.6e",
    size: 0x20,
    crc32: 0x624F75DF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KNOCKOUT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KNOCKOUT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KNOCKOUT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KNOCKOUT_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `knockout`.
pub static KNOCKOUT_DESC: RomSetDesc = RomSetDesc {
    shortname: "knockout",
    parent: Some("triplep"),
    bios: None,
    description: "Knock Out!! (bootleg, set 1)",
    year: "1982",
    manufacturer: "bootleg? (KKK)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KNOCKOUT_REGIONS,
};

static KNOCKOUTB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "k1-2h.bin",
        size: 0x1000,
        crc32: 0xF16BDD40,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k2-2k.bin",
        size: 0x1000,
        crc32: 0xFA6214EF,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k3-2l.bin",
        size: 0x1000,
        crc32: 0x9F734D29,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "k4-2m.bin",
        size: 0x1000,
        crc32: 0x1809EC77,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static KNOCKOUTB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ta6.5f", size: 0x800, crc32: 0xD51CBD6F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ta7.5h",
        size: 0x800,
        crc32: 0xF21C0059,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static KNOCKOUTB_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ta.6e",
    size: 0x20,
    crc32: 0x624F75DF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KNOCKOUTB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "k5-2p.bin",
    size: 0x1000,
    crc32: 0x60C1AA52,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KNOCKOUTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KNOCKOUTB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KNOCKOUTB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KNOCKOUTB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KNOCKOUTB_REG_3_ENTRIES,
    },
];

static KNOCKOUTB_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x800,
    },
];

/// ROM set descriptor for `knockoutb`.
pub static KNOCKOUTB_DESC: RomSetDesc = RomSetDesc {
    shortname: "knockoutb",
    parent: Some("triplep"),
    bios: None,
    description: "Knock Out!! (bootleg, set 2)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KNOCKOUTB_REGIONS,
};

static KNOCKOUTC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.bin", size: 0x1000, crc32: 0x7C386D1E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2.bin",
        size: 0x1000,
        crc32: 0x85DC1D78,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x1000,
        crc32: 0x9F734D29,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.bin",
        size: 0x1000,
        crc32: 0x48E2D6CD,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static KNOCKOUTC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6.bin", size: 0x800, crc32: 0xD51CBD6F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.bin",
        size: 0x800,
        crc32: 0xF21C0059,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static KNOCKOUTC_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "ta.6e",
    size: 0x20,
    crc32: 0x624F75DF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KNOCKOUTC_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5.bin",
    size: 0x1000,
    crc32: 0x26AC55BA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KNOCKOUTC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KNOCKOUTC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KNOCKOUTC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KNOCKOUTC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KNOCKOUTC_REG_3_ENTRIES,
    },
];

static KNOCKOUTC_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x800,
    },
];

/// ROM set descriptor for `knockoutc`.
pub static KNOCKOUTC_DESC: RomSetDesc = RomSetDesc {
    shortname: "knockoutc",
    parent: Some("triplep"),
    bios: None,
    description: "Knock Out!! (bootleg, set 3)",
    year: "1982",
    manufacturer: "bootleg (ESG)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KNOCKOUTC_REGIONS,
};

static MARINER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tp1.2h",
        size: 0x1000,
        crc32: 0xDAC1DFD0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm2.2k",
        size: 0x1000,
        crc32: 0xEFE7CA28,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm3.2l",
        size: 0x1000,
        crc32: 0x027881A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm4.2m",
        size: 0x1000,
        crc32: 0xA0FDE7DC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MARINER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tm8.5f",
        size: 0x1000,
        crc32: 0x70AE611F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm9.5h",
        size: 0x1000,
        crc32: 0x8E4E999E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MARINER_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t4.6e",
    size: 0x20,
    crc32: 0xCA42B6DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MARINER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t6.6p",
    size: 0x100,
    crc32: 0xAD208CCC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MARINER_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t5.7p",
    size: 0x20,
    crc32: 0x1BD88CFF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MARINER_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tm5.2p",
    size: 0x1000,
    crc32: 0xD7EBCB8E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MARINER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MARINER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MARINER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MARINER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: MARINER_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user2",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MARINER_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MARINER_REG_5_ENTRIES,
    },
];

static MARINER_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x800,
    },
];

/// ROM set descriptor for `mariner`.
pub static MARINER_DESC: RomSetDesc = RomSetDesc {
    shortname: "mariner",
    parent: None,
    bios: None,
    description: "Mariner",
    year: "1981",
    manufacturer: "Amenip",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MARINER_REGIONS,
};

static G_800FATH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tu1.2h",
        size: 0x1000,
        crc32: 0x5DD3D42F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm2.2k",
        size: 0x1000,
        crc32: 0xEFE7CA28,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm3.2l",
        size: 0x1000,
        crc32: 0x027881A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm4.2m",
        size: 0x1000,
        crc32: 0xA0FDE7DC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static G_800FATH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tm8.5f",
        size: 0x1000,
        crc32: 0x70AE611F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm9.5h",
        size: 0x1000,
        crc32: 0x8E4E999E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static G_800FATH_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t4.6e",
    size: 0x20,
    crc32: 0xCA42B6DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t6.6p",
    size: 0x100,
    crc32: 0xAD208CCC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATH_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t5.7p",
    size: 0x20,
    crc32: 0x1BD88CFF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATH_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tu5.2p",
    size: 0x1000,
    crc32: 0xF864A8A6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: G_800FATH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: G_800FATH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: G_800FATH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: G_800FATH_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user2",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: G_800FATH_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: G_800FATH_REG_5_ENTRIES,
    },
];

static G_800FATH_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x800,
    },
];

/// ROM set descriptor for `800fath`.
pub static G_800FATH_DESC: RomSetDesc = RomSetDesc {
    shortname: "800fath",
    parent: Some("mariner"),
    bios: None,
    description: "800 Fathoms",
    year: "1981",
    manufacturer: "Amenip (US Billiards Inc. license)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: G_800FATH_REGIONS,
};

static G_800FATHA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tq1.2h",
        size: 0x1000,
        crc32: 0xD858C242,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm2.2k",
        size: 0x1000,
        crc32: 0xEFE7CA28,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm3.2l",
        size: 0x1000,
        crc32: 0x027881A6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm4.2m",
        size: 0x1000,
        crc32: 0xA0FDE7DC,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static G_800FATHA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tm8.5f",
        size: 0x1000,
        crc32: 0x70AE611F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "tm9.5h",
        size: 0x1000,
        crc32: 0x8E4E999E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static G_800FATHA_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t4.6e",
    size: 0x20,
    crc32: 0xCA42B6DD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATHA_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t6.6p",
    size: 0x100,
    crc32: 0xAD208CCC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATHA_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "t5.7p",
    size: 0x20,
    crc32: 0x1BD88CFF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATHA_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "tm5.2p",
    size: 0x1000,
    crc32: 0xD7EBCB8E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static G_800FATHA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: G_800FATHA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: G_800FATHA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: G_800FATHA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: G_800FATHA_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user2",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: G_800FATHA_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: G_800FATHA_REG_5_ENTRIES,
    },
];

static G_800FATHA_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x6000,
        len: 0x800,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x800,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x800,
    },
];

/// ROM set descriptor for `800fatha`.
pub static G_800FATHA_DESC: RomSetDesc = RomSetDesc {
    shortname: "800fatha",
    parent: Some("mariner"),
    bios: None,
    description: "800 Fathoms (older)",
    year: "1981",
    manufacturer: "Amenip (US Billiards Inc. license)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: G_800FATHA_REGIONS,
};

static MARS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u26.3", size: 0x800, crc32: 0x2F88892C, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "u56.4",
        size: 0x800,
        crc32: 0x9E6BCBF7,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u69.5",
        size: 0x800,
        crc32: 0xDF496E6E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u98.6",
        size: 0x800,
        crc32: 0x75F274BB,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u114.7",
        size: 0x800,
        crc32: 0x497FD8D0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u133.8",
        size: 0x800,
        crc32: 0x3D4CD59F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static MARS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u39.9", size: 0x800, crc32: 0xBB5968B9, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "u51.10",
        size: 0x800,
        crc32: 0x75FD7720,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u78.11",
        size: 0x800,
        crc32: 0x72A492DA,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MARS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u72.1", size: 0x800, crc32: 0x279789D0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "u101.2",
        size: 0x800,
        crc32: 0xC5DC627F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MARS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MARS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MARS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MARS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MARS_REG_2_ENTRIES,
    },
    RomRegionDesc { name: "proms", total_size: 0x20, fill_byte: 0x00, entries: MARS_REG_3_ENTRIES },
];

/// ROM set descriptor for `mars`.
pub static MARS_DESC: RomSetDesc = RomSetDesc {
    shortname: "mars",
    parent: None,
    bios: None,
    description: "Mars",
    year: "1981",
    manufacturer: "Artic",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MARS_REGIONS,
};

static MARSARF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "10041a.ma1",
        size: 0x800,
        crc32: 0x2FE47B97,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10041a.ma3",
        size: 0x800,
        crc32: 0x5C37ED57,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10041a.ma2",
        size: 0x800,
        crc32: 0x06C6BB56,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10041a.ma4",
        size: 0x800,
        crc32: 0x8E68A1A2,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10041a.ma5",
        size: 0x800,
        crc32: 0x5B7EAC43,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10041a.ma6",
        size: 0x800,
        crc32: 0x4B83A795,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10041a.ma7",
        size: 0x800,
        crc32: 0xA09F402E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MARSARF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "09041a.s1",
        size: 0x800,
        crc32: 0xFD47B688,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "09041a.s2",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "09041a.s3",
        size: 0x800,
        crc32: 0xEBF90E0B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MARSARF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "10041a.c1",
        size: 0x800,
        crc32: 0x3BD970BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10041a.c2",
        size: 0x800,
        crc32: 0xD9929B15,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MARSARF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "10041a_7603-5.bin",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MARSARF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MARSARF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MARSARF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MARSARF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MARSARF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `marsarf`.
pub static MARSARF_DESC: RomSetDesc = RomSetDesc {
    shortname: "marsarf",
    parent: Some("mars"),
    bios: None,
    description: "Mars (bootleg)",
    year: "1984",
    manufacturer: "bootleg (Arfyc)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MARSARF_REGIONS,
};

static DEVILFSH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u26.1", size: 0x800, crc32: 0xEC047D71, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "u56.2",
        size: 0x800,
        crc32: 0x0138ADE9,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u69.3",
        size: 0x800,
        crc32: 0x5DD0B3FC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u98.4",
        size: 0x800,
        crc32: 0xDED0B745,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u114.5",
        size: 0x800,
        crc32: 0x5FD40176,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u133.6",
        size: 0x800,
        crc32: 0x03538336,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u143.7",
        size: 0x800,
        crc32: 0x64676081,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u163.8",
        size: 0x800,
        crc32: 0xBC3D6770,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static DEVILFSH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "u39.9", size: 0x800, crc32: 0x09987E2E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "u51.10",
        size: 0x800,
        crc32: 0x1E2B1471,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u78.11",
        size: 0x800,
        crc32: 0x45279AAA,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static DEVILFSH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "u72.12",
        size: 0x1000,
        crc32: 0x5406508E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u101.13",
        size: 0x1000,
        crc32: 0x8C4018B6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static DEVILFSH_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DEVILFSH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DEVILFSH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DEVILFSH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: DEVILFSH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: DEVILFSH_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `devilfsh`.
pub static DEVILFSH_DESC: RomSetDesc = RomSetDesc {
    shortname: "devilfsh",
    parent: None,
    bios: None,
    description: "Devil Fish (Mars hardware)",
    year: "1982",
    manufacturer: "Artic",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DEVILFSH_REGIONS,
};

static NEWSIN7_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "newsin.1",
        size: 0x1000,
        crc32: 0xE6C23FE0,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.2",
        size: 0x1000,
        crc32: 0x3D477B5F,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.3",
        size: 0x1000,
        crc32: 0x7DFA9AF0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.4",
        size: 0x1000,
        crc32: 0xD1B0BA19,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.5",
        size: 0x1000,
        crc32: 0x06275D59,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static NEWSIN7_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "newsin.13",
        size: 0x800,
        crc32: 0xD88489A2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.12",
        size: 0x800,
        crc32: 0xB154A7AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.11",
        size: 0x800,
        crc32: 0x7ADE709B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static NEWSIN7_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "newsin.7",
        size: 0x1000,
        crc32: 0x6BC5D64F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.8",
        size: 0x1000,
        crc32: 0x0C5B895A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "newsin.9",
        size: 0x1000,
        crc32: 0x6B87ADFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
];

static NEWSIN7_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "newsin.6",
    size: 0x20,
    crc32: 0x5CF2CD8D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NEWSIN7_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEWSIN7_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEWSIN7_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: NEWSIN7_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: NEWSIN7_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `newsin7`.
pub static NEWSIN7_DESC: RomSetDesc = RomSetDesc {
    shortname: "newsin7",
    parent: None,
    bios: None,
    description: "New Sinbad 7 (set 1)",
    year: "1983",
    manufacturer: "ATW USA",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NEWSIN7_REGIONS,
};

static NEWSIN7A_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr2732-1.u26",
        size: 0x1000,
        crc32: 0x67BD4B05,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2732-2.u56",
        size: 0x1000,
        crc32: 0x93AC59DE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2732-3.u69",
        size: 0x1000,
        crc32: 0x6A778D95,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2732-4.u98",
        size: 0x1000,
        crc32: 0x7F351640,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2732-5.u114",
        size: 0x1000,
        crc32: 0x06275D59,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static NEWSIN7A_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr2716.u39",
        size: 0x800,
        crc32: 0xD88489A2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2716.u51",
        size: 0x800,
        crc32: 0xB154A7AF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2716.u78",
        size: 0x800,
        crc32: 0x7ADE709B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static NEWSIN7A_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr2732-7.db",
        size: 0x1000,
        crc32: 0x6BC5D64F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2732-6.u133",
        size: 0x1000,
        crc32: 0x0C5B895A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr2732-8.db",
        size: 0x1000,
        crc32: 0x6B87ADFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
];

static NEWSIN7A_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.u59",
    size: 0x20,
    crc32: 0x16CB5F4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static NEWSIN7A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEWSIN7A_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEWSIN7A_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: NEWSIN7A_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: NEWSIN7A_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `newsin7a`.
pub static NEWSIN7A_DESC: RomSetDesc = RomSetDesc {
    shortname: "newsin7a",
    parent: Some("newsin7"),
    bios: None,
    description: "New Sinbad 7 (set 2)",
    year: "1982",
    manufacturer: "ATW USA",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NEWSIN7A_REGIONS,
};

static MRKOUGAR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2732-7.bin",
        size: 0x1000,
        crc32: 0xFD060FFB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732-6.bin",
        size: 0x1000,
        crc32: 0x9E05D868,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732-5.bin",
        size: 0x1000,
        crc32: 0xCBC7C536,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MRKOUGAR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atw-6w-2.bin",
        size: 0x1000,
        crc32: 0xAF42A371,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6y-3.bin",
        size: 0x1000,
        crc32: 0x862B8902,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6z-4.bin",
        size: 0x1000,
        crc32: 0xA0396CC8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MRKOUGAR_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "2732-1.bin",
    size: 0x1000,
    crc32: 0x60EF1D43,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MRKOUGAR_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MRKOUGAR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGAR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGAR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MRKOUGAR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MRKOUGAR_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mrkougar`.
pub static MRKOUGAR_DESC: RomSetDesc = RomSetDesc {
    shortname: "mrkougar",
    parent: None,
    bios: None,
    description: "Mr. Kougar",
    year: "1984",
    manufacturer: "ATW",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MRKOUGAR_REGIONS,
};

static MRKOUGAR2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atw-7l-7.bin",
        size: 0x1000,
        crc32: 0x7B34B198,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-7k-6.bin",
        size: 0x1000,
        crc32: 0xFBCA23C7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-7h-5.bin",
        size: 0x1000,
        crc32: 0x05B257A2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MRKOUGAR2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atw-6w-2.bin",
        size: 0x1000,
        crc32: 0xAF42A371,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6y-3.bin",
        size: 0x1000,
        crc32: 0x862B8902,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6z-4.bin",
        size: 0x1000,
        crc32: 0xA0396CC8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MRKOUGAR2_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atw-1h-1.bin",
    size: 0x1000,
    crc32: 0x38FDFB63,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MRKOUGAR2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atw-prom.bin",
    size: 0x20,
    crc32: 0xC65DB188,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MRKOUGAR2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGAR2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGAR2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MRKOUGAR2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MRKOUGAR2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mrkougar2`.
pub static MRKOUGAR2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mrkougar2",
    parent: Some("mrkougar"),
    bios: None,
    description: "Mr. Kougar (earlier)",
    year: "1983",
    manufacturer: "ATW",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MRKOUGAR2_REGIONS,
};

static MRKOUGB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p01.bin",
        size: 0x800,
        crc32: 0xDEA0CDE1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p02.bin",
        size: 0x800,
        crc32: 0xC8017751,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p03.bin",
        size: 0x800,
        crc32: 0xB8921984,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p04.bin",
        size: 0x800,
        crc32: 0xB3C9754C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p05.bin",
        size: 0x800,
        crc32: 0x8D94ADBC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p06.bin",
        size: 0x800,
        crc32: 0xACC921FF,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static MRKOUGB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atw-6w-2.bin",
        size: 0x1000,
        crc32: 0xAF42A371,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6y-3.bin",
        size: 0x1000,
        crc32: 0x862B8902,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6z-4.bin",
        size: 0x1000,
        crc32: 0xA0396CC8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MRKOUGB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g07.bin",
        size: 0x800,
        crc32: 0x0ECFD116,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g08.bin",
        size: 0x800,
        crc32: 0x00BFA3C6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MRKOUGB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atw-prom.bin",
    size: 0x20,
    crc32: 0xC65DB188,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MRKOUGB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MRKOUGB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MRKOUGB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mrkougb`.
pub static MRKOUGB_DESC: RomSetDesc = RomSetDesc {
    shortname: "mrkougb",
    parent: Some("mrkougar"),
    bios: None,
    description: "Mr. Kougar (German bootleg)",
    year: "1984",
    manufacturer: "bootleg (Gross)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MRKOUGB_REGIONS,
};

static MRKOUGB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mrk1.bin",
        size: 0x800,
        crc32: 0xFC93ACB9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p02.bin",
        size: 0x800,
        crc32: 0xC8017751,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p03.bin",
        size: 0x800,
        crc32: 0xB8921984,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p04.bin",
        size: 0x800,
        crc32: 0xB3C9754C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p05.bin",
        size: 0x800,
        crc32: 0x8D94ADBC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p06.bin",
        size: 0x800,
        crc32: 0xACC921FF,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static MRKOUGB2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "atw-6w-2.bin",
        size: 0x1000,
        crc32: 0xAF42A371,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6y-3.bin",
        size: 0x1000,
        crc32: 0x862B8902,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "atw-6z-4.bin",
        size: 0x1000,
        crc32: 0xA0396CC8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MRKOUGB2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "g07.bin",
        size: 0x800,
        crc32: 0x0ECFD116,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "g08.bin",
        size: 0x800,
        crc32: 0x00BFA3C6,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MRKOUGB2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "atw-prom.bin",
    size: 0x20,
    crc32: 0xC65DB188,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MRKOUGB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MRKOUGB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MRKOUGB2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MRKOUGB2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mrkougb2`.
pub static MRKOUGB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mrkougb2",
    parent: Some("mrkougar"),
    bios: None,
    description: "Mr. Kougar (bootleg)",
    year: "1983",
    manufacturer: "bootleg",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MRKOUGB2_REGIONS,
};

static TROOPY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic2cb.bin",
        size: 0x1000,
        crc32: 0xA1798961,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic2eb.bin",
        size: 0x1000,
        crc32: 0x7F3572F9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic2fb.bin",
        size: 0x1000,
        crc32: 0x42E666FD,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TROOPY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic5c.bin",
        size: 0x1000,
        crc32: 0xAF42A371,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic5d.bin",
        size: 0x1000,
        crc32: 0x862B8902,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic5e.bin",
        size: 0x1000,
        crc32: 0xA0396CC8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static TROOPY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ic5h_neu.bin",
        size: 0x800,
        crc32: 0x0F4A2394,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ic5f_neu.bin",
        size: 0x800,
        crc32: 0xCBBFEFC2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TROOPY_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TROOPY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TROOPY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TROOPY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TROOPY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TROOPY_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `troopy`.
pub static TROOPY_DESC: RomSetDesc = RomSetDesc {
    shortname: "troopy",
    parent: Some("mrkougar"),
    bios: None,
    description: "Troopy (bootleg of Mr. Kougar)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TROOPY_REGIONS,
};

static HOTSHOCK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "0d.l10",
        size: 0x1000,
        crc32: 0x3E8AEAEB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1d.l9",
        size: 0x1000,
        crc32: 0x0EAB3246,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2d.l8",
        size: 0x1000,
        crc32: 0xE646BDE3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3d.l7",
        size: 0x1000,
        crc32: 0x5BDE9312,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static HOTSHOCK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6d.b3", size: 0x1000, crc32: 0xC5E02651, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7d.b4",
        size: 0x1000,
        crc32: 0x49DC113D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HOTSHOCK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4d.h3", size: 0x1000, crc32: 0x751C850E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5d.h5",
        size: 0x1000,
        crc32: 0xFC74282E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HOTSHOCK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "18s030.1k",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HOTSHOCK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HOTSHOCK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HOTSHOCK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HOTSHOCK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HOTSHOCK_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hotshock`.
pub static HOTSHOCK_DESC: RomSetDesc = RomSetDesc {
    shortname: "hotshock",
    parent: None,
    bios: None,
    description: "Hot Shocker",
    year: "1982",
    manufacturer: "E.G. Felaco (Domino license)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HOTSHOCK_REGIONS,
};

static HOTSHOCKB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hotshock.l10",
        size: 0x1000,
        crc32: 0x401078F7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hotshock.l9",
        size: 0x1000,
        crc32: 0xAF76C237,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hotshock.l8",
        size: 0x1000,
        crc32: 0x30486031,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hotshock.l7",
        size: 0x1000,
        crc32: 0x5BDE9312,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static HOTSHOCKB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hotshock.b3",
        size: 0x1000,
        crc32: 0x0092F0E2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hotshock.b4",
        size: 0x1000,
        crc32: 0xC2135A44,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HOTSHOCKB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hotshock.h4",
        size: 0x1000,
        crc32: 0x60BDAEA9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hotshock.h5",
        size: 0x1000,
        crc32: 0x4EF17453,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HOTSHOCKB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HOTSHOCKB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HOTSHOCKB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HOTSHOCKB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HOTSHOCKB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HOTSHOCKB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hotshockb`.
pub static HOTSHOCKB_DESC: RomSetDesc = RomSetDesc {
    shortname: "hotshockb",
    parent: Some("hotshock"),
    bios: None,
    description: "Hot Shocker (early revision?)",
    year: "1982",
    manufacturer: "E.G. Felaco",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HOTSHOCKB_REGIONS,
};

static CONQUER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "conquer3.l10",
        size: 0x1000,
        crc32: 0xA33A824F,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "conquer2.l9",
        size: 0x1000,
        crc32: 0x3FFA8285,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "conquer1.l8",
        size: 0x1000,
        crc32: 0x9DED2DFF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static CONQUER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "conquer6.b3",
        size: 0x1000,
        crc32: 0xD363B2EA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "conquer7.b4",
        size: 0x1000,
        crc32: 0xE6A63D71,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CONQUER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "conquer4.h3",
        size: 0x1000,
        crc32: 0xAC533893,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "conquer5.h5",
        size: 0x1000,
        crc32: 0xD884FD49,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CONQUER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CONQUER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CONQUER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CONQUER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CONQUER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CONQUER_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `conquer`.
pub static CONQUER_DESC: RomSetDesc = RomSetDesc {
    shortname: "conquer",
    parent: None,
    bios: None,
    description: "Conqueror",
    year: "198?",
    manufacturer: "<unknown>",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CONQUER_REGIONS,
};

static HUNCHBKS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2c_hb01.bin",
        size: 0x800,
        crc32: 0x8BEBD834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e_hb02.bin",
        size: 0x800,
        crc32: 0x07DE4229,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f_hb03.bin",
        size: 0x800,
        crc32: 0xB75A0DFC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h_hb04.bin",
        size: 0x800,
        crc32: 0xF3206264,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j_hb05.bin",
        size: 0x800,
        crc32: 0x1BB78728,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l_hb06.bin",
        size: 0x800,
        crc32: 0xF25ED680,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2m_hb07.bin",
        size: 0x800,
        crc32: 0xC72E0E17,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2p_hb08.bin",
        size: 0x800,
        crc32: 0x412087B0,
        offset: 0x6800,
        flags: RomFlags::NONE,
    },
];

static HUNCHBKS_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11d_snd.bin",
    size: 0x800,
    crc32: 0x88226086,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUNCHBKS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5f_hb09.bin",
        size: 0x800,
        crc32: 0xDB489C3D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5h_hb10.bin",
        size: 0x800,
        crc32: 0x3977650E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUNCHBKS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6e_prom.bin",
    size: 0x20,
    crc32: 0x01004D3F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUNCHBKS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: HUNCHBKS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUNCHBKS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUNCHBKS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUNCHBKS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hunchbks`.
pub static HUNCHBKS_DESC: RomSetDesc = RomSetDesc {
    shortname: "hunchbks",
    parent: Some("hunchbak"),
    bios: None,
    description: "Hunchback (Scramble hardware)",
    year: "1983",
    manufacturer: "Century Electronics",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUNCHBKS_REGIONS,
};

static HUNCHBKS2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hb01.bin",
        size: 0x800,
        crc32: 0xFEC3466A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e_hb02.bin",
        size: 0x800,
        crc32: 0x07DE4229,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f_hb03.bin",
        size: 0x800,
        crc32: 0xB75A0DFC,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hb04.bin",
        size: 0x800,
        crc32: 0x731E349B,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j_hb05.bin",
        size: 0x800,
        crc32: 0x1BB78728,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l_hb06.bin",
        size: 0x800,
        crc32: 0xF25ED680,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2m_hb07.bin",
        size: 0x800,
        crc32: 0xC72E0E17,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2p_hb08.bin",
        size: 0x800,
        crc32: 0x412087B0,
        offset: 0x6800,
        flags: RomFlags::NONE,
    },
];

static HUNCHBKS2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "11d_snd.bin",
    size: 0x800,
    crc32: 0x88226086,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUNCHBKS2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5f_hb09.bin",
        size: 0x800,
        crc32: 0xDB489C3D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5h_hb10.bin",
        size: 0x800,
        crc32: 0x3977650E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUNCHBKS2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6e_prom.bin",
    size: 0x20,
    crc32: 0x01004D3F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUNCHBKS2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: HUNCHBKS2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUNCHBKS2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUNCHBKS2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUNCHBKS2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hunchbks2`.
pub static HUNCHBKS2_DESC: RomSetDesc = RomSetDesc {
    shortname: "hunchbks2",
    parent: Some("hunchbks"),
    bios: None,
    description: "Hunchback (Scramble hardware, bootleg)",
    year: "1983",
    manufacturer: "bootleg (Sig)",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUNCHBKS2_REGIONS,
};

static HNCHOLMS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hncholym.2d",
        size: 0x800,
        crc32: 0xFB453F9C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.2e",
        size: 0x800,
        crc32: 0xB1429420,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.2f",
        size: 0x800,
        crc32: 0xAFC98E28,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.2h",
        size: 0x800,
        crc32: 0x6785BF17,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.2j",
        size: 0x800,
        crc32: 0x0E1E4133,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.2l",
        size: 0x800,
        crc32: 0x6E982609,
        offset: 0x4800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.2m",
        size: 0x800,
        crc32: 0xB9141914,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.2p",
        size: 0x800,
        crc32: 0xCA37B55B,
        offset: 0x6800,
        flags: RomFlags::NONE,
    },
];

static HNCHOLMS_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hncholym.5c",
    size: 0x800,
    crc32: 0xE7758775,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HNCHOLMS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hncholym.5f",
        size: 0x1000,
        crc32: 0x75AD3542,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hncholym.5h",
        size: 0x1000,
        crc32: 0x6FEC9DD3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HNCHOLMS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HNCHOLMS_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s147.1a",
    size: 0x200,
    crc32: 0xD461A48B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HNCHOLMS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: HNCHOLMS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HNCHOLMS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HNCHOLMS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HNCHOLMS_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: HNCHOLMS_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `hncholms`.
pub static HNCHOLMS_DESC: RomSetDesc = RomSetDesc {
    shortname: "hncholms",
    parent: Some("huncholy"),
    bios: None,
    description: "Hunchback Olympic (Scramble hardware)",
    year: "1984",
    manufacturer: "Seatongrove UK, Ltd.",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HNCHOLMS_REGIONS,
};

static CAVELON_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2.bin", size: 0x2000, crc32: 0xA3B353AC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "1.bin",
        size: 0x2000,
        crc32: 0x3F62EFD6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1.bin",
        size: 0x2000,
        crc32: 0x3F62EFD6,
        offset: 0x12000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.bin",
        size: 0x2000,
        crc32: 0x39D74E4E,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static CAVELON_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "1c_snd.bin",
    size: 0x800,
    crc32: 0xF58DCF55,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CAVELON_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "h.bin", size: 0x1000, crc32: 0xD44FCD6F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "k.bin",
        size: 0x1000,
        crc32: 0x59BC7F9E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static CAVELON_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "cavelon.clr",
    size: 0x20,
    crc32: 0xD133356B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static CAVELON_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x14000,
        fill_byte: 0x00,
        entries: CAVELON_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CAVELON_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CAVELON_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: CAVELON_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `cavelon`.
pub static CAVELON_DESC: RomSetDesc = RomSetDesc {
    shortname: "cavelon",
    parent: None,
    bios: None,
    description: "Cavelon",
    year: "1983",
    manufacturer: "Jetsoft",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CAVELON_REGIONS,
};

static AD2083_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ad0.10o",
        size: 0x2000,
        crc32: 0x4D34325A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad1.9o",
        size: 0x2000,
        crc32: 0x0F37134B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad2.8o",
        size: 0x2000,
        crc32: 0xBCFA655F,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad3.7o",
        size: 0x2000,
        crc32: 0x60655225,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static AD2083_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ad1s.3d",
        size: 0x2000,
        crc32: 0x80F39B0F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad2s.4d",
        size: 0x1000,
        crc32: 0x5177FE2B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static AD2083_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ad4.5k",
        size: 0x2000,
        crc32: 0x388CDD21,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad5.3k",
        size: 0x2000,
        crc32: 0xF53F3449,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static AD2083_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ad1v.9a",
        size: 0x1000,
        crc32: 0x4CB93FFF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ad2v.10a",
        size: 0x1000,
        crc32: 0x4B530EA7,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static AD2083_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom-am27s19dc.1m",
    size: 0x20,
    crc32: 0x2759AEBD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static AD2083_REG_5_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom-sn74s188.8a",
    size: 0x20,
    crc32: 0xC58A4F6A,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static AD2083_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AD2083_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: AD2083_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: AD2083_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "tmsprom",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: AD2083_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AD2083_REG_4_ENTRIES,
    },
    RomRegionDesc {
        name: "5110ctrl",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: AD2083_REG_5_ENTRIES,
    },
];

/// ROM set descriptor for `ad2083`.
pub static AD2083_DESC: RomSetDesc = RomSetDesc {
    shortname: "ad2083",
    parent: None,
    bios: None,
    description: "A. D. 2083",
    year: "1983",
    manufacturer: "Midcoin",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: AD2083_REGIONS,
};

static HAREM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "harem_prom0.ic85",
        size: 0x2000,
        crc32: 0x4521B753,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "harem_prom1.ic87",
        size: 0x2000,
        crc32: 0x3CC5D1E8,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static HAREM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "harem_sound1.ic12",
        size: 0x2000,
        crc32: 0xB54799DD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "harem_sound2.ic13",
        size: 0x1000,
        crc32: 0x2D5573A4,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HAREM_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "harem_h1+h2.ic25",
    size: 0x2000,
    crc32: 0x279F923A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HAREM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "harem_mask1.ic37",
        size: 0x2000,
        crc32: 0xCB0324FB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "harem_mask0.ic36",
        size: 0x2000,
        crc32: 0x64B3C6D6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HAREM_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "74s288.ic46",
    size: 0x20,
    crc32: 0xC9A2BF73,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HAREM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HAREM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HAREM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "digitalker",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HAREM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: HAREM_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HAREM_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `harem`.
pub static HAREM_DESC: RomSetDesc = RomSetDesc {
    shortname: "harem",
    parent: None,
    bios: None,
    description: "Harem",
    year: "1983",
    manufacturer: "I.G.R.",
    driver_id: "scramble_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HAREM_REGIONS,
};

static STRATGYX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2c_1.bin",
        size: 0x1000,
        crc32: 0xEEC01237,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e_2.bin",
        size: 0x1000,
        crc32: 0x926CB2D5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f_3.bin",
        size: 0x1000,
        crc32: 0x849E2504,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h_4.bin",
        size: 0x1000,
        crc32: 0x8A64069B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j_5.bin",
        size: 0x1000,
        crc32: 0x78B9B898,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l_6.bin",
        size: 0x1000,
        crc32: 0x20BAE414,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static STRATGYX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "s1.bin",
        size: 0x1000,
        crc32: 0x713A5DB8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2.bin",
        size: 0x1000,
        crc32: 0x46079411,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static STRATGYX_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5f_c2.bin",
        size: 0x800,
        crc32: 0x7121B679,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5h_c1.bin",
        size: 0x800,
        crc32: 0xD105AD91,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static STRATGYX_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "strategy.6e",
    size: 0x20,
    crc32: 0x51A629E1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STRATGYX_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "strategy.10k",
    size: 0x20,
    crc32: 0xD95C0318,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STRATGYX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRATGYX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRATGYX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STRATGYX_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STRATGYX_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STRATGYX_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `stratgyx`.
pub static STRATGYX_DESC: RomSetDesc = RomSetDesc {
    shortname: "stratgyx",
    parent: None,
    bios: None,
    description: "Strategy X",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STRATGYX_REGIONS,
};

static STRATGYS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2c.cpu",
        size: 0x1000,
        crc32: 0xF2AAAF2B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2e.cpu",
        size: 0x1000,
        crc32: 0x5873FDC8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f.cpu",
        size: 0x1000,
        crc32: 0x532D604F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h.cpu",
        size: 0x1000,
        crc32: 0x82B1D95E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j.cpu",
        size: 0x1000,
        crc32: 0x66E84CDE,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l.cpu",
        size: 0x1000,
        crc32: 0x62B032D0,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static STRATGYS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "s1.bin",
        size: 0x1000,
        crc32: 0x713A5DB8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2.bin",
        size: 0x1000,
        crc32: 0x46079411,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static STRATGYS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f.cpu", size: 0x800, crc32: 0xF4AA5DDD, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0x548E4635,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static STRATGYS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "strategy.6e",
    size: 0x20,
    crc32: 0x51A629E1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STRATGYS_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "strategy.10k",
    size: 0x20,
    crc32: 0xD95C0318,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STRATGYS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRATGYS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRATGYS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STRATGYS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STRATGYS_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STRATGYS_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `stratgys`.
pub static STRATGYS_DESC: RomSetDesc = RomSetDesc {
    shortname: "stratgys",
    parent: Some("stratgyx"),
    bios: None,
    description: "Strategy X (Stern Electronics)",
    year: "1981",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STRATGYS_REGIONS,
};

static STRONGX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "strongx.2d",
        size: 0x1000,
        crc32: 0xC2F7268C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "strongx.2e",
        size: 0x1000,
        crc32: 0x91059422,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f_3.bin",
        size: 0x1000,
        crc32: 0x849E2504,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2h_4.bin",
        size: 0x1000,
        crc32: 0x8A64069B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j_5.bin",
        size: 0x1000,
        crc32: 0x78B9B898,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2l_6.bin",
        size: 0x1000,
        crc32: 0x20BAE414,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static STRONGX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "s1.bin",
        size: 0x1000,
        crc32: 0x713A5DB8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s2.bin",
        size: 0x1000,
        crc32: 0x46079411,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static STRONGX_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5f_c2.bin",
        size: 0x800,
        crc32: 0x7121B679,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5h_c1.bin",
        size: 0x800,
        crc32: 0xD105AD91,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static STRONGX_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "strategy.6e",
    size: 0x20,
    crc32: 0x51A629E1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STRONGX_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "strategy.10k",
    size: 0x20,
    crc32: 0xD95C0318,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STRONGX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRONGX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRONGX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STRONGX_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STRONGX_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STRONGX_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `strongx`.
pub static STRONGX_DESC: RomSetDesc = RomSetDesc {
    shortname: "strongx",
    parent: Some("stratgyx"),
    bios: None,
    description: "Strong X",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STRONGX_REGIONS,
};

static DARKPLNT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "drkplt2c.dat",
        size: 0x1000,
        crc32: 0x5A0CA559,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt2e.dat",
        size: 0x1000,
        crc32: 0x52E2117D,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt2g.dat",
        size: 0x1000,
        crc32: 0x4093219C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt2j.dat",
        size: 0x1000,
        crc32: 0xB974C78D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt2k.dat",
        size: 0x1000,
        crc32: 0x71A37385,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt2l.dat",
        size: 0x1000,
        crc32: 0x5AD25154,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt2m.dat",
        size: 0x1000,
        crc32: 0x8D2F0122,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt2p.dat",
        size: 0x1000,
        crc32: 0x2D66253B,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
];

static DARKPLNT_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "5c.snd",
    size: 0x1000,
    crc32: 0x672B9454,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DARKPLNT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "drkplt5f.dat",
        size: 0x800,
        crc32: 0x2AF0EE66,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "drkplt5h.dat",
        size: 0x800,
        crc32: 0x66EF3225,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static DARKPLNT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6e.cpu",
    size: 0x20,
    crc32: 0x86B6E124,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static DARKPLNT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DARKPLNT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DARKPLNT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: DARKPLNT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: DARKPLNT_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `darkplnt`.
pub static DARKPLNT_DESC: RomSetDesc = RomSetDesc {
    shortname: "darkplnt",
    parent: None,
    bios: None,
    description: "Dark Planet",
    year: "1982",
    manufacturer: "Stern Electronics",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate180,
    },
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: DARKPLNT_REGIONS,
};

static TAZMANI2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2ck.cpu",
        size: 0x1000,
        crc32: 0xBF0492BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2ek.cpu",
        size: 0x1000,
        crc32: 0x6636C4D0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2fk.cpu",
        size: 0x1000,
        crc32: 0xCE59A57B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2hk.cpu",
        size: 0x1000,
        crc32: 0x8BDA3380,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2jk.cpu",
        size: 0x1000,
        crc32: 0xA4095E35,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2kk.cpu",
        size: 0x1000,
        crc32: 0xF308CA36,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static TAZMANI2_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rom0.snd",
    size: 0x800,
    crc32: 0xB8D741F1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANI2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f.cpu", size: 0x800, crc32: 0x2C5B612B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0x3F5FF3AC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TAZMANI2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colr6f.cpu",
    size: 0x20,
    crc32: 0xFCE333C7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANI2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANI2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANI2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TAZMANI2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TAZMANI2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `tazmani2`.
pub static TAZMANI2_DESC: RomSetDesc = RomSetDesc {
    shortname: "tazmani2",
    parent: Some("tazmania"),
    bios: None,
    description: "Tazz-Mania (set 2, alt hardware)",
    year: "1982",
    manufacturer: "Stern Electronics",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TAZMANI2_REGIONS,
};

static TAZMANI3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2ck.cpu",
        size: 0x1000,
        crc32: 0xE8B6F9C3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2ek.cpu",
        size: 0x1000,
        crc32: 0xC2F92FC0,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2fk.cpu",
        size: 0x1000,
        crc32: 0x4362182F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2hk.cpu",
        size: 0x1000,
        crc32: 0x3D9925AB,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2jk.cpu",
        size: 0x1000,
        crc32: 0x207C0A63,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2kk.cpu",
        size: 0x1000,
        crc32: 0xC6253504,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static TAZMANI3_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rom0.snd",
    size: 0x800,
    crc32: 0xB8D741F1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANI3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f.cpu", size: 0x800, crc32: 0x2C5B612B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0xE726B559,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TAZMANI3_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "colr6f.cpu",
    size: 0x20,
    crc32: 0x6A0C7D87,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANI3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANI3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANI3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TAZMANI3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TAZMANI3_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `tazmani3`.
pub static TAZMANI3_DESC: RomSetDesc = RomSetDesc {
    shortname: "tazmani3",
    parent: Some("tazmania"),
    bios: None,
    description: "Tazz-Mania (Arfyc / Rodmar bootleg)",
    year: "1982",
    manufacturer: "bootleg (Arfyc / Rodmar)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TAZMANI3_REGIONS,
};

static TAZMANIET_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "13200.bin",
        size: 0x1000,
        crc32: 0xCEA9DF87,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13201.bin",
        size: 0x1000,
        crc32: 0x21CFE0B3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13202.bin",
        size: 0x1000,
        crc32: 0xD204732E,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13203.bin",
        size: 0x1000,
        crc32: 0x5D0651BD,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13204.bin",
        size: 0x1000,
        crc32: 0x9082AC06,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13205.bin",
        size: 0x1000,
        crc32: 0x9C2A08A2,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static TAZMANIET_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "13208.bin",
    size: 0x800,
    crc32: 0xB8D741F1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANIET_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "13206.bin",
        size: 0x800,
        crc32: 0x2C5B612B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13207.bin",
        size: 0x800,
        crc32: 0x3F5FF3AC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static TAZMANIET_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.bin",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static TAZMANIET_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "13209.prom",
        size: 0x100,
        crc32: 0xDA1708C9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13210.prom",
        size: 0x100,
        crc32: 0xE54D042A,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static TAZMANIET_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANIET_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: TAZMANIET_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: TAZMANIET_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: TAZMANIET_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "unused_proms",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: TAZMANIET_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `tazmaniet`.
pub static TAZMANIET_DESC: RomSetDesc = RomSetDesc {
    shortname: "tazmaniet",
    parent: Some("tazmania"),
    bios: None,
    description: "Tazz-Mania - El Trompa (U.R.V. BBCPE bootleg)",
    year: "1982",
    manufacturer: "bootleg (U.R.V. BBCPE)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TAZMANIET_REGIONS,
};

static RESCUE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15acpu.bin",
        size: 0x1000,
        crc32: 0xD7E654BA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15bcpu.bin",
        size: 0x1000,
        crc32: 0xA93EA158,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15ccpu.bin",
        size: 0x1000,
        crc32: 0x058CD3D0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15dcpu.bin",
        size: 0x1000,
        crc32: 0xD6505742,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15ecpu.bin",
        size: 0x1000,
        crc32: 0x604DF3A4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static RESCUE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15csnd.bin",
        size: 0x800,
        crc32: 0x8B24BF17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15dsnd.bin",
        size: 0x800,
        crc32: 0xD96E4FB3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static RESCUE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15fcpu.bin",
        size: 0x800,
        crc32: 0x4489D20C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15hcpu.bin",
        size: 0x800,
        crc32: 0x5512C547,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static RESCUE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rescue.clr",
    size: 0x20,
    crc32: 0x40C6BCBD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static RESCUE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RESCUE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RESCUE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: RESCUE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: RESCUE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `rescue`.
pub static RESCUE_DESC: RomSetDesc = RomSetDesc {
    shortname: "rescue",
    parent: None,
    bios: None,
    description: "Rescue",
    year: "1982",
    manufacturer: "Stern Electronics",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RESCUE_REGIONS,
};

static RESCUEB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.2c", size: 0x1000, crc32: 0xD3661258, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p2.2e",
        size: 0x1000,
        crc32: 0x47464506,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.2f",
        size: 0x1000,
        crc32: 0x7DC03EC3,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.2h",
        size: 0x1000,
        crc32: 0xA11EAF78,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15ecpu.bin",
        size: 0x1000,
        crc32: 0x604DF3A4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static RESCUEB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15csnd.bin",
        size: 0x800,
        crc32: 0x8B24BF17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15dsnd.bin",
        size: 0x800,
        crc32: 0xD96E4FB3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static RESCUEB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15fcpu.bin",
        size: 0x800,
        crc32: 0x4489D20C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15hcpu.bin",
        size: 0x800,
        crc32: 0x5512C547,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static RESCUEB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rescue.clr",
    size: 0x20,
    crc32: 0x40C6BCBD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static RESCUEB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RESCUEB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RESCUEB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: RESCUEB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: RESCUEB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `rescueb`.
pub static RESCUEB_DESC: RomSetDesc = RomSetDesc {
    shortname: "rescueb",
    parent: Some("rescue"),
    bios: None,
    description: "Tuono Blu (bootleg of Rescue)",
    year: "1982",
    manufacturer: "bootleg (Videl Games)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RESCUEB_REGIONS,
};

static APONOW_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "aponow01.rom",
        size: 0x1000,
        crc32: 0x33011579,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aponow02.rom",
        size: 0x1000,
        crc32: 0xD477573E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "aponow03.rom",
        size: 0x1000,
        crc32: 0x46C41898,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15dcpu.bin",
        size: 0x1000,
        crc32: 0xD6505742,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15ecpu.bin",
        size: 0x1000,
        crc32: 0x604DF3A4,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static APONOW_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15csnd.bin",
        size: 0x800,
        crc32: 0x8B24BF17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15dsnd.bin",
        size: 0x800,
        crc32: 0xD96E4FB3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static APONOW_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15fcpu.bin",
        size: 0x800,
        crc32: 0x4489D20C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15hcpu.bin",
        size: 0x800,
        crc32: 0x5512C547,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static APONOW_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "rescue.clr",
    size: 0x20,
    crc32: 0x40C6BCBD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static APONOW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: APONOW_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: APONOW_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: APONOW_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: APONOW_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `aponow`.
pub static APONOW_DESC: RomSetDesc = RomSetDesc {
    shortname: "aponow",
    parent: Some("rescue"),
    bios: None,
    description: "Apocaljpse Now (bootleg of Rescue)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: APONOW_REGIONS,
};

static RESCUEFE_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sub-3.bin",
    size: 0x800,
    crc32: 0x6FBEB239,
    offset: 0xa000,
    flags: RomFlags::NONE,
}];

static RESCUEFE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "rb15csnd.2l",
        size: 0x800,
        crc32: 0x8B24BF17,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rb15dsnd.2m",
        size: 0x800,
        crc32: 0xD96E4FB3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static RESCUEFE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "gfx.5f", size: 0x800, crc32: 0x60F49E88, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "gfx.5h",
        size: 0x800,
        crc32: 0x9486E09E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static RESCUEFE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x40C6BCBD,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static RESCUEFE_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sub-1.bin",
        size: 0x2000,
        crc32: 0x7A6E813E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sub-2.bin",
        size: 0x2000,
        crc32: 0x28FCEC83,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static RESCUEFE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: RESCUEFE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: RESCUEFE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: RESCUEFE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: RESCUEFE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: RESCUEFE_REG_4_ENTRIES,
    },
];

static RESCUEFE_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0x600,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x600,
        dst_region: "maincpu",
        dst_offset: 0x4400,
        len: 0x1a00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x5e00,
        len: 0xe00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2e00,
        dst_region: "maincpu",
        dst_offset: 0x8200,
        len: 0x1200,
    },
];

/// ROM set descriptor for `rescuefe`.
pub static RESCUEFE_DESC: RomSetDesc = RomSetDesc {
    shortname: "rescuefe",
    parent: Some("rescue"),
    bios: None,
    description: "Rescue (Free Enterprise Games, bootleg)",
    year: "1982",
    manufacturer: "bootleg (Free Enterprise Games)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: RESCUEFE_REGIONS,
};

static MINEFLD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ma22c", size: 0x1000, crc32: 0x1367A035, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ma22e",
        size: 0x1000,
        crc32: 0x68946D21,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ma22f",
        size: 0x1000,
        crc32: 0x7663AEE5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ma22h",
        size: 0x1000,
        crc32: 0x9787475D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ma22j",
        size: 0x1000,
        crc32: 0x2CECEB54,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ma22l",
        size: 0x1000,
        crc32: 0x85138FC9,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
];

static MINEFLD_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ma15c", size: 0x800, crc32: 0x8BEF736B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ma15d",
        size: 0x800,
        crc32: 0xF67B3F97,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MINEFLD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ma15f", size: 0x800, crc32: 0x9F703006, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ma15h",
        size: 0x800,
        crc32: 0xED0DCCB1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MINEFLD_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "minefld.clr",
    size: 0x20,
    crc32: 0x1877368E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MINEFLD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MINEFLD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MINEFLD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MINEFLD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MINEFLD_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `minefld`.
pub static MINEFLD_DESC: RomSetDesc = RomSetDesc {
    shortname: "minefld",
    parent: None,
    bios: None,
    description: "Minefield",
    year: "1983",
    manufacturer: "Stern Electronics",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MINEFLD_REGIONS,
};

static MINEFLDFE_REG_0_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sub-3.bin",
    size: 0x800,
    crc32: 0x98C05D8D,
    offset: 0x8a00,
    flags: RomFlags::NONE,
}];

static MINEFLDFE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "snd.2l", size: 0x800, crc32: 0x8BEF736B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "snd.2m",
        size: 0x800,
        crc32: 0xF67B3F97,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MINEFLDFE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "gfx.5f", size: 0x800, crc32: 0x8B5E187A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "gfx.5h",
        size: 0x800,
        crc32: 0x4B7E1FBC,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static MINEFLDFE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123.6e",
    size: 0x20,
    crc32: 0x1877368E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MINEFLDFE_REG_4_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sub-1.bin",
        size: 0x2000,
        crc32: 0x0511DF9F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sub-2.bin",
        size: 0x2000,
        crc32: 0x00205E04,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static MINEFLDFE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MINEFLDFE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: MINEFLDFE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: MINEFLDFE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MINEFLDFE_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "maincpu_raw",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MINEFLDFE_REG_4_ENTRIES,
    },
];

static MINEFLDFE_PATCHES: &[RomPatchOp] = &[
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x0,
        dst_region: "maincpu",
        dst_offset: 0x0,
        len: 0xc00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0xc00,
        dst_region: "maincpu",
        dst_offset: 0x2200,
        len: 0x1400,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2000,
        dst_region: "maincpu",
        dst_offset: 0x3600,
        len: 0xa00,
    },
    RomPatchOp::Copy {
        src_region: "maincpu_raw",
        src_offset: 0x2a00,
        dst_region: "maincpu",
        dst_offset: 0x5800,
        len: 0x1600,
    },
];

/// ROM set descriptor for `minefldfe`.
pub static MINEFLDFE_DESC: RomSetDesc = RomSetDesc {
    shortname: "minefldfe",
    parent: Some("minefld"),
    bios: None,
    description: "Minefield (The Logicshop, bootleg)",
    year: "1983",
    manufacturer: "bootleg (The Logicshop)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MINEFLDFE_REGIONS,
};

static HUSTLER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.1",
        size: 0x1000,
        crc32: 0x94479A3E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.2",
        size: 0x1000,
        crc32: 0x3CC67BCC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.3",
        size: 0x1000,
        crc32: 0x9422226A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HUSTLER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.6",
        size: 0x800,
        crc32: 0x7A946544,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.7",
        size: 0x800,
        crc32: 0x3DB57351,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.5f",
        size: 0x800,
        crc32: 0x0BDFAD0E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.5h",
        size: 0x800,
        crc32: 0x8E062177,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hustler.clr",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLER_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hustler`.
pub static HUSTLER_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustler",
    parent: None,
    bios: None,
    description: "Video Hustler",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLER_REGIONS,
};

static HUSTLERD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vh1.ic5",
        size: 0x1000,
        crc32: 0x7CB6A940,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vh2.ic6",
        size: 0x1000,
        crc32: 0x4CA45239,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vh3.ic7",
        size: 0x1000,
        crc32: 0x4C752453,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HUSTLERD_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ho1.ic32",
        size: 0x800,
        crc32: 0x7A946544,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ho2.ic33",
        size: 0x800,
        crc32: 0x3DB57351,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "hc2", size: 0x800, crc32: 0x0BDFAD0E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "hc1", size: 0x800, crc32: 0x8E062177, offset: 0x800, flags: RomFlags::NONE },
];

static HUSTLERD_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hustler.clr",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLERD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLERD_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hustlerd`.
pub static HUSTLERD_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustlerd",
    parent: Some("hustler"),
    bios: None,
    description: "Video Hustler (Dynamo Games)",
    year: "1981",
    manufacturer: "Konami (Dynamo Games license)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLERD_REGIONS,
};

static BILLIARD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "a", size: 0x1000, crc32: 0xB7EB50C0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "b", size: 0x1000, crc32: 0x988FE1C5, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "c", size: 0x1000, crc32: 0x7B8DE793, offset: 0x2000, flags: RomFlags::NONE },
];

static BILLIARD_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.6",
        size: 0x800,
        crc32: 0x7A946544,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.7",
        size: 0x800,
        crc32: 0x3DB57351,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static BILLIARD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.5f",
        size: 0x800,
        crc32: 0x0BDFAD0E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.5h",
        size: 0x800,
        crc32: 0x8E062177,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static BILLIARD_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hustler.clr",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BILLIARD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BILLIARD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BILLIARD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: BILLIARD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BILLIARD_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `billiard`.
pub static BILLIARD_DESC: RomSetDesc = RomSetDesc {
    shortname: "billiard",
    parent: Some("hustler"),
    bios: None,
    description: "The Billiards (bootleg of Video Hustler)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BILLIARD_REGIONS,
};

static HUSTLERB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.2c",
        size: 0x1000,
        crc32: 0x3A1AC6A9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.2f",
        size: 0x1000,
        crc32: 0xDC6752EC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.2j",
        size: 0x1000,
        crc32: 0x27C1E0F8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.11d",
        size: 0x800,
        crc32: 0xB559BFDE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.10d",
        size: 0x800,
        crc32: 0x6EF96CFB,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hustler.5f",
        size: 0x800,
        crc32: 0x0BDFAD0E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hustler.5h",
        size: 0x800,
        crc32: 0x8E062177,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "hustler.clr",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLERB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLERB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hustlerb`.
pub static HUSTLERB_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustlerb",
    parent: Some("hustler"),
    bios: None,
    description: "Video Hustler (bootleg, set 1)",
    year: "1981",
    manufacturer: "bootleg (Digimatic)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLERB_REGIONS,
};

static HUSTLERB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b1.1", size: 0x1000, crc32: 0x2CE5E7B9, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b1.2",
        size: 0x1000,
        crc32: 0xDC6752EC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.3",
        size: 0x1000,
        crc32: 0x23092F67,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b6.bin", size: 0x800, crc32: 0x7A946544, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b7.bin",
        size: 0x800,
        crc32: 0x3DB57351,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b4.r2", size: 0x800, crc32: 0x0BDFAD0E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "b5", size: 0x800, crc32: 0x8E062177, offset: 0x800, flags: RomFlags::NONE },
];

static HUSTLERB2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "27s19.bin",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLERB2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLERB2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hustlerb2`.
pub static HUSTLERB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustlerb2",
    parent: Some("hustler"),
    bios: None,
    description: "Fatsy Gambler (bootleg of Video Hustler)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLERB2_REGIONS,
};

static HUSTLERB4_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.d2", size: 0x800, crc32: 0xF87D75C7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.e2", size: 0x800, crc32: 0xA639D4E1, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "3.f2",
        size: 0x800,
        crc32: 0x1B75520E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.h2",
        size: 0x800,
        crc32: 0xFDEA3165,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.j2",
        size: 0x800,
        crc32: 0x730100E1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.l2",
        size: 0x800,
        crc32: 0x68DFF552,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB4_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "topa.c5",
        size: 0x800,
        crc32: 0x9FC1D60F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "topb.d5",
        size: 0x800,
        crc32: 0x3DB57351,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB4_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7.f5", size: 0x800, crc32: 0x0BDFAD0E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "8.h5", size: 0x800, crc32: 0x8E062177, offset: 0x800, flags: RomFlags::NONE },
];

static HUSTLERB4_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mni6331.e6",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB4_REG_4_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "top.c5",
    size: 0x800,
    crc32: 0x88226086,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLERB4_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLERB4_REG_3_ENTRIES,
    },
    RomRegionDesc {
        name: "unk",
        total_size: 0x800,
        fill_byte: 0x00,
        entries: HUSTLERB4_REG_4_ENTRIES,
    },
];

/// ROM set descriptor for `hustlerb4`.
pub static HUSTLERB4_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustlerb4",
    parent: Some("hustler"),
    bios: None,
    description: "Video Hustler (bootleg, set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLERB4_REGIONS,
};

static HUSTLERB5_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "b1.bin", size: 0x800, crc32: 0xF87D75C7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "b2.bin",
        size: 0x800,
        crc32: 0xA639D4E1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3.bin",
        size: 0x800,
        crc32: 0x1B75520E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4.bin",
        size: 0x800,
        crc32: 0xFDEA3165,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b5.bin",
        size: 0x800,
        crc32: 0x730100E1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b6.bin",
        size: 0x800,
        crc32: 0x68DFF552,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB5_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bs1.bin",
        size: 0x800,
        crc32: 0xB559BFDE,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bs2.bin",
        size: 0x800,
        crc32: 0x6EF96CFB,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB5_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c1.bin", size: 0x800, crc32: 0x0BDFAD0E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c2.bin",
        size: 0x800,
        crc32: 0x8E062177,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB5_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mni6331.e6",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB5_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB5_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB5_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLERB5_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLERB5_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hustlerb5`.
pub static HUSTLERB5_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustlerb5",
    parent: Some("hustler"),
    bios: None,
    description: "Video Hustler (bootleg, set 3)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLERB5_REGIONS,
};

static HUSTLERB6_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "h0.10l",
        size: 0x1000,
        crc32: 0x15748377,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h1.9l",
        size: 0x1000,
        crc32: 0xDC6752EC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "h2.8l",
        size: 0x1000,
        crc32: 0x58268F2B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB6_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "h5.3b",
    size: 0x1000,
    crc32: 0x7D4085EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB6_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "h3.5h", size: 0x800, crc32: 0x0BDFAD0E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "h4.3h",
        size: 0x800,
        crc32: 0x8E062177,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB6_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "6331-1j.1k",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB6_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB6_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB6_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLERB6_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLERB6_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hustlerb6`.
pub static HUSTLERB6_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustlerb6",
    parent: Some("hustler"),
    bios: None,
    description: "Video Hustler (bootleg, set 4)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLERB6_REGIONS,
};

static HUSTLERB7_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mcbi.1.10l",
        size: 0x1000,
        crc32: 0x15748377,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b1.2.10l",
        size: 0x1000,
        crc32: 0xDC6752EC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcbi.3.8l",
        size: 0x1000,
        crc32: 0x73A011F0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB7_REG_1_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mcbi.7_2732.3b",
    size: 0x1000,
    crc32: 0x7D4085EB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB7_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mcbi.5f.5h",
        size: 0x800,
        crc32: 0x0BDFAD0E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mcbi.5h.3h",
        size: 0x800,
        crc32: 0x8E062177,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static HUSTLERB7_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mcbi_prom.1k",
    size: 0x20,
    crc32: 0xAA1F7F5E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static HUSTLERB7_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB7_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HUSTLERB7_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: HUSTLERB7_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: HUSTLERB7_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hustlerb7`.
pub static HUSTLERB7_DESC: RomSetDesc = RomSetDesc {
    shortname: "hustlerb7",
    parent: Some("hustler"),
    bios: None,
    description: "Video Hustler (bootleg, set 5)",
    year: "1981",
    manufacturer: "bootleg (Marti Colls)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: HUSTLERB7_REGIONS,
};

static MIMONKEYUG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mig.m.1-g.7l-bottom",
        size: 0x1000,
        crc32: 0x5667C124,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.2-g.7f-bottom",
        size: 0x1000,
        crc32: 0x0DDD41D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.3-g.8l-bottom",
        size: 0x1000,
        crc32: 0x6C421E34,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.4-g.8i-bottom",
        size: 0x1000,
        crc32: 0x5DEC8F11,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.9-g.8f",
        size: 0x800,
        crc32: 0x14BB1708,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.5-g.7l-top",
        size: 0x1000,
        crc32: 0xB4E5C32D,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.6-g.7f-top",
        size: 0x1000,
        crc32: 0x0AD81502,
        offset: 0xd000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.7-g.8l-top",
        size: 0x1000,
        crc32: 0x5093B483,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.8-g.8i-top",
        size: 0x1000,
        crc32: 0x6A51C513,
        offset: 0xf000,
        flags: RomFlags::NONE,
    },
];

static MIMONKEYUG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mig.m.10-g.1h-bottom",
        size: 0x1000,
        crc32: 0xF73A8412,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.11-g.1h-top",
        size: 0x1000,
        crc32: 0x3828C9DB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.12-g.1k-bottom",
        size: 0x1000,
        crc32: 0x9E0E9289,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mig.m.13-g.1k-top",
        size: 0x1000,
        crc32: 0x92085B0C,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static MIMONKEYUG_REG_2_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "sn74s288n.6l",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static MIMONKEYUG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MIMONKEYUG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: MIMONKEYUG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: MIMONKEYUG_REG_2_ENTRIES,
    },
];

/// ROM set descriptor for `mimonkeyug`.
pub static MIMONKEYUG_DESC: RomSetDesc = RomSetDesc {
    shortname: "mimonkeyug",
    parent: Some("mimonkey"),
    bios: None,
    description: "Mighty Monkey (U.Games bootleg)",
    year: "1983",
    manufacturer: "bootleg (U.Games)",
    driver_id: "scobra_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606_061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MIMONKEYUG_REGIONS,
};

/// All static ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &TRIPLEP_DESC,
    &TRIPLEPA_DESC,
    &KNOCKOUT_DESC,
    &KNOCKOUTB_DESC,
    &KNOCKOUTC_DESC,
    &MARINER_DESC,
    &G_800FATH_DESC,
    &G_800FATHA_DESC,
    &MARS_DESC,
    &MARSARF_DESC,
    &DEVILFSH_DESC,
    &NEWSIN7_DESC,
    &NEWSIN7A_DESC,
    &MRKOUGAR_DESC,
    &MRKOUGAR2_DESC,
    &MRKOUGB_DESC,
    &MRKOUGB2_DESC,
    &TROOPY_DESC,
    &HOTSHOCK_DESC,
    &HOTSHOCKB_DESC,
    &CONQUER_DESC,
    &HUNCHBKS_DESC,
    &HUNCHBKS2_DESC,
    &HNCHOLMS_DESC,
    &CAVELON_DESC,
    &AD2083_DESC,
    &HAREM_DESC,
    &STRATGYX_DESC,
    &STRATGYS_DESC,
    &STRONGX_DESC,
    &DARKPLNT_DESC,
    &TAZMANI2_DESC,
    &TAZMANI3_DESC,
    &TAZMANIET_DESC,
    &RESCUE_DESC,
    &RESCUEB_DESC,
    &APONOW_DESC,
    &RESCUEFE_DESC,
    &MINEFLD_DESC,
    &MINEFLDFE_DESC,
    &HUSTLER_DESC,
    &HUSTLERD_DESC,
    &BILLIARD_DESC,
    &HUSTLERB_DESC,
    &HUSTLERB2_DESC,
    &HUSTLERB4_DESC,
    &HUSTLERB5_DESC,
    &HUSTLERB6_DESC,
    &HUSTLERB7_DESC,
    &MIMONKEYUG_DESC,
];

/// Per-set MAME hardware configuration and post-load ROM patch table.
pub static GAME_META: &[GameMeta] = &[
    GameMeta {
        shortname: "triplep",
        machine: "triplep",
        input: "triplep",
        init: "init_scramble_ppi",
        patches: &[],
    },
    GameMeta {
        shortname: "triplepa",
        machine: "triplep",
        input: "triplep",
        init: "init_scramble_ppi",
        patches: &[],
    },
    GameMeta {
        shortname: "knockout",
        machine: "triplep",
        input: "triplep",
        init: "init_scramble_ppi",
        patches: &[],
    },
    GameMeta {
        shortname: "knockoutb",
        machine: "triplep",
        input: "knockoutb",
        init: "init_scramble_ppi",
        patches: KNOCKOUTB_PATCHES,
    },
    GameMeta {
        shortname: "knockoutc",
        machine: "triplep",
        input: "knockoutb",
        init: "init_scramble_ppi",
        patches: KNOCKOUTC_PATCHES,
    },
    GameMeta {
        shortname: "mariner",
        machine: "mariner",
        input: "scramble",
        init: "init_mariner",
        patches: MARINER_PATCHES,
    },
    GameMeta {
        shortname: "800fath",
        machine: "mariner",
        input: "800fath",
        init: "init_mariner",
        patches: G_800FATH_PATCHES,
    },
    GameMeta {
        shortname: "800fatha",
        machine: "mariner",
        input: "800fath",
        init: "init_mariner",
        patches: G_800FATHA_PATCHES,
    },
    GameMeta { shortname: "mars", machine: "mars", input: "mars", init: "init_mars", patches: &[] },
    GameMeta {
        shortname: "marsarf",
        machine: "mars",
        input: "mars",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "devilfsh",
        machine: "devilfsh",
        input: "devilfsh",
        init: "init_devilfsh",
        patches: &[],
    },
    GameMeta {
        shortname: "newsin7",
        machine: "newsin7",
        input: "newsin7",
        init: "init_mars",
        patches: &[],
    },
    GameMeta {
        shortname: "newsin7a",
        machine: "newsin7",
        input: "newsin7",
        init: "init_newsin7a",
        patches: &[],
    },
    GameMeta {
        shortname: "mrkougar",
        machine: "mrkougar",
        input: "mrkougar",
        init: "init_mrkougar",
        patches: &[],
    },
    GameMeta {
        shortname: "mrkougar2",
        machine: "mrkougar",
        input: "mrkougar",
        init: "init_mrkougar",
        patches: &[],
    },
    GameMeta {
        shortname: "mrkougb",
        machine: "mrkougb",
        input: "mrkougar",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "mrkougb2",
        machine: "mrkougb",
        input: "mrkougar",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "troopy",
        machine: "mrkougb",
        input: "mrkougar",
        init: "init_mrkougar",
        patches: &[],
    },
    GameMeta {
        shortname: "hotshock",
        machine: "hotshock",
        input: "hotshock",
        init: "init_hotshock",
        patches: &[],
    },
    GameMeta {
        shortname: "hotshockb",
        machine: "hotshock",
        input: "hotshock",
        init: "init_hotshock",
        patches: &[],
    },
    GameMeta {
        shortname: "conquer",
        machine: "hotshock",
        input: "hotshock",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "hunchbks",
        machine: "hunchbks",
        input: "hunchbks",
        init: "init_scramble_ppi",
        patches: &[],
    },
    GameMeta {
        shortname: "hunchbks2",
        machine: "hunchbks",
        input: "hunchbks",
        init: "init_scramble_ppi",
        patches: &[],
    },
    GameMeta {
        shortname: "hncholms",
        machine: "hncholms",
        input: "hncholms",
        init: "init_scramble_ppi",
        patches: &[],
    },
    GameMeta {
        shortname: "cavelon",
        machine: "cavelon",
        input: "cavelon",
        init: "init_cavelon",
        patches: &[],
    },
    GameMeta {
        shortname: "ad2083",
        machine: "ad2083",
        input: "ad2083",
        init: "init_ad2083",
        patches: &[],
    },
    GameMeta {
        shortname: "harem",
        machine: "harem",
        input: "harem",
        init: "init_harem",
        patches: &[],
    },
    GameMeta {
        shortname: "stratgyx",
        machine: "stratgyx",
        input: "stratgyx",
        init: "init_stratgyx",
        patches: &[],
    },
    GameMeta {
        shortname: "stratgys",
        machine: "stratgyx",
        input: "stratgyx",
        init: "init_stratgyx",
        patches: &[],
    },
    GameMeta {
        shortname: "strongx",
        machine: "stratgyx",
        input: "stratgyx",
        init: "init_stratgyx",
        patches: &[],
    },
    GameMeta {
        shortname: "darkplnt",
        machine: "darkplnt",
        input: "darkplnt",
        init: "init_darkplnt",
        patches: &[],
    },
    GameMeta {
        shortname: "tazmani2",
        machine: "type2",
        input: "tazmani2",
        init: "init_tazmani2",
        patches: &[],
    },
    GameMeta {
        shortname: "tazmani3",
        machine: "tazmani3",
        input: "tazmani3",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "tazmaniet",
        machine: "tazmani3",
        input: "tazmani3",
        init: "init_tazmaniet",
        patches: &[],
    },
    GameMeta {
        shortname: "rescue",
        machine: "rescue",
        input: "rescue",
        init: "init_rescue",
        patches: &[],
    },
    GameMeta {
        shortname: "rescueb",
        machine: "rescueb",
        input: "rescue",
        init: "init_rescue",
        patches: &[],
    },
    GameMeta {
        shortname: "aponow",
        machine: "rescue",
        input: "rescue",
        init: "init_rescue",
        patches: &[],
    },
    GameMeta {
        shortname: "rescuefe",
        machine: "rescuefe",
        input: "rescue",
        init: "empty_init",
        patches: RESCUEFE_PATCHES,
    },
    GameMeta {
        shortname: "minefld",
        machine: "minefld",
        input: "minefld",
        init: "init_minefld",
        patches: &[],
    },
    GameMeta {
        shortname: "minefldfe",
        machine: "minefldfe",
        input: "minefldfe",
        init: "empty_init",
        patches: MINEFLDFE_PATCHES,
    },
    GameMeta {
        shortname: "hustler",
        machine: "hustler",
        input: "hustler",
        init: "init_hustler",
        patches: &[],
    },
    GameMeta {
        shortname: "hustlerd",
        machine: "hustler",
        input: "hustler",
        init: "init_hustlerd",
        patches: &[],
    },
    GameMeta {
        shortname: "billiard",
        machine: "hustler",
        input: "hustler",
        init: "init_billiard",
        patches: &[],
    },
    GameMeta {
        shortname: "hustlerb",
        machine: "hustlerb",
        input: "hustler",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "hustlerb2",
        machine: "hustler",
        input: "hustler",
        init: "init_hustlerd",
        patches: &[],
    },
    GameMeta {
        shortname: "hustlerb4",
        machine: "hustlerb4",
        input: "hustler",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "hustlerb5",
        machine: "hustlerb",
        input: "hustler",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "hustlerb6",
        machine: "hustlerb6",
        input: "hustlerb6",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "hustlerb7",
        machine: "hustlerb6",
        input: "hustlerb6",
        init: "empty_init",
        patches: &[],
    },
    GameMeta {
        shortname: "mimonkeyug",
        machine: "mimonkeyug",
        input: "mimonkeyug",
        init: "empty_init",
        patches: &[],
    },
];

/// Looks up hardware metadata for a shortname.
#[must_use]
pub fn find_meta(shortname: &str) -> Option<&'static GameMeta> {
    GAME_META.iter().find(|m| m.shortname.eq_ignore_ascii_case(shortname))
}
