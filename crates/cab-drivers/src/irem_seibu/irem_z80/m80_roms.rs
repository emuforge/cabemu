//! Static ROM set manifests for the Irem M80 arcade hardware family
//! (`matchit`, `shisen`, `shisena`, `matchitb`, `sichuan2`, and `sichuan2a`).
//!
//! ROM metadata extracted from audited MAME `mame0289` (`src/mame/irem/m80.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::m80::DRIVER_ID;

/// Irem M80 screen timing (`24 MHz / 2`, `768x284` total, `512x256` visible @ `55.0176 Hz`, ROT0).
const SCREEN_M80: ScreenSpec = ScreenSpec {
    width: 512,
    height: 256,
    refresh_hz: 12_000_000.0 / (768.0 * 284.0),
    orientation: Orientation::Horizontal,
};

const M80_ORIG_TILES: &[RomEntry] = &[
    RomEntry {
        name: "c2l.ic51",
        size: 0x40000,
        crc32: 0xE19276A9,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c2h.ic50",
        size: 0x40000,
        crc32: 0xE1DC099E,
        offset: 0x40000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "c0l.ic53",
        size: 0x80000,
        crc32: 0x10FDE9FB,
        offset: 0x80000,
        flags: RomFlags::NONE,
    },
];

const M80_ORIG_SAMPLES: &[RomEntry] = &[RomEntry {
    name: "sd.ic14",
    size: 0x40000,
    crc32: 0x80448F72,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

const M80_ORIG_PLDS: &[RomEntry] = &[
    RomEntry {
        name: "tibpal16l8-25cn.ic30",
        size: 0x0104,
        crc32: 0x7CF017B3,
        offset: 0x0000,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "tibpal16l8-25cn.ic37",
        size: 0x0104,
        crc32: 0x6121D077,
        offset: 0x0200,
        flags: RomFlags::OPTIONAL,
    },
    RomEntry {
        name: "pal16r4acn.ic48",
        size: 0x0104,
        crc32: 0x09C6C744,
        offset: 0x0400,
        flags: RomFlags::OPTIONAL,
    },
];

const M80_ORIG_SOUND: &[RomEntry] = &[RomEntry {
    name: "sis_a-22-.ic22",
    size: 0x10000,
    crc32: 0x51B0A26C,
    offset: 0x00000,
    flags: RomFlags::NONE,
}];

static MATCHIT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sis_a-27-i.ic27",
            size: 0x20000,
            crc32: 0xC7190125,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: M80_ORIG_SOUND,
    },
    RomRegionDesc { name: "tiles", total_size: 0x100000, fill_byte: 0x00, entries: M80_ORIG_TILES },
    RomRegionDesc { name: "m72", total_size: 0x40000, fill_byte: 0x80, entries: M80_ORIG_SAMPLES },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: M80_ORIG_PLDS },
];

static SHISEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sis_a-27-d.ic27",
            size: 0x20000,
            crc32: 0xFEAF8B13,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: M80_ORIG_SOUND,
    },
    RomRegionDesc { name: "tiles", total_size: 0x100000, fill_byte: 0x00, entries: M80_ORIG_TILES },
    RomRegionDesc { name: "m72", total_size: 0x40000, fill_byte: 0x80, entries: M80_ORIG_SAMPLES },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: M80_ORIG_PLDS },
];

static SHISENA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "sis_a-27-a.ic27",
            size: 0x20000,
            crc32: 0xDE2ECF05,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: M80_ORIG_SOUND,
    },
    RomRegionDesc { name: "tiles", total_size: 0x100000, fill_byte: 0x00, entries: M80_ORIG_TILES },
    RomRegionDesc { name: "m72", total_size: 0x40000, fill_byte: 0x80, entries: M80_ORIG_SAMPLES },
    RomRegionDesc { name: "plds", total_size: 0x0600, fill_byte: 0x00, entries: M80_ORIG_PLDS },
];

static MATCHITB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2.11d",
                size: 0x10000,
                crc32: 0x299815F7,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.11c",
                size: 0x10000,
                crc32: 0x0350F6E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.2c",
            size: 0x10000,
            crc32: 0x51B0A26C,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "4.3j",
                size: 0x10000,
                crc32: 0x1C0E221C,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.4j",
                size: 0x10000,
                crc32: 0x8A7D8284,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.1l",
                size: 0x10000,
                crc32: 0x48E1D043,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.2l",
                size: 0x10000,
                crc32: 0x3FEFF3F2,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.3l",
                size: 0x10000,
                crc32: 0xB76A517D,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11.5l",
                size: 0x10000,
                crc32: 0x8FF5EE7A,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "12.6l",
                size: 0x10000,
                crc32: 0x64E5D837,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "13.7l",
                size: 0x10000,
                crc32: 0x02C1B2C4,
                offset: 0x70000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "14.8l",
                size: 0x10000,
                crc32: 0xF5A8370E,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "15.10l",
                size: 0x10000,
                crc32: 0x7A9B7671,
                offset: 0x90000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "16.11l",
                size: 0x10000,
                crc32: 0x7FB396AD,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "17.12l",
                size: 0x10000,
                crc32: 0xFB83C652,
                offset: 0xB0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "18.13l",
                size: 0x10000,
                crc32: 0xD8B689E9,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "19.14l",
                size: 0x10000,
                crc32: 0xE6611947,
                offset: 0xD0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.5j",
                size: 0x10000,
                crc32: 0x473B349A,
                offset: 0xE0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7.6j",
                size: 0x10000,
                crc32: 0xD9A60285,
                offset: 0xF0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x40000,
        fill_byte: 0x80,
        entries: &[
            RomEntry {
                name: "2.7b",
                size: 0x10000,
                crc32: 0x92F0093D,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.6c",
                size: 0x10000,
                crc32: 0x116A049C,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.7c",
                size: 0x10000,
                crc32: 0x6840692B,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.9c",
                size: 0x10000,
                crc32: 0x92FFE22A,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static SICHUAN2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "6.11d",
                size: 0x10000,
                crc32: 0x98A2459B,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7.11c",
                size: 0x10000,
                crc32: 0x0350F6E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1.2c",
            size: 0x10000,
            crc32: 0x51B0A26C,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8.3j",
                size: 0x10000,
                crc32: 0x1C0E221C,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.4j",
                size: 0x10000,
                crc32: 0x8A7D8284,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "12.1l",
                size: 0x10000,
                crc32: 0x48E1D043,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "13.2l",
                size: 0x10000,
                crc32: 0x3FEFF3F2,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "14.3l",
                size: 0x10000,
                crc32: 0xB76A517D,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "15.5l",
                size: 0x10000,
                crc32: 0x8FF5EE7A,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "16.6l",
                size: 0x10000,
                crc32: 0x64E5D837,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "17.7l",
                size: 0x10000,
                crc32: 0x02C1B2C4,
                offset: 0x70000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "18.8l",
                size: 0x10000,
                crc32: 0xF5A8370E,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "19.10l",
                size: 0x10000,
                crc32: 0x7A9B7671,
                offset: 0x90000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "20.11l",
                size: 0x10000,
                crc32: 0x7FB396AD,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "21.12l",
                size: 0x10000,
                crc32: 0xFB83C652,
                offset: 0xB0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "22.13l",
                size: 0x10000,
                crc32: 0xD8B689E9,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "23.14l",
                size: 0x10000,
                crc32: 0xE6611947,
                offset: 0xD0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "11.5j",
                size: 0x10000,
                crc32: 0x473B349A,
                offset: 0xE0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.6j",
                size: 0x10000,
                crc32: 0xD9A60285,
                offset: 0xF0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x40000,
        fill_byte: 0x80,
        entries: &[
            RomEntry {
                name: "2.7b",
                size: 0x10000,
                crc32: 0x92F0093D,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.6c",
                size: 0x10000,
                crc32: 0x116A049C,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.7c",
                size: 0x10000,
                crc32: 0x6840692B,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.9c",
                size: 0x10000,
                crc32: 0x92FFE22A,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "plds",
        total_size: 0x0600,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.1f",
                size: 0x0104,
                crc32: 0,
                offset: 0x0000,
                flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
            },
            RomEntry {
                name: "2.6e",
                size: 0x0104,
                crc32: 0,
                offset: 0x0200,
                flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
            },
            RomEntry {
                name: "3.14f",
                size: 0x0104,
                crc32: 0,
                offset: 0x0400,
                flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
            },
        ],
    },
];

static SICHUAN2A_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic06.a6",
                size: 0x10000,
                crc32: 0xF8AC05EF,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic07.03",
                size: 0x10000,
                crc32: 0x0350F6E2,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ic01.01",
            size: 0x10000,
            crc32: 0x51B0A26C,
            offset: 0x00000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ic08.04",
                size: 0x10000,
                crc32: 0x1C0E221C,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic09.05",
                size: 0x10000,
                crc32: 0x8A7D8284,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic12.08",
                size: 0x10000,
                crc32: 0x48E1D043,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic13.09",
                size: 0x10000,
                crc32: 0x3FEFF3F2,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic14.10",
                size: 0x10000,
                crc32: 0xB76A517D,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic15.11",
                size: 0x10000,
                crc32: 0x8FF5EE7A,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic16.12",
                size: 0x10000,
                crc32: 0x64E5D837,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic17.13",
                size: 0x10000,
                crc32: 0x02C1B2C4,
                offset: 0x70000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic18.14",
                size: 0x10000,
                crc32: 0xF5A8370E,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic19.15",
                size: 0x10000,
                crc32: 0x7A9B7671,
                offset: 0x90000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic20.16",
                size: 0x10000,
                crc32: 0x7FB396AD,
                offset: 0xA0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic21.17",
                size: 0x10000,
                crc32: 0xFB83C652,
                offset: 0xB0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic22.18",
                size: 0x10000,
                crc32: 0xD8B689E9,
                offset: 0xC0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic23.19",
                size: 0x10000,
                crc32: 0xE6611947,
                offset: 0xD0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic10.06",
                size: 0x10000,
                crc32: 0x473B349A,
                offset: 0xE0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic11.07",
                size: 0x10000,
                crc32: 0xD9A60285,
                offset: 0xF0000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x40000,
        fill_byte: 0x80,
        entries: &[
            RomEntry {
                name: "ic02.02",
                size: 0x10000,
                crc32: 0x92F0093D,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic03.03",
                size: 0x10000,
                crc32: 0x116A049C,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic04.04",
                size: 0x10000,
                crc32: 0x6840692B,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ic05.05",
                size: 0x10000,
                crc32: 0x92FFE22A,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
        ],
    },
];

static MATCHIT: RomSetDesc = RomSetDesc {
    shortname: "matchit",
    parent: None,
    bios: None,
    description: "Match It",
    year: "1989",
    manufacturer: "Tamtex",
    driver_id: DRIVER_ID,
    screen: SCREEN_M80,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: MATCHIT_REGIONS,
};

static SHISEN: RomSetDesc = RomSetDesc {
    shortname: "shisen",
    parent: Some("matchit"),
    bios: None,
    description: "Shisensho - Joshiryo-Hen (Japan, set 1)",
    year: "1989",
    manufacturer: "Tamtex",
    driver_id: DRIVER_ID,
    screen: SCREEN_M80,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SHISEN_REGIONS,
};

static SHISENA: RomSetDesc = RomSetDesc {
    shortname: "shisena",
    parent: Some("matchit"),
    bios: None,
    description: "Shisensho - Joshiryo-Hen (Japan, set 2)",
    year: "1989",
    manufacturer: "Tamtex",
    driver_id: DRIVER_ID,
    screen: SCREEN_M80,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SHISENA_REGIONS,
};

static MATCHITB: RomSetDesc = RomSetDesc {
    shortname: "matchitb",
    parent: Some("matchit"),
    bios: None,
    description: "Match It (bootleg)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_M80,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: MATCHITB_REGIONS,
};

static SICHUAN2: RomSetDesc = RomSetDesc {
    shortname: "sichuan2",
    parent: Some("matchit"),
    bios: None,
    description: "Sichuan II (bootleg, set 1)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_M80,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SICHUAN2_REGIONS,
};

static SICHUAN2A: RomSetDesc = RomSetDesc {
    shortname: "sichuan2a",
    parent: Some("matchit"),
    bios: None,
    description: "Sichuan II (bootleg, set 2)",
    year: "1989",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_M80,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: SICHUAN2A_REGIONS,
};

/// All Irem M80 parent and clone ROM set descriptors (1 parent, 5 clones, 6 sets).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&MATCHIT, &SHISEN, &SHISENA, &MATCHITB, &SICHUAN2, &SICHUAN2A];
