//! Static ROM set manifests for the Irem M75 / M77 (`vigilant`, `kikcubic`,
//! `buccanrs`, `bowmen`) arcade hardware family.
//!
//! ROM metadata extracted from MAME `mame0289` (`vigilant.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::vigilant::DRIVER_ID;

/// Vigilante / Buccaneers screen timing (`18.432 MHz / 3`, 256x256 visible @ 56.338 Hz).
const SCREEN_VIGILANT: ScreenSpec = ScreenSpec {
    width: 256,
    height: 256,
    refresh_hz: 6_144_000.0 / (384.0 * 284.0),
    orientation: Orientation::Horizontal,
};

/// Kickle Cubicle screen timing (`24 MHz / 3`, 384x256 visible @ 55.018 Hz).
const SCREEN_KIKCUBIC: ScreenSpec = ScreenSpec {
    width: 384,
    height: 256,
    refresh_hz: 8_000_000.0 / (512.0 * 284.0),
    orientation: Orientation::Horizontal,
};

/// Bowmen screen timing (`18 MHz / 3`, 256x256 visible @ 55.018 Hz).
const SCREEN_BOWMEN: ScreenSpec = ScreenSpec {
    width: 256,
    height: 256,
    refresh_hz: 6_000_000.0 / (384.0 * 284.0),
    orientation: Orientation::Horizontal,
};

static VIGILANT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_a-8h-e.ic55",
                size: 0x8000,
                crc32: 0x0d4e6866,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_a-8l-a.ic57",
                size: 0x10000,
                crc32: 0x690d812f,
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
            name: "vg_a-5j-.ic37",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_b-4f-.ic34",
                size: 0x10000,
                crc32: 0x01579d20,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-4j-.ic35",
                size: 0x10000,
                crc32: 0x4f5872f0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_b-6l-.ic62",
                size: 0x20000,
                crc32: 0xfbe9552d,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-6k-.ic61",
                size: 0x20000,
                crc32: 0xae09d5c0,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-6p-.ic64",
                size: 0x20000,
                crc32: 0xafb77461,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-6n-.ic63",
                size: 0x20000,
                crc32: 0x5065cd35,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_b-1d-.ic2",
                size: 0x10000,
                crc32: 0x81b1ee5c,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-1f-.ic3",
                size: 0x10000,
                crc32: 0xd0d33673,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-1h-.ic4",
                size: 0x10000,
                crc32: 0xaae81695,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vg_a-4d-.ic26",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANT: RomSetDesc = RomSetDesc {
    shortname: "vigilant",
    parent: None,
    bios: None,
    description: "Vigilante (World, Rev E)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANT_REGIONS,
};

static VIGILANTG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_a-8h-g.ic55",
                size: 0x8000,
                crc32: 0x9444c04e,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_a-8l-.ic57",
                size: 0x10000,
                crc32: 0x7f95799b,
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
            name: "vg_a-5j-.ic37",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_b-4f-.ic34",
                size: 0x10000,
                crc32: 0x01579d20,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-4j-.ic35",
                size: 0x10000,
                crc32: 0x4f5872f0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_b-6l-.ic62",
                size: 0x20000,
                crc32: 0xfbe9552d,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-6k-.ic61",
                size: 0x20000,
                crc32: 0xae09d5c0,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-6p-.ic64",
                size: 0x20000,
                crc32: 0xafb77461,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-6n-.ic63",
                size: 0x20000,
                crc32: 0x5065cd35,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_b-1d-.ic2",
                size: 0x10000,
                crc32: 0x81b1ee5c,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-1f-.ic3",
                size: 0x10000,
                crc32: 0xd0d33673,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_b-1h-.ic4",
                size: 0x10000,
                crc32: 0xaae81695,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vg_a-4d-.ic26",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANTG: RomSetDesc = RomSetDesc {
    shortname: "vigilantg",
    parent: Some("vigilant"),
    bios: None,
    description: "Vigilante (US, Rev G)",
    year: "1988",
    manufacturer: "Irem (Data East license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANTG_REGIONS,
};

static VIGILANTO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_a-8h-.ic55",
                size: 0x8000,
                crc32: 0x8d15109e,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_a-8l-.ic57",
                size: 0x10000,
                crc32: 0x7f95799b,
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
            name: "vg_a-5j-.ic37",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "613.ic34",
                size: 0x10000,
                crc32: 0xee7a6c2f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "614.ic35",
                size: 0x10000,
                crc32: 0x6422e8ba,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "616.ic62",
                size: 0x20000,
                crc32: 0xfbe9552d,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "615.ic61",
                size: 0x20000,
                crc32: 0xae09d5c0,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "618.ic64",
                size: 0x20000,
                crc32: 0xafb77461,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "617.ic63",
                size: 0x20000,
                crc32: 0x5065cd35,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "619.ic2",
                size: 0x20000,
                crc32: 0x9e2f8759,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "612.ic4",
                size: 0x10000,
                crc32: 0x85057c81,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vg_a-4d-.ic26",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANTO: RomSetDesc = RomSetDesc {
    shortname: "vigilanto",
    parent: Some("vigilant"),
    bios: None,
    description: "Vigilante (US)",
    year: "1988",
    manufacturer: "Irem (Data East license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANTO_REGIONS,
};

static VIGILANTA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_a-8h-a.ic55",
                size: 0x8000,
                crc32: 0x97df1454,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_a-8l-a.ic57",
                size: 0x10000,
                crc32: 0x690d812f,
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
            name: "vg_a-5j-a.ic37",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "613.ic34",
                size: 0x10000,
                crc32: 0xee7a6c2f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "614.ic35",
                size: 0x10000,
                crc32: 0x6422e8ba,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "616.ic62",
                size: 0x20000,
                crc32: 0xfbe9552d,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "615.ic61",
                size: 0x20000,
                crc32: 0xae09d5c0,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "618.ic64",
                size: 0x20000,
                crc32: 0xafb77461,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "617.ic63",
                size: 0x20000,
                crc32: 0x5065cd35,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "619.ic2",
                size: 0x20000,
                crc32: 0x9e2f8759,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "612.ic4",
                size: 0x10000,
                crc32: 0x85057c81,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vg_a-4d-a.ic26",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANTA: RomSetDesc = RomSetDesc {
    shortname: "vigilanta",
    parent: Some("vigilant"),
    bios: None,
    description: "Vigilante (World, Rev A)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANTA_REGIONS,
};

static VIGILANTB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_a-8h-b.ic55",
                size: 0x8000,
                crc32: 0x05350c2a,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_a-8l-.ic57",
                size: 0x10000,
                crc32: 0x7f95799b,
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
            name: "vg_a-5j-.ic37",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "613.ic34",
                size: 0x10000,
                crc32: 0xee7a6c2f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "614.ic35",
                size: 0x10000,
                crc32: 0x6422e8ba,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "616.ic62",
                size: 0x20000,
                crc32: 0xfbe9552d,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "615.ic61",
                size: 0x20000,
                crc32: 0xae09d5c0,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "618.ic64",
                size: 0x20000,
                crc32: 0xafb77461,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "617.ic63",
                size: 0x20000,
                crc32: 0x5065cd35,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "619.ic2",
                size: 0x20000,
                crc32: 0x9e2f8759,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "612.ic4",
                size: 0x10000,
                crc32: 0x85057c81,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vg_a-4d-.ic26",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANTB: RomSetDesc = RomSetDesc {
    shortname: "vigilantb",
    parent: Some("vigilant"),
    bios: None,
    description: "Vigilante (US, Rev B)",
    year: "1988",
    manufacturer: "Irem (Data East license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANTB_REGIONS,
};

static VIGILANTC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_a-8h-c.ic55",
                size: 0x8000,
                crc32: 0xd72682e8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_a-8l-a.ic57",
                size: 0x10000,
                crc32: 0x690d812f,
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
            name: "vg_a-5j-.ic37",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "613.ic34",
                size: 0x10000,
                crc32: 0xee7a6c2f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "614.ic35",
                size: 0x10000,
                crc32: 0x6422e8ba,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "616.ic62",
                size: 0x20000,
                crc32: 0xfbe9552d,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "615.ic61",
                size: 0x20000,
                crc32: 0xae09d5c0,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "618.ic64",
                size: 0x20000,
                crc32: 0xafb77461,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "617.ic63",
                size: 0x20000,
                crc32: 0x5065cd35,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "619.ic2",
                size: 0x20000,
                crc32: 0x9e2f8759,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "612.ic4",
                size: 0x10000,
                crc32: 0x85057c81,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vg_a-4d-.ic26",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANTC: RomSetDesc = RomSetDesc {
    shortname: "vigilantc",
    parent: Some("vigilant"),
    bios: None,
    description: "Vigilante (World, Rev C)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANTC_REGIONS,
};

static VIGILANTD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vg_a-8h-d.ic55",
                size: 0x8000,
                crc32: 0xba848713,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vg_a-8l-d.ic57",
                size: 0x10000,
                crc32: 0x3b12b1d8,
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
            name: "vg_a-5j-d.ic37",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "613.ic34",
                size: 0x10000,
                crc32: 0xee7a6c2f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "614.ic35",
                size: 0x10000,
                crc32: 0x6422e8ba,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "616.ic62",
                size: 0x20000,
                crc32: 0xfbe9552d,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "615.ic61",
                size: 0x20000,
                crc32: 0xae09d5c0,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "618.ic64",
                size: 0x20000,
                crc32: 0xafb77461,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "617.ic63",
                size: 0x20000,
                crc32: 0x5065cd35,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "619.ic2",
                size: 0x20000,
                crc32: 0x9e2f8759,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "612.ic4",
                size: 0x10000,
                crc32: 0x85057c81,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "vg_a-4d-d.ic26",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANTD: RomSetDesc = RomSetDesc {
    shortname: "vigilantd",
    parent: Some("vigilant"),
    bios: None,
    description: "Vigilante (Japan, Rev D)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANTD_REGIONS,
};

static VIGILANTBL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "g07_c03.bin",
                size: 0x8000,
                crc32: 0x9dcca081,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "j07_c04.bin",
                size: 0x10000,
                crc32: 0xe0159105,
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
            name: "g05_c02.bin",
            size: 0x10000,
            crc32: 0x10582b2d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "f05_c08.bin",
                size: 0x10000,
                crc32: 0x01579d20,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "h05_c09.bin",
                size: 0x10000,
                crc32: 0x4f5872f0,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "n07_c12.bin",
                size: 0x10000,
                crc32: 0x10af8eb2,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "k07_c10.bin",
                size: 0x10000,
                crc32: 0x9576f304,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "o07_c13.bin",
                size: 0x10000,
                crc32: 0xb1d9d4dc,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "l07_c11.bin",
                size: 0x10000,
                crc32: 0x4598be4a,
                offset: 0x30000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "t07_c16.bin",
                size: 0x10000,
                crc32: 0xf5425e42,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "p07_c14.bin",
                size: 0x10000,
                crc32: 0xcb50a17c,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "v07_c17.bin",
                size: 0x10000,
                crc32: 0x959ba3c7,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "s07_c15.bin",
                size: 0x10000,
                crc32: 0x7f2e91c5,
                offset: 0x70000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "d01_c05.bin",
                size: 0x10000,
                crc32: 0x81b1ee5c,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "e01_c06.bin",
                size: 0x10000,
                crc32: 0xd0d33673,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "f01_c07.bin",
                size: 0x10000,
                crc32: 0xaae81695,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "d04_c01.bin",
            size: 0x10000,
            crc32: 0x9b85101d,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static VIGILANTBL: RomSetDesc = RomSetDesc {
    shortname: "vigilantbl",
    parent: Some("vigilant"),
    bios: None,
    description: "Vigilante (bootleg)",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VIGILANTBL_REGIONS,
};

static KIKCUBIC_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mqj_a-p0-.ic4",
                size: 0x8000,
                crc32: 0x9cef394a,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mqj_a-b0-.ic37",
                size: 0x10000,
                crc32: 0xd9bcf4cd,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mqj_a-b1-.ic38",
                size: 0x10000,
                crc32: 0x54a0abe1,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mqj_a-sp-.ic34",
            size: 0x10000,
            crc32: 0xbbcf3582,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mqj_a-c0-.ic71",
                size: 0x10000,
                crc32: 0x975585c5,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mqj_a-c1-.ic72",
                size: 0x10000,
                crc32: 0x49d9936d,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mqj_a-00-.ic97",
                size: 0x40000,
                crc32: 0x7fb0c58f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mqj_a-10-.ic95",
                size: 0x40000,
                crc32: 0x3a189205,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mqj_a-v0-.ic31",
            size: 0x10000,
            crc32: 0x54762956,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static KIKCUBIC: RomSetDesc = RomSetDesc {
    shortname: "kikcubic",
    parent: None,
    bios: None,
    description: "Meikyu Jima (Japan)",
    year: "1988",
    manufacturer: "Irem",
    driver_id: DRIVER_ID,
    screen: SCREEN_KIKCUBIC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KIKCUBIC_REGIONS,
};

static KIKCUBICB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.bin",
                size: 0x8000,
                crc32: 0xd3a589ba,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.bin",
                size: 0x10000,
                crc32: 0x9ae1e1a6,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.bin",
                size: 0x8000,
                crc32: 0xa5a6bffd,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "2.bin",
            size: 0x10000,
            crc32: 0xbbcf3582,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7.bin",
                size: 0x10000,
                crc32: 0x1788d51a,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.bin",
                size: 0x10000,
                crc32: 0x49d9936d,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "11.bin",
                size: 0x10000,
                crc32: 0x0f0cac92,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.bin",
                size: 0x10000,
                crc32: 0x7d3822a8,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.bin",
                size: 0x10000,
                crc32: 0x56fb4fa3,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.bin",
                size: 0x10000,
                crc32: 0x947dbd4e,
                offset: 0x50000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "3.bin",
            size: 0x10000,
            crc32: 0x54762956,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static KIKCUBICB: RomSetDesc = RomSetDesc {
    shortname: "kikcubicb",
    parent: Some("kikcubic"),
    bios: None,
    description: "Kickle Cubele",
    year: "1988",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_KIKCUBIC,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KIKCUBICB_REGIONS,
};

static BUCCANRS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-011_k-163.u58",
                size: 0x10000,
                crc32: 0xbf1d7e6f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-012_k-163.u25",
                size: 0x10000,
                crc32: 0x87303ba8,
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
            name: "bc-001_k-0161.u128",
            size: 0x10000,
            crc32: 0xeb65f8c3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-003_k-0161.u212",
                size: 0x10000,
                crc32: 0x95e3c517,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-004_k-0161.u189",
                size: 0x10000,
                crc32: 0xfe2377ab,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-005_k-0161.u113",
                size: 0x20000,
                crc32: 0x16dc435f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-006_k-161.u80",
                size: 0x10000,
                crc32: 0x4fe3bf97,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-008_k-161.u52",
                size: 0x20000,
                crc32: 0x078aef7f,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-007_k-161.u70",
                size: 0x10000,
                crc32: 0xf650fa90,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-009_k-163.u49",
                size: 0x20000,
                crc32: 0x0c6188fb,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-010_k-163.u27",
                size: 0x20000,
                crc32: 0x2d383ff8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bc-002_k-0161.u74",
            size: 0x10000,
            crc32: 0x36ee1dac,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static BUCCANRS: RomSetDesc = RomSetDesc {
    shortname: "buccanrs",
    parent: None,
    bios: None,
    description: "Buccaneers (set 1)",
    year: "1989",
    manufacturer: "Duintronic",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BUCCANRS_REGIONS,
};

static BUCCANRSA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-011",
                size: 0x8000,
                crc32: 0x6b657ef1,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-012_k-163.u25",
                size: 0x10000,
                crc32: 0x87303ba8,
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
            name: "bc-001_k-0161.u128",
            size: 0x10000,
            crc32: 0xeb65f8c3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-003_k-0161.u212",
                size: 0x10000,
                crc32: 0x95e3c517,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-004_k-0161.u189",
                size: 0x10000,
                crc32: 0xfe2377ab,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-005_k-0161.u113",
                size: 0x20000,
                crc32: 0x16dc435f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-006_k-161.u80",
                size: 0x10000,
                crc32: 0x4fe3bf97,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-008_k-161.u52",
                size: 0x20000,
                crc32: 0x078aef7f,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-007_k-161.u70",
                size: 0x10000,
                crc32: 0xf650fa90,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-009_k-163.u49",
                size: 0x20000,
                crc32: 0x0c6188fb,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-010_k-163.u27",
                size: 0x20000,
                crc32: 0x2d383ff8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bc-002_k-0161.u74",
            size: 0x10000,
            crc32: 0x36ee1dac,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static BUCCANRSA: RomSetDesc = RomSetDesc {
    shortname: "buccanrsa",
    parent: Some("buccanrs"),
    bios: None,
    description: "Buccaneers (set 2)",
    year: "1989",
    manufacturer: "Duintronic",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BUCCANRSA_REGIONS,
};

static BUCCANRSB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "rr_du.u58",
                size: 0x8000,
                crc32: 0xdcad3a8b,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-012_k-163.u25",
                size: 0x10000,
                crc32: 0x87303ba8,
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
            name: "bc-001_k-0161.u128",
            size: 0x10000,
            crc32: 0xeb65f8c3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-003_k-0161.u212",
                size: 0x10000,
                crc32: 0x95e3c517,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-004_k-0161.u189",
                size: 0x10000,
                crc32: 0xfe2377ab,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-005_k-0161.u113",
                size: 0x20000,
                crc32: 0x16dc435f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-006_k-161.u80",
                size: 0x10000,
                crc32: 0x4fe3bf97,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-008_k-161.u52",
                size: 0x20000,
                crc32: 0x078aef7f,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-007_k-161.u70",
                size: 0x10000,
                crc32: 0xf650fa90,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bc-009_k-163.u49",
                size: 0x20000,
                crc32: 0x0c6188fb,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "bc-010_k-163.u27",
                size: 0x20000,
                crc32: 0x2d383ff8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "bc-002_k-0161.u74",
            size: 0x10000,
            crc32: 0x36ee1dac,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static BUCCANRSB: RomSetDesc = RomSetDesc {
    shortname: "buccanrsb",
    parent: Some("buccanrs"),
    bios: None,
    description: "Buccaneers (set 3, harder)",
    year: "1989",
    manufacturer: "Duintronic",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BUCCANRSB_REGIONS,
};

static CAPTAINX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "11.bin",
                size: 0x10000,
                crc32: 0x1a80f2ba,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "12.bin",
                size: 0x10000,
                crc32: 0x87303ba8,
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
            name: "1.bin",
            size: 0x10000,
            crc32: 0xeb65f8c3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "mcu",
        total_size: 0x1000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "68705r3",
            size: 0x1000,
            crc32: 0x33b737f9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "7.bin",
                size: 0x10000,
                crc32: 0x95e3c517,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "8.bin",
                size: 0x10000,
                crc32: 0xfe2377ab,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "3.bin",
                size: 0x20000,
                crc32: 0xebe12ed8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.bin",
                size: 0x10000,
                crc32: 0x4fe3bf97,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.bin",
                size: 0x20000,
                crc32: 0x078aef7f,
                offset: 0x40000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.bin",
                size: 0x10000,
                crc32: 0xf650fa90,
                offset: 0x60000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x40000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "9.bin",
                size: 0x20000,
                crc32: 0x0c6188fb,
                offset: 0x20000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.bin",
                size: 0x20000,
                crc32: 0x2d383ff8,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "2.bin",
            size: 0x10000,
            crc32: 0x36ee1dac,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static CAPTAINX: RomSetDesc = RomSetDesc {
    shortname: "captainx",
    parent: Some("buccanrs"),
    bios: None,
    description: "Captain X",
    year: "1990",
    manufacturer: "bootleg (Electronics)",
    driver_id: DRIVER_ID,
    screen: SCREEN_VIGILANT,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: CAPTAINX_REGIONS,
};

static BOWMEN_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x30000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "4_27256.bin",
                size: 0x8000,
                crc32: 0xe8dcabb6,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3_27c512.bin",
                size: 0x10000,
                crc32: 0x9c8af1eb,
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
            name: "2_27c512.bin",
            size: 0x10000,
            crc32: 0x477a5756,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8_27c512.bin",
                size: 0x10000,
                crc32: 0x782b0b7f,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7_27c512.bin",
                size: 0x10000,
                crc32: 0x449720ea,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "10_27c512.bin",
                size: 0x10000,
                crc32: 0x8cf4e040,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9_27c512.bin",
                size: 0x10000,
                crc32: 0x3c06fdf7,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5_27c040.bin",
                size: 0x80000,
                crc32: 0x5bac2567,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6_27c4001.bin",
                size: 0x80000,
                crc32: 0x35b3b7bc,
                offset: 0x80000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "m72",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1_27c512.bin",
            size: 0x10000,
            crc32: 0x456c478b,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static BOWMEN: RomSetDesc = RomSetDesc {
    shortname: "bowmen",
    parent: None,
    bios: None,
    description: "Bowmen",
    year: "1994",
    manufacturer: "Ten-Level",
    driver_id: DRIVER_ID,
    screen: SCREEN_BOWMEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: BOWMEN_REGIONS,
};

/// All Irem Vigilante / Kickle Cubicle / Buccaneers / Bowmen ROM set descriptors.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &VIGILANT,
    &VIGILANTG,
    &VIGILANTO,
    &VIGILANTA,
    &VIGILANTB,
    &VIGILANTC,
    &VIGILANTD,
    &VIGILANTBL,
    &KIKCUBIC,
    &KIKCUBICB,
    &BUCCANRS,
    &BUCCANRSA,
    &BUCCANRSB,
    &CAPTAINX,
    &BOWMEN,
];
