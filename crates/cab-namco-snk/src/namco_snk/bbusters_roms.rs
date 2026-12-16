//! Static ROM set manifests for SNK Beast Busters (`bbusters`) games and clones.
//!
//! Extracted from audited MAME `mame0289` (`src/mame/snk/bbusters.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

const BBUSTERS_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

const AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bb-1.e6",
        size: 0x10000,
        crc32: 0x4360F2EE,
        offset: 0x000000,
        flags: RomFlags::NONE,
    }],
};

const TX_TILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "tx_tiles",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bb-10.l9",
        size: 0x20000,
        crc32: 0x490C0D9B,
        offset: 0x000000,
        flags: RomFlags::NONE,
    }],
};

const SPRITES1_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites1",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bb-f11.m16",
            size: 0x80000,
            crc32: 0x39FDF9C0,
            offset: 0x000000,
            flags: RomFlags::SWAP_16,
        },
        RomEntry {
            name: "bb-f12.m13",
            size: 0x80000,
            crc32: 0x69EE046B,
            offset: 0x080000,
            flags: RomFlags::SWAP_16,
        },
        RomEntry {
            name: "bb-f13.m12",
            size: 0x80000,
            crc32: 0xF5EF840E,
            offset: 0x100000,
            flags: RomFlags::SWAP_16,
        },
        RomEntry {
            name: "bb-f14.m11",
            size: 0x80000,
            crc32: 0x1A7DF3BB,
            offset: 0x180000,
            flags: RomFlags::SWAP_16,
        },
    ],
};

const SPRITES2_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites2",
    total_size: 0x200000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bb-f21.l10",
            size: 0x80000,
            crc32: 0x530F595B,
            offset: 0x000000,
            flags: RomFlags::SWAP_16,
        },
        RomEntry {
            name: "bb-f22.l12",
            size: 0x80000,
            crc32: 0x889C562E,
            offset: 0x080000,
            flags: RomFlags::SWAP_16,
        },
        RomEntry {
            name: "bb-f23.l13",
            size: 0x80000,
            crc32: 0xC89FE0DA,
            offset: 0x100000,
            flags: RomFlags::SWAP_16,
        },
        RomEntry {
            name: "bb-f24.l15",
            size: 0x80000,
            crc32: 0xE0D81359,
            offset: 0x180000,
            flags: RomFlags::SWAP_16,
        },
    ],
};

const BG1_TILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "bg1_tiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bb-back1.m4",
        size: 0x80000,
        crc32: 0xB5445313,
        offset: 0x000000,
        flags: RomFlags::NONE,
    }],
};

const BG2_TILES_REGION: RomRegionDesc = RomRegionDesc {
    name: "bg2_tiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bb-back2.m6",
        size: 0x80000,
        crc32: 0x8BE996F6,
        offset: 0x000000,
        flags: RomFlags::NONE,
    }],
};

const SCALE_TABLE1_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites1:scale_table",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bb-6.e7",
            size: 0x10000,
            crc32: 0x61F3DE03,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bb-7.h7",
            size: 0x10000,
            crc32: 0x61F3DE03,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
    ],
};

const SCALE_TABLE2_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites2:scale_table",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bb-8.a14",
            size: 0x10000,
            crc32: 0x61F3DE03,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "bb-9.c14",
            size: 0x10000,
            crc32: 0x61F3DE03,
            offset: 0x000000,
            flags: RomFlags::NONE,
        },
    ],
};

const ADPCMA_REGION: RomRegionDesc = RomRegionDesc {
    name: "ymsnd:adpcma",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bb-pcma.l5",
        size: 0x80000,
        crc32: 0x44CD5BFE,
        offset: 0x000000,
        flags: RomFlags::NONE,
    }],
};

const ADPCMB_REGION: RomRegionDesc = RomRegionDesc {
    name: "ymsnd:adpcmb",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "bb-pcmb.l3",
        size: 0x80000,
        crc32: 0xC8D5DD53,
        offset: 0x000000,
        flags: RomFlags::NONE,
    }],
};

static BBUSTERS_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bb-3.k10",
                size: 0x20000,
                crc32: 0x04DA1820,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-5.k12",
                size: 0x20000,
                crc32: 0x777E0611,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-2.k8",
                size: 0x20000,
                crc32: 0x20141805,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-4.k11",
                size: 0x20000,
                crc32: 0xD482E0E9,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    AUDIO_REGION,
    TX_TILES_REGION,
    SPRITES1_REGION,
    SPRITES2_REGION,
    BG1_TILES_REGION,
    BG2_TILES_REGION,
    SCALE_TABLE1_REGION,
    SCALE_TABLE2_REGION,
    ADPCMA_REGION,
    ADPCMB_REGION,
];

static BBUSTERSU_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bb-ver3-u3.k10",
                size: 0x20000,
                crc32: 0xC80EC3BC,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-ver3-u5.k12",
                size: 0x20000,
                crc32: 0x5DED86D1,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-2.k8",
                size: 0x20000,
                crc32: 0x20141805,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-4.k11",
                size: 0x20000,
                crc32: 0xD482E0E9,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    AUDIO_REGION,
    TX_TILES_REGION,
    SPRITES1_REGION,
    SPRITES2_REGION,
    BG1_TILES_REGION,
    BG2_TILES_REGION,
    SCALE_TABLE1_REGION,
    SCALE_TABLE2_REGION,
    ADPCMA_REGION,
    ADPCMB_REGION,
];

static BBUSTERSUA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bb-ver2-u3.k10",
                size: 0x20000,
                crc32: 0x6930088B,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-ver2-u5.k12",
                size: 0x20000,
                crc32: 0xCFDB2C6C,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-2.k8",
                size: 0x20000,
                crc32: 0x20141805,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-4.k11",
                size: 0x20000,
                crc32: 0xD482E0E9,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    AUDIO_REGION,
    TX_TILES_REGION,
    SPRITES1_REGION,
    SPRITES2_REGION,
    BG1_TILES_REGION,
    BG2_TILES_REGION,
    SCALE_TABLE1_REGION,
    SCALE_TABLE2_REGION,
    ADPCMA_REGION,
    ADPCMB_REGION,
];

static BBUSTERSJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bb3_ver2_j3.k10",
                size: 0x20000,
                crc32: 0x6A1CD941,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb5_ver2_j3.k12",
                size: 0x20000,
                crc32: 0x7B180752,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-2.k8",
                size: 0x20000,
                crc32: 0x20141805,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-4.k11",
                size: 0x20000,
                crc32: 0xD482E0E9,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    AUDIO_REGION,
    TX_TILES_REGION,
    SPRITES1_REGION,
    SPRITES2_REGION,
    BG1_TILES_REGION,
    BG2_TILES_REGION,
    SCALE_TABLE1_REGION,
    SCALE_TABLE2_REGION,
    ADPCMA_REGION,
    ADPCMB_REGION,
];

static BBUSTERSJA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "bb3_ver2_j2.k10",
                size: 0x20000,
                crc32: 0x605EB62F,
                offset: 0x000000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb5_ver2_j2.k12",
                size: 0x20000,
                crc32: 0x9DEEA26F,
                offset: 0x000001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-2.k8",
                size: 0x20000,
                crc32: 0x20141805,
                offset: 0x040000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "bb-4.k11",
                size: 0x20000,
                crc32: 0xD482E0E9,
                offset: 0x040001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    AUDIO_REGION,
    TX_TILES_REGION,
    SPRITES1_REGION,
    SPRITES2_REGION,
    BG1_TILES_REGION,
    BG2_TILES_REGION,
    SCALE_TABLE1_REGION,
    SCALE_TABLE2_REGION,
    ADPCMA_REGION,
    ADPCMB_REGION,
];

/// Beast Busters (World) parent set.
static BBUSTERS: RomSetDesc = RomSetDesc {
    shortname: "bbusters",
    parent: None,
    bios: None,
    description: "Beast Busters (World)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "bbusters",
    screen: BBUSTERS_SCREEN,
    players: 3,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BBUSTERS_REGIONS,
};

/// Beast Busters (US, Version 3) clone set.
static BBUSTERSU: RomSetDesc = RomSetDesc {
    shortname: "bbustersu",
    parent: Some("bbusters"),
    bios: None,
    description: "Beast Busters (US, Version 3)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "bbusters",
    screen: BBUSTERS_SCREEN,
    players: 3,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BBUSTERSU_REGIONS,
};

/// Beast Busters (US, Version 2) clone set.
static BBUSTERSUA: RomSetDesc = RomSetDesc {
    shortname: "bbustersua",
    parent: Some("bbusters"),
    bios: None,
    description: "Beast Busters (US, Version 2)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "bbusters",
    screen: BBUSTERS_SCREEN,
    players: 3,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BBUSTERSUA_REGIONS,
};

/// Beast Busters (Japan, Version 2, 3 Player) clone set.
static BBUSTERSJ: RomSetDesc = RomSetDesc {
    shortname: "bbustersj",
    parent: Some("bbusters"),
    bios: None,
    description: "Beast Busters (Japan, Version 2, 3 Player)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "bbusters",
    screen: BBUSTERS_SCREEN,
    players: 3,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BBUSTERSJ_REGIONS,
};

/// Beast Busters (Japan, Version 2, 2 Player) clone set.
static BBUSTERSJA: RomSetDesc = RomSetDesc {
    shortname: "bbustersja",
    parent: Some("bbusters"),
    bios: None,
    description: "Beast Busters (Japan, Version 2, 2 Player)",
    year: "1989",
    manufacturer: "SNK",
    driver_id: "bbusters",
    screen: BBUSTERS_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: BBUSTERSJA_REGIONS,
};

/// All parent and clone ROM set manifests for Beast Busters hardware (5 sets: 1 parent + 4 clones).
pub static ROM_SETS: &[&RomSetDesc] =
    &[&BBUSTERS, &BBUSTERSU, &BBUSTERSUA, &BBUSTERSJ, &BBUSTERSJA];
