//! Static ROM set descriptors for the Data East / Mitchell Funky Jet & Sotsugyo
//! Shousho (`funkyjet`) DECO 16-bit 68000 hardware family (6 sets from audited MAME
//! `mame0289` `src/mame/dataeast/funkyjet.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::funkyjet::DRIVER_ID;

const FUNKYJET_SCREEN: ScreenSpec =
    ScreenSpec { width: 320, height: 240, refresh_hz: 58.0, orientation: Orientation::Horizontal };

static FUNKYJET_TILES: &[RomEntry] = &[RomEntry {
    name: "mat02",
    size: 0x8_0000,
    crc32: 0xe4b9_4c7e,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static FUNKYJET_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "mat01",
        size: 0x8_0000,
        crc32: 0x2409_3a8d,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "mat00",
        size: 0x8_0000,
        crc32: 0xfbda_0228,
        offset: 0x8_0000,
        flags: RomFlags::NONE,
    },
];

static FUNKYJET_AUDIO_W: &[RomEntry] = &[RomEntry {
    name: "jk02.16f",
    size: 0x1_0000,
    crc32: 0x748c_0bd8,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static FUNKYJET_OKI_W: &[RomEntry] = &[RomEntry {
    name: "jk03.15h",
    size: 0x2_0000,
    crc32: 0x69a0_eaf7,
    offset: 0x0_0000,
    flags: RomFlags::BAD_DUMP,
}];

// --- funkyjet (World, rev 1) ---

static FUNKYJET_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jk00-1.12f",
        size: 0x4_0000,
        crc32: 0xce61_579d,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jk01-1.13f",
        size: 0x4_0000,
        crc32: 0x274d_04be,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static FUNKYJET_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: FUNKYJET_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: FUNKYJET_AUDIO_W,
    },
    RomRegionDesc { name: "tiles", total_size: 0x8_0000, fill_byte: 0x00, entries: FUNKYJET_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: FUNKYJET_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x4_0000, fill_byte: 0x00, entries: FUNKYJET_OKI_W },
];

static FUNKYJET_DESC: RomSetDesc = RomSetDesc {
    shortname: "funkyjet",
    parent: None,
    bios: None,
    description: "Funky Jet (World, rev 1)",
    year: "1992",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: FUNKYJET_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FUNKYJET_REGIONS,
};

// --- funkyjeta (World) ---

static FUNKYJETA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jk00.12f",
        size: 0x4_0000,
        crc32: 0x7120_89c1,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jk01.13f",
        size: 0x4_0000,
        crc32: 0xbe39_20d7,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static FUNKYJETA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: FUNKYJETA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: FUNKYJET_AUDIO_W,
    },
    RomRegionDesc { name: "tiles", total_size: 0x8_0000, fill_byte: 0x00, entries: FUNKYJET_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: FUNKYJET_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x4_0000, fill_byte: 0x00, entries: FUNKYJET_OKI_W },
];

static FUNKYJETA_DESC: RomSetDesc = RomSetDesc {
    shortname: "funkyjeta",
    parent: Some("funkyjet"),
    bios: None,
    description: "Funky Jet (World)",
    year: "1992",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: FUNKYJET_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FUNKYJETA_REGIONS,
};

// --- funkyjeta2 (Korea, prototype?) ---

static FUNKYJETA2_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "12f",
        size: 0x4_0000,
        crc32: 0xa18d_e697,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "13f",
        size: 0x4_0000,
        crc32: 0x695a_27cd,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static FUNKYJETA2_AUDIO: &[RomEntry] = &[RomEntry {
    name: "16f",
    size: 0x1_0000,
    crc32: 0x748c_0bd8,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static FUNKYJETA2_OKI: &[RomEntry] = &[RomEntry {
    name: "15h",
    size: 0x2_0000,
    crc32: 0xd7c0_f0fe,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static FUNKYJETA2_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: FUNKYJETA2_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: FUNKYJETA2_AUDIO,
    },
    RomRegionDesc { name: "tiles", total_size: 0x8_0000, fill_byte: 0x00, entries: FUNKYJET_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: FUNKYJET_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x4_0000, fill_byte: 0x00, entries: FUNKYJETA2_OKI },
];

static FUNKYJETA2_DESC: RomSetDesc = RomSetDesc {
    shortname: "funkyjeta2",
    parent: Some("funkyjet"),
    bios: None,
    description: "Funky Jet (Korea, prototype?)",
    year: "1992",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: FUNKYJET_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FUNKYJETA2_REGIONS,
};

// --- funkyjetj (Japan, rev 2) ---

static FUNKYJETJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "jh00-2.11f",
        size: 0x4_0000,
        crc32: 0x5b98_b700,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "jh01-2.13f",
        size: 0x4_0000,
        crc32: 0x2128_0220,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static FUNKYJETJ_AUDIO: &[RomEntry] = &[RomEntry {
    name: "jh02.16f",
    size: 0x1_0000,
    crc32: 0x748c_0bd8,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static FUNKYJETJ_OKI: &[RomEntry] = &[RomEntry {
    name: "jh03.15h",
    size: 0x2_0000,
    crc32: 0x69a0_eaf7,
    offset: 0x0_0000,
    flags: RomFlags::BAD_DUMP,
}];

static FUNKYJETJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: FUNKYJETJ_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: FUNKYJETJ_AUDIO,
    },
    RomRegionDesc { name: "tiles", total_size: 0x8_0000, fill_byte: 0x00, entries: FUNKYJET_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: FUNKYJET_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x4_0000, fill_byte: 0x00, entries: FUNKYJETJ_OKI },
];

static FUNKYJETJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "funkyjetj",
    parent: Some("funkyjet"),
    bios: None,
    description: "Funky Jet (Japan, rev 2)",
    year: "1992",
    manufacturer: "Mitchell (Data East Corporation license)",
    driver_id: DRIVER_ID,
    screen: FUNKYJET_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: FUNKYJETJ_REGIONS,
};

// --- sotsugyo (Sotsugyo Shousho, Japan) ---

static SOTSUGYO_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "03.12f",
        size: 0x4_0000,
        crc32: 0xd175_dfd1,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "04.13f",
        size: 0x4_0000,
        crc32: 0x2072_477c,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static SOTSUGYO_AUDIO: &[RomEntry] = &[RomEntry {
    name: "sb020.16f",
    size: 0x1_0000,
    crc32: 0xbaf5_ec93,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static SOTSUGYO_TILES: &[RomEntry] = &[RomEntry {
    name: "02.2f",
    size: 0x8_0000,
    crc32: 0x337b_1451,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static SOTSUGYO_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "01.4a",
        size: 0x8_0000,
        crc32: 0xfa10_dd54,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "00.2a",
        size: 0x8_0000,
        crc32: 0xd35a_14ef,
        offset: 0x8_0000,
        flags: RomFlags::NONE,
    },
];

static SOTSUGYO_OKI: &[RomEntry] = &[RomEntry {
    name: "sb030.15h",
    size: 0x2_0000,
    crc32: 0x1ea4_3f48,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static SOTSUGYO_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: SOTSUGYO_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: SOTSUGYO_AUDIO,
    },
    RomRegionDesc { name: "tiles", total_size: 0x8_0000, fill_byte: 0x00, entries: SOTSUGYO_TILES },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: SOTSUGYO_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x4_0000, fill_byte: 0x00, entries: SOTSUGYO_OKI },
];

static SOTSUGYO_DESC: RomSetDesc = RomSetDesc {
    shortname: "sotsugyo",
    parent: None,
    bios: None,
    description: "Sotsugyo Shousho (Japan)",
    year: "1995",
    manufacturer: "Mitchell (Atlus license)",
    driver_id: DRIVER_ID,
    screen: FUNKYJET_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SOTSUGYO_REGIONS,
};

// --- sotsugyok (Jor-eop Jeungmyeongseo, Korea) ---

static SOTSUGYOK_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "27c020.12f",
        size: 0x4_0000,
        crc32: 0x147a_794d,
        offset: 0x0_0000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "27c020.13f",
        size: 0x4_0000,
        crc32: 0xd59f_270e,
        offset: 0x0_0001,
        flags: RomFlags::SKIP_1,
    },
];

static SOTSUGYOK_AUDIO: &[RomEntry] = &[RomEntry {
    name: "27c512.16f",
    size: 0x1_0000,
    crc32: 0xbaf5_ec93,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static SOTSUGYOK_TILES: &[RomEntry] = &[RomEntry {
    name: "27c4000.2f",
    size: 0x8_0000,
    crc32: 0x8a76_a083,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static SOTSUGYOK_SPRITES: &[RomEntry] = &[
    RomEntry {
        name: "27c4000.4a",
        size: 0x8_0000,
        crc32: 0x69de_4049,
        offset: 0x0_0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "27c4000.2a",
        size: 0x8_0000,
        crc32: 0x9092_cc83,
        offset: 0x8_0000,
        flags: RomFlags::NONE,
    },
];

static SOTSUGYOK_OKI: &[RomEntry] = &[RomEntry {
    name: "27c010.15h",
    size: 0x2_0000,
    crc32: 0x1ea4_3f48,
    offset: 0x0_0000,
    flags: RomFlags::NONE,
}];

static SOTSUGYOK_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x8_0000,
        fill_byte: 0xFF,
        entries: SOTSUGYOK_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x1_0000,
        fill_byte: 0xFF,
        entries: SOTSUGYOK_AUDIO,
    },
    RomRegionDesc {
        name: "tiles",
        total_size: 0x8_0000,
        fill_byte: 0x00,
        entries: SOTSUGYOK_TILES,
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x10_0000,
        fill_byte: 0x00,
        entries: SOTSUGYOK_SPRITES,
    },
    RomRegionDesc { name: "oki", total_size: 0x4_0000, fill_byte: 0x00, entries: SOTSUGYOK_OKI },
];

static SOTSUGYOK_DESC: RomSetDesc = RomSetDesc {
    shortname: "sotsugyok",
    parent: Some("sotsugyo"),
    bios: None,
    description: "Jor-eop Jeungmyeongseo (Korea)",
    year: "1996",
    manufacturer: "Mitchell",
    driver_id: DRIVER_ID,
    screen: FUNKYJET_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: SOTSUGYOK_REGIONS,
};

/// All registered ROM sets for the Funky Jet / Sotsugyo Shousho board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &FUNKYJET_DESC,
    &FUNKYJETA_DESC,
    &FUNKYJETA2_DESC,
    &FUNKYJETJ_DESC,
    &SOTSUGYO_DESC,
    &SOTSUGYOK_DESC,
];
