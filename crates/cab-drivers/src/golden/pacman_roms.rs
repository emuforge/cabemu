//! Static ROM set manifests for Pac-Man, Puck Man, Ms. Pac-Man, and clones.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static BARACUDA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bcuda_prg1.bin",
        size: 0x1000,
        crc32: 0x5FE8610A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcuda_prg2.bin",
        size: 0x1000,
        crc32: 0x61D38C6C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcuda_prg3.bin",
        size: 0x1000,
        crc32: 0x4E7EF99F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcuda_prg4.bin",
        size: 0x1000,
        crc32: 0x55E86C2B,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static BARACUDA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "bcuda_gfx1.bin",
        size: 0x800,
        crc32: 0x3FC4030C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcuda_gfx2.bin",
        size: 0x800,
        crc32: 0xF3E9C9D5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcuda_gfx3.bin",
        size: 0x800,
        crc32: 0xEA7FBA5E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bcuda_gfx4.bin",
        size: 0x800,
        crc32: 0x133D720D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static BARACUDA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static BARACUDA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static BARACUDA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BARACUDA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BARACUDA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BARACUDA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BARACUDA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `baracuda`.
pub static BARACUDA_DESC: RomSetDesc = RomSetDesc {
    shortname: "baracuda",
    parent: Some("puckman"),
    bios: None,
    description: "Barracuda",
    year: "1981",
    manufacturer: "hack (Coinex)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: BARACUDA_REGIONS,
};

static BUCANER_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "buc1.6e",
        size: 0x800,
        crc32: 0x2C0FA0AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc5.6k",
        size: 0x800,
        crc32: 0xAFECA2F1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc2.6f",
        size: 0x800,
        crc32: 0x6B53ADA9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc6.6m",
        size: 0x800,
        crc32: 0x35F3CA84,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc3.6h",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc7.6n",
        size: 0x800,
        crc32: 0x888F3C3E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc4.6j",
        size: 0x800,
        crc32: 0x292DE161,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc8.6p",
        size: 0x800,
        crc32: 0x884AF858,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static BUCANER_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "buc9.5e",
        size: 0x800,
        crc32: 0x4060C077,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc11.5h",
        size: 0x800,
        crc32: 0xE3861283,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc10.5f",
        size: 0x800,
        crc32: 0x09F66DEC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "buc12.5j",
        size: 0x800,
        crc32: 0x653314E7,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static BUCANER_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static BUCANER_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static BUCANER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BUCANER_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BUCANER_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BUCANER_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BUCANER_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `bucaner`.
pub static BUCANER_DESC: RomSetDesc = RomSetDesc {
    shortname: "bucaner",
    parent: Some("puckman"),
    bios: None,
    description: "Buccaneer (set 1)",
    year: "1981",
    manufacturer: "hack (Video Research)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: BUCANER_REGIONS,
};

static BUCANERA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.6e", size: 0x800, crc32: 0x2C0FA0AB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5.6k", size: 0x800, crc32: 0xAFECA2F1, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "2.6f",
        size: 0x800,
        crc32: 0x6B53ADA9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.6m",
        size: 0x800,
        crc32: 0x35F3CA84,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.6h",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.6n",
        size: 0x800,
        crc32: 0x888F3C3E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.6j",
        size: 0x800,
        crc32: 0x292DE161,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.6p",
        size: 0x800,
        crc32: 0xE037834D,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static BUCANERA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.5e", size: 0x800, crc32: 0xF814796F, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.5h",
        size: 0x800,
        crc32: 0xE3861283,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.5f",
        size: 0x800,
        crc32: 0x09F66DEC,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.5j",
        size: 0x800,
        crc32: 0x653314E7,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static BUCANERA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static BUCANERA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static BUCANERA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: BUCANERA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: BUCANERA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: BUCANERA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: BUCANERA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `bucanera`.
pub static BUCANERA_DESC: RomSetDesc = RomSetDesc {
    shortname: "bucanera",
    parent: Some("puckman"),
    bios: None,
    description: "Buccaneer (set 2)",
    year: "1981",
    manufacturer: "hack (Video Research)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: BUCANERA_REGIONS,
};

static CROCKMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p1.6e", size: 0x800, crc32: 0x2C0FA0AB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p5.6k",
        size: 0x800,
        crc32: 0xAFECA2F1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p2.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p6.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p3.6h",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p7.6n",
        size: 0x800,
        crc32: 0x93F344C5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p4.6j",
        size: 0x800,
        crc32: 0xBED4A077,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p8.6p",
        size: 0x800,
        crc32: 0x800BE41E,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static CROCKMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "p9.5e", size: 0x800, crc32: 0xA10218C4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "p11.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p10.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "p12.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static CROCKMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static CROCKMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static CROCKMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CROCKMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CROCKMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CROCKMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CROCKMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `crockman`.
pub static CROCKMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "crockman",
    parent: Some("puckman"),
    bios: None,
    description: "Crock-Man",
    year: "1980",
    manufacturer: "bootleg (Rene Pierre)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: CROCKMAN_REGIONS,
};

static CROCKMNF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "crockmc_01.bin",
        size: 0x800,
        crc32: 0x2C0FA0AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_05.bin",
        size: 0x800,
        crc32: 0xAFECA2F1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_02.bin",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_06.bin",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_03.bin",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_07.bin",
        size: 0x800,
        crc32: 0x93F344C5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_04.bin",
        size: 0x800,
        crc32: 0xBED4A077,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_08.bin",
        size: 0x800,
        crc32: 0x800BE41E,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static CROCKMNF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "crockmc_09.bin",
        size: 0x800,
        crc32: 0x581D0C11,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_11.bin",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_10.bin",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "crockmc_12.bin",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static CROCKMNF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];

static CROCKMNF_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];

static CROCKMNF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CROCKMNF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CROCKMNF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CROCKMNF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CROCKMNF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `crockmnf`.
pub static CROCKMNF_DESC: RomSetDesc = RomSetDesc {
    shortname: "crockmnf",
    parent: Some("puckman"),
    bios: None,
    description: "Crock-Man (Marti Colls bootleg of Rene Pierre Crock-Man)",
    year: "1980",
    manufacturer: "bootleg (Marti Colls)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: CROCKMNF_REGIONS,
};

static CTRPLLRP_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c1.bin", size: 0x800, crc32: 0x9D027C4A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c5.bin",
        size: 0x800,
        crc32: 0xF39846D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c2.bin",
        size: 0x800,
        crc32: 0xAFA149A8,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c6.bin",
        size: 0x800,
        crc32: 0xBAF5461E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c3.bin",
        size: 0x800,
        crc32: 0x6BB282A1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c7.bin",
        size: 0x800,
        crc32: 0xFA2140F5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c4.bin",
        size: 0x800,
        crc32: 0x86C91E0E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c8.bin",
        size: 0x800,
        crc32: 0x3D28134E,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static CTRPLLRP_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "c9.bin", size: 0x800, crc32: 0x1C4617BE, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "c11.bin",
        size: 0x800,
        crc32: 0x46F72FEF,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c10.bin",
        size: 0x800,
        crc32: 0xBA9EC199,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c12.bin",
        size: 0x800,
        crc32: 0x41C09655,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static CTRPLLRP_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static CTRPLLRP_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static CTRPLLRP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTRPLLRP_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: CTRPLLRP_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: CTRPLLRP_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: CTRPLLRP_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `ctrpllrp`.
pub static CTRPLLRP_DESC: RomSetDesc = RomSetDesc {
    shortname: "ctrpllrp",
    parent: Some("puckman"),
    bios: None,
    description: "Caterpillar Pacman Hack",
    year: "1982",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: CTRPLLRP_REGIONS,
};

static HANGLY_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hangly.6e",
        size: 0x1000,
        crc32: 0x5FE8610A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly.6f",
        size: 0x1000,
        crc32: 0x73726586,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly.6h",
        size: 0x1000,
        crc32: 0x4E7EF99F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly.6j",
        size: 0x1000,
        crc32: 0x7F4147E6,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static HANGLY_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.5e",
        size: 0x1000,
        crc32: 0x0C944964,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HANGLY_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static HANGLY_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static HANGLY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HANGLY_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HANGLY_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: HANGLY_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: HANGLY_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hangly`.
pub static HANGLY_DESC: RomSetDesc = RomSetDesc {
    shortname: "hangly",
    parent: Some("puckman"),
    bios: None,
    description: "Hangly-Man (set 1)",
    year: "1981",
    manufacturer: "hack (Igleck)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: HANGLY_REGIONS,
};

static HANGLY2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "hangly.6e",
        size: 0x1000,
        crc32: 0x5FE8610A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly2.6f",
        size: 0x800,
        crc32: 0x5BA228BB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly2.6m",
        size: 0x800,
        crc32: 0xBAF5461E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly.6h",
        size: 0x1000,
        crc32: 0x4E7EF99F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly2.6j",
        size: 0x800,
        crc32: 0x51305374,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly2.6p",
        size: 0x800,
        crc32: 0x427C9D4D,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static HANGLY2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacmanh.5e",
        size: 0x1000,
        crc32: 0x299FB17A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static HANGLY2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static HANGLY2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static HANGLY2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HANGLY2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HANGLY2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: HANGLY2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: HANGLY2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hangly2`.
pub static HANGLY2_DESC: RomSetDesc = RomSetDesc {
    shortname: "hangly2",
    parent: Some("puckman"),
    bios: None,
    description: "Hangly-Man (set 2)",
    year: "1981",
    manufacturer: "hack (Igleck)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: HANGLY2_REGIONS,
};

static HANGLY3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "hm1.6e", size: 0x800, crc32: 0x9D027C4A, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "hm5.6k",
        size: 0x800,
        crc32: 0x194C7189,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly2.6f",
        size: 0x800,
        crc32: 0x5BA228BB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hangly2.6m",
        size: 0x800,
        crc32: 0xBAF5461E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hm3.6h",
        size: 0x800,
        crc32: 0x08419C4A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hm7.6n",
        size: 0x800,
        crc32: 0xAB74B51F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hm4.6j",
        size: 0x800,
        crc32: 0x5039B082,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hm8.6p",
        size: 0x800,
        crc32: 0x931770D7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static HANGLY3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "hm9.5e", size: 0x800, crc32: 0x5F4BE3CC, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "hm11.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hm10.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "hm12.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static HANGLY3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static HANGLY3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static HANGLY3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: HANGLY3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: HANGLY3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: HANGLY3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: HANGLY3_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `hangly3`.
pub static HANGLY3_DESC: RomSetDesc = RomSetDesc {
    shortname: "hangly3",
    parent: Some("puckman"),
    bios: None,
    description: "Hangly-Man (set 3)",
    year: "1981",
    manufacturer: "hack (Igleck)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: HANGLY3_REGIONS,
};

static JOYMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "joy1.6e",
        size: 0x800,
        crc32: 0xD844B679,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy5.6k",
        size: 0x800,
        crc32: 0xAB9C8F29,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy2.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy6.6m",
        size: 0x800,
        crc32: 0xB3C8D32E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy3.6h",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy7.6n",
        size: 0x800,
        crc32: 0x888F3C3E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy4.6j",
        size: 0x800,
        crc32: 0x00B553F8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy8.6p",
        size: 0x800,
        crc32: 0x5D5CE992,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static JOYMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "joy9.5e",
        size: 0x800,
        crc32: 0x39B557BC,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy11.5h",
        size: 0x800,
        crc32: 0x33E0289E,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy10.5f",
        size: 0x800,
        crc32: 0x338771A6,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "joy12.5j",
        size: 0x800,
        crc32: 0xF4F0ADD5,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static JOYMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static JOYMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static JOYMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: JOYMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: JOYMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: JOYMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: JOYMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `joyman`.
pub static JOYMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "joyman",
    parent: Some("puckman"),
    bios: None,
    description: "Joyman",
    year: "1982",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: JOYMAN_REGIONS,
};

static MSHEARTB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.6e",
        size: 0x1000,
        crc32: 0xC1E6AB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6h",
        size: 0x1000,
        crc32: 0xBCDD1BEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6j",
        size: 0x1000,
        crc32: 0x817D94E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "u5", size: 0x800, crc32: 0xF45FBBCD, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "u6", size: 0x1000, crc32: 0xA90E7000, offset: 0x9000, flags: RomFlags::NONE },
    RomEntry { name: "u7", size: 0x1000, crc32: 0xC82CD714, offset: 0xB000, flags: RomFlags::NONE },
];

static MSHEARTB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5431D4C4, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0xCEB50654, offset: 0x1000, flags: RomFlags::NONE },
];

static MSHEARTB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSHEARTB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSHEARTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MSHEARTB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSHEARTB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSHEARTB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSHEARTB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `msheartb`.
pub static MSHEARTB_DESC: RomSetDesc = RomSetDesc {
    shortname: "msheartb",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man Heart Burn",
    year: "1989",
    manufacturer: "hack (Two-Bit Score)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSHEARTB_REGIONS,
};

static MSPACMAB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "boot1", size: 0x1000, crc32: 0xD16B31B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "boot2",
        size: 0x1000,
        crc32: 0x0D32DE5E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot3",
        size: 0x1000,
        crc32: 0x1821EE0B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot4",
        size: 0x1000,
        crc32: 0x165A9DD8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot5",
        size: 0x1000,
        crc32: 0x8C3E6DE6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot6",
        size: 0x1000,
        crc32: 0x368CB165,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];

static MSPACMAB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMAB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMAB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmab`.
pub static MSPACMAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmab",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg, set 1)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMAB_REGIONS,
};

static MSPACMAB2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2764_a.a",
        size: 0x2000,
        crc32: 0x39AE7B16,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2764_b.b",
        size: 0x2000,
        crc32: 0x09D86EF8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2764_c.c",
        size: 0x2000,
        crc32: 0x9921D46F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "2732_e.5e",
        size: 0x1000,
        crc32: 0x5C281D01,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2732_f.5f",
        size: 0x1000,
        crc32: 0x615AF909,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "tbp18s030_p1.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pac.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "63s141.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMAB2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAB2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMAB2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAB2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmab2`.
pub static MSPACMAB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmab2",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg, set 2)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMAB2_REGIONS,
};

static MSPACMAB4_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sub1.bin",
        size: 0x2000,
        crc32: 0x3ED9D3CA,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sub2.bin",
        size: 0x2000,
        crc32: 0x988DB4AF,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sub3.bin",
        size: 0x2000,
        crc32: 0x9921D46F,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB4_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];

static MSPACMAB4_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB4_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACMAB4_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMAB4_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAB4_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMAB4_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAB4_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmab4`.
pub static MSPACMAB4_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmab4",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (bootleg, set 4)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMAB4_REGIONS,
};

static MSPACMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.6e",
        size: 0x1000,
        crc32: 0xC1E6AB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6h",
        size: 0x1000,
        crc32: 0xBCDD1BEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6j",
        size: 0x1000,
        crc32: 0x817D94E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "u5", size: 0x800, crc32: 0xF45FBBCD, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "u6", size: 0x1000, crc32: 0xA90E7000, offset: 0x9000, flags: RomFlags::NONE },
    RomEntry { name: "u7", size: 0x1000, crc32: 0xC82CD714, offset: 0xB000, flags: RomFlags::NONE },
];

static MSPACMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];

static MSPACMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MSPACMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacman`.
pub static MSPACMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacman",
    parent: None,
    bios: None,
    description: "Ms. Pac-Man",
    year: "1981",
    manufacturer: "Midway / General Computer Corporation",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMAN_REGIONS,
};

static MSPACMANE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "7f", size: 0x1000, crc32: 0xD16B31B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "7h", size: 0x1000, crc32: 0x0D32DE5E, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "7j", size: 0x1000, crc32: 0x1821EE0B, offset: 0x2000, flags: RomFlags::NONE },
    RomEntry { name: "7k", size: 0x1000, crc32: 0x629C4399, offset: 0x3000, flags: RomFlags::NONE },
    RomEntry { name: "7m", size: 0x1000, crc32: 0x8C3E6DE6, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "7n", size: 0x800, crc32: 0x286041CF, offset: 0x9000, flags: RomFlags::NONE },
];

static MSPACMANE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x800, crc32: 0x93933D1D, offset: 0x0, flags: RomFlags::BAD_DUMP },
    RomEntry { name: "5h", size: 0x800, crc32: 0x7409FBEC, offset: 0x800, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x800, crc32: 0x22B0188A, offset: 0x1000, flags: RomFlags::NONE },
    RomEntry { name: "5l", size: 0x800, crc32: 0x50C7477D, offset: 0x1800, flags: RomFlags::NONE },
];

static MSPACMANE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8h", size: 0x20, crc32: 0x2C3CC909, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "4a", size: 0x100, crc32: 0x3EB3A8E4, offset: 0x20, flags: RomFlags::NONE },
];

static MSPACMANE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1m", size: 0x100, crc32: 0x0922B031, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "3m", size: 0x100, crc32: 0x77245B66, offset: 0x100, flags: RomFlags::NONE },
];

static MSPACMANE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMANE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMANE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmane`.
pub static MSPACMANE_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmane",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (Elmac bootleg, earlier)",
    year: "1983",
    manufacturer: "bootleg (Elmac)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMANE_REGIONS,
};

static MSPACMANE2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mpe1.6e",
        size: 0x1000,
        crc32: 0x3AD0AE2F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpe2.6f",
        size: 0x1000,
        crc32: 0x0D32DE5E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpe3.6h",
        size: 0x1000,
        crc32: 0x1821EE0B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpe4.6j",
        size: 0x1000,
        crc32: 0xD5E5D2AA,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpe5.6l",
        size: 0x1000,
        crc32: 0x8C3E6DE6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpe6.6m",
        size: 0x1000,
        crc32: 0x375F0693,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];

static MSPACMANE2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mpe7.5e",
        size: 0x800,
        crc32: 0x93933D1D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpe9.5h",
        size: 0x800,
        crc32: 0x7409FBEC,
        offset: 0x800,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "mpe8.5f",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mpe10.5j",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MSPACMANE2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "8h", size: 0x20, crc32: 0x2C3CC909, offset: 0x0, flags: RomFlags::BAD_DUMP },
    RomEntry {
        name: "4a",
        size: 0x100,
        crc32: 0x4C8E83A4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];

static MSPACMANE2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1m", size: 0x100, crc32: 0x7B1F9B71, offset: 0x0, flags: RomFlags::BAD_DUMP },
    RomEntry {
        name: "3m",
        size: 0x100,
        crc32: 0x05197026,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];

static MSPACMANE2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMANE2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMANE2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANE2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANE2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmane2`.
pub static MSPACMANE2_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmane2",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (Elmac bootleg, later)",
    year: "1984",
    manufacturer: "bootleg (Elmac)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMANE2_REGIONS,
};

static MSPACMANLAI_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "1-cpu.6e",
        size: 0x1000,
        crc32: 0xD16B31B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-cpu.6f",
        size: 0x1000,
        crc32: 0x0D32DE5E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-cpu.6h",
        size: 0x1000,
        crc32: 0x1821EE0B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4-cpu.6j",
        size: 0x1000,
        crc32: 0xE30F2DAE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5-cpu.6k",
        size: 0x1000,
        crc32: 0x8C3E6DE6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6-cpu.6m",
        size: 0x800,
        crc32: 0x286041CF,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];

static MSPACMANLAI_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "4-vid.5e",
        size: 0x800,
        crc32: 0x93933D1D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2-vid.5h",
        size: 0x800,
        crc32: 0xEC7CAEBA,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3-vid.5f",
        size: 0x800,
        crc32: 0x22B0188A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "1-vid.5j",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static MSPACMANLAI_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123-cpu.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-vid.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACMANLAI_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s129-vid.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129-vid.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACMANLAI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMANLAI_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMANLAI_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMANLAI_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMANLAI_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmanlai`.
pub static MSPACMANLAI_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmanlai",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (Leisure and Allied bootleg)",
    year: "1982",
    manufacturer: "bootleg (Leisure and Allied)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMANLAI_REGIONS,
};

static MSPACMAT_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.6e",
        size: 0x1000,
        crc32: 0xC1E6AB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6h",
        size: 0x1000,
        crc32: 0xBCDD1BEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6j",
        size: 0x1000,
        crc32: 0x817D94E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "u5", size: 0x800, crc32: 0xF45FBBCD, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry {
        name: "u6pacatk",
        size: 0x1000,
        crc32: 0xF6D83F4D,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "u7", size: 0x1000, crc32: 0xC82CD714, offset: 0xB000, flags: RomFlags::NONE },
];

static MSPACMAT_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];

static MSPACMAT_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACMAT_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACMAT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MSPACMAT_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMAT_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMAT_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMAT_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmat`.
pub static MSPACMAT_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmat",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac Attack",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMAT_REGIONS,
};

static MSPACMBMC_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "misspacmanfalgas_0.bin",
        size: 0x1000,
        crc32: 0xD16B31B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "misspacmanfalgas_1.bin",
        size: 0x1000,
        crc32: 0x0D32DE5E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "misspacmanfalgas_2.bin",
        size: 0x1000,
        crc32: 0x1821EE0B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "misspacmanfalgas_3.bin",
        size: 0x1000,
        crc32: 0xE086219D,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "misspacmanfalgas_4.bin",
        size: 0x1000,
        crc32: 0x8C3E6DE6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "misspacmanfalgas_5.bin",
        size: 0x1000,
        crc32: 0x206A9623,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];

static MSPACMBMC_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "5e",
        size: 0x1000,
        crc32: 0x5C281D01,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "5f",
        size: 0x1000,
        crc32: 0x615AF909,
        offset: 0x1000,
        flags: RomFlags::BAD_DUMP,
    },
];

static MSPACMBMC_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];

static MSPACMBMC_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];

static MSPACMBMC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACMBMC_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMBMC_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMBMC_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMBMC_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmbmc`.
pub static MSPACMBMC_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmbmc",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (Marti Colls bootleg)",
    year: "1982",
    manufacturer: "bootleg (Marti Colls)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMBMC_REGIONS,
};

static MSPACMNF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.6e",
        size: 0x1000,
        crc32: 0xC1E6AB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfast.6f",
        size: 0x1000,
        crc32: 0x720DC3EE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6h",
        size: 0x1000,
        crc32: 0xBCDD1BEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6j",
        size: 0x1000,
        crc32: 0x817D94E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "u5", size: 0x800, crc32: 0xF45FBBCD, offset: 0x8000, flags: RomFlags::NONE },
    RomEntry { name: "u6", size: 0x1000, crc32: 0xA90E7000, offset: 0x9000, flags: RomFlags::NONE },
    RomEntry { name: "u7", size: 0x1000, crc32: 0xC82CD714, offset: 0xB000, flags: RomFlags::NONE },
];

static MSPACMNF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];

static MSPACMNF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACMNF_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACMNF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: MSPACMNF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACMNF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACMNF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACMNF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacmnf`.
pub static MSPACMNF_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacmnf",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man (speedup hack)",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACMNF_REGIONS,
};

static MSPACPLS_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "boot1", size: 0x1000, crc32: 0xD16B31B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "mspacatk.2",
        size: 0x1000,
        crc32: 0x0AF09D31,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot3",
        size: 0x1000,
        crc32: 0x1821EE0B,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot4",
        size: 0x1000,
        crc32: 0x165A9DD8,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mspacatk.5",
        size: 0x1000,
        crc32: 0xE6E06954,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mspacatk.6",
        size: 0x1000,
        crc32: 0x3B5DB308,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];

static MSPACPLS_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5f", size: 0x1000, crc32: 0x615AF909, offset: 0x1000, flags: RomFlags::NONE },
];

static MSPACPLS_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static MSPACPLS_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static MSPACPLS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: MSPACPLS_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: MSPACPLS_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: MSPACPLS_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: MSPACPLS_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `mspacpls`.
pub static MSPACPLS_DESC: RomSetDesc = RomSetDesc {
    shortname: "mspacpls",
    parent: Some("mspacman"),
    bios: None,
    description: "Ms. Pac-Man Plus",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: MSPACPLS_REGIONS,
};

static NEWPUC2_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "6e.cpu", size: 0x800, crc32: 0x69496A98, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "6k.cpu",
        size: 0x800,
        crc32: 0x158FC01C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6f.cpu",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6m.cpu",
        size: 0x800,
        crc32: 0x70810CCF,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6h.cpu",
        size: 0x800,
        crc32: 0x81719DE8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6n.cpu",
        size: 0x800,
        crc32: 0x3F250C58,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6j.cpu",
        size: 0x800,
        crc32: 0xE6675736,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6p.cpu",
        size: 0x800,
        crc32: 0x1F81E765,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e.cpu", size: 0x800, crc32: 0x2066A0B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0x777C70D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5f.cpu",
        size: 0x800,
        crc32: 0xCA8C184C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5j.cpu",
        size: 0x800,
        crc32: 0x7DC75A81,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEWPUC2_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NEWPUC2_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: NEWPUC2_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: NEWPUC2_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `newpuc2`.
pub static NEWPUC2_DESC: RomSetDesc = RomSetDesc {
    shortname: "newpuc2",
    parent: Some("puckman"),
    bios: None,
    description: "Newpuc2 (set 1)",
    year: "1980",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: NEWPUC2_REGIONS,
};

static NEWPUC2B_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "np2b1.bin",
        size: 0x800,
        crc32: 0x9D027C4A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6k.cpu",
        size: 0x800,
        crc32: 0x158FC01C,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6f.cpu",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6m.cpu",
        size: 0x800,
        crc32: 0x70810CCF,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "np2b3.bin",
        size: 0x800,
        crc32: 0xF5E4B2B1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6n.cpu",
        size: 0x800,
        crc32: 0x3F250C58,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "np2b4.bin",
        size: 0x800,
        crc32: 0xF068E009,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "np2b8.bin",
        size: 0x800,
        crc32: 0x1FADCC2F,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2B_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e.cpu", size: 0x800, crc32: 0x2066A0B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5h.cpu",
        size: 0x800,
        crc32: 0x777C70D3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5f.cpu",
        size: 0x800,
        crc32: 0xCA8C184C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5j.cpu",
        size: 0x800,
        crc32: 0x7DC75A81,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2B_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2B_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static NEWPUC2B_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEWPUC2B_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NEWPUC2B_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: NEWPUC2B_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: NEWPUC2B_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `newpuc2b`.
pub static NEWPUC2B_DESC: RomSetDesc = RomSetDesc {
    shortname: "newpuc2b",
    parent: Some("puckman"),
    bios: None,
    description: "Newpuc2 (set 2)",
    year: "1980",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: NEWPUC2B_REGIONS,
};

static NEWPUCKX_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "puckman.6e",
        size: 0x1000,
        crc32: 0xA8AE23C5,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "puckman.6h",
        size: 0x1000,
        crc32: 0x197443F8,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "puckman.6j",
        size: 0x1000,
        crc32: 0x2E64A3BA,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static NEWPUCKX_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.5e",
        size: 0x1000,
        crc32: 0x0C944964,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static NEWPUCKX_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static NEWPUCKX_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static NEWPUCKX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: NEWPUCKX_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: NEWPUCKX_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: NEWPUCKX_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: NEWPUCKX_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `newpuckx`.
pub static NEWPUCKX_DESC: RomSetDesc = RomSetDesc {
    shortname: "newpuckx",
    parent: Some("puckman"),
    bios: None,
    description: "New Puck-X",
    year: "1980",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: NEWPUCKX_REGIONS,
};

static PACGAL_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "boot1", size: 0x1000, crc32: 0xD16B31B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "boot2",
        size: 0x1000,
        crc32: 0x0D32DE5E,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.7fh",
        size: 0x1000,
        crc32: 0x513F4D5C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.7hj",
        size: 0x1000,
        crc32: 0x70694C8E,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot5",
        size: 0x1000,
        crc32: 0x8C3E6DE6,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "boot6",
        size: 0x1000,
        crc32: 0x368CB165,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];

static PACGAL_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "5e", size: 0x1000, crc32: 0x5C281D01, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "pacman.5ef",
        size: 0x800,
        crc32: 0x65A3EE71,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5hj",
        size: 0x800,
        crc32: 0x50C7477D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACGAL_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s129.4a",
        size: 0x100,
        crc32: 0x63EFB927,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACGAL_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACGAL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACGAL_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACGAL_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACGAL_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACGAL_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacgal`.
pub static PACGAL_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacgal",
    parent: Some("mspacman"),
    bios: None,
    description: "Pac-Gal (set 1)",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACGAL_REGIONS,
};

static PACHEART_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacheart1.6e",
        size: 0x800,
        crc32: 0xD844B679,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart.pg2",
        size: 0x800,
        crc32: 0xB9152A38,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart2.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart.pg4",
        size: 0x800,
        crc32: 0x842D6574,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart3.6h",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart7.6n",
        size: 0x800,
        crc32: 0x888F3C3E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart.pg7",
        size: 0x800,
        crc32: 0xF5265C10,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart.pg8",
        size: 0x800,
        crc32: 0x1A21A381,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACHEART_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacheart.ch1",
        size: 0x800,
        crc32: 0xC62BBABF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry { name: "chg2", size: 0x800, crc32: 0x3591B89D, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "pacheart.ch3",
        size: 0x800,
        crc32: 0xCA8C184C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacheart.ch4",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACHEART_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACHEART_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACHEART_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACHEART_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACHEART_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACHEART_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACHEART_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacheart`.
pub static PACHEART_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacheart",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Hearts)",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACHEART_REGIONS,
};

static PACMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.6e",
        size: 0x1000,
        crc32: 0xC1E6AB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6h",
        size: 0x1000,
        crc32: 0xBCDD1BEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6j",
        size: 0x1000,
        crc32: 0x817D94E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.5e",
        size: 0x1000,
        crc32: 0x0C944964,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PACMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacman`.
pub static PACMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacman",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Midway)",
    year: "1980",
    manufacturer: "Namco (Midway license)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMAN_REGIONS,
};

static PACMANF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.6e",
        size: 0x1000,
        crc32: 0xC1E6AB10,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfast.6f",
        size: 0x1000,
        crc32: 0x720DC3EE,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6h",
        size: 0x1000,
        crc32: 0xBCDD1BEB,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6j",
        size: 0x1000,
        crc32: 0x817D94E3,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMANF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.5e",
        size: 0x1000,
        crc32: 0x0C944964,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PACMANF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMANF_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMANF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanf`.
pub static PACMANF_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanf",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Midway, speedup hack)",
    year: "1980",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANF_REGIONS,
};

static PACMANFM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacfama_01.bin",
        size: 0x800,
        crc32: 0xF36E88AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_05.bin",
        size: 0x800,
        crc32: 0x618BD9B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_02.bin",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_06.bin",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_03.bin",
        size: 0x800,
        crc32: 0x6BF4F625,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_07.bin",
        size: 0x800,
        crc32: 0xA948CE83,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_04.bin",
        size: 0x800,
        crc32: 0xB6289B26,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_08.bin",
        size: 0x800,
        crc32: 0x17A88C13,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACMANFM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacfama_09.bin",
        size: 0x800,
        crc32: 0x7A7B48B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_11.bin",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_10.bin",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacfama_12.bin",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACMANFM_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-1.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pm1-4.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];

static PACMANFM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-3.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pm1-2.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];

static PACMANFM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANFM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANFM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANFM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANFM_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanfm`.
pub static PACMANFM_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanfm",
    parent: Some("puckman"),
    bios: None,
    description: "Pac Man (FAMARE S.A. bootleg of Puck Man)",
    year: "1980",
    manufacturer: "bootleg (FAMARE S.A.)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANFM_REGIONS,
};

static PACMANJPM_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "jpm1", size: 0x800, crc32: 0x2C0FA0AB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "jpm5", size: 0x800, crc32: 0xAFECA2F1, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "jpm2",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jpm6",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jpm3",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jpm7",
        size: 0x800,
        crc32: 0x93F344C5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jpm4",
        size: 0x800,
        crc32: 0x258580A2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jpm8",
        size: 0x800,
        crc32: 0xB4D7EE8C,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACMANJPM_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "jpm9", size: 0x800, crc32: 0x2066A0B7, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "jpm11",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jpm10",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "jpm12",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACMANJPM_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMANJPM_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMANJPM_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANJPM_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANJPM_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANJPM_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANJPM_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanjpm`.
pub static PACMANJPM_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanjpm",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (JPM bootleg)",
    year: "1981",
    manufacturer: "bootleg (JPM)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANJPM_REGIONS,
};

static PACMANMR_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacm.7f",
        size: 0x800,
        crc32: 0x2C0FA0AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.7l",
        size: 0x800,
        crc32: 0xAFECA2F1,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.7h",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.7m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.7j",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.7n-1",
        size: 0x800,
        crc32: 0x93F344C5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.7k",
        size: 0x800,
        crc32: 0xCD9F1FA7,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.7p",
        size: 0x800,
        crc32: 0x124D8DDF,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACMANMR_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacm-0.5e",
        size: 0x800,
        crc32: 0x3ED40275,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm-1.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm-0.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm-1.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACMANMR_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pacm.8h", size: 0x20, crc32: 0x2C3CC909, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "pacm.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMANMR_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacm.1m",
        size: 0x100,
        crc32: 0x3CB61034,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacm.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMANMR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANMR_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANMR_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANMR_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANMR_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanmr`.
pub static PACMANMR_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanmr",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Model Racing bootleg)",
    year: "1981",
    manufacturer: "bootleg (Model Racing)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANMR_REGIONS,
};

static PACMANPE_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "come1.6e",
        size: 0x800,
        crc32: 0x183D235A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come5.6k",
        size: 0x800,
        crc32: 0x2771C530,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come2.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come6.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come3.6h",
        size: 0x800,
        crc32: 0xCC92ABB1,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come7.6n",
        size: 0x800,
        crc32: 0x8810B38E,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come4.6j",
        size: 0x800,
        crc32: 0xA02CE07F,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come8.6p",
        size: 0x800,
        crc32: 0x34E9566D,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACMANPE_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "come9.5e",
        size: 0x800,
        crc32: 0x2229AB07,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come11.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come10.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "come12.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACMANPE_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-1.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-4.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMANPE_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-3.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-2.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMANPE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANPE_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANPE_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANPE_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANPE_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanpe`.
pub static PACMANPE_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanpe",
    parent: Some("puckman"),
    bios: None,
    description: "Come Come (Petaco SA bootleg of Puck Man)",
    year: "1980",
    manufacturer: "bootleg (Petaco SA)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANPE_REGIONS,
};

static PACMANSO_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm-1r.6e",
        size: 0x800,
        crc32: 0x76DBED21,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-5r.6k",
        size: 0x800,
        crc32: 0x965BB9B2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-2r.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-6r.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-3r.6h",
        size: 0x800,
        crc32: 0xA5AF382C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-7r.6n",
        size: 0x800,
        crc32: 0xA948CE83,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-4r.6j",
        size: 0x800,
        crc32: 0xCD03135A,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-8r.6p",
        size: 0x800,
        crc32: 0xFB397CED,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACMANSO_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm-9s.5e",
        size: 0x800,
        crc32: 0x2EE076D2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-11s.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-10s.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-12s.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACMANSO_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-1.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-4.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMANSO_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-3.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-2.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMANSO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANSO_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANSO_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANSO_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANSO_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanso`.
pub static PACMANSO_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanso",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (SegaSA / Sonic)",
    year: "1980",
    manufacturer: "Namco (Sonic license)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANSO_REGIONS,
};

static PACMANUG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1p.6e", size: 0x800, crc32: 0xF36E88AB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "5p.6k",
        size: 0x800,
        crc32: 0x618BD9B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "2p.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6p.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3p.6h",
        size: 0x800,
        crc32: 0x6BF4F625,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7p.6n",
        size: 0x800,
        crc32: 0xA948CE83,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4p.6j",
        size: 0x800,
        crc32: 0xB6289B26,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8p.6p",
        size: 0x800,
        crc32: 0x17A88C13,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACMANUG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "p9bfz.5e",
        size: 0x800,
        crc32: 0xDC9F2A7B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11p.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10p.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12p.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACMANUG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "sig82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmi6301-1j.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMANUG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mmi6301-1j.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mmi63s141j.3m",
        size: 0x100,
        crc32: 0xDEADC015,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMANUG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANUG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANUG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANUG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANUG_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanug`.
pub static PACMANUG_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanug",
    parent: Some("puckman"),
    bios: None,
    description: "Pac Man (U.Games bootleg of Puck Man)",
    year: "1980",
    manufacturer: "bootleg (U.Games)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANUG_REGIONS,
};

static PACMANVG_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm-1r.6e",
        size: 0x800,
        crc32: 0x76DBED21,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-5r.6k",
        size: 0x800,
        crc32: 0x965BB9B2,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-2r.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-6r.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-3r.6h",
        size: 0x800,
        crc32: 0xA5AF382C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-7r.6n",
        size: 0x800,
        crc32: 0xA948CE83,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-4r.6j",
        size: 0x800,
        crc32: 0x7C42D9BE,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-8r.6p",
        size: 0x800,
        crc32: 0x68A7300D,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACMANVG_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm-9s.5e",
        size: 0x800,
        crc32: 0x2229AB07,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-11s.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-10s.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm-12s.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACMANVG_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-1.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-4.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMANVG_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-3.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-2.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMANVG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMANVG_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMANVG_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMANVG_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMANVG_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmanvg`.
pub static PACMANVG_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmanvg",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Video Game SA bootleg)",
    year: "1980",
    manufacturer: "bootleg (Video Game SA)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMANVG_REGIONS,
};

static PACMOD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacmanh.6e",
        size: 0x1000,
        crc32: 0x3B2EC270,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacmanh.6h",
        size: 0x1000,
        crc32: 0x18811780,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacmanh.6j",
        size: 0x1000,
        crc32: 0x5C96A733,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PACMOD_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacmanh.5e",
        size: 0x1000,
        crc32: 0x299FB17A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PACMOD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACMOD_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACMOD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACMOD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACMOD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACMOD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACMOD_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacmod`.
pub static PACMOD_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacmod",
    parent: Some("puckman"),
    bios: None,
    description: "Pac-Man (Midway, harder)",
    year: "1981",
    manufacturer: "Namco (Midway license)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACMOD_REGIONS,
};

static PACUMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacuman01.bin",
        size: 0x800,
        crc32: 0xEC8C1ED8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacuman02.bin",
        size: 0x800,
        crc32: 0x40EDAF56,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacuman03.bin",
        size: 0x800,
        crc32: 0xDB4F702B,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacuman04.bin",
        size: 0x800,
        crc32: 0x28F7257D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacuman05.bin",
        size: 0x800,
        crc32: 0x212ACB41,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacuman06.bin",
        size: 0x800,
        crc32: 0xE73DD1B9,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacuman07.bin",
        size: 0x800,
        crc32: 0x908A2CB2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacuman08.bin",
        size: 0x800,
        crc32: 0xCF4BA26C,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PACUMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1chg1.bin",
        size: 0x800,
        crc32: 0x2066A0B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1chg2.bin",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1chg3.bin",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1chg4.bin",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PACUMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PACUMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PACUMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PACUMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PACUMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PACUMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PACUMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `pacuman`.
pub static PACUMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "pacuman",
    parent: Some("puckman"),
    bios: None,
    description: "Pacu-Man (Spanish bootleg of Puck Man)",
    year: "1980",
    manufacturer: "bootleg (Recreativos Franco S.A.)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PACUMAN_REGIONS,
};

static PIRANHAH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr1.cpu",
        size: 0x1000,
        crc32: 0xBC5AD024,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.6f",
        size: 0x1000,
        crc32: 0x1A6FB2D4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr3.cpu",
        size: 0x1000,
        crc32: 0x473C379D,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr4.cpu",
        size: 0x1000,
        crc32: 0x63FBF895,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PIRANHAH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pr5.cpu",
        size: 0x800,
        crc32: 0x3FC4030C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr7.cpu",
        size: 0x800,
        crc32: 0x30B9A010,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr6.cpu",
        size: 0x800,
        crc32: 0xF3E9C9D5,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pr8.cpu",
        size: 0x800,
        crc32: 0x133D720D,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PIRANHAH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PIRANHAH_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PIRANHAH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PIRANHAH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PIRANHAH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PIRANHAH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PIRANHAH_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `piranhah`.
pub static PIRANHAH_DESC: RomSetDesc = RomSetDesc {
    shortname: "piranhah",
    parent: Some("puckman"),
    bios: None,
    description: "Piranha (hack)",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PIRANHAH_REGIONS,
};

static POPEYEMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pop1.6e",
        size: 0x800,
        crc32: 0x9D027C4A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop5.6k",
        size: 0x800,
        crc32: 0x194C7189,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop2.6f",
        size: 0x800,
        crc32: 0x5BA228BB,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop6.6m",
        size: 0x800,
        crc32: 0xBAF5461E,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop3.6h",
        size: 0x800,
        crc32: 0x08419C4A,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop7.6n",
        size: 0x800,
        crc32: 0xAB74B51F,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop4.6j",
        size: 0x800,
        crc32: 0x5039B082,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop8.6p",
        size: 0x800,
        crc32: 0x931770D7,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static POPEYEMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pop9.5e",
        size: 0x800,
        crc32: 0xB569C4C1,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop11.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop10.5f",
        size: 0x800,
        crc32: 0x014FB5A4,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pop12.5j",
        size: 0x800,
        crc32: 0x21B91C64,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static POPEYEMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static POPEYEMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static POPEYEMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: POPEYEMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: POPEYEMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: POPEYEMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: POPEYEMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `popeyeman`.
pub static POPEYEMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "popeyeman",
    parent: Some("puckman"),
    bios: None,
    description: "Popeye-Man",
    year: "1981",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: POPEYEMAN_REGIONS,
};

static PUCKMAN_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1_prg1.6e",
        size: 0x800,
        crc32: 0xF36E88AB,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_prg2.6k",
        size: 0x800,
        crc32: 0x618BD9B3,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_prg3.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_prg4.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_prg5.6h",
        size: 0x800,
        crc32: 0x6BF4F625,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_prg6.6n",
        size: 0x800,
        crc32: 0xA948CE83,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_prg7.6j",
        size: 0x800,
        crc32: 0xB6289B26,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_prg8.6p",
        size: 0x800,
        crc32: 0x17A88C13,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PUCKMAN_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1_chg1.5e",
        size: 0x800,
        crc32: 0x2066A0B7,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_chg2.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_chg3.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1_chg4.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PUCKMAN_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-1.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-4.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PUCKMAN_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm1-3.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm1-2.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PUCKMAN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PUCKMAN_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PUCKMAN_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PUCKMAN_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PUCKMAN_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `puckman`.
pub static PUCKMAN_DESC: RomSetDesc = RomSetDesc {
    shortname: "puckman",
    parent: None,
    bios: None,
    description: "Puck Man (Japan, set 1)",
    year: "1980",
    manufacturer: "Namco",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUCKMAN_REGIONS,
};

static PUCKMANA_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.6e", size: 0x800, crc32: 0x2C0FA0AB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "5.6k", size: 0x800, crc32: 0xAFECA2F1, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "2.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "3.6h",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.6n",
        size: 0x800,
        crc32: 0x93F344C5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.6j",
        size: 0x800,
        crc32: 0xBED4A077,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.6p",
        size: 0x800,
        crc32: 0x800BE41E,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PUCKMANA_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9a.5e", size: 0x800, crc32: 0x35DE2118, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "11.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "10.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PUCKMANA_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "mb7051.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PUCKMANA_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "6301.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6301.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PUCKMANA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PUCKMANA_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PUCKMANA_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PUCKMANA_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PUCKMANA_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `puckmana`.
pub static PUCKMANA_DESC: RomSetDesc = RomSetDesc {
    shortname: "puckmana",
    parent: Some("puckman"),
    bios: None,
    description: "Puck Man (Alca bootleg)",
    year: "1980",
    manufacturer: "bootleg (Alca)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUCKMANA_REGIONS,
};

static PUCKMANB_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "namcopac.6e",
        size: 0x1000,
        crc32: 0xFEE263B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "namcopac.6f",
        size: 0x1000,
        crc32: 0x39D1FC83,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "namcopac.6h",
        size: 0x1000,
        crc32: 0x02083B03,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "namcopac.6j",
        size: 0x1000,
        crc32: 0x7A36FE55,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PUCKMANB_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.5e",
        size: 0x1000,
        crc32: 0x0C944964,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PUCKMANB_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PUCKMANB_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PUCKMANB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PUCKMANB_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PUCKMANB_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PUCKMANB_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PUCKMANB_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `puckmanb`.
pub static PUCKMANB_DESC: RomSetDesc = RomSetDesc {
    shortname: "puckmanb",
    parent: Some("puckman"),
    bios: None,
    description: "Puck Man (bootleg, set 1)",
    year: "1980",
    manufacturer: "bootleg",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUCKMANB_REGIONS,
};

static PUCKMANB3_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "1.6e", size: 0x800, crc32: 0x2C0FA0AB, offset: 0x0, flags: RomFlags::NONE },
    RomEntry { name: "2.6k", size: 0x800, crc32: 0xAFECA2F1, offset: 0x800, flags: RomFlags::NONE },
    RomEntry {
        name: "3.6f",
        size: 0x800,
        crc32: 0x7D177853,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "4.6m",
        size: 0x800,
        crc32: 0xD3E8914C,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "5.6h",
        size: 0x800,
        crc32: 0x9045A44C,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "6.6n",
        size: 0x800,
        crc32: 0x93F344C5,
        offset: 0x2800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "7.6j",
        size: 0x800,
        crc32: 0x727EA0E9,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "8.6p",
        size: 0x800,
        crc32: 0x64CF4FD2,
        offset: 0x3800,
        flags: RomFlags::NONE,
    },
];

static PUCKMANB3_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "9.5e", size: 0x800, crc32: 0x2229AB07, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "10.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "11.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "12.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PUCKMANB3_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "prom.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::BAD_DUMP,
    },
];

static PUCKMANB3_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "prom.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "prom.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::BAD_DUMP,
    },
];

static PUCKMANB3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PUCKMANB3_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PUCKMANB3_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PUCKMANB3_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PUCKMANB3_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `puckmanb3`.
pub static PUCKMANB3_DESC: RomSetDesc = RomSetDesc {
    shortname: "puckmanb3",
    parent: Some("puckman"),
    bios: None,
    description: "Puck Man (bootleg, set 3)",
    year: "1981",
    manufacturer: "bootleg",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUCKMANB3_REGIONS,
};

static PUCKMANF_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "namcopac.6e",
        size: 0x1000,
        crc32: 0xFEE263B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "nampfast.6f",
        size: 0x1000,
        crc32: 0x51B38DB9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "namcopac.6h",
        size: 0x1000,
        crc32: 0x02083B03,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "namcopac.6j",
        size: 0x1000,
        crc32: 0x7A36FE55,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PUCKMANF_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.5e",
        size: 0x1000,
        crc32: 0x0C944964,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PUCKMANF_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PUCKMANF_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PUCKMANF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PUCKMANF_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PUCKMANF_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PUCKMANF_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PUCKMANF_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `puckmanf`.
pub static PUCKMANF_DESC: RomSetDesc = RomSetDesc {
    shortname: "puckmanf",
    parent: Some("puckman"),
    bios: None,
    description: "Puck Man (speedup hack)",
    year: "1980",
    manufacturer: "hack",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUCKMANF_REGIONS,
};

static PUCKMANH_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pm01.6e",
        size: 0x1000,
        crc32: 0x5FE8610A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm02.6f",
        size: 0x1000,
        crc32: 0x61D38C6C,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm03.6h",
        size: 0x1000,
        crc32: 0x4E7EF99F,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm04.6j",
        size: 0x1000,
        crc32: 0x8939DDD2,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PUCKMANH_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry { name: "pm9.5e", size: 0x800, crc32: 0x2229AB07, offset: 0x0, flags: RomFlags::NONE },
    RomEntry {
        name: "pm11.5h",
        size: 0x800,
        crc32: 0x3591B89D,
        offset: 0x800,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm10.5f",
        size: 0x800,
        crc32: 0x9E39323A,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pm12.5j",
        size: 0x800,
        crc32: 0x1B1D9096,
        offset: 0x1800,
        flags: RomFlags::NONE,
    },
];

static PUCKMANH_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PUCKMANH_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PUCKMANH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PUCKMANH_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PUCKMANH_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PUCKMANH_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PUCKMANH_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `puckmanh`.
pub static PUCKMANH_DESC: RomSetDesc = RomSetDesc {
    shortname: "puckmanh",
    parent: Some("puckman"),
    bios: None,
    description: "Puck Man (bootleg, set 2)",
    year: "1980",
    manufacturer: "bootleg (Falcom?)",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUCKMANH_REGIONS,
};

static PUCKMOD_REG_0_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "namcopac.6e",
        size: 0x1000,
        crc32: 0xFEE263B3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "namcopac.6f",
        size: 0x1000,
        crc32: 0x39D1FC83,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "namcopac.6h",
        size: 0x1000,
        crc32: 0x02083B03,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "npacmod.6j",
        size: 0x1000,
        crc32: 0x7D98D5F5,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];

static PUCKMOD_REG_1_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "pacman.5e",
        size: 0x1000,
        crc32: 0x0C944964,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pacman.5f",
        size: 0x1000,
        crc32: 0x958FEDF9,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
];

static PUCKMOD_REG_2_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s123.7f",
        size: 0x20,
        crc32: 0x2FC650BD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.4a",
        size: 0x100,
        crc32: 0x3EB3A8E4,
        offset: 0x20,
        flags: RomFlags::NONE,
    },
];

static PUCKMOD_REG_3_ENTRIES: &[RomEntry] = &[
    RomEntry {
        name: "82s126.1m",
        size: 0x100,
        crc32: 0xA9CC86BF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "82s126.3m",
        size: 0x100,
        crc32: 0x77245B66,
        offset: 0x100,
        flags: RomFlags::NONE,
    },
];

static PUCKMOD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: PUCKMOD_REG_0_ENTRIES,
    },
    RomRegionDesc {
        name: "gfx1",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: PUCKMOD_REG_1_ENTRIES,
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x120,
        fill_byte: 0x00,
        entries: PUCKMOD_REG_2_ENTRIES,
    },
    RomRegionDesc {
        name: "namco",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: PUCKMOD_REG_3_ENTRIES,
    },
];

/// ROM set descriptor for `puckmod`.
pub static PUCKMOD_DESC: RomSetDesc = RomSetDesc {
    shortname: "puckmod",
    parent: Some("puckman"),
    bios: None,
    description: "Puck Man (Japan, set 2)",
    year: "1981",
    manufacturer: "Namco",
    driver_id: "pacman",
    screen: ScreenSpec {
        width: 288,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 0,
    uses_pointer: false,
    uses_analog: false,
    regions: PUCKMOD_REGIONS,
};

/// All registered ROM sets in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &BARACUDA_DESC,
    &BUCANER_DESC,
    &BUCANERA_DESC,
    &CROCKMAN_DESC,
    &CROCKMNF_DESC,
    &CTRPLLRP_DESC,
    &HANGLY_DESC,
    &HANGLY2_DESC,
    &HANGLY3_DESC,
    &JOYMAN_DESC,
    &MSHEARTB_DESC,
    &MSPACMAB_DESC,
    &MSPACMAB2_DESC,
    &MSPACMAB4_DESC,
    &MSPACMAN_DESC,
    &MSPACMANE_DESC,
    &MSPACMANE2_DESC,
    &MSPACMANLAI_DESC,
    &MSPACMAT_DESC,
    &MSPACMBMC_DESC,
    &MSPACMNF_DESC,
    &MSPACPLS_DESC,
    &NEWPUC2_DESC,
    &NEWPUC2B_DESC,
    &NEWPUCKX_DESC,
    &PACGAL_DESC,
    &PACHEART_DESC,
    &PACMAN_DESC,
    &PACMANF_DESC,
    &PACMANFM_DESC,
    &PACMANJPM_DESC,
    &PACMANMR_DESC,
    &PACMANPE_DESC,
    &PACMANSO_DESC,
    &PACMANUG_DESC,
    &PACMANVG_DESC,
    &PACMOD_DESC,
    &PACUMAN_DESC,
    &PIRANHAH_DESC,
    &POPEYEMAN_DESC,
    &PUCKMAN_DESC,
    &PUCKMANA_DESC,
    &PUCKMANB_DESC,
    &PUCKMANB3_DESC,
    &PUCKMANF_DESC,
    &PUCKMANH_DESC,
    &PUCKMOD_DESC,
];
