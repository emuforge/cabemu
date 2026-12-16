//! Static ROM set manifests for Irem M57 hardware (`troangel` / Tropical Angel and `newtangl`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Native display geometry and timing for Irem M57 hardware
/// (`18.432 MHz / 3` pixel clock, `384x282` total, `240x240` visible, `ROT0`).
const M57_SCREEN: ScreenSpec = ScreenSpec {
    width: 240,
    height: 240,
    refresh_hz: 56.737_588_652_482_27,
    orientation: Orientation::Horizontal,
};

const M57_TILES: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x6000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "ta-a-3e",
            size: 0x2000,
            crc32: 0xE49F_7AD8,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "ta-a-3d",
            size: 0x2000,
            crc32: 0x06EE_F241,
            offset: 0x2000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "ta-a-3c",
            size: 0x2000,
            crc32: 0x7FF5_482F,
            offset: 0x4000,
            flags: RomFlags::NONE,
        },
    ],
};

const M57_PROMS: RomRegionDesc = RomRegionDesc {
    name: "proms",
    total_size: 0x0320,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "ta-a-5a",
            size: 0x0100,
            crc32: 0x01DE_1167,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "ta-a-5b",
            size: 0x0100,
            crc32: 0xEFD1_1D4B,
            offset: 0x0100,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "ta-b-1b",
            size: 0x0020,
            crc32: 0xF949_11EA,
            offset: 0x0200,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "ta-b-3d",
            size: 0x0100,
            crc32: 0xED3E_2AA4,
            offset: 0x0220,
            flags: RomFlags::NONE,
        },
    ],
};

static TROANGEL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ta-a-3k",
                size: 0x2000,
                crc32: 0xF21F_8196,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-a-3m",
                size: 0x2000,
                crc32: 0x5880_1E55,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-a-3n",
                size: 0x2000,
                crc32: 0xDE3D_EA44,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-a-3q",
                size: 0x2000,
                crc32: 0xFFF0_FC2A,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ta-s-1a",
            size: 0x2000,
            crc32: 0x15A8_3210,
            offset: 0x6000,
            flags: RomFlags::NONE,
        }],
    },
    M57_TILES,
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "ta-b-5j",
                size: 0x2000,
                crc32: 0x8689_5C0C,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5h",
                size: 0x2000,
                crc32: 0xF8CF_F29D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5e",
                size: 0x2000,
                crc32: 0x8B21_EE9A,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5d",
                size: 0x2000,
                crc32: 0xCD47_3D47,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5c",
                size: 0x2000,
                crc32: 0xC191_34C9,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5a",
                size: 0x2000,
                crc32: 0x0012_792A,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M57_PROMS,
];

/// Static ROM set descriptor for `troangel` (parent).
pub static TROANGEL_DESC: RomSetDesc = RomSetDesc {
    shortname: "troangel",
    parent: None,
    bios: None,
    description: "Tropical Angel",
    year: "1983",
    manufacturer: "Irem",
    driver_id: "irem_m57",
    screen: M57_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TROANGEL_REGIONS,
};

static NEWTANGL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "3k",
                size: 0x2000,
                crc32: 0x3C62_99A8,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3m",
                size: 0x2000,
                crc32: 0x8D09_056C,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3n",
                size: 0x2000,
                crc32: 0x17B5_A775,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3q",
                size: 0x2000,
                crc32: 0x2E5F_A773,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "soundcpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "ta-s-1a-",
            size: 0x2000,
            crc32: 0xEA8A_05CB,
            offset: 0x6000,
            flags: RomFlags::NONE,
        }],
    },
    M57_TILES,
    RomRegionDesc {
        name: "sprites",
        total_size: 0xC000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5j",
                size: 0x2000,
                crc32: 0x8940_9130,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5h",
                size: 0x2000,
                crc32: 0xF8CF_F29D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5e",
                size: 0x2000,
                crc32: 0x5460_A467,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5d",
                size: 0x2000,
                crc32: 0xCD47_3D47,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5c",
                size: 0x2000,
                crc32: 0x4A20_637A,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "ta-b-5a",
                size: 0x2000,
                crc32: 0x0012_792A,
                offset: 0xA000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M57_PROMS,
];

/// Static ROM set descriptor for `newtangl`.
pub static NEWTANGL_DESC: RomSetDesc = RomSetDesc {
    shortname: "newtangl",
    parent: Some("troangel"),
    bios: None,
    description: "New Tropical Angel",
    year: "1983",
    manufacturer: "Irem",
    driver_id: "irem_m57",
    screen: M57_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: NEWTANGL_REGIONS,
};

/// All parent and clone ROM set descriptors for Irem M57 (Tropical Angel) hardware.
pub static ROM_SETS: &[&RomSetDesc] = &[&TROANGEL_DESC, &NEWTANGL_DESC];
