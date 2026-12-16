//! Static ROM set manifests for Irem Traverse USA / Zippy Race (`travrusa`),
//! Seibu Kaihatsu Shot Rider (`shtrider`), and all clones.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Native display geometry and timing shared by Traverse USA and Shot Rider boards
/// (`18.432 MHz / 3` pixel clock, `384x282` total, `240x256` visible, `ROT270`).
const TRAVRUSA_SCREEN: ScreenSpec = ScreenSpec {
    width: 240,
    height: 256,
    refresh_hz: 56.737_588_652_482_27,
    orientation: Orientation::Rotate270,
};

static TRAVRUSA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "zr1-0.m3",
                size: 0x2000,
                crc32: 0xBE06_6C0A,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zr1-5.l3",
                size: 0x2000,
                crc32: 0x145D_6B34,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zr1-6a.k3",
                size: 0x2000,
                crc32: 0xE1B5_1383,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zr1-7.j3",
                size: 0x2000,
                crc32: 0x85CD_1A51,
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
            name: "mr10.1a",
            size: 0x1000,
            crc32: 0xA02A_D8A0,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "zippyrac.001",
                size: 0x2000,
                crc32: 0xAA89_94DD,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr8.3c",
                size: 0x2000,
                crc32: 0x3A04_6DD1,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr9.3a",
                size: 0x2000,
                crc32: 0x1CC3_D3F4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "zr1-8.n3",
                size: 0x2000,
                crc32: 0x3E2C_7A6B,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zr1-9.l3",
                size: 0x2000,
                crc32: 0x13BE_6A14,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "zr1-10.k3",
                size: 0x2000,
                crc32: 0x6FCC_9FDB,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0320,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mmi6349.ij",
                size: 0x0200,
                crc32: 0xC972_4350,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tbp18s.2",
                size: 0x0020,
                crc32: 0xA113_0007,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tbp24s10.3",
                size: 0x0100,
                crc32: 0x7606_2638,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `travrusa` (parent).
pub static TRAVRUSA_DESC: RomSetDesc = RomSetDesc {
    shortname: "travrusa",
    parent: None,
    bios: None,
    description: "Traverse USA / Zippy Race",
    year: "1983",
    manufacturer: "Irem",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TRAVRUSA_REGIONS,
};

static TRAVRUSAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "at4.m3",
                size: 0x2000,
                crc32: 0x704C_E6E4,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "at5.l3",
                size: 0x2000,
                crc32: 0x686C_B0E6,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "at6.k3",
                size: 0x2000,
                crc32: 0xBAF8_7D80,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "at7.h3",
                size: 0x2000,
                crc32: 0x4809_1EBE,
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
            name: "11.a1",
            size: 0x1000,
            crc32: 0xD2C0_BC33,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "zippyrac.001",
                size: 0x2000,
                crc32: 0xAA89_94DD,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr8.3c",
                size: 0x2000,
                crc32: 0x3A04_6DD1,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr9.3a",
                size: 0x2000,
                crc32: 0x1CC3_D3F4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8.n3",
                size: 0x2000,
                crc32: 0x00C0_F46B,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.m3",
                size: 0x2000,
                crc32: 0x73AD_E73B,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.k3",
                size: 0x2000,
                crc32: 0xFCFE_AA69,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0320,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mmi6349.ij",
                size: 0x0200,
                crc32: 0xC972_4350,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tbp18s.2",
                size: 0x0020,
                crc32: 0xA113_0007,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tbp24s10.3",
                size: 0x0100,
                crc32: 0x7606_2638,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `travrusab`.
pub static TRAVRUSAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "travrusab",
    parent: Some("travrusa"),
    bios: None,
    description: "Traverse USA (bootleg, set 1)",
    year: "1983",
    manufacturer: "bootleg (I.P.)",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TRAVRUSAB_REGIONS,
};

static TRAVRUSAB2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "0.2m3",
                size: 0x2000,
                crc32: 0xC96E_81AC,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5.2l3",
                size: 0x2000,
                crc32: 0x145D_6B34,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.2k3",
                size: 0x2000,
                crc32: 0xE1B5_1383,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7.2j3",
                size: 0x2000,
                crc32: 0xAB8A_3A33,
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
            name: "4.1a1",
            size: 0x1000,
            crc32: 0xA02A_D8A0,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.1e3",
                size: 0x2000,
                crc32: 0xAA89_94DD,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.1c3",
                size: 0x2000,
                crc32: 0x3A04_6DD1,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.1a3",
                size: 0x2000,
                crc32: 0x1CC3_D3F4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8.3n3",
                size: 0x2000,
                crc32: 0x3E2C_7A6B,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.3m3",
                size: 0x2000,
                crc32: 0x13BE_6A14,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.3k3",
                size: 0x2000,
                crc32: 0x6FCC_9FDB,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0320,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "6349-2.1k2",
                size: 0x0200,
                crc32: 0xC972_4350,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tbp18s030.3f1",
                size: 0x0020,
                crc32: 0xA113_0007,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mb7052.3h2",
                size: 0x0100,
                crc32: 0x7606_2638,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `travrusab2`.
pub static TRAVRUSAB2_DESC: RomSetDesc = RomSetDesc {
    shortname: "travrusab2",
    parent: Some("travrusa"),
    bios: None,
    description: "Traverse USA (bootleg, set 2)",
    year: "1983",
    manufacturer: "bootleg",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: TRAVRUSAB2_REGIONS,
};

static MOTOTOUR_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mt1-4.m3",
                size: 0x2000,
                crc32: 0xFE64_3567,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mt1-5.l3",
                size: 0x2000,
                crc32: 0x38D9_D0F5,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mt1-6.k3",
                size: 0x2000,
                crc32: 0xEFD3_25F2,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mt1-7.j3",
                size: 0x2000,
                crc32: 0xAB8A_3A33,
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
            name: "snd.a1",
            size: 0x1000,
            crc32: 0xA02A_D8A0,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mt1-1.e3",
                size: 0x2000,
                crc32: 0xAA89_94DD,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mt1-2.c3",
                size: 0x2000,
                crc32: 0x3A04_6DD1,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mt1-3.a3",
                size: 0x2000,
                crc32: 0x1CC3_D3F4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mt1-8.n3",
                size: 0x2000,
                crc32: 0x600A_57F5,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mt1-9.m3",
                size: 0x2000,
                crc32: 0x6F9F_2A4E,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mt1-10.k3",
                size: 0x2000,
                crc32: 0xD958_DEF5,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0320,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mmi6349.k2",
                size: 0x0200,
                crc32: 0xC972_4350,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "prom1.f1",
                size: 0x0020,
                crc32: 0xA113_0007,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "prom2.h2",
                size: 0x0100,
                crc32: 0x7606_2638,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `mototour`.
pub static MOTOTOUR_DESC: RomSetDesc = RomSetDesc {
    shortname: "mototour",
    parent: Some("travrusa"),
    bios: None,
    description: "MotoTour / Zippy Race (Tecfri license)",
    year: "1983",
    manufacturer: "Irem (Tecfri license)",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOTOTOUR_REGIONS,
};

static MOTORACE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x12000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mr.cpu",
                size: 0x2000,
                crc32: 0x8903_0B0C,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr1.3l",
                size: 0x2000,
                crc32: 0x0904_ED58,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr2.3k",
                size: 0x2000,
                crc32: 0x8A23_74EC,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr3.3j",
                size: 0x2000,
                crc32: 0x2F04_C341,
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
            name: "mr10.1a",
            size: 0x1000,
            crc32: 0xA02A_D8A0,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mr7.3e",
                size: 0x2000,
                crc32: 0x492A_60BE,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr8.3c",
                size: 0x2000,
                crc32: 0x3A04_6DD1,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr9.3a",
                size: 0x2000,
                crc32: 0x1CC3_D3F4,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mr4.3n",
                size: 0x2000,
                crc32: 0x5CF1_A0D6,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr5.3m",
                size: 0x2000,
                crc32: 0xF75F_2AAD,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mr6.3k",
                size: 0x2000,
                crc32: 0x5188_89A0,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0320,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mmi6349.ij",
                size: 0x0200,
                crc32: 0xC972_4350,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tbp18s.2",
                size: 0x0020,
                crc32: 0xA113_0007,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "tbp24s10.3",
                size: 0x0100,
                crc32: 0x7606_2638,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `motorace`.
pub static MOTORACE_DESC: RomSetDesc = RomSetDesc {
    shortname: "motorace",
    parent: Some("travrusa"),
    bios: None,
    description: "MotoRace USA",
    year: "1983",
    manufacturer: "Irem (Williams license)",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MOTORACE_REGIONS,
};

static SHTRIDER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sr01a.bin",
                size: 0x2000,
                crc32: 0xDE76_D537,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr02a.bin",
                size: 0x2000,
                crc32: 0xCD1E_1BFC,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr03a.bin",
                size: 0x2000,
                crc32: 0x3ADE_11B9,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr04a.bin",
                size: 0x2000,
                crc32: 0x02B9_6EAA,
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
            name: "sr11a.bin",
            size: 0x2000,
            crc32: 0xA839_6B76,
            offset: 0x6000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sr05a.bin",
                size: 0x2000,
                crc32: 0x3444_9F79,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr06a.bin",
                size: 0x2000,
                crc32: 0xDE43_653D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr07a.bin",
                size: 0x2000,
                crc32: 0x3445_B81C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sr08a.bin",
                size: 0x2000,
                crc32: 0x4072_B096,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr09a.bin",
                size: 0x2000,
                crc32: 0xFD4C_C7E6,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr10b.bin",
                size: 0x2000,
                crc32: 0x0A11_7925,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0420,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.bpr",
                size: 0x0100,
                crc32: 0xE9E2_58E5,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.bpr",
                size: 0x0100,
                crc32: 0x6CF4_591C,
                offset: 0x0100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.bpr",
                size: 0x0020,
                crc32: 0xEE97_C581,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.bpr",
                size: 0x0100,
                crc32: 0x5DB4_7092,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `shtrider` (parent).
pub static SHTRIDER_DESC: RomSetDesc = RomSetDesc {
    shortname: "shtrider",
    parent: None,
    bios: None,
    description: "Shot Rider",
    year: "1985",
    manufacturer: "Seibu Kaihatsu",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SHTRIDER_REGIONS,
};

static SHTRIDERA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.bin",
                size: 0x2000,
                crc32: 0xEB51_315C,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.bin",
                size: 0x2000,
                crc32: 0x9767_5D19,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.bin",
                size: 0x2000,
                crc32: 0x78D0_51CD,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.bin",
                size: 0x2000,
                crc32: 0x02B9_6EAA,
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
            name: "11.bin",
            size: 0x2000,
            crc32: 0xA839_6B76,
            offset: 0x6000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "5.bin",
                size: 0x2000,
                crc32: 0x3444_9F79,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6.bin",
                size: 0x2000,
                crc32: 0xDE43_653D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7.bin",
                size: 0x2000,
                crc32: 0x3445_B81C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "8.bin",
                size: 0x2000,
                crc32: 0x4072_B096,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "9.bin",
                size: 0x2000,
                crc32: 0xFD4C_C7E6,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10.bin",
                size: 0x2000,
                crc32: 0x0A11_7925,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0420,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1.bpr",
                size: 0x0100,
                crc32: 0xE9E2_58E5,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2.bpr",
                size: 0x0100,
                crc32: 0x6CF4_591C,
                offset: 0x0100,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4.bpr",
                size: 0x0020,
                crc32: 0xEE97_C581,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3.bpr",
                size: 0x0100,
                crc32: 0x5DB4_7092,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `shtridera`.
pub static SHTRIDERA_DESC: RomSetDesc = RomSetDesc {
    shortname: "shtridera",
    parent: Some("shtrider"),
    bios: None,
    description: "Shot Rider (Sigma license)",
    year: "1984",
    manufacturer: "Seibu Kaihatsu (Sigma license)",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SHTRIDERA_REGIONS,
};

static SHTRIDERB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sr1.20.m3",
                size: 0x2000,
                crc32: 0x8BCA_38D7,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr2.21.l3",
                size: 0x2000,
                crc32: 0x56D4_A66A,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr3.22.k3",
                size: 0x2000,
                crc32: 0x44CA_B4CC,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr4.23.h3",
                size: 0x2000,
                crc32: 0x02B9_6EAA,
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
            name: "sr11.7.a1",
            size: 0x2000,
            crc32: 0xA839_6B76,
            offset: 0x6000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sr5.f3",
                size: 0x2000,
                crc32: 0x3444_9F79,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr6.c3",
                size: 0x2000,
                crc32: 0xDE43_653D,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr7.a3",
                size: 0x2000,
                crc32: 0x3445_B81C,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x6000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "sr8.17.n3",
                size: 0x2000,
                crc32: 0x4072_B096,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr9.18.m3",
                size: 0x2000,
                crc32: 0xFD4C_C7E6,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "sr10.19.k3",
                size: 0x2000,
                crc32: 0x0A11_7925,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "proms",
        total_size: 0x0420,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "6349-2.k2",
                size: 0x0200,
                crc32: 0x8544_87A7,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "prom1.6.f1",
                size: 0x0020,
                crc32: 0xEE97_C581,
                offset: 0x0200,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "prom2.12.h2",
                size: 0x0100,
                crc32: 0x5DB4_7092,
                offset: 0x0220,
                flags: RomFlags::NONE,
            },
        ],
    },
];

/// Static ROM set descriptor for `shtriderb`.
pub static SHTRIDERB_DESC: RomSetDesc = RomSetDesc {
    shortname: "shtriderb",
    parent: Some("shtrider"),
    bios: None,
    description: "Shot Rider (bootleg)",
    year: "1985",
    manufacturer: "bootleg",
    driver_id: "irem_travrusa",
    screen: TRAVRUSA_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SHTRIDERB_REGIONS,
};

/// All parent and clone ROM set descriptors for Traverse USA and Shot Rider hardware.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &TRAVRUSA_DESC,
    &TRAVRUSAB_DESC,
    &TRAVRUSAB2_DESC,
    &MOTOTOUR_DESC,
    &MOTORACE_DESC,
    &SHTRIDER_DESC,
    &SHTRIDERA_DESC,
    &SHTRIDERB_DESC,
];
