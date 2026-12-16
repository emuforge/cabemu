//! Static ROM set descriptors for the Data East DECO16 Liberation / Boomer Rang'r
//! (`liberate`) board family (7 sets from audited MAME `mame0289`
//! `src/mame/dataeast/liberate.cpp`, `BSD-3-Clause`).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

use super::liberate::DRIVER_ID;

const LIBERATE_SCREEN: ScreenSpec =
    ScreenSpec { width: 256, height: 240, refresh_hz: 60.0, orientation: Orientation::Rotate270 };

// --- boomrang (Boomer Rang'r / Genesis set 1) ---

static BOOMRANG_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bp13.9k",
        size: 0x4000,
        crc32: 0xb704_39b1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp14.11k",
        size: 0x4000,
        crc32: 0x9805_0e13,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static BOOMRANG_AUDIO: &[RomEntry] = &[RomEntry {
    name: "bp11.11f",
    size: 0x4000,
    crc32: 0xd610_6f00,
    offset: 0xc000,
    flags: RomFlags::NONE,
}];

static BOOMRANG_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bp04.7b",
        size: 0x4000,
        crc32: 0x5d4b_12eb,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp06.10b",
        size: 0x4000,
        crc32: 0x5a18_296e,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp08.13b",
        size: 0x4000,
        crc32: 0x4cdb_30d9,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static BOOMRANG_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bp02.4b",
        size: 0x4000,
        crc32: 0xf3c2_b84f,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp00.1b",
        size: 0x4000,
        crc32: 0x3370_cf6e,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static BOOMRANG_USER1: &[RomEntry] = &[RomEntry {
    name: "bp10.10a",
    size: 0x4000,
    crc32: 0xdd18_a96f,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BOOMRANG_PROMS: &[RomEntry] = &[RomEntry {
    name: "82s123.5l",
    size: 0x0020,
    crc32: 0xa71e_19ff,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BOOMRANG_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: BOOMRANG_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BOOMRANG_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0xc000, fill_byte: 0x00, entries: BOOMRANG_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: BOOMRANG_GFX2 },
    RomRegionDesc { name: "user1", total_size: 0x4000, fill_byte: 0x00, entries: BOOMRANG_USER1 },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: BOOMRANG_PROMS },
];

static BOOMRANG_DESC: RomSetDesc = RomSetDesc {
    shortname: "boomrang",
    parent: None,
    bios: None,
    description: "Boomer Rang'r / Genesis (set 1)",
    year: "1983",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: LIBERATE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOOMRANG_REGIONS,
};

// --- boomranga ---

static BOOMRANGA_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bp12-2",
        size: 0x2000,
        crc32: 0x87fc_2f0b,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp13-2",
        size: 0x2000,
        crc32: 0x8e86_4764,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp14-",
        size: 0x2000,
        crc32: 0x0a64_018a,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp15-",
        size: 0x2000,
        crc32: 0xd23a_5c31,
        offset: 0xe000,
        flags: RomFlags::NONE,
    },
];

static BOOMRANGA_AUDIO: &[RomEntry] = &[RomEntry {
    name: "bp11-",
    size: 0x2000,
    crc32: 0xbbaf_e1ff,
    offset: 0xc000,
    flags: RomFlags::NONE,
}];

static BOOMRANGA_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bp03-",
        size: 0x2000,
        crc32: 0x3356_5e00,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp04-",
        size: 0x2000,
        crc32: 0xab3c_cae2,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp05-",
        size: 0x2000,
        crc32: 0x8a8d_25fa,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp06-",
        size: 0x2000,
        crc32: 0xaa64_bacd,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp07-",
        size: 0x2000,
        crc32: 0x6c73_70aa,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp08-",
        size: 0x2000,
        crc32: 0x348b_d0cc,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static BOOMRANGA_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bp01-",
        size: 0x2000,
        crc32: 0xb400_0aff,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp02-",
        size: 0x2000,
        crc32: 0x9004_4512,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp00-",
        size: 0x2000,
        crc32: 0xe335_64e5,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static BOOMRANGA_USER1: &[RomEntry] = &[
    RomEntry {
        name: "bp10-",
        size: 0x2000,
        crc32: 0xcb3b_0f60,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp09-",
        size: 0x2000,
        crc32: 0xa64a_c71d,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static BOOMRANGA_PROMS: &[RomEntry] = &[RomEntry {
    name: "ap-16.5l",
    size: 0x0020,
    crc32: 0xa71e_19ff,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static BOOMRANGA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BOOMRANGA_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: BOOMRANGA_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0xc000, fill_byte: 0x00, entries: BOOMRANGA_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: BOOMRANGA_GFX2 },
    RomRegionDesc { name: "user1", total_size: 0x4000, fill_byte: 0x00, entries: BOOMRANGA_USER1 },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: BOOMRANGA_PROMS },
];

static BOOMRANGA_DESC: RomSetDesc = RomSetDesc {
    shortname: "boomranga",
    parent: Some("boomrang"),
    bios: None,
    description: "Boomer Rang'r / Genesis (set 2)",
    year: "1983",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: LIBERATE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: BOOMRANGA_REGIONS,
};

// --- kamikcab (Kamikaze Cabbie) ---

static KAMIKCAB_MAIN: &[RomEntry] = &[RomEntry {
    name: "bp11",
    size: 0x4000,
    crc32: 0xa69e_5580,
    offset: 0x8000,
    flags: RomFlags::NONE,
}];

static KAMIKCAB_AUDIO: &[RomEntry] = &[RomEntry {
    name: "bp09",
    size: 0x2000,
    crc32: 0x16b1_3676,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static KAMIKCAB_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bp04",
        size: 0x4000,
        crc32: 0xb471_542d,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp06",
        size: 0x4000,
        crc32: 0x4bf9_6d0d,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp08",
        size: 0x4000,
        crc32: 0xb475_6bed,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
];

static KAMIKCAB_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bp02",
        size: 0x4000,
        crc32: 0x7729_9e6e,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp00",
        size: 0x2000,
        crc32: 0xc20c_a7ca,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static KAMIKCAB_USER1: &[RomEntry] = &[RomEntry {
    name: "bp12",
    size: 0x4000,
    crc32: 0x8c8f_5d35,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static KAMIKCAB_PROMS: &[RomEntry] = &[RomEntry {
    name: "bp15",
    size: 0x0020,
    crc32: 0x30d3_acce,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static KAMIKCAB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: KAMIKCAB_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KAMIKCAB_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0xc000, fill_byte: 0x00, entries: KAMIKCAB_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: KAMIKCAB_GFX2 },
    RomRegionDesc { name: "user1", total_size: 0x4000, fill_byte: 0x00, entries: KAMIKCAB_USER1 },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: KAMIKCAB_PROMS },
];

static KAMIKCAB_DESC: RomSetDesc = RomSetDesc {
    shortname: "kamikcab",
    parent: None,
    bios: None,
    description: "Kamikaze Cabbie",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: LIBERATE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: KAMIKCAB_REGIONS,
};

// --- yellowcbj ---

static YELLOWCBJ_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bp10.bin",
        size: 0x2000,
        crc32: 0x1024_f2f1,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp11.bin",
        size: 0x2000,
        crc32: 0x63cd_ee83,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static YELLOWCBJ_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bp03.bin",
        size: 0x2000,
        crc32: 0x6761_d767,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp04.bin",
        size: 0x2000,
        crc32: 0x5551_7196,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp05.rom",
        size: 0x2000,
        crc32: 0x3365_8fd9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp06.rom",
        size: 0x2000,
        crc32: 0xfbc2_0f07,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp07.rom",
        size: 0x2000,
        crc32: 0x061f_9e54,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp08.rom",
        size: 0x2000,
        crc32: 0x2ace_626d,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static YELLOWCBJ_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bp01.bin",
        size: 0x2000,
        crc32: 0x8e92_a253,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp02.bin",
        size: 0x2000,
        crc32: 0x47ad_a1bb,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bp00.bin",
        size: 0x2000,
        crc32: 0x9ead_0da1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static YELLOWCBJ_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: YELLOWCBJ_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KAMIKCAB_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0xc000, fill_byte: 0x00, entries: YELLOWCBJ_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: YELLOWCBJ_GFX2 },
    RomRegionDesc { name: "user1", total_size: 0x4000, fill_byte: 0x00, entries: KAMIKCAB_USER1 },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: KAMIKCAB_PROMS },
];

static YELLOWCBJ_DESC: RomSetDesc = RomSetDesc {
    shortname: "yellowcbj",
    parent: Some("kamikcab"),
    bios: None,
    description: "Yellow Cab (Japan)",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: LIBERATE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: YELLOWCBJ_REGIONS,
};

// --- yellowcbb ---

static YELLOWCBB_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "rom11.rom",
        size: 0x2000,
        crc32: 0xaf97_d530,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom10.rom",
        size: 0x2000,
        crc32: 0x33c3_e9b9,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static YELLOWCBB_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "rom3.rom",
        size: 0x2000,
        crc32: 0x6761_d767,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom4.rom",
        size: 0x2000,
        crc32: 0x5551_7196,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom5.rom",
        size: 0x2000,
        crc32: 0x3365_8fd9,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom6.rom",
        size: 0x2000,
        crc32: 0xfbc2_0f07,
        offset: 0x6000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom7.rom",
        size: 0x2000,
        crc32: 0x061f_9e54,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom8.rom",
        size: 0x2000,
        crc32: 0x2ace_626d,
        offset: 0xa000,
        flags: RomFlags::NONE,
    },
];

static YELLOWCBB_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "rom1.rom",
        size: 0x2000,
        crc32: 0x8e92_a253,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom2.rom",
        size: 0x2000,
        crc32: 0x47ad_a1bb,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "rom0.rom",
        size: 0x2000,
        crc32: 0x9ead_0da1,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static YELLOWCBB_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: YELLOWCBB_MAIN,
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: KAMIKCAB_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0xc000, fill_byte: 0x00, entries: YELLOWCBB_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: YELLOWCBB_GFX2 },
    RomRegionDesc { name: "user1", total_size: 0x4000, fill_byte: 0x00, entries: KAMIKCAB_USER1 },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: KAMIKCAB_PROMS },
];

static YELLOWCBB_DESC: RomSetDesc = RomSetDesc {
    shortname: "yellowcbb",
    parent: Some("kamikcab"),
    bios: None,
    description: "Yellow Cab (bootleg)",
    year: "1984",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: LIBERATE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: YELLOWCBB_REGIONS,
};

// --- liberate (Liberation) ---

static LIBERATE_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bt12-2.bin",
        size: 0x4000,
        crc32: 0xa007_9ffd,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt13-2.bin",
        size: 0x4000,
        crc32: 0x19f8_485c,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static LIBERATE_AUDIO: &[RomEntry] = &[RomEntry {
    name: "bt11.bin",
    size: 0x2000,
    crc32: 0xb549_ccaa,
    offset: 0xe000,
    flags: RomFlags::NONE,
}];

static LIBERATE_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bt04.bin",
        size: 0x4000,
        crc32: 0x96e4_8d72,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt03.bin",
        size: 0x2000,
        crc32: 0x29ad_1b59,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt06.bin",
        size: 0x4000,
        crc32: 0x7bed_1497,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt05.bin",
        size: 0x2000,
        crc32: 0xa889_6c20,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt08.bin",
        size: 0x4000,
        crc32: 0x828e_f78d,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt07.bin",
        size: 0x2000,
        crc32: 0xf919_e8e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static LIBERATE_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bt02.bin",
        size: 0x4000,
        crc32: 0x7169_f7bb,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt00.bin",
        size: 0x2000,
        crc32: 0xb744_454d,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static LIBERATE_USER1: &[RomEntry] = &[RomEntry {
    name: "bt10.bin",
    size: 0x4000,
    crc32: 0xee33_5397,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static LIBERATE_PROMS: &[RomEntry] = &[RomEntry {
    name: "bt14.bin",
    size: 0x0020,
    crc32: 0x2028_1d61,
    offset: 0x0000,
    flags: RomFlags::NONE,
}];

static LIBERATE_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: LIBERATE_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LIBERATE_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x12000, fill_byte: 0x00, entries: LIBERATE_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: LIBERATE_GFX2 },
    RomRegionDesc { name: "user1", total_size: 0x4000, fill_byte: 0x00, entries: LIBERATE_USER1 },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: LIBERATE_PROMS },
];

static LIBERATE_DESC: RomSetDesc = RomSetDesc {
    shortname: "liberate",
    parent: None,
    bios: None,
    description: "Liberation",
    year: "1984",
    manufacturer: "Data East Corporation",
    driver_id: DRIVER_ID,
    screen: LIBERATE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: LIBERATE_REGIONS,
};

// --- dualaslt (Dual Assault) ---

static DUALASLT_MAIN: &[RomEntry] = &[
    RomEntry {
        name: "bt12",
        size: 0x4000,
        crc32: 0x1434_ee46,
        offset: 0x8000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt13",
        size: 0x4000,
        crc32: 0x38e0_ffa4,
        offset: 0xc000,
        flags: RomFlags::NONE,
    },
];

static DUALASLT_GFX1: &[RomEntry] = &[
    RomEntry {
        name: "bt04-5",
        size: 0x4000,
        crc32: 0x159a_3e85,
        offset: 0x00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt03.bin",
        size: 0x2000,
        crc32: 0x29ad_1b59,
        offset: 0x04000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt06-5",
        size: 0x4000,
        crc32: 0x3b5a_80c8,
        offset: 0x06000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt05.bin",
        size: 0x2000,
        crc32: 0xa889_6c20,
        offset: 0x0a000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt08-5",
        size: 0x4000,
        crc32: 0xb0ce_bde8,
        offset: 0x0c000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt07.bin",
        size: 0x2000,
        crc32: 0xf919_e8e2,
        offset: 0x10000,
        flags: RomFlags::NONE,
    },
];

static DUALASLT_GFX2: &[RomEntry] = &[
    RomEntry {
        name: "bt01",
        size: 0x2000,
        crc32: 0xc0dd_beb5,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt02a",
        size: 0x2000,
        crc32: 0x846d_9d24,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt00.bin",
        size: 0x2000,
        crc32: 0xb744_454d,
        offset: 0x4000,
        flags: RomFlags::NONE,
    },
];

static DUALASLT_USER1: &[RomEntry] = &[
    RomEntry {
        name: "bt09",
        size: 0x2000,
        crc32: 0x2ea3_1472,
        offset: 0x0000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "bt10a",
        size: 0x2000,
        crc32: 0x69d9_aa8d,
        offset: 0x2000,
        flags: RomFlags::NONE,
    },
];

static DUALASLT_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x10000, fill_byte: 0xFF, entries: DUALASLT_MAIN },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: LIBERATE_AUDIO,
    },
    RomRegionDesc { name: "gfx1", total_size: 0x12000, fill_byte: 0x00, entries: DUALASLT_GFX1 },
    RomRegionDesc { name: "gfx2", total_size: 0x8000, fill_byte: 0x00, entries: DUALASLT_GFX2 },
    RomRegionDesc { name: "user1", total_size: 0x4000, fill_byte: 0x00, entries: DUALASLT_USER1 },
    RomRegionDesc { name: "proms", total_size: 0x0020, fill_byte: 0x00, entries: LIBERATE_PROMS },
];

static DUALASLT_DESC: RomSetDesc = RomSetDesc {
    shortname: "dualaslt",
    parent: Some("liberate"),
    bios: None,
    description: "Dual Assault",
    year: "1984",
    manufacturer: "Data East USA",
    driver_id: DRIVER_ID,
    screen: LIBERATE_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: DUALASLT_REGIONS,
};

/// All 7 ROM set descriptors for the `liberate` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &BOOMRANG_DESC,
    &BOOMRANGA_DESC,
    &KAMIKCAB_DESC,
    &YELLOWCBJ_DESC,
    &YELLOWCBB_DESC,
    &LIBERATE_DESC,
    &DUALASLT_DESC,
];
