//! Static ROM set manifests for Irem M58 hardware (`10yard` / 10-Yard Fight and all clones).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Native display geometry and timing for Irem M58 hardware
/// (`18.432 MHz / 3` pixel clock, `384x282` total, `256x224` visible, `ROT0`).
const M58_SCREEN: ScreenSpec = ScreenSpec {
    width: 256,
    height: 224,
    refresh_hz: 56.737_588_652_482_27,
    orientation: Orientation::Horizontal,
};

const M58_SOUND_STD: RomRegionDesc = RomRegionDesc {
    name: "soundcpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "yf-s.3b",
            size: 0x2000,
            crc32: 0x0392_A60C,
            offset: 0x8000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-s.1b",
            size: 0x2000,
            crc32: 0x6588_F41A,
            offset: 0xA000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-s.3a",
            size: 0x2000,
            crc32: 0xBD05_4E44,
            offset: 0xC000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-s.1a",
            size: 0x2000,
            crc32: 0x2490_D4C3,
            offset: 0xE000,
            flags: RomFlags::NONE,
        },
    ],
};

const M58_SOUND_TAITO: RomRegionDesc = RomRegionDesc {
    name: "soundcpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "yf-s-3b.3b",
            size: 0x2000,
            crc32: 0x0392_A60C,
            offset: 0x8000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-s-1b.1b",
            size: 0x2000,
            crc32: 0x6588_F41A,
            offset: 0xA000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-s-3a.3a",
            size: 0x2000,
            crc32: 0xBD05_4E44,
            offset: 0xC000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-s-1a.1a",
            size: 0x2000,
            crc32: 0x2490_D4C3,
            offset: 0xE000,
            flags: RomFlags::NONE,
        },
    ],
};

const M58_TILES_STD: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x6000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "yf-a.3e",
            size: 0x2000,
            crc32: 0x77E9_E9CC,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-a.3d",
            size: 0x2000,
            crc32: 0x854D_5FF4,
            offset: 0x2000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-a.3c",
            size: 0x2000,
            crc32: 0x0CD8_FFAD,
            offset: 0x4000,
            flags: RomFlags::NONE,
        },
    ],
};

const M58_TILES_VS: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x6000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "vyf-a.3a",
            size: 0x2000,
            crc32: 0x354D_7330,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "vyf-a.3c",
            size: 0x2000,
            crc32: 0xF48E_EDCA,
            offset: 0x2000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "vyf-a.3d",
            size: 0x2000,
            crc32: 0x7D1B_4D93,
            offset: 0x4000,
            flags: RomFlags::NONE,
        },
    ],
};

const M58_SPRITES_STD: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0xC000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "yf-b.5b",
            size: 0x2000,
            crc32: 0x1299_AE30,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b.5c",
            size: 0x2000,
            crc32: 0x8708_B888,
            offset: 0x2000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b.5f",
            size: 0x2000,
            crc32: 0xD9BB_8AB8,
            offset: 0x4000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b.5e",
            size: 0x2000,
            crc32: 0x4707_7E8D,
            offset: 0x6000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b.5j",
            size: 0x2000,
            crc32: 0x713E_F31F,
            offset: 0x8000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b.5k",
            size: 0x2000,
            crc32: 0xF496_51CC,
            offset: 0xA000,
            flags: RomFlags::NONE,
        },
    ],
};

const M58_SPRITES_TAITO: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0xC000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "yf-b-5b.5b",
            size: 0x2000,
            crc32: 0x1299_AE30,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-5c.5c",
            size: 0x2000,
            crc32: 0x8708_B888,
            offset: 0x2000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-5f.5f",
            size: 0x2000,
            crc32: 0xD9BB_8AB8,
            offset: 0x4000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-5e.5e",
            size: 0x2000,
            crc32: 0x4707_7E8D,
            offset: 0x6000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-5j.5j",
            size: 0x2000,
            crc32: 0x713E_F31F,
            offset: 0x8000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-5k.5k",
            size: 0x2000,
            crc32: 0xF496_51CC,
            offset: 0xA000,
            flags: RomFlags::NONE,
        },
    ],
};

const M58_PROMS_STD: RomRegionDesc = RomRegionDesc {
    name: "proms",
    total_size: 0x0520,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "yard.1c",
            size: 0x0100,
            crc32: 0x08FA_5103,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yard.1d",
            size: 0x0100,
            crc32: 0x7C04_994C,
            offset: 0x0100,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yard.1f",
            size: 0x0020,
            crc32: 0xB855_4DA5,
            offset: 0x0200,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yard.2h",
            size: 0x0100,
            crc32: 0xE1CD_FB06,
            offset: 0x0220,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yard.2n",
            size: 0x0100,
            crc32: 0xCD85_B646,
            offset: 0x0320,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yard.2m",
            size: 0x0100,
            crc32: 0x4538_4397,
            offset: 0x0420,
            flags: RomFlags::NONE,
        },
    ],
};

const M58_PROMS_TAITO: RomRegionDesc = RomRegionDesc {
    name: "proms",
    total_size: 0x0520,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "yf-a-5c.5c",
            size: 0x0100,
            crc32: 0x08FA_5103,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-a-5d.5d",
            size: 0x0100,
            crc32: 0x7C04_994C,
            offset: 0x0100,
            flags: RomFlags::NONE,
        },
        // Loaded verbatim here; m58.rs applies MAME's 16-byte group reversal
        // (ROM_GROUPSIZE(16) | ROM_REVERSE) to the two 16-byte halves.
        RomEntry {
            name: "yf-b-2b.2b",
            size: 0x0020,
            crc32: 0xFCD2_83EA,
            offset: 0x0200,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-3l.3l",
            size: 0x0100,
            crc32: 0xE1CD_FB06,
            offset: 0x0220,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-2r.2r",
            size: 0x0100,
            crc32: 0xCD85_B646,
            offset: 0x0320,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "yf-b-2p.2p",
            size: 0x0100,
            crc32: 0x4538_4397,
            offset: 0x0420,
            flags: RomFlags::NONE,
        },
    ],
};

static YARD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "yf-a-3p-b",
                size: 0x2000,
                crc32: 0x2E20_5EC2,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3n-b",
                size: 0x2000,
                crc32: 0x82FC_D980,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3m-b",
                size: 0x2000,
                crc32: 0xA8D5_C311,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SOUND_STD,
    M58_TILES_STD,
    M58_SPRITES_STD,
    M58_PROMS_STD,
];

/// Static ROM set descriptor for `10yard` (parent).
pub static YARD_DESC: RomSetDesc = RomSetDesc {
    shortname: "10yard",
    parent: None,
    bios: None,
    description: "10-Yard Fight (World, set 1)",
    year: "1983",
    manufacturer: "Irem",
    driver_id: "irem_m58",
    screen: M58_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: YARD_REGIONS,
};

static YARDJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "yf-a.3p",
                size: 0x2000,
                crc32: 0x4586_114F,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a.3n",
                size: 0x2000,
                crc32: 0x947F_A760,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a.3m",
                size: 0x2000,
                crc32: 0xD497_5633,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SOUND_STD,
    M58_TILES_STD,
    M58_SPRITES_STD,
    M58_PROMS_STD,
];

/// Static ROM set descriptor for `10yardj`.
pub static YARDJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "10yardj",
    parent: Some("10yard"),
    bios: None,
    description: "10-Yard Fight (Japan)",
    year: "1983",
    manufacturer: "Irem",
    driver_id: "irem_m58",
    screen: M58_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: YARDJ_REGIONS,
};

static VS10YARD_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "a.3p",
                size: 0x2000,
                crc32: 0x1EDA_C08F,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vyf-a.3m",
                size: 0x2000,
                crc32: 0x3B93_30F8,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "a.3m",
                size: 0x2000,
                crc32: 0xCF78_3DAD,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SOUND_STD,
    M58_TILES_VS,
    M58_SPRITES_STD,
    M58_PROMS_STD,
];

/// Static ROM set descriptor for `vs10yard`.
pub static VS10YARD_DESC: RomSetDesc = RomSetDesc {
    shortname: "vs10yard",
    parent: Some("10yard"),
    bios: None,
    description: "Vs 10-Yard Fight (World, 11/05/84)",
    year: "1984",
    manufacturer: "Irem",
    driver_id: "irem_m58",
    screen: M58_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VS10YARD_REGIONS,
};

static VS10YARDJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "vyf-a.3n",
                size: 0x2000,
                crc32: 0x418E_01FC,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vyf-a.3m",
                size: 0x2000,
                crc32: 0x3B93_30F8,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "vyf-a.3k",
                size: 0x2000,
                crc32: 0xA0EC_15BB,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SOUND_STD,
    M58_TILES_VS,
    M58_SPRITES_STD,
    M58_PROMS_STD,
];

/// Static ROM set descriptor for `vs10yardj`.
pub static VS10YARDJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "vs10yardj",
    parent: Some("10yard"),
    bios: None,
    description: "Vs 10-Yard Fight (Japan)",
    year: "1984",
    manufacturer: "Irem",
    driver_id: "irem_m58",
    screen: M58_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VS10YARDJ_REGIONS,
};

static VS10YARDU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "yf-a-3p-vu.3p",
                size: 0x2000,
                crc32: 0xF524_3513,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3n-h-vs.3n",
                size: 0x2000,
                crc32: 0xA14D_7A14,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3m-h-vs.3m",
                size: 0x2000,
                crc32: 0xDC4B_B0CE,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SOUND_TAITO,
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "yf-a-3e-h-vs.3e",
                size: 0x2000,
                crc32: 0x354D_7330,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3c-h-vs.3c",
                size: 0x2000,
                crc32: 0xF48E_EDCA,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3d-h-vs.3d",
                size: 0x2000,
                crc32: 0x7D1B_4D93,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SPRITES_TAITO,
    M58_PROMS_TAITO,
];

/// Static ROM set descriptor for `vs10yardu`.
pub static VS10YARDU_DESC: RomSetDesc = RomSetDesc {
    shortname: "vs10yardu",
    parent: Some("10yard"),
    bios: None,
    description: "Vs 10-Yard Fight (US, Taito license)",
    year: "1984",
    manufacturer: "Irem (Taito license)",
    driver_id: "irem_m58",
    screen: M58_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: VS10YARDU_REGIONS,
};

static YARD85_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "yf-a-3p-h.3p",
                size: 0x2000,
                crc32: 0xC83D_A5E3,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3n-h.3n",
                size: 0x2000,
                crc32: 0x8DC5_F32F,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3m-h.3m",
                size: 0x2000,
                crc32: 0x7D5D_0C20,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SOUND_TAITO,
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "yf-a-3e-h.3e",
                size: 0x2000,
                crc32: 0x5FBA_9074,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3c-h.3c",
                size: 0x2000,
                crc32: 0xF48E_EDCA,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "yf-a-3d-h.3d",
                size: 0x2000,
                crc32: 0x7D1B_4D93,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    M58_SPRITES_TAITO,
    M58_PROMS_TAITO,
];

/// Static ROM set descriptor for `10yard85`.
pub static YARD85_DESC: RomSetDesc = RomSetDesc {
    shortname: "10yard85",
    parent: Some("10yard"),
    bios: None,
    description: "10-Yard Fight '85 (US, Taito license)",
    year: "1985",
    manufacturer: "Irem (Taito license)",
    driver_id: "irem_m58",
    screen: M58_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: YARD85_REGIONS,
};

/// All parent and clone ROM set descriptors for Irem M58 (10-Yard Fight) hardware.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&YARD_DESC, &YARDJ_DESC, &VS10YARD_DESC, &VS10YARDJ_DESC, &VS10YARDU_DESC, &YARD85_DESC];
