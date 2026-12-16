//! Static ROM set manifests for the Irem M52 (`mpatrol`, `alpha1v`) arcade family.
//!
//! ROM metadata extracted from MAME `mame0289` (`m52.cpp`, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::m52::DRIVER_ID;

/// Moon Patrol screen timing (`18.432 MHz / 3`, 240x252 visible @ 56.738 Hz).
const SCREEN_MPATROL: ScreenSpec = ScreenSpec {
    width: 240,
    height: 252,
    refresh_hz: 6_144_000.0 / (384.0 * 282.0),
    orientation: Orientation::Horizontal,
};

/// Alpha One screen timing (`18.432 MHz / 3`, 240x256 visible @ 56.738 Hz).
const SCREEN_ALPHA1V: ScreenSpec = ScreenSpec {
    width: 240,
    height: 256,
    refresh_hz: 6_144_000.0 / (384.0 * 282.0),
    orientation: Orientation::Horizontal,
};

static MPATROL_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpa-1.3m",
                size: 0x1000,
                crc32: 0x5873a860,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpa-2.3l",
                size: 0x1000,
                crc32: 0xf4b85974,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpa-3.3k",
                size: 0x1000,
                crc32: 0x2e1a598c,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpa-4.3j",
                size: 0x1000,
                crc32: 0xdd05b587,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp-s1.1a",
            size: 0x1000,
            crc32: 0x561d3108,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpe-4.3f",
                size: 0x1000,
                crc32: 0xcca6d023,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpe-5.3e",
                size: 0x1000,
                crc32: 0xe3ee7f75,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sp",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpb-2.3m",
                size: 0x1000,
                crc32: 0x707ace5e,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpb-1.3n",
                size: 0x1000,
                crc32: 0x9b72133a,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bg0",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-1.3l",
            size: 0x1000,
            crc32: 0xc46a7f72,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg1",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-2.3k",
            size: 0x1000,
            crc32: 0xc7aa1fb0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg2",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-3.3h",
            size: 0x1000,
            crc32: 0xa0919392,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx_pal",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-4.2a",
            size: 0x200,
            crc32: 0x07f99284,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-3.1m",
            size: 0x20,
            crc32: 0x6a57eff2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-1.1f",
            size: 0x20,
            crc32: 0x26979b13,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_clut",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-2.2h",
            size: 0x100,
            crc32: 0x7ae4cd97,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static MPATROL: RomSetDesc = RomSetDesc {
    shortname: "mpatrol",
    parent: None,
    bios: None,
    description: "Moon Patrol",
    year: "1982",
    manufacturer: "Irem",
    driver_id: DRIVER_ID,
    screen: SCREEN_MPATROL,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MPATROL_REGIONS,
};

static MPATROLW_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpa-1w.3m",
                size: 0x1000,
                crc32: 0xbaa1a1d4,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpa-2w.3l",
                size: 0x1000,
                crc32: 0x52459e51,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpa-3w.3k",
                size: 0x1000,
                crc32: 0x9b249fe5,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpa-4w.3j",
                size: 0x1000,
                crc32: 0xfee76972,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp-s1.1a",
            size: 0x1000,
            crc32: 0x561d3108,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpe-4w.3f",
                size: 0x1000,
                crc32: 0xcaaba2d9,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpe-5w.3e",
                size: 0x1000,
                crc32: 0xf56e01fe,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sp",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpb-2.3m",
                size: 0x1000,
                crc32: 0x707ace5e,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpb-1.3n",
                size: 0x1000,
                crc32: 0x9b72133a,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bg0",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-1.3l",
            size: 0x1000,
            crc32: 0xc46a7f72,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg1",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-2.3k",
            size: 0x1000,
            crc32: 0xc7aa1fb0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg2",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-3.3h",
            size: 0x1000,
            crc32: 0xa0919392,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx_pal",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-4a.2a",
            size: 0x200,
            crc32: 0xcb0a5ff3,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-3.1m",
            size: 0x20,
            crc32: 0x6a57eff2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-1.1f",
            size: 0x20,
            crc32: 0x26979b13,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_clut",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-2.2h",
            size: 0x100,
            crc32: 0x7ae4cd97,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static MPATROLW: RomSetDesc = RomSetDesc {
    shortname: "mpatrolw",
    parent: Some("mpatrol"),
    bios: None,
    description: "Moon Patrol (Williams)",
    year: "1982",
    manufacturer: "Irem (Williams license)",
    driver_id: DRIVER_ID,
    screen: SCREEN_MPATROL,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MPATROLW_REGIONS,
};

static MRANGER_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpa-1.3m",
                size: 0x1000,
                crc32: 0x5873a860,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mra-2.3l",
                size: 0x1000,
                crc32: 0x217dd431,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mra-3.3k",
                size: 0x1000,
                crc32: 0x9f0af7b2,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mra-4.3j",
                size: 0x1000,
                crc32: 0x7fe8e2cd,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mp-s1.1a",
            size: 0x1000,
            crc32: 0x561d3108,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpe-4.3f",
                size: 0x1000,
                crc32: 0xcca6d023,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpe-5.3e",
                size: 0x1000,
                crc32: 0xe3ee7f75,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sp",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "mpb-2.3m",
                size: 0x1000,
                crc32: 0x707ace5e,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "mpb-1.3n",
                size: 0x1000,
                crc32: 0x9b72133a,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bg0",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-1.3l",
            size: 0x1000,
            crc32: 0xc46a7f72,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg1",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-2.3k",
            size: 0x1000,
            crc32: 0xc7aa1fb0,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg2",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[RomEntry {
            name: "mpe-3.3h",
            size: 0x1000,
            crc32: 0xa0919392,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx_pal",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-4.2a",
            size: 0x200,
            crc32: 0x07f99284,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-3.1m",
            size: 0x20,
            crc32: 0x6a57eff2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-1.1f",
            size: 0x20,
            crc32: 0x26979b13,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_clut",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mpc-2.2h",
            size: 0x100,
            crc32: 0x7ae4cd97,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static MRANGER: RomSetDesc = RomSetDesc {
    shortname: "mranger",
    parent: Some("mpatrol"),
    bios: None,
    description: "Moon Ranger (bootleg of Moon Patrol)",
    year: "1982",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: SCREEN_MPATROL,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: MRANGER_REGIONS,
};

static ALPHA1V_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "2-m3",
                size: 0x1000,
                crc32: 0x3a679d34,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "3-l3",
                size: 0x1000,
                crc32: 0x2f09df64,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "4-k3",
                size: 0x1000,
                crc32: 0x64fb9c8a,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "5-j3",
                size: 0x1000,
                crc32: 0xd1643d18,
                offset: 0x3000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "6-h3",
                size: 0x1000,
                crc32: 0xcf34ab51,
                offset: 0x4000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7-f3",
                size: 0x1000,
                crc32: 0x99db9781,
                offset: 0x5000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "7a e3",
                size: 0x1000,
                crc32: 0x3b0b4b0d,
                offset: 0x6000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "1-a1",
            size: 0x1000,
            crc32: 0x9e07fdd5,
            offset: 0x7000,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "tx",
        total_size: 0x2000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "13-f3",
                size: 0x1000,
                crc32: 0x4b799229,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "14-e3",
                size: 0x1000,
                crc32: 0xcf00c737,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sp",
        total_size: 0x3000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "15-n3",
                size: 0x1000,
                crc32: 0xdc26df76,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "16-l3",
                size: 0x1000,
                crc32: 0x39b9863b,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "17-k3",
                size: 0x1000,
                crc32: 0xcfd90773,
                offset: 0x2000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bg0",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[
            RomEntry {
                name: "11-k3",
                size: 0x1000,
                crc32: 0x7659440a,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "12-jh3",
                size: 0x1000,
                crc32: 0x7659440a,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "bg1",
        total_size: 0x2000,
        fill_byte: 0xff,
        entries: &[
            RomEntry {
                name: "9-n3",
                size: 0x1000,
                crc32: 0x0fdb7d13,
                offset: 0x0,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "10-lm3",
                size: 0x1000,
                crc32: 0x9dde3a75,
                offset: 0x1000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc { name: "bg2", total_size: 0x2000, fill_byte: 0xff, entries: &[] },
    RomRegionDesc {
        name: "tx_pal",
        total_size: 0x200,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "63s481-a2",
            size: 0x200,
            crc32: 0x58678ea8,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "bg_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "18s030-m1",
            size: 0x20,
            crc32: 0x6a57eff2,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_pal",
        total_size: 0x20,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mb7051-f1",
            size: 0x20,
            crc32: 0xd8bdd0df,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
    RomRegionDesc {
        name: "spr_clut",
        total_size: 0x100,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "mb7052-h2",
            size: 0x100,
            crc32: 0xce9f0ef9,
            offset: 0x0,
            flags: RomFlags::NONE,
        }],
    },
];

static ALPHA1V: RomSetDesc = RomSetDesc {
    shortname: "alpha1v",
    parent: None,
    bios: None,
    description: "Alpha One (Vision Electronics)",
    year: "1988",
    manufacturer: "Vision Electronics",
    driver_id: DRIVER_ID,
    screen: SCREEN_ALPHA1V,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: ALPHA1V_REGIONS,
};

/// All Irem M52 parent and clone ROM set descriptors.
pub static ROM_SETS: &[&RomSetDesc] = &[&MPATROL, &MPATROLW, &MRANGER, &ALPHA1V];
