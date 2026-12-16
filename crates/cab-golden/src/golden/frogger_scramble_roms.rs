//! Static ROM set manifests for Frogger, Scramble, and clones.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static BOMBER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.3l", size: 0x800, crc32: 0x8C30C7C3, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.3k", size: 0x800, crc32: 0x1FCA370C, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "3.3h",
        size: 0x800,
        crc32: 0x8A714167,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.3f",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.3e",
        size: 0x800,
        crc32: 0x92980E72,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.3d",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.3c",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.3a",
        size: 0x800,
        crc32: 0x75232E09,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static BOMBER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "11.8k", size: 0x800, crc32: 0x97BA15E8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "12.8l",
        size: 0x800,
        crc32: 0x6510761D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static BOMBER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c2.5f", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c1.5h",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static BOMBER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static BOMBER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOMBER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BOMBER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: BOMBER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: BOMBER_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `bomber`.
pub static BOMBER_DESC: RomSetDesc = RomSetDesc {
    shortname: "bomber",
    parent: Some("scramble"),
    bios: None,
    description: "Bomber (bootleg of Scramble)",
    year: "198?",
    manufacturer: "bootleg (Alca)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOMBER_REGIONS,
};

static FROGF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6.bin", size: 0x1000, crc32: 0x8FF0A973, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "7.bin",
        size: 0x1000,
        crc32: 0x3087BB4B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.bin",
        size: 0x1000,
        crc32: 0xC3869D12,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FROGF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.608",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.609",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.610",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.607",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1036.1k",
        size: 0x800,
        crc32: 0x658745F8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `frogf`.
pub static FROGF_DESC: RomSetDesc = RomSetDesc {
    shortname: "frogf",
    parent: Some("frogger"),
    bios: None,
    description: "Frog (Falcon bootleg)",
    year: "1981",
    manufacturer: "bootleg (Falcon)",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGF_REGIONS,
};

static FROGGER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.26",
        size: 0x1000,
        crc32: 0x597696D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.27",
        size: 0x1000,
        crc32: 0xB6E6FCC3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frsm3.7",
        size: 0x1000,
        crc32: 0xACA22AE0,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FROGGER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.608",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.609",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.610",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.607",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.606",
        size: 0x800,
        crc32: 0xF524EE30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGER_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGER_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `frogger`.
pub static FROGGER_DESC: RomSetDesc = RomSetDesc {
    shortname: "frogger",
    parent: None,
    bios: None,
    description: "Frogger",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGER_REGIONS,
};

static FROGGEREB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-26.ic5",
        size: 0x1000,
        crc32: 0x597696D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-27.ic6",
        size: 0x1000,
        crc32: 0xB6E6FCC3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ic7",
        size: 0x1000,
        crc32: 0xA9947B9A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FROGGEREB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-608.ic32",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-609.ic33",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-610.ic34",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGEREB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-607.ic101",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-606.ic102",
        size: 0x800,
        crc32: 0xF524EE30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGEREB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static FROGGEREB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGEREB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGEREB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGEREB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGEREB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggereb`.
pub static FROGGEREB_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggereb",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger - New Serie 92 (bootleg)",
    year: "1992",
    manufacturer: "bootleg (Eurobed)",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGEREB_REGIONS,
};

static FROGGERS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "vid_d2.bin",
        size: 0x800,
        crc32: 0xC103066E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_e2.bin",
        size: 0x800,
        crc32: 0xF08BC094,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_f2.bin",
        size: 0x800,
        crc32: 0x637A2FF8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_h2.bin",
        size: 0x800,
        crc32: 0x04C027A5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_j2.bin",
        size: 0x800,
        crc32: 0xFBDFBE74,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "vid_l2.bin",
        size: 0x800,
        crc32: 0x8A4389E1,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
];

static FROGGERS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.608",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.609",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.610",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGERS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.607",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1036.1k",
        size: 0x800,
        crc32: 0x658745F8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGERS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggers`.
pub static FROGGERS_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggers",
    parent: Some("frogger"),
    bios: None,
    description: "Frog",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERS_REGIONS,
};

static FROGGERS1_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-26.ic5",
        size: 0x1000,
        crc32: 0x597696D6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-27.ic6",
        size: 0x1000,
        crc32: 0xB6E6FCC3,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-34.ic7",
        size: 0x1000,
        crc32: 0xED866BAB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FROGGERS1_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-608.ic32",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-609.ic33",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-610.ic34",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGERS1_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-607.ic101",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-606.ic102",
        size: 0x800,
        crc32: 0xF524EE30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGERS1_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERS1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS1_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS1_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERS1_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERS1_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggers1`.
pub static FROGGERS1_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggers1",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (Sega, set 1)",
    year: "1981",
    manufacturer: "Konami (Sega license)",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERS1_REGIONS,
};

static FROGGERS2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1012.ic5",
        size: 0x1000,
        crc32: 0xEFAB0C79,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1013a.ic6",
        size: 0x1000,
        crc32: 0xAECA9C13,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1014.ic7",
        size: 0x1000,
        crc32: 0xDD251066,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1015.ic8",
        size: 0x1000,
        crc32: 0xBF293A02,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static FROGGERS2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-608.ic32",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-609.ic33",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-610.ic34",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGERS2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-607.ic101",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-606.ic102",
        size: 0x800,
        crc32: 0xF524EE30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGERS2_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERS2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERS2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERS2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggers2`.
pub static FROGGERS2_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggers2",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (Sega, set 2)",
    year: "1981",
    manufacturer: "Konami (Sega license)",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERS2_REGIONS,
};

static FROGGERS3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "29", size: 0x1000, crc32: 0xA58E43A7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "30", size: 0x1000, crc32: 0x119BBEDB, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "31", size: 0x1000, crc32: 0x405595E9, offset: 0x2000, flags: RomFlags::NONE },
];

static FROGGERS3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-608.ic32",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-609.ic33",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-610.ic34",
        size: 0x800,
        crc32: 0x31D7EB27,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGERS3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-607.ic101",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-606.ic102",
        size: 0x800,
        crc32: 0xF524EE30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGERS3_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERS3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERS3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERS3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERS3_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggers3`.
pub static FROGGERS3_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggers3",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (Sega, set 3)",
    year: "1981",
    manufacturer: "Konami (Sega license)",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERS3_REGIONS,
};

static FROGGERT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1398.2c",
        size: 0x1000,
        crc32: 0xCD6D3B43,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1399.2e",
        size: 0x1000,
        crc32: 0x71C365D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1400.2f",
        size: 0x1000,
        crc32: 0x5BD230B5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1401.2h",
        size: 0x1000,
        crc32: 0x4E94D34F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static FROGGERT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1402.5c",
        size: 0x1000,
        crc32: 0x12890497,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1403.5d",
        size: 0x1000,
        crc32: 0x1D4D1083,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGERT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "epr-1391.5f",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr-1392.5h",
        size: 0x800,
        crc32: 0x658745F8,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGERT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6e",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGERT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGERT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGERT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGERT_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggert`.
pub static FROGGERT_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggert",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (Turtles hardware)",
    year: "1981",
    manufacturer: "Konami (Sega license)",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGERT_REGIONS,
};

static FROGGRS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frog4.bin",
        size: 0x1000,
        crc32: 0x4D563992,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frog5.bin",
        size: 0x1000,
        crc32: 0xD8B8C06E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frog6.bin",
        size: 0x1000,
        crc32: 0xB55A1CB5,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static FROGGRS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.608",
        size: 0x800,
        crc32: 0xE8AB0256,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.609",
        size: 0x800,
        crc32: 0x7380A48F,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frog3.bin",
        size: 0x800,
        crc32: 0x837C16AB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static FROGGRS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "frogger.607",
        size: 0x800,
        crc32: 0x05F7D883,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "frogger.606",
        size: 0x800,
        crc32: 0xF524EE30,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static FROGGRS_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "pr-91.6l",
    size: 0x20,
    crc32: 0x413703BF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static FROGGRS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGRS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: FROGGRS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: FROGGRS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: FROGGRS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `froggrs`.
pub static FROGGRS_DESC: RomSetDesc = RomSetDesc {
    shortname: "froggrs",
    parent: Some("frogger"),
    bios: None,
    description: "Frogger (Coin Music, bootleg on Scramble hardware)",
    year: "1981",
    manufacturer: "bootleg (Coin Music)",
    driver_id: "frogger",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: FROGGRS_REGIONS,
};

static KAMIKAZESP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "4-b.2c", size: 0x800, crc32: 0xAB0EEF23, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5-b.2e",
        size: 0x800,
        crc32: 0x43CB40A4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6-b.2f",
        size: 0x800,
        crc32: 0xEEC265EE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7-b.2h",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8-b.2j",
        size: 0x800,
        crc32: 0x92980E72,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "9-b.2l",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10-b.2m",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11-b.2p",
        size: 0x800,
        crc32: 0x75232E09,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static KAMIKAZESP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1-a.5c", size: 0x800, crc32: 0xBE037CF6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "2-a.5d",
        size: 0x800,
        crc32: 0x31BB79E4,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-a.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static KAMIKAZESP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "12-b.5f",
        size: 0x800,
        crc32: 0x4708845B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13-b.5h",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static KAMIKAZESP_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static KAMIKAZESP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KAMIKAZESP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: KAMIKAZESP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: KAMIKAZESP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: KAMIKAZESP_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `kamikazesp`.
pub static KAMIKAZESP_DESC: RomSetDesc = RomSetDesc {
    shortname: "kamikazesp",
    parent: Some("scramble"),
    bios: None,
    description: "Kamikaze (Euromatic S.A., Spanish bootleg of Scramble)",
    year: "1981",
    manufacturer: "bootleg (Euromatic S.A.)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KAMIKAZESP_REGIONS,
};

static OFFENSIV_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716-9c.bin",
        size: 0x800,
        crc32: 0xCC2EE7F5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9e.bin",
        size: 0x800,
        crc32: 0x66EBC070,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9f.bin",
        size: 0x800,
        crc32: 0x317548FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9h.bin",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9j.bin",
        size: 0x800,
        crc32: 0xFA4F1A70,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9l.bin",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9m.bin",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-9p.bin",
        size: 0x800,
        crc32: 0x015E580F,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static OFFENSIV_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716-5c.bin",
        size: 0x800,
        crc32: 0xBE037CF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-5d.bin",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-5e.bin",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static OFFENSIV_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2716-6f.bin",
        size: 0x800,
        crc32: 0x4708845B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2716-6h.bin",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static OFFENSIV_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "82s123-nmi6331-1j-5e.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static OFFENSIV_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: OFFENSIV_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: OFFENSIV_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: OFFENSIV_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: OFFENSIV_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `offensiv`.
pub static OFFENSIV_DESC: RomSetDesc = RomSetDesc {
    shortname: "offensiv",
    parent: Some("scramble"),
    bios: None,
    description: "Offensive (Spanish bootleg of Scramble)",
    year: "1981",
    manufacturer: "bootleg (Video Dens)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: OFFENSIV_REGIONS,
};

static SCRAMBLE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "s1.2d", size: 0x800, crc32: 0xEA35CCAA, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "s2.2e",
        size: 0x800,
        crc32: 0xE7BBA1B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s3.2f",
        size: 0x800,
        crc32: 0x12D7FC3E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s4.2h",
        size: 0x800,
        crc32: 0xB59360EB,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s5.2j",
        size: 0x800,
        crc32: 0x4919A91C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s6.2l",
        size: 0x800,
        crc32: 0x26A4547B,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s7.2m",
        size: 0x800,
        crc32: 0x0BB49470,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s8.2p",
        size: 0x800,
        crc32: 0x6A5740E5,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ot1.5c", size: 0x800, crc32: 0xBCD297F0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ot2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ot3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c2.5f", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c1.5h",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMBLE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMBLE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMBLE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scramble`.
pub static SCRAMBLE_DESC: RomSetDesc = RomSetDesc {
    shortname: "scramble",
    parent: None,
    bios: None,
    description: "Scramble",
    year: "1981",
    manufacturer: "Konami",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMBLE_REGIONS,
};

static SCRAMBLEBB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1", size: 0x800, crc32: 0x8BA174C4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2", size: 0x800, crc32: 0x43CB40A4, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "3", size: 0x800, crc32: 0xEEC265EE, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "4", size: 0x800, crc32: 0xDD380A22, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "5", size: 0x800, crc32: 0x92980E72, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "6", size: 0x800, crc32: 0x9FD96374, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "7", size: 0x800, crc32: 0x88AC07A0, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "8", size: 0x800, crc32: 0x75232E09, offset: 0x3800, flags: RomFlags::NONE },
];

static SCRAMBLEBB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ot1.5c",
        size: 0x800,
        crc32: 0xBCD297F0,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ot2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "ot3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static SCRAMBLEBB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "10", size: 0x800, crc32: 0x11FD2887, offset: 0x800, flags: RomFlags::NONE },
];

static SCRAMBLEBB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SCRAMBLEBB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLEBB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLEBB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMBLEBB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMBLEBB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scramblebb`.
pub static SCRAMBLEBB_DESC: RomSetDesc = RomSetDesc {
    shortname: "scramblebb",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (bootleg?)",
    year: "1981",
    manufacturer: "bootleg?",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMBLEBB_REGIONS,
};

static SCRAMBLEBF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "scf1.2d",
        size: 0x800,
        crc32: 0xB126AA1F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scf2.2e",
        size: 0x800,
        crc32: 0xCE25FB77,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scns3.2f",
        size: 0x800,
        crc32: 0xEEC265EE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scns4.2h",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scns5.2j",
        size: 0x800,
        crc32: 0x92980E72,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scns6.2l",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scns7.2m",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "scns8.2p",
        size: 0x800,
        crc32: 0x75232E09,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLEBF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "ot1ns.5c",
        size: 0x800,
        crc32: 0xBE037CF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ot2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ot3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLEBF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c2.5f", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c1.5h",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLEBF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SCRAMBLEBF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLEBF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLEBF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMBLEBF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMBLEBF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scramblebf`.
pub static SCRAMBLEBF_DESC: RomSetDesc = RomSetDesc {
    shortname: "scramblebf",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (Karateco, French bootleg)",
    year: "1981",
    manufacturer: "bootleg (Karateco)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMBLEBF_REGIONS,
};

static SCRAMBLES_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "2d", size: 0x800, crc32: 0xB89207A1, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2e", size: 0x800, crc32: 0xE9B4B9EB, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "2f", size: 0x800, crc32: 0xA1F14F4C, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "2h", size: 0x800, crc32: 0x591BC0D9, offset: 0x1800, flags: RomFlags::NONE },
    RomEntry { name: "2j", size: 0x800, crc32: 0x22F11B6B, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "2l", size: 0x800, crc32: 0x705FFE49, offset: 0x2800, flags: RomFlags::NONE },
    RomEntry { name: "2m", size: 0x800, crc32: 0xEA26C35C, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "2p", size: 0x800, crc32: 0x94D8F5E3, offset: 0x3800, flags: RomFlags::NONE },
];

static SCRAMBLES_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ot1.5c", size: 0x800, crc32: 0xBCD297F0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ot2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ot3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMBLES_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f", size: 0x800, crc32: 0x5F30311A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5h", size: 0x800, crc32: 0x516E029E, offset: 0x800, flags: RomFlags::NONE },
];

static SCRAMBLES_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMBLES_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLES_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBLES_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMBLES_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMBLES_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scrambles`.
pub static SCRAMBLES_DESC: RomSetDesc = RomSetDesc {
    shortname: "scrambles",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (Stern Electronics, set 1)",
    year: "1981",
    manufacturer: "Konami (Stern Electronics license)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMBLES_REGIONS,
};

static SCRAMBP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b1-2716.cpu",
        size: 0x800,
        crc32: 0x63420017,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b2-2716.cpu",
        size: 0x800,
        crc32: 0x66EBC070,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b3-2716.cpu",
        size: 0x800,
        crc32: 0x317548FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b4-2716.cpu",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b5-2716.cpu",
        size: 0x800,
        crc32: 0xFA4F1A70,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b6-2716.cpu",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b7-2716.cpu",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b8-2716.cpu",
        size: 0x800,
        crc32: 0xD20088EE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SCRAMBP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b11-2716.cpu",
        size: 0x800,
        crc32: 0xBE037CF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b12-2716.cpu",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b13-2716.cpu",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMBP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "b9-2716.cpu",
        size: 0x800,
        crc32: 0x4708845B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b10-2716.cpu",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCRAMBP_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMBP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMBP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMBP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMBP_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scrambp`.
pub static SCRAMBP_DESC: RomSetDesc = RomSetDesc {
    shortname: "scrambp",
    parent: Some("scramble"),
    bios: None,
    description: "Impacto (Billport S.A., Spanish bootleg of Scramble)",
    year: "1981",
    manufacturer: "bootleg (Billport S.A.)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMBP_REGIONS,
};

static SCRAMCE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "es1.2c", size: 0x800, crc32: 0x726FB19E, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "es2.2e",
        size: 0x800,
        crc32: 0x66EBC070,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "es3.2f",
        size: 0x800,
        crc32: 0x317548FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "es4.2h",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "es5.2j",
        size: 0x800,
        crc32: 0xFA4F1A70,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "es6.2l",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "es7.2m",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "es8.2p",
        size: 0x800,
        crc32: 0xD20088EE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SCRAMCE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "11.5c", size: 0x800, crc32: 0xBE037CF6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "12.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "13.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMCE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.5f", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.5h",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCRAMCE_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "prom7051.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMCE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMCE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMCE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMCE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMCE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scramce`.
pub static SCRAMCE_DESC: RomSetDesc = RomSetDesc {
    shortname: "scramce",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (Centromatic S.A., Spanish bootleg)",
    year: "1981",
    manufacturer: "bootleg (Centromatic S.A.)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMCE_REGIONS,
};

static SCRAMPT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cx8-2716.cpu",
        size: 0x800,
        crc32: 0x12B97CC6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx4-2716.cpu",
        size: 0x800,
        crc32: 0x66EBC070,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx9-2716.cpu",
        size: 0x800,
        crc32: 0x317548FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx5-2716.cpu",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx10-2716.cpu",
        size: 0x800,
        crc32: 0xFA4F1A70,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx6-2716.cpu",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx11-2716.cpu",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx7-2716.cpu",
        size: 0x800,
        crc32: 0xC9A6C489,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SCRAMPT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cx3-2716.cpu",
        size: 0x800,
        crc32: 0xBE037CF6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx2-2716.cpu",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx1-2716.cpu",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMPT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "cx12-2716.cpu",
        size: 0x800,
        crc32: 0x4708845B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cx13-2716.cpu",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCRAMPT_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMPT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMPT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMPT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMPT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMPT_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scrampt`.
pub static SCRAMPT_DESC: RomSetDesc = RomSetDesc {
    shortname: "scrampt",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (Petaco S.A., Spanish bootleg)",
    year: "1981",
    manufacturer: "bootleg (Petaco S.A.)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMPT_REGIONS,
};

static SCRAMRF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2c.cpu",
        size: 0x1000,
        crc32: 0x85FA7DE3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2f.cpu",
        size: 0x1000,
        crc32: 0x5B500C90,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2j.cpu",
        size: 0x1000,
        crc32: 0x179E1C1F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2m.cpu",
        size: 0x1000,
        crc32: 0x4A4BB870,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static SCRAMRF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5c.cpu", size: 0x800, crc32: 0xBE037CF6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5d.cpu",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5e.cpu",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SCRAMRF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f.cpu", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SCRAMRF_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SCRAMRF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMRF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SCRAMRF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SCRAMRF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SCRAMRF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `scramrf`.
pub static SCRAMRF_DESC: RomSetDesc = RomSetDesc {
    shortname: "scramrf",
    parent: Some("scramble"),
    bios: None,
    description: "Scramble (Recreativos Franco, Spanish bootleg)",
    year: "1981",
    manufacturer: "bootleg (Recreativos Franco)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SCRAMRF_REGIONS,
};

static SPCMISSION_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "3l.bin", size: 0x800, crc32: 0xB3E7F1BB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "3k.bin",
        size: 0x800,
        crc32: 0x1FCA370C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3h.bin",
        size: 0x800,
        crc32: 0x8A714167,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3f.bin",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3e.bin",
        size: 0x800,
        crc32: 0x92980E72,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3d.bin",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3c.bin",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3a.bin",
        size: 0x800,
        crc32: 0x75232E09,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SPCMISSION_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8k.bin", size: 0x800, crc32: 0x97BA15E8, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "8l.bin",
        size: 0x800,
        crc32: 0x6510761D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPCMISSION_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5f.bin", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.bin",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPCMISSION_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "mb7051.bin",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static SPCMISSION_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPCMISSION_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPCMISSION_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SPCMISSION_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPCMISSION_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `spcmission`.
pub static SPCMISSION_DESC: RomSetDesc = RomSetDesc {
    shortname: "spcmission",
    parent: Some("scramble"),
    bios: None,
    description: "Space Mission (SegaSA / Sonic, Spanish bootleg of Scramble)",
    year: "198?",
    manufacturer: "bootleg (SegaSA / Sonic)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPCMISSION_REGIONS,
};

static SPCTREK_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "7301.bin",
        size: 0x800,
        crc32: 0x65CC2C6D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7202.bin",
        size: 0x800,
        crc32: 0x66EBC070,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7103.bin",
        size: 0x800,
        crc32: 0x317548FD,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t4.bin",
        size: 0x800,
        crc32: 0xDD380A22,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7105.bin",
        size: 0x800,
        crc32: 0xFA4F1A70,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t6.bin",
        size: 0x800,
        crc32: 0x9FD96374,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t7.bin",
        size: 0x800,
        crc32: 0x88AC07A0,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7108.bin",
        size: 0x800,
        crc32: 0xD20088EE,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static SPCTREK_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "s1.bin", size: 0x800, crc32: 0xBE037CF6, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "s2.bin",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "s3.bin",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static SPCTREK_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "t9.bin", size: 0x800, crc32: 0x4708845B, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.bin",
        size: 0x800,
        crc32: 0x11FD2887,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static SPCTREK_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];

static SPCTREK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPCTREK_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: SPCTREK_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: SPCTREK_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: SPCTREK_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `spctrek`.
pub static SPCTREK_DESC: RomSetDesc = RomSetDesc {
    shortname: "spctrek",
    parent: Some("scramble"),
    bios: None,
    description: "Space Trek (Video Game S.A., Spanish bootleg of Scramble)",
    year: "1981",
    manufacturer: "bootleg (Video Game S.A.)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SPCTREK_REGIONS,
};

static STRFBOMB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.2c", size: 0x800, crc32: 0xB102AAA0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.2e", size: 0x800, crc32: 0xD4155703, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "3.2f",
        size: 0x800,
        crc32: 0xA9568C89,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.2h",
        size: 0x800,
        crc32: 0x663B6C35,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.2j",
        size: 0x800,
        crc32: 0x4919A91C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.2l",
        size: 0x800,
        crc32: 0x4EC66AE3,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.2m",
        size: 0x800,
        crc32: 0x0FEB0192,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.2p",
        size: 0x800,
        crc32: 0x280A6142,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static STRFBOMB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "ot1.5c", size: 0x800, crc32: 0xBCD297F0, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "ot2.5d",
        size: 0x800,
        crc32: 0xDE7912DA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ot3.5e",
        size: 0x800,
        crc32: 0xBA2FA933,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static STRFBOMB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.5f", size: 0x800, crc32: 0x3ABEFF25, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.5h",
        size: 0x800,
        crc32: 0x79ECACBE,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
];

static STRFBOMB_REG_3_ENTRIES: &[RomEntry] = &[RomEntry {
    name: "c01s.6e",
    size: 0x20,
    crc32: 0x4E3CAEAB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];

static STRFBOMB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRFBOMB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: STRFBOMB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: STRFBOMB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: STRFBOMB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `strfbomb`.
pub static STRFBOMB_DESC: RomSetDesc = RomSetDesc {
    shortname: "strfbomb",
    parent: Some("scramble"),
    bios: None,
    description: "Strafe Bomb (bootleg of Scramble)",
    year: "1981",
    manufacturer: "bootleg (Omni)",
    driver_id: "scramble",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: STRFBOMB_REGIONS,
};

/// All registered ROM sets in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &BOMBER_DESC,
    &FROGF_DESC,
    &FROGGER_DESC,
    &FROGGEREB_DESC,
    &FROGGERS_DESC,
    &FROGGERS1_DESC,
    &FROGGERS2_DESC,
    &FROGGERS3_DESC,
    &FROGGERT_DESC,
    &FROGGRS_DESC,
    &KAMIKAZESP_DESC,
    &OFFENSIV_DESC,
    &SCRAMBLE_DESC,
    &SCRAMBLEBB_DESC,
    &SCRAMBLEBF_DESC,
    &SCRAMBLES_DESC,
    &SCRAMBP_DESC,
    &SCRAMCE_DESC,
    &SCRAMPT_DESC,
    &SCRAMRF_DESC,
    &SPCMISSION_DESC,
    &SPCTREK_DESC,
    &STRFBOMB_DESC,
];
