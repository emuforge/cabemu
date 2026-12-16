//! Static ROM set descriptors for the DECO Cassette System (`decocass`)
//! hardware family (56 playable sets from audited MAME `mame0289`
//! `src/mame/dataeast/decocass.cpp`, `GPL-2.0+`).
//!
//! All cassette games boot through our clean-room DECO Cassette loader HLE
//! with zero external `decocass.zip` BIOS requirement.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::decocass::DRIVER_ID;

const DECOCASS_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0);

const SCREEN_256X240: ScreenSpec = ScreenSpec {
    width: 256,
    height: 240,
    refresh_hz: DECOCASS_REFRESH_HZ,
    orientation: Orientation::Rotate270,
};

// --- ctsttape (Test Tape (DECO Cassette) (US)) ---

static CTSTTAPE_DONGLE: &[RomEntry] = &[RomEntry {
    name: "de-0061.pro",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTSTTAPE_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "testtape.cas",
    size: 0x2000,
    crc32: 0x4f9d_8efb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTSTTAPE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CTSTTAPE_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTSTTAPE_CASSETTE,
    },
];
/// ROM set descriptor for `ctsttape`.
pub static ROM_CTSTTAPE: RomSetDesc = RomSetDesc {
    shortname: "ctsttape",
    description: "Test Tape (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CTSTTAPE_REGIONS,
};

// --- chwy (Highway Chase (DECO Cassette) (US)) ---

static CHWY_DONGLE: &[RomEntry] = &[RomEntry {
    name: "chwy.pro",
    size: 0x0020,
    crc32: 0x2fae_678e,
    offset: 0x0000,
    flags: RomFlags::BAD_DUMP,
}];
static CHWY_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "chwy.cas",
    size: 0x8000,
    crc32: 0x68a4_8064,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CHWY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CHWY_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CHWY_CASSETTE,
    },
];
/// ROM set descriptor for `chwy`.
pub static ROM_CHWY: RomSetDesc = RomSetDesc {
    shortname: "chwy",
    description: "Highway Chase (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1980",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CHWY_REGIONS,
};

// --- cmanhat (Manhattan (DECO Cassette) (Japan)) ---

static CMANHAT_DONGLE: &[RomEntry] = &[RomEntry {
    name: "manhattan.pro",
    size: 0x0020,
    crc32: 0x1bc9_fccb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CMANHAT_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "manhattan.cas",
    size: 0x6000,
    crc32: 0x92da_e2b1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CMANHAT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CMANHAT_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CMANHAT_CASSETTE,
    },
];
/// ROM set descriptor for `cmanhat`.
pub static ROM_CMANHAT: RomSetDesc = RomSetDesc {
    shortname: "cmanhat",
    description: "Manhattan (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CMANHAT_REGIONS,
};

// --- cterrani (Terranean (DECO Cassette) (US)) ---

static CTERRANI_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1040.dgl",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTERRANI_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1040.cas",
    size: 0x8000,
    crc32: 0xeb71_adbc,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTERRANI_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CTERRANI_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTERRANI_CASSETTE,
    },
];
/// ROM set descriptor for `cterrani`.
pub static ROM_CTERRANI: RomSetDesc = RomSetDesc {
    shortname: "cterrani",
    description: "Terranean (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CTERRANI_REGIONS,
};

// --- cnebula (Nebula (DECO Cassette) (UK)) ---

static CNEBULA_DONGLE: &[RomEntry] = &[RomEntry {
    name: "nebula2.pro",
    size: 0x0020,
    crc32: 0x75ca_e001,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CNEBULA_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "nebula2.cas",
    size: 0x5c00,
    crc32: 0xaaac_39e6,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CNEBULA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CNEBULA_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CNEBULA_CASSETTE,
    },
];
/// ROM set descriptor for `cnebula`.
pub static ROM_CNEBULA: RomSetDesc = RomSetDesc {
    shortname: "cnebula",
    description: "Nebula (DECO Cassette) (UK)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CNEBULA_REGIONS,
};

// --- castfant (Astro Fantasia (DECO Cassette) (US)) ---

static CASTFANT_DONGLE: &[RomEntry] = &[RomEntry {
    name: "de-0061.pro",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CASTFANT_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "castfant.cas",
    size: 0x8000,
    crc32: 0x6d77_d1b5,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CASTFANT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CASTFANT_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CASTFANT_CASSETTE,
    },
];
/// ROM set descriptor for `castfant`.
pub static ROM_CASTFANT: RomSetDesc = RomSetDesc {
    shortname: "castfant",
    description: "Astro Fantasia (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CASTFANT_REGIONS,
};

// --- ctower (The Tower (DECO Cassette) (Europe)) ---

static CTOWER_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "ctower.cas",
    size: 0x6900,
    crc32: 0x94ad_1dd6,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTOWER_DONGLE: &[RomEntry] = &[RomEntry {
    name: "ctower.pro",
    size: 0x0020,
    crc32: 0x32e9_dcd7,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTOWER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTOWER_CASSETTE,
    },
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CTOWER_DONGLE },
];
/// ROM set descriptor for `ctower`.
pub static ROM_CTOWER: RomSetDesc = RomSetDesc {
    shortname: "ctower",
    description: "The Tower (DECO Cassette) (Europe)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CTOWER_REGIONS,
};

// --- csuperas (Super Astro Fighter (DECO Cassette) (US)) ---

static CSUPERAS_DONGLE: &[RomEntry] = &[RomEntry {
    name: "de-0061.pro",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSUPERAS_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "csuperas.cas",
    size: 0x8000,
    crc32: 0xfabc_d07f,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSUPERAS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CSUPERAS_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CSUPERAS_CASSETTE,
    },
];
/// ROM set descriptor for `csuperas`.
pub static ROM_CSUPERAS: RomSetDesc = RomSetDesc {
    shortname: "csuperas",
    description: "Super Astro Fighter (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CSUPERAS_REGIONS,
};

// --- cocean1a (Ocean to Ocean (Medal) (DECO Cassette MD) (No.10/Ver.1,Japan)) ---

static COCEAN1A_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1101-a-0.cas",
    size: 0x3e00,
    crc32: 0xdb8a_b848,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static COCEAN1A_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1100-a.rom",
    size: 0x0020,
    crc32: 0x1bc9_fccb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static COCEAN1A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: COCEAN1A_CASSETTE,
    },
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: COCEAN1A_DONGLE },
];
/// ROM set descriptor for `cocean1a`.
pub static ROM_COCEAN1A: RomSetDesc = RomSetDesc {
    shortname: "cocean1a",
    description: "Ocean to Ocean (Medal) (DECO Cassette MD) (No.10/Ver.1,Japan)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: COCEAN1A_REGIONS,
};

// --- cocean6b (Ocean to Ocean (Medal) (DECO Cassette MD) (No.10/Ver.6,US)) ---

static COCEAN6B_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1106-b-0.cas",
    size: 0x4500,
    crc32: 0xfa6f_fc95,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static COCEAN6B_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1100-b.rom",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static COCEAN6B_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: COCEAN6B_CASSETTE,
    },
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: COCEAN6B_DONGLE },
];
/// ROM set descriptor for `cocean6b`.
pub static ROM_COCEAN6B: RomSetDesc = RomSetDesc {
    shortname: "cocean6b",
    description: "Ocean to Ocean (Medal) (DECO Cassette MD) (No.10/Ver.6,US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: Some("cocean1a"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: COCEAN6B_REGIONS,
};

// --- clocknch (Lock'n'Chase (DECO Cassette) (US)) ---

static CLOCKNCH_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1110_b.dgl",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLOCKNCH_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "clocknch.cas",
    size: 0x8000,
    crc32: 0xc9d1_63a4,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLOCKNCH_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CLOCKNCH_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CLOCKNCH_CASSETTE,
    },
];
/// ROM set descriptor for `clocknch`.
pub static ROM_CLOCKNCH: RomSetDesc = RomSetDesc {
    shortname: "clocknch",
    description: "Lock'n'Chase (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CLOCKNCH_REGIONS,
};

// --- clocknchj (Lock'n'Chase (DECO Cassette) (Japan)) ---

static CLOCKNCHJ_DONGLE: &[RomEntry] = &[RomEntry {
    name: "a-0061.dgl",
    size: 0x0020,
    crc32: 0x1bc9_fccb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLOCKNCHJ_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1111-a-0.bin",
    size: 0x6300,
    crc32: 0x9753_e815,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLOCKNCHJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x0020,
        fill_byte: 0x00,
        entries: CLOCKNCHJ_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CLOCKNCHJ_CASSETTE,
    },
];
/// ROM set descriptor for `clocknchj`.
pub static ROM_CLOCKNCHJ: RomSetDesc = RomSetDesc {
    shortname: "clocknchj",
    description: "Lock'n'Chase (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: Some("clocknch"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CLOCKNCHJ_REGIONS,
};

// --- cfboy0a1 (Flash Boy (vertical) (DECO Cassette MD) (No.12/Ver.0/Set.1,Japan)) ---

static CFBOY0A1_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1120-a-1.cas",
    size: 0x6a00,
    crc32: 0xc674_6dc0,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CFBOY0A1_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1120-a.rom",
    size: 0x0020,
    crc32: 0x1bc9_fccb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CFBOY0A1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CFBOY0A1_CASSETTE,
    },
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CFBOY0A1_DONGLE },
];
/// ROM set descriptor for `cfboy0a1`.
pub static ROM_CFBOY0A1: RomSetDesc = RomSetDesc {
    shortname: "cfboy0a1",
    description: "Flash Boy (vertical) (DECO Cassette MD) (No.12/Ver.0/Set.1,Japan)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CFBOY0A1_REGIONS,
};

// --- cprogolf (Tournament Pro Golf (DECO Cassette) (US)) ---

static CPROGOLF_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1130_b.dgl",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROGOLF_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1130_9b.cas",
    size: 0x8000,
    crc32: 0x0212_3cd1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROGOLF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CPROGOLF_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPROGOLF_CASSETTE,
    },
];
/// ROM set descriptor for `cprogolf`.
pub static ROM_CPROGOLF: RomSetDesc = RomSetDesc {
    shortname: "cprogolf",
    description: "Tournament Pro Golf (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPROGOLF_REGIONS,
};

// --- cprogolfj (Tournament Pro Golf (DECO Cassette) (Japan)) ---

static CPROGOLFJ_DONGLE: &[RomEntry] = &[RomEntry {
    name: "a-0061.dgl",
    size: 0x0020,
    crc32: 0x1bc9_fccb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROGOLFJ_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-113_a.cas",
    size: 0x8000,
    crc32: 0x8408_248f,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROGOLFJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x0020,
        fill_byte: 0x00,
        entries: CPROGOLFJ_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPROGOLFJ_CASSETTE,
    },
];
/// ROM set descriptor for `cprogolfj`.
pub static ROM_CPROGOLFJ: RomSetDesc = RomSetDesc {
    shortname: "cprogolfj",
    description: "Tournament Pro Golf (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: Some("cprogolf"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPROGOLFJ_REGIONS,
};

// --- cdsteljn (DS Telejan (DECO Cassette) (Japan)) ---

static CDSTELJN_DONGLE: &[RomEntry] = &[RomEntry {
    name: "a-0061.dgl",
    size: 0x0020,
    crc32: 0x1bc9_fccb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CDSTELJN_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1144-a3.cas",
    size: 0x7300,
    crc32: 0x1336_a912,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CDSTELJN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CDSTELJN_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CDSTELJN_CASSETTE,
    },
];
/// ROM set descriptor for `cdsteljn`.
pub static ROM_CDSTELJN: RomSetDesc = RomSetDesc {
    shortname: "cdsteljn",
    description: "DS Telejan (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CDSTELJN_REGIONS,
};

// --- cluckypo (Lucky Poker (DECO Cassette) (US)) ---

static CLUCKYPO_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1150_b.dgl",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLUCKYPO_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cluckypo.cas",
    size: 0x8000,
    crc32: 0x2070_c243,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLUCKYPO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CLUCKYPO_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CLUCKYPO_CASSETTE,
    },
];
/// ROM set descriptor for `cluckypo`.
pub static ROM_CLUCKYPO: RomSetDesc = RomSetDesc {
    shortname: "cluckypo",
    description: "Lucky Poker (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CLUCKYPO_REGIONS,
};

// --- ctisland (Treasure Island (DECO Cassette) (US) (set 1)) ---

static CTISLAND_DONGLE: &[RomEntry] = &[RomEntry {
    name: "de-0061.pro",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTISLAND_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "ctisland.cas",
    size: 0x8000,
    crc32: 0x3f63_b8f8,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTISLAND_USER3: &[RomEntry] = &[
    RomEntry {
        name: "deco-ti.x1",
        size: 0x1000,
        crc32: 0xa7f8_aeba,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x2",
        size: 0x1000,
        crc32: 0x2a0d_3c91,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x3",
        size: 0x1000,
        crc32: 0x3a26_b97c,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x4",
        size: 0x1000,
        crc32: 0x1cbe_43de,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CTISLAND_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CTISLAND_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTISLAND_CASSETTE,
    },
    RomRegionDesc { name: "user3", total_size: 0xa000, fill_byte: 0x00, entries: CTISLAND_USER3 },
];
/// ROM set descriptor for `ctisland`.
pub static ROM_CTISLAND: RomSetDesc = RomSetDesc {
    shortname: "ctisland",
    description: "Treasure Island (DECO Cassette) (US) (set 1)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CTISLAND_REGIONS,
};

// --- ctisland2 (Treasure Island (DECO Cassette) (US) (set 2)) ---

static CTISLAND2_DONGLE: &[RomEntry] = &[RomEntry {
    name: "de-0061.pro",
    size: 0x0020,
    crc32: 0xe09a_e5de,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTISLAND2_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "ctislnd2.cas",
    size: 0x8000,
    crc32: 0x2854_b4c0,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTISLAND2_USER3: &[RomEntry] = &[
    RomEntry {
        name: "deco-ti.x1",
        size: 0x1000,
        crc32: 0xa7f8_aeba,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x2",
        size: 0x1000,
        crc32: 0x2a0d_3c91,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x3",
        size: 0x1000,
        crc32: 0x3a26_b97c,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x4",
        size: 0x1000,
        crc32: 0x1cbe_43de,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CTISLAND2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x0020,
        fill_byte: 0x00,
        entries: CTISLAND2_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTISLAND2_CASSETTE,
    },
    RomRegionDesc { name: "user3", total_size: 0xa000, fill_byte: 0x00, entries: CTISLAND2_USER3 },
];
/// ROM set descriptor for `ctisland2`.
pub static ROM_CTISLAND2: RomSetDesc = RomSetDesc {
    shortname: "ctisland2",
    description: "Treasure Island (DECO Cassette) (US) (set 2)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: Some("ctisland"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CTISLAND2_REGIONS,
};

// --- ctisland3 (Treasure Island (DECO Cassette) (Europe?)) ---

static CTISLAND3_DONGLE: &[RomEntry] = &[RomEntry {
    name: "ctisland3.pro",
    size: 0x0020,
    crc32: 0xb87b_56a7,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTISLAND3_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "ctislnd3.cas",
    size: 0x8000,
    crc32: 0x4546_4e1e,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTISLAND3_USER3: &[RomEntry] = &[
    RomEntry {
        name: "deco-ti.x1",
        size: 0x1000,
        crc32: 0xa7f8_aeba,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x2",
        size: 0x1000,
        crc32: 0x2a0d_3c91,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x3",
        size: 0x1000,
        crc32: 0x3a26_b97c,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "deco-ti.x4",
        size: 0x1000,
        crc32: 0x1cbe_43de,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
];
static CTISLAND3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x0020,
        fill_byte: 0x00,
        entries: CTISLAND3_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTISLAND3_CASSETTE,
    },
    RomRegionDesc { name: "user3", total_size: 0xa000, fill_byte: 0x00, entries: CTISLAND3_USER3 },
];
/// ROM set descriptor for `ctisland3`.
pub static ROM_CTISLAND3: RomSetDesc = RomSetDesc {
    shortname: "ctisland3",
    description: "Treasure Island (DECO Cassette) (Europe?)",
    manufacturer: "Data East Corporation",
    year: "1981",
    parent: Some("ctisland"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CTISLAND3_REGIONS,
};

// --- cexplore (Explorer (DECO Cassette) (US)) ---

static CEXPLORE_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1180_b.dgl",
    size: 0x0020,
    crc32: 0xc7a9_ac8f,
    offset: 0x0000,
    flags: RomFlags::BAD_DUMP,
}];
static CEXPLORE_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cexplore.cas",
    size: 0x8000,
    crc32: 0xfae4_9c66,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CEXPLORE_USER3: &[RomEntry] = &[
    RomEntry {
        name: "x1_made_in_japan_18.x1",
        size: 0x1000,
        crc32: 0xf2ca_58f0,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x2_made_in_japan_18.x2",
        size: 0x1000,
        crc32: 0x75d9_99bf,
        offset: 0x1000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x3_made_in_japan_18.x3",
        size: 0x1000,
        crc32: 0x9415_39c6,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x4_made_in_japan_18.x4",
        size: 0x1000,
        crc32: 0x7338_8544,
        offset: 0x3000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "x5_made_in_japan_18.x5",
        size: 0x1000,
        crc32: 0xb406_99c5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y1_made_in_japan_18.y1",
        size: 0x1000,
        crc32: 0xd887_dc50,
        offset: 0x5000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y2_made_in_japan_18.y2",
        size: 0x1000,
        crc32: 0xfe32_5d0d,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y3_made_in_japan_18.y3",
        size: 0x1000,
        crc32: 0x7a78_7ecf,
        offset: 0x7000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y4_made_in_japan_18.y4",
        size: 0x1000,
        crc32: 0xac30_e8c7,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "y5_made_in_japan_18.y5",
        size: 0x1000,
        crc32: 0x0a6b_8f03,
        offset: 0x9000,
        flags: RomFlags::NONE,
    },
];
static CEXPLORE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0020, fill_byte: 0x00, entries: CEXPLORE_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CEXPLORE_CASSETTE,
    },
    RomRegionDesc { name: "user3", total_size: 0xa000, fill_byte: 0x00, entries: CEXPLORE_USER3 },
];
/// ROM set descriptor for `cexplore`.
pub static ROM_CEXPLORE: RomSetDesc = RomSetDesc {
    shortname: "cexplore",
    description: "Explorer (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CEXPLORE_REGIONS,
};

// --- cdiscon1 (Disco No.1 (DECO Cassette) (US)) ---

static CDISCON1_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1190_b.dgl",
    size: 0x0800,
    crc32: 0x0f79_3fab,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CDISCON1_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cdiscon1.cas",
    size: 0x8000,
    crc32: 0x1429_a397,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CDISCON1_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0800, fill_byte: 0x00, entries: CDISCON1_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CDISCON1_CASSETTE,
    },
];
/// ROM set descriptor for `cdiscon1`.
pub static ROM_CDISCON1: RomSetDesc = RomSetDesc {
    shortname: "cdiscon1",
    description: "Disco No.1 (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CDISCON1_REGIONS,
};

// --- csweetht (Sweet Heart (DECO Cassette) (US)) ---

static CSWEETHT_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cdiscon1.pro",
    size: 0x0800,
    crc32: 0x0f79_3fab,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSWEETHT_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "csweetht.cas",
    size: 0x8000,
    crc32: 0x175e_f706,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSWEETHT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0800, fill_byte: 0x00, entries: CSWEETHT_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CSWEETHT_CASSETTE,
    },
];
/// ROM set descriptor for `csweetht`.
pub static ROM_CSWEETHT: RomSetDesc = RomSetDesc {
    shortname: "csweetht",
    description: "Sweet Heart (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: Some("cdiscon1"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CSWEETHT_REGIONS,
};

// --- ctornado (Tornado (DECO Cassette) (US)) ---

static CTORNADO_DONGLE: &[RomEntry] = &[RomEntry {
    name: "ctornado.pro",
    size: 0x0800,
    crc32: 0xc9a9_1697,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTORNADO_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "ctornado.cas",
    size: 0x8000,
    crc32: 0xe4e3_6ce0,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CTORNADO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0800, fill_byte: 0x00, entries: CTORNADO_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CTORNADO_CASSETTE,
    },
];
/// ROM set descriptor for `ctornado`.
pub static ROM_CTORNADO: RomSetDesc = RomSetDesc {
    shortname: "ctornado",
    description: "Tornado (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CTORNADO_REGIONS,
};

// --- cmissnx (Mission-X (DECO Cassette) (US)) ---

static CMISSNX_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-121_b.dgl",
    size: 0x0800,
    crc32: 0x8a41_c071,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CMISSNX_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cmissnx.cas",
    size: 0x8000,
    crc32: 0x3a09_4e11,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CMISSNX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0800, fill_byte: 0x00, entries: CMISSNX_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CMISSNX_CASSETTE,
    },
];
/// ROM set descriptor for `cmissnx`.
pub static ROM_CMISSNX: RomSetDesc = RomSetDesc {
    shortname: "cmissnx",
    description: "Mission-X (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CMISSNX_REGIONS,
};

// --- cptennis (Pro Tennis (DECO Cassette) (US)) ---

static CPTENNIS_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cptennis.pro",
    size: 0x0800,
    crc32: 0x59b8_cede,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPTENNIS_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cptennis.cas",
    size: 0x8000,
    crc32: 0x6bb2_57fe,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPTENNIS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x0800, fill_byte: 0x00, entries: CPTENNIS_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPTENNIS_CASSETTE,
    },
];
/// ROM set descriptor for `cptennis`.
pub static ROM_CPTENNIS: RomSetDesc = RomSetDesc {
    shortname: "cptennis",
    description: "Pro Tennis (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPTENNIS_REGIONS,
};

// --- cptennisj (Pro Tennis (DECO Cassette) (Japan)) ---

static CPTENNISJ_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1220-a-0.rom",
    size: 0x0800,
    crc32: 0x1c60_3239,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPTENNISJ_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1222-a-0.bin",
    size: 0x6a00,
    crc32: 0xee29_eba7,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPTENNISJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x0800,
        fill_byte: 0x00,
        entries: CPTENNISJ_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPTENNISJ_CASSETTE,
    },
];
/// ROM set descriptor for `cptennisj`.
pub static ROM_CPTENNISJ: RomSetDesc = RomSetDesc {
    shortname: "cptennisj",
    description: "Pro Tennis (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: Some("cptennis"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPTENNISJ_REGIONS,
};

// --- cprogolf18 (18 Challenge Pro Golf (DECO Cassette) (Japan)) ---

static CPROGOLF18_DONGLE: &[RomEntry] = &[RomEntry {
    name: "de-0061-a-0.rom",
    size: 0x0020,
    crc32: 0x1bc9_fccb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROGOLF18_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "progolf18.cas",
    size: 0x6700,
    crc32: 0x3024_396c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROGOLF18_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x0020,
        fill_byte: 0x00,
        entries: CPROGOLF18_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPROGOLF18_CASSETTE,
    },
];
/// ROM set descriptor for `cprogolf18`.
pub static ROM_CPROGOLF18: RomSetDesc = RomSetDesc {
    shortname: "cprogolf18",
    description: "18 Challenge Pro Golf (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: Some("cprogolf"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPROGOLF18_REGIONS,
};

// --- cadanglr (Angler Dangler (DECO Cassette) (US)) ---

static CADANGLR_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1250-a-0.dgl",
    size: 0x1000,
    crc32: 0x92a3_b387,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CADANGLR_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1255-b-0.cas",
    size: 0x7400,
    crc32: 0xeb98_5257,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CADANGLR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CADANGLR_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CADANGLR_CASSETTE,
    },
];
/// ROM set descriptor for `cadanglr`.
pub static ROM_CADANGLR: RomSetDesc = RomSetDesc {
    shortname: "cadanglr",
    description: "Angler Dangler (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CADANGLR_REGIONS,
};

// --- cfishing (Fishing (DECO Cassette) (Japan)) ---

static CFISHING_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-1250-a-0.dgl",
    size: 0x1000,
    crc32: 0x92a3_b387,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CFISHING_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-1250-a-0.cas",
    size: 0x7500,
    crc32: 0xd4a1_6425,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CFISHING_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CFISHING_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CFISHING_CASSETTE,
    },
];
/// ROM set descriptor for `cfishing`.
pub static ROM_CFISHING: RomSetDesc = RomSetDesc {
    shortname: "cfishing",
    description: "Fishing (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: Some("cadanglr"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CFISHING_REGIONS,
};

// --- cbtime (Burger Time (DECO Cassette) (US)) ---

static CBTIME_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-126_b.dgl",
    size: 0x1000,
    crc32: 0x25be_c0f0,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBTIME_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-126_7b.cas",
    size: 0x8000,
    crc32: 0x56d7_dc58,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBTIME_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CBTIME_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CBTIME_CASSETTE,
    },
];
/// ROM set descriptor for `cbtime`.
pub static ROM_CBTIME: RomSetDesc = RomSetDesc {
    shortname: "cbtime",
    description: "Burger Time (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CBTIME_REGIONS,
};

// --- chamburger (Hamburger (DECO Cassette) (Japan)) ---

static CHAMBURGER_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-126_a.dgl",
    size: 0x1000,
    crc32: 0x25be_c0f0,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CHAMBURGER_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-126_a.cas",
    size: 0x8000,
    crc32: 0x334f_b987,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CHAMBURGER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CHAMBURGER_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CHAMBURGER_CASSETTE,
    },
];
/// ROM set descriptor for `chamburger`.
pub static ROM_CHAMBURGER: RomSetDesc = RomSetDesc {
    shortname: "chamburger",
    description: "Hamburger (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: Some("cbtime"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CHAMBURGER_REGIONS,
};

// --- cburnrub (Burnin' Rubber (DECO Cassette) (US) (set 1)) ---

static CBURNRUB_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-127_b.pro",
    size: 0x1000,
    crc32: 0x9f39_6832,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBURNRUB_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cburnrub.cas",
    size: 0x8000,
    crc32: 0x4528_ac22,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBURNRUB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CBURNRUB_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CBURNRUB_CASSETTE,
    },
];
/// ROM set descriptor for `cburnrub`.
pub static ROM_CBURNRUB: RomSetDesc = RomSetDesc {
    shortname: "cburnrub",
    description: "Burnin' Rubber (DECO Cassette) (US) (set 1)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CBURNRUB_REGIONS,
};

// --- cburnrub2 (Burnin' Rubber (DECO Cassette) (US) (set 2)) ---

static CBURNRUB2_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-127_b.pro",
    size: 0x1000,
    crc32: 0x9f39_6832,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBURNRUB2_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cburnrb2.cas",
    size: 0x8000,
    crc32: 0x84a9_ed66,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBURNRUB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CBURNRUB2_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CBURNRUB2_CASSETTE,
    },
];
/// ROM set descriptor for `cburnrub2`.
pub static ROM_CBURNRUB2: RomSetDesc = RomSetDesc {
    shortname: "cburnrub2",
    description: "Burnin' Rubber (DECO Cassette) (US) (set 2)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: Some("cburnrub"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CBURNRUB2_REGIONS,
};

// --- cbnj (Bump 'n' Jump (DECO Cassette) (US)) ---

static CBNJ_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-127_b.pro",
    size: 0x1000,
    crc32: 0x9f39_6832,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBNJ_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cbnj.cas",
    size: 0x8000,
    crc32: 0xeed4_1560,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBNJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CBNJ_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CBNJ_CASSETTE,
    },
];
/// ROM set descriptor for `cbnj`.
pub static ROM_CBNJ: RomSetDesc = RomSetDesc {
    shortname: "cbnj",
    description: "Bump 'n' Jump (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1982",
    parent: Some("cburnrub"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CBNJ_REGIONS,
};

// --- cgraplop (Cluster Buster (DECO Cassette) (US)) ---

static CGRAPLOP_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cgraplop.pro",
    size: 0x1000,
    crc32: 0xee93_787d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CGRAPLOP_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cgraplop.cas",
    size: 0x8000,
    crc32: 0xd2c1_c1bb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CGRAPLOP_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CGRAPLOP_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CGRAPLOP_CASSETTE,
    },
];
/// ROM set descriptor for `cgraplop`.
pub static ROM_CGRAPLOP: RomSetDesc = RomSetDesc {
    shortname: "cgraplop",
    description: "Cluster Buster (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CGRAPLOP_REGIONS,
};

// --- cgraplop2 (Graplop (DECO Cassette) (US) (Prototype?)) ---

static CGRAPLOP2_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cgraplop.pro",
    size: 0x1000,
    crc32: 0xee93_787d,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CGRAPLOP2_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cgraplop2.cas",
    size: 0x8000,
    crc32: 0x2e72_8981,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CGRAPLOP2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CGRAPLOP2_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CGRAPLOP2_CASSETTE,
    },
];
/// ROM set descriptor for `cgraplop2`.
pub static ROM_CGRAPLOP2: RomSetDesc = RomSetDesc {
    shortname: "cgraplop2",
    description: "Graplop (DECO Cassette) (US) (Prototype?)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: Some("cgraplop"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CGRAPLOP2_REGIONS,
};

// --- clapapa (Rootin' Tootin' / La-Pa-Pa (DECO Cassette) (US)) ---

static CLAPAPA_DONGLE: &[RomEntry] = &[RomEntry {
    name: "clapapa.pro",
    size: 0x1000,
    crc32: 0xe172_819a,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLAPAPA_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "clapapa.cas",
    size: 0x8000,
    crc32: 0x4ffb_ac24,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLAPAPA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CLAPAPA_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CLAPAPA_CASSETTE,
    },
];
/// ROM set descriptor for `clapapa`.
pub static ROM_CLAPAPA: RomSetDesc = RomSetDesc {
    shortname: "clapapa",
    description: "Rootin' Tootin' / La-Pa-Pa (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CLAPAPA_REGIONS,
};

// --- clapapa2 (Rootin' Tootin' (DECO Cassette) (US)) ---

static CLAPAPA2_DONGLE: &[RomEntry] = &[RomEntry {
    name: "clapapa.pro",
    size: 0x1000,
    crc32: 0xe172_819a,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLAPAPA2_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "clapapa2.cas",
    size: 0x8000,
    crc32: 0x069d_d3c4,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CLAPAPA2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CLAPAPA2_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CLAPAPA2_CASSETTE,
    },
];
/// ROM set descriptor for `clapapa2`.
pub static ROM_CLAPAPA2: RomSetDesc = RomSetDesc {
    shortname: "clapapa2",
    description: "Rootin' Tootin' (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: Some("clapapa"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CLAPAPA2_REGIONS,
};

// --- cskater (Skater (DECO Cassette) (Japan)) ---

static CSKATER_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-130_a.dgl",
    size: 0x1000,
    crc32: 0x469e_80a8,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSKATER_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-130_a.cas",
    size: 0x8000,
    crc32: 0x1722_e5e1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSKATER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CSKATER_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CSKATER_CASSETTE,
    },
];
/// ROM set descriptor for `cskater`.
pub static ROM_CSKATER: RomSetDesc = RomSetDesc {
    shortname: "cskater",
    description: "Skater (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CSKATER_REGIONS,
};

// --- cprobowl (Pro Bowling (DECO Cassette) (US)) ---

static CPROBOWL_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cprobowl.pro",
    size: 0x1000,
    crc32: 0xe3a8_8e60,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROBOWL_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cprobowl.cas",
    size: 0x8000,
    crc32: 0xcb86_c5e1,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPROBOWL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CPROBOWL_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPROBOWL_CASSETTE,
    },
];
/// ROM set descriptor for `cprobowl`.
pub static ROM_CPROBOWL: RomSetDesc = RomSetDesc {
    shortname: "cprobowl",
    description: "Pro Bowling (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPROBOWL_REGIONS,
};

// --- cnightst (Night Star (DECO Cassette) (US) (set 1)) ---

static CNIGHTST_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cnightst.pro",
    size: 0x1000,
    crc32: 0x553b_0fbc,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CNIGHTST_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cnightst.cas",
    size: 0x8000,
    crc32: 0xc6f8_44cb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CNIGHTST_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CNIGHTST_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CNIGHTST_CASSETTE,
    },
];
/// ROM set descriptor for `cnightst`.
pub static ROM_CNIGHTST: RomSetDesc = RomSetDesc {
    shortname: "cnightst",
    description: "Night Star (DECO Cassette) (US) (set 1)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CNIGHTST_REGIONS,
};

// --- cnightst2 (Night Star (DECO Cassette) (US) (set 2)) ---

static CNIGHTST2_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cnightst.pro",
    size: 0x1000,
    crc32: 0x553b_0fbc,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CNIGHTST2_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cnights2.cas",
    size: 0x8000,
    crc32: 0x1a28_128c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CNIGHTST2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CNIGHTST2_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CNIGHTST2_CASSETTE,
    },
];
/// ROM set descriptor for `cnightst2`.
pub static ROM_CNIGHTST2: RomSetDesc = RomSetDesc {
    shortname: "cnightst2",
    description: "Night Star (DECO Cassette) (US) (set 2)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: Some("cnightst"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CNIGHTST2_REGIONS,
};

// --- cpsoccer (Pro Soccer (DECO Cassette) (US)) ---

static CPSOCCER_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cprosocc.pro",
    size: 0x1000,
    crc32: 0x919f_abb2,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPSOCCER_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cprosocc.cas",
    size: 0x10000,
    crc32: 0x76b1_ad2c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPSOCCER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CPSOCCER_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPSOCCER_CASSETTE,
    },
];
/// ROM set descriptor for `cpsoccer`.
pub static ROM_CPSOCCER: RomSetDesc = RomSetDesc {
    shortname: "cpsoccer",
    description: "Pro Soccer (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPSOCCER_REGIONS,
};

// --- cpsoccerj (Pro Soccer (DECO Cassette) (Japan)) ---

static CPSOCCERJ_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-133_a.dgl",
    size: 0x1000,
    crc32: 0x919f_abb2,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPSOCCERJ_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-133_a.cas",
    size: 0x10000,
    crc32: 0xde68_2a29,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPSOCCERJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "dongle",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: CPSOCCERJ_DONGLE,
    },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPSOCCERJ_CASSETTE,
    },
];
/// ROM set descriptor for `cpsoccerj`.
pub static ROM_CPSOCCERJ: RomSetDesc = RomSetDesc {
    shortname: "cpsoccerj",
    description: "Pro Soccer (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: Some("cpsoccer"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPSOCCERJ_REGIONS,
};

// --- csdtenis (Super Doubles Tennis (DECO Cassette) (Japan)) ---

static CSDTENIS_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-134_a.dgl",
    size: 0x1000,
    crc32: 0xe484_d2f5,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSDTENIS_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-134_a.cas",
    size: 0x10000,
    crc32: 0x9a69_d961,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSDTENIS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CSDTENIS_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CSDTENIS_CASSETTE,
    },
];
/// ROM set descriptor for `csdtenis`.
pub static ROM_CSDTENIS: RomSetDesc = RomSetDesc {
    shortname: "csdtenis",
    description: "Super Doubles Tennis (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CSDTENIS_REGIONS,
};

// --- czeroize (Zeroize (DECO Cassette) (US)) ---

static CZEROIZE_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "czeroize.cas",
    size: 0x10000,
    crc32: 0x3ef0_a406,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CZEROIZE_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "cassette",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: CZEROIZE_CASSETTE,
}];
/// ROM set descriptor for `czeroize`.
pub static ROM_CZEROIZE: RomSetDesc = RomSetDesc {
    shortname: "czeroize",
    description: "Zeroize (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1983",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CZEROIZE_REGIONS,
};

// --- cscrtry (Scrum Try (DECO Cassette) (US) (set 1)) ---

static CSCRTRY_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cscrtry.pro",
    size: 0x8000,
    crc32: 0x7bc3_460b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSCRTRY_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cscrtry.cas",
    size: 0x8000,
    crc32: 0x5625_f0ca,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSCRTRY_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x8000, fill_byte: 0x00, entries: CSCRTRY_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CSCRTRY_CASSETTE,
    },
];
/// ROM set descriptor for `cscrtry`.
pub static ROM_CSCRTRY: RomSetDesc = RomSetDesc {
    shortname: "cscrtry",
    description: "Scrum Try (DECO Cassette) (US) (set 1)",
    manufacturer: "Data East Corporation",
    year: "1984",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CSCRTRY_REGIONS,
};

// --- cscrtry2 (Scrum Try (DECO Cassette) (US) (set 2)) ---

static CSCRTRY2_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cscrtry.pro",
    size: 0x8000,
    crc32: 0x7bc3_460b,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSCRTRY2_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cscrtry2.cas",
    size: 0x8000,
    crc32: 0x0459_7842,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CSCRTRY2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x8000, fill_byte: 0x00, entries: CSCRTRY2_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CSCRTRY2_CASSETTE,
    },
];
/// ROM set descriptor for `cscrtry2`.
pub static ROM_CSCRTRY2: RomSetDesc = RomSetDesc {
    shortname: "cscrtry2",
    description: "Scrum Try (DECO Cassette) (US) (set 2)",
    manufacturer: "Data East Corporation",
    year: "1984",
    parent: Some("cscrtry"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CSCRTRY2_REGIONS,
};

// --- cppicf (Peter Pepper's Ice Cream Factory (DECO Cassette) (US) (set 1)) ---

static CPPICF_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cppicf.pro",
    size: 0x1000,
    crc32: 0x0b1a_1ecb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPPICF_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cppicf.cas",
    size: 0x8000,
    crc32: 0x8c02_f160,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPPICF_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CPPICF_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPPICF_CASSETTE,
    },
];
/// ROM set descriptor for `cppicf`.
pub static ROM_CPPICF: RomSetDesc = RomSetDesc {
    shortname: "cppicf",
    description: "Peter Pepper's Ice Cream Factory (DECO Cassette) (US) (set 1)",
    manufacturer: "Data East Corporation",
    year: "1984",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPPICF_REGIONS,
};

// --- cppicf2 (Peter Pepper's Ice Cream Factory (DECO Cassette) (US) (set 2)) ---

static CPPICF2_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cppicf.pro",
    size: 0x1000,
    crc32: 0x0b1a_1ecb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPPICF2_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cppicf2.cas",
    size: 0x8000,
    crc32: 0x78ff_a1bc,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CPPICF2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CPPICF2_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CPPICF2_CASSETTE,
    },
];
/// ROM set descriptor for `cppicf2`.
pub static ROM_CPPICF2: RomSetDesc = RomSetDesc {
    shortname: "cppicf2",
    description: "Peter Pepper's Ice Cream Factory (DECO Cassette) (US) (set 2)",
    manufacturer: "Data East Corporation",
    year: "1984",
    parent: Some("cppicf"),
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CPPICF2_REGIONS,
};

// --- cfghtice (Fighting Ice Hockey (DECO Cassette) (US)) ---

static CFGHTICE_DONGLE: &[RomEntry] = &[RomEntry {
    name: "cfghtice.pro",
    size: 0x1000,
    crc32: 0x5abd_27b5,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CFGHTICE_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cfghtice.cas",
    size: 0x10000,
    crc32: 0x906d_d7fb,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CFGHTICE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x1000, fill_byte: 0x00, entries: CFGHTICE_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: CFGHTICE_CASSETTE,
    },
];
/// ROM set descriptor for `cfghtice`.
pub static ROM_CFGHTICE: RomSetDesc = RomSetDesc {
    shortname: "cfghtice",
    description: "Fighting Ice Hockey (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1984",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CFGHTICE_REGIONS,
};

// --- coozumou (Oozumou - The Grand Sumo (DECO Cassette) (Japan)) ---

static COOZUMOU_DONGLE: &[RomEntry] = &[RomEntry {
    name: "dp-141_a.dgl",
    size: 0x8000,
    crc32: 0xbc37_9d2c,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static COOZUMOU_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "dt-141_1a.cas",
    size: 0x10000,
    crc32: 0x20c2_e86a,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static COOZUMOU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "dongle", total_size: 0x8000, fill_byte: 0x00, entries: COOZUMOU_DONGLE },
    RomRegionDesc {
        name: "cassette",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: COOZUMOU_CASSETTE,
    },
];
/// ROM set descriptor for `coozumou`.
pub static ROM_COOZUMOU: RomSetDesc = RomSetDesc {
    shortname: "coozumou",
    description: "Oozumou - The Grand Sumo (DECO Cassette) (Japan)",
    manufacturer: "Data East Corporation",
    year: "1984",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: COOZUMOU_REGIONS,
};

// --- cflyball (Flying Ball (DECO Cassette) (US)) ---

static CFLYBALL_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cflyball.cas",
    size: 0x10000,
    crc32: 0xcb40_d043,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CFLYBALL_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "cassette",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: CFLYBALL_CASSETTE,
}];
/// ROM set descriptor for `cflyball`.
pub static ROM_CFLYBALL: RomSetDesc = RomSetDesc {
    shortname: "cflyball",
    description: "Flying Ball (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1985",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CFLYBALL_REGIONS,
};

// --- cbdash (Boulder Dash (DECO Cassette) (US)) ---

static CBDASH_CASSETTE: &[RomEntry] = &[RomEntry {
    name: "cbdash.cas",
    size: 0x8000,
    crc32: 0xcba4_c1af,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];
static CBDASH_REGIONS: &[RomRegionDesc] = &[RomRegionDesc {
    name: "cassette",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: CBDASH_CASSETTE,
}];
/// ROM set descriptor for `cbdash`.
pub static ROM_CBDASH: RomSetDesc = RomSetDesc {
    shortname: "cbdash",
    description: "Boulder Dash (DECO Cassette) (US)",
    manufacturer: "Data East Corporation",
    year: "1985",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: CBDASH_REGIONS,
};

// --- decomult (DECO Cassette System ROM Multigame (David Widel)) ---

static DECOMULT_MAINCPU: &[RomEntry] = &[RomEntry {
    name: "widlbios.v0b",
    size: 0x0800,
    crc32: 0x9ad7_c451,
    offset: 0xf800,
    flags: RomFlags::NONE,
}];
static DECOMULT_DONGLE: &[RomEntry] = &[
    RomEntry {
        name: "widldeco.low",
        size: 0x80000,
        crc32: 0xfd4d_c36c,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "widldeco.hgh",
        size: 0x80000,
        crc32: 0xa8a3_0112,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];
static DECOMULT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: DECOMULT_MAINCPU,
    },
    RomRegionDesc {
        name: "dongle",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: DECOMULT_DONGLE,
    },
];
/// ROM set descriptor for `decomult`.
pub static ROM_DECOMULT: RomSetDesc = RomSetDesc {
    shortname: "decomult",
    description: "DECO Cassette System ROM Multigame (David Widel)",
    manufacturer: "bootleg (David Widel)",
    year: "2008",
    parent: None,
    bios: None,
    driver_id: DRIVER_ID,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    screen: SCREEN_256X240,
    regions: DECOMULT_REGIONS,
};

/// All supported DECO Cassette System ROM sets.
pub static ALL_SETS: &[&RomSetDesc] = &[
    &ROM_CTSTTAPE,
    &ROM_CHWY,
    &ROM_CMANHAT,
    &ROM_CTERRANI,
    &ROM_CNEBULA,
    &ROM_CASTFANT,
    &ROM_CTOWER,
    &ROM_CSUPERAS,
    &ROM_COCEAN1A,
    &ROM_COCEAN6B,
    &ROM_CLOCKNCH,
    &ROM_CLOCKNCHJ,
    &ROM_CFBOY0A1,
    &ROM_CPROGOLF,
    &ROM_CPROGOLFJ,
    &ROM_CDSTELJN,
    &ROM_CLUCKYPO,
    &ROM_CTISLAND,
    &ROM_CTISLAND2,
    &ROM_CTISLAND3,
    &ROM_CEXPLORE,
    &ROM_CDISCON1,
    &ROM_CSWEETHT,
    &ROM_CTORNADO,
    &ROM_CMISSNX,
    &ROM_CPTENNIS,
    &ROM_CPTENNISJ,
    &ROM_CPROGOLF18,
    &ROM_CADANGLR,
    &ROM_CFISHING,
    &ROM_CBTIME,
    &ROM_CHAMBURGER,
    &ROM_CBURNRUB,
    &ROM_CBURNRUB2,
    &ROM_CBNJ,
    &ROM_CGRAPLOP,
    &ROM_CGRAPLOP2,
    &ROM_CLAPAPA,
    &ROM_CLAPAPA2,
    &ROM_CSKATER,
    &ROM_CPROBOWL,
    &ROM_CNIGHTST,
    &ROM_CNIGHTST2,
    &ROM_CPSOCCER,
    &ROM_CPSOCCERJ,
    &ROM_CSDTENIS,
    &ROM_CZEROIZE,
    &ROM_CSCRTRY,
    &ROM_CSCRTRY2,
    &ROM_CPPICF,
    &ROM_CPPICF2,
    &ROM_CFGHTICE,
    &ROM_COOZUMOU,
    &ROM_CFLYBALL,
    &ROM_CBDASH,
    &ROM_DECOMULT,
];
