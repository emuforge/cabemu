//! Static ROM set manifests for extended Midway / SNK 8080 B&W boards
//! (`ozmawars`, `ozmawars2`, `ozmawars3`).
//!
//! Ported from audited BSD-3-Clause MAME `mame0289` `src/mame/midw8080/8080bw.cpp`.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

static OZMAWARS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mw01",
                size: 0x800,
                crc32: 0x31F4397D,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw02",
                size: 0x800,
                crc32: 0xD8E77C62,
                offset: 0x0800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw03",
                size: 0x800,
                crc32: 0x3BFA418F,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw04",
                size: 0x800,
                crc32: 0xE190CE6C,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw05",
                size: 0x800,
                crc32: 0x3BC7D4C7,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mw06",
                size: 0x800,
                crc32: 0x99CA2EAE,
                offset: 0x4800,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x800,
        fill_byte: 0x07,
        entries: &[
            RomEntry {
                name: "01.1",
                size: 0x400,
                crc32: 0xAAC24F34,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "02.2",
                size: 0x400,
                crc32: 0x2BDF83A0,
                offset: 0x0400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ozmawars`.
pub static OZMAWARS_DESC: RomSetDesc = RomSetDesc {
    shortname: "ozmawars",
    parent: None,
    bios: None,
    description: "Ozma Wars (set 1)",
    year: "1979",
    manufacturer: "SNK",
    driver_id: "mw8080bw_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: OZMAWARS_REGIONS,
};

static OZMAWARS2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "oz1",
                size: 0x400,
                crc32: 0x9300830E,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz2",
                size: 0x400,
                crc32: 0x957FC661,
                offset: 0x0400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz3",
                size: 0x400,
                crc32: 0xCF8F4D6C,
                offset: 0x0800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz4",
                size: 0x400,
                crc32: 0xF51544A5,
                offset: 0x0C00,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz5",
                size: 0x400,
                crc32: 0x5597BF52,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz6",
                size: 0x400,
                crc32: 0x19B43578,
                offset: 0x1400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz7",
                size: 0x400,
                crc32: 0xA285BFDE,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz8",
                size: 0x400,
                crc32: 0xAE59A629,
                offset: 0x1C00,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz9",
                size: 0x400,
                crc32: 0xDF0CC633,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz10",
                size: 0x400,
                crc32: 0x31B7692E,
                offset: 0x4400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz11",
                size: 0x400,
                crc32: 0x660E934C,
                offset: 0x4800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "oz12",
                size: 0x400,
                crc32: 0x8B969F61,
                offset: 0x4C00,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x800,
        fill_byte: 0x07,
        entries: &[
            RomEntry {
                name: "01.1",
                size: 0x400,
                crc32: 0xAAC24F34,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "02.2",
                size: 0x400,
                crc32: 0x2BDF83A0,
                offset: 0x0400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ozmawars2`.
pub static OZMAWARS2_DESC: RomSetDesc = RomSetDesc {
    shortname: "ozmawars2",
    parent: Some("ozmawars"),
    bios: None,
    description: "Ozma Wars (set 2)",
    year: "1979",
    manufacturer: "SNK",
    driver_id: "mw8080bw_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: OZMAWARS2_REGIONS,
};

static OZMAWARS3_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "u36",
                size: 0x400,
                crc32: 0xF71AE28D,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u35",
                size: 0x400,
                crc32: 0xAB922611,
                offset: 0x0400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u34",
                size: 0x400,
                crc32: 0x689C5C2B,
                offset: 0x0800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u33",
                size: 0x400,
                crc32: 0xDA0C394A,
                offset: 0x0C00,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u32",
                size: 0x400,
                crc32: 0x1980BAD9,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u31",
                size: 0x400,
                crc32: 0x19B43578,
                offset: 0x1400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u42",
                size: 0x400,
                crc32: 0xA285BFDE,
                offset: 0x1800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u41",
                size: 0x400,
                crc32: 0xAE59A629,
                offset: 0x1C00,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u40",
                size: 0x400,
                crc32: 0xDF0CC633,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u39",
                size: 0x400,
                crc32: 0x31B7692E,
                offset: 0x4400,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u38",
                size: 0x400,
                crc32: 0x50257351,
                offset: 0x4800,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "u37",
                size: 0x400,
                crc32: 0x8B969F61,
                offset: 0x4C00,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x800,
        fill_byte: 0x07,
        entries: &[
            RomEntry {
                name: "82s137.u1",
                size: 0x400,
                crc32: 0xAAC24F34,
                offset: 0x0000,
                flags: RomFlags::OPTIONAL,
            },
            RomEntry {
                name: "82s137.u2",
                size: 0x400,
                crc32: 0x2BDF83A0,
                offset: 0x0400,
                flags: RomFlags::OPTIONAL,
            },
        ],
    },
];

/// Static ROM set descriptor for `ozmawars3`.
pub static OZMAWARS3_DESC: RomSetDesc = RomSetDesc {
    shortname: "ozmawars3",
    parent: Some("ozmawars"),
    bios: None,
    description: "Ozma Wars (set 3)",
    year: "1979",
    manufacturer: "SNK",
    driver_id: "mw8080bw_ext",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.541985,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: OZMAWARS3_REGIONS,
};

/// All registered extended Midway / SNK 8080 B&W ROM set descriptors in this module.
pub static ROM_SETS: &[&RomSetDesc] = &[&OZMAWARS_DESC, &OZMAWARS2_DESC, &OZMAWARS3_DESC];
